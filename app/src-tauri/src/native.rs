// What the page can ask of the installed app: the native audio engine, writing recordings, and choosing a folder.

use crate::engine::*;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::io::{Seek, SeekFrom, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use tauri::ipc::{Channel, InvokeBody, InvokeResponseBody, Request};
use tauri::{AppHandle, Manager, State};

fn dev_name(d: &cpal::Device) -> String { d.name().unwrap_or_else(|_| "Audio device".into()) }

/// the devices the engine can use: ASIO drivers (Windows), then the system's outputs and inputs
#[tauri::command]
pub fn eng_devices() -> Vec<DevInfo> {
    let mut out = vec![];
    #[cfg(windows)]
    for (n, _) in crate::asio::drivers() { out.push(DevInfo { id: format!("asio:{n}"), name: n, kind: "asio".into(), input: true, output: true }); }
    let host = cpal::default_host();
    let kind = if cfg!(windows) { "wasapi" } else if cfg!(target_os = "android") { "aaudio" } else { "system" };
    if let Ok(ds) = host.output_devices() { for d in ds { let n = dev_name(&d); out.push(DevInfo { id: format!("out:{n}"), name: n, kind: kind.into(), input: false, output: true }); } }
    if let Ok(ds) = host.input_devices() { for d in ds { let n = dev_name(&d); out.push(DevInfo { id: format!("in:{n}"), name: n, kind: kind.into(), input: true, output: false }); } }
    out
}

#[tauri::command]
pub fn eng_panel(name: String) -> Result<(), String> {
    #[cfg(windows)]
    { crate::asio::control_panel(&name) }
    #[cfg(not(windows))]
    { let _ = name; Err("only on Windows".into()) }
}

#[tauri::command]
pub fn eng_start(state: State<EngineState>, cfg: StartCfg, on_event: Channel<InvokeResponseBody>) -> Result<Info, String> {
    eng_stop(state.clone());
    let (sh, rings) = new_shared();
    let (tx, rx) = mpsc::channel::<Cmd>();
    let rec: Arc<Mutex<Option<Recorder>>> = Arc::new(Mutex::new(None));
    let pump_stop = Arc::new(AtomicBool::new(false));
    let (info, stop) = if let Some(name) = cfg.device.strip_prefix("asio:") {
        #[cfg(windows)]
        {
            let (sh2, r2) = (sh.clone(), rings.clone());
            let (o, stop) = crate::asio::run(name.to_string(), cfg.buffer, Box::new(move |sr| (Core::new(sr, sh2.clone(), r2.clone(), rx), InCap::new(sh2, r2))))?;
            (Info { sr: o.sr, buffer: o.buffer, name: name.into(), kind: "asio".into(), ins: o.ins, outs: o.outs, out_lat: o.out_lat, in_lat: o.in_lat }, stop)
        }
        #[cfg(not(windows))]
        { let _ = name; return Err("ASIO is only on Windows".into()); }
    } else {
        start_cpal(&cfg, sh.clone(), rings.clone(), rx)?
    };
    sh.sr.store(info.sr, Ordering::Relaxed);
    if info.out_lat > 0.0 { Shared::set_f(&sh.out_lat, info.out_lat); }
    if info.in_lat > 0.0 { Shared::set_f(&sh.in_lat, info.in_lat); }
    pump(sh.clone(), rings, on_event, rec.clone(), pump_stop.clone());
    let maker = Maker::new(info.sr as f64);
    *state.run.lock().unwrap() = Some(Running { tx, stop, maker, sh, info: info.clone(), rec, pump_stop });
    Ok(info)
}

/// WASAPI (Windows) or AAudio (Android) through cpal: an output stream that runs the engine, and an input stream
fn start_cpal(cfg: &StartCfg, sh: Arc<Shared>, rings: Arc<Rings>, rx: mpsc::Receiver<Cmd>) -> Result<(Info, mpsc::Sender<()>), String> {
    let (res_tx, res_rx) = mpsc::channel::<Result<Info, String>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let out_name = cfg.device.strip_prefix("out:").map(|s| s.to_string());
    let in_name = cfg.input.clone();
    let want = cfg.buffer;
    // streams can't move between threads on every system, so they live on a thread of their own until stopped
    std::thread::Builder::new().name("engine".into()).spawn(move || {
        let host = cpal::default_host();
        let find = |list: Option<Vec<cpal::Device>>, name: &Option<String>| -> Option<cpal::Device> { name.as_ref().and_then(|n| list.and_then(|l| l.into_iter().find(|d| &dev_name(d) == n))) };
        let od = find(host.output_devices().ok().map(|i| i.collect()), &out_name).or_else(|| host.default_output_device());
        let Some(od) = od else { let _ = res_tx.send(Err("No output device".into())); return; };
        let oc = match od.default_output_config() { Ok(c) => c, Err(e) => { let _ = res_tx.send(Err(format!("{e}"))); return; } };
        let sr = oc.sample_rate().0;
        let nch = oc.channels() as usize;
        let buf = match oc.buffer_size() { cpal::SupportedBufferSize::Range { min, max } if want >= *min && want <= *max => cpal::BufferSize::Fixed(want), _ => cpal::BufferSize::Default };
        let scfg = cpal::StreamConfig { channels: oc.channels(), sample_rate: cpal::SampleRate(sr), buffer_size: buf };
        let mut core = Core::new(sr as f64, sh.clone(), rings.clone(), rx);
        let sh_o = sh.clone();
        let err = |e: cpal::StreamError| { log::warn!("audio: {e}"); };
        let mut tmp: Vec<f32> = Vec::with_capacity(16384);
        let lat = move |info: &cpal::OutputCallbackInfo, sh: &Shared| { let ts = info.timestamp(); if let Some(d) = ts.playback.duration_since(&ts.callback) { Shared::set_f(&sh.out_lat, d.as_secs_f32()); } };
        let os = match oc.sample_format() {
            cpal::SampleFormat::F32 => od.build_output_stream(&scfg, move |data: &mut [f32], info: &cpal::OutputCallbackInfo| { lat(info, &sh_o); core.render(data, nch); }, err, None),
            cpal::SampleFormat::I16 => od.build_output_stream(&scfg, move |data: &mut [i16], info: &cpal::OutputCallbackInfo| {
                lat(info, &sh_o); tmp.resize(data.len(), 0.0); core.render(&mut tmp, nch); for (d, s) in data.iter_mut().zip(tmp.iter()) { *d = (s.clamp(-1.0, 1.0) * 32767.0) as i16; } }, err, None),
            cpal::SampleFormat::I32 => od.build_output_stream(&scfg, move |data: &mut [i32], info: &cpal::OutputCallbackInfo| {
                lat(info, &sh_o); tmp.resize(data.len(), 0.0); core.render(&mut tmp, nch); for (d, s) in data.iter_mut().zip(tmp.iter()) { *d = (s.clamp(-1.0, 1.0) as f64 * 2_147_483_647.0) as i32; } }, err, None),
            f => { let _ = res_tx.send(Err(format!("The output's sample format ({f}) isn't supported"))); return; }
        };
        let os = match os { Ok(s) => s, Err(e) => { let _ = res_tx.send(Err(format!("Couldn't open the output: {e}"))); return; } };
        // the input, at the output's sample rate
        let mut ins = 0u32;
        let mut is_opt = None;
        if in_name.as_deref() != Some("none") {
            let wanted = in_name.as_ref().and_then(|n| n.strip_prefix("in:").map(|s| s.to_string()));
            let id = find(host.input_devices().ok().map(|i| i.collect()), &wanted).or_else(|| host.default_input_device());
            if let Some(id) = id {
                if let Ok(ic) = id.default_input_config() {
                    let inch = ic.channels() as usize;
                    ins = inch as u32;
                    let icfg = cpal::StreamConfig { channels: ic.channels(), sample_rate: cpal::SampleRate(sr), buffer_size: match ic.buffer_size() { cpal::SupportedBufferSize::Range { min, max } if want >= *min && want <= *max => cpal::BufferSize::Fixed(want), _ => cpal::BufferSize::Default } };
                    let mut cap = InCap::new(sh.clone(), rings.clone());
                    let sh_i = sh.clone();
                    let mut conv: Vec<f32> = Vec::with_capacity(16384);
                    let ilat = move |info: &cpal::InputCallbackInfo, sh: &Shared| { let ts = info.timestamp(); if let Some(d) = ts.callback.duration_since(&ts.capture) { Shared::set_f(&sh.in_lat, d.as_secs_f32()); } };
                    let r = match ic.sample_format() {
                        cpal::SampleFormat::F32 => id.build_input_stream(&icfg, move |d: &[f32], info: &cpal::InputCallbackInfo| { ilat(info, &sh_i); cap.push(d, inch, None); }, err, None),
                        cpal::SampleFormat::I16 => id.build_input_stream(&icfg, move |d: &[i16], info: &cpal::InputCallbackInfo| { ilat(info, &sh_i); conv.clear(); conv.extend(d.iter().map(|&x| x as f32 / 32768.0)); cap.push(&conv, inch, None); }, err, None),
                        cpal::SampleFormat::I32 => id.build_input_stream(&icfg, move |d: &[i32], info: &cpal::InputCallbackInfo| { ilat(info, &sh_i); conv.clear(); conv.extend(d.iter().map(|&x| x as f32 / 2_147_483_648.0)); cap.push(&conv, inch, None); }, err, None),
                        _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
                    };
                    match r { Ok(s) => is_opt = Some(s), Err(e) => log::warn!("input: {e}") }
                }
            }
        }
        if let Err(e) = os.play() { let _ = res_tx.send(Err(format!("{e}"))); return; }
        if let Some(s) = &is_opt { let _ = s.play(); }
        let bsz = match buf { cpal::BufferSize::Fixed(n) => n, _ => 0 };
        let _ = res_tx.send(Ok(Info { sr, buffer: bsz, name: dev_name(&od), kind: if cfg!(windows) { "wasapi".into() } else { "aaudio".into() }, ins, outs: nch as u32, out_lat: 0.0, in_lat: 0.0 }));
        let _ = stop_rx.recv();
        drop(is_opt); drop(os);
    }).map_err(|e| format!("{e}"))?;
    let info = res_rx.recv().map_err(|_| "the engine stopped".to_string())??;
    Ok((info, stop_tx))
}

#[tauri::command]
pub fn eng_stop(state: State<EngineState>) {
    if let Some(r) = state.run.lock().unwrap().take() {
        if let Some(rec) = r.rec.lock().unwrap().take() { let _ = rec.close(); }
        r.pump_stop.store(true, Ordering::Relaxed);
        let _ = r.stop.send(());
    }
}

/// how the engine's clock and latency stand (the page also learns this from every block of input)
#[tauri::command]
pub fn eng_status(state: State<EngineState>) -> Option<serde_json::Value> {
    let g = state.run.lock().unwrap();
    g.as_ref().map(|r| serde_json::json!({"frame": r.sh.out_frames.load(Ordering::Relaxed), "sr": r.info.sr, "outLat": Shared::get_f(&r.sh.out_lat), "inLat": Shared::get_f(&r.sh.in_lat)}))
}

#[tauri::command]
pub fn eng_play(state: State<EngineState>, events: Vec<PlayEv>) {
    let mut g = state.run.lock().unwrap();
    let Some(r) = g.as_mut() else { return };
    let mut vs = Vec::with_capacity(events.len());
    for e in events {
        if let PlayEv::Wah { at, dur, top } = e { let _ = r.tx.send(Cmd::Wah(at, dur, top)); continue; }
        r.maker.make(e, &mut vs);
    }
    if !vs.is_empty() { let _ = r.tx.send(Cmd::Voices(vs)); }
}

#[tauri::command]
pub fn eng_params(state: State<EngineState>, p: Params) { if let Some(r) = state.run.lock().unwrap().as_ref() { let _ = r.tx.send(Cmd::Params(p)); } }
#[tauri::command]
pub fn eng_cut(state: State<EngineState>, at: f64) { if let Some(r) = state.run.lock().unwrap().as_ref() { let _ = r.tx.send(Cmd::Cut(at)); } }
#[tauri::command]
pub fn eng_stop_all(state: State<EngineState>) { if let Some(r) = state.run.lock().unwrap().as_ref() { let _ = r.tx.send(Cmd::StopAll); } }

/// the sound bank, for the reply's "My sound bank" sound: a JSON description, then the samples (32-bit float)
#[tauri::command]
pub fn eng_bank(state: State<EngineState>, request: Request) -> Result<(), String> {
    let InvokeBody::Raw(b) = request.body() else { return Err("expected bytes".into()) };
    if b.len() < 4 { if let Some(r) = state.run.lock().unwrap().as_mut() { r.maker.bank = None; } return Ok(()); }
    let hl = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
    let head: serde_json::Value = serde_json::from_slice(&b[4..4 + hl]).map_err(|e| format!("{e}"))?;
    let patch: Patch = serde_json::from_value(head["patch"].clone()).map_err(|e| format!("{e}"))?;
    let mut off = 4 + hl;
    let mut zones = vec![];
    for z in head["zones"].as_array().cloned().unwrap_or_default() {
        let n = z["n"].as_u64().unwrap_or(0) as usize;
        if off + n * 4 > b.len() { break; }
        let pcm: Vec<f32> = b[off..off + n * 4].chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
        off += n * 4;
        let peak = pcm.iter().fold(0f32, |a, &x| a.max(x.abs()));
        let rev: Vec<f32> = pcm.iter().rev().copied().collect();
        zones.push(Zone { midi: z["midi"].as_i64().unwrap_or(60) as i32, sr: z["sr"].as_f64().unwrap_or(48000.0), pcm, rev, peak });
    }
    if let Some(r) = state.run.lock().unwrap().as_mut() { r.maker.bank = Some(Arc::new(Bank { zones, patch })); }
    Ok(())
}

/// the looper's sounds: a JSON head ({id, sr}, or {id, drop: true} to forget one), then the samples (32-bit float, mono)
#[tauri::command]
pub fn eng_loop_buf(state: State<EngineState>, request: Request) -> Result<(), String> {
    let InvokeBody::Raw(b) = request.body() else { return Err("expected bytes".into()) };
    if b.len() < 4 { return Err("too short".into()); }
    let hl = u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
    if 4 + hl > b.len() { return Err("bad head".into()); }
    let head: serde_json::Value = serde_json::from_slice(&b[4..4 + hl]).map_err(|e| format!("{e}"))?;
    let id = head["id"].as_str().unwrap_or("").to_string();
    let mut g = state.run.lock().unwrap();
    let Some(r) = g.as_mut() else { return Ok(()) };
    if head["drop"].as_bool().unwrap_or(false) { r.maker.loops.remove(&id); return Ok(()); }
    let pcm: Vec<f32> = b[4 + hl..].chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let sr = head["sr"].as_f64().unwrap_or(48000.0).clamp(8000.0, 192000.0);
    r.maker.loops.insert(id, Arc::new((pcm, sr)));
    Ok(())
}
#[tauri::command]
pub fn eng_loop_cut(state: State<EngineState>, at: f64) { if let Some(r) = state.run.lock().unwrap().as_ref() { let _ = r.tx.send(Cmd::LoopCut(at)); } }

// ---------------------------------------------------------------- recordings

/// where recordings go at first: Music\Riff Trader (Windows), Music/Riff Trader (Android)
#[tauri::command]
pub fn rec_default_dir(app: AppHandle) -> String {
    #[cfg(target_os = "android")]
    { let _ = app; "/storage/emulated/0/Music/Riff Trader".into() }
    #[cfg(not(target_os = "android"))]
    { app.path().audio_dir().map(|p| p.join("Riff Trader")).unwrap_or_else(|_| PathBuf::from("Riff Trader")).to_string_lossy().into_owned() }
}

/// make the folder, or fall back to the app's own (a phone may not allow the shared Music folder)
fn rec_path(app: &AppHandle, dir: &str, name: &str) -> Result<PathBuf, String> {
    let mut d = if dir.is_empty() { PathBuf::from(rec_default_dir(app.clone())) } else { PathBuf::from(dir) };
    if std::fs::create_dir_all(&d).is_err() || std::fs::File::create(d.join(".riff-trader-test")).is_err() {
        d = app.path().app_data_dir().map_err(|e| format!("{e}"))?.join("Recordings");
        std::fs::create_dir_all(&d).map_err(|e| format!("{e}"))?;
    }
    let _ = std::fs::remove_file(d.join(".riff-trader-test"));
    let safe: String = name.chars().map(|c| if "\\/:*?\"<>|".contains(c) { '-' } else { c }).collect();
    Ok(d.join(safe))
}

#[derive(Default)]
pub struct FileRec { f: Mutex<Option<(std::fs::File, PathBuf, u32, u16, u64)>> }

/// recording through the page (Web Audio): open the file, then the page sends the samples as they come
#[tauri::command]
pub fn rec_open(app: AppHandle, st: State<FileRec>, dir: String, name: String, sr: u32, bits: u16) -> Result<String, String> {
    let p = rec_path(&app, &dir, &name)?;
    let mut f = std::fs::File::create(&p).map_err(|e| format!("{e}"))?;
    f.write_all(&wav_header(sr, bits, 0)).map_err(|e| format!("{e}"))?;
    let s = p.to_string_lossy().into_owned();
    *st.f.lock().unwrap() = Some((f, p, sr, bits, 0));
    Ok(s)
}
#[tauri::command]
pub fn rec_write(st: State<FileRec>, request: Request) -> Result<(), String> {
    let InvokeBody::Raw(b) = request.body() else { return Err("expected bytes".into()) };
    let mut g = st.f.lock().unwrap();
    let Some((f, _, _, _, n)) = g.as_mut() else { return Err("not recording".into()) };
    f.write_all(b).map_err(|e| format!("{e}"))?;
    *n += b.len() as u64;
    Ok(())
}
#[tauri::command]
pub fn rec_close(st: State<FileRec>) -> Result<String, String> {
    let Some((mut f, p, sr, bits, n)) = st.f.lock().unwrap().take() else { return Err("not recording".into()) };
    f.seek(SeekFrom::Start(0)).map_err(|e| format!("{e}"))?;
    f.write_all(&wav_header(sr, bits, n)).map_err(|e| format!("{e}"))?;
    Ok(p.to_string_lossy().into_owned())
}

/// recording inside the native engine (it has your input and its own sound on one clock)
#[tauri::command]
pub fn eng_rec_start(app: AppHandle, state: State<EngineState>, dir: String, name: String, bits: u16, split: bool, delay: f64) -> Result<String, String> {
    let g = state.run.lock().unwrap();
    let Some(r) = g.as_ref() else { return Err("the engine isn't running".into()) };
    let p = rec_path(&app, &dir, &name)?;
    let rec = Recorder::open(&p.to_string_lossy(), r.info.sr, bits, split, (delay.max(0.0) * r.info.sr as f64) as u64)?;
    *r.rec.lock().unwrap() = Some(rec);
    r.sh.recording.store(true, Ordering::Relaxed);
    Ok(p.to_string_lossy().into_owned())
}
#[tauri::command]
pub fn eng_rec_stop(state: State<EngineState>) -> Result<String, String> {
    let g = state.run.lock().unwrap();
    let Some(r) = g.as_ref() else { return Err("the engine isn't running".into()) };
    r.sh.recording.store(false, Ordering::Relaxed);
    std::thread::sleep(std::time::Duration::from_millis(60));   // let the last blocks through
    let rec = r.rec.lock().unwrap().take().ok_or("not recording")?;
    rec.close()
}

/// choose a folder (the desktop's own folder picker)
#[tauri::command]
pub async fn pick_folder(app: AppHandle, start: Option<String>) -> Option<String> {
    #[cfg(desktop)]
    {
        use tauri_plugin_dialog::DialogExt;
        let mut d = app.dialog().file().set_title("Where recordings go");
        if let Some(s) = start { d = d.set_directory(s); }
        d.blocking_pick_folder().map(|p| p.to_string())
    }
    #[cfg(not(desktop))]
    { let _ = (app, start); None }
}
