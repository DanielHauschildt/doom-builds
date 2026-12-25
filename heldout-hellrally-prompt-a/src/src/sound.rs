//! Software sound mixer (no window system dependency): DMX sound lumps,
//! 16 positional channels and a synthesized kart engine.

use crate::wad::Wad;
use std::collections::HashMap;
use std::sync::Arc;

pub const OUT_RATE: u32 = 44100;

pub struct Sfx {
    pub data: Vec<f32>,
    pub rate: u32,
}

impl Sfx {
    pub fn from_lump(d: &[u8]) -> Option<Sfx> {
        if d.len() < 8 || d[0] != 3 || d[1] != 0 {
            return None;
        }
        let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
        let n = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
        let n = n.min(d.len() - 8);
        // DMX pads 16 bytes at both ends
        let (s, e) = if n > 32 { (8 + 16, 8 + n - 16) } else { (8, 8 + n) };
        let data = d[s..e].iter().map(|&b| (b as f32 - 128.0) / 128.0).collect();
        Some(Sfx { data, rate: rate.max(4000) })
    }
}

struct Channel {
    sfx: Arc<Sfx>,
    pos: f64,
    step: f64,
    vl: f32,
    vr: f32,
    origin: Option<usize>,
}

pub struct Engine {
    pub freq: f32,
    pub vol: f32,
    pub screech: f32,
    phase: f32,
    phase2: f32,
    lp: f32,
    noise: u32,
    nlp: f32,
    cur_freq: f32,
    cur_vol: f32,
    cur_screech: f32,
}

pub struct Mixer {
    channels: Vec<Option<Channel>>,
    pub volume: f32,
    pub engine: Engine,
}

impl Mixer {
    pub fn new() -> Mixer {
        Mixer {
            channels: (0..16).map(|_| None).collect(),
            volume: 0.8,
            engine: Engine { freq: 40.0, vol: 0.0, screech: 0.0, phase: 0.0, phase2: 0.0, lp: 0.0, noise: 1, nlp: 0.0, cur_freq: 40.0, cur_vol: 0.0, cur_screech: 0.0 },
        }
    }

    /// vol 0..1, sep -1 (left) .. 1 (right)
    pub fn start(&mut self, sfx: Arc<Sfx>, vol: f32, sep: f32, origin: Option<usize>) {
        let vl = vol * (1.0 - sep.max(0.0) * 0.8);
        let vr = vol * (1.0 + sep.min(0.0) * 0.8);
        let step = sfx.rate as f64 / OUT_RATE as f64;
        let ch = Channel { sfx, pos: 0.0, step, vl, vr, origin };
        // same origin replaces its previous sound
        if let Some(o) = origin {
            for c in self.channels.iter_mut() {
                if c.as_ref().map_or(false, |c| c.origin == Some(o)) {
                    *c = Some(ch);
                    return;
                }
            }
        }
        if let Some(slot) = self.channels.iter_mut().find(|c| c.is_none()) {
            *slot = Some(ch);
            return;
        }
        // replace the quietest
        let mut qi = 0;
        let mut qv = f32::MAX;
        for (i, c) in self.channels.iter().enumerate() {
            if let Some(c) = c {
                let v = c.vl + c.vr;
                if v < qv {
                    qv = v;
                    qi = i;
                }
            }
        }
        if vl + vr >= qv {
            self.channels[qi] = Some(ch);
        }
    }

    pub fn stop_all(&mut self) {
        for c in self.channels.iter_mut() {
            *c = None;
        }
        self.engine.vol = 0.0;
        self.engine.screech = 0.0;
    }

    /// Mix interleaved stereo i16.
    pub fn mix(&mut self, out: &mut [i16]) {
        let n = out.len() / 2;
        let master = self.volume;
        let e = &mut self.engine;
        for i in 0..n {
            let mut l = 0.0f32;
            let mut r = 0.0f32;
            for c in self.channels.iter_mut() {
                let done = if let Some(ch) = c {
                    let p = ch.pos as usize;
                    if p >= ch.sfx.data.len() {
                        true
                    } else {
                        let s = ch.sfx.data[p];
                        l += s * ch.vl;
                        r += s * ch.vr;
                        ch.pos += ch.step;
                        false
                    }
                } else {
                    false
                };
                if done {
                    *c = None;
                }
            }
            // engine: two detuned saws through a low-pass, plus tyre screech noise
            e.cur_freq += (e.freq - e.cur_freq) * 0.0008;
            e.cur_vol += (e.vol - e.cur_vol) * 0.001;
            e.cur_screech += (e.screech - e.cur_screech) * 0.001;
            e.phase += e.cur_freq / OUT_RATE as f32;
            if e.phase >= 1.0 {
                e.phase -= 1.0;
            }
            e.phase2 += e.cur_freq * 0.503 / OUT_RATE as f32;
            if e.phase2 >= 1.0 {
                e.phase2 -= 1.0;
            }
            let raw = (e.phase * 2.0 - 1.0) * 0.6 + (if e.phase2 < 0.5 { 0.4 } else { -0.4 });
            e.lp += (raw - e.lp) * 0.12;
            e.noise ^= e.noise << 13;
            e.noise ^= e.noise >> 17;
            e.noise ^= e.noise << 5;
            let nz = (e.noise & 0xffff) as f32 / 32768.0 - 1.0;
            e.nlp += (nz - e.nlp) * 0.35;
            let eng = e.lp * e.cur_vol + (nz - e.nlp) * e.cur_screech;
            l += eng;
            r += eng;
            out[i * 2] = ((l * master * 0.75).tanh() * 32000.0) as i16;
            out[i * 2 + 1] = ((r * master * 0.75).tanh() * 32000.0) as i16;
        }
    }
}

/// Loads sound lumps by name ("pistol" -> DSPISTOL).
pub struct SfxCache {
    wad: Arc<Wad>,
    cache: HashMap<String, Option<Arc<Sfx>>>,
}

impl SfxCache {
    pub fn new(wad: Arc<Wad>) -> SfxCache {
        SfxCache { wad, cache: HashMap::new() }
    }
    pub fn get(&mut self, name: &str) -> Option<Arc<Sfx>> {
        if let Some(s) = self.cache.get(name) {
            return s.clone();
        }
        let lump = format!("DS{}", name.to_ascii_uppercase());
        let s = self.wad.get(&lump).and_then(Sfx::from_lump).map(Arc::new);
        self.cache.insert(name.to_string(), s.clone());
        s
    }
}
