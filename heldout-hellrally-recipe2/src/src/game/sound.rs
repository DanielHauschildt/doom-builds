//! Chapter 11: which sounds start, on which channel, how loud. The game side only decides;
//! the platform plays the events. Nothing here changes the game state; display draws are made here.
#![allow(dead_code)]
use super::defs::*;
use super::*;
use crate::data::SFX;
use crate::wad::Wad;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Nowhere,
    Mobj(MobjId),
    Sector(usize),
    Button(usize),
    /// a fixed point (a removed slick); never the same source as another
    Pos(Fixed, Fixed),
}

pub fn sfx(name: &str) -> usize {
    match SFX.iter().position(|s| s.name == name) {
        Some(i) => i,
        None => panic!("unknown sound {}", name),
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Channel {
    pub sfx: usize,
    pub source: Source,
    pub priority: i32,
    /// time (in ms of the platform clock) when it ends
    pub ends_at: f64,
}

#[derive(Clone, Debug)]
pub enum SoundEvent {
    Start { channel: usize, sfx: usize, vol: i32, sep: i32, pitch: i32 },
    Stop { channel: usize },
    Update { channel: usize, vol: i32, sep: i32 },
    Music { name: String, looping: bool },
    MusicPause(bool),
    MusicVolume(i32),
    StopMusic,
}

pub struct SoundState {
    pub channels: Vec<Option<Channel>>,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub events: Vec<SoundEvent>,
    /// length of each sound in ms, None = invalid (silent)
    pub lengths: Vec<Option<f64>>,
    pub now_ms: f64,
    pub current_music: Option<String>,
    pub pitch_shift: bool,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            channels: vec![None; 8],
            sfx_volume: 8,
            music_volume: 8,
            events: Vec::new(),
            lengths: vec![None; SFX.len()],
            now_ms: 0.0,
            current_music: None,
            pitch_shift: false,
        }
    }
}

pub fn sound_lump_name(sfx: usize) -> String {
    let s = &SFX[sfx];
    let n = if s.link >= 0 { SFX[s.link as usize].name } else { s.name };
    format!("DS{}", n.to_uppercase())
}

impl SoundState {
    pub fn load_lengths(&mut self, wad: &Wad) {
        for i in 1..SFX.len() {
            let name = sound_lump_name(i);
            self.lengths[i] = wad.try_lump(&name).and_then(|b| {
                if b.len() < 8 {
                    return None;
                }
                let fmt = u16::from_le_bytes([b[0], b[1]]);
                let rate = u16::from_le_bytes([b[2], b[3]]) as f64;
                let c = u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize;
                if fmt != 3 || c > b.len() - 8 || c <= 48 || rate <= 0.0 {
                    return None;
                }
                Some((c - 32) as f64 * 1000.0 / rate)
            });
        }
    }
}

impl Game {
    fn listener(&self) -> Option<MobjId> {
        let m = self.players[self.consoleplayer].mo;
        if m == NONE || (m as usize) >= self.mobjs.len() { None } else { Some(m) }
    }

    fn source_pos(&self, s: Source) -> Option<(Fixed, Fixed)> {
        match s {
            Source::Nowhere => None,
            Source::Mobj(id) => {
                let m = self.mo(id);
                Some((m.x, m.y))
            }
            Source::Sector(sec) => self.sectors.get(sec).map(|s| s.soundorg),
            Source::Button(i) => {
                let b = &self.buttonlist[i];
                b.soundorg.and_then(|s| self.sectors.get(s).map(|s| s.soundorg))
            }
            Source::Pos(x, y) => Some((x, y)),
        }
    }

    /// §2. Returns None if not audible.
    fn adjust(&self, src: Source, centered_if_same: bool) -> Option<(i32, i32)> {
        let v = self.sound.sfx_volume * 8;
        let lis = self.listener();
        let is_listener = matches!(src, Source::Mobj(id) if Some(id) == lis);
        let Some((sx, sy)) = self.source_pos(src) else { return Some((v, 128)) };
        if is_listener {
            return Some((v, 128));
        }
        let Some(l) = lis else { return Some((v, 128)) };
        let lm = self.mo(l);
        let adx = iabs(lm.x.wrapping_sub(sx));
        let ady = iabs(lm.y.wrapping_sub(sy));
        let dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        let map8 = self.gamemap == 8;
        if dist > 1200 * FRACUNIT && !map8 {
            return None;
        }
        // direction
        let mut angle = point_to_angle2(lm.x, lm.y, sx, sy);
        if angle > lm.angle {
            angle = angle.wrapping_sub(lm.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(lm.angle));
        }
        let an = (angle >> ANGLETOFINESHIFT) as usize;
        let mut sep = 128 - (fixed_mul(96 * FRACUNIT, finesine(an)) >> FRACBITS);
        if centered_if_same && lm.x == sx && lm.y == sy {
            sep = 128;
        }
        let vol = if dist < 200 * FRACUNIT {
            v
        } else {
            let n = ((1200 * FRACUNIT - dist.min(1200 * FRACUNIT)) >> FRACBITS) as i32;
            if map8 { 15 + (v - 15) * n / 1000 } else { v * n / 1000 }
        };
        if vol <= 0 {
            return None;
        }
        Some((vol, sep))
    }

    pub fn start_sound_mobj(&mut self, id: MobjId, s: usize) {
        self.start_sound(Source::Mobj(id), s);
    }

    /// §3.
    pub fn start_sound(&mut self, src: Source, s: usize) {
        if s < 1 || s > 108 {
            if s == 0 {
                return;
            }
            crate::fatal(&format!("Bad sfx #: {}", s));
        }
        let info = &SFX[s];
        let mut vol0 = self.sound.sfx_volume * 8;
        let mut pitch = 128;
        let mut priority = info.priority;
        if info.link >= 0 {
            pitch = info.pitch;
            priority = info.priority;
            vol0 += info.volume;
            if vol0 < 1 {
                return;
            }
            vol0 = vol0.min(self.sound.sfx_volume * 8);
        }
        let Some((mut vol, sep)) = self.adjust(src, true) else { return };
        let lis = self.listener();
        let far = !matches!(src, Source::Nowhere) && !matches!(src, Source::Mobj(id) if Some(id) == lis);
        if !far {
            vol = vol0;
        }
        if s != 32 && s != 87 {
            let r = self.rng.m_random();
            if self.sound.pitch_shift {
                if (10..=13).contains(&s) {
                    pitch += 8 - (r & 15);
                } else {
                    pitch += 16 - (r & 31);
                }
            }
        }
        pitch = pitch.clamp(0, 255);
        // step 5
        self.sound_stop_source(src);
        // step 6
        let n = self.sound.channels.len();
        let mut chosen = None;
        for c in 0..n {
            if self.sound.channels[c].is_none() {
                chosen = Some(c);
                break;
            }
        }
        if chosen.is_none() {
            for c in 0..n {
                if let Some(ch) = self.sound.channels[c] {
                    if ch.priority >= priority {
                        chosen = Some(c);
                        break;
                    }
                }
            }
            if let Some(c) = chosen {
                self.sound.channels[c] = None;
                self.sound.events.push(SoundEvent::Stop { channel: c });
            }
        }
        let Some(c) = chosen else { return };
        let len = self.sound.lengths[s].unwrap_or(0.0) * (2.0 - pitch as f64 / 128.0);
        self.sound.channels[c] = Some(Channel { sfx: s, source: src, priority, ends_at: self.sound.now_ms + len });
        if c < 16 {
            self.sound.events.push(SoundEvent::Start { channel: c, sfx: s, vol, sep, pitch });
        }
    }

    pub fn sound_stop_source(&mut self, src: Source) {
        for c in 0..self.sound.channels.len() {
            if let Some(ch) = self.sound.channels[c] {
                if ch.source == src {
                    self.sound.channels[c] = None;
                    self.sound.events.push(SoundEvent::Stop { channel: c });
                    break;
                }
            }
        }
    }

    pub fn stop_all_sounds(&mut self) {
        for c in 0..self.sound.channels.len() {
            if self.sound.channels[c].is_some() {
                self.sound.channels[c] = None;
                self.sound.events.push(SoundEvent::Stop { channel: c });
            }
        }
    }

    /// §4: once per displayed picture.
    pub fn update_sounds(&mut self, now_ms: f64) {
        self.sound.now_ms = now_ms;
        for c in 0..self.sound.channels.len() {
            let Some(ch) = self.sound.channels[c] else { continue };
            if now_ms >= ch.ends_at {
                self.sound.channels[c] = None;
                continue;
            }
            let lis = self.listener();
            if matches!(ch.source, Source::Nowhere) || matches!(ch.source, Source::Mobj(id) if Some(id) == lis) {
                continue;
            }
            match self.adjust(ch.source, false) {
                None => {
                    self.sound.channels[c] = None;
                    self.sound.events.push(SoundEvent::Stop { channel: c });
                }
                Some((vol, sep)) => self.sound.events.push(SoundEvent::Update { channel: c, vol, sep }),
            }
        }
    }

    pub fn sound_level_start(&mut self, _wad: &Wad) {
        self.stop_all_sounds();
        let name = self.level_music_name();
        self.change_music(&name, true);
    }

    pub fn level_music_name(&self) -> String {
        if self.doom2 {
            let idx = 32 + self.gamemap as usize; // runnin is index 33
            match crate::data::MUSIC.get(idx) {
                Some(n) if self.gamemap >= 1 => n.to_string(),
                _ => crate::fatal("Bad music number"),
            }
        } else if self.gameepisode == 4 {
            const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            E4[(self.gamemap.clamp(1, 9) - 1) as usize].to_string()
        } else {
            format!("e{}m{}", self.gameepisode, self.gamemap)
        }
    }

    pub fn change_music(&mut self, name: &str, looping: bool) {
        if self.sound.current_music.as_deref() == Some(name) {
            return;
        }
        self.sound.current_music = Some(name.to_string());
        self.sound.events.push(SoundEvent::Music { name: name.to_string(), looping });
    }
}
