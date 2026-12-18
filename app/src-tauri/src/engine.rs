// The native audio engine (the installed app): plays the reply, the click and the drums, and hears your instrument,
// straight through the audio device with small buffers (ASIO or WASAPI on Windows, AAudio on Android), all on one
// sample clock. The page still decides everything; it sends notes with the time they're due, and gets your playing
// back stamped with the same clock, so the listening and timing work as they do in the browser, only with less delay.

use crate::dsp::*;
use serde::{Deserialize, Serialize};
use std::cell::UnsafeCell;
use std::collections::{HashMap, VecDeque};
use std::io::{Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use tauri::ipc::{Channel, InvokeResponseBody};

pub const MAXB: usize = 512;

// ---------------------------------------------------------------- shared state between the audio threads and the rest

pub struct Shared {
    pub out_frames: AtomicU64,
    pub sr: AtomicU32,
    pub out_lat: AtomicU32, // seconds, f32 bits
    pub in_lat: AtomicU32,
    pub demo_in: AtomicBool,
    pub in_ch: AtomicU32, // 0 both, 1, 2
    pub recording: AtomicBool,
    pub rec_beat: AtomicBool,
    pub xruns: AtomicU32,
}
impl Shared {
    fn new() -> Self {
        Shared {
            out_frames: AtomicU64::new(0), sr: AtomicU32::new(48000), out_lat: AtomicU32::new(0), in_lat: AtomicU32::new(0),
            demo_in: AtomicBool::new(false), in_ch: AtomicU32::new(0), recording: AtomicBool::new(false), rec_beat: AtomicBool::new(true),
            xruns: AtomicU32::new(0),
        }
    }
    pub fn set_f(a: &AtomicU32, v: f32) { a.store(v.to_bits(), Ordering::Relaxed); }
    pub fn get_f(a: &AtomicU32) -> f32 { f32::from_bits(a.load(Ordering::Relaxed)) }
}

/// a block of samples passed from an audio thread, stamped with the engine frame its first sample belongs to
#[derive(Clone, Copy)]
pub struct Block { pub frame: u64, pub n: u32, pub pk: [f32; 2], pub data: [f32; MAXB * 2] }
impl Block { pub fn empty() -> Self { Block { frame: 0, n: 0, pk: [0.0; 2], data: [0.0; MAXB * 2] } } }

/// a fixed-size single-producer, single-consumer queue that never allocates (safe to use from an audio callback)
pub struct Spsc<T: Copy> { buf: UnsafeCell<Vec<T>>, cap: usize, head: AtomicUsize, tail: AtomicUsize }
unsafe impl<T: Copy + Send> Sync for Spsc<T> {}
impl<T: Copy> Spsc<T> {
    pub fn new(n: usize, fill: T) -> Self { Spsc { buf: UnsafeCell::new(vec![fill; n]), cap: n, head: AtomicUsize::new(0), tail: AtomicUsize::new(0) } }
    pub fn push(&self, v: &T) -> bool {
        let n = self.cap;
        let t = self.tail.load(Ordering::Relaxed);
        let nt = (t + 1) % n;
        if nt == self.head.load(Ordering::Acquire) { return false; }
        unsafe { (&mut *self.buf.get())[t] = *v; }
        self.tail.store(nt, Ordering::Release);
        true
    }
    pub fn pop(&self) -> Option<T> {
        let n = self.cap;
        let h = self.head.load(Ordering::Relaxed);
        if h == self.tail.load(Ordering::Acquire) { return None; }
        let v = unsafe { (&*self.buf.get())[h] };
        self.head.store((h + 1) % n, Ordering::Release);
        Some(v)
    }
}

pub struct Rings { pub mic: Spsc<Block>, pub demo: Spsc<Block>, pub app: Spsc<Block> }

// ---------------------------------------------------------------- what the page sends

#[derive(Deserialize, Clone, Default, Debug)]
pub struct Ex { pub bend: Option<String>, pub cents: Option<f32>, pub vib: Option<f32> }

#[derive(Deserialize, Debug)]
#[serde(tag = "k")]
pub enum PlayEv {
    #[serde(rename = "voice")]
    Voice { at: f64, dur: f64, midi: i32, v: f32, voice: String, ex: Option<Ex>, #[serde(default)] demo: bool, #[serde(default)] cut: bool },
    #[serde(rename = "click")]
    Click { at: f64, freq: f32, vel: f32 },
    #[serde(rename = "drum")]
    Drum { at: f64, kind: String, vel: f32 },
    #[serde(rename = "wah")]
    Wah { at: f64, dur: f64, top: f32 },
    /// a stretch of a loop (the looper): `from` seconds into it, for `dur` seconds of playing, at speed `rate`
    #[serde(rename = "loop")]
    Loop { at: f64, id: String, from: f64, dur: f64, rate: f64 },
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Params {
    pub click: f32, pub reply: f32, pub wah_dry: f32, pub wah_wet: f32, pub trem_depth: f32, pub trem_rate: f32,
    pub route: String, pub in_ch: String, pub demo_in: bool, pub rec_beat: bool,
    #[serde(default = "one")] pub loops: f32,
}
fn one() -> f32 { 1.0 }
impl Default for Params {
    fn default() -> Self {
        Params { click: 0.4, reply: 0.8, wah_dry: 1.0, wah_wet: 0.0, trem_depth: 0.0, trem_rate: 6.0, route: "mix".into(), in_ch: "both".into(), demo_in: false, rec_beat: true, loops: 1.0 }
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Patch {
    pub attack: f32, pub release: f32, pub start: f32, pub cutoff: f32, pub res: f32, pub fenv: f32, pub lfo_rate: f32, pub lfo_depth: f32,
    pub lfo_to: String, pub drive: f32, pub sub: f32, pub spread: f32, pub octave: f32, pub reverse: bool, pub r#loop: bool,
}
pub struct Zone { pub midi: i32, pub sr: f64, pub pcm: Vec<f32>, pub rev: Vec<f32>, pub peak: f32 }
pub struct Bank { pub zones: Vec<Zone>, pub patch: Patch }

// ---------------------------------------------------------------- voices

#[derive(Clone, Copy, PartialEq)]
pub enum Bus { Reply, Demo, Click, Loop }

struct Expr { bend: Option<Param>, vib: Option<(Param, Osc)> }
impl Expr {
    fn new(ex: &Option<Ex>, t: f64, end: f64) -> Self {
        let mut e = Expr { bend: None, vib: None };
        if let Some(x) = ex {
            if let (Some(b), Some(c)) = (&x.bend, x.cents) {
                let mut p = Param::new(0.0);
                if b == "scoop" { p.set(t, c).lin(t + 0.09, 0.0); } else { p.set(t, 0.0).set(t + (end - t) * 0.35, 0.0).lin(t + (end - t) * 0.75, c); }
                e.bend = Some(p);
            }
            if let Some(v) = x.vib { if v > 0.0 { let mut p = Param::new(0.0); p.set(t, 0.0).lin(t + 0.3, v); e.vib = Some((p, Osc::new(Wave::Sine))); } }
        }
        e
    }
    #[inline]
    fn cents(&mut self, t: f64, sr: f64) -> f32 {
        let mut c = 0.0;
        if let Some(b) = &mut self.bend { c += b.at(t); }
        if let Some((d, o)) = &mut self.vib { c += d.at(t) * o.run(5.6, sr); }
        c
    }
}
#[inline]
fn cents(c: f32) -> f64 { 2f64.powf(c as f64 / 1200.0) }

enum Kind {
    Pluck { buf: Arc<(Vec<f32>, f64)>, pos: f64, lp: Biquad, lpf: f32, g: Param, ex: Expr },
    Keys { car: Osc, md: Osc, f: f64, mg: Param, g: Param, ex: Expr },
    Vibes { a: Osc, b: Osc, tr: Osc, f: f64, g: Param, ex: Expr },
    Synth { o1: Osc, o2: Osc, f: f64, lp: Biquad, lpf: Param, g: Param, ex: Expr },
    Bank { bank: Arc<Bank>, z: usize, srcs: Vec<(f64, f64, f32)>, pos: Vec<f64>, lp: Biquad, lpf: Param, q: f32, amp: Param, lfo: Option<(Osc, f64, u8, f32)>, fc: f32, ex: Expr },
    Tone { osc: Osc, f: Param, g: Param },
    Noise { rng: Rng, flt: Biquad, g: Param },
    // a loop's samples, read at `step` frames per output frame, with short fades at its start and its (cut) end
    Sample { buf: Arc<(Vec<f32>, f64)>, pos: f64, step: f64 },
}

pub struct Voice { start: f64, stop: f64, bus: Bus, cut: bool, kind: Kind }

impl Voice {
    #[inline]
    fn tick(&mut self, t: f64, sr: f64) -> f32 {
        let srf = sr as f32;
        let (start, stop) = (self.start, self.stop);
        match &mut self.kind {
            Kind::Pluck { buf, pos, lp, lpf, g, ex } => {
                let c = ex.cents(t, sr);
                let y = read_lin(&buf.0, *pos);
                *pos += buf.1 * cents(c);
                lp.set(*lpf, 1.0, srf);
                lp.run(y) * g.at(t)
            }
            Kind::Keys { car, md, f, mg, g, ex } => {
                let k = cents(ex.cents(t, sr));
                let m = md.run(*f * k, sr) * mg.at(t);
                car.run(*f * k + m as f64, sr) * g.at(t)
            }
            Kind::Vibes { a, b, tr, f, g, ex } => {
                let k = cents(ex.cents(t, sr));
                let y = a.run(*f * k, sr) + b.run(*f * 4.0 * k, sr) * 0.18;
                y * g.at(t) * (0.75 + 0.25 * tr.run(5.2, sr))
            }
            Kind::Synth { o1, o2, f, lp, lpf, g, ex } => {
                let k = cents(ex.cents(t, sr));
                let y = o1.run(*f * k * cents(-7.0), sr) + o2.run(*f * k * cents(7.0), sr);
                lp.set(lpf.at(t), 7.0, srf);
                lp.run(y) * g.at(t)
            }
            Kind::Bank { bank, z, srcs, pos, lp, lpf, q, amp, lfo, fc, ex } => {
                let zone = &bank.zones[*z];
                let p = &bank.patch;
                let buf = if p.reverse { &zone.rev } else { &zone.pcm };
                let mut lfov = 0.0f32;
                if let Some((o, rate, _, _)) = lfo { lfov = o.run(*rate, sr); }
                let (to, d) = lfo.as_ref().map(|l| (l.2, l.3)).unwrap_or((0, 0.0));
                let mut c = ex.cents(t, sr);
                if to == 0 { c += 60.0 * d * lfov; }
                let len = buf.len() as f64;
                let looped = p.r#loop && len / zone.sr > 0.3;
                let (ls, le) = (len * 0.35, len * 0.85);
                let mut s = 0.0;
                for (i, (rate, dc, gain)) in srcs.iter().enumerate() {
                    s += read_lin(buf, pos[i]) * *gain;
                    pos[i] += rate * cents(c + *dc as f32);
                    if looped && pos[i] >= le { pos[i] -= le - ls; }
                }
                if p.drive > 0.0 { s = drive(s, p.drive); }
                let mut f = lpf.at(t);
                if to == 1 { f = (f + *fc * 0.8 * d * lfov).max(20.0); }
                lp.set(f, *q, srf);
                let mut y = lp.run(s) * amp.at(t);
                if to == 2 { y *= 1.0 + 0.5 * d * lfov; }
                y
            }
            Kind::Tone { osc, f, g } => { let fr = f.at(t) as f64; osc.run(fr, sr) * g.at(t) }
            Kind::Noise { rng, flt, g } => flt.run(rng.next()) * g.at(t),
            Kind::Sample { buf, pos, step } => {
                let y = read_lin(&buf.0, *pos);
                *pos += *step;
                let env = ((t - start) / 0.002).min((stop - t) / 0.004).clamp(0.0, 1.0) as f32;
                y * env
            }
        }
    }
}

/// makes voices (on the page's side of the engine, so the audio thread never allocates)
pub struct Maker { pub sr: f64, ks: HashMap<i32, Arc<(Vec<f32>, f64)>>, rng: Rng, pub bank: Option<Arc<Bank>>, pub loops: HashMap<String, Arc<(Vec<f32>, f64)>> }
impl Maker {
    pub fn new(sr: f64) -> Self { Maker { sr, ks: HashMap::new(), rng: Rng(0x9e3779b97f4a7c15), bank: None, loops: HashMap::new() } }
    fn noise(&mut self, t: f64, dur: f64, vel: f32, kind: FType, freq: f32, q: f32) -> Voice {
        let mut flt = Biquad::new(kind); flt.set(freq, q, self.sr as f32);
        let mut g = Param::new(0.0); g.set(t, vel).exp(t + dur, 0.001);
        self.rng.next();
        Voice { start: t, stop: t + dur + 0.02, bus: Bus::Click, cut: false, kind: Kind::Noise { rng: Rng(self.rng.0 | 1), flt, g } }
    }
    fn tone(t: f64, stop: f64, wave: Wave, f: Param, g: Param) -> Voice { Voice { start: t, stop, bus: Bus::Click, cut: false, kind: Kind::Tone { osc: Osc::new(wave), f, g } } }
    pub fn make(&mut self, ev: PlayEv, out: &mut Vec<Voice>) {
        let sr = self.sr;
        match ev {
            PlayEv::Click { at: t, freq, vel } => {
                let mut f = Param::new(freq); f.set(t, freq);
                let mut g = Param::new(0.0); g.set(t, 0.0).lin(t + 0.001, vel).exp(t + 0.045, 0.0005);
                out.push(Self::tone(t, t + 0.06, Wave::Tri, f, g));
            }
            PlayEv::Drum { at: t, kind, vel } => match kind.as_str() {
                "kick" => {
                    let mut f = Param::new(155.0); f.set(t, 155.0).exp(t + 0.11, 44.0);
                    let mut g = Param::new(0.0); g.set(t, 0.0001).lin(t + 0.003, 1.1 * vel).exp(t + 0.55, 0.001);
                    out.push(Self::tone(t, t + 0.6, Wave::Sine, f, g));
                }
                "snare" => {
                    let mut f = Param::new(190.0); f.set(t, 190.0).exp(t + 0.08, 150.0);
                    let mut g = Param::new(0.0); g.set(t, 0.5 * vel).exp(t + 0.12, 0.001);
                    out.push(Self::tone(t, t + 0.15, Wave::Tri, f, g));
                    out.push(self.noise(t, 0.17, 0.55 * vel, FType::High, 1500.0, 1.0));
                }
                "clap" => for (i, d) in [0.0, 0.011, 0.023].iter().enumerate() {
                    out.push(self.noise(t + d, if i == 2 { 0.16 } else { 0.03 }, 0.5 * vel, FType::Band, 1150.0, 1.4));
                },
                "hat" => out.push(self.noise(t, 0.045, 0.32 * vel, FType::High, 7500.0, 1.0)),
                "ohat" => out.push(self.noise(t, 0.3, 0.28 * vel, FType::High, 7000.0, 1.0)),
                "ride" => { out.push(self.noise(t, 0.4, 0.16 * vel, FType::High, 5200.0, 1.0)); out.push(self.noise(t, 0.12, 0.12 * vel, FType::Band, 3200.0, 3.0)); }
                _ => {}
            },
            PlayEv::Voice { at: t, dur, midi, v, voice, ex, demo, cut } => {
                let f = 440.0 * 2f64.powf((midi as f64 - 69.0) / 12.0);
                let bus = if demo { Bus::Demo } else { Bus::Reply };
                let name = if voice == "bank" && self.bank.as_ref().map(|b| b.zones.is_empty()).unwrap_or(true) { "pluck".to_string() } else { voice };
                let vc = match name.as_str() {
                    "keys" => {
                        let end = t + dur.max(0.15);
                        let mut mg = Param::new(0.0); mg.set(t, (f * (1.2 + 1.8 * v as f64)) as f32).target(t, (f * 0.12) as f32, 0.25);
                        let mut g = Param::new(0.0); g.set(t, 0.0).lin(t + 0.004, 0.42 * v).target(t + 0.004, 0.14 * v, 0.45).target(end, 0.0, 0.09);
                        Voice { start: t, stop: end + 0.6, bus, cut, kind: Kind::Keys { car: Osc::new(Wave::Sine), md: Osc::new(Wave::Sine), f, mg, g, ex: Expr::new(&ex, t, end) } }
                    }
                    "vibes" => {
                        let end = t + dur.max(0.4);
                        let mut g = Param::new(0.0); g.set(t, 0.0).lin(t + 0.003, 0.5 * v).target(t + 0.003, 0.0, 0.7).target(end, 0.0, 0.12);
                        Voice { start: t, stop: end + 0.8, bus, cut, kind: Kind::Vibes { a: Osc::new(Wave::Sine), b: Osc::new(Wave::Sine), tr: Osc::new(Wave::Sine), f, g, ex: Expr::new(&ex, t, end) } }
                    }
                    "synth" => {
                        let end = t + dur.max(0.1);
                        let mut lpf = Param::new(0.0); lpf.set(t, 400.0 + 3200.0 * v).target(t, 700.0, 0.18);
                        let mut g = Param::new(0.0); g.set(t, 0.0).lin(t + 0.008, 0.16 * v).target(t + 0.01, 0.11 * v, 0.2).target(end, 0.0, 0.06);
                        Voice { start: t, stop: end + 0.4, bus, cut, kind: Kind::Synth { o1: Osc::new(Wave::Saw), o2: Osc::new(Wave::Saw), f, lp: Biquad::new(FType::Low), lpf, g, ex: Expr::new(&ex, t, end) } }
                    }
                    "bank" => {
                        let bank = self.bank.clone().unwrap();
                        let p = bank.patch.clone();
                        let want = midi as f64 + 12.0 * p.octave as f64;
                        let mut zi = 0; let mut bd = f64::MAX;
                        for (i, z) in bank.zones.iter().enumerate() { let d = (z.midi as f64 - want).abs(); if d < bd { bd = d; zi = i; } }
                        let z = &bank.zones[zi];
                        let end = t + dur.max(0.06);
                        let rel = (p.release / 1000.0).max(0.01); let atk = (p.attack / 1000.0).max(0.001);
                        let fc = 80.0 * (18000.0f32 / 80.0).powf(p.cutoff / 100.0);
                        let mut lpf = Param::new(fc);
                        if p.fenv > 0.0 { lpf.set(t, (fc * (1.0 + p.fenv / 12.0)).min(20000.0)).target(t, fc, 0.12); } else { lpf.set(t, fc); }
                        let lvl = v * (0.7 / if z.peak > 0.0 { z.peak } else { 0.7 }).min(4.0);
                        let mut amp = Param::new(0.0); amp.set(t, 0.0).lin(t + atk as f64, lvl).set(end, lvl).target(end, 0.0, rel / 3.0);
                        let base = z.sr / sr;
                        let mut srcs = vec![];
                        let doubled = p.spread > 0.0;
                        let r = |semis: f64| 2f64.powf((want - z.midi as f64 + semis) / 12.0) * base;
                        srcs.push((r(0.0), if doubled { -p.spread as f64 / 2.0 } else { 0.0 }, if doubled { 0.6 } else { 1.0 }));
                        if doubled { srcs.push((r(0.0), p.spread as f64 / 2.0, 0.6)); }
                        if p.sub > 0.0 { srcs.push((r(-12.0), 0.0, p.sub / 100.0)); }
                        let dur_s = z.pcm.len() as f64 / z.sr;
                        let off = (dur_s * 0.9).min(p.start as f64 / 100.0 * dur_s) * z.sr;
                        let pos = vec![off; srcs.len()];
                        let lfo = if p.lfo_depth > 0.0 {
                            let rate = 0.2 + 12.0 * (p.lfo_rate as f64 / 100.0).powi(2);
                            Some((Osc::new(Wave::Sine), rate, match p.lfo_to.as_str() { "filter" => 1, "volume" => 2, _ => 0 }, p.lfo_depth / 100.0))
                        } else { None };
                        let srcs = srcs.into_iter().map(|(a, b, c)| (a, b, c as f32)).collect();
                        Voice { start: t, stop: end + rel as f64 * 2.0 + 0.1, bus, cut, kind: Kind::Bank { bank, z: zi, srcs, pos, lp: Biquad::new(FType::Low), lpf, q: 0.5 + p.res / 6.0, amp, lfo, fc, ex: Expr::new(&ex, t, end) } }
                    }
                    _ => {
                        let buf = match self.ks.get(&midi) { Some(b) => b.clone(), None => { let b = Arc::new(ks_buffer(midi, sr, &mut self.rng)); self.ks.insert(midi, b.clone()); b } };
                        let end = t + dur.max(0.12);
                        let mut g = Param::new(0.0); g.set(t, 0.95 * v).set(end, 0.95 * v).exp(end + if demo { 0.07 } else { 0.22 }, 0.001);
                        Voice { start: t, stop: end + 0.3, bus, cut, kind: Kind::Pluck { buf, pos: 0.0, lp: Biquad::new(FType::Low), lpf: 1400.0 + 5200.0 * v, g, ex: Expr::new(&ex, t, end) } }
                    }
                };
                out.push(vc);
            }
            PlayEv::Wah { .. } => {}
            PlayEv::Loop { at, id, from, dur, rate } => {
                let Some(buf) = self.loops.get(&id).cloned() else { return };
                if dur <= 0.0 || !(rate > 0.0) { return; }
                let step = rate * buf.1 / sr;
                out.push(Voice { start: at, stop: at + dur, bus: Bus::Loop, cut: false, kind: Kind::Sample { pos: from.max(0.0) * buf.1, step, buf } });
            }
        }
    }
}

// ---------------------------------------------------------------- the audio thread's side

pub enum Cmd { Voices(Vec<Voice>), Wah(f64, f64, f32), Params(Params), Cut(f64), StopAll, LoopCut(f64) }

pub struct Core {
    pub sr: f64,
    sh: Arc<Shared>,
    rings: Arc<Rings>,
    rx: mpsc::Receiver<Cmd>,
    voices: Vec<Voice>,
    p: Params,
    wah: Param, wahf: Biquad, trem: Osc, verb: Reverb,
    reply: Vec<f32>, demo: Vec<f32>, click: Vec<f32>, lp: Vec<f32>,
    frame: u64,
    blk: Block,
}

impl Core {
    pub fn new(sr: f64, sh: Arc<Shared>, rings: Arc<Rings>, rx: mpsc::Receiver<Cmd>) -> Self {
        let mut wah = Param::new(900.0); wah.reserve(512);
        Core {
            sr, sh, rings, rx, voices: Vec::with_capacity(512), p: Params::default(),
            wah, wahf: Biquad::new(FType::Band), trem: Osc::new(Wave::Sine), verb: Reverb::new(sr),
            reply: vec![0.0; 8192], demo: vec![0.0; 8192], click: vec![0.0; 8192], lp: vec![0.0; 8192], frame: 0, blk: Block::empty(),
        }
    }
    fn commands(&mut self) {
        while let Ok(c) = self.rx.try_recv() {
            match c {
                Cmd::Voices(vs) => { for v in vs { if self.voices.len() < self.voices.capacity() { self.voices.push(v); } } }
                Cmd::Wah(t, dur, top) => { self.wah.cancel(t); self.wah.set(t, 380.0).target(t + 0.01, top, (dur * 0.3).max(0.05) as f32); self.wah.compact(); }
                Cmd::Params(p) => {
                    self.sh.demo_in.store(p.demo_in, Ordering::Relaxed);
                    self.sh.in_ch.store(match p.in_ch.as_str() { "1" => 1, "2" => 2, _ => 0 }, Ordering::Relaxed);
                    self.sh.rec_beat.store(p.rec_beat, Ordering::Relaxed);
                    self.p = p;
                }
                Cmd::Cut(t) => self.voices.retain(|v| !(v.cut && v.start >= t - 0.002)),
                Cmd::StopAll => self.voices.clear(),
                // the looper stops at t: loops that start later go, ones playing fade out over 5 ms from t
                Cmd::LoopCut(t) => {
                    self.voices.retain_mut(|v| {
                        if v.bus != Bus::Loop { return true; }
                        if v.start >= t { return false; }
                        if v.stop > t + 0.005 { v.stop = t + 0.005; }
                        true
                    });
                }
            }
        }
    }
    /// render `frames` frames into `out` (interleaved, `nch` channels)
    pub fn render(&mut self, out: &mut [f32], nch: usize) {
        self.commands();
        let frames = out.len() / nch.max(1);
        let sr = self.sr;
        let mut done = 0;
        while done < frames {
            let n = (frames - done).min(4096);
            self.render_block(&mut out[done * nch..(done + n) * nch], nch, n);
            done += n;
        }
        let _ = sr;
    }
    fn render_block(&mut self, out: &mut [f32], nch: usize, frames: usize) {
        let sr = self.sr;
        let f0 = self.frame;
        for b in [&mut self.reply, &mut self.demo, &mut self.click, &mut self.lp] { b[..frames].iter_mut().for_each(|x| *x = 0.0); }
        let (reply, demo, click, lp) = (&mut self.reply, &mut self.demo, &mut self.click, &mut self.lp);
        self.voices.retain_mut(|v| {
            let s0 = ((v.start * sr).ceil() as i64 - f0 as i64).max(0) as usize;
            if s0 >= frames { return true; }
            let bus = match v.bus { Bus::Reply => &mut *reply, Bus::Demo => &mut *demo, Bus::Click => &mut *click, Bus::Loop => &mut *lp };
            for n in s0..frames {
                let t = (f0 + n as u64) as f64 / sr;
                if t >= v.stop { return false; }
                bus[n] += v.tick(t, sr);
            }
            true
        });
        let p = &self.p;
        let srf = sr as f32;
        let two = nch >= 2;
        let four = nch >= 4;
        let recording = self.sh.recording.load(Ordering::Relaxed);
        let demo_in = self.sh.demo_in.load(Ordering::Relaxed);
        let beat = self.sh.rec_beat.load(Ordering::Relaxed);
        let mut bi = 0usize;
        let mut di = 0usize;
        let mut dblk = Block::empty();
        for n in 0..frames {
            let t = (f0 + n as u64) as f64 / sr;
            // the reply: wah, tremolo, volume, then the room
            let x = reply[n];
            self.wahf.set(self.wah.at(t), 5.0, srf);
            let w = x * p.wah_dry + self.wahf.run(x) * p.wah_wet;
            let tr = 1.0 - p.trem_depth + p.trem_depth * self.trem.run(p.trem_rate as f64, sr);
            let r = w * tr * p.reply;
            let (vl, vr) = self.verb.run(r);
            let (al, ar) = (r + vl * 0.55, r + vr * 0.55);
            let lv = lp[n] * p.loops;
            let dm = demo[n] * 0.9 + lv;
            let ck = click[n] * p.click;
            let o = &mut out[n * nch..(n + 1) * nch];
            o.iter_mut().for_each(|s| *s = 0.0);
            match p.route.as_str() {
                "split" if two => { o[0] = ck; o[1] = (al + ar) * 0.5 + dm; }
                "out34" if four => { o[0] = al + dm; o[1] = ar + dm; o[2] = ck; o[3] = ck; }
                _ => { if two { o[0] = al + dm + ck; o[1] = ar + dm + ck; } else { o[0] = (al + ar) * 0.5 + dm + ck; } }
            }
            if recording {
                if bi == 0 { self.blk.frame = f0 + n as u64; }
                let (bl, br) = if beat { (al + ck + lv, ar + ck + lv) } else { (al + lv, ar + lv) };
                self.blk.data[bi * 2] = bl; self.blk.data[bi * 2 + 1] = br; bi += 1;
                if bi == MAXB { self.blk.n = bi as u32; self.rings.app.push(&self.blk); bi = 0; }
            }
            if demo_in {
                if di == 0 { dblk.frame = f0 + n as u64; }
                dblk.data[di] = demo[n] * 0.9; di += 1;
                if di == MAXB { dblk.n = di as u32; dblk.pk = [0.0; 2]; self.rings.demo.push(&dblk); di = 0; }
            }
        }
        if recording && bi > 0 { self.blk.n = bi as u32; self.rings.app.push(&self.blk); }
        if demo_in && di > 0 { dblk.n = di as u32; self.rings.demo.push(&dblk); }
        self.frame += frames as u64;
        self.sh.out_frames.store(self.frame, Ordering::Release);
    }
    #[allow(dead_code)] // used by the ASIO callback (Windows)
    pub fn frame(&self) -> u64 { self.frame }
}

/// the input side: your instrument, as a mono signal per the chosen channel, stamped with engine frames
pub struct InCap { sh: Arc<Shared>, rings: Arc<Rings>, next: Option<u64>, blk: Block }
impl InCap {
    pub fn new(sh: Arc<Shared>, rings: Arc<Rings>) -> Self { InCap { sh, rings, next: None, blk: Block::empty() } }
    /// `frame_hint`: the engine frame the first sample is believed to belong to (None: it carries on from the last
    /// block; ASIO gives the exact frame). Separate input and output streams can drift, so it re-anchors if it's far off.
    pub fn push(&mut self, data: &[f32], nch: usize, frame_hint: Option<u64>) {
        if self.sh.demo_in.load(Ordering::Relaxed) { self.next = None; return; }
        let nch = nch.max(1);
        let frames = data.len() / nch;
        let out_now = self.sh.out_frames.load(Ordering::Acquire);
        let est = frame_hint.unwrap_or_else(|| out_now.saturating_sub(frames as u64));
        let start = match self.next { Some(nx) if (nx as i64 - est as i64).abs() < (self.sh.sr.load(Ordering::Relaxed) / 20) as i64 => nx, _ => est };
        self.next = Some(start + frames as u64);
        let ch = self.sh.in_ch.load(Ordering::Relaxed);
        let mut i = 0;
        while i < frames {
            let n = (frames - i).min(MAXB);
            self.blk.frame = start + i as u64; self.blk.n = n as u32;
            let (mut p0, mut p1) = (0f32, 0f32);
            for k in 0..n {
                let s = &data[(i + k) * nch..(i + k + 1) * nch];
                let a = s[0]; let b = if nch > 1 { s[1] } else { s[0] };
                p0 = p0.max(a.abs()); p1 = p1.max(b.abs());
                self.blk.data[k] = match ch { 1 => a, 2 => b, _ => if nch > 1 { (a + b) * 0.5 } else { a } };
            }
            self.blk.pk = [p0, if nch > 1 { p1 } else { 0.0 }];
            self.rings.mic.push(&self.blk);
            i += n;
        }
    }
}

// ---------------------------------------------------------------- recording the jam (written as it goes)

pub struct Recorder {
    file: std::io::BufWriter<std::fs::File>, pub path: String, bits: u16, split: bool, delay: u64,
    app: VecDeque<(f32, f32)>, app_base: u64, you: VecDeque<f32>, you_base: u64, started: bool, bytes: u64, sr: u32,
}
pub fn wav_header(sr: u32, bits: u16, data: u64) -> Vec<u8> {
    let mut h = Vec::with_capacity(44);
    let ba = 2 * bits / 8;
    h.extend_from_slice(b"RIFF"); h.extend_from_slice(&((36 + data).min(u32::MAX as u64) as u32).to_le_bytes()); h.extend_from_slice(b"WAVEfmt ");
    h.extend_from_slice(&16u32.to_le_bytes()); h.extend_from_slice(&1u16.to_le_bytes()); h.extend_from_slice(&2u16.to_le_bytes());
    h.extend_from_slice(&sr.to_le_bytes()); h.extend_from_slice(&(sr * ba as u32).to_le_bytes()); h.extend_from_slice(&ba.to_le_bytes()); h.extend_from_slice(&bits.to_le_bytes());
    h.extend_from_slice(b"data"); h.extend_from_slice(&(data.min(u32::MAX as u64) as u32).to_le_bytes());
    h
}
impl Recorder {
    pub fn open(path: &str, sr: u32, bits: u16, split: bool, delay: u64) -> Result<Self, String> {
        let f = std::fs::File::create(path).map_err(|e| format!("{e}"))?;
        let mut file = std::io::BufWriter::with_capacity(1 << 20, f);
        file.write_all(&wav_header(sr, bits, 0)).map_err(|e| format!("{e}"))?;
        Ok(Recorder { file, path: path.into(), bits, split, delay, app: VecDeque::new(), app_base: 0, you: VecDeque::new(), you_base: 0, started: false, bytes: 0, sr })
    }
    pub fn app_block(&mut self, b: &Block) {
        if !self.started { self.started = true; self.app_base = b.frame; }
        let end = self.app_base + self.app.len() as u64;
        if b.frame > end { for _ in end..b.frame { self.app.push_back((0.0, 0.0)); } }
        let skip = end.saturating_sub(b.frame) as usize;
        for k in skip.min(b.n as usize)..b.n as usize { self.app.push_back((b.data[k * 2], b.data[k * 2 + 1])); }
        self.drain(false);
    }
    pub fn you_block(&mut self, b: &Block) {
        if self.you.is_empty() { self.you_base = b.frame; }
        let end = self.you_base + self.you.len() as u64;
        if b.frame > end { for _ in end..b.frame { self.you.push_back(0.0); } }
        let skip = end.saturating_sub(b.frame) as usize;
        for k in skip.min(b.n as usize)..b.n as usize { self.you.push_back(b.data[k]); }
    }
    fn put(&mut self, v: f32) {
        let v = v.clamp(-1.0, 1.0);
        if self.bits == 24 { let x = (v * 8_388_607.0) as i32; let _ = self.file.write_all(&x.to_le_bytes()[..3]); self.bytes += 3; }
        else { let _ = self.file.write_all(&((v * 32767.0) as i16).to_le_bytes()); self.bytes += 2; }
    }
    /// write out app frames once your playing for the same moment (the mic delay later) is in, or has clearly gone missing
    pub fn drain(&mut self, all: bool) {
        let sr = self.sr as usize;
        while let Some(&(l, r)) = self.app.front() {
            let want = self.app_base + self.delay;
            let have = want >= self.you_base && want < self.you_base + self.you.len() as u64;
            let future = want >= self.you_base + self.you.len() as u64;
            if future && !all && self.app.len() < sr { break; }
            let me = if have { self.you[(want - self.you_base) as usize] } else { 0.0 };
            while self.you_base < want && !self.you.is_empty() { self.you.pop_front(); self.you_base += 1; }
            let (a, b) = if self.split { (me, (l + r) * 0.5) } else { (l + me * 0.8, r + me * 0.8) };
            self.put(a); self.put(b);
            self.app.pop_front(); self.app_base += 1;
        }
    }
    pub fn close(mut self) -> Result<String, String> {
        self.drain(true);
        self.file.flush().map_err(|e| format!("{e}"))?;
        let mut f = self.file.into_inner().map_err(|e| format!("{e}"))?;
        f.seek(SeekFrom::Start(0)).map_err(|e| format!("{e}"))?;
        f.write_all(&wav_header(self.sr, self.bits, self.bytes)).map_err(|e| format!("{e}"))?;
        Ok(self.path)
    }
}

// ---------------------------------------------------------------- running it

#[derive(Serialize, Clone)]
pub struct DevInfo { pub id: String, pub name: String, pub kind: String, pub input: bool, pub output: bool }

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartCfg { pub device: String, pub input: Option<String>, pub buffer: u32 }

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Info { pub sr: u32, pub buffer: u32, pub name: String, pub kind: String, pub ins: u32, pub outs: u32, pub out_lat: f32, pub in_lat: f32 }

pub struct Running {
    pub tx: mpsc::Sender<Cmd>,
    pub stop: mpsc::Sender<()>,
    pub maker: Maker,
    pub sh: Arc<Shared>,
    pub info: Info,
    pub rec: Arc<Mutex<Option<Recorder>>>,
    pub pump_stop: Arc<AtomicBool>,
}

#[derive(Default)]
pub struct EngineState { pub run: Mutex<Option<Running>> }

/// the thread that hands your playing to the page and feeds the recorder
pub fn pump(sh: Arc<Shared>, rings: Arc<Rings>, ch: Channel<InvokeResponseBody>, rec: Arc<Mutex<Option<Recorder>>>, stop: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut acc: Vec<f32> = Vec::with_capacity(4096);
        let mut acc_frame = 0u64;
        let mut pk = [0f32; 2];
        let mut last_send = std::time::Instant::now();
        while !stop.load(Ordering::Relaxed) {
            let demo = sh.demo_in.load(Ordering::Relaxed);
            let mut got = false;
            let src = if demo { &rings.demo } else { &rings.mic };
            let other = if demo { &rings.mic } else { &rings.demo };
            while other.pop().is_some() {}
            while let Some(b) = src.pop() {
                got = true;
                if acc.is_empty() { acc_frame = b.frame; }
                else if b.frame != acc_frame + acc.len() as u64 { send(&ch, &sh, acc_frame, &acc, pk); acc.clear(); pk = [0.0; 2]; acc_frame = b.frame; }
                acc.extend_from_slice(&b.data[..b.n as usize]);
                pk[0] = pk[0].max(b.pk[0]); pk[1] = pk[1].max(b.pk[1]);
                if let Ok(mut r) = rec.lock() { if let Some(r) = r.as_mut() { r.you_block(&b); } }
                if acc.len() >= 256 { send(&ch, &sh, acc_frame, &acc, pk); acc.clear(); pk = [0.0; 2]; last_send = std::time::Instant::now(); }
            }
            while let Some(b) = rings.app.pop() { if let Ok(mut r) = rec.lock() { if let Some(r) = r.as_mut() { r.app_block(&b); } } }
            // with nothing coming in (no input), still tell the page where the clock is, so its timing keeps going
            if last_send.elapsed().as_millis() >= 10 {
                if !acc.is_empty() { send(&ch, &sh, acc_frame, &acc, pk); acc.clear(); pk = [0.0; 2]; } else { send(&ch, &sh, 0, &[], [0.0; 2]); }
                last_send = std::time::Instant::now();
            }
            if !got { std::thread::sleep(std::time::Duration::from_millis(1)); }
        }
    });
}
fn send(ch: &Channel<InvokeResponseBody>, sh: &Shared, frame: u64, data: &[f32], pk: [f32; 2]) {
    let mut b = Vec::with_capacity(40 + data.len() * 4);
    let out_now = sh.out_frames.load(Ordering::Acquire) as f64;
    for v in [frame as f64, out_now, pk[0] as f64, pk[1] as f64, sh.xruns.load(Ordering::Relaxed) as f64] { b.extend_from_slice(&v.to_le_bytes()); }
    for v in data { b.extend_from_slice(&v.to_le_bytes()); }
    let _ = ch.send(InvokeResponseBody::Raw(b));
}

pub fn new_shared() -> (Arc<Shared>, Arc<Rings>) {
    let rings = Arc::new(Rings { mic: Spsc::new(1024, Block::empty()), demo: Spsc::new(1024, Block::empty()), app: Spsc::new(1024, Block::empty()) });
    (Arc::new(Shared::new()), rings)
}
