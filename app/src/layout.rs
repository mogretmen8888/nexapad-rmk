//! Nexapad tus yerlesimi (vial.json ile ayni). Birim: 1.0 = bir tus.
pub struct Key {
    pub row: usize,
    pub col: usize,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

const fn k(row: usize, col: usize, x: f32, y: f32, w: f32, h: f32) -> Key {
    Key { row, col, x, y, w, h }
}

const PAD45: [Key; 17] = [
    k(0, 0, 0.0, 0.0, 1.0, 1.0),
    k(0, 1, 1.0, 0.0, 1.0, 1.0),
    k(0, 2, 2.0, 0.0, 1.0, 1.0),
    k(0, 3, 3.0, 0.0, 1.0, 1.0),
    k(1, 0, 0.0, 1.0, 1.0, 1.0),
    k(1, 1, 1.0, 1.0, 1.0, 1.0),
    k(1, 2, 2.0, 1.0, 1.0, 1.0),
    k(2, 3, 3.0, 1.0, 1.0, 2.0),
    k(2, 0, 0.0, 2.0, 1.0, 1.0),
    k(2, 1, 1.0, 2.0, 1.0, 1.0),
    k(2, 2, 2.0, 2.0, 1.0, 1.0),
    k(3, 0, 0.0, 3.0, 1.0, 1.0),
    k(3, 1, 1.0, 3.0, 1.0, 1.0),
    k(3, 2, 2.0, 3.0, 1.0, 1.0),
    k(4, 3, 3.0, 3.0, 1.0, 2.0),
    k(4, 1, 0.0, 4.0, 2.0, 1.0),
    k(4, 2, 2.0, 4.0, 1.0, 1.0),
];

pub const M45: u8 = 0;
pub const M36: u8 = 1;
static MODEL: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(M45);
/// 3x6: sol arka (sol ust) tus yerinde encoder (basma tusu matriste 0,0)
pub const ENCODER: usize = 0;
const PAD36: [Key; 18] = {
    let mut a = [const { k(0, 0, 0.0, 0.0, 1.0, 1.0) }; 18];
    let mut i = 0;
    while i < 18 { a[i] = k(i / 6, i % 6, (i % 6) as f32, (i / 6) as f32, 1.0, 1.0); i += 1; }
    a
};
pub fn model() -> u8 { MODEL.load(std::sync::atomic::Ordering::SeqCst) }
pub fn set_model(m: u8) { MODEL.store(m, std::sync::atomic::Ordering::SeqCst) }
pub fn keys() -> &'static [Key] { if model() == M36 { &PAD36 } else { &PAD45 } }
pub fn count() -> usize { keys().len() }
pub fn name(m: u8) -> &'static str { if m == M36 { "NexaPad 3x6" } else { "NexaPad 4x5" } }
