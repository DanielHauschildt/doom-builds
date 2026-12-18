// Sound effects: decisions, display draws, channels and mixing (spec chapter 11).
use crate::data::{sfx, SOUNDS};
use crate::fixed::*;
use crate::game::*;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SoundOrigin {
    #[default]
    None,
    Mobj(crate::defs::MobjId),
    Sector(usize),
    Button(usize),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Channel {
    pub sfx: i32, // 0 = free
    pub origin: SoundOrigin,
    pub handle: u64,
}

/// One voice of the mixer, shared with the audio callback.
#[derive(Clone, Default)]
pub struct Voice {
    pub data: Option<Arc<Vec<u8>>>,
    pub rate: u32,
    pub pos: u64, // 32.32 fixed position in samples
    pub left: i32,
    pub right: i32,
    pub handle: u64,
}

#[derive(Default)]
pub struct Mixer {
    pub voices: Vec<Voice>,
    pub out_rate: u32,
}

impl Mixer {
    pub fn mix(&mut self, out: &mut [i16]) {
        for s in out.iter_mut() {
            *s = 0;
        }
        let out_rate = self.out_rate.max(1) as u64;
        for v in self.voices.iter_mut() {
            let data = match &v.data {
                Some(d) => d.clone(),
                None => continue,
            };
            let step = ((v.rate as u64) << 32) / out_rate;
            let len = data.len() as u64;
            let mut i = 0;
            while i + 1 < out.len() {
                let idx = v.pos >> 32;
                if idx >= len {
                    v.data = None;
                    break;
                }
                let smp = data[idx as usize] as i32 - 128;
                let l = out[i] as i32 + smp * v.left * 256 / 255 / 2;
                let r = out[i + 1] as i32 + smp * v.right * 256 / 255 / 2;
                out[i] = l.clamp(-32768, 32767) as i16;
                out[i + 1] = r.clamp(-32768, 32767) as i16;
                v.pos += step;
                i += 2;
            }
        }
    }
}

pub struct SoundState {
    pub channels: Vec<Channel>,
    pub sfx_volume: i32,   // 0..15 setting
    pub music_volume: i32, // 0..15 setting
    pub numchannels: usize,
    pub cache: Vec<Option<Arc<(u32, Vec<u8>)>>>,
    pub mixer: Option<Arc<Mutex<Mixer>>>,
    pub next_handle: u64,
    pub music: Option<String>,
    pub music_paused: bool,
    pub nosfx: bool,
    pub sound_log: bool,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            channels: vec![Channel::default(); 8],
            sfx_volume: 8,
            music_volume: 8,
            numchannels: 8,
            cache: Vec::new(),
            mixer: None,
            next_handle: 1,
            music: None,
            music_paused: false,
            nosfx: false,
            sound_log: false,
        }
    }
}

const S_CLIPPING_DIST: i32 = 1200 * FRACUNIT;
const S_CLOSE_DIST: i32 = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = 1000;
const NORM_SEP: i32 = 128;

impl Game {
    pub fn snd_init(&mut self) {
        let n = self.snd.numchannels;
        self.snd.channels = vec![Channel::default(); n];
        self.snd.cache = vec![None; SOUNDS.len()];
    }

    fn origin_pos(&self, o: SoundOrigin) -> Option<(Fixed, Fixed)> {
        match o {
            SoundOrigin::None => None,
            SoundOrigin::Mobj(m) => {
                let mo = &self.mobjs[m as usize];
                Some((mo.x, mo.y))
            }
            SoundOrigin::Sector(s) => {
                let sec = &self.level.sectors[s];
                Some((sec.soundorg_x, sec.soundorg_y))
            }
            SoundOrigin::Button(i) => {
                let x = if i + 1 < self.buttonlist.len() { self.buttonlist[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    fn listener(&self) -> Option<crate::defs::MobjId> {
        if self.mobjs.is_empty() {
            return None;
        }
        self.players[self.consoleplayer].mo
    }

    /// Returns (audible, volume, separation).
    fn adjust_sound_params(&self, src: (Fixed, Fixed)) -> (bool, i32, i32) {
        let lis = match self.listener() {
            Some(l) => &self.mobjs[l as usize],
            None => return (false, 0, NORM_SEP),
        };
        let sfxvol = self.snd.sfx_volume * 8;
        let adx = lis.x.wrapping_sub(src.0).wrapping_abs();
        let ady = lis.y.wrapping_sub(src.1).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > S_CLIPPING_DIST {
            return (false, 0, NORM_SEP);
        }
        let mut angle = point_to_angle2(lis.x, lis.y, src.0, src.1);
        if angle > lis.angle {
            angle = angle.wrapping_sub(lis.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(lis.angle));
        }
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine(a)) >> FRACBITS);
        let vol = if dist < S_CLOSE_DIST {
            sfxvol
        } else if self.gamemap == 8 {
            if dist > S_CLIPPING_DIST {
                dist = S_CLIPPING_DIST;
            }
            15 + ((sfxvol - 15) * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR
        } else {
            (sfxvol * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR
        };
        (vol > 0, vol, sep)
    }

    pub fn start_sound(&mut self, origin: SoundOrigin, sfx_id: i32) {
        if sfx_id < 1 || sfx_id > SOUNDS.len() as i32 {
            fatal_error(&format!("Bad sfx #: {}", sfx_id));
        }
        let info = SOUNDS[sfx_id as usize];
        let sfxvol = self.snd.sfx_volume * 8;
        let mut volume = sfxvol;
        let mut id = sfx_id;
        if info.link > 0 {
            volume += info.volume;
            if volume < 1 {
                return;
            }
            if volume > sfxvol {
                volume = sfxvol;
            }
            id = info.link;
        }
        let listener = self.listener();
        let mut sep = NORM_SEP;
        let is_listener = matches!(origin, SoundOrigin::Mobj(m) if Some(m) == listener);
        if origin != SoundOrigin::None && !is_listener {
            let pos = self.origin_pos(origin).unwrap();
            let (aud, v, s) = self.adjust_sound_params(pos);
            volume = v;
            sep = s;
            if let Some(l) = listener {
                let lm = &self.mobjs[l as usize];
                if lm.x == pos.0 && lm.y == pos.1 {
                    sep = NORM_SEP;
                }
            }
            if !aud {
                return;
            }
        }
        if sfx_id != sfx::ITEMUP && sfx_id != sfx::TINK {
            self.rng.m_random();
        }
        if self.snd.sound_log {
            eprintln!("snd tic={} {} {:?}", self.gametic, SOUNDS[sfx_id as usize].name, origin);
        }
        self.stop_sound(origin);
        // find a channel
        let n = self.snd.channels.len();
        let mut cnum = n;
        for c in 0..n {
            if self.snd.channels[c].sfx == 0 {
                cnum = c;
                break;
            }
            if origin != SoundOrigin::None && self.snd.channels[c].origin == origin {
                self.stop_channel(c);
                cnum = c;
                break;
            }
        }
        if cnum == n {
            let prio = SOUNDS[sfx_id as usize].priority;
            for c in 0..n {
                if SOUNDS[self.snd.channels[c].sfx as usize].priority >= prio {
                    cnum = c;
                    break;
                }
            }
            if cnum == n {
                return;
            }
            self.stop_channel(cnum);
        }
        let handle = self.snd.next_handle;
        self.snd.next_handle += 1;
        self.snd.channels[cnum] = Channel { sfx: sfx_id, origin, handle };
        self.hw_start(cnum, id, volume, sep, handle);
    }

    pub fn stop_sound(&mut self, origin: SoundOrigin) {
        for c in 0..self.snd.channels.len() {
            if self.snd.channels[c].sfx != 0 && self.snd.channels[c].origin == origin {
                self.stop_channel(c);
                break;
            }
        }
    }

    fn stop_channel(&mut self, c: usize) {
        if self.snd.channels[c].sfx != 0 {
            if let Some(m) = &self.snd.mixer {
                if c < 16 {
                    let mut mx = m.lock().unwrap();
                    if mx.voices.len() > c && mx.voices[c].handle == self.snd.channels[c].handle {
                        mx.voices[c].data = None;
                    }
                }
            }
        }
        self.snd.channels[c].sfx = 0;
    }

    fn load_sfx(&mut self, id: i32) -> Option<Arc<(u32, Vec<u8>)>> {
        if let Some(c) = &self.snd.cache[id as usize] {
            return Some(c.clone());
        }
        let name = format!("DS{}", SOUNDS[id as usize].name.to_uppercase());
        let lump = match self.wad.check_num_for_name(&name) {
            Some(l) => l,
            None => fatal_error(&format!("W_GetNumForName: {} not found!", name)),
        };
        let d = self.wad.lump(lump);
        let mut out = (11025u32, Vec::new());
        if d.len() >= 8 {
            let fmt = u16::from_le_bytes([d[0], d[1]]);
            let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
            let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
            if fmt == 3 && c > 48 && c <= d.len() - 8 {
                out = (rate, d[8 + 16..8 + c - 16].to_vec());
            }
        }
        let a = Arc::new(out);
        self.snd.cache[id as usize] = Some(a.clone());
        Some(a)
    }

    fn hw_start(&mut self, cnum: usize, id: i32, vol: i32, sep: i32, handle: u64) {
        let mixer = match &self.snd.mixer {
            Some(m) => m.clone(),
            None => return,
        };
        if cnum >= 16 || self.snd.nosfx {
            return;
        }
        let s = match self.load_sfx(id) {
            Some(s) => s,
            None => return,
        };
        let mut mx = mixer.lock().unwrap();
        while mx.voices.len() <= cnum {
            mx.voices.push(Voice::default());
        }
        let v = vol.clamp(0, 127);
        mx.voices[cnum] = Voice {
            data: if s.1.is_empty() { None } else { Some(Arc::new(s.1.clone())) },
            rate: s.0,
            pos: 0,
            left: (254 - sep) * v / 127,
            right: sep * v / 127,
            handle,
        };
    }

    /// Once per displayed picture (chapter 11 §4).
    pub fn update_sounds(&mut self) {
        let mixer = self.snd.mixer.clone();
        let listener = self.listener();
        for c in 0..self.snd.channels.len() {
            let ch = self.snd.channels[c];
            if ch.sfx == 0 {
                continue;
            }
            // finished?
            let playing = match &mixer {
                Some(m) if c < 16 && !self.snd.nosfx => {
                    let mx = m.lock().unwrap();
                    mx.voices.len() > c && mx.voices[c].handle == ch.handle && mx.voices[c].data.is_some()
                }
                _ => false,
            };
            if !playing {
                self.snd.channels[c].sfx = 0;
                continue;
            }
            let is_listener = matches!(ch.origin, SoundOrigin::Mobj(m) if Some(m) == listener);
            if ch.origin == SoundOrigin::None || is_listener {
                continue;
            }
            let pos = self.origin_pos(ch.origin).unwrap();
            let (aud, vol, sep) = self.adjust_sound_params(pos);
            if !aud {
                self.stop_channel(c);
            } else if let Some(m) = &mixer {
                let mut mx = m.lock().unwrap();
                let v = vol.clamp(0, 127);
                mx.voices[c].left = (254 - sep) * v / 127;
                mx.voices[c].right = sep * v / 127;
            }
        }
    }

    pub fn stop_all_sounds(&mut self) {
        for c in 0..self.snd.channels.len() {
            if self.snd.channels[c].sfx != 0 {
                self.stop_channel(c);
            }
        }
    }

    /// Level start: all sounds stop and the level's music is chosen.
    pub fn snd_level_start(&mut self) {
        self.stop_all_sounds();
        let name = if self.gamemode == GameMode::Commercial {
            let names = [
                "runnin", "stalks", "countd", "betwee", "doom", "the_da", "shawn", "ddtblu", "in_cit", "dead", "stlks2", "theda2", "doom2", "ddtbl2", "runni2", "dead2", "stlks3", "romero", "shawn2", "messag", "count2", "ddtbl3", "ampie", "theda3", "adrian", "messg2", "romer2", "tense", "shawn3", "openin", "evil", "ultima", "read_m", "dm2ttl", "dm2int",
            ];
            let i = (self.gamemap - 1).max(0) as usize;
            if i >= names.len() {
                fatal_error("Bad music number");
            }
            names[i].to_string()
        } else if self.gameepisode < 4 {
            format!("e{}m{}", self.gameepisode, self.gamemap)
        } else {
            let e4 = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            e4[((self.gamemap - 1).clamp(0, 8)) as usize].to_string()
        };
        self.start_music_name(&name, true);
    }

    pub fn start_music_name(&mut self, name: &str, _looping: bool) {
        if self.snd.music.as_deref() == Some(name) {
            return;
        }
        self.snd.music = Some(name.to_string());
        self.snd.music_paused = false;
    }

    pub fn pause_music(&mut self) {
        self.snd.music_paused = true;
    }

    pub fn resume_music(&mut self) {
        self.snd.music_paused = false;
    }
}
