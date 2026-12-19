// Sound effects and music (chapter 11).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Origin {
    Nowhere,
    Mobj(i32),
    Sector(usize),
    Button(usize),
}

#[derive(Clone, Copy)]
pub struct Channel {
    pub sfx: i32, // 0 = free
    pub origin: Origin,
    // mixer state
    pub lump: i32,
    pub pos: u64, // 16.16 position in samples (after the first 16)
    pub step: u64,
    pub len: u64,
    pub left: i32,
    pub right: i32,
}

pub struct SoundState {
    pub enabled: bool,
    pub sfx_volume: i32,   // 0..15
    pub music_volume: i32, // 0..15
    pub numchannels: usize,
    pub channels: Vec<Channel>,
    pub mus_playing: i32,
    pub mus_paused: bool,
    pub mus_looping: bool,
    pub out_rate: u32,
    pub device: u32,
    pub sfx_lumps: Vec<i32>, // -2 unknown, -1 invalid
}

impl SoundState {
    pub fn new() -> SoundState {
        SoundState {
            enabled: false,
            sfx_volume: 8,
            music_volume: 8,
            numchannels: 8,
            channels: Vec::new(),
            mus_playing: 0,
            mus_paused: false,
            mus_looping: false,
            out_rate: 44100,
            device: 0,
            sfx_lumps: vec![-2; 109],
        }
    }
}

fn blank_channel() -> Channel {
    Channel { sfx: 0, origin: Origin::Nowhere, lump: -1, pos: 0, step: 0, len: 0, left: 0, right: 0 }
}

impl Game {
    pub fn s_init(&mut self) {
        let n = self.snd.numchannels.max(1);
        self.snd.channels = vec![blank_channel(); n];
    }

    fn origin_pos(&self, o: Origin) -> Option<(i32, i32)> {
        match o {
            Origin::Nowhere => None,
            Origin::Mobj(m) => {
                if m >= 0 && (m as usize) < self.mobjs.len() {
                    let mo = &self.mobjs[m as usize];
                    Some((mo.x, mo.y))
                } else {
                    None
                }
            }
            Origin::Sector(s) => {
                if s < self.sectors.len() {
                    Some((self.sectors[s].soundorg_x, self.sectors[s].soundorg_y))
                } else {
                    None
                }
            }
            Origin::Button(i) => {
                let x = if i + 1 < MAXBUTTONS_SND { self.buttons[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    fn listener(&self) -> i32 {
        self.players[self.consoleplayer].mo
    }

    /// Chapter 11 §2.2 and §2.3. Returns (audible, volume, separation).
    fn adjust_sound_params(&self, sx: i32, sy: i32) -> (bool, i32, i32) {
        let l = self.listener();
        let lm = &self.mobjs[l as usize];
        let adx = lm.x.wrapping_sub(sx).wrapping_abs();
        let ady = lm.y.wrapping_sub(sy).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub((if adx < ady { adx } else { ady }) >> 1);
        let clip = 1200 * FRACUNIT;
        if self.gamemap != 8 && dist > clip {
            return (false, 0, 0);
        }
        let mut angle = point_to_angle2(lm.x, lm.y, sx, sy);
        if angle > lm.angle {
            angle = angle.wrapping_sub(lm.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(lm.angle));
        }
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine(fine_of(angle))) >> FRACBITS);
        let v = self.snd.sfx_volume * 8;
        let vol = if dist < 200 * FRACUNIT {
            v
        } else if self.gamemap == 8 {
            if dist > clip {
                dist = clip;
            }
            15 + ((v - 15) * ((clip - dist) >> FRACBITS)) / 1000
        } else {
            (v * ((clip - dist) >> FRACBITS)) / 1000
        };
        (vol > 0, vol, sep)
    }

    pub fn start_sound_mobj(&mut self, origin: i32, sfx: i32) {
        let o = if origin < 0 { Origin::Nowhere } else { Origin::Mobj(origin) };
        self.start_sound(o, sfx);
    }
    pub fn start_sound_sector(&mut self, sec: usize, sfx: i32) {
        self.start_sound(Origin::Sector(sec), sfx);
    }
    pub fn start_sound_button(&mut self, b: usize, sfx: i32) {
        self.start_sound(Origin::Button(b), sfx);
    }

    pub fn start_sound(&mut self, origin: Origin, sfx_id: i32) {
        if sfx_id < 1 || sfx_id > 108 {
            crate::fatal(&format!("Bad sfx #: {}", sfx_id));
        }
        let info = S_SFX[sfx_id as usize];
        let mut volume = self.snd.sfx_volume * 8;
        let mut sfx_play = sfx_id;
        if info.link != 0 {
            volume += info.volume;
            if volume < 1 {
                return;
            }
            if volume > self.snd.sfx_volume * 8 {
                volume = self.snd.sfx_volume * 8;
            }
            sfx_play = info.link;
        }
        let mut sep = 128;
        let l = self.listener();
        let is_listener = match origin {
            Origin::Mobj(m) => m == l,
            _ => false,
        };
        if origin != Origin::Nowhere && !is_listener && l >= 0 {
            let (sx, sy) = match self.origin_pos(origin) {
                Some(p) => p,
                None => (0, 0),
            };
            let (aud, v, s) = self.adjust_sound_params(sx, sy);
            volume = v;
            sep = s;
            let lm = &self.mobjs[l as usize];
            if sx == lm.x && sy == lm.y {
                sep = 128;
            }
            if !aud {
                return;
            }
        }
        if sfx_id != SFX_ITEMUP && sfx_id != SFX_TINK {
            let _ = self.rng.m();
        }
        // stop the sound of the same source
        let n = self.snd.channels.len();
        for c in 0..n {
            if self.snd.channels[c].sfx != 0 && self.snd.channels[c].origin == origin {
                self.snd.channels[c] = blank_channel();
                break;
            }
        }
        // choose a channel
        let mut cnum = n;
        for c in 0..n {
            if self.snd.channels[c].sfx == 0 {
                cnum = c;
                break;
            }
        }
        if cnum == n {
            for c in 0..n {
                if S_SFX[self.snd.channels[c].sfx as usize].priority >= info.priority {
                    cnum = c;
                    break;
                }
            }
            if cnum == n {
                return;
            }
        }
        let mut ch = blank_channel();
        ch.sfx = sfx_id;
        ch.origin = origin;
        self.setup_channel_sample(&mut ch, sfx_play, volume, sep);
        self.snd.channels[cnum] = ch;
    }

    fn sfx_lump(&mut self, sfx: i32) -> i32 {
        let cached = self.snd.sfx_lumps[sfx as usize];
        if cached != -2 {
            return cached;
        }
        let name = format!("DS{}", S_SFX[sfx as usize].name);
        let l = self.wad.check_num_for_name(&name);
        if l < 0 {
            if self.snd.enabled {
                crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase()));
            }
            self.snd.sfx_lumps[sfx as usize] = -1;
            return -1;
        }
        // validate (chapter 11 §6.1)
        let d = self.wad.lump(l as usize);
        let valid = d.len() >= 8 && (d[0] as u16 | (d[1] as u16) << 8) == 3 && {
            let c = d[4] as usize | (d[5] as usize) << 8 | (d[6] as usize) << 16 | (d[7] as usize) << 24;
            c <= d.len() - 8 && c > 48
        };
        let r = if valid { l } else { -1 };
        self.snd.sfx_lumps[sfx as usize] = r;
        r
    }

    fn setup_channel_sample(&mut self, ch: &mut Channel, sfx: i32, volume: i32, sep: i32) {
        let l = self.sfx_lump(sfx);
        ch.lump = l;
        if l < 0 {
            ch.len = 0;
            return;
        }
        let d = self.wad.lump(l as usize);
        let rate = (d[2] as u32 | (d[3] as u32) << 8).max(1);
        let c = d[4] as u64 | (d[5] as u64) << 8 | (d[6] as u64) << 16 | (d[7] as u64) << 24;
        ch.len = (c - 32) << 16;
        ch.pos = 0;
        ch.step = ((rate as u64) << 16) / self.snd.out_rate as u64;
        set_vol(ch, volume, sep);
    }

    pub fn stop_sound(&mut self, mo: i32) {
        let o = Origin::Mobj(mo);
        for c in 0..self.snd.channels.len() {
            if self.snd.channels[c].sfx != 0 && self.snd.channels[c].origin == o {
                self.snd.channels[c] = blank_channel();
                break;
            }
        }
    }

    /// Chapter 11 §4: once per displayed picture.
    pub fn s_update_sounds(&mut self) {
        let l = self.listener();
        for c in 0..self.snd.channels.len() {
            let ch = self.snd.channels[c];
            if ch.sfx == 0 {
                continue;
            }
            if ch.pos >= ch.len {
                self.snd.channels[c] = blank_channel();
                continue;
            }
            let is_listener = match ch.origin {
                Origin::Mobj(m) => m == l,
                _ => false,
            };
            if ch.origin != Origin::Nowhere && !is_listener && l >= 0 {
                let (sx, sy) = match self.origin_pos(ch.origin) {
                    Some(p) => p,
                    None => (0, 0),
                };
                let (aud, v, s) = self.adjust_sound_params(sx, sy);
                if !aud {
                    self.snd.channels[c] = blank_channel();
                } else {
                    set_vol(&mut self.snd.channels[c], v, s);
                }
            }
        }
    }

    /// Level start (chapter 11 §4, §5.2).
    pub fn s_start(&mut self) {
        for c in 0..self.snd.channels.len() {
            self.snd.channels[c] = blank_channel();
        }
        let mnum = if self.gamemode == COMMERCIAL {
            MUS_RUNNIN + self.gamemap - 1
        } else if self.gameepisode < 4 {
            MUS_E1M1 + (self.gameepisode - 1) * 9 + self.gamemap - 1
        } else {
            const SPMUS: [i32; 9] = [MUS_E3M4, MUS_E3M2, MUS_E3M3, MUS_E1M5, MUS_E2M7, MUS_E2M4, MUS_E2M6, MUS_E2M5, MUS_E1M9];
            SPMUS[((self.gamemap - 1).max(0) % 9) as usize]
        };
        self.start_music(mnum, true);
    }

    pub fn start_music(&mut self, m: i32, looping: bool) {
        if m < 1 || m > 67 {
            crate::fatal(&format!("Bad music number {}", m));
        }
        if self.snd.mus_playing == m {
            return;
        }
        let name = format!("D_{}", MUSIC_NAMES[m as usize]);
        if self.wad.check_num_for_name(&name) < 0 {
            crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase()));
        }
        self.snd.mus_playing = m;
        self.snd.mus_looping = looping;
        self.snd.mus_paused = false;
        self.music_start(&name, looping);
    }

    pub fn pause_sound(&mut self) {
        self.snd.mus_paused = true;
    }
    pub fn resume_sound(&mut self) {
        self.snd.mus_paused = false;
    }

    /// Mixes `n` stereo frames of all channels into `out` (interleaved i16).
    pub fn mix_sfx(&mut self, out: &mut Vec<i32>, n: usize) {
        for c in 0..self.snd.channels.len().min(16) {
            let ch = self.snd.channels[c];
            if ch.sfx == 0 || ch.lump < 0 || ch.pos >= ch.len {
                continue;
            }
            let d = self.wad.lump(ch.lump as usize);
            let mut pos = ch.pos;
            for i in 0..n {
                if pos >= ch.len {
                    break;
                }
                let si = 8 + 16 + (pos >> 16) as usize;
                let s = if si < d.len() { d[si] as i32 - 128 } else { 0 };
                // left/right are 0..254*127/127; full scale is 255 -> sample*256*vol/255
                out[2 * i] += s * ch.left * 256 / 255;
                out[2 * i + 1] += s * ch.right * 256 / 255;
                pos += ch.step;
            }
            self.snd.channels[c].pos = pos;
        }
    }
}

pub const MAXBUTTONS_SND: usize = 16;

fn set_vol(ch: &mut Channel, volume: i32, sep: i32) {
    if volume < 0 || volume > 127 {
        crate::fatal(&format!("I_UpdateSoundParams: volume out of range ({})", volume));
    }
    ch.left = (254 - sep) * volume / 127;
    ch.right = sep * volume / 127;
}
