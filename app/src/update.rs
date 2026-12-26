//! GitHub Releases uzerinden kendi kendini guncelleme.
use sha2::{Digest, Sha256};
use std::io::Read;
use std::sync::{Arc, Mutex};

/// Depo adi ("kullanici/depo") derleme sirasinda gomulur; GitHub Actions bunu otomatik verir.
const REPO: Option<&str> = option_env!("GITHUB_REPOSITORY");
const ASSET: &str = "nexapad-rmk.exe";

#[derive(Clone, PartialEq)]
pub enum State {
    Idle,
    Checking,
    UpToDate,
    Available { version: String, url: String, sha256: String },
    Downloading,
    Installed,
    Error(String),
}

#[derive(Clone)]
pub struct Updater(Arc<Mutex<State>>);

fn newer(remote: &str, local: &str) -> bool {
    let p = |s: &str| -> Option<Vec<u32>> { s.split('.').map(|x| x.parse().ok()).collect() };
    matches!((p(remote), p(local)), (Some(r), Some(l)) if r > l)
}

fn latest() -> anyhow::Result<State> {
    let repo = REPO.ok_or_else(|| anyhow::anyhow!("Bu kopya GitHub dışında derlendi; güncellemeyi Releases sayfasından kur"))?;
    let text = ureq::get(&format!("https://api.github.com/repos/{repo}/releases/latest"))
        .set("User-Agent", "nexapad-rmk")
        .timeout(std::time::Duration::from_secs(20))
        .call()?
        .into_string()?;
    let v: serde_json::Value = serde_json::from_str(&text)?;
    let version = v["tag_name"].as_str().unwrap_or("").trim_start_matches('v').to_string();
    if !newer(&version, env!("CARGO_PKG_VERSION")) {
        return Ok(State::UpToDate);
    }
    let asset = v["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|a| a["name"] == ASSET))
        .ok_or_else(|| anyhow::anyhow!("{version} sürümünde {ASSET} yok"))?;
    let url = asset["browser_download_url"].as_str().unwrap_or("").to_string();
    let sha256 = asset["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).unwrap_or("").to_string();
    anyhow::ensure!(url.starts_with("https://") && !sha256.is_empty(), "Sürüm bilgisi eksik");
    Ok(State::Available { version, url, sha256 })
}

/// Indirir, dogrular, calisan exe'yi .old yapip yenisini yerine koyar.
fn install(url: &str, sha256: &str) -> anyhow::Result<State> {
    let mut data = Vec::new();
    ureq::get(url)
        .set("User-Agent", "nexapad-rmk")
        .timeout(std::time::Duration::from_secs(300))
        .call()?
        .into_reader()
        .take(100 * 1024 * 1024)
        .read_to_end(&mut data)?;
    let got: String = Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
    anyhow::ensure!(got.eq_ignore_ascii_case(sha256), "İndirilen dosya bozuk (SHA-256 uymuyor)");
    let exe = std::env::current_exe()?;
    let (new, old) = (exe.with_extension("new"), exe.with_extension("old"));
    std::fs::write(&new, &data)?;
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&exe, &old)?;
    if let Err(e) = std::fs::rename(&new, &exe) {
        let _ = std::fs::rename(&old, &exe);
        return Err(e.into());
    }
    Ok(State::Installed)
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
        u
    }

    pub fn state(&self) -> State {
        self.0.lock().unwrap().clone()
    }

    fn run(&self, ctx: &eframe::egui::Context, busy: State, job: impl FnOnce() -> anyhow::Result<State> + Send + 'static) {
        {
            let mut s = self.0.lock().unwrap();
            if matches!(*s, State::Checking | State::Downloading) {
                return;
            }
            *s = busy;
        }
        let (state, ctx) = (self.0.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = job().unwrap_or_else(|e| State::Error(format!("{e:#}")));
            *state.lock().unwrap() = r;
            ctx.request_repaint();
        });
    }

    pub fn check(&self, ctx: &eframe::egui::Context) {
        self.run(ctx, State::Checking, latest);
    }

    pub fn install(&self, ctx: &eframe::egui::Context) {
        if let State::Available { url, sha256, .. } = self.state() {
            self.run(ctx, State::Downloading, move || install(&url, &sha256));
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
    }
}
