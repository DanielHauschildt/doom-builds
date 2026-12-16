//! From running sounds and music to samples (chapter 11 §6 to §8). Knows nothing about the device.
pub mod music;
pub mod synth;

use crate::game::sound::{samples, Chan};
use crate::game::{tables, Wad};
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone, Copy, Default)]
struct Voice {
    serial: u32,
    sfx: i32,
    pos: f64,
    left: i32,
    right: i32,
    on: bool,
}

pub struct Mixer {
    wad: Arc<Wad>,
    rate: i32,
    /// smooth between samples; off for the file, whose rate is that of the sounds
    smooth: bool,
    sounds: HashMap<i32, Option<(Vec<u8>, i32)>>,
    voices: Vec<Voice>,
    pub music: music::Player,
}

impl Mixer {
    pub fn new(wad: Arc<Wad>, rate: i32, smooth: bool) -> Mixer {
        let music = music::Player::new(&wad, rate);
        Mixer { wad, rate, smooth, sounds: HashMap::new(), voices: vec![], music }
    }

    /// Takes over which sounds are running.
    pub fn set(&mut self, chan: &[Option<Chan>]) {
        self.voices.resize(chan.len().min(16), Voice::default());
        for (v, c) in self.voices.iter_mut().zip(chan) {
            let Some(c) = c else {
                v.on = false;
                continue;
            };
            if v.serial != c.serial {
                *v = Voice { serial: c.serial, sfx: c.sfx, on: true, ..Default::default() };
            }
            v.left = (254 - c.sep) * c.vol / 127;
            v.right = c.sep * c.vol / 127;
            let wad = &self.wad;
            self.sounds.entry(c.sfx).or_insert_with(|| {
                let d = wad.get(&format!("DS{}", tables::SFX[c.sfx as usize].0))?;
                samples(d).map(|(d, r)| (d.to_vec(), r))
            });
        }
    }

    /// Adds the next samples, left and right in turn, to nothing.
    pub fn mix(&mut self, out: &mut [i16], with_music: bool) {
        let n = out.len() / 2;
        let mut sum = vec![0f32; out.len()];
        for v in self.voices.iter_mut().filter(|v| v.on) {
            let Some(Some((d, rate))) = self.sounds.get(&v.sfx) else { continue };
            let step = *rate as f64 / self.rate as f64;
            let (l, r) = (v.left as f32 * 256.0 / 255.0, v.right as f32 * 256.0 / 255.0);
            for i in 0..n {
                let k = v.pos as usize;
                if k >= d.len() {
                    v.on = false;
                    break;
                }
                let mut s = d[k] as f32 - 128.0;
                if self.smooth {
                    let t = d.get(k + 1).map_or(0.0, |x| *x as f32 - 128.0);
                    s += (t - s) * (v.pos - k as f64) as f32;
                }
                sum[i * 2] += s * l;
                sum[i * 2 + 1] += s * r;
                v.pos += step;
            }
        }
        if with_music {
            self.music.add(&mut sum);
        }
        for (o, s) in out.iter_mut().zip(&sum) {
            *o = s.clamp(-32768.0, 32767.0) as i16;
        }
    }
}

/// A file of 11025 samples per second in stereo.
pub fn wav(data: &[i16]) -> Vec<u8> {
    let n = data.len() as u32 * 2;
    let mut w = b"RIFF".to_vec();
    w.extend((36 + n).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend([1, 0, 2, 0]);
    w.extend(11025u32.to_le_bytes());
    w.extend(44100u32.to_le_bytes());
    w.extend([4, 0, 16, 0]);
    w.extend(b"data");
    w.extend(n.to_le_bytes());
    data.iter().for_each(|s| w.extend(s.to_le_bytes()));
    w
}
