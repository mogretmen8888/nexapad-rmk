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
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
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
    #[link(name = "user32")]
    extern "system" {
        pub fn CreateIcon(inst: *mut c_void, w: i32, h: i32, planes: u8, bpp: u8, and: *const u8, xor: *const u8) -> isize;
    }
    pub const WM_SETICON: u32 = 0x0080;
    pub const SW_HIDE: i32 = 0;
    pub const SW_SHOW: i32 = 5;
    pub const SW_SHOWMINNOACTIVE: i32 = 7;
    pub const SW_RESTORE: i32 = 9;
    pub const WM_CLOSE: u32 = 0x0010;
}

/// Ayarlar'da secilebilen logolar (settings.app_icon bu dizinin sirasi)
pub const LOGOS: usize = 3;
pub const LOGO_BIG: u32 = 128;

/// Secili logonun pikselleri (RGBA): big=true 128x128, degilse 32x32
pub fn logo_rgba(kind: usize, big: bool) -> &'static [u8] {
    macro_rules! logo {
        ($name:literal) => {
            (include_bytes!(concat!("../assets/logo/", $name, "-32.rgba")), include_bytes!(concat!("../assets/logo/", $name, "-128.rgba")))
        };
    }
    let all: [(&[u8], &[u8]); LOGOS] = [logo!("cd1"), logo!("d1"), logo!("d2")];
    let (small, large) = all[kind.min(LOGOS - 1)];
    if big { large } else { small }
}

/// Sabitlenmis / masaustu / Baslat kisayollari ikonu kisayoldan alir: onlari da secili logoya cevirir.
#[cfg(windows)]
pub fn update_shortcuts(kind: usize) {
    use std::os::windows::process::CommandExt;
    let (Some(dir), Ok(exe)) = (dirs::data_dir(), std::env::current_exe()) else { return };
    let dir = dir.join("NexapadRMK");
    let ico = dir.join(format!("logo{kind}.ico"));
    let _ = std::fs::create_dir_all(&dir);
    if std::fs::write(&ico, ico_bytes(kind)).is_err() {
        return;
    }
    const SCRIPT: &str = r#"$w = New-Object -ComObject WScript.Shell; 
$d = @("$env:APPDATA\Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar", [Environment]::GetFolderPath('Desktop'), [Environment]::GetFolderPath('Programs')); 
Get-ChildItem -Path $d -Filter *.lnk -Recurse -ErrorAction SilentlyContinue | ForEach-Object { $l = $w.CreateShortcut($_.FullName); 
if ($l.TargetPath -eq $env:NX_EXE -or $l.TargetPath -like '*\nexapad-rmk.exe') { $l.IconLocation = "$env:NX_ICO,0"; $l.Save() } }; 
ie4uinit.exe -show"#;
    let _ = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .env("NX_EXE", exe)
        .env("NX_ICO", ico)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .spawn();
}

#[cfg(not(windows))]
pub fn update_shortcuts(_: usize) {}

/// 128x128 RGBA logodan .ico dosyasi
#[cfg(windows)]
fn ico_bytes(kind: usize) -> Vec<u8> {
    let n = LOGO_BIG;
    let pixels = n * n * 4;
    let mask = n / 8 * n;
    // ICONDIR + tek giris (genislik, yukseklik, renk, 0, duzlem, bit, boyut, konum)
    let mut out = vec![0, 0, 1, 0, 1, 0, n as u8, n as u8, 0, 0, 1, 0, 32, 0];
    out.extend((40 + pixels + mask).to_le_bytes());
    out.extend(22u32.to_le_bytes());
    // BITMAPINFOHEADER (yukseklik iki kat: renk + maske)
    for v in [40, n, n * 2, 1 | 32 << 16, 0, pixels + mask, 0, 0, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    for row in logo_rgba(kind, true).chunks_exact(n as usize * 4).rev() {
        for p in row.chunks_exact(4) {
            out.extend([p[2], p[1], p[0], p[3]]);
        }
    }
    out.resize(out.len() + mask as usize, 0);
    out
}

pub fn make_icon(kind: usize) -> Icon {
    Icon::from_rgba(logo_rgba(kind, false).to_vec(), 32, 32).expect("ikon")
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

    /// gorev cubugu buyuk ikonu kullanir; egui yalnizca kucuk ikonu degistiriyor
    pub fn set_taskbar_icon(&self, kind: usize) {
        #[cfg(windows)]
        if let Some(h) = self.native() {
            let mut bgra = logo_rgba(kind, true).to_vec();
            for p in bgra.chunks_exact_mut(4) {
                p.swap(0, 2);
            }
            let n = LOGO_BIG as i32;
            let mask = vec![0u8; (n / 8 * n) as usize];
            unsafe {
                let icon = win::CreateIcon(std::ptr::null_mut(), n, n, 1, 32, mask.as_ptr(), bgra.as_ptr());
                if icon != 0 {
                    // 1 = ICON_BIG
                    win::PostMessageW(h, win::WM_SETICON, 1, icon);
                }
            }
        }
        #[cfg(not(windows))]
        let _ = kind;
    }

    /// pencereyi ekranda gostermeden "gorunur" tutar (gizli acilista ilk kare icin)
    pub fn cloak(&self, on: bool) {
        #[cfg(windows)]
        if let Some(h) = self.native() {
            #[link(name = "dwmapi")]
            extern "system" {
                fn DwmSetWindowAttribute(h: *mut std::ffi::c_void, attr: u32, value: *const i32, size: u32) -> i32;
            }
            let v = on as i32;
            // 13 = DWMWA_CLOAK
            unsafe { DwmSetWindowAttribute(h, 13, &v, 4) };
        }
        #[cfg(not(windows))]
        let _ = on;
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
/// Sol tik: pencereyi acar / one getirir.
/// Sag tik: tek maddelik menu ("Cikis") -> uygulamayi tamamen kapatir.
pub fn start(win: WinCtl, quitting: Arc<AtomicBool>) -> Option<TrayIcon> {
    let menu = Menu::new();
    let quit = MenuItem::new("Çıkış", true, None);
    menu.append(&quit).ok()?;
    let quit_id = quit.id().clone();
    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("NexaStudio (tık: aç · sağ tık: çıkış)")
        .with_icon(make_icon(0))
        .build()
        .ok()?;
    std::thread::spawn(move || loop {
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == quit_id {
                win.quit(&quitting);
            }
        }
        while let Ok(ev) = TrayIconEvent::receiver().try_recv() {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                win.show();
            }
        }
        std::thread::sleep(Duration::from_millis(60));
    });
    Some(icon)
}
