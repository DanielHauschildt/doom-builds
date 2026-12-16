//! Which sounds start and how loud they are (chapter 11 §1 to §5). Producing samples is the business of `audio`.
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Org {
    None,
    Mobj(usize),
    Sector(usize),
    Button(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Chan {
    pub sfx: i32,
    pub org: Org,
    pub vol: i32,
    pub sep: i32,
    /// a number of its own for each sound started
    pub serial: u32,
    /// display time at which it is over
    pub end: i32,
}

pub struct Sound {
    pub chan: Vec<Option<Chan>>,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub serial: u32,
    /// 35ths of a second, also counted while no tics run
    pub now: i32,
    /// length in 35ths of a second, per sound
    pub len: Vec<i32>,
}

impl Default for Sound {
    fn default() -> Self {
        Sound { chan: vec![None; 8], sfx_volume: 8, music_volume: 8, serial: 0, now: 0, len: vec![] }
    }
}

/// The samples of a sound lump and their rate, if it is valid.
pub fn samples(d: &[u8]) -> Option<(&[u8], i32)> {
    if d.len() < 8 || d[0] != 3 || d[1] != 0 {
        return None;
    }
    let rate = u16::from_le_bytes([d[2], d[3]]) as i32;
    let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    if c > d.len() - 8 || c <= 48 || rate == 0 {
        return None;
    }
    Some((&d[8 + 16..8 + c - 16], rate))
}

const CLIPDIST: i32 = 1200 * FU;

impl Game {
    pub fn init_sound(&mut self) {
        self.snd.len = tables::SFX
            .iter()
            .map(|s| self.wad.get(&format!("DS{}", s.0)).and_then(samples).map_or(0, |(d, r)| (d.len() as i32 * 35 + r - 1) / r))
            .collect();
    }

    fn org_pos(&self, o: Org) -> (i32, i32) {
        match o {
            Org::None => (0, 0),
            Org::Mobj(m) => (self.mo[m].x, self.mo[m].y),
            Org::Sector(s) => self.sectors[s].org,
            Org::Button(i) => (self.buttons.get(i + 1).map_or(0, |b| b.timer), 0),
        }
    }

    /// Volume and direction, or None if it isn't audible.
    fn adjust(&self, o: Org) -> Option<(i32, i32)> {
        let v = self.snd.sfx_volume * 8;
        let l = self.players[self.consoleplayer].mo;
        if l == NONE || l >= self.mo.len() {
            return None;
        }
        let l = &self.mo[l];
        let (x, y) = self.org_pos(o);
        let mut d = approx_dist(l.x.wrapping_sub(x), l.y.wrapping_sub(y));
        if self.map != 8 && d > CLIPDIST {
            return None;
        }
        let an = angle_to(l.x, l.y, x, y);
        let rel = if an > l.angle { an.wrapping_sub(l.angle) } else { an.wrapping_sub(l.angle).wrapping_sub(1) };
        let sep = 128 - (fmul(96 * FU, sin(rel)) >> 16);
        let vol = if d < 200 * FU {
            v
        } else if self.map == 8 {
            d = d.min(CLIPDIST);
            15 + (v - 15) * ((CLIPDIST - d) >> 16) / 1000
        } else {
            v * ((CLIPDIST - d) >> 16) / 1000
        };
        (vol > 0).then_some((vol, sep))
    }

    pub fn sound(&mut self, org: Org, id: i32) {
        if !(1..109).contains(&id) {
            fatal(&format!("Bad sfx #: {id}"));
        }
        let me = self.players[self.consoleplayer].mo;
        let (mut vol, mut sep) = (self.snd.sfx_volume * 8, 128);
        if org != Org::None && org != Org::Mobj(me) {
            match self.adjust(org) {
                None => return,
                Some((v, s)) => {
                    vol = v;
                    sep = s;
                }
            }
            if me != NONE && me < self.mo.len() && self.org_pos(org) == (self.mo[me].x, self.mo[me].y) {
                sep = 128;
            }
        }
        if id != sfx::ITEMUP && id != sfx::TINK {
            self.mrandom();
        }
        self.stop_sound(org);
        let prio = tables::SFX[id as usize].1;
        let c = self.snd.chan.iter().position(|c| c.is_none()).or_else(|| {
            self.snd.chan.iter().position(|c| c.is_some_and(|c| tables::SFX[c.sfx as usize].1 >= prio))
        });
        let Some(c) = c else { return };
        self.snd.serial += 1;
        let end = self.snd.now + self.snd.len.get(id as usize).copied().unwrap_or(0);
        self.snd.chan[c] = Some(Chan { sfx: id, org, vol, sep, serial: self.snd.serial, end });
    }

    pub fn stop_sound(&mut self, org: Org) {
        if let Some(c) = self.snd.chan.iter_mut().find(|c| c.is_some_and(|c| c.org == org)) {
            *c = None;
        }
    }
    pub fn stop_all_sounds(&mut self) {
        self.snd.chan.iter_mut().for_each(|c| *c = None);
    }

    /// Once per displayed picture (§4). `steps`: 35ths of a second since the last time.
    pub fn update_sounds(&mut self, steps: i32) {
        self.snd.now += steps;
        let me = self.players[self.consoleplayer].mo;
        for i in 0..self.snd.chan.len() {
            let Some(c) = self.snd.chan[i] else { continue };
            if c.end <= self.snd.now {
                self.snd.chan[i] = None;
            } else if c.org != Org::None && c.org != Org::Mobj(me) {
                self.snd.chan[i] = self.adjust(c.org).map(|(vol, sep)| Chan { vol, sep, ..c });
            }
        }
    }

    // ---- music (§5) ----

    pub fn change_music(&mut self, num: i32, looping: bool) {
        if !(1..68).contains(&num) {
            fatal(&format!("Bad music number {num}"));
        }
        if self.music.is_some_and(|m| m.0 == num) {
            return;
        }
        if self.wad.find(&format!("D_{}", tables::MUSIC[num as usize])).is_none() {
            fatal(&format!("W_GetNumForName: D_{} not found!", tables::MUSIC[num as usize]));
        }
        self.music = Some((num, looping));
        self.music_serial += 1;
        self.music_paused = false;
    }
    pub fn music_by_name(&mut self, name: &str, looping: bool) {
        if let Some(n) = tables::MUSIC.iter().position(|m| *m == name) {
            self.change_music(n as i32, looping);
        }
    }
    pub fn start_level_music(&mut self) {
        let base = |n: &str| tables::MUSIC.iter().position(|m| *m == n).unwrap() as i32;
        let n = if self.doom2() {
            base("runnin") + self.map - 1
        } else if self.episode < 4 {
            base("e1m1") + (self.episode - 1) * 9 + self.map - 1
        } else {
            base(["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"][(self.map - 1).clamp(0, 8) as usize])
        };
        self.music_paused = false;
        self.change_music(n, true);
    }
}
