//! Ozel baslik cubugu: NEXASTUDIO (giris), cihaz, yeni surum, tema, isik, ayarlar, pencere dugmeleri.
use crate::paint::*;
use crate::{home, App};
use eframe::egui::{self, vec2, Color32, CursorIcon, Id, Pos2, Rect, ResizeDirection, Sense, Stroke, Ui, Vec2, ViewportCommand};

/// Cubuk yuksekligi (tasarim birimi): 1032 + 48 = 1080
pub const BAR: f32 = 48.0;

/// Tasarim alaninin penceredeki yeri: cubugun altinda ortalanir
pub fn canvas_offset(screen: Vec2) -> Vec2 {
    ((screen - vec2(W, H + BAR)) / 2.0).max(Vec2::ZERO) + vec2(0.0, BAR)
}

/// Cercevesiz pencerede kenardan boyutlandirma
pub fn resize_edges(ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().maximized == Some(true)) {
        return;
    }
    let Some(p) = ctx.input(|i| i.pointer.latest_pos()) else { return };
    let r = ctx.screen_rect();
    let m = 6.0 / ctx.zoom_factor();
    let (l, rt, t, b) = (p.x <= r.left() + m, p.x >= r.right() - m, p.y <= r.top() + m, p.y >= r.bottom() - m);
    use ResizeDirection as D;
    let (dir, cursor) = match (l, rt, t, b) {
        (true, _, true, _) => (D::NorthWest, CursorIcon::ResizeNorthWest),
        (_, true, true, _) => (D::NorthEast, CursorIcon::ResizeNorthEast),
        (true, _, _, true) => (D::SouthWest, CursorIcon::ResizeSouthWest),
        (_, true, _, true) => (D::SouthEast, CursorIcon::ResizeSouthEast),
        (true, ..) => (D::West, CursorIcon::ResizeWest),
        (_, true, ..) => (D::East, CursorIcon::ResizeEast),
        (_, _, true, _) => (D::North, CursorIcon::ResizeNorth),
        (_, _, _, true) => (D::South, CursorIcon::ResizeSouth),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

impl App {
    pub(crate) fn title_bar(&mut self, ui: &mut Ui, t: Theme) {
        let screen = ui.ctx().screen_rect().size();
        let off = canvas_offset(screen);
        let bar = Rect::from_min_size(Pos2::ZERO - off, vec2(screen.x, BAR));
        let (left, right, y) = (bar.left(), bar.right(), bar.center().y);
        let clip = ui.clip_rect();
        ui.set_clip_rect(Rect::from_min_size(Pos2::ZERO - off, screen));
        let all = Rect::from_min_size(Pos2::ZERO - off, screen);
        if !self.wall.bar(ui, all, bar, self.settings.light_theme) {
            ui.painter().rect_filled(bar, 0.0, if self.settings.light_theme { t.panel } else { crate::paint::hex(0x111113) });
        }
        ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0_f32, t.line));
        if ui.is_enabled() {
            self.solid.push(bar);
        }
        let maximized = ui.input(|i| i.viewport().maximized == Some(true));
        // bos yer: surukle, cift tikla buyut (dugmeler sonra eklendigi icin ustte kalir)
        let drag = ui.interact(bar, Id::new("bar-drag"), Sense::click_and_drag());
        if drag.double_clicked() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        } else if drag.drag_started_by(egui::PointerButton::Primary) {
            ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
        }

        // sol: NEXASTUDIO giris ekranini acar
        let w = width(ui, "NEXASTUDIO", bold(17.0)) + 28.0;
        if button(ui, "bar-home", rect(left + 10.0, y - 17.0, w, 34.0), 17.0, CLEAR, "NEXASTUDIO", bold(17.0), t.text) {
            self.go_home();
        }
        if self.tab != home::HOME {
            let x = left + 10.0 + w + 14.0;
            ui.painter().vline(x - 7.0, (y - 11.0)..=(y + 11.0), Stroke::new(1.0_f32, t.seg));
            if button(ui, "bar-dev", rect(x, y - 16.0, 108.0, 32.0), 16.0, t.seg, "Nexapad", reg(15.0), t.text) {
                (self.tab, self.menu) = (0, 0);
            }
            // simdiki padler kablolu ve pilsiz
            let (link, battery) = match crate::status::preview(ui.ctx()) {
                Some((link, b)) => (link, Some(b)),
                None => (crate::status::Link::Usb, None),
            };
            crate::status::draw(ui, t, x + 118.0, y, link, self.connected, battery);
        }

        // sag: pencere dugmeleri
        let mut x = right;
        for kind in [2, 1, 0] {
            x -= 52.0;
            let r = rect(x, bar.top(), 52.0, BAR);
            let resp = ui.interact(r, Id::new(("bar-win", kind)), Sense::click());
            let mut color = t.text;
            if resp.hovered() {
                ui.painter().rect_filled(r, 0.0, if kind == 2 { RED } else { t.seg });
                if kind == 2 {
                    color = Color32::WHITE;
                }
            }
            let (c, s) = (r.center(), Stroke::new(1.5_f32, color));
            let p = ui.painter();
            match kind {
                0 => {
                    p.hline((c.x - 8.0)..=(c.x + 8.0), c.y, s);
                }
                1 if maximized => {
                    p.rect_stroke(Rect::from_min_size(c + vec2(-7.0, -4.0), vec2(11.0, 11.0)), 2.0, s);
                    p.line_segment([c + vec2(-3.0, -7.0), c + vec2(7.0, -7.0)], s);
                    p.line_segment([c + vec2(7.0, -7.0), c + vec2(7.0, 3.0)], s);
                }
                1 => {
                    p.rect_stroke(Rect::from_center_size(c, vec2(14.0, 14.0)), 2.0, s);
                }
                _ => {
                    p.line_segment([c + vec2(-7.0, -7.0), c + vec2(7.0, 7.0)], s);
                    p.line_segment([c + vec2(-7.0, 7.0), c + vec2(7.0, -7.0)], s);
                }
            }
            if resp.clicked() {
                let cmd = match kind {
                    0 => ViewportCommand::Minimized(true),
                    1 => ViewportCommand::Maximized(!maximized),
                    _ => ViewportCommand::Close,
                };
                ui.ctx().send_viewport_cmd(cmd);
                ui.ctx().request_repaint();
            }
        }
        ui.painter().vline(x - 8.0, (y - 11.0)..=(y + 11.0), Stroke::new(1.0_f32, t.seg));
        x -= 18.0;

        // ayarlar, isik, tema
        let rgb = self.light.is_some_and(|l| l.effect != 0 && l.brightness != 0);
        for (kind, tip) in [(0, "Ayarlar"), (1, if rgb { "Işık: Açık" } else { "Işık: Kapalı" }), (2, "Tema"), (3, "Arka plan")] {
            x -= 40.0;
            let p = hit(ui, ("bar-icon", kind), rect(x, y - 18.0, 36.0, 36.0));
            let active = kind == 0 && self.tab == 3;
            let fill = if active || p.resp.hovered() { t.seg } else { CLEAR };
            ui.painter().rect_filled(p.rect, 10.0, brighten(fill, p.glow));
            let c = p.rect.center();
            match kind {
                0 => gear(ui, c, t.text),
                1 => bulb(ui, c, if rgb { hex(0xd6ba94) } else { t.mute }),
                3 => picture(ui, c, t.text),
                _ if self.settings.light_theme => sun(ui, c, t.text),
                _ => moon(ui, c, t.text),
            }
            let clicked = p.resp.clicked();
            p.resp.on_hover_text(tip);
            if clicked {
                match kind {
                    0 => self.tab = 3,
                    1 => self.toggle_rgb(rgb),
                    3 => self.wall.show(),
                    _ => self.set_theme(!self.settings.light_theme),
                }
            }
        }
        self.update_popup(ui, t, x - 14.0, y - 16.0);
        ui.set_clip_rect(clip);
    }

    fn toggle_rgb(&mut self, on: bool) {
        let Some(mut l) = self.light else { return };
        if on {
            l.effect = 0;
        } else {
            l.effect = self.prev_effect;
            l.brightness = l.brightness.max(64);
        }
        self.change_base(l);
    }
}

/// duvar kagidi simgesi: cerceve, gunes, dag
fn picture(ui: &Ui, c: Pos2, color: Color32) {
    let (p, s) = (ui.painter(), Stroke::new(1.6_f32, color));
    p.rect_stroke(Rect::from_center_size(c, vec2(19.0, 16.0)), 3.0, s);
    p.circle_stroke(c + vec2(-3.5, -2.5), 2.0, s);
    p.line_segment([c + vec2(-6.0, 7.0), c + vec2(2.0, 0.0)], s);
    p.line_segment([c + vec2(2.0, 0.0), c + vec2(9.0, 6.0)], s);
}

fn gear(ui: &Ui, c: Pos2, color: Color32) {
    let (p, s) = (ui.painter(), Stroke::new(1.6_f32, color));
    p.circle_stroke(c, 6.5, s);
    p.circle_stroke(c, 2.2, s);
    for i in 0..8 {
        let d = egui::Vec2::angled(i as f32 * std::f32::consts::TAU / 8.0);
        p.line_segment([c + d * 7.0, c + d * 10.0], Stroke::new(2.4_f32, color));
    }
}

fn bulb(ui: &Ui, c: Pos2, color: Color32) {
    let (p, s) = (ui.painter(), Stroke::new(1.6_f32, color));
    p.circle_stroke(c + vec2(0.0, -3.0), 6.5, s);
    p.line_segment([c + vec2(-3.0, 6.0), c + vec2(3.0, 6.0)], s);
    p.line_segment([c + vec2(-2.0, 9.5), c + vec2(2.0, 9.5)], s);
}

fn sun(ui: &Ui, c: Pos2, color: Color32) {
    let (p, s) = (ui.painter(), Stroke::new(1.6_f32, color));
    p.circle_stroke(c, 4.5, s);
    for i in 0..8 {
        let d = egui::Vec2::angled(i as f32 * std::f32::consts::TAU / 8.0);
        p.line_segment([c + d * 7.0, c + d * 9.5], s);
    }
}

/// Hilal: dis yay + ic yay
fn moon(ui: &Ui, c: Pos2, color: Color32) {
    let a = |deg: f32| egui::Vec2::angled(deg.to_radians());
    let mut pts: Vec<Pos2> = (0..=24).map(|i| c + a(-10.0 + 290.0 * i as f32 / 24.0) * 8.5).collect();
    let (end, start) = (pts[24], pts[0]);
    let mid = c + a(-45.0) * -0.5;
    for i in 1..12 {
        let k = i as f32 / 12.0;
        let q = end.lerp(mid, k).lerp(mid.lerp(start, k), k);
        pts.push(q);
    }
    ui.painter().add(egui::Shape::closed_line(pts, Stroke::new(1.6_f32, color)));
}
