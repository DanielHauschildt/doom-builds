//! Mixes the channels decided by the game (game::sound) and the music into stereo samples.
use super::music::Music;
use crate::game::sound::{sound_lump_name, SoundEvent};
use crate::wad::Wad;
use std::sync::Arc;

struct Voice {
    data: Arc<Vec<u8>>,
    pos: u64,
    step: u64,
    left: i32,
    right: i32,
}

pub struct Mixer {
    voices: Vec<Option<Voice>>,
    /// samples (without the 16 bytes at each end) and their rate, by sound number
    sfx: Vec<Option<(Arc<Vec<u8>>, u32)>>,
    pub music: Music,
    rate: u32,
    music_lumps: std::collections::HashMap<String, Vec<u8>>,
    has_introa: bool,
    mbuf: Vec<i32>,
}

impl Mixer {
    pub fn new(wad: &Wad, rate: u32) -> Mixer {
        let n = crate::data::SFX.len();
        let mut sfx = Vec::with_capacity(n);
        for i in 0..n {
            let v = if i == 0 {
                None
            } else {
                wad.try_lump(&sound_lump_name(i)).and_then(|b| {
                    if b.len() < 8 {
                        return None;
                    }
                    let fmt = u16::from_le_bytes([b[0], b[1]]);
                    let r = u16::from_le_bytes([b[2], b[3]]) as u32;
                    let c = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
                    if fmt != 3 || c > b.len() - 8 || c <= 48 || r == 0 {
                        return None;
                    }
                    Some((Arc::new(b[8 + 16..8 + c - 16].to_vec()), r))
                })
            };
            sfx.push(v);
        }
        let mut music_lumps = std::collections::HashMap::new();
        for name in crate::data::MUSIC.iter().skip(1) {
            let l = format!("D_{}", name.to_uppercase());
            if let Some(b) = wad.try_lump(&l) {
                music_lumps.insert(name.to_string(), b.to_vec());
            }
        }
        let has_introa = music_lumps.contains_key("introa");
        let genmidi = wad.try_lump("GENMIDI");
        let mut music = Music::new(genmidi, rate);
        music.set_volume(64);
        Mixer { voices: (0..16).map(|_| None).collect(), sfx, music, rate, music_lumps, has_introa, mbuf: Vec::new() }
    }

    pub fn handle(&mut self, ev: &SoundEvent) {
        match ev {
            SoundEvent::Start { channel, sfx, vol, sep, pitch } => {
                if *channel >= 16 {
                    return;
                }
                let Some((data, r)) = self.sfx.get(*sfx).cloned().flatten() else {
                    self.voices[*channel] = None;
                    return;
                };
                let (l, rr) = Self::pan(*vol, *sep);
                let step = ((r as u64) << 16) * (*pitch as u64).max(1) / 128 / self.rate as u64;
                self.voices[*channel] = Some(Voice { data, pos: 0, step, left: l, right: rr });
            }
            SoundEvent::Stop { channel } => {
                if *channel < 16 {
                    self.voices[*channel] = None;
                }
            }
            SoundEvent::Update { channel, vol, sep } => {
                if let Some(Some(v)) = self.voices.get_mut(*channel) {
                    let (l, r) = Self::pan(*vol, *sep);
                    v.left = l;
                    v.right = r;
                }
            }
            SoundEvent::Music { name, looping } => {
                let n = if name == "intro" && self.has_introa { "introa" } else { name.as_str() };
                match self.music_lumps.get(n) {
                    Some(b) => {
                        let b = b.clone();
                        self.music.play(&b, *looping);
                    }
                    None => self.music.stop(),
                }
            }
            SoundEvent::MusicPause(p) => self.music.set_paused(*p),
            SoundEvent::MusicVolume(v) => self.music.set_volume((*v * 8).clamp(0, 127)),
            SoundEvent::StopMusic => self.music.stop(),
        }
    }

    /// §6.2: left = (254 - d) * v / 127, right = d * v / 127, scale /255 of full.
    fn pan(vol: i32, sep: i32) -> (i32, i32) {
        let v = vol.clamp(0, 127);
        let d = sep.clamp(0, 254);
        ((254 - d) * v / 127, d * v / 127)
    }

    /// Fill interleaved stereo i16 samples.
    pub fn render(&mut self, out: &mut [i16]) {
        if self.mbuf.len() != out.len() {
            self.mbuf = vec![0; out.len()];
        }
        for s in self.mbuf.iter_mut() {
            *s = 0;
        }
        self.music.render(&mut self.mbuf);
        for slot in self.voices.iter_mut() {
            let Some(v) = slot else { continue };
            let n = v.data.len() as u64;
            let mut i = 0;
            while i + 1 < out.len() {
                let idx = (v.pos >> 16) as usize;
                if idx as u64 >= n {
                    *slot = None;
                    break;
                }
                let smp = v.data[idx] as i32 - 128; // -128..127
                // full scale 32767 at 255 -> sample*256*level/255
                self.mbuf[i] += smp * 256 * v.left / 255;
                self.mbuf[i + 1] += smp * 256 * v.right / 255;
                v.pos += v.step;
                i += 2;
            }
        }
        for (o, &m) in out.iter_mut().zip(self.mbuf.iter()) {
            *o = m.clamp(-32768, 32767) as i16;
        }
    }
}
