//! Sound decisions (chapter 11 §1-§4). The mixing itself is done by the window module.
use super::*;
use crate::data::SOUNDS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin { None, Mobj(Mid), Sector(usize), Button(usize) }

#[derive(Clone, Copy, Debug)]
pub struct Channel {
    pub sfx: usize,
    pub origin: Origin,
    pub end_tic: i64,
    pub vol: i32,
    pub sep: i32,
    /// increases with each start, so the mixer knows a channel got a new sound
    pub serial: u64,
}

#[derive(Clone, Debug)]
pub struct SoundState {
    pub channels: Vec<Option<Channel>>,
    pub sfx_volume: i32,   // setting 0..15
    pub music_volume: i32, // setting 0..15
    pub serial: u64,
    pub music: Option<(usize, bool)>,
    pub music_serial: u64,
    pub music_paused: bool,
    /// a monotone clock for ending sounds, in tics of real time
    pub clock: i64,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState { channels: vec![None; 8], sfx_volume: 8, music_volume: 8, serial: 0, music: None, music_serial: 0, music_paused: false, clock: 0 }
    }
}

impl Game {
    fn listener(&self) -> Option<(Fixed, Fixed, Angle, Mid)> {
        let p = self.consoleplayer;
        let mo = self.players[p].mo?;
        let m = &self.mobjs[mo];
        // VARIANT §7.5: the listener faces the angle of its piece + 90°
        let a = if self.players[p].route.valid && self.is_route_body(mo).is_some() { self.route_piece_angle(p).wrapping_add(ANG90) } else { m.angle };
        Some((m.x, m.y, a, mo))
    }

    pub fn origin_pos(&self, o: Origin) -> Option<(Fixed, Fixed)> {
        match o {
            Origin::None => None,
            Origin::Mobj(m) => Some((self.mobjs[m].x, self.mobjs[m].y)),
            Origin::Sector(s) => Some(self.lv.sectors[s].soundorg),
            Origin::Button(i) => Some(self.button_sound_pos(i)),
        }
    }

    /// Volume and direction of §2.2/§2.3; None if not audible.
    fn adjust(&self, lx: Fixed, ly: Fixed, la: Angle, sx: Fixed, sy: Fixed) -> Option<(i32, i32)> {
        let v = self.snd.sfx_volume * 8;
        let dist = approx_distance((lx.wrapping_sub(sx)).wrapping_abs(), (ly.wrapping_sub(sy)).wrapping_abs());
        let clip = 1200 * FRACUNIT;
        let map8 = self.gamemap == 8;
        if !map8 && dist > clip { return None; }
        let mut angle = point_to_angle2(lx, ly, sx, sy);
        if angle > la { angle = angle.wrapping_sub(la); } else { angle = angle.wrapping_add(0xffffffffu32.wrapping_sub(la)); }
        let s = finesine((angle >> 19) as usize);
        let sep = 128 - ((96i64 * s as i64) >> 16) as i32;
        let vol = if dist < 200 * FRACUNIT { v } else if map8 {
            let d = dist.min(clip);
            15 + ((v - 15) * ((clip - d) >> FRACBITS)) / 1000
        } else {
            (v * ((clip - dist) >> FRACBITS)) / 1000
        };
        if vol > 0 { Some((vol, sep)) } else { None }
    }

    pub fn start_sound(&mut self, mo: Option<Mid>, sfx: i32) {
        let o = match mo { Some(m) => Origin::Mobj(m), None => Origin::None };
        self.start_sound_at(o, sfx);
    }

    pub fn start_sound_at(&mut self, origin: Origin, sfx: i32) {
        if !(1..=108).contains(&sfx) { crate::fatal(&format!("Bad sfx #: {sfx}")); }
        let sfx = sfx as usize;
        let def = &SOUNDS[sfx];
        let mut volume = self.snd.sfx_volume * 8;
        if def.link >= 0 {
            volume += def.volume;
            if volume < 1 { return; }
            if volume > self.snd.sfx_volume * 8 { volume = self.snd.sfx_volume * 8; }
        }
        let mut sep = 128;
        let lis = self.listener();
        let is_listener = matches!((origin, lis), (Origin::Mobj(m), Some((_, _, _, l))) if m == l);
        if origin != Origin::None && !is_listener {
            match (lis, self.origin_pos(origin)) {
                (Some((lx, ly, la, _)), Some((sx, sy))) => {
                    match self.adjust(lx, ly, la, sx, sy) {
                        Some((v, s)) => { volume = v; sep = if sx == lx && sy == ly { 128 } else { s }; }
                        None => return,
                    }
                }
                // no listener body: heard as if from nowhere
                _ => {}
            }
        }
        if sfx != 32 && sfx != 87 { self.rng.m(); }
        if self.res.sound_len[sfx] == -2 {
            let src = if def.link >= 0 { SOUNDS[def.link as usize].name } else { def.name };
            crate::fatal(&format!("W_GetNumForName: DS{} not found!", src.to_uppercase()));
        }
        // step 5: same source
        if let Some(c) = self.snd.channels.iter().position(|c| c.map(|c| c.origin == origin).unwrap_or(false)) {
            self.snd.channels[c] = None;
        }
        // step 6
        let n = self.snd.channels.len();
        let mut cnum = self.snd.channels.iter().position(|c| c.is_none());
        if cnum.is_none() {
            let pr = def.priority;
            cnum = (0..n).find(|&i| SOUNDS[self.snd.channels[i].unwrap().sfx].priority >= pr);
        }
        let cnum = match cnum { Some(c) => c, None => return };
        let len = self.res.sound_len[sfx].max(0) as i64;
        self.snd.serial += 1;
        self.snd.channels[cnum] = Some(Channel { sfx, origin, end_tic: self.snd.clock + (len * 35 + 11024) / 11025, vol: volume, sep, serial: self.snd.serial });
    }

    pub fn stop_sound_of(&mut self, mo: Mid) {
        for c in self.snd.channels.iter_mut() {
            if c.map(|c| c.origin == Origin::Mobj(mo)).unwrap_or(false) { *c = None; }
        }
    }

    pub fn stop_all_sounds(&mut self) {
        for c in self.snd.channels.iter_mut() { *c = None; }
    }

    /// §4: once per picture.
    pub fn update_sounds(&mut self) {
        let lis = self.listener();
        for i in 0..self.snd.channels.len() {
            let c = match self.snd.channels[i] { Some(c) => c, None => continue };
            if self.snd.clock >= c.end_tic || self.res.sound_len[c.sfx] < 0 { self.snd.channels[i] = None; continue; }
            let is_listener = matches!((c.origin, lis), (Origin::Mobj(m), Some((_, _, _, l))) if m == l);
            if c.origin == Origin::None || is_listener { continue; }
            if let (Some((lx, ly, la, _)), Some((sx, sy))) = (lis, self.origin_pos(c.origin)) {
                match self.adjust(lx, ly, la, sx, sy) {
                    Some((v, s)) => { let ch = self.snd.channels[i].as_mut().unwrap(); ch.vol = v; ch.sep = s; }
                    None => self.snd.channels[i] = None,
                }
            }
        }
    }

    /// Music changes (§5.1). `num` is the index in music.json.
    pub fn change_music(&mut self, num: usize, looping: bool) {
        if num < 1 || num > 67 { crate::fatal(&format!("Bad music number {num}")); }
        if let Some((cur, _)) = self.snd.music { if cur == num { return; } }
        let name = format!("D_{}", crate::data::MUSIC_NAMES[num].to_uppercase());
        if self.res.wad.find(&name).is_none() { crate::fatal(&format!("W_GetNumForName: {name} not found!")); }
        self.snd.music = Some((num, looping));
        self.snd.music_serial += 1;
        self.snd.music_paused = false;
    }

    pub fn music_num(name: &str) -> usize {
        crate::data::MUSIC_NAMES.iter().position(|m| *m == name).unwrap_or_else(|| panic!("unknown music {name}"))
    }
}
