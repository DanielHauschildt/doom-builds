//! Sound effects: the channel logic of the original (8 channels, priorities, distance and
//! stereo separation) and a software mixer. No SDL2 here; the platform layer pulls samples
//! with `mix`.
//!
//! Variant rule: left and right are worked out as if the listener faced 90 degrees (north),
//! so a sound east of the player comes from the right of the screen.

use crate::game::fixed::*;
use crate::game::{Game, GameState, Info, SoundEvent, SoundOrigin};
use crate::wad::Wad;
use std::sync::Arc;

pub const NUM_CHANNELS: usize = 8;
const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const S_CLOSE_DIST: Fixed = 160 * FRACUNIT;
const S_ATTENUATOR: i32 = (S_CLIPPING_DIST - S_CLOSE_DIST) >> FRACBITS;
const S_STEREO_SWING: Fixed = 96 * FRACUNIT;
const NORM_SEP: i32 = 128;
const NORM_PRIORITY: i32 = 64;

/// One sound's samples (8 bit unsigned) and rate.
#[derive(Clone)]
pub struct SfxData {
    pub rate: u32,
    pub samples: Arc<Vec<u8>>,
}

#[derive(Clone)]
struct Channel {
    /// index into the sfx table; None = free
    sfx: Option<usize>,
    origin: SoundOrigin,
    // mixer state
    data: Option<SfxData>,
    /// position in source samples, 32.32 fixed point
    pos: u64,
    volume: i32,
    sep: i32,
}

impl Default for Channel {
    fn default() -> Self {
        Channel { sfx: None, origin: SoundOrigin::None, data: None, pos: 0, volume: 0, sep: NORM_SEP }
    }
}

impl Channel {
    fn playing(&self) -> bool {
        match &self.data {
            Some(d) => ((self.pos >> 32) as usize) < d.samples.len(),
            None => false,
        }
    }
}

pub struct SoundSystem {
    /// per sfx number: priority, link (sfx, volume offset)
    priority: Vec<i32>,
    link: Vec<Option<(usize, i32)>>,
    data: Vec<Option<SfxData>>,
    channels: Vec<Channel>,
    paused: bool,
    /// 0..127 (setting × 8)
    sfx_volume: i32,
}

/// Reads a DMX sound lump: u16 format 3, u16 rate, u32 length, then the samples with 16 bytes of
/// padding at both ends.
pub fn parse_dmx(d: &[u8]) -> Option<SfxData> {
    if d.len() < 8 || u16::from_le_bytes([d[0], d[1]]) != 3 {
        return None;
    }
    let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
    let len = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    let len = len.min(d.len() - 8);
    if len <= 32 {
        return None;
    }
    let samples = d[8 + 16..8 + len - 16].to_vec();
    Some(SfxData { rate: if rate == 0 { 11025 } else { rate }, samples: Arc::new(samples) })
}

impl SoundSystem {
    pub fn new(wad: &Wad, info: &Info) -> SoundSystem {
        let mut data = Vec::with_capacity(info.sfx.len());
        let mut priority = Vec::new();
        let mut link = Vec::new();
        for s in &info.sfx {
            // a linked sound plays the samples of the sound it links to
            let name = match s.link {
                Some(l) => &info.sfx[l].name,
                None => &s.name,
            };
            let lump = format!("DS{}", name.to_ascii_uppercase());
            data.push(if s.name == "none" { None } else { wad.get(&lump).and_then(parse_dmx) });
            priority.push(s.priority);
            link.push(s.link.map(|l| (l, s.volume)));
        }
        SoundSystem {
            priority,
            link,
            data,
            channels: vec![Channel::default(); NUM_CHANNELS],
            paused: false,
            sfx_volume: 64,
        }
    }

    fn stop_channel(&mut self, c: usize) {
        self.channels[c] = Channel::default();
    }

    /// Stops every sound (start of a level).
    pub fn stop_all(&mut self) {
        for c in 0..self.channels.len() {
            self.stop_channel(c);
        }
    }

    pub fn pause(&mut self, on: bool) {
        self.paused = on;
    }

    /// Number of channels playing (for tests and diagnostics).
    pub fn active_channels(&self) -> usize {
        self.channels.iter().filter(|c| c.sfx.is_some()).count()
    }

    /// The (sfx, origin, volume, sep) of each busy channel.
    pub fn channel_info(&self) -> Vec<(usize, SoundOrigin, i32, i32)> {
        self.channels.iter().filter_map(|c| c.sfx.map(|s| (s, c.origin, c.volume, c.sep))).collect()
    }

    fn origin_pos(game: &Game, o: SoundOrigin) -> Option<(Fixed, Fixed)> {
        match o {
            SoundOrigin::None => None,
            SoundOrigin::Mobj(id) => game.mobjs.get(id as usize).map(|m| (m.x, m.y)),
            SoundOrigin::Sector(s) => game.level.sectors.get(s).map(|s| s.soundorg),
        }
    }

    /// The listener: the body of the console player in a level.
    fn listener(game: &Game) -> Option<(u32, Fixed, Fixed)> {
        if game.gamestate != GameState::Level {
            return None;
        }
        let id = game.players[game.consoleplayer].mo?;
        let m = game.mobjs.get(id as usize)?;
        Some((id, m.x, m.y))
    }

    /// S_AdjustSoundParams, with the listener facing 90 degrees. Returns (audible, vol, sep).
    fn adjust(&self, game: &Game, lx: Fixed, ly: Fixed, sx: Fixed, sy: Fixed) -> (bool, i32, i32) {
        let adx = lx.wrapping_sub(sx).wrapping_abs();
        let ady = ly.wrapping_sub(sy).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if game.gamemap != 8 && dist > S_CLIPPING_DIST {
            return (false, 0, NORM_SEP);
        }
        let listener_angle: Angle = ANG90;
        let mut angle = point_to_angle2(lx, ly, sx, sy);
        if angle > listener_angle {
            angle = angle.wrapping_sub(listener_angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(listener_angle));
        }
        let sep = 128 - (fixed_mul(S_STEREO_SWING, finesine(fine(angle))) >> FRACBITS);
        let vol;
        if dist < S_CLOSE_DIST {
            vol = self.sfx_volume;
        } else if game.gamemap == 8 {
            if dist > S_CLIPPING_DIST {
                dist = S_CLIPPING_DIST;
            }
            vol = 15 + ((self.sfx_volume - 15) * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR;
        } else {
            vol = (self.sfx_volume * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR;
        }
        (vol > 0, vol, sep)
    }

    /// S_StopSound
    fn stop_sound(&mut self, origin: SoundOrigin) {
        for c in 0..self.channels.len() {
            if self.channels[c].sfx.is_some() && self.channels[c].origin == origin {
                self.stop_channel(c);
            }
        }
    }

    /// S_getChannel
    fn get_channel(&mut self, origin: SoundOrigin, sfx: usize) -> Option<usize> {
        let n = self.channels.len();
        let mut cnum = n;
        for c in 0..n {
            if self.channels[c].sfx.is_none() {
                cnum = c;
                break;
            } else if origin != SoundOrigin::None && self.channels[c].origin == origin {
                self.stop_channel(c);
                cnum = c;
                break;
            }
        }
        if cnum == n {
            let pr = self.priority[sfx];
            cnum = (0..n).find(|&c| self.priority[self.channels[c].sfx.unwrap()] >= pr)?;
            self.stop_channel(cnum);
        }
        Some(cnum)
    }

    /// S_StartSound
    fn start_sound(&mut self, game: &mut Game, origin: SoundOrigin, sfx: usize) {
        if sfx == 0 || sfx >= self.data.len() {
            return;
        }
        let mut volume = self.sfx_volume;
        if let Some((_, lvol)) = self.link[sfx] {
            volume += lvol;
            if volume < 1 {
                return;
            }
            if volume > self.sfx_volume {
                volume = self.sfx_volume;
            }
        }
        let _ = NORM_PRIORITY;
        let mut sep = NORM_SEP;
        let listener = Self::listener(game);
        if let (Some((lid, lx, ly)), Some((sx, sy))) = (listener, Self::origin_pos(game, origin)) {
            if origin != SoundOrigin::Mobj(lid) {
                let (audible, v, s) = self.adjust(game, lx, ly, sx, sy);
                volume = v;
                sep = s;
                if sx == lx && sy == ly {
                    sep = NORM_SEP;
                }
                if !audible {
                    return;
                }
            }
        }
        // the original varies the pitch here; the draws of the menu sequence stay, the pitch
        // itself isn't changed (as with the original sound library of v1.9)
        if (crate::game::SFX_SAWUP..=crate::game::SFX_SAWHIT).contains(&sfx) {
            game.rng.m_random();
        } else if sfx != crate::game::SFX_ITEMUP && sfx != crate::game::SFX_TINK {
            game.rng.m_random();
        }
        self.stop_sound(origin);
        let Some(c) = self.get_channel(origin, sfx) else { return };
        let ch = &mut self.channels[c];
        ch.sfx = Some(sfx);
        ch.origin = origin;
        ch.data = self.data[sfx].clone();
        ch.pos = 0;
        ch.volume = volume;
        ch.sep = sep;
    }

    /// Takes the sound events of the game, then S_UpdateSounds: follows moving origins, stops
    /// finished and inaudible sounds. `sfx_volume` is the setting 0..15. Call once per tic.
    pub fn update(&mut self, game: &mut Game, sfx_volume: i32) {
        self.sfx_volume = (sfx_volume.clamp(0, 15)) * 8;
        let events = std::mem::take(&mut game.sounds);
        for ev in events {
            match ev {
                SoundEvent::Start { origin, sfx } => self.start_sound(game, origin, sfx),
                SoundEvent::Stop { origin } => self.stop_sound(origin),
            }
        }
        let listener = Self::listener(game);
        for c in 0..self.channels.len() {
            let Some(sfx) = self.channels[c].sfx else { continue };
            if !self.channels[c].playing() {
                self.stop_channel(c);
                continue;
            }
            let mut volume = self.sfx_volume;
            let mut sep = NORM_SEP;
            if let Some((_, lvol)) = self.link[sfx] {
                volume += lvol;
                if volume < 1 {
                    self.stop_channel(c);
                    continue;
                }
                if volume > self.sfx_volume {
                    volume = self.sfx_volume;
                }
            }
            let origin = self.channels[c].origin;
            if let (Some((lid, lx, ly)), Some((sx, sy))) = (listener, Self::origin_pos(game, origin)) {
                if origin != SoundOrigin::Mobj(lid) {
                    let (audible, v, s) = self.adjust(game, lx, ly, sx, sy);
                    if !audible {
                        self.stop_channel(c);
                        continue;
                    }
                    volume = v;
                    sep = s;
                } else {
                    continue;
                }
            } else {
                continue;
            }
            self.channels[c].volume = volume;
            self.channels[c].sep = sep;
        }
    }

    /// Mixes into interleaved stereo samples at `rate` Hz (adds nothing while paused).
    pub fn mix(&mut self, out: &mut [i16], rate: u32) {
        let frames = out.len() / 2;
        let mut acc = vec![0i32; frames * 2];
        if !self.paused {
            for ch in self.channels.iter_mut() {
                let Some(d) = &ch.data else { continue };
                let s = &d.samples;
                let n = s.len();
                let step = ((d.rate as u64) << 32) / rate.max(1) as u64;
                // gains in 1/16384: volume 0..127, sep 0 (left) .. 254 (right)
                let sep = ch.sep.clamp(0, 254);
                let gl = ch.volume * (254 - sep) * 16384 / (127 * 254) * 2;
                let gr = ch.volume * sep * 16384 / (127 * 254) * 2;
                let mut pos = ch.pos;
                for f in 0..frames {
                    let i = (pos >> 32) as usize;
                    if i >= n {
                        break;
                    }
                    let frac = ((pos >> 16) & 0xffff) as i32;
                    let a = s[i] as i32 - 128;
                    let b = if i + 1 < n { s[i + 1] as i32 - 128 } else { a };
                    let v = (a * (65536 - frac) + b * frac) >> 8; // about ±32767
                    acc[2 * f] += (v * gl) >> 14;
                    acc[2 * f + 1] += (v * gr) >> 14;
                    pos += step;
                }
                ch.pos = pos;
            }
        }
        for (o, a) in out.iter_mut().zip(acc) {
            *o = (a >> 1).clamp(-32768, 32767) as i16;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::*;
    use std::rc::Rc;

    fn setup() -> (Game, SoundSystem) {
        let wad = Rc::new(Wad::load(&format!("{}/spec/iwads/freedoom2.wad", std::env::var("HOME").unwrap())).unwrap());
        let mut g = Game::new(wad.clone(), GameMode::Commercial);
        let tex = g.texnames.clone();
        g.level = Level::load(&wad, "MAP01", &tex).unwrap();
        g.blocklinks = vec![None; (g.level.bmapwidth * g.level.bmapheight) as usize];
        g.gamestate = GameState::Level;
        g.gamemap = 1;
        let s = SoundSystem::new(&wad, &g.info);
        (g, s)
    }

    fn energy(s: &mut SoundSystem) -> (i64, i64) {
        let mut buf = vec![0i16; 2048];
        s.mix(&mut buf, 44100);
        let mut l = 0i64;
        let mut r = 0i64;
        for f in buf.chunks(2) {
            l += (f[0] as i64).abs();
            r += (f[1] as i64).abs();
        }
        (l, r)
    }

    #[test]
    fn positions_and_channels() {
        let (mut g, mut s) = setup();
        let lx = g.level.vertexes[0].x;
        let ly = g.level.vertexes[0].y;
        let pl = g.spawn_mobj(lx, ly, 0, MT_PLAYER);
        g.players[0].mo = Some(pl);
        assert!(s.data[SFX_PISTOL].is_some());
        assert!(s.data[SFX_CHGUN].is_some(), "linked sound has data");

        // east of the listener: louder on the right
        let east = g.spawn_mobj(lx + 300 * FRACUNIT, ly, 0, MT_POSSESSED);
        g.mobj_sound(east, SFX_PISTOL);
        s.update(&mut g, 15);
        let (l, r) = energy(&mut s);
        assert!(r > l * 2, "east is right: l={} r={}", l, r);
        s.stop_all();

        let west = g.spawn_mobj(lx - 300 * FRACUNIT, ly, 0, MT_POSSESSED);
        g.mobj_sound(west, SFX_PISTOL);
        s.update(&mut g, 15);
        let (l, r) = energy(&mut s);
        assert!(l > r * 2, "west is left: l={} r={}", l, r);
        s.stop_all();

        // north: centered
        let north = g.spawn_mobj(lx, ly + 300 * FRACUNIT, 0, MT_POSSESSED);
        g.mobj_sound(north, SFX_PISTOL);
        s.update(&mut g, 15);
        let (l, r) = energy(&mut s);
        assert!((l - r).abs() * 10 < l + r, "north is centered: l={} r={}", l, r);
        let near = l + r;
        s.stop_all();

        // farther is quieter
        let far = g.spawn_mobj(lx, ly + 1000 * FRACUNIT, 0, MT_POSSESSED);
        g.mobj_sound(far, SFX_PISTOL);
        s.update(&mut g, 15);
        let (l, r) = energy(&mut s);
        assert!(l + r < near / 2 && l + r > 0, "far quieter {} {}", l + r, near);
        s.stop_all();

        // beyond 1200 units: nothing
        let gone = g.spawn_mobj(lx, ly + 1300 * FRACUNIT, 0, MT_POSSESSED);
        g.mobj_sound(gone, SFX_PISTOL);
        s.update(&mut g, 15);
        assert_eq!(s.active_channels(), 0);

        // same origin restarts: one channel
        g.mobj_sound(north, SFX_PISTOL);
        g.mobj_sound(north, SFX_SHOTGN);
        s.update(&mut g, 15);
        assert_eq!(s.active_channels(), 1);
        assert_eq!(s.channel_info()[0].0, SFX_SHOTGN);
        s.stop_all();

        // 8 channels; a more important sound replaces one, a less important one is dropped
        let mut ids = Vec::new();
        for i in 0..9 {
            ids.push(g.spawn_mobj(lx + i * 8 * FRACUNIT, ly + 50 * FRACUNIT, 0, MT_POSSESSED));
        }
        for &id in &ids[..8] {
            g.mobj_sound(id, SFX_SAWIDL); // priority 118
        }
        s.update(&mut g, 15);
        assert_eq!(s.active_channels(), 8);
        g.mobj_sound(ids[8], SFX_TELEPT); // priority 32: more important
        s.update(&mut g, 15);
        assert!(s.channel_info().iter().any(|c| c.0 == SFX_TELEPT));
        assert_eq!(s.active_channels(), 8);
        s.stop_all();
        for &id in &ids[..8] {
            g.mobj_sound(id, SFX_TELEPT);
        }
        g.mobj_sound(ids[8], SFX_SAWIDL);
        s.update(&mut g, 15);
        assert!(!s.channel_info().iter().any(|c| c.0 == SFX_SAWIDL));

        // the listener's own sounds and sounds without origin: full volume, centered
        s.stop_all();
        g.mobj_sound(pl, SFX_PISTOL);
        s.update(&mut g, 15);
        let c = s.channel_info()[0];
        assert_eq!((c.2, c.3), (120, 128));

        // moving origin: the separation follows
        s.stop_all();
        g.mobj_sound(north, SFX_SAWIDL);
        s.update(&mut g, 15);
        g.mo_mut(north).x = lx + 300 * FRACUNIT;
        g.mo_mut(north).y = ly;
        s.update(&mut g, 15);
        assert!(s.channel_info()[0].3 > 200);
        // removing the object stops it
        g.sounds.push(SoundEvent::Stop { origin: SoundOrigin::Mobj(north) });
        s.update(&mut g, 15);
        assert_eq!(s.active_channels(), 0);
    }

    #[test]
    fn finished_sounds_free_their_channel() {
        let (mut g, mut s) = setup();
        let p = g.rng.prndindex;
        g.start_sound(SoundOrigin::None, SFX_PISTOL);
        s.update(&mut g, 15);
        assert_eq!(s.active_channels(), 1);
        assert_eq!(g.rng.prndindex, p, "the game's sequence isn't drawn");
        let mut buf = vec![0i16; 2 * 44100];
        s.mix(&mut buf, 44100);
        s.update(&mut g, 15);
        assert_eq!(s.active_channels(), 0);
    }
}
