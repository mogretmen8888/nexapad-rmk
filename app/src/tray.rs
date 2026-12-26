//! Pencere kontrolu + sistem tepsisi.
//! Gizli pencerede egui kare uretmedigi icin gorunurluk komutlari (egui) islenmez; bu yuzden pencereyi
//! dogrudan Windows API'siyle (ShowWindow) gosteriyor/gizliyoruz. Tepsi olaylari kendi is parcaciginda islenir.
use eframe::egui;
use std::sync::{
    atomic::{AtomicBool, AtomicIsize, Ordering},
    Arc,
};
use std::time::Duration;
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent,
};

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    #[link(name = "user32")]
    extern "system" {
        pub fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        pub fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
        pub fn IsIconic(hwnd: *mut c_void) -> i32;
        pub fn PostMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> i32;
    }
    pub const SW_HIDE: i32 = 0;
    pub const SW_SHOW: i32 = 5;
    pub const SW_SHOWMINNOACTIVE: i32 = 7;
    pub const SW_RESTORE: i32 = 9;
    pub const WM_CLOSE: u32 = 0x0010;
}

/// Ikon pikselleri (size x size, RGBA): Nexapad RMK logosu (OLED ekranli pad), 4x4 ornekleme ile yumusatilir.
pub fn icon_rgba(size: u32) -> Vec<u8> {
    // yuvarlak koseli dikdortgen icinde mi (256'lik tasarim uzayi)
    fn rr(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> bool {
        if px < x || py < y || px >= x + w || py >= y + h {
            return false;
        }
        let cx = px.clamp(x + r, x + w - r);
        let cy = py.clamp(y + r, y + h - r);
        let (dx, dy) = (px - cx, py - cy);
        dx * dx + dy * dy <= r * r
    }
    // bir noktanin rengi; None = seffaf
    fn shade(x: f32, y: f32) -> Option<[f32; 3]> {
        const AMBER: [f32; 3] = [242.0, 169.0, 59.0];
        const BARS: [f32; 7] = [20.0, 34.0, 26.0, 40.0, 18.0, 30.0, 24.0];
        if !rr(x, y, 8.0, 8.0, 240.0, 240.0, 58.0) {
            return None;
        }
        let mut c = [20.0, 20.0, 21.0];
        if rr(x, y, 40.0, 30.0, 176.0, 196.0, 28.0) {
            c = if rr(x, y, 43.0, 33.0, 170.0, 190.0, 25.0) { [31.0, 31.0, 34.0] } else { [58.0, 58.0, 62.0] };
        }
        if rr(x, y, 58.0, 48.0, 140.0, 60.0, 10.0) {
            c = [8.0, 8.0, 10.0];
        }
        for (i, h) in BARS.iter().enumerate() {
            if rr(x, y, 72.0 + i as f32 * 17.0, 96.0 - h, 10.0, *h, 3.0) {
                c = AMBER;
            }
        }
        for r in 0..2 {
            for col in 0..3 {
                if rr(x, y, 64.0 + col as f32 * 46.0, 128.0 + r as f32 * 46.0, 36.0, 36.0, 10.0) {
                    c = if r == 1 && col == 2 { AMBER } else { [237.0, 237.0, 237.0] };
                }
            }
        }
        Some(c)
    }
    let mut px = vec![0u8; (size * size * 4) as usize];
    let ss = 4u32;
    for y in 0..size {
        for x in 0..size {
            let (mut acc, mut cov) = ([0.0f32; 3], 0.0f32);
            for sy in 0..ss {
                for sx in 0..ss {
                    let fx = (x as f32 + (sx as f32 + 0.5) / ss as f32) * 256.0 / size as f32;
                    let fy = (y as f32 + (sy as f32 + 0.5) / ss as f32) * 256.0 / size as f32;
                    if let Some(c) = shade(fx, fy) {
                        acc[0] += c[0];
                        acc[1] += c[1];
                        acc[2] += c[2];
                        cov += 1.0;
                    }
                }
            }
            if cov > 0.0 {
                let i = ((y * size + x) * 4) as usize;
                px[i] = (acc[0] / cov) as u8;
                px[i + 1] = (acc[1] / cov) as u8;
                px[i + 2] = (acc[2] / cov) as u8;
                px[i + 3] = (cov * 255.0 / (ss * ss) as f32) as u8;
            }
        }
    }
    px
}

fn make_icon() -> Icon {
    Icon::from_rgba(icon_rgba(32), 32, 32).expect("ikon")
}

/// Pencereyi gosterme/gizleme/kapatma. Her yerden (tepsi is parcacigi, ikinci kopya dinleyicisi) cagrilabilir.
#[derive(Clone)]
pub struct WinCtl {
    pub ctx: egui::Context,
    visible: Arc<AtomicBool>,
    hwnd: Arc<AtomicIsize>,
}

impl WinCtl {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let hwnd = Arc::new(AtomicIsize::new(0));
        #[cfg(windows)]
        {
            use raw_window_handle::{HasWindowHandle, RawWindowHandle};
            if let Ok(h) = cc.window_handle() {
                if let RawWindowHandle::Win32(w) = h.as_raw() {
                    hwnd.store(w.hwnd.get(), Ordering::SeqCst);
                }
            }
        }
        Self { ctx: cc.egui_ctx.clone(), visible: Arc::new(AtomicBool::new(true)), hwnd }
    }

    #[cfg(windows)]
    fn native(&self) -> Option<*mut std::ffi::c_void> {
        let v = self.hwnd.load(Ordering::SeqCst);
        if v == 0 {
            None
        } else {
            Some(v as *mut std::ffi::c_void)
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible.load(Ordering::SeqCst)
    }

    pub fn show(&self) {
        self.visible.store(true, Ordering::SeqCst);
        #[cfg(windows)]
        {
            if let Some(h) = self.native() {
                unsafe {
                    win::ShowWindow(h, win::SW_SHOW);
                    if win::IsIconic(h) != 0 {
                        win::ShowWindow(h, win::SW_RESTORE);
                    }
                    win::SetForegroundWindow(h);
                }
                self.ctx.request_repaint();
                return;
            }
        }
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.ctx.request_repaint();
    }

    pub fn hide(&self) {
        self.visible.store(false, Ordering::SeqCst);
        #[cfg(windows)]
        {
            if let Some(h) = self.native() {
                unsafe {
                    win::ShowWindow(h, win::SW_HIDE);
                }
                return;
            }
        }
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        self.ctx.request_repaint();
    }

    pub fn toggle(&self) {
        if self.is_visible() {
            self.hide();
        } else {
            self.show();
        }
    }

    /// Uygulamayi tamamen kapatir.
    pub fn quit(&self, quitting: &Arc<AtomicBool>) {
        quitting.store(true, Ordering::SeqCst);
        #[cfg(windows)]
        {
            if let Some(h) = self.native() {
                unsafe {
                    // gizli pencere kapanma isteini isleyemez: once simge durumunda goster, sonra WM_CLOSE yolla
                    if !self.is_visible() {
                        win::ShowWindow(h, win::SW_SHOWMINNOACTIVE);
                    }
                    win::PostMessageW(h, win::WM_CLOSE, 0, 0);
                }
            } else {
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        #[cfg(not(windows))]
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        self.ctx.request_repaint();
        // yedek: duzgun kapanmazsa 3 sn sonra zorla cik
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(3));
            std::process::exit(0);
        });
    }
}

/// Tepsi ikonunu olusturur (ana is parcacigindan cagir).
/// Sol tik: hicbir sey. Cift tik: pencere aciksa tepsiye gonderir, gizliyse acar.
/// Sag tik: tek maddelik menu ("Cikis") -> uygulamayi tamamen kapatir.
pub fn start(win: WinCtl, quitting: Arc<AtomicBool>) -> Option<TrayIcon> {
    let menu = Menu::new();
    let quit = MenuItem::new("Çıkış", true, None);
    menu.append(&quit).ok()?;
    let quit_id = quit.id().clone();
    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("Nexapad RMK (çift tık: aç / gizle · sağ tık: çıkış)")
        .with_icon(make_icon())
        .build()
        .ok()?;
    std::thread::spawn(move || loop {
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == quit_id {
                win.quit(&quitting);
            }
        }
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::DoubleClick { button: MouseButton::Left, .. } = ev {
                win.toggle();
            }
        }
        std::thread::sleep(Duration::from_millis(60));
    });
    Some(icon)
}
