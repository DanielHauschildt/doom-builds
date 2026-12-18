//! Sound effects and music (chapter 11). Never influences the game. Doesn't depend on SDL2.
//!
//! The game calls `start`/`stop`/`update` and the music functions; the window layer pulls PCM from `mixer()`.
//! Starting a sound makes the display draw of 11 §3 step 4 whether or not output is enabled.
use crate::fixed::*;
use crate::random::Random;
use crate::tables::{SFX, SFX_ITEMUP, SFX_SAWHIT, SFX_SAWUP, SFX_TINK, MUSIC_NAMES};
use std::sync::{Arc, Mutex};

pub mod debug;
pub mod mixer;
pub mod music;
pub mod opl;

pub use mixer::{Mixer, DEFAULT_RATE};
#[allow(unused_imports)]
pub use music::{intermission_music, level_music, music_number, text_music, title_music};
use mixer::{Cmd, SfxData};

/// Identifies where a sound comes from. Two sounds from the same id replace each other (11 §3).
/// Encoding: mobj id n -> n as u64; sector s -> (1<<32) | s; other fixed points -> (2<<32) | k.
pub type OriginId = u64;
pub fn mobj_origin(id: u32) -> OriginId { id as u64 }
pub fn sector_origin(s: usize) -> OriginId { (1u64 << 32) | s as u64 }
/// Another source with a point of its own, e.g. a running switch timer k (11 §1).
pub fn other_origin(k: u32) -> OriginId { (2u64 << 32) | k as u64 }

/// The local player's ear.
#[derive(Clone, Copy, Debug)]
pub struct Listener { pub x: Fixed, pub y: Fixed, pub angle: Angle, pub origin: Option<OriginId> }

const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = 1000;
const NORM_SEP: i32 = 128;
const NORM_PITCH: i32 = 128;

/// One logical channel (11 §1). `sfx` 0 = free.
#[derive(Clone, Copy, Debug, Default)]
struct Chan { sfx: i32, origin: Option<OriginId>, end: f64 }

enum SfxLump { Missing, Data(SfxData) }

type LumpRef = (Arc<Vec<u8>>, usize, usize);

pub struct Sound {
    enabled: bool,
    initialized: bool,
    /// volumes used in chapter 11: setting × 8
    sfx_volume: i32,
    music_volume: i32,
    channels: Vec<Chan>,
    gamemap: i32,
    pitch_shift: bool,
    sfx: Vec<SfxLump>,
    music_lumps: Vec<Option<LumpRef>>,
    has_introa: bool,
    mus_playing: i32,
    last_vel: [u8; 16],
    queue: Arc<Mutex<Vec<Cmd>>>,
    mixer: Arc<Mutex<Mixer>>,
    epoch: std::time::Instant,
    manual_time: Option<f64>,
}

impl Default for Sound { fn default() -> Self { Sound::new() } }

/// Parse a `DS…` lump (11 §6.1). An invalid lump gives no samples (silent).
pub fn parse_sfx_lump(d: &[u8]) -> SfxData {
    let empty = SfxData { samples: Arc::new(Vec::new()), rate: 11025 };
    if d.len() < 8 { return empty; }
    let fmt = u16::from_le_bytes([d[0], d[1]]);
    let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
    let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    if fmt != 3 || c > d.len() - 8 || c <= 48 { return empty; }
    SfxData { samples: Arc::new(d[8 + 16..8 + c - 16].to_vec()), rate: if rate == 0 { 11025 } else { rate } }
}

impl Sound {
    pub fn new() -> Sound {
        let queue = Arc::new(Mutex::new(Vec::new()));
        Sound {
            enabled: false, initialized: false, sfx_volume: 64, music_volume: 64,
            channels: vec![Chan::default(); 8], gamemap: 0, pitch_shift: false, sfx: Vec::new(), music_lumps: Vec::new(),
            has_introa: false, mus_playing: 0, last_vel: [127; 16], mixer: Arc::new(Mutex::new(Mixer::new(queue.clone()))), queue,
            epoch: std::time::Instant::now(), manual_time: None,
        }
    }

    /// Load sound lumps etc. `enabled` false: no output (nodraw / no device), but the display draws still happen.
    pub fn init(&mut self, wad: &crate::wad::Wad, enabled: bool) {
        self.enabled = enabled;
        self.initialized = true;
        let lump = |name: &str| -> Option<LumpRef> {
            let i = wad.check(name)?;
            let l = &wad.lumps[i];
            if !l.ok { return None; }
            Some((l.data.clone(), l.offset, l.size))
        };
        self.sfx = (0..SFX.len()).map(|i| {
            let info = &SFX[i];
            let src = if info.link >= 0 { &SFX[info.link as usize] } else { info };
            match lump(&format!("DS{}", src.name)) {
                Some((d, o, s)) => SfxLump::Data(parse_sfx_lump(&d[o..o + s])),
                None => SfxLump::Missing,
            }
        }).collect();
        self.music_lumps = MUSIC_NAMES.iter().map(|n| lump(&format!("D_{}", n))).collect();
        self.has_introa = self.music_lumps.get(music_number("introa") as usize).map(|l| l.is_some()).unwrap_or(false);
        if let Some((d, o, s)) = lump("GENMIDI") {
            if let Some(g) = opl::Genmidi::parse(&d[o..o + s]) { self.push(Cmd::SetGenmidi(Arc::new(g))); }
        }
    }

    /// Whether output was enabled at init.
    pub fn is_enabled(&self) -> bool { self.enabled }
    /// The mixer the window layer pulls PCM from (interleaved stereo i16 at `Mixer::rate()`).
    pub fn mixer(&self) -> Arc<Mutex<Mixer>> { self.mixer.clone() }
    /// Output rate of the device (frames per second). Default 44100.
    pub fn set_output_rate(&mut self, rate: u32) { self.push(Cmd::SetRate(rate)); }
    /// `snd_channels` (01 §8.2). Stops all sounds.
    pub fn set_channels(&mut self, n: i32) {
        self.stop_all();
        self.channels = vec![Chan::default(); n.max(0) as usize];
    }
    /// The current map number (`gamemap`): map 8 of any episode, or MAP08, changes the distance rule (11 §2.2).
    /// Call it whenever a level starts (also loading a game or starting a recording).
    pub fn set_gamemap(&mut self, map: i32) { self.gamemap = map; }
    /// `snd_pitchshift` (11 §3.1), off at first. Changes only what is heard, never the draws.
    pub fn set_pitch_shift(&mut self, on: bool) { self.pitch_shift = on; }

    fn push(&self, c: Cmd) {
        if !self.enabled && !matches!(c, Cmd::SetGenmidi(_) | Cmd::SetRate(_)) { return; }
        self.queue.lock().unwrap_or_else(|e| e.into_inner()).push(c);
    }
    fn now(&self) -> f64 { self.manual_time.unwrap_or_else(|| self.epoch.elapsed().as_secs_f64()) }

    /// 11 §2.2 and §2.3: volume and direction of a source at (x, y). None: not audible.
    fn adjust(&self, l: &Listener, x: Fixed, y: Fixed) -> Option<(i32, i32)> {
        let dist = approx_distance(l.x.wrapping_sub(x), l.y.wrapping_sub(y));
        if self.gamemap != 8 && dist > S_CLIPPING_DIST { return None; }
        let mut angle = point_to_angle2(l.x, l.y, x, y);
        if angle > l.angle { angle = angle.wrapping_sub(l.angle); } else { angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(l.angle)); }
        let fine = (angle >> ANGLETOFINESHIFT) as usize;
        let sep = NORM_SEP - (fixed_mul(96 * FRACUNIT, finesine(fine)) >> FRACBITS);
        let v = self.sfx_volume;
        let vol = if dist < S_CLOSE_DIST {
            v
        } else if self.gamemap == 8 {
            let d = dist.min(S_CLIPPING_DIST);
            15 + ((v - 15) * (S_CLIPPING_DIST.wrapping_sub(d) >> FRACBITS)) / S_ATTENUATOR
        } else {
            (v * (S_CLIPPING_DIST.wrapping_sub(dist) >> FRACBITS)) / S_ATTENUATOR
        };
        if vol > 0 { Some((vol, sep)) } else { None }
    }

    fn stop_channel(&mut self, c: usize) {
        if self.channels[c].sfx != 0 {
            self.channels[c].sfx = 0;
            self.push(Cmd::StopSfx { ch: c });
        }
    }

    /// Start sound `sfx` (11 §3). origin: None = no source (full volume, center); Some((id, x, y)).
    /// listener: None = no local body; then every sound is heard at full volume in the center.
    pub fn start(&mut self, rng: &mut Random, origin: Option<(OriginId, Fixed, Fixed)>, sfx: i32, listener: Option<&Listener>) {
        if sfx < 1 || sfx > 109 { crate::fatal(&format!("Bad sfx #: {}", sfx)); }
        if sfx as usize >= SFX.len() { return; } // 109: no such sound (undefined in the original)
        let info = &SFX[sfx as usize];
        let mut volume = self.sfx_volume;
        let mut pitch = NORM_PITCH;
        // 1. link
        if info.link >= 0 {
            pitch = info.pitch;
            volume += info.volume;
            if volume < 1 { return; }
            if volume > self.sfx_volume { volume = self.sfx_volume; }
        }
        // 2. volume and direction
        let mut sep = NORM_SEP;
        if let (Some((id, x, y)), Some(l)) = (origin, listener) {
            if l.origin != Some(id) {
                let r = self.adjust(l, x, y);
                // 3. not audible: nothing happens
                let Some((v, s)) = r else { return };
                volume = v;
                sep = if x == l.x && y == l.y { NORM_SEP } else { s };
            }
        }
        // 4. display draw
        if sfx >= SFX_SAWUP && sfx <= SFX_SAWHIT {
            pitch += 8 - (rng.m() & 15);
        } else if sfx != SFX_ITEMUP && sfx != SFX_TINK {
            pitch += 16 - (rng.m() & 31);
        }
        let pitch = pitch.clamp(0, 255);
        // 5. one source, one sound
        let oid = origin.map(|o| o.0);
        if let Some(c) = self.channels.iter().position(|c| c.sfx != 0 && c.origin == oid) { self.stop_channel(c); }
        // 6. choose a channel
        let cnum = match self.channels.iter().position(|c| c.sfx == 0) {
            Some(c) => c,
            None => {
                let pri = info.priority;
                match self.channels.iter().position(|c| SFX[c.sfx as usize].priority >= pri) {
                    Some(c) => { self.stop_channel(c); c }
                    None => return,
                }
            }
        };
        // 7. start
        let speed = if self.pitch_shift { 128.0 / (256 - pitch) as f64 } else { 1.0 };
        let mut dur = 0.0;
        if self.initialized {
            match &self.sfx[sfx as usize] {
                SfxLump::Missing => {
                    if self.enabled {
                        let src = if info.link >= 0 { SFX[info.link as usize].name } else { info.name };
                        crate::fatal(&format!("W_GetNumForName: DS{} not found!", src.to_ascii_uppercase()));
                    }
                }
                SfxLump::Data(d) => {
                    dur = d.samples.len() as f64 / d.rate as f64 / speed;
                    if !d.samples.is_empty() {
                        let data = d.clone();
                        self.push(Cmd::StartSfx { ch: cnum, data, speed, vol: volume, sep });
                    }
                }
            }
        }
        self.channels[cnum] = Chan { sfx, origin: oid, end: self.now() + dur };
    }

    /// Stop the sound of this origin (object removed).
    pub fn stop(&mut self, origin: OriginId) {
        if let Some(c) = self.channels.iter().position(|c| c.sfx != 0 && c.origin == Some(origin)) { self.stop_channel(c); }
    }

    /// Once per picture: update volume/direction of playing sounds (11 §4). `origin_pos` gives the current position
    /// of a source (objects, sectors, switch points); a source it doesn't know keeps its last values.
    pub fn update(&mut self, listener: Option<&Listener>, origin_pos: &dyn Fn(OriginId) -> Option<(Fixed, Fixed)>) {
        let now = self.now();
        for c in 0..self.channels.len() {
            let ch = self.channels[c];
            if ch.sfx == 0 { continue; }
            if now >= ch.end { self.channels[c].sfx = 0; continue; }
            let info = &SFX[ch.sfx as usize];
            let mut volume = self.sfx_volume;
            if info.link >= 0 {
                volume += info.volume;
                if volume < 1 { self.stop_channel(c); continue; }
                if volume > self.sfx_volume { volume = self.sfx_volume; }
            }
            let (Some(id), Some(l)) = (ch.origin, listener) else { continue };
            if l.origin == Some(id) { continue; }
            let Some((x, y)) = origin_pos(id) else { continue };
            let _ = volume;
            match self.adjust(l, x, y) {
                None => self.stop_channel(c),
                Some((v, s)) => self.push(Cmd::UpdateSfx { ch: c, vol: v, sep: s }),
            }
        }
    }

    pub fn stop_all(&mut self) {
        for c in 0..self.channels.len() { self.channels[c].sfx = 0; }
        self.push(Cmd::StopAllSfx);
    }
    /// Sound volume setting 0..15 (01 §8.2). The volume used is setting × 8; outside 0..127 is a fatal error.
    pub fn set_sfx_volume(&mut self, v: i32) {
        let v = v.wrapping_mul(8);
        if !(0..=127).contains(&v) { crate::fatal(&format!("Attempt to set sfx volume at {}", v)); }
        self.sfx_volume = v;
    }
    /// Music volume setting 0..15.
    pub fn set_music_volume(&mut self, v: i32) {
        let v = v.wrapping_mul(8);
        if !(0..=127).contains(&v) { crate::fatal(&format!("Attempt to set music volume at {}", v)); }
        self.music_volume = v;
        self.push(Cmd::MusicVolume(v as u8));
    }

    /// Start music number `musicnum` (index into music.json). If it already plays, nothing happens (11 §5.1).
    pub fn change_music(&mut self, musicnum: i32, looping: bool) {
        if musicnum <= 0 || musicnum as usize >= MUSIC_NAMES.len() { crate::fatal(&format!("Bad music number {}", musicnum)); }
        if self.mus_playing == musicnum { return; }
        self.stop_music();
        if self.initialized {
            let mut n = musicnum as usize;
            if musicnum == music_number("intro") && self.has_introa { n = music_number("introa") as usize; }
            let Some((d, o, s)) = self.music_lumps[n].clone() else {
                crate::fatal(&format!("W_GetNumForName: D_{} not found!", MUSIC_NAMES[n].to_ascii_uppercase()))
            };
            if self.enabled { self.play_music_data(&d[o..o + s], looping); }
        }
        self.mus_playing = musicnum;
    }
    /// Play a music lump given as bytes (MUS or MIDI). Invalid lumps play nothing.
    pub fn play_music_data(&mut self, data: &[u8], looping: bool) {
        match music::load_song(data, &mut self.last_vel) {
            Some(song) => self.push(Cmd::PlayMusic { song: Arc::new(song), looping }),
            None => self.push(Cmd::StopMusic),
        }
    }
    /// The music number now selected (0: none).
    pub fn music_playing(&self) -> i32 { self.mus_playing }
    pub fn stop_music(&mut self) {
        if self.mus_playing != 0 { self.push(Cmd::StopMusic); }
        self.mus_playing = 0;
    }
    pub fn pause_music(&mut self) { self.push(Cmd::PauseMusic); }
    pub fn resume_music(&mut self) { self.push(Cmd::ResumeMusic); }
}

#[cfg(test)]
mod tests;
