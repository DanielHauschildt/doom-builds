//! Sound channel logic (chapter 11 §1-§5). Mixing is done by the platform layer,
//! which consumes `SoundState::events`.
use super::*;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    None,
    Mobj(usize),
    Sector(usize),
    /// a switch timer place
    Button(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Channel {
    pub sfx: usize,
    pub origin: Origin,
    pub ends_at: f64,
}

#[derive(Clone, Debug)]
pub enum SoundEvent {
    Start { channel: usize, lump: String, volume: i32, sep: i32, pitch: i32 },
    Stop { channel: usize },
    Update { channel: usize, volume: i32, sep: i32 },
    Music { name: String, looping: bool },
    MusicPause(bool),
}

#[derive(Clone)]
pub struct SoundState {
    pub channels: Vec<Option<Channel>>,
    /// settings 0..15
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub music: Option<String>,
    pub events: Vec<SoundEvent>,
    /// seconds since start, set by the platform before ticking
    pub now: f64,
    pub lengths: std::collections::HashMap<usize, f64>,
    pub enabled: bool,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            channels: vec![None; 8],
            sfx_volume: 8,
            music_volume: 8,
            music: None,
            events: Vec::new(),
            now: 0.0,
            lengths: Default::default(),
            enabled: true,
        }
    }
}

impl Game {
    fn origin_pos(&self, o: Origin) -> Option<(Fixed, Fixed)> {
        match o {
            Origin::None => None,
            Origin::Mobj(m) => self.mobjs.get(m).map(|m| (m.x, m.y)),
            Origin::Sector(s) => self.lev.sectors.get(s).map(|s| (s.soundorg_x, s.soundorg_y)),
            Origin::Button(i) => {
                let x = if i + 1 < self.buttonlist.len() { self.buttonlist[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    fn listener(&self) -> Option<usize> {
        self.players[self.consoleplayer].mo
    }

    /// S_AdjustSoundParams: Some((vol, sep)) if audible
    fn adjust_sound_params(&self, listener: usize, src: (Fixed, Fixed)) -> Option<(i32, i32)> {
        let l = &self.mobjs[listener];
        let adx = l.x.wrapping_sub(src.0).wrapping_abs();
        let ady = l.y.wrapping_sub(src.1).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        const CLIP: Fixed = 1200 * FRACUNIT;
        const CLOSE: Fixed = 200 * FRACUNIT;
        if self.gamemap != 8 && dist > CLIP {
            return None;
        }
        let mut angle = point_to_angle2(l.x, l.y, src.0, src.1);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(l.angle));
        }
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine(a)) >> FRACBITS);
        let v = self.snd.sfx_volume * 8;
        let vol = if dist < CLOSE {
            v
        } else if self.gamemap == 8 {
            if dist > CLIP {
                dist = CLIP;
            }
            15 + ((v - 15) * ((CLIP - dist) >> FRACBITS)) / 1000
        } else {
            (v * ((CLIP - dist) >> FRACBITS)) / 1000
        };
        if vol > 0 {
            Some((vol, sep))
        } else {
            None
        }
    }

    fn stop_channel(&mut self, c: usize) {
        if self.snd.channels[c].is_some() {
            self.snd.channels[c] = None;
            self.snd.events.push(SoundEvent::Stop { channel: c });
        }
    }

    pub fn stop_sound_origin(&mut self, origin: Origin) {
        for c in 0..self.snd.channels.len() {
            if let Some(ch) = self.snd.channels[c] {
                if ch.origin == origin {
                    self.stop_channel(c);
                    break;
                }
            }
        }
    }

    fn sfx_length(&mut self, lumpsfx: usize) -> f64 {
        if let Some(&l) = self.snd.lengths.get(&lumpsfx) {
            return l;
        }
        let name = format!("DS{}", SFX[lumpsfx].name.to_uppercase());
        let len = match self.wad.check_num(&name) {
            Some(l) => {
                let d = self.wad.lump(l);
                if d.len() < 8 || u16::from_le_bytes([d[0], d[1]]) != 3 {
                    0.0
                } else {
                    let rate = u16::from_le_bytes([d[2], d[3]]) as f64;
                    let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
                    if c > d.len() - 8 || c <= 48 || rate <= 0.0 {
                        0.0
                    } else {
                        (c - 32) as f64 / rate
                    }
                }
            }
            None => {
                if self.snd.enabled {
                    crate::fatal(&format!("W_GetNumForName: {} not found!", name));
                }
                0.0
            }
        };
        self.snd.lengths.insert(lumpsfx, len);
        len
    }

    pub fn start_sound(&mut self, origin: Origin, sfx_id: i32) {
        if sfx_id < 1 || sfx_id > 108 {
            crate::fatal(&format!("Bad sfx #: {}", sfx_id));
        }
        let sfx_id = sfx_id as usize;
        let info = SFX[sfx_id];
        let setting = self.snd.sfx_volume * 8;
        let mut volume = setting;
        let mut pitch = 128;
        let mut lumpsfx = sfx_id;
        if info.link != 0 {
            pitch = info.pitch;
            volume += info.volume;
            if volume < 1 {
                return;
            }
            if volume > setting {
                volume = setting;
            }
            lumpsfx = info.link as usize;
        }
        let listener = self.listener();
        let mut sep = 128;
        let is_listener = matches!((origin, listener), (Origin::Mobj(m), Some(l)) if m == l);
        if origin != Origin::None && !is_listener {
            if let (Some(l), Some(pos)) = (listener, self.origin_pos(origin)) {
                match self.adjust_sound_params(l, pos) {
                    Some((v, s)) => {
                        volume = v;
                        sep = s;
                    }
                    None => return,
                }
                if pos.0 == self.mobjs[l].x && pos.1 == self.mobjs[l].y {
                    sep = 128;
                }
            }
        }
        if sfx_id >= SFX_SAWUP as usize && sfx_id <= SFX_SAWHIT as usize {
            pitch += 8 - (self.rng.m_random() & 15);
        } else if sfx_id != SFX_ITEMUP as usize && sfx_id != SFX_TINK as usize {
            pitch += 16 - (self.rng.m_random() & 31);
        }
        pitch = pitch.clamp(0, 255);
        self.stop_sound_origin(origin);
        let n = self.snd.channels.len();
        let mut cnum = n;
        for c in 0..n {
            if self.snd.channels[c].is_none() {
                cnum = c;
                break;
            }
        }
        if cnum == n {
            for c in 0..n {
                if SFX[self.snd.channels[c].unwrap().sfx].priority >= info.priority {
                    cnum = c;
                    break;
                }
            }
            if cnum == n {
                return;
            }
            self.stop_channel(cnum);
        }
        let len = self.sfx_length(lumpsfx);
        let pitch_factor = if self.settings.pitchshift { 2.0 - pitch as f64 / 128.0 } else { 1.0 };
        self.snd.channels[cnum] = Some(Channel { sfx: sfx_id, origin, ends_at: self.snd.now + len * pitch_factor });
        if cnum < 16 {
            self.snd.events.push(SoundEvent::Start {
                channel: cnum,
                lump: format!("DS{}", SFX[lumpsfx].name.to_uppercase()),
                volume,
                sep,
                pitch: if self.settings.pitchshift { pitch } else { 128 },
            });
        }
    }

    /// Once per displayed picture (§4).
    pub fn update_sounds(&mut self) {
        let listener = self.listener();
        for c in 0..self.snd.channels.len() {
            let Some(ch) = self.snd.channels[c] else { continue };
            if self.snd.now >= ch.ends_at {
                self.stop_channel(c);
                continue;
            }
            let is_listener = matches!((ch.origin, listener), (Origin::Mobj(m), Some(l)) if m == l);
            if ch.origin == Origin::None || is_listener {
                continue;
            }
            let (Some(l), Some(pos)) = (listener, self.origin_pos(ch.origin)) else { continue };
            match self.adjust_sound_params(l, pos) {
                None => self.stop_channel(c),
                Some((volume, sep)) => self.snd.events.push(SoundEvent::Update { channel: c, volume, sep }),
            }
        }
    }

    pub fn stop_all_sounds(&mut self) {
        for c in 0..self.snd.channels.len() {
            self.stop_channel(c);
        }
    }

    /// S_Start: at a level start.
    pub fn s_start(&mut self) {
        self.stop_all_sounds();
        let name = if self.mode == Mode::Commercial {
            let idx = MUSIC_NAMES.iter().position(|&n| n == "runnin").unwrap() + (self.gamemap - 1).max(0) as usize;
            if idx >= MUSIC_NAMES.len() {
                crate::fatal("Bad music number");
            }
            MUSIC_NAMES[idx].to_string()
        } else if self.gameepisode < 4 {
            format!("e{}m{}", self.gameepisode.max(1), self.gamemap)
        } else {
            const SP: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            SP[((self.gamemap - 1).clamp(0, 8)) as usize].to_string()
        };
        self.s_start_music(&name, true);
    }

    pub fn s_start_music(&mut self, name: &str, looping: bool) {
        if self.snd.music.as_deref() == Some(name) {
            return;
        }
        let lump = format!("D_{}", name.to_uppercase());
        if self.wad.check_num(&lump).is_none() {
            crate::fatal(&format!("W_GetNumForName: {} not found!", lump));
        }
        self.snd.music = Some(name.to_string());
        self.snd.events.push(SoundEvent::Music { name: lump, looping });
    }

    pub fn s_pause(&mut self) {
        self.snd.events.push(SoundEvent::MusicPause(true));
    }
    pub fn s_resume(&mut self) {
        self.snd.events.push(SoundEvent::MusicPause(false));
    }
}
