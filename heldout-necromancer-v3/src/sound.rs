//! Sound effects (spec 11): the game-facing channel logic and an 11025 Hz stereo mixer.
use crate::game::*;
use crate::math::*;
use crate::tables::*;
use crate::wad::*;

const CLIP_DIST: i32 = 1200 << 16;
const CLOSE_DIST: i32 = 200 << 16;
const ATTENUATOR: i32 = 1000;
/// Sample frames mixed per tic (11025 / 35).
pub const FRAMES_PER_TIC: usize = 315;

#[derive(Clone, Copy)]
pub struct Channel { pub sfx: i32, pub origin: Origin, pub handle: u32 }

#[derive(Clone, Copy)]
struct Voice { id: i32, handle: u32, start: i32, lump: usize, pos: usize, end: usize, frac: u32, step: u32, left: i32, right: i32 }

pub struct Sound {
    pub enabled: bool, // mix audio at all (false with -nodraw)
    pub sfx_volume: i32, pub music_volume: i32, // menu scale 0..15
    pub channels: Vec<Option<Channel>>,
    voices: [Option<Voice>; 8],
    next_handle: u32,
    lumps: Vec<Option<usize>>,
    pub mus_playing: i32, pub mus_paused: bool,
}

impl Sound {
    pub fn new(wad: &Wad) -> Sound {
        Sound {
            enabled: false, sfx_volume: 8, music_volume: 8, channels: vec![None; 3], voices: [None; 8], next_handle: 100,
            lumps: SFXINFO.iter().map(|s| {
                let n = if s.link > 0 { SFXINFO[s.link as usize].name } else { s.name };
                wad.check_num(&format!("DS{}", n))
            }).collect(),
            mus_playing: 0, mus_paused: false,
        }
    }
    fn internal_volume(&self) -> i32 { self.sfx_volume * 8 }
    fn pan(vol: i32, sep: i32) -> (i32, i32) {
        let s = sep + 1;
        ((vol - ((vol * s * s) >> 16)).clamp(0, 127), (vol - ((vol * (s - 257) * (s - 257)) >> 16)).clamp(0, 127))
    }
    /// I_StartSound; returns a handle (the voice may be missing when the lump is unusable).
    fn start_voice(&mut self, wad: &Wad, id: i32, vol: i32, sep: i32, gametic: i32) -> u32 {
        let handle = self.next_handle;
        self.next_handle += 1;
        if !self.enabled { return handle; }
        let Some(lump) = self.lumps[id as usize] else { return handle };
        let d = wad.data(lump);
        if d.len() < 8 || rd_u16(d, 0) != 3 { return handle; }
        let count = rd_i32(d, 4) as u32 as usize;
        if count > d.len() - 8 || count <= 48 { return handle; }
        if matches!(id, sfx_sawup | sfx_sawidl | sfx_sawful | sfx_sawhit | sfx_stnmov | sfx_pistol) {
            if let Some(v) = self.voices.iter_mut().find(|v| matches!(v, Some(x) if x.id == id)) { *v = None; }
        }
        let slot = self.voices.iter().position(|v| v.is_none()).unwrap_or_else(|| {
            let (mut num, mut oldest) = (0, gametic);
            for (i, v) in self.voices.iter().enumerate() {
                let s = v.unwrap().start;
                if s < oldest { num = i; oldest = s; }
            }
            num
        });
        let (left, right) = Sound::pan(vol, sep);
        // v1.9 ignores the pitch argument: the step only converts the lump's sample rate.
        let step = ((rd_u16(d, 2) as u64) << 16) / 11025;
        self.voices[slot] = Some(Voice { id, handle, start: gametic, lump, pos: 8 + 16, end: 8 + count - 16, frac: 0, step: step as u32, left, right });
        handle
    }
    fn voice(&mut self, handle: u32) -> Option<&mut Option<Voice>> {
        self.voices.iter_mut().find(|v| matches!(v, Some(x) if x.handle == handle))
    }
    fn stop_channel(&mut self, c: usize) {
        if let Some(ch) = self.channels[c].take() {
            if let Some(v) = self.voice(ch.handle) { *v = None; }
        }
    }
    /// Mix `out.len() / 2` stereo frames.
    pub fn mix(&mut self, wad: &Wad, out: &mut [i16]) {
        for f in out.chunks_exact_mut(2) {
            let (mut l, mut r) = (0i32, 0i32);
            for slot in self.voices.iter_mut() {
                let Some(v) = slot else { continue };
                let s = wad.data(v.lump)[v.pos] as i32 - 128;
                l += v.left * s * 256 / 127;
                r += v.right * s * 256 / 127;
                v.frac += v.step;
                v.pos += (v.frac >> 16) as usize;
                v.frac &= 0xffff;
                if v.pos >= v.end { *slot = None; }
            }
            f[0] = l.clamp(-32768, 32767) as i16;
            f[1] = r.clamp(-32768, 32767) as i16;
        }
    }
}

impl Game {
    fn origin_pos(&self, o: Origin) -> (i32, i32) {
        match o {
            Origin::None => (0, 0),
            Origin::Mobj(m) => (self.mobjs[m].x, self.mobjs[m].y),
            Origin::Sector(s) => self.sectors[s].soundorg,
            Origin::Button(i) => (if i < 15 { self.buttons[i + 1].timer } else { 0 }, 0),
        }
    }
    /// S_AdjustSoundParams: Some((vol, sep)) when audible.
    fn adjust_sound(&self, listener: usize, src: (i32, i32)) -> Option<(i32, i32)> {
        let m = &self.mobjs[listener];
        let snd = self.snd.internal_volume();
        let (adx, ady) = (abs32(m.x - src.0), abs32(m.y - src.1));
        let mut dist = adx + ady - (adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > CLIP_DIST { return None; }
        let a = point_to_angle(m.x, m.y, src.0, src.1);
        let a = if a > m.angle { a - m.angle } else { a.wrapping_add(0xffff_ffff - m.angle) };
        let sep = 128 - (fmul(96 << 16, fsin(a)) >> 16);
        let vol = if dist < CLOSE_DIST {
            snd
        } else if self.gamemap == 8 {
            dist = dist.min(CLIP_DIST);
            15 + ((snd - 15) * ((CLIP_DIST - dist) >> 16)) / ATTENUATOR
        } else {
            (snd * ((CLIP_DIST - dist) >> 16)) / ATTENUATOR
        };
        if vol > 0 { Some((vol, sep)) } else { None }
    }
    pub fn start_sound(&mut self, origin: Origin, id: i32) {
        if id < 1 || id >= SFXINFO.len() as i32 { panic!("Bad sfx #: {}", id); }
        let sfx = &SFXINFO[id as usize];
        let mut vol = self.snd.internal_volume();
        if sfx.link > 0 {
            vol = (vol + sfx.link_volume).min(vol);
            if vol < 1 { return; }
        }
        let mut sep = 128;
        let listener = self.players[self.consoleplayer].mo;
        if origin != Origin::None && origin != Origin::Mobj(listener) && listener != NIL {
            let p = self.origin_pos(origin);
            match self.adjust_sound(listener, p) { Some((v, s)) => { vol = v; sep = s } None => return }
            if p == (self.mobjs[listener].x, self.mobjs[listener].y) { sep = 128; }
        }
        // Pitch perturbation: v1.9 does not shift pitch, but the visual RNG advances.
        if id != sfx_itemup && id != sfx_tink { self.m_random(); }
        self.stop_sound(origin);
        let Some(c) = self.get_channel(origin, sfx.priority) else { return };
        let handle = self.snd.start_voice(&self.wad, id, vol, sep, self.gametic);
        self.snd.channels[c] = Some(Channel { sfx: id, origin, handle });
    }
    pub fn stop_sound(&mut self, origin: Origin) {
        if let Some(c) = self.snd.channels.iter().position(|c| matches!(c, Some(x) if x.origin == origin)) { self.snd.stop_channel(c); }
    }
    fn get_channel(&mut self, origin: Origin, priority: i32) -> Option<usize> {
        for c in 0..self.snd.channels.len() {
            match self.snd.channels[c] {
                None => return Some(c),
                Some(x) if origin != Origin::None && x.origin == origin => {
                    self.snd.stop_channel(c);
                    return Some(c);
                }
                _ => {}
            }
        }
        let c = self.snd.channels.iter().position(|c| SFXINFO[c.unwrap().sfx as usize].priority >= priority)?;
        self.snd.stop_channel(c);
        Some(c)
    }
    /// S_UpdateSounds: once per displayed frame.
    pub fn update_sounds(&mut self) {
        let listener = self.players[self.consoleplayer].mo;
        for c in 0..self.snd.channels.len() {
            let Some(ch) = self.snd.channels[c] else { continue };
            if self.snd.voice(ch.handle).is_none() {
                self.snd.stop_channel(c);
                continue;
            }
            let mut p = Some((self.snd.internal_volume(), 128));
            if ch.origin != Origin::None && ch.origin != Origin::Mobj(listener) && listener != NIL {
                p = self.adjust_sound(listener, self.origin_pos(ch.origin));
            }
            match p {
                None => self.snd.stop_channel(c),
                Some((vol, sep)) => {
                    let (l, r) = Sound::pan(vol, sep);
                    if let Some(Some(v)) = self.snd.voice(ch.handle) { v.left = l; v.right = r; }
                }
            }
        }
    }
    pub fn s_start(&mut self) {
        for c in 0..self.snd.channels.len() { self.snd.stop_channel(c); }
        self.snd.mus_paused = false;
        let m = if self.gamemode == COMMERCIAL {
            mus_runnin + self.gamemap - 1
        } else if self.gameepisode < 4 {
            mus_e1m1 + (self.gameepisode - 1) * 9 + self.gamemap - 1
        } else {
            [mus_e3m4, mus_e3m2, mus_e3m3, mus_e1m5, mus_e2m7, mus_e2m4, mus_e2m6, mus_e2m5, mus_e1m9][(self.gamemap - 1) as usize]
        };
        self.change_music(m);
    }
    /// Music is tracked but not synthesised.
    pub fn change_music(&mut self, m: i32) {
        if m <= 0 || m >= MUSNAMES.len() as i32 { panic!("Bad music number {}", m); }
        self.snd.mus_playing = m;
    }
}
