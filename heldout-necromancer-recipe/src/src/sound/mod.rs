//! Sound effects and music (chapter 11).
//!
//! The game side (this file) decides which sounds start, their volume and direction, and makes the display draws.
//! It runs the same whether an audio device exists or not. The audio thread only mixes what it is told
//! (`mixer.rs`), and plays music through an FM synthesis (`opl.rs`, `music.rs`).
use std::sync::{Arc, Mutex};

use crate::defs::*;
use crate::fixed::*;
use crate::game::{Game, MAXBUTTONS};
use crate::info::*;
use crate::wad::fatal;

mod mixer;
mod music;
mod opl;

pub use mixer::Mixer;

/// One logical channel (chapter 11 §1).
#[derive(Clone, Copy)]
struct Channel {
    /// Sound playing (0 = channel free). For a sound that plays another one instead, the other one.
    sfx: usize,
    origin: SoundOrigin,
    /// Generation number of the voice in the mixer, to see whether it still plays.
    gen: u64,
}

impl Default for Channel {
    fn default() -> Self { Channel { sfx: 0, origin: SoundOrigin::None, gen: 0 } }
}

pub struct SoundState {
    /// Settings 0..15 (chapter 11 §1), set by the menu and the settings file.
    pub sfx_volume: i32,
    pub music_volume: i32,
    /// `snd_channels` setting (chapter 01 §8.2), read by `s_init`.
    pub snd_channels: i32,
    /// `snd_pitchshift` setting (chapter 11 §3.1). Off by default (decision 13: pitch never varied).
    pub pitch_shift: bool,
    channels: Vec<Channel>,
    /// Music number chosen last (0 = none), and whether it loops.
    mus_playing: usize,
    mus_looping: bool,
    mus_paused: bool,
    /// Music volume last given to the mixer.
    applied_music_volume: i32,
    /// None when there is no audio device: sound is switched off.
    mixer: Option<Arc<Mutex<Mixer>>>,
    /// Cache of decoded sound lumps, by sound number (None inside = invalid lump, silent).
    sfx_cache: Vec<Option<Option<Arc<mixer::SfxData>>>>,
    next_gen: u64,
    /// Debug: `NECRO_SOUND_WAV=file.wav` (and `NECRO_SOUND_WAV_SECS`, 30 at first) renders the output without a
    /// device, following the game tics, into a WAV file.
    wav: Option<WavDump>,
}

struct WavDump { path: String, max_frames: usize, data: Vec<i16>, last_tic: i32, done: bool }

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            sfx_volume: 8,
            music_volume: 8,
            snd_channels: 8,
            pitch_shift: false,
            channels: vec![Channel::default(); 8],
            mus_playing: 0,
            mus_looping: false,
            mus_paused: false,
            applied_music_volume: -1,
            mixer: None,
            sfx_cache: Vec::new(),
            next_gen: 1,
            wav: None,
        }
    }
}

/// Number of channels that can be heard (chapter 11 §1).
const MIXER_VOICES: usize = 16;

/// Opens the audio device; the returned object must be kept alive. None = no sound.
pub fn open_audio(audio: &sdl2::AudioSubsystem, g: &mut Game) -> Option<Box<dyn std::any::Any>> {
    use sdl2::audio::AudioSpecDesired;
    let desired = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
    let genmidi = g.wad.check_num("GENMIDI").map(|n| g.wad.lump(n).to_vec());
    let mixer = Arc::new(Mutex::new(Mixer::new(44100, genmidi.as_deref())));
    let m2 = mixer.clone();
    let dev = match audio.open_playback(None, &desired, move |spec| {
        if let Ok(mut m) = m2.lock() { m.set_rate(spec.freq.max(8000) as u32, spec.channels.max(1) as usize); }
        mixer::Callback { mixer: m2 }
    }) {
        Ok(d) => d,
        Err(e) => { eprintln!("no sound: {}", e); return None; }
    };
    g.snd.mixer = Some(mixer);
    g.snd.applied_music_volume = -1;
    // Music chosen before the device opened starts now.
    if g.snd.mus_playing != 0 {
        let (n, l) = (g.snd.mus_playing, g.snd.mus_looping);
        g.snd.mus_playing = 0;
        g.change_music(n, l);
    }
    g.apply_music_volume();
    if std::env::var_os("NECRO_SOUND_DEBUG").is_some() { eprintln!("sound: device open, {:?}", dev.spec()); }
    dev.resume();
    Some(Box::new(dev))
}

/// Volume and direction of a sound from a positioned source (chapter 11 §2.2, §2.3).
/// Returns None when not audible.
fn adjust_params(listener: &Mobj, sx: Fixed, sy: Fixed, sfx_vol: i32, gamemap: i32) -> Option<(i32, i32)> {
    const CLIPPING: Fixed = 1200 * FRACUNIT;
    const CLOSE: Fixed = 200 * FRACUNIT;
    let adx = listener.x.wrapping_sub(sx).wrapping_abs();
    let ady = listener.y.wrapping_sub(sy).wrapping_abs();
    let mut dist = adx.wrapping_add(ady).wrapping_sub(adx.min(ady) >> 1);
    if gamemap != 8 && dist > CLIPPING { return None; }
    let mut angle = point_to_angle2(listener.x, listener.y, sx, sy);
    if angle > listener.angle { angle = angle.wrapping_sub(listener.angle); }
    else { angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(listener.angle)); }
    let s = finesine((angle >> ANGLETOFINESHIFT) as usize);
    let sep = 128 - (fixed_mul(96 * FRACUNIT, s) >> FRACBITS);
    let vol = if dist < CLOSE {
        sfx_vol
    } else if gamemap == 8 {
        if dist > CLIPPING { dist = CLIPPING; }
        15 + ((sfx_vol - 15) * (CLIPPING.wrapping_sub(dist) >> FRACBITS)) / 1000
    } else {
        (sfx_vol * (CLIPPING.wrapping_sub(dist) >> FRACBITS)) / 1000
    };
    if vol > 0 { Some((vol, sep)) } else { None }
}

impl Game {
    /// Once at startup (chapter 11 §1): volumes, channels.
    pub fn s_init(&mut self) {
        let n = if self.snd.snd_channels > 0 { self.snd.snd_channels as usize } else { 8 };
        self.snd.channels = vec![Channel::default(); n];
        self.snd.sfx_cache = vec![None; SFX.len()];
        self.snd.mus_paused = false;
        let v = self.snd.sfx_volume * 8;
        if !(0..=127).contains(&v) { fatal(&format!("Attempt to set sfx volume at {}", v)); }
        let v = self.snd.music_volume * 8;
        if !(0..=127).contains(&v) { fatal(&format!("Attempt to set music volume at {}", v)); }
        if let Ok(path) = std::env::var("NECRO_SOUND_WAV") {
            if self.snd.mixer.is_none() {
                let genmidi = self.wad.check_num("GENMIDI").map(|n| self.wad.lump(n).to_vec());
                self.snd.mixer = Some(Arc::new(Mutex::new(Mixer::new(44100, genmidi.as_deref()))));
                let secs: usize = std::env::var("NECRO_SOUND_WAV_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(30);
                self.snd.wav = Some(WavDump { path, max_frames: secs * 44100, data: Vec::new(), last_tic: -1, done: false });
            }
        }
    }

    fn listener(&self) -> Option<&Mobj> {
        self.players[self.consoleplayer].mo.and_then(|m| self.mobjs.get(m))
    }

    /// Current position of a source, None for "nowhere" (or a source that no longer exists).
    fn origin_pos(&self, origin: SoundOrigin) -> Option<(Fixed, Fixed)> {
        match origin {
            SoundOrigin::None => None,
            SoundOrigin::Mobj(i) => self.mobjs.get(i).map(|m| (m.x, m.y)),
            SoundOrigin::Sector(s) => self.level.sectors.get(s).map(|s| (s.soundorg_x, s.soundorg_y)),
            // Chapter 08 §10 / decision 29: x is raw the remaining time of the next place, y is 0.
            SoundOrigin::Button(i) => Some((if i + 1 < MAXBUTTONS { self.buttonlist[i + 1].btimer } else { 0 }, 0)),
        }
    }

    fn is_listener(&self, origin: SoundOrigin) -> bool {
        matches!(origin, SoundOrigin::Mobj(i) if self.players[self.consoleplayer].mo == Some(i))
    }

    /// S_StartSound (chapter 11 §3).
    pub fn start_sound(&mut self, origin: SoundOrigin, sfx_id: usize) {
        if sfx_id < 1 || sfx_id >= SFX.len() { fatal(&format!("Bad sfx #: {}", sfx_id)); }
        let sfx_vol = self.snd.sfx_volume * 8;
        let mut volume = sfx_vol;
        let mut pitch = 128;
        let mut sfx = sfx_id;
        if SFX[sfx_id].link != 0 {
            pitch = SFX[sfx_id].pitch;
            volume += SFX[sfx_id].volume;
            if volume < 1 { return; }
            if volume > sfx_vol { volume = sfx_vol; }
            sfx = SFX[sfx_id].link;
        }
        let mut sep = 128;
        if origin != SoundOrigin::None && !self.is_listener(origin) {
            if let (Some(l), Some((x, y))) = (self.listener(), self.origin_pos(origin)) {
                let r = adjust_params(l, x, y, sfx_vol, self.gamemap);
                let centered = x == l.x && y == l.y;
                match r {
                    None => return,
                    Some((v, s)) => { volume = v; sep = if centered { 128 } else { s }; }
                }
            }
        }
        // Step 4: one display draw (pitch, decision 13: used only if pitch variation is switched on).
        if sfx_id >= SFX_SAWUP && sfx_id <= SFX_SAWHIT {
            let r = self.m_random();
            pitch += 8 - (r & 15);
        } else if sfx_id != SFX_ITEMUP && sfx_id != SFX_TINK {
            let r = self.m_random();
            pitch += 16 - (r & 31);
        }
        let pitch = pitch.clamp(0, 255);
        // Step 5.
        self.stop_sound(origin);
        // Step 6.
        let prio = SFX[sfx].priority;
        let chans = &mut self.snd.channels;
        let cnum = match chans.iter().position(|c| c.sfx == 0) {
            Some(c) => c,
            None => match chans.iter().position(|c| SFX[c.sfx].priority >= prio) {
                Some(c) => { self.stop_channel(c); c }
                None => return,
            },
        };
        // Step 7.
        let gen = self.snd.next_gen;
        self.snd.next_gen += 1;
        self.snd.channels[cnum] = Channel { sfx, origin, gen };
        if cnum < MIXER_VOICES {
            if let Some(mx) = self.snd.mixer.clone() {
                let data = self.sfx_data(sfx);
                let rate_mul = if self.snd.pitch_shift { 1.0 / (2.0 - pitch as f64 / 128.0).max(1.0 / 128.0) } else { 1.0 };
                if let Ok(mut m) = mx.lock() { m.start_voice(cnum, gen, data, volume, sep, rate_mul); }
            }
        }
    }

    /// Loads (once) the samples of a sound (chapter 11 §6.1). Missing lump = fatal error (sound is on).
    fn sfx_data(&mut self, sfx: usize) -> Option<Arc<mixer::SfxData>> {
        if self.snd.sfx_cache.len() < SFX.len() { self.snd.sfx_cache = vec![None; SFX.len()]; }
        if let Some(d) = &self.snd.sfx_cache[sfx] { return d.clone(); }
        let name = format!("DS{}", SFX[sfx].name.to_ascii_uppercase());
        let Some(n) = self.wad.check_num(&name) else { fatal(&format!("W_GetNumForName: {} not found!", name)); };
        let d = mixer::SfxData::parse(&self.wad.lump(n)).map(Arc::new);
        self.snd.sfx_cache[sfx] = Some(d.clone());
        d
    }

    fn stop_channel(&mut self, c: usize) {
        if self.snd.channels[c].sfx == 0 { return; }
        let gen = self.snd.channels[c].gen;
        self.snd.channels[c] = Channel::default();
        if c < MIXER_VOICES {
            if let Some(mx) = &self.snd.mixer {
                if let Ok(mut m) = mx.lock() { m.stop_voice(c, gen); }
            }
        }
    }

    /// S_StopSound: the sound of this source on the lowest channel stops.
    pub fn stop_sound(&mut self, origin: SoundOrigin) {
        if let Some(c) = self.snd.channels.iter().position(|c| c.sfx != 0 && c.origin == origin) {
            self.stop_channel(c);
        }
    }

    /// Pausing the game halts only the music (chapter 11 §4, §5.1).
    pub fn pause_sound(&mut self) {
        if self.snd.mus_playing != 0 && !self.snd.mus_paused {
            self.snd.mus_paused = true;
            if let Some(mx) = &self.snd.mixer { if let Ok(mut m) = mx.lock() { m.music_pause(true); } }
        }
    }

    pub fn resume_sound(&mut self) {
        if self.snd.mus_playing != 0 && self.snd.mus_paused {
            self.snd.mus_paused = false;
            if let Some(mx) = &self.snd.mixer { if let Ok(mut m) = mx.lock() { m.music_pause(false); } }
        }
    }

    /// At each level start (chapter 11 §4, §5.2): all sounds stop, the level's music starts.
    pub fn s_start(&mut self) {
        for c in 0..self.snd.channels.len() { self.stop_channel(c); }
        self.resume_sound();
        let mnum = if self.gamemode == GameMode::Commercial {
            MUS_RUNNIN as i32 + self.gamemap - 1
        } else if self.gameepisode < 4 {
            MUS_E1M1 as i32 + (self.gameepisode - 1) * 9 + self.gamemap - 1
        } else {
            const EP4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            match EP4.get((self.gamemap - 1) as usize) { Some(n) => music_num(n) as i32, None => -1 }
        };
        if mnum < 1 || mnum as usize >= MUSIC.len() { fatal("Bad music number"); }
        self.change_music(mnum as usize, true);
    }

    pub fn start_music_by_name(&mut self, name: &str, looping: bool) {
        let n = music_num(&name.to_ascii_lowercase());
        if n == 0 { fatal(&format!("Bad music name: {}", name)); }
        self.change_music(n, looping);
    }

    /// S_ChangeMusic by number in `MUSIC` (chapter 11 §5.1). Same track: nothing happens.
    pub fn change_music(&mut self, musnum: usize, looping: bool) {
        if musnum < 1 || musnum >= MUSIC.len() { fatal(&format!("Bad music number {}", musnum)); }
        let mut num = musnum;
        // "intro" becomes "introa" with the FM synthesis, if the game file has it.
        if num == MUS_INTRO && self.wad.check_num("D_INTROA").is_some() { num = MUS_INTROA; }
        if self.snd.mus_playing == num { return; }
        let name = format!("D_{}", MUSIC[num].to_ascii_uppercase());
        let Some(lump) = self.wad.check_num(&name) else { fatal(&format!("W_GetNumForName: {} not found!", name)); };
        self.snd.mus_playing = num;
        self.snd.mus_looping = looping;
        self.snd.mus_paused = false;
        if let Some(mx) = self.snd.mixer.clone() {
            let song = music::Song::parse(&self.wad.lump(lump));
            if song.is_none() && std::env::var_os("NECRO_SOUND_DEBUG").is_some() { eprintln!("music {} invalid", name); }
            self.apply_music_volume();
            if let Ok(mut m) = mx.lock() { m.music_start(song.map(Arc::new), looping); }
        }
    }

    /// The `idmus` cheat (chapter 01 §9.5) with the two key values `a` and `b` (character minus '0').
    /// Returns false when the selection is impossible (then nothing changes).
    pub fn music_cheat(&mut self, a: i32, b: i32) -> bool {
        let (base, n, max) = if self.gamemode == GameMode::Commercial || self.gameversion < GameVersion::Ultimate {
            (MUS_RUNNIN as i32, 10 * a + b - 1, 34)
        } else {
            (MUS_E1M1 as i32, 9 * (a - 1) + (b - 1), 31)
        };
        if n > max { return false; }
        let num = base + n;
        if num < 1 || num as usize >= MUSIC.len() { fatal("Bad music number"); }
        self.change_music(num as usize, true);
        true
    }

    fn apply_music_volume(&mut self) {
        let v = self.snd.music_volume.clamp(0, 15) * 8;
        if v == self.snd.applied_music_volume { return; }
        if let Some(mx) = &self.snd.mixer {
            if let Ok(mut m) = mx.lock() { m.music_volume(v); }
            self.snd.applied_music_volume = v;
        }
    }

    /// After each group of tics: volume and direction of playing sounds for the local player (chapter 11 §4).
    pub fn s_update_sounds(&mut self) {
        self.wav_dump();
        self.apply_music_volume();
        let sfx_vol = self.snd.sfx_volume * 8;
        let mx = self.snd.mixer.clone();
        let mut guard = mx.as_ref().and_then(|m| m.lock().ok());
        for c in 0..self.snd.channels.len() {
            let ch = self.snd.channels[c];
            if ch.sfx == 0 { continue; }
            let playing = c < MIXER_VOICES && guard.as_ref().map_or(false, |m| m.voice_playing(c, ch.gen));
            if !playing {
                self.snd.channels[c] = Channel::default();
                if let Some(m) = guard.as_mut() { if c < MIXER_VOICES { m.stop_voice(c, ch.gen); } }
                continue;
            }
            if ch.origin == SoundOrigin::None || self.is_listener(ch.origin) { continue; }
            let (Some(l), Some((x, y))) = (self.listener(), self.origin_pos(ch.origin)) else { continue; };
            match adjust_params(l, x, y, sfx_vol, self.gamemap) {
                None => {
                    self.snd.channels[c] = Channel::default();
                    if let Some(m) = guard.as_mut() { m.stop_voice(c, ch.gen); }
                }
                Some((v, s)) => { if let Some(m) = guard.as_mut() { m.update_voice(c, ch.gen, v, s); } }
            }
        }
    }
}

impl Game {
    fn wav_dump(&mut self) {
        let tic = self.gametic;
        let Some(w) = self.snd.wav.as_mut() else { return; };
        if w.done { return; }
        if w.last_tic < 0 { w.last_tic = tic; }
        let tics = (tic - w.last_tic).max(0) as usize;
        w.last_tic = tic;
        if tics == 0 { return; }
        let frames = tics * 1260;
        let mut acc = vec![0i32; frames * 2];
        if let Some(mx) = &self.snd.mixer { if let Ok(mut m) = mx.lock() { m.mix_stereo(&mut acc); } }
        w.data.extend(acc.iter().map(|&s| s.clamp(-32768, 32767) as i16));
        if w.data.len() >= w.max_frames * 2 {
            w.done = true;
            let mut out = Vec::with_capacity(44 + w.data.len() * 2);
            let len = (w.data.len() * 2) as u32;
            out.extend_from_slice(b"RIFF");
            out.extend_from_slice(&(36 + len).to_le_bytes());
            out.extend_from_slice(b"WAVEfmt ");
            out.extend_from_slice(&16u32.to_le_bytes());
            out.extend_from_slice(&1u16.to_le_bytes());
            out.extend_from_slice(&2u16.to_le_bytes());
            out.extend_from_slice(&44100u32.to_le_bytes());
            out.extend_from_slice(&(44100u32 * 4).to_le_bytes());
            out.extend_from_slice(&4u16.to_le_bytes());
            out.extend_from_slice(&16u16.to_le_bytes());
            out.extend_from_slice(b"data");
            out.extend_from_slice(&len.to_le_bytes());
            for s in &w.data { out.extend_from_slice(&s.to_le_bytes()); }
            let _ = std::fs::write(&w.path, out);
            eprintln!("sound: wrote {}", w.path);
        }
    }
}

fn music_num(name: &str) -> usize {
    MUSIC.iter().position(|&m| m == name).unwrap_or(0)
}

const MUS_E1M1: usize = 1;
const MUS_INTRO: usize = 29;
const MUS_INTROA: usize = 32;
const MUS_RUNNIN: usize = 33;
