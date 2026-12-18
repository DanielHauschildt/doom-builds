//! Sound effects and music bookkeeping (chapter 11).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct Channel {
    pub sfx: i32,
    pub origin: SoundOrigin,
    pub priority: i32,
    pub vol: i32,
    pub sep: i32,
    pub data: Option<Rc<Vec<u8>>>,
    pub rate: u32,
    pub pos: u64, // 32.32 position in samples
    pub end: usize,
    pub step: u64,
}

pub struct SoundState {
    pub sfx_volume: i32,   // setting 0..15
    pub music_volume: i32, // setting 0..15
    pub numchannels: usize,
    pub channels: Vec<Option<Channel>>,
    pub mus_playing: i32,
    pub mus_looping: bool,
    pub mus_paused: bool,
    pub enabled: bool,
    pub pitchshift: bool,
    pub output_rate: u32,
    pub cache: std::collections::HashMap<i32, Option<(Rc<Vec<u8>>, u32, usize, usize)>>,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            sfx_volume: 8,
            music_volume: 8,
            numchannels: 8,
            channels: vec![None; 8],
            mus_playing: 0,
            mus_looping: false,
            mus_paused: false,
            enabled: false,
            pitchshift: false,
            output_rate: 44100,
            cache: Default::default(),
        }
    }
}

const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;

impl Game {
    fn origin_pos(&self, o: SoundOrigin) -> Option<(Fixed, Fixed)> {
        match o {
            SoundOrigin::None => None,
            SoundOrigin::Mobj(m) => Some((self.mobjs[m].x, self.mobjs[m].y)),
            SoundOrigin::Sector(s) => Some(self.sectors[s].soundorg),
            SoundOrigin::Button(i) => Some(self.button_sound_pos(i)),
        }
    }

    fn listener(&self) -> Option<usize> { self.players[self.consoleplayer].mo }

    /// S_AdjustSoundParams: returns (audible, vol, sep)
    fn adjust_sound_params(&self, lis: usize, src: (Fixed, Fixed)) -> (bool, i32, i32) {
        let v = self.sound.sfx_volume * 8;
        let l = &self.mobjs[lis];
        let adx = (l.x.wrapping_sub(src.0)).wrapping_abs();
        let ady = (l.y.wrapping_sub(src.1)).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > S_CLIPPING_DIST { return (false, 0, 128); }
        let mut angle = point_to_angle2(l.x, l.y, src.0, src.1);
        if angle > l.angle { angle = angle.wrapping_sub(l.angle); } else { angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(l.angle)); }
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine((angle >> ANGLETOFINESHIFT) as usize)) >> FRACBITS);
        let vol = if dist < S_CLOSE_DIST {
            v
        } else if self.gamemap == 8 {
            if dist > S_CLIPPING_DIST { dist = S_CLIPPING_DIST; }
            15 + ((v - 15) * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / 1000
        } else {
            (v * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / 1000
        };
        (vol > 0, vol, sep)
    }

    pub fn start_sound(&mut self, origin: SoundOrigin, sfx: i32) {
        if sfx < 1 || sfx > 109 { fatal(&format!("Bad sfx #: {}", sfx)); }
        // 109 passes the check but has no entry in the table (11 §3): nothing to play
        if sfx as usize >= S_SFX.len() { return; }
        let info = &S_SFX[sfx as usize];
        let mut volume = self.sound.sfx_volume * 8;
        let mut priority = info.priority;
        let mut data_sfx = sfx;
        if info.link >= 0 {
            volume += info.volume;
            if volume < 1 { return; }
            if volume > self.sound.sfx_volume * 8 { volume = self.sound.sfx_volume * 8; }
            data_sfx = info.link;
            priority = info.priority;
        }
        let mut sep = 128;
        let lis = self.listener();
        let is_listener = matches!(origin, SoundOrigin::Mobj(m) if Some(m) == lis);
        if origin != SoundOrigin::None && !is_listener {
            if let (Some(l), Some(p)) = (lis, self.origin_pos(origin)) {
                let (aud, v, s) = self.adjust_sound_params(l, p);
                if p.0 == self.mobjs[l].x && p.1 == self.mobjs[l].y { sep = 128; } else { sep = s; }
                if !aud { return; }
                volume = v;
            }
        }
        // display draw for the pitch
        if sfx != SFX_ITEMUP && sfx != SFX_TINK {
            let _ = self.rng.m_random();
        }
        // stop the sound of the same source
        for c in self.sound.channels.iter_mut() {
            if let Some(ch) = c {
                if ch.origin == origin { *c = None; break; }
            }
        }
        // choose a channel
        let n = self.sound.numchannels;
        let mut slot = None;
        for i in 0..n {
            if self.sound.channels[i].is_none() { slot = Some(i); break; }
        }
        if slot.is_none() {
            for i in 0..n {
                if let Some(ch) = &self.sound.channels[i] {
                    if ch.priority >= priority { slot = Some(i); break; }
                }
            }
        }
        let slot = match slot { Some(s) => s, None => return };
        let data = self.sound_data(data_sfx);
        let (d, rate, start, end) = match data { Some(t) => (Some(t.0), t.1, t.2, t.3), None => (None, 11025, 0, 0) };
        let step = ((rate as u64) << 32) / self.sound.output_rate as u64;
        self.sound.channels[slot] = Some(Channel { sfx, origin, priority, vol: volume, sep, data: d, rate, pos: (start as u64) << 32, end, step });
    }

    fn sound_data(&mut self, sfx: i32) -> Option<(Rc<Vec<u8>>, u32, usize, usize)> {
        if !self.sound.enabled { return None; }
        if let Some(c) = self.sound.cache.get(&sfx) { return c.clone(); }
        let name = format!("DS{}", S_SFX[sfx as usize].name.to_uppercase());
        let lump = match self.wad.check_num(&name) { Some(l) => l, None => fatal(&format!("W_GetNumForName: {} not found!", name)) };
        let data = self.wad.lump(lump).to_vec();
        let mut res = None;
        if data.len() >= 8 {
            let fmt = u16::from_le_bytes([data[0], data[1]]);
            let rate = u16::from_le_bytes([data[2], data[3]]) as u32;
            let c = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
            if fmt == 3 && c <= data.len() - 8 && c > 48 {
                res = Some((Rc::new(data.clone()), rate.max(1), 8usize + 16, 8 + c - 16));
            }
        }
        self.sound.cache.insert(sfx, res.clone());
        res
    }

    pub fn stop_sound_origin(&mut self, origin: SoundOrigin) {
        for c in self.sound.channels.iter_mut() {
            if let Some(ch) = c {
                if ch.origin == origin { *c = None; break; }
            }
        }
    }

    /// S_UpdateSounds: once per displayed picture.
    pub fn update_sounds(&mut self) {
        let lis = self.listener();
        for i in 0..self.sound.channels.len() {
            let ch = match &self.sound.channels[i] { Some(c) => c.clone(), None => continue };
            if ch.data.is_none() || (ch.pos >> 32) as usize >= ch.end {
                self.sound.channels[i] = None;
                continue;
            }
            let is_listener = matches!(ch.origin, SoundOrigin::Mobj(m) if Some(m) == lis);
            if ch.origin == SoundOrigin::None || is_listener { continue; }
            if let (Some(l), Some(p)) = (lis, self.origin_pos(ch.origin)) {
                let (aud, v, s) = self.adjust_sound_params(l, p);
                if !aud { self.sound.channels[i] = None; } else if let Some(c) = &mut self.sound.channels[i] { c.vol = v; c.sep = s; }
            }
        }
    }

    /// Mix `frames` stereo frames into `out`.
    pub fn mix_sound(&mut self, frames: usize, out: &mut Vec<i16>) {
        let mut acc = vec![0i32; frames * 2];
        for c in self.sound.channels.iter_mut() {
            let ch = match c { Some(ch) => ch, None => continue };
            let data = match &ch.data { Some(d) => d.clone(), None => continue };
            let left = (254 - ch.sep) * ch.vol / 127;
            let right = ch.sep * ch.vol / 127;
            for f in 0..frames {
                let idx = (ch.pos >> 32) as usize;
                if idx >= ch.end { break; }
                let s = data[idx] as i32 - 128;
                acc[f * 2] += s * left;
                acc[f * 2 + 1] += s * right;
                ch.pos += ch.step;
            }
        }
        for v in acc { out.push((v).clamp(-32768, 32767) as i16); }
    }

    pub fn change_music(&mut self, num: i32, looping: bool) {
        if num < 1 || num > 67 { fatal(&format!("Bad music number {}", num)); }
        if self.sound.mus_playing == num { return; }
        let name = format!("D_{}", MUSNAMES[num as usize].to_uppercase());
        if self.wad.check_num(&name).is_none() { fatal(&format!("W_GetNumForName: {} not found!", name)); }
        self.sound.mus_playing = num;
        self.sound.mus_looping = looping;
        self.sound.mus_paused = false;
    }

    pub fn pause_sound(&mut self) { self.sound.mus_paused = true; }
    pub fn resume_sound(&mut self) { self.sound.mus_paused = false; }

    /// S_Start: at the start of a level.
    pub fn s_start(&mut self) {
        for c in self.sound.channels.iter_mut() { *c = None; }
        self.sound.mus_paused = false;
        let mnum = if self.is_doom2() {
            MUS_RUNNIN + self.gamemap - 1
        } else if self.gameepisode < 4 {
            MUS_E1M1 + (self.gameepisode - 1) * 9 + self.gamemap - 1
        } else {
            let spmus = [MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5, MUS_E1M9];
            spmus[(self.gamemap - 1).clamp(0, 8) as usize]
        };
        self.change_music(mnum, true);
    }
}
