// ASIO on Windows, driven directly (no SDK needed to build): finds the drivers in the registry, opens one, and runs
// the engine in its buffer-switch callback, so input and output share one clock and the smallest buffers the
// interface allows. Only one ASIO driver can run at a time, and only one program can use most of them at once.
#![allow(non_snake_case, clippy::missing_safety_doc)]

use crate::engine::{Core, InCap};
use std::ffi::c_void;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::mpsc;
use windows_sys::core::GUID;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Com::{CLSIDFromString, CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::System::Registry::{RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ};

type AsioErr = i32;
const ASE_OK: i32 = 0;
const ASE_SUCCESS: i32 = 0x3f4847a0;

#[repr(C)]
struct IAsio { vtbl: *const IAsioVtbl }
#[repr(C)]
struct IAsioVtbl {
    query_interface: unsafe extern "system" fn(*mut IAsio, *const GUID, *mut *mut c_void) -> i32,
    add_ref: unsafe extern "system" fn(*mut IAsio) -> u32,
    release: unsafe extern "system" fn(*mut IAsio) -> u32,
    init: unsafe extern "system" fn(*mut IAsio, *mut c_void) -> i32,
    get_driver_name: unsafe extern "system" fn(*mut IAsio, *mut u8),
    get_driver_version: unsafe extern "system" fn(*mut IAsio) -> i32,
    get_error_message: unsafe extern "system" fn(*mut IAsio, *mut u8),
    start: unsafe extern "system" fn(*mut IAsio) -> AsioErr,
    stop: unsafe extern "system" fn(*mut IAsio) -> AsioErr,
    get_channels: unsafe extern "system" fn(*mut IAsio, *mut i32, *mut i32) -> AsioErr,
    get_latencies: unsafe extern "system" fn(*mut IAsio, *mut i32, *mut i32) -> AsioErr,
    get_buffer_size: unsafe extern "system" fn(*mut IAsio, *mut i32, *mut i32, *mut i32, *mut i32) -> AsioErr,
    can_sample_rate: unsafe extern "system" fn(*mut IAsio, f64) -> AsioErr,
    get_sample_rate: unsafe extern "system" fn(*mut IAsio, *mut f64) -> AsioErr,
    set_sample_rate: unsafe extern "system" fn(*mut IAsio, f64) -> AsioErr,
    get_clock_sources: unsafe extern "system" fn(*mut IAsio, *mut c_void, *mut i32) -> AsioErr,
    set_clock_source: unsafe extern "system" fn(*mut IAsio, i32) -> AsioErr,
    get_sample_position: unsafe extern "system" fn(*mut IAsio, *mut i64, *mut i64) -> AsioErr,
    get_channel_info: unsafe extern "system" fn(*mut IAsio, *mut ChannelInfo) -> AsioErr,
    create_buffers: unsafe extern "system" fn(*mut IAsio, *mut BufferInfo, i32, i32, *const Callbacks) -> AsioErr,
    dispose_buffers: unsafe extern "system" fn(*mut IAsio) -> AsioErr,
    control_panel: unsafe extern "system" fn(*mut IAsio) -> AsioErr,
    future: unsafe extern "system" fn(*mut IAsio, i32, *mut c_void) -> AsioErr,
    output_ready: unsafe extern "system" fn(*mut IAsio) -> AsioErr,
}
#[repr(C)]
struct ChannelInfo { channel: i32, is_input: i32, is_active: i32, group: i32, kind: i32, name: [u8; 32] }
#[repr(C)]
struct BufferInfo { is_input: i32, channel: i32, buffers: [*mut c_void; 2] }
#[repr(C)]
struct Callbacks {
    buffer_switch: unsafe extern "C" fn(i32, i32),
    sample_rate_changed: unsafe extern "C" fn(f64),
    message: unsafe extern "C" fn(i32, i32, *mut c_void, *mut f64) -> i32,
    buffer_switch_time_info: unsafe extern "C" fn(*mut c_void, i32, i32) -> *mut c_void,
}

// sample types
const INT16: i32 = 16; const INT24: i32 = 17; const INT32: i32 = 18; const FLOAT32: i32 = 19; const FLOAT64: i32 = 20;

struct Ctx {
    core: Core, incap: InCap, iasio: *mut IAsio, size: usize,
    ins: Vec<([*mut c_void; 2], i32)>, outs: Vec<([*mut c_void; 2], i32)>,
    tin: Vec<f32>, tout: Vec<f32>, ready: bool,
}
static CTX: AtomicPtr<Ctx> = AtomicPtr::new(std::ptr::null_mut());

unsafe fn read_sample(p: *const u8, i: usize, kind: i32) -> f32 { unsafe {
    match kind {
        INT16 => *(p as *const i16).add(i) as f32 / 32768.0,
        INT24 => { let b = p.add(i * 3); (((*b as i32) | ((*b.add(1) as i32) << 8) | ((*b.add(2) as i8 as i32) << 16)) as f32) / 8_388_608.0 }
        INT32 => *(p as *const i32).add(i) as f32 / 2_147_483_648.0,
        FLOAT32 => *(p as *const f32).add(i),
        FLOAT64 => *(p as *const f64).add(i) as f32,
        _ => 0.0,
    }
}}
unsafe fn write_sample(p: *mut u8, i: usize, kind: i32, v: f32) { unsafe {
    let v = v.clamp(-1.0, 1.0);
    match kind {
        INT16 => *(p as *mut i16).add(i) = (v * 32767.0) as i16,
        INT24 => { let x = (v * 8_388_607.0) as i32; let b = p.add(i * 3); *b = x as u8; *b.add(1) = (x >> 8) as u8; *b.add(2) = (x >> 16) as u8; }
        INT32 => *(p as *mut i32).add(i) = (v as f64 * 2_147_483_647.0) as i32,
        FLOAT32 => *(p as *mut f32).add(i) = v,
        FLOAT64 => *(p as *mut f64).add(i) = v as f64,
        _ => {}
    }
}}

unsafe extern "C" fn buffer_switch(index: i32, _direct: i32) { unsafe {
    let c = CTX.load(Ordering::Acquire);
    if c.is_null() { return; }
    let c = &mut *c;
    let (n, idx) = (c.size, (index & 1) as usize);
    let ni = c.ins.len().max(1);
    for (ch, (bufs, kind)) in c.ins.iter().enumerate() {
        let p = bufs[idx] as *const u8;
        for i in 0..n { c.tin[i * ni + ch] = read_sample(p, i, *kind); }
    }
    let frame = c.core.frame();
    if !c.ins.is_empty() { c.incap.push(&c.tin[..n * ni], ni, Some(frame)); }
    let no = c.outs.len().max(1);
    c.core.render(&mut c.tout[..n * no], no);
    for (ch, (bufs, kind)) in c.outs.iter().enumerate() {
        let p = bufs[idx] as *mut u8;
        for i in 0..n { write_sample(p, i, *kind, c.tout[i * no + ch]); }
    }
    if c.ready { ((*(*c.iasio).vtbl).output_ready)(c.iasio); }
}}
unsafe extern "C" fn buffer_switch_ti(params: *mut c_void, index: i32, direct: i32) -> *mut c_void { unsafe { buffer_switch(index, direct); params } }
unsafe extern "C" fn rate_changed(_r: f64) {}
unsafe extern "C" fn message(selector: i32, value: i32, _m: *mut c_void, _o: *mut f64) -> i32 {
    match selector {
        1 => matches!(value, 1 | 2 | 6) as i32, // selector supported: engine version, latencies changed
        2 => 2,                                  // engine version
        6 => 1,                                  // latencies changed: fine
        _ => 0,
    }
}
static CALLBACKS: Callbacks = Callbacks { buffer_switch, sample_rate_changed: rate_changed, message, buffer_switch_time_info: buffer_switch_ti };

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() }

/// the ASIO drivers installed: (name, CLSID)
pub fn drivers() -> Vec<(String, String)> {
    let mut out = vec![];
    unsafe {
        let mut root: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, wide("SOFTWARE\\ASIO").as_ptr(), 0, KEY_READ, &mut root) != ERROR_SUCCESS { return out; }
        let mut i = 0;
        loop {
            let mut name = [0u16; 256];
            let mut len = name.len() as u32;
            if RegEnumKeyExW(root, i, name.as_mut_ptr(), &mut len, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) != ERROR_SUCCESS { break; }
            i += 1;
            let n = String::from_utf16_lossy(&name[..len as usize]);
            let mut k: HKEY = std::ptr::null_mut();
            if RegOpenKeyExW(root, name.as_ptr(), 0, KEY_READ, &mut k) == ERROR_SUCCESS {
                let mut buf = [0u16; 128];
                let mut sz = (buf.len() * 2) as u32;
                if RegQueryValueExW(k, wide("CLSID").as_ptr(), std::ptr::null(), std::ptr::null_mut(), buf.as_mut_ptr() as *mut u8, &mut sz) == ERROR_SUCCESS {
                    let s = String::from_utf16_lossy(&buf[..(sz as usize / 2)]).trim_end_matches('\0').to_string();
                    out.push((n, s));
                }
                RegCloseKey(k);
            }
        }
        RegCloseKey(root);
    }
    out
}

pub struct Opened { pub sr: u32, pub buffer: u32, pub ins: u32, pub outs: u32, pub in_lat: f32, pub out_lat: f32 }

/// open the driver and run the engine in it, on a thread of its own; returns once it's running (or has failed).
/// `make` builds the engine's core once the sample rate is known. Send () on the returned channel to stop it.
pub fn run(name: String, want_buf: u32, make: Box<dyn FnOnce(f64) -> (Core, InCap) + Send>) -> Result<(Opened, mpsc::Sender<()>), String> {
    let clsid = drivers().into_iter().find(|d| d.0 == name).map(|d| d.1).ok_or(format!("No ASIO driver called {name}"))?;
    let (res_tx, res_rx) = mpsc::channel::<Result<Opened, String>>();
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    std::thread::Builder::new().name("asio".into()).spawn(move || unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let fail = |e: String| { let _ = res_tx.send(Err(e)); };
        let mut id: GUID = std::mem::zeroed();
        if CLSIDFromString(wide(&clsid).as_ptr(), &mut id) != 0 { fail("bad driver id".into()); CoUninitialize(); return; }
        let mut p: *mut c_void = std::ptr::null_mut();
        if CoCreateInstance(&id, std::ptr::null_mut(), CLSCTX_INPROC_SERVER, &id, &mut p) != 0 || p.is_null() { fail(format!("Couldn't open {name}")); CoUninitialize(); return; }
        let a = p as *mut IAsio;
        let v = &*(*a).vtbl;
        if (v.init)(a, std::ptr::null_mut()) == 0 {
            let mut msg = [0u8; 128]; (v.get_error_message)(a, msg.as_mut_ptr());
            let m = String::from_utf8_lossy(&msg).trim_end_matches('\0').to_string();
            fail(format!("{name} wouldn't start{}", if m.is_empty() { String::new() } else { format!(": {m}") }));
            (v.release)(a); CoUninitialize(); return;
        }
        let (mut ni, mut no) = (0, 0); (v.get_channels)(a, &mut ni, &mut no);
        let (mut mn, mut mx, mut pref, mut gran) = (0, 0, 0, 0); (v.get_buffer_size)(a, &mut mn, &mut mx, &mut pref, &mut gran);
        let mut size = pref;
        let w = want_buf as i32;
        if w > 0 && w >= mn && w <= mx && (gran <= 0 || gran == -1 && (w & (w - 1)) == 0 || gran > 0 && (w - mn) % gran == 0) { size = w; }
        let mut sr = 0f64; (v.get_sample_rate)(a, &mut sr);
        if sr <= 0.0 { sr = 48000.0; (v.set_sample_rate)(a, sr); }
        let nin = ni.clamp(0, 2) as usize;
        let nout = no.clamp(0, 4) as usize;
        let mut infos: Vec<BufferInfo> = (0..nin).map(|c| BufferInfo { is_input: 1, channel: c as i32, buffers: [std::ptr::null_mut(); 2] })
            .chain((0..nout).map(|c| BufferInfo { is_input: 0, channel: c as i32, buffers: [std::ptr::null_mut(); 2] })).collect();
        let kinds: Vec<i32> = infos.iter().map(|b| { let mut ci = ChannelInfo { channel: b.channel, is_input: b.is_input, is_active: 0, group: 0, kind: 0, name: [0; 32] }; (v.get_channel_info)(a, &mut ci); ci.kind }).collect();
        if (v.create_buffers)(a, infos.as_mut_ptr(), infos.len() as i32, size, &CALLBACKS) != ASE_OK {
            fail(format!("{name} couldn't make buffers of {size} samples")); (v.release)(a); CoUninitialize(); return;
        }
        let (mut il, mut ol) = (0, 0); (v.get_latencies)(a, &mut il, &mut ol);
        let ready = (v.output_ready)(a) == ASE_OK;
        let (core, incap) = make(sr);
        let n = size as usize;
        let ctx = Box::new(Ctx {
            core, incap, iasio: a, size: n,
            ins: (0..nin).map(|i| (infos[i].buffers, kinds[i])).collect(),
            outs: (0..nout).map(|i| (infos[nin + i].buffers, kinds[nin + i])).collect(),
            tin: vec![0.0; n * nin.max(1)], tout: vec![0.0; n * nout.max(1)], ready,
        });
        CTX.store(Box::into_raw(ctx), Ordering::Release);
        let st = (v.start)(a);
        if st != ASE_OK && st != ASE_SUCCESS {
            let c = CTX.swap(std::ptr::null_mut(), Ordering::AcqRel); drop(Box::from_raw(c));
            (v.dispose_buffers)(a); (v.release)(a); CoUninitialize();
            fail(format!("{name} wouldn't run")); return;
        }
        let _ = res_tx.send(Ok(Opened { sr: sr as u32, buffer: size as u32, ins: ni as u32, outs: no as u32, in_lat: il as f32 / sr as f32, out_lat: ol as f32 / sr as f32 }));
        // wait to be stopped (the driver calls back on its own thread)
        let _ = stop_rx.recv();
        (v.stop)(a);
        let c = CTX.swap(std::ptr::null_mut(), Ordering::AcqRel);
        (v.dispose_buffers)(a);
        (v.release)(a);
        if !c.is_null() { drop(Box::from_raw(c)); }
        CoUninitialize();
    }).map_err(|e| format!("{e}"))?;
    let opened = res_rx.recv().map_err(|_| "the ASIO thread stopped".to_string())??;
    Ok((opened, stop_tx))
}

/// open the driver's own settings window
pub fn control_panel(name: &str) -> Result<(), String> {
    let clsid = drivers().into_iter().find(|d| d.0 == name).map(|d| d.1).ok_or("no such driver")?;
    std::thread::spawn(move || unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32);
        let mut id: GUID = std::mem::zeroed();
        let mut p: *mut c_void = std::ptr::null_mut();
        if CLSIDFromString(wide(&clsid).as_ptr(), &mut id) == 0 && CoCreateInstance(&id, std::ptr::null_mut(), CLSCTX_INPROC_SERVER, &id, &mut p) == 0 && !p.is_null() {
            let a = p as *mut IAsio; let v = &*(*a).vtbl;
            if (v.init)(a, std::ptr::null_mut()) != 0 { (v.control_panel)(a); }
            (v.release)(a);
        }
        CoUninitialize();
    });
    Ok(())
}
