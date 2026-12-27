#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod convert;
mod device;
mod keycodes;
mod layout;
mod plugins;
mod settings;
mod tray;
mod ui;
mod update;
mod vial;

use device::{Cmd, Evt};
use eframe::egui::{self, vec2, Align2, Color32, Frame, Margin, Pos2, Rect, RichText, Sense};
use ui::{Cap, Icon, Tone};
use plugins::SettingValue;
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use rmk_types::lighting::Lighting;
use vial::{idx, Action, LAYERS};

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Keymap,
    Macros,
    Matrix,
    Plugins,
    Settings,
    Save,
    Light,
}

#[derive(PartialEq, Clone, Copy)]
enum Cat {
    Basic,
    IsoJis,
    Layers,
    Quantum,
    Backlight,
    Media,
    TapDance,
    User,
    Macro,
}

const CATS: &[(Cat, &str)] = &[
    (Cat::Basic, "Basic"),
    (Cat::IsoJis, "ISO/JIS"),
    (Cat::Layers, "Layers"),
    (Cat::Quantum, "Quantum"),
    (Cat::Backlight, "Işık"),
    (Cat::Media, "App, Media and Mouse"),
    (Cat::User, "User"),
    (Cat::Macro, "Macro"),
];

struct App {
    updater: update::Updater,
    cmd: tokio::sync::mpsc::UnboundedSender<Cmd>,
    evt: Receiver<Evt>,
    connected: bool,
    vsys: Option<u16>,
    old_firmware: bool,
    confirm_test: bool,
    test_sent: Option<Instant>,
    light: Option<Lighting>,
    light_dirty: Option<Instant>,
    preview: [[u8; 3]; 17],
    heat: [u8; 17],
    anim_tick: u32,
    wheel_key: bool,
    anim_at: Instant,
    last_vsys: Instant,
    keymap: Vec<u16>,
    layer: usize,
    sel: Option<(usize, usize)>,
    input: String,
    cat: Cat,
    b_mods: [bool; 5], // ctl, sft, alt, gui, sag
    b_key: String,
    b_layer: usize,
    macro_text: Vec<String>,
    macro_sel: usize,
    side_tab: Tab,
    macro_err: Option<String>,
    matrix: Vec<bool>,
    seen: Vec<bool>,
    last_matrix: Instant,
    log: Vec<String>,
    plugins: plugins::PluginHost,
    actions: Vec<plugins::ActionInfo>,
    tab: Tab,
    settings: settings::Settings,
    autostart: bool,
    quitting: Arc<AtomicBool>,
    win: tray::WinCtl,
    tray: Option<tray_icon::TrayIcon>,
    hide_first: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, start_hidden: bool, listener: Option<std::net::TcpListener>) -> Self {
        ui::set_light(settings::Settings::load().light_theme);
        ui::apply(&cc.egui_ctx);
        let (etx, erx) = channel();
        let cmd = device::spawn(etx, cc.egui_ctx.clone());
        let settings = settings::Settings::load();
        let quitting = Arc::new(AtomicBool::new(false));
        let win = tray::WinCtl::new(cc);
        let tray = tray::start(win.clone(), quitting.clone());
        let hide_first = start_hidden && tray.is_some();
        // ikinci kez baslatilan kopya buraya "show" yollar: mevcut pencereyi ac
        if let Some(l) = listener {
            let w2 = win.clone();
            std::thread::spawn(move || {
                for conn in l.incoming().flatten() {
                    let mut conn = conn;
                    let mut b = [0u8; 8];
                    let n = conn.read(&mut b).unwrap_or(0);
                    if &b[..n] == b"show" {
                        w2.show();
                    }
                }
            });
        }
        let plugins = plugins::PluginHost::new();
        let actions = plugins.actions();
        if hide_first {
            win.hide();
        }
        Self {
            updater: update::Updater::new(&cc.egui_ctx),
            cmd,
            evt: erx,
            connected: false,
            vsys: None,
            old_firmware: false,
            confirm_test: false,
            test_sent: None,
            light: None,
            light_dirty: None,
            preview: [[0; 3]; 17],
            heat: [0; 17],
            anim_tick: 0,
            wheel_key: false,
            anim_at: Instant::now(),
            last_vsys: Instant::now(),
            keymap: vec![0; LAYERS * vial::ROWS * vial::COLS],
            layer: 0,
            sel: None,
            input: String::new(),
            cat: Cat::Basic,
            b_mods: [false; 5],
            b_key: String::new(),
            b_layer: 0,
            macro_text: vec![],
            macro_sel: 0,
            side_tab: Tab::Light,
            macro_err: None,
            matrix: vec![false; vial::ROWS * vial::COLS],
            seen: vec![false; vial::ROWS * vial::COLS],
            last_matrix: Instant::now(),
            log: vec![],
            plugins,
            actions,
            tab: Tab::Keymap,
            settings,
            autostart: settings::autostart_is_on(),
            quitting,
            win,
            tray,
            hide_first,
        }
    }

    /// Uygulamayi tamamen kapatir (pencere gorunur oldugu icin normal kapatma yolu yeterli)
    fn quit_app(&self, ctx: &egui::Context) {
        self.quitting.store(true, Ordering::SeqCst);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn update_card(&mut self, ui: &mut egui::Ui) {
        use update::State;
        ui::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(concat!("Sürüm ", env!("CARGO_PKG_VERSION")));
            let fw = device::FIRMWARE.load(Ordering::SeqCst);
            ui.label(match (self.connected, fw) {
                (false, _) => "Nexapad firmware sürümü: Cihaz bağlı değil".to_string(),
                (true, 0) => "Nexapad firmware sürümü: Sürüm okunamadı".to_string(),
                (true, v) => format!("Nexapad firmware sürümü: {}", update::text(v)),
            });
            let ctx = ui.ctx().clone();
            match self.updater.state() {
                State::Idle => {}
                State::Checking => {
                    ui.label(ui::muted("Denetleniyor…"));
                }
                State::Checked(l) => {
                    if let Some(f) = &l.firmware {
                        ui.label(ui::muted(&format!("Son sürümdeki firmware: {}", f.version)));
                        let target = update::code(&f.version).unwrap_or(0);
                        if !self.connected {
                            ui.label(ui::muted("Firmware'i denetlemek için pad'i bağla"));
                        } else if fw < update::MIN_AUTO && fw < target {
                            ui.colored_label(ui::WARN(), format!("Bu pad firmware'i uygulamadan güncellenemez. {} UF2'yi bir kez BOOTSEL ile elle yükle.", f.version));
                        }
                    }
                    let due = update::firmware_due(&l).is_some();
                    if l.app.is_some() || due {
                        let what = match (&l.app, due) {
                            (Some(_), true) => "Uygulamayı ve pad firmware'ini güncelle",
                            (Some(_), false) => "Uygulamayı güncelle",
                            _ => "Pad firmware'ini güncelle",
                        };
                        if ui::primary_button(ui, what, true).clicked() {
                            self.start_update(&ctx);
                        }
                    } else {
                        ui.label(ui::muted("Uygulama güncel"));
                    }
                }
                State::Working(t) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(t);
                    });
                }
                State::Done { message, restart } => {
                    ui.colored_label(ui::OK(), message);
                    if restart && ui::primary_button(ui, "Yeniden başlat", true).clicked() {
                        match std::env::current_exe().and_then(|e| std::process::Command::new(e).arg("--guncellendi").spawn()) {
                            Ok(_) => self.quit_app(&ctx),
                            Err(e) => self.log.push(format!("Yeniden başlatılamadı: {e}")),
                        }
                    }
                }
                State::Error(e) => {
                    ui.colored_label(ui::ERR(), e);
                }
            }
            if !matches!(self.updater.state(), State::Working(_) | State::Done { restart: true, .. }) && ui.button("Güncellemeleri denetle").clicked() {
                self.updater.check(&ctx);
            }
        });
    }

    /// Firmware yazilacaksa once tuslar ve makrolar yedeklenir.
    fn start_update(&mut self, ctx: &egui::Context) {
        if let update::State::Checked(l) = self.updater.state() {
            if update::firmware_due(&l).is_some() {
                let p = backup_path();
                if p.exists() {
                    let _ = std::fs::copy(&p, p.with_extension("onceki.json"));
                }
                self.save_backup();
            }
            self.updater.install(ctx, self.cmd.clone());
        }
    }

    fn assign(&mut self, code: u16) {
        if let Some((r, c)) = self.sel {
            self.keymap[idx(self.layer, r, c)] = code;
            self.input = keycodes::format(code);
            let _ = self.cmd.send(Cmd::SetKey { layer: self.layer as u8, row: r as u8, col: c as u8, code });
        }
    }

    fn mods_value(&self) -> u16 {
        let b = &self.b_mods;
        (b[0] as u16) | (b[1] as u16) << 1 | (b[2] as u16) << 2 | (b[3] as u16) << 3 | (b[4] as u16) << 4
    }

    fn save_backup(&mut self) {
        let data = serde_json::json!({ "keymap": self.keymap, "macros": self.macro_text, "light": self.light });
        let msg = match std::fs::write(backup_path(), data.to_string()) {
            Ok(()) => "Yedek kaydedildi".to_string(),
            Err(e) => format!("Kaydedilemedi: {e}"),
        };
        self.log.push(msg);
    }

    fn load_backup(&mut self) {
        let read = || -> anyhow::Result<(Vec<u16>, Vec<String>)> {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(backup_path())?)?;
            Ok((serde_json::from_value(v["keymap"].clone())?, serde_json::from_value(v["macros"].clone())?))
        };
        let light = std::fs::read_to_string(backup_path()).ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| serde_json::from_value::<Lighting>(v["light"].clone()).ok());
        if let (Some(l), true) = (light, self.light.is_some()) {
            self.light = Some(l);
            let _ = self.cmd.send(Cmd::SetLighting(l));
        }
        match read() {
            Ok((map, macros)) if map.len() == self.keymap.len() => {
                for (i, &code) in map.iter().enumerate() {
                    if code != self.keymap[i] {
                        let (layer, row, col) = ((i / 20) as u8, (i / 4 % 5) as u8, (i % 4) as u8);
                        let _ = self.cmd.send(Cmd::SetKey { layer, row, col, code });
                    }
                }
                self.keymap = map;
                self.macro_text = macros;
                self.write_macros();
                let _ = self.cmd.send(Cmd::ReadAll);
            }
            Ok(_) => self.log.push("Yedek dosyası bu cihaza uymuyor".into()),
            Err(e) => self.log.push(format!("Yüklenemedi: {e}")),
        }
    }

    fn write_macros(&mut self) {
        let mut all: Vec<Vec<Action>> = vec![];
        for t in &self.macro_text {
            match vial::parse_macro_text(t) {
                Ok(a) => all.push(a),
                Err(e) => {
                    self.macro_err = Some(format!("{e:#}"));
                    return;
                }
            }
        }
        self.macro_err = None;
        let _ = self.cmd.send(Cmd::WriteMacros(all));
    }

    fn handle_events(&mut self) {
        while let Ok(e) = self.evt.try_recv() {
            match e {
                Evt::Vsys(v) => self.vsys = v,
                Evt::Firmware(v) => self.old_firmware = v.map_or(true, |v| v < update::MIN_AUTO),
                // kullanici su an ayarliyorsa uzerine yazma
                Evt::Lighting(l) => {
                    if self.light_dirty.is_none() {
                        self.light = l;
                    }
                }
                Evt::Connected(c) => {
                    if !c {
                        self.matrix.fill(false);
                    }
                    self.connected = c;
                }
                Evt::Log(s) => {
                    self.log.push(s);
                    if self.log.len() > 200 {
                        self.log.remove(0);
                    }
                }
                Evt::Keymap(k) => self.keymap = k,
                Evt::Macros(m) => {
                    self.macro_text = m.iter().map(|a| vial::macro_to_text(a)).collect();
                    self.macro_sel = self.macro_sel.min(self.macro_text.len().saturating_sub(1));
                }
                Evt::Matrix(m) => {
                    for (i, p) in m.iter().enumerate() {
                        if *p && self.tab == Tab::Matrix {
                            self.seen[i] = true;
                        }
                    }
                    self.matrix = m;
                }
            }
        }
    }

    // ---------------- Ust menu (VIA duzeni) ----------------
    fn header(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header")
            .exact_height(56.0)
            .frame(Frame::none().fill(ui::BG()).inner_margin(Margin::symmetric(16.0, 8.0)))
            .show(ctx, |ui| {
                let full = ui.max_rect();
                ui.painter().text(full.left_center(), Align2::LEFT_CENTER, concat!("NEXAPAD RMK ", env!("CARGO_PKG_VERSION")), ui::medium(15.0), ui::ACCENT());
                if self.connected && self.old_firmware {
                    ui.painter().text(full.left_center() + vec2(0.0, 18.0), Align2::LEFT_CENTER, "PAD FIRMWARE'İ ESKİ: 1.3.0 UF2 yükle", ui::medium(13.0), ui::ERR());
                }
                if matches!(self.updater.state(), update::State::Checked(ref l) if l.app.is_some() || update::firmware_due(l).is_some()) && !(self.connected && self.old_firmware) {
                    let x = full.width() - 232.0;
                    let r = Rect::from_min_size(full.left_center() + vec2(x, -13.0), vec2(90.0, 26.0));
                    if ui.put(r, egui::Button::new("Güncelle")).clicked() {
                        self.tab = Tab::Settings;
                        self.start_update(&ui.ctx().clone());
                    }
                }
                let mut state = if self.connected { "Bağlı".to_string() } else { "Cihaz aranıyor…".to_string() };
                if let (true, Some(mv)) = (self.connected, self.vsys) {
                    state = format!("Bağlı   VSYS {:.2} V", mv as f32 / 1000.0);
                }
                if let (true, Some(l)) = (self.connected, self.light) {
                    let names = ["Kapalı", "Tek renk", "Tuş başına", "Nefes", "Gökkuşağı", "Renk döngüsü", "Basınca parla", "Yılan"];
                    let mode = names.get(l.effect as usize).copied().unwrap_or("?");
                    state = format!("{state}  ·  Işık: {mode}");
                }
                let col = if self.connected { ui::TEXT() } else { ui::ERR() };
                ui.painter().text(full.left_center() + vec2(175.0, 0.0), Align2::LEFT_CENTER, state, egui::FontId::proportional(13.0), col);
                let theme = if ui::is_light() { "Gri (açık)" } else { "Antrasit (koyu)" };
                let r = Rect::from_min_size(full.right_center() + vec2(-130.0, -17.0), vec2(130.0, 34.0));
                if ui.put(r, egui::Button::new(theme).rounding(17.0)).clicked() {
                    self.settings.light_theme = !self.settings.light_theme;
                    self.settings.save();
                    ui::set_light(self.settings.light_theme);
                    ui::apply(ui.ctx());
                }
                let configure = matches!(self.tab, Tab::Keymap | Tab::Macros | Tab::Save | Tab::Light);
                let items = [
                    ("Yapılandır", Tab::Keymap, configure),
                    ("Tuş testi", Tab::Matrix, self.tab == Tab::Matrix),
                    ("Pluginler", Tab::Plugins, self.tab == Tab::Plugins),
                    ("Ayarlar", Tab::Settings, self.tab == Tab::Settings),
                ];
                let w = 104.0;
                let bar = Rect::from_center_size(full.center(), vec2(4.0 * w + 6.0, 36.0));
                ui.painter().rect_filled(bar, 11.0, ui::HAIRLINE());
                for (n, (name, tab, active)) in items.into_iter().enumerate() {
                    let r = Rect::from_min_size(bar.min + vec2(3.0 + n as f32 * w, 3.0), vec2(w, 30.0));
                    let fill = if active { ui::SURFACE_HI() } else { Color32::TRANSPARENT };
                    if ui.put(r, egui::Button::new(name).fill(fill).stroke(egui::Stroke::NONE).rounding(8.0)).clicked() {
                        if tab == Tab::Matrix && self.tab != Tab::Matrix {
                            self.confirm_test = true;
                        } else {
                            self.tab = tab;
                        }
                    }
                }
            });
    }

    /// Sol serit + pad + alt sayfa; Macros ve Lighting'de pad saga kayar, kart soldan gelir
    fn configure_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("rail")
            .exact_width(100.0)
            .resizable(false)
            .frame(Frame::none().fill(ui::BG()).inner_margin(Margin::symmetric(10.0, 12.0)))
            .show(ctx, |ui| {
                for (n, (tab, name)) in [(Tab::Keymap, "Keymap"), (Tab::Macros, "Macros"), (Tab::Light, "Lighting"), (Tab::Save, "Save + Load")].into_iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(vec2(80.0, 76.0), Sense::click());
                    let hot = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() || self.tab == tab, 0.15);
                    ui.painter().rect_filled(r, 14.0, ui::SURFACE_HI().gamma_multiply(if self.tab == tab { 1.0 } else { hot * 0.5 }));
                    rail_icon(ui.painter(), r.center() - vec2(0.0, 11.0), n, ui::TEXT());
                    ui.painter().text(r.center() + vec2(0.0, 22.0), Align2::CENTER_CENTER, name, egui::FontId::proportional(12.0), ui::TEXT());
                    if resp.clicked() {
                        self.tab = tab;
                    }
                }
            });
        let side = matches!(self.tab, Tab::Macros | Tab::Light);
        let t = ctx.animate_bool_with_time(egui::Id::new("side"), side, 0.34);
        let t = t * t * (3.0 - 2.0 * t);
        if side {
            self.side_tab = self.tab;
        }
        egui::CentralPanel::default().frame(Frame::none().fill(ui::BG())).show(ctx, |ui| {
            let all = ui.max_rect();
            let (w, h) = (all.width(), all.height());
            let card = Frame::none().fill(ui::PANEL()).rounding(18.0).inner_margin(Margin::same(14.0));
            let at = |x: f32, y: f32, w2: f32, h2: f32| Rect::from_min_size(all.min + vec2(x, y), vec2(w2, h2));
            let top_h = (h * 0.56).max(260.0);
            let sheet = at(28.0, top_h + t * (h - top_h), w - 56.0, h - top_h - 16.0);
            // pad: ortada, yan modda sagda
            let a = at(280.0, 8.0, (w - 560.0).max(240.0), top_h - 16.0);
            let b = at(w * 0.63, 16.0, w * 0.35, h * 0.60);
            let pad = Rect::from_min_max(a.min.lerp(b.min, t), a.max.lerp(b.max, t));
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(pad), |ui| self.draw_keyboard(ui, 8.0));
            if t < 1.0 {
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(at(24.0, 24.0, 240.0, top_h - 32.0)), |ui| {
                    ui.set_opacity(1.0 - t);
                    card.show(ui, |ui| {
                        ui.set_width(212.0);
                        ui.label(ui::muted("Katmanlar"));
                        for l in 0..LAYERS {
                            if ui::menu_row(ui, &format!("Katman {l}"), self.layer == l).clicked() {
                                self.layer = l;
                            }
                        }
                    });
                });
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(at(w - 264.0, 24.0, 240.0, top_h - 32.0)), |ui| {
                    ui.set_opacity(1.0 - t);
                    card.show(ui, |ui| {
                        ui.set_width(212.0);
                        ui.label(ui::muted("Seçili tuş"));
                        match self.sel {
                            Some((r, c)) => {
                                let (name, sub) = self.legend_of(self.keymap[idx(self.layer, r, c)]);
                                ui.label(RichText::new(name).font(ui::medium(34.0)));
                                ui.label(sub);
                            }
                            None => {
                                ui.label("Bir tuşa tıkla");
                            }
                        }
                    });
                });
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(sheet), |ui| {
                    ui.set_opacity(1.0 - t);
                    ui.painter().rect_filled(sheet, 22.0, ui::PANEL());
                    ui.set_clip_rect(sheet.intersect(all));
                    let inner = sheet.shrink(12.0);
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(inner), |ui| match self.tab {
                        Tab::Save => self.save_view(ui),
                        _ => self.picker_panel(ui),
                    });
                });
            }
            if t > 0.0 {
                let big = at(28.0 - 140.0 * (1.0 - t), 16.0, w * 0.63 - 44.0, h - 32.0);
                ui.painter().rect_filled(big, 26.0, ui::PANEL().gamma_multiply(t));
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(big.shrink(32.0)), |ui| {
                    ui.set_opacity(t);
                    ui.set_clip_rect(big.intersect(all));
                    match self.side_tab {
                        Tab::Light => self.light_view(ui),
                        _ => self.macros_view(ui),
                    }
                });
                if self.side_tab == Tab::Light {
                    let low = at(w * 0.63, h * 0.64 + 60.0 * (1.0 - t), w * 0.37 - 28.0, h * 0.36 - 16.0);
                    ui.painter().rect_filled(low, 26.0, ui::PANEL().gamma_multiply(t));
                    ui.allocate_new_ui(egui::UiBuilder::new().max_rect(low.shrink(28.0)), |ui| {
                        ui.set_opacity(t);
                        self.light_sliders(ui);
                    });
                }
            }
        });
    }

    fn light_sliders(&mut self, ui: &mut egui::Ui) {
        let Some(mut l) = self.light else { return };
        let before = l;
        big_slider(ui, "Parlaklık", &mut l.brightness);
        ui.add_space(18.0);
        big_slider(ui, "Animasyon hızı", &mut l.speed);
        ui.add_space(18.0);
        if ui.add_sized(vec2(ui.available_width(), 40.0), egui::Button::new("Genel rengi tüm tuşlara uygula").rounding(20.0)).clicked() {
            l.keys = [l.color; rmk_types::lighting::LED_COUNT];
            l.effect = 2;
        }
        if l != before {
            self.light = Some(l);
            self.light_dirty = Some(Instant::now());
        }
    }

    fn light_view(&mut self, ui: &mut egui::Ui) {
        let Some(mut l) = self.light else {
            ui.label(ui::dim("Lighting için cihaz bağlı ve yeni firmware yüklü olmalı"));
            return;
        };
        let before = l;
        let key = self.sel.and_then(|(r, c)| led_index(r, c));
        let size = (ui.available_width() - 290.0).min(ui.available_height() - 60.0).clamp(180.0, 520.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(size);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.wheel_key, false, "Genel renk");
                    ui.selectable_value(&mut self.wheel_key, true, "Seçili tuş");
                });
                ui.add_space(12.0);
                match (self.wheel_key, key) {
                    (false, _) => {
                        color_wheel(ui, &mut l.color, size);
                    }
                    (true, Some(n)) => {
                        if color_wheel(ui, &mut l.keys[n], size) {
                            l.effect = 2;
                        }
                    }
                    (true, None) => {
                        ui.label(ui::dim("Klavyeden bir tuş seç"));
                    }
                }
            });
            ui.add_space(40.0);
            ui.vertical(|ui| {
                for (i, n) in ["Kapalı", "Tek renk", "Tuş başına", "Nefes", "Gökkuşağı", "Renk döngüsü", "Basınca parla", "Yılan"].iter().enumerate() {
                    let b = egui::Button::new(*n).selected(l.effect == i as u8).min_size(vec2(220.0, 46.0)).rounding(12.0);
                    if ui.add(b).clicked() {
                        l.effect = i as u8;
                    }
                }
            });
        });
        if l != before {
            self.light = Some(l);
            self.light_dirty = Some(Instant::now());
        }
    }

    fn save_view(&mut self, ui: &mut egui::Ui) {
        ui.heading("Save + Load");
        ui.label(ui::dim(&format!("Tuşlar ve makrolar: {}", backup_path().display())));
        ui.add_enabled_ui(self.connected, |ui| {
            if ui.button("Save (dosyaya kaydet)").clicked() {
                self.save_backup();
            }
            if ui.button("Load (dosyadan cihaza yükle)").clicked() {
                self.load_backup();
            }
        });
        if let Some(l) = self.log.last() {
            ui.label(ui::muted(l));
        }
    }


    // ---------------- Klavye cizimi ----------------
    /// reserve_y: klavyenin altinda/ustunde baska icerik icin ayrilan yukseklik
    fn keyboard_area(ui: &mut egui::Ui, reserve_y: f32, scale: f32) -> (Pos2, f32) {
        let avail = ui.available_size();
        let fit = ((avail.x - 24.0) / 4.0).min((avail.y - reserve_y) / 5.6).clamp(36.0, 240.0);
        let u = (fit * scale.clamp(0.4, 1.0)).max(28.0);
        let (area, _) = ui.allocate_exact_size(vec2(avail.x, 5.0 * u + u * 0.55), Sense::hover());
        (Pos2::new(area.center().x - 2.0 * u, area.top() + u * 0.22), u)
    }

    fn key_rect(origin: Pos2, u: f32, k: &layout::Key) -> Rect {
        Rect::from_min_size(origin + vec2(k.x * u + 3.0, k.y * u + 3.0), vec2(k.w * u - 6.0, k.h * u - 6.0))
    }

    /// Tus kapagindaki yazi: plugin tuslari kisa adini + plugin adini gosterir
    fn legend_of(&self, code: u16) -> (String, String) {
        match self.actions.iter().find(|a| a.code == code) {
            Some(a) => (a.short.clone(), a.plugin.clone()),
            None => keycodes::legend(code),
        }
    }

    fn keymap_view(&mut self, ui: &mut egui::Ui) {
        let card = Frame::none().fill(ui::SURFACE()).rounding(18.0).inner_margin(Margin::same(14.0));
        let wide = ui.available_width() > 900.0;
        if wide {
            egui::SidePanel::left("layers").exact_width(220.0).resizable(false).show_separator_line(false).frame(Frame::none()).show_inside(ui, |ui| {
                card.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(ui::muted("Katmanlar"));
                    for l in 0..LAYERS {
                        if ui::menu_row(ui, &format!("Katman {l}"), self.layer == l).clicked() {
                            self.layer = l;
                        }
                    }
                });
            });
            egui::SidePanel::right("selected").exact_width(220.0).resizable(false).show_separator_line(false).frame(Frame::none()).show_inside(ui, |ui| {
                card.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(ui::muted("Seçili tuş"));
                    let Some((r, c)) = self.sel else {
                        ui.label("Bir tuşa tıkla");
                        return;
                    };
                    let (name, sub) = self.legend_of(self.keymap[idx(self.layer, r, c)]);
                    ui.label(RichText::new(name).font(ui::medium(34.0)));
                    if let Some(led) = self.led_color(r, c) {
                        ui.horizontal(|ui| {
                            ui::status_dot(ui, led);
                            ui.label(format!("Canlı LED #{:02x}{:02x}{:02x}", led.r(), led.g(), led.b()));
                        });
                    }
                    if !sub.is_empty() {
                        ui.label(sub);
                    }
                    ui.label(ui::muted("Atamak için aşağıdan bir tuş seç."));
                });
            });
        }
        egui::CentralPanel::default().frame(Frame::none()).show_inside(ui, |ui| {
            if !wide {
                ui.horizontal(|ui| {
                    ui.label(ui::muted("Katman"));
                    ui::segmented(ui, LAYERS, &mut self.layer);
                });
            }
            self.draw_keyboard(ui, 8.0);
        });
    }



    fn draw_keyboard(&mut self, ui: &mut egui::Ui, reserve_y: f32) {
        let (origin, u) = Self::keyboard_area(ui, reserve_y, self.settings.pad_scale);
        let mut clicked = None;
        let pr = ui::Persp { cx: origin.x + 2.0 * u, top: origin.y, h: 5.0 * u };
        ui::case3d(ui, pr, Rect::from_min_size(origin - vec2(u * 0.14, u * 0.14), vec2(4.28 * u, 5.28 * u)), u * 0.11);
        for k in layout::KEYS.iter() {
            let rect = Self::key_rect(origin, u, k);
            let resp = ui.interact(rect, ui.id().with(("cap", k.row, k.col)), Sense::click());
            let code = self.keymap.get(idx(self.layer, k.row, k.col)).copied().unwrap_or(0);
            let (m, s) = self.legend_of(code);
            // pad'de basili tus her ekranda yanar
            let tone = if self.matrix[k.row * vial::COLS + k.col] { Tone::Lit } else if code == 1 { Tone::Dim } else { Tone::Normal };
            let cap = Cap { main: &m, sub: &s, selected: self.sel == Some((k.row, k.col)), tone, enabled: true };
            ui::key3d(ui, pr, rect, &resp, &cap, self.led_color(k.row, k.col), u * 0.09);
            if self.tab == Tab::Light {
                if let Some(n) = led_index(k.row, k.col) {
                    ui.painter().text(rect.right_top() + vec2(-7.0, 6.0), Align2::RIGHT_TOP, n.to_string(), egui::FontId::proportional(10.0), ui::MUTED());
                }
            }
            if resp.clicked() {
                clicked = Some((k.row, k.col));
            }
        }
        if let Some((r, c)) = clicked {
            self.sel = Some((r, c));
            self.input = keycodes::format(self.keymap[idx(self.layer, r, c)]);
        }
    }


    fn builder(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Oluşturucu").color(ui::TEXT_DIM()));
            for (i, n) in ["Ctrl", "Shift", "Alt", "Gui", "Sağ taraf"].iter().enumerate() {
                ui.checkbox(&mut self.b_mods[i], *n);
            }
            ui.label("Tuş:");
            ui.add(egui::TextEdit::singleline(&mut self.b_key).desired_width(88.0).hint_text("KC_A"));
            ui.label("Katman:");
            for l in 0..LAYERS {
                ui.selectable_value(&mut self.b_layer, l, l.to_string());
            }
        });
        let m = self.mods_value();
        let kc = keycodes::parse(&self.b_key).filter(|k| *k <= 0xFF);
        let l = self.b_layer as u16;
        let can = self.sel.is_some();
        let mut out: Option<u16> = None;
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(can && kc.is_some() && m & 0xF != 0, egui::Button::new("Mod + Tuş")).clicked() {
                out = kc.map(|k| (m << 8) | k);
            }
            if ui.add_enabled(can && kc.is_some() && m & 0xF != 0, egui::Button::new("Mod-Tap")).clicked() {
                out = kc.map(|k| 0x2000 | (m << 8) | k);
            }
            if ui.add_enabled(can && kc.is_some(), egui::Button::new("LT (katman-tap)")).clicked() {
                out = kc.map(|k| 0x4000 | (l << 8) | k);
            }
            if ui.add_enabled(can && m & 0xF != 0, egui::Button::new("LM (katman+mod)")).clicked() {
                out = Some(0x5000 | (l << 5) | m);
            }
            if ui.add_enabled(can && m & 0xF != 0, egui::Button::new("One-shot mod")).clicked() {
                out = Some(0x52A0 | m);
            }
        });
        if let Some(c) = out {
            self.assign(c);
        }
    }

    fn picker_panel(&mut self, ui: &mut egui::Ui) {
        let extra_now = matches!(self.cat, Cat::Layers | Cat::Quantum);
        let grid_h = (ui.available_height() - 28.0 - if extra_now { 120.0 } else { 0.0 }).max(96.0);
        egui::SidePanel::left("cats")
            .exact_width(170.0)
            .resizable(false)
            .frame(Frame::none().fill(ui::PANEL()))
            .show_inside(ui, |ui| {
                for (c, n) in CATS {
                    if ui::menu_row(ui, n, self.cat == *c).clicked() {
                        self.cat = *c;
                    }
                }
            });
        egui::CentralPanel::default()
            .frame(Frame::none().fill(ui::PANEL()).inner_margin(Margin::symmetric(12.0, 0.0)))
            .show_inside(ui, |ui| {
                ui.vertical(|ui| {
                        // satirlar: baslik ya da tus (kod, ana yazi, alt yazi, aciklama)
                        enum Item {
                            Head(String),
                            Key(u16, String, String, String),
                        }
                        let mut items: Vec<Item> = vec![];
                        let macro_count = self.macro_text.len();
                        let td_count = 8;
                        let list = match self.cat {
                            Cat::Basic => keycodes::basic(),
                            Cat::IsoJis => keycodes::iso_jis(),
                            Cat::Layers => keycodes::layers(LAYERS),
                            Cat::Quantum => keycodes::quantum(),
                            Cat::Backlight => keycodes::backlight(),
                            Cat::Media => keycodes::app_media_mouse(),
                            Cat::TapDance => keycodes::tap_dance(td_count),
                            Cat::User => keycodes::user(),
                            Cat::Macro => keycodes::macros(macro_count),
                        };
                        
                        let basic = self.cat == Cat::Basic;
                        let placed: std::collections::HashSet<u16> = if basic { basic_layout_keys().iter().map(|k| k.0).collect() } else { Default::default() };
                        if basic {
                            items.push(Item::Head("Diğer tuşlar".to_string()));
                        }
                        for en in list {
                            if placed.contains(&en.code) || self.cat == Cat::User || convert::to_via_keycode(convert::from_via_keycode(en.code)) != en.code {
                                continue;
                            }
                            let (m, s) = keycodes::legend(en.code);
                            items.push(Item::Key(en.code, m, s, keycodes::describe(en.code)));
                        }
                        if self.cat == Cat::User {
                            // plugin'lerin kendi user tuslari, plugin'e gore gruplu
                            let mut last: Option<&str> = None;
                            for a in &self.actions {
                                if last != Some(a.plugin.as_str()) {
                                    items.push(Item::Head(a.plugin.clone()));
                                    last = Some(a.plugin.as_str());
                                }
                                items.push(Item::Key(a.code, a.short.clone(), String::new(), format!("{}  —  {} plugin'inin tuşu", a.name, a.plugin)));
                            }
                            if self.actions.is_empty() {
                                items.push(Item::Head("Plugin'ler kendi tuşlarını burada gösterir (plugin.toml içinde [[actions]])".to_string()));
                            }
                        }
                        let enabled = self.sel.is_some();
                        let mut hover: Option<String> = None;
                        let mut pick: Option<u16> = None;
                        let extra = matches!(self.cat, Cat::Layers | Cat::Quantum);
                        let cap_size = 56.0 * self.settings.kb_scale.clamp(0.7, 1.6);
                        let kb_scale = self.settings.kb_scale.clamp(0.7, 1.6);
                        egui::ScrollArea::vertical().max_height(grid_h).auto_shrink([false, false]).show(ui, |ui| {
                            if self.cat == Cat::Basic {
                                draw_basic_layout(ui, enabled, grid_h, &mut hover, &mut pick);
                                ui.add_space(8.0);
                            }
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                                for item in &items {
                                    match item {
                                        Item::Head(t) => {
                                            ui.end_row();
                                            ui.label(ui::muted(t));
                                            ui.end_row();
                                        }
                                        Item::Key(code, m, s, tip) => {
                                            let (tile, resp) = ui.allocate_exact_size(vec2(cap_size, cap_size), Sense::click());
                                            let rect = Rect::from_min_size(Pos2::new(tile.center().x - cap_size / 2.0, tile.top()), vec2(cap_size, cap_size));
                                            
                                            ui::draw_cap(ui, rect, &resp, &Cap { main: m, sub: s, selected: false, tone: Tone::Normal, enabled });
                                            if resp.hovered() {
                                                hover = Some(tip.clone());
                                            }
                                            if resp.clicked() && enabled {
                                                pick = Some(*code);
                                            }
                                        }
                                    }
                                }
                            });
                        });
                        let info = match hover {
                            Some(t) => t,
                            None if enabled => "Seçili tuşa atamak için bir koda tıkla".to_string(),
                            None => "Önce yukarıdan bir tuş seç".to_string(),
                        };
                        ui.label(RichText::new(info).color(ui::TEXT_DIM()));
                        if self.cat == Cat::Backlight {
                            ui.label(RichText::new("Ne işe yaradığını görmek için tuşun üstüne gel").size(12.0).color(ui::MUTED()));
                        }
                        if extra {
                            self.builder(ui);
                            ui.horizontal(|ui| {
                                ui.label("Any:");
                                ui.add(egui::TextEdit::singleline(&mut self.input).desired_width(160.0).hint_text("LCTL(KC_C)"));
                                let code = keycodes::parse(&self.input);
                                if ui::primary_button(ui, "Uygula", code.is_some() && enabled).clicked() {
                                    pick = code;
                                }
                            });
                        }
                        if let Some(c) = pick {
                            self.assign(c);
                        }
                    });
            });
    }

    // ---------------- Makrolar ----------------
    fn macros_view(&mut self, ui: &mut egui::Ui) {
        ui.heading("Makrolar");
        if self.macro_text.is_empty() {
            ui.label(RichText::new("Makro okunamadı: cihaz bağlı mı?").color(ui::TEXT_DIM()));
            return;
        }
        let n = self.macro_text.len();
        let i = self.macro_sel.min(n - 1);
        // ustte yatay M0..Mn
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
            for k in 0..n {
                let dot = if self.macro_text[k].trim().is_empty() { "" } else { " •" };
                let b = egui::Button::new(format!("M{k}{dot}")).selected(k == i).min_size(vec2(52.0, 36.0));
                if ui.add(b).clicked() {
                    self.macro_sel = k;
                }
            }
        });
        ui.add_space(10.0);
        let mut lines: Vec<String> = self.macro_text[i].lines().map(str::to_string).collect();
        let mut changed = false;
        let mut op: Option<(usize, i32)> = None;
        egui::ScrollArea::vertical().max_height((ui.available_height() - 96.0).max(80.0)).auto_shrink([false, false]).show(ui, |ui| {
            if lines.is_empty() {
                ui.label(ui::muted("Bu makro boş. Aşağıdan ilk adımı ekle."));
            }
            ui.horizontal_wrapped(|ui| {
                for (k, line) in lines.iter_mut().enumerate() {
                    let (cmd, arg) = line.split_once(' ').unwrap_or((line.as_str(), ""));
                    let (cmd, mut arg) = (cmd.to_string(), arg.to_string());
                    let name = match cmd.as_str() {
                        "tap" => "Bas-bırak",
                        "down" => "Basılı tut",
                        "up" => "Bırak",
                        "delay" => "Bekle (ms)",
                        "text" => "Metin yaz",
                        other => other,
                    };
                    ui::card().show(ui, |ui| {
                        ui.set_width(if cmd == "text" { 240.0 } else { 150.0 });
                        ui.horizontal(|ui| {
                            ui.label(ui::muted(name));
                            if ui.small_button("<").clicked() {
                                op = Some((k, -1));
                            }
                            if ui.small_button(">").clicked() {
                                op = Some((k, 1));
                            }
                            if ui.small_button("×").clicked() {
                                op = Some((k, 0));
                            }
                        });
                        if ui.add(egui::TextEdit::singleline(&mut arg).id_salt((i, k)).desired_width(f32::INFINITY)).changed() {
                            *line = format!("{cmd} {arg}");
                            changed = true;
                        }
                    });
                }
            });
        });
        if let Some((k, d)) = op {
            if d == 0 {
                lines.remove(k);
                changed = true;
            } else if let Some(j) = k.checked_add_signed(d as isize).filter(|j| *j < lines.len()) {
                lines.swap(k, j);
                changed = true;
            }
        }
        ui.horizontal_wrapped(|ui| {
            for (label, tpl) in [("+ Bas-bırak", "tap KC_A"), ("+ Basılı tut", "down KC_LSFT"), ("+ Bırak", "up KC_LSFT"), ("+ Bekle", "delay 50"), ("+ Metin yaz", "text merhaba")] {
                if ui.button(label).clicked() {
                    lines.push(tpl.to_string());
                    changed = true;
                }
            }
        });
        if changed {
            self.macro_text[i] = lines.join("\n");
        }
        if let Some(e) = &self.macro_err {
            ui.colored_label(ui::ERR(), e);
        }
        ui.horizontal(|ui| {
            if ui::primary_button(ui, "Cihaza yaz", self.connected).clicked() {
                self.write_macros();
            }
            if ui.add_enabled(self.sel.is_some(), egui::Button::new("Seçili tuşa ata")).clicked() {
                self.assign(0x7700 + i as u16);
            }
            if ui.button("Cihazdan yeniden oku").clicked() {
                let _ = self.cmd.send(Cmd::ReadAll);
            }
        });
    }

    /// Tusun o anki LED rengi (klavye ciziminin cercevesi ve ic isigi)
    fn led_color(&self, row: usize, col: usize) -> Option<Color32> {
        let (Some(l), Some(n)) = (&self.light, led_index(row, col)) else { return None };
        let [r, g, b] = self.preview[n];
        if l.effect == 0 || l.brightness == 0 || (r, g, b) == (0, 0, 0) {
            return None;
        }
        let [r, g, b] = scale([r, g, b], 70 + l.brightness as u32 * 185 / 255);
        Some(Color32::from_rgb(r, g, b))
    }

    /// Firmware'deki (leds.rs) animasyonlarla ayni formul
    fn update_preview(&mut self) {
        let Some(l) = self.light else { return };
        let frames = self.anim_at.elapsed().as_millis() as u32 / 20;
        if frames == 0 {
            return;
        }
        self.anim_at = Instant::now();
        self.anim_tick = self.anim_tick.wrapping_add(frames.wrapping_mul(1 + l.speed as u32 * 8));
        let t = (self.anim_tick >> 8) as u8;
        let head = (self.anim_tick >> 10) as usize % 17;
        let fade = frames.saturating_mul(4 + l.speed as u32 / 16).min(255) as u8;
        for row in 0..vial::ROWS {
            for col in 0..vial::COLS {
                let Some(i) = led_index(row, col) else { continue };
                let down = self.matrix[row * vial::COLS + col];
                self.heat[i] = if down { 255 } else { self.heat[i].saturating_sub(fade) };
                self.preview[i] = match l.effect {
                    1 => l.color,
                    2 => l.keys[i],
                    3 => scale(l.color, if t < 128 { t as u32 * 2 } else { (255 - t) as u32 * 2 }),
                    4 => wheel(t.wrapping_add(i as u8 * 15)),
                    5 => wheel(t),
                    6 => scale(l.color, self.heat[i] as u32),
                    7 => scale(l.color, match (head + 17 - i) % 17 { 0 => 255, 1 => 120, 2 => 50, 3 => 20, _ => 0 }),
                    _ => [0; 3],
                };
            }
        }
    }

    // ---------------- Matris testi ----------------
    fn matrix_view(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Matris testi");
            ui.add_space(8.0);
            if ui.button("Sıfırla").clicked() {
                self.seen.iter_mut().for_each(|s| *s = false);
            }
        });
        ui.label(RichText::new("Parlayan tuş: şu an basılı • Kehribar yazı: daha önce basıldı").color(ui::TEXT_DIM()));
        if self.old_firmware {
            ui.colored_label(ui::ERR(), "Pad firmware'i eski: tuşlar bilgisayara gitmeye devam eder. 1.3.0 UF2 yükle.");
        }
        let pressed: Vec<String> = (0..vial::ROWS * vial::COLS)
            .filter(|&i| self.matrix[i])
            .map(|i| format!("R{} C{}", i / vial::COLS, i % vial::COLS))
            .collect();
        ui.monospace(format!("Basılı: {}", if pressed.is_empty() { "-".into() } else { pressed.join("  ") }));
        let (origin, u) = Self::keyboard_area(ui, 40.0, self.settings.pad_scale);
        let pr = ui::Persp { cx: origin.x + 2.0 * u, top: origin.y, h: 5.0 * u };
        ui::case3d(ui, pr, Rect::from_min_size(origin - vec2(u * 0.14, u * 0.14), vec2(4.28 * u, 5.28 * u)), u * 0.11);
        for k in layout::KEYS.iter() {
            let rect = Self::key_rect(origin, u, k);
            let resp = ui.interact(rect, ui.id().with(("mcap", k.row, k.col)), Sense::hover());
            let i = k.row * vial::COLS + k.col;
            let tone = if self.matrix[i] {
                Tone::Lit
            } else if self.seen[i] {
                Tone::Seen
            } else {
                Tone::Normal
            };
            let label = format!("R{} C{}", k.row, k.col);
            let state = if self.matrix[i] { "BASILI" } else { "boş" };
            ui::key3d(ui, pr, rect, &resp, &Cap { main: &label, sub: state, selected: false, tone, enabled: true }, None, u * 0.09);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_events();
        for l in self.plugins.take_logs() {
            self.log.push(l);
        }
        while self.log.len() > 200 {
            self.log.remove(0);
        }

        if self.hide_first {
            self.hide_first = false;
            self.win.hide();
        }
        if ctx.input(|i| i.viewport().close_requested())
            && self.settings.close_to_tray
            && self.tray.is_some()
            && !self.quitting.load(Ordering::SeqCst)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.win.hide();
        }

        if self.light_dirty.is_some_and(|t| t.elapsed() > Duration::from_millis(350)) && !ctx.input(|i| i.pointer.any_down()) {
            self.light_dirty = None;
            if let Some(l) = self.light {
                let _ = self.cmd.send(Cmd::SetLighting(l));
            }
        }
        if self.connected && self.last_vsys.elapsed() > Duration::from_millis(200) {
            self.last_vsys = Instant::now();
            let _ = self.cmd.send(Cmd::Vsys);
        }
        if self.connected && self.last_matrix.elapsed() > Duration::from_millis(40) {
            self.last_matrix = Instant::now();
            let _ = self.cmd.send(Cmd::MatrixPoll);
        }
        self.update_preview();
        let animated = self.connected && self.light.is_some_and(|l| l.effect >= 3);
        ctx.request_repaint_after(Duration::from_millis(if animated { 30 } else if self.connected { 40 } else { 200 }));

        self.header(ctx);
        if self.confirm_test {
            egui::Window::new("Tuş testi")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
                .show(ctx, |ui| {
                    ui.label("Test sırasında pad bilgisayara hiçbir tuş göndermez.");
                    ui.label("Tuş atamaları, makrolar ve pluginler çalışmaz. Devam edilsin mi?");
                    ui.horizontal(|ui| {
                        if ui.button("Onayla ve gir").clicked() {
                            self.confirm_test = false;
                            self.seen.iter_mut().for_each(|s| *s = false);
                            self.tab = Tab::Matrix;
                        }
                        if ui.button("Vazgeç").clicked() {
                            self.confirm_test = false;
                        }
                    });
                });
        }
        // test modu: menude kaldikca yenilenir, uygulama kapanirsa firmware 1,5 sn sonra cikar
        if self.tab == Tab::Matrix && self.connected {
            if self.test_sent.map_or(true, |t| t.elapsed() > Duration::from_millis(300)) {
                self.test_sent = Some(Instant::now());
                let _ = self.cmd.send(Cmd::TestMode(true));
            }
        } else if self.test_sent.take().is_some() {
            let _ = self.cmd.send(Cmd::TestMode(false));
        }
        if matches!(self.tab, Tab::Keymap | Tab::Macros | Tab::Save | Tab::Light) {
            self.configure_panel(ctx);
            return;
        }

        egui::CentralPanel::default().frame(Frame::none().fill(ui::BG()).inner_margin(Margin::same(24.0))).show(ctx, |ui| {
        // Pluginler ve Ayarlar ortada dar bir sutunda
        let mut area = ui.max_rect();
        if self.tab != Tab::Matrix {
            area = Rect::from_center_size(area.center(), vec2(area.width().min(760.0), area.height()));
        }
        ui.allocate_new_ui(egui::UiBuilder::new().max_rect(area), |ui| match self.tab {
            Tab::Matrix => self.matrix_view(ui),
            Tab::Plugins => {
                ui.heading("Pluginler");
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Yeniden yükle").clicked() {
                        self.plugins.reload();
                        self.actions = self.plugins.actions();
                    }
                    if ui.button("Klasörü aç").clicked() {
                        self.plugins.open_dir();
                    }
                    let mut dbg = self.plugins.debug.load(Ordering::Relaxed);
                    if ui.checkbox(&mut dbg, "Ayrıntılı süre logları (her http isteği)").changed() {
                        self.plugins.debug.store(dbg, Ordering::Relaxed);
                    }
                });
                ui.label(ui::muted(&format!("Klasör: {}", self.plugins.dir.display())));
                if let Some(e) = &self.plugins.last_error {
                    ui.colored_label(ui::ERR(), e);
                }
                if self.plugins.plugins.is_empty() {
                    ui.label(RichText::new("Plugin yok").color(ui::TEXT_DIM()));
                }
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    for p in &self.plugins.plugins {
                        ui::card().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(&p.name).font(ui::medium(16.0)));
                            if !p.description.is_empty() {
                                ui.label(RichText::new(&p.description).color(ui::TEXT_DIM()));
                            }
                            for h in &p.hotkeys {
                                match &h.error {
                                    None => ui.colored_label(ui::OK(), format!("●  {}", h.label)),
                                    Some(e) => ui.colored_label(ui::ERR(), format!("●  {}: {}", h.label, e)),
                                };
                            }
                            if !p.actions.is_empty() {
                                ui.label(RichText::new("Tuşları: Tuşlar sekmesi > User kategorisinden pad tuşuna ata").size(12.0).color(ui::MUTED()));
                            }
                            for def in &p.settings {
                                let label = def.label.clone().unwrap_or_else(|| def.key.clone());
                                match p.get_setting(&def.key) {
                                    Some(SettingValue::Str(mut v)) => {
                                        ui.horizontal(|ui| {
                                            ui.label(&label);
                                            if ui.add(egui::TextEdit::singleline(&mut v).desired_width(240.0)).changed() {
                                                p.set_setting(&def.key, SettingValue::Str(v.clone()));
                                            }
                                        });
                                    }
                                    Some(SettingValue::Num(mut v)) => {
                                        ui.horizontal(|ui| {
                                            ui.label(&label);
                                            if ui.add(egui::DragValue::new(&mut v).speed(0.1)).changed() {
                                                p.set_setting(&def.key, SettingValue::Num(v));
                                            }
                                        });
                                    }
                                    Some(SettingValue::Bool(mut v)) => {
                                        if ui.checkbox(&mut v, &label).changed() {
                                            p.set_setting(&def.key, SettingValue::Bool(v));
                                        }
                                    }
                                    None => {}
                                }
                            }
                            if let Some(e) = p.error() {
                                ui.colored_label(ui::ERR(), e);
                            }
                        });
                    }
                });
            }
            Tab::Settings => {
                ui.heading("Ayarlar");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let w = (ui.available_width() - 10.0) / 2.0;
                    for (light, name) in [(false, "Antrasit (koyu)"), (true, "Gri (açık)")] {
                        let btn = egui::Button::new(name).selected(self.settings.light_theme == light).rounding(14.0);
                        if ui.add_sized(vec2(w, 56.0), btn).clicked() {
                            self.settings.light_theme = light;
                            self.settings.save();
                            ui::set_light(light);
                            ui::apply(ui.ctx());
                        }
                    }
                });
                ui.add_space(12.0);
                let mut a = self.autostart;
                if switch_row(ui, "Windows ile birlikte başlat", "Sistem tepsisinde gizli açılır", &mut a) {
                    match settings::set_autostart(a) {
                        Ok(()) => self.autostart = a,
                        Err(e) => self.log.push(format!("Başlangıç ayarı yazılamadı: {e}")),
                    }
                }
                ui.add_space(8.0);
                if switch_row(ui, "Kapatınca tepside çalışsın", "Pencere kapansa da uygulama açık kalır", &mut self.settings.close_to_tray) {
                    self.settings.save();
                }
                if self.tray.is_none() {
                    ui.colored_label(ui::ERR(), "Sistem tepsisi ikonu oluşturulamadı; pencere kapatılınca uygulama kapanır.");
                }
                ui.add_space(12.0);
                self.update_card(ui);
                ui.add_space(12.0);
                ui.collapsing("Kayıt", |ui| {
                    egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                        for l in &self.log {
                            ui.monospace(l);
                        }
                    });
                });
            }
            _ => {}
        });
        });


    }
}

const IPC_ADDR: &str = "127.0.0.1:47932";

/// Uygulamaya gomulu baslangic profili: M0 = "naber" yaz + Enter, M1 = F22 + Win+L
/// Tusun LED zincirindeki sirasi
fn switch_row(ui: &mut egui::Ui, title: &str, hint: &str, on: &mut bool) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 68.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *on, 0.15);
    let p = ui.painter();
    p.rect_filled(r, 14.0, ui::PANEL());
    p.text(r.left_center() + vec2(20.0, -10.0), Align2::LEFT_CENTER, title, ui::medium(16.0), ui::TEXT());
    p.text(r.left_center() + vec2(20.0, 13.0), Align2::LEFT_CENTER, hint, egui::FontId::proportional(13.0), ui::MUTED());
    let track = Rect::from_center_size(r.right_center() - vec2(44.0, 0.0), vec2(46.0, 26.0));
    p.rect_filled(track, 13.0, ui::HAIRLINE().lerp_to_gamma(Color32::from_rgb(0x79, 0xb5, 0x86), t));
    p.circle_filled(track.left_center() + vec2(13.0 + 20.0 * t, 0.0), 11.0, Color32::WHITE);
    resp.clicked()
}

fn big_slider(ui: &mut egui::Ui, name: &str, v: &mut u8) {
    ui.label(format!("{name}   {v}"));
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click_and_drag());
    if let Some(pos) = resp.interact_pointer_pos() {
        *v = (((pos.x - r.left()) / r.width()).clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    ui.painter().rect_filled(r, 12.0, ui::HAIRLINE());
    let fill = Rect::from_min_size(r.min, vec2(r.width() * *v as f32 / 255.0, r.height()));
    ui.painter().rect_filled(fill, 12.0, ui::TEXT());
}

fn rail_icon(p: &egui::Painter, c: Pos2, n: usize, col: Color32) {
    let s = egui::Stroke::new(1.8_f32, col);
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([c + vec2(a.0, a.1), c + vec2(b.0, b.1)], s);
    };
    match n {
        0 => {
            p.rect_stroke(Rect::from_center_size(c, vec2(26.0, 17.0)), 3.0, s);
            for x in [-7.0, 0.0, 7.0] {
                p.circle_filled(c + vec2(x, -3.0), 1.4, col);
            }
            line((-6.0, 4.0), (6.0, 4.0));
        }
        1 => {
            line((-5.0, -8.0), (-12.0, 0.0));
            line((-12.0, 0.0), (-5.0, 8.0));
            line((5.0, -8.0), (12.0, 0.0));
            line((12.0, 0.0), (5.0, 8.0));
        }
        2 => {
            p.circle_stroke(c, 5.0, s);
            for k in 0..8 {
                let d = egui::Vec2::angled(k as f32 * std::f32::consts::FRAC_PI_4);
                p.line_segment([c + d * 8.0, c + d * 11.5], s);
            }
        }
        _ => {
            line((0.0, -10.0), (0.0, 4.0));
            line((-6.0, -2.0), (0.0, 4.0));
            line((6.0, -2.0), (0.0, 4.0));
            line((-10.0, 10.0), (10.0, 10.0));
        }
    }
}

fn led_index(row: usize, col: usize) -> Option<usize> {
    const CHAIN: [(usize, usize); 17] = [
        (0, 0), (0, 1), (0, 2), (0, 3), (2, 3), (1, 2), (1, 1), (1, 0), (2, 0),
        (2, 1), (2, 2), (3, 2), (3, 1), (3, 0), (4, 1), (4, 2), (4, 3),
    ];
    CHAIN.iter().position(|&k| k == (row, col))
}

fn wheel(h: u8) -> [u8; 3] {
    match h {
        0..=84 => [255 - h * 3, h * 3, 0],
        85..=169 => [0, 255 - (h - 85) * 3, (h - 85) * 3],
        _ => [(h - 170) * 3, 0, 255 - (h - 170) * 3],
    }
}

fn scale(c: [u8; 3], k: u32) -> [u8; 3] {
    c.map(|v| (v as u32 * k / 255) as u8)
}

/// Yuvarlak renk paleti: aci = renk tonu, merkezden uzaklik = doygunluk
fn color_wheel(ui: &mut egui::Ui, rgb: &mut [u8; 3], size: f32) -> bool {
    use egui::epaint::{Hsva, Mesh};
    const SEG: u32 = 72;
    const RINGS: u32 = 8;
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click_and_drag());
    let (center, radius) = (rect.center(), rect.width() / 2.0 - 6.0);
    let color = |h: f32, s: f32| -> Color32 {
        let [r, g, b] = Hsva::new(h, s, 1.0, 1.0).to_srgb();
        Color32::from_rgb(r, g, b)
    };
    let point = |h: f32, s: f32| center + egui::Vec2::angled(h * std::f32::consts::TAU) * (s * radius);
    let mut mesh = Mesh::default();
    for ring in 0..=RINGS {
        for seg in 0..=SEG {
            let (h, s) = (seg as f32 / SEG as f32, ring as f32 / RINGS as f32);
            mesh.colored_vertex(point(h, s), color(h, s));
        }
    }
    for ring in 0..RINGS {
        for seg in 0..SEG {
            let a = ring * (SEG + 1) + seg;
            let b = a + SEG + 1;
            mesh.add_triangle(a, b, a + 1);
            mesh.add_triangle(a + 1, b, b + 1);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
    let mut changed = false;
    if let Some(p) = resp.interact_pointer_pos() {
        let d = p - center;
        let h = (d.angle() / std::f32::consts::TAU).rem_euclid(1.0);
        *rgb = Hsva::new(h, (d.length() / radius).min(1.0), 1.0, 1.0).to_srgb();
        changed = true;
    }
    let hsv = Hsva::from_srgb(*rgb);
    let mark = point(hsv.h, hsv.s);
    ui.painter().circle(mark, 7.0, Color32::from_rgb(rgb[0], rgb[1], rgb[2]), egui::Stroke::new(2.0_f32, Color32::WHITE));
    ui.painter().circle_stroke(mark, 8.5, egui::Stroke::new(1.0_f32, Color32::BLACK));
    changed
}

fn backup_path() -> std::path::PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).unwrap_or_default();
    std::path::PathBuf::from(home).join("nexapad-rmk-yedek.json")
}

fn basic_layout_keys() -> Vec<(u16, f32, f32, f32, f32)> {
    let mut k: Vec<(u16, f32, f32, f32, f32)> = vec![];
    // fonksiyon satiri
    k.push((0x29, 0.0, 0.0, 1.0, 1.0)); // Esc
    for i in 0..4u16 { k.push((0x3A + i, 2.0 + i as f32, 0.0, 1.0, 1.0)); }
    for i in 0..4u16 { k.push((0x3E + i, 6.5 + i as f32, 0.0, 1.0, 1.0)); }
    for i in 0..4u16 { k.push((0x42 + i, 11.0 + i as f32, 0.0, 1.0, 1.0)); }
    for (i, c) in [0x46u16, 0x47, 0x48].iter().enumerate() { k.push((*c, 15.25 + i as f32, 0.0, 1.0, 1.0)); }
    // sayi satiri
    k.push((0x35, 0.0, 1.5, 1.0, 1.0));
    for i in 0..10u16 { k.push((if i == 9 { 0x27 } else { 0x1E + i }, 1.0 + i as f32, 1.5, 1.0, 1.0)); }
    k.push((0x2D, 11.0, 1.5, 1.0, 1.0));
    k.push((0x2E, 12.0, 1.5, 1.0, 1.0));
    k.push((0x2A, 13.0, 1.5, 2.0, 1.0)); // Backspace
    for (i, c) in [0x49u16, 0x4A, 0x4B].iter().enumerate() { k.push((*c, 15.25 + i as f32, 1.5, 1.0, 1.0)); }
    for (i, c) in [0x53u16, 0x54, 0x55, 0x56].iter().enumerate() { k.push((*c, 18.5 + i as f32, 1.5, 1.0, 1.0)); }
    // QWERTY satiri
    k.push((0x2B, 0.0, 2.5, 1.5, 1.0)); // Tab
    for (i, c) in [0x14u16, 0x1A, 0x08, 0x15, 0x17, 0x1C, 0x18, 0x0C, 0x12, 0x13].iter().enumerate() {
        k.push((*c, 1.5 + i as f32, 2.5, 1.0, 1.0));
    }
    k.push((0x2F, 11.5, 2.5, 1.0, 1.0));
    k.push((0x30, 12.5, 2.5, 1.0, 1.0));
    k.push((0x31, 13.5, 2.5, 1.5, 1.0));
    for (i, c) in [0x4Cu16, 0x4D, 0x4E].iter().enumerate() { k.push((*c, 15.25 + i as f32, 2.5, 1.0, 1.0)); }
    for (i, c) in [0x5Fu16, 0x60, 0x61].iter().enumerate() { k.push((*c, 18.5 + i as f32, 2.5, 1.0, 1.0)); }
    k.push((0x57, 21.5, 2.5, 1.0, 2.0)); // Num +
    // ASDF satiri
    k.push((0x39, 0.0, 3.5, 1.75, 1.0)); // Caps
    for (i, c) in [0x04u16, 0x16, 0x07, 0x09, 0x0A, 0x0B, 0x0D, 0x0E, 0x0F].iter().enumerate() {
        k.push((*c, 1.75 + i as f32, 3.5, 1.0, 1.0));
    }
    k.push((0x33, 10.75, 3.5, 1.0, 1.0));
    k.push((0x34, 11.75, 3.5, 1.0, 1.0));
    k.push((0x28, 12.75, 3.5, 2.25, 1.0)); // Enter
    for (i, c) in [0x5Cu16, 0x5D, 0x5E].iter().enumerate() { k.push((*c, 18.5 + i as f32, 3.5, 1.0, 1.0)); }
    // ZXCV satiri
    k.push((0xE1, 0.0, 4.5, 2.25, 1.0)); // LShift
    for (i, c) in [0x1Du16, 0x1B, 0x06, 0x19, 0x05, 0x11, 0x10].iter().enumerate() {
        k.push((*c, 2.25 + i as f32, 4.5, 1.0, 1.0));
    }
    k.push((0x36, 9.25, 4.5, 1.0, 1.0));
    k.push((0x37, 10.25, 4.5, 1.0, 1.0));
    k.push((0x38, 11.25, 4.5, 1.0, 1.0));
    k.push((0xE5, 12.25, 4.5, 2.75, 1.0)); // RShift
    k.push((0x52, 16.25, 4.5, 1.0, 1.0)); // Yukari
    for (i, c) in [0x59u16, 0x5A, 0x5B].iter().enumerate() { k.push((*c, 18.5 + i as f32, 4.5, 1.0, 1.0)); }
    k.push((0x58, 21.5, 4.5, 1.0, 2.0)); // Num Enter
    // alt satir
    k.push((0xE0, 0.0, 5.5, 1.25, 1.0));
    k.push((0xE3, 1.25, 5.5, 1.25, 1.0));
    k.push((0xE2, 2.5, 5.5, 1.25, 1.0));
    k.push((0x2C, 3.75, 5.5, 6.25, 1.0)); // Bosluk
    k.push((0xE6, 10.0, 5.5, 1.25, 1.0));
    k.push((0xE7, 11.25, 5.5, 1.25, 1.0));
    k.push((0x65, 12.5, 5.5, 1.25, 1.0)); // Menu
    k.push((0xE4, 13.75, 5.5, 1.25, 1.0));
    k.push((0x50, 15.25, 5.5, 1.0, 1.0)); // Sol
    k.push((0x51, 16.25, 5.5, 1.0, 1.0)); // Asagi
    k.push((0x4F, 17.25, 5.5, 1.0, 1.0)); // Sag
    k.push((0x62, 18.5, 5.5, 2.0, 1.0)); // Num 0
    k.push((0x63, 20.5, 5.5, 1.0, 1.0)); // Num .
    k
}

/// Klavye yerlesimini cizer; tiklanan kodu `pick`'e, ustune gelinenin aciklamasini `hover`'a yazar
fn draw_basic_layout(ui: &mut egui::Ui, enabled: bool, height: f32, hover: &mut Option<String>, pick: &mut Option<u16>) {
    // hem genislige hem de cizgiyle ayarlanan yukseklige gore buyur
    let unit = ((ui.available_width() - 12.0) / 22.5).min(height / 6.6).clamp(20.0, 80.0);
    let (area, _) = ui.allocate_exact_size(vec2(22.5 * unit, 6.5 * unit), Sense::hover());
    let gap = 4.0;
    for (code, x, y, w, h) in basic_layout_keys() {
        let rect = Rect::from_min_size(area.min + vec2(x * unit, y * unit), vec2(w * unit - gap, h * unit - gap));
        let resp = ui.interact(rect, ui.id().with(("basickey", code)), Sense::click());
        let (m, s) = keycodes::legend(code);
        ui::draw_cap(ui, rect, &resp, &Cap { main: &m, sub: &s, selected: false, tone: Tone::Normal, enabled });
        if resp.hovered() {
            *hover = Some(keycodes::describe(code));
        }
        if resp.clicked() && enabled {
            *pick = Some(code);
        }
    }
}

fn main() -> eframe::Result<()> {
    let start_hidden = std::env::args().any(|a| a == "--tray");
    // Tek kopya: zaten calisan varsa onu one getir ve cik (ayni F tuslarini iki kopya tutmasin)
    if std::env::args().any(|a| a == "--guncellendi") {
        for _ in 0..50 {
            if std::net::TcpListener::bind(IPC_ADDR).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    let listener = match std::net::TcpListener::bind(IPC_ADDR) {
        Ok(l) => Some(l),
        Err(_) => {
            if !start_hidden {
                if let Ok(mut s) = std::net::TcpStream::connect(IPC_ADDR) {
                    let _ = s.write_all(b"show");
                }
            }
            return Ok(());
        }
    };
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(egui::IconData { rgba: tray::icon_rgba(64), width: 64, height: 64 })
            .with_inner_size([1100.0, 820.0])
            .with_min_inner_size([640.0, 560.0])
            .with_title("Nexapad RMK"),
        ..Default::default()
    };
    eframe::run_native("Nexapad RMK", opts, Box::new(move |cc| Ok(Box::new(App::new(cc, start_hidden, listener)))))
}
