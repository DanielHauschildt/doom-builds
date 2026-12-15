//! Sounds: choosing, loudness, mixing (spec chapter 11 sections 0 to 6).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::wad::*;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Src { Mobj(Id), Sector(usize), Button(usize), Nowhere }

struct Chan {
    src: Src,
    sfx: i32,
    priority: i32,
    vol: i32,
    sep: i32,
    /// position in samples, 16 fraction bits
    pos: u64,
    step: u64,
    data: Option<Rc<Vec<u8>>>,
}

pub struct Sound {
    chans: Vec<Option<Chan>>,
    cache: HashMap<i32, (u32, Option<Rc<Vec<u8>>>)>,
    /// false: only count the display draws
    pub enabled: bool,
    /// sound setting times 8
    pub volume: i32,
    /// the music that should play, and whether it repeats
    pub music: Option<(i32, bool)>,
    pub music_paused: bool,
    /// goes up whenever another track starts
    pub music_serial: u32,
}

impl Default for Sound {
    fn default() -> Sound {
        Sound {
            chans: (0..8).map(|_| None).collect(),
            cache: HashMap::new(),
            enabled: false,
            volume: 64,
            music: None,
            music_paused: false,
            music_serial: 0,
        }
    }
}

impl Game {
    pub fn sound_mobj(&mut self, m: Id, s: i32) {
        self.start_sound(Src::Mobj(m), s);
    }
    pub fn sound_sector(&mut self, sec: usize, s: i32) {
        self.start_sound(Src::Sector(sec), s);
    }
    pub fn sound_button(&mut self, b: usize, s: i32) {
        self.start_sound(Src::Button(b), s);
    }
    pub fn sound_none(&mut self, s: i32) {
        self.start_sound(Src::Nowhere, s);
    }
    pub fn stop_sound(&mut self, m: Id) {
        for c in self.snd.chans.iter_mut() {
            if c.as_ref().is_some_and(|c| c.src == Src::Mobj(m)) {
                *c = None;
                break;
            }
        }
    }
    pub fn set_channels(&mut self, n: i32) {
        self.snd.chans = (0..n.clamp(1, 64)).map(|_| None).collect();
    }

    fn source_pos(&self, s: Src) -> (i32, i32) {
        match s {
            Src::Mobj(m) => (self.m(m).x, self.m(m).y),
            Src::Sector(s) => (self.sectors[s].sx, self.sectors[s].sy),
            Src::Button(i) => (if i < 15 { self.buttons[i + 1].timer } else { 0 }, 0),
            Src::Nowhere => (0, 0),
        }
    }
    /// Volume and direction, or None if not audible.
    fn adjust(&self, listener: Id, s: Src) -> Option<(i32, i32)> {
        let l = self.m(listener);
        let (x, y) = self.source_pos(s);
        let v = self.snd.volume;
        let far = 1200 * FRACUNIT;
        let mut d = approx_distance(l.x.wrapping_sub(x), l.y.wrapping_sub(y));
        if self.map != 8 && d > far {
            return None;
        }
        let a = point_to_angle2(l.x, l.y, x, y);
        let a = if a > l.angle { a.wrapping_sub(l.angle) } else { a.wrapping_add(0xffff_ffff - l.angle) };
        let sep = 128 - (fmul(96 * FRACUNIT, sin_a(a)) >> 16);
        let vol = if d < 200 * FRACUNIT {
            v
        } else if self.map == 8 {
            d = d.min(far);
            15 + (v - 15) * ((far - d) >> 16) / 1000
        } else {
            v * ((far - d) >> 16) / 1000
        };
        (vol > 0).then_some((vol, sep))
    }

    fn start_sound(&mut self, src: Src, id: i32) {
        if !(1..=109).contains(&id) {
            crate::fatal(&format!("Bad sfx #: {}", id));
        }
        let mut volume = self.snd.volume;
        let def = &SOUNDS[(id as usize).min(108)];
        let mut pitch = 128;
        if def.link >= 0 {
            pitch = def.pitch;
            volume += def.volume;
            if volume < 1 {
                return;
            }
            volume = volume.min(self.snd.volume);
        }
        let mut sep = 128;
        let listener = self.players[self.consoleplayer].mo;
        if let Some(l) = listener {
            if src != Src::Nowhere && src != Src::Mobj(l) {
                match self.adjust(l, src) {
                    None => return,
                    Some((v, s)) => {
                        volume = v;
                        sep = if self.source_pos(src) == (self.m(l).x, self.m(l).y) { 128 } else { s };
                    }
                }
            }
        }
        if (SFX_SAWUP..=SFX_SAWHIT).contains(&id) {
            pitch += 8 - (self.mrnd() & 15);
        } else if id != SFX_ITEMUP && id != SFX_TINK {
            pitch += 16 - (self.mrnd() & 31);
        }
        if !self.snd.enabled {
            return;
        }
        if let Some(c) = self.snd.chans.iter_mut().find(|c| c.as_ref().is_some_and(|c| c.src == src)) {
            *c = None;
        }
        let slot = self.snd.chans.iter().position(|c| c.is_none()).or_else(|| {
            self.snd.chans.iter().position(|c| c.as_ref().is_some_and(|c| c.priority >= def.priority))
        });
        let slot = match slot {
            Some(s) => s,
            None => return,
        };
        let lump = if def.link >= 0 { def.link } else { id };
        let (rate, data) = self.sample(lump);
        let pitch = if self.params.pitchshift { pitch.clamp(0, 255) } else { 128 };
        // a sound lasts (2 - pitch / 128) times as long
        let step = ((rate as u64) << 16) / 11025 * 128 / (256 - pitch) as u64;
        self.snd.chans[slot] =
            Some(Chan { src, sfx: id, priority: def.priority, vol: volume, sep, pos: 0, step, data });
    }

    fn sample(&mut self, id: i32) -> (u32, Option<Rc<Vec<u8>>>) {
        if let Some(s) = self.snd.cache.get(&id) {
            return s.clone();
        }
        let d = self.wad.lump(&format!("DS{}", SOUNDS[id as usize].name));
        let mut r = (11025, None);
        if d.len() >= 8 {
            let n = rd32(d, 4) as u32 as usize;
            if rd16(d, 0) == 3 && n <= d.len() - 8 && n > 48 {
                r = (rd16(d, 2) as u16 as u32, Some(Rc::new(d[8 + 16..8 + n - 16].to_vec())));
            }
        }
        self.snd.cache.insert(id, r.clone());
        r
    }

    /// Once per picture, after the tics.
    pub fn update_sounds(&mut self) {
        if !self.snd.enabled {
            return;
        }
        let listener = self.players[self.consoleplayer].mo;
        for i in 0..self.snd.chans.len() {
            let (src, done) = match &self.snd.chans[i] {
                None => continue,
                Some(c) => (c.src, c.data.as_ref().is_none_or(|d| (c.pos >> 16) as usize >= d.len())),
            };
            if done {
                self.snd.chans[i] = None;
                continue;
            }
            let l = match listener {
                Some(l) if src != Src::Nowhere && src != Src::Mobj(l) => l,
                _ => continue,
            };
            match self.adjust(l, src) {
                None => self.snd.chans[i] = None,
                Some((v, s)) => {
                    let c = self.snd.chans[i].as_mut().unwrap();
                    c.vol = v;
                    c.sep = s;
                }
            }
        }
    }

    // ---- music ----
    pub fn start_music(&mut self, m: i32, repeat: bool) {
        if !(1..=67).contains(&m) {
            crate::fatal(&format!("Bad music number {}", m));
        }
        if self.snd.music.is_some_and(|(n, _)| n == m) {
            return;
        }
        let name = format!("D_{}", MUSIC[m as usize]);
        if self.wad.find(&name).is_none() {
            crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase()));
        }
        self.snd.music = Some((m, repeat));
        self.snd.music_paused = false;
        self.snd.music_serial += 1;
    }
    pub fn pause_music(&mut self) {
        self.snd.music_paused = true;
    }
    pub fn resume_music(&mut self) {
        self.snd.music_paused = false;
    }
    pub fn start_level_sounds(&mut self) {
        for c in self.snd.chans.iter_mut() {
            *c = None;
        }
        self.snd.music_paused = false;
        let m = if self.commercial() {
            MUS_RUNNIN + self.map - 1
        } else if self.episode < 4 {
            MUS_E1M1 + (self.episode - 1) * 9 + self.map - 1
        } else {
            let s = [(3, 4), (3, 2), (3, 3), (1, 5), (2, 7), (2, 4), (2, 6), (2, 5), (1, 9)][(self.map as usize - 1).min(8)];
            MUS_E1M1 + (s.0 - 1) * 9 + s.1 - 1
        };
        self.start_music(m, true);
    }
}

impl Sound {
    /// Mixes `n` sample frames (stereo, 11025 per second) onto `out`.
    pub fn mix(&mut self, out: &mut [i32], n: usize) {
        for c in self.chans.iter_mut().take(16).flatten() {
            let d = match &c.data {
                Some(d) => d,
                None => continue,
            };
            debug_assert!(c.sfx > 0);
            let left = (254 - c.sep) * c.vol / 127;
            let right = c.sep * c.vol / 127;
            for f in out.chunks_exact_mut(2).take(n) {
                let s = match d.get((c.pos >> 16) as usize) {
                    Some(&s) => (s as i32 - 128) * 256,
                    None => break,
                };
                f[0] += s * left / 255;
                f[1] += s * right / 255;
                c.pos += c.step;
            }
        }
    }
}
