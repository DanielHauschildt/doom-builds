// s_sound.c: channel logic (including the M_Random pitch calls) and a simple software mixer
use crate::defs::*;
use crate::game::Game;
use crate::info::*;
use crate::maputl::aprox_distance;
use crate::tables::*;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SoundOrg {
    #[default]
    None,
    Mobj(MobjId),
    Sector(usize),
}

const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> FRACBITS;
const S_STEREO_SWING: Fixed = 96 * FRACUNIT;
const NORM_PITCH: i32 = 128;
const NORM_SEP: i32 = 128;
const NUMCHANNELS: usize = 8;

#[derive(Clone, Copy, Default)]
pub struct Channel {
    pub sfx: Option<usize>,
    pub origin: SoundOrg,
}

#[derive(Clone)]
pub struct Voice {
    pub data: Arc<Vec<u8>>,
    pub pos: u64,  // 16.16 position
    pub step: u64,
    pub left: i32,
    pub right: i32,
    pub active: bool,
}

#[derive(Default)]
pub struct Mixer {
    pub voices: Vec<Option<Voice>>,
    pub out_rate: u32,
}

impl Mixer {
    pub fn mix(&mut self, out: &mut [i16]) {
        for s in out.iter_mut() { *s = 0; }
        let frames = out.len() / 2;
        for v in self.voices.iter_mut() {
            let Some(voice) = v else { continue };
            for f in 0..frames {
                let idx = (voice.pos >> 16) as usize;
                if idx >= voice.data.len() {
                    voice.active = false;
                    break;
                }
                let smp = (voice.data[idx] as i32 - 128) * 64;
                out[f * 2] = (out[f * 2] as i32 + smp * voice.left / 127).clamp(-32768, 32767) as i16;
                out[f * 2 + 1] = (out[f * 2 + 1] as i32 + smp * voice.right / 127).clamp(-32768, 32767) as i16;
                voice.pos += voice.step;
            }
            if !voice.active { *v = None; }
        }
    }
}

pub struct SoundState {
    pub channels: [Channel; NUMCHANNELS],
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub mixer: Option<Arc<Mutex<Mixer>>>,
    pub cache: Vec<Option<(Arc<Vec<u8>>, u32)>>,
    pub paused: bool,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState { channels: [Channel::default(); NUMCHANNELS], sfx_volume: 8, music_volume: 8, mixer: None, cache: vec![None; NUMSFX], paused: false }
    }
}

impl Game {
    fn org_pos(&self, org: SoundOrg) -> Option<(Fixed, Fixed)> {
        match org {
            SoundOrg::None => None,
            SoundOrg::Mobj(m) => Some((self.mobjs[m].x, self.mobjs[m].y)),
            SoundOrg::Sector(s) => self.lv.sectors.get(s).map(|s| (s.soundorg_x, s.soundorg_y)),
        }
    }

    fn listener(&self) -> Option<MobjId> {
        self.players[self.consoleplayer].mo.filter(|&m| m < self.mobjs.len())
    }

    /// S_AdjustSoundParams; returns (audible, vol, sep)
    fn adjust_sound_params(&self, listener: MobjId, sx: Fixed, sy: Fixed) -> (bool, i32, i32) {
        let l = &self.mobjs[listener];
        let adx = (l.x.wrapping_sub(sx)).wrapping_abs();
        let ady = (l.y.wrapping_sub(sy)).wrapping_abs();
        let mut approx_dist = adx.wrapping_add(ady).wrapping_sub((if adx < ady { adx } else { ady }) >> 1);
        if self.gamemap != 8 && approx_dist > S_CLIPPING_DIST {
            return (false, 0, 0);
        }
        let mut angle = point_to_angle2(l.x, l.y, sx, sy);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(l.angle));
        }
        let a = (angle >> ANGLETOFINESHIFT) as usize;
        let sep = 128 - (fixed_mul(S_STEREO_SWING, finesine(a)) >> FRACBITS);
        let vol;
        let sv = self.snd.sfx_volume;
        if approx_dist < S_CLOSE_DIST {
            vol = sv;
        } else if self.gamemap == 8 {
            if approx_dist > S_CLIPPING_DIST { approx_dist = S_CLIPPING_DIST; }
            vol = 15 + ((sv - 15) * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS)) / S_ATTENUATOR;
        } else {
            vol = (sv * ((S_CLIPPING_DIST - approx_dist) >> FRACBITS)) / S_ATTENUATOR;
        }
        (vol > 0, vol, sep)
    }

    pub fn s_start_sound(&mut self, origin: Option<MobjId>, sfx: usize) {
        let org = match origin { Some(m) => SoundOrg::Mobj(m), None => SoundOrg::None };
        self.s_start_sound_org(org, sfx);
    }
    pub fn s_start_sound_sec(&mut self, sec: usize, sfx: usize) {
        self.s_start_sound_org(SoundOrg::Sector(sec), sfx);
    }

    pub fn s_start_sound_org(&mut self, org: SoundOrg, sfx_id: usize) {
        if sfx_id < 1 || sfx_id >= NUMSFX {
            return;
        }
        let info = SFXINFO[sfx_id];
        let mut volume = self.snd.sfx_volume;
        let mut pitch;
        let priority;
        if info.link.is_some() {
            pitch = info.pitch;
            priority = info.priority;
            volume += info.volume;
            if volume < 1 { return; }
            if volume > self.snd.sfx_volume { volume = self.snd.sfx_volume; }
        } else {
            pitch = NORM_PITCH;
            priority = 64;
        }
        let _ = priority;
        let mut sep = NORM_SEP;
        let listener = self.listener();
        let is_listener = matches!((org, listener), (SoundOrg::Mobj(m), Some(l)) if m == l);
        if org != SoundOrg::None && !is_listener {
            if let (Some(l), Some((sx, sy))) = (listener, self.org_pos(org)) {
                let (audible, v, s) = self.adjust_sound_params(l, sx, sy);
                volume = v;
                sep = s;
                if sx == self.mobjs[l].x && sy == self.mobjs[l].y {
                    sep = NORM_SEP;
                }
                if !audible { return; }
            }
        }
        if (SFX_SAWUP..=SFX_SAWHIT).contains(&sfx_id) {
            pitch += 8 - (self.m_random() & 15);
        } else if sfx_id != SFX_ITEMUP && sfx_id != SFX_TINK {
            pitch += 16 - (self.m_random() & 31);
        }
        pitch = pitch.clamp(0, 255);
        self.s_stop_sound_org(org);
        // S_getChannel
        let mut cnum = NUMCHANNELS;
        for i in 0..NUMCHANNELS {
            if self.snd.channels[i].sfx.is_none() {
                cnum = i;
                break;
            } else if org != SoundOrg::None && self.snd.channels[i].origin == org {
                self.s_stop_channel(i);
                cnum = i;
                break;
            }
        }
        if cnum == NUMCHANNELS {
            for i in 0..NUMCHANNELS {
                let p = self.snd.channels[i].sfx.map(|s| SFXINFO[s].priority).unwrap_or(0);
                if p >= info.priority {
                    cnum = i;
                    break;
                }
            }
            if cnum == NUMCHANNELS { return; }
            self.s_stop_channel(cnum);
        }
        self.snd.channels[cnum] = Channel { sfx: Some(sfx_id), origin: org };
        self.i_start_sound(cnum, info.link.unwrap_or(sfx_id), volume, sep, pitch);
    }

    fn s_stop_channel(&mut self, c: usize) {
        self.snd.channels[c].sfx = None;
        if let Some(m) = &self.snd.mixer {
            let mut m = m.lock().unwrap();
            if c < m.voices.len() { m.voices[c] = None; }
        }
    }

    fn s_stop_sound_org(&mut self, org: SoundOrg) {
        for i in 0..NUMCHANNELS {
            if self.snd.channels[i].sfx.is_some() && self.snd.channels[i].origin == org {
                self.s_stop_channel(i);
                break;
            }
        }
    }
    pub fn s_stop_sound(&mut self, mo: MobjId) { self.s_stop_sound_org(SoundOrg::Mobj(mo)); }

    pub fn s_start(&mut self) {
        for i in 0..NUMCHANNELS {
            if self.snd.channels[i].sfx.is_some() { self.s_stop_channel(i); }
        }
        self.snd.paused = false;
    }
    pub fn s_pause_sound(&mut self) { self.snd.paused = true; }
    pub fn s_resume_sound(&mut self) { self.snd.paused = false; }
    pub fn s_start_music(&mut self, _name: &str) {}

    pub fn s_update_sounds(&mut self) {
        let listener = self.listener();
        for c in 0..NUMCHANNELS {
            let ch = self.snd.channels[c];
            let Some(sfx) = ch.sfx else { continue };
            let playing = match &self.snd.mixer {
                Some(m) => m.lock().unwrap().voices.get(c).map(|v| v.is_some()).unwrap_or(false),
                None => false,
            };
            if !playing {
                self.snd.channels[c].sfx = None;
                continue;
            }
            let _ = sfx;
            if ch.origin != SoundOrg::None {
                let is_listener = matches!((ch.origin, listener), (SoundOrg::Mobj(m), Some(l)) if m == l);
                if !is_listener {
                    if let (Some(l), Some((sx, sy))) = (listener, self.org_pos(ch.origin)) {
                        let (aud, vol, sep) = self.adjust_sound_params(l, sx, sy);
                        if !aud {
                            self.s_stop_channel(c);
                        } else if let Some(m) = &self.snd.mixer {
                            let mut m = m.lock().unwrap();
                            if let Some(Some(v)) = m.voices.get_mut(c) {
                                let (lv, rv) = stereo(vol, sep);
                                v.left = lv;
                                v.right = rv;
                            }
                        }
                    }
                }
            }
        }
    }

    fn sfx_data(&mut self, sfx: usize) -> Option<(Arc<Vec<u8>>, u32)> {
        if let Some(d) = &self.snd.cache[sfx] {
            return Some(d.clone());
        }
        let name = format!("DS{}", SFXINFO[sfx].name.to_ascii_uppercase());
        let lump = self.wad.try_lump(&name)?;
        if lump.len() < 8 { return None; }
        let rate = u16::from_le_bytes([lump[2], lump[3]]) as u32;
        let n = u32::from_le_bytes([lump[4], lump[5], lump[6], lump[7]]) as usize;
        let end = (8 + n).min(lump.len());
        // skip the 16 padding bytes on each side if present
        let data = if end > 8 + 32 { lump[8 + 16..end - 16].to_vec() } else { lump[8..end].to_vec() };
        let d = (Arc::new(data), rate.max(1));
        self.snd.cache[sfx] = Some(d.clone());
        Some(d)
    }

    fn i_start_sound(&mut self, cnum: usize, sfx: usize, vol: i32, sep: i32, pitch: i32) {
        let Some(mixer) = self.snd.mixer.clone() else { return };
        let Some((data, rate)) = self.sfx_data(sfx) else { return };
        let mut m = mixer.lock().unwrap();
        let out_rate = m.out_rate.max(1);
        let _ = pitch; // v1.9 does not apply pitch shifting
        let step = ((rate as u64) << 16) / out_rate as u64;
        let (l, r) = stereo(vol, sep);
        if m.voices.len() < NUMCHANNELS { m.voices.resize(NUMCHANNELS, None); }
        m.voices[cnum] = Some(Voice { data, pos: 0, step, left: l, right: r, active: true });
    }
}

fn stereo(vol: i32, sep: i32) -> (i32, i32) {
    // vol 0..15, sep 0..255 (128 = centre); 'sep' increases towards the left in vanilla terms
    let v = vol.clamp(0, 15) * 127 / 15;
    let s = sep.clamp(1, 255);
    let left = v * (256 - s) / 128;
    let right = v * s / 128;
    let _ = aprox_distance;
    (right.min(127), left.min(127))
}
