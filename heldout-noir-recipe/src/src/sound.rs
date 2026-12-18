// Sound effects and music (chapter 11).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::math::*;
use crate::tables::{sfx, MUSIC, SFX};
use std::sync::{Arc, Mutex};
use std::time::Instant;

const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = 1000;
const S_STEREO_SWING: Fixed = 96 * FRACUNIT;
const NORM_SEP: i32 = 128;

#[derive(Clone)]
pub struct Channel {
    pub sfx: i32,
    pub origin: SoundOrigin,
    pub started: Instant,
    pub duration_ms: u64,
}

/// one playing sample in the mixer
#[derive(Clone)]
pub struct Voice {
    pub data: Arc<Vec<u8>>,
    pub pos: f64,
    pub step: f64,
    pub left: f32,
    pub right: f32,
}

/// shared with the audio thread
#[derive(Default)]
pub struct Mixer {
    pub voices: Vec<Option<Voice>>,
    pub music: Option<crate::music::MusicPlayer>,
    pub music_volume: i32,
    pub music_paused: bool,
    pub rate: u32,
}

impl Mixer {
    pub fn mix(&mut self, out: &mut [i16]) {
        let frames = out.len() / 2;
        let mut buf = vec![0f32; frames * 2];
        for v in self.voices.iter_mut() {
            let mut done = false;
            if let Some(voice) = v {
                for f in 0..frames {
                    let i = voice.pos as usize;
                    if i >= voice.data.len() {
                        done = true;
                        break;
                    }
                    let s = (voice.data[i] as f32 - 128.0) / 128.0;
                    buf[f * 2] += s * voice.left;
                    buf[f * 2 + 1] += s * voice.right;
                    voice.pos += voice.step;
                }
            }
            if done {
                *v = None;
            }
        }
        if let Some(m) = self.music.as_mut() {
            if !self.music_paused && self.music_volume > 0 {
                m.render(&mut buf, self.rate, self.music_volume);
            }
        }
        for (o, s) in out.iter_mut().zip(buf.iter()) {
            *o = (s * 32767.0).clamp(-32768.0, 32767.0) as i16;
        }
    }
}

pub struct SoundState {
    /// 0..15
    pub sfx_volume: i32,
    /// 0..15
    pub music_volume: i32,
    pub numchannels: usize,
    pub channels: Vec<Option<Channel>>,
    pub mixer: Option<Arc<Mutex<Mixer>>>,
    pub cache: Vec<Option<Arc<Vec<u8>>>>,
    pub rates: Vec<u32>,
    pub mus_playing: Option<usize>,
    pub mus_looping: bool,
    pub mus_paused: bool,
    pub pitchshift: bool,
    pub nosound: bool,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            sfx_volume: 8,
            music_volume: 8,
            numchannels: 8,
            channels: vec![None; 8],
            mixer: None,
            cache: vec![None; SFX.len()],
            rates: vec![11025; SFX.len()],
            mus_playing: None,
            mus_looping: false,
            mus_paused: false,
            pitchshift: false,
            nosound: false,
        }
    }
}

impl Game {
    fn listener(&self) -> Option<MobjId> {
        self.players[self.consoleplayer].mo
    }

    fn origin_pos(&self, o: SoundOrigin) -> Option<(Fixed, Fixed)> {
        match o {
            SoundOrigin::None => None,
            SoundOrigin::Mobj(id) => {
                let m = &self.mobjs[id as usize];
                Some((m.x, m.y))
            }
            SoundOrigin::Sector(s) => Some(self.level.sectors[s].soundorg),
            SoundOrigin::Button(i) => {
                // a point near (0,0): x is raw the remaining time of the next place
                let x = if i + 1 < self.buttonlist.len() { self.buttonlist[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    /// chapter 11 §2.2/2.3; returns (audible, volume, sep)
    fn adjust_sound_params(&self, listener: MobjId, sx: Fixed, sy: Fixed) -> (bool, i32, i32) {
        let l = &self.mobjs[listener as usize];
        let adx = l.x.wrapping_sub(sx).wrapping_abs();
        let ady = l.y.wrapping_sub(sy).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > S_CLIPPING_DIST {
            return (false, 0, 0);
        }
        let mut angle = point_to_angle2(l.x, l.y, sx, sy);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffffffffu32.wrapping_sub(l.angle));
        }
        let sep = 128 - (fixed_mul(S_STEREO_SWING, finesine(fine(angle))) >> FRACBITS);
        let v = self.snd.sfx_volume * 8;
        let vol = if dist < S_CLOSE_DIST {
            v
        } else if self.gamemap == 8 {
            if dist > S_CLIPPING_DIST {
                dist = S_CLIPPING_DIST;
            }
            15 + ((v - 15) * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR
        } else {
            (v * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR
        };
        (vol > 0, vol, sep)
    }

    pub fn start_sound(&mut self, origin: SoundOrigin, sfx_id: i32) {
        if sfx_id < 1 || sfx_id as usize >= SFX.len() {
            if sfx_id == 0 {
                return;
            }
            crate::fatal(&format!("Bad sfx #: {}", sfx_id));
        }
        let info = &SFX[sfx_id as usize];
        let mut volume = self.snd.sfx_volume * 8;
        let mut pitch = 128;
        let mut lump_sfx = sfx_id;
        if info.link > 0 {
            pitch = info.pitch;
            volume += info.volume;
            if volume < 1 {
                return;
            }
            if volume > self.snd.sfx_volume * 8 {
                volume = self.snd.sfx_volume * 8;
            }
            lump_sfx = info.link;
        }
        let mut sep = NORM_SEP;
        let listener = self.listener();
        let is_listener = matches!((origin, listener), (SoundOrigin::Mobj(a), Some(b)) if a == b);
        if origin != SoundOrigin::None && !is_listener {
            if let (Some(l), Some((x, y))) = (listener, self.origin_pos(origin)) {
                let (audible, v, s) = self.adjust_sound_params(l, x, y);
                volume = v;
                sep = s;
                let lm = &self.mobjs[l as usize];
                if x == lm.x && y == lm.y {
                    sep = NORM_SEP;
                }
                if !audible {
                    return;
                }
            }
        }
        // display draw
        if (sfx::SAWUP..=sfx::SAWHIT).contains(&sfx_id) {
            pitch += 8 - (self.rng.m_random() & 15);
        } else if sfx_id != sfx::ITEMUP && sfx_id != sfx::TINK {
            pitch += 16 - (self.rng.m_random() & 31);
        }
        let pitch = pitch.clamp(0, 255);
        // stop the sound of the same source
        self.stop_sound(origin);
        // channel
        let n = self.snd.numchannels;
        let mut cnum = n;
        for c in 0..n {
            if self.snd.channels[c].is_none() {
                cnum = c;
                break;
            }
        }
        if cnum == n {
            let pr = info.priority;
            for c in 0..n {
                let other = self.snd.channels[c].as_ref().unwrap().sfx;
                if SFX[other as usize].priority >= pr {
                    cnum = c;
                    break;
                }
            }
            if cnum == n {
                return;
            }
            self.stop_channel(cnum);
        }
        let data = self.sfx_data(lump_sfx);
        let rate = self.snd.rates[lump_sfx as usize];
        let pitch_factor = if self.snd.pitchshift { 1.0 / (2.0 - pitch as f64 / 128.0) } else { 1.0 };
        let duration_ms = match &data {
            Some(d) => (d.len() as f64 * 1000.0 / rate as f64 / pitch_factor) as u64,
            None => 0,
        };
        self.snd.channels[cnum] = Some(Channel { sfx: sfx_id, origin, started: Instant::now(), duration_ms });
        if let (Some(m), Some(d)) = (&self.snd.mixer, data) {
            let mut m = m.lock().unwrap();
            let r = m.rate.max(1) as f64;
            let (left, right) = lr(volume, sep);
            if m.voices.len() < n {
                m.voices.resize(n, None);
            }
            if cnum < 16 {
                m.voices[cnum] = Some(Voice { data: d, pos: 0.0, step: rate as f64 / r * pitch_factor, left, right });
            }
        }
    }

    fn sfx_data(&mut self, id: i32) -> Option<Arc<Vec<u8>>> {
        if self.snd.nosound {
            return None;
        }
        let id = id as usize;
        if let Some(d) = &self.snd.cache[id] {
            return if d.is_empty() { None } else { Some(d.clone()) };
        }
        let name = format!("DS{}", SFX[id].name.to_ascii_uppercase());
        let lump = match self.wad.check(&name) {
            Some(l) => l,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        let raw = self.wad.data(lump);
        let mut samples = Vec::new();
        if raw.len() >= 8 {
            let format = u16::from_le_bytes([raw[0], raw[1]]);
            let rate = u16::from_le_bytes([raw[2], raw[3]]) as u32;
            let c = u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]) as usize;
            if format == 3 && c > 48 && c <= raw.len() - 8 {
                samples = raw[8 + 16..8 + c - 16].to_vec();
                self.snd.rates[id] = rate.max(1);
            }
        }
        let a = Arc::new(samples);
        self.snd.cache[id] = Some(a.clone());
        if a.is_empty() {
            None
        } else {
            Some(a)
        }
    }

    fn stop_channel(&mut self, c: usize) {
        self.snd.channels[c] = None;
        if let Some(m) = &self.snd.mixer {
            let mut m = m.lock().unwrap();
            if c < m.voices.len() {
                m.voices[c] = None;
            }
        }
    }

    pub fn stop_sound(&mut self, origin: SoundOrigin) {
        for c in 0..self.snd.numchannels {
            if let Some(ch) = &self.snd.channels[c] {
                if ch.origin == origin {
                    self.stop_channel(c);
                    break;
                }
            }
        }
    }

    /// level start: stop all sounds, start the level music (§5.2)
    pub fn s_start(&mut self) {
        for c in 0..self.snd.numchannels {
            if self.snd.channels[c].is_some() {
                self.stop_channel(c);
            }
        }
        self.snd.mus_paused = false;
        if let Some(m) = &self.snd.mixer {
            m.lock().unwrap().music_paused = false;
        }
        let idx = |n: &str| MUSIC.iter().position(|m| *m == n).unwrap();
        let mnum = if self.is_commercial() {
            idx("runnin") + self.gamemap as usize - 1
        } else if self.gameepisode < 4 {
            idx("e1m1") + ((self.gameepisode - 1) * 9 + self.gamemap - 1) as usize
        } else {
            const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            idx(E4[(self.gamemap as usize - 1).min(8)])
        };
        self.s_change_music(mnum, true);
    }

    pub fn s_pause_sound(&mut self) {
        if self.snd.mus_playing.is_some() && !self.snd.mus_paused {
            self.snd.mus_paused = true;
            if let Some(m) = &self.snd.mixer {
                m.lock().unwrap().music_paused = true;
            }
        }
    }

    pub fn s_resume_sound(&mut self) {
        if self.snd.mus_playing.is_some() && self.snd.mus_paused {
            self.snd.mus_paused = false;
            if let Some(m) = &self.snd.mixer {
                m.lock().unwrap().music_paused = false;
            }
        }
    }

    pub fn s_start_music_name(&mut self, name: &str) {
        let looping = !(name == "intro" || name == "dm2ttl" || name == "bunny");
        match MUSIC.iter().position(|m| *m == name) {
            Some(i) => self.s_change_music(i, looping),
            None => crate::fatal(&format!("Bad music name {}", name)),
        }
    }

    pub fn s_change_music(&mut self, num: usize, looping: bool) {
        if num < 1 || num >= MUSIC.len() {
            crate::fatal(&format!("Bad music number {}", num));
        }
        if self.snd.mus_playing == Some(num) {
            return;
        }
        let name = format!("D_{}", MUSIC[num].to_ascii_uppercase());
        let lump = match self.wad.check(&name) {
            Some(l) => l,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        self.snd.mus_playing = Some(num);
        self.snd.mus_looping = looping;
        self.snd.mus_paused = false;
        if let Some(m) = &self.snd.mixer {
            let data = self.wad.data(lump).to_vec();
            let mut m = m.lock().unwrap();
            m.music_paused = false;
            m.music = crate::music::MusicPlayer::new(&data, looping, m.music.take());
        }
    }

    /// once per picture (§4)
    pub fn s_update_sounds(&mut self) {
        let listener = self.listener();
        for c in 0..self.snd.numchannels {
            let ch = match &self.snd.channels[c] {
                Some(ch) => ch.clone(),
                None => continue,
            };
            let finished = ch.started.elapsed().as_millis() as u64 >= ch.duration_ms;
            if finished {
                self.stop_channel(c);
                continue;
            }
            let is_listener = matches!((ch.origin, listener), (SoundOrigin::Mobj(a), Some(b)) if a == b);
            if ch.origin == SoundOrigin::None || is_listener {
                continue;
            }
            if let (Some(l), Some((x, y))) = (listener, self.origin_pos(ch.origin)) {
                let (audible, vol, sep) = self.adjust_sound_params(l, x, y);
                if !audible {
                    self.stop_channel(c);
                } else if let Some(m) = &self.snd.mixer {
                    let mut m = m.lock().unwrap();
                    if let Some(Some(v)) = m.voices.get_mut(c) {
                        let (left, right) = lr(vol, sep);
                        v.left = left;
                        v.right = right;
                    }
                }
            }
        }
    }

    pub fn s_set_sfx_volume(&mut self, v: i32) {
        self.snd.sfx_volume = v;
    }

    pub fn s_set_music_volume(&mut self, v: i32) {
        self.snd.music_volume = v;
        if let Some(m) = &self.snd.mixer {
            m.lock().unwrap().music_volume = v * 8;
        }
    }
}

/// §6.2: loudness of the two sides, as a fraction of full scale
fn lr(vol: i32, sep: i32) -> (f32, f32) {
    let vol = vol.clamp(0, 127);
    let d = sep.clamp(0, 254);
    let left = (254 - d) * vol / 127;
    let right = d * vol / 127;
    (left as f32 / 255.0, right as f32 / 255.0)
}
