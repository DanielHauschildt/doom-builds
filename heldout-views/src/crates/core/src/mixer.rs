//! Chapter 11 §6: mixes the sound effects. Pure calculation; a device or a file takes the samples.
use crate::sound::SndCmd;
use crate::tables::SOUNDS;
use crate::wad::{i32le, Wad};
use std::collections::HashMap;
use std::rc::Rc;

struct Voice { data: Rc<Vec<u8>>, pos: u64, step: u64, left: i32, right: i32 }
pub struct Mixer { rate: u32, voices: Vec<Option<Voice>>, cache: HashMap<i32, Option<(Rc<Vec<u8>>, u32)>> }

impl Mixer {
    pub fn new(rate: u32) -> Mixer { Mixer { rate, voices: Vec::new(), cache: HashMap::new() } }
    fn load(&mut self, wad: &Wad, sfx: i32) -> Option<(Rc<Vec<u8>>, u32)> {
        self.cache.entry(sfx).or_insert_with(|| {
            let d = wad.lump(&format!("DS{}", SOUNDS[sfx as usize].name));
            if d.len() < 8 || d[0] != 3 || d[1] != 0 {
                return None;
            }
            let n = i32le(d, 4);
            if n <= 48 || n as usize > d.len() - 8 {
                return None;
            }
            Some((Rc::new(d[8 + 16..8 + n as usize - 16].to_vec()), u16::from_le_bytes([d[2], d[3]]) as u32))
        }).clone()
    }
    fn gains(vol: i32, sep: i32) -> (i32, i32) { ((254 - sep) * vol / 127, sep * vol / 127) }
    /// Carries out the commands of the game. Returns the channels that are free at once (invalid sounds).
    pub fn command(&mut self, wad: &Wad, c: SndCmd) -> u64 {
        match c {
            SndCmd::Start { ch, sfx, vol, sep, pitch } => {
                if self.voices.len() <= ch {
                    self.voices.resize_with(ch + 1, || None);
                }
                let Some((data, rate)) = self.load(wad, sfx) else {
                    self.voices[ch] = None;
                    return 1 << (ch & 63);
                };
                let (left, right) = Self::gains(vol, sep);
                // the sound lasts (2 − pitch ÷ 128) times as long
                let long = (256 - pitch.clamp(0, 255)) as u64;
                let step = ((rate as u64) << 32) * 128 / long / self.rate as u64;
                self.voices[ch] = Some(Voice { data, pos: 0, step, left, right });
            }
            SndCmd::Update { ch, vol, sep } => {
                if let Some(Some(v)) = self.voices.get_mut(ch) {
                    (v.left, v.right) = Self::gains(vol, sep);
                }
            }
            SndCmd::Stop { ch } => {
                if let Some(v) = self.voices.get_mut(ch) {
                    *v = None;
                }
            }
            _ => {}
        }
        0
    }
    /// Fills `out` with left and right samples in turn. Returns the channels whose sound has ended.
    pub fn mix(&mut self, out: &mut [i16]) -> u64 {
        let mut sum = vec![0i32; out.len()];
        let mut done = 0;
        for (ch, slot) in self.voices.iter_mut().enumerate().take(16) {
            let Some(v) = slot else { continue };
            let n = v.data.len();
            for s in sum.chunks_exact_mut(2) {
                let i = (v.pos >> 32) as usize;
                if i >= n {
                    break;
                }
                let a = v.data[i] as i32 - 128;
                let b = v.data.get(i + 1).map_or(0, |&b| b as i32 - 128);
                let f = (v.pos >> 24 & 255) as i32;
                let x = a * 256 + (b - a) * f;
                s[0] += x * v.left / 255;
                s[1] += x * v.right / 255;
                v.pos += v.step;
            }
            if (v.pos >> 32) as usize >= n {
                done |= 1 << ch;
                *slot = None;
            }
        }
        for (o, s) in out.iter_mut().zip(sum) {
            *o = s.clamp(-32768, 32767) as i16;
        }
        done
    }
}
