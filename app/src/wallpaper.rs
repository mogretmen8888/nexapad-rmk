//! Arka plan resmi: hazir / kullanici fotograflari + ortadaki ozellestirme penceresi.
use crate::generate;
use crate::paint::{bold, button, hit, reg, switch, text, Theme, CLEAR};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Id, Pos2, Rect, Sense, Stroke, TextureHandle, Ui};
use std::collections::HashMap;
use std::path::PathBuf;

macro_rules! built {
    ($n:literal) => {
        ($n, include_bytes!(concat!("../assets/wallpapers/", $n, ".jpg")).as_slice())
    };
}
const BUILT: [(&str, &[u8]); 12] = [
    built!("kizil_isik"), built!("robot_el"), built!("koyu_nebula"), built!("koyu_aurora"),
    built!("koyu_daglar"), built!("koyu_synth"), built!("koyu_dalga"), built!("koyu_kor"),
    built!("koyu_devre"), built!("acik_safak"), built!("acik_pastel"), built!("acik_deniz"),
];

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Page {
    #[default]
    Main,
    Built,
    Own,
    Theme,
    Gen,
}

#[derive(Default)]
pub struct State {
    pub open: bool,
    page: Page,
    slot: String,
    thumbs: HashMap<String, Option<TextureHandle>>,
    /// (secili resim, bulaniklik), arka plan, baslik cubugu icin buzlu kopya
    full: Option<((String, u8), Option<TextureHandle>, Option<TextureHandle>)>,
    drag: Option<(usize, u8)>,
    own: Vec<String>,
    error: String,
}

fn dir() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("NexapadRMK").join("wallpapers")
}

fn list_own() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| format!("kendi:{}", e.file_name().to_string_lossy()))
        .collect();
    v.sort();
    v
}

fn art(id: &str, w: u32) -> Option<image::DynamicImage> {
    let (s, c, seed) = generate::parse(id.strip_prefix("uret:")?)?;
    let w = w.min(1920);
    let h = w * 9 / 16;
    image::RgbImage::from_raw(w, h, generate::render(s, c, seed, w, h)).map(image::DynamicImage::ImageRgb8)
}

/// id: "hazir:<ad>" veya "kendi:<dosya>"
fn decode(id: &str) -> Option<image::DynamicImage> {
    if id.starts_with("uret:") {
        return art(id, 1920);
    }
    let bytes = match id.split_once(':')? {
        ("hazir", n) => BUILT.iter().find(|b| b.0 == n)?.1.to_vec(),
        (_, f) => std::fs::read(dir().join(f)).ok()?,
    };
    image::load_from_memory(&bytes).ok()
}

/// sigma > 0: once kucultulur, sonra bulaniklastirilir (hizli olsun diye)
fn upload(ctx: &egui::Context, name: String, img: &image::DynamicImage, max: u32, sigma: f32) -> TextureHandle {
    let max = if sigma > 0.0 { 640 } else { max };
    let mut img = if img.width() > max || img.height() > max { img.thumbnail(max, max) } else { img.clone() };
    if sigma > 0.0 {
        img = img.blur(sigma);
    }
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let c = egui::ColorImage::from_rgba_unmultiplied(size, &rgba);
    ctx.load_texture(name, c, egui::TextureOptions::LINEAR)
}

fn load(ctx: &egui::Context, id: &str, max: u32) -> Option<TextureHandle> {
    Some(upload(ctx, format!("{id}@{max}"), &art(id, max).or_else(|| decode(id))?, max, 0.0))
}

/// resmi alani dolduracak sekilde kirparak cizer
fn cover(p: &egui::Painter, tex: &TextureHandle, r: Rect, round: f32) {
    let s = tex.size_vec2();
    let k = (r.width() / s.x).max(r.height() / s.y);
    let uv = vec2(r.width() / (s.x * k), r.height() / (s.y * k));
    let uv = Rect::from_center_size(pos2(0.5, 0.5), uv);
    let mut shape = egui::epaint::RectShape::filled(r, round, Color32::WHITE);
    shape.fill_texture_id = tex.id();
    shape.uv = uv;
    p.add(shape);
}

impl State {
fn roll(&mut self) {
    let n = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    let x = n.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    self.thumbs.remove(&self.slot);
    self.slot = generate::id((x >> 40) as u8 % 6, (x >> 52) as u8 % 6, (x >> 8) as u32);
}

fn keep(&mut self) -> Option<String> {
    let img = art(&self.slot, 1920)?;
    let name = format!("{}.png", self.slot.replace(':', "_"));
    let _ = std::fs::create_dir_all(dir());
    if let Err(e) = img.save(dir().join(&name)) {
        self.error = format!("Kaydedilemedi: {e}");
        return None;
    }
    self.error.clear();
    self.own = list_own();
    Some(format!("kendi:{name}"))
}

    pub fn show(&mut self) {
        self.open = true;
        self.page = Page::Main;
        self.own = list_own();
        self.error.clear();
    }

    pub fn background(&mut self, ui: &Ui, area: Rect, id: &str, blur: u8, light: bool) {
        if id.is_empty() {
            self.full = None;
            return;
        }
        if self.full.as_ref().map_or(true, |f| f.0 .0 != id || f.0 .1 != blur) {
            let (mut back, mut bar) = (None, None);
            if let Some(img) = decode(id) {
                let sigma = blur as f32 * 0.14;
                back = Some(upload(ui.ctx(), "wall-back".into(), &img, 2048, sigma));
                // cubuk her zaman bulanik; genel ayar daha yuksekse onu izler
                bar = Some(upload(ui.ctx(), "wall-bar".into(), &img, 640, sigma.max(7.0)));
            }
            self.full = Some(((id.to_string(), blur), back, bar));
        }
        if let Some((_, Some(t), _)) = &self.full {
            cover(ui.painter(), t, area, 0.0);
            // yazilar okunsun diye hafif perde
            let veil = if light { Color32::from_white_alpha(70) } else { Color32::from_black_alpha(80) };
            ui.painter().rect_filled(area, 0.0, veil);
        }
    }

    /// baslik cubugu: ayni resmin ayni hizadaki buzlu parcasi. Resim yoksa false
    pub fn bar(&self, ui: &Ui, area: Rect, bar: Rect, light: bool) -> bool {
        let Some((_, _, Some(t))) = &self.full else { return false };
        cover(&ui.painter().with_clip_rect(bar), t, area, 0.0);
        let veil = if light { Color32::from_white_alpha(150) } else { Color32::from_black_alpha(120) };
        ui.painter().rect_filled(bar, 0.0, veil);
        true
    }

    fn thumb(&mut self, ctx: &egui::Context, id: &str) -> Option<TextureHandle> {
        self.thumbs.entry(id.to_string()).or_insert_with(|| load(ctx, id, 480)).clone()
    }

    /// resimli kutu; secili olanda onay isareti
    fn tile(&mut self, ui: &mut Ui, t: Theme, r: Rect, id: &str, selected: bool) -> bool {
        let p = hit(ui, ("wall", id, r.min.y as i32), r);
        ui.painter().rect_filled(p.rect, 14.0, t.seg);
        if let Some(tex) = self.thumb(ui.ctx(), id) {
            cover(ui.painter(), &tex, p.rect, 14.0);
        }
        let edge = if selected { t.primary } else if p.resp.hovered() { t.mute } else { t.line };
        ui.painter().rect_stroke(p.rect, 14.0, Stroke::new(if selected { 2.0_f32 } else { 1.0 }, edge));
        if selected {
            let c = p.rect.right_bottom() - vec2(22.0, 22.0);
            ui.painter().circle_filled(c, 12.0, t.primary);
            let s = Stroke::new(2.0_f32, t.on_primary);
            ui.painter().line_segment([c + vec2(-5.0, 0.0), c + vec2(-1.5, 4.0)], s);
            ui.painter().line_segment([c + vec2(-1.5, 4.0), c + vec2(5.0, -3.5)], s);
        }
        p.resp.clicked()
    }

    fn upload(&mut self) -> Option<String> {
        let src = rfd::FileDialog::new().add_filter("Resim", &["png", "jpg", "jpeg", "webp"]).pick_file()?;
        let ok = std::fs::read(&src).ok().filter(|b| image::load_from_memory(b).is_ok());
        let Some(bytes) = ok else {
            self.error = "Bu dosya açılamadı. PNG, JPG veya WebP seç.".into();
            return None;
        };
        let name = src.file_name()?.to_string_lossy().into_owned();
        let _ = std::fs::create_dir_all(dir());
        if let Err(e) = std::fs::write(dir().join(&name), bytes) {
            self.error = format!("Kaydedilemedi: {e}");
            return None;
        }
        self.error.clear();
        let id = format!("kendi:{name}");
        self.thumbs.remove(&id);
        self.full = None;
        self.own = list_own();
        Some(id)
    }

    /// yuzde kaydiricisi; deger birakinca uygulanir
    #[allow(clippy::too_many_arguments)]
    fn slider(&mut self, ui: &mut Ui, t: Theme, line: Rect, id: usize, label: &str, max: u8, value: &mut u8) {
        ui.painter().rect_filled(line, 14.0, t.bg);
        text(ui, line.left_center() + vec2(20.0, 0.0), Align2::LEFT_CENTER, label, reg(16.0), t.text);
        let track = Rect::from_min_max(pos2(line.left() + 180.0, line.center().y - 3.0), pos2(line.right() - 80.0, line.center().y + 3.0));
        let r = ui.interact(track.expand2(vec2(10.0, 16.0)), Id::new(("wall-slider", id)), Sense::click_and_drag());
        if let Some(p) = r.interact_pointer_pos().filter(|_| r.is_pointer_button_down_on() || r.clicked()) {
            let k = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0);
            self.drag = Some((id, (k * max as f32).round() as u8));
        }
        let shown = self.drag.filter(|d| d.0 == id).map_or(*value, |d| d.1);
        if !r.is_pointer_button_down_on() && self.drag.is_some_and(|d| d.0 == id) {
            *value = shown;
            self.drag = None;
        }
        let x = track.left() + track.width() * shown as f32 / max as f32;
        ui.painter().rect_filled(track, 3.0, t.seg);
        ui.painter().rect_filled(Rect::from_min_max(track.min, pos2(x, track.max.y)), 3.0, t.primary);
        ui.painter().circle_filled(pos2(x, track.center().y), 10.0, t.primary);
        text(ui, line.right_center() - vec2(20.0, 0.0), Align2::RIGHT_CENTER, format!("%{shown}"), reg(15.0), t.mute);
    }

    /// pencere; wall = secili resim, light = acik tema (ikisi de yerinde degisir)
    pub fn window(&mut self, ctx: &egui::Context, t: Theme, top: f32, wall: &mut String, blur: &mut u8, clear: &mut u8, light: &mut bool) {
        if !self.open {
            return;
        }
        let mut screen = ctx.screen_rect();
        screen.min.y = top;
        egui::Area::new(Id::new("wall-window")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            ui.set_clip_rect(screen);
            let back = ui.allocate_rect(screen, Sense::click_and_drag());
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(150));
            let size = vec2(1060.0_f32.min(screen.width() - 40.0), 720.0_f32.min(screen.height() - 40.0));
            let pop = Rect::from_center_size(screen.center(), size);
            ui.painter().rect_filled(pop, 22.0, t.panel);
            ui.painter().rect_stroke(pop, 22.0, Stroke::new(1.0_f32, t.seg));
            let outside = back.clicked() && back.interact_pointer_pos().is_some_and(|p| !pop.contains(p));
            if outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.open = false;
            }

            // sol menu
            let side = 260.0;
            text(ui, pop.min + vec2(30.0, 42.0), Align2::LEFT_CENTER, "Özelleştir", bold(22.0), t.text);
            let items = [(Page::Main, "Arka Plan Resmi"), (Page::Built, "Hazır Arka Planlar"), (Page::Gen, "Üret"), (Page::Own, "Fotoğraflarım"), (Page::Theme, "Tema")];
            for (i, (page, label)) in items.into_iter().enumerate() {
                let r = Rect::from_min_size(pop.min + vec2(16.0, 84.0 + i as f32 * 52.0), vec2(side - 32.0, 44.0));
                let fill = if self.page == page { t.seg } else { CLEAR };
                if button(ui, ("wall-menu", i), r, 12.0, fill, label, reg(16.0), t.text) {
                    self.page = page;
                }
            }
            ui.painter().vline(pop.left() + side, (pop.top() + 20.0)..=(pop.bottom() - 20.0), Stroke::new(1.0_f32, t.line));

            let body = Rect::from_min_max(pos2(pop.left() + side + 30.0, pop.top() + 24.0), pop.max - vec2(30.0, 24.0));
            let x = Rect::from_min_size(pos2(pop.right() - 52.0, pop.top() + 16.0), vec2(36.0, 36.0));
            if button(ui, "wall-close", x, 18.0, CLEAR, "×", reg(18.0), t.text) {
                self.open = false;
            }
            let title = match self.page {
                Page::Main => "Arka Plan Resmi",
                Page::Built => "Hazır Arka Planlar",
                Page::Own => "Kendi Arka Planını Kullan",
                Page::Theme => "Tema",
                Page::Gen => "Üret",
            };
            let mut tx = body.left();
            if self.page == Page::Own || self.page == Page::Built || self.page == Page::Gen {
                let b = Rect::from_min_size(pos2(tx - 8.0, body.top()), vec2(36.0, 36.0));
                if button(ui, "wall-back", b, 18.0, CLEAR, "‹", reg(20.0), t.text) {
                    self.page = Page::Main;
                }
                tx += 38.0;
            }
            text(ui, pos2(tx, body.top() + 18.0), Align2::LEFT_CENTER, title, bold(20.0), t.text);
            let inner = Rect::from_min_max(body.min + vec2(0.0, 60.0), body.max);
            let w2 = (inner.width() - 20.0) / 2.0;

            match self.page {
                Page::Main => {
                    let row = Rect::from_min_size(inner.min, vec2(inner.width(), 60.0));
                    ui.painter().rect_filled(row, 14.0, t.bg);
                    text(ui, row.left_center() + vec2(20.0, 0.0), Align2::LEFT_CENTER, "Arka plan resmini göster", reg(16.0), t.text);
                    let sw = pos2(row.right() - 66.0, row.center().y - 13.0);
                    switch(ui, sw, !wall.is_empty(), t);
                    if ui.interact(row, Id::new("wall-switch"), Sense::click()).clicked() {
                        *wall = if wall.is_empty() { format!("hazir:{}", BUILT[0].0) } else { String::new() };
                    }
                    let mut line = Rect::from_min_size(pos2(inner.left(), row.bottom() + 12.0), vec2(inner.width(), 60.0));
                    self.slider(ui, t, line, 0, "Bulanıklık", 100, blur);
                    line = line.translate(vec2(0.0, 72.0));
                    self.slider(ui, t, line, 1, "Kart saydamlığı", 80, clear);
                    let h = w2 * 9.0 / 16.0;
                    let own_id = if wall.starts_with("kendi:") { wall.clone() } else { self.own.first().cloned().unwrap_or_default() };
                    let cards = [
                        (Page::Built, "Hazır arka planlar", if (wall.starts_with("hazir:") || wall.starts_with("uret:")) { wall.clone() } else { format!("hazir:{}", BUILT[0].0) }, (wall.starts_with("hazir:") || wall.starts_with("uret:"))),
                        (Page::Own, "Kendi arka planını kullan", own_id, wall.starts_with("kendi:")),
                    ];
                    for (i, (page, label, id, sel)) in cards.into_iter().enumerate() {
                        let r = Rect::from_min_size(pos2(inner.left() + i as f32 * (w2 + 20.0), row.bottom() + 20.0), vec2(w2, h)).translate(vec2(0.0, 144.0));
                        if self.tile(ui, t, r, &id, sel) {
                            self.page = page;
                        }
                        text(ui, pos2(r.center().x, r.bottom() + 22.0), Align2::CENTER_CENTER, label, reg(15.0), t.text);
                    }
                }
                Page::Built | Page::Own => {
                    let own = self.page == Page::Own;
                    let mut ids: Vec<String> = if own { self.own.clone() } else { BUILT.iter().map(|b| format!("hazir:{}", b.0)).collect() };
if !own {
    ids.extend(generate::LIBRARY.iter().map(|&(s, c, n)| generate::id(s, c, n)));
}
                    if own {
                        ids.insert(0, "yukle".into());
                    }
                    if !self.error.is_empty() && own {
                        text(ui, pos2(inner.right(), body.top() + 50.0), Align2::RIGHT_CENTER, &self.error, reg(13.0), crate::paint::RED);
                    }
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| {
                        ui.set_clip_rect(inner);
                        egui::ScrollArea::vertical().id_salt(own).auto_shrink([false; 2]).show(ui, |ui| {
                            let (cw, ch) = (w2, w2 * 9.0 / 16.0);
                            let rows = ids.len().div_ceil(2);
                            let (area, _) = ui.allocate_exact_size(vec2(inner.width(), rows as f32 * (ch + 20.0)), Sense::hover());
                            for (i, id) in ids.iter().enumerate() {
                                let min: Pos2 = area.min + vec2((i % 2) as f32 * (cw + 20.0), (i / 2) as f32 * (ch + 20.0));
                                let r = Rect::from_min_size(min, vec2(cw, ch));
                                if !ui.is_rect_visible(r) {
                                    continue;
                                }
                                if id == "yukle" {
                                    if button(ui, "wall-upload", r, 14.0, t.seg, "+  Cihazdan yükle", reg(16.0), t.text) {
                                        if let Some(new) = self.upload() {
                                            *wall = new;
                                        }
                                    }
                                    continue;
                                }
                                // silme dugmesi resimden once eklenirse altta kalir: sonra ciz
                                let picked = self.tile(ui, t, r, id, wall == id);
                                let del = Rect::from_min_size(pos2(r.right() - 38.0, r.top() + 8.0), vec2(30.0, 30.0));
                                if own && button(ui, ("wall-del", i), del, 15.0, t.panel, "×", reg(14.0), t.text) {
                                    let _ = std::fs::remove_file(dir().join(id.trim_start_matches("kendi:")));
                                    if wall == id {
                                        wall.clear();
                                    }
                                    self.thumbs.remove(id);
                                    self.own = list_own();
                                } else if picked {
                                    *wall = id.clone();
                                }
                            }
                        });
                    });
                }
Page::Gen => {
    if self.slot.is_empty() {
        self.roll();
    }
    let slot = self.slot.clone();
    let wdt = inner.width().min((inner.height() - 70.0) * 16.0 / 9.0);
    let r = Rect::from_min_size(inner.min, vec2(wdt, wdt * 9.0 / 16.0));
    if self.tile(ui, t, r, &slot, *wall == slot) {
        *wall = slot.clone();
    }
    let size = vec2((wdt - 20.0) / 2.0, 44.0);
    let a = Rect::from_min_size(pos2(r.left(), r.bottom() + 16.0), size);
    let b = a.translate(vec2(size.x + 20.0, 0.0));
    if button(ui, "wall-roll", a, 12.0, t.seg, "Yeni üret", reg(16.0), t.text) {
        self.roll();
    }
    if button(ui, "wall-keep", b, 12.0, t.seg, "Kaydet", reg(16.0), t.text) {
        if let Some(id) = self.keep() {
            *wall = id;
        }
    }
}
                Page::Theme => {
                    for (i, (label, is_light)) in [("Koyu", false), ("Açık", true)].into_iter().enumerate() {
                        let r = Rect::from_min_size(pos2(inner.left() + i as f32 * (w2 + 20.0), inner.top()), vec2(w2, w2 * 0.6));
                        let look = crate::paint::theme(is_light);
                        let p = hit(ui, ("wall-theme", i), r);
                        ui.painter().rect_filled(p.rect, 14.0, look.bg);
                        ui.painter().rect_filled(p.rect.shrink2(vec2(40.0, 40.0)), 12.0, look.panel);
                        ui.painter().rect_filled(Rect::from_min_size(p.rect.min + vec2(60.0, 60.0), vec2(120.0, 14.0)), 7.0, look.text);
                        let sel = *light == is_light;
                        ui.painter().rect_stroke(p.rect, 14.0, Stroke::new(if sel { 2.0_f32 } else { 1.0 }, if sel { t.primary } else { t.line }));
                        text(ui, pos2(r.center().x, r.bottom() + 22.0), Align2::CENTER_CENTER, label, reg(15.0), t.text);
                        if p.resp.clicked() {
                            *light = is_light;
                        }
                    }
                }
            }
        });
    }
}
