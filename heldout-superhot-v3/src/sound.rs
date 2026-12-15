//! Sound logic and mixer (spec/11).
use crate::game::Game;
use crate::math::*;
use crate::tables::*;
use crate::types::*;
use crate::wad::*;
use std::rc::Rc;

const CLIPPING_DIST: i32 = 1200 << 16;
const CLOSE_DIST: i32 = 200 << 16;
const ATTENUATOR: i32 = 1000;
pub const RATE: u32 = 11025;
const NUM_VOICES: usize = 8;

#[derive(Clone, Copy)]
struct Channel {
    sfx: usize, // 0 = free
    origin: Origin,
    handle: u32,
}

#[derive(Clone)]
struct Sample {
    pcm: Rc<Vec<u8>>,
    step: u32,
}

struct Voice {
    id: usize,
    handle: u32,
    start: i32,
    left: i32,
    right: i32,
    pos: usize,
    frac: u32,
    data: Sample,
}

pub struct Snd {
    channels: Vec<Channel>,
    /// internal scale 0..120 (menu value * 8)
    pub sfx_volume: i32,
    /// false when headless: channels are then never occupied by playing voices
    pub enabled: bool,
    voices: [Option<Voice>; NUM_VOICES],
    samples: Vec<Option<Option<Sample>>>,
    next_handle: u32,
    pub music: usize,
}

impl Snd {
    pub fn new(channels: usize) -> Snd {
        Snd {
            channels: vec![Channel { sfx: 0, origin: Origin::None, handle: 0 }; channels],
            sfx_volume: 64,
            enabled: false,
            voices: Default::default(),
            samples: vec![None; SFX.len()],
            next_handle: 100,
            music: 0,
        }
    }

    fn voice(&mut self, handle: u32) -> Option<&mut Option<Voice>> {
        self.voices.iter_mut().find(|v| v.as_ref().is_some_and(|v| v.handle == handle))
    }

    fn stop_channel(&mut self, c: usize) {
        if self.channels[c].sfx != 0 {
            let h = self.channels[c].handle;
            if let Some(v) = self.voice(h) {
                *v = None;
            }
            self.channels[c].sfx = 0;
        }
    }

    fn stop_origin(&mut self, o: Origin) {
        if let Some(c) = self.channels.iter().position(|c| c.sfx != 0 && c.origin == o) {
            self.stop_channel(c);
        }
    }

    fn get_channel(&mut self, o: Origin, sfx: usize) -> Option<usize> {
        let mut found = None;
        for c in 0..self.channels.len() {
            if self.channels[c].sfx == 0 {
                found = Some(c);
                break;
            } else if o != Origin::None && self.channels[c].origin == o {
                self.stop_channel(c);
                found = Some(c);
                break;
            }
        }
        if found.is_none() {
            found = self.channels.iter().position(|c| SFX[c.sfx].priority >= SFX[sfx].priority);
            if let Some(c) = found {
                self.stop_channel(c);
            }
        }
        if let Some(c) = found {
            self.channels[c].sfx = sfx;
            self.channels[c].origin = o;
        }
        found
    }

    fn sample(&mut self, wad: &Wad, id: usize) -> Option<Sample> {
        if self.samples[id].is_none() {
            let src = if SFX[id].link != 0 { SFX[id].link } else { id };
            self.samples[id] = Some(wad.check(&format!("DS{}", SFX[src].name)).and_then(|l| load_dmx(wad.data(l))));
        }
        self.samples[id].clone().flatten()
    }

    fn start_voice(&mut self, wad: &Wad, id: usize, vol: i32, sep: i32, gametic: i32) -> u32 {
        self.next_handle = if self.next_handle >= 65535 { 100 } else { self.next_handle + 1 };
        let handle = self.next_handle;
        let Some(data) = self.sample(wad, id) else { return handle };
        if matches!(id, sfx_sawup | sfx_sawidl | sfx_sawful | sfx_sawhit | sfx_stnmov | sfx_pistol) {
            if let Some(v) = self.voices.iter_mut().find(|v| v.as_ref().is_some_and(|v| v.id == id)) {
                *v = None;
            }
        }
        let slot = self.voices.iter().position(|v| v.is_none()).unwrap_or_else(|| {
            let mut best = 0;
            for i in 1..NUM_VOICES {
                if self.voices[i].as_ref().unwrap().start < self.voices[best].as_ref().unwrap().start {
                    best = i;
                }
            }
            best
        });
        let (left, right) = pan(vol, sep);
        self.voices[slot] = Some(Voice { id, handle, start: gametic, left, right, pos: 0, frac: 0, data });
        handle
    }

    /// Mixes `frames` stereo sample frames.
    pub fn mix(&mut self, frames: usize) -> Vec<i16> {
        let mut acc = vec![0i32; frames * 2];
        for slot in &mut self.voices {
            let Some(v) = slot else { continue };
            for f in acc.chunks_exact_mut(2) {
                let Some(&s) = v.data.pcm.get(v.pos) else { break };
                let s = (s as i32 - 128) * 256;
                f[0] += v.left * s / 127;
                f[1] += v.right * s / 127;
                v.frac += v.data.step;
                v.pos += (v.frac >> 16) as usize;
                v.frac &= 0xFFFF;
            }
            if v.pos >= v.data.pcm.len() {
                *slot = None;
            }
        }
        acc.iter().map(|&s| s.clamp(-32768, 32767) as i16).collect()
    }
}

fn pan(vol: i32, sep: i32) -> (i32, i32) {
    let s = sep + 1;
    let l = vol - ((vol * s * s) >> 16);
    let r = vol - ((vol * (s - 257) * (s - 257)) >> 16);
    (l.clamp(0, 127), r.clamp(0, 127))
}

/// DMX lump: header, 16 padding bytes at each end (spec/11 11.5.1)
fn load_dmx(d: &[u8]) -> Option<Sample> {
    if d.len() < 8 || u16le(d, 0) != 3 {
        return None;
    }
    let count = i32le(d, 4) as u32 as usize;
    if count > d.len() - 8 || count <= 48 {
        return None;
    }
    let step = (((u16le(d, 2) as u64) << 16) / RATE as u64) as u32;
    Some(Sample { pcm: Rc::new(d[24..8 + count - 16].to_vec()), step })
}

impl Game {
    fn origin_pos(&self, o: Origin) -> (i32, i32) {
        match o {
            Origin::Mobj(m) => (self.mo[m].x, self.mo[m].y),
            Origin::Sector(s) => self.sectors[s].soundorg,
            Origin::Zero(_) | Origin::None => (0, 0),
        }
    }

    /// S_AdjustSoundParams: (volume, separation) or None when inaudible
    fn s_adjust(&self, listener: usize, o: Origin) -> Option<(i32, i32)> {
        let l = &self.mo[listener];
        let (sx, sy) = self.origin_pos(o);
        let adx = iabs(l.x - sx);
        let ady = iabs(l.y - sy);
        let mut dist = adx + ady - (adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > CLIPPING_DIST {
            return None;
        }
        let mut angle = point_to_angle2(l.x, l.y, sx, sy);
        angle = if angle > l.angle { angle - l.angle } else { angle.wrapping_add(0xFFFF_FFFFu32 - l.angle) };
        let sep = 128 - (fixed_mul(96 << 16, finesine((angle >> 19) as usize)) >> 16);
        let sv = self.snd.sfx_volume;
        let vol = if dist < CLOSE_DIST {
            sv
        } else if self.gamemap == 8 {
            dist = dist.min(CLIPPING_DIST);
            15 + ((sv - 15) * ((CLIPPING_DIST - dist) >> 16)) / ATTENUATOR
        } else {
            (sv * ((CLIPPING_DIST - dist) >> 16)) / ATTENUATOR
        };
        (vol > 0).then_some((vol, sep))
    }

    pub fn s_start(&mut self, o: Origin, id: usize) {
        if id == 0 {
            return;
        }
        let mut vol = self.snd.sfx_volume;
        let mut sep = 128;
        if SFX[id].link != 0 {
            vol += SFX[id].link_volume;
            if vol < 1 {
                return;
            }
            vol = vol.min(self.snd.sfx_volume);
        }
        let listener = self.players[self.consoleplayer].mo;
        if o != Origin::None && o != Origin::Mobj(listener) && listener != NIL {
            let Some((v, s)) = self.s_adjust(listener, o) else { return };
            vol = v;
            sep = s;
            if self.origin_pos(o) == (self.mo[listener].x, self.mo[listener].y) {
                sep = 128;
            }
        }
        // the pitch is never used (DOS 1.9), but its random number is drawn
        if id != sfx_itemup && id != sfx_tink {
            self.m_random();
        }
        self.snd.stop_origin(o);
        let Some(c) = self.snd.get_channel(o, id) else { return };
        self.snd.channels[c].handle =
            if self.snd.enabled { self.snd.start_voice(&self.wad, id, vol, sep, self.gametic) } else { 0 };
    }

    pub fn s_stop(&mut self, o: Origin) {
        self.snd.stop_origin(o);
    }

    /// S_Start: level music, silence all channels
    pub fn s_start_level(&mut self) {
        for c in 0..self.snd.channels.len() {
            self.snd.stop_channel(c);
        }
        let m = self.gamemap as usize;
        let mnum = if self.mode == GameMode::Commercial {
            mus_runnin + m - 1
        } else if self.gameepisode < 4 {
            mus_e1m1 + (self.gameepisode as usize - 1) * 9 + m - 1
        } else {
            let e = |ep: usize, map: usize| mus_e1m1 + (ep - 1) * 9 + map - 1;
            [e(3, 4), e(3, 2), e(3, 3), e(1, 5), e(2, 7), e(2, 4), e(2, 6), e(2, 5), e(1, 9)][m - 1]
        };
        self.s_change_music(mnum);
    }

    /// Music is tracked but not synthesized.
    pub fn s_change_music(&mut self, m: usize) {
        if m == 0 || m >= MUSIC.len() {
            panic!("Bad music number {m}");
        }
        self.snd.music = m;
    }

    /// S_UpdateSounds, once per displayed frame
    pub fn s_update_sounds(&mut self) {
        let listener = self.players[self.consoleplayer].mo;
        for i in 0..self.snd.channels.len() {
            let c = self.snd.channels[i];
            if c.sfx == 0 {
                continue;
            }
            if self.snd.voice(c.handle).is_none() {
                self.snd.channels[i].sfx = 0;
                continue;
            }
            if c.origin != Origin::None && c.origin != Origin::Mobj(listener) && listener != NIL {
                match self.s_adjust(listener, c.origin) {
                    None => self.snd.stop_channel(i),
                    Some((vol, sep)) => {
                        if let Some(Some(v)) = self.snd.voice(c.handle) {
                            (v.left, v.right) = pan(vol, sep);
                        }
                    }
                }
            }
        }
    }
}
