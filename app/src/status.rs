//! Basliktaki baglanti ve sarj simgeleri (assets/status: 48x48 RGBA)
use crate::paint::{bezier, bold, layer, rect, reg, text, Theme};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, TextureHandle, Ui};

#[allow(dead_code)] // Bluetooth ve 2.4 GHz: ileride yapilacak kablosuz pad icin
#[derive(Clone, Copy)]
pub enum Link {
    Usb,
    Bluetooth,
    Radio,
}

#[derive(Clone, Copy)]
pub struct Battery {
    pub level: u8,
    pub charging: bool,
}

macro_rules! icon {
    ($n:literal) => {
        ($n, include_bytes!(concat!("../assets/status/", $n, ".rgba")).as_slice())
    };
}

const ICONS: [(&str, &[u8]); 8] = [
    icon!("conn_wired_usb"),
    icon!("conn_bluetooth"),
    icon!("conn_24ghz"),
    icon!("bat_100"),
    icon!("bat_75"),
    icon!("bat_50"),
    icon!("bat_20"),
    icon!("bat_charging"),
];

/// acik temada gri cizgiler yazi rengine boyanir; kirmizi / bej vurgu kalir
fn texture(ctx: &egui::Context, i: usize, ink: Color32) -> TextureHandle {
    let id = Id::new(("status-icon", i, ink));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let mut px = ICONS[i].1.to_vec();
    for p in px.chunks_exact_mut(4) {
        if p[0].abs_diff(p[1]) < 16 && p[1].abs_diff(p[2]) < 16 {
            (p[0], p[1], p[2]) = (ink.r(), ink.g(), ink.b());
        }
    }
    let img = egui::ColorImage::from_rgba_unmultiplied([48, 48], &px);
    let t = ctx.load_texture(ICONS[i].0, img, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

fn item(ui: &mut Ui, t: Theme, x: f32, y: f32, icon: usize, title: &str, body: &str) {
    let area = rect(x, y - 16.0, 32.0, 32.0);
    let r = ui.interact(area, Id::new(("status", x as i32)), Sense::click());
    if r.hovered() {
        ui.painter().rect_filled(area, 16.0, t.seg);
    }
    let tex = texture(ui.ctx(), icon, t.text);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    ui.painter().image(tex.id(), Rect::from_center_size(area.center(), vec2(22.0, 22.0)), uv, Color32::WHITE);
    let a = ui.ctx().animate_bool_with_time(Id::new(("status-pop", x as i32)), r.hovered(), 0.18);
    if a <= 0.0 {
        return;
    }
    let k = bezier(0.3, 0.8, 0.25, 1.0, a);
    // aciklama yoksa tek satirlik kucuk balon
    let (pw, ph) = if body.is_empty() { (crate::paint::width(ui, title, bold(15.0)) + 36.0, 46.0) } else { (320.0, 78.0) };
    let pop = rect(x - 20.0, area.bottom() + 12.0 - 10.0 * (1.0 - k), pw, ph);
    let l = layer(ui, ui.clip_rect(), k);
    l.painter().rect_filled(pop, 16.0, t.panel);
    l.painter().rect_stroke(pop, 16.0, Stroke::new(1.0_f32, t.seg));
    text(&l, pop.min + vec2(18.0, if body.is_empty() { 23.0 } else { 24.0 }), Align2::LEFT_CENTER, title, bold(15.0), t.text);
    text(&l, pop.min + vec2(18.0, 53.0), Align2::LEFT_CENTER, body, reg(13.0), t.mute);
}

pub fn draw(ui: &mut Ui, t: Theme, x: f32, y: f32, link: Link, connected: bool, battery: Option<Battery>) {
    let (icon, body) = match link {
        Link::Usb => (0, "USB ile bağlı."),
        Link::Bluetooth => (1, "Bluetooth ile bağlı."),
        Link::Radio => (2, "2.4 GHz ile bağlı."),
    };
    item(ui, t, x, y, icon, if connected { body } else { "Bağlı değil." }, "");
    // sarj simgesi yalnizca pilli (kablosuz) padde
    let Some(b) = battery else { return };
    let (icon, body) = match (b.charging, b.level) {
        (true, l) => (7, format!("Şarj oluyor: %{l}")),
        (_, l @ 88..) => (3, format!("Pil: %{l}")),
        (_, l @ 63..) => (4, format!("Pil: %{l}")),
        (_, l @ 36..) => (5, format!("Pil: %{l}")),
        (_, l) => (6, format!("Pil düşük: %{l}. Şarja takın.")),
    };
    item(ui, t, x + 38.0, y, icon, "Şarj durumu", &body);
}

/// --simge-test: kablosuz simgeleri sirayla gosterir
pub fn preview(ctx: &egui::Context) -> Option<(Link, Battery)> {
    if !std::env::args().any(|a| a == "--simge-test") {
        return None;
    }
    let n = (ctx.input(|i| i.time) / 3.0) as usize;
    ctx.request_repaint_after(std::time::Duration::from_millis(500));
    let (level, charging) = [(100, false), (75, false), (50, false), (20, false), (60, true)][n % 5];
    Some((if n / 5 % 2 == 0 { Link::Bluetooth } else { Link::Radio }, Battery { level, charging }))
}
