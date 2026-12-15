//! Chapter 11: game-level sound channels, mixer and WAV output.
use crate::data::*;
use crate::game::*;
use crate::math::*;
use crate::wad::i16at;
use std::collections::HashMap;
use std::rc::Rc;

/// Who a sound belongs to; `Button(i)` is the address quirk of chapter 08 §12.4.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin { None, Mobj(usize), Sector(usize), Button(usize) }
const S_CLIPPING_DIST: i32 = 1200 << 16;
const S_CLOSE_DIST: i32 = 200 << 16;
const S_ATTENUATOR: i32 = 1000;
const S_STEREO_SWING: i32 = 96 << 16;

#[derive(Clone, Copy)]
struct Channel { sfx: usize, origin: Origin, handle: u32 }
struct Voice { id: usize, data: Rc<Vec<u8>>, pos: usize, frac: u32, step: u32, left: i32, right: i32, start: i32, handle: u32 }
pub struct Sound {
    channels: Vec<Option<Channel>>,
    voices: [Option<Voice>; 8],
    cache: HashMap<usize, Option<(Rc<Vec<u8>>, u32)>>,
    next_handle: u32,
    pub sfx_volume: i32, pub music_volume: i32,
    /// False with -nodraw: only the M_Random side effects are kept.
    pub enabled: bool,
    pub music: Option<(usize, bool)>, pub music_paused: bool,
}
impl Sound {
    pub fn new(numchannels: usize) -> Sound {
        Sound { channels: vec![None; numchannels], voices: Default::default(), cache: HashMap::new(), next_handle: 100,
            sfx_volume: 8, music_volume: 8, enabled: false, music: None, music_paused: false }
    }
    fn playing(&self, h: u32) -> bool { self.voices.iter().flatten().any(|v| v.handle == h) }
    fn stop_voice(&mut self, h: u32) { for v in self.voices.iter_mut() { if v.as_ref().is_some_and(|x| x.handle == h) { *v = None; } } }
    fn stop_channel(&mut self, c: usize) { if let Some(ch) = self.channels[c].take() { self.stop_voice(ch.handle); } }
    fn stop_origin(&mut self, o: Origin) {
        if let Some(c) = self.channels.iter().position(|c| c.is_some_and(|c| c.origin == o)) { self.stop_channel(c); }
    }
    fn get_channel(&mut self, o: Origin, sfx: usize) -> Option<usize> {
        let n = self.channels.len();
        let mut c = n;
        for i in 0..n {
            match self.channels[i] {
                None => { c = i; break; }
                Some(ch) if o != Origin::None && ch.origin == o => { self.stop_channel(i); c = i; break; }
                _ => {}
            }
        }
        if c == n {
            c = (0..n).find(|&i| self.channels[i].is_some_and(|ch| SFX[ch.sfx].priority >= SFX[sfx].priority))?;
            self.stop_channel(c);
        }
        Some(c)
    }
    fn pan(vol: i32, sep: i32) -> (i32, i32) {
        let s = sep + 1;
        (vol - ((vol * s * s) >> 16), vol - ((vol * (s - 257) * (s - 257)) >> 16))
    }
    fn start_voice(&mut self, id: usize, vol: i32, sep: i32, gametic: i32, data: Option<(Rc<Vec<u8>>, u32)>) -> u32 {
        let handle = self.next_handle;
        self.next_handle += 1;
        let Some((data, rate)) = data else { return handle };
        if [sfx_sawup, sfx_sawidl, sfx_sawful, sfx_sawhit, sfx_stnmov, sfx_pistol].contains(&id) {
            if let Some(v) = self.voices.iter_mut().find(|v| v.as_ref().is_some_and(|v| v.id == id)) { *v = None; }
        }
        let slot = self.voices.iter().position(|v| v.is_none()).unwrap_or_else(|| {
            let (mut num, mut oldest) = (0, gametic);
            for (i, v) in self.voices.iter().enumerate() { let s = v.as_ref().unwrap().start; if s < oldest { num = i; oldest = s; } }
            num
        });
        let (left, right) = Self::pan(vol, sep);
        self.voices[slot] = Some(Voice { id, data, pos: 0, frac: 0, step: ((rate as u64) << 16).div_euclid(11025) as u32, left, right, start: gametic, handle });
        handle
    }
    /// Mixes `frames` stereo frames at 11025 Hz.
    pub fn mix(&mut self, frames: usize, out: &mut Vec<i16>) {
        for _ in 0..frames {
            let (mut l, mut r) = (0i32, 0i32);
            for slot in self.voices.iter_mut() {
                let Some(v) = slot else { continue };
                let s = v.data[v.pos] as i32 - 128;
                l += v.left * s * 256 / 127;
                r += v.right * s * 256 / 127;
                v.frac += v.step;
                v.pos += (v.frac >> 16) as usize;
                v.frac &= 0xFFFF;
                if v.pos >= v.data.len() { *slot = None; }
            }
            out.push(l.clamp(-32768, 32767) as i16);
            out.push(r.clamp(-32768, 32767) as i16);
        }
    }
}
/// DMX lump → samples and rate (chapter 11 §11.5.1, DMX behaviour).
fn load_dmx(d: &[u8]) -> Option<(Rc<Vec<u8>>, u32)> {
    if d.len() < 8 || i16at(d, 0) != 3 { return None; }
    let rate = i16at(d, 2) as u32 & 0xFFFF;
    let count = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    if count > d.len() - 8 || count <= 48 { return None; }
    Some((Rc::new(d[24..8 + count - 16].to_vec()), rate))
}

impl Game {
    fn origin_pos(&self, o: Origin) -> (i32, i32) {
        match o {
            Origin::Mobj(m) => self.mobjs.get(m).map_or((0, 0), |m| (m.x, m.y)),
            Origin::Sector(s) => self.sectors.get(s).map_or((0, 0), |s| s.soundorg),
            Origin::Button(i) => (self.buttons.get(i + 1).map_or(0, |b| b.timer), 0),
            Origin::None => (0, 0),
        }
    }
    /// Returns (vol, sep), or None when inaudible.
    fn adjust_sound(&self, lis: usize, o: Origin) -> Option<(i32, i32)> {
        let l = self.mobjs.get(lis)?;
        let (x, y) = self.origin_pos(o);
        let (adx, ady) = (abs32(l.x - x), abs32(l.y - y));
        let mut dist = adx + ady - (adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > S_CLIPPING_DIST { return None; }
        let a = point_to_angle(l.x, l.y, x, y);
        let a = if a > l.angle { a - l.angle } else { a.wrapping_add(u32::MAX - l.angle) };
        let sep = 128 - (fixed_mul(S_STEREO_SWING, asin(a)) >> 16);
        let sv = self.snd.sfx_volume * 8;
        let vol = if dist < S_CLOSE_DIST { sv }
            else if self.gamemap == 8 {
                dist = dist.min(S_CLIPPING_DIST);
                15 + ((sv - 15) * ((S_CLIPPING_DIST - dist) >> 16)) / S_ATTENUATOR
            } else { (sv * ((S_CLIPPING_DIST - dist) >> 16)) / S_ATTENUATOR };
        (vol > 0).then_some((vol, sep))
    }
    pub fn start_sound(&mut self, o: Origin, id: usize) {
        if id < 1 || id >= SFX.len() { fatal(&format!("Bad sfx #: {id}")); }
        let sfx = &SFX[id];
        let mut vol = self.snd.sfx_volume * 8;
        if sfx.link > 0 {
            vol = (vol + sfx.link_volume).min(self.snd.sfx_volume * 8);
            if vol < 1 { return; }
        }
        let lis = self.players[self.consoleplayer].mo;
        let mut sep = 128;
        if o != Origin::None && o != Origin::Mobj(lis) {
            let Some((v, s)) = self.adjust_sound(lis, o) else { return };
            vol = v;
            sep = if self.mobjs.get(lis).is_some_and(|l| (l.x, l.y) == self.origin_pos(o)) { 128 } else { s };
        }
        // The pitch is not used (v1.9 does not shift it), but the M_Random call is.
        if id != sfx_itemup && id != sfx_tink { self.m_random(); }
        if !self.snd.enabled { return; }
        self.snd.stop_origin(o);
        let Some(c) = self.snd.get_channel(o, id) else { return };
        if !self.snd.cache.contains_key(&id) {
            let src = if sfx.link > 0 { &SFX[sfx.link as usize] } else { sfx };
            let n = self.wad.check(&format!("DS{}", src.name));
            let d = if n < 0 { None } else { load_dmx(self.wad.data(n as usize)) };
            self.snd.cache.insert(id, d);
        }
        let d = self.snd.cache[&id].clone();
        let handle = self.snd.start_voice(id, vol, sep, self.gametic, d);
        self.snd.channels[c] = Some(Channel { sfx: id, origin: o, handle });
    }
    pub fn stop_sound(&mut self, o: Origin) { if self.snd.enabled { self.snd.stop_origin(o); } }
    /// S_Start
    pub fn s_start(&mut self) {
        for c in 0..self.snd.channels.len() { self.snd.stop_channel(c); }
        self.snd.music_paused = false;
        let m = if self.commercial() { mus_runnin as i32 + self.gamemap - 1 }
            else if self.gameepisode < 4 { mus_e1m1 as i32 + (self.gameepisode - 1) * 9 + self.gamemap - 1 }
            else { [mus_e3m4, mus_e3m2, mus_e3m3, mus_e1m5, mus_e2m7, mus_e2m4, mus_e2m6, mus_e2m5, mus_e1m9][(self.gamemap - 1).clamp(0, 8) as usize] as i32 };
        self.change_music(m as usize, true);
    }
    pub fn change_music(&mut self, m: usize, looping: bool) {
        if m == 0 || m >= MUSIC.len() { fatal(&format!("Bad music number {m}")); }
        if self.snd.music.is_some_and(|x| x.0 == m) { return; }
        self.snd.music = Some((m, looping));
    }
    /// S_UpdateSounds, once per displayed frame.
    pub fn update_sounds(&mut self) {
        let lis = self.players[self.consoleplayer].mo;
        for c in 0..self.snd.channels.len() {
            let Some(ch) = self.snd.channels[c] else { continue };
            if !self.snd.playing(ch.handle) { self.snd.stop_channel(c); continue; }
            if ch.origin == Origin::None || ch.origin == Origin::Mobj(lis) { continue; }
            match self.adjust_sound(lis, ch.origin) {
                None => self.snd.stop_channel(c),
                Some((v, s)) => {
                    let (l, r) = Sound::pan(v, s);
                    for x in self.snd.voices.iter_mut().flatten() { if x.handle == ch.handle { x.left = l; x.right = r; } }
                }
            }
        }
    }
}
/// Streams 11025 Hz stereo s16 samples to a WAV file.
pub struct WavOut { f: std::io::BufWriter<std::fs::File>, bytes: u32 }
impl WavOut {
    pub fn create(path: &str) -> std::io::Result<WavOut> {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
        f.write_all(&[0; 44])?;
        Ok(WavOut { f, bytes: 0 })
    }
    pub fn write(&mut self, s: &[i16]) -> std::io::Result<()> {
        use std::io::Write;
        for v in s { self.f.write_all(&v.to_le_bytes())?; }
        self.bytes += s.len() as u32 * 2;
        Ok(())
    }
    pub fn finish(mut self) -> std::io::Result<()> {
        use std::io::{Seek, SeekFrom, Write};
        let mut h = Vec::new();
        h.extend(b"RIFF"); h.extend((self.bytes + 36).to_le_bytes()); h.extend(b"WAVEfmt ");
        h.extend(16u32.to_le_bytes()); h.extend(1u16.to_le_bytes()); h.extend(2u16.to_le_bytes());
        h.extend(11025u32.to_le_bytes()); h.extend(44100u32.to_le_bytes()); h.extend(4u16.to_le_bytes()); h.extend(16u16.to_le_bytes());
        h.extend(b"data"); h.extend(self.bytes.to_le_bytes());
        self.f.seek(SeekFrom::Start(0))?;
        self.f.write_all(&h)?;
        self.f.flush()
    }
}
