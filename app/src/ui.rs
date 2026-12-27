//! Gorunum. Yon: dokunsal, kesin, sakin. Gece masasi: grafit yuzeyler, mat tus kapaklari, tek vurgu (kehribar = tus isigi).
//! Imza: secilebilen her kod bir tus kapagi olarak cizilir. Parlak an: klavyenin kendisi; gerisi sessiz.
use eframe::egui::{
    self, vec2, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Frame, Margin, Pos2, Rect, Response, RichText, Rounding,
    Sense, Shape, Stroke, Ui,
};

const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.otf");
const INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.otf");

// ---- grafit skala (yuzeyler gri kalir, renk sadece vurguda) ----
/// ince cizgi: metin renginin %8'i
// ---- uc metin rolu ----
// ---- tek vurgu: kehribar (tus isigi) ----
// ---- tus kapagi ----

/// Orta kalinlik (basliklar, vurgulu etiketler)
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}

pub fn muted(text: &str) -> RichText {
    RichText::new(text).size(12.0).color(MUTED())
}

pub fn dim(text: &str) -> RichText {
    RichText::new(text).size(13.0).color(TEXT_DIM())
}

static LIGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn set_light(on: bool) {
    LIGHT.store(on, std::sync::atomic::Ordering::Relaxed);
}
pub fn is_light() -> bool {
    LIGHT.load(std::sync::atomic::Ordering::Relaxed)
}
#[allow(non_snake_case)]
pub fn BG() -> Color32 {
    if is_light() { Color32::from_rgb(0xe8, 0xe8, 0xed) } else { Color32::from_rgb(0x00, 0x00, 0x00) }
}
#[allow(non_snake_case)]
pub fn PANEL() -> Color32 {
    if is_light() { Color32::from_rgb(0xe8, 0xe8, 0xed) } else { Color32::from_rgb(0x00, 0x00, 0x00) }
}
#[allow(non_snake_case)]
pub fn SURFACE() -> Color32 {
    if is_light() { Color32::from_rgb(0xf5, 0xf5, 0xf7) } else { Color32::from_rgb(0x16, 0x16, 0x18) }
}
#[allow(non_snake_case)]
pub fn SURFACE_HI() -> Color32 {
    if is_light() { Color32::from_rgb(0xff, 0xff, 0xff) } else { Color32::from_rgb(0x48, 0x48, 0x4c) }
}
#[allow(non_snake_case)]
pub fn HAIRLINE() -> Color32 {
    if is_light() { Color32::from_rgb(0xdc, 0xdc, 0xe1) } else { Color32::from_rgb(0x23, 0x23, 0x26) }
}
#[allow(non_snake_case)]
pub fn BORDER() -> Color32 {
    if is_light() { Color32::from_rgb(0xdc, 0xdc, 0xe1) } else { Color32::from_rgb(0x23, 0x23, 0x26) }
}
#[allow(non_snake_case)]
pub fn TEXT() -> Color32 {
    if is_light() { Color32::from_rgb(0x1d, 0x1d, 0x1f) } else { Color32::from_rgb(0xf5, 0xf5, 0xf7) }
}
#[allow(non_snake_case)]
pub fn TEXT_DIM() -> Color32 {
    if is_light() { Color32::from_rgb(0x3a, 0x3a, 0x3e) } else { Color32::from_rgb(0xd1, 0xd1, 0xd6) }
}
#[allow(non_snake_case)]
pub fn MUTED() -> Color32 {
    if is_light() { Color32::from_rgb(0x5f, 0x5f, 0x64) } else { Color32::from_rgb(0x98, 0x98, 0x9d) }
}
#[allow(non_snake_case)]
pub fn ACCENT() -> Color32 {
    if is_light() { Color32::from_rgb(0x1d, 0x1d, 0x1f) } else { Color32::from_rgb(0xf5, 0xf5, 0xf7) }
}
#[allow(non_snake_case)]
pub fn ON_ACCENT() -> Color32 {
    if is_light() { Color32::from_rgb(0xff, 0xff, 0xff) } else { Color32::from_rgb(0x16, 0x16, 0x18) }
}
#[allow(non_snake_case)]
pub fn OK() -> Color32 {
    if is_light() { Color32::from_rgb(0x18, 0x7a, 0x4a) } else { Color32::from_rgb(0x5b, 0xe0, 0xa0) }
}
#[allow(non_snake_case)]
pub fn WARN() -> Color32 {
    if is_light() { Color32::from_rgb(0x8a, 0x4b, 0x00) } else { Color32::from_rgb(0xff, 0xb4, 0x54) }
}
#[allow(non_snake_case)]
pub fn ERR() -> Color32 {
    if is_light() { Color32::from_rgb(0xb3, 0x20, 0x2a) } else { Color32::from_rgb(0xff, 0x7a, 0x85) }
}
#[allow(non_snake_case)]
pub fn KEY_BASE() -> Color32 {
    if is_light() { Color32::from_rgb(0x99, 0x99, 0x99) } else { Color32::from_rgb(0x00, 0x00, 0x00) }
}
#[allow(non_snake_case)]
pub fn KEY_TOP() -> Color32 {
    if is_light() { Color32::from_rgb(0xff, 0xff, 0xff) } else { Color32::from_rgb(0x2c, 0x2c, 0x2e) }
}
#[allow(non_snake_case)]
pub fn KEY_TOP_HOT() -> Color32 {
    if is_light() { Color32::from_rgb(0xff, 0xff, 0xff) } else { Color32::from_rgb(0x54, 0x5d, 0x9c) }
}
#[allow(non_snake_case)]
pub fn KEY_TOP_DIM() -> Color32 {
    if is_light() { Color32::from_rgb(0xdf, 0xe2, 0xe2) } else { Color32::from_rgb(0x35, 0x3c, 0x6b) }
}
#[allow(non_snake_case)]
pub fn HOVER() -> Color32 {
    if is_light() { Color32::from_rgb(0xec, 0xec, 0xf0) } else { Color32::from_rgb(0x3a, 0x3a, 0x3e) }
}
#[allow(non_snake_case)]
pub fn ACTIVE() -> Color32 {
    if is_light() { Color32::from_rgb(0xff, 0xff, 0xff) } else { Color32::from_rgb(0x48, 0x48, 0x4c) }
}
pub fn apply(ctx: &egui::Context) {
    // yazi tipi: Inter (SIL OFL), Turkce karakterler tam
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert("inter".to_owned(), FontData::from_static(INTER_REGULAR).into());
    fonts.font_data.insert("inter-medium".to_owned(), FontData::from_static(INTER_MEDIUM).into());
    if let Some(f) = fonts.families.get_mut(&FontFamily::Proportional) {
        f.insert(0, "inter".to_owned());
    }
    fonts.families.insert(FontFamily::Name("medium".into()), vec!["inter-medium".to_owned(), "inter".to_owned()]);
    ctx.set_fonts(fonts);

    let hot_line = Color32::from_rgba_premultiplied(36, 36, 36, 36);
    let mut v = if is_light() { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.panel_fill = PANEL();
    v.window_fill = SURFACE();
    v.extreme_bg_color = BG();
    v.faint_bg_color = SURFACE();
    v.window_rounding = Rounding::same(16.0);
    v.window_stroke = Stroke::new(1.0_f32, HAIRLINE());
    v.selection.bg_fill = ACCENT().linear_multiply(0.25);
    v.selection.stroke = Stroke::new(1.0_f32, ACCENT());
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.rounding = Rounding::same(8.0);
    }
    v.widgets.noninteractive.bg_fill = PANEL();
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT());
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, HAIRLINE());
    v.widgets.inactive.bg_fill = SURFACE_HI();
    v.widgets.inactive.weak_bg_fill = SURFACE_HI();
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, HAIRLINE());
    v.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT());
    v.widgets.hovered.bg_fill = HOVER();
    v.widgets.hovered.weak_bg_fill = HOVER();
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, hot_line);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT());
    v.widgets.active.bg_fill = ACTIVE();
    v.widgets.active.weak_bg_fill = ACTIVE();
    v.widgets.active.bg_stroke = Stroke::new(1.0_f32, hot_line);
    ctx.set_visuals(v);

    // 4px olcegi + tip olcegi 12 / 13 / 14 / 16 / 20
    let mut s = (*ctx.style()).clone();
    s.spacing.item_spacing = vec2(8.0, 8.0);
    s.spacing.button_padding = vec2(16.0, 8.0);
    s.spacing.interact_size.y = 32.0;
    s.text_styles = [
        (egui::TextStyle::Heading, medium(20.0)),
        (egui::TextStyle::Body, FontId::proportional(14.0)),
        (egui::TextStyle::Button, FontId::proportional(14.0)),
        (egui::TextStyle::Small, FontId::proportional(12.0)),
        (egui::TextStyle::Monospace, FontId::monospace(13.0)),
    ]
    .into();
    ctx.set_style(s);
}

pub fn card() -> Frame {
    Frame::none().fill(SURFACE()).rounding(Rounding::same(12.0)).inner_margin(Margin::same(16.0)).stroke(Stroke::new(1.0_f32, HAIRLINE()))
}

pub fn primary_button(ui: &mut Ui, text: &str, enabled: bool) -> Response {
    ui.add_enabled(
        enabled,
        egui::Button::new(RichText::new(text).font(medium(14.0)).color(ON_ACCENT())).fill(ACCENT()).min_size(vec2(0.0, 32.0)),
    )
}

/// yuksek yuzeyin ustune ince acik cizgi (derinlik golge ile degil)
fn top_highlight(ui: &Ui, rect: Rect) {
    ui.painter().line_segment(
        [rect.left_top() + vec2(8.0, 0.75), rect.right_top() + vec2(-8.0, 0.75)],
        Stroke::new(1.0_f32, Color32::from_white_alpha(28)),
    );
}

// ---------------- Tus kapagi ----------------
#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Normal,
    Dim,
    /// basili (kehribar: arkadan aydinlatilmis tus)
    Lit,
    /// daha once basildi
    Seen,
}

pub struct Cap<'a> {
    pub main: &'a str,
    pub sub: &'a str,
    pub selected: bool,
    pub tone: Tone,
    pub enabled: bool,
}

pub fn fit_text(ui: &Ui, pos: Pos2, text: &str, mut size: f32, color: Color32, max_w: f32) {
    let painter = ui.painter();
    let g = painter.layout_no_wrap(text.to_string(), FontId::proportional(size), color);
    if g.size().x > max_w && g.size().x > 0.0 {
        size = (size * max_w / g.size().x).max(9.0);
    }
    painter.text(pos, Align2::CENTER_CENTER, text, FontId::proportional(size), color);
}

pub fn draw_cap(ui: &Ui, rect: Rect, resp: &Response, cap: &Cap) {
    let p = ui.painter();
    let fill = if resp.hovered() && cap.enabled { HOVER() } else { KEY_TOP() };
    p.rect(rect, 10.0, fill, Stroke::new(if cap.selected { 2.0_f32 } else { 1.0 }, if cap.selected { ACCENT() } else { HAIRLINE() }));
    let fg = if cap.enabled { TEXT() } else { MUTED() };
    let c = rect.center();
    if cap.sub.is_empty() {
        fit_text(ui, c, cap.main, 13.0, fg, rect.width() - 8.0);
    } else {
        fit_text(ui, c - vec2(0.0, 7.0), cap.main, 13.0, fg, rect.width() - 8.0);
        fit_text(ui, c + vec2(0.0, 10.0), cap.sub, 9.0, MUTED(), rect.width() - 8.0);
    }
}

// ---------------- Kenar menu ----------------
#[derive(Clone, Copy)]
pub enum Icon {
    Keys,
    Macro,
    Matrix,
    More,
    Plugin,
    Screen,
    None,
}

/// Tek set: 16px kutu, 1.5 cizgi
fn draw_icon(ui: &Ui, icon: Icon, c: Pos2, col: Color32) {
    let p = ui.painter();
    let st = Stroke::new(1.5_f32, col);
    let line = |a: Pos2, b: Pos2| {
        p.line_segment([a, b], st);
    };
    match icon {
        Icon::Keys => {
            p.rect_stroke(Rect::from_center_size(c, vec2(15.0, 10.0)), 2.5, st);
            line(c + vec2(-4.0, -1.5), c + vec2(-1.5, -1.5));
            line(c + vec2(1.5, -1.5), c + vec2(4.0, -1.5));
            line(c + vec2(-4.0, 1.8), c + vec2(4.0, 1.8));
        }
        Icon::Macro => {
            p.circle_stroke(c, 7.5, st);
            p.add(Shape::closed_line(vec![c + vec2(-1.8, -3.2), c + vec2(-1.8, 3.2), c + vec2(3.4, 0.0)], st));
        }
        Icon::Matrix => {
            for (dx, dy) in [(-3.6, -3.6), (3.6, -3.6), (-3.6, 3.6), (3.6, 3.6)] {
                p.rect_stroke(Rect::from_center_size(c + vec2(dx, dy), vec2(5.5, 5.5)), 1.5, st);
            }
        }
        Icon::Plugin => {
            p.rect_stroke(Rect::from_center_size(c + vec2(0.0, 2.5), vec2(9.0, 7.0)), 2.0, st);
            line(c + vec2(-2.0, -6.0), c + vec2(-2.0, -1.0));
            line(c + vec2(2.0, -6.0), c + vec2(2.0, -1.0));
            line(c + vec2(0.0, 6.0), c + vec2(0.0, 8.0));
        }
        Icon::Screen => {
            p.rect_stroke(Rect::from_center_size(c + vec2(0.0, -1.0), vec2(15.0, 10.0)), 2.0, st);
            line(c + vec2(-3.0, 6.5), c + vec2(3.0, 6.5));
        }
        Icon::More => {
            for i in -1..=1 {
                p.circle_filled(c + vec2(i as f32 * 5.0, 0.0), 1.4, col);
            }
        }
        Icon::None => {}
    }
}

/// Kenar menu satiri: 36 yuksek (alt satir 32), ikonlar tek kolonda, etiketler tek hizada
pub fn nav_item(ui: &mut Ui, icon: Icon, label: &str, active: bool, sub: bool) -> Response {
    let h = if sub { 32.0 } else { 36.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let bg = if active { SURFACE_HI() } else { BG().lerp_to_gamma(SURFACE(), t) };
    ui.painter().rect_filled(rect, 8.0, bg);
    if active {
        top_highlight(ui, rect);
    }
    let col = if active || resp.hovered() { TEXT() } else { MUTED() };
    draw_icon(ui, icon, Pos2::new(rect.left() + 20.0, rect.center().y), col);
    let font = if active { medium(14.0) } else { FontId::proportional(14.0) };
    ui.painter().text(Pos2::new(rect.left() + 40.0, rect.center().y), Align2::LEFT_CENTER, label, font, col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Kucuk marka isareti: 2x2 tus, biri kehribar (yanan tus)
pub fn logo_mark(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::hover());
    let p = ui.painter();
    // govde
    p.rect_filled(rect, 5.0, Color32::from_rgb(0x1f, 0x1f, 0x22));
    p.rect_stroke(rect, 5.0, Stroke::new(1.0_f32, Color32::from_rgb(0x3a, 0x3a, 0x3e)));
    // ekran + kehribar cubuklar
    let scr = Rect::from_min_size(rect.min + vec2(3.0, 3.0), vec2(14.0, 6.0));
    p.rect_filled(scr, 1.5, Color32::from_rgb(8, 8, 10));
    for (i, h) in [2.5_f32, 4.0, 3.0, 3.8].iter().enumerate() {
        let b = Rect::from_min_size(vec2(scr.min.x + 1.6 + i as f32 * 3.1, scr.max.y - 1.0 - h).to_pos2(), vec2(1.7, *h));
        p.rect_filled(b, 0.6, ACCENT());
    }
    // 2x3 tus
    for r in 0..2 {
        for c in 0..3 {
            let k = Rect::from_min_size(rect.min + vec2(3.0 + c as f32 * 4.9, 11.0 + r as f32 * 3.6), vec2(3.6, 2.8));
            p.rect_filled(k, 0.9, if r == 1 && c == 2 { ACCENT() } else { TEXT() });
        }
    }
}

/// Alt paneldeki kategori sekmesi (yatay satir, yazi genisligine gore)
pub fn cat_tab(ui: &mut Ui, label: &str, active: bool) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(14.0), TEXT());
    let (rect, resp) = ui.allocate_exact_size(vec2(g.size().x + 24.0, 32.0), Sense::click());
    let t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
    let bg = if active { SURFACE_HI() } else { BG().lerp_to_gamma(SURFACE(), t) };
    ui.painter().rect_filled(rect, 8.0, bg);
    if active {
        top_highlight(ui, rect);
    }
    let c = if active || resp.hovered() { TEXT() } else { MUTED() };
    let font = if active { medium(14.0) } else { FontId::proportional(14.0) };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, font, c);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Katman secici: tek kap icinde bolmeler (ic yaricap 8 + dolgu 4 = dis 12)
pub fn segmented(ui: &mut Ui, count: usize, sel: &mut usize) {
    let (cell_w, cell_h, pad, gap) = (40.0, 28.0, 4.0, 4.0);
    let total = vec2(pad * 2.0 + count as f32 * cell_w + count.saturating_sub(1) as f32 * gap, cell_h + pad * 2.0);
    let (rect, _) = ui.allocate_exact_size(total, Sense::hover());
    ui.painter().rect_filled(rect, 12.0, SURFACE());
    ui.painter().rect_stroke(rect, 12.0, Stroke::new(1.0_f32, HAIRLINE()));
    for i in 0..count {
        let cell = Rect::from_min_size(rect.min + vec2(pad + i as f32 * (cell_w + gap), pad), vec2(cell_w, cell_h));
        let resp = ui.interact(cell, ui.id().with(("seg", i)), Sense::click());
        let active = *sel == i;
        if active {
            ui.painter().rect_filled(cell, 8.0, SURFACE_HI());
            top_highlight(ui, cell);
        } else if resp.hovered() {
            ui.painter().rect_filled(cell, 8.0, SURFACE_HI().linear_multiply(0.5));
        }
        let c = if active || resp.hovered() { TEXT() } else { MUTED() };
        let font = if active { medium(14.0) } else { FontId::proportional(14.0) };
        ui.painter().text(cell.center(), Align2::CENTER_CENTER, i.to_string(), font, c);
        if resp.clicked() {
            *sel = i;
        }
    }
}

/// Numara secici (cok sayida girisi olan listeler icin, satir sonunda sarar)
pub fn pills(ui: &mut Ui, count: usize, sel: &mut usize) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for i in 0..count {
            let (rect, resp) = ui.allocate_exact_size(vec2(36.0, 32.0), Sense::click());
            let active = *sel == i;
            let t = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered(), 0.12);
            let bg = if active { SURFACE_HI() } else { SURFACE().lerp_to_gamma(SURFACE_HI(), t) };
            ui.painter().rect_filled(rect, 8.0, bg);
            ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0_f32, HAIRLINE()));
            if active {
                top_highlight(ui, rect);
            }
            let c = if active || resp.hovered() { TEXT() } else { MUTED() };
            let font = if active { medium(14.0) } else { FontId::proportional(14.0) };
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, i.to_string(), font, c);
            if resp.clicked() {
                *sel = i;
            }
        }
    });
}

pub fn status_dot(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
}

/// Ust menudeki ikon dugmesi
pub fn top_icon(ui: &mut Ui, rect: Rect, icon: Icon, active: bool) -> Response {
    let resp = ui.interact(rect, ui.id().with(("top", rect.min.x as i32)), Sense::click());
    let col = if active { ACCENT() } else if resp.hovered() { TEXT() } else { MUTED() };
    draw_icon(ui, icon, rect.center(), col);
    if active {
        ui.painter().line_segment([rect.left_bottom(), rect.right_bottom()], Stroke::new(2.0_f32, ACCENT()));
    }
    resp
}

/// Sol alt menu satiri
pub fn menu_row(ui: &mut Ui, text: &str, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
    let col = if active { ACCENT() } else if resp.hovered() { TEXT() } else { MUTED() };
    if active {
        ui.painter().rect_filled(rect, 4.0, SURFACE_HI());
    }
    ui.painter().text(rect.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, text, medium(13.0), col);
    resp
}

/// Egik pad izdusumu (mockup ile ayni: x ekseninde 0.3 radyan). `flat`: duz tus.
#[derive(Clone, Copy)]
pub struct Persp {
    pub cx: f32,
    pub top: f32,
    pub h: f32,
}

impl Persp {
    pub fn point(&self, p: Pos2, z: f32) -> Pos2 {
        let (sa, ca) = 0.3_f32.sin_cos();
        let cy = self.top + self.h / 2.0;
        let y = p.y - cy;
        let dist = self.h * 3.0;
        let k = dist / (dist - (y * sa + z * ca));
        Pos2::new(self.cx + (p.x - self.cx) * k, cy + (y * ca - z * sa) * k)
    }

    /// Yuvarlak koseli dikdortgenin izdusumu (disbukey cokgen)
    pub fn ring(&self, r: Rect, round: f32, z: f32) -> Vec<Pos2> {
        let corners = [
            (r.right_top() + vec2(-round, round), -90.0_f32),
            (r.right_bottom() + vec2(-round, -round), 0.0),
            (r.left_bottom() + vec2(round, -round), 90.0),
            (r.left_top() + vec2(round, round), 180.0),
        ];
        corners
            .iter()
            .flat_map(|&(c, a0)| (0..4).map(move |s| (c, (a0 + s as f32 * 30.0).to_radians())))
            .map(|(c, a)| self.point(c + round * vec2(a.cos(), a.sin()), z))
            .collect()
    }
}

fn poly(p: &egui::Painter, mut pts: Vec<Pos2>, fill: Color32, line: Color32) {
    pts.dedup_by(|a, b| a.distance(*b) < 1.0);
    if pts.len() > 2 && pts[0].distance(pts[pts.len() - 1]) < 1.0 {
        pts.pop();
    }
    if pts.len() < 3 {
        return;
    }
    p.add(egui::Shape::convex_polygon(pts, fill, Stroke::new(1.0_f32, line)));
}

/// Iki halka arasindaki yan yuzler; isik sol ustten
fn walls(p: &egui::Painter, lo: &[Pos2], hi: &[Pos2], base: Color32) {
    let n = lo.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| (lo[a].y + lo[(a + 1) % n].y).total_cmp(&(lo[b].y + lo[(b + 1) % n].y)));
    for i in order {
        let j = (i + 1) % n;
        let normal = vec2(lo[j].y - lo[i].y, lo[i].x - lo[j].x).normalized();
        let m = 1.0 + 0.22 * -normal.x - 0.18 * normal.y;
        let f = |c: u8| (c as f32 * m).clamp(0.0, 255.0) as u8;
        let col = Color32::from_rgb(f(base.r()), f(base.g()), f(base.b()));
        let mut mesh = egui::Mesh::default();
        for q in [lo[i], lo[j], hi[j], hi[i]] {
            mesh.colored_vertex(q, col);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        p.add(egui::Shape::mesh(mesh));
    }
}

/// Pad govdesi
pub fn case3d(ui: &Ui, pr: Persp, r: Rect, depth: f32) {
    let p = ui.painter();
    let (side, face) = if is_light() {
        (Color32::from_rgb(128, 132, 141), Color32::from_rgb(0xae, 0xb2, 0xba))
    } else {
        (Color32::from_rgb(44, 46, 52), Color32::from_rgb(0x3a, 0x3d, 0x44))
    };
    let outer = r.expand(depth * 0.4);
    let top = pr.ring(outer, depth * 1.6, 0.0);
    poly(p, pr.ring(outer.translate(vec2(0.0, depth)), depth * 2.0, -depth * 2.5), Color32::from_black_alpha(90), Color32::TRANSPARENT);
    walls(p, &pr.ring(outer, depth * 1.6, -depth * 2.0), &top, side);
    poly(p, top, face, Color32::from_white_alpha(60));
    poly(p, pr.ring(r.shrink(depth * 0.3), depth, 0.0), Color32::from_rgb(0x0c, 0x0d, 0x10), Color32::from_black_alpha(160));
}

/// Pudding keycap: LED rengine boyanmis sutlu yan yuzler, koyu ust yuz, beyaz yazi.
pub fn key3d(ui: &Ui, pr: Persp, r: Rect, resp: &Response, cap: &Cap, led: Option<Color32>, _depth: f32) {
    // basiliyken yumusakca coker, birakinca yaylanarak oturur
    let held = matches!(cap.tone, Tone::Lit) || resp.is_pointer_button_down_on() || resp.clicked();
    let now = ui.input(|i| i.time);
    let id = resp.id.with("press");
    let (mut was, mut since): (bool, f64) = ui.ctx().data(|d| d.get_temp(id)).unwrap_or((false, -10.0));
    if was != held {
        was = held;
        since = now;
        ui.ctx().data_mut(|d| d.insert_temp(id, (was, since)));
    }
    let dt = (now - since) as f32;
    let down = if held {
        1.0 - (1.0 - (dt / 0.07).min(1.0)).powi(3)
    } else {
        (-dt / 0.095).exp() * (dt / 0.048).cos()
    };
    if dt < 0.45 {
        ui.ctx().request_repaint();
    }
    let hot = ui.ctx().animate_bool_with_time(resp.id.with("hot3d"), resp.hovered(), 0.12);
    let p = ui.painter();
    let u = r.width().min(r.height());
    let r = r.shrink(u * 0.015);
    let z = u * (0.28 - 0.17 * down);
    let top = Rect::from_min_max(r.min + vec2(u * 0.11, u * 0.05), r.max - vec2(u * 0.11, u * 0.14));
    let lo = pr.ring(r, u * 0.11, 0.0);
    let hi = pr.ring(top, u * 0.11, z);
    if let Some(l) = led {
        for (grow, a) in [(0.14, 18), (0.08, 34), (0.035, 60)] {
            let c = Color32::from_rgba_unmultiplied(l.r(), l.g(), l.b(), a);
            poly(p, pr.ring(r.expand(u * grow), u * (0.16 + grow), 0.0), c, Color32::TRANSPARENT);
        }
    }
    let skirt = match led {
        Some(l) => l.lerp_to_gamma(Color32::WHITE, 0.05),
        None if is_light() => Color32::from_rgb(196, 199, 205),
        None => Color32::from_rgb(104, 106, 114),
    };
    poly(p, lo.clone(), skirt, skirt);
    walls(p, &lo, &hi, skirt);
    let face = match cap.tone {
        Tone::Lit => Color32::from_rgb(0x55, 0x55, 0x5a),
        _ => Color32::from_rgb(0x1c, 0x1c, 0x1e).lerp_to_gamma(Color32::from_rgb(0x34, 0x34, 0x38), hot),
    };
    let edge = if cap.selected { Stroke::new(2.5_f32, Color32::WHITE) } else { Stroke::new(1.0_f32, led.unwrap_or(Color32::from_white_alpha(40))) };
    p.add(egui::Shape::convex_polygon(hi, face, edge));
    let fg = match cap.tone {
        Tone::Seen => Color32::from_rgb(0xff, 0xc1, 0x5e),
        Tone::Dim => Color32::from_rgb(0x80, 0x82, 0x88),
        _ if !cap.enabled => Color32::from_rgb(0x80, 0x82, 0x88),
        _ => Color32::WHITE,
    };
    let c = pr.point(top.center(), z);
    let size = (u * if cap.main.chars().count() > 4 { 0.17 } else { 0.22 }).clamp(10.0, 30.0);
    let max_w = top.width() * 0.9;
    if cap.sub.is_empty() {
        let mut fs = size;
        let galley = loop {
            let mut job = egui::text::LayoutJob::simple(cap.main.to_string(), medium(fs), fg, max_w);
            job.halign = egui::Align::Center;
            let g = ui.fonts(|f| f.layout_job(job));
            if g.rows.len() <= 3 || fs <= 9.0 {
                break g;
            }
            fs -= 1.0;
        };
        p.galley(c - vec2(0.0, galley.size().y / 2.0), galley, fg);
    } else {
        fit_text(ui, c - vec2(0.0, size * 0.4), cap.main, size, fg, max_w);
        fit_text(ui, c + vec2(0.0, size * 0.72), cap.sub, (size * 0.55).max(8.0), fg.linear_multiply(0.75), max_w);
    }
}
