//! Deciding sounds (chapter 11 §1-5). The mixing is done elsewhere; this part keeps the channels,
//! makes the display draws and hands commands to whoever plays them.

use super::data::{MUSIC_NAMES, SFX};
use super::fixed::*;
use super::wad::{rd32, rdu16};
use super::*;

pub const NUMSFX: usize = 109;
pub const NORM_SEP: i32 = 128;
pub const NORM_PITCH: i32 = 128;
const CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const CLOSE_DIST: Fixed = 200 * FRACUNIT;
const ATTENUATOR: i32 = 1000;

#[derive(Clone, Copy, Debug)]
pub struct Channel {
    pub sfx: usize,
    pub origin: SoundOrigin,
    pub priority: i32,
    /// Time in seconds at which the sound ends.
    pub end: f64,
}

#[derive(Clone, Debug)]
pub enum SoundCmd {
    /// Start sound lump on a channel with volume 0..127, separation 0..254, pitch 0..255.
    Start { ch: usize, lump: usize, vol: i32, sep: i32, pitch: i32 },
    Stop { ch: usize },
    Update { ch: usize, vol: i32, sep: i32 },
    /// Music: lump number and whether it loops.
    Music { lump: usize, looping: bool },
    StopMusic,
    PauseMusic(bool),
    MusicVolume(i32),
}

#[derive(Clone, Debug)]
pub struct SoundState {
    pub channels: Vec<Option<Channel>>,
    /// Sound and music settings, 0..15.
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub pitchshift: bool,
    pub enabled: bool,
    pub now: f64,
    pub cmds: Vec<SoundCmd>,
    pub mus_playing: i32,
    pub mus_paused: bool,
    lengths: Vec<Option<f64>>,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            channels: vec![None; 8],
            sfx_volume: 8,
            music_volume: 8,
            pitchshift: false,
            enabled: true,
            now: 0.0,
            cmds: Vec::new(),
            mus_playing: 0,
            mus_paused: false,
            lengths: vec![None; NUMSFX + 1],
        }
    }
}

impl SoundState {
    pub fn set_channels(&mut self, n: usize) {
        self.channels = vec![None; n.max(1)];
    }
}

impl Game {
    fn listener(&self) -> Option<MobjId> {
        if self.gamestate != GameState::Level && self.gamestate != GameState::Intermission {
            // listener stays the body; outside a level there is no level to hear
        }
        self.players[self.consoleplayer].mo
    }

    fn origin_pos(&self, o: SoundOrigin) -> Option<(Fixed, Fixed)> {
        match o {
            SoundOrigin::None => None,
            SoundOrigin::Mobj(m) => self.mobjs.get(m).map(|m| (m.x, m.y)),
            SoundOrigin::Sector(s) => self.level.sectors.get(s).map(|s| (s.soundorg_x, s.soundorg_y)),
            SoundOrigin::Button(i) => Some(self.button_sound_pos(i)),
        }
    }

    /// Chapter 11 §2.2 and §2.3. Returns (audible, volume, separation).
    fn adjust_sound_params(&self, listener: MobjId, sx: Fixed, sy: Fixed) -> (bool, i32, i32) {
        let l = &self.mobjs[listener];
        let vset = self.sound.sfx_volume * 8;
        let adx = (l.x.wrapping_sub(sx)).wrapping_abs();
        let ady = (l.y.wrapping_sub(sy)).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > CLIPPING_DIST {
            return (false, 0, 0);
        }
        let mut angle = point_to_angle2(l.x, l.y, sx, sy);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(l.angle));
        }
        let fa = (angle >> ANGLETOFINESHIFT) as usize;
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine(fa)) >> FRACBITS);
        let vol = if dist < CLOSE_DIST {
            vset
        } else if self.gamemap == 8 {
            if dist > CLIPPING_DIST {
                dist = CLIPPING_DIST;
            }
            15 + ((vset - 15) * ((CLIPPING_DIST - dist) >> FRACBITS)) / ATTENUATOR
        } else {
            (vset * ((CLIPPING_DIST - dist) >> FRACBITS)) / ATTENUATOR
        };
        (vol > 0, vol, sep)
    }

    fn sfx_length(&mut self, sfx: usize, pitch: i32) -> f64 {
        if self.sound.lengths[sfx].is_none() {
            let base = if SFX[sfx].link >= 0 { SFX[sfx].link as usize } else { sfx };
            let name = format!("ds{}", SFX[base].name);
            let len = match self.wad.check_num(&name) {
                Some(l) => {
                    let d = self.wad.lump(l);
                    if d.len() < 8 || rdu16(d, 0) != 3 {
                        0.0
                    } else {
                        let rate = rdu16(d, 2) as f64;
                        let c = rd32(d, 4) as i64;
                        if c > d.len() as i64 - 8 || c <= 48 || rate <= 0.0 {
                            0.0
                        } else {
                            (c - 32) as f64 / rate
                        }
                    }
                }
                None => {
                    if self.sound.enabled {
                        fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase()));
                    }
                    0.0
                }
            };
            self.sound.lengths[sfx] = Some(len);
        }
        let l = self.sound.lengths[sfx].unwrap();
        l * (2.0 - pitch as f64 / 128.0)
    }

    fn stop_channel(&mut self, ch: usize) {
        if self.sound.channels[ch].is_some() {
            self.sound.channels[ch] = None;
            self.sound.cmds.push(SoundCmd::Stop { ch });
        }
    }

    /// Chapter 11 §3.
    pub fn start_sound(&mut self, origin: SoundOrigin, sfx: i32) {
        if sfx < 1 || sfx > NUMSFX as i32 {
            fatal(&format!("Bad sfx #: {}", sfx));
        }
        let sfxu = sfx as usize;
        let def = &SFX[sfxu];
        let vset = self.sound.sfx_volume * 8;
        let mut vol = vset;
        let mut pitch = NORM_PITCH;
        let priority = def.priority;
        if def.link >= 0 {
            pitch = def.pitch;
            vol += def.volume;
            if vol < 1 {
                return;
            }
            if vol > vset {
                vol = vset;
            }
        }
        let mut sep = NORM_SEP;
        let listener = self.listener();
        let is_listener = matches!((origin, listener), (SoundOrigin::Mobj(m), Some(l)) if m == l);
        if !matches!(origin, SoundOrigin::None) && !is_listener {
            if let (Some(l), Some((sx, sy))) = (listener, self.origin_pos(origin)) {
                let (audible, v, s) = self.adjust_sound_params(l, sx, sy);
                vol = v;
                sep = s;
                if sx == self.mobjs[l].x && sy == self.mobjs[l].y {
                    sep = NORM_SEP;
                }
                if !audible {
                    return;
                }
            }
        }
        if sfx != sfx::ITEMUP && sfx != sfx::TINK {
            let r = self.rng.m_random();
            if (sfx::SAWUP..=sfx::SAWHIT).contains(&sfx) {
                pitch += 8 - (r & 15);
            } else {
                pitch += 16 - (r & 31);
            }
        }
        if !self.sound.pitchshift {
            pitch = NORM_PITCH;
        }
        pitch = pitch.clamp(0, 255);
        // a source has one sound at a time
        self.stop_sound(origin);
        // choose a channel
        let n = self.sound.channels.len();
        let mut cnum = (0..n).find(|&c| self.sound.channels[c].is_none());
        if cnum.is_none() {
            cnum = (0..n).find(|&c| self.sound.channels[c].map(|ch| ch.priority >= priority).unwrap_or(false));
            match cnum {
                Some(c) => self.stop_channel(c),
                None => return,
            }
        }
        let ch = cnum.unwrap();
        let base = if def.link >= 0 { def.link as usize } else { sfxu };
        let len = self.sfx_length(sfxu, pitch);
        self.sound.channels[ch] = Some(Channel { sfx: sfxu, origin, priority, end: self.sound.now + len });
        if self.sound.enabled {
            let name = format!("ds{}", SFX[base].name);
            if let Some(lump) = self.wad.check_num(&name) {
                self.sound.cmds.push(SoundCmd::Start { ch, lump, vol: vol.clamp(0, 127), sep, pitch });
            }
        }
    }

    /// Stops the sound on the lowest channel that plays one from this source.
    pub fn stop_sound(&mut self, origin: SoundOrigin) {
        for c in 0..self.sound.channels.len() {
            if let Some(ch) = self.sound.channels[c] {
                if ch.origin == origin {
                    self.stop_channel(c);
                    return;
                }
            }
        }
    }

    pub fn stop_all_sounds(&mut self) {
        for c in 0..self.sound.channels.len() {
            self.stop_channel(c);
        }
    }

    /// Chapter 11 §4, once per displayed picture. `now` is the time in seconds.
    pub fn update_sounds(&mut self, now: f64) {
        self.sound.now = now;
        let listener = self.listener();
        for c in 0..self.sound.channels.len() {
            let ch = match self.sound.channels[c] {
                Some(ch) => ch,
                None => continue,
            };
            if now >= ch.end {
                self.stop_channel(c);
                continue;
            }
            let is_listener = matches!((ch.origin, listener), (SoundOrigin::Mobj(m), Some(l)) if m == l);
            if matches!(ch.origin, SoundOrigin::None) || is_listener {
                continue;
            }
            if let (Some(l), Some((sx, sy))) = (listener, self.origin_pos(ch.origin)) {
                let (audible, vol, sep) = self.adjust_sound_params(l, sx, sy);
                if !audible {
                    self.stop_channel(c);
                } else {
                    self.sound.cmds.push(SoundCmd::Update { ch: c, vol: vol.clamp(0, 127), sep });
                }
            }
        }
    }

    // ---------------- music (§5) ----------------

    pub fn change_music(&mut self, mut musicnum: i32, looping: bool) {
        if musicnum < 1 || musicnum > 67 {
            fatal(&format!("Bad music number {}", musicnum));
        }
        if MUSIC_NAMES[musicnum as usize] == "intro" {
            if let Some(i) = MUSIC_NAMES.iter().position(|n| *n == "introa") {
                if self.wad.check_num("d_introa").is_some() {
                    musicnum = i as i32;
                }
            }
        }
        if self.sound.mus_playing == musicnum {
            return;
        }
        let name = format!("d_{}", MUSIC_NAMES[musicnum as usize]);
        let lump = match self.wad.check_num(&name) {
            Some(l) => l,
            None => fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())),
        };
        self.sound.mus_playing = musicnum;
        self.sound.mus_paused = false;
        self.sound.cmds.push(SoundCmd::Music { lump, looping });
    }

    pub fn music_by_name(&mut self, name: &str, looping: bool) {
        match MUSIC_NAMES.iter().position(|n| *n == name) {
            Some(i) => self.change_music(i as i32, looping),
            None => fatal(&format!("unknown music {}", name)),
        }
    }

    pub fn pause_music(&mut self, pause: bool) {
        if self.sound.mus_paused != pause {
            self.sound.mus_paused = pause;
            self.sound.cmds.push(SoundCmd::PauseMusic(pause));
        }
    }

    /// Music of the level (chapter 11 §5.2), at the start of a level.
    pub fn start_level_music(&mut self) {
        let name: String = if self.gamemode == GameMode::Commercial {
            let base = MUSIC_NAMES.iter().position(|n| *n == "runnin").unwrap() as i32;
            let n = base + self.gamemap - 1;
            if n < 1 || n > 67 {
                fatal(&format!("Bad music number {}", n));
            }
            MUSIC_NAMES[n as usize].to_string()
        } else if self.gameepisode < 4 {
            format!("e{}m{}", self.gameepisode, self.gamemap)
        } else {
            let e4 = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            e4[((self.gamemap - 1).clamp(0, 8)) as usize].to_string()
        };
        self.music_by_name(&name, true);
    }
}
