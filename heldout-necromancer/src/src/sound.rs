//! Game-level sound channels and the software mixer (spec ch11).
use crate::game::*;
use crate::math::*;
use crate::tables::*;
use crate::wad::{rd16, rd32};

pub const RATE: usize = 11025;
const S_CLIPPING_DIST: i32 = 1200 << 16;
const S_CLOSE_DIST: i32 = 200 << 16;
const S_ATTENUATOR: i32 = 1000;

#[derive(Clone, Copy)]
struct Channel {
    sfx: usize,
    org: Org,
    handle: u32,
}

struct Voice {
    handle: u32,
    sfx: usize,
    start: i32,
    lump: usize,
    /// byte positions in the lump: next sample, end
    pos: usize,
    end: usize,
    step: u32,
    frac: u32,
    left: i32,
    right: i32,
}

#[derive(Default)]
pub struct Sound {
    channels: Vec<Option<Channel>>,
    voices: [Option<Voice>; 8],
    nexthandle: u32,
    pub music: usize,
    pub music_looping: bool,
    /// bumped whenever the music changes, for the window's player
    pub music_serial: u32,
    pub music_paused: bool,
}

/// Pan law of §11.5.2: (left, right) volumes
fn pan(vol: i32, sep: i32) -> (i32, i32) {
    let s = sep + 1;
    let r = s - 257;
    ((vol - ((vol * s * s) >> 16)).clamp(0, 127), (vol - ((vol * r * r) >> 16)).clamp(0, 127))
}

impl Sound {
    fn stop_voice(&mut self, handle: u32) {
        for v in &mut self.voices {
            if v.as_ref().is_some_and(|v| v.handle == handle) {
                *v = None;
            }
        }
    }
    fn stop_channel(&mut self, c: usize) {
        if let Some(ch) = self.channels[c].take() {
            self.stop_voice(ch.handle);
        }
    }
    fn stop_origin(&mut self, o: Org) {
        if let Some(c) = self.channels.iter().position(|c| c.is_some_and(|c| c.org == o)) {
            self.stop_channel(c);
        }
    }
    /// S_getChannel
    fn get_channel(&mut self, o: Org, sfx: usize) -> Option<usize> {
        let mut c = self
            .channels
            .iter()
            .position(|c| c.is_none_or(|c| o != Org::Null && c.org == o));
        if c.is_none() {
            c = self.channels.iter().position(|c| c.is_some_and(|c| SFX[c.sfx].1 >= SFX[sfx].1));
        }
        self.stop_channel(c?);
        c
    }
}

impl Game {
    /// Internal sound volume: menu value x 8.
    fn sfx_vol(&self) -> i32 {
        self.opts.sfx_volume * 8
    }

    fn org_pos(&self, o: Org) -> (i32, i32) {
        match o {
            Org::Mobj(m) => (self.mo[m].x, self.mo[m].y),
            Org::Sector(s) => self.lv.sectors[s].soundorg,
            Org::Null | Org::Button(_) => (0, 0),
        }
    }

    /// S_AdjustSoundParams: (volume, separation) or None when inaudible
    fn adjust_sound(&self, o: Org) -> Option<(i32, i32)> {
        let l = &self.mo[self.players[self.consoleplayer].mo];
        let (x, y) = self.org_pos(o);
        let (adx, ady) = (iabs(l.x - x), iabs(l.y - y));
        let mut dist = adx + ady - (adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > S_CLIPPING_DIST {
            return None;
        }
        let a = point_to_angle(l.x, l.y, x, y);
        let a = if a > l.angle { a - l.angle } else { a + (u32::MAX - l.angle) };
        let sep = 128 - (fmul(96 << 16, sin(fine(a))) >> 16);
        let v = self.sfx_vol();
        let vol = if dist < S_CLOSE_DIST {
            v
        } else if self.gamemap == 8 {
            dist = dist.min(S_CLIPPING_DIST);
            15 + (v - 15) * ((S_CLIPPING_DIST - dist) >> 16) / S_ATTENUATOR
        } else {
            v * ((S_CLIPPING_DIST - dist) >> 16) / S_ATTENUATOR
        };
        (vol > 0).then_some((vol, sep))
    }

    /// S_StartSound. Every audible start consumes one M_Random (except itemup and tink).
    pub fn s_start(&mut self, o: Org, sfx: usize) {
        if self.opts.nodraw {
            return;
        }
        if sfx == 0 {
            panic!("Bad sfx #: {sfx}");
        }
        let listener = self.players[self.consoleplayer].mo;
        let (mut vol, mut sep) = (self.sfx_vol(), 128);
        if o != Org::Null && o != Org::Mobj(listener) && listener != NIL {
            let Some(p) = self.adjust_sound(o) else { return };
            (vol, sep) = p;
            if self.org_pos(o) == (self.mo[listener].x, self.mo[listener].y) {
                sep = 128;
            }
        }
        // v1.9 does not shift the pitch, but the random numbers are drawn
        if sfx != sfx_itemup && sfx != sfx_tink {
            self.m_random();
        }
        self.snd.stop_origin(o);
        let Some(c) = self.snd.get_channel(o, sfx) else { return };
        self.snd.nexthandle += 1;
        let handle = self.snd.nexthandle;
        self.snd.channels[c] = Some(Channel { sfx, org: o, handle });
        self.start_voice(sfx, vol, sep, handle);
    }

    fn start_voice(&mut self, sfx: usize, vol: i32, sep: i32, handle: u32) {
        let data_sfx = if sfx == sfx_chgun { sfx_pistol } else { sfx };
        let Some(lump) = self.wad.check(&format!("DS{}", SFX[data_sfx].0)) else { return };
        let d = self.wad.data(lump);
        if d.len() < 8 || rd16(d, 0) != 3 {
            return;
        }
        let count = rd32(d, 4) as u32 as usize;
        if count > d.len() - 8 || count <= 48 {
            return;
        }
        let rate = rd16(d, 2) as u16 as u64;
        let s = &mut self.snd;
        if matches!(sfx, sfx_sawup | sfx_sawidl | sfx_sawful | sfx_sawhit | sfx_stnmov | sfx_pistol) {
            if let Some(v) = s.voices.iter_mut().find(|v| v.as_ref().is_some_and(|v| v.sfx == sfx)) {
                *v = None;
            }
        }
        let slot = s.voices.iter().position(|v| v.is_none()).unwrap_or_else(|| {
            (0..8).min_by_key(|&i| s.voices[i].as_ref().map_or(0, |v| v.start)).unwrap_or(0)
        });
        let (left, right) = pan(vol, sep);
        s.voices[slot] = Some(Voice {
            handle,
            sfx,
            start: self.gametic,
            lump,
            pos: 8 + 16,
            end: 8 + count - 16,
            step: ((rate << 16) / RATE as u64) as u32,
            frac: 0,
            left,
            right,
        });
    }

    pub fn s_stop(&mut self, o: Org) {
        self.snd.stop_origin(o);
    }

    /// S_UpdateSounds: re-pans playing sounds, frees finished channels.
    pub fn s_update(&mut self) {
        let listener = self.players[self.consoleplayer].mo;
        for c in 0..self.snd.channels.len() {
            let Some(ch) = self.snd.channels[c] else { continue };
            let Some(v) = self.snd.voices.iter().position(|v| v.as_ref().is_some_and(|v| v.handle == ch.handle))
            else {
                self.snd.channels[c] = None;
                continue;
            };
            let (mut vol, mut sep) = (self.sfx_vol(), 128);
            if ch.org != Org::Null && ch.org != Org::Mobj(listener) && listener != NIL {
                match self.adjust_sound(ch.org) {
                    Some(p) => (vol, sep) = p,
                    None => {
                        self.snd.stop_channel(c);
                        continue;
                    }
                }
            }
            let (l, r) = pan(vol, sep);
            if let Some(v) = &mut self.snd.voices[v] {
                v.left = l;
                v.right = r;
            }
        }
    }

    /// Mixes `n` stereo sample frames and appends them to `out` as interleaved s16.
    pub fn s_mix(&mut self, n: usize, out: &mut Vec<i16>) {
        let mut acc = vec![(0i32, 0i32); n];
        for slot in &mut self.snd.voices {
            let Some(v) = slot else { continue };
            let d = self.wad.data(v.lump);
            for a in &mut acc {
                if v.pos >= v.end {
                    break;
                }
                let s = (d[v.pos] as i32 - 128) * 256;
                a.0 += v.left * s / 127;
                a.1 += v.right * s / 127;
                v.frac += v.step;
                v.pos += (v.frac >> 16) as usize;
                v.frac &= 0xFFFF;
            }
            if v.pos >= v.end {
                *slot = None;
            }
        }
        out.extend(acc.iter().flat_map(|&(l, r)| [l.clamp(-32768, 32767) as i16, r.clamp(-32768, 32767) as i16]));
    }

    /// S_Start: silences everything and picks the level music.
    pub fn s_level_start(&mut self) {
        self.snd.channels.resize(self.opts.channels, None);
        for c in 0..self.snd.channels.len() {
            self.snd.stop_channel(c);
        }
        self.snd.music_paused = false;
        const E4: [usize; 9] =
            [mus_e3m4, mus_e3m2, mus_e3m3, mus_e1m5, mus_e2m7, mus_e2m4, mus_e2m6, mus_e2m5, mus_e1m9];
        let (e, m) = (self.gameepisode as usize, self.gamemap as usize);
        let n = if self.commercial() {
            mus_runnin + m - 1
        } else if e < 4 {
            mus_e1m1 + (e - 1) * 9 + m - 1
        } else {
            E4[m - 1]
        };
        self.s_change_music(n, true);
    }

    pub fn s_change_music(&mut self, m: usize, looping: bool) {
        if m == 0 || m >= MUSIC.len() {
            panic!("Bad music number {m}");
        }
        if self.snd.music != m {
            self.snd.music = m;
            self.snd.music_looping = looping;
            self.snd.music_serial += 1;
            self.snd.music_paused = false;
        }
    }
    pub fn s_pause_sound(&mut self) {
        self.snd.music_paused = true;
    }
    pub fn s_resume_sound(&mut self) {
        self.snd.music_paused = false;
    }
}
