// Sound starts (chapter 11). Only audibility matters for the game: an audible start makes one display draw.
use crate::defs::*;
use crate::fixed::*;
use crate::game::G;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    None,
    Mobj(u32),
    Sector(u32),
    Switch(u32),
}

#[derive(Clone, Copy)]
pub struct Channel {
    pub sfx: i32,
    pub origin: Origin,
    pub active: bool,
}

pub struct SoundState {
    pub channels: Vec<Channel>,
}

impl SoundState {
    pub fn new() -> Self {
        SoundState { channels: vec![Channel { sfx: 0, origin: Origin::None, active: false }; 8] }
    }
}

const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;

impl G {
    fn origin_pos(&self, o: Origin) -> Option<(Fixed, Fixed)> {
        match o {
            Origin::None => None,
            Origin::Mobj(m) => {
                let t = &self.mobjs[m as usize];
                Some((t.x, t.y))
            }
            Origin::Sector(s) => {
                let s = &self.sectors[s as usize];
                Some((s.soundorg_x, s.soundorg_y))
            }
            Origin::Switch(i) => {
                let i = i as usize;
                let x = if i + 1 < self.buttonlist.len() { self.buttonlist[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    /// Volume of a sound from origin for the listener; <= 0 means not audible.
    pub fn sound_volume(&self, origin: Origin) -> i32 {
        let v = self.snd_sfxvolume * 8;
        let listener = self.players[self.consoleplayer].mo;
        if let Origin::Mobj(m) = origin {
            if m == listener {
                return v.max(1);
            }
        }
        let pos = match self.origin_pos(origin) {
            None => return v.max(1),
            Some(p) => p,
        };
        if listener == NONE || listener as usize >= self.mobjs.len() {
            return v.max(1);
        }
        let l = &self.mobjs[listener as usize];
        let adx = l.x.wrapping_sub(pos.0).wrapping_abs();
        let ady = l.y.wrapping_sub(pos.1).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > S_CLIPPING_DIST {
            return 0;
        }
        if dist < S_CLOSE_DIST {
            v
        } else if self.gamemap == 8 {
            if dist > S_CLIPPING_DIST {
                dist = S_CLIPPING_DIST;
            }
            15 + ((v - 15) * (S_CLIPPING_DIST.wrapping_sub(dist) >> FRACBITS)) / 1000
        } else {
            (v * (S_CLIPPING_DIST.wrapping_sub(dist) >> FRACBITS)) / 1000
        }
    }

    pub fn start_sound(&mut self, origin: Origin, sfx: i32) {
        if !(1..=109).contains(&sfx) {
            crate::fatal(&format!("Bad sfx #: {}", sfx));
        }
        let vol = self.sound_volume(origin);
        if vol <= 0 {
            return;
        }
        if sfx != crate::data::SFX_ITEMUP && sfx != crate::data::SFX_TINK {
            self.rng.m_random();
        }
        crate::audio::start(self, origin, sfx, vol);
    }

    pub fn stop_sound(&mut self, origin: Origin) {
        crate::audio::stop(self, origin);
    }

    pub fn sound_start_level(&mut self) {
        crate::audio::stop_all(self);
    }

    pub fn start_music(&mut self, m: i32, _looping: bool) {
        self.mus_playing = m;
    }
}
