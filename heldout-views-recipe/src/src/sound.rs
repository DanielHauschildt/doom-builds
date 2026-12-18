//! Sound effects (chapter 11). The mixer lives here too, without any device:
//! the window program pulls mixed samples.
use crate::data::*;
use crate::fixed::*;
use crate::game::*;
use crate::wad::{rd16, rd32, rdu16};
use std::sync::Arc;

pub const SFX_PISTOL: i32 = 1;
pub const SFX_SHOTGN: i32 = 2;
pub const SFX_SGCOCK: i32 = 3;
pub const SFX_DSHTGN: i32 = 4;
pub const SFX_DBOPN: i32 = 5;
pub const SFX_DBCLS: i32 = 6;
pub const SFX_DBLOAD: i32 = 7;
pub const SFX_PLASMA: i32 = 8;
pub const SFX_BFG: i32 = 9;
pub const SFX_SAWUP: i32 = 10;
pub const SFX_SAWIDL: i32 = 11;
pub const SFX_SAWFUL: i32 = 12;
pub const SFX_SAWHIT: i32 = 13;
pub const SFX_RLAUNC: i32 = 14;
pub const SFX_RXPLOD: i32 = 15;
pub const SFX_FIRSHT: i32 = 16;
pub const SFX_FIRXPL: i32 = 17;
pub const SFX_PSTART: i32 = 18;
pub const SFX_PSTOP: i32 = 19;
pub const SFX_DOROPN: i32 = 20;
pub const SFX_DORCLS: i32 = 21;
pub const SFX_STNMOV: i32 = 22;
pub const SFX_SWTCHN: i32 = 23;
pub const SFX_SWTCHX: i32 = 24;
pub const SFX_PLPAIN: i32 = 25;
pub const SFX_DMPAIN: i32 = 26;
pub const SFX_POPAIN: i32 = 27;
pub const SFX_VIPAIN: i32 = 28;
pub const SFX_MNPAIN: i32 = 29;
pub const SFX_PEPAIN: i32 = 30;
pub const SFX_SLOP: i32 = 31;
pub const SFX_ITEMUP: i32 = 32;
pub const SFX_WPNUP: i32 = 33;
pub const SFX_OOF: i32 = 34;
pub const SFX_TELEPT: i32 = 35;
pub const SFX_POSIT1: i32 = 36;
pub const SFX_POSIT2: i32 = 37;
pub const SFX_POSIT3: i32 = 38;
pub const SFX_BGSIT1: i32 = 39;
pub const SFX_BGSIT2: i32 = 40;
pub const SFX_SGTSIT: i32 = 41;
pub const SFX_CACSIT: i32 = 42;
pub const SFX_BRSSIT: i32 = 43;
pub const SFX_CYBSIT: i32 = 44;
pub const SFX_SPISIT: i32 = 45;
pub const SFX_BSPSIT: i32 = 46;
pub const SFX_KNTSIT: i32 = 47;
pub const SFX_VILSIT: i32 = 48;
pub const SFX_MANSIT: i32 = 49;
pub const SFX_PESIT: i32 = 50;
pub const SFX_SKLATK: i32 = 51;
pub const SFX_SGTATK: i32 = 52;
pub const SFX_SKEPCH: i32 = 53;
pub const SFX_VILATK: i32 = 54;
pub const SFX_CLAW: i32 = 55;
pub const SFX_SKESWG: i32 = 56;
pub const SFX_PLDETH: i32 = 57;
pub const SFX_PDIEHI: i32 = 58;
pub const SFX_PODTH1: i32 = 59;
pub const SFX_PODTH2: i32 = 60;
pub const SFX_PODTH3: i32 = 61;
pub const SFX_BGDTH1: i32 = 62;
pub const SFX_BGDTH2: i32 = 63;
pub const SFX_SGTDTH: i32 = 64;
pub const SFX_CACDTH: i32 = 65;
pub const SFX_SKLDTH: i32 = 66;
pub const SFX_BRSDTH: i32 = 67;
pub const SFX_CYBDTH: i32 = 68;
pub const SFX_SPIDTH: i32 = 69;
pub const SFX_BSPDTH: i32 = 70;
pub const SFX_VILDTH: i32 = 71;
pub const SFX_KNTDTH: i32 = 72;
pub const SFX_PEDTH: i32 = 73;
pub const SFX_SKEDTH: i32 = 74;
pub const SFX_POSACT: i32 = 75;
pub const SFX_BGACT: i32 = 76;
pub const SFX_DMACT: i32 = 77;
pub const SFX_BSPACT: i32 = 78;
pub const SFX_BSPWLK: i32 = 79;
pub const SFX_VILACT: i32 = 80;
pub const SFX_NOWAY: i32 = 81;
pub const SFX_BAREXP: i32 = 82;
pub const SFX_PUNCH: i32 = 83;
pub const SFX_HOOF: i32 = 84;
pub const SFX_METAL: i32 = 85;
pub const SFX_CHGUN: i32 = 86;
pub const SFX_TINK: i32 = 87;
pub const SFX_BDOPN: i32 = 88;
pub const SFX_BDCLS: i32 = 89;
pub const SFX_ITMBK: i32 = 90;
pub const SFX_FLAME: i32 = 91;
pub const SFX_FLAMST: i32 = 92;
pub const SFX_GETPOW: i32 = 93;
pub const SFX_BOSPIT: i32 = 94;
pub const SFX_BOSCUB: i32 = 95;
pub const SFX_BOSSIT: i32 = 96;
pub const SFX_BOSPN: i32 = 97;
pub const SFX_BOSDTH: i32 = 98;
pub const SFX_MANATK: i32 = 99;
pub const SFX_MANDTH: i32 = 100;
pub const SFX_SSSIT: i32 = 101;
pub const SFX_SSDTH: i32 = 102;
pub const SFX_KEENPN: i32 = 103;
pub const SFX_KEENDT: i32 = 104;
pub const SFX_SKEACT: i32 = 105;
pub const SFX_SKESIT: i32 = 106;
pub const SFX_SKEATK: i32 = 107;
pub const SFX_RADIO: i32 = 108;

/// Where a sound comes from (chapter 11 §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    None,
    Mobj(MobjId),
    Sector(usize),
    Button(usize),
}

#[derive(Clone, Debug)]
pub struct Channel {
    pub sfx: i32,
    pub origin: Origin,
    pub priority: i32,
    pub volume: i32,
    pub sep: i32,
    pub pitch: i32,
    /// sample data (unsigned 8 bit), rate
    pub data: Option<(Arc<Vec<u8>>, u32)>,
    /// position in 1/65536 samples
    pub pos: u64,
}

pub struct SoundSystem {
    pub channels: Vec<Option<Channel>>,
    pub sfx_volume: i32,   // 0..15
    pub music_volume: i32, // 0..15
    pub cache: Vec<Option<Option<(Arc<Vec<u8>>, u32)>>>,
    pub music_playing: Option<(usize, bool)>,
    pub music_paused: bool,
    pub pitchshift: bool,
    pub enabled: bool,
    /// sounds started (for tests): (gametic, sfx)
    pub log: Vec<(i32, i32)>,
    pub keep_log: bool,
}

impl Default for SoundSystem {
    fn default() -> Self {
        SoundSystem {
            channels: vec![None; 8],
            sfx_volume: 8,
            music_volume: 8,
            cache: vec![None; SOUNDS.len()],
            music_playing: None,
            music_paused: false,
            pitchshift: false,
            enabled: true,
            log: vec![],
            keep_log: false,
        }
    }
}

impl SoundSystem {
    pub fn set_channels(&mut self, n: usize) {
        self.channels = vec![None; n.max(1)];
    }
    pub fn level_reset(&mut self) {
        for c in self.channels.iter_mut() {
            *c = None;
        }
    }
    pub fn stop_origin(&mut self, o: Origin) {
        for c in self.channels.iter_mut() {
            if let Some(ch) = c {
                if ch.origin == o {
                    *c = None;
                    break;
                }
            }
        }
    }

    /// Mixes stereo 16 bit samples at `rate` into `out` (interleaved L R).
    pub fn mix(&mut self, out: &mut [i16], rate: u32) {
        let mut acc = vec![0i32; out.len()];
        let frames = out.len() / 2;
        for (ci, c) in self.channels.iter_mut().enumerate() {
            if ci >= 16 {
                break;
            }
            let ch = match c {
                Some(ch) => ch,
                None => continue,
            };
            let (data, srate) = match &ch.data {
                Some(d) => (d.0.clone(), d.1),
                None => {
                    *c = None;
                    continue;
                }
            };
            let v = ch.volume.clamp(0, 127);
            let d = ch.sep.clamp(0, 254);
            let left = (254 - d) * v / 127;
            let right = d * v / 127;
            let pitchmul = if self.pitchshift { ch.pitch.max(1) as u64 } else { 128 };
            let step = ((srate as u64) << 16) * pitchmul / 128 / rate as u64;
            let len = data.len() as u64;
            let mut done = false;
            for f in 0..frames {
                let idx = ch.pos >> 16;
                if idx >= len {
                    done = true;
                    break;
                }
                let s = data[idx as usize] as i32 - 128;
                acc[f * 2] += s * left * 256 / 255;
                acc[f * 2 + 1] += s * right * 256 / 255;
                ch.pos += step;
            }
            if done || (ch.pos >> 16) >= len {
                // freed at the next update (§4)
                ch.data = None;
            }
        }
        let mv = 1;
        for (o, a) in out.iter_mut().zip(acc.iter()) {
            *o = (a * mv).clamp(-32768, 32767) as i16;
        }
    }
}

impl Game {
    fn sfx_data(&mut self, sfx: i32) -> Option<(Arc<Vec<u8>>, u32)> {
        let s = sfx as usize;
        if let Some(c) = &self.snd.cache[s] {
            return c.clone();
        }
        let mut si = &SOUNDS[s];
        if si.link > 0 {
            si = &SOUNDS[si.link as usize];
        }
        let name = format!("DS{}", si.name.to_uppercase());
        let r = match self.wad.check_num(&name) {
            None => {
                if !self.snd.enabled {
                    None
                } else {
                    fatal(&format!("W_GetNumForName: {} not found!", name))
                }
            }
            Some(l) => {
                let d = self.wad.lump(l);
                if d.len() < 8 || rd16(d, 0) != 3 {
                    None
                } else {
                    let rate = rdu16(d, 2) as u32;
                    let c = rd32(d, 4) as i64;
                    if c > d.len() as i64 - 8 || c <= 48 {
                        None
                    } else {
                        let c = c as usize;
                        Some((Arc::new(d[8 + 16..8 + c - 16].to_vec()), rate))
                    }
                }
            }
        };
        self.snd.cache[s] = Some(r.clone());
        r
    }

    fn origin_pos(&self, o: Origin) -> Option<(Fixed, Fixed)> {
        match o {
            Origin::None => None,
            Origin::Mobj(m) => {
                let m = &self.mobjs[m as usize];
                Some((m.x, m.y))
            }
            Origin::Sector(s) => {
                let s = &self.sectors[s];
                Some((s.soundorg_x, s.soundorg_y))
            }
            Origin::Button(i) => {
                let x = if i + 1 < 16 { self.buttonlist[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    fn listener(&self) -> Option<MobjId> {
        if self.gamestate == GameState::Level || self.mobjs.len() > 0 {
            self.players[self.consoleplayer].mo.filter(|&m| (m as usize) < self.mobjs.len())
        } else {
            None
        }
    }

    /// S_AdjustSoundParams: Some((vol, sep)) if audible
    fn adjust_sound_params(&self, lis: MobjId, sx: Fixed, sy: Fixed) -> Option<(i32, i32)> {
        let l = &self.mobjs[lis as usize];
        let adx = l.x.wrapping_sub(sx).wrapping_abs();
        let ady = l.y.wrapping_sub(sy).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        const CLIP: Fixed = 1200 * FRACUNIT;
        if self.map != 8 && dist > CLIP {
            return None;
        }
        let mut angle = point_to_angle2(l.x, l.y, sx, sy);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffffffffu32.wrapping_sub(l.angle));
        }
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine(a)) >> FRACBITS);
        let v = self.snd.sfx_volume * 8;
        let vol = if dist < 200 * FRACUNIT {
            v
        } else if self.map == 8 {
            if dist > CLIP {
                dist = CLIP;
            }
            15 + ((v - 15) * (CLIP.wrapping_sub(dist) >> FRACBITS)) / 1000
        } else {
            (v * (CLIP.wrapping_sub(dist) >> FRACBITS)) / 1000
        };
        if vol > 0 {
            Some((vol, sep))
        } else {
            None
        }
    }

    pub fn start_sound_origin(&mut self, origin: Origin, sfx: i32) {
        if sfx < 1 || sfx > 109 {
            fatal(&format!("Bad sfx #: {}", sfx));
        }
        let info = &SOUNDS[sfx as usize];
        let v = self.snd.sfx_volume * 8;
        let mut volume = v;
        let mut pitch = 128;
        if info.link > 0 {
            volume += info.volume;
            pitch = info.pitch;
            if volume < 1 {
                return;
            }
            if volume > v {
                volume = v;
            }
        }
        let lis = self.listener();
        let mut sep = 128;
        let is_listener = matches!((origin, lis), (Origin::Mobj(m), Some(l)) if m == l);
        if origin != Origin::None && !is_listener {
            let (sx, sy) = match self.origin_pos(origin) {
                Some(p) => p,
                None => return,
            };
            let lis = match lis {
                Some(l) => l,
                None => return,
            };
            match self.adjust_sound_params(lis, sx, sy) {
                None => return,
                Some((vo, se)) => {
                    volume = vo;
                    sep = se;
                }
            }
            let l = &self.mobjs[lis as usize];
            if sx == l.x && sy == l.y {
                sep = 128;
            }
        }
        if (10..=13).contains(&sfx) {
            pitch += 8 - (self.rng.m_random() & 15);
        } else if sfx != SFX_ITEMUP && sfx != SFX_TINK {
            pitch += 16 - (self.rng.m_random() & 31);
        }
        pitch = pitch.clamp(0, 255);
        if self.snd.keep_log {
            self.snd.log.push((self.gametic, sfx));
        }
        self.snd.stop_origin(origin);
        // S_GetChannel
        let n = self.snd.channels.len();
        let mut cnum = n;
        for i in 0..n {
            if self.snd.channels[i].is_none() {
                cnum = i;
                break;
            }
        }
        if cnum == n {
            for i in 0..n {
                if self.snd.channels[i].as_ref().unwrap().priority >= info.priority {
                    cnum = i;
                    break;
                }
            }
            if cnum == n {
                return;
            }
            self.snd.channels[cnum] = None;
        }
        let data = if self.snd.enabled { self.sfx_data(sfx) } else { None };
        self.snd.channels[cnum] = Some(Channel { sfx, origin, priority: info.priority, volume, sep, pitch, data, pos: 0 });
    }

    pub fn start_sound_mobj(&mut self, mo: MobjId, sfx: i32) {
        self.start_sound_origin(Origin::Mobj(mo), sfx);
    }
    pub fn start_sound_none(&mut self, sfx: i32) {
        self.start_sound_origin(Origin::None, sfx);
    }
    pub fn start_sound_sector(&mut self, sec: usize, sfx: i32) {
        self.start_sound_origin(Origin::Sector(sec), sfx);
    }

    /// S_UpdateSounds (§4)
    pub fn update_sounds(&mut self) {
        let lis = self.listener();
        let v = self.snd.sfx_volume * 8;
        for i in 0..self.snd.channels.len() {
            let ch = match &self.snd.channels[i] {
                Some(c) => c.clone(),
                None => continue,
            };
            if ch.data.is_none() {
                self.snd.channels[i] = None;
                continue;
            }
            let info = &SOUNDS[ch.sfx as usize];
            let mut volume = v;
            if info.link > 0 {
                volume += info.volume;
                if volume < 1 {
                    self.snd.channels[i] = None;
                    continue;
                }
                if volume > v {
                    volume = v;
                }
            }
            let is_listener = matches!((ch.origin, lis), (Origin::Mobj(m), Some(l)) if m == l);
            if ch.origin != Origin::None && !is_listener {
                let res = match (self.origin_pos(ch.origin), lis) {
                    (Some((x, y)), Some(l)) => self.adjust_sound_params(l, x, y),
                    _ => None,
                };
                match res {
                    None => self.snd.channels[i] = None,
                    Some((vo, se)) => {
                        let c = self.snd.channels[i].as_mut().unwrap();
                        c.volume = vo;
                        c.sep = se;
                    }
                }
            }
        }
    }

    /// S_Start: at a level start (chapter 11 §4, §5.2)
    pub fn s_start(&mut self) {
        for c in self.snd.channels.iter_mut() {
            *c = None;
        }
        self.snd.music_paused = false;
        let name = if self.mode == Mode::Commercial {
            let i = MUSIC.iter().position(|&m| m == "runnin").unwrap() + self.map as usize - 1;
            if i >= MUSIC.len() {
                fatal("Bad music number");
            }
            MUSIC[i].to_string()
        } else if self.episode < 4 {
            format!("e{}m{}", self.episode, self.map)
        } else {
            const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            E4[(self.map - 1).clamp(0, 8) as usize].to_string()
        };
        self.s_start_music(&name, true);
    }

    pub fn s_start_music(&mut self, name: &str, looping: bool) {
        let idx = match MUSIC.iter().position(|&m| m == name) {
            Some(i) => i,
            None => fatal(&format!("Bad music: {}", name)),
        };
        if let Some((cur, _)) = self.snd.music_playing {
            if cur == idx {
                return;
            }
        }
        let lump = format!("D_{}", name.to_uppercase());
        if self.wad.check_num(&lump).is_none() {
            fatal(&format!("W_GetNumForName: {} not found!", lump));
        }
        self.snd.music_playing = Some((idx, looping));
    }

    pub fn s_pause(&mut self) {
        self.snd.music_paused = true;
    }
    pub fn s_resume(&mut self) {
        self.snd.music_paused = false;
    }
}
