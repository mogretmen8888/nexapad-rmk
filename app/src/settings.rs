//! Kalici ayarlar (%APPDATA%\\NexapadRMK\\settings.toml) + Windows ile baslatma.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

fn yes() -> bool {
    true
}
fn clear() -> u8 {
    20
}
fn one() -> f32 {
    1.0
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Settings {
    /// false: Buzlu Cam (koyu), true: Atolye (acik)
    #[serde(default)]
    pub light_theme: bool,
    /// Pencere kapatilinca sistem tepsisine kucul
    #[serde(default = "yes")]
    pub close_to_tray: bool,
    /// OLED sayfa 1'de RAM'i gosterilecek uygulamanin islem adi (ornek: "chrome.exe")
    #[serde(default)]
    pub monitor_app: String,
    /// Ekran sekmesindeki "logo dondurme tusu" secenegi (Tuslar > User'a bir tus ekler)
    #[serde(default)]
    pub logo_key: bool,
    /// secili OLED animasyonu: 0 logo (metin), 1 siyah kedi, 2 ziplayan kedi
    #[serde(default)]
    pub anim: u8,
    /// firmware bitmap komutunu (0x42 0xF2/0xF3) destekliyor mu; kapaliyken sadece metin logo calisir
    #[serde(default)]
    pub bmp_fw: bool,
    /// Macropad (ust klavye) gorunumunun boyutu, 0.4 - 1.0
    #[serde(default = "one")]
    pub pad_scale: f32,
    /// Alt tus listesi / klavye yerlesiminin boyutu, 0.7 - 1.6
    #[serde(default = "one")]
    pub kb_scale: f32,
    /// Pluginler sekmesinde kapatilan pluginler
    #[serde(default)]
    pub disabled_plugins: Vec<String>,
    /// secili logo: 0 CD1, 1 D1, 2 D2
    #[serde(default)]
    pub app_icon: u8,
    /// Isik sayfasindaki favori renkler (kullanici ekler)
    #[serde(default)]
    /// [r, g, b, parlaklik, hiz]; eski kayitlarda son degerler olmayabilir
    pub color_presets: Vec<Vec<u8>>,
    /// Renk carkinin altindaki favoriler: [r, g, b, parlaklik]
    #[serde(default)]
    pub swatches: Vec<Vec<u8>>,
    /// Ayrintili sure loglari
    #[serde(default)]
    pub debug_log: bool,
    /// arka plan: "" yok, "hazir:<ad>" veya "kendi:<dosya>"
    #[serde(default)]
    pub wallpaper: String,
    /// arka plan bulanikligi 0-100
    #[serde(default)]
    pub wall_blur: u8,
    /// kart saydamligi 0-80 (yalnizca arka plan resmi varken)
    #[serde(default = "clear")]
    pub card_clear: u8,
    /// kullanicinin efekt basina ayarladigi hiz (0-255); anahtar: efekt no
    #[serde(default)]
    pub effect_speed: std::collections::BTreeMap<String, u8>,
}

impl Default for Settings {
    fn default() -> Self {
        Self { light_theme: false, close_to_tray: true, monitor_app: String::new(), logo_key: false, anim: 0, bmp_fw: false, pad_scale: 1.0, kb_scale: 1.0, disabled_plugins: Vec::new(), debug_log: false, wallpaper: String::new(), wall_blur: 0, card_clear: 20, app_icon: 0, color_presets: Vec::new(), swatches: Vec::new(), effect_speed: Default::default() }
    }
}

fn path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_path_buf())))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("NexapadRMK").join("settings.toml")
}

impl Settings {
    pub fn load() -> Self {
        std::fs::read_to_string(path()).ok().and_then(|s| toml::from_str(&s).ok()).unwrap_or_default()
    }
    pub fn save(&self) {
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Ok(s) = toml::to_string(self) {
            let _ = std::fs::write(p, s);
        }
    }
}

// ---------- Windows ile baslat ----------
#[cfg(windows)]
mod autostart_impl {
    use winreg::{enums::*, RegKey};
    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const NAME: &str = "NexapadRMK";

    pub fn is_on() -> bool {
        RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(RUN)
            .and_then(|k| k.get_value::<String, _>(NAME))
            .is_ok()
    }
    pub fn set(on: bool) -> std::io::Result<()> {
        let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(RUN)?;
        if on {
            let exe = std::env::current_exe()?;
            key.set_value(NAME, &format!("\"{}\" --tray", exe.display()))
        } else {
            match key.delete_value(NAME) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                r => r,
            }
        }
    }
}

#[cfg(not(windows))]
mod autostart_impl {
    pub fn is_on() -> bool {
        false
    }
    pub fn set(_on: bool) -> std::io::Result<()> {
        Ok(())
    }
}

pub fn autostart_is_on() -> bool {
    autostart_impl::is_on()
}
pub fn set_autostart(on: bool) -> std::io::Result<()> {
    autostart_impl::set(on)
}
