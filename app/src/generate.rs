//! Kodla cizilen arka planlar. Bagimlilik yok. Ayni (stil, renk, seed) her zaman ayni resmi verir.

/// Sabit kutuphane: (stil 0-5, renk 0-5, seed)
pub const LIBRARY: [(u8, u8, u32); 12] = [
    (0, 0, 11), (0, 5, 27), (1, 1, 5), (1, 2, 42), (2, 0, 8), (2, 5, 19),
    (3, 2, 3), (3, 1, 64), (4, 0, 77), (4, 4, 12), (5, 5, 31), (5, 3, 9),
];

pub fn id(stil: u8, renk: u8, seed: u32) -> String {
    format!("uret:{stil}-{renk}-{seed}")
}

/// "uret:" sonrasini cozer
pub fn parse(s: &str) -> Option<(u8, u8, u32)> {
    let mut p = s.split('-');
    Some((p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?))
}

struct Rng(u32);
impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
    }
}

type C = [f32; 3];
const BG: C = [11.0, 14.0, 20.0];

fn mix(a: C, b: C, t: f32) -> C {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// RGB8 piksel dizisi (w * h * 3)
pub fn render(stil: u8, renk: u8, seed: u32, w: u32, h: u32) -> Vec<u8> {
    const PAL: [(C, C); 6] = [
        ([26.0, 140.0, 128.0], [28.0, 110.0, 150.0]),
        ([118.0, 60.0, 170.0], [84.0, 52.0, 160.0]),
        ([36.0, 100.0, 190.0], [44.0, 66.0, 150.0]),
        ([190.0, 96.0, 44.0], [160.0, 58.0, 50.0]),
        ([86.0, 90.0, 100.0], [52.0, 56.0, 66.0]),
        ([128.0, 56.0, 172.0], [24.0, 140.0, 140.0]),
    ];
    let (a, b) = PAL[renk as usize % 6];
    let mut r = Rng(seed.wrapping_mul(2_654_435_761) | 1);
    for _ in 0..4 {
        r.f();
    }
    // 0..1 arasi rastgele degerler; boyuttan bagimsiz oldugu icin onizleme = tam resim
    let v: Vec<f32> = (0..64).map(|_| r.f()).collect();
    let stars: Vec<(f32, f32, f32)> = (0..260).map(|_| (r.f(), r.f(), r.f())).collect();
    let asp = w as f32 / h as f32;
    let glow = |x: f32, y: f32, cx: f32, cy: f32, rad: f32| {
        let d = (((x - cx) * asp).powi(2) + (y - cy).powi(2)).sqrt() / rad;
        let k = (1.0 - d).max(0.0);
        k * k * (3.0 - 2.0 * k)
    };
    let mut out = Vec::with_capacity((w * h * 3) as usize);
    for py in 0..h {
        let y = py as f32 / h as f32;
        for px in 0..w {
            let x = px as f32 / w as f32;
            let mut c = BG;
            match stil % 6 {
                // yumusak bulut
                0 => {
                    c = mix(c, a, glow(x, y, v[0] * 0.4, v[1] * 0.6, 0.9 + v[2] * 0.4));
                    c = mix(c, b, glow(x, y, 0.6 + v[3] * 0.4, 0.4 + v[4] * 0.6, 0.8 + v[5] * 0.4));
                }
                // ipek dalga
                1 => {
                    for i in 0..5 {
                        let k = i * 4;
                        let base = 0.3 + i as f32 * 0.13;
                        let edge = base
                            + (x * (3.0 + v[k] * 4.0) + v[k + 1] * 6.3).sin() * (0.05 + v[k + 2] * 0.1);
                        let t = ((y - edge) * h as f32 / 2.0 + 0.5).clamp(0.0, 1.0);
                        let fade = 1.0 - (y - edge).max(0.0) * 1.2;
                        c = mix(c, if i % 2 == 0 { a } else { b }, t * 0.34 * fade.max(0.35));
                    }
                }
                // duz gecis
                2 => {
                    let ang = v[0] * 6.28;
                    let t = (x - 0.5) * ang.cos() + (y - 0.5) * ang.sin() + 0.5;
                    c = mix(a, BG, t / (0.45 + v[1] * 0.3));
                    c = mix(c, b, (t - 0.6) * 1.8);
                }
                // yildizlar (noktalar asagida)
                3 => c = mix(c, a, glow(x, y, v[0], 1.05, 1.0 + v[1] * 0.4) * 0.8),
                // ince cizgi
                4 => {
                    c = mix(c, a, glow(x, y, 0.5 + v[0] * 0.5, 0.0, 1.1) * 0.7);
                    let off = (x * (4.0 + v[1] * 5.0) + y * 3.0 + v[2] * 6.3).sin() * (0.03 + v[3] * 0.04);
                    let f = ((y + off) * 16.0).rem_euclid(1.0);
                    let d = (f - 0.5).abs() / 16.0 * h as f32;
                    c = mix(c, b, (1.4 - d).clamp(0.0, 1.0) * 0.55);
                }
                // bulanik daireler
                _ => {
                    for i in 0..7 {
                        let k = i * 3;
                        let g = glow(x, y, v[k], v[k + 1], 0.18 + v[k + 2] * 0.35);
                        c = mix(c, if i % 2 == 0 { a } else { b }, g * 0.85);
                    }
                }
            }
            // hafif gren: gecislerde bant olusmasin
            let n = (px.wrapping_mul(374_761_393) ^ py.wrapping_mul(668_265_263)).wrapping_mul(1_274_126_177);
            let n = (n >> 28) as f32 / 4.0 - 2.0;
            out.extend(c.map(|v| (v + n).clamp(0.0, 255.0) as u8));
        }
    }
    if stil % 6 == 3 {
        let size = (w / 900).max(1);
        for (i, &(sx, sy, al)) in stars.iter().enumerate() {
            let col = mix(if i % 2 == 0 { a } else { b }, [255.0; 3], 0.55);
            for dy in 0..size {
                for dx in 0..size {
                    let (x, y) = ((sx * w as f32) as u32 + dx, (sy * h as f32) as u32 + dy);
                    if x < w && y < h {
                        let p = ((y * w + x) * 3) as usize;
                        for j in 0..3 {
                            out[p + j] = mix([out[p + j] as f32; 3], col, 0.25 + al * 0.65)[j] as u8;
                        }
                    }
                }
            }
        }
    }
    out
}
