//! 17 adet WS2812B/SK6812, veri GP0.
use core::sync::atomic::Ordering;
use embassy_rp::peripherals::{PIN_0, PIO0};
use embassy_rp::pio::{Common, Config, Direction, FifoJoin, InterruptHandler, Pio, ShiftDirection, StateMachine};
use embassy_rp::Peri;

embassy_rp::bind_interrupts!(struct LedIrqs { PIO0_IRQ_0 => InterruptHandler<PIO0>; });

/// Zincir sirasi: (satir, sutun)
const CHAIN: [(u8, u8); 17] = [
    (0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (1, 5), (1, 4), (1, 3), (1, 2),
    (1, 1), (1, 0), (2, 0), (2, 1), (2, 2), (2, 3), (2, 4), (2, 5),
];
/// USB akimini asmamak icin ust sinir (255 uzerinden)
const MAX_LEVEL: u32 = 100;

pub struct Leds {
    _common: Common<'static, PIO0>,
    sm: StateMachine<'static, PIO0, 0>,
    heat: [u8; 17],
    tick: u32,
    /// katman degisince yumusak gecis
    layer: u8,
    from: [[u8; 3]; 17],
    last: [[u8; 3]; 17],
    fade: u8,
}

/// gecis suresi (kare = 20 ms)
const FADE: u8 = 2;

fn wheel(h: u8) -> [u8; 3] {
    match h {
        0..=84 => [255 - h * 3, h * 3, 0],
        85..=169 => [0, 255 - (h - 85) * 3, (h - 85) * 3],
        _ => [(h - 170) * 3, 0, 255 - (h - 170) * 3],
    }
}

fn scale(c: [u8; 3], k: u32) -> [u8; 3] {
    c.map(|v| (v as u32 * k / 255) as u8)
}

impl Leds {
    pub fn new(pio: Peri<'static, PIO0>, pin: Peri<'static, PIN_0>) -> Self {
        let Pio { mut common, mut sm0, .. } = Pio::new(pio, LedIrqs);
        let prg = embassy_rp::pio::program::pio_asm!(
            ".side_set 1",
            ".wrap_target",
            "bitloop:",
            "  out x, 1        side 0 [2]",
            "  jmp !x, zero    side 1 [1]",
            "  jmp bitloop     side 1 [4]",
            "zero:",
            "  nop             side 0 [4]",
            ".wrap",
        );
        let loaded = common.load_program(&prg.program);
        let pin = common.make_pio_pin(pin);
        let mut cfg = Config::default();
        cfg.use_program(&loaded, &[&pin]);
        // 8 MHz: bit basina 10 cevrim = 800 kHz
        cfg.clock_divider_x256 = ((embassy_rp::clocks::clk_sys_freq() as u64 * 256) / 8_000_000) as u32;
        cfg.fifo_join = FifoJoin::TxOnly;
        cfg.shift_out.auto_fill = true;
        cfg.shift_out.threshold = 24;
        cfg.shift_out.direction = ShiftDirection::Left;
        sm0.set_config(&cfg);
        sm0.set_pin_dirs(Direction::Out, &[&pin]);
        sm0.set_enable(true);
        Self { _common: common, sm: sm0, heat: [0; 17], tick: 0, layer: 0, from: [[0; 3]; 17], last: [[0; 3]; 17], fade: FADE }
    }

    fn frame(&mut self) -> [[u8; 3]; 17] {
        let (layer, l, mask) = rmk::current_lighting();
        let pressed = rmk::PRESSED.load(Ordering::Relaxed);
        self.tick = self.tick.wrapping_add(1 + l.speed as u32 * 8);
        let t = (self.tick >> 8) as u8;
        let head = (self.tick >> 10) as usize % 17;
        let mut out = [[0; 3]; 17];
        for (i, px) in out.iter_mut().enumerate() {
            let (r, c) = CHAIN[i];
            let down = pressed >> (r * 6 + c) & 1 == 1;
            self.heat[i] = if down { 255 } else { self.heat[i].saturating_sub(4 + l.speed / 16) };
            let color = match l.effect {
                1 => l.color,
                2 => l.keys[i],
                // nefes
                3 => {
                    let tri = if t < 128 { t as u32 * 2 } else { (255 - t) as u32 * 2 };
                    scale(l.color, tri)
                }
                // gokkusagi dalgasi
                4 => wheel(t.wrapping_add(i as u8 * 15)),
                // renk dongusu
                5 => wheel(t),
                // basinca parla
                6 => scale(l.color, self.heat[i] as u32),
                // yilan
                7 => scale(l.color, match (head + 17 - i) % 17 { 0 => 255, 1 => 120, 2 => 50, 3 => 20, _ => 0 }),
                _ => [0; 3],
            };
            let color = if mask >> i & 1 == 1 { color } else { [0; 3] };
            *px = scale(color, l.brightness as u32 * MAX_LEVEL / 255);
        }
        if layer != self.layer {
            (self.layer, self.from, self.fade) = (layer, self.last, 0);
        }
        if self.fade < FADE {
            self.fade += 1;
            let k = self.fade as u32;
            for (px, old) in out.iter_mut().zip(self.from) {
                *px = core::array::from_fn(|c| ((old[c] as u32 * (FADE as u32 - k) + px[c] as u32 * k) / FADE as u32) as u8);
            }
        }
        self.last = out;
        out
    }
}

impl rmk::core_traits::Runnable for Leds {
    async fn run(&mut self) -> ! {
        rmk::load_lighting().await;
        loop {
            let frame = self.frame();
            // FIFO 8 kelime: kare bolunmesin diye kesmeler ~0.5 ms kapali
            critical_section::with(|_| {
                for [r, g, b] in frame {
                    let word = (g as u32) << 24 | (r as u32) << 16 | (b as u32) << 8;
                    while !self.sm.tx().try_push(word) {}
                }
            });
            embassy_time::Timer::after_millis(20).await;
        }
    }
}
