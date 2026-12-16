//! Game-side sound logic and the software mixer (spec/11).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::wad::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    None,
    Mobj(Mo),
    Sector(usize),
    /// return sound of a switch button slot: lives at (almost) the map origin
    Button(usize),
}
#[derive(Clone, Copy)]
struct Channel {
    sfx: i32,
    origin: Origin,
    lump: usize,
    /// playing range of the lump and 16.16 read position relative to its start
    start: usize,
    len: u32,
    pos: u64,
    step: u32,
    left: i32,
    right: i32,
}
pub struct Sound {
    channels: Vec<Option<Channel>>,
    /// menu scale, 0..15
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub music: i32,
    pub music_looping: bool,
    pub music_paused: bool,
}
impl Sound {
    pub fn new(channels: usize) -> Sound {
        Sound {
            channels: vec![None; channels],
            sfx_volume: 8,
            music_volume: 8,
            music: 0,
            music_looping: false,
            music_paused: false,
        }
    }
    fn vol(&self) -> i32 {
        self.sfx_volume * 8
    }
    pub fn pause_music(&mut self, paused: bool) {
        self.music_paused = paused;
    }
    /// Mixes `n` stereo frames at 11025 Hz, appending to `out`.
    pub fn mix(&mut self, wad: &Wad, n: usize, out: &mut Vec<i16>) {
        let base = out.len();
        let mut acc = vec![[0i32; 2]; n];
        for c in self.channels.iter_mut().flatten() {
            let data = &wad.data(c.lump)[c.start..];
            for a in acc.iter_mut() {
                let i = (c.pos >> 16) as u32;
                if i >= c.len {
                    break;
                }
                let s = data[i as usize] as i32 - 128;
                a[0] += c.left * s * 256 / 127;
                a[1] += c.right * s * 256 / 127;
                c.pos += c.step as u64;
            }
        }
        out.reserve(n * 2);
        out.extend(acc.iter().flatten().map(|&v| v.clamp(-32768, 32767) as i16));
        debug_assert_eq!(out.len(), base + n * 2);
    }
}
impl Channel {
    fn playing(&self) -> bool {
        ((self.pos >> 16) as u32) < self.len
    }
    fn set_pan(&mut self, vol: i32, sep: i32) {
        let s = sep + 1;
        self.left = (vol - ((vol * s * s) >> 16)).clamp(0, 127);
        self.right = (vol - ((vol * (s - 257) * (s - 257)) >> 16)).clamp(0, 127);
    }
}

impl Game {
    fn sound_pos(&self, o: Origin) -> (i32, i32) {
        match o {
            Origin::None => (0, 0),
            Origin::Mobj(m) => (self.mobjs[m].x, self.mobjs[m].y),
            Origin::Sector(s) => self.sectors[s].soundorg,
            Origin::Button(i) => (self.sp.buttons.get(i + 1).map_or(0, |b| b.timer), 0),
        }
    }
    fn listener(&self) -> Option<Mo> {
        self.players[self.consoleplayer].mo.filter(|&m| m < self.mobjs.len())
    }
    /// S_AdjustSoundParams: (volume, separation), or None if inaudible.
    fn sound_params(&self, listener: Mo, o: Origin) -> Option<(i32, i32)> {
        const CLIP: i32 = 1200 << 16;
        const CLOSE: i32 = 200 << 16;
        const ATTEN: i32 = 1000;
        let l = &self.mobjs[listener];
        let (sx, sy) = self.sound_pos(o);
        let adx = abs32(l.x - sx);
        let ady = abs32(l.y - sy);
        let mut dist = adx + ady - (adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > CLIP {
            return None;
        }
        let a = point_to_angle(l.x, l.y, sx, sy);
        let a = if a > l.angle { a - l.angle } else { a + (0xFFFF_FFFF - l.angle) };
        let sep = 128 - (fixed_mul(96 << 16, sin(a)) >> 16);
        let snd = self.snd.vol();
        let vol = if dist < CLOSE {
            snd
        } else if self.gamemap == 8 {
            dist = dist.min(CLIP);
            15 + (snd - 15) * ((CLIP - dist) >> 16) / ATTEN
        } else {
            snd * ((CLIP - dist) >> 16) / ATTEN
        };
        (vol > 0).then_some((vol, sep))
    }
    pub fn s_start_sound(&mut self, origin: Origin, sfx: i32) {
        if sfx < 1 || sfx as usize >= SFXINFO.len() {
            fatal(&format!("Bad sfx #: {sfx}"));
        }
        let info = &SFXINFO[sfx as usize];
        let mut vol = self.snd.vol();
        if info.link != SFX_NONE {
            vol += info.volume;
            if vol < 1 {
                return;
            }
            vol = vol.min(self.snd.vol());
        }
        let mut sep = 128;
        if let Some(l) = self.listener() {
            if origin != Origin::None && origin != Origin::Mobj(l) {
                let Some((v, s)) = self.sound_params(l, origin) else { return };
                vol = v;
                sep = if self.sound_pos(origin) == (self.mobjs[l].x, self.mobjs[l].y) { 128 } else { s };
            }
        }
        // Pitch variation: the result is unused (v1.9 does not shift pitch), the RNG use is not.
        if sfx != SFX_ITEMUP && sfx != SFX_TINK {
            self.m_random();
        }
        self.s_stop_sound(origin);
        // S_getChannel
        let ch = &mut self.snd.channels;
        let mut slot = None;
        for i in 0..ch.len() {
            match &ch[i] {
                None => slot = Some(i),
                Some(c) if origin != Origin::None && c.origin == origin => slot = Some(i),
                _ => continue,
            }
            break;
        }
        let prio = |s: i32| SFXINFO[s as usize].priority;
        let Some(slot) = slot.or_else(|| ch.iter().position(|c| prio(c.as_ref().unwrap().sfx) >= info.priority)) else {
            return;
        };
        ch[slot] = None;
        // These never overlap themselves.
        if matches!(sfx, SFX_SAWUP | SFX_SAWIDL | SFX_SAWFUL | SFX_SAWHIT | SFX_STNMOV | SFX_PISTOL) {
            if let Some(c) = ch.iter_mut().flatten().find(|c| c.sfx == sfx && c.playing()) {
                c.len = 0;
            }
        }
        let name = if info.link != SFX_NONE { SFXINFO[info.link as usize].name } else { info.name };
        let lump = self.wad.get(&format!("DS{name}"));
        let d = self.wad.data(lump);
        let mut c = Channel { sfx, origin, lump, start: 24, len: 0, pos: 0, step: 1 << 16, left: 0, right: 0 };
        if d.len() >= 8 && i16at(d, 0) == 3 {
            let rate = i16at(d, 2) as u16 as u32;
            let count = i32at(d, 4);
            if count > 48 && count as usize <= d.len() - 8 {
                c.len = count as u32 - 32;
                c.step = (rate << 16) / 11025;
            }
        }
        c.set_pan(vol, sep);
        self.snd.channels[slot] = Some(c);
    }
    pub fn s_stop_sound(&mut self, origin: Origin) {
        if let Some(c) = self.snd.channels.iter_mut().find(|c| matches!(c, Some(c) if c.origin == origin)) {
            *c = None;
        }
    }
    /// S_UpdateSounds: once per frame.
    pub fn s_update_sounds(&mut self) {
        let listener = self.listener();
        for i in 0..self.snd.channels.len() {
            let Some(mut c) = self.snd.channels[i] else { continue };
            let mut keep = c.playing();
            if keep {
                let info = &SFXINFO[c.sfx as usize];
                let mut p = Some((self.snd.vol(), 128));
                if info.link != SFX_NONE {
                    let v = (self.snd.vol() + info.volume).min(self.snd.vol());
                    p = (v >= 1).then_some((v, 128));
                }
                if let (Some(l), true) = (listener, p.is_some()) {
                    if c.origin != Origin::None && c.origin != Origin::Mobj(l) {
                        p = self.sound_params(l, c.origin);
                    }
                }
                match p {
                    Some((v, s)) => c.set_pan(v, s),
                    None => keep = false,
                }
            }
            self.snd.channels[i] = keep.then_some(c);
        }
    }
    pub fn s_start(&mut self) {
        self.snd.channels.iter_mut().for_each(|c| *c = None);
        self.snd.music_paused = false;
        let mnum = if self.commercial() {
            MUS_RUNNIN + self.gamemap - 1
        } else if self.gameepisode < 4 {
            MUS_E1M1 + (self.gameepisode - 1) * 9 + self.gamemap - 1
        } else {
            [MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5, MUS_E1M9]
                [(self.gamemap - 1).clamp(0, 8) as usize]
        };
        self.s_change_music(mnum, true);
    }
    pub fn s_change_music(&mut self, mus: i32, looping: bool) {
        if mus <= 0 || mus as usize >= MUSICNAMES.len() {
            fatal(&format!("Bad music number {mus}"));
        }
        if self.snd.music != mus {
            self.snd.music = mus;
            self.snd.music_looping = looping;
            self.snd.music_paused = false;
        }
    }
}
