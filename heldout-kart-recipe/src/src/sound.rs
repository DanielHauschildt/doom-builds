//! Chapter 11: which sounds play on which channel, their volume and direction, and mixing. No SDL here.
use crate::data::SOUNDS;
use crate::fixed::*;
use crate::game::*;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
struct Chan {
    sfx: usize,
    origin: Origin,
    pos: f64,
    step: f64,
    left: i32,
    right: i32,
    data: Arc<Vec<u8>>,
    x: Fixed,
    y: Fixed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Origin {
    Nowhere,
    Listener,
    Mobj(MobjId),
    Sector(usize),
    Switch(usize),
}

pub struct SoundSystem {
    chans: Vec<Option<Chan>>,
    cache: HashMap<usize, Arc<Vec<u8>>>,
    rates: HashMap<usize, u32>,
    pub sfx_volume: i32,
    pub enabled: bool,
    pub out_rate: u32,
    pub music: Option<usize>,
    pub music_paused: bool,
}

impl SoundSystem {
    pub fn new(channels: usize) -> SoundSystem {
        SoundSystem {
            chans: vec![None; channels],
            cache: HashMap::new(),
            rates: HashMap::new(),
            sfx_volume: 64,
            enabled: true,
            out_rate: 44100,
            music: None,
            music_paused: false,
        }
    }

    fn listener(g: &Game) -> Option<(MobjId, Fixed, Fixed, Angle)> {
        if g.gamestate != GameState::Level {
            return None;
        }
        let mo = g.players[g.consoleplayer].mo?;
        let m = g.mobjs.get(mo as usize)?;
        Some((mo, m.x, m.y, m.angle))
    }

    /// §2.2 and §2.3: volume and direction for a source at (x, y). None: not audible.
    fn adjust(g: &Game, vol: i32, lx: Fixed, ly: Fixed, la: Angle, x: Fixed, y: Fixed) -> Option<(i32, i32)> {
        let adx = (lx.wrapping_sub(x)).wrapping_abs();
        let ady = (ly.wrapping_sub(y)).wrapping_abs();
        let approx = adx.wrapping_add(ady).wrapping_sub((adx.min(ady)) >> 1);
        let map8 = g.gamemap == 8;
        if !map8 && approx > 1200 * FRACUNIT {
            return None;
        }
        let mut angle = point_to_angle2(lx, ly, x, y);
        if angle > la {
            angle = angle.wrapping_sub(la);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(la));
        }
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine((angle >> 19) as usize)) >> 16);
        let v = if approx < 200 * FRACUNIT {
            vol
        } else if map8 {
            let d = approx.min(1200 * FRACUNIT);
            15 + ((vol - 15) * ((1200 * FRACUNIT - d) >> 16)) / 1000
        } else {
            (vol * ((1200 * FRACUNIT - approx) >> 16)) / 1000
        };
        if v > 0 { Some((v, sep)) } else { None }
    }

    fn lump(&mut self, g: &Game, sfx: usize) -> Option<Arc<Vec<u8>>> {
        let info = &SOUNDS[sfx];
        let real = if info.link != 0 { info.link } else { sfx };
        if let Some(d) = self.cache.get(&real) {
            return Some(d.clone());
        }
        let name = format!("DS{}", SOUNDS[real].name.to_ascii_uppercase());
        let raw = g.wad.get(&name)?;
        let ok = raw.len() >= 8 && u16::from_le_bytes([raw[0], raw[1]]) == 3;
        let c = if raw.len() >= 8 { u32::from_le_bytes([raw[4], raw[5], raw[6], raw[7]]) as usize } else { 0 };
        let data = if ok && c <= raw.len() - 8 && c > 48 { raw[8 + 16..8 + c - 16].to_vec() } else { Vec::new() };
        let rate = if raw.len() >= 4 { u16::from_le_bytes([raw[2], raw[3]]) as u32 } else { 11025 };
        let d = Arc::new(data);
        self.cache.insert(real, d.clone());
        self.rates.insert(real, rate.max(1));
        Some(d)
    }

    /// §3: starting a sound.
    pub fn start(&mut self, g: &mut Game, origin: SoundOrigin, sfx: usize, x: Fixed, y: Fixed) {
        if sfx < 1 || sfx > 109 {
            crate::fatal(&format!("Bad sfx #: {}", sfx));
        }
        if sfx >= SOUNDS.len() {
            return;
        }
        let info = SOUNDS[sfx];
        let mut vol = self.sfx_volume;
        if info.link != 0 {
            vol += info.volume;
            if vol < 1 {
                return;
            }
            vol = vol.min(self.sfx_volume);
        }
        let listener = Self::listener(g);
        let origin = match origin {
            SoundOrigin::None => Origin::Nowhere,
            SoundOrigin::Mobj(id) if listener.map(|l| l.0) == Some(id) => Origin::Listener,
            SoundOrigin::Mobj(id) => Origin::Mobj(id),
            SoundOrigin::Sector(s) => Origin::Sector(s),
            SoundOrigin::Switch(s) => Origin::Switch(s),
        };
        let mut sep = 128;
        if origin != Origin::Nowhere && origin != Origin::Listener {
            match listener {
                Some((_, lx, ly, la)) => match Self::adjust(g, self.sfx_volume, lx, ly, la, x, y) {
                    Some((v, s)) => {
                        vol = v;
                        sep = if x == lx && y == ly { 128 } else { s };
                    }
                    None => return,
                },
                None => {}
            }
        }
        if sfx != 32 && sfx != 87 {
            g.rng.m_random();
        }
        // stop the sound of the same source on the lowest channel
        if let Some(i) = self.chans.iter().position(|c| c.as_ref().map(|c| c.origin == origin).unwrap_or(false)) {
            self.chans[i] = None;
        }
        let slot = match self.chans.iter().position(|c| c.is_none()) {
            Some(i) => i,
            None => match self.chans.iter().position(|c| c.as_ref().map(|c| SOUNDS[c.sfx].priority >= info.priority).unwrap_or(false)) {
                Some(i) => i,
                None => return,
            },
        };
        if !self.enabled {
            self.chans[slot] = Some(Chan { sfx, origin, pos: 0.0, step: 1.0, left: 0, right: 0, data: Arc::new(Vec::new()), x, y });
            return;
        }
        let data = match self.lump(g, sfx) {
            Some(d) => d,
            None => crate::fatal(&format!("W_GetNumForName: DS{} not found!", SOUNDS[sfx].name.to_ascii_uppercase())),
        };
        let real = if info.link != 0 { info.link } else { sfx };
        let rate = *self.rates.get(&real).unwrap_or(&11025);
        let (left, right) = Self::lr(vol, sep);
        self.chans[slot] = Some(Chan { sfx, origin, pos: 0.0, step: rate as f64 / self.out_rate as f64, left, right, data, x, y });
    }

    fn lr(v: i32, d: i32) -> (i32, i32) {
        let v = v.clamp(0, 127);
        ((254 - d) * v / 127, d * v / 127)
    }

    /// Handles the sound events of the game (and of the menu).
    pub fn process(&mut self, g: &mut Game, ui_sounds: &mut Vec<usize>) {
        let events = std::mem::take(&mut g.sounds);
        for e in events {
            match e {
                SoundEvent::Start { origin, sfx, x, y } => self.start(g, origin, sfx, x, y),
                SoundEvent::StopOrigin(o) => {
                    let o = match o {
                        SoundOrigin::Mobj(id) => Origin::Mobj(id),
                        SoundOrigin::Sector(s) => Origin::Sector(s),
                        SoundOrigin::Switch(s) => Origin::Switch(s),
                        SoundOrigin::None => Origin::Nowhere,
                    };
                    for c in self.chans.iter_mut() {
                        if c.as_ref().map(|c| c.origin == o || (o == Origin::Mobj(u32::MAX))).unwrap_or(false) {
                            *c = None;
                        }
                    }
                    // the listener's own body
                    if let SoundOrigin::Mobj(id) = e_origin(&e) {
                        if g.players[g.consoleplayer].mo == Some(id) {
                            for c in self.chans.iter_mut() {
                                if c.as_ref().map(|c| c.origin == Origin::Listener).unwrap_or(false) {
                                    *c = None;
                                }
                            }
                        }
                    }
                }
                SoundEvent::StopAll => {
                    for c in self.chans.iter_mut() {
                        *c = None;
                    }
                }
                SoundEvent::Music { num, .. } => {
                    if num < 1 || num > 67 {
                        crate::fatal(&format!("Bad music number {}", num));
                    }
                    self.music = Some(num);
                    self.music_paused = false;
                }
                SoundEvent::PauseMusic(p) => self.music_paused = p,
            }
        }
        for s in ui_sounds.drain(..) {
            self.start(g, SoundOrigin::None, s, 0, 0);
        }
    }

    /// §4: once per picture.
    pub fn update(&mut self, g: &Game) {
        let listener = Self::listener(g);
        for i in 0..self.chans.len() {
            let Some(c) = &self.chans[i] else { continue };
            if c.pos as usize >= c.data.len() {
                self.chans[i] = None;
                continue;
            }
            let (x, y) = match c.origin {
                Origin::Nowhere | Origin::Listener => continue,
                Origin::Mobj(id) => g.mobjs.get(id as usize).map(|m| (m.x, m.y)).unwrap_or((c.x, c.y)),
                Origin::Sector(s) => g.level.sectors.get(s).map(|s| (s.soundorg_x, s.soundorg_y)).unwrap_or((c.x, c.y)),
                Origin::Switch(_) => (c.x, c.y),
            };
            if let Some((_, lx, ly, la)) = listener {
                match Self::adjust(g, self.sfx_volume, lx, ly, la, x, y) {
                    Some((v, s)) => {
                        let (l, r) = Self::lr(v, s);
                        let c = self.chans[i].as_mut().unwrap();
                        c.left = l;
                        c.right = r;
                    }
                    None => self.chans[i] = None,
                }
            }
        }
    }

    /// Mixes `n` stereo frames of sound effects.
    pub fn mix(&mut self, out: &mut Vec<i16>, n: usize) {
        let start = out.len();
        out.resize(start + n * 2, 0);
        let mut acc = vec![0i32; n * 2];
        for c in self.chans.iter_mut().take(16).flatten() {
            for k in 0..n {
                let i = c.pos as usize;
                if i >= c.data.len() {
                    break;
                }
                let s = c.data[i] as i32 - 128;
                acc[k * 2] += s * c.left * 256 / 255 / 2;
                acc[k * 2 + 1] += s * c.right * 256 / 255 / 2;
                c.pos += c.step;
            }
        }
        for (o, a) in out[start..].iter_mut().zip(acc) {
            *o = a.clamp(-32768, 32767) as i16;
        }
    }
}

fn e_origin(e: &SoundEvent) -> SoundOrigin {
    match e {
        SoundEvent::StopOrigin(o) => *o,
        _ => SoundOrigin::None,
    }
}
