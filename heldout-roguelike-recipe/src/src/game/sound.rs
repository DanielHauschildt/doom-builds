//! Sound logic (chapter 11 §1 to §5). Deciding which sound plays where is part of the game, because it
//! makes display draws. The platform's mixer only follows the events produced here.
use super::types::*;
use super::Game;
use crate::data::*;
use crate::fixed::*;
use crate::level::*;

#[derive(Clone, Copy, Debug)]
pub struct Channel {
    pub sfx: i32,
    pub origin: SoundOrigin,
    pub priority: i32,
    pub end_ms: f64,
}

#[derive(Clone, Debug)]
pub enum SoundEvent {
    Start { ch: usize, lump: usize, vol: i32, sep: i32, pitch: i32 },
    Stop { ch: usize },
    Update { ch: usize, vol: i32, sep: i32 },
}

pub struct SoundState {
    pub channels: Vec<Option<Channel>>,
    pub events: Vec<SoundEvent>,
    /// music now playing: (lump name, looping)
    pub music: Option<(String, bool)>,
    pub music_changed: bool,
    pub music_paused: bool,
    pub now_ms: f64,
    pub pitchshift: bool,
    lumps: Vec<Option<Option<(usize, f64)>>>,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            channels: vec![None; 8],
            events: Vec::new(),
            music: None,
            music_changed: false,
            music_paused: false,
            now_ms: 0.0,
            pitchshift: false,
            lumps: vec![None; SFX.len()],
        }
    }
}

impl Game {
    fn sound_volume(&self) -> i32 {
        self.sfx_volume * 8
    }

    fn listener(&self) -> Option<MobjId> {
        let mo = self.players[self.consoleplayer].mo;
        if mo == NOMOBJ {
            None
        } else {
            Some(mo)
        }
    }

    fn origin_pos(&self, o: SoundOrigin) -> Option<(Fixed, Fixed)> {
        match o {
            SoundOrigin::None => None,
            SoundOrigin::Mobj(m) => Some((self.mobjs[m as usize].x, self.mobjs[m as usize].y)),
            SoundOrigin::Sector(s) => Some((self.level.sectors[s].soundorg_x, self.level.sectors[s].soundorg_y)),
            SoundOrigin::Switch(k) => Some(self.switch_sound_pos(k)),
        }
    }

    /// §2.2 and §2.3: (audible, volume, separation)
    fn adjust_sound_params(&self, lis: MobjId, sx: Fixed, sy: Fixed) -> (bool, i32, i32) {
        let l = &self.mobjs[lis as usize];
        let adx = l.x.wrapping_sub(sx).wrapping_abs();
        let ady = l.y.wrapping_sub(sy).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        const CLIP: Fixed = 1200 * FRACUNIT;
        if self.gamemap != 8 && dist > CLIP {
            return (false, 0, 0);
        }
        let angle = point_to_angle2(l.x, l.y, sx, sy);
        let angle = if angle > l.angle { angle.wrapping_sub(l.angle) } else { angle.wrapping_add(0xffff_ffff - l.angle) };
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine((angle >> 19) as usize)) >> FRACBITS);
        let v = self.sound_volume();
        let vol = if dist < 200 * FRACUNIT {
            v
        } else if self.gamemap == 8 {
            if dist > CLIP {
                dist = CLIP;
            }
            15 + ((v - 15) * ((CLIP - dist) >> FRACBITS)) / 1000
        } else {
            (v * ((CLIP - dist) >> FRACBITS)) / 1000
        };
        (vol > 0, vol, sep)
    }

    fn sfx_lump(&mut self, sfx: i32) -> Option<(usize, f64)> {
        let i = sfx as usize;
        if let Some(c) = self.sound.lumps[i] {
            return c;
        }
        let name = format!("DS{}", SFX[i].name.to_ascii_uppercase());
        let r = self.wad.check_num(&name).map(|l| {
            let d = self.wad.lump(l);
            let rate = if d.len() >= 8 { u16::from_le_bytes([d[2], d[3]]) as f64 } else { 11025.0 };
            let n = if d.len() >= 8 { u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as f64 } else { 0.0 };
            (l, if rate > 0.0 { (n - 32.0).max(0.0) * 1000.0 / rate } else { 0.0 })
        });
        self.sound.lumps[i] = Some(r);
        r
    }

    fn stop_channel(&mut self, c: usize) {
        if self.sound.channels[c].is_some() {
            self.sound.channels[c] = None;
            self.sound.events.push(SoundEvent::Stop { ch: c });
        }
    }

    pub fn stop_sound(&mut self, origin: SoundOrigin) {
        for c in 0..self.sound.channels.len() {
            if let Some(ch) = self.sound.channels[c] {
                if ch.origin == origin {
                    self.stop_channel(c);
                    break;
                }
            }
        }
    }

    /// §3
    pub fn start_sound(&mut self, origin: SoundOrigin, sfx: i32) {
        if !(1..=109).contains(&sfx) {
            crate::fatal(&format!("Bad sfx #: {}", sfx));
        }
        if sfx as usize >= SFX.len() {
            return;
        }
        let info = &SFX[sfx as usize];
        let mut volume = self.sound_volume();
        let mut pitch = 128;
        let priority = info.priority;
        let mut real = sfx;
        if info.link > 0 {
            pitch = info.pitch;
            volume += info.volume;
            if volume < 1 {
                return;
            }
            volume = volume.min(self.sound_volume());
            real = info.link;
        }
        let mut sep = 128;
        let lis = self.listener();
        if let (Some((x, y)), Some(l)) = (self.origin_pos(origin), lis) {
            if origin != SoundOrigin::Mobj(l) {
                let (ok, v, s) = self.adjust_sound_params(l, x, y);
                volume = v;
                sep = s;
                if x == self.mobjs[l as usize].x && y == self.mobjs[l as usize].y {
                    sep = 128;
                }
                if !ok {
                    return;
                }
            }
        }
        if (10..=13).contains(&sfx) {
            pitch += 8 - (self.m_random() & 15);
        } else if sfx != SFX_ITEMUP && sfx != SFX_TINK {
            pitch += 16 - (self.m_random() & 31);
        }
        pitch = pitch.clamp(0, 255);
        self.stop_sound(origin);
        // choose a channel
        let n = self.sound.channels.len();
        let mut cnum = (0..n).find(|&c| self.sound.channels[c].is_none());
        if cnum.is_none() {
            cnum = (0..n).find(|&c| self.sound.channels[c].map(|ch| ch.priority >= priority).unwrap_or(false));
            if let Some(c) = cnum {
                self.stop_channel(c);
            }
        }
        let Some(c) = cnum else { return };
        let (lump, dur) = match self.sfx_lump(real) {
            Some(x) => x,
            None => (usize::MAX, 0.0),
        };
        let pitch_used = if self.sound.pitchshift { pitch } else { 128 };
        let dur = dur * (2.0 - pitch_used as f64 / 128.0);
        self.sound.channels[c] = Some(Channel { sfx, origin, priority, end_ms: self.sound.now_ms + dur });
        if lump != usize::MAX && c < 16 {
            self.sound.events.push(SoundEvent::Start { ch: c, lump, vol: volume, sep, pitch: pitch_used });
        }
    }

    /// §4: once per displayed picture.
    pub fn update_sounds(&mut self) {
        for c in 0..self.sound.channels.len() {
            let Some(ch) = self.sound.channels[c] else { continue };
            if self.sound.now_ms >= ch.end_ms {
                self.stop_channel(c);
                continue;
            }
            let Some(l) = self.listener() else { continue };
            if ch.origin == SoundOrigin::Mobj(l) {
                continue;
            }
            let Some((x, y)) = self.origin_pos(ch.origin) else { continue };
            let (ok, v, s) = self.adjust_sound_params(l, x, y);
            if !ok {
                self.stop_channel(c);
            } else {
                self.sound.events.push(SoundEvent::Update { ch: c, vol: v, sep: s });
            }
        }
    }

    pub fn stop_all_sounds(&mut self) {
        for c in 0..self.sound.channels.len() {
            self.stop_channel(c);
        }
    }

    /// S_Start: at a level start.
    pub fn s_start(&mut self) {
        self.stop_all_sounds();
        self.sound.music_paused = false;
        let name = if self.commercial() {
            let i = MUSIC.iter().position(|m| *m == "runnin").unwrap_or(1) + (self.gamemap as usize).saturating_sub(1);
            if i >= MUSIC.len() {
                crate::fatal("Bad music number");
            }
            MUSIC[i].to_string()
        } else if self.gameepisode < 4 {
            format!("e{}m{}", self.gameepisode, self.gamemap)
        } else {
            const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            E4[(self.gamemap.clamp(1, 9) - 1) as usize].to_string()
        };
        self.s_change_music_name(&name, true);
    }

    pub fn s_change_music_name(&mut self, name: &str, looping: bool) {
        if !MUSIC.iter().any(|m| *m == name) {
            crate::fatal(&format!("Bad music number for {}", name));
        }
        if let Some((cur, _)) = &self.sound.music {
            if cur == name {
                return;
            }
        }
        let lump = format!("D_{}", name.to_ascii_uppercase());
        if self.wad.check_num(&lump).is_none() {
            crate::fatal(&format!("W_GetNumForName: {} not found!", lump));
        }
        self.sound.music = Some((name.to_string(), looping));
        self.sound.music_changed = true;
        self.sound.music_paused = false;
    }
}

impl Game {
    /// Plays the sounds the drawing asked for.
    pub fn play_draw_sounds(&mut self) {
        let n = self.pending_draw_sounds.replace(0);
        for _ in 0..n {
            self.start_sound(super::types::SoundOrigin::None, crate::data::SFX_PISTOL);
        }
    }
}
