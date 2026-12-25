//! Deciding sounds (chapter 11 §2-§4). The platform only mixes what is decided here.
use super::fixed::*;
use super::info::*;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Origin {
    #[default]
    None,
    Mobj(MobjId),
    Sector(usize),
    Button(usize),
}

#[derive(Clone, Debug, Default)]
pub struct Channel {
    pub sfx: usize,
    pub origin: Origin,
    pub priority: i32,
    pub volume: i32,
    pub sep: i32,
    pub pitch: i32,
    /// unique id of the start, so the mixer knows when a new sound starts
    pub id: u64,
    /// seconds left (estimated from the lump), None if free
    pub left: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct SoundState {
    pub channels: Vec<Channel>,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub pitchshift: bool,
    pub next_id: u64,
    /// lengths of sounds in seconds (index = sfx number), filled lazily
    pub lengths: Vec<Option<f64>>,
    /// wanted music: (lump name, looping)
    pub music: Option<(String, bool)>,
    pub music_paused: bool,
    pub enabled: bool,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            channels: vec![Channel::default(); 8],
            sfx_volume: 8,
            music_volume: 8,
            pitchshift: false,
            next_id: 1,
            lengths: vec![None; SFX.len()],
            music: None,
            music_paused: false,
            enabled: true,
        }
    }
}

/// Validated samples of a sound lump: (rate, the bytes played).
pub fn sound_samples(data: &[u8]) -> Option<(u32, &[u8])> {
    if data.len() < 8 {
        return None;
    }
    let fmt = u16::from_le_bytes([data[0], data[1]]);
    let rate = u16::from_le_bytes([data[2], data[3]]) as u32;
    let c = u32::from_le_bytes([data[4], data[5], data[6], data[7]]) as usize;
    if fmt != 3 || c > data.len() - 8 || c <= 48 || rate == 0 {
        return None;
    }
    Some((rate, &data[8 + 16..8 + c - 16]))
}

impl Game {
    fn listener(&self) -> Option<MobjId> {
        self.players[self.consoleplayer].mo
    }

    fn origin_pos(&self, o: Origin) -> Option<(Fixed, Fixed)> {
        match o {
            Origin::None => None,
            Origin::Mobj(id) => {
                let m = &self.mobjs[id as usize];
                Some((m.x, m.y))
            }
            Origin::Sector(s) => {
                let s = &self.level.sectors[s];
                Some((s.soundorg_x, s.soundorg_y))
            }
            Origin::Button(i) => {
                let x = if i + 1 < self.buttonlist.len() { self.buttonlist[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    /// §2.2-2.3: returns (audible, volume, sep)
    fn adjust_sound_params(&self, listener: MobjId, sx: Fixed, sy: Fixed) -> (bool, i32, i32) {
        let l = &self.mobjs[listener as usize];
        let adx = (l.x.wrapping_sub(sx)).wrapping_abs();
        let ady = (l.y.wrapping_sub(sy)).wrapping_abs();
        let approx = adx.wrapping_add(ady).wrapping_sub((if adx < ady { adx } else { ady }) >> 1);
        let v = self.sound.sfx_volume * 8;
        let map8 = self.gamemap == 8;
        if !map8 && approx > 1200 * FRACUNIT {
            return (false, 0, 128);
        }
        let mut angle = point_to_angle2(l.x, l.y, sx, sy);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(l.angle));
        }
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine((angle >> 19) as usize)) >> FRACBITS);
        let vol = if approx < 200 * FRACUNIT {
            v
        } else if map8 {
            let a = approx.min(1200 * FRACUNIT);
            15 + ((v - 15) * ((1200 * FRACUNIT - a) >> FRACBITS)) / 1000
        } else {
            (v * ((1200 * FRACUNIT - approx) >> FRACBITS)) / 1000
        };
        (vol > 0, vol, sep)
    }

    fn sound_length(&mut self, sfx: usize) -> f64 {
        if let Some(l) = self.sound.lengths[sfx] {
            return l;
        }
        let mut s = sfx;
        if SFX[s].link != 0 {
            s = SFX[s].link as usize;
        }
        let name = format!("DS{}", SFX[s].name.to_uppercase());
        let len = match self.wad.check_num(&name) {
            Some(n) => match sound_samples(&self.wad.lump(n)) {
                Some((rate, d)) => d.len() as f64 / rate as f64,
                None => 0.0,
            },
            None => {
                if self.sound.enabled && !self.nodraw {
                    fatal(&format!("W_GetNumForName: {} not found!", name));
                }
                0.0
            }
        };
        self.sound.lengths[sfx] = Some(len);
        len
    }

    pub fn start_sound(&mut self, origin: Origin, sfx_id: usize) {
        if sfx_id < 1 || sfx_id > 108 {
            fatal(&format!("Bad sfx #: {}", sfx_id));
        }
        // paint: slop and the death sounds of monsters are never played (filtered at the call sites too)
        if self.variant_on && sfx_id == sfx::SLOP {
            return;
        }
        let info = &SFX[sfx_id];
        let mut volume = self.sound.sfx_volume * 8;
        let mut pitch = 128;
        let priority = info.priority;
        if info.link != 0 {
            pitch = info.pitch;
            volume += info.volume;
            if volume < 1 {
                return;
            }
            if volume > self.sound.sfx_volume * 8 {
                volume = self.sound.sfx_volume * 8;
            }
        }
        let mut sep = 128;
        let listener = self.listener();
        let is_listener = matches!(origin, Origin::Mobj(id) if Some(id) == listener);
        if origin != Origin::None && !is_listener {
            if let (Some(l), Some((sx, sy))) = (listener, self.origin_pos(origin)) {
                let (audible, v, s) = self.adjust_sound_params(l, sx, sy);
                let lm = &self.mobjs[l as usize];
                sep = if sx == lm.x && sy == lm.y { 128 } else { s };
                volume = v;
                if !audible {
                    return;
                }
            }
        }
        // one display draw
        if sfx_id != sfx::ITEMUP && sfx_id != sfx::TINK {
            let r = self.rng.m_random();
            if self.sound.pitchshift {
                if (10..=13).contains(&sfx_id) {
                    pitch += 8 - (r & 15);
                } else {
                    pitch += 16 - (r & 31);
                }
                pitch = pitch.clamp(0, 255);
            }
        }
        // stop the sound of the same source
        self.stop_sound(origin);
        // channel
        let n = self.sound.channels.len();
        let mut cnum = n;
        for i in 0..n {
            if self.sound.channels[i].left.is_none() {
                cnum = i;
                break;
            }
        }
        if cnum == n {
            for i in 0..n {
                if self.sound.channels[i].priority >= priority {
                    cnum = i;
                    break;
                }
            }
            if cnum == n {
                return;
            }
        }
        let len = self.sound_length(sfx_id);
        let len = len * (2.0 - pitch as f64 / 128.0);
        let id = self.sound.next_id;
        self.sound.next_id += 1;
        self.sound.channels[cnum] = Channel { sfx: sfx_id, origin, priority, volume, sep, pitch, id, left: Some(len) };
    }

    pub fn stop_sound(&mut self, origin: Origin) {
        for c in self.sound.channels.iter_mut() {
            if c.left.is_some() && c.origin == origin {
                c.left = None;
                break;
            }
        }
    }

    pub fn stop_all_sounds(&mut self) {
        for c in self.sound.channels.iter_mut() {
            c.left = None;
        }
    }

    /// §4: once per displayed picture. `dt` is the real time since the last call.
    pub fn update_sounds(&mut self, dt: f64) {
        let listener = self.listener();
        for i in 0..self.sound.channels.len() {
            let Some(left) = self.sound.channels[i].left else { continue };
            let left = left - dt;
            if left <= 0.0 {
                self.sound.channels[i].left = None;
                continue;
            }
            self.sound.channels[i].left = Some(left);
            let o = self.sound.channels[i].origin;
            let is_listener = matches!(o, Origin::Mobj(id) if Some(id) == listener);
            if o == Origin::None || is_listener {
                continue;
            }
            if let (Some(l), Some((sx, sy))) = (listener, self.origin_pos(o)) {
                let (audible, v, s) = self.adjust_sound_params(l, sx, sy);
                if !audible {
                    self.sound.channels[i].left = None;
                } else {
                    self.sound.channels[i].volume = v;
                    self.sound.channels[i].sep = s;
                }
            }
        }
    }

    pub fn set_snd_channels(&mut self, n: usize) {
        self.sound.channels = vec![Channel::default(); n.max(1)];
    }

    /// §5.1
    pub fn change_music(&mut self, num: usize, looping: bool) {
        if num < 1 || num > 67 {
            fatal(&format!("Bad music number {}", num));
        }
        let name = format!("D_{}", MUSIC[num].to_uppercase());
        if self.wad.check_num(&name).is_none() {
            fatal(&format!("W_GetNumForName: {} not found!", name));
        }
        if let Some((cur, _)) = &self.sound.music {
            if *cur == name {
                return;
            }
        }
        self.sound.music = Some((name, looping));
        self.sound.music_paused = false;
    }

    /// Music of the current level (§5.2).
    pub fn level_music(&self) -> usize {
        let find = |n: &str| MUSIC.iter().position(|m| m.eq_ignore_ascii_case(n)).unwrap_or(1);
        if self.commercial {
            find("runnin") + (self.gamemap as usize - 1)
        } else {
            const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            if self.gameepisode < 4 {
                find("e1m1") + (self.gameepisode as usize - 1) * 9 + (self.gamemap as usize - 1)
            } else {
                find(E4[(self.gamemap as usize - 1).min(8)])
            }
        }
    }
}
