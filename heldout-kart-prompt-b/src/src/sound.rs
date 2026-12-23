//! Sound effect decoding and mixing (no window/audio API dependency).
use crate::wad::{rdu16, Wad};

#[derive(Clone)]
pub struct Sample {
    pub rate: u32,
    pub data: Vec<f32>,
}

pub fn load_sfx(wad: &Wad, names: &[String]) -> Vec<Option<Sample>> {
    names
        .iter()
        .map(|n| {
            let d = wad.get(&format!("DS{}", n.to_ascii_uppercase()))?;
            if d.len() < 8 || rdu16(d, 0) != 3 {
                return None;
            }
            let rate = rdu16(d, 2) as u32;
            let len = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
            let start = 8 + 16;
            let end = (8 + len).min(d.len()).saturating_sub(16).max(start);
            if end <= start {
                return None;
            }
            Some(Sample { rate, data: d[start..end].iter().map(|&b| (b as f32 - 128.0) / 128.0).collect() })
        })
        .collect()
}

#[derive(Clone)]
struct Channel {
    sfx: usize,
    pos: f64,
    step: f64,
    left: f32,
    right: f32,
    origin: i64,
    looping: bool,
}

/// A request to play a sound.
#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub sfx: usize,
    pub volume: f32, // 0..1
    pub sep: f32,    // -1 left .. 1 right
    pub pitch: f32,
    /// sounds with the same origin replace each other (like DOOM); -1 = none
    pub origin: i64,
}

pub struct Mixer {
    pub rate: u32,
    sfx: Vec<Option<Sample>>,
    chans: Vec<Channel>,
    pub volume: f32,
    engine: Option<Channel>,
}

pub const MAX_CHANNELS: usize = 16;

impl Mixer {
    pub fn new(sfx: Vec<Option<Sample>>, rate: u32) -> Mixer {
        Mixer { rate, sfx, chans: Vec::new(), volume: 0.8, engine: None }
    }

    pub fn play(&mut self, p: Play) {
        let Some(Some(s)) = self.sfx.get(p.sfx) else { return };
        if p.origin >= 0 {
            self.chans.retain(|c| c.origin != p.origin);
        }
        if self.chans.len() >= MAX_CHANNELS {
            self.chans.remove(0);
        }
        let (l, r) = pan(p.volume, p.sep);
        self.chans.push(Channel { sfx: p.sfx, pos: 0.0, step: s.rate as f64 / self.rate as f64 * p.pitch as f64, left: l, right: r, origin: p.origin, looping: false });
    }

    /// Continuous engine sound; volume 0 stops it.
    pub fn engine(&mut self, sfx: usize, volume: f32, pitch: f32) {
        let Some(Some(s)) = self.sfx.get(sfx) else { return };
        if volume <= 0.0 {
            self.engine = None;
            return;
        }
        let (l, r) = pan(volume, 0.0);
        let step = s.rate as f64 / self.rate as f64 * pitch as f64;
        match &mut self.engine {
            Some(c) if c.sfx == sfx => {
                c.left = l;
                c.right = r;
                c.step = step;
            }
            _ => self.engine = Some(Channel { sfx, pos: 0.0, step, left: l, right: r, origin: -2, looping: true }),
        }
    }

    pub fn stop_all(&mut self) {
        self.chans.clear();
        self.engine = None;
    }

    /// Mix into interleaved stereo i16.
    pub fn mix(&mut self, out: &mut [i16]) {
        let frames = out.len() / 2;
        let mut acc = vec![0.0f32; frames * 2];
        let sfx = &self.sfx;
        let mut run = |c: &mut Channel| -> bool {
            let Some(Some(s)) = sfx.get(c.sfx) else { return false };
            let n = s.data.len() as f64;
            for i in 0..frames {
                if c.pos >= n {
                    if c.looping {
                        c.pos -= n;
                    } else {
                        return false;
                    }
                }
                let v = s.data[c.pos as usize];
                acc[i * 2] += v * c.left;
                acc[i * 2 + 1] += v * c.right;
                c.pos += c.step;
            }
            true
        };
        self.chans.retain_mut(|c| run(c));
        if let Some(e) = &mut self.engine {
            run(e);
        }
        let vol = self.volume * 0.6;
        for (o, a) in out.iter_mut().zip(acc.iter()) {
            *o = ((a * vol).clamp(-1.0, 1.0) * 32000.0) as i16;
        }
    }
}

fn pan(volume: f32, sep: f32) -> (f32, f32) {
    let s = sep.clamp(-1.0, 1.0);
    (volume * (1.0 - s.max(0.0) * 0.8), volume * (1.0 + s.min(0.0) * 0.8))
}
