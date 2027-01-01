//! Rynk (USB) baglantisi: ayri is parcaciginda calisir.
use crate::convert::{from_via_keycode, to_via_keycode};
use crate::layout;
use crate::vial::{cols, rows, Action, LAYERS};
use anyhow::{bail, Result};
use rmk_types::action::{Action as RAction, KeyAction};
use rmk_types::keyboard_macros::MacroOp;
use rynk::{Client, RynkDevice};
use rynk_usb::UsbDevice;
use std::time::Duration;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

/// plugin tuslarini (User0..31) bildiren ilk firmware (1.6.0)
pub const USER_KEY_FW: u16 = 160;

/// katman isigini bilen ilk firmware (1.4.0)
pub const LAYER_FW: u16 = 140;

pub static FIRMWARE: std::sync::atomic::AtomicU16 = std::sync::atomic::AtomicU16::new(0);

pub enum Cmd {
    Bootloader,
    ReadAll,
    SetEncoder { layer: u8, codes: [u16; 2] },
    SetKey { layer: u8, row: u8, col: u8, code: u16 },
    WriteMacros(Vec<Vec<Action>>),
    MatrixPoll,
    TestMode(bool),
    Vsys,
    SetLighting(rmk_types::lighting::Lighting),
    SetLayerLighting(rmk_types::lighting::LayerLighting),
    /// padde bu katmanin isigini goster (0: kapat)
    Preview(u8),
    /// test kilidi ve onizleme suresini uzatir
    Renew,
}

pub enum Evt {
    /// bagli ve taninan cihazlar
    Devices(Vec<Dev>),
    Connected(bool),
    Log(String),
    Keymap(Vec<u16>),
    /// 3x6: katman basina [sola, saga] tus kodu
    Encoder(Vec<[u16; 2]>),
    Macros(Vec<Vec<Action>>),
    Matrix(Vec<bool>),
    Vsys(Option<u16>),
    Firmware(Option<u16>),
    Lighting(Option<rmk_types::lighting::Lighting>),
    /// tus testi kilidi: Ok = pad onayladi, Err = kurulamadi
    Lock(Result<(), String>),
    /// padde o an etkin katman
    Layer(u8),
    Layers(Vec<rmk_types::lighting::LayerLighting>),
}

#[derive(Clone, PartialEq)]
pub struct Dev {
    pub id: String,
    pub model: u8,
}

/// giris ekraninda tiklanan cihaz
pub static SELECTED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn is_demo() -> bool {
    std::env::args().any(|a| a == "--demo")
}

/// --demo: cihaz olmadan iki modeli de dener
pub fn demo() -> Vec<Dev> {
    if !is_demo() {
        return vec![];
    }
    [layout::M45, layout::M36].map(|model| Dev { id: format!("demo{model}"), model }).to_vec()
}

fn model_of(r: usize, c: usize, l: usize) -> Option<u8> {
    match (l, r, c) {
        (LAYERS, 5, 4) => Some(layout::M45),
        (LAYERS, 3, 6) => Some(layout::M36),
        _ => None,
    }
}

type Known = std::collections::HashMap<String, u8>;

/// Takili cihazlari listeler; yeni gorulenin boyutu bir kez sorulur.
async fn scan(known: &mut Known, emit: &Emit) -> Result<()> {
    let mut list = vec![];
    for d in UsbDevice::discover().await? {
        let id = format!("{:?}", d.id());
        let model = match known.get(&id) {
            Some(m) => Some(*m),
            None => tokio::time::timeout(Duration::from_secs(1), probe(d)).await.ok().flatten(),
        };
        if let Some(model) = model {
            known.insert(id.clone(), model);
            list.push(Dev { id, model });
        }
    }
    known.retain(|id, _| list.iter().any(|d| &d.id == id));
    emit(Evt::Devices(list));
    Ok(())
}

async fn probe(d: UsbDevice) -> Option<u8> {
    let (client, mut driver) = d.connect().await.ok()?;
    tokio::select! {
        _ = driver.run(&client) => None,
        c = client.get_capabilities() => c.ok().and_then(|c| model_of(c.num_rows as usize, c.num_cols as usize, c.num_layers as usize)),
    }
}

type Emit = Box<dyn Fn(Evt)>;

pub fn spawn(evt: std::sync::mpsc::Sender<Evt>, ctx: eframe::egui::Context) -> UnboundedSender<Cmd> {
    let (tx, mut rx) = unbounded_channel();
    std::thread::spawn(move || {
        let emit: Emit = Box::new(move |e| {
            let _ = evt.send(e);
            ctx.request_repaint();
        });
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().expect("tokio");
        if is_demo() {
            return;
        }
        rt.block_on(async {
            let mut known = Known::new();
            let mut last = String::new();
            loop {
                if let Err(e) = session(&mut rx, &emit, &mut known).await {
                    let s = format!("{e:#}");
                    if s != last {
                        emit(Evt::Log(s.clone()));
                        last = s;
                    }
                }
                FIRMWARE.store(0, std::sync::atomic::Ordering::SeqCst);
                emit(Evt::Connected(false));
                while rx.try_recv().is_ok() {} // bagli degilken gelen komutlar atilir
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        });
    });
    tx
}

/// Tek baglanti: surucu biterse (kopma) oturum iptal edilir.
async fn session(rx: &mut UnboundedReceiver<Cmd>, emit: &Emit, known: &mut Known) -> Result<()> {
    scan(known, emit).await?;
    let want = SELECTED.lock().unwrap().clone();
    let mut found: Vec<_> = UsbDevice::discover().await?.into_iter().filter(|d| known.contains_key(&format!("{:?}", d.id()))).collect();
    if found.is_empty() {
        return Ok(());
    }
    let at = found.iter().position(|d| format!("{:?}", d.id()) == want).unwrap_or(0);
    let dev = found.swap_remove(at);
    let active = format!("{:?}", dev.id());
    let (client, mut driver) = dev.connect().await?;
    let work = async {
        let caps = client.get_capabilities().await?;
        let Some(model) = model_of(caps.num_rows as usize, caps.num_cols as usize, caps.num_layers as usize) else {
            bail!("desteklenmeyen cihaz");
        };
        layout::set_model(model);
        emit(Evt::Connected(true));
        read_all(&client, caps.max_macros, emit).await?;
        // Tus testi kilidi arayuzun cizim hizina bagli kalmasin diye burada yenilenir
        // (firmware 1,5 sn yenilenmezse kilidi kendisi acar).
        let mut testing = false;
        let mut preview = 0u8;
        let mut renew = tokio::time::interval(Duration::from_millis(300));
        renew.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut rescan = tokio::time::interval(Duration::from_secs(1));
        loop {
            let cmd = tokio::select! {
                biased;
                _ = rescan.tick() => {
                    scan(known, emit).await?;
                    let want = SELECTED.lock().unwrap().clone();
                    if want != active && known.contains_key(&want) {
                        break;
                    }
                    continue;
                }
                _ = renew.tick(), if testing || preview != 0 => Cmd::Renew,
                // pad katman degisimini aninda kendisi bildirir: sormayi beklemeye gerek yok
                topic = client.next_topic() => {
                    match topic {
                        rynk::TopicEvent::LayerChange(layer) => emit(Evt::Layer(layer)),
                        // arayuze ugramaz: tepsideyken de calisir
                        rynk::TopicEvent::UserKey(n) => crate::plugins::user_key(n),
                        _ => {}
                    }
                    continue;
                }
                cmd = rx.recv() => match cmd {
                    Some(cmd) => cmd,
                    None => break,
                },
            };
            match cmd {
                Cmd::TestMode(on) => testing = on,
                Cmd::Preview(layer) => preview = layer,
                Cmd::Renew => {
                    if preview != 0 {
                        let _ = client.set_lighting_preview(preview).await;
                    }
                    if testing {
                        emit(Evt::Lock(client.set_test_mode(true).await.map_err(|e| e.to_string())));
                    }
                    continue;
                }
                _ => {}
            }
            if let Err(e) = handle(&client, caps.max_macros, cmd, emit).await {
                emit(Evt::Log(format!("Hata: {e:#}")));
                read_all(&client, caps.max_macros, emit).await?; // arayuzu cihazla esitle
            }
        }
        Ok(())
    };
    tokio::select! {
        e = driver.run(&client) => bail!("baglanti koptu: {e}"),
        r = work => r,
    }
}

async fn read_all(c: &Client, macros: u8, emit: &Emit) -> Result<()> {
    let mut map = Vec::with_capacity(LAYERS * rows() * cols());
    for l in 0..LAYERS as u8 {
        for r in 0..rows() as u8 {
            for k in 0..cols() as u8 {
                map.push(to_via_keycode(c.get_key(l, r, k).await?));
            }
        }
    }
    emit(Evt::Keymap(map));
    if layout::model() == layout::M36 {
        let mut enc = vec![];
        for l in 0..LAYERS as u8 {
            let a = c.get_encoder(0, l).await?;
            enc.push([to_via_keycode(a.counter_clockwise), to_via_keycode(a.clockwise)]);
        }
        emit(Evt::Encoder(enc));
    }
    emit(Evt::Layer(c.get_current_layer().await?));
    let fw = c.get_fw_version().await.ok();
    FIRMWARE.store(fw.unwrap_or(0), std::sync::atomic::Ordering::SeqCst);
    emit(Evt::Firmware(fw));
    emit(Evt::Lighting(c.get_lighting().await.ok()));
    // katman isigi firmware 1.4.0 ile geldi
    if fw.is_some_and(|v| v >= LAYER_FW) {
        let mut layers = vec![];
        for n in 1..LAYERS as u8 {
            layers.push(c.get_layer_lighting(n).await?);
        }
        emit(Evt::Layers(layers));
    }
    let mut all = vec![];
    for i in 0..macros {
        let mut out: Vec<Action> = vec![];
        for op in c.get_macro(i).await?.ops() {
            let code = |a: RAction| to_via_keycode(KeyAction::Single(a)) as u8;
            match op {
                MacroOp::Char(ch) => match out.last_mut() {
                    Some(Action::Text(t)) => t.push(ch as char),
                    _ => out.push(Action::Text((ch as char).to_string())),
                },
                MacroOp::Tap(a) => out.push(Action::Tap(code(a))),
                MacroOp::Press(a) => out.push(Action::Down(code(a))),
                MacroOp::Release(a) => out.push(Action::Up(code(a))),
                MacroOp::Delay(d) => out.push(Action::Delay(d)),
                MacroOp::PauseForRelease => out.push(Action::Raw(vec![])),
            }
        }
        all.push(out);
    }
    emit(Evt::Macros(all));
    Ok(())
}

fn action(code: u8) -> Result<RAction> {
    match from_via_keycode(code as u16) {
        KeyAction::Single(a) => Ok(a),
        _ => bail!("makroda desteklenmeyen tus: 0x{code:02X}"),
    }
}

async fn handle(c: &Client, macros: u8, cmd: Cmd, emit: &Emit) -> Result<()> {
    match cmd {
        // pad hemen yeniden basladigi icin yanit gelmeyebilir
        Cmd::Bootloader => {
            let _ = c.bootloader_jump().await;
        }
        Cmd::ReadAll => read_all(c, macros, emit).await?,
        Cmd::SetEncoder { layer, codes } => {
            let [ccw, cw] = codes.map(from_via_keycode);
            if [to_via_keycode(ccw), to_via_keycode(cw)] != codes {
                bail!("bu kod RMK'de desteklenmiyor");
            }
            c.set_encoder(0, layer, rmk_types::action::EncoderAction { clockwise: cw, counter_clockwise: ccw }).await?;
        }
        Cmd::SetKey { layer, row, col, code } => {
            let a = from_via_keycode(code);
            if to_via_keycode(a) != code {
                bail!("bu kod RMK'de desteklenmiyor: 0x{code:04X}");
            }
            c.set_key(layer, row, col, a).await?;
        }
        Cmd::WriteMacros(list) => {
            let mut encoded = vec![];
            for m in list.iter().take(macros as usize) {
                let mut ops = vec![];
                for a in m {
                    match a {
                        Action::Text(t) if t.is_ascii() => ops.extend(t.bytes().map(MacroOp::Char)),
                        Action::Text(_) => bail!("makro metni yalnizca ASCII olabilir (Turkce harf yok)"),
                        Action::Tap(k) => ops.push(MacroOp::Tap(action(*k)?)),
                        Action::Down(k) => ops.push(MacroOp::Press(action(*k)?)),
                        Action::Up(k) => ops.push(MacroOp::Release(action(*k)?)),
                        Action::Delay(d) => ops.push(MacroOp::Delay(*d)),
                        Action::Raw(r) if r.is_empty() => ops.push(MacroOp::PauseForRelease),
                        Action::Raw(_) => bail!("raw komutu RMK'de desteklenmiyor"),
                    }
                }
                encoded.push(ops);
            }
            for (i, ops) in encoded.iter().enumerate() {
                c.write_macro(i as u8, ops).await?;
            }
            emit(Evt::Log("Makrolar cihaza yazildi".into()));
            read_all(c, macros, emit).await?;
        }
        // eski firmware bu komutu bilmez: sessizce "okunamadi"
        Cmd::SetLighting(l) => c.set_lighting(l).await?,
        Cmd::SetLayerLighting(l) => c.set_layer_lighting(l).await?,
        Cmd::Preview(layer) => c.set_lighting_preview(layer).await.unwrap_or(()),
        Cmd::Renew => {}
        Cmd::Vsys => {
            emit(Evt::Vsys(c.get_vsys().await.ok()));
            if let Ok(layer) = c.get_current_layer().await {
                emit(Evt::Layer(layer));
            }
            if let Ok(l) = c.get_lighting().await {
                emit(Evt::Lighting(Some(l)));
            }
        }
        // eski firmware bu komutu bilmez: hata arayuzde gosterilir, oturum bozulmaz
        Cmd::TestMode(on) => {
            let r = c.set_test_mode(on).await;
            if on {
                emit(Evt::Lock(r.map_err(|e| e.to_string())));
            }
        }
        Cmd::MatrixPoll => {
            let s = c.get_matrix_state().await?;
            let bit = |i: usize| s.pressed_bitmap.get(i / cols()).map_or(false, |b| b >> (i % cols()) & 1 == 1);
            emit(Evt::Matrix((0..rows() * cols()).map(bit).collect()));
        }
    }
    Ok(())
}
