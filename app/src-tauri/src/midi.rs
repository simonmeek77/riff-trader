// MIDI through the app, for windows without Web MIDI: midir on the desktop, the phone's own MIDI (MidiPlugin.kt)
// on Android. Outgoing messages are sent at the moment they're due; incoming ones go straight to the page.

use serde::Serialize;
use serde_json::json;
use tauri::ipc::Channel;

#[derive(Serialize)]
pub struct Ports { pub inputs: Vec<String>, pub outputs: Vec<String> }

#[cfg(desktop)]
mod imp {
    use super::*;
    use midir::{MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};
    use std::collections::BinaryHeap;
    use std::cmp::Reverse;
    use std::sync::{mpsc, Arc, Mutex};
    use std::time::{Duration, Instant};

    pub struct MidiState { out: Arc<Mutex<Option<MidiOutputConnection>>>, ins: Mutex<Vec<MidiInputConnection<()>>>, tx: mpsc::Sender<(Instant, u64, Vec<u8>)> }
    impl Default for MidiState {
        fn default() -> Self {
            let out: Arc<Mutex<Option<MidiOutputConnection>>> = Arc::new(Mutex::new(None));
            let (tx, rx) = mpsc::channel::<(Instant, u64, Vec<u8>)>();
            let o2 = out.clone();
            // the scheduler: sleeps until the next message is due, then sends it
            std::thread::Builder::new().name("midi-out".into()).spawn(move || {
                let mut heap: BinaryHeap<Reverse<(Instant, u64, Vec<u8>)>> = BinaryHeap::new();
                loop {
                    let wait = heap.peek().map(|Reverse((t, _, _))| t.saturating_duration_since(Instant::now())).unwrap_or(Duration::from_millis(200));
                    match rx.recv_timeout(wait.saturating_sub(Duration::from_micros(800))) {
                        Ok(m) => { heap.push(Reverse(m)); continue; }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(_) => {}
                    }
                    while let Some(Reverse((t, _, _))) = heap.peek() {
                        let now = Instant::now();
                        if *t > now + Duration::from_micros(900) { break; }
                        while Instant::now() < *t { std::hint::spin_loop(); }
                        let Reverse((_, _, b)) = heap.pop().unwrap();
                        if let Ok(mut g) = o2.lock() { if let Some(c) = g.as_mut() { let _ = c.send(&b); } }
                    }
                }
            }).ok();
            MidiState { out, ins: Mutex::new(vec![]), tx }
        }
    }
    pub fn ports() -> Result<Ports, String> {
        let mi = MidiInput::new("Riff Trader").map_err(|e| format!("{e}"))?;
        let mo = MidiOutput::new("Riff Trader").map_err(|e| format!("{e}"))?;
        Ok(Ports { inputs: mi.ports().iter().filter_map(|p| mi.port_name(p).ok()).collect(), outputs: mo.ports().iter().filter_map(|p| mo.port_name(p).ok()).collect() })
    }
    pub fn out_open(st: &MidiState, name: &str) -> Result<(), String> {
        let mut g = st.out.lock().unwrap();
        *g = None;
        if name.is_empty() { return Ok(()); }
        let mo = MidiOutput::new("Riff Trader").map_err(|e| format!("{e}"))?;
        let p = mo.ports().into_iter().find(|p| mo.port_name(p).ok().as_deref() == Some(name)).ok_or(format!("{name} isn't plugged in"))?;
        *g = Some(mo.connect(&p, "riff-trader-out").map_err(|e| format!("{e}"))?);
        Ok(())
    }
    pub fn send(st: &MidiState, events: Vec<(f64, Vec<u8>)>) {
        let now = Instant::now();
        for (i, (ms, b)) in events.into_iter().enumerate() { let _ = st.tx.send((now + Duration::from_micros((ms.max(0.0) * 1000.0) as u64), i as u64, b)); }
    }
    pub fn listen(st: &MidiState, ch: Channel<serde_json::Value>) -> Result<String, String> {
        let mut g = st.ins.lock().unwrap();
        g.clear();
        let probe = MidiInput::new("Riff Trader").map_err(|e| format!("{e}"))?;
        for p in probe.ports() {
            let name = probe.port_name(&p).unwrap_or_default();
            let Ok(mut mi) = MidiInput::new("Riff Trader") else { continue };
            mi.ignore(midir::Ignore::All);
            let c = ch.clone(); let n2 = name.clone();
            if let Ok(conn) = mi.connect(&p, "riff-trader-in", move |_, m, _| { let _ = c.send(json!({"data": m, "port": n2})); }, ()) { g.push(conn); }
        }
        Ok("channel".into())
    }
}

#[cfg(target_os = "android")]
mod imp {
    use super::*;
    use tauri::plugin::PluginHandle;
    use tauri::Wry;
    pub struct MidiState(pub PluginHandle<Wry>);
    pub fn ports(st: &MidiState) -> Result<Ports, String> {
        let v: serde_json::Value = st.0.run_mobile_plugin("ports", json!({})).map_err(|e| format!("{e}"))?;
        let list = |k: &str| v[k].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        Ok(Ports { inputs: list("inputs"), outputs: list("outputs") })
    }
    pub fn out_open(st: &MidiState, name: &str) -> Result<(), String> { st.0.run_mobile_plugin::<serde_json::Value>("openOut", json!({"name": name})).map(|_| ()).map_err(|e| format!("{e}")) }
    pub fn send(st: &MidiState, events: Vec<(f64, Vec<u8>)>) {
        let delays: Vec<f64> = events.iter().map(|e| e.0).collect();
        let data: Vec<Vec<u8>> = events.into_iter().map(|e| e.1).collect();
        let _ = st.0.run_mobile_plugin::<serde_json::Value>("send", json!({"delays": delays, "data": data}));
    }
    pub fn listen(st: &MidiState) -> Result<String, String> { st.0.run_mobile_plugin::<serde_json::Value>("listen", json!({})).map_err(|e| format!("{e}"))?; Ok("poll".into()) }
    pub fn poll(st: &MidiState) -> Vec<serde_json::Value> {
        st.0.run_mobile_plugin::<serde_json::Value>("poll", json!({})).ok().and_then(|v| v["messages"].as_array().cloned()).unwrap_or_default()
    }
}

pub use imp::MidiState;

#[tauri::command]
pub fn midi_ports(#[allow(unused)] st: tauri::State<MidiState>) -> Result<Ports, String> {
    #[cfg(desktop)] { imp::ports() }
    #[cfg(target_os = "android")] { imp::ports(&st) }
}
#[tauri::command]
pub fn midi_out_open(st: tauri::State<MidiState>, name: String) -> Result<(), String> { imp::out_open(&st, &name) }
#[tauri::command]
pub fn midi_out_send(st: tauri::State<MidiState>, events: Vec<(f64, Vec<u8>)>) { imp::send(&st, events) }
#[tauri::command]
pub fn midi_in_listen(st: tauri::State<MidiState>, on_event: Channel<serde_json::Value>) -> Result<String, String> {
    #[cfg(desktop)] { imp::listen(&st, on_event) }
    #[cfg(target_os = "android")] { let _ = on_event; imp::listen(&st) }
}
#[tauri::command]
pub fn midi_in_poll(#[allow(unused)] st: tauri::State<MidiState>) -> Vec<serde_json::Value> {
    #[cfg(desktop)] { vec![] }
    #[cfg(target_os = "android")] { imp::poll(&st) }
}
