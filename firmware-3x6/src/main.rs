#![no_main]
#![no_std]

mod hiz;
mod leds;

use rmk::macros::rmk_keyboard;

// Create and run your keyboard with a single macro: `rmk_keyboard`, that's it!
#[rmk_keyboard]
mod keyboard {
    #[register_processor]
    fn encoder_button() -> crate::EncoderButton {
        use embassy_rp::gpio::{Input, Pull};
        crate::EncoderButton(Input::new(p.PIN_8, Pull::Up))
    }

    #[register_processor]
    fn leds() -> crate::leds::Leds {
        crate::leds::Leds::new(p.PIO0, p.PIN_0)
    }

    #[register_processor]
    fn vsys() -> crate::Vsys {
        use embassy_rp::{adc, gpio::Pull};
        crate::Vsys {
            adc: adc::Adc::new_blocking(p.ADC, adc::Config::default()),
            pin: adc::Channel::new_pin(p.PIN_29, Pull::None),
        }
    }
}

/// VSYS/3, Pico uzerinde GPIO29'a bagli.
pub struct Vsys {
    adc: embassy_rp::adc::Adc<'static, embassy_rp::mode::Blocking>,
    pin: embassy_rp::adc::Channel<'static>,
}

impl rmk::core_traits::Runnable for Vsys {
    async fn run(&mut self) -> ! {
        loop {
            let mut sum = 0u32;
            for _ in 0..16 {
                sum += self.adc.blocking_read(&mut self.pin).unwrap_or(0) as u32;
            }
            let mv = sum / 16 * 3 * 3300 / 4096;
            rmk::VSYS_MV.store(mv as u16, core::sync::atomic::Ordering::Relaxed);
            embassy_time::Timer::after_millis(500).await;
        }
    }
}

/// KY-040 SW = GP8 (pin 11), diger ucu GND: matriste (0,0) tusu gibi davranir.
pub struct EncoderButton(embassy_rp::gpio::Input<'static>);

impl rmk::core_traits::Runnable for EncoderButton {
    async fn run(&mut self) -> ! {
        let mut down = false;
        loop {
            embassy_time::Timer::after_millis(10).await;
            let now = self.0.is_low();
            if now != down {
                down = now;
                rmk::event::publish_event_async(rmk::event::KeyboardEvent::key(0, 0, down)).await;
            }
        }
    }
}
