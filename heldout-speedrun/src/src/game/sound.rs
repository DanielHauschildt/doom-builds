//! Starting and updating sounds (chapter 11). This decides which sounds play
//! on which channel with which volume and direction, and makes the display
//! draws. The output to a sound device reads `SoundState::cmds`.
use super::fixed::*;
use super::level::MobjId;
use super::tables::SOUNDS;
use super::Game;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Nowhere,
    Mobj(MobjId),
    Sector(usize),
    /// a switch timer place, 0 to 15
    Button(usize),
}

#[derive(Clone, Debug)]
pub struct Channel {
    pub sfx: i32,
    pub origin: Origin,
    pub priority: i32,
    /// sound clock (ms) when it ends
    pub end_ms: u64,
}

/// Decoded sound lump: unsigned 8-bit mono samples.
#[derive(Clone, Debug)]
pub struct SfxData {
    pub rate: u32,
    pub samples: Arc<Vec<u8>>,
}

#[derive(Clone, Debug)]
pub enum SoundCmd {
    Start { channel: usize, data: SfxData, vol: i32, sep: i32, pitch: i32 },
    Update { channel: usize, vol: i32, sep: i32 },
    Stop { channel: usize },
    /// music: lump data and looping
    Music { name: String, data: Arc<Vec<u8>>, looping: bool },
    StopMusic,
    PauseMusic(bool),
    MusicVolume(i32),
}

pub struct SoundState {
    pub channels: Vec<Option<Channel>>,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub cmds: Vec<SoundCmd>,
    pub cache: Vec<Option<Option<SfxData>>>,
    /// current music number, 0 none
    pub mus_playing: i32,
    pub mus_paused: bool,
    /// milliseconds of real time, set by the frame loop
    pub clock_ms: u64,
    /// no output (-nosound, -nodraw)
    pub off: bool,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            channels: vec![None; 8],
            sfx_volume: 8,
            music_volume: 8,
            cmds: Vec::new(),
            cache: vec![None; SOUNDS.len()],
            mus_playing: 0,
            mus_paused: false,
            clock_ms: 0,
            off: false,
        }
    }
}

const S_CLIPPING_DIST: i32 = 1200 * FRACUNIT;
const S_CLOSE_DIST: i32 = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> FRACBITS;
const S_STEREO_SWING: i32 = 96 * FRACUNIT;

impl Game {
    fn origin_pos(&self, o: Origin) -> Option<(Fixed, Fixed)> {
        match o {
            Origin::Nowhere => None,
            Origin::Mobj(m) => Some((self.mobjs[m].x, self.mobjs[m].y)),
            Origin::Sector(s) => Some((self.lvl.sectors[s].soundorg_x, self.lvl.sectors[s].soundorg_y)),
            Origin::Button(i) => {
                // x is the remaining time of the next place, or 0 for the last place
                let x = if i + 1 < 16 { self.buttonlist[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    fn listener(&self) -> Option<MobjId> {
        self.players[self.consoleplayer].mo
    }

    /// Volume and direction (chapter 11 §2). None if not audible.
    fn adjust_sound_params(&self, listener: MobjId, sx: Fixed, sy: Fixed) -> Option<(i32, i32)> {
        let l = &self.mobjs[listener];
        let adx = (l.x.wrapping_sub(sx)).wrapping_abs();
        let ady = (l.y.wrapping_sub(sy)).wrapping_abs();
        let approx = adx.wrapping_add(ady).wrapping_sub((if adx < ady { adx } else { ady }) >> 1);
        if self.gamemap != 8 && approx > S_CLIPPING_DIST {
            return None;
        }
        let mut angle = point_to_angle2(l.x, l.y, sx, sy);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(l.angle));
        }
        let a = fine(angle);
        let sep = 128 - (fixed_mul(S_STEREO_SWING, finesine(a)) >> FRACBITS);
        let v = self.sound.sfx_volume * 8;
        let vol = if approx < S_CLOSE_DIST {
            v
        } else if self.gamemap == 8 {
            let approx = if approx > S_CLIPPING_DIST { S_CLIPPING_DIST } else { approx };
            15 + ((v - 15) * ((S_CLIPPING_DIST - approx) >> FRACBITS)) / S_ATTENUATOR
        } else {
            (v * ((S_CLIPPING_DIST - approx) >> FRACBITS)) / S_ATTENUATOR
        };
        if vol > 0 { Some((vol, sep)) } else { None }
    }

    fn sfx_data(&mut self, sfx: i32) -> Option<SfxData> {
        let s = sfx as usize;
        if self.sound.cache[s].is_none() {
            let def = SOUNDS[s];
            let real = if def.link != 0 { SOUNDS[def.link as usize].name } else { def.name };
            let name = format!("DS{}", real.to_ascii_uppercase());
            let d = match self.wad.check_num(&name) {
                Some(i) => {
                    let l = self.wad.lump(i);
                    if l.len() < 8 {
                        None
                    } else {
                        let fmt = u16::from_le_bytes([l[0], l[1]]);
                        let rate = u16::from_le_bytes([l[2], l[3]]) as u32;
                        let c = u32::from_le_bytes([l[4], l[5], l[6], l[7]]) as usize;
                        if fmt != 3 || c > l.len() - 8 || c <= 48 {
                            None
                        } else {
                            Some(SfxData { rate, samples: Arc::new(l[8 + 16..8 + c - 16].to_vec()) })
                        }
                    }
                }
                None => {
                    if self.sound.off {
                        None
                    } else {
                        crate::fatal(&format!("W_GetNumForName: {} not found!", name))
                    }
                }
            };
            self.sound.cache[s] = Some(d);
        }
        self.sound.cache[s].clone().unwrap()
    }

    fn stop_channel(&mut self, c: usize) {
        if self.sound.channels[c].is_some() {
            self.sound.channels[c] = None;
            self.sound.cmds.push(SoundCmd::Stop { channel: c });
        }
    }

    /// Starts a sound (chapter 11 §3).
    pub fn start_sound_at(&mut self, origin: Origin, sfx: i32) {
        if !(1..=109).contains(&sfx) {
            crate::fatal(&format!("Bad sfx #: {}", sfx));
        }
        if sfx == 109 {
            crate::fatal("Bad sfx #: 109");
        }
        let def = SOUNDS[sfx as usize];
        let mut volume = self.sound.sfx_volume * 8;
        let mut pitch = 128;
        let priority = def.priority;
        if def.link != 0 {
            pitch = def.pitch;
            volume += def.volume;
            if volume < 1 {
                return;
            }
            if volume > self.sound.sfx_volume * 8 {
                volume = self.sound.sfx_volume * 8;
            }
        }
        let listener = self.listener();
        let mut sep = 128;
        let is_listener = matches!(origin, Origin::Mobj(m) if Some(m) == listener);
        if origin != Origin::Nowhere && !is_listener {
            let (sx, sy) = self.origin_pos(origin).unwrap();
            let lis = match listener {
                Some(l) => l,
                None => return,
            };
            match self.adjust_sound_params(lis, sx, sy) {
                None => return,
                Some((v, s)) => {
                    volume = v;
                    sep = s;
                }
            }
            let l = &self.mobjs[lis];
            if sx == l.x && sy == l.y {
                sep = 128;
            }
        }
        // display draw for the pitch
        if sfx >= 10 && sfx <= 13 {
            pitch += 8 - (self.m_random() & 15);
        } else if sfx != 32 && sfx != 87 {
            pitch += 16 - (self.m_random() & 31);
        }
        let pitch = pitch.clamp(0, 255);
        // stop the sound of the same source on the lowest channel
        for c in 0..self.sound.channels.len() {
            if let Some(ch) = &self.sound.channels[c] {
                if ch.origin == origin {
                    self.stop_channel(c);
                    break;
                }
            }
        }
        // choose a channel
        let n = self.sound.channels.len();
        let mut cnum = (0..n).find(|&c| self.sound.channels[c].is_none());
        if cnum.is_none() {
            cnum = (0..n).find(|&c| self.sound.channels[c].as_ref().unwrap().priority >= priority);
            match cnum {
                Some(c) => self.stop_channel(c),
                None => return,
            }
        }
        let c = cnum.unwrap();
        let data = self.sfx_data(sfx);
        let len_ms = match &data {
            Some(d) if d.rate > 0 => d.samples.len() as u64 * 1000 / d.rate as u64,
            _ => 0,
        };
        self.sound.channels[c] = Some(Channel { sfx, origin, priority, end_ms: self.sound.clock_ms + len_ms });
        if let Some(d) = data {
            if c < 16 {
                self.sound.cmds.push(SoundCmd::Start { channel: c, data: d, vol: volume, sep, pitch });
            }
        }
    }

    pub fn start_sound(&mut self, mo: Option<MobjId>, sfx: i32) {
        match mo {
            Some(m) => self.start_sound_at(Origin::Mobj(m), sfx),
            None => self.start_sound_at(Origin::Nowhere, sfx),
        }
    }

    pub fn start_sector_sound(&mut self, sec: usize, sfx: i32) {
        self.start_sound_at(Origin::Sector(sec), sfx)
    }

    pub fn stop_sound(&mut self, origin: Origin) {
        for c in 0..self.sound.channels.len() {
            if matches!(&self.sound.channels[c], Some(ch) if ch.origin == origin) {
                self.stop_channel(c);
                break;
            }
        }
    }

    pub fn stop_all_sounds(&mut self) {
        for c in 0..self.sound.channels.len() {
            self.stop_channel(c);
        }
    }

    /// Once per displayed picture (chapter 11 §4).
    pub fn update_sounds(&mut self) {
        let listener = self.listener();
        for c in 0..self.sound.channels.len() {
            let ch = match &self.sound.channels[c] {
                Some(ch) => ch.clone(),
                None => continue,
            };
            if self.sound.clock_ms >= ch.end_ms {
                self.stop_channel(c);
                continue;
            }
            let is_listener = matches!(ch.origin, Origin::Mobj(m) if Some(m) == listener);
            if ch.origin == Origin::Nowhere || is_listener {
                continue;
            }
            let lis = match listener {
                Some(l) => l,
                None => continue,
            };
            let (sx, sy) = self.origin_pos(ch.origin).unwrap();
            match self.adjust_sound_params(lis, sx, sy) {
                None => self.stop_channel(c),
                Some((v, s)) => {
                    if c < 16 {
                        self.sound.cmds.push(SoundCmd::Update { channel: c, vol: v, sep: s });
                    }
                }
            }
        }
    }

    pub fn set_channels(&mut self, n: usize) {
        self.stop_all_sounds();
        self.sound.channels = vec![None; n.max(1)];
    }

    // ---- music (chapter 11 §5) ----

    pub fn change_music(&mut self, musnum: i32, looping: bool) {
        if musnum <= 0 || musnum >= super::tables::MUSIC_NAMES.len() as i32 {
            crate::fatal(&format!("Bad music number {}", musnum));
        }
        if self.sound.mus_playing == musnum {
            return;
        }
        let name = super::tables::MUSIC_NAMES[musnum as usize];
        let lump = format!("D_{}", name.to_ascii_uppercase());
        let mut idx = self.wad.check_num(&lump);
        if name == "intro" {
            if let Some(i) = self.wad.check_num("D_INTROA") {
                idx = Some(i);
            }
        }
        let i = match idx {
            Some(i) => i,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", lump)),
        };
        let data = Arc::new(self.wad.lump(i).to_vec());
        self.sound.cmds.push(SoundCmd::Music { name: name.to_string(), data, looping });
        self.sound.mus_playing = musnum;
        self.sound.mus_paused = false;
    }

    pub fn music_by_name(&mut self, name: &str, looping: bool) {
        if let Some(n) = super::tables::MUSIC_NAMES.iter().position(|m| *m == name) {
            self.change_music(n as i32, looping);
        }
    }

    pub fn pause_music(&mut self, p: bool) {
        if self.sound.mus_paused != p {
            self.sound.mus_paused = p;
            self.sound.cmds.push(SoundCmd::PauseMusic(p));
        }
    }
}

pub fn sfx(name: &str) -> i32 {
    super::info::sound_num(name)
}
