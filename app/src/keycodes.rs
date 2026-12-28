//! QMK/Vial protokol v6 tus kodlari (QMK 0.20+ numaralandirmasi) + Vial'daki sekmelere gore listeler.
//! NOT: Quantum / Backlight kodlari QMK 0.22 numaralandirmasina gore yazildi; firmware'in
//! vial-qmk surumune gore dogrulanmali (README'ye bak).

pub struct Entry {
    pub code: u16,
    pub name: String,
}
fn e(code: u16, name: impl Into<String>) -> Entry {
    Entry { code, name: name.into() }
}

pub const OLED_TOGGLE: u16 = 0x7E00; // QK_KB_0

const TABLE: &[(u16, &str)] = &[
    (0x28, "KC_ENT"), (0x29, "KC_ESC"), (0x2A, "KC_BSPC"), (0x2B, "KC_TAB"), (0x2C, "KC_SPC"),
    (0x2D, "KC_MINS"), (0x2E, "KC_EQL"), (0x2F, "KC_LBRC"), (0x30, "KC_RBRC"), (0x31, "KC_BSLS"),
    (0x32, "KC_NUHS"), (0x33, "KC_SCLN"), (0x34, "KC_QUOT"), (0x35, "KC_GRV"), (0x36, "KC_COMM"),
    (0x37, "KC_DOT"), (0x38, "KC_SLSH"), (0x39, "KC_CAPS"),
    (0x46, "KC_PSCR"), (0x47, "KC_SCRL"), (0x48, "KC_PAUS"), (0x49, "KC_INS"), (0x4A, "KC_HOME"),
    (0x4B, "KC_PGUP"), (0x4C, "KC_DEL"), (0x4D, "KC_END"), (0x4E, "KC_PGDN"), (0x4F, "KC_RGHT"),
    (0x50, "KC_LEFT"), (0x51, "KC_DOWN"), (0x52, "KC_UP"), (0x53, "KC_NUM"), (0x54, "KC_PSLS"),
    (0x55, "KC_PAST"), (0x56, "KC_PMNS"), (0x57, "KC_PPLS"), (0x58, "KC_PENT"), (0x62, "KC_P0"),
    (0x63, "KC_PDOT"), (0x64, "KC_NUBS"), (0x65, "KC_APP"), (0x66, "KC_KB_POWER"), (0x67, "KC_PEQL"),
    (0x74, "KC_EXEC"), (0x75, "KC_HELP"), (0x76, "KC_MENU"), (0x77, "KC_SLCT"), (0x78, "KC_STOP"),
    (0x79, "KC_AGIN"), (0x7A, "KC_UNDO"), (0x7B, "KC_CUT"), (0x7C, "KC_COPY"), (0x7D, "KC_PSTE"),
    (0x7E, "KC_FIND"), (0x7F, "KC_KB_MUTE"), (0x80, "KC_KB_VOLU"), (0x81, "KC_KB_VOLD"),
    (0x82, "KC_LCAP"), (0x83, "KC_LNUM"), (0x84, "KC_LSCR"), (0x85, "KC_PCMM"),
    (0xA5, "KC_PWR"), (0xA6, "KC_SLEP"), (0xA7, "KC_WAKE"), (0xA8, "KC_MUTE"), (0xA9, "KC_VOLU"),
    (0xAA, "KC_VOLD"), (0xAB, "KC_MNXT"), (0xAC, "KC_MPRV"), (0xAD, "KC_MSTP"), (0xAE, "KC_MPLY"),
    (0xAF, "KC_MSEL"), (0xB0, "KC_EJCT"), (0xB1, "KC_MAIL"), (0xB2, "KC_CALC"), (0xB3, "KC_MYCM"),
    (0xB4, "KC_WSCH"), (0xB5, "KC_WHOM"), (0xB6, "KC_WBAK"), (0xB7, "KC_WFWD"), (0xB8, "KC_WSTP"),
    (0xB9, "KC_WREF"), (0xBA, "KC_WFAV"), (0xBB, "KC_MFFD"), (0xBC, "KC_MRWD"), (0xBD, "KC_BRIU"),
    (0xBE, "KC_BRID"), (0xBF, "KC_CPNL"), (0xC0, "KC_ASST"), (0xC1, "KC_MCTL"), (0xC2, "KC_LPAD"),
    (0xCD, "KC_MS_U"), (0xCE, "KC_MS_D"), (0xCF, "KC_MS_L"), (0xD0, "KC_MS_R"),
    (0xD9, "KC_WH_U"), (0xDA, "KC_WH_D"), (0xDB, "KC_WH_L"), (0xDC, "KC_WH_R"),
    (0xDD, "KC_ACL0"), (0xDE, "KC_ACL1"), (0xDF, "KC_ACL2"),
    (0xE0, "KC_LCTL"), (0xE1, "KC_LSFT"), (0xE2, "KC_LALT"), (0xE3, "KC_LGUI"),
    (0xE4, "KC_RCTL"), (0xE5, "KC_RSFT"), (0xE6, "KC_RALT"), (0xE7, "KC_RGUI"),
];

/// Shift'li semboller (LSFT + tus)
const SHIFTED: &[(u16, &str)] = &[
    (0x0235, "KC_TILD"), (0x021E, "KC_EXLM"), (0x021F, "KC_AT"), (0x0220, "KC_HASH"), (0x0221, "KC_DLR"),
    (0x0222, "KC_PERC"), (0x0223, "KC_CIRC"), (0x0224, "KC_AMPR"), (0x0225, "KC_ASTR"), (0x0226, "KC_LPRN"),
    (0x0227, "KC_RPRN"), (0x022D, "KC_UNDS"), (0x022E, "KC_PLUS"), (0x022F, "KC_LCBR"), (0x0230, "KC_RCBR"),
    (0x0231, "KC_PIPE"), (0x0233, "KC_COLN"), (0x0234, "KC_DQUO"), (0x0236, "KC_LT"), (0x0237, "KC_GT"),
    (0x0238, "KC_QUES"),
];



fn gen_base(c: u16) -> Option<String> {
    Some(match c {
        0x00 => "KC_NO".into(),
        0x01 => "KC_TRNS".into(),
        0x04..=0x1D => format!("KC_{}", (b'A' + (c as u8 - 0x04)) as char),
        0x1E..=0x26 => format!("KC_{}", c - 0x1D),
        0x27 => "KC_0".into(),
        0x3A..=0x45 => format!("KC_F{}", c - 0x39),
        0x59..=0x61 => format!("KC_P{}", c - 0x58),
        0x68..=0x73 => format!("KC_F{}", c - 0x68 + 13),
        0x87..=0x8F => format!("KC_INT{}", c - 0x86),
        0x90..=0x98 => format!("KC_LNG{}", c - 0x8F),
        0xD1..=0xD8 => format!("KC_BTN{}", c - 0xD0),
        _ => TABLE.iter().find(|(v, _)| *v == c)?.1.to_string(),
    })
}

fn lookup(table: &[(u16, &str)], c: u16) -> Option<String> {
    table.iter().find(|(v, _)| *v == c).map(|(_, n)| n.to_string())
}

// ---------- Mod yardimcilari (5 bit: 1=CTL 2=SFT 4=ALT 8=GUI 0x10=sag taraf) ----------
pub fn mods_str(m: u16) -> String {
    let right = m & 0x10 != 0;
    let v: Vec<String> = [(1, "CTL"), (2, "SFT"), (4, "ALT"), (8, "GUI")]
        .iter()
        .filter(|(b, _)| m & b != 0)
        .map(|(_, n)| format!("{}{}", if right { "R" } else { "L" }, n))
        .collect();
    if v.is_empty() { "0".into() } else { v.join("|") }
}

pub fn parse_mods(s: &str) -> Option<u16> {
    let s = s.trim().to_uppercase();
    if let Some(h) = s.strip_prefix("0X") {
        return u16::from_str_radix(h, 16).ok().filter(|m| *m < 0x20);
    }
    if s == "0" {
        return Some(0);
    }
    let mut m = 0u16;
    for t in s.split('|') {
        let t = t.trim();
        let (right, n) = if let Some(n) = t.strip_prefix('L') { (false, n) } else if let Some(n) = t.strip_prefix('R') { (true, n) } else { return None };
        m |= match n { "CTL" => 1, "SFT" => 2, "ALT" => 4, "GUI" => 8, _ => return None };
        if right { m |= 0x10; }
    }
    Some(m)
}

/// Bir tus kodunu QMK adina cevirir (tanimsizsa 0xNNNN)
pub fn format(c: u16) -> String {
    let hex = || format!("0x{:04X}", c);
    if c <= 0xFF {
        return gen_base(c).unwrap_or_else(hex);
    }
    match c {
        0x0100..=0x1FFF => {
            if let Some(n) = lookup(SHIFTED, c) { return n; }
            let m = (c >> 8) & 0x1F;
            if m & 0xF == 0 { return hex(); }
            let right = m & 0x10 != 0;
            let mut s = format(c & 0xFF);
            for (b, n) in [(1u16, "CTL"), (2, "SFT"), (4, "ALT"), (8, "GUI")] {
                if m & b != 0 {
                    s = format!("{}{}({})", if right { "R" } else { "L" }, n, s);
                }
            }
            s
        }
        0x2000..=0x3FFF => {
            let m = (c >> 8) & 0x1F;
            let k = format(c & 0xFF);
            if m & 0xF != 0 && (m & 0xF).count_ones() == 1 {
                let right = m & 0x10 != 0;
                let n = match m & 0xF { 1 => "CTL", 2 => "SFT", 4 => "ALT", _ => "GUI" };
                format!("{}{}_T({})", if right { "R" } else { "L" }, n, k)
            } else {
                format!("MT({},{})", mods_str(m), k)
            }
        }
        0x4000..=0x4FFF => format!("LT({},{})", (c >> 8) & 0xF, format(c & 0xFF)),
        0x5000..=0x51FF => format!("LM({},{})", (c >> 5) & 0xF, mods_str(c & 0x1F)),
        0x5200..=0x521F => format!("TO({})", c & 0x1F),
        0x5220..=0x523F => format!("MO({})", c & 0x1F),
        0x5240..=0x525F => format!("DF({})", c & 0x1F),
        0x5260..=0x527F => format!("TG({})", c & 0x1F),
        0x5280..=0x529F => format!("OSL({})", c & 0x1F),
        0x52A0..=0x52BF => format!("OSM({})", mods_str(c & 0x1F)),
        0x52C0..=0x52DF => format!("TT({})", c & 0x1F),
        0x52E0..=0x52FF => format!("PDF({})", c & 0x1F),
        0x5700..=0x57FF => format!("TD({})", c & 0xFF),
        0x7700..=0x777F => format!("M{}", c - 0x7700),
        0x7E00 => "OLED".into(),
        0x7E01 => "OLED_PAGE".into(),
        0x7E02..=0x7E3F => format!("USER{:02}", c - 0x7E00),
        _ => special(c).map(|x| x.0.to_string()).unwrap_or_else(hex),
    }
}

/// Tus kapagi icin kisa gosterim
pub fn cap(c: u16) -> String {
    format(c).replace("KC_", "").replace('(', "\n(")
}

// ---------- Ayristirma ----------
fn split_call(s: &str) -> Option<(&str, &str)> {
    let p = s.find('(')?;
    let inner = s[p + 1..].strip_suffix(')')?;
    Some((&s[..p], inner))
}

fn split_args(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let (mut depth, mut start) = (0i32, 0usize);
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&s[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

fn num(s: &str, max: u16) -> Option<u16> {
    s.trim().parse::<u16>().ok().filter(|n| *n < max)
}

pub fn parse(s: &str) -> Option<u16> {
    let u = s.trim().to_uppercase();
    if u.is_empty() {
        return None;
    }
    if let Some(h) = u.strip_prefix("0X") {
        return u16::from_str_radix(h, 16).ok();
    }
    if u == "OLED" {
        return Some(OLED_TOGGLE);
    }
    if u == "OLED_PAGE" {
        return Some(0x7E01);
    }
    if let Some((name, inner)) = split_call(&u) {
        let args = split_args(inner);
        let one = args.len() == 1;
        match name {
            "MO" if one => return num(args[0], 32).map(|n| 0x5220 + n),
            "TO" if one => return num(args[0], 32).map(|n| 0x5200 + n),
            "DF" if one => return num(args[0], 32).map(|n| 0x5240 + n),
            "TG" if one => return num(args[0], 32).map(|n| 0x5260 + n),
            "OSL" if one => return num(args[0], 32).map(|n| 0x5280 + n),
            "TT" if one => return num(args[0], 32).map(|n| 0x52C0 + n),
            "PDF" if one => return num(args[0], 32).map(|n| 0x52E0 + n),
            "TD" if one => return num(args[0], 256).map(|n| 0x5700 + n),
            "OSM" if one => return parse_mods(args[0]).map(|m| 0x52A0 + m),
            "LT" if args.len() == 2 => {
                let l = num(args[0], 16)?;
                let k = parse(args[1]).filter(|k| *k <= 0xFF)?;
                return Some(0x4000 | (l << 8) | k);
            }
            "LM" if args.len() == 2 => {
                let l = num(args[0], 16)?;
                let m = parse_mods(args[1])?;
                return Some(0x5000 | (l << 5) | m);
            }
            "MT" if args.len() == 2 => {
                let m = parse_mods(args[0])?;
                let k = parse(args[1]).filter(|k| *k <= 0xFF)?;
                return Some(0x2000 | (m << 8) | k);
            }
            _ => {}
        }
        if one {
            // LCTL_T(kc) ...
            if let Some(modname) = name.strip_suffix("_T") {
                let m = parse_mods(modname)?;
                let k = parse(args[0]).filter(|k| *k <= 0xFF)?;
                return Some(0x2000 | (m << 8) | k);
            }
            // LCTL(kc), RSFT(kc) ... (Mod+tus)
            if let Some(m) = parse_mods(name) {
                let inner = parse(args[0])?;
                if inner > 0x1FFF || m == 0 { return None; }
                return Some(inner | (m << 8));
            }
        }
        return None;
    }
    if let Some(n) = u.strip_prefix("USER") {
        if let Ok(n) = n.parse::<u16>() {
            if n < 64 { return Some(0x7E00 + n); }
        }
    }
    if let Some(n) = u.strip_prefix('M') {
        if let Ok(n) = n.parse::<u16>() {
            if n < 128 { return Some(0x7700 + n); }
        }
    }
    let kc = if u.starts_with("KC_") { u.clone() } else { format!("KC_{u}") };
    if let Some((c, _)) = SHIFTED.iter().find(|(_, n)| *n == kc) {
        return Some(*c);
    }
    if let Some((c, _, _)) = QUANTUM.iter().chain(LIGHT.iter()).find(|(_, n, _)| *n == u) {
        return Some(*c);
    }
    (0..=0xFFu16).find(|c| gen_base(*c).as_deref() == Some(kc.as_str()))
}

// ---------- Vial sekmeleri ----------
fn range(v: &mut Vec<Entry>, a: u16, b: u16) {
    for c in a..=b {
        if let Some(n) = gen_base(c) {
            v.push(e(c, n));
        }
    }
}

pub fn basic() -> Vec<Entry> {
    let mut v = vec![e(0x00, "KC_NO"), e(0x01, "KC_TRNS")];
    range(&mut v, 0x04, 0x27); // harfler + rakamlar
    range(&mut v, 0x28, 0x39); // Enter..Caps
    for (c, n) in SHIFTED { v.push(e(*c, *n)); }
    range(&mut v, 0x3A, 0x45); // F1-F12
    range(&mut v, 0x68, 0x73); // F13-F24
    range(&mut v, 0x46, 0x52); // PrtSc..ok tuslari
    range(&mut v, 0x53, 0x63); // numpad
    for c in [0x67u16, 0x85] { v.push(e(c, gen_base(c).unwrap())); }
    range(&mut v, 0x65, 0x66); // App, Power
    range(&mut v, 0x74, 0x7E); // Exec..Find
    range(&mut v, 0xE0, 0xE7); // modifier'lar
    v
}

pub fn iso_jis() -> Vec<Entry> {
    let mut v = vec![];
    for c in [0x32u16, 0x64, 0x35, 0x2D, 0x2E, 0x2F, 0x30, 0x33, 0x34, 0x36, 0x37, 0x38, 0x85] {
        v.push(e(c, gen_base(c).unwrap()));
    }
    range(&mut v, 0x87, 0x8F); // INT1-9 (Ro, Kana, Yen, Henkan, Muhenkan ...)
    range(&mut v, 0x90, 0x98); // LNG1-9 (Han/Yeong, Hanja, Katakana, Hiragana, Zenkaku ...)
    v
}

pub fn layers(count: usize) -> Vec<Entry> {
    let mut v = vec![e(0x01, "KC_TRNS")];
    for n in 0..count as u16 {
        for (base, name) in [(0x5220u16, "MO"), (0x5260, "TG"), (0x5200, "TO"), (0x52C0, "TT"), (0x5280, "OSL"), (0x5240, "DF"), (0x52E0, "PDF")] {
            v.push(e(base + n, format!("{name}({n})")));
        }
    }
    v
}

/// Firmware'in gercekten isledigi ozel tuslar: (kod, kisa ad, aciklama)
const QUANTUM: &[(u16, &str, &str)] = &[
    (0x7C73, "CAPW", "Sıradaki kelimeyi büyük harfle yazar (Caps Word)"),
    (0x7C79, "REP", "Son basılan tuşu tekrarlar"),
    (0x7C16, "GESC", "Dokununca Esc; Shift veya Win ile birlikte ` / ~ yazar"),
    (0x7C18, "LCP", "Dokununca (  ·  basılı tutunca sol Ctrl"),
    (0x7C19, "RCP", "Dokununca )  ·  basılı tutunca sağ Ctrl"),
    (0x7C1A, "LSP", "Dokununca (  ·  basılı tutunca sol Shift"),
    (0x7C1B, "RSP", "Dokununca )  ·  basılı tutunca sağ Shift"),
    (0x7C1C, "LAP", "Dokununca (  ·  basılı tutunca sol Alt"),
    (0x7C1D, "RAP", "Dokununca )  ·  basılı tutunca sağ Alt"),
    (0x3228, "RSEN", "Dokununca Enter  ·  basılı tutunca sağ Shift"),
    (0x7C00, "BOOT", "Pad'i yükleme (BOOTSEL) moduna alır; yeni UF2 atmak için"),
    (0x7C01, "RST", "Pad'i yeniden başlatır (ayarlar silinmez)"),
    (0x7C03, "CLR", "DİKKAT: pad'deki tüm tuş, makro ve ışık ayarlarını siler"),
];

const LIGHT: &[(u16, &str, &str)] = &[
    (0x7820, "IŞIK", "Işıkları tamamen kapatır / geri açar"),
    (0x7821, "MOD+", "Sonraki ışık moduna geçer"),
    (0x7822, "MOD-", "Önceki ışık moduna geçer"),
    (0x7827, "PAR+", "Parlaklığı artırır"),
    (0x7828, "PAR-", "Parlaklığı azaltır"),
    (0x7829, "HIZ+", "Animasyonu hızlandırır"),
    (0x782A, "HIZ-", "Animasyonu yavaşlatır"),
    (0x7823, "TON+", "Genel rengin tonunu ileri döndürür"),
    (0x7824, "TON-", "Genel rengin tonunu geri döndürür"),
    (0x7825, "DOY+", "Genel rengi daha canlı yapar"),
    (0x7826, "DOY-", "Genel rengi beyaza yaklaştırır"),
    (0x782B, "TEK", "Tek renk moduna geçer"),
    (0x782C, "NEFS", "Nefes moduna geçer"),
    (0x782D, "GKŞ", "Gökkuşağı moduna geçer"),
    (0x782E, "DÖN", "Renk döngüsü moduna geçer"),
    (0x782F, "YLN", "Yılan moduna geçer"),
];

fn special(c: u16) -> Option<(&'static str, &'static str)> {
    QUANTUM.iter().chain(LIGHT).find(|x| x.0 == c).map(|x| (x.1, x.2))
}

pub fn quantum() -> Vec<Entry> {
    QUANTUM.iter().map(|x| e(x.0, x.1)).collect()
}

pub fn backlight() -> Vec<Entry> {
    LIGHT.iter().map(|x| e(x.0, x.1)).collect()
}

pub fn app_media_mouse() -> Vec<Entry> {
    let mut v = vec![];
    range(&mut v, 0xA5, 0xC2); // sistem, ses, medya, www, parlaklik
    range(&mut v, 0xCD, 0xDF); // fare
    for c in [0x7Fu16, 0x80, 0x81] { v.push(e(c, gen_base(c).unwrap())); }
    v
}

pub fn tap_dance(count: usize) -> Vec<Entry> {
    (0..count as u16).map(|n| e(0x5700 + n, format!("TD({n})"))).collect()
}

pub fn user() -> Vec<Entry> {
    vec![e(OLED_TOGGLE, "OLED"), e(0x7E01, "OLED_PAGE")]
}

pub fn macros(count: usize) -> Vec<Entry> {
    (0..count as u16).map(|n| e(0x7700 + n, format!("M{n}"))).collect()
}

// ---------- Gorunum icin okunakli yazilar ----------
const PRETTY: &[(&str, &str)] = &[
    ("NO", "none"), ("TRNS", "Trns"), ("ENT", "Enter"), ("ESC", "Esc"), ("BSPC", "Bksp"), ("TAB", "Tab"),
    ("SPC", "Space"), ("MINS", "-"), ("EQL", "="), ("LBRC", "["), ("RBRC", "]"), ("BSLS", "\\"),
    ("NUHS", "# ~"), ("NUBS", "\\ |"), ("SCLN", ";"), ("QUOT", "'"), ("GRV", "`"), ("COMM", ","),
    ("DOT", "."), ("SLSH", "/"), ("CAPS", "Caps"), ("PSCR", "PrtSc"), ("SCRL", "ScrLk"), ("PAUS", "Pause"),
    ("INS", "Ins"), ("HOME", "Home"), ("PGUP", "PgUp"), ("DEL", "Del"), ("END", "End"), ("PGDN", "PgDn"),
    ("RGHT", "Right"), ("LEFT", "Left"), ("DOWN", "Down"), ("UP", "Up"), ("NUM", "NumLk"),
    ("PSLS", "Num /"), ("PAST", "Num *"), ("PMNS", "Num -"), ("PPLS", "Num +"), ("PENT", "Num Ent"),
    ("PDOT", "Num ."), ("PEQL", "Num ="), ("PCMM", "Num ,"), ("APP", "Menu"), ("MENU", "Menu"),
    ("KB_POWER", "Power"), ("EXEC", "Exec"), ("HELP", "Help"), ("SLCT", "Select"), ("STOP", "Stop"),
    ("AGIN", "Again"), ("UNDO", "Undo"), ("CUT", "Cut"), ("COPY", "Copy"), ("PSTE", "Paste"), ("FIND", "Find"),
    ("KB_MUTE", "Mute"), ("KB_VOLU", "Vol +"), ("KB_VOLD", "Vol -"), ("PWR", "Power"), ("SLEP", "Sleep"),
    ("WAKE", "Wake"), ("MUTE", "Mute"), ("VOLU", "Vol +"), ("VOLD", "Vol -"), ("MNXT", "Next"),
    ("MPRV", "Prev"), ("MSTP", "Stop"), ("MPLY", "Play"), ("MSEL", "Media"), ("EJCT", "Eject"),
    ("MAIL", "Mail"), ("CALC", "Calc"), ("MYCM", "My PC"), ("WSCH", "Search"), ("WHOM", "Web Home"),
    ("WBAK", "Back"), ("WFWD", "Forward"), ("WSTP", "Web Stop"), ("WREF", "Refresh"), ("WFAV", "Favs"),
    ("MFFD", "FF"), ("MRWD", "Rew"), ("BRIU", "Bright +"), ("BRID", "Bright -"), ("CPNL", "Control"),
    ("ASST", "Assist"), ("MCTL", "Mission"), ("LPAD", "Launch"), ("MS_U", "Ms Up"), ("MS_D", "Ms Down"),
    ("MS_L", "Ms Left"), ("MS_R", "Ms Right"), ("WH_U", "Wh Up"), ("WH_D", "Wh Down"), ("WH_L", "Wh Left"),
    ("WH_R", "Wh Right"), ("ACL0", "Acc 0"), ("ACL1", "Acc 1"), ("ACL2", "Acc 2"), ("LCAP", "LockCaps"),
    ("LNUM", "LockNum"), ("LSCR", "LockScr"),
    ("LCTL", "LCtrl"), ("LSFT", "LShift"), ("LALT", "LAlt"), ("LGUI", "LWin"),
    ("RCTL", "RCtrl"), ("RSFT", "RShift"), ("RALT", "RAlt"), ("RGUI", "RWin"),
    ("TILD", "~"), ("EXLM", "!"), ("AT", "@"), ("HASH", "#"), ("DLR", "$"), ("PERC", "%"), ("CIRC", "^"),
    ("AMPR", "&"), ("ASTR", "*"), ("LPRN", "("), ("RPRN", ")"), ("UNDS", "_"), ("PLUS", "+"), ("LCBR", "{"),
    ("RCBR", "}"), ("PIPE", "|"), ("COLN", ":"), ("DQUO", "\""), ("LT", "<"), ("GT", ">"), ("QUES", "?"),
];

fn pretty(name: &str) -> String {
    let n = name.strip_prefix("KC_").unwrap_or(name);
    if let Some((_, l)) = PRETTY.iter().find(|(k, _)| *k == n) {
        return l.to_string();
    }
    let b = n.as_bytes();
    if b.len() == 2 && b[0] == b'P' && b[1].is_ascii_digit() {
        return format!("Num {}", &n[1..]);
    }
    for (pre, word) in [("INT", "Int "), ("LNG", "Lang "), ("BTN", "Btn ")] {
        if let Some(d) = n.strip_prefix(pre) {
            if d.chars().all(|c| c.is_ascii_digit()) && !d.is_empty() {
                return format!("{word}{d}");
            }
        }
    }
    n.to_string()
}

fn mods_short(m: u16) -> String {
    let right = m & 0x10 != 0;
    let v: Vec<&str> = [(1u16, "Ctrl"), (2, "Shift"), (4, "Alt"), (8, "Win")]
        .iter()
        .filter(|(b, _)| m & b != 0)
        .map(|(_, n)| *n)
        .collect();
    let s = v.join("+");
    if right && !s.is_empty() { format!("R-{s}") } else { s }
}

/// (ana yazi, alt yazi) - tus kapaginda gosterilir
pub fn legend(c: u16) -> (String, String) {
    if let Some((short, _)) = special(c) {
        return (short.to_string(), String::new());
    }
    if c <= 0xFF || lookup(SHIFTED, c).is_some() {
        return (pretty(&format(c)), String::new());
    }
    match c {
        0x0100..=0x1FFF => {
            let m = (c >> 8) & 0x1F;
            (format!("{}+{}", mods_short(m), legend(c & 0xFF).0), "mod + tuş".into())
        }
        0x2000..=0x3FFF => (legend(c & 0xFF).0, format!("tut: {}", mods_short((c >> 8) & 0x1F))),
        0x4000..=0x4FFF => (legend(c & 0xFF).0, format!("tut: Katman {}", (c >> 8) & 0xF)),
        0x5000..=0x51FF => (format!("LM {}", (c >> 5) & 0xF), format!("+{}", mods_short(c & 0x1F))),
        0x5200..=0x521F => (format!("TO {}", c & 0x1F), "git".into()),
        0x5220..=0x523F => (format!("MO {}", c & 0x1F), "basılı tut".into()),
        0x5240..=0x525F => (format!("DF {}", c & 0x1F), "varsayılan".into()),
        0x5260..=0x527F => (format!("TG {}", c & 0x1F), "aç/kapa".into()),
        0x5280..=0x529F => (format!("OSL {}", c & 0x1F), "tek sefer".into()),
        0x52A0..=0x52BF => (mods_short(c & 0x1F), "tek sefer".into()),
        0x52C0..=0x52DF => (format!("TT {}", c & 0x1F), "tut/aç".into()),
        0x52E0..=0x52FF => (format!("PDF {}", c & 0x1F), "kalıcı".into()),
        0x5700..=0x57FF => (format!("TD {}", c & 0xFF), "tap dance".into()),
        0x7700..=0x777F => (format!("M{}", c - 0x7700), "makro".into()),
        0x7E00 => ("OLED".into(), "aç/kapa".into()),
        0x7E01 => ("Sayfa".into(), "OLED".into()),
        _ => (format(c), String::new()),
    }
}

/// Tus seciciyi gezerken gosterilen aciklama
pub fn describe(c: u16) -> String {
    if let Some((short, long)) = special(c) {
        return format!("{short}  —  {long}");
    }
    let n = format(c);
    let d = match c {
        0x00 => "Hiçbir şey yapmaz".to_string(),
        0x01 => "Şeffaf: bir alttaki katmanın tuşunu kullanır".to_string(),
        0x4000..=0x4FFF => "LT: dokununca tuş, basılı tutunca katman".to_string(),
        0x2000..=0x3FFF => "Mod-Tap: dokununca tuş, basılı tutunca modifier".to_string(),
        0x5000..=0x51FF => "LM: katmanı açarken modifier'ı da basılı tutar".to_string(),
        0x5200..=0x521F => "TO: o katmana geç, diğerlerini kapat".to_string(),
        0x5220..=0x523F => "MO: basılı tuttuğun sürece o katman aktif".to_string(),
        0x5240..=0x525F => "DF: varsayılan katmanı değiştir (geçici)".to_string(),
        0x5260..=0x527F => "TG: katmanı aç/kapat".to_string(),
        0x5280..=0x529F => "OSL: sonraki tuşa kadar o katman aktif".to_string(),
        0x52A0..=0x52BF => "OSM: modifier bir sonraki tuş için basılı sayılır".to_string(),
        0x52C0..=0x52DF => "TT: basılı tut = MO, birkaç kez dokun = TG".to_string(),
        0x52E0..=0x52FF => "PDF: varsayılan katmanı kalıcı değiştir".to_string(),
        0x5700..=0x57FF => "Tap Dance (Diğer > Tap Dance'ten düzenlenir)".to_string(),
        0x7700..=0x777F => "Makro (Makrolar sekmesinden düzenlenir)".to_string(),
        0x7E00 => "OLED ekranı aç / kapat".to_string(),
        0x7E01 => "OLED ekranda bir sonraki sayfaya geç (firmware v1.5)".to_string(),
        _ => pretty(&n),
    };
    format!("{n}  —  {d}")
}

/// Tus secicide kapagin altinda gorunen kisa aciklama (None: describe metni kullanilir)
pub fn caption(c: u16) -> Option<String> {
    if special(c).is_some() || c <= 0x01 || c > 0xFF {
        return None;
    }
    let l = legend(c).0;
    let t = match c {
        0x1E..=0x27 => format!("{l} rakamı"),
        0x28 => "Onay / yeni satır".into(),
        0x29 => "İptal / çık".into(),
        0x2A => "Soldaki harfi siler".into(),
        0x2B => "Sonraki alana geçer".into(),
        0x2C => "Boşluk".into(),
        0x2D..=0x38 | 0x64 => "Noktalama / sembol".into(),
        0x39 => "Büyük harf kilidi".into(),
        0x3A..=0x45 | 0x68..=0x73 => format!("{l} işlev tuşu"),
        0x46 => "Ekran görüntüsü".into(),
        0x47 => "Kaydırma kilidi".into(),
        0x48 => "Duraklat".into(),
        0x49 => "Ekleme modu".into(),
        0x4A => "Satır başına git".into(),
        0x4B => "Sayfa yukarı".into(),
        0x4C => "Sağdaki harfi siler".into(),
        0x4D => "Satır sonuna git".into(),
        0x4E => "Sayfa aşağı".into(),
        0x4F => "Sağ ok".into(),
        0x50 => "Sol ok".into(),
        0x51 => "Aşağı ok".into(),
        0x52 => "Yukarı ok".into(),
        0x53 => "Sayı kilidi".into(),
        0x54..=0x63 | 0x67 | 0x85 => "Sayı tuş takımı".into(),
        0x65 => "Sağ tık menüsü".into(),
        0x66 | 0xA5 => "Bilgisayarı kapatır".into(),
        0xA6 => "Uyku modu".into(),
        0xA7 => "Uykudan uyandırır".into(),
        0x7F | 0xA8 => "Sesi kapat / aç".into(),
        0x80 | 0xA9 => "Sesi artır".into(),
        0x81 | 0xAA => "Sesi azalt".into(),
        0xAB => "Sonraki parça".into(),
        0xAC => "Önceki parça".into(),
        0xAD => "Müziği durdur".into(),
        0xAE => "Oynat / duraklat".into(),
        0xAF => "Medya oynatıcı".into(),
        0xB0 => "Diski çıkar".into(),
        0xB1 => "E-posta uygulaması".into(),
        0xB2 => "Hesap makinesi".into(),
        0xB3 => "Bilgisayarım".into(),
        0xB4..=0xBA => "Tarayıcı komutu".into(),
        0xBB => "İleri sar".into(),
        0xBC => "Geri sar".into(),
        0xBD => "Ekran parlaklığı artır".into(),
        0xBE => "Ekran parlaklığı azalt".into(),
        0xCD..=0xD0 => "Fare imlecini oynatır".into(),
        0xD1..=0xD8 => "Fare düğmesi".into(),
        0xD9..=0xDC => "Fare tekerleği".into(),
        0xDD..=0xDF => "Fare hızı".into(),
        0xE0..=0xE7 => format!("{l} (basılı tut)"),
        _ => format!("{l} tuşu"),
    };
    Some(t)
}

/// "Enter", "LShift", "A" ya da "KC_ENT" -> kod
pub fn by_name(s: &str) -> Option<u16> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    (4..=0xFFu16).find(|&c| format(c).starts_with("KC_") && legend(c).0.eq_ignore_ascii_case(s)).or_else(|| parse(s))
}
