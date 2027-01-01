//! v17 sayfalari. Butun olculer v17'nin CSS degerleridir (1920x1032).
use crate::paint::*;
use crate::{home, keycodes, led_index, pad, update, App, Cat, LAYERS};
use rmk_types::lighting::Lighting;
use eframe::egui::{self, pos2, vec2, Align2, Color32, Rect, Sense, Shape, Stroke, Ui};
use std::sync::atomic::Ordering;

const MODES: [&str; 8] = ["Kapalı", "Tek renk", "Tuş başına", "Nefes", "Gökkuşağı", "Renk döngüsü", "Basınca parla", "Yılan"];
/// favori renk siniri (8'li iki sira)
const MAX_PRESETS: usize = 16;
/// Efektin varsayilan hizi, cihaz olcegi (0-255). Ekranda: nefes/gokkusagi 19, dongu/basinca 12, yilan 5
fn default_speed(effect: usize) -> Option<u8> {
    let percent: u32 = match effect {
        3 | 4 => 19,
        5 | 6 => 12,
        7 => 5,
        _ => return None,
    };
    Some(((percent * 255 + 50) / 100) as u8)
}

const CATS: [(Cat, &str); 8] = [
    (Cat::Basic, "Basic"), (Cat::IsoJis, "ISO/JIS"), (Cat::Layers, "Layers"), (Cat::Quantum, "Quantum"),
    (Cat::Backlight, "Işık"), (Cat::Media, "App, Media, Mouse"), (Cat::User, "User"), (Cat::Macro, "Macro"),
];
/// v17 klavye gorunumu: (satir, x, y) - "ad:genislik:yukseklik"
const ROWS_KB: [(&str, f32, f32); 17] = [
    ("Esc|:1|F1|F2|F3|F4|:.5|F5|F6|F7|F8|:.5|F9|F10|F11|F12", 0.0, 0.0),
    ("`|1|2|3|4|5|6|7|8|9|0|-|=|Bksp:2", 0.0, 1.3),
    ("Tab:1.5|Q|W|E|R|T|Y|U|I|O|P|[|]|\\:1.5", 0.0, 2.3),
    ("Caps:1.75|A|S|D|F|G|H|J|K|L|;|'|Enter:2.25", 0.0, 3.3),
    ("LShift:2.25|Z|X|C|V|B|N|M|,|.|/|RShift:2.75", 0.0, 4.3),
    ("LCtrl:1.25|LWin:1.25|LAlt:1.25|Space:6.25|RAlt:1.25|RWin:1.25|Menu:1.25|RCtrl:1.25", 0.0, 5.3),
    ("PrtSc|ScrLk|Pause", 15.5, 0.0),
    ("Ins|Home|PgUp", 15.5, 1.3),
    ("Del|End|PgDn", 15.5, 2.3),
    (":1|Up", 15.5, 4.3),
    ("Left|Down|Right", 15.5, 5.3),
    ("NumLk|Num /|Num *|Num -", 19.0, 1.3),
    ("Num 7|Num 8|Num 9|Num +:1:2", 19.0, 2.3),
    ("Num 4|Num 5|Num 6", 19.0, 3.3),
    ("Num 1|Num 2|Num 3|Num Ent:1:2", 19.0, 4.3),
    ("Num 0:2|Num .", 19.0, 5.3),
    ("", 0.0, 0.0),
];

fn scroll(ui: &mut Ui, area: Rect, id: &str, add: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
    child.set_clip_rect(area.intersect(ui.clip_rect()));
    egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).max_height(area.height()).show(&mut child, add);
}

/// Segmentli secici (ust sekmeler, hedef secici). Secilirse indeks doner
fn segmented(ui: &Ui, id: &str, center_x: f32, y: f32, labels: &[&str], sel: usize, pad: (f32, f32), outer: (f32, f32), round: (f32, f32), t: Theme) -> Option<usize> {
    let widths: Vec<f32> = labels.iter().map(|l| width(ui, l, reg(14.0)) + 2.0 * pad.0).collect();
    let total: f32 = widths.iter().sum::<f32>() + 2.0 * (labels.len() - 1) as f32 + 2.0 * outer.0;
    let h = 19.0 + 2.0 * pad.1;
    let mut x = center_x - total / 2.0;
    ui.painter().rect_filled(rect(x, y, total, h + 2.0 * outer.0), round.0, t.seg);
    x += outer.0;
    let mut out = None;
    for (i, (l, w)) in labels.iter().zip(widths).enumerate() {
        if i == sel {
            ui.painter().rect_stroke(rect(x, y + outer.0, w, h), round.1, Stroke::new(1.0_f32, t.sel_line));
        }
        if button(ui, (id, i), rect(x, y + outer.0, w, h), round.1, if i == sel { t.sel } else { CLEAR }, l, reg(14.0), if i == sel { t.sel_text } else { t.text }) {
            out = Some(i);
        }
        x += w + outer.1;
    }
    out
}

/// Sola yasli liste satiri (katmanlar, kategoriler)
fn row(ui: &Ui, id: impl std::hash::Hash, r: Rect, round: f32, active: bool, label: &str, inset: f32, t: Theme) -> bool {
    let p = hit(ui, id, r);
    ui.painter().rect_filled(p.rect, round, brighten(if active { t.sel } else { CLEAR }, p.glow));
    if active {
        ui.painter().rect_stroke(p.rect, round, Stroke::new(1.0_f32, t.sel_line));
    }
    text(ui, p.rect.left_center() + vec2(inset, 0.0), Align2::LEFT_CENTER, label, reg(14.0 * p.scale), if active { t.sel_text } else { t.text });
    p.resp.clicked()
}

/// Sag ustten sola dogru yerlesen hap dugme; genisligini doner
pub(crate) fn pill(ui: &Ui, id: &str, right: f32, y: f32, label: &str, fillc: Color32, color: Color32, px: f32, h: f32) -> (bool, f32) {
    let w = width(ui, label, reg(14.0)) + 2.0 * px;
    (button(ui, id, rect(right - w, y, w, h), h / 2.0, fillc, label, reg(14.0), color), w)
}

impl App {
    pub fn draw(&mut self, ui: &mut Ui) {
        let t = theme(self.settings.light_theme);
        ui.painter().rect_filled(rect(0.0, 0.0, W, H), 0.0, t.bg);
        self.solid.clear();
        // tus testine giris / cikis gecisi
        self.test_k = self.tw_test.get(ui, if self.tab == 1 { 1.0 } else { 0.0 });
        if self.tab != home::HOME {
            self.header(ui, t);
        }
        match self.tab {
            0 => self.keys_tab(ui, t),
            1 => self.test_tab(ui, t),
            home::HOME => self.home_tab(ui, t),
            _ => self.settings_tab(ui, t),
        }
        self.enter_fade(ui, t);
        self.title_bar(ui, t);
        // siyah arka plana tiklama secimi birakir; panel ve kasa ici birakmaz
        if let Some(p) = self.bg_press.take() {
            if self.tab == 0 && !self.solid.iter().any(|r| r.contains(p)) {
                (self.sel, self.multi) = (None, 0);
                ui.ctx().request_repaint();
            }
        }
    }

    fn set_tab(&mut self, tab: usize) {
        if tab == 1 && self.tab != 1 {
            self.seen = [false; 18];
        }
        self.tab = tab;
    }

    pub(crate) fn set_theme(&mut self, light: bool) {
        self.settings.light_theme = light;
        self.settings.save();
    }

    fn header(&mut self, ui: &mut Ui, t: Theme) {
        let old = self.connected && self.old_firmware;
        if old {
            text(ui, pos2(28.0, 32.0), Align2::LEFT_CENTER, "Pad firmware'i eski: 1.3.0 UF2 yükle", reg(12.0), RED);
        }
        self.solid.push(rect(W / 2.0 - 230.0, 14.0, 460.0, 39.0));
        let sel = match self.tab {
            0 => self.menu,
            1 => 3,
            _ => 4,
        };
        if let Some(i) = segmented(ui, "tabs", W / 2.0, 14.0, &["Keymap", "Macros", "Lighting", "Tester", "Ayarlar"], sel, (18.0, 7.0), (3.0, 2.0), (11.0, 8.0), t) {
            match i {
                3 => self.set_tab(1),
                4 => self.set_tab(3),
                _ => (self.tab, self.menu) = (0, i),
            }
        }
        // baglanti durumu: tema simgesinin altinda, kucuk nokta + yazi
        let (state, dot) = if self.connected { ("Bağlı", GREEN) } else { ("Aranıyor…", RED) };
        // tema simgesinin tam ortasina hizalanir; tasarim alaninin disina tasabildigi icin kirpma pencereye acilir
        let screen = ui.ctx().screen_rect().size();
        let off = crate::titlebar::canvas_offset(screen);
        let center = screen.x - off.x - 276.0;
        let x = center - (width(ui, state, reg(12.0)) + 13.0) / 2.0;
        let clip = ui.clip_rect();
        ui.set_clip_rect(Rect::from_min_size(egui::Pos2::ZERO - off, screen));
        ui.painter().circle_filled(pos2(x + 3.5, 14.0), 3.5, dot);
        text(ui, pos2(x + 13.0, 14.0), Align2::LEFT_CENTER, state, reg(12.0), t.mute);
        ui.set_clip_rect(clip);
    }

    // ================= Tuslar sekmesi =================
    fn keys_tab(&mut self, ui: &mut Ui, t: Theme) {
        let q = self.tw_panel.get(ui, if self.menu == 1 || self.menu == 2 { 1.0 } else { 0.0 });
        let side = 1.0 - q;
        let side_on = !(self.menu == 1 || self.menu == 2);
        // pad kutusu: 28+100 sol bosluk, uc kolon "space-between"
        let k = self.test_k;
        let pad_min = pos2(W / 2.0 - 300.0 + 580.0 * q * (1.0 - k), 53.0 + (196.0 - 53.0) * k);
        if side > 0.01 {
            let mut l = layer(ui, rect(0.0, 64.0, W, H - 64.0), side * (1.0 - k));
            if !side_on {
                l.disable();
                l.set_opacity(side * (1.0 - k));
            }
            self.side_cards(&mut l, t);
            self.bottom_panel(&mut l, t);
        }
        self.pad(ui, pad_min, false);
        // kayan paneller
        let show_light = self.tw_light.get(ui, if self.menu == 2 { 1.0 } else { 0.0 });
        let show_macro = self.tw_macro.get(ui, if self.menu == 1 { 1.0 } else { 0.0 });
        if show_light > 0.01 {
            let x = 28.0 - 140.0 * (1.0 - show_light);
            let mut l = layer(ui, rect(0.0, 64.0, W, H - 64.0), show_light * (1.0 - k));
            self.light_panel(&mut l, t, x);
            let x = 1168.0 + 140.0 * (1.0 - show_light);
            let mut l = layer(ui, rect(0.0, 64.0, W, H - 64.0), show_light * (1.0 - k));
            self.slider_card(&mut l, t, x);
        }
        if show_macro > 0.01 {
            let x = 28.0 - 140.0 * (1.0 - show_macro);
            let mut l = layer(ui, rect(0.0, 64.0, W, H - 64.0), show_macro * (1.0 - k));
            self.macro_panel(&mut l, t, x);
        }
        if self.menu != 2 {
            self.preset_del = None;
            self.slider_shown = [f32::NAN; 2];
        }
    }

    fn side_cards(&mut self, ui: &mut Ui, t: Theme) {
        // katmanlar (240 genis, dikey ortali)
        let h = 10.0 + 31.0 + 4.0 * 43.0 + 6.0;
        let top = 64.0 + (568.0 - h) / 2.0;
        ui.painter().rect_filled(rect(28.0, top, 240.0, h), 18.0, t.panel);
        if ui.is_enabled() {
            self.solid.push(rect(28.0, top, 240.0, h));
        }
        text(ui, pos2(50.0, top + 26.0), Align2::LEFT_CENTER, "Katmanlar", reg(14.0), t.mute);
        for l in 0..LAYERS {
            let kind = if l == 0 {
                "Ana"
            } else {
                let n = crate::vial::rows() * crate::vial::cols();
                let keys = self.keymap.get(l * n..(l + 1) * n).unwrap_or(&[]);
                if keys.iter().all(|&k| k <= 1) { "Boş" } else if keys.iter().any(|k| (0x7700..0x7780).contains(k)) { "Makro" } else { "Katman" }
            };
            if row(ui, ("layer", l), rect(38.0, top + 45.0 + l as f32 * 43.0, 220.0, 39.0), 10.0, self.layer == l, &format!("{l}  {kind}"), 12.0, t) {
                self.layer = l;
            }
        }
        // secili tus
        let card = rect(W - 268.0, 64.0 + 154.0, 240.0, 260.0);
        crate::paint::glass(&ui.painter(), card, 18.0, t);
        if ui.is_enabled() {
            self.solid.push(card);
        }
        let x = card.left() + 22.0;
        let mut y = card.top() + 22.0;
        text(ui, pos2(x, y), Align2::LEFT_TOP, "Seçili tuş", reg(14.0), t.mute);
        y += 33.0;
        let turn = self.enc_dir.filter(|_| self.sel == Some(crate::layout::ENCODER));
        let name = match self.sel {
            Some(_) if turn.is_some() => keycodes::legend(self.encoder[self.layer][turn.unwrap_or(0)]).0.to_string(),
            Some(i) => Some(self.key_name(self.layer, i)).filter(|n| !n.is_empty()).unwrap_or_else(|| "Boş".to_string()),
            None => "—".to_string(),
        };
        let size = (40.0 * (196.0 / width(ui, &name, bold(40.0))).min(1.0)).max(16.0);
        let inherited = self.sel.filter(|&i| self.inherited(self.layer, i)).is_some();
        text(ui, pos2(x, y + 26.0), Align2::LEFT_CENTER, &name, bold(size), if inherited { t.mute.gamma_multiply(0.55) } else { t.text });
        if inherited {
            text(ui, pos2(x, y + 56.0), Align2::LEFT_CENTER, "Alt katmandan · salt okunur", reg(13.0), t.mute);
        }
        y += 67.0;
        let from = if inherited { 0 } else { self.layer };
        let sub = self.sel.map_or_else(String::new, |i| self.legend_at(from, i).1.to_string());
        let hold = sub.strip_prefix("tut: ").unwrap_or("yok");
        text(ui, pos2(x, y + 12.0), Align2::LEFT_CENTER, format!("Basılı tutunca: {hold}"), reg(14.0), t.text);
        y += 39.0;
        if !sub.is_empty() && !sub.starts_with("tut: ") {
            text(ui, pos2(x, y), Align2::LEFT_TOP, &sub, reg(14.0), t.mute);
            y += 24.0;
        }
        let g = ui.painter().layout("Atamak için aşağıdan bir tuş seç.".into(), reg(14.0), t.mute, 196.0);
        ui.painter().galley(pos2(x, y), g, t.mute);
    }

    fn bottom_panel(&mut self, ui: &mut Ui, t: Theme) {
        let panel = Rect::from_min_max(pos2(28.0, 632.0), pos2(W - 28.0, H - 16.0));
        crate::paint::glass(&ui.painter(), panel, 22.0, t);
        if ui.is_enabled() {
            self.solid.push(panel);
        }
        ui.painter().vline(panel.left() + 200.5, panel.y_range(), Stroke::new(1.0_f32, t.seg));
        let top = panel.center().y - (8.0 * 37.0 + 7.0 * 2.0) / 2.0;
        for (i, (c, n)) in CATS.iter().enumerate() {
            if row(ui, ("cat", i), rect(panel.left() + 12.0, top + i as f32 * 39.0, 176.0, 37.0), 9.0, self.cat == *c, n, 14.0, t) {
                self.cat = *c;
                self.hover.clear();
            }
        }
        let content = Rect::from_min_max(pos2(panel.left() + 201.0, panel.top()), panel.max);
        if self.cat == Cat::Basic {
            self.keyboard(ui, t, content);
        } else {
            self.key_grid(ui, t, content);
        }
    }

    /// Basic: v17 klavyesi (zoom 1.09), altinda diger tuslar
    fn keyboard(&mut self, ui: &mut Ui, t: Theme, area: Rect) {
        const Z: f32 = 1.09;
        let mut pick = None;
        scroll(ui, area, "kb", |ui| {
            let h = 6.3 * 54.0 * Z + 24.0;
            let (space, _) = ui.allocate_exact_size(vec2(area.width(), h), Sense::hover());
            let o = pos2(area.center().x - 1240.0 * Z / 2.0, space.top() + 12.0);
            let mut placed = std::collections::HashSet::new();
            for (keys, mut x, y) in ROWS_KB {
                for e in keys.split('|') {
                    let mut it = e.rsplitn(3, ':').collect::<Vec<_>>();
                    it.reverse();
                    let (n, w, h) = match it[..] {
                        [n] => (n, 1.0, 1.0),
                        [n, w] => (n, w.parse().unwrap_or(1.0), 1.0),
                        [n, w, h] => (n, w.parse().unwrap_or(1.0), h.parse().unwrap_or(1.0)),
                        _ => continue,
                    };
                    if !n.is_empty() {
                        let code = keycodes::by_name(n).unwrap_or(0);
                        placed.insert(code);
                        let r = Rect::from_min_size(o + vec2(x * 54.0, y * 54.0) * Z, vec2(w * 54.0 - 6.0, h * 54.0 - 8.0) * Z);
                        let p = hit(ui, ("kb", n), r);
                        ui.painter().rect_filled(p.rect.translate(vec2(0.0, 1.5)), 9.0 * Z, Color32::from_black_alpha(70));
                        ui.painter().rect_filled(p.rect, 9.0 * Z, brighten(t.cap, p.glow));
                        text(ui, p.rect.center(), Align2::CENTER_CENTER, n, reg(13.0 * Z * p.scale), t.text);
                        if p.resp.clicked() {
                            pick = Some(code);
                        }
                    }
                    x += w;
                }
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                ui.label(egui::RichText::new("Diğer tuşlar").color(t.mute));
            });
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                ui.add_space(24.0);
                for e in keycodes::basic() {
                    if placed.contains(&e.code) {
                        continue;
                    }
                    let (space, _) = ui.allocate_exact_size(vec2(58.0, 46.0), Sense::hover());
                    if button(ui, ("other", e.code), space, 9.0, t.cap, &keycodes::legend(e.code).0, reg(12.0), t.text) {
                        pick = Some(e.code);
                    }
                }
            });
            ui.add_space(12.0);
        });
        if let Some(c) = pick {
            self.assign(c);
        }
    }

    fn key_grid(&mut self, ui: &mut Ui, t: Theme, area: Rect) {
        // None: grup basligi
        let mut items: Vec<Option<(u16, String, String)>> = vec![];
        let mut heads: Vec<String> = vec![];
        if self.cat == Cat::User {
            let mut last = "";
            for a in &self.actions {
                if last != a.plugin {
                    items.push(None);
                    heads.push(a.plugin.clone());
                    last = &a.plugin;
                }
                items.push(Some((a.code, a.short.clone(), format!("{}  —  {} plugin'inin tuşu", a.name, a.plugin))));
            }
            if self.actions.is_empty() {
                items.push(None);
                heads.push("Plugin'ler kendi tuşlarını burada gösterir (plugin.toml içinde [[actions]])".into());
            }
        } else {
            let list = match self.cat {
                Cat::IsoJis => keycodes::iso_jis(),
                Cat::Layers => keycodes::layers(LAYERS),
                Cat::Quantum => keycodes::quantum(),
                Cat::Backlight => keycodes::backlight(),
                Cat::Media => keycodes::app_media_mouse(),
                _ => keycodes::macros(self.macro_text.len()),
            };
            for e in list {
                if crate::convert::to_via_keycode(crate::convert::from_via_keycode(e.code)) == e.code {
                    items.push(Some((e.code, keycodes::legend(e.code).0, keycodes::describe(e.code))));
                }
            }
        }
        let builder = matches!(self.cat, Cat::Layers | Cat::Quantum);
        let bottom = area.bottom() - 40.0 - if builder { 92.0 } else { 0.0 };
        let grid = Rect::from_min_max(area.min + vec2(24.0, 20.0), pos2(area.right() - 24.0, bottom));
        let (mut pick, mut hover) = (None, String::new());
        scroll(ui, grid, "grid", |ui| {
            let (mut x, mut y, mut head) = (0.0, 0.0, 0);
            let origin = ui.cursor().min;
            for item in &items {
                match item {
                    None => {
                        if x > 0.0 {
                            y += 62.0;
                            x = 0.0;
                        }
                        text(ui, origin + vec2(0.0, y + 10.0), Align2::LEFT_CENTER, &heads[head], reg(12.0), t.mute);
                        head += 1;
                        y += 26.0;
                    }
                    Some((code, name, desc)) => {
                        if x + 58.0 > grid.width() {
                            x = 0.0;
                            y += 62.0;
                        }
                        let p = hit(ui, ("grid", *code), Rect::from_min_size(origin + vec2(x, y), vec2(58.0, 54.0)));
                        ui.painter().rect_filled(p.rect, 10.0, brighten(t.cap, p.glow));
                        let mut job = egui::text::LayoutJob::simple(name.clone(), bold(12.0 * p.scale), t.text, p.rect.width() - 4.0);
                        job.halign = egui::Align::Center;
                        let g = ui.painter().layout_job(job);
                        ui.painter().with_clip_rect(p.rect.intersect(ui.clip_rect())).galley(pos2(p.rect.center().x, p.rect.center().y - g.size().y / 2.0), g, t.text);
                        if p.resp.hovered() {
                            hover = desc.clone();
                        }
                        if p.resp.clicked() {
                            pick = Some(*code);
                        }
                        x += 66.0;
                    }
                }
            }
            ui.allocate_exact_size(vec2(grid.width(), y + 58.0), Sense::hover());
        });
        if let Some(c) = pick {
            self.assign(c);
        }
        if builder {
            self.builder(ui, t, pos2(area.left() + 24.0, bottom + 6.0));
        }
        if !self.connected {
            hover = "Atama yapmak için pad'i bağla".into();
        }
        text(ui, pos2(area.left() + 24.0, area.bottom() - 30.0), Align2::LEFT_CENTER, hover, reg(14.0), t.mute);
    }

    fn builder(&mut self, ui: &mut Ui, t: Theme, at: egui::Pos2) {
        let (mut x, y) = (at.x, at.y + 18.0);
        x = text(ui, pos2(x, y), Align2::LEFT_CENTER, "Oluşturucu", reg(14.0), t.mute).right() + 14.0;
        for (i, n) in ["Ctrl", "Shift", "Alt", "Gui", "Sağ taraf"].iter().enumerate() {
            let w = width(ui, n, reg(14.0)) + 20.0;
            let p = hit(ui, ("mod", i), rect(x, y - 14.0, w, 28.0));
            ui.painter().circle_filled(pos2(p.rect.left() + 7.0, y), 7.0, if self.b_mods[i] { t.text } else { t.cap });
            text(ui, pos2(p.rect.left() + 20.0, y), Align2::LEFT_CENTER, n, reg(14.0), t.text);
            if p.resp.clicked() {
                self.b_mods[i] = !self.b_mods[i];
            }
            x += w + 14.0;
        }
        x = text(ui, pos2(x, y), Align2::LEFT_CENTER, "Tuş:", reg(14.0), t.text).right() + 14.0;
        input(ui, "bkey", rect(x, y - 18.0, 110.0, 36.0), &mut self.b_key, "KC_A", reg(14.0), t);
        x += 124.0;
        x = text(ui, pos2(x, y), Align2::LEFT_CENTER, "Katman:", reg(14.0), t.text).right() + 14.0;
        for l in 0..LAYERS {
            if button(ui, ("bl", l), rect(x, y - 15.0, 34.0, 30.0), 8.0, if self.b_layer == l { t.on } else { CLEAR }, &l.to_string(), reg(14.0), t.text) {
                self.b_layer = l;
            }
            x += 48.0;
        }
        let (mut x, y) = (at.x, at.y + 62.0);
        let b = &self.b_mods;
        let m = (b[0] as u16) | (b[1] as u16) << 1 | (b[2] as u16) << 2 | (b[3] as u16) << 3 | (b[4] as u16) << 4;
        let kc = keycodes::by_name(&self.b_key).filter(|k| *k <= 0xFF);
        let l = self.b_layer as u16;
        let has = m & 0xF != 0;
        let list = [
            ("Mod + Tuş", kc.filter(|_| has).map(|k| (m << 8) | k)),
            ("Mod-Tap", kc.filter(|_| has).map(|k| 0x2000 | (m << 8) | k)),
            ("LT (katman-tap)", kc.map(|k| 0x4000 | (l << 8) | k)),
            ("LM (katman+mod)", has.then_some(0x5000 | (l << 5) | m)),
            ("One-shot mod", has.then_some(0x52A0 | m)),
        ];
        let mut out = None;
        for (i, (n, code)) in list.into_iter().enumerate() {
            let w = width(ui, n, reg(14.0)) + 28.0;
            let ok = code.is_some() && self.connected;
            let color = if ok { t.text } else { t.text.gamma_multiply(0.4) };
            let face = if ok { t.seg } else { t.seg.gamma_multiply(0.4) };
            if button(ui, ("bb", i), rect(x, y - 17.0, w, 34.0), 9.0, face, n, reg(14.0), color) && ok {
                out = code;
            }
            x += w + 8.0;
        }
        x = text(ui, pos2(x + 14.0, y), Align2::LEFT_CENTER, "Any:", reg(14.0), t.text).right() + 8.0;
        input(ui, "any", rect(x, y - 18.0, 170.0, 36.0), &mut self.input, "LCTL(KC_C)", reg(14.0), t);
        x += 178.0;
        if button(ui, "apply", rect(x, y - 17.0, 84.0, 34.0), 9.0, t.text, "Uygula", bold(14.0), t.panel) {
            out = keycodes::parse(&self.input).or(out);
        }
        if let Some(c) = out {
            self.assign(c);
        }
    }

    fn save_panel(&mut self, ui: &mut Ui, t: Theme, panel: Rect) {
        let c = panel.center();
        text(ui, c - vec2(0.0, 80.0), Align2::CENTER_CENTER, "Save + Load", bold(22.0), t.text);
        let path = format!("Tuşlar, makrolar ve ışık: {}", crate::backup_path().display());
        text(ui, c - vec2(0.0, 40.0), Align2::CENTER_CENTER, path, reg(14.0), t.mute);
        let a = if self.connected { 1.0 } else { 0.4 };
        if button(ui, "save", rect(c.x - 215.0, c.y - 12.0, 200.0, 44.0), 22.0, t.text.gamma_multiply(a), "Dosyaya kaydet", bold(14.0), t.panel) && self.connected {
            self.save_backup();
        }
        if button(ui, "load", rect(c.x - 5.0, c.y - 12.0, 220.0, 44.0), 22.0, t.seg.gamma_multiply(a), "Dosyadan cihaza yükle", reg(14.0), t.text) && self.connected {
            self.load_backup();
        }
        if let Some(l) = self.log.last() {
            text(ui, c + vec2(0.0, 62.0), Align2::CENTER_CENTER, l, reg(14.0), t.mute);
        }
    }

    // ================= Isik =================
    /// Rengi secili hedefe (genel renk ya da secili tus) uygular
    fn pick_color(&mut self, rgb: [u8; 3]) {
        let Some(mut l) = self.edit_light() else { return };
        if self.wheel_key() {
            let selected = self.selection();
            if selected == 0 {
                return;
            }
            for i in (0..crate::layout::count()).filter(|i| selected >> i & 1 == 1) {
                if let Some(k) = l.keys.get_mut(led_index(i)) {
                    *k = rgb;
                }
            }
            l.effect = 2;
        } else {
            l.color = rgb;
            if matches!(l.effect, 0 | 4 | 5) {
                l.effect = 1;
            }
        }
        self.change_light(l);
    }

    /// Favori renkler: sol tik uygular, sag tik carpi gosterir, carpili daire silinir, + o anki rengi ekler.
    /// full: ustteki liste (renk + parlaklik + hiz), degilse carkin altindaki (renk + parlaklik).
    /// y: full ise alt kenar, degilse ust kenar. armed: bu karenin basinda silinmeyi bekleyen
    #[allow(clippy::too_many_arguments)]
    fn presets(&mut self, ui: &mut Ui, t: Theme, cx: f32, y: f32, current: [u8; 3], full: bool, armed: Option<usize>) {
        const D: f32 = 36.0;
        const STEP: f32 = 46.0;
        let list = if full { &self.settings.color_presets } else { &self.settings.swatches };
        let list = list.clone();
        let count = list.len();
        let cells = (count + 1).min(MAX_PRESETS);
        let rows = cells.div_ceil(8);
        let top = if full { y - rows as f32 * STEP } else { y };
        let base = if full { 0 } else { 100 };
        let (mut pick, mut remove, mut add) = (None, None, false);
        for i in 0..cells {
            let in_row = (cells - i / 8 * 8).min(8);
            let left = cx - (in_row as f32 * STEP - (STEP - D)) / 2.0;
            let r = rect(left + (i % 8) as f32 * STEP, top + (i / 8) as f32 * STEP, D, D);
            let p = hit(ui, ("preset", base + i), r);
            let c = p.rect.center();
            let radius = p.rect.width() / 2.0;
            if let Some(v) = list.get(i) {
                let channel = |n: usize| v.get(n).copied().unwrap_or(0);
                let (r, g, b, level, speed) = (channel(0), channel(1), channel(2), v.get(3).copied(), v.get(4).copied());
                let pct = |v: u8| (v as u32 * 100 + 127) / 255;
                let armed = armed == Some(base + i);
                if armed {
                    p.resp.clone().on_hover_text("Silmek için tekrar tıkla");
                } else if let Some(level) = level {
                    let mut tip = format!("Parlaklık {}", pct(level));
                    if let Some(speed) = speed {
                        tip += &format!(", hız {}", pct(speed));
                    }
                    p.resp.clone().on_hover_text(tip);
                }
                ui.painter().circle(c, radius, Color32::from_rgb(r, g, b), Stroke::new(2.0_f32, t.mute));
                if armed {
                    ui.painter().circle(c, radius, Color32::from_black_alpha(150), Stroke::new(2.0_f32, RED));
                    let k = radius * 0.38;
                    for d in [vec2(k, k), vec2(k, -k)] {
                        ui.painter().line_segment([c - d, c + d], Stroke::new(3.0_f32, Color32::WHITE));
                    }
                }
                // ilk sag tik carpiyi gosterir, carpili daireye bir tik daha siler
                if armed && (p.resp.clicked() || p.resp.secondary_clicked()) {
                    remove = Some(i);
                } else if p.resp.secondary_clicked() {
                    self.preset_del = Some(base + i);
                } else if p.resp.clicked() {
                    pick = Some(([r, g, b], level, speed));
                }
            } else {
                ui.painter().circle_filled(c, radius, brighten(t.seg, p.glow));
                text(ui, c, Align2::CENTER_CENTER, "+", bold(22.0 * p.scale), t.text);
                add = p.resp.clicked() && self.edit_light().is_some();
            }
        }
        if let Some((c, level, speed)) = pick {
            self.pick_color(c);
            if let Some(mut l) = self.edit_light() {
                l.brightness = level.unwrap_or(l.brightness);
                l.speed = speed.unwrap_or(l.speed);
                self.change_light(l);
            }
        }
        let new = self.edit_light().filter(|_| add).map(|l| {
            let mut entry = vec![current[0], current[1], current[2], l.brightness];
            if full {
                entry.push(l.speed);
            }
            entry
        });
        let list = if full { &mut self.settings.color_presets } else { &mut self.settings.swatches };
        let mut changed = false;
        if let Some(i) = remove {
            list.remove(i);
            changed = true;
        }
        if let Some(entry) = new.filter(|e| !list.contains(e)) {
            list.push(entry);
            changed = true;
        }
        if changed {
            self.settings.save();
        }
    }

    /// Ana / Layer 1-3 secici ve katman secenekleri
    fn layer_tabs(&mut self, ui: &mut Ui, t: Theme, x: f32) {
        let center = x + 556.0;
        if let Some(i) = segmented(ui, "lighttab", center, 98.0, &["Ana", "Layer 1", "Layer 2", "Layer 3"], self.layer, (26.0, 9.0), (4.0, 2.0), (13.0, 10.0), t) {
            self.layer = i;
        }
        let Some(n) = self.layer.checked_sub(1) else { return };
        let left = x + 500.0;
        let Some(layer) = self.layers.get(n).copied() else {
            let why = if self.connected { "Katman ışığı için pad'e 1.4.0 UF2 yükle" } else { "Cihaz bağlı değil" };
            text(ui, pos2(center, 158.0), Align2::CENTER_CENTER, why, reg(14.0), RED);
            return;
        };
        let mut new = layer;
        let label = if layer.enabled { "Bu katmanda farklı ışık: Açık" } else { "Bu katmanda farklı ışık: Kapalı (Ana ile aynı)" };
        if button(ui, "layeron", rect(left, 186.0, 380.0, 44.0), 22.0, if layer.enabled { t.on } else { t.seg }, label, reg(14.0), t.text) {
            new.enabled = !layer.enabled;
            // ilk acilista ana isiktan baslar
            if new.enabled && new.light == Lighting::DEFAULT {
                new.light = self.light.unwrap_or(Lighting::DEFAULT);
            }
        }
        let label = if layer.only_assigned { "Sadece dolu tuşları yak: Açık" } else { "Sadece dolu tuşları yak: Kapalı" };
        if button(ui, "onlyassigned", rect(left, 240.0, 380.0, 44.0), 22.0, if layer.only_assigned { t.on } else { t.seg }, label, reg(14.0), t.text) {
            new.only_assigned = !layer.only_assigned;
            if new.only_assigned && !new.enabled {
                new.enabled = true;
                if new.light == Lighting::DEFAULT {
                    new.light = self.light.unwrap_or(Lighting::DEFAULT);
                }
            }
        }
        text(ui, pos2(left, 308.0), Align2::LEFT_CENTER, format!("Pad Layer {} durumundayken bu ışığa geçer.", n + 1), reg(14.0), t.mute);
        if new != layer {
            self.layers[n] = new;
            self.touch(n + 1);
        }
    }

    fn light_panel(&mut self, ui: &mut Ui, t: Theme, x: f32) {
        let panel = rect(x, 80.0, 1112.0, 936.0);
        crate::paint::glass(&ui.painter(), panel, 26.0, t);
        self.solid.push(panel);
        self.layer_tabs(ui, t, x);
        let cx = x + 44.0 + 200.0;
        let h = 360.0 + 30.0 + 37.0 + 30.0 + 45.0;
        let mut y = panel.center().y - h / 2.0;
        // tus basina modda secim yoksa genel renk gosterilir
        let chain = self.sel.map(led_index);
        let per = self.wheel_key();
        let current = self.edit_light().map_or([0, 200, 255], |l| chain.filter(|_| per).map_or(l.color, |c| l.keys.get(c).copied().unwrap_or(l.color)));
        // herhangi bir tik silme onayini kapatir (carpili daireye tik ise siler)
        let armed = self.preset_del;
        if ui.input(|i| i.pointer.any_click()) {
            self.preset_del = None;
        }
        self.presets(ui, t, cx, y - 16.0, current, true, armed);
        let center = pos2(cx, y + 180.0);
        pad::wheel(ui, center, |h, s| {
            let c = egui::ecolor::Hsva::new(h, (s * 1.2).min(1.0), 1.0, 1.0).to_srgb();
            Color32::from_rgb(c[0], c[1], c[2])
        });
        // favori tiklandiysa isaretci ayni karede guncellensin
        let per = self.wheel_key();
        let current = self.edit_light().map_or([0, 200, 255], |l| chain.filter(|_| per).map_or(l.color, |c| l.keys.get(c).copied().unwrap_or(l.color)));
        let hsv = egui::ecolor::Hsva::from_srgb(current);
        let mark = center + egui::Vec2::angled(hsv.h * std::f32::consts::TAU) * (150.0 * hsv.s);
        ui.painter().circle_filled(mark, 14.0, Color32::from_black_alpha(90));
        ui.painter().circle(mark, 12.0, Color32::from_rgb(current[0], current[1], current[2]), Stroke::new(3.0_f32, Color32::WHITE));
        let r = ui.interact(rect(cx - 180.0, y, 360.0, 360.0), egui::Id::new("wheel"), Sense::click_and_drag());
        if let Some(p) = r.interact_pointer_pos() {
            let d = p - center;
            if r.is_pointer_button_down_on() || r.clicked() {
                let h = (d.angle() / std::f32::consts::TAU).rem_euclid(1.0);
                let rgb = egui::ecolor::Hsva::new(h, (d.length() / 150.0).min(1.0), 1.0, 1.0).to_srgb();
                self.pick_color(rgb);
            }
        }
        y += 390.0;
        let title = if self.edit_light().is_none() {
            "Cihaz bağlı değil".to_string()
        } else if self.wheel_key() && self.selection().count_ones() > 1 {
            format!("{} tuş seçili", self.selection().count_ones())
        } else if self.wheel_key() {
            match self.sel {
                Some(i) => Some(self.key_name(self.layer, i)).filter(|n| !n.is_empty()).map_or_else(|| "Boş tuş".to_string(), |n| format!("{n} tuşu")),
                None => "Tuş seçilmedi".to_string(),
            }
        } else {
            "Tüm cihaz".to_string()
        };
        text(ui, pos2(cx, y + 18.0), Align2::CENTER_CENTER, title, bold(28.0), t.text);
        y += 52.0;
        let current = self.edit_light().map_or([0, 200, 255], |l| chain.filter(|_| self.wheel_key()).map_or(l.color, |c| l.keys.get(c).copied().unwrap_or(l.color)));
        self.presets(ui, t, cx, y, current, false, armed);
        y += (self.settings.swatches.len() + 1).min(MAX_PRESETS).div_ceil(8) as f32 * 46.0 + 8.0;
        if self.wheel_key() && button(ui, "keyoff", rect(cx - 138.0, y + 53.0, 276.0, 45.0), 22.0, t.seg, "Seçili tuşların ışığını kapat", reg(14.0), t.text) {
            self.pick_color([0, 0, 0]);
        }
        if self.wheel_key() && button(ui, "applyall", rect(cx - 138.0, y, 276.0, 45.0), 22.0, t.seg, "Genel rengi tüm tuşlara uygula", reg(14.0), t.text) {
            if let Some(mut l) = self.edit_light() {
                l.keys = [l.color; rmk_types::lighting::LED_COUNT];
                l.effect = 2;
                self.change_light(l);
            }
        }
        // efektler
        let left = x + 44.0 + 400.0 + 56.0;
        let top = panel.center().y - (30.0 + 18.0 + 3.0 * 92.0 + 2.0 * 12.0) / 2.0;
        text(ui, pos2(left, top + 15.0), Align2::LEFT_CENTER, "Efekt", bold(22.0), t.text);
        for (i, n) in MODES.iter().enumerate() {
            let r = rect(left + (i % 4) as f32 * 147.0, top + 48.0 + (i / 4) as f32 * 104.0, 135.0, 92.0);
            let on = self.edit_light().is_some_and(|l| l.effect as usize == i);
            let p = hit(ui, ("mode", i), r);
            ui.painter().rect_filled(p.rect, 16.0, brighten(if on { t.sel } else { t.seg }, p.glow));
            if on {
                ui.painter().rect_stroke(p.rect.shrink(1.0), 15.0, Stroke::new(1.0_f32, t.sel_line));
            }
            swatch(ui, i, Rect::from_center_size(p.rect.center() - vec2(0.0, 13.0), vec2(70.0, 8.0) * p.scale));
            text(ui, p.rect.center() + vec2(0.0, 13.0), Align2::CENTER_CENTER, n, reg(14.0 * p.scale), if on { t.sel_text } else { t.text });
            if p.resp.clicked() {
                if let Some(mut l) = self.edit_light() {
                    l.effect = i as u8;
                    let saved = self.settings.effect_speed.get(&i.to_string()).copied();
                    l.speed = saved.or_else(|| default_speed(i)).unwrap_or(l.speed);
                    self.change_light(l);
                }
            }
        }
    }

    fn slider_card(&mut self, ui: &mut Ui, t: Theme, x: f32) {
        // kapali: ayar yok; tek renk ve tus basina: animasyon yok
        let effect = self.edit_light().map_or(4, |l| l.effect);
        if effect == 0 {
            self.slider_shown = [f32::NAN; 2];
            return;
        }
        let rows = if matches!(effect, 1 | 2) { 1 } else { 2 };
        if rows == 1 {
            self.slider_shown[1] = f32::NAN;
        }
        // basinca parla: hiz yerine parlama suresi (saga dogru uzar)
        let flash = effect == 6;
        let card = rect(x, 660.0, 624.0, 356.0);
        crate::paint::glass(&ui.painter(), card, 26.0, t);
        self.solid.push(card);
        let inner = card.shrink2(vec2(34.0, 24.0));
        let block = 26.0 + 24.0 + 18.0 + 34.0;
        let mut y = inner.center().y - (rows as f32 * block + (rows - 1) as f32 * 18.0) / 2.0;
        for (i, name) in ["Parlaklık", if flash { "Parlama süresi" } else { "Animasyon hızı" }].iter().take(rows).enumerate() {
            let flip = flash && i == 1;
            y += 26.0;
            // ekranda 0-100, cihazda 0-255
            let raw = self.edit_light().map_or(0, |l| if i == 0 { l.brightness } else { l.speed });
            let percent = (raw as u32 * 100 + 127) / 255;
            let target = if flip { 100 - percent } else { percent } as f32;
            let dt = ui.input(|i| i.stable_dt.min(0.05));
            let shown = &mut self.slider_shown[i];
            if shown.is_nan() || (target - *shown).abs() < 0.5 {
                *shown = target;
            } else {
                *shown += (target - *shown) * (1.0 - (-dt * 14.0).exp());
                ui.ctx().request_repaint();
            }
            let value = *shown;
            text(ui, pos2(inner.left(), y + 12.0), Align2::LEFT_CENTER, name, bold(18.0), t.text);
            let readout = if flip {
                // leds.rs: her 20 ms'de parlaklik 4 + hiz/16 azalir
                let seconds = 255u32.div_ceil(4 + raw as u32 / 16) as f32 * 0.02;
                format!("{seconds:.1} sn").replace('.', ",")
            } else {
                (value.round() as u32).to_string()
            };
            text(ui, pos2(inner.right(), y + 12.0), Align2::RIGHT_CENTER, readout, reg(14.0), t.mute);
            y += 42.0;
            let bar = rect(inner.left(), y, inner.width(), 34.0);
            ui.painter().rect_filled(bar, 12.0, t.seg);
            let w = bar.width() * value / 100.0;
            if w > 0.5 {
                // cubugun yuvarlak seklinde kirpilan dolgu
                ui.painter().with_clip_rect(rect(bar.left(), bar.top(), w, 34.0).intersect(ui.clip_rect())).rect_filled(bar, 12.0, t.primary);
            }
            let r = ui.interact(bar, egui::Id::new(("slider", i)), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
            if r.is_pointer_button_down_on() || r.clicked() {
                if let (Some(p), Some(mut l)) = (r.interact_pointer_pos(), self.edit_light()) {
                    let pct = (((p.x - bar.left()) / bar.width()).clamp(0.0, 1.0) * 100.0).round() as u32;
                    let v = ((if flip { 100 - pct } else { pct } * 255 + 50) / 100) as u8;
                    self.slider_shown[i] = pct as f32;
                    if i == 0 {
                        l.brightness = v;
                    } else {
                        l.speed = v;
                    }
                    self.change_light(l);
                }
            }
            // elle ayarlanan hiz o efekt icin hatirlanir
            if i == 1 && (r.drag_stopped() || r.clicked()) {
                if let Some(l) = self.edit_light() {
                    self.settings.effect_speed.insert(l.effect.to_string(), l.speed);
                    self.settings.save();
                }
            }
            y += 34.0 + 18.0;
        }
    }

    // ================= Makrolar =================
    fn macro_panel(&mut self, ui: &mut Ui, t: Theme, x: f32) {
        let panel = rect(x, 80.0, 1112.0, 936.0);
        crate::paint::glass(&ui.painter(), panel, 26.0, t);
        self.solid.push(panel);
        let inner = panel.shrink(36.0);
        let n = self.macro_text.len();
        let ok = self.connected && n > 0;
        let i = self.macro_sel.min(n.saturating_sub(1));
        // M0..Mn
        ui.painter().rect_filled(rect(inner.left(), inner.top(), inner.width(), 60.0), 14.0, t.seg);
        // sabit genislikte sekmeler; sigmayanlar fare tekerlegiyle yana kaydirilir
        const TAB: f32 = 82.0;
        let strip = rect(inner.left() + 4.0, inner.top() + 4.0, inner.width() - 8.0, 52.0);
        let max = (n as f32 * (TAB + 4.0) - 4.0 - strip.width()).max(0.0);
        if ui.rect_contains_pointer(rect(inner.left(), inner.top(), inner.width(), 70.0)) {
            let d = ui.input(|i| i.smooth_scroll_delta);
            self.macro_scroll -= d.x + d.y;
        }
        self.macro_scroll = self.macro_scroll.clamp(0.0, max);
        {
            let tabs = layer(ui, strip, ui.opacity());
            for k in 0..n {
                let r = rect(strip.left() + k as f32 * (TAB + 4.0) - self.macro_scroll, strip.top(), TAB, 52.0);
                if !r.intersects(strip) {
                    continue;
                }
                let p = hit(&tabs, ("m", k), r);
                tabs.painter().rect_filled(p.rect, 11.0, brighten(if k == i { t.sel } else { CLEAR }, p.glow));
                if k == i {
                    tabs.painter().rect_stroke(p.rect, 11.0, Stroke::new(1.0_f32, t.sel_line));
                }
                text(&tabs, p.rect.center() - vec2(0.0, 6.0), Align2::CENTER_CENTER, format!("M{k}"), bold(15.0 * p.scale), t.text);
                if !self.macro_text[k].trim().is_empty() {
                    tabs.painter().circle_filled(p.rect.center() + vec2(0.0, 13.0), 2.5, t.text);
                }
                if p.resp.clicked() {
                    self.macro_sel = k;
                }
            }
        }
        // konum cubugu (suruklenebilir)
        if max > 0.0 {
            let track = rect(inner.left(), inner.top() + 66.0, inner.width(), 5.0);
            let thumb_w = track.width() * strip.width() / (strip.width() + max);
            let r = ui.interact(track.expand2(vec2(0.0, 5.0)), egui::Id::new("mbar"), Sense::click_and_drag());
            if r.is_pointer_button_down_on() {
                if let Some(p) = r.interact_pointer_pos() {
                    self.macro_scroll = ((p.x - track.left() - thumb_w / 2.0) / (track.width() - thumb_w)).clamp(0.0, 1.0) * max;
                }
            }
            let x = track.left() + (track.width() - thumb_w) * self.macro_scroll / max;
            ui.painter().rect_filled(track, 2.5, t.seg);
            ui.painter().rect_filled(rect(x, track.top(), thumb_w, 5.0), 2.5, t.mute);
        }
        let mut y = inner.top() + 82.0;
        let title = if n == 0 { "Makrolar".to_string() } else { format!("M{i}") };
        let r = text(ui, pos2(inner.left(), y + 17.0), Align2::LEFT_CENTER, title, bold(26.0), t.text);
        let dirty = self.macro_text != self.macro_saved;
        let status = match (&self.macro_err, ok, dirty) {
            (Some(e), _, _) => e.as_str(),
            (_, false, _) => "",
            (_, _, true) => "Cihaza yazılmamış değişiklik var",
            _ => "Cihazla aynı",
        };
        text(ui, pos2(r.right() + 14.0, y + 20.0), Align2::LEFT_CENTER, status, reg(14.0), if self.macro_err.is_some() { RED } else { t.mute });
        let label = if self.macro_raw { "Adımlara dön" } else { "Metin olarak düzenle" };
        if button(ui, "mraw", rect(inner.right() - 210.0, y, 210.0, 40.0), 20.0, if self.macro_raw { t.on } else { t.seg }, label, reg(14.0), t.text) {
            self.macro_raw = !self.macro_raw;
        }
        y += 56.0;
        // adimlar
        let actions_y = inner.bottom() - 44.0;
        let adds_y = actions_y - 22.0 - 48.0;
        let area = Rect::from_min_max(pos2(inner.left(), y), pos2(inner.right(), adds_y - 22.0));
        ui.painter().rect_filled(area, 18.0, t.bg);
        if self.macro_raw {
            self.macro_editor(ui, t, area, adds_y, i, ok);
            self.macro_actions(ui, t, inner, actions_y, i, ok);
            return;
        }
        let mut lines: Vec<String> = self.macro_text.get(i).map(|s| s.lines().map(str::to_string).collect()).unwrap_or_default();
        let before = lines.clone();
        let mut op: Option<(usize, i32)> = None;
        if lines.is_empty() {
            let msg = if ok { "Bu makro boş. Aşağıdan ilk adımı ekle." } else { "Makro okunamadı: cihaz bağlı mı?" };
            text(ui, area.min + vec2(20.0, 28.0), Align2::LEFT_CENTER, msg, reg(14.0), t.mute);
        }
        let grid = area.shrink(20.0);
        const CARD_H: f32 = 82.0;
        let width_of = |line: &str| if line.split(' ').next() == Some("text") { 240.0 } else { 160.0 };
        // kartlarin siradaki yerleri (satir dolunca alta gecer)
        let layout = |widths: &[f32]| -> Vec<egui::Vec2> {
            let (mut x, mut y) = (0.0, 0.0);
            widths
                .iter()
                .map(|&w| {
                    if x > 0.0 && x + w > grid.width() {
                        x = 0.0;
                        y += 100.0;
                    }
                    let at = vec2(x, y);
                    x += w + 14.0;
                    at
                })
                .collect()
        };
        let (down, pointer, dt) = ui.input(|i| (i.pointer.primary_down(), i.pointer.latest_pos(), i.stable_dt.min(0.05)));
        if self.step_drag.is_some_and(|(m, k, _)| !down || m != i || k >= lines.len()) {
            self.step_drag = None;
        }
        scroll(ui, grid, "steps", |ui| {
            let origin = ui.cursor().min;
            // suruklenen kart siyah cercevenin disina cikamaz
            let mut floating = None;
            if let (Some((m, mut k, grab)), Some(p)) = (self.step_drag, pointer) {
                let size = vec2(width_of(&lines[k]), CARD_H);
                let min = pos2((p.x - grab.x).clamp(area.left(), area.right() - size.x), (p.y - grab.y).clamp(area.top(), area.bottom() - size.y));
                let center = min + size / 2.0 - origin.to_vec2();
                // kart hangi siraya birakilirsa merkeze en yakin duruyorsa oraya gecer
                let mut others: Vec<f32> = lines.iter().map(|l| width_of(l)).collect();
                others.remove(k);
                let target = (0..lines.len())
                    .map(|j| {
                        let mut widths = others.clone();
                        widths.insert(j, size.x);
                        let at = layout(&widths)[j] + size / 2.0;
                        (j, (at - center.to_vec2()).length_sq())
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map_or(k, |x| x.0);
                if target != k {
                    let line = lines.remove(k);
                    lines.insert(target, line);
                    if k < self.step_pos.1.len() && target < self.step_pos.1.len() {
                        let at = self.step_pos.1.remove(k);
                        self.step_pos.1.insert(target, at);
                    }
                    k = target;
                    self.step_drag = Some((m, k, grab));
                }
                // cercevenin ust/alt kenarina gelince liste kayar
                if min.y + size.y >= area.bottom() - 8.0 {
                    ui.scroll_with_delta(vec2(0.0, -600.0 * dt));
                } else if min.y <= area.top() + 8.0 {
                    ui.scroll_with_delta(vec2(0.0, 600.0 * dt));
                }
                floating = Some((k, Rect::from_min_size(min, size)));
                ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                ui.ctx().request_repaint();
            }
            let widths: Vec<f32> = lines.iter().map(|l| width_of(l)).collect();
            let slots = layout(&widths);
            if self.step_pos.0 != i || self.step_pos.1.len() != slots.len() {
                self.step_pos = (i, slots.clone());
            }
            let ease = 1.0 - (-dt * 18.0).exp();
            for (k, line) in lines.iter_mut().enumerate() {
                let (cmd, arg) = line.split_once(' ').unwrap_or((line.as_str(), ""));
                let (cmd, arg) = (cmd.to_string(), arg.to_string());
                let name = match cmd.as_str() {
                    "tap" => "Bas-bırak",
                    "down" => "Basılı tut",
                    "up" => "Bırak",
                    "delay" => "Bekle, ms",
                    "text" => "Metin yaz",
                    _ => "Ham veri",
                };
                let w = widths[k];
                // tus adlari okunakli gosterilir ("Enter"), vial metninde KC_ENT olarak saklanir
                let is_key = matches!(cmd.as_str(), "tap" | "down" | "up");
                let readable = match keycodes::parse(&arg) {
                    Some(c) if is_key => keycodes::legend(c).0,
                    _ => arg.clone(),
                };
                if let Some((_, card)) = floating.filter(|f| f.0 == k) {
                    // bos kalan yer; kartin kendisi en ustte sonradan cizilir
                    let hole = Rect::from_min_size(origin + slots[k], vec2(w, CARD_H));
                    ui.painter().rect_stroke(hole, 14.0, Stroke::new(1.5_f32, t.mute));
                    self.step_pos.1[k] = card.min - origin;
                    continue;
                }
                let gap = slots[k] - self.step_pos.1[k];
                if gap.length() > 0.5 {
                    self.step_pos.1[k] += gap * ease;
                    ui.ctx().request_repaint();
                } else {
                    self.step_pos.1[k] = slots[k];
                }
                let card = Rect::from_min_size(origin + self.step_pos.1[k], vec2(w, CARD_H));
                // once kartin kendisi: ustundeki dugmeler ve kutu onceligi alir
                let body = ui.interact(card, egui::Id::new(("stepcard", i, k)), Sense::drag()).on_hover_cursor(egui::CursorIcon::Grab);
                let mut grabbed = body.drag_started();
                ui.painter().rect_filled(card.translate(vec2(0.0, 3.0)), 14.0, Color32::from_black_alpha(89));
                ui.painter().rect_filled(card, 14.0, t.cap);
                text(ui, card.min + vec2(10.0, 22.0), Align2::LEFT_CENTER, name, reg(12.0), t.mute);
                for (b, (sym, d)) in [("‹", -1), ("›", 1), ("×", 0)].iter().enumerate() {
                    let r = rect(card.right() - 80.0 + b as f32 * 24.0, card.top() + 10.0, 22.0, 24.0);
                    if button(ui, ("step", k, b), r, 6.0, CLEAR, sym, reg(16.0), t.text) {
                        op = Some((k, *d));
                    }
                }
                let id = egui::Id::new(("arg", i, k));
                let editing = ui.memory(|m| m.has_focus(id));
                // yazarken kutudaki metin oldugu gibi korunur ("Enter" yazarken "E" tusa donusmesin)
                let buf = id.with("buf");
                let typed: Option<String> = if editing { ui.data(|d| d.get_temp(buf)) } else { None };
                let mut value = typed.unwrap_or(readable);
                let r = rect(card.left() + 10.0, card.top() + 40.0, w - 20.0, 34.0);
                let hint = if cmd == "text" { "Yazılacak metin" } else { "" };
                let changed = input(ui, ("arg", i, k), r, &mut value, hint, bold(15.0), t).changed();
                ui.data_mut(|d| d.insert_temp(buf, value.clone()));
                if changed {
                    let stored = match keycodes::by_name(&value) {
                        Some(c) if is_key => keycodes::format(c),
                        _ => value,
                    };
                    *line = format!("{cmd} {stored}");
                }
                // yazilmiyorken kutudan da tutulabilir; tiklayinca yazmaya gecer
                if !editing {
                    let cover = ui.interact(r, egui::Id::new(("cover", i, k)), Sense::click_and_drag()).on_hover_cursor(egui::CursorIcon::Grab);
                    if cover.clicked() {
                        ui.memory_mut(|m| m.request_focus(id));
                    }
                    grabbed |= cover.drag_started();
                }
                if grabbed && ok {
                    if let Some(p) = ui.input(|i| i.pointer.press_origin()) {
                        self.step_drag = Some((i, k, p - card.min));
                        ui.memory_mut(|m| m.surrender_focus(id));
                        ui.ctx().request_repaint();
                    }
                }
            }
            let bottom = slots.last().map_or(0.0, |s| s.y);
            ui.allocate_exact_size(vec2(grid.width(), bottom + 90.0), Sense::hover());
        });
        // tutulan kart: her seyin ustunde, hafif buyumus
        if let (Some((_, k, grab)), Some(p)) = (self.step_drag, pointer) {
            if let Some(line) = lines.get(k) {
                let (cmd, arg) = line.split_once(' ').unwrap_or((line.as_str(), ""));
                let name = match cmd {
                    "tap" => "Bas-bırak",
                    "down" => "Basılı tut",
                    "up" => "Bırak",
                    "delay" => "Bekle, ms",
                    "text" => "Metin yaz",
                    _ => "Ham veri",
                };
                let value = match keycodes::parse(arg) {
                    Some(c) if matches!(cmd, "tap" | "down" | "up") => keycodes::legend(c).0,
                    _ => arg.to_string(),
                };
                let size = vec2(width_of(line), CARD_H);
                let min = pos2((p.x - grab.x).clamp(area.left(), area.right() - size.x), (p.y - grab.y).clamp(area.top(), area.bottom() - size.y));
                let card = Rect::from_min_size(min, size);
                let big = card.expand(3.0).intersect(area);
                let painter = ui.painter().with_clip_rect(area.intersect(ui.clip_rect()));
                painter.rect_filled(big.translate(vec2(0.0, 8.0)), 16.0, Color32::from_black_alpha(120));
                painter.rect_filled(big, 16.0, brighten(t.cap, 0.4));
                painter.text(card.min + vec2(10.0, 22.0), Align2::LEFT_CENTER, name, reg(12.0), t.mute);
                let field = rect(card.left() + 10.0, card.top() + 40.0, size.x - 20.0, 34.0);
                painter.rect_filled(field, 9.0, t.seg);
                painter.with_clip_rect(field.intersect(painter.clip_rect())).text(field.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, value, bold(15.0), t.text);
            }
        }
        if let Some((k, d)) = op {
            if d == 0 {
                lines.remove(k);
                if k < self.step_pos.1.len() {
                    self.step_pos.1.remove(k);
                }
            } else if let Some(j) = k.checked_add_signed(d as isize).filter(|j| *j < lines.len()) {
                lines.swap(k, j);
                if k.max(j) < self.step_pos.1.len() {
                    self.step_pos.1.swap(k, j);
                }
            }
        }
        let w = (inner.width() - 4.0 * 8.0) / 5.0;
        for (k, (label, tpl)) in [("+ Bas-bırak", "tap KC_ENT"), ("+ Basılı tut", "down KC_LSFT"), ("+ Bırak", "up KC_LSFT"), ("+ Bekle, ms", "delay 50"), ("+ Metin yaz", "text ")].iter().enumerate() {
            let r = rect(inner.left() + k as f32 * (w + 8.0), adds_y, w, 48.0);
            if button(ui, ("add", k), r, 12.0, t.seg, label, reg(14.0), t.text) && ok {
                lines.push(tpl.to_string());
            }
        }
        if ok && lines != before {
            self.macro_text[i] = lines.join("\n");
            self.macro_err = None;
        }
        self.macro_actions(ui, t, inner, actions_y, i, ok);
    }

    /// Makroyu satir satir ham metin olarak duzenler
    fn macro_editor(&mut self, ui: &mut Ui, t: Theme, area: Rect, help_y: f32, i: usize, ok: bool) {
        if !ok {
            text(ui, area.min + vec2(20.0, 28.0), Align2::LEFT_CENTER, "Makro okunamadı: cihaz bağlı mı?", reg(14.0), t.mute);
            return;
        }
        let inside = area.shrink(16.0);
        let mut changed = false;
        let value = &mut self.macro_text[i];
        scroll(ui, inside, "raw", |ui| {
            let edit = egui::TextEdit::multiline(value)
                .id(egui::Id::new(("rawmacro", i)))
                .frame(false)
                .font(egui::FontId::monospace(18.0))
                .text_color(t.text)
                .hint_text(egui::RichText::new("down KC_LCTL\ntap KC_C\nup KC_LCTL").color(t.mute))
                .desired_width(inside.width() - 12.0)
                .desired_rows(20);
            changed = ui.add(edit).changed();
        });
        if changed {
            self.macro_err = None;
        }
        text(ui, pos2(area.left(), help_y + 12.0), Align2::LEFT_CENTER, "Her satıra bir adım:  tap KC_ENT  ·  down KC_LSFT  ·  up KC_LSFT  ·  delay 50  ·  text merhaba", reg(14.0), t.mute);
        if let Err(e) = crate::vial::parse_macro_text(&self.macro_text[i]) {
            text(ui, pos2(area.left(), help_y + 38.0), Align2::LEFT_CENTER, format!("{e:#}"), reg(14.0), RED);
        }
    }

    fn macro_actions(&mut self, ui: &mut Ui, t: Theme, inner: Rect, actions_y: f32, i: usize, ok: bool) {
        let dirty = self.macro_text != self.macro_saved;
        if button(ui, "massign", rect(inner.left(), actions_y, 150.0, 44.0), 22.0, t.seg, "Seçili tuşa ata", reg(14.0), t.text) && ok {
            self.assign(0x7700 + i as u16);
        }
        let write = if ok && dirty { 1.0 } else { 0.4 };
        if button(ui, "write", rect(inner.right() - 140.0, actions_y, 140.0, 44.0), 22.0, t.primary.gamma_multiply(write), "Cihaza yaz", bold(14.0), t.on_primary) && ok {
            self.write_macros();
        }
        if button(ui, "reread", rect(inner.right() - 350.0, actions_y, 200.0, 44.0), 22.0, t.seg, "Cihazdan yeniden oku", reg(14.0), t.text) {
            self.macro_err = None;
            self.macro_text = self.macro_saved.clone();
            let _ = self.cmd.send(crate::device::Cmd::ReadAll);
        }
    }

    // ================= Tus testi =================
    fn test_tab(&mut self, ui: &mut Ui, t: Theme) {
        let c = W / 2.0;
        let k = self.test_k;
        // pad, keymap'teki yerinden test konumuna kayar; yazilar belirir
        let from = if self.menu == 1 || self.menu == 2 { 580.0 } else { 0.0 };
        let pad_min = pos2(c - 300.0 + from * (1.0 - k), 53.0 + (196.0 - 53.0) * k);
        let full = ui.opacity();
        ui.set_opacity(full * k);
        text(ui, pos2(c, 116.0), Align2::CENTER_CENTER, "Tuş testi", bold(24.0), t.text);
        text(ui, pos2(c, 154.0), Align2::CENTER_CENTER, "Parlayan tuş şu an basılı, kehribar yazı daha önce basıldı.", reg(14.0), t.mute);
        let warn = if !self.connected {
            "Cihaz bağlı değil."
        } else if self.old_firmware {
            "Pad firmware'i eski: tuşlar bilgisayara gitmeye devam eder. 1.3.0 UF2 yükle."
        } else {
            ""
        };
        let (status, color) = match &self.lock {
            _ if !warn.is_empty() => (warn.to_string(), RED),
            _ if !self.test_lock => ("Keymap açık: bastığın tuşlar bilgisayara gider.".to_string(), t.mute),
            Some(Ok(())) => ("Keymap kilitli: pad bilgisayara tuş göndermiyor.".to_string(), GREEN),
            Some(Err(e)) => (format!("Keymap kilitlenemedi: {e}"), RED),
            None if self.test_lock => ("Keymap kilitleniyor…".to_string(), t.mute),
            None => ("Keymap açık: bastığın tuşlar bilgisayara gider.".to_string(), t.mute),
        };
        text(ui, pos2(c, 180.0), Align2::CENTER_CENTER, status, reg(14.0), color);
        ui.set_opacity(full);
        self.pad(ui, pad_min, true);
        ui.set_opacity(full * k);
        let pressed: Vec<String> = (0..crate::layout::count()).filter(|&i| self.pressed(i)).map(|i| self.key_name(self.layer, i)).collect();
        let pressed = if pressed.is_empty() { "-".to_string() } else { pressed.join(", ") };
        text(ui, pos2(c, 808.0), Align2::CENTER_CENTER, format!("Basılı: {pressed}"), reg(14.0), t.mute);
        let can = self.connected && !self.old_firmware;
        let (label, fill, color) = if self.test_lock { ("Kilidi aç", t.text, t.panel) } else { ("Keymap'i kilitle", t.seg, t.text) };
        let fade = if can { 1.0 } else { 0.4 };
        if button(ui, "lock", rect(c - 175.0, 836.0, 200.0, 41.0), 20.0, fill.gamma_multiply(fade), label, reg(14.0), color) && can {
            self.test_lock = !self.test_lock;
            // test_sent silinmez: kilit acilirken TestMode(false) bunun uzerinden gonderilir
            self.lock = None;
        }
        if button(ui, "reset", rect(c + 35.0, 836.0, 140.0, 41.0), 20.0, t.seg, "Sıfırla", reg(14.0), t.text) {
            self.seen = [false; 18];
        }
        ui.set_opacity(full);
    }

    // ================= Pluginler =================
    fn plugins_section(&mut self, ui: &mut Ui, t: Theme, w: f32) {
        let (head, _) = ui.allocate_exact_size(vec2(w, 41.0), Sense::hover());
        text(ui, head.left_center(), Align2::LEFT_CENTER, "Pluginler", bold(18.0), t.text);
        let (folder, fw) = pill(ui, "folder", head.right(), head.top(), "Klasörü aç", t.seg, t.text, 20.0, 41.0);
        let (reload, _) = pill(ui, "reload", head.right() - fw - 10.0, head.top(), "Yeniden yükle", t.seg, t.text, 20.0, 41.0);
        if folder {
            self.plugins.open_dir();
        }
        if reload {
            self.reload_plugins();
        }
        ui.label(egui::RichText::new(format!("Klasör: {}", self.plugins.dir.display())).size(13.0).color(t.mute));
        let mut toggle = None;
        ui.scope(|ui| {
            let fw = crate::device::FIRMWARE.load(std::sync::atomic::Ordering::SeqCst);
            if fw > 0 && fw < crate::device::USER_KEY_FW {
                ui.colored_label(RED, "Plugin tuşları için pad'e 1.6.0 UF2 yükle.");
            }
            if let Some(e) = &self.plugins.last_error {
                ui.colored_label(RED, e);
            }
            if self.plugins.plugins.is_empty() {
                ui.label(egui::RichText::new("Plugin yok. Klasörü aç, içine plugin'i koy ve Yeniden yükle'ye bas.").color(t.mute));
            }
            for (n, p) in self.plugins.plugins.iter().enumerate() {
                let on = !self.plugins.disabled.contains(&p.name);
                egui::Frame::none().fill(t.panel).rounding(14.0).show(ui, |ui| {
                    ui.set_width(w);
                    let (head, _) = ui.allocate_exact_size(vec2(w, 70.0), Sense::hover());
                    let pr = hit(ui, ("plug", n), head);
                    let r = pr.rect;
                    text(ui, pos2(r.left() + 20.0, r.top() + 25.0), Align2::LEFT_CENTER, &p.name, bold(16.0), t.text);
                    text(ui, pos2(r.left() + 20.0, r.top() + 48.0), Align2::LEFT_CENTER, &p.description, reg(14.0), t.mute);
                    switch(ui, pos2(r.right() - 66.0, r.center().y - 13.0), on, t);
                    if pr.resp.clicked() {
                        toggle = Some((p.name.clone(), !on));
                    }
                    let error = p.error();
                    if p.hotkeys.is_empty() && p.settings.is_empty() && error.is_none() {
                        return;
                    }
                    ui.spacing_mut().item_spacing.y = 8.0;
                    let line = |ui: &mut Ui, color: Color32, s: String| {
                        ui.horizontal(|ui| {
                            ui.add_space(20.0);
                            ui.label(egui::RichText::new(s).size(13.0).color(color));
                        });
                    };
                    for h in &p.hotkeys {
                        match &h.error {
                            None => line(ui, GREEN, format!("● {}", h.label)),
                            Some(e) => line(ui, RED, format!("● {}: {e}", h.label)),
                        }
                    }
                    for def in &p.settings {
                        let Some(value) = p.get_setting(&def.key) else { continue };
                        let label = def.label.clone().unwrap_or_else(|| def.key.clone());
                        let (row, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
                        text(ui, pos2(row.left() + 20.0, row.center().y), Align2::LEFT_CENTER, label, reg(14.0), t.text);
                        let field = rect(row.right() - 300.0, row.top(), 280.0, 36.0);
                        use crate::plugins::SettingValue as V;
                        match value {
                            V::Str(mut v) => {
                                if input(ui, ("set", n, &def.key), field, &mut v, "", reg(14.0), t).changed() {
                                    p.set_setting(&def.key, V::Str(v));
                                }
                            }
                            V::Num(v) => {
                                // yazarken "1." gibi ara degerler bozulmasin
                                let id = egui::Id::new(("set", n, &def.key));
                                let buf = id.with("buf");
                                let mut s: String = ui.data(|d| d.get_temp(buf)).filter(|_| ui.memory(|m| m.has_focus(id))).unwrap_or_else(|| v.to_string());
                                if input(ui, ("set", n, &def.key), field, &mut s, "", reg(14.0), t).changed() {
                                    if let Ok(v) = s.replace(',', ".").parse() {
                                        p.set_setting(&def.key, V::Num(v));
                                    }
                                }
                                ui.data_mut(|d| d.insert_temp(buf, s));
                            }
                            V::Bool(v) => {
                                let at = pos2(row.right() - 66.0, row.center().y - 13.0);
                                let pr = hit(ui, ("set", n, &def.key), Rect::from_min_size(at, vec2(46.0, 26.0)));
                                switch(ui, pr.rect.min, v, t);
                                if pr.resp.clicked() {
                                    p.set_setting(&def.key, V::Bool(!v));
                                }
                            }
                        }
                    }
                    if let Some(e) = error {
                        line(ui, RED, e);
                    }
                    ui.add_space(8.0);
                });
            }
            ui.label(egui::RichText::new("Plugin tuşlarını Keymap sekmesindeki User kategorisinden ata.").color(t.mute));
        });
        if let Some((name, on)) = toggle {
            self.toggle_plugin(name, on);
        }
    }

    // ================= Ayarlar =================
    fn settings_tab(&mut self, ui: &mut Ui, t: Theme) {
        // ikiye bolunmus: solda ayarlar, sagda pluginler (ayri kaydirilir)
        let w = 720.0;
        let (x, right) = (W / 2.0 - w - 50.0, W / 2.0 + 50.0);
        ui.painter().vline(W / 2.0, 90.0..=(H - 26.0), Stroke::new(1.0_f32, t.seg));
        scroll(ui, Rect::from_min_max(pos2(x, 64.0), pos2(x + w + 14.0, H)), "settings", |ui| {
            ui.spacing_mut().item_spacing.y = 14.0;
            ui.add_space(26.0);
            let line = |ui: &mut Ui, h: f32| ui.allocate_exact_size(vec2(w, h), Sense::hover()).0;
            let r = line(ui, 34.0);
            text(ui, r.left_center(), Align2::LEFT_CENTER, "Ayarlar", bold(24.0), t.text);
            let r = line(ui, 55.0);
            for (i, (light, n)) in [(false, "Antrasit (koyu)"), (true, "Gri (açık)")].iter().enumerate() {
                let b = rect(r.left() + i as f32 * 365.0, r.top(), 355.0, 55.0);
                if button(ui, ("th", i), b, 14.0, if self.settings.light_theme == *light { t.on } else { t.seg }, n, reg(14.0), t.text) {
                    self.set_theme(*light);
                }
            }
            let r = line(ui, 32.0);
            text(ui, r.left_bottom() - vec2(0.0, 10.0), Align2::LEFT_CENTER, "Logo", bold(18.0), t.text);
            let r = line(ui, 150.0);
            self.logo_row(ui, t, r);
            let tray_hint = if self.tray.is_some() { "Pencere kapansa da uygulama açık kalır" } else { "Tepsi ikonu oluşturulamadı; pencere kapatılınca uygulama kapanır" };
            let opts = [
                ("Ayrıntılı süre logları", "Her http isteğini kaydeder", self.settings.debug_log),
                ("Windows ile birlikte başlat", "Sistem tepsisinde gizli açılır", self.autostart),
                ("Kapatınca tepside çalışsın", tray_hint, self.settings.close_to_tray),
            ];
            for (i, (name, hint, on)) in opts.into_iter().enumerate() {
                let r = line(ui, 70.0);
                let p = hit(ui, ("opt", i), r);
                ui.painter().rect_filled(p.rect, 14.0, brighten(t.panel, p.glow));
                text(ui, pos2(p.rect.left() + 20.0, p.rect.top() + 25.0), Align2::LEFT_CENTER, name, bold(16.0), t.text);
                text(ui, pos2(p.rect.left() + 20.0, p.rect.top() + 48.0), Align2::LEFT_CENTER, hint, reg(14.0), t.mute);
                switch(ui, pos2(p.rect.right() - 66.0, p.rect.center().y - 13.0), on, t);
                if p.resp.clicked() {
                    self.set_option(i, !on);
                }
            }
            let r = line(ui, 55.0);
            crate::paint::glass(&ui.painter(), r, 14.0, t);
            text(ui, pos2(r.left() + 20.0, r.center().y), Align2::LEFT_CENTER, "Pad voltajı", bold(16.0), t.text);
            let volt = match self.vsys {
                Some(mv) if self.connected => format!("{:.2} V", mv as f32 / 1000.0),
                _ => "—".into(),
            };
            text(ui, pos2(r.right() - 20.0, r.center().y), Align2::RIGHT_CENTER, volt, reg(16.0), t.mute);
            let r = line(ui, 32.0);
            text(ui, r.left_bottom() - vec2(0.0, 10.0), Align2::LEFT_CENTER, "Sürüm", bold(18.0), t.text);
            self.version_rows(ui, t, w);
            let r = line(ui, 200.0);
            crate::paint::glass(&ui.painter(), r, 14.0, t);
            self.save_panel(ui, t, r);
            ui.add_space(26.0);
        });
        scroll(ui, Rect::from_min_max(pos2(right, 64.0), pos2(right + w + 14.0, H)), "settings-plugins", |ui| {
            ui.spacing_mut().item_spacing.y = 14.0;
            ui.add_space(26.0);
            self.plugins_section(ui, t, w);
            ui.add_space(26.0);
        });
    }

    pub(crate) fn load_logos(&mut self, ctx: &egui::Context) {
        if self.logo_tex.is_empty() {
            let n = crate::tray::LOGO_BIG as usize;
            for i in 0..crate::tray::LOGOS {
                let image = egui::ColorImage::from_rgba_unmultiplied([n, n], crate::tray::logo_rgba(i, true));
                self.logo_tex.push(ctx.load_texture(format!("logo{i}"), image, egui::TextureOptions::LINEAR));
            }
        }
    }

    /// Logolar yan yana; secili olanin etrafinda cizgi
    fn logo_row(&mut self, ui: &mut Ui, t: Theme, row: Rect) {
        self.load_logos(ui.ctx());
        crate::paint::glass(&ui.painter(), row, 14.0, t);
        let step = row.width() / crate::tray::LOGOS as f32;
        for i in 0..crate::tray::LOGOS {
            let center = pos2(row.left() + step * (i as f32 + 0.5), row.center().y);
            let p = hit(ui, ("logo", i), Rect::from_center_size(center, vec2(128.0, 128.0)));
            if self.settings.app_icon as usize == i {
                ui.painter().rect_stroke(p.rect.expand(2.0), 30.0, Stroke::new(3.0_f32, t.text));
            } else if p.resp.hovered() {
                ui.painter().rect_filled(p.rect, 28.0, t.seg);
            }
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            ui.painter().image(self.logo_tex[i].id(), p.rect.shrink(10.0), uv, Color32::WHITE);
            if p.resp.clicked() {
                self.settings.app_icon = i as u8;
                self.settings.save();
                ui.ctx().request_repaint();
            }
        }
    }

    fn version_rows(&mut self, ui: &mut Ui, t: Theme, w: f32) {
        use update::State;
        let fw = crate::device::FIRMWARE.load(Ordering::SeqCst);
        let state = self.updater.state();
        let (mut app_new, mut fw_new, mut msg, mut color) = (None, None, String::new(), AMBER);
        let mut info = "";
        match &state {
            State::Idle => {}
            State::Checking => info = "Denetleniyor…",
            State::Checked(l) => {
                info = "Güncel";
                app_new = l.app.as_ref().map(|f| f.version.clone());
                fw_new = update::firmware_due(l).map(|f| f.version.clone());
                if let Some(f) = l.firmware.as_ref().filter(|f| crate::layout::model() == crate::layout::M45 && self.connected && fw < update::MIN_AUTO && update::code(&f.version).is_some_and(|v| fw < v)) {
                    msg = format!("Bu pad firmware'i uygulamadan güncellenemez. {} UF2'yi bir kez BOOTSEL ile elle yükle.", f.version);
                }
            }
            State::Working(s) => msg = s.clone(),
            State::Done { message, .. } => (msg, color) = (message.clone(), GREEN),
            State::Error(e) => (msg, color) = (e.clone(), RED),
        }
        let fw_text = match (self.connected, fw) {
            (false, _) => "Cihaz bağlı değil".to_string(),
            (true, 0) => "Sürüm okunamadı".to_string(),
            // 3x6 yazilimi protokol surumu 160 bildiriyor; kendi numarasi 1.0.1
            (true, 160) if crate::layout::model() == crate::layout::M36 => "Sürüm 1.0.2".to_string(),
            (true, v) => format!("Sürüm {}", update::text(v)),
        };
        let rows = [("Uygulama", format!("Sürüm {}", env!("CARGO_PKG_VERSION")), app_new), (if crate::layout::model() == crate::layout::M36 { "NexaPad 3x6 yazılımı" } else { "NexaPad 4x5 yazılımı" }, fw_text, fw_new)];
        let mut start = false;
        for (i, (name, version, new)) in rows.into_iter().enumerate() {
            let r = ui.allocate_exact_size(vec2(w, 70.0), Sense::hover()).0;
            crate::paint::glass(&ui.painter(), r, 14.0, t);
            text(ui, pos2(r.left() + 20.0, r.top() + 25.0), Align2::LEFT_CENTER, name, bold(16.0), t.text);
            text(ui, pos2(r.left() + 20.0, r.top() + 48.0), Align2::LEFT_CENTER, version, reg(14.0), t.mute);
            let (right, label, c) = match &new {
                Some(v) => (r.right() - 140.0, format!("Yeni sürüm var: {v}"), AMBER),
                None => (r.right() - 20.0, info.to_string(), GREEN),
            };
            text(ui, pos2(right, r.center().y), Align2::RIGHT_CENTER, label, reg(14.0), c);
            if new.is_some() && button(ui, ("vup", i), rect(r.right() - 124.0, r.center().y - 20.0, 104.0, 40.0), 20.0, t.primary, "Güncelle", bold(14.0), t.on_primary) {
                start = true;
            }
        }
        if start {
            self.start_update(&ui.ctx().clone());
        }
        if !msg.is_empty() {
            ui.label(egui::RichText::new(msg).color(color));
        }
        let r = ui.allocate_exact_size(vec2(w, 41.0), Sense::hover()).0;
        let mut x = r.left();
        let mut next = |ui: &Ui, id: &str, label: &str| {
            let bw = width(ui, label, reg(14.0)) + 40.0;
            let clicked = button(ui, id, rect(x, r.top(), bw, 41.0), 20.0, t.seg, label, reg(14.0), t.text);
            x += bw + 10.0;
            clicked
        };
        let restart = matches!(state, State::Done { restart: true, .. });
        if restart && next(ui, "restart", "Yeniden başlat") {
            match std::env::current_exe().and_then(|e| std::process::Command::new(e).arg("--guncellendi").spawn()) {
                Ok(_) => self.quit_app(ui.ctx()),
                Err(e) => self.log.push(format!("Yeniden başlatılamadı: {e}")),
            }
        }
        if !restart && !matches!(state, State::Working(_)) && next(ui, "check", "Güncellemeleri denetle") {
            self.updater.check(ui.ctx());
        }
        if next(ui, "logs", if self.show_log { "Kaydı gizle" } else { "Kaydı göster" }) {
            self.show_log = !self.show_log;
        }
        if self.show_log {
            egui::Frame::none().fill(t.panel).rounding(14.0).inner_margin(14.0).show(ui, |ui| {
                ui.set_width(w - 28.0);
                egui::ScrollArea::vertical().id_salt("log").max_height(240.0).stick_to_bottom(true).show(ui, |ui| {
                    ui.set_width(w - 28.0);
                    for l in &self.log {
                        ui.label(egui::RichText::new(l).monospace().size(12.0).color(t.text));
                    }
                });
            });
        }
        ui.add_space(30.0);
    }
}

fn swatch(ui: &Ui, mode: usize, r: Rect) {
    let rainbow: &[(f32, u32)] = &[(0.0, 0xff3333), (0.25, 0xffdd33), (0.5, 0x33ff66), (0.75, 0x33ccff), (1.0, 0xaa44ff)];
    let stops: &[(f32, u32)] = match mode {
        0 => &[(0.0, 0x555555), (1.0, 0x555555)],
        1 => &[(0.0, 0x22ccff), (1.0, 0x22ccff)],
        2 => &[(0.0, 0xff5555), (0.33, 0xff5555), (0.331, 0x55ff88), (0.66, 0x55ff88), (0.661, 0x5599ff), (1.0, 0x5599ff)],
        3 => &[(0.0, 0x111111), (0.5, 0x22ccff), (1.0, 0x111111)],
        4 | 5 => rainbow,
        6 => &[(0.0, 0x333333), (0.4, 0x333333), (0.5, 0xffffff), (0.6, 0x333333), (1.0, 0x333333)],
        _ => &[(0.0, 0x111111), (1.0, 0x33ff66)],
    };
    let mut mesh = egui::epaint::Mesh::default();
    for (i, &(x, c)) in stops.iter().enumerate() {
        let px = r.left() + 2.0 + x * (r.width() - 4.0);
        mesh.colored_vertex(pos2(px, r.top()), hex(c));
        mesh.colored_vertex(pos2(px, r.bottom()), hex(c));
        if i > 0 {
            let b = (i as u32 - 1) * 2;
            mesh.add_triangle(b, b + 1, b + 2);
            mesh.add_triangle(b + 2, b + 1, b + 3);
        }
    }
    // yuvarlak uclar
    ui.painter().circle_filled(pos2(r.left() + 3.0, r.center().y), r.height() / 2.0, hex(stops[0].1));
    ui.painter().circle_filled(pos2(r.right() - 3.0, r.center().y), r.height() / 2.0, hex(stops[stops.len() - 1].1));
    ui.painter().add(Shape::mesh(mesh));
}
