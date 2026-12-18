//! Sound effects and music, game side (chapter 11).
//!
//! This module decides which sounds play on which channel, how loud and from which side, and which music
//! plays. It doesn't depend on any audio output: it produces [`SoundCmd`]s that the window loop takes with
//! [`SoundSystem::take_commands`] and hands to the mixer (`crate::audio::Mixer::apply`).
use super::data::{self, mus, sfx, MUSIC_NAMES, SOUNDS};
use super::defs::GameMode;
use super::fixed::{approx_distance, finesine, fixed_mul, point_to_angle2, Angle, Fixed, ANG90, FRACBITS, FRACUNIT};
use super::level::MobjId;
use super::Game;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    None,
    Mobj(MobjId),
    Sector(usize),
    /// a returning switch place (chapter 08 §10)
    Button(usize),
}

impl Origin {
    pub fn from_opt(o: Option<MobjId>) -> Origin {
        match o {
            Some(m) => Origin::Mobj(m),
            None => Origin::None,
        }
    }
}

/// Only the first 16 channels can be heard (§1).
pub const AUDIBLE_CHANNELS: usize = 16;
/// The direction of a centered sound.
pub const NORM_SEP: i32 = 128;
/// The listener's fixed facing in this variant (VARIANT §5 "Sound").
pub const LISTENER_ANGLE: Angle = ANG90;

const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = 1000;
const S_STEREO_SWING: Fixed = 96 * FRACUNIT;

/// A command for the mixer.
#[derive(Clone, Debug, PartialEq)]
pub enum SoundCmd {
    /// Start a sound on a channel (replacing whatever plays there). `lump` is the index of the `DS…` lump
    /// in the game files, `None` for a sound without a lump (it is silent). `volume` 0..127, `sep` 0..254,
    /// `pitch` 0..255 (128 = recorded pitch).
    Start { channel: usize, lump: Option<usize>, volume: i32, sep: i32, pitch: i32, handle: u32 },
    /// New volume and direction for the sound playing on a channel (only if it still has this handle).
    Update { channel: usize, volume: i32, sep: i32, handle: u32 },
    /// Stop the sound on a channel.
    Stop { channel: usize },
    /// Start a music lump (`D_…`, index in the game files) from its beginning.
    MusicPlay { lump: usize, looping: bool },
    MusicStop,
    MusicPause,
    MusicResume,
    /// Music volume 0..127 (setting × 8).
    MusicVolume(i32),
}

#[derive(Clone, Debug, Default)]
pub struct Channel {
    /// sound number (after nothing: the number that was started, e.g. `chgun`)
    pub sfx: usize,
    pub origin: Option<Origin>,
    pub priority: i32,
    pub volume: i32,
    pub sep: i32,
    pub pitch: i32,
    pub handle: u32,
    /// when the sound ends, in ms of the sound clock
    pub end_ms: f64,
}

impl Channel {
    fn active(&self) -> bool {
        self.origin.is_some()
    }
}

#[derive(Clone, Debug, Default)]
pub struct SoundSystem {
    pub channels: Vec<Channel>,
    cmds: Vec<SoundCmd>,
    next_handle: u32,
    /// pitch variation (`snd_pitchshift`, §3.1), off at first
    pub pitchshift: bool,
    /// music number playing (0 = none)
    pub mus_playing: usize,
    pub mus_looping: bool,
    pub mus_paused: bool,
    /// last music volume sent to the mixer
    sent_music_volume: Option<i32>,
    /// duration (ms at pitch 128) of each sound lump checked so far; `None` = not looked up yet
    lump_cache: Vec<Option<(Option<usize>, f64)>>,
    epoch: Option<std::time::Instant>,
    /// if set, the sound clock (ms) used instead of the real time (for tests and offline rendering)
    pub manual_clock_ms: Option<f64>,
    /// no output (-nodraw): everything is decided as usual, but no commands are produced
    muted: bool,
}

impl SoundSystem {
    /// All commands produced since the last call, in order.
    pub fn take_commands(&mut self) -> Vec<SoundCmd> {
        std::mem::take(&mut self.cmds)
    }

    fn now_ms(&mut self) -> f64 {
        if let Some(t) = self.manual_clock_ms {
            return t;
        }
        let e = *self.epoch.get_or_insert_with(std::time::Instant::now);
        e.elapsed().as_secs_f64() * 1000.0
    }

    fn ensure_channels(&mut self, n: usize) {
        if self.channels.len() != n {
            // channels beyond the new number are stopped
            for c in n..self.channels.len() {
                if self.channels[c].active() && c < AUDIBLE_CHANNELS && !self.muted {
                    self.cmds.push(SoundCmd::Stop { channel: c });
                }
            }
            self.channels.resize(n, Channel::default());
        }
    }

    fn stop_channel(&mut self, c: usize) {
        if self.channels[c].active() {
            self.channels[c].origin = None;
            if c < AUDIBLE_CHANNELS && !self.muted {
                self.cmds.push(SoundCmd::Stop { channel: c });
            }
        }
    }
}

/// Direction of a sound (§2.3) with the listener facing `LISTENER_ANGLE`.
pub fn stereo_sep(lx: Fixed, ly: Fixed, sx: Fixed, sy: Fixed) -> i32 {
    let mut angle = point_to_angle2(lx, ly, sx, sy);
    if angle > LISTENER_ANGLE {
        angle = angle.wrapping_sub(LISTENER_ANGLE);
    } else {
        angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(LISTENER_ANGLE));
    }
    let idx = (angle >> 19) as usize;
    NORM_SEP - (fixed_mul(S_STEREO_SWING, finesine(idx)) >> FRACBITS)
}

/// Volume of a sound (§2.2); `None` if it isn't audible.
pub fn attenuated_volume(lx: Fixed, ly: Fixed, sx: Fixed, sy: Fixed, sfx_volume: i32, map8: bool) -> Option<i32> {
    let mut dist = approx_distance(lx.wrapping_sub(sx), ly.wrapping_sub(sy));
    if !map8 && dist > S_CLIPPING_DIST {
        return None;
    }
    let vol = if dist < S_CLOSE_DIST {
        sfx_volume
    } else if map8 {
        if dist > S_CLIPPING_DIST {
            dist = S_CLIPPING_DIST;
        }
        15 + ((sfx_volume - 15) * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR
    } else {
        (sfx_volume * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR
    };
    if vol > 0 { Some(vol) } else { None }
}

/// Validates a `DS…` lump (§6.1): (sample rate, sample count without the 2×16 skipped) or `None`.
pub fn parse_sound_lump(d: &[u8]) -> Option<(u32, usize)> {
    if d.len() < 8 {
        return None;
    }
    let format = u16::from_le_bytes([d[0], d[1]]);
    let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
    let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    if format != 3 || c > d.len() - 8 || c <= 48 || rate == 0 {
        return None;
    }
    Some((rate, c - 32))
}

/// How many times faster than recorded a sound with this pitch plays (§3.1: it lasts 2 − pitch ÷ 128 times as long).
pub fn pitch_speed(pitch: i32) -> f64 {
    let f = 2.0 - pitch as f64 / 128.0;
    1.0 / f.max(1.0 / 64.0)
}

impl Game {
    fn sfx_volume(&self) -> i32 {
        (self.cfg.sfx_volume * 8).clamp(0, 127)
    }
    fn music_volume(&self) -> i32 {
        (self.cfg.music_volume * 8).clamp(0, 127)
    }

    fn listener(&self) -> Option<MobjId> {
        self.players[self.consoleplayer].mo.filter(|&m| m < self.mobjs.len())
    }

    /// The position of a source, `None` for nowhere (or an object that doesn't exist).
    fn origin_pos(&self, o: Origin) -> Option<(Fixed, Fixed)> {
        match o {
            Origin::None => None,
            Origin::Mobj(m) => self.mobjs.get(m).map(|mo| (mo.x, mo.y)),
            Origin::Sector(s) => self.map.sectors.get(s).map(|s| (s.soundorg_x, s.soundorg_y)),
            Origin::Button(i) => {
                let x = if i + 1 < self.buttonlist.len() { self.buttonlist[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    /// Is the source heard at full volume in the center (nowhere, or the listener itself)?
    fn origin_is_central(&self, o: Origin) -> bool {
        match o {
            Origin::None => true,
            Origin::Mobj(m) => Some(m) == self.players[self.consoleplayer].mo || m >= self.mobjs.len(),
            _ => false,
        }
    }

    /// §2.2 and §2.3 for a source that isn't central: (volume, sep, source at listener's x and y) or `None`.
    fn adjust_params(&self, o: Origin) -> Option<(i32, i32, bool)> {
        let (sx, sy) = self.origin_pos(o)?;
        let Some(l) = self.listener() else {
            // no listener body (between levels): heard like a sound from nowhere
            return Some((self.sfx_volume(), NORM_SEP, false));
        };
        let (lx, ly) = (self.mobjs[l].x, self.mobjs[l].y);
        let sep = stereo_sep(lx, ly, sx, sy);
        let vol = attenuated_volume(lx, ly, sx, sy, self.sfx_volume(), self.gamemap == 8)?;
        Some((vol, sep, sx == lx && sy == ly))
    }

    /// Lump index and duration in ms (at pitch 128) of a sound; looks it up once.
    fn sound_lump(&mut self, sfx_id: usize) -> (Option<usize>, f64) {
        if self.snd.lump_cache.len() < SOUNDS.len() {
            self.snd.lump_cache.resize(SOUNDS.len(), None);
        }
        if let Some(v) = self.snd.lump_cache[sfx_id] {
            return v;
        }
        let info = &SOUNDS[sfx_id];
        let name = if info.link != 0 { SOUNDS[info.link].name } else { info.name };
        let lump = self.wad.check(&format!("DS{}", name));
        let dur = match lump.and_then(|l| parse_sound_lump(self.wad.data(l))) {
            Some((rate, n)) => n as f64 * 1000.0 / rate as f64,
            None => 0.0,
        };
        let v = (lump, dur);
        self.snd.lump_cache[sfx_id] = Some(v);
        v
    }

    /// Starts a sound (§3).
    pub fn start_sound(&mut self, origin: Origin, sfx_id: usize) {
        if sfx_id < 1 || sfx_id > data::NUM_SOUNDS {
            self.fatal(format!("Bad sfx #: {}", sfx_id));
            return;
        }
        if sfx_id >= SOUNDS.len() {
            // number 109 passes the check but has no entry; treat it as silent
            return;
        }
        let nch = self.cfg.snd_channels.max(0) as usize;
        self.snd.muted = self.nodraw;
        self.snd.ensure_channels(nch);
        let info = &SOUNDS[sfx_id];
        let mut volume = self.sfx_volume();
        let mut pitch = 128;
        let priority = info.priority;
        // 1. linked sound
        if info.link != 0 {
            pitch = info.pitch;
            volume += info.volume;
            if volume < 1 {
                return;
            }
            volume = volume.min(self.sfx_volume());
        }
        // 2./3. volume and direction
        let mut sep = NORM_SEP;
        if !self.origin_is_central(origin) {
            match self.adjust_params(origin) {
                Some((v, s, same_pos)) => {
                    volume = v;
                    sep = if same_pos { NORM_SEP } else { s };
                }
                None => return,
            }
        }
        // 4. one display draw
        if (sfx::SAWUP..=sfx::SAWHIT).contains(&sfx_id) {
            pitch += 8 - (self.rng.m_random() & 15);
        } else if sfx_id != sfx::ITEMUP && sfx_id != sfx::TINK {
            pitch += 16 - (self.rng.m_random() & 31);
        }
        let pitch = if self.snd.pitchshift { pitch.clamp(0, 255) } else { 128 };
        // 5. the sound of the same source stops
        if let Some(c) = self.snd.channels.iter().position(|c| c.origin == Some(origin)) {
            self.snd.stop_channel(c);
        }
        // 6. choose a channel
        let ch = match self.snd.channels.iter().position(|c| !c.active()) {
            Some(c) => c,
            None => match self.snd.channels.iter().position(|c| c.priority >= priority) {
                Some(c) => {
                    self.snd.stop_channel(c);
                    c
                }
                None => return,
            },
        };
        // 7. start
        let (lump, dur) = self.sound_lump(sfx_id);
        if lump.is_none() && !self.nodraw {
            let name = SOUNDS[if info.link != 0 { info.link } else { sfx_id }].name;
            self.fatal(format!("W_GetNumForName: DS{} not found!", name.to_ascii_uppercase()));
            return;
        }
        let now = self.snd.now_ms();
        self.snd.next_handle = self.snd.next_handle.wrapping_add(1);
        let handle = self.snd.next_handle;
        self.snd.channels[ch] = Channel {
            sfx: sfx_id,
            origin: Some(origin),
            priority,
            volume,
            sep,
            pitch,
            handle,
            end_ms: now + dur / pitch_speed(pitch),
        };
        if ch < AUDIBLE_CHANNELS && !self.nodraw {
            self.snd.cmds.push(SoundCmd::Start { channel: ch, lump, volume, sep, pitch, handle });
        }
    }

    pub fn start_sound_mobj(&mut self, mo: MobjId, sfx: usize) {
        self.start_sound(Origin::Mobj(mo), sfx);
    }

    /// Stops the sound of a source (an object removed from the level).
    pub fn stop_sound_origin(&mut self, origin: Origin) {
        self.snd.muted = self.nodraw;
        if let Some(c) = self.snd.channels.iter().position(|c| c.origin == Some(origin)) {
            self.snd.stop_channel(c);
        }
    }

    fn stop_all_sounds(&mut self) {
        for c in 0..self.snd.channels.len() {
            self.snd.stop_channel(c);
        }
    }

    /// Once per displayed picture, after the tics and before drawing, except during a screen melt (§4).
    pub fn update_sounds(&mut self) {
        let nch = self.cfg.snd_channels.max(0) as usize;
        self.snd.muted = self.nodraw;
        self.snd.ensure_channels(nch);
        let now = self.snd.now_ms();
        for c in 0..self.snd.channels.len() {
            let ch = &self.snd.channels[c];
            let Some(origin) = ch.origin else { continue };
            if now >= ch.end_ms {
                self.snd.stop_channel(c);
                continue;
            }
            if self.origin_is_central(origin) {
                continue;
            }
            match self.adjust_params(origin) {
                None => self.snd.stop_channel(c),
                Some((v, s, _)) => {
                    let ch = &mut self.snd.channels[c];
                    if ch.volume != v || ch.sep != s {
                        ch.volume = v;
                        ch.sep = s;
                        let handle = ch.handle;
                        if c < AUDIBLE_CHANNELS && !self.nodraw {
                            self.snd.cmds.push(SoundCmd::Update { channel: c, volume: v, sep: s, handle });
                        }
                    }
                }
            }
        }
        let mv = self.music_volume();
        if self.snd.sent_music_volume != Some(mv) {
            self.snd.sent_music_volume = Some(mv);
            if !self.nodraw {
                self.snd.cmds.push(SoundCmd::MusicVolume(mv));
            }
        }
    }

    /// The level's music (§5.2), `None` if there is none (a fatal error).
    pub fn level_music(&self) -> Option<usize> {
        if self.gamemode == GameMode::Commercial {
            let m = mus::RUNNIN as i32 + self.gamemap - 1;
            if self.gamemap >= 1 && (m as usize) < MUSIC_NAMES.len() { Some(m as usize) } else { None }
        } else if self.gameepisode == 4 {
            const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            let name = *E4.get((self.gamemap - 1).clamp(0, 8) as usize)?;
            MUSIC_NAMES.iter().position(|&n| n == name)
        } else if (1..=3).contains(&self.gameepisode) && (1..=9).contains(&self.gamemap) {
            Some(mus::E1M1 + (self.gameepisode as usize - 1) * 9 + self.gamemap as usize - 1)
        } else {
            None
        }
    }

    /// Level start: stop all sounds, choose the level's music.
    pub fn s_start(&mut self) {
        let nch = self.cfg.snd_channels.max(0) as usize;
        self.snd.muted = self.nodraw;
        self.snd.ensure_channels(nch);
        self.stop_all_sounds();
        if self.snd.mus_paused {
            self.snd.mus_paused = false;
            if !self.nodraw {
                self.snd.cmds.push(SoundCmd::MusicResume);
            }
        }
        match self.level_music() {
            Some(m) => self.change_music(m, true),
            None => self.fatal("Attempted to play invalid music!".into()),
        }
    }

    /// Changes the music (§5.1).
    pub fn change_music(&mut self, music: usize, looping: bool) {
        if music < 1 || music >= MUSIC_NAMES.len() {
            self.fatal(format!("Bad music number {}", music));
            return;
        }
        if self.snd.mus_playing == music {
            return;
        }
        let mut name = MUSIC_NAMES[music];
        if music == mus::INTRO && self.wad.check("D_INTROA").is_some() {
            name = "introa";
        }
        let Some(lump) = self.wad.check(&format!("D_{}", name)) else {
            self.fatal(format!("W_GetNumForName: D_{} not found!", name.to_ascii_uppercase()));
            return;
        };
        self.snd.mus_playing = music;
        self.snd.mus_looping = looping;
        self.snd.mus_paused = false;
        if !self.nodraw {
            let mv = self.music_volume();
            if self.snd.sent_music_volume != Some(mv) {
                self.snd.sent_music_volume = Some(mv);
                self.snd.cmds.push(SoundCmd::MusicVolume(mv));
            }
            self.snd.cmds.push(SoundCmd::MusicPlay { lump, looping });
        }
    }

    /// Pausing the game halts only the music.
    pub fn s_pause_sound(&mut self) {
        if self.snd.mus_playing != 0 && !self.snd.mus_paused {
            self.snd.mus_paused = true;
            if !self.nodraw {
                self.snd.cmds.push(SoundCmd::MusicPause);
            }
        }
    }

    pub fn s_resume_sound(&mut self) {
        if self.snd.mus_playing != 0 && self.snd.mus_paused {
            self.snd.mus_paused = false;
            if !self.nodraw {
                self.snd.cmds.push(SoundCmd::MusicResume);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::fixed::{ANG180, FRACUNIT as U};

    #[test]
    fn separation_numbers() {
        // east → right, west → left, north/south nearly center (listener faces 90°)
        assert_eq!(stereo_sep(0, 0, 300 * U, 0), 224);
        assert_eq!(stereo_sep(0, 0, -300 * U, 0), 33);
        assert_eq!(stereo_sep(0, 0, 0, 300 * U), 129);
        assert_eq!(stereo_sep(0, 0, 0, -300 * U), 129);
        let _ = ANG180;
    }

    #[test]
    fn attenuation_numbers() {
        assert_eq!(attenuated_volume(0, 0, 150 * U, 0, 64, false), Some(64));
        assert_eq!(attenuated_volume(0, 0, 1000 * U, 0, 64, false), Some(12));
        assert_eq!(attenuated_volume(0, 0, 1201 * U, 0, 64, false), None);
        // n = 16 is the last audible one at V = 64
        assert_eq!(attenuated_volume(0, 0, 1184 * U, 0, 64, false), Some(1));
        assert_eq!(attenuated_volume(0, 0, 1185 * U, 0, 64, false), None);
        // fractional distance: n is rounded down before multiplying
        assert_eq!(attenuated_volume(0, 0, 1000 * U + 1, 0, 64, false), Some(12));
        // map 8: far sounds stay at 15
        assert_eq!(attenuated_volume(0, 0, 5000 * U, 0, 64, true), Some(15));
        assert_eq!(attenuated_volume(0, 0, 5000 * U, 0, 0, true), Some(15));
        assert_eq!(attenuated_volume(0, 0, 1000 * U, 0, 64, true), Some(15 + 49 * 200 / 1000));
        // approximate distance: 300, 400 → 400 + 300 − 150 = 550 → n = 650
        assert_eq!(attenuated_volume(0, 0, 300 * U, 400 * U, 64, false), Some(64 * 650 / 1000));
    }

    #[test]
    fn lump_validation() {
        let mut d = vec![3, 0, 0x11, 0x2b, 49, 0, 0, 0];
        d.extend(std::iter::repeat(128).take(49));
        assert_eq!(parse_sound_lump(&d), Some((11025, 17)));
        d[4] = 48;
        assert_eq!(parse_sound_lump(&d), None);
        d[4] = 60;
        assert_eq!(parse_sound_lump(&d), None);
    }
}
