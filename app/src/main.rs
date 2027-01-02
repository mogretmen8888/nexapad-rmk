#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod convert;
mod device;
mod home;
mod titlebar;
mod keycodes;
mod layout;
mod pad;
mod paint;
mod plugins;
mod settings;
mod status;
mod tray;
mod update;
mod vial;
mod wallpaper;
mod generate;
mod views;

use device::{Cmd, Evt};
use eframe::egui::{self, vec2, Color32, Rect};
use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};
use rmk_types::lighting::Lighting;
use vial::{idx, Action, LAYERS};

#[derive(PartialEq, Clone, Copy)]
enum Cat {
    Basic,
    IsoJis,
    Layers,
    Quantum,
    Backlight,
    Media,
    User,
    Macro,
}

struct App {
    updater: update::Updater,
    cmd: tokio::sync::mpsc::UnboundedSender<Cmd>,
    evt: Receiver<Evt>,
    connected: bool,
    /// kullanici guncelleme baslatti: ortadaki pencere acik
    updating: bool,
    devices: Vec<device::Dev>,
    enc_steps: i32,
    wall: wallpaper::State,
    encoder: [[u16; 2]; 4],
    /// secili cevirme yonu: 0 sola, 1 saga
    enc_dir: Option<usize>,
    vsys: Option<u16>,
    old_firmware: bool,
    /// tus testinde keymap kilidi (kullanici acar)
    test_lock: bool,
    test_sent: Option<Instant>,
    lock: Option<Result<(), String>>,
    macro_raw: bool,
    /// silinmeyi bekleyen favori (ustunde carpi var)
    preset_del: Option<usize>,
    /// kaydiricilarin ekrandaki degeri (0-100), hedefe kayar; NaN: henuz cizilmedi
    slider_shown: [f32; 2],
    /// suruklenen makro adimi: (makro, adim, tutulan nokta)
    step_drag: Option<(usize, usize, egui::Vec2)>,
    /// adim kartlarinin o anki yeri (kayma animasyonu)
    step_pos: (usize, Vec<egui::Vec2>),
    light: Option<Lighting>,
    light_dirty: Option<Instant>,
    /// cihaza gonderilecek: [ana, katman 1..3]
    unsent: [bool; 4],
    /// katman 1..3 isigi; bos: firmware desteklemiyor ya da bagli degil
    layers: Vec<rmk_types::lighting::LayerLighting>,
    /// padde etkin katman; degisince gorunen katman da ona gecer
    dev_layer: usize,
    preview_sent: u8,
    preview: [[u8; 3]; 18],
    heat: [u8; 18],
    anim_tick: u32,
    anim_at: Instant,
    last_vsys: Instant,
    keymap: Vec<u16>,
    layer: usize,
    input: String,
    cat: Cat,
    b_mods: [bool; 5], // ctl, sft, alt, gui, sag
    b_key: String,
    b_layer: usize,
    macro_text: Vec<String>,
    macro_sel: usize,
    macro_err: Option<String>,
    last_matrix: Instant,
    log: Vec<String>,
    plugins: plugins::PluginHost,
    actions: Vec<plugins::ActionInfo>,
    settings: settings::Settings,
    autostart: bool,
    quitting: Arc<AtomicBool>,
    win: tray::WinCtl,
    tray: Option<tray_icon::TrayIcon>,
    /// pencereye ve tepsiye en son uygulanan logo
    applied_icon: Option<u8>,
    logo_tex: Vec<egui::TextureHandle>,
    hide_first: bool,
    tab: usize,
    /// pad() cizim olcegi (giris ekraninda kucuk)
    pad_zoom: f32,
    /// guncelleme penceresi acik mi
    update_open: bool,
    /// giris ekranindan cihaza girildigi an (kisa acilis gecisi)
    entered: Option<f64>,
    menu: usize,
    /// secili tus; bos arka plana tiklayinca None
    sel: Option<usize>,
    /// bos (widget olmayan) yere basilan nokta; panelin ustunde degilse secim kalkar
    bg_press: Option<egui::Pos2>,
    /// tus basina isik modunda coklu secim (KEYS sirasiyla bitler)
    multi: u32,
    /// bu karede cizilen panellerin alanlari
    solid: Vec<Rect>,
    matrix: Vec<bool>,
    seen: [bool; 18],
    anims: [Option<pad::Anim>; 18],
    macro_saved: Vec<String>,
    /// makro sekme seridinin kaydirma miktari
    macro_scroll: f32,
    prev_effect: u8,
    show_log: bool,
    hover: String,
    tw_panel: paint::Tween,
    tw_test: paint::Tween,
    test_k: f32,
    tw_light: paint::Tween,
    tw_macro: paint::Tween,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, start_hidden: bool, listener: Option<std::net::TcpListener>) -> Self {
        paint::fonts(&cc.egui_ctx);
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);
        cc.egui_ctx.style_mut(|s| s.interaction.selectable_labels = false);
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
        let plugins = plugins::PluginHost::new(settings.disabled_plugins.iter().cloned().collect());
        plugins.debug.store(settings.debug_log, Ordering::Relaxed);
        let actions = plugins.actions();
        if hide_first {
            win.cloak(true);
        }
        Self {
            updater: update::Updater::new(&cc.egui_ctx),
            cmd,
            evt: erx,
            connected: false,
            updating: std::env::args().any(|a| a == "--guncelleme-test"),
            devices: device::demo(),
            enc_steps: 0,
            wall: Default::default(),
            encoder: [[1; 2]; 4],
            enc_dir: None,
            vsys: None,
            old_firmware: false,
            test_lock: false,
            test_sent: None,
            lock: None,
            macro_raw: false,
            preset_del: None,
            slider_shown: [f32::NAN; 2],
            step_drag: None,
            step_pos: (0, vec![]),
            light: None,
            light_dirty: None,
            unsent: [false; 4],
            layers: vec![],
            dev_layer: 0,
            preview_sent: 0,
            preview: [[0; 3]; 18],
            heat: [0; 18],
            anim_tick: 0,
            anim_at: Instant::now(),
            last_vsys: Instant::now(),
            keymap: vec![if std::env::args().any(|a| a == "--demo") { 1 } else { 0 }; LAYERS * 20],
            layer: 0,
            input: String::new(),
            cat: Cat::Basic,
            b_mods: [false; 5],
            b_key: String::new(),
            b_layer: 0,
            macro_text: vec![],
            macro_sel: 0,
            macro_err: None,
            last_matrix: Instant::now(),
            log: vec![],
            plugins,
            actions,
            settings,
            autostart: settings::autostart_is_on(),
            quitting,
            win,
            tray,
            applied_icon: None,
            logo_tex: vec![],
            hide_first,
            tab: home::HOME,
            update_open: false,
            pad_zoom: 1.0,
            entered: None,
            menu: 0,
            sel: Some(0),
            bg_press: None,
            multi: 0,
            solid: vec![],
            matrix: vec![false; 20],
            seen: [false; 18],
            anims: [None; 18],
            macro_saved: vec![],
            macro_scroll: 0.0,
            prev_effect: 4,
            show_log: false,
            hover: String::new(),
            tw_panel: Default::default(),
            tw_test: Default::default(),
            test_k: 0.0,
            tw_light: Default::default(),
            tw_macro: Default::default(),
        }
    }

    /// Uygulamayi tamamen kapatir (pencere gorunur oldugu icin normal kapatma yolu yeterli)
    fn quit_app(&self, ctx: &egui::Context) {
        self.quitting.store(true, Ordering::SeqCst);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    /// Firmware yazilacaksa once tuslar ve makrolar yedeklenir.
    fn start_update(&mut self, ctx: &egui::Context) {
        self.updating = true;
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
        if !self.connected {
            return;
        }
        let Some(sel) = self.sel else { return };
        if let Some(d) = self.enc_dir.filter(|_| layout::model() == layout::M36 && sel == layout::ENCODER) {
            self.encoder[self.layer][d] = code;
            let _ = self.cmd.send(Cmd::SetEncoder { layer: self.layer as u8, codes: self.encoder[self.layer] });
            return;
        }
        let k = &layout::keys()[sel];
        self.keymap[idx(self.layer, k.row, k.col)] = code;
        self.input = keycodes::format(code);
        let _ = self.cmd.send(Cmd::SetKey { layer: self.layer as u8, row: k.row as u8, col: k.col as u8, code });
    }

    fn save_backup(&mut self) {
        let data = serde_json::json!({ "keymap": self.keymap[..LAYERS * vial::rows() * vial::cols()], "macros": self.macro_text, "light": self.light, "layers": self.layers });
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
        let layers = std::fs::read_to_string(backup_path()).ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| serde_json::from_value::<Vec<rmk_types::lighting::LayerLighting>>(v["layers"].clone()).ok());
        if let Some(layers) = layers.filter(|l| l.len() == self.layers.len()) {
            for l in &layers {
                let _ = self.cmd.send(Cmd::SetLayerLighting(*l));
            }
            self.layers = layers;
        }
        match read() {
            Ok((mut map, macros)) if map.len() == LAYERS * vial::rows() * vial::cols() => {
                let n = vial::rows() * vial::cols();
                for (i, &code) in map.iter().enumerate() {
                    if code != self.keymap[i] {
                        let (layer, row, col) = ((i / n) as u8, (i % n / vial::cols()) as u8, (i % vial::cols()) as u8);
                        let _ = self.cmd.send(Cmd::SetKey { layer, row, col, code });
                    }
                }
                map.resize(LAYERS * 20, 0);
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
                Evt::Layer(n) => {
                    let n = (n as usize).min(LAYERS - 1);
                    if n != self.dev_layer {
                        (self.dev_layer, self.layer) = (n, n);
                        // yeni katmanin renkleri ayni karede hesaplansin
                        self.anim_at = Instant::now() - Duration::from_millis(20);
                    }
                }
                Evt::Lock(r) => self.lock = Some(r),
                Evt::Firmware(v) => self.old_firmware = v.map_or(true, |v| v < update::MIN_AUTO),
                // kullanici su an ayarliyorsa uzerine yazma
                Evt::Lighting(l) => {
                    if self.light_dirty.is_none() {
                        self.light = l;
                    }
                }
                Evt::Layers(l) => {
                    if self.light_dirty.is_none() {
                        self.layers = l;
                    }
                }
                Evt::Connected(c) => {
                    if !c {
                        self.layers.clear();
                        self.preview_sent = 0;
                        self.dev_layer = 0;
                        self.unsent = [false; 4];
                        self.matrix.fill(false);
                        self.light = None;
                        self.lock = None;
                    }
                    self.connected = c;
                }
                Evt::Encoder(e) => {
                    for (a, b) in self.encoder.iter_mut().zip(e) {
                        *a = b;
                    }
                }
                Evt::Devices(d) => {
                    // acik olan pad cikarildiysa baska pade atlama: giris ekranina don
                    let sel = device::SELECTED.lock().unwrap().clone();
                    let gone = !sel.is_empty() && !d.iter().any(|x| x.id == sel);
                    self.devices = d;
                    if gone && (self.tab == 0 || self.tab == 1) {
                        (self.sel, self.multi, self.enc_dir) = (None, 0, None);
                        self.go_home();
                    }
                }
                Evt::Log(s) => {
                    self.log.push(s);
                    if self.log.len() > 200 {
                        self.log.remove(0);
                    }
                }
                Evt::Keymap(mut k) => {
                    k.resize(LAYERS * 20, 0);
                    self.keymap = k;
                }
                Evt::Macros(m) => {
                    self.macro_text = m.iter().map(|a| vial::macro_to_text(a)).collect();
                    self.macro_saved = self.macro_text.clone();
                    self.macro_sel = self.macro_sel.min(self.macro_text.len().saturating_sub(1));
                }
                Evt::Matrix(m) => {
                    // padde basilan tus ekrandaki pad'de de coker
                    for (i, k) in layout::keys().iter().enumerate() {
                        let n = k.row * vial::cols() + k.col;
                        let (now, was) = (m.get(n) == Some(&true), self.matrix.get(n) == Some(&true));
                        if now && !was {
                            self.anims[i] = Some(pad::Anim::new(false));
                            if self.tab == 1 {
                                self.seen[i] = true;
                            }
                        } else if !now && was {
                            if let Some(a) = &mut self.anims[i] {
                                a.release();
                            }
                        }
                    }
                    self.matrix = m;
                }
            }
        }
    }

    fn pressed(&self, i: usize) -> bool {
        let k = &layout::keys()[i];
        self.matrix.get(k.row * vial::cols() + k.col) == Some(&true)
    }

    /// (ana yazi, alt yazi); plugin tuslari kisa adini + plugin adini gosterir
    fn legend_at(&self, layer: usize, i: usize) -> (String, String) {
        let k = &layout::keys()[i];
        let code = self.keymap[idx(layer, k.row, k.col)];
        match self.actions.iter().find(|a| a.code == code) {
            Some(a) => (a.short.clone(), a.plugin.clone()),
            None => keycodes::legend(code),
        }
    }

    fn key_name(&self, layer: usize, i: usize) -> String {
        let k = &layout::keys()[i];
        match self.keymap[idx(layer, k.row, k.col)] {
            0 => String::new(),
            // cihazdan okunmadan once v17 adlari
            _ if !self.connected => ["Stop", "Play", "Prev", "Next", "F19", "F20", "F21", "Num +", "F16", "F17", "F18", "F13", "F14", "F15", "Num Ent", "IŞIK", "PrtSc", "F22"].get(i).copied().filter(|_| layout::model() == layout::M45).unwrap_or(["Stop", "Play", "Prev", "Next", "IŞIK", "PrtSc", "F19", "F20", "F21", "F16", "F17", "F18", "F13", "F14", "BOOTSEL", "Num +", "Num Ent", "F22"][i.min(17)]).into(),
            // transparan: alt (ana) katmandaki tus gosterilir
            1 if layer > 0 => self.key_name(0, i),
            1 => "Trns".into(),
            _ => self.legend_at(layer, i).0,
        }
    }

    /// Transparan tus: degeri alt katmandan gelir, soluk ve salt okunur gosterilir
    fn inherited(&self, layer: usize, i: usize) -> bool {
        let k = &layout::keys()[i];
        layer > 0 && self.keymap[idx(layer, k.row, k.col)] == 1
    }

    /// Lighting sayfasinda "Seçili tuş" modu acik mi
    fn per_key_editing(&self) -> bool {
        self.tab == 0 && self.menu == 2 && self.wheel_key()
    }

    /// Secili tuslar (bit = KEYS sirasi); tus basina modda birden fazla olabilir
    fn selection(&self) -> u32 {
        let one = self.sel.map_or(0, |i| 1 << i);
        if self.per_key_editing() { self.multi | one } else { one }
    }

    /// add: Ctrl/Shift ile tik, tusu secime ekler ya da cikarir
    fn click_key(&mut self, i: usize, add: bool) {
        if !(add && self.per_key_editing()) {
            (self.sel, self.multi) = (Some(i), 0);
            return;
        }
        self.multi = self.selection() ^ (1 << i);
        self.sel = if self.multi >> i & 1 == 1 {
            Some(i)
        } else {
            (self.multi != 0).then(|| self.multi.trailing_zeros() as usize)
        };
    }

    /// "Tus basina" efektinde renk secili tuslara, diger efektlerde tum cihaza uygulanir
    fn wheel_key(&self) -> bool {
        self.edit_light().is_some_and(|l| l.effect == 2)
    }

    /// Isigi gosterilen katman: Tuslar sekmesinde secili olan, digerlerinde paddeki
    fn editing_layer(&self) -> usize {
        if self.tab == 0 { self.layer } else { self.dev_layer }
    }

    /// Gosterilen katmanin ayari (Lighting sayfasinda duzenlenen). Ozel isigi kapali katman anayi gosterir.
    fn edit_light(&self) -> Option<Lighting> {
        let base = self.light?;
        let layer = self.editing_layer().checked_sub(1).and_then(|i| self.layers.get(i));
        Some(layer.filter(|l| l.enabled).map_or(base, |l| l.light))
    }

    /// Duzenlenen hedefi degistirir; katmanda yapilan her degisiklik ozel isigi acar
    fn change_light(&mut self, l: Lighting) {
        let n = self.editing_layer();
        if n == 0 {
            return self.change_base(l);
        }
        let same = self.edit_light() == Some(l);
        let Some(layer) = self.layers.get_mut(n - 1) else { return };
        if layer.enabled && same {
            return;
        }
        layer.enabled = true;
        layer.light = l;
        self.touch(n);
    }

    fn change_base(&mut self, l: Lighting) {
        if self.light != Some(l) {
            if l.effect != 0 {
                self.prev_effect = l.effect;
            }
            self.light = Some(l);
            self.touch(0);
        }
    }

    fn touch(&mut self, target: usize) {
        self.unsent[target] = true;
        self.light_dirty = Some(Instant::now());
    }

    /// "Sadece dolu tuslar" acik katmanlarin LED maskesini keymap ile esit tutar
    fn sync_masks(&mut self) {
        for n in 0..self.layers.len() {
            let layer = self.layers[n];
            let mut mask = rmk_types::lighting::ALL_LEDS;
            if layer.only_assigned {
                mask = 0;
                for (i, k) in layout::keys().iter().enumerate() {
                    // 0: bos, 1: alttaki katman
                    if self.keymap[idx(n + 1, k.row, k.col)] > 1 {
                        mask |= 1 << led_index(i);
                    }
                }
            }
            if layer.mask != mask {
                self.layers[n].mask = mask;
                self.touch(n + 1);
            }
        }
    }

    /// Tusun o anki LED tonu (tam parlak) ve gorunur siddeti (0..1).
    /// Siddet 0'a yaklastikca tus kesintisiz olarak "isik kapali" gorunumune doner.
    fn led(&self, i: usize) -> Option<(Color32, f32)> {
        if layout::model() == layout::M36 && i == layout::ENCODER {
            return None;
        }
        let l = self.edit_light()?;
        let layer = self.editing_layer().checked_sub(1).and_then(|n| self.layers.get(n));
        if layer.is_some_and(|x| x.enabled && x.mask >> led_index(i) & 1 == 0) {
            return None;
        }
        let [r, g, b] = self.preview[led_index(i)];
        let peak = r.max(g).max(b);
        if l.effect == 0 || l.brightness == 0 || peak == 0 {
            return None;
        }
        let full = |v: u8| (v as u32 * 255 / peak as u32) as u8;
        // karekok: dusuk parlakliklar ekranda da secilebilsin
        let level = peak as f32 / 255.0 * (l.brightness as f32 / 255.0).sqrt();
        Some((Color32::from_rgb(full(r), full(g), full(b)), level))
    }

    fn reload_plugins(&mut self) {
        self.plugins.disabled = self.settings.disabled_plugins.iter().cloned().collect();
        self.plugins.reload();
        self.actions = self.plugins.actions();
        self.log.push("Pluginler yeniden yüklendi".into());
    }

    fn toggle_plugin(&mut self, name: String, on: bool) {
        self.settings.disabled_plugins.retain(|n| *n != name);
        if !on {
            self.settings.disabled_plugins.push(name);
        }
        self.settings.save();
        self.reload_plugins();
    }

    fn set_option(&mut self, which: usize, on: bool) {
        match which {
            0 => {
                self.plugins.debug.store(on, Ordering::Relaxed);
                self.settings.debug_log = on;
                self.settings.save();
            }
            1 => match settings::set_autostart(on) {
                Ok(()) => self.autostart = on,
                Err(e) => self.log.push(format!("Başlangıç ayarı yazılamadı: {e}")),
            },
            _ => {
                self.settings.close_to_tray = on;
                self.settings.save();
            }
        }
    }

    /// Firmware'deki (leds.rs) animasyonlarla ayni formul
    fn update_preview(&mut self) {
        let Some(l) = self.edit_light() else { return };
        let frames = self.anim_at.elapsed().as_millis() as u32 / 20;
        if frames == 0 {
            return;
        }
        self.anim_at = Instant::now();
        self.anim_tick = self.anim_tick.wrapping_add(frames.wrapping_mul(1 + l.speed as u32 * 8));
        let t = (self.anim_tick >> 8) as u8;
        let head = (self.anim_tick >> 10) as usize % layout::count();
        let fade = frames.saturating_mul(4 + l.speed as u32 / 16).min(255) as u8;
        for key in 0..layout::count() {
            {
                let i = led_index(key);
                let down = self.pressed(key);
                self.heat[i] = if down { 255 } else { self.heat[i].saturating_sub(fade) };
                self.preview[i] = match l.effect {
                    1 => l.color,
                    2 => l.keys.get(i).copied().unwrap_or([0; 3]),
                    3 => scale(l.color, if t < 128 { t as u32 * 2 } else { (255 - t) as u32 * 2 }),
                    4 => wheel(t.wrapping_add(i as u8 * 15)),
                    5 => wheel(t),
                    6 => scale(l.color, self.heat[i] as u32),
                    7 => scale(l.color, match (head + layout::count() - i) % layout::count() { 0 => 255, 1 => 120, 2 => 50, 3 => 20, _ => 0 }),
                    _ => [0; 3],
                };
            }
        }
    }

}

impl eframe::App for App {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        paint::theme(self.settings.light_theme).bg.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_events();
        // tepside gizli acilista da uygulansin diye cizimden once
        if self.applied_icon != Some(self.settings.app_icon) {
            let kind = self.settings.app_icon;
            // acilista yalnizca varsayilandan farkli logo icin (kurulum kisayollari yeniler)
            if self.applied_icon.is_some() || kind != 0 {
                tray::update_shortcuts(kind as usize);
            }
            self.applied_icon = Some(kind);
            ctx.send_viewport_cmd(egui::ViewportCommand::Icon(Some(std::sync::Arc::new(logo_icon(kind)))));
            self.win.set_taskbar_icon(kind as usize);
            if let Some(tray) = &self.tray {
                let _ = tray.set_icon(Some(tray::make_icon(kind as usize)));
            }
        }
        for l in self.plugins.take_logs() {
            self.log.push(l);
        }
        while self.log.len() > 200 {
            self.log.remove(0);
        }

        // eframe ilk kareden sonra pencereyi kendisi gosterir: gizlemeyi ondan SONRA yap,
        // yoksa pencere acik kalir ama cizilmez (siyah ekran)
        if self.hide_first {
            if ctx.cumulative_pass_nr() == 0 {
                ctx.request_repaint();
            } else {
                self.hide_first = false;
                self.win.hide();
                self.win.cloak(false);
            }
        }
        if ctx.input(|i| i.viewport().close_requested())
            && self.settings.close_to_tray
            && self.tray.is_some()
            && !self.quitting.load(Ordering::SeqCst)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            // tepside gizliyken pad kilitli kalmasin
            if self.tab == 1 {
                self.tab = 0;
                self.test_sent = None;
                self.lock = None;
                let _ = self.cmd.send(Cmd::TestMode(false));
            }
            if self.preview_sent != 0 {
                self.preview_sent = 0;
                let _ = self.cmd.send(Cmd::Preview(0));
            }
            self.win.hide();
        }

        if self.light_dirty.is_some_and(|t| t.elapsed() > Duration::from_millis(350)) && !ctx.input(|i| i.pointer.any_down()) {
            self.light_dirty = None;
            let unsent = std::mem::take(&mut self.unsent);
            if let (true, Some(l)) = (unsent[0], self.light) {
                let _ = self.cmd.send(Cmd::SetLighting(l));
            }
            for (i, l) in self.layers.iter().enumerate() {
                if unsent[i + 1] {
                    let _ = self.cmd.send(Cmd::SetLayerLighting(*l));
                }
            }
        }
        // tepside ya da simge durumundayken cizim ve pad yoklamasi yapilmaz
        if !self.win.is_visible() || ctx.input(|i| i.viewport().minimized == Some(true)) {
            if self.preview_sent != 0 {
                self.preview_sent = 0;
                let _ = self.cmd.send(Cmd::Preview(0));
            }
            // bekleyen isik kaydi varsa pad'e yazilana kadar uyan
            if self.light_dirty.is_some() {
                ctx.request_repaint_after(Duration::from_millis(400));
            }
            return;
        }
        self.sync_masks();
        // duzenlenen katman padde de gorunsun
        let editing = self.tab == 0 && self.menu == 2 && !self.layers.is_empty();
        // padde zaten o katman etkinse onizlemeye gerek yok
        let want = if editing && self.layer != self.dev_layer { self.layer as u8 } else { 0 };
        if want != self.preview_sent {
            self.preview_sent = want;
            let _ = self.cmd.send(Cmd::Preview(want));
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
        let animated = self.connected && self.edit_light().is_some_and(|l| l.effect >= 3);
        for a in &mut self.anims {
            if let Some(x) = a {
                if x.mouse && !ctx.input(|i| i.pointer.primary_down()) {
                    x.release();
                }
                if x.value().1 {
                    *a = None;
                }
                ctx.request_repaint();
            }
        }
        ctx.request_repaint_after(Duration::from_millis(if animated { 30 } else if self.connected { 40 } else { 200 }));

        // test modu: menude kaldikca yenilenir, uygulama kapanirsa firmware 1,5 sn sonra cikar
        if self.tab != 1 {
            self.test_lock = false;
        }
        if self.tab == 1 && self.test_lock && self.connected {
            if self.test_sent.map_or(true, |t| t.elapsed() > Duration::from_millis(300)) {
                self.test_sent = Some(Instant::now());
                let _ = self.cmd.send(Cmd::TestMode(true));
            }
        } else if self.test_sent.take().is_some() {
            self.lock = None;
            let _ = self.cmd.send(Cmd::TestMode(false));
        }

        // 1920x1032 tasarim pencereye sigdirilir (v17 zoom)
        let zoom = ctx.zoom_factor();
        let native = ctx.screen_rect().size() * zoom;
        let ppp = ctx.native_pixels_per_point().unwrap_or(1.0);
        let fit = (native.x / paint::W).min(native.y / (paint::H + titlebar::BAR)).max(0.2 / ppp);
        if (fit - zoom).abs() > 0.001 {
            ctx.set_zoom_factor(fit);
            ctx.request_repaint();
        }
        let t = paint::theme(self.settings.light_theme);
        let mut visuals = if self.settings.light_theme { egui::Visuals::light() } else { egui::Visuals::dark() };
        visuals.panel_fill = t.bg;
        visuals.selection.bg_fill = t.on;
        ctx.set_visuals(visuals);
        let clear = if self.settings.wallpaper.is_empty() { 0 } else { self.settings.card_clear };
        crate::paint::CARD_CLEAR.store(clear, std::sync::atomic::Ordering::Relaxed);
        let t = crate::paint::theme(self.settings.light_theme);
        egui::CentralPanel::default().frame(egui::Frame::none().fill(t.bg)).show(ctx, |ui| {
            titlebar::resize_edges(ui.ctx());
            let offset = titlebar::canvas_offset(ui.ctx().screen_rect().size());
            // tasarim koordinatlari (0,0)'dan baslasin diye katman kaydirilir
            let id = ui.layer_id();
            ui.ctx().set_transform_layer(id, egui::emath::TSTransform::from_translation(offset));
            // tasarimin disindaki siyah kenarlar da "arka plan" sayilir
            let all = Rect::from_min_size(egui::Pos2::ZERO - offset, ui.max_rect().size());
            ui.set_clip_rect(all);
            self.wall.background(ui, all, &self.settings.wallpaper, self.settings.wall_blur, self.settings.light_theme);
            // ilk eklenen widget en altta kalir: dugme, kutu ve tuslar onceligi alir
            let bg = ui.interact(all, egui::Id::new("bg"), egui::Sense::click());
            self.bg_press = if bg.clicked() { bg.interact_pointer_pos() } else { None };
            ui.set_clip_rect(Rect::from_min_size(egui::Pos2::ZERO, vec2(paint::W, paint::H)));
            self.draw(ui);
        });
        let (mut wall, mut light) = (self.settings.wallpaper.clone(), self.settings.light_theme);
        let top = titlebar::canvas_offset(ctx.screen_rect().size()).y;
        let mut blur = self.settings.wall_blur;
        let mut clear = self.settings.card_clear;
        self.wall.window(ctx, t, top, &mut wall, &mut blur, &mut clear, &mut light);
        if clear != self.settings.card_clear {
            self.settings.card_clear = clear;
            self.settings.save();
        }
        if blur != self.settings.wall_blur {
            self.settings.wall_blur = blur;
            self.settings.save();
        }
        if light != self.settings.light_theme {
            self.set_theme(light);
        }
        if wall != self.settings.wallpaper {
            self.settings.wallpaper = wall;
            self.settings.save();
        }
        self.update_modal(ctx, t);
    }
}

const IPC_ADDR: &str = "127.0.0.1:47932";

/// Tusun (layout::KEYS sirasi) LED zincirindeki sirasi
fn led_index(key: usize) -> usize {
    if layout::model() == layout::M36 {
        // encoder altinda LED yok (17 = bos yuva)
        // zincir yilan gibi: 1. sira sagdan sola
        return match key {
            layout::ENCODER => 17,
            6..=11 => 16 - key,
            _ => key - 1,
        };
    }
    [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 13, 12, 11, 16, 14, 15][key]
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

fn backup_path() -> std::path::PathBuf {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).unwrap_or_default();
    std::path::PathBuf::from(home).join("nexapad-rmk-yedek.json")
}

fn logo_icon(kind: u8) -> egui::IconData {
    let size = tray::LOGO_BIG;
    egui::IconData { rgba: tray::logo_rgba(kind as usize, true).to_vec(), width: size, height: size }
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
    let listener = std::sync::Arc::new(std::sync::Mutex::new(listener));
    let run = |samples: u16| {
        let opts = eframe::NativeOptions {
            // kenar yumusatma: 3D pad'in egik kenarlari tirtikli gorunmesin
            multisampling: samples,
            viewport: egui::ViewportBuilder::default()
                .with_icon(logo_icon(settings::Settings::load().app_icon))
                .with_inner_size([1440.0, 810.0])
                .with_min_inner_size([960.0, 560.0])
                .with_decorations(false)
                .with_title("NexaStudio"),
            ..Default::default()
        };
        let listener = listener.clone();
        eframe::run_native("NexaStudio", opts, Box::new(move |cc| {
            let listener = listener.lock().unwrap().take();
            Ok(Box::new(App::new(cc, start_hidden, listener)))
        }))
    };
    // ekran karti 4x desteklemiyorsa yumusatmasiz ac
    run(4).or_else(|_| run(0))
}
