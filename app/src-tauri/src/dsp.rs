// Building blocks for the native engine's sounds, matching the page's Web Audio ones closely enough that the reply,
// the click and the drums sound the same with either engine: automation like an AudioParam, Web Audio's biquad
// filters, oscillators, noise, the plucked-string buffer and a reverb.

use std::f64::consts::PI;

/// A value that changes over time like a Web Audio AudioParam: set, linear and exponential ramps, and targets.
/// Events must be added in time order; read it with strictly increasing times.
#[derive(Clone, Copy, Debug)]
pub enum Ev {
    Set(f64, f32),
    Lin(f64, f32),
    Exp(f64, f32),
    Target(f64, f32, f32),
}
impl Ev {
    fn time(&self) -> f64 {
        match *self {
            Ev::Set(t, _) | Ev::Lin(t, _) | Ev::Exp(t, _) | Ev::Target(t, _, _) => t,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Param {
    ev: Vec<Ev>,
    i: usize,
    v: f32,
    pt: f64,
    pv: f32,
    target: Option<(f64, f32, f32, f32)>, // t0, start value, target, tau
}
impl Param {
    pub fn new(v: f32) -> Self {
        Param { ev: Vec::with_capacity(6), i: 0, v, pt: 0.0, pv: v, target: None }
    }
    pub fn set(&mut self, t: f64, v: f32) -> &mut Self { self.ev.push(Ev::Set(t, v)); self }
    pub fn lin(&mut self, t: f64, v: f32) -> &mut Self { self.ev.push(Ev::Lin(t, v)); self }
    pub fn exp(&mut self, t: f64, v: f32) -> &mut Self { self.ev.push(Ev::Exp(t, v)); self }
    pub fn target(&mut self, t: f64, v: f32, tau: f32) -> &mut Self { self.ev.push(Ev::Target(t, v, tau.max(1e-4))); self }
    pub fn reserve(&mut self, n: usize) { self.ev.reserve(n); }
    /// forget events already passed (keeps a long-lived param, such as the wah's, from growing)
    pub fn compact(&mut self) { if self.i > 32 { self.ev.drain(..self.i); self.i = 0; } }
    /// cancel everything from time t on (Web Audio's cancelScheduledValues)
    pub fn cancel(&mut self, t: f64) {
        let keep = self.ev.iter().take_while(|e| e.time() < t).count().max(self.i);
        self.ev.truncate(keep);
    }
    pub fn at(&mut self, t: f64) -> f32 {
        while self.i < self.ev.len() && self.ev[self.i].time() <= t {
            let e = self.ev[self.i];
            match e {
                Ev::Set(et, v) | Ev::Lin(et, v) | Ev::Exp(et, v) => { self.pt = et; self.pv = v; self.target = None; }
                Ev::Target(et, tg, tau) => { let cur = self.value_now(et); self.pt = et; self.pv = cur; self.target = Some((et, cur, tg, tau)); }
            }
            self.i += 1;
        }
        self.v = self.value_now(t);
        self.v
    }
    fn value_now(&self, t: f64) -> f32 {
        if let Some((t0, v0, tg, tau)) = self.target {
            if self.i >= self.ev.len() || !matches!(self.ev[self.i], Ev::Lin(..) | Ev::Exp(..)) {
                return tg + (v0 - tg) * (-((t - t0) as f32) / tau).exp();
            }
        }
        if self.i < self.ev.len() {
            match self.ev[self.i] {
                Ev::Lin(t1, v1) if t1 > self.pt => {
                    let f = ((t - self.pt) / (t1 - self.pt)).clamp(0.0, 1.0) as f32;
                    return self.pv + (v1 - self.pv) * f;
                }
                Ev::Exp(t1, v1) if t1 > self.pt && self.pv * v1 > 0.0 => {
                    let f = ((t - self.pt) / (t1 - self.pt)).clamp(0.0, 1.0) as f32;
                    return self.pv * (v1 / self.pv).powf(f);
                }
                _ => {}
            }
        }
        self.pv
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum FType { Low, High, Band }

/// Web Audio's BiquadFilterNode (low-pass and high-pass take Q in dB, band-pass a plain Q)
#[derive(Clone)]
pub struct Biquad {
    pub kind: FType,
    b0: f32, b1: f32, b2: f32, a1: f32, a2: f32,
    x1: f32, x2: f32, y1: f32, y2: f32,
    last: (f32, f32),
}
impl Biquad {
    pub fn new(kind: FType) -> Self {
        Biquad { kind, b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0, last: (-1.0, -1.0) }
    }
    pub fn set(&mut self, freq: f32, q: f32, sr: f32) {
        if (freq, q) == self.last { return; }
        self.last = (freq, q);
        let f = freq.clamp(10.0, sr * 0.49);
        let w0 = 2.0 * PI as f32 * f / sr;
        let (s, c) = w0.sin_cos();
        let alpha = match self.kind { FType::Band => s / (2.0 * q.max(1e-4)), _ => s / (2.0 * 10f32.powf(q / 20.0)) };
        let (b0, b1, b2) = match self.kind {
            FType::Low => ((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0),
            FType::High => ((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0),
            FType::Band => (alpha, 0.0, -alpha),
        };
        let a0 = 1.0 + alpha;
        self.b0 = b0 / a0; self.b1 = b1 / a0; self.b2 = b2 / a0; self.a1 = -2.0 * c / a0; self.a2 = (1.0 - alpha) / a0;
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1; self.x1 = x; self.y2 = self.y1; self.y1 = if y.abs() < 1e-20 { 0.0 } else { y };
        self.y1
    }
}

/// a small fast random source for noise
#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    #[inline]
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Wave { Sine, Tri, Saw }

/// an oscillator; the sawtooth is band-limited (PolyBLEP) so the synth lead doesn't alias
#[derive(Clone)]
pub struct Osc { pub wave: Wave, phase: f64 }
impl Osc {
    pub fn new(wave: Wave) -> Self { Osc { wave, phase: 0.0 } }
    #[inline]
    pub fn run(&mut self, freq: f64, sr: f64) -> f32 {
        let dt = (freq / sr).clamp(-0.5, 0.5);
        let p = self.phase;
        let v = match self.wave {
            Wave::Sine => (2.0 * PI * p).sin() as f32,
            Wave::Tri => (if p < 0.5 { 4.0 * p - 1.0 } else { 3.0 - 4.0 * p }) as f32,
            Wave::Saw => {
                let mut s = 2.0 * p - 1.0;
                let d = dt.abs().max(1e-9);
                if p < d { let x = p / d; s -= x + x - x * x - 1.0; } else if p > 1.0 - d { let x = (p - 1.0) / d; s -= x * x + x + x + 1.0; }
                s as f32
            }
        };
        self.phase += dt;
        if self.phase >= 1.0 { self.phase -= 1.0; } else if self.phase < 0.0 { self.phase += 1.0; }
        v
    }
}

/// the plucked string (Karplus-Strong), made once per note and sample rate, as the page makes it
pub fn ks_buffer(midi: i32, sr: f64, rng: &mut Rng) -> (Vec<f32>, f64) {
    let f = 440.0 * 2f64.powf((midi as f64 - 69.0) / 12.0);
    let n = ((sr / f - 0.5).floor() as usize).max(2);
    let t60 = (3.0 - (midi as f64 - 40.0) * 0.04).max(0.9);
    let g = 0.001f64.powf(1.0 / (f * t60)) as f32;
    let len = (sr * (t60 + 0.3).min(3.0)) as usize;
    let mut ring = vec![0f32; n];
    let mut prev = 0f32;
    for r in ring.iter_mut() { prev = prev * 0.45 + rng.next() * 0.55; *r = prev; }
    let mut d = vec![0f32; len];
    let (mut idx, mut pk) = (0usize, 0f32);
    for s in d.iter_mut() {
        let a = ring[idx];
        let nx = ring[(idx + 1) % n];
        *s = a; ring[idx] = (a + nx) * 0.5 * g; idx = (idx + 1) % n;
        pk = pk.max(a.abs());
    }
    let k = 0.6 / if pk > 0.0 { pk } else { 1.0 };
    for s in d.iter_mut() { *s *= k; }
    (d, f * (n as f64 + 0.5) / sr)
}

/// read a buffer at a fractional position (linear), 0 outside it
#[inline]
pub fn read_lin(b: &[f32], pos: f64) -> f32 {
    if pos < 0.0 { return 0.0; }
    let i = pos as usize;
    if i + 1 >= b.len() { return if i < b.len() { b[i] } else { 0.0 }; }
    let f = (pos - i as f64) as f32;
    b[i] + (b[i + 1] - b[i]) * f
}

// a Freeverb-style room, tuned to sound like the page's 1.8 s convolution tail
struct Comb { buf: Vec<f32>, i: usize, fb: f32, damp: f32, store: f32 }
impl Comb {
    fn run(&mut self, x: f32) -> f32 {
        let y = self.buf[self.i];
        self.store = y * (1.0 - self.damp) + self.store * self.damp;
        self.buf[self.i] = x + self.store * self.fb;
        self.i = (self.i + 1) % self.buf.len();
        y
    }
}
struct AllPass { buf: Vec<f32>, i: usize }
impl AllPass {
    fn run(&mut self, x: f32) -> f32 {
        let b = self.buf[self.i];
        self.buf[self.i] = x + b * 0.5;
        self.i = (self.i + 1) % self.buf.len();
        b - x
    }
}
pub struct Reverb { combs: [Vec<Comb>; 2], aps: [Vec<AllPass>; 2] }
impl Reverb {
    pub fn new(sr: f64) -> Self {
        let k = sr / 44100.0;
        let mk = |spread: usize| -> (Vec<Comb>, Vec<AllPass>) {
            let c = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617].iter()
                .map(|&n| Comb { buf: vec![0.0; ((n + spread) as f64 * k) as usize], i: 0, fb: 0.86, damp: 0.25, store: 0.0 }).collect();
            let a = [556, 441, 341, 225].iter().map(|&n| AllPass { buf: vec![0.0; ((n + spread) as f64 * k) as usize], i: 0 }).collect();
            (c, a)
        };
        let (c0, a0) = mk(0);
        let (c1, a1) = mk(23);
        Reverb { combs: [c0, c1], aps: [a0, a1] }
    }
    pub fn run(&mut self, x: f32) -> (f32, f32) {
        let inp = x * 0.015;
        let mut out = [0f32; 2];
        for ch in 0..2 {
            let mut s = 0.0;
            for c in self.combs[ch].iter_mut() { s += c.run(inp); }
            for a in self.aps[ch].iter_mut() { s = a.run(s); }
            out[ch] = s;
        }
        (out[0], out[1])
    }
}

/// a soft clipping curve (the sound bank's Drive), as the page's tanh wave shaper
#[inline]
pub fn drive(x: f32, amt: f32) -> f32 {
    let g = 1.0 + amt.round() / 8.0;
    (x * g).tanh() / g.tanh()
}
