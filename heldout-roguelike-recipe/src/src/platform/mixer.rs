//! Mixing of the sound channels into 16-bit stereo (chapter 11 §6). Used by the window and by `-wavout`.
use crate::game::sound::SoundEvent;
use crate::game::Game;
use std::collections::HashMap;
use std::sync::Arc;

pub const OUT_RATE: i32 = 44100;

#[derive(Clone)]
struct Voice {
    data: Arc<Vec<u8>>,
    start: usize,
    end: usize,
    /// position in 32.32 fixed point samples
    pos: u64,
    step: u64,
    left: i32,
    right: i32,
}

#[derive(Default)]
pub struct Mixer {
    voices: [Option<Voice>; 8],
    pub music: Option<super::music::MusicPlayer>,
}

/// Parses a sound lump (chapter 11 §6.1): rate, first and end sample. None if invalid.
pub fn parse_sfx(d: &[u8]) -> Option<(u32, usize, usize)> {
    if d.len() < 8 || u16::from_le_bytes([d[0], d[1]]) != 3 {
        return None;
    }
    let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
    let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    if c > d.len() - 8 || c <= 48 {
        return None;
    }
    Some((rate, 8 + 16, 8 + c - 16))
}

/// §6.2: loudness of each side, 0 to 254.
pub fn side_volumes(vol: i32, sep: i32) -> (i32, i32) {
    let v = vol.clamp(0, 127);
    let d = sep.clamp(0, 254);
    ((254 - d) * v / 127, d * v / 127)
}

impl Mixer {
    pub fn mix(&mut self, out: &mut [i16]) {
        for frame in out.chunks_mut(2) {
            let (mut l, mut r) = (0i32, 0i32);
            for v in self.voices.iter_mut() {
                let Some(vo) = v else { continue };
                let idx = vo.start + (vo.pos >> 32) as usize;
                if idx >= vo.end {
                    *v = None;
                    continue;
                }
                let s = vo.data[idx] as i32 - 128;
                l += s * 256 * vo.left / 255;
                r += s * 256 * vo.right / 255;
                vo.pos += vo.step;
            }
            frame[0] = l.clamp(-32768, 32767) as i16;
            if frame.len() > 1 {
                frame[1] = r.clamp(-32768, 32767) as i16;
            }
        }
        if let Some(m) = self.music.as_mut() {
            m.render(out);
        }
    }

    /// Follows the game's music choice, pause and volume (chapter 11 §5).
    pub fn update_music(&mut self, g: &mut Game) {
        if self.music.is_none() {
            let gm = g.wad.check_num("GENMIDI").map(|l| g.wad.lump(l).to_vec()).unwrap_or_default();
            self.music = Some(super::music::MusicPlayer::new(&gm));
        }
        let m = self.music.as_mut().unwrap();
        if g.sound.music_changed {
            g.sound.music_changed = false;
            match &g.sound.music {
                Some((name, looping)) => {
                    let lump = format!("D_{}", name.to_ascii_uppercase());
                    match g.wad.check_num(&lump) {
                        Some(l) => m.start(g.wad.lump(l), *looping),
                        None => m.stop(),
                    }
                }
                None => m.stop(),
            }
        }
        m.set_paused(g.sound.music_paused);
        m.set_volume(g.music_volume * 8);
    }

    pub fn apply(&mut self, g: &Game, cache: &mut HashMap<usize, Arc<Vec<u8>>>, evs: Vec<SoundEvent>) {
        for e in evs {
            match e {
                SoundEvent::Start { ch, lump, vol, sep, pitch } => {
                    let data = cache.entry(lump).or_insert_with(|| Arc::new(g.wad.lump(lump).to_vec())).clone();
                    self.voices[ch] = parse_sfx(&data).map(|(rate, s, e)| {
                        // the sound lasts (2 - pitch / 128) times as long
                        let speed = 128.0 / (256.0 - pitch as f64).max(1.0);
                        let step = (rate as f64 / OUT_RATE as f64 * speed * 4294967296.0) as u64;
                        let (l, r) = side_volumes(vol, sep);
                        Voice { data, start: s, end: e, pos: 0, step, left: l, right: r }
                    });
                }
                SoundEvent::Stop { ch } => self.voices[ch] = None,
                SoundEvent::Update { ch, vol, sep } => {
                    if let Some(v) = self.voices[ch].as_mut() {
                        let (l, r) = side_volumes(vol, sep);
                        v.left = l;
                        v.right = r;
                    }
                }
            }
        }
    }
}
