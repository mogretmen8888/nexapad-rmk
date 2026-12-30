//! Giris ekrani: ortada cihaz karti, sagda ayarlar / tema, guncelleme varsa "Yeni surum" penceresi.
use crate::paint::*;
use crate::views::pill;
use crate::{update, App};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Id, LayerId, Order, Rect, Sense, Stroke, Ui};

pub const HOME: usize = 4;

impl App {
    pub(crate) fn go_home(&mut self) {
        // tus testi vb. sekmeden cikis: main.rs test modunu kendisi kapatir
        (self.tab, self.confirm_test, self.update_open) = (HOME, false, false);
    }

    /// Cihaza girince ekran zeminden yumusakca acilir
    pub(crate) fn enter_fade(&mut self, ui: &Ui, t: Theme) {
        let Some(start) = self.entered else { return };
        let x = ((ui.input(|i| i.time) - start) / 0.24) as f32;
        if x >= 1.0 {
            self.entered = None;
            return;
        }
        let a = 1.0 - bezier(0.3, 0.8, 0.25, 1.0, x.max(0.0));
        ui.painter().rect_filled(rect(0.0, 64.0, W, H - 64.0), 0.0, t.bg.gamma_multiply(a));
        ui.ctx().request_repaint();
    }

    pub(crate) fn home_tab(&mut self, ui: &mut Ui, t: Theme) {
        text(ui, pos2(28.0, 32.0), Align2::LEFT_CENTER, "Nexapad", bold(17.0), t.text);
        let (clicked, w) = pill(ui, "h-set", W - 28.0, 14.0, "Ayarlar", t.seg, t.text, 16.0, 36.0);
        if clicked {
            self.tab = 3;
        }
        let light = self.settings.light_theme;
        let label = if light { "Açık tema" } else { "Koyu tema" };
        let (clicked, w2) = pill(ui, "h-theme", W - 36.0 - w, 14.0, label, t.seg, t.text, 16.0, 36.0);
        if clicked {
            self.set_theme(!light);
        }
        self.device_card(ui, t);
        self.update_popup(ui, t, W - 44.0 - w - w2);
    }

    fn device_card(&mut self, ui: &mut Ui, t: Theme) {
        let base = rect(720.0, 190.0, 480.0, 640.0);
        let p = hit(ui, "device", base);
        let hover = ui.ctx().animate_bool_with_time(Id::new("device-hover"), p.resp.hovered(), 0.22);
        let k = bezier(0.3, 0.8, 0.25, 1.0, hover);
        let card = p.rect;
        let fill = if self.settings.light_theme { mix(t.panel, t.cap, k) } else { mix(t.panel, t.seg, k) };
        ui.painter().rect_filled(card, 26.0, brighten(fill, p.glow));
        let edge = if self.settings.light_theme { Color32::from_black_alpha((26.0 + 90.0 * k) as u8) } else { white((14.0 + 120.0 * k) as u8) };
        ui.painter().rect_stroke(card, 26.0, Stroke::new(1.2_f32, edge));

        let foot = card.bottom() - 150.0 * p.scale;
        ui.painter().hline(card.x_range(), foot, Stroke::new(1.0_f32, t.seg));
        let x = card.left() + 32.0 * p.scale;
        text(ui, pos2(x, foot + 48.0 * p.scale), Align2::LEFT_CENTER, "Nexapad RMK", bold(30.0 * p.scale), t.text);
        let (state, dot) = if self.connected { ("USB ile bağlı", GREEN) } else { ("Cihaz aranıyor…", RED) };
        let y = foot + 98.0 * p.scale;
        ui.painter().circle_filled(pos2(x + 5.0, y), 5.0 * p.scale, dot);
        let mut info = state.to_string();
        if self.connected {
            if let Some(mv) = self.vsys {
                info += &format!(",  {:.2} V", mv as f32 / 1000.0);
            }
            info += &format!(",  katman {}", self.dev_layer);
        }
        text(ui, pos2(x + 20.0, y), Align2::LEFT_CENTER, info, reg(16.0 * p.scale), t.mute);
        if self.connected && self.old_firmware {
            text(ui, pos2(x, y + 28.0), Align2::LEFT_CENTER, "Pad firmware'i eski: 1.3.0 UF2 yükle", reg(13.0), RED);
        }

        // cihaz ayri katmanda cizilir: kucultulur ve ustune gelince hafifce kalkar
        let area = Rect::from_min_max(card.min, pos2(card.right(), foot));
        let target = area.center() - vec2(0.0, 14.0 * k);
        let scale = 0.8 * p.scale * (1.0 + 0.025 * k);
        let id = LayerId::new(Order::Middle, Id::new("home-pad"));
        // ana katmanin kaydirmasi (main.rs ile ayni hesap)
        let offset = ((ui.ctx().screen_rect().size() - vec2(W, H)) / 2.0).max(egui::Vec2::ZERO);
        // pad() kutusunun merkezi: (300, 290)
        let translation = offset + target.to_vec2() - vec2(300.0, 290.0) * scale;
        ui.ctx().set_transform_layer(id, egui::emath::TSTransform::new(translation, scale));
        let mut pad_ui = Ui::new(ui.ctx().clone(), id, Id::new("home-pad-ui"), egui::UiBuilder::new().max_rect(rect(-200.0, -200.0, 1000.0, 1000.0)));
        pad_ui.set_clip_rect(rect(-200.0, -200.0, 1000.0, 1000.0));
        self.pad(&mut pad_ui, pos2(0.0, 0.0), false);

        if p.resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if p.resp.clicked() {
            (self.tab, self.menu) = (0, 0);
            self.entered = Some(ui.input(|i| i.time));
            ui.ctx().request_repaint();
        }
    }

    /// "Yeni surum" hapi; ustune gelince altinda surum notlari ve Guncelle dugmesi acilir
    fn update_popup(&mut self, ui: &mut Ui, t: Theme, right: f32) {
        let update::State::Checked(latest) = self.updater.state() else {
            self.update_open = false;
            return;
        };
        let Some(file) = latest.app.as_ref().or_else(|| update::firmware_due(&latest)) else {
            self.update_open = false;
            return;
        };
        let w = width(ui, "Yeni sürüm", bold(14.0)) + 36.0;
        let pill = rect(right - w, 14.0, w, 36.0);
        button(ui, "h-upd", pill, 18.0, t.text, "Yeni sürüm", bold(14.0), t.panel);

        let notes: Vec<&str> = latest.notes.lines().map(str::trim).filter(|l| !l.is_empty()).take(8).collect();
        let notes = if notes.is_empty() { "Sürüm notu yok.".to_string() } else { notes.join("\n") };
        let mut job = egui::text::LayoutJob::simple(notes, reg(14.0), t.text, 328.0);
        job.wrap.max_rows = 10;
        let galley = ui.painter().layout_job(job);
        let box_h = galley.size().y + 28.0;
        let pop = rect((pill.center().x - 190.0).min(W - 408.0), 62.0, 380.0, 92.0 + box_h + 72.0);

        // hap ile pencere arasindaki bosluk da "uzerinde" sayilir
        let over = ui.rect_contains_pointer(pill.expand2(vec2(0.0, 14.0))) || (self.update_open && ui.rect_contains_pointer(pop));
        self.update_open = over;
        let a = ui.ctx().animate_bool_with_time(Id::new("h-pop"), over, 0.18);
        if a <= 0.0 {
            return;
        }
        let k = bezier(0.3, 0.8, 0.25, 1.0, a);
        let pop = pop.translate(vec2(0.0, -10.0 * (1.0 - k)));
        let l = layer(ui, rect(0.0, 0.0, W, H), k);
        l.interact(pop, Id::new("h-pop-bg"), Sense::click());
        soft(&l, &[pop.left_top(), pop.right_top(), pop.right_bottom(), pop.left_bottom()], Color32::BLACK, 0.35 * k, 26.0, false);
        l.painter().rect_filled(pop, 18.0, t.panel);
        l.painter().rect_stroke(pop, 18.0, Stroke::new(1.0_f32, t.seg));
        self.load_logos(l.ctx());
        let logo = (self.settings.app_icon as usize).min(self.logo_tex.len() - 1);
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        l.painter().image(self.logo_tex[logo].id(), Rect::from_min_size(pop.min + vec2(20.0, 20.0), vec2(52.0, 52.0)), uv, Color32::WHITE);
        text(&l, pop.min + vec2(86.0, 34.0), Align2::LEFT_CENTER, "Nexapad RMK", bold(16.0), t.text);
        let what = if latest.app.is_some() { "Uygulama" } else { "Pad firmware'i" };
        text(&l, pop.min + vec2(86.0, 58.0), Align2::LEFT_CENTER, format!("{what} v{}", file.version), reg(14.0), t.mute);
        let bx = Rect::from_min_size(pop.min + vec2(16.0, 88.0), vec2(348.0, box_h));
        l.painter().rect_filled(bx, 14.0, t.seg);
        l.painter().galley(bx.min + vec2(10.0, 14.0), galley, t.text);
        let go = Rect::from_min_size(pos2(bx.left(), bx.bottom() + 12.0), vec2(348.0, 44.0));
        if button(&l, "h-upd-go", go, 22.0, t.text, "Güncelle", bold(14.0), t.panel) {
            // ilerleme ve "Yeniden baslat" Ayarlar'da gorunur
            (self.tab, self.update_open) = (3, false);
            self.start_update(&ui.ctx().clone());
        }
    }
}

fn mix(a: Color32, b: Color32, k: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}
