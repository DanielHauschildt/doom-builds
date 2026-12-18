// Sound effects (chapter 11). The decision logic (audibility, display draws, channels) runs inside the game;
// the mixer only plays what it is told.
use crate::fixed::*;
use crate::game::*;
use crate::tables::{mus, S_SFX};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Copy)]
pub struct Channel {
    pub sfx: i32,
    pub origin: SoundOrigin,
    pub priority: i32,
    pub end_ms: u64,
}

/// One playing voice in the mixer.
pub struct Voice {
    pub data: Arc<Vec<u8>>,
    pub rate: u32,
    pub pos: f64,
    pub left: f32,
    pub right: f32,
    pub step_mul: f64,
}

pub struct Mixer {
    pub voices: Vec<Option<Voice>>,
    pub out_rate: u32,
    pub music: Option<crate::music::MusicPlayer>,
}

impl Mixer {
    pub fn mix(&mut self, out: &mut [i16]) {
        let mut acc = vec![0f32; out.len()];
        let frames = out.len() / 2;
        for v in self.voices.iter_mut() {
            let mut done = false;
            if let Some(voice) = v {
                let step = voice.rate as f64 / self.out_rate as f64 * voice.step_mul;
                for f in 0..frames {
                    let i = voice.pos as usize;
                    if i >= voice.data.len() {
                        done = true;
                        break;
                    }
                    let s = (voice.data[i] as f32 - 128.0) * 256.0;
                    acc[2 * f] += s * voice.left;
                    acc[2 * f + 1] += s * voice.right;
                    voice.pos += step;
                }
            }
            if done {
                *v = None;
            }
        }
        if let Some(m) = &mut self.music {
            m.render(&mut acc, self.out_rate);
        }
        for (o, a) in out.iter_mut().zip(acc.iter()) {
            *o = a.clamp(-32768.0, 32767.0) as i16;
        }
    }
}

pub struct SoundState {
    pub channels: Vec<Option<Channel>>,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub current_music: Option<i32>,
    pub music_looping: bool,
    pub music_paused: bool,
    pub mixer: Option<Arc<Mutex<Mixer>>>,
    pub cache: Vec<Option<(Arc<Vec<u8>>, u32)>>,
    pub start: Instant,
    pub pitchshift: bool,
    /// Sound clock in ms when the output isn't real time (IH_WAV): the position in the mixed output.
    pub clock_ms: Option<u64>,
}

impl SoundState {
    pub fn new() -> SoundState {
        SoundState {
            channels: vec![None; 8],
            sfx_volume: 8,
            music_volume: 8,
            current_music: None,
            music_looping: false,
            music_paused: false,
            mixer: None,
            cache: vec![None; 109],
            start: Instant::now(),
            pitchshift: false,
            clock_ms: None,
        }
    }
    fn now_ms(&self) -> u64 { self.clock_ms.unwrap_or_else(|| self.start.elapsed().as_millis() as u64) }
}

impl Game {
    fn origin_pos(&self, o: SoundOrigin) -> Option<(Fixed, Fixed)> {
        match o {
            SoundOrigin::None => None,
            SoundOrigin::Mobj(id) => Some((self.mobjs[id].x, self.mobjs[id].y)),
            SoundOrigin::Sector(s) => Some(self.lvl.sectors[s].soundorg),
            SoundOrigin::Button(i) => {
                let x = if i + 1 < MAXBUTTONS { self.buttonlist[i + 1].btimer } else { 0 };
                Some((x, 0))
            }
        }
    }

    fn listener(&self) -> Option<MobjId> {
        let p = &self.players[self.consoleplayer];
        p.mo
    }

    /// §2.2/§2.3: returns (audible, vol, sep)
    fn adjust_sound_params(&self, listener: MobjId, sx: Fixed, sy: Fixed, vol_setting: i32) -> (bool, i32, i32) {
        let l = &self.mobjs[listener];
        let adx = l.x.wrapping_sub(sx).wrapping_abs();
        let ady = l.y.wrapping_sub(sy).wrapping_abs();
        let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
        if self.gamemap != 8 && dist > 1200 * FRACUNIT {
            return (false, 0, 128);
        }
        let mut angle = point_to_angle2(l.x, l.y, sx, sy);
        if angle > l.angle {
            angle = angle.wrapping_sub(l.angle);
        } else {
            angle = angle.wrapping_add(0xffffffffu32.wrapping_sub(l.angle));
        }
        let sep = 128 - (fixed_mul(96 * FRACUNIT, finesine((angle >> ANGLETOFINESHIFT) as usize)) >> FRACBITS);
        let vol;
        if dist < 200 * FRACUNIT {
            vol = vol_setting;
        } else if self.gamemap == 8 {
            if dist > 1200 * FRACUNIT {
                dist = 1200 * FRACUNIT;
            }
            vol = 15 + ((vol_setting - 15) * ((1200 * FRACUNIT - dist) >> FRACBITS)) / 1000;
        } else {
            vol = (vol_setting * ((1200 * FRACUNIT - dist) >> FRACBITS)) / 1000;
        }
        (vol > 0, vol, sep)
    }

    fn stop_channel(&mut self, c: usize) {
        self.snd.channels[c] = None;
        if let Some(m) = &self.snd.mixer {
            if let Ok(mut m) = m.lock() {
                if c < m.voices.len() {
                    m.voices[c] = None;
                }
            }
        }
    }

    fn load_sfx(&mut self, id: usize) -> Option<(Arc<Vec<u8>>, u32)> {
        if let Some(c) = &self.snd.cache[id] {
            return Some(c.clone());
        }
        let name = format!("ds{}", S_SFX[id].name);
        let lump = match self.wad.check_num(&name) {
            Some(l) => l,
            None => {
                if self.snd.mixer.is_none() {
                    return None;
                }
                crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase()));
            }
        };
        let d = self.wad.lump(lump);
        let valid = d.len() >= 8 && rd_u16(d, 0) == 3 && {
            let c = rd_u32(d, 4) as usize;
            c <= d.len() - 8 && c > 48
        };
        let r = if valid {
            let rate = rd_u16(d, 2) as u32;
            let c = rd_u32(d, 4) as usize;
            let samples = d[8 + 16..8 + c - 16].to_vec();
            (Arc::new(samples), rate.max(1))
        } else {
            (Arc::new(Vec::new()), 11025)
        };
        self.snd.cache[id] = Some(r.clone());
        Some(r)
    }

    /// S_StartSound (§3)
    pub fn start_sound(&mut self, origin: SoundOrigin, sfx_id: i32) {
        if sfx_id < 1 || sfx_id > 109 {
            crate::fatal(&format!("Bad sfx #: {}", sfx_id));
        }
        if sfx_id as usize >= S_SFX.len() {
            return;
        }
        let info = &S_SFX[sfx_id as usize];
        let vol_setting = self.snd.sfx_volume * 8;
        let mut volume = vol_setting;
        let mut pitch = 128;
        let mut play_id = sfx_id as usize;
        if info.link > 0 {
            pitch = info.pitch;
            volume += info.volume;
            if volume < 1 {
                return;
            }
            if volume > vol_setting {
                volume = vol_setting;
            }
            play_id = info.link as usize;
        }
        let mut sep = 128;
        let listener = self.listener();
        let is_listener = matches!(origin, SoundOrigin::Mobj(id) if Some(id) == listener);
        if !is_listener {
            if let (Some(l), Some((sx, sy))) = (listener, self.origin_pos(origin)) {
                let (aud, v, s) = self.adjust_sound_params(l, sx, sy, vol_setting);
                if self.mobjs[l].x == sx && self.mobjs[l].y == sy {
                    sep = 128;
                } else {
                    sep = s;
                }
                volume = v;
                if !aud {
                    return;
                }
            }
        }
        // display draw
        if sfx_id != crate::tables::sfx::ITEMUP && sfx_id != crate::tables::sfx::TINK {
            let r = self.rng.m_random();
            if self.snd.pitchshift {
                if (10..=13).contains(&sfx_id) {
                    pitch += 8 - (r & 15);
                } else {
                    pitch += 16 - (r & 31);
                }
            }
        }
        let pitch = pitch.clamp(0, 255);
        // same source stops
        for c in 0..self.snd.channels.len() {
            if let Some(ch) = self.snd.channels[c] {
                if ch.origin == origin {
                    self.stop_channel(c);
                    break;
                }
            }
        }
        // choose a channel
        let n = self.snd.channels.len();
        let mut cnum = n;
        for c in 0..n {
            if self.snd.channels[c].is_none() {
                cnum = c;
                break;
            }
        }
        if cnum == n {
            for c in 0..n {
                if let Some(ch) = self.snd.channels[c] {
                    if ch.priority >= info.priority {
                        cnum = c;
                        break;
                    }
                }
            }
            if cnum == n {
                return;
            }
            self.stop_channel(cnum);
        }
        let data = self.load_sfx(play_id);
        let (len_ms, data) = match data {
            Some((d, rate)) => {
                let mul = 2.0 - pitch as f64 / 128.0;
                ((d.len() as f64 * 1000.0 / rate as f64 * mul) as u64, Some((d, rate)))
            }
            None => (0, None),
        };
        let now = self.snd.now_ms();
        self.snd.channels[cnum] = Some(Channel { sfx: sfx_id, origin, priority: info.priority, end_ms: now + len_ms });
        if let (Some(m), Some((d, rate))) = (&self.snd.mixer, data) {
            if cnum < 16 {
                if let Ok(mut m) = m.lock() {
                    let (l, r) = pan(volume, sep);
                    if cnum < m.voices.len() {
                        m.voices[cnum] = Some(Voice { data: d, rate, pos: 0.0, left: l, right: r, step_mul: 1.0 / (2.0 - pitch as f64 / 128.0) });
                    }
                }
            }
        }
    }

    /// §4: once per displayed picture.
    pub fn update_sounds(&mut self) {
        let now = self.snd.now_ms();
        let listener = self.listener();
        let vol_setting = self.snd.sfx_volume * 8;
        for c in 0..self.snd.channels.len() {
            let Some(ch) = self.snd.channels[c] else { continue };
            if now >= ch.end_ms {
                self.stop_channel(c);
                continue;
            }
            let is_listener = matches!(ch.origin, SoundOrigin::Mobj(id) if Some(id) == listener);
            if is_listener {
                continue;
            }
            if let (Some(l), Some((sx, sy))) = (listener, self.origin_pos(ch.origin)) {
                let (aud, v, s) = self.adjust_sound_params(l, sx, sy, vol_setting);
                if !aud {
                    self.stop_channel(c);
                    continue;
                }
                if let Some(m) = &self.snd.mixer {
                    if let Ok(mut m) = m.lock() {
                        if let Some(Some(voice)) = m.voices.get_mut(c) {
                            let (lv, rv) = pan(v, s);
                            voice.left = lv;
                            voice.right = rv;
                        }
                    }
                }
            }
        }
    }

    pub fn stop_sound_origin(&mut self, id: MobjId) {
        for c in 0..self.snd.channels.len() {
            if let Some(ch) = self.snd.channels[c] {
                if ch.origin == SoundOrigin::Mobj(id) {
                    self.stop_channel(c);
                    break;
                }
            }
        }
    }

    pub fn stop_all_sounds(&mut self) {
        for c in 0..self.snd.channels.len() {
            if self.snd.channels[c].is_some() {
                self.stop_channel(c);
            }
        }
    }

    /// S_Start: at level load.
    pub fn sound_start_level(&mut self) {
        self.stop_all_sounds();
        // a level load ends a pause of the music (§5.1), also if the same track goes on
        if self.snd.music_paused {
            self.pause_music(false);
        }
        let m = if self.is_commercial() {
            mus::RUNNIN + self.gamemap - 1
        } else if self.gameepisode < 4 {
            mus::E1M1 + (self.gameepisode - 1) * 9 + self.gamemap - 1
        } else {
            const E4: [i32; 9] = [mus::E3M4, mus::E3M2, mus::E3M3, mus::E1M5, mus::E2M7, mus::E2M4, mus::E2M6, mus::E2M5, mus::E1M9];
            E4[(self.gamemap - 1).clamp(0, 8) as usize]
        };
        self.change_music(m, true);
    }

    /// Restarts the current music on a newly opened sound device.
    pub fn restart_music(&mut self) {
        if let Some(id) = self.snd.current_music.take() {
            let l = self.snd.music_looping;
            self.change_music(id, l);
        }
    }

    pub fn change_music(&mut self, mut id: i32, looping: bool) {
        if id < 1 || id > 67 {
            crate::fatal(&format!("Bad music number {}", id));
        }
        // §5.1: `introa` only with the FM synthesis of §8, which this player doesn't do (music.rs is a plain synthesizer)
        const FM_SYNTH: bool = false;
        if FM_SYNTH && id == mus::INTRO && self.wad.check_num("d_introa").is_some() {
            id = mus::INTROA;
        }
        if self.snd.current_music == Some(id) {
            return;
        }
        let name = format!("d_{}", crate::tables::MUSIC_NAMES[id as usize]);
        let Some(lump) = self.wad.check_num(&name) else {
            crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase()));
        };
        self.snd.current_music = Some(id);
        self.snd.music_looping = looping;
        self.snd.music_paused = false;
        if let Some(m) = &self.snd.mixer {
            let data = self.wad.lump(lump).to_vec();
            let genmidi = self.wad.check_num("genmidi").map(|l| self.wad.lump(l).to_vec());
            if let Ok(mut m) = m.lock() {
                let rate = m.out_rate;
                m.music = crate::music::MusicPlayer::new(&data, looping, genmidi.as_deref(), rate, self.snd.music_volume);
            }
        }
    }

    pub fn pause_music(&mut self, paused: bool) {
        self.snd.music_paused = paused;
        if let Some(m) = &self.snd.mixer {
            if let Ok(mut m) = m.lock() {
                if let Some(mp) = &mut m.music {
                    mp.paused = paused;
                }
            }
        }
    }

    pub fn set_music_volume(&mut self, v: i32) {
        self.snd.music_volume = v;
        if let Some(m) = &self.snd.mixer {
            if let Ok(mut m) = m.lock() {
                if let Some(mp) = &mut m.music {
                    mp.set_volume(v);
                }
            }
        }
    }
}

fn pan(vol: i32, sep: i32) -> (f32, f32) {
    let v = vol.clamp(0, 127);
    let d = sep.clamp(0, 254);
    let l = ((254 - d) * v / 127) as f32 / 255.0;
    let r = (d * v / 127) as f32 / 255.0;
    (l, r)
}

fn rd_u16(d: &[u8], o: usize) -> u16 { u16::from_le_bytes([d[o], d[o + 1]]) }
fn rd_u32(d: &[u8], o: usize) -> u32 { u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) }
