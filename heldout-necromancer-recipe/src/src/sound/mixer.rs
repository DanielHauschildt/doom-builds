//! The audio thread's side: sound effect voices and music, mixed into the output (chapter 11 §6.2).
use std::sync::{Arc, Mutex};

use super::music::{Player, Song};

/// Playable samples of a sound lump (chapter 11 §6.1).
pub struct SfxData {
    pub rate: u32,
    pub samples: Vec<u8>,
}

impl SfxData {
    /// None = invalid lump (silent). The first and last 16 samples are not played (decision 14).
    pub fn parse(d: &[u8]) -> Option<SfxData> {
        if d.len() < 8 { return None; }
        let format = u16::from_le_bytes([d[0], d[1]]);
        let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
        let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
        if format != 3 || c > d.len() - 8 || c <= 48 { return None; }
        Some(SfxData { rate: rate.max(1), samples: d[8 + 16..8 + c - 16].to_vec() })
    }
}

#[derive(Default)]
struct Voice {
    data: Option<Arc<SfxData>>,
    gen: u64,
    /// Position in samples, 32.32 fixed point.
    pos: u64,
    step: u64,
    left: i32,
    right: i32,
}

pub struct Mixer {
    rate: u32,
    out_channels: usize,
    voices: Vec<Voice>,
    music: Player,
}

pub struct Callback {
    pub mixer: Arc<Mutex<Mixer>>,
}

impl sdl2::audio::AudioCallback for Callback {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        match self.mixer.lock() {
            Ok(mut m) => m.mix(out),
            Err(_) => out.iter_mut().for_each(|s| *s = 0),
        }
    }
}

/// Left and right loudness, 0..254 (chapter 11 §6.2).
fn gains(vol: i32, sep: i32) -> (i32, i32) {
    let v = vol.clamp(0, 127);
    let d = sep.clamp(0, 254);
    ((254 - d) * v / 127, d * v / 127)
}

impl Mixer {
    pub fn new(rate: u32, genmidi: Option<&[u8]>) -> Mixer {
        Mixer {
            rate,
            out_channels: 2,
            voices: (0..super::MIXER_VOICES).map(|_| Voice::default()).collect(),
            music: Player::new(rate, genmidi),
        }
    }

    pub fn set_rate(&mut self, rate: u32, channels: usize) {
        self.rate = rate;
        self.out_channels = channels;
        self.music.set_rate(rate);
    }

    pub fn start_voice(&mut self, i: usize, gen: u64, data: Option<Arc<SfxData>>, vol: i32, sep: i32, rate_mul: f64) {
        let Some(data) = data else { self.voices[i] = Voice::default(); return; };
        let step = ((data.rate as f64 * rate_mul / self.rate as f64) * 4294967296.0) as u64;
        let (left, right) = gains(vol, sep);
        self.voices[i] = Voice { data: Some(data), gen, pos: 0, step: step.max(1), left, right };
    }

    pub fn stop_voice(&mut self, i: usize, gen: u64) {
        if self.voices[i].gen == gen { self.voices[i] = Voice::default(); }
    }

    pub fn voice_playing(&self, i: usize, gen: u64) -> bool {
        let v = &self.voices[i];
        v.gen == gen && v.data.is_some()
    }

    pub fn update_voice(&mut self, i: usize, gen: u64, vol: i32, sep: i32) {
        let v = &mut self.voices[i];
        if v.gen == gen && v.data.is_some() {
            let (l, r) = gains(vol, sep);
            v.left = l;
            v.right = r;
        }
    }

    pub fn music_start(&mut self, song: Option<Arc<Song>>, looping: bool) { self.music.start(song, looping); }
    pub fn music_pause(&mut self, paused: bool) { self.music.pause(paused); }
    pub fn music_volume(&mut self, v: i32) { self.music.set_volume(v); }

    /// Mixes `frames` stereo frames into `acc` (interleaved left, right).
    pub fn mix_stereo(&mut self, acc: &mut [i32]) {
        let frames = acc.len() / 2;
        for v in self.voices.iter_mut() {
            let Some(data) = v.data.clone() else { continue; };
            let s = &data.samples;
            let n = s.len() as u64;
            for f in 0..frames {
                let idx = v.pos >> 32;
                if idx >= n { v.data = None; break; }
                let frac = ((v.pos >> 16) & 0xffff) as i32;
                let a = s[idx as usize] as i32 - 128;
                let b = if idx + 1 < n { s[idx as usize + 1] as i32 - 128 } else { a };
                let smp = (a * 256 * (65536 - frac) + b * 256 * frac) >> 16;
                acc[2 * f] += smp * v.left / 255;
                acc[2 * f + 1] += smp * v.right / 255;
                v.pos += v.step;
            }
            if v.data.is_some() && (v.pos >> 32) >= n { v.data = None; }
        }
        self.music.render(acc);
    }

    fn mix(&mut self, out: &mut [i16]) {
        let ch = self.out_channels.max(1);
        let frames = out.len() / ch;
        let mut acc = vec![0i32; frames * 2];
        self.mix_stereo(&mut acc);
        for f in 0..frames {
            let l = acc[2 * f].clamp(-32768, 32767) as i16;
            let r = acc[2 * f + 1].clamp(-32768, 32767) as i16;
            if ch == 1 {
                out[f] = ((l as i32 + r as i32) / 2) as i16;
            } else {
                out[f * ch] = l;
                out[f * ch + 1] = r;
                for c in 2..ch { out[f * ch + c] = 0; }
            }
        }
    }
}
