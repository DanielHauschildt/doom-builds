// Sound (s_sound.c + a DMX-like mixer), spec ch11
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use std::rc::Rc;

const S_CLIPPING_DIST: i32 = 1200 * FRACUNIT;
const S_CLOSE_DIST: i32 = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> FRACBITS;
const S_STEREO_SWING: i32 = 96 * FRACUNIT;
const NUM_VOICES: usize = 8;
pub const SAMPLERATE: u32 = 11025;

#[derive(Clone, Copy, Debug)]
pub struct Channel { pub sfx: i32, pub origin: SoundOrigin, pub handle: i32 }

#[derive(Clone, Debug, Default)]
pub struct Voice {
    pub active: bool,
    pub sfx: i32,
    pub data: Option<Rc<Vec<u8>>>,
    pub pos: u64,   // 16.16 position in samples
    pub step: u64,
    pub leftvol: i32,
    pub rightvol: i32,
    pub start: i32,
    pub handle: i32,
}

#[derive(Clone, Debug)]
pub struct SoundState {
    pub mus_playing: i32,
    pub mus_paused: bool,
    pub sfx_volume: i32,
    pub channels: Vec<Channel>,
    pub voices: Vec<Voice>,
    pub next_handle: i32,
    pub cache: Vec<Option<Option<(Rc<Vec<u8>>, u32)>>>,
    pub enabled: bool,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            mus_playing: 0, mus_paused: false, sfx_volume: 8 * 8,
            channels: vec![Channel { sfx: 0, origin: SoundOrigin::None, handle: 0 }; 3],
            voices: vec![Voice::default(); NUM_VOICES], next_handle: 100,
            cache: vec![None; NUMSFX], enabled: true,
        }
    }
}

impl Game {
    fn origin_pos(&self, o: SoundOrigin) -> Option<(Fixed, Fixed)> {
        match o {
            SoundOrigin::None => None,
            SoundOrigin::Mobj(m) => Some((self.mobjs[m].x, self.mobjs[m].y)),
            SoundOrigin::Sector(s) => Some(self.sectors[s].soundorg),
            SoundOrigin::Button(i) => Some((if i + 1 < self.buttonlist.len() { self.buttonlist[i + 1].btimer } else { 0 }, 0)),
        }
    }

    fn listener(&self) -> Option<usize> { self.players[self.consoleplayer].mo }

    /// S_AdjustSoundParams → (audible, vol, sep)
    fn adjust_sound_params(&self, lis: usize, src: (Fixed, Fixed)) -> (bool, i32, i32) {
        let l = &self.mobjs[lis];
        let adx = l.x.wrapping_sub(src.0).wrapping_abs();
        let ady = l.y.wrapping_sub(src.1).wrapping_abs();
        let mut approx = adx.wrapping_add(ady).wrapping_sub((if adx < ady { adx } else { ady }) >> 1);
        if self.gamemap != 8 && approx > S_CLIPPING_DIST { return (false, 0, 0); }
        let mut angle = point_to_angle2(l.x, l.y, src.0, src.1);
        if angle > l.angle { angle = angle.wrapping_sub(l.angle); }
        else { angle = angle.wrapping_add(0xFFFFFFFFu32.wrapping_sub(l.angle)); }
        angle >>= ANGLETOFINESHIFT;
        let sep = 128 - (fixed_mul(S_STEREO_SWING, finesine(angle as usize)) >> FRACBITS);
        let v = self.sound.sfx_volume;
        let vol = if approx < S_CLOSE_DIST { v }
            else if self.gamemap == 8 {
                if approx > S_CLIPPING_DIST { approx = S_CLIPPING_DIST; }
                15 + ((v - 15) * ((S_CLIPPING_DIST - approx) >> FRACBITS)) / S_ATTENUATOR
            } else {
                (v * ((S_CLIPPING_DIST - approx) >> FRACBITS)) / S_ATTENUATOR
            };
        (vol > 0, vol, sep)
    }

    pub fn s_start(&mut self) {
        for c in 0..self.sound.channels.len() { self.s_stop_channel(c); }
        self.sound.mus_paused = false;
        let mnum = if self.gamemode == GameMode::Commercial { mus_runnin + self.gamemap - 1 }
            else if self.gameepisode < 4 { mus_e1m1 + (self.gameepisode - 1) * 9 + self.gamemap - 1 }
            else {
                const SPMUS: [i32; 9] = [mus_e3m4, mus_e3m2, mus_e3m3, mus_e1m5, mus_e2m7, mus_e2m4, mus_e2m6, mus_e2m5, mus_e1m9];
                SPMUS[(self.gamemap - 1).clamp(0, 8) as usize]
            };
        self.s_change_music(mnum, true);
    }

    pub fn s_start_sound(&mut self, origin: SoundOrigin, sfx_id: i32) {
        let vol = self.sound.sfx_volume;
        self.s_start_sound_at_volume(origin, sfx_id, vol);
    }

    pub fn s_start_sound_at_volume(&mut self, origin: SoundOrigin, sfx_id: i32, mut volume: i32) {
        if sfx_id < 1 || sfx_id > NUMSFX as i32 { crate::fatal(&format!("Bad sfx #: {}", sfx_id)); }
        let sfx = SFXINFO[sfx_id as usize];
        let mut sep = 128;
        if sfx.link > 0 {
            volume += sfx.volume;
            if volume < 1 { return; }
            if volume > self.sound.sfx_volume { volume = self.sound.sfx_volume; }
        }
        let listener = self.listener();
        let is_listener = matches!((origin, listener), (SoundOrigin::Mobj(m), Some(l)) if m == l);
        if origin != SoundOrigin::None && !is_listener {
            let pos = self.origin_pos(origin).unwrap();
            let (rc, v, s) = match listener { Some(l) => self.adjust_sound_params(l, pos), None => (false, 0, 128) };
            volume = v; sep = s;
            if let Some(l) = listener {
                if pos.0 == self.mobjs[l].x && pos.1 == self.mobjs[l].y { sep = 128; }
            }
            if !rc { return; }
        }
        // pitch perturbation: consume M_Random exactly as the original (pitch itself is ignored, as DMX)
        if (sfx_sawup..=sfx_sawhit).contains(&sfx_id) {
            self.m_random();
        } else if sfx_id != sfx_itemup && sfx_id != sfx_tink {
            self.m_random();
        }
        self.s_stop_sound(origin);
        let cnum = match self.s_get_channel(origin, sfx_id) { Some(c) => c, None => return };
        let handle = self.i_start_sound(sfx_id, volume, sep);
        self.sound.channels[cnum].handle = handle;
    }

    pub fn s_stop_sound(&mut self, origin: SoundOrigin) {
        for c in 0..self.sound.channels.len() {
            if self.sound.channels[c].sfx != 0 && self.sound.channels[c].origin == origin {
                self.s_stop_channel(c);
                break;
            }
        }
    }

    fn s_stop_channel(&mut self, c: usize) {
        if self.sound.channels[c].sfx != 0 {
            let h = self.sound.channels[c].handle;
            for v in self.sound.voices.iter_mut() { if v.active && v.handle == h { v.active = false; } }
            self.sound.channels[c].sfx = 0;
        }
    }

    fn s_get_channel(&mut self, origin: SoundOrigin, sfx_id: i32) -> Option<usize> {
        let n = self.sound.channels.len();
        let mut cnum = 0;
        while cnum < n {
            if self.sound.channels[cnum].sfx == 0 { break; }
            else if origin != SoundOrigin::None && self.sound.channels[cnum].origin == origin {
                self.s_stop_channel(cnum);
                break;
            }
            cnum += 1;
        }
        if cnum == n {
            let pri = SFXINFO[sfx_id as usize].priority;
            cnum = 0;
            while cnum < n {
                if SFXINFO[self.sound.channels[cnum].sfx as usize].priority >= pri { break; }
                cnum += 1;
            }
            if cnum == n { return None; }
            self.s_stop_channel(cnum);
        }
        self.sound.channels[cnum].sfx = sfx_id;
        self.sound.channels[cnum].origin = origin;
        Some(cnum)
    }

    fn sfx_data(&mut self, sfx_id: i32) -> Option<(Rc<Vec<u8>>, u32)> {
        if let Some(c) = &self.sound.cache[sfx_id as usize] { return c.clone(); }
        let info = SFXINFO[sfx_id as usize];
        let src = if info.link > 0 { SFXINFO[info.link as usize].name } else { info.name };
        let n = self.wad.check_num(&format!("DS{}", src));
        let r = if n < 0 { None } else {
            let d = self.wad.lump(n as usize);
            if d.len() < 8 { None } else {
                let fmt = u16::from_le_bytes([d[0], d[1]]);
                let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
                let count = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
                if fmt != 3 || count > d.len() - 8 || count <= 48 { None }
                else { Some((Rc::new(d[8 + 16..8 + count - 16].to_vec()), if rate == 0 { 11025 } else { rate })) }
            }
        };
        self.sound.cache[sfx_id as usize] = Some(r.clone());
        r
    }

    fn i_start_sound(&mut self, sfx_id: i32, vol: i32, sep: i32) -> i32 {
        let handle = self.sound.next_handle;
        self.sound.next_handle += 1;
        if self.sound.next_handle > 65535 { self.sound.next_handle = 100; }
        let data = self.sfx_data(sfx_id);
        let gt = self.gametic;
        let s = &mut self.sound;
        if [sfx_sawup, sfx_sawidl, sfx_sawful, sfx_sawhit, sfx_stnmov, sfx_pistol].contains(&sfx_id) {
            for v in s.voices.iter_mut() { if v.active && v.sfx == sfx_id { v.active = false; break; } }
        }
        let mut oldest = gt;
        let mut oldestnum = 0;
        let mut i = 0;
        while i < NUM_VOICES && s.voices[i].active {
            if s.voices[i].start < oldest { oldestnum = i; oldest = s.voices[i].start; }
            i += 1;
        }
        let slot = if i == NUM_VOICES { oldestnum } else { i };
        let (d, rate) = match data { Some(x) => x, None => { s.voices[slot].active = false; return handle; } };
        let (l, r) = pan(vol, sep);
        s.voices[slot] = Voice {
            active: true, sfx: sfx_id, data: Some(d), pos: 0,
            step: ((rate as u64) << 16) / SAMPLERATE as u64,
            leftvol: l, rightvol: r, start: gt, handle,
        };
        handle
    }

    fn sound_is_playing(&self, h: i32) -> Option<usize> {
        self.sound.voices.iter().position(|v| v.active && v.handle == h)
    }

    /// S_UpdateSounds: once per displayed frame
    pub fn s_update_sounds(&mut self) {
        let listener = self.listener();
        for c in 0..self.sound.channels.len() {
            let ch = self.sound.channels[c];
            if ch.sfx == 0 { continue; }
            match self.sound_is_playing(ch.handle) {
                Some(vi) => {
                    let mut volume = self.sound.sfx_volume;
                    let sfx = SFXINFO[ch.sfx as usize];
                    let mut sep = 128;
                    if sfx.link > 0 {
                        volume += sfx.volume;
                        if volume < 1 { self.s_stop_channel(c); continue; }
                        if volume > self.sound.sfx_volume { volume = self.sound.sfx_volume; }
                    }
                    let is_listener = matches!((ch.origin, listener), (SoundOrigin::Mobj(m), Some(l)) if m == l);
                    if ch.origin != SoundOrigin::None && !is_listener {
                        if let SoundOrigin::Mobj(m) = ch.origin { if self.mobjs[m].removed { self.s_stop_channel(c); continue; } }
                        let pos = self.origin_pos(ch.origin).unwrap();
                        let (rc, v, s) = match listener { Some(l) => self.adjust_sound_params(l, pos), None => (false, 0, 128) };
                        volume = v; sep = s;
                        if !rc { self.s_stop_channel(c); continue; }
                        let (l, r) = pan(volume, sep);
                        self.sound.voices[vi].leftvol = l;
                        self.sound.voices[vi].rightvol = r;
                    }
                    let _ = sep;
                }
                None => self.s_stop_channel(c),
            }
        }
    }

    /// Mix `frames` stereo sample frames into out (interleaved L,R).
    pub fn mix_audio(&mut self, frames: usize, out: &mut Vec<i16>) {
        let mut acc = vec![(0i32, 0i32); frames];
        for v in self.sound.voices.iter_mut() {
            if !v.active { continue; }
            let d = v.data.as_ref().unwrap().clone();
            for a in acc.iter_mut() {
                let idx = (v.pos >> 16) as usize;
                if idx >= d.len() { v.active = false; break; }
                let s = d[idx] as i32 - 128;
                a.0 += (v.leftvol * s * 256) / 127;
                a.1 += (v.rightvol * s * 256) / 127;
                v.pos += v.step;
            }
            if (v.pos >> 16) as usize >= d.len() { v.active = false; }
        }
        for (l, r) in acc {
            out.push(l.clamp(-32768, 32767) as i16);
            out.push(r.clamp(-32768, 32767) as i16);
        }
    }

    pub fn s_change_music(&mut self, m: i32, _looping: bool) {
        if m <= 0 || m >= NUMMUSIC as i32 { crate::fatal(&format!("Bad music number {}", m)); }
        if self.sound.mus_playing == m { return; }
        self.sound.mus_playing = m;
    }
    pub fn s_start_music(&mut self, m: i32) { self.s_change_music(m, false); }
}

fn pan(vol: i32, sep: i32) -> (i32, i32) {
    let s = sep + 1;
    let l = vol - ((vol * s * s) >> 16);
    let r = vol - ((vol * (s - 257) * (s - 257)) >> 16);
    (l.clamp(0, 127), r.clamp(0, 127))
}
