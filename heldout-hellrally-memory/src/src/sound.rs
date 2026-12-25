//! Sound effects through SDL2 audio (the window side).
use crate::game::{Game, SoundEvent, SoundOrigin};
use crate::tables::*;
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use std::sync::{Arc, Mutex};

const RATE: i32 = 44100;
const CHANNELS: usize = 8;

#[derive(Clone)]
struct Chan {
    sfx: u16,
    pos: f64,
    step: f64,
    vol_l: f32,
    vol_r: f32,
    origin: SoundOrigin,
    priority: i32,
    x: Fixed,
    y: Fixed,
    full: bool,
}

pub struct Mixer {
    samples: Vec<Option<Arc<(Vec<f32>, i32)>>>,
    chans: Vec<Option<Chan>>,
}

struct Cb(Arc<Mutex<Mixer>>);

impl AudioCallback for Cb {
    type Channel = f32;
    fn callback(&mut self, out: &mut [f32]) {
        for v in out.iter_mut() {
            *v = 0.0;
        }
        let mut m = self.0.lock().unwrap();
        let Mixer { samples, chans } = &mut *m;
        for slot in chans.iter_mut() {
            let Some(c) = slot else { continue };
            let Some(Some(s)) = samples.get(c.sfx as usize) else {
                *slot = None;
                continue;
            };
            let data = &s.0;
            let mut ended = false;
            for frame in out.chunks_mut(2) {
                let i = c.pos as usize;
                if i >= data.len() {
                    ended = true;
                    break;
                }
                let v = data[i];
                frame[0] += v * c.vol_l;
                frame[1] += v * c.vol_r;
                c.pos += c.step;
            }
            if ended {
                *slot = None;
            }
        }
        for v in out.iter_mut() {
            *v = v.clamp(-1.0, 1.0);
        }
    }
}

pub struct Sound {
    mixer: Arc<Mutex<Mixer>>,
    _dev: AudioDevice<Cb>,
}

fn load_sfx(g: &Game, name: &str) -> Option<Arc<(Vec<f32>, i32)>> {
    let d = g.wad.get(&format!("DS{}", name))?;
    if d.len() < 8 || u16::from_le_bytes([d[0], d[1]]) != 3 {
        return None;
    }
    let rate = u16::from_le_bytes([d[2], d[3]]) as i32;
    let n = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    let end = (8 + n).min(d.len());
    // skip 16 padding bytes at each end
    let body = if end > 8 + 32 { &d[8 + 16..end - 16] } else { &d[8..end] };
    Some(Arc::new((body.iter().map(|&b| (b as f32 - 128.0) / 128.0).collect(), rate)))
}

impl Sound {
    pub fn new(sdl: &sdl2::Sdl, g: &Game) -> Result<Sound, String> {
        let audio = sdl.audio()?;
        let mut samples = Vec::new();
        for s in g.sfxinfo.iter() {
            // linked sounds use the lump of their link
            let name = if s.link != 0 { g.sfxinfo[s.link as usize].name } else { s.name };
            samples.push(load_sfx(g, name));
        }
        let mixer = Arc::new(Mutex::new(Mixer { samples, chans: vec![None; CHANNELS] }));
        let spec = AudioSpecDesired { freq: Some(RATE), channels: Some(2), samples: Some(512) };
        let m2 = mixer.clone();
        let dev = audio.open_playback(None, &spec, |_| Cb(m2))?;
        dev.resume();
        Ok(Sound { mixer, _dev: dev })
    }

    fn params(g: &Game, listener: Option<usize>, x: Fixed, y: Fixed, volume: i32) -> Option<(i32, i32)> {
        let Some(l) = g.try_mo(listener) else { return Some((volume, 128)) };
        let adx = (l.x.wrapping_sub(x)).wrapping_abs();
        let ady = (l.y.wrapping_sub(y)).wrapping_abs();
        let dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if g.gamemap != 8 && dist > 1200 * FRACUNIT {
            return None;
        }
        let mut angle = crate::game::t().point_to_angle(l.x, l.y, x, y);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffff - l.angle);
        }
        let sep = 128 - (fixed_mul(96 * FRACUNIT, crate::game::t().sin_a(angle)) >> FRACBITS);
        let vol = if dist < 200 * FRACUNIT {
            volume
        } else if g.gamemap == 8 {
            let d = dist.min(1200 * FRACUNIT);
            15 + ((volume - 15) * ((1200 * FRACUNIT - d) >> FRACBITS)) / 1000
        } else {
            (volume * ((1200 * FRACUNIT - dist) >> FRACBITS)) / 1000
        };
        if vol <= 0 {
            return None;
        }
        Some((vol, sep))
    }

    /// Start new sounds and move the running ones (S_StartSound, S_UpdateSounds).
    pub fn update(&mut self, g: &Game, events: &[SoundEvent], sfx_volume: i32) {
        let volume = sfx_volume * 8;
        let listener = g.players[g.consoleplayer].mo;
        let mut m = self.mixer.lock().unwrap();
        // update positions
        for slot in m.chans.iter_mut() {
            let Some(c) = slot else { continue };
            if let SoundOrigin::Mobj(id) = c.origin {
                if let Some(mo) = g.try_mo(Some(id)) {
                    c.x = mo.x;
                    c.y = mo.y;
                }
                if Some(id) == listener {
                    continue;
                }
            }
            if c.full || matches!(c.origin, SoundOrigin::None) {
                continue;
            }
            match Self::params(g, listener, c.x, c.y, volume) {
                Some((v, sep)) => set_vol(c, v, sep),
                None => *slot = None,
            }
        }
        for ev in events {
            let info = &g.sfxinfo[ev.sfx as usize];
            let (mut vol, mut sep) = (volume, 128);
            let positional = !ev.full_volume && !matches!(ev.origin, SoundOrigin::None) && !matches!(ev.origin, SoundOrigin::Mobj(id) if Some(id) == listener);
            if positional {
                match Self::params(g, listener, ev.x, ev.y, volume) {
                    Some((v, s)) => {
                        vol = v;
                        sep = s;
                    }
                    None => continue,
                }
            }
            let Some(Some(s)) = m.samples.get(ev.sfx as usize).cloned() else { continue };
            // one sound per origin
            let mut idx = None;
            if let SoundOrigin::Mobj(_) | SoundOrigin::Point(..) = ev.origin {
                for (i, c) in m.chans.iter().enumerate() {
                    if let Some(c) = c {
                        let same = match (c.origin, ev.origin) {
                            (SoundOrigin::Mobj(a), SoundOrigin::Mobj(b)) => a == b,
                            (SoundOrigin::Point(a, b), SoundOrigin::Point(x, y)) => a == x && b == y,
                            _ => false,
                        };
                        if same {
                            idx = Some(i);
                            break;
                        }
                    }
                }
            }
            if idx.is_none() {
                idx = m.chans.iter().position(|c| c.is_none());
            }
            if idx.is_none() {
                // replace a sound of lower or equal importance
                let mut worst = None;
                for (i, c) in m.chans.iter().enumerate() {
                    if let Some(c) = c {
                        if c.priority >= info.priority && worst.map(|(_, p)| c.priority > p).unwrap_or(true) {
                            worst = Some((i, c.priority));
                        }
                    }
                }
                idx = worst.map(|w| w.0);
            }
            let Some(i) = idx else { continue };
            let mut c = Chan {
                sfx: ev.sfx,
                pos: 0.0,
                step: s.1 as f64 / RATE as f64,
                vol_l: 0.0,
                vol_r: 0.0,
                origin: ev.origin,
                priority: info.priority,
                x: ev.x,
                y: ev.y,
                full: !positional,
            };
            set_vol(&mut c, vol, sep);
            m.chans[i] = Some(c);
        }
    }
}

fn set_vol(c: &mut Chan, vol: i32, sep: i32) {
    let v = vol as f32 / 127.0 * 0.6;
    let sep = sep.clamp(1, 255) as f32;
    // the original's panning law
    c.vol_l = v * ((254.0 - sep) / 254.0).sqrt().max(0.0) * 1.2;
    c.vol_r = v * (sep / 254.0).sqrt() * 1.2;
}
