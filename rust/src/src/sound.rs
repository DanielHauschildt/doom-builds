//! Sound effects (spec chapter 11): game-level channels, S_StartSound with all M_Random
//! calls, S_AdjustSoundParams, and an 8-voice mixer at 11025 Hz (DMX-like lump handling).
//! The channel logic always runs (also headless) so that the M_Random sequence matches.
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

pub const SAMPLERATE: u32 = 11025;
pub const SAMPLES_PER_TIC: usize = 315; // 11025 / 35
const NUMVOICES: usize = 8;
const S_CLIPPING_DIST: i32 = 1200 << 16;
const S_CLOSE_DIST: i32 = 160 << 16;
const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> 16;
const S_STEREO_SWING: i32 = 96 << 16;

#[derive(Clone, Copy)]
pub struct Channel {
    sfx: i32, // 0 = free
    origin: SoundOrigin,
    handle: i32,
}

#[derive(Clone, Copy, Default)]
struct Voice {
    active: bool,
    sfx: i32,
    data_sfx: usize,
    pos: u64, // 16.16 position in samples
    step: u32,
    start: i32,
    handle: i32,
    leftvol: i32,
    rightvol: i32,
}

pub struct SoundState {
    pub sfx_volume: i32, // internal 0..120 (menu value * 8)
    pub pitch_shift: bool,
    channels: Vec<Channel>,
    voices: [Voice; NUMVOICES],
    next_handle: i32,
    cache: Vec<Option<(Vec<u8>, u32)>>, // decoded samples + rate, per sfx (data owner)
    cached: Vec<bool>,
    vol_lookup: Vec<i32>,
    steptable: [u32; 256],
}

impl Default for SoundState {
    fn default() -> Self {
        let mut vol_lookup = vec![0i32; 128 * 256];
        for v in 0..128 {
            for s in 0..256 {
                vol_lookup[(v * 256 + s) as usize] = (v * (s - 128) * 256) / 127;
            }
        }
        let mut steptable = [0u32; 256];
        for (p, st) in steptable.iter_mut().enumerate() {
            *st = (2f64.powf((p as f64 - 128.0) / 64.0) * 65536.0) as u32;
        }
        SoundState {
            sfx_volume: 8 * 8,
            pitch_shift: false,
            channels: vec![Channel { sfx: 0, origin: SoundOrigin::None, handle: 0 }; 3],
            voices: [Voice::default(); NUMVOICES],
            next_handle: 100,
            cache: vec![None; SFXNAMES.len()],
            cached: vec![false; SFXNAMES.len()],
            vol_lookup,
            steptable,
        }
    }
}

impl Game {
    fn origin_xy(&self, o: SoundOrigin) -> (i32, i32) {
        match o {
            SoundOrigin::None => (0, 0),
            SoundOrigin::Mobj(m) => (self.mobjs[m].x, self.mobjs[m].y),
            SoundOrigin::Sector(s) => self.lv.sectors[s].soundorg,
        }
    }

    /// S_AdjustSoundParams: returns (audible, vol, sep).
    fn s_adjust_sound_params(&self, listener: usize, sx: i32, sy: i32) -> (bool, i32, i32) {
        let l = &self.mobjs[listener];
        let adx = l.x.wrapping_sub(sx).wrapping_abs();
        let ady = l.y.wrapping_sub(sy).wrapping_abs();
        let mut approx_dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if self.gamemap != 8 && approx_dist > S_CLIPPING_DIST {
            return (false, 0, 128);
        }
        let mut angle = point_to_angle2(l.x, l.y, sx, sy);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(l.angle));
        }
        angle >>= 19;
        let sep = 128 - (fixed_mul(S_STEREO_SWING, FINESINE[angle as usize]) >> 16);
        let v = self.snd.sfx_volume;
        let vol = if approx_dist < S_CLOSE_DIST {
            v
        } else if self.gamemap == 8 {
            if approx_dist > S_CLIPPING_DIST {
                approx_dist = S_CLIPPING_DIST;
            }
            15 + ((v - 15) * ((S_CLIPPING_DIST - approx_dist) >> 16)) / S_ATTENUATOR
        } else {
            // Reference behaviour (CHANGELOG #15): the distance term is not truncated to whole
            // map units before the multiply.
            ((((v as i64) * ((S_CLIPPING_DIST - approx_dist) as i64)) >> 16) / S_ATTENUATOR as i64) as i32
        };
        (vol > 0, vol, sep)
    }

    /// S_Start: stop all channels at level load (music is not played).
    pub fn s_start(&mut self) {
        for c in 0..self.snd.channels.len() {
            self.s_stop_channel(c);
        }
    }

    /// S_StartSound / S_StartSoundAtVolume.
    pub fn s_start_sound(&mut self, origin: SoundOrigin, sfx_id: i32) {
        if sfx_id < 1 || sfx_id as usize >= SFXNAMES.len() {
            return;
        }
        let sfx = sfx_id as usize;
        if std::env::var("SNDDBG").map(|v| v.parse::<i32>().unwrap_or(-1) == self.gametic).unwrap_or(false) {
            let lm = self.players[self.consoleplayer].mo;
            eprintln!("SND tic={} sfx={} origin={:?} listener={:?} xy={:?} lxy={:?}", self.gametic, SFXNAMES[sfx_id as usize], origin, lm, self.origin_xy(origin), lm.map(|m| (self.mobjs[m].x, self.mobjs[m].y)));
        }
        let mut volume = self.snd.sfx_volume;
        let mut pitch;
        if SFXLINK[sfx] >= 0 {
            pitch = SFXLINKPITCH[sfx];
            volume += SFXLINKVOL[sfx];
            if volume < 1 {
                return;
            }
            if volume > self.snd.sfx_volume {
                volume = self.snd.sfx_volume;
            }
        } else {
            pitch = 128;
        }
        let listener = self.players[self.consoleplayer].mo;
        let mut sep = 128;
        if let Some(lm) = listener {
            if origin != SoundOrigin::None && origin != SoundOrigin::Mobj(lm) {
                let (sx, sy) = self.origin_xy(origin);
                let (rc, v, s) = self.s_adjust_sound_params(lm, sx, sy);
                volume = v;
                sep = s;
                if sx == self.mobjs[lm].x && sy == self.mobjs[lm].y {
                    sep = 128;
                }
                if !rc {
                    return;
                }
            }
        }
        if (sfx_sawup..=sfx_sawhit).contains(&sfx_id) {
            pitch += 8 - (self.m_random() & 15);
            pitch = pitch.clamp(0, 255);
        } else if sfx_id != sfx_itemup && sfx_id != sfx_tink {
            pitch += 16 - (self.m_random() & 31);
            pitch = pitch.clamp(0, 255);
        }
        self.s_stop_sound(origin);
        let Some(cnum) = self.s_get_channel(origin, sfx_id) else { return };
        let h = self.i_start_sound(sfx_id, volume, sep, pitch);
        self.snd.channels[cnum].handle = h;
    }

    /// S_StopSound: stop the first channel playing from `origin`.
    pub fn s_stop_sound(&mut self, origin: SoundOrigin) {
        for c in 0..self.snd.channels.len() {
            if self.snd.channels[c].sfx != 0 && self.snd.channels[c].origin == origin {
                self.s_stop_channel(c);
                break;
            }
        }
    }

    fn s_get_channel(&mut self, origin: SoundOrigin, sfx: i32) -> Option<usize> {
        let n = self.snd.channels.len();
        let mut cnum = 0;
        while cnum < n {
            if self.snd.channels[cnum].sfx == 0 {
                break;
            } else if origin != SoundOrigin::None && self.snd.channels[cnum].origin == origin {
                self.s_stop_channel(cnum);
                break;
            }
            cnum += 1;
        }
        if cnum == n {
            cnum = 0;
            while cnum < n {
                if SFXPRIORITY[self.snd.channels[cnum].sfx as usize] >= SFXPRIORITY[sfx as usize] {
                    break;
                }
                cnum += 1;
            }
            if cnum == n {
                return None;
            }
            self.s_stop_channel(cnum);
        }
        self.snd.channels[cnum].sfx = sfx;
        self.snd.channels[cnum].origin = origin;
        Some(cnum)
    }

    fn s_stop_channel(&mut self, c: usize) {
        if self.snd.channels[c].sfx != 0 {
            let h = self.snd.channels[c].handle;
            for v in self.snd.voices.iter_mut() {
                if v.active && v.handle == h {
                    v.active = false;
                }
            }
            self.snd.channels[c].sfx = 0;
        }
    }

    fn voice_playing(&self, h: i32) -> Option<usize> {
        self.snd.voices.iter().position(|v| v.active && v.handle == h)
    }

    /// S_UpdateSounds (once per frame).
    pub fn s_update_sounds(&mut self) {
        let listener = self.players[self.consoleplayer].mo;
        for c in 0..self.snd.channels.len() {
            let ch = self.snd.channels[c];
            if ch.sfx == 0 {
                continue;
            }
            let Some(vi) = self.voice_playing(ch.handle) else {
                self.s_stop_channel(c);
                continue;
            };
            let sfx = ch.sfx as usize;
            let mut volume = self.snd.sfx_volume;
            let mut pitch = 128;
            if SFXLINK[sfx] >= 0 {
                pitch = SFXLINKPITCH[sfx];
                volume += SFXLINKVOL[sfx];
                if volume < 1 {
                    self.s_stop_channel(c);
                    continue;
                } else if volume > self.snd.sfx_volume {
                    volume = self.snd.sfx_volume;
                }
            }
            if let Some(lm) = listener {
                if ch.origin != SoundOrigin::None && ch.origin != SoundOrigin::Mobj(lm) {
                    let (sx, sy) = self.origin_xy(ch.origin);
                    let (rc, v, sep) = self.s_adjust_sound_params(lm, sx, sy);
                    if !rc {
                        self.s_stop_channel(c);
                    } else {
                        self.set_voice_params(vi, v, sep, pitch);
                    }
                }
            }
            let _ = volume;
        }
    }

    fn sfx_data(&mut self, sfx: usize) -> usize {
        let ds = if SFXLINK[sfx] >= 0 { SFXLINK[sfx] as usize } else { sfx };
        if !self.snd.cached[ds] {
            self.snd.cached[ds] = true;
            let name = format!("DS{}", SFXNAMES[ds]);
            if let Some(l) = self.wad.check_num(&name) {
                let d = self.wad.data(l);
                if d.len() >= 8 {
                    let fmt = u16::from_le_bytes([d[0], d[1]]);
                    let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
                    let count = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
                    if fmt == 3 && count <= d.len() - 8 && count > 48 {
                        self.snd.cache[ds] = Some((d[8 + 16..8 + count - 16].to_vec(), rate.max(1)));
                    }
                }
            }
        }
        ds
    }

    fn set_voice_params(&mut self, vi: usize, vol: i32, sep: i32, pitch: i32) {
        let s = sep + 1;
        let left = vol - ((vol * s * s) >> 16);
        let right = vol - ((vol * (s - 257) * (s - 257)) >> 16);
        let ds = self.snd.voices[vi].data_sfx;
        let rate = self.snd.cache[ds].as_ref().map(|c| c.1).unwrap_or(SAMPLERATE);
        let mut step = ((rate as u64) << 16) / SAMPLERATE as u64;
        if self.snd.pitch_shift {
            step = (step * self.snd.steptable[pitch.clamp(0, 255) as usize] as u64) >> 16;
        }
        let v = &mut self.snd.voices[vi];
        v.leftvol = left.clamp(0, 127);
        v.rightvol = right.clamp(0, 127);
        v.step = step as u32;
    }

    /// I_StartSound -> addsfx. Returns the handle.
    fn i_start_sound(&mut self, sfx_id: i32, vol: i32, sep: i32, pitch: i32) -> i32 {
        if [sfx_sawup, sfx_sawidl, sfx_sawful, sfx_sawhit, sfx_stnmov, sfx_pistol].contains(&sfx_id) {
            if let Some(v) = self.snd.voices.iter_mut().find(|v| v.active && v.sfx == sfx_id) {
                v.active = false;
            }
        }
        let mut oldest = self.gametic;
        let mut oldestnum = 0;
        let mut i = 0;
        while i < NUMVOICES && self.snd.voices[i].active {
            if self.snd.voices[i].start < oldest {
                oldestnum = i;
                oldest = self.snd.voices[i].start;
            }
            i += 1;
        }
        let slot = if i == NUMVOICES { oldestnum } else { i };
        let ds = self.sfx_data(sfx_id as usize);
        let h = self.snd.next_handle;
        self.snd.next_handle = if h >= 65535 { 100 } else { h + 1 };
        self.snd.voices[slot] = Voice {
            active: self.snd.cache[ds].is_some(),
            sfx: sfx_id,
            data_sfx: ds,
            pos: 0,
            step: 0,
            start: self.gametic,
            handle: h,
            leftvol: 0,
            rightvol: 0,
        };
        self.set_voice_params(slot, vol, sep, pitch);
        h
    }

    /// Mix `n` stereo frames (advances voices). With `out`, appends interleaved s16 L/R.
    pub fn s_mix(&mut self, n: usize, mut out: Option<&mut Vec<i16>>) {
        let snd = &mut self.snd;
        let mut acc = vec![(0i32, 0i32); if out.is_some() { n } else { 0 }];
        for v in snd.voices.iter_mut() {
            if !v.active {
                continue;
            }
            let Some((data, _)) = snd.cache[v.data_sfx].as_ref() else {
                v.active = false;
                continue;
            };
            let len = data.len() as u64;
            if out.is_some() {
                let lv = v.leftvol as usize * 256;
                let rv = v.rightvol as usize * 256;
                for a in acc.iter_mut() {
                    let idx = v.pos >> 16;
                    if idx >= len {
                        break;
                    }
                    let s = data[idx as usize] as usize;
                    a.0 += snd.vol_lookup[lv + s];
                    a.1 += snd.vol_lookup[rv + s];
                    v.pos += v.step as u64;
                }
            } else {
                v.pos += v.step as u64 * n as u64;
            }
            if (v.pos >> 16) >= len {
                v.active = false;
            }
        }
        if let Some(o) = out.as_mut() {
            for (l, r) in acc {
                o.push(l.clamp(-32768, 32767) as i16);
                o.push(r.clamp(-32768, 32767) as i16);
            }
        }
    }
}

/// Minimal WAV writer (s16 stereo).
pub struct WavWriter {
    f: std::io::BufWriter<std::fs::File>,
    frames: u32,
}

impl WavWriter {
    pub fn create(path: &str) -> std::io::Result<WavWriter> {
        use std::io::Write;
        let mut f = std::io::BufWriter::new(std::fs::File::create(path)?);
        f.write_all(&[0u8; 44])?;
        Ok(WavWriter { f, frames: 0 })
    }
    pub fn write(&mut self, s: &[i16]) {
        use std::io::Write;
        let mut b = Vec::with_capacity(s.len() * 2);
        for x in s {
            b.extend_from_slice(&x.to_le_bytes());
        }
        self.f.write_all(&b).unwrap();
        self.frames += (s.len() / 2) as u32;
    }
    pub fn finish(mut self) {
        use std::io::{Seek, SeekFrom, Write};
        let data = self.frames * 4;
        let mut h = Vec::new();
        h.extend_from_slice(b"RIFF");
        h.extend_from_slice(&(36 + data).to_le_bytes());
        h.extend_from_slice(b"WAVEfmt ");
        h.extend_from_slice(&16u32.to_le_bytes());
        h.extend_from_slice(&1u16.to_le_bytes());
        h.extend_from_slice(&2u16.to_le_bytes());
        h.extend_from_slice(&SAMPLERATE.to_le_bytes());
        h.extend_from_slice(&(SAMPLERATE * 4).to_le_bytes());
        h.extend_from_slice(&4u16.to_le_bytes());
        h.extend_from_slice(&16u16.to_le_bytes());
        h.extend_from_slice(b"data");
        h.extend_from_slice(&data.to_le_bytes());
        self.f.flush().unwrap();
        let f = self.f.get_mut();
        f.seek(SeekFrom::Start(0)).unwrap();
        f.write_all(&h).unwrap();
    }
}
