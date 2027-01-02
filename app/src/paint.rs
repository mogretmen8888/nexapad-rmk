//! v17 cizim temelleri: 1920x1032 tasarim tuvali, gecis egrileri, yayli dugmeler, yumusak golge.
use eframe::egui::{self, epaint::Mesh, pos2, vec2, Align2, Color32, FontFamily, FontId, Id, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2};

pub const W: f32 = 1920.0;
pub const H: f32 = 1032.0;

pub const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub bg: Color32,
    pub panel: Color32,
    pub seg: Color32,
    pub text: Color32,
    pub mute: Color32,
    pub cap: Color32,
    pub on: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub line: Color32,
    pub glass: Color32,
    pub shine: Color32,
    pub sel: Color32,
    pub sel_line: Color32,
    pub sel_text: Color32,
    /// ic kartlar (duvar kagidi acikken yari saydam olabilir)
    pub card: Color32,
    pub opacity: f32,
}

/// kart saydamligi, yuzde
pub static CARD_CLEAR: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

pub fn theme(light: bool) -> Theme {
    let mut t = solid(light);
    t.opacity = 1.0 - CARD_CLEAR.load(std::sync::atomic::Ordering::Relaxed).min(80) as f32 / 100.0;
    t.card = t.panel.gamma_multiply(t.opacity);
    t.glass = t.glass.gamma_multiply(t.opacity);
    t
}

fn solid(light: bool) -> Theme {
    if light {
        Theme { bg: hex(0xe8e8ed), panel: hex(0xf5f5f7), seg: hex(0xdcdce1), text: hex(0x1d1d1f), mute: hex(0x5f5f64), cap: hex(0xffffff), on: hex(0xffffff), primary: hex(0x1d1d1f), on_primary: hex(0xffffff), line: hex(0xd6d6dc), glass: hex(0xf5f5f7), shine: Color32::TRANSPARENT, sel: hex(0xffffff), sel_line: Color32::TRANSPARENT, sel_text: hex(0x1d1d1f), card: CLEAR, opacity: 1.0 }
    } else {
        Theme { bg: hex(0x080809), panel: hex(0x151517), seg: hex(0x232326), text: hex(0xf2f2f3), mute: hex(0x98989d), cap: hex(0x232326), on: hex(0x48484c), primary: hex(0xf2f2f3), on_primary: hex(0x080809), line: hex(0x242427), glass: hex(0x151517), shine: Color32::TRANSPARENT, sel: hex(0x48484c), sel_line: Color32::TRANSPARENT, sel_text: hex(0xf2f2f3), card: CLEAR, opacity: 1.0 }
    }
}

/// Cam panel: yari saydam dolgu, ince kenar, ustte parlak cizgi
pub fn glass(p: &egui::Painter, r: Rect, round: f32, t: Theme) {
    p.rect_filled(r, round, t.glass);
    p.rect_stroke(r, round, Stroke::new(1.0_f32, t.line));
    p.hline((r.left() + round)..=(r.right() - round), r.top() + 1.0, Stroke::new(1.0_f32, t.shine));
}

/// CSS rgba(255,255,255,a/255) karsiligi
pub const fn white(a: u8) -> Color32 {
    Color32::from_rgba_premultiplied(a, a, a, a)
}

pub const RED: Color32 = hex(0xd9776f);
pub const AMBER: Color32 = hex(0xd6ba94);
pub const GREEN: Color32 = hex(0x83ac91);
pub const CLEAR: Color32 = Color32::TRANSPARENT;

/// v17 Segoe UI kullaniyor: Windows'taki dosyalar yuklenir, yoksa gomulu Inter.
pub fn fonts(ctx: &egui::Context) {
    let load = |names: &[&str], fallback: &'static [u8]| -> egui::FontData {
        let dir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        names
            .iter()
            .find_map(|n| std::fs::read(format!("{dir}\\Fonts\\{n}")).ok())
            .map(egui::FontData::from_owned)
            .unwrap_or_else(|| egui::FontData::from_static(fallback))
    };
    let regular = include_bytes!("../assets/fonts/Inter-Regular.otf");
    let medium = include_bytes!("../assets/fonts/Inter-Medium.otf");
    let mut f = egui::FontDefinitions::default();
    f.font_data.insert("r".into(), load(&["segoeui.ttf"], regular));
    f.font_data.insert("b".into(), load(&["seguisb.ttf", "segoeuib.ttf"], medium));
    let symbols = f.families[&FontFamily::Proportional].clone();
    for (family, name) in [(FontFamily::Proportional, "r"), (FontFamily::Name("b".into()), "b")] {
        let mut list = vec![name.to_string()];
        list.extend(symbols.iter().cloned());
        f.families.insert(family, list);
    }
    ctx.set_fonts(f);
}

pub fn reg(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("b".into()))
}

/// CSS cubic-bezier(x1,y1,x2,y2)
pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let at = |a: f32, b: f32, t: f32| 3.0 * a * t * (1.0 - t) * (1.0 - t) + 3.0 * b * t * t * (1.0 - t) + t * t * t;
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..20 {
        let mid = (lo + hi) / 2.0;
        if at(x1, x2, mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    at(y1, y2, (lo + hi) / 2.0)
}

/// v17 gecisi: .34s cubic-bezier(.3,.8,.25,1); yarida yon degisirse oldugu yerden devam eder
#[derive(Default, Clone, Copy)]
pub struct Tween {
    from: f32,
    to: f32,
    start: f64,
}

impl Tween {
    pub fn get(&mut self, ui: &Ui, target: f32) -> f32 {
        let now = ui.input(|i| i.time);
        let value = |s: &Tween| {
            let x = (((now - s.start) / 0.34) as f32).clamp(0.0, 1.0);
            s.from + (s.to - s.from) * bezier(0.3, 0.8, 0.25, 1.0, x)
        };
        if target != self.to {
            self.from = value(self);
            self.to = target;
            self.start = now;
        }
        if now - self.start < 0.34 {
            ui.ctx().request_repaint();
        }
        value(self)
    }
}

/// v17 dugme hissi: basinca 3px asagi, %93, parlak; birakinca .35s yayli donus
fn press(ui: &Ui, r: &Response) -> (f32, f32) {
    let now = ui.input(|i| i.time);
    let id = r.id.with("press");
    let (mut down, mut since): (bool, f64) = ui.data(|d| d.get_temp(id)).unwrap_or((false, -10.0));
    let held = r.is_pointer_button_down_on();
    if held != down || r.clicked() {
        down = held;
        since = now;
        ui.data_mut(|d| d.insert_temp(id, (down, since)));
    }
    let age = (now - since) as f32;
    if down {
        ui.ctx().request_repaint();
        let k = (age / 0.05).min(1.0);
        (k, k)
    } else if age < 0.35 {
        ui.ctx().request_repaint();
        let x = age / 0.35;
        (1.0 - bezier(0.3, 2.2, 0.5, 1.0, x), (1.0 - x / 0.85).max(0.0))
    } else {
        (0.0, 0.0)
    }
}

pub fn brighten(c: Color32, k: f32) -> Color32 {
    let m = |v: u8| (v as f32 * (1.0 + 0.35 * k)).min(255.0) as u8;
    Color32::from_rgba_premultiplied(m(c.r()), m(c.g()), m(c.b()), c.a())
}

pub struct Press {
    pub resp: Response,
    pub rect: Rect,
    pub scale: f32,
    pub glow: f32,
}

/// Tiklanabilir alan: donen rect basma animasyonu uygulanmis halidir
pub fn hit(ui: &Ui, id: impl std::hash::Hash, rect: Rect) -> Press {
    let resp = ui.interact(rect, Id::new(id), Sense::click());
    let (k, glow) = press(ui, &resp);
    let scale = 1.0 - 0.07 * k;
    let rect = Rect::from_center_size(rect.center() + vec2(0.0, 3.0 * k), rect.size() * scale);
    Press { resp, rect, scale, glow }
}

pub fn text(ui: &Ui, pos: Pos2, align: Align2, s: impl ToString, font: FontId, color: Color32) -> Rect {
    ui.painter().text(pos, align, s, font, color)
}

pub fn width(ui: &Ui, s: &str, font: FontId) -> f32 {
    ui.painter().layout_no_wrap(s.to_string(), font, Color32::WHITE).size().x
}

/// Ortali yazili yuvarlak dugme
pub fn button(ui: &Ui, id: impl std::hash::Hash, rect: Rect, round: f32, fill: Color32, label: &str, font: FontId, color: Color32) -> bool {
    let p = hit(ui, id, rect);
    ui.painter().rect_filled(p.rect, round, brighten(fill, p.glow));
    let font = FontId::new(font.size * p.scale, font.family);
    ui.painter().with_clip_rect(p.rect.intersect(ui.clip_rect())).text(p.rect.center(), Align2::CENTER_CENTER, label, font, brighten(color, p.glow));
    p.resp.clicked()
}

/// v17 ac/kapa anahtari (46x26)
pub fn switch(ui: &Ui, min: Pos2, on: bool, t: Theme) {
    let r = Rect::from_min_size(min, vec2(46.0, 26.0));
    ui.painter().rect_filled(r, 13.0, if on { GREEN } else { t.seg });
    let x = if on { 22.0 } else { 2.0 };
    ui.painter().circle_filled(min + vec2(x + 11.0, 13.0), 11.0, Color32::WHITE);
}

/// Kenari yumusatilmis (bulanik) cokgen: golge ve isik halesi. additive: CSS "screen" karisimi
pub fn soft(ui: &Ui, pts: &[Pos2], color: Color32, alpha: f32, blur: f32, additive: bool) {
    let n = pts.len();
    if n < 3 || alpha <= 0.0 {
        return;
    }
    let center = pts.iter().fold(Vec2::ZERO, |a, p| a + p.to_vec2()) / n as f32;
    let paint = |a: f32| {
        let c = color.gamma_multiply(a);
        if additive {
            Color32::from_rgba_premultiplied(c.r(), c.g(), c.b(), 0)
        } else {
            c
        }
    };
    let ring = |d: f32| pts.iter().map(move |p| {
        let v = p.to_vec2() - center;
        let len = v.length().max(1.0);
        (center + v * ((len + d).max(0.0) / len)).to_pos2()
    });
    let mut m = Mesh::default();
    m.colored_vertex(center.to_pos2(), paint(alpha));
    for (d, a) in [(-blur, alpha), (0.0, alpha * 0.5), (blur * 1.4, 0.0)] {
        for p in ring(d) {
            m.colored_vertex(p, paint(a));
        }
    }
    let n = n as u32;
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_triangle(0, 1 + i, 1 + j);
        for k in 0..2 {
            let (a, b) = (1 + k * n, 1 + (k + 1) * n);
            m.add_triangle(a + i, b + i, a + j);
            m.add_triangle(a + j, b + i, b + j);
        }
    }
    ui.painter().add(Shape::mesh(m));
}

/// Kose renkleri konuma gore degisen cokgen (SVG degrade)
pub fn gradient(ui: &Ui, pts: &[Pos2], color: impl Fn(Vec2) -> Color32) {
    let b = Rect::from_points(pts);
    let uv = |p: Pos2| vec2((p.x - b.left()) / b.width().max(1.0), (p.y - b.top()) / b.height().max(1.0));
    let c = b.center();
    let mut m = Mesh::default();
    m.colored_vertex(c, color(uv(c)));
    // ara noktalar: renk duraklari duzgun dagilsin
    let mut all = vec![];
    for (i, &p) in pts.iter().enumerate() {
        let q = pts[(i + 1) % pts.len()];
        let steps = (p.distance(q) / 14.0).ceil().max(1.0) as usize;
        all.extend((0..steps).map(|s| p.lerp(q, s as f32 / steps as f32)));
    }
    for &p in &all {
        m.colored_vertex(c.lerp(p, 0.55), color(uv(c.lerp(p, 0.55))));
        m.colored_vertex(p, color(uv(p)));
    }
    let n = all.len() as u32;
    for i in 0..n {
        let j = (i + 1) % n;
        let (a, b_, c_, d) = (1 + i * 2, 2 + i * 2, 1 + j * 2, 2 + j * 2);
        m.add_triangle(0, a, c_);
        m.add_triangle(a, b_, c_);
        m.add_triangle(c_, b_, d);
    }
    ui.painter().add(Shape::mesh(m));
}

pub fn fill(ui: &Ui, pts: &[Pos2], color: Color32, stroke: Stroke) {
    ui.painter().add(Shape::convex_polygon(pts.to_vec(), color, stroke));
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}

/// Gorunurlugu ve kirpmasi ayri alt katman (kayan paneller)
pub fn layer(ui: &mut Ui, clip: Rect, opacity: f32) -> Ui {
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(clip));
    child.set_clip_rect(clip.intersect(ui.clip_rect()));
    child.set_opacity(opacity);
    child
}

/// Cercevesiz metin kutusu (v17 input)
pub fn input(ui: &mut Ui, id: impl std::hash::Hash, r: Rect, value: &mut String, hint: &str, font: FontId, t: Theme) -> Response {
    ui.painter().rect_filled(r, 9.0, t.seg);
    let inner = r.shrink2(vec2(10.0, (r.height() - font.size * 1.35) / 2.0));
    let edit = egui::TextEdit::singleline(value)
        .id(Id::new(id))
        .frame(false)
        .margin(egui::Margin::ZERO)
        .font(font)
        .text_color(t.text)
        .hint_text(egui::RichText::new(hint).color(t.mute))
        .desired_width(inner.width());
    ui.put(inner, edit)
}
