//! Ortak boyutlar ve makro metin bicimi
use anyhow::{anyhow, bail, Result};

pub fn rows() -> usize { if crate::layout::model() == crate::layout::M36 { 3 } else { 5 } }
pub fn cols() -> usize { if crate::layout::model() == crate::layout::M36 { 6 } else { 4 } }
pub const LAYERS: usize = 4;

pub fn idx(layer: usize, row: usize, col: usize) -> usize {
    layer * rows() * cols() + row * cols() + col
}

// ================= Makro kodlama =================
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Text(String),
    Tap(u8),
    Down(u8),
    Up(u8),
    Delay(u16),
    /// taninmayan baytlar oldugu gibi korunur
    Raw(Vec<u8>),
}

pub fn macro_to_text(m: &[Action]) -> String {
    use crate::keycodes::format;
    m.iter()
        .map(|a| match a {
            Action::Text(t) => format!("text {}", t),
            Action::Tap(k) => format!("tap {}", format(*k as u16)),
            Action::Down(k) => format!("down {}", format(*k as u16)),
            Action::Up(k) => format!("up {}", format(*k as u16)),
            Action::Delay(d) => format!("delay {}", d),
            Action::Raw(r) => format!("raw {}", r.iter().map(|b| format!("{:02X}", b)).collect::<Vec<_>>().join(" ")),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn parse_macro_text(s: &str) -> Result<Vec<Action>> {
    use crate::keycodes::parse;
    let mut out = vec![];
    for (n, line) in s.lines().enumerate() {
        let line = line.trim_end();
        if line.trim().is_empty() {
            continue;
        }
        let (cmd, rest) = line.split_once(' ').unwrap_or((line, ""));
        let key = |r: &str| -> Result<u8> {
            parse(r).filter(|c| *c <= 0xFF).map(|c| c as u8).ok_or_else(|| anyhow!("satir {}: gecersiz tus '{}' (sadece temel tuslar)", n + 1, r))
        };
        out.push(match cmd {
            "text" => Action::Text(rest.to_string()),
            "tap" => Action::Tap(key(rest)?),
            "down" => Action::Down(key(rest)?),
            "up" => Action::Up(key(rest)?),
            "delay" => Action::Delay(rest.trim().parse().map_err(|_| anyhow!("satir {}: gecersiz sure", n + 1))?),
            "raw" => Action::Raw(
                rest.split_whitespace()
                    .map(|h| u8::from_str_radix(h, 16).map_err(|_| anyhow!("satir {}: gecersiz hex", n + 1)))
                    .collect::<Result<Vec<_>>>()?,
            ),
            _ => bail!("satir {}: bilinmeyen komut '{}' (text/tap/down/up/delay/raw)", n + 1, cmd),
        });
    }
    Ok(out)
}
