//! Giris ekrani: ortada cihaz karti, sagda ayarlar / tema, guncelleme varsa "Yeni surum" penceresi.
use crate::paint::*;
use crate::{update, App};
use eframe::egui::{self, pos2, vec2, Align2, Color32, Id, Rect, Sense, Stroke, Ui};

pub const HOME: usize = 4;

impl App {
    pub(crate) fn go_home(&mut self) {
        // tus testi vb. sekmeden cikis: main.rs test modunu kendisi kapatir
        (self.tab, self.update_open) = (HOME, false);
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
        let list = self.devices.clone();
        if list.is_empty() {
            text(ui, pos2(960.0, 500.0), Align2::CENTER_CENTER, "Bağlı cihaz yok. USB ile bir NexaPad takın.", bold(26.0), t.mute);
        }
        let n = list.len().min(3) as f32;
        for (i, d) in list.iter().take(3).enumerate() {
            let x = 960.0 - (n * 480.0 + (n - 1.0) * 40.0) / 2.0 + i as f32 * 520.0;
            self.device_card(ui, t, d, x);
        }
    }

    fn device_card(&mut self, ui: &mut Ui, t: Theme, d: &crate::device::Dev, left: f32) {
        let base = rect(left, 190.0, 480.0, 640.0);
        let p = hit(ui, ("device", d.id.as_str()), base);
        let hover = ui.ctx().animate_bool_with_time(Id::new(("device-hover", d.id.as_str())), p.resp.hovered(), 0.22);
        let k = bezier(0.3, 0.8, 0.25, 1.0, hover);
        let card = p.rect;
        let fill = if self.settings.light_theme { mix(t.panel, t.cap, k) } else { mix(t.panel, t.seg, k) };
        let fill = fill.gamma_multiply(t.opacity);
        ui.painter().rect_filled(card, 26.0, brighten(fill, p.glow));
        let edge = if self.settings.light_theme { Color32::from_black_alpha((26.0 + 90.0 * k) as u8) } else { white((14.0 + 120.0 * k) as u8) };
        ui.painter().rect_stroke(card, 26.0, Stroke::new(1.2_f32, edge));

        let foot = card.bottom() - 150.0 * p.scale;
        ui.painter().hline(card.x_range(), foot, Stroke::new(1.0_f32, t.seg));
        let x = card.left() + 32.0 * p.scale;
        text(ui, pos2(x, foot + 48.0 * p.scale), Align2::LEFT_CENTER, crate::layout::name(d.model), bold(30.0 * p.scale), t.text);
        let demo = d.id.starts_with("demo");
        let active = d.model == crate::layout::model() && (self.connected || demo);
        let (state, dot) = if demo { ("Deneme modu", GREEN) } else { ("USB ile bağlı", GREEN) };
        let y = foot + 98.0 * p.scale;
        ui.painter().circle_filled(pos2(x + 5.0, y), 5.0 * p.scale, dot);
        let mut info = state.to_string();
        if self.connected && active {
            info += &format!(",  katman {}", self.dev_layer);
        }
        text(ui, pos2(x + 20.0, y), Align2::LEFT_CENTER, info, reg(16.0 * p.scale), t.mute);
        if active && self.connected && self.old_firmware {
            text(ui, pos2(x, y + 28.0), Align2::LEFT_CENTER, "Pad firmware'i eski: 1.3.0 UF2 yükle", reg(13.0), RED);
        }

        // cihaz ayri katmanda cizilir: kucultulur ve ustune gelince hafifce kalkar
        let area = Rect::from_min_max(card.min, pos2(card.right(), foot));
        let target = area.center() - vec2(0.0, 14.0 * k);
        let scale = 0.8 * p.scale * (1.0 + 0.025 * k);
        // gercek boyutunda cizilir (katman kucultme yok): yazilar ve kenarlar net kalir
        self.pad_zoom = scale;
        // pad() kutusunun merkezi: (300, 290)
        if active {
            self.pad(ui, target - vec2(300.0, 290.0) * scale, false);
        } else {
            text(ui, target, Align2::CENTER_CENTER, "Açmak için tıkla", reg(18.0), t.mute);
        }
        self.pad_zoom = 1.0;

        if p.resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if p.resp.clicked() {
            *crate::device::SELECTED.lock().unwrap() = d.id.clone();
            if demo {
                crate::layout::set_model(d.model);
            }
            // onceki modelin secimi yeni modelde olmayabilir
            self.sel = None;
            self.multi = 0;
            (self.tab, self.menu) = (0, 0);
            self.entered = Some(ui.input(|i| i.time));
            ui.ctx().request_repaint();
        }
    }

    /// Guncelleme penceresi: kapanana kadar uygulamada islem yapilamaz
    pub(crate) fn update_modal(&mut self, ctx: &egui::Context, t: Theme) {
        if !self.updating {
            return;
        }
        let (title, body, action) = match self.updater.state() {
            update::State::Working(s) => ("Güncelleniyor", s, None),
            update::State::Done { message, restart: true } => ("Güncelleme hazır", message, Some("Yeniden başlat")),
            update::State::Done { message, .. } => ("Güncelleme tamam", message, Some("Tamam")),
            update::State::Error(e) => ("Güncellenemedi", e, Some("Tamam")),
            _ => {
                self.updating = false;
                return;
            }
        };
        // arkadaki metin kutusu klavyeden yazi almasin
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        // pencere dugmeleri (baslik cubugu) kullanilabilir kalir
        let mut screen = ctx.screen_rect();
        screen.min.y = crate::titlebar::canvas_offset(screen.size()).y;
        egui::Area::new(Id::new("update-modal")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            ui.set_clip_rect(screen);
            ui.allocate_rect(screen, Sense::click_and_drag());
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(160));
            let pop = Rect::from_center_size(screen.center(), vec2(460.0, 260.0));
            ui.painter().rect_filled(pop, 22.0, t.panel);
            ui.painter().rect_stroke(pop, 22.0, Stroke::new(1.0_f32, t.seg));
            text(ui, pos2(pop.center().x, pop.top() + 46.0), Align2::CENTER_CENTER, title, bold(22.0), t.text);
            let mut job = egui::text::LayoutJob::simple(body, reg(15.0), t.mute, 400.0);
            job.wrap.max_rows = 5;
            let galley = ui.painter().layout_job(job);
            ui.painter().galley(pos2(pop.left() + 30.0, pop.top() + 80.0), galley, t.mute);
            let Some(label) = action else { return };
            let go = Rect::from_min_size(pos2(pop.left() + 30.0, pop.bottom() - 70.0), vec2(400.0, 46.0));
            if button(ui, "modal-go", go, 23.0, t.primary, label, bold(15.0), t.on_primary) {
                if label == "Tamam" {
                    self.updating = false;
                } else {
                    match std::env::current_exe().and_then(|e| std::process::Command::new(e).arg("--guncellendi").spawn()) {
                        Ok(_) => self.quit_app(ui.ctx()),
                        Err(e) => self.log.push(format!("Yeniden başlatılamadı: {e}")),
                    }
                }
            }
        });
    }

    /// "Yeni surum" hapi; ustune gelince altinda surum notlari ve Guncelle dugmesi acilir
    pub(crate) fn update_popup(&mut self, ui: &mut Ui, t: Theme, right: f32, top: f32) {
        let update::State::Checked(latest) = self.updater.state() else {
            self.update_open = false;
            return;
        };
        let Some(file) = latest.app.as_ref().or_else(|| update::firmware_due(&latest)) else {
            self.update_open = false;
            return;
        };
        let w = width(ui, "Yeni sürüm", bold(14.0)) + 36.0;
        let pill = rect(right - w, top, w, 32.0);
        button(ui, "h-upd", pill, 16.0, t.text, "Yeni sürüm", bold(14.0), t.panel);

        let notes: Vec<&str> = latest.notes.lines().map(str::trim).filter(|l| !l.is_empty()).take(8).collect();
        let notes = if notes.is_empty() { "Sürüm notu yok.".to_string() } else { notes.join("\n") };
        let mut job = egui::text::LayoutJob::simple(notes, reg(14.0), t.text, 328.0);
        job.wrap.max_rows = 10;
        let galley = ui.painter().layout_job(job);
        let box_h = galley.size().y + 28.0;
        let edge = ui.clip_rect().right();
        let pop = rect((pill.center().x - 190.0).min(edge - 392.0), pill.bottom() + 12.0, 380.0, 92.0 + box_h + 72.0);

        // hap ile pencere arasindaki bosluk da "uzerinde" sayilir
        // cubuk katman alaninin disinda kaldigi icin imlec elle tasarim koordinatina cevrilir
        let off = crate::titlebar::canvas_offset(ui.ctx().screen_rect().size());
        let at = ui.input(|i| i.pointer.hover_pos()).map(|p| p - off);
        let over = at.is_some_and(|p| pill.expand2(vec2(0.0, 14.0)).contains(p) || (self.update_open && pop.contains(p)));
        self.update_open = over;
        let a = ui.ctx().animate_bool_with_time(Id::new("h-pop"), over, 0.18);
        if a <= 0.0 {
            return;
        }
        let k = bezier(0.3, 0.8, 0.25, 1.0, a);
        let pop = pop.translate(vec2(0.0, -10.0 * (1.0 - k)));
        let l = layer(ui, ui.clip_rect(), k);
        l.interact(pop, Id::new("h-pop-bg"), Sense::click());
        soft(&l, &[pop.left_top(), pop.right_top(), pop.right_bottom(), pop.left_bottom()], Color32::BLACK, 0.35 * k, 26.0, false);
        crate::paint::glass(&l.painter(), pop, 18.0, t);
        l.painter().rect_stroke(pop, 18.0, Stroke::new(1.0_f32, t.seg));
        self.load_logos(l.ctx());
        let logo = (self.settings.app_icon as usize).min(self.logo_tex.len() - 1);
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        l.painter().image(self.logo_tex[logo].id(), Rect::from_min_size(pop.min + vec2(20.0, 20.0), vec2(52.0, 52.0)), uv, Color32::WHITE);
        text(&l, pop.min + vec2(86.0, 34.0), Align2::LEFT_CENTER, "NexaStudio", bold(16.0), t.text);
        let what = if latest.app.is_some() { "Uygulama" } else { "Pad firmware'i" };
        text(&l, pop.min + vec2(86.0, 58.0), Align2::LEFT_CENTER, format!("{what} v{}", file.version), reg(14.0), t.mute);
        let bx = Rect::from_min_size(pop.min + vec2(16.0, 88.0), vec2(348.0, box_h));
        l.painter().rect_filled(bx, 14.0, t.seg);
        l.painter().galley(bx.min + vec2(10.0, 14.0), galley, t.text);
        let go = Rect::from_min_size(pos2(bx.left(), bx.bottom() + 12.0), vec2(348.0, 44.0));
        if button(&l, "h-upd-go", go, 22.0, t.primary, "Güncelle", bold(14.0), t.on_primary) {
            // ilerleme ve "Yeniden baslat" ortadaki pencerede gorunur
            self.update_open = false;
            self.start_update(&ui.ctx().clone());
        }
    }
}

fn mix(a: Color32, b: Color32, k: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}
