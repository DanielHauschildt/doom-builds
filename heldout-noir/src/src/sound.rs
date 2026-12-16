//! Sound effects (spec 11): channel logic, distance/pan, mixer.
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::wad::*;
use std::collections::HashMap;
use std::rc::Rc;

pub const RATE: i32 = 11025;
const NUMCHANNELS: usize = 3;
const NUMVOICES: usize = 8;

#[derive(Clone, Copy)]
struct Channel {
    sfx: usize,
    origin: Org,
    handle: i32,
}

#[derive(Clone)]
struct Voice {
    data: Rc<Vec<u8>>,
    id: usize,
    handle: i32,
    pos: usize,
    frac: u32,
    step: u32,
    start: i32,
    left: i32,
    right: i32,
}

pub struct Sound {
    /// false: only the M_Random side effects are performed
    pub enabled: bool,
    /// internal volume, menu value * 8
    pub sfx_volume: i32,
    pub music_volume: i32,
    channels: [Option<Channel>; NUMCHANNELS],
    voices: Vec<Option<Voice>>,
    nexthandle: i32,
    cache: HashMap<usize, Option<(Rc<Vec<u8>>, u32)>>,
    pub mus_playing: usize,
    pub mus_looping: bool,
    pub mus_paused: bool,
}
impl Default for Sound {
    fn default() -> Self {
        Sound {
            enabled: false, sfx_volume: 64, music_volume: 64, channels: [None; NUMCHANNELS], voices: vec![None; NUMVOICES],
            nexthandle: 100, cache: HashMap::new(), mus_playing: 0, mus_looping: false, mus_paused: false,
        }
    }
}

/// Validates a DMX lump; returns the samples without the 16 padding bytes at each end, and the rate.
fn load_sfx(d: &[u8]) -> Option<(Rc<Vec<u8>>, u32)> {
    if d.len() < 8 || u16le(d, 0) != 3 {
        return None;
    }
    let rate = u16le(d, 2) as u32;
    let count = i32le(d, 4) as u32 as usize;
    if count > d.len() - 8 || count <= 48 {
        return None;
    }
    Some((Rc::new(d[24..8 + count - 16].to_vec()), rate))
}

impl Sound {
    fn pan(vol: i32, sep: i32) -> (i32, i32) {
        let s = sep + 1;
        let l = vol - ((vol * s * s) >> 16);
        let r = vol - ((vol * (s - 257) * (s - 257)) >> 16);
        (l.clamp(0, 127), r.clamp(0, 127))
    }

    fn voice_playing(&self, h: i32) -> bool {
        self.voices.iter().flatten().any(|v| v.handle == h)
    }

    fn start_voice(&mut self, res: &Res, id: usize, vol: i32, sep: i32, tic: i32) -> i32 {
        if matches!(id, sfx_sawup | sfx_sawidl | sfx_sawful | sfx_sawhit | sfx_stnmov | sfx_pistol) {
            if let Some(v) = self.voices.iter_mut().find(|v| v.as_ref().is_some_and(|v| v.id == id)) {
                *v = None;
            }
        }
        let h = self.nexthandle;
        self.nexthandle = if h >= 65535 { 100 } else { h + 1 };
        let name = format!("DS{}", if SFX[id].link != 0 { SFX[SFX[id].link].name } else { SFX[id].name });
        let data = self
            .cache
            .entry(id)
            .or_insert_with(|| res.wad.check(&name).and_then(|n| load_sfx(res.wad.data(n))))
            .clone();
        let Some((data, rate)) = data else { return h };
        let slot = match self.voices.iter().position(|v| v.is_none()) {
            Some(i) => i,
            None => (0..NUMVOICES).min_by_key(|&i| self.voices[i].as_ref().unwrap().start).unwrap(),
        };
        let (left, right) = Self::pan(vol, sep);
        let step = ((rate as u64) << 16) / RATE as u64;
        self.voices[slot] = Some(Voice { data, id, handle: h, pos: 0, frac: 0, step: step as u32, start: tic, left, right });
        h
    }

    fn stop_channel(&mut self, c: usize) {
        if let Some(ch) = self.channels[c].take() {
            for v in self.voices.iter_mut() {
                if v.as_ref().is_some_and(|v| v.handle == ch.handle) {
                    *v = None;
                }
            }
        }
    }

    /// S_StopSound
    pub fn stop_origin(&mut self, o: Org) {
        for i in 0..NUMCHANNELS {
            if self.channels[i].is_some_and(|c| c.origin == o) {
                self.stop_channel(i);
                return;
            }
        }
    }

    fn get_channel(&mut self, o: Org, sfx: usize) -> Option<usize> {
        for i in 0..NUMCHANNELS {
            match self.channels[i] {
                None => return Some(i),
                Some(c) if o != Org::None && c.origin == o => {
                    self.stop_channel(i);
                    return Some(i);
                }
                _ => {}
            }
        }
        for i in 0..NUMCHANNELS {
            if SFX[self.channels[i].unwrap().sfx].priority >= SFX[sfx].priority {
                self.stop_channel(i);
                return Some(i);
            }
        }
        None
    }

    /// Mixes `n` stereo frames into `out` (interleaved).
    pub fn mix(&mut self, n: usize, out: &mut Vec<i16>) {
        for _ in 0..n {
            let (mut l, mut r) = (0i32, 0i32);
            for slot in self.voices.iter_mut() {
                if let Some(v) = slot {
                    let s = v.data[v.pos] as i32 - 128;
                    l += v.left * s * 256 / 127;
                    r += v.right * s * 256 / 127;
                    v.frac += v.step;
                    v.pos += (v.frac >> 16) as usize;
                    v.frac &= 0xFFFF;
                    if v.pos >= v.data.len() {
                        *slot = None;
                    }
                }
            }
            out.push(l.clamp(-32768, 32767) as i16);
            out.push(r.clamp(-32768, 32767) as i16);
        }
    }

    pub fn pause_music(&mut self, p: bool) {
        self.mus_paused = p;
    }
}

impl Game {
    fn org_pos(&self, o: Org) -> (i32, i32) {
        match o {
            Org::Mo(m) => (self.mo[m].x, self.mo[m].y),
            Org::Sec(s) => self.sectors[s].soundorg,
            _ => (0, 0),
        }
    }

    /// S_AdjustSoundParams: None = inaudible, else (volume, separation).
    fn adjust_sound(&self, listener: usize, o: Org) -> Option<(i32, i32)> {
        const CLIP: i32 = 1200 << 16;
        const CLOSE: i32 = 200 << 16;
        const ATT: i32 = 1000;
        let l = &self.mo[listener];
        let (sx, sy) = self.org_pos(o);
        let adx = iabs(l.x - sx);
        let ady = iabs(l.y - sy);
        let mut dist = adx + ady - (adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > CLIP {
            return None;
        }
        let mut a = point_to_angle2(l.x, l.y, sx, sy);
        if a > l.angle {
            a -= l.angle;
        } else {
            a += 0xFFFF_FFFF - l.angle;
        }
        let sep = 128 - (fmul(96 << 16, finesine(a >> 19)) >> 16);
        let v = self.snd.sfx_volume;
        let vol = if dist < CLOSE {
            v
        } else if self.gamemap == 8 {
            dist = dist.min(CLIP);
            15 + ((v - 15) * ((CLIP - dist) >> 16)) / ATT
        } else {
            (v * ((CLIP - dist) >> 16)) / ATT
        };
        if vol > 0 { Some((vol, sep)) } else { None }
    }

    /// S_StartSound
    pub fn sound(&mut self, o: Org, id: usize) {
        if id == 0 || id >= SFX.len() {
            crate::fatal(&format!("Bad sfx #: {}", id));
        }
        let listener = self.players[self.consoleplayer].mo;
        let mut vol = self.snd.sfx_volume;
        let sfx = &SFX[id];
        if sfx.link != 0 {
            vol = (vol + sfx.link_volume).min(vol);
            if vol < 1 {
                return;
            }
        }
        let mut sep = 128;
        if o != Org::None && listener != NIL && o != Org::Mo(listener) {
            let Some((v, s)) = self.adjust_sound(listener, o) else { return };
            vol = v;
            sep = s;
            if self.org_pos(o) == (self.mo[listener].x, self.mo[listener].y) {
                sep = 128;
            }
        }
        // pitch perturbation: the result is unused (v1.9 does not shift) but the draw counts
        if id != sfx_itemup && id != sfx_tink {
            self.m_random();
        }
        if !self.snd.enabled {
            return;
        }
        self.snd.stop_origin(o);
        if let Some(c) = self.snd.get_channel(o, id) {
            let res = self.res.clone();
            let handle = self.snd.start_voice(&res, id, vol, sep, self.gametic);
            self.snd.channels[c] = Some(Channel { sfx: id, origin: o, handle });
        }
    }

    /// S_UpdateSounds, once per rendered frame.
    pub fn s_update_sounds(&mut self) {
        if !self.snd.enabled {
            return;
        }
        let listener = self.players[self.consoleplayer].mo;
        for i in 0..NUMCHANNELS {
            let Some(c) = self.snd.channels[i] else { continue };
            if !self.snd.voice_playing(c.handle) {
                self.snd.channels[i] = None;
                continue;
            }
            let mut p = (self.snd.sfx_volume, 128);
            if p.0 < 1 {
                self.snd.stop_channel(i);
                continue;
            }
            if c.origin != Org::None && listener != NIL && c.origin != Org::Mo(listener) {
                match self.adjust_sound(listener, c.origin) {
                    Some(v) => p = v,
                    None => {
                        self.snd.stop_channel(i);
                        continue;
                    }
                }
            }
            let (l, r) = Sound::pan(p.0, p.1);
            for v in self.snd.voices.iter_mut().flatten() {
                if v.handle == c.handle {
                    v.left = l;
                    v.right = r;
                }
            }
        }
    }

    /// S_Start: level music, all sounds stopped.
    pub fn s_start(&mut self) {
        for i in 0..NUMCHANNELS {
            self.snd.stop_channel(i);
        }
        self.snd.mus_paused = false;
        let m = if self.commercial() {
            mus_runnin + self.gamemap as usize - 1
        } else if self.gameepisode < 4 {
            mus_e1m1 + (self.gameepisode as usize - 1) * 9 + self.gamemap as usize - 1
        } else {
            const E4: [usize; 9] = [mus_e3m4, mus_e3m2, mus_e3m3, mus_e1m5, mus_e2m7, mus_e2m4, mus_e2m6, mus_e2m5, mus_e1m9];
            E4[self.gamemap as usize - 1]
        };
        self.change_music(m, true);
    }

    pub fn change_music(&mut self, m: usize, looping: bool) {
        if m == 0 || m >= MUSIC.len() {
            crate::fatal(&format!("Bad music number {}", m));
        }
        if self.snd.mus_playing == m {
            return;
        }
        self.snd.mus_playing = m;
        self.snd.mus_looping = looping;
        self.snd.mus_paused = false;
    }
    pub fn stop_music(&mut self) {
        self.snd.mus_playing = 0;
    }
}
