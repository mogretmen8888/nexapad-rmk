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
    if is_light() { Color32::from_rgb(0xc6, 0xcc, 0xd1) } else { Color32::from_rgb(0x25, 0x2a, 0x4e) }
}
#[allow(non_snake_case)]
pub fn PANEL() -> Color32 {
    if is_light() { Color32::from_rgb(0xd5, 0xd9, 0xdc) } else { Color32::from_rgb(0x1b, 0x1f, 0x3b) }
}
#[allow(non_snake_case)]
pub fn SURFACE() -> Color32 {
    if is_light() { Color32::from_rgb(0xe2, 0xe5, 0xe7) } else { Color32::from_rgb(0x2c, 0x32, 0x5c) }
}
#[allow(non_snake_case)]
pub fn SURFACE_HI() -> Color32 {
    if is_light() { Color32::from_rgb(0xb6, 0xbd, 0xc3) } else { Color32::from_rgb(0x3b, 0x42, 0x74) }
}
#[allow(non_snake_case)]
pub fn HAIRLINE() -> Color32 {
    if is_light() { Color32::from_rgb(0xaa, 0xb1, 0xb8) } else { Color32::from_rgb(0x3c, 0x42, 0x70) }
}
#[allow(non_snake_case)]
pub fn BORDER() -> Color32 {
    if is_light() { Color32::from_rgb(0xaa, 0xb1, 0xb8) } else { Color32::from_rgb(0x3c, 0x42, 0x70) }
}
#[allow(non_snake_case)]
pub fn TEXT() -> Color32 {
    if is_light() { Color32::from_rgb(0x1d, 0x25, 0x2c) } else { Color32::from_rgb(0xe8, 0xeb, 0xff) }
}
#[allow(non_snake_case)]
pub fn TEXT_DIM() -> Color32 {
    if is_light() { Color32::from_rgb(0x38, 0x43, 0x4d) } else { Color32::from_rgb(0xc3, 0xc8, 0xee) }
}
#[allow(non_snake_case)]
pub fn MUTED() -> Color32 {
    if is_light() { Color32::from_rgb(0x52, 0x5d, 0x67) } else { Color32::from_rgb(0x95, 0x9c, 0xc9) }
}
#[allow(non_snake_case)]
pub fn ACCENT() -> Color32 {
    if is_light() { Color32::from_rgb(0xb9, 0x45, 0x0f) } else { Color32::from_rgb(0x78, 0xeb, 0xff) }
}
#[allow(non_snake_case)]
pub fn ON_ACCENT() -> Color32 {
    if is_light() { Color32::from_rgb(0xff, 0xff, 0xff) } else { Color32::from_rgb(0x10, 0x23, 0x3a) }
}
#[allow(non_snake_case)]
pub fn OK() -> Color32 {
    if is_light() { Color32::from_rgb(0x18, 0x7a, 0x4a) } else { Color32::from_rgb(0x5b, 0xe0, 0xa0) }
}
#[allow(non_snake_case)]
pub fn WARN() -> Color32 {
    if is_light() { Color32::from_rgb(0xb9, 0x45, 0x0f) } else { Color32::from_rgb(0x78, 0xeb, 0xff) }
}
#[allow(non_snake_case)]
pub fn ERR() -> Color32 {
    if is_light() { Color32::from_rgb(0xb3, 0x20, 0x2a) } else { Color32::from_rgb(0xff, 0x7a, 0x85) }
}
#[allow(non_snake_case)]
pub fn KEY_BASE() -> Color32 {
    if is_light() { Color32::from_rgb(0xa9, 0xb0, 0xb4) } else { Color32::from_rgb(0x2b, 0x31, 0x60) }
}
#[allow(non_snake_case)]
pub fn KEY_TOP() -> Color32 {
    if is_light() { Color32::from_rgb(0xf4, 0xf5, 0xf3) } else { Color32::from_rgb(0x44, 0x4c, 0x84) }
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
    if is_light() { Color32::from_rgb(0xc9, 0xce, 0xd3) } else { Color32::from_rgb(0x45, 0x4d, 0x86) }
}
#[allow(non_snake_case)]
pub fn ACTIVE() -> Color32 {
    if is_light() { Color32::from_rgb(0xbc, 0xc3, 0xc9) } else { Color32::from_rgb(0x52, 0x5b, 0x99) }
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
    let hot = ui.ctx().animate_bool_with_time(resp.id.with("hot"), resp.hovered() && cap.enabled, 0.12);
    let painter = ui.painter();
    let md = rect.width().min(rect.height());
    let r = (md * 0.14).clamp(6.0, 10.0);
    let pad = (md * 0.07).max(3.0);
    let alpha = if cap.enabled { 1.0 } else { 0.45 };

    painter.rect_filled(rect.translate(vec2(0.0, 2.0)), r, Color32::from_black_alpha(110));
    painter.rect_filled(rect, r, KEY_BASE());
    let top = Rect::from_min_max(rect.min + vec2(pad, pad * 0.8), rect.max - vec2(pad, pad * 2.2));
    let (face, fg, sub_fg) = match cap.tone {
        Tone::Normal => (KEY_TOP().lerp_to_gamma(KEY_TOP_HOT(), hot), ACCENT(), MUTED()),
        Tone::Dim => (KEY_TOP_DIM().lerp_to_gamma(KEY_TOP(), hot), MUTED(), MUTED()),
        Tone::Lit => (ACCENT(), ON_ACCENT(), ON_ACCENT()),
        Tone::Seen => (ON_ACCENT().lerp_to_gamma(ACCENT(), 0.35), TEXT(), TEXT()),
    };
    painter.rect_filled(top, r - 2.0, face.linear_multiply(alpha));
    painter.rect_stroke(top, r - 2.0, Stroke::new(1.0_f32, Color32::from_white_alpha(20)));
    if cap.selected {
        painter.rect_stroke(rect.expand(1.5), r + 1.5, Stroke::new(2.0_f32, ACCENT()));
    }

    let scale = (top.width() / 52.0).clamp(0.8, 1.45);
    let len = cap.main.chars().count();
    let base = match len {
        0 | 1 => 22.0,
        2 => 19.0,
        3..=4 => 16.0,
        5..=6 => 14.0,
        _ => 12.0,
    } * scale;
    let max_w = top.width() - 8.0;
    let fgc = fg.linear_multiply(alpha);
    if cap.sub.is_empty() {
        fit_text(ui, top.center(), cap.main, base, fgc, max_w);
    } else {
        fit_text(ui, top.center() - vec2(0.0, top.height() * 0.1), cap.main, base, fgc, max_w);
        fit_text(ui, Pos2::new(top.center().x, top.bottom() - top.height() * 0.19), cap.sub, 11.0, sub_fg.linear_multiply(alpha), max_w);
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

/// 3D pad: ust kenar hafif daralir (perspektif)
#[derive(Clone, Copy)]
pub struct Persp {
    pub cx: f32,
    pub top: f32,
    pub h: f32,
}

impl Persp {
    pub fn quad(&self, r: Rect, dy: f32) -> Vec<Pos2> {
        [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()]
            .iter()
            .map(|p| {
                let k = 0.965 + 0.035 * ((p.y - self.top) / self.h).clamp(0.0, 1.0);
                Pos2::new(self.cx + (p.x - self.cx) * k, p.y + dy)
            })
            .collect()
    }
}

fn poly(p: &egui::Painter, pts: Vec<Pos2>, fill: Color32, line: Color32) {
    p.add(egui::Shape::convex_polygon(pts, fill, Stroke::new(1.0_f32, line)));
}

/// Pad govdesi (kalinligi olan plaka)
pub fn case3d(ui: &Ui, pr: Persp, r: Rect, depth: f32) {
    let p = ui.painter();
    let (side, top) = if is_light() {
        (Color32::from_rgb(0x59, 0x62, 0x6a), Color32::from_rgb(0x9d, 0xa5, 0xac))
    } else {
        (Color32::from_rgb(0x10, 0x13, 0x28), Color32::from_rgb(0x30, 0x37, 0x66))
    };
    poly(p, pr.quad(r, depth * 1.8), Color32::from_black_alpha(60), Color32::TRANSPARENT);
    poly(p, pr.quad(r, depth), side, side);
    poly(p, pr.quad(r, 0.0), top, HAIRLINE());
}

/// Tek 3D tus. `led` varsa koyu temada alttan vurur ve cami boyar.
pub fn key3d(ui: &Ui, pr: Persp, r: Rect, resp: &Response, cap: &Cap, led: Option<Color32>, depth: f32) {
    let hot = ui.ctx().animate_bool_with_time(resp.id.with("hot3d"), resp.hovered(), 0.12);
    let down = ui.ctx().animate_bool_with_time(resp.id.with("down"), matches!(cap.tone, Tone::Lit) || resp.is_pointer_button_down_on(), 0.06);
    let lift = -depth * (1.0 - 0.7 * down);
    let p = ui.painter();
    let tint = |c: Color32, t: f32| led.map_or(c, |l| c.lerp_to_gamma(l, t));
    if let Some(l) = led {
        for (grow, a) in [(7.0, 22), (3.5, 48)] {
            poly(p, pr.quad(r.expand(grow), 0.0), Color32::from_rgba_unmultiplied(l.r(), l.g(), l.b(), a), Color32::TRANSPARENT);
        }
    }
    let (face, fg) = match cap.tone {
        Tone::Lit => (ACCENT(), ON_ACCENT()),
        Tone::Seen => (KEY_TOP().lerp_to_gamma(ACCENT(), 0.4), TEXT()),
        Tone::Dim => (KEY_TOP_DIM(), MUTED()),
        Tone::Normal => (tint(KEY_TOP().lerp_to_gamma(KEY_TOP_HOT(), hot), 0.32), TEXT()),
    };
    let side = tint(KEY_BASE(), 0.55);
    let base = pr.quad(r, 0.0);
    let top = pr.quad(r, lift);
    // yan yuzler: her kenar icin bir dortgen
    for i in [1, 3, 2] {
        let j = (i + 1) % 4;
        poly(p, vec![top[i], top[j], base[j], base[i]], side, side);
    }
    let edge = if cap.selected { ACCENT() } else { Color32::from_white_alpha(if is_light() { 180 } else { 60 }) };
    p.add(egui::Shape::convex_polygon(top.clone(), face, Stroke::new(if cap.selected { 2.5_f32 } else { 1.0 }, edge)));
    let c = Pos2::new((top[0].x + top[1].x + top[2].x + top[3].x) / 4.0, (top[0].y + top[2].y) / 2.0);
    let size = (r.height().min(r.width()) * if cap.main.chars().count() > 4 { 0.2 } else { 0.27 }).clamp(11.0, 34.0);
    let max_w = r.width() * 0.8;
    if cap.sub.is_empty() {
        fit_text(ui, c, cap.main, size, fg, max_w);
    } else {
        fit_text(ui, c - vec2(0.0, size * 0.4), cap.main, size, fg, max_w);
        fit_text(ui, c + vec2(0.0, size * 0.75), cap.sub, (size * 0.55).max(9.0), fg.linear_multiply(0.75), max_w);
    }
}
