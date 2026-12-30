//! Plugin sistemi. Her plugin: klasor (plugin.toml + Lua) ve AYRI is parcacigi.
//! - Hotkey: plugin.toml `hotkeys = ["F13"]` (eski yontem) veya `[[actions]]` (isimli eylemler; uygulama
//!   padin bos User0..User31 kodlarindan birini atar: bilgisayara tus gitmez, pad uygulamaya haber verir).
//! - Ayarlar: `[[settings]]` -> Pluginler sekmesinde form; Lua'da nexapad.setting("anahtar").
//! - Ag: nexapad.http (DNS onbellegi + keep-alive), resolve, udp_send, MQTT.
//! Klasorler: Belgeler\Nexapad RMK\plugins (ana) ve eski uygulamanin klasorleri.
use anyhow::{anyhow, Result};
use global_hotkey::{
    hotkey::HotKey,
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use mlua::{Function, Lua, LuaSerdeExt, RegistryKey, Table};
use rumqttc::{Client, Event, MqttOptions, Packet, QoS};
use serde::Deserialize;
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap, HashSet},
    fs, io,
    net::{IpAddr, SocketAddr, ToSocketAddrs},
    path::{Path, PathBuf},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{channel, Receiver, RecvTimeoutError, Sender},
        Arc, Mutex, OnceLock,
    },
    time::{Duration, Instant},
};

// ======================= Manifest =======================
#[derive(Deserialize)]
struct Manifest {
    name: String,
    description: Option<String>,
    main: Option<String>,
    hotkeys: Option<Vec<String>>,
    #[serde(default)]
    actions: Vec<ActionDef>,
    #[serde(default)]
    settings: Vec<SettingDef>,
}

#[derive(Deserialize, Clone)]
pub struct ActionDef {
    pub id: String,
    pub name: String,
    /// tus kapaginda gorunen kisa yazi (yoksa name)
    #[serde(default)]
    pub short: Option<String>,
}

#[derive(Deserialize, Clone)]
pub struct SettingDef {
    pub key: String,
    pub label: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub default: Option<toml::Value>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum SettingValue {
    Str(String),
    Num(f64),
    Bool(bool),
}

fn from_toml(v: &toml::Value) -> Option<SettingValue> {
    match v {
        toml::Value::String(s) => Some(SettingValue::Str(s.clone())),
        toml::Value::Integer(i) => Some(SettingValue::Num(*i as f64)),
        toml::Value::Float(f) => Some(SettingValue::Num(*f)),
        toml::Value::Boolean(b) => Some(SettingValue::Bool(*b)),
        _ => None,
    }
}

fn default_value(d: &SettingDef) -> SettingValue {
    if let Some(v) = d.default.as_ref().and_then(from_toml) {
        return v;
    }
    match d.kind.as_deref() {
        Some("number") => SettingValue::Num(0.0),
        Some("bool") | Some("boolean") => SettingValue::Bool(false),
        _ => SettingValue::Str(String::new()),
    }
}

fn load_settings(path: &Path, defs: &[SettingDef]) -> HashMap<String, SettingValue> {
    let saved: toml::Table = fs::read_to_string(path).ok().and_then(|s| toml::from_str(&s).ok()).unwrap_or_default();
    let mut out = HashMap::new();
    for d in defs {
        let def = default_value(d);
        let v = match saved.get(&d.key).and_then(from_toml) {
            Some(s) if std::mem::discriminant(&s) == std::mem::discriminant(&def) => s,
            _ => def,
        };
        out.insert(d.key.clone(), v);
    }
    out
}

fn save_settings(path: &Path, values: &HashMap<String, SettingValue>) {
    let mut t = toml::Table::new();
    for (k, v) in values {
        t.insert(
            k.clone(),
            match v {
                SettingValue::Str(s) => toml::Value::String(s.clone()),
                SettingValue::Num(n) => toml::Value::Float(*n),
                SettingValue::Bool(b) => toml::Value::Boolean(*b),
            },
        );
    }
    if let Some(d) = path.parent() {
        let _ = fs::create_dir_all(d);
    }
    if let Ok(s) = toml::to_string(&t) {
        let _ = fs::write(path, s);
    }
}

// ======================= Genel tipler =======================
enum Msg {
    Key(String, Instant),
    Action(String, Instant),
    Mqtt { topic: String, payload: String },
    Quit,
}

#[derive(Clone)]
pub struct ActionInfo {
    pub plugin: String,
    pub id: String,
    pub name: String,
    pub short: String,
    /// Tuslar sekmesinde pad tusuna yazilan kod (User0..User31 = 0x7E00..0x7E1F)
    pub code: u16,
}

pub struct HotkeyStatus {
    pub label: String,
    pub error: Option<String>,
}

pub struct Plugin {
    pub name: String,
    pub description: String,
    pub hotkeys: Vec<HotkeyStatus>,
    pub actions: Vec<ActionInfo>,
    pub settings: Vec<SettingDef>,
    values: Arc<Mutex<HashMap<String, SettingValue>>>,
    settings_path: PathBuf,
    err: Arc<Mutex<Option<String>>>,
    tx: Option<Sender<Msg>>,
}

impl Plugin {
    pub fn error(&self) -> Option<String> {
        self.err.lock().unwrap().clone()
    }
    pub fn get_setting(&self, key: &str) -> Option<SettingValue> {
        self.values.lock().unwrap().get(key).cloned()
    }
    pub fn set_setting(&self, key: &str, v: SettingValue) {
        let mut g = self.values.lock().unwrap();
        g.insert(key.to_string(), v);
        save_settings(&self.settings_path, &g);
    }
}

impl Drop for Plugin {
    fn drop(&mut self) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Msg::Quit);
        }
    }
}

/// Kisayol olayinin gidecegi plugin
struct Route {
    tx: Sender<Msg>,
    /// Some(id) ise on_action(id), None ise on_key(label)
    action: Option<String>,
    label: String,
}

pub struct PluginHost {
    pub plugins: Vec<Plugin>,
    /// ana plugin klasoru (arayuzde gosterilir)
    pub dir: PathBuf,
    dirs: Vec<PathBuf>,
    data_dir: PathBuf,
    manager: Option<GlobalHotKeyManager>,
    registered: Vec<HotKey>,
    /// kisayol id -> (plugin adi, etiket): cakisma mesajlari icin
    owners: HashMap<u32, (String, String)>,
    /// kisayol id -> yonlendirme (kendi is parcacigi okur; pencere gizliyken de calisir)
    router: Arc<Mutex<HashMap<u32, Route>>>,
    slots: BTreeMap<String, u16>,
    logs: Arc<Mutex<Vec<String>>>,
    /// true ise her nexapad.http cagrisinin suresi loglanir
    pub debug: Arc<AtomicBool>,
    pub last_error: Option<String>,
    /// kapatilan pluginler: listelenir ama calistirilmaz, kisayol tutmaz
    pub disabled: std::collections::HashSet<String>,
}

/// ilk User tus kodu; ardindan 31 tane daha
const USER_BASE: u16 = 0x7E00;
const USER_COUNT: u16 = 32;

/// User tus numarasi -> plugin (aygit is parcacigi okur)
fn user_routes() -> &'static Mutex<HashMap<u8, Route>> {
    static R: OnceLock<Mutex<HashMap<u8, Route>>> = OnceLock::new();
    R.get_or_init(Default::default)
}

/// Pad bir User tusuna basildigini bildirdi
pub fn user_key(n: u8) {
    if let Some(r) = user_routes().lock().unwrap().get(&n) {
        let msg = match &r.action {
            Some(id) => Msg::Action(id.clone(), Instant::now()),
            None => Msg::Key(r.label.clone(), Instant::now()),
        };
        let _ = r.tx.send(msg);
    }
}

impl PluginHost {
    pub fn new(disabled: std::collections::HashSet<String>) -> Self {
        let data_dir = std::env::var_os("APPDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(".")).join("NexapadRMK");
        // Pluginler Belgeler'den okunur (OneDrive'a tasinmis Belgeler de bulunur)
        let docs = ::dirs::document_dir().unwrap_or_else(|| data_dir.clone());
        let main_dir = docs.join("Nexapad RMK").join("plugins");
        let _ = fs::create_dir_all(&main_dir);
        let mut dirs = vec![main_dir.clone()];
        // eski uygulamanin klasorleri (varsa)
        let old_data = data_dir.with_file_name("NexapadStudio");
        for d in [
            docs.join("Nexapad Studio").join("plugins"),
            docs.join("NexapadStudio").join("plugins"),
            docs.join("Nexapad").join("plugins"),
            docs.join("plugins"),
            old_data.join("plugins"),
            data_dir.join("plugins"),
        ] {
            if d.exists() {
                dirs.push(d);
            }
        }
        // eski plugin ayarlari ve tus numaralari bir kez kopyalanir
        let _ = fs::create_dir_all(data_dir.join("plugin_settings"));
        let mut old = vec![old_data.join("action_slots.toml")];
        if let Ok(rd) = fs::read_dir(old_data.join("plugin_settings")) {
            old.extend(rd.flatten().map(|e| e.path()));
        }
        for from in old {
            if let Ok(rel) = from.strip_prefix(&old_data) {
                let to = data_dir.join(rel);
                if !to.exists() {
                    let _ = fs::copy(&from, &to);
                }
            }
        }
        let (manager, last_error) = match GlobalHotKeyManager::new() {
            Ok(m) => (Some(m), None),
            Err(e) => (None, Some(format!("Global kisayol baslatilamadi: {e}"))),
        };
        let slots: BTreeMap<String, u16> = fs::read_to_string(data_dir.join("action_slots.toml"))
            .ok()
            .and_then(|s| toml::from_str(&s).ok())
            .unwrap_or_default();
        let mut h = Self {
            plugins: vec![],
            dir: main_dir,
            dirs,
            data_dir,
            manager,
            registered: vec![],
            owners: HashMap::new(),
            router: Arc::new(Mutex::new(HashMap::new())),
            slots,
            logs: Arc::new(Mutex::new(vec![])),
            debug: Arc::new(AtomicBool::new(false)),
            last_error,
            disabled,
        };
        // Kisayol olaylarini arayuzden bagimsiz bir is parcaciginda plugin'lere dagit
        let router = h.router.clone();
        std::thread::spawn(move || loop {
            if let Ok(ev) = GlobalHotKeyEvent::receiver().recv_timeout(Duration::from_millis(200)) {
                if ev.state == HotKeyState::Pressed {
                    if let Some(r) = router.lock().unwrap().get(&ev.id) {
                        let msg = match &r.action {
                            Some(id) => Msg::Action(id.clone(), Instant::now()),
                            None => Msg::Key(r.label.clone(), Instant::now()),
                        };
                        let _ = r.tx.send(msg);
                    }
                }
            }
        });
        h.reload();
        h
    }

    pub fn open_dir(&self) {
        let _ = std::process::Command::new("explorer").arg(&self.dir).spawn();
    }

    /// Tum eylemler (Tuslar sekmesindeki "Eylemler" kategorisi icin)
    pub fn actions(&self) -> Vec<ActionInfo> {
        self.plugins.iter().flat_map(|p| p.actions.iter().cloned()).collect()
    }

    /// Eyleme kalici bir User kodu verir; 32'si de doluysa None
    fn alloc_slot(&mut self, key: &str) -> Option<u16> {
        let range = USER_BASE..USER_BASE + USER_COUNT;
        if let Some(c) = self.slots.get(key).filter(|c| range.contains(c)) {
            return Some(*c);
        }
        let used: Vec<u16> = self.slots.values().copied().collect();
        let chosen = range.clone().find(|c| !used.contains(c))?;
        self.slots.insert(key.to_string(), chosen);
        if let Ok(s) = toml::to_string(&self.slots) {
            let _ = fs::create_dir_all(&self.data_dir);
            let _ = fs::write(self.data_dir.join("action_slots.toml"), s);
        }
        Some(chosen)
    }

    pub fn reload(&mut self) {
        // 1) once TUM eski kayitlari temizle
        if let Some(m) = &self.manager {
            for hk in self.registered.drain(..) {
                let _ = m.unregister(hk);
            }
        }
        self.registered.clear();
        self.owners.clear();
        self.router.lock().unwrap().clear();
        user_routes().lock().unwrap().clear();
        self.plugins.clear(); // Drop: eski plugin is parcaciklarina Quit gider

        // 2) yeniden yukle
        let mut found: Vec<PathBuf> = vec![];
        for d in self.dirs.clone() {
            if let Ok(rd) = fs::read_dir(&d) {
                found.extend(rd.flatten().map(|e| e.path()).filter(|p| p.join("plugin.toml").exists()));
            }
        }
        let mut names = std::collections::HashSet::new();
        found.retain(|p| names.insert(p.file_name().map(|n| n.to_ascii_lowercase())));
        found.sort();
        for d in found {
            let idx = self.plugins.len();
            let p = match self.try_load(&d, idx) {
                Ok(p) => p,
                Err(e) => Plugin {
                    name: d.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                    description: String::new(),
                    hotkeys: vec![],
                    actions: vec![],
                    settings: vec![],
                    values: Arc::new(Mutex::new(HashMap::new())),
                    settings_path: PathBuf::new(),
                    err: Arc::new(Mutex::new(Some(format!("{e:#}")))),
                    tx: None,
                },
            };
            self.plugins.push(p);
        }

    }

    /// Tek bir kisayolu kaydeder; hata olursa metin dondurur (digerlerini etkilemez).
    fn try_register(&mut self, hk: HotKey, owner_name: &str, label: &str, action: Option<String>, tx: &Sender<Msg>) -> Option<String> {
        let id = hk.id();
        if let Some((pn, lb)) = self.owners.get(&id) {
            return Some(format!("{label} zaten \"{pn}\" plugin'i tarafindan kullaniliyor ({lb})"));
        }
        let Some(mgr) = &self.manager else {
            return Some("global kisayol sistemi baslatilamadi".into());
        };
        match mgr.register(hk) {
            Ok(()) => {
                self.registered.push(hk);
                self.owners.insert(id, (owner_name.to_string(), label.to_string()));
                self.router.lock().unwrap().insert(id, Route { tx: tx.clone(), action, label: label.to_string() });
                None
            }
            Err(global_hotkey::Error::AlreadyRegistered(_)) => Some(format!(
                "{label} baska bir uygulama tarafindan tutuluyor (acik kalmis baska bir Nexapad RMK olabilir: tepsi ikonuna bak)"
            )),
            Err(e) => Some(format!("{label}: {e}")),
        }
    }

    fn try_load(&mut self, dir: &Path, _idx: usize) -> Result<Plugin> {
        let m: Manifest = toml::from_str(&fs::read_to_string(dir.join("plugin.toml"))?)?;
        let main = m.main.clone().unwrap_or_else(|| "main.lua".into());
        let src = fs::read_to_string(dir.join(&main))?;

        let settings_path = self.data_dir.join("plugin_settings").join(format!("{}.toml", sanitize(&m.name)));
        let values = Arc::new(Mutex::new(load_settings(&settings_path, &m.settings)));

        let (tx, rx) = channel::<Msg>();
        let (ready_tx, ready_rx) = channel::<std::result::Result<(), String>>();
        let err = Arc::new(Mutex::new(None));
        let off = self.disabled.contains(&m.name);
        if !off {
            let args = ThreadArgs {
                name: m.name.clone(),
                dir: dir.to_path_buf(),
                main,
                src,
                rx,
                self_tx: tx.clone(),
                ready: ready_tx,
                logs: self.logs.clone(),
                err: err.clone(),
                values: values.clone(),
                debug: self.debug.clone(),
            };
            std::thread::spawn(move || run_plugin(args));
        }
        if !off {
            ready_rx
                .recv_timeout(Duration::from_secs(10))
                .map_err(|_| anyhow!("plugin zamaninda yuklenemedi (ana dosyada uzun is var mi?)"))?
                .map_err(|e| anyhow!(e))?;
        }

        let mut statuses = vec![];
        // eski yontem: hotkeys = ["F13"]
        for s in m.hotkeys.clone().unwrap_or_default().into_iter().filter(|_| !off) {
            match s.parse::<HotKey>() {
                Ok(hk) => {
                    let e = self.try_register(hk, &m.name, &s, None, &tx);
                    statuses.push(HotkeyStatus { label: s, error: e });
                }
                Err(e) => statuses.push(HotkeyStatus { label: s.clone(), error: Some(format!("gecersiz kisayol '{s}': {e}")) }),
            }
        }
        // isimli eylemler
        let mut actions = vec![];
        for a in &m.actions {
            let Some(code) = self.alloc_slot(&format!("{}::{}", m.name, a.id)) else {
                statuses.push(HotkeyStatus { label: a.name.clone(), error: Some("32 plugin tuşu sınırı doldu".into()) });
                continue;
            };
            if !off {
                let route = Route { tx: tx.clone(), action: Some(a.id.clone()), label: a.name.clone() };
                user_routes().lock().unwrap().insert((code - USER_BASE) as u8, route);
                statuses.push(HotkeyStatus { label: format!("eylem: {}", a.name), error: None });
            }
            actions.push(ActionInfo {
                plugin: m.name.clone(),
                id: a.id.clone(),
                name: a.name.clone(),
                short: a.short.clone().unwrap_or_else(|| a.name.clone()),
                code,
            });
        }

        Ok(Plugin {
            name: m.name,
            description: m.description.unwrap_or_default(),
            hotkeys: statuses,
            actions,
            settings: m.settings,
            values,
            settings_path,
            err,
            tx: (!off).then_some(tx),
        })
    }

    /// Plugin'lerin nexapad.log ciktilarini alir (arayuzdeki Kayit sekmesine gider).
    pub fn take_logs(&self) -> Vec<String> {
        std::mem::take(&mut *self.logs.lock().unwrap())
    }
}

// ======================= Plugin is parcacigi =======================
struct ThreadArgs {
    name: String,
    dir: PathBuf,
    main: String,
    src: String,
    rx: Receiver<Msg>,
    self_tx: Sender<Msg>,
    ready: Sender<std::result::Result<(), String>>,
    logs: Arc<Mutex<Vec<String>>>,
    err: Arc<Mutex<Option<String>>>,
    values: Arc<Mutex<HashMap<String, SettingValue>>>,
    debug: Arc<AtomicBool>,
}

struct MqttConn {
    client: Client,
    topics: Arc<Mutex<Vec<String>>>,
    stop: Arc<AtomicBool>,
}

struct Env {
    name: String,
    dir: PathBuf,
    logs: Arc<Mutex<Vec<String>>>,
    values: Arc<Mutex<HashMap<String, SettingValue>>>,
    debug: Arc<AtomicBool>,
    self_tx: Sender<Msg>,
    subs: Rc<RefCell<Vec<(String, RegistryKey)>>>,
    mqtt: Rc<RefCell<Option<MqttConn>>>,
}

fn push_log(logs: &Arc<Mutex<Vec<String>>>, name: &str, msg: String) {
    let mut g = logs.lock().unwrap();
    g.push(format!("[{name}] {msg}"));
    if g.len() > 300 {
        g.remove(0);
    }
}

fn run_plugin(a: ThreadArgs) {
    let env = Env {
        name: a.name.clone(),
        dir: a.dir.clone(),
        logs: a.logs.clone(),
        values: a.values.clone(),
        debug: a.debug.clone(),
        self_tx: a.self_tx.clone(),
        subs: Rc::new(RefCell::new(vec![])),
        mqtt: Rc::new(RefCell::new(None)),
    };
    let lua = Lua::new();
    if let Err(e) = install_api(&lua, &env) {
        let _ = a.ready.send(Err(e.to_string()));
        return;
    }
    if let Err(e) = lua.load(&a.src).set_name(a.main.clone()).exec() {
        let _ = a.ready.send(Err(e.to_string()));
        return;
    }
    let _ = a.ready.send(Ok(()));

    let mut last_tick = Instant::now();
    loop {
        match a.rx.recv_timeout(Duration::from_millis(500)) {
            Ok(Msg::Quit) => break,
            Ok(Msg::Key(k, t0)) => dispatch(&lua, "on_key", &k, t0, &env, &a.err),
            Ok(Msg::Action(id, t0)) => dispatch(&lua, "on_action", &id, t0, &env, &a.err),
            Ok(Msg::Mqtt { topic, payload }) => dispatch_mqtt(&lua, &topic, &payload, &env, &a.err),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        if last_tick.elapsed() >= Duration::from_secs(1) {
            last_tick = Instant::now();
            if let Ok(Some(f)) = lua.globals().get::<Option<Function>>("on_tick") {
                if let Err(e) = f.call::<()>(()) {
                    *a.err.lock().unwrap() = Some(format!("on_tick hatasi: {e}"));
                }
            }
        }
    }
    let conn = env.mqtt.borrow_mut().take();
    if let Some(c) = conn {
        c.stop.store(true, Ordering::SeqCst);
        let _ = c.client.disconnect();
    }
}

fn dispatch(lua: &Lua, func: &str, arg: &str, t0: Instant, env: &Env, err: &Arc<Mutex<Option<String>>>) {
    let wait = t0.elapsed().as_millis();
    let start = Instant::now();
    match lua.globals().get::<Option<Function>>(func) {
        Ok(Some(f)) => match f.call::<()>(arg.to_string()) {
            Ok(()) => *err.lock().unwrap() = None,
            Err(e) => {
                *err.lock().unwrap() = Some(format!("{func} hatasi: {e}"));
                push_log(&env.logs, &env.name, format!("{func} {arg}: HATA {e}"));
            }
        },
        _ => {
            push_log(&env.logs, &env.name, format!("{func} tanimli degil (olay: {arg})"));
            return;
        }
    }
    push_log(&env.logs, &env.name, format!("{func} {arg}: {} ms (kuyrukta {} ms)", start.elapsed().as_millis(), wait));
}

fn dispatch_mqtt(lua: &Lua, topic: &str, payload: &str, env: &Env, err: &Arc<Mutex<Option<String>>>) {
    let subs = env.subs.borrow();
    for (filter, key) in subs.iter() {
        if topic_matches(filter, topic) {
            if let Ok(f) = lua.registry_value::<Function>(key) {
                if let Err(e) = f.call::<()>((topic.to_string(), payload.to_string())) {
                    *err.lock().unwrap() = Some(format!("mqtt_subscribe geri cagrisi hatasi: {e}"));
                }
            }
        }
    }
}

fn topic_matches(filter: &str, topic: &str) -> bool {
    let mut f = filter.split('/');
    let mut t = topic.split('/');
    loop {
        match (f.next(), t.next()) {
            (Some("#"), _) => return true,
            (Some("+"), Some(_)) => {}
            (Some(a), Some(b)) => {
                if a != b {
                    return false;
                }
            }
            (None, None) => return true,
            _ => return false,
        }
    }
}

// ======================= DNS onbellegi =======================
// Taze sure dolunca eski kayit HEMEN kullanilir, yenisi arka planda cozulur: ilk istek bekletilmez
// (Windows'ta .local / mDNS cozumu saniyelerce surebilir).
const DNS_FRESH: Duration = Duration::from_secs(60);

thread_local! {
    static DNS_MS: Cell<u64> = const { Cell::new(0) };
}

fn dns_cache() -> &'static Mutex<HashMap<String, (Instant, Vec<IpAddr>)>> {
    static C: OnceLock<Mutex<HashMap<String, (Instant, Vec<IpAddr>)>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(HashMap::new()))
}

fn dns_refreshing() -> &'static Mutex<HashSet<String>> {
    static R: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(HashSet::new()))
}

fn lookup_ips(host: &str) -> io::Result<Vec<IpAddr>> {
    let mut ips: Vec<IpAddr> = (host, 0u16).to_socket_addrs()?.map(|a| a.ip()).collect();
    ips.sort_by_key(|ip| !ip.is_ipv4());
    if ips.is_empty() {
        return Err(io::Error::new(io::ErrorKind::NotFound, "adres bulunamadi"));
    }
    Ok(ips)
}

fn spawn_refresh(key: String, host: String) {
    if !dns_refreshing().lock().unwrap().insert(key.clone()) {
        return; // zaten yenileniyor
    }
    std::thread::spawn(move || {
        if let Ok(ips) = lookup_ips(&host) {
            dns_cache().lock().unwrap().insert(key.clone(), (Instant::now(), ips));
        }
        dns_refreshing().lock().unwrap().remove(&key);
    });
}

fn resolve_cached(host: &str, port: u16) -> io::Result<Vec<SocketAddr>> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, port)]);
    }
    let key = host.to_ascii_lowercase();
    let cached = dns_cache().lock().unwrap().get(&key).cloned();
    if let Some((t, ips)) = cached {
        if t.elapsed() >= DNS_FRESH {
            spawn_refresh(key, host.to_string());
        }
        return Ok(ips.iter().map(|ip| SocketAddr::new(*ip, port)).collect());
    }
    let t0 = Instant::now();
    let ips = lookup_ips(host)?;
    DNS_MS.with(|c| c.set(t0.elapsed().as_millis() as u64));
    dns_cache().lock().unwrap().insert(key, (Instant::now(), ips.clone()));
    Ok(ips.iter().map(|ip| SocketAddr::new(*ip, port)).collect())
}

fn dns_forget(host: &str) {
    dns_cache().lock().unwrap().remove(&host.to_ascii_lowercase());
}

fn host_of(url: &str) -> Option<String> {
    let rest = url.split("://").nth(1)?;
    let authority = rest.split('/').next()?;
    let authority = authority.rsplit('@').next()?;
    Some(authority.split(':').next()?.to_string())
}

#[derive(Debug)]
struct CachedResolver;

impl ureq::Resolver for CachedResolver {
    fn resolve(&self, netloc: &str) -> io::Result<Vec<SocketAddr>> {
        let (h, p) = netloc.rsplit_once(':').ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "gecersiz adres"))?;
        let host = h.trim_start_matches('[').trim_end_matches(']');
        let port: u16 = p.parse().map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "gecersiz port"))?;
        resolve_cached(host, port)
    }
}

// ======================= Tus simulasyonu =======================
#[cfg(windows)]
mod keys {
    #[repr(C)]
    struct KeyBd {
        vk: u16,
        scan: u16,
        flags: u32,
        time: u32,
        extra: usize,
    }
    /// Windows INPUT yapisi (x64: 40 bayt)
    #[repr(C)]
    pub struct Input {
        kind: u32,
        ki: KeyBd,
        _pad: [u8; 8],
    }
    #[link(name = "user32")]
    extern "system" {
        fn SendInput(n: u32, inputs: *const Input, size: i32) -> u32;
    }

    fn vk_of(name: &str) -> Option<u16> {
        let n = name.trim().to_ascii_lowercase();
        let b = n.as_bytes();
        if b.len() == 1 && b[0].is_ascii_lowercase() {
            return Some(b[0].to_ascii_uppercase() as u16);
        }
        if b.len() == 1 && b[0].is_ascii_digit() {
            return Some(b[0] as u16);
        }
        if let Some(num) = n.strip_prefix('f').and_then(|x| x.parse::<u16>().ok()) {
            if (1..=24).contains(&num) {
                return Some(0x70 + num - 1);
            }
        }
        Some(match n.as_str() {
            "ctrl" | "control" => 0xA2,
            "shift" => 0xA0,
            "alt" => 0xA4,
            "win" | "gui" | "super" => 0x5B,
            "enter" | "return" => 0x0D,
            "esc" | "escape" => 0x1B,
            "tab" => 0x09,
            "space" => 0x20,
            "backspace" => 0x08,
            "delete" | "del" => 0x2E,
            "insert" | "ins" => 0x2D,
            "home" => 0x24,
            "end" => 0x23,
            "pageup" | "pgup" => 0x21,
            "pagedown" | "pgdn" => 0x22,
            "left" => 0x25,
            "up" => 0x26,
            "right" => 0x27,
            "down" => 0x28,
            "media_play" | "media_play_pause" | "play" => 0xB3,
            "media_stop" | "stop" => 0xB2,
            "media_next" | "next" => 0xB0,
            "media_prev" | "prev" => 0xB1,
            "volume_up" => 0xAF,
            "volume_down" => 0xAE,
            "volume_mute" | "mute" => 0xAD,
            _ => return None,
        })
    }

    fn is_mod(vk: u16) -> bool {
        matches!(vk, 0xA2 | 0xA0 | 0xA4 | 0x5B)
    }

    fn input(vk: u16, up: bool) -> Input {
        let extended = matches!(vk, 0x21..=0x28 | 0x2D | 0x2E | 0x5B);
        Input { kind: 1, ki: KeyBd { vk, scan: 0, flags: (if up { 2 } else { 0 }) | (if extended { 1 } else { 0 }), time: 0, extra: 0 }, _pad: [0; 8] }
    }

    /// "alt+shift+z", "media_stop", "ctrl+f13" ... tek bir kisayolu basip birakir
    pub fn send_chord(chord: &str) -> Result<(), String> {
        let parts: Vec<&str> = chord.split('+').map(|p| p.trim()).filter(|p| !p.is_empty()).collect();
        let (main, mods) = parts.split_last().ok_or("bos kisayol")?;
        let main_vk = vk_of(main).ok_or_else(|| format!("bilinmeyen tus: {main}"))?;
        let mut mod_vks = vec![];
        for m in mods {
            let v = vk_of(m).filter(|v| is_mod(*v)).ok_or_else(|| format!("bilinmeyen modifier: {m}"))?;
            mod_vks.push(v);
        }
        let mut seq: Vec<Input> = vec![];
        for v in &mod_vks {
            seq.push(input(*v, false));
        }
        seq.push(input(main_vk, false));
        seq.push(input(main_vk, true));
        for v in mod_vks.iter().rev() {
            seq.push(input(*v, true));
        }
        let sent = unsafe { SendInput(seq.len() as u32, seq.as_ptr(), std::mem::size_of::<Input>() as i32) };
        if sent as usize != seq.len() {
            return Err("SendInput basarisiz (yonetici penceresine gonderilemez olabilir)".into());
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod keys {
    pub fn send_chord(_chord: &str) -> Result<(), String> {
        Err("tus simulasyonu sadece Windows'ta".into())
    }
}

// ======================= Lua API =======================
fn qos_of(n: u8) -> QoS {
    match n {
        1 => QoS::AtLeastOnce,
        2 => QoS::ExactlyOnce,
        _ => QoS::AtMostOnce,
    }
}

fn install_api(lua: &Lua, env: &Env) -> mlua::Result<()> {
    let t = lua.create_table()?;

    // ---- log ----
    {
        let (logs, n) = (env.logs.clone(), env.name.clone());
        t.set("log", lua.create_function(move |_, msg: String| {
            push_log(&logs, &n, msg);
            Ok(())
        })?)?;
    }

    // ---- JSON ----
    t.set("json_decode", lua.create_function(|lua, s: String| {
        let v: serde_json::Value = serde_json::from_str(&s).map_err(mlua::Error::external)?;
        lua.to_value(&v)
    })?)?;
    t.set("json_encode", lua.create_function(|lua, v: mlua::Value| {
        let j: serde_json::Value = lua.from_value(v)?;
        serde_json::to_string(&j).map_err(mlua::Error::external)
    })?)?;

    // ---- HTTP: nexapad.http(metod, url, basliklar, govde, {timeout=3, log=true, keepalive=false}) -> durum, govde ----
    // Varsayilan: baglanti YENIDEN KULLANILMAZ. ESP tabanli cihazlar (WLED...) bosta kalan baglantiyi sessizce
    // kapatir; eski baglantiyi kullanan ilk istek zaman asimina duser. keepalive=true sadece cok sik istek icin.
    {
        let build = |pool: bool| {
            let mut b = ureq::AgentBuilder::new().resolver(CachedResolver).timeout_connect(Duration::from_secs(5));
            if !pool {
                b = b.max_idle_connections(0).max_idle_connections_per_host(0);
            }
            b.build()
        };
        let (agent_fresh, agent_pool) = (build(false), build(true));
        let (logs, n, debug) = (env.logs.clone(), env.name.clone(), env.debug.clone());
        t.set("http", lua.create_function(move |_, (method, url, headers, body, opts): (String, String, Option<Table>, Option<String>, Option<Table>)| {
            let get_f = |k: &str| opts.as_ref().and_then(|o| o.get::<Option<f64>>(k).ok().flatten());
            let get_b = |k: &str| opts.as_ref().and_then(|o| o.get::<Option<bool>>(k).ok().flatten());
            let timeout = get_f("timeout").unwrap_or(5.0).max(0.1);
            let log_it = debug.load(Ordering::Relaxed) || get_b("log").unwrap_or(false);
            let agent = if get_b("keepalive").unwrap_or(false) { &agent_pool } else { &agent_fresh };
            let mut hdrs: Vec<(String, String)> = vec![];
            if let Some(h) = headers {
                for pair in h.pairs::<String, String>() {
                    hdrs.push(pair?);
                }
            }
            DNS_MS.with(|c| c.set(0));
            let t0 = Instant::now();
            let mut attempts = 0;
            let res = loop {
                attempts += 1;
                let mut req = agent.request(&method, &url).timeout(Duration::from_secs_f64(timeout));
                for (k, v) in &hdrs {
                    req = req.set(k, v);
                }
                let r = match &body {
                    Some(b) => req.send_string(b),
                    None => req.call(),
                };
                // baglanti HIC kurulamadiysa istek cihaza ulasmamistir: bir kez guvenle tekrar dene (adres degismis olabilir)
                if let Err(ureq::Error::Transport(tr)) = &r {
                    if attempts == 1 && matches!(tr.kind(), ureq::ErrorKind::Dns | ureq::ErrorKind::ConnectionFailed) {
                        if let Some(h) = host_of(&url) {
                            dns_forget(&h);
                        }
                        continue;
                    }
                }
                break r;
            };
            let total = t0.elapsed().as_millis();
            let dns = DNS_MS.with(|c| c.get());
            let retry_note = if attempts > 1 { " (1 yeniden deneme)" } else { "" };
            match res {
                Ok(r) => {
                    let s = r.status();
                    if log_it {
                        push_log(&logs, &n, format!("http {method} {url} -> {s}: {total} ms (DNS {dns} ms){retry_note}"));
                    }
                    Ok((s, r.into_string().unwrap_or_default()))
                }
                Err(ureq::Error::Status(code, r)) => {
                    if log_it {
                        push_log(&logs, &n, format!("http {method} {url} -> {code}: {total} ms (DNS {dns} ms){retry_note}"));
                    }
                    Ok((code, r.into_string().unwrap_or_default()))
                }
                Err(ureq::Error::Transport(tr)) => {
                    let stage = match tr.kind() {
                        ureq::ErrorKind::Dns => "DNS cozumu basarisiz",
                        ureq::ErrorKind::ConnectionFailed => "baglanti kurulamadi",
                        ureq::ErrorKind::Io => "cevap gelmedi / zaman asimi",
                        _ => "ag hatasi",
                    };
                    push_log(&logs, &n, format!("http {method} {url}: {stage} ({total} ms, DNS {dns} ms){retry_note}: {tr}"));
                    Err(mlua::Error::runtime(format!("{stage}: {tr}")))
                }
            }
        })?)?;
    }

    // ---- nexapad.resolve(host) -> ip veya nil ----
    t.set("resolve", lua.create_function(|_, host: String| {
        Ok(match resolve_cached(&host, 0) {
            Ok(a) => a.iter().find(|x| x.is_ipv4()).or(a.first()).map(|x| x.ip().to_string()),
            Err(_) => None,
        })
    })?)?;

    // ---- nexapad.udp_send(host, port, veri) ----
    t.set("udp_send", lua.create_function(|_, (host, port, data): (String, u16, mlua::String)| {
        let addrs = resolve_cached(&host, port).map_err(mlua::Error::external)?;
        let a = addrs.first().ok_or_else(|| mlua::Error::runtime("adres cozulemedi"))?;
        let sock = std::net::UdpSocket::bind("0.0.0.0:0").map_err(mlua::Error::external)?;
        sock.send_to(&data.as_bytes(), a).map_err(mlua::Error::external)?;
        Ok(())
    })?)?;

    // ---- Ayarlar: nexapad.setting(anahtar) ----
    {
        let values = env.values.clone();
        t.set("setting", lua.create_function(move |lua, key: String| {
            let v = values.lock().unwrap().get(&key).cloned();
            Ok(match v {
                Some(SettingValue::Str(s)) => mlua::Value::String(lua.create_string(&s)?),
                Some(SettingValue::Num(n)) => mlua::Value::Number(n),
                Some(SettingValue::Bool(b)) => mlua::Value::Boolean(b),
                None => mlua::Value::Nil,
            })
        })?)?;
    }

    // ---- MQTT ----
    {
        let (mqtt, subs, tx, logs, nm) = (env.mqtt.clone(), env.subs.clone(), env.self_tx.clone(), env.logs.clone(), env.name.clone());
        t.set("mqtt_connect", lua.create_function(move |_, cfg: Table| {
            let host: String = cfg.get("host")?;
            let port: u16 = cfg.get::<Option<u16>>("port")?.unwrap_or(1883);
            let user: Option<String> = cfg.get("username")?;
            let pass: Option<String> = cfg.get("password")?;
            let cid: Option<String> = cfg.get("client_id")?;

            if let Some(old) = mqtt.borrow_mut().take() {
                old.stop.store(true, Ordering::SeqCst);
                let _ = old.client.disconnect();
            }
            let id = cid.unwrap_or_else(|| format!("nexapad-{}-{}", sanitize(&nm), std::process::id()));
            let mut opts = MqttOptions::new(id, host.clone(), port);
            opts.set_keep_alive(Duration::from_secs(15));
            if let Some(u) = user.filter(|u| !u.is_empty()) {
                opts.set_credentials(u, pass.unwrap_or_default());
            }
            let (client, mut connection) = Client::new(opts, 20);
            let topics = Arc::new(Mutex::new(subs.borrow().iter().map(|(t, _)| t.clone()).collect::<Vec<String>>()));
            let stop = Arc::new(AtomicBool::new(false));

            let (c2, topics2, stop2, tx2, logs2, nm2) = (client.clone(), topics.clone(), stop.clone(), tx.clone(), logs.clone(), nm.clone());
            let target = format!("{host}:{port}");
            std::thread::spawn(move || {
                let mut connected = false;
                for ev in connection.iter() {
                    if stop2.load(Ordering::SeqCst) {
                        break;
                    }
                    match ev {
                        Ok(Event::Incoming(Packet::ConnAck(_))) => {
                            connected = true;
                            push_log(&logs2, &nm2, format!("MQTT baglandi ({target})"));
                            for t in topics2.lock().unwrap().iter() {
                                let _ = c2.try_subscribe(t.clone(), QoS::AtMostOnce);
                            }
                        }
                        Ok(Event::Incoming(Packet::Publish(p))) => {
                            let _ = tx2.send(Msg::Mqtt { topic: p.topic.clone(), payload: String::from_utf8_lossy(&p.payload).into_owned() });
                        }
                        Ok(_) => {}
                        Err(e) => {
                            if stop2.load(Ordering::SeqCst) {
                                break;
                            }
                            if connected {
                                push_log(&logs2, &nm2, format!("MQTT baglantisi koptu: {e}; yeniden denenecek"));
                                connected = false;
                            } else {
                                push_log(&logs2, &nm2, format!("MQTT baglanti hatasi ({target}): {e}; yeniden denenecek"));
                            }
                            std::thread::sleep(Duration::from_secs(3));
                        }
                    }
                }
            });
            *mqtt.borrow_mut() = Some(MqttConn { client, topics, stop });
            Ok(())
        })?)?;
    }
    {
        let mqtt = env.mqtt.clone();
        t.set("mqtt_publish", lua.create_function(move |_, (topic, payload, opts): (String, mlua::String, Option<Table>)| {
            let (retain, qos) = match &opts {
                Some(o) => (o.get::<Option<bool>>("retain")?.unwrap_or(false), o.get::<Option<u8>>("qos")?.unwrap_or(0)),
                None => (false, 0),
            };
            let m = mqtt.borrow();
            let c = m.as_ref().ok_or_else(|| mlua::Error::runtime("once nexapad.mqtt_connect cagir"))?;
            c.client
                .try_publish(topic, qos_of(qos), retain, payload.as_bytes().to_vec())
                .map_err(mlua::Error::external)?;
            Ok(())
        })?)?;
    }
    {
        let (mqtt, subs) = (env.mqtt.clone(), env.subs.clone());
        t.set("mqtt_subscribe", lua.create_function(move |lua, (topic, f): (String, Function)| {
            subs.borrow_mut().push((topic.clone(), lua.create_registry_value(f)?));
            if let Some(c) = mqtt.borrow().as_ref() {
                c.topics.lock().unwrap().push(topic.clone());
                let _ = c.client.try_subscribe(topic, QoS::AtMostOnce);
            }
            Ok(())
        })?)?;
    }

    // ---- exec / OAuth yardimcilari / saklama ----
    t.set("exec", lua.create_function(|_, (prog, args): (String, Option<Table>)| {
        let mut cmd = std::process::Command::new(&prog);
        if let Some(a) = args {
            for v in a.sequence_values::<String>() {
                cmd.arg(v?);
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let out = cmd.output().map_err(mlua::Error::external)?;
        Ok((
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        ))
    })?)?;

    // nexapad.send_keys("media_stop", "alt+shift+z", ...): sirayla her kisayolu basar-birakir
    t.set("send_keys", lua.create_function(|_, chords: mlua::Variadic<String>| {
        for (i, c) in chords.iter().enumerate() {
            keys::send_chord(c).map_err(mlua::Error::runtime)?;
            if i + 1 < chords.len() {
                std::thread::sleep(Duration::from_millis(30));
            }
        }
        Ok(())
    })?)?;

    t.set("sleep", lua.create_function(|_, ms: u64| {
        std::thread::sleep(Duration::from_millis(ms.min(60_000)));
        Ok(())
    })?)?;

    t.set("listen_once", lua.create_function(|_, (port, secs): (u16, Option<u64>)| {
        use std::io::{ErrorKind, Read, Write};
        let listener = std::net::TcpListener::bind(("127.0.0.1", port)).map_err(mlua::Error::external)?;
        listener.set_nonblocking(true).map_err(mlua::Error::external)?;
        let deadline = Instant::now() + Duration::from_secs(secs.unwrap_or(120));
        loop {
            match listener.accept() {
                Ok((mut s, _)) => {
                    let _ = s.set_nonblocking(false);
                    let _ = s.set_read_timeout(Some(Duration::from_secs(5)));
                    let mut buf = [0u8; 4096];
                    let n = s.read(&mut buf).unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]).to_string();
                    let target = req.lines().next().and_then(|l| l.split_whitespace().nth(1)).map(|x| x.to_string());
                    let body = "<html><body style=\"font-family:sans-serif\"><h3>Nexapad: tamam, bu sekmeyi kapatabilirsin.</h3></body></html>";
                    let _ = write!(
                        s,
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    return Ok(target);
                }
                Err(e) if e.kind() == ErrorKind::WouldBlock => {
                    if Instant::now() > deadline {
                        return Ok(None);
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
                Err(e) => return Err(mlua::Error::external(e)),
            }
        }
    })?)?;

    t.set("base64_encode", lua.create_function(|_, s: mlua::String| Ok(base64(&s.as_bytes())))?)?;
    t.set("url_encode", lua.create_function(|_, s: String| Ok(url_encode(&s)))?)?;

    {
        let d = env.dir.clone();
        t.set("storage_get", lua.create_function(move |_, key: String| {
            Ok(fs::read_to_string(d.join(format!("store_{}.txt", sanitize(&key)))).ok())
        })?)?;
    }
    {
        let d = env.dir.clone();
        t.set("storage_set", lua.create_function(move |_, (key, val): (String, String)| {
            fs::write(d.join(format!("store_{}.txt", sanitize(&key))), val).map_err(mlua::Error::external)
        })?)?;
    }
    t.set("open_url", lua.create_function(|_, url: String| {
        std::process::Command::new("cmd").args(["/C", "start", "", &url]).spawn().map_err(mlua::Error::external)?;
        Ok(())
    })?)?;

    lua.globals().set("nexapad", t)?;

    // require("dosya") ayni plugin klasorunden calissin
    let pp = format!("{}/?.lua", env.dir.to_string_lossy().replace('\\', "/"));
    let package: Table = lua.globals().get("package")?;
    let old: String = package.get("path")?;
    package.set("path", format!("{pp};{old}"))?;
    Ok(())
}

fn sanitize(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect()
}

fn url_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{:02X}", b));
        }
    }
    o
}

fn base64(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::new();
    for ch in data.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
        o.push(T[(n >> 18 & 63) as usize] as char);
        o.push(T[(n >> 12 & 63) as usize] as char);
        o.push(if ch.len() > 1 { T[(n >> 6 & 63) as usize] as char } else { '=' });
        o.push(if ch.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    o
}
