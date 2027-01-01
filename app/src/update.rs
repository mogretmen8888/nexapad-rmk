//! GitHub Releases uzerinden uygulama ve pad firmware'i guncelleme.
use crate::device::{Cmd, FIRMWARE};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::UnboundedSender;

/// Depo adi ("kullanici/depo") derleme sirasinda gomulur; GitHub Actions bunu otomatik verir.
const REPO: Option<&str> = option_env!("GITHUB_REPOSITORY");
const ASSET: &str = "nexapad-rmk.exe";
/// Uygulamadan bootloader'a gecebilen ilk firmware (1.3.0)
pub const MIN_AUTO: u16 = 130;

#[derive(Clone, PartialEq)]
pub struct File {
    pub version: String,
    url: String,
    sha256: String,
}

/// Son surumde olanlar
#[derive(Clone, PartialEq, Default)]
pub struct Latest {
    /// yalnizca uygulama eskiyse dolu
    pub app: Option<File>,
    pub firmware: Option<File>,
    /// surum notlari (GitHub release metni)
    pub notes: String,
}

#[derive(Clone, PartialEq)]
pub enum State {
    Idle,
    Checking,
    Checked(Latest),
    Working(String),
    Done { message: String, restart: bool },
    Error(String),
}

#[derive(Clone)]
pub struct Updater(Arc<Mutex<State>>);

fn numbers(s: &str) -> Option<Vec<u32>> {
    s.split('.').map(|x| x.parse().ok()).collect()
}

fn newer(remote: &str, local: &str) -> bool {
    matches!((numbers(remote), numbers(local)), (Some(r), Some(l)) if r > l)
}

/// "1.3.0" -> 130 (pad'in bildirdigi bicim)
pub fn code(version: &str) -> Option<u16> {
    match numbers(version)?[..] {
        [a, b, c] if b < 10 && c < 10 => u16::try_from(a * 100 + b * 10 + c).ok(),
        _ => None,
    }
}

pub fn text(code: u16) -> String {
    format!("{}.{}.{}", code / 100, code / 10 % 10, code % 10)
}

fn download(url: &str) -> anyhow::Result<Vec<u8>> {
    let mut data = Vec::new();
    ureq::get(url)
        .set("User-Agent", "nexapad-rmk")
        .timeout(Duration::from_secs(300))
        .call()?
        .into_reader()
        .take(100 * 1024 * 1024)
        .read_to_end(&mut data)?;
    Ok(data)
}

fn verified(f: &File) -> anyhow::Result<Vec<u8>> {
    let data = download(&f.url)?;
    let got: String = Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
    anyhow::ensure!(got.eq_ignore_ascii_case(&f.sha256), "İndirilen dosya bozuk (SHA-256 uymuyor)");
    Ok(data)
}

fn latest() -> anyhow::Result<State> {
    let repo = REPO.ok_or_else(|| anyhow::anyhow!("Bu kopya GitHub dışında derlendi; güncellemeyi Releases sayfasından kur"))?;
    let text = ureq::get(&format!("https://api.github.com/repos/{repo}/releases/latest"))
        .set("User-Agent", "nexapad-rmk")
        .timeout(Duration::from_secs(20))
        .call()?
        .into_string()?;
    let v: serde_json::Value = serde_json::from_str(&text)?;
    let version = v["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
    let asset = |name: &str, version: &str| -> Option<File> {
        let a = v["assets"].as_array()?.iter().find(|a| a["name"] == name)?;
        let url = a["browser_download_url"].as_str()?.to_string();
        let sha256 = a["digest"].as_str()?.strip_prefix("sha256:")?.to_string();
        url.starts_with("https://").then(|| File { version: version.to_string(), url, sha256 })
    };
    let app = if newer(&version, env!("CARGO_PKG_VERSION")) {
        Some(asset(ASSET, &version).ok_or_else(|| anyhow::anyhow!("{version} sürümünde {ASSET} yok"))?)
    } else {
        None
    };
    // firmware surumu ve dosya adi firmware.json'dan okunur
    let firmware = match asset("firmware.json", "") {
        Some(m) => {
            let j: serde_json::Value = serde_json::from_slice(&verified(&m)?)?;
            let (ver, name) = (j["version"].as_str().unwrap_or(""), j["file"].as_str().unwrap_or(""));
            anyhow::ensure!(code(ver).is_some() && name.ends_with(".uf2"), "firmware.json okunamadı");
            Some(asset(name, ver).ok_or_else(|| anyhow::anyhow!("Sürümde {name} yok"))?)
        }
        None => None,
    };
    let notes = v["body"].as_str().unwrap_or("").to_string();
    Ok(State::Checked(Latest { app, firmware, notes }))
}

/// RP2040 icin UF2 mi? (her blok: sihirli sayilar ve aile kimligi)
fn is_rp2040_uf2(d: &[u8]) -> bool {
    let word = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    !d.is_empty()
        && d.len() % 512 == 0
        && d.chunks(512).all(|b| word(b, 0) == 0x0A324655 && word(b, 4) == 0x9E5D5157 && word(b, 28) == 0xE48BFF56)
}

/// BOOTSEL'deki RP2040 suruculeri (INFO_UF2.TXT ile taninir)
fn boot_drives() -> Vec<PathBuf> {
    (b'D'..=b'Z')
        .map(|l| PathBuf::from(format!("{}:\\", l as char)))
        .filter(|d| std::fs::read_to_string(d.join("INFO_UF2.TXT")).is_ok_and(|t| t.contains("Board-ID: RPI-RP2")))
        .collect()
}

fn wait(secs: u64, mut done: impl FnMut() -> bool) -> bool {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(secs) {
        if done() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
    false
}

const RECOVER: &str = "Pad açılmazsa: BOOTSEL basılıyken USB'ye tak ve UF2 dosyasını RPI-RP2 sürücüsüne elle kopyala.";

fn flash(data: &[u8], target: u16, cmd: &UnboundedSender<Cmd>, stage: &dyn Fn(&str)) -> anyhow::Result<()> {
    anyhow::ensure!(boot_drives().is_empty(), "Zaten bir RPI-RP2 sürücüsü takılı. Çıkarıp tekrar dene.");
    stage("Pad bootloader'a alınıyor…");
    cmd.send(Cmd::Bootloader).map_err(|_| anyhow::anyhow!("Cihaz bağlantısı kapalı"))?;
    let mut drives = vec![];
    anyhow::ensure!(
        wait(30, || {
            drives = boot_drives();
            !drives.is_empty()
        }),
        "RPI-RP2 sürücüsü görünmedi. {RECOVER}"
    );
    std::thread::sleep(Duration::from_millis(800));
    drives = boot_drives();
    anyhow::ensure!(drives.len() == 1, "Tek bir RPI-RP2 sürücüsü olmalı ({} bulundu); hiçbirine yazılmadı. {RECOVER}", drives.len());
    stage("UF2 yazılıyor… USB kablosunu çıkarma");
    // pad yazma biter bitmez yeniden baslar; kapanista gelen hata surum denetimiyle anlasilir
    let written = std::fs::write(drives[0].join("nexapad.uf2"), data);
    stage("Pad'in yeniden bağlanması bekleniyor…");
    if !wait(40, || FIRMWARE.load(Ordering::SeqCst) == target && boot_drives().is_empty()) {
        let why = written.err().map(|e| format!(" (yazma: {e})")).unwrap_or_default();
        anyhow::bail!("Firmware doğrulanamadı{why}. {RECOVER}");
    }
    Ok(())
}

/// Calisan exe'yi .old yapip yenisini yerine koyar.
fn replace_exe(data: &[u8]) -> anyhow::Result<()> {
    let exe = std::env::current_exe()?;
    let (new, old) = (exe.with_extension("new"), exe.with_extension("old"));
    std::fs::write(&new, data)?;
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old)?;
    if let Err(e) = std::fs::rename(&new, &exe) {
        let _ = std::fs::rename(&old, &exe);
        return Err(e.into());
    }
    Ok(())
}

/// Pad'in firmware'i eski ve uygulamadan guncellenebilir mi?
pub fn firmware_due(l: &Latest) -> Option<&File> {
    let now = FIRMWARE.load(Ordering::SeqCst);
    // yayindaki UF2 4x5 icin: 3x6'ya asla yazma
    if crate::layout::model() == crate::layout::M36 {
        return None;
    }
    l.firmware.as_ref().filter(|f| now >= MIN_AUTO && code(&f.version).is_some_and(|t| t > now))
}

/// Once iki dosya da indirilip dogrulanir, sonra firmware, en son uygulama.
fn update_all(l: Latest, cmd: UnboundedSender<Cmd>, stage: &dyn Fn(&str)) -> anyhow::Result<State> {
    let fw = firmware_due(&l).cloned();
    stage("İndiriliyor ve doğrulanıyor…");
    let fw_data = fw.as_ref().map(verified).transpose()?;
    let app_data = l.app.as_ref().map(verified).transpose()?;
    let mut done = vec![];
    if let (Some(f), Some(data)) = (&fw, &fw_data) {
        anyhow::ensure!(is_rp2040_uf2(data), "Dosya RP2040 UF2'si değil; pad'e yazılmadı");
        let target = code(&f.version).ok_or_else(|| anyhow::anyhow!("Firmware sürümü okunamadı"))?;
        flash(data, target, &cmd, stage)?;
        done.push(format!("Pad firmware'i {} oldu", f.version));
    }
    let mut restart = false;
    if let (Some(a), Some(data)) = (&l.app, &app_data) {
        stage("Uygulama güncelleniyor…");
        if let Err(e) = replace_exe(data) {
            anyhow::bail!("{}{}Uygulama güncellenemedi: {e}", done.join(". "), if done.is_empty() { "" } else { ". Ama " });
        }
        done.push(format!("Uygulama {} yüklendi", a.version));
        restart = true;
    }
    Ok(State::Done { message: done.join(". "), restart })
}

impl Updater {
    pub fn new(ctx: &eframe::egui::Context) -> Self {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::fs::remove_file(exe.with_extension("old"));
        }
        let u = Self(Arc::new(Mutex::new(State::Idle)));
        if REPO.is_some() {
            u.check(ctx);
        }
        if std::env::args().any(|a| a == "--guncelleme-test") {
            *u.0.lock().unwrap() = State::Done { message: "Deneme: güncelleme yüklendi".into(), restart: true };
        }
        u
    }

    pub fn state(&self) -> State {
        self.0.lock().unwrap().clone()
    }

    fn run(&self, ctx: &eframe::egui::Context, busy: State, job: impl FnOnce(&dyn Fn(&str)) -> anyhow::Result<State> + Send + 'static) {
        {
            let mut s = self.0.lock().unwrap();
            if matches!(*s, State::Checking | State::Working(_)) {
                return;
            }
            *s = busy;
        }
        let (state, ctx) = (self.0.clone(), ctx.clone());
        std::thread::spawn(move || {
            let stage = |t: &str| {
                *state.lock().unwrap() = State::Working(t.to_string());
                ctx.request_repaint();
            };
            let r = job(&stage).unwrap_or_else(|e| State::Error(format!("{e:#}")));
            *state.lock().unwrap() = r;
            ctx.request_repaint();
        });
    }

    pub fn check(&self, ctx: &eframe::egui::Context) {
        self.run(ctx, State::Checking, |_| latest());
    }

    pub fn install(&self, ctx: &eframe::egui::Context, cmd: UnboundedSender<Cmd>) {
        if let State::Checked(l) = self.state() {
            self.run(ctx, State::Working("Başlıyor…".into()), move |stage| update_all(l, cmd, stage));
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn surum_karsilastirma() {
        assert!(super::newer("1.10.0", "1.9.0"));
        assert!(!super::newer("1.8.0", "1.8.0"));
        assert!(!super::newer("bozuk", "1.8.0"));
        assert_eq!(super::code("1.3.0"), Some(130));
        assert_eq!(super::text(130), "1.3.0");
    }
}
