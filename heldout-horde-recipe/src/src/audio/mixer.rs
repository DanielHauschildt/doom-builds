//! Sound effect mixer (chapter 11 §6.2) plus the music synthesizer, producing interleaved stereo i16.
use super::ds::SfxData;
use super::music::{OplMusic, Song};
use std::sync::Arc;

pub const NUM_VOICES: usize = 16;

struct Voice {
    handle: u32,
    data: Arc<SfxData>,
    /// position in source samples, 32.32 fixed point
    pos: u64,
    step: u64,
    left: i32,
    right: i32,
}

pub struct Mixer {
    pub rate: u32,
    voices: Vec<Option<Voice>>,
    /// handles of voices that reached their end, for the sound logic
    pub finished: Vec<u32>,
    pub music: Option<OplMusic>,
    /// music gain in 1/16 (16 = chip sum as is)
    pub music_gain: i32,
    scratch: Vec<i32>,
}

fn gains(vol: i32, sep: i32) -> (i32, i32) {
    let vol = vol.clamp(0, 127);
    let sep = sep.clamp(0, 254);
    ((254 - sep) * vol / 127, sep * vol / 127)
}

impl Mixer {
    pub fn new(rate: u32) -> Mixer {
        Mixer { rate: rate.max(1), voices: (0..NUM_VOICES).map(|_| None).collect(), finished: Vec::new(), music: None, music_gain: 32, scratch: Vec::new() }
    }

    pub fn start(&mut self, ch: usize, handle: u32, data: Arc<SfxData>, vol: i32, sep: i32) {
        if ch >= NUM_VOICES {
            return;
        }
        self.stop_voice(ch);
        let (left, right) = gains(vol, sep);
        let step = ((data.rate as u64) << 32) / self.rate as u64;
        self.voices[ch] = Some(Voice { handle, data, pos: 0, step, left, right });
    }

    /// Returns false if no such voice plays (then the logic should hear it ended).
    pub fn update(&mut self, ch: usize, handle: u32, vol: i32, sep: i32) -> bool {
        match self.voices.get_mut(ch).and_then(|v| v.as_mut()) {
            Some(v) if v.handle == handle => {
                (v.left, v.right) = gains(vol, sep);
                true
            }
            _ => false,
        }
    }

    pub fn stop(&mut self, ch: usize, handle: u32) {
        if let Some(Some(v)) = self.voices.get(ch) {
            if v.handle == handle {
                self.voices[ch] = None;
            }
        }
    }

    fn stop_voice(&mut self, ch: usize) {
        if let Some(v) = self.voices[ch].take() {
            self.finished.push(v.handle);
        }
    }

    pub fn stop_all(&mut self) {
        for ch in 0..NUM_VOICES {
            self.stop_voice(ch);
        }
    }

    pub fn play_music(&mut self, song: Option<Song>, looping: bool) {
        if let Some(m) = self.music.as_mut() {
            m.play(song, looping);
        }
    }

    /// Fill interleaved stereo samples.
    pub fn mix(&mut self, out: &mut [i16]) {
        let n = out.len() / 2;
        self.scratch.clear();
        self.scratch.resize(n * 2, 0);
        let buf = &mut self.scratch;
        for slot in self.voices.iter_mut() {
            let Some(v) = slot else { continue };
            let s = &v.data.samples;
            let len = s.len() as u64;
            let mut ended = false;
            for i in 0..n {
                let ip = (v.pos >> 32) as usize;
                if ip as u64 >= len {
                    ended = true;
                    break;
                }
                let a = s[ip] as i32 - 128;
                let b = if ip + 1 < s.len() { s[ip + 1] as i32 - 128 } else { a };
                let f = ((v.pos >> 16) & 0xffff) as i32;
                let x = (a * 256 + (b - a) * f / 256) as i32; // about ±32768
                buf[2 * i] += x * v.left / 255;
                buf[2 * i + 1] += x * v.right / 255;
                v.pos += v.step;
            }
            if ended || (v.pos >> 32) >= len {
                self.finished.push(v.handle);
                *slot = None;
            }
        }
        if let Some(m) = self.music.as_mut() {
            m.render_add(buf, 2, self.music_gain);
        }
        for (o, &s) in out.iter_mut().zip(buf.iter()) {
            *o = s.clamp(-32768, 32767) as i16;
        }
    }
}

/// A tiny WAV writer (16-bit stereo), for tests and debugging.
pub fn write_wav(path: &str, rate: u32, samples: &[i16]) -> std::io::Result<()> {
    let mut d = Vec::with_capacity(44 + samples.len() * 2);
    let data_len = (samples.len() * 2) as u32;
    d.extend_from_slice(b"RIFF");
    d.extend_from_slice(&(36 + data_len).to_le_bytes());
    d.extend_from_slice(b"WAVEfmt ");
    d.extend_from_slice(&16u32.to_le_bytes());
    d.extend_from_slice(&1u16.to_le_bytes());
    d.extend_from_slice(&2u16.to_le_bytes());
    d.extend_from_slice(&rate.to_le_bytes());
    d.extend_from_slice(&(rate * 4).to_le_bytes());
    d.extend_from_slice(&4u16.to_le_bytes());
    d.extend_from_slice(&16u16.to_le_bytes());
    d.extend_from_slice(b"data");
    d.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        d.extend_from_slice(&s.to_le_bytes());
    }
    std::fs::write(path, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mix_and_finish() {
        let mut m = Mixer::new(44100);
        let data = Arc::new(SfxData { rate: 11025, samples: vec![255; 1000] });
        m.start(0, 7, data.clone(), 64, 128);
        m.start(1, 8, data, 64, 33);
        let mut out = vec![0i16; 2 * 1000];
        m.mix(&mut out);
        // full volume center: each side about half
        let want = 127 * 256 * 63 / 255 + 127 * 256 * 111 / 255;
        assert!((out[0] as i32 - want).abs() < 4, "{} {}", out[0], want);
        assert!((out[1] as i32 - 127 * 256 * 64 / 255 - 127 * 256 * 16 / 255).abs() < 4, "{}", out[1]);
        assert!(m.finished.is_empty());
        let mut out = vec![0i16; 2 * 4000];
        m.mix(&mut out);
        assert_eq!(m.finished, vec![7, 8]);
        assert_eq!(*out.last().unwrap(), 0);
        // clipping instead of wrapping
        let data = Arc::new(SfxData { rate: 44100, samples: vec![255; 100] });
        for c in 0..8 {
            m.start(c, 100 + c as u32, data.clone(), 127, 254);
        }
        let mut out = vec![0i16; 20];
        m.mix(&mut out);
        assert_eq!(out[1], 32767);
        assert_eq!(out[0], 0);
    }
}
