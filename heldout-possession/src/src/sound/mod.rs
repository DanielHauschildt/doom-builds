//! Chapter 11 — sound and music. OWNER: agent E. No SDL here: produces samples that the platform plays or a WAV file stores.
//!
//! Usage by the game loop:
//! - `SoundSystem::new(&wad, &info, channels)` once.
//! - after every tic (or whenever the game may have pushed requests): `handle_events(&mut world)`. It drains
//!   `world.sound_events` in order and makes the display draws of ch11 §3 (with `-nosound` too: set `sfx_enabled = false`).
//! - once per group of tics, before drawing (ch01 §3.5 step 3; not during a screen melt): `update(&world)`.
//! - level start (also loading a game / starting a recording): `stop_all()`.
//! - music: `start_music(name, looping)`, `pause_music()`, `resume_music()`, `stop_music()`.
//! - menu settings: `set_sfx_volume(0..15)`, `set_music_volume(0..15)`.
//! - output: `mix(&mut buf)` fills interleaved stereo i16 at 11025 Hz and advances sounds and music. For `-audioout`, which
//!   holds only the sound effects, set `music_enabled = false` and mix 315 frames (630 values) per written picture.

pub mod music;
pub mod opl;
pub mod wav;

use crate::defs::{SFX_ITEMUP, SFX_TINK};
use crate::fixed::*;
use crate::game::{SoundEvent, SoundOrigin, World};
use crate::info::Info;
use crate::wad::{fatal, Wad};
use std::sync::Arc;

/// Output sample rate of `mix`.
pub const OUTPUT_RATE: u32 = 11025;
/// Only the first 16 channels can be heard (ch11 §1).
const AUDIBLE_CHANNELS: usize = 16;

const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = 1000;
const S_STEREO_SWING: Fixed = 96 * FRACUNIT;
const NORM_SEP: i32 = 128;

/// A decoded sound lump (ch11 §6.1): playable samples (first and last 16 removed), or None if the lump is invalid.
#[derive(Debug)]
pub struct SfxData {
    pub rate: u32,
    pub samples: Option<Vec<u8>>,
}

/// Decodes a `DS` lump (decision #14: invalid if shorter than 8, format != 3, stated length > lump length − 8 or ≤ 48).
pub fn decode_sfx(d: &[u8]) -> SfxData {
    if d.len() < 8 {
        return SfxData { rate: OUTPUT_RATE, samples: None };
    }
    let format = u16::from_le_bytes([d[0], d[1]]);
    let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
    let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    if format != 3 || c > d.len() - 8 || c <= 48 {
        return SfxData { rate: OUTPUT_RATE, samples: None };
    }
    SfxData { rate: if rate == 0 { OUTPUT_RATE } else { rate }, samples: Some(d[8 + 16..8 + c - 16].to_vec()) }
}

#[derive(Clone)]
struct Channel {
    /// sound number as started (before "plays instead"), used for the priority
    sfx: usize,
    priority: i32,
    origin: SoundOrigin,
    data: Option<Arc<SfxData>>,
    /// position in samples, 16.16
    pos: u64,
    step: u64,
    /// reached its end (or invalid): freed by the next `update`
    done: bool,
    vol: i32,
    sep: i32,
}

/// The sound engine: channels, priorities, distance and direction, music, mixing.
pub struct SoundSystem {
    channels: Vec<Option<Channel>>,
    /// by sound number: the decoded lump, None if missing from the game files
    lumps: Vec<Option<Arc<SfxData>>>,
    lump_names: Vec<String>,
    /// sound volume used in ch11 (setting × 8, 0..127)
    sfx_volume: i32,
    music_volume: i32,
    /// false with -nosound/-nosfx: no lumps needed, no output; the rules and draws stay the same
    pub sfx_enabled: bool,
    /// false: `mix` leaves the music out (it keeps playing silently in time)
    pub music_enabled: bool,
    music: music::MusicPlayer,
    music_name: Option<String>,
    wad: Wad,
    /// gain of the FM music in output units per voice amplitude
    pub music_gain: f64,
}

impl SoundSystem {
    /// Loads the sound lumps (`DS` + name, "plays instead" resolved when started) and GENMIDI.
    /// `channels`: `snd_channels` (8 by default).
    pub fn new(wad: &Wad, info: &Info, channels: usize) -> SoundSystem {
        let mut lumps = Vec::new();
        let mut lump_names = Vec::new();
        for s in &info.sfx {
            let name = format!("DS{}", s.name.to_ascii_uppercase());
            lumps.push(wad.check_num(&name).map(|i| Arc::new(decode_sfx(wad.lump(i)))));
            lump_names.push(name);
        }
        let genmidi = wad.check_num("GENMIDI").map(|i| wad.lump(i));
        let mut m = music::MusicPlayer::new(genmidi, OUTPUT_RATE);
        m.set_volume(64);
        SoundSystem {
            channels: vec![None; channels],
            lumps,
            lump_names,
            sfx_volume: 64,
            music_volume: 64,
            sfx_enabled: true,
            music_enabled: true,
            music: m,
            music_name: None,
            wad: wad.clone(),
            music_gain: 6000.0,
        }
    }

    /// Sound setting 0..15 (the volume used is × 8). Outside 0..127 after × 8: fatal.
    pub fn set_sfx_volume(&mut self, setting: i32) {
        let v = setting * 8;
        if !(0..=127).contains(&v) {
            fatal(&format!("Attempt to set sfx volume at {v}"));
        }
        self.sfx_volume = v;
    }

    /// Music setting 0..15 (× 8).
    pub fn set_music_volume(&mut self, setting: i32) {
        let v = setting * 8;
        if !(0..=127).contains(&v) {
            fatal(&format!("Attempt to set music volume at {v}"));
        }
        self.music_volume = v;
        self.music.set_volume(v as u8);
    }

    /// Number of channels (snd_channels).
    pub fn num_channels(&self) -> usize {
        self.channels.len()
    }

    /// Drains `w.sound_events` in order: starts (ch11 §3, with its display draw) and stops.
    pub fn handle_events(&mut self, w: &mut World) {
        let events = std::mem::take(&mut w.sound_events);
        for e in events {
            match e {
                SoundEvent::Start { origin, sfx, x, y, listener, listener_id } => {
                    self.start_sound(w, origin, sfx, x, y, listener, listener_id)
                }
                SoundEvent::Stop { origin } => self.stop_origin(origin),
            }
        }
    }

    /// Volume and direction for a source at (x, y) heard by a listener at (lx, ly, langle) (ch11 §2.2, 2.3).
    /// Returns None if not audible.
    fn adjust(&self, lx: Fixed, ly: Fixed, la: Angle, x: Fixed, y: Fixed, map: i32) -> Option<(i32, i32)> {
        let adx = lx.wrapping_sub(x).wrapping_abs();
        let ady = ly.wrapping_sub(y).wrapping_abs();
        let dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if map != 8 && dist > S_CLIPPING_DIST {
            return None;
        }
        let mut angle = point_to_angle2(lx, ly, x, y);
        if angle > la {
            angle = angle.wrapping_sub(la);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(la));
        }
        let sep = NORM_SEP - (fixed_mul(S_STEREO_SWING, finesine((angle >> ANGLETOFINESHIFT) as usize)) >> FRACBITS);
        let v = self.sfx_volume;
        let vol = if dist < S_CLOSE_DIST {
            v
        } else if map == 8 {
            let d = dist.min(S_CLIPPING_DIST);
            15 + (v - 15) * ((S_CLIPPING_DIST - d) >> FRACBITS) / S_ATTENUATOR
        } else {
            v * ((S_CLIPPING_DIST - dist) >> FRACBITS) / S_ATTENUATOR
        };
        if vol > 0 {
            Some((vol, sep))
        } else {
            None
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn start_sound(
        &mut self,
        w: &mut World,
        origin: SoundOrigin,
        sfx: usize,
        x: Fixed,
        y: Fixed,
        listener: Option<(Fixed, Fixed, Angle)>,
        listener_id: Option<crate::game::MobjId>,
    ) {
        if sfx < 1 || sfx > 109 {
            fatal(&format!("Bad sfx #: {sfx}"));
        }
        if sfx >= w.info.sfx.len() {
            // 109 is one past the last real sound: nothing defined plays (undefined in the original)
            return;
        }
        let info = &w.info.sfx[sfx];
        let priority = info.priority;
        let mut volume = self.sfx_volume;
        let mut lump_sfx = sfx;
        if let Some(l) = info.link {
            volume += info.volume;
            if volume < 1 {
                return;
            }
            if volume > self.sfx_volume {
                volume = self.sfx_volume;
            }
            lump_sfx = l;
        }
        let from_listener = matches!(origin, SoundOrigin::Mobj(id) if Some(id) == listener_id);
        let mut sep = NORM_SEP;
        if origin != SoundOrigin::None && !from_listener {
            if let Some((lx, ly, la)) = listener {
                match self.adjust(lx, ly, la, x, y, w.opts.map) {
                    None => return,
                    Some((v, s)) => {
                        volume = v;
                        sep = if x == lx && y == ly { NORM_SEP } else { s };
                    }
                }
            }
        }
        // display draw (pitch is never varied, decision #13)
        if sfx != SFX_ITEMUP && sfx != SFX_TINK {
            w.rng.m_random();
        }
        // one source never has two sounds
        self.stop_origin(origin);
        // channel choice
        let cnum = match self.channels.iter().position(|c| c.is_none()) {
            Some(c) => c,
            None => match self.channels.iter().position(|c| c.as_ref().unwrap().priority >= priority) {
                Some(c) => c,
                None => return,
            },
        };
        let data = if self.sfx_enabled {
            match &self.lumps[lump_sfx] {
                Some(d) => Some(d.clone()),
                None => fatal(&format!("W_GetNumForName: {} not found!", self.lump_names[lump_sfx])),
            }
        } else {
            None
        };
        let valid = data.as_ref().map(|d| d.samples.is_some()).unwrap_or(false);
        let step = data.as_ref().map(|d| ((d.rate as u64) << 16) / OUTPUT_RATE as u64).unwrap_or(1 << 16);
        self.channels[cnum] =
            Some(Channel { sfx, priority, origin, data, pos: 0, step, done: !valid, vol: volume, sep });
    }

    /// Stops the sound on the lowest channel with this source (object removed, S_StopSound).
    pub fn stop_origin(&mut self, origin: SoundOrigin) {
        if let Some(c) = self.channels.iter().position(|c| c.as_ref().map(|c| c.origin == origin).unwrap_or(false)) {
            self.channels[c] = None;
        }
    }

    /// Stops all sounds (level start).
    pub fn stop_all(&mut self) {
        for c in self.channels.iter_mut() {
            *c = None;
        }
    }

    /// Ch11 §4: frees finished channels and recomputes volume/direction of positioned sounds for the current listener
    /// (`w.listener()`, the host while possessing). Call once per displayed picture, after its tics.
    pub fn update(&mut self, w: &World) {
        let lid = w.listener();
        let lis = lid.and_then(|l| w.mobjs.get(l)).map(|m| (m.x, m.y, m.angle));
        for i in 0..self.channels.len() {
            let Some(c) = &self.channels[i] else { continue };
            if c.done {
                self.channels[i] = None;
                continue;
            }
            let pos = match c.origin {
                SoundOrigin::None => continue,
                SoundOrigin::Mobj(id) => {
                    if Some(id) == lid {
                        continue;
                    }
                    match w.mobjs.get(id) {
                        Some(m) => (m.x, m.y),
                        None => {
                            self.channels[i] = None;
                            continue;
                        }
                    }
                }
                SoundOrigin::Sector(s) => match w.level.sectors.get(s) {
                    Some(s) => s.soundorg,
                    None => continue,
                },
                SoundOrigin::Point(x, y) => (x, y),
            };
            let Some((lx, ly, la)) = lis else { continue };
            match self.adjust(lx, ly, la, pos.0, pos.1, w.opts.map) {
                None => self.channels[i] = None,
                Some((v, s)) => {
                    let c = self.channels[i].as_mut().unwrap();
                    c.vol = v;
                    c.sep = s;
                }
            }
        }
    }

    /// Sound number playing on each channel (None: free), for tests and debugging.
    pub fn channel_sfx(&self) -> Vec<Option<usize>> {
        self.channels.iter().map(|c| c.as_ref().map(|c| c.sfx)).collect()
    }

    /// Volume and direction of each channel.
    pub fn channel_params(&self) -> Vec<Option<(i32, i32)>> {
        self.channels.iter().map(|c| c.as_ref().map(|c| (c.vol, c.sep))).collect()
    }

    // ---------------- music ----------------

    /// Starts a track by its `music.json` name (`"e1m1"`, `"runnin"`; a leading `D_` is accepted). Same track as the
    /// current one: nothing happens. `intro` plays `introa` if present (FM synthesis). Missing lump: fatal.
    /// An invalid lump plays silence.
    pub fn start_music(&mut self, name: &str, looping: bool) {
        let mut n = name.to_ascii_lowercase();
        if let Some(s) = n.strip_prefix("d_") {
            n = s.to_string();
        }
        if self.music_name.as_deref() == Some(n.as_str()) {
            return;
        }
        let mut lump = format!("D_{}", n.to_ascii_uppercase());
        if n == "intro" && self.wad.has("D_INTROA") {
            lump = "D_INTROA".to_string();
        }
        let Some(i) = self.wad.check_num(&lump) else { fatal(&format!("W_GetNumForName: {lump} not found!")) };
        let score = music::parse_music(self.wad.lump(i));
        self.music.start(score, looping);
        self.music_name = Some(n);
    }

    /// Starts a track by number (1..67 in `music.json`).
    pub fn start_music_num(&mut self, info: &Info, num: i32, looping: bool) {
        if num < 1 || num > 67 || num as usize >= info.music.len() {
            fatal(&format!("Bad music number {num}"));
        }
        let name = info.music[num as usize].clone();
        self.start_music(&name, looping);
    }

    /// Name of the current track (also after a non-looping one has ended).
    pub fn music_name(&self) -> Option<&str> {
        self.music_name.as_deref()
    }

    /// True while a track sounds (not ended).
    pub fn music_playing(&self) -> bool {
        self.music.is_playing()
    }

    pub fn pause_music(&mut self) {
        self.music.pause();
    }

    pub fn resume_music(&mut self) {
        self.music.resume();
    }

    pub fn stop_music(&mut self) {
        self.music.stop();
        self.music_name = None;
    }

    // ---------------- output ----------------

    /// Fills `out` (interleaved left/right, 11025 Hz) with the mix of the first 16 channels and the music, and advances
    /// them. Sounds that reach their end are freed by the next `update`.
    pub fn mix(&mut self, out: &mut [i16]) {
        for frame in out.chunks_mut(2) {
            let (mut l, mut r) = (0i32, 0i32);
            if self.sfx_enabled {
                for c in self.channels.iter_mut().take(AUDIBLE_CHANNELS).flatten() {
                    if c.done {
                        continue;
                    }
                    let Some(s) = c.data.as_ref().and_then(|d| d.samples.as_ref()) else {
                        c.done = true;
                        continue;
                    };
                    let idx = (c.pos >> 16) as usize;
                    if idx >= s.len() {
                        c.done = true;
                        continue;
                    }
                    let v = (s[idx] as i32 - 128) << 8;
                    let lv = (254 - c.sep) * c.vol / 127;
                    let rv = c.sep * c.vol / 127;
                    l += v * lv / 255;
                    r += v * rv / 255;
                    c.pos += c.step;
                    if (c.pos >> 16) as usize >= s.len() {
                        c.done = true;
                    }
                }
            }
            let m = self.music.next_sample();
            if self.music_enabled {
                let mv = (m * self.music_gain) as i32;
                l += mv;
                r += mv;
            }
            frame[0] = l.clamp(-32768, 32767) as i16;
            if frame.len() > 1 {
                frame[1] = r.clamp(-32768, 32767) as i16;
            }
        }
    }
}

#[cfg(test)]
mod tests;
