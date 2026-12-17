//! Sound effects and music (chapter 11). No SDL here: the window layer pulls samples with `SoundSystem::mix`.
//!
//! What to call when:
//! - level start (also loading a saved game / starting a recording): `stop_all()`, then `play_music(music_for_level(..), true)`.
//! - after each tic: `process_world_events(&mut world)` (drains `World::sounds`, makes the display draws on `world.rng`).
//! - once per displayed picture (after the tics, before drawing; not during a screen melt):
//!   `update(&world, world.players[world.consoleplayer].mo)`.
//! - menu / intermission / finale sounds (no origin): `start_ui_sound(sfx, &mut rng)` (it makes the display draw).
//! - `-audioout`: `AudioOut::push_picture(&mut snd)` once per written picture. Window: `mix(out, rate)` from the audio callback.
pub mod music;
mod opl;
mod sfx;
mod wav;

#[allow(unused_imports)]
pub use music::{idmus_track, music_for_level, music_intermission, music_name_index, music_text, music_title, MUSIC_BUNNY, MUSIC_CAST};
pub use wav::AudioOut;

use crate::data::SFX;
use crate::fixed::*;
use crate::level::MobjId;
use crate::play::world::{SoundEvent, SoundOrigin, World};
use crate::wad::Wad;
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::Arc;

pub const SFX_ITEMUP: i32 = 32;
pub const SFX_TINK: i32 = 87;
/// Number of sound numbers that may be started (1..=NUMSFX_START).
const NUMSFX_START: i32 = 109;
/// Channels beyond this one are never heard (chapter 11 §1).
const AUDIBLE_CHANNELS: usize = 16;

const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;
const S_ATTENUATOR: i32 = 1000;
const S_STEREO_SWING: Fixed = 96 * FRACUNIT;
const NORM_SEP: i32 = 128;

/// The sfx menu setting 0..15, global like the original's, so that `start_draw` can be called from inside the
/// game code where the `SoundSystem` isn't available.
static SFX_SETTING: AtomicI32 = AtomicI32::new(8);
/// The volume used by §2: the setting × 8.
fn sfx_volume_v() -> i32 {
    SFX_SETTING.load(Ordering::Relaxed) * 8
}

/// Position and facing of the listener (the local player's body).
#[derive(Clone, Copy, Debug)]
pub struct Listener {
    pub id: MobjId,
    pub x: Fixed,
    pub y: Fixed,
    pub angle: Angle,
}

pub fn listener_of(w: &World, id: Option<MobjId>) -> Option<Listener> {
    let id = id?;
    let m = w.mobjs.get(id as usize)?;
    Some(Listener { id, x: m.x, y: m.y, angle: m.angle })
}

/// Current position of a sound source, None for "nowhere" (or a source that no longer exists).
pub fn origin_pos(w: &World, o: SoundOrigin) -> Option<(Fixed, Fixed)> {
    match o {
        SoundOrigin::None => None,
        SoundOrigin::Mobj(id) => w.mobjs.get(id as usize).map(|m| (m.x, m.y)),
        SoundOrigin::Sector(i) => w.level.sectors.get(i).map(|s| (s.soundorg_x, s.soundorg_y)),
        SoundOrigin::Point(x, y) => Some((x, y)),
        // chapter 08: y 0, x raw the remaining time of the next place, 0 for the last place
        SoundOrigin::Button(i) => {
            let x = if i + 1 < w.buttonlist.len() { w.buttonlist[i + 1].btimer } else { 0 };
            Some((x, 0))
        }
    }
}

/// Chapter 11 §2.2 and §2.3. `v` is the volume (0..127) before distance. Returns (volume, direction) if audible.
pub fn adjust_sound_params(l: &Listener, sx: Fixed, sy: Fixed, gamemap: i32, v: i32) -> Option<(i32, i32)> {
    let adx = l.x.wrapping_sub(sx).wrapping_abs();
    let ady = l.y.wrapping_sub(sy).wrapping_abs();
    let dist = approx_distance(adx, ady);
    if gamemap != 8 && dist > S_CLIPPING_DIST {
        return None;
    }
    let mut angle = point_to_angle2(l.x, l.y, sx, sy);
    if angle > l.angle {
        angle = angle.wrapping_sub(l.angle);
    } else {
        angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(l.angle));
    }
    let sep = NORM_SEP - (fixed_mul(S_STEREO_SWING, finesine(fine(angle))) >> FRACBITS);
    let vol = if dist < S_CLOSE_DIST {
        v
    } else if gamemap == 8 {
        let d = if dist > S_CLIPPING_DIST { S_CLIPPING_DIST } else { dist };
        15 + ((v - 15) * (S_CLIPPING_DIST.wrapping_sub(d) >> FRACBITS)) / S_ATTENUATOR
    } else {
        (v * (S_CLIPPING_DIST.wrapping_sub(dist) >> FRACBITS)) / S_ATTENUATOR
    };
    if vol > 0 {
        Some((vol, sep))
    } else {
        None
    }
}

/// Steps 1 to 3 of chapter 11 §3: is the sound audible, and with which volume and direction.
/// `v` is the sound setting × 8. A fatal error for an invalid sound number.
pub fn start_params(
    w: Option<&World>,
    listener: Option<Listener>,
    origin: SoundOrigin,
    sfx: i32,
    v: i32,
) -> Option<(i32, i32)> {
    if sfx < 1 || sfx > NUMSFX_START {
        crate::fatal(&format!("Bad sfx #: {}", sfx));
    }
    if sfx as usize >= SFX.len() {
        // sound 109 passes the check of the original but has no entry: undefined, treated as nothing happening
        return None;
    }
    let info = &SFX[sfx as usize];
    let mut volume = v;
    if info.link >= 0 {
        volume += info.volume;
        if volume < 1 {
            return None;
        }
        if volume > v {
            volume = v;
        }
    }
    let mut sep = NORM_SEP;
    if let (Some(w), Some(l)) = (w, listener) {
        let is_listener = matches!(origin, SoundOrigin::Mobj(id) if id == l.id);
        if !is_listener {
            if let Some((sx, sy)) = origin_pos(w, origin) {
                let r = adjust_sound_params(&l, sx, sy, w.gamemap, v);
                if sx == l.x && sy == l.y {
                    sep = NORM_SEP;
                } else if let Some((_, s)) = r {
                    sep = s;
                }
                match r {
                    Some((vol, _)) => volume = vol,
                    None => return None,
                }
            }
        }
    }
    Some((volume, sep))
}

/// Whether starting this sound makes a display draw (step 4), given that it is audible.
#[inline]
pub fn makes_draw(sfx: i32) -> bool {
    sfx != SFX_ITEMUP && sfx != SFX_TINK
}

/// For exact display draws: decides steps 1 to 4 of chapter 11 §3 at the moment the game starts the sound, with the
/// positions of that moment, and makes the display draw on `w.rng`. Returns whether the sound is audible, i.e. whether
/// the `SoundEvent::Start` should be queued at all (an inaudible sound is "nothing happens").
/// If the game calls this from `World::start_sound`, call `SoundSystem::set_draws_at_start(true)`.
pub fn start_draw(w: &mut World, origin: SoundOrigin, sfx: i32) -> bool {
    let listener = listener_of(w, w.players[w.consoleplayer].mo);
    match start_params(Some(w), listener, origin, sfx, sfx_volume_v()) {
        Some(_) => {
            if makes_draw(sfx) {
                w.rng.m_random();
            }
            true
        }
        None => false,
    }
}

#[derive(Clone)]
struct Channel {
    /// sound number, 0 = free
    sfx: i32,
    origin: SoundOrigin,
    vol: i32,
    sep: i32,
    data: Option<Arc<sfx::SfxData>>,
    /// samples at the rate `rate` (resampled copy), position in them
    rendered: Option<Arc<Vec<i16>>>,
    rate: u32,
    pos: usize,
    /// position in the original samples while nothing was rendered yet (fraction 0..1 of length)
    progress: f64,
}

impl Channel {
    fn free() -> Channel {
        Channel {
            sfx: 0,
            origin: SoundOrigin::None,
            vol: 0,
            sep: NORM_SEP,
            data: None,
            rendered: None,
            rate: 0,
            pos: 0,
            progress: 0.0,
        }
    }
    fn playing(&self) -> bool {
        match &self.data {
            None => false,
            Some(d) => {
                if d.samples.is_empty() {
                    return false;
                }
                match &self.rendered {
                    Some(r) => self.pos < r.len(),
                    None => self.progress < 1.0,
                }
            }
        }
    }
}

pub struct SoundSystem {
    wad: Wad,
    channels: Vec<Channel>,
    /// decoded lumps by sound number
    cache: Vec<Option<Arc<sfx::SfxData>>>,
    /// resampled copies by (sound number, rate)
    resampled: Vec<Option<(u32, Arc<Vec<i16>>)>>,
    sfx_enabled: bool,
    draws_at_start: bool,
    music: music::MusicPlayer,
    music_enabled: bool,
}

impl SoundSystem {
    /// `snd_channels` from the settings (8 at first). Sound and music are enabled.
    pub fn new(wad: &Wad, snd_channels: usize) -> SoundSystem {
        let n = snd_channels.max(1);
        SoundSystem {
            wad: wad.clone(),
            channels: vec![Channel::free(); n],
            cache: vec![None; SFX.len()],
            resampled: vec![None; SFX.len()],
            sfx_enabled: true,
            draws_at_start: false,
            music: music::MusicPlayer::new(wad),
            music_enabled: true,
        }
    }

    /// `-nosound`/`-nosfx`/`-nodraw`: the logic (and the display draws) stays, lumps aren't loaded and nothing is heard.
    pub fn set_sfx_enabled(&mut self, on: bool) {
        self.sfx_enabled = on;
    }
    /// `-nomusic`: music is selected as usual but not synthesized.
    pub fn set_music_enabled(&mut self, on: bool) {
        self.music_enabled = on;
    }
    /// See `start_draw`: if true, `process_events` makes no display draws (they were made when the sound started).
    pub fn set_draws_at_start(&mut self, on: bool) {
        self.draws_at_start = on;
    }

    /// Sound setting 0..15 (volume used is ×8).
    pub fn set_sfx_volume(&mut self, v: i32) {
        if !(0..=15).contains(&v) {
            crate::fatal(&format!("Attempt to set sfx volume at {}", v * 8));
        }
        SFX_SETTING.store(v, Ordering::Relaxed);
    }
    pub fn sfx_volume(&self) -> i32 {
        SFX_SETTING.load(Ordering::Relaxed)
    }
    /// Music setting 0..15.
    pub fn set_music_volume(&mut self, v: i32) {
        if !(0..=15).contains(&v) {
            crate::fatal(&format!("Attempt to set music volume at {}", v * 8));
        }
        self.music.set_volume(v * 8);
    }

    /// Stops all sounds (level start, loading a game, starting a recording).
    pub fn stop_all(&mut self) {
        for c in self.channels.iter_mut() {
            *c = Channel::free();
        }
    }

    /// Stops the sound of a source (an object that is removed, chapter 11 §4).
    pub fn stop_sound(&mut self, origin: SoundOrigin) {
        if let Some(c) = self.channels.iter_mut().find(|c| c.sfx != 0 && c.origin == origin) {
            *c = Channel::free();
        }
    }

    /// Drains `w.sounds` and handles them in order, with display draws on `w.rng` (unless `set_draws_at_start`).
    pub fn process_world_events(&mut self, w: &mut World) {
        let events = std::mem::take(&mut w.sounds);
        let mut rng = w.rng.clone();
        self.process_events(w, &events, &mut rng);
        w.rng.rndindex = rng.rndindex;
    }

    /// Handles the sound events of a tic, in order. The listener is the local player's body.
    pub fn process_events(&mut self, w: &World, events: &[SoundEvent], rng: &mut Rng) {
        let listener = listener_of(w, w.players[w.consoleplayer].mo);
        for e in events {
            match *e {
                SoundEvent::Start(origin, sfx) => self.start_sound(Some(w), listener, origin, sfx, rng),
                SoundEvent::Stop(origin) => self.stop_sound(origin),
            }
        }
    }

    /// A sound from nowhere (menu, messages, intermission, finale). Makes the display draw of §3 step 4.
    pub fn start_ui_sound(&mut self, sfx: i32, rng: &mut Rng) {
        self.start_sound(None, None, SoundOrigin::None, sfx, rng);
    }

    /// Chapter 11 §3. With `w`/`listener` None the sound is heard at full volume in the center.
    pub fn start_sound(
        &mut self,
        w: Option<&World>,
        listener: Option<Listener>,
        origin: SoundOrigin,
        sfx: i32,
        rng: &mut Rng,
    ) {
        let v = sfx_volume_v();
        let params = start_params(w, listener, origin, sfx, v);
        if self.draws_at_start && w.is_some() {
            // the decision and the draw were made by `start_draw` with the positions of that moment; an event exists
            // only for an audible sound, so step 5 happens even if it would be inaudible now
            match params {
                Some((vol, sep)) => self.start_on_channel(origin, sfx, vol, sep),
                None => self.stop_sound(origin),
            }
            return;
        }
        let Some((vol, sep)) = params else { return };
        // step 4: one display draw (only the pitch depends on it, and pitch is never varied)
        if makes_draw(sfx) {
            rng.m_random();
        }
        self.start_on_channel(origin, sfx, vol, sep);
    }

    /// Steps 5 to 7.
    fn start_on_channel(&mut self, origin: SoundOrigin, sfx: i32, vol: i32, sep: i32) {
        self.stop_sound(origin);
        let prio = SFX[sfx as usize].priority;
        let cnum = match self.channels.iter().position(|c| c.sfx == 0) {
            Some(i) => i,
            None => match self.channels.iter().position(|c| SFX[c.sfx as usize].priority >= prio) {
                Some(i) => i,
                None => return,
            },
        };
        let data = self.lump_data(sfx);
        self.channels[cnum] = Channel {
            sfx,
            origin,
            vol,
            sep,
            data,
            rendered: None,
            rate: 0,
            pos: 0,
            progress: 0.0,
        };
    }

    fn lump_data(&mut self, sfx: i32) -> Option<Arc<sfx::SfxData>> {
        if !self.sfx_enabled {
            return None;
        }
        let info = &SFX[sfx as usize];
        let lumpsfx = if info.link >= 0 { info.link as usize } else { sfx as usize };
        if self.cache[lumpsfx].is_none() {
            let name = format!("DS{}", SFX[lumpsfx].name);
            let Some(lump) = self.wad.lump_by_name(&name) else {
                crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_ascii_uppercase()));
            };
            self.cache[lumpsfx] = Some(Arc::new(sfx::SfxData::decode(lump)));
        }
        self.cache[lumpsfx].clone()
    }

    /// Chapter 11 §4: once per displayed picture, after the tics and before drawing. Makes no draws.
    pub fn update(&mut self, w: &World, listener: Option<MobjId>) {
        let l = listener_of(w, listener);
        let v = sfx_volume_v();
        for c in self.channels.iter_mut() {
            if c.sfx == 0 {
                continue;
            }
            if !self.sfx_enabled {
                // nothing is heard; a channel stays taken (as if its sound never ended) - no influence on draws
            } else if !c.playing() {
                *c = Channel::free();
                continue;
            }
            if let SoundOrigin::Mobj(id) = c.origin {
                if w.mobjs.get(id as usize).map_or(true, |m| m.removed) {
                    *c = Channel::free();
                    continue;
                }
            }
            let Some(l) = l else { continue };
            if matches!(c.origin, SoundOrigin::Mobj(id) if id == l.id) {
                continue;
            }
            let Some((sx, sy)) = origin_pos(w, c.origin) else { continue };
            match adjust_sound_params(&l, sx, sy, w.gamemap, v) {
                Some((vol, sep)) => {
                    c.vol = vol;
                    c.sep = sep;
                }
                None => *c = Channel::free(),
            }
        }
    }

    /// Number of channels with a sound (for tests / debugging).
    pub fn active_channels(&self) -> Vec<(usize, i32, i32, i32)> {
        self.channels
            .iter()
            .enumerate()
            .filter(|(_, c)| c.sfx != 0)
            .map(|(i, c)| (i, c.sfx, c.vol, c.sep))
            .collect()
    }

    // ---------------------------------------------------------------- music

    /// Starts a music track by name as in `music.json` ("e1m1", "runnin"; a "D_" in front is accepted).
    /// Same track already playing: nothing happens. Missing lump: fatal error.
    pub fn play_music(&mut self, name: &str, looping: bool) {
        let mut n = name.to_ascii_lowercase();
        if n.starts_with("d_") {
            n = n[2..].to_string();
        }
        if n == "intro" && self.wad.check_num("D_INTROA").is_some() {
            n = "introa".to_string();
        }
        if self.music.current_name() == Some(n.as_str()) {
            return;
        }
        let lumpname = format!("D_{}", n);
        let Some(lump) = self.wad.lump_by_name(&lumpname) else {
            crate::fatal(&format!("W_GetNumForName: {} not found!", lumpname.to_ascii_uppercase()));
        };
        let lump = lump.to_vec();
        self.music.start(&n, &lump, looping);
    }

    /// Starts a music track by its number in `music.json` (1..67; fatal otherwise).
    pub fn play_music_num(&mut self, num: i32, looping: bool) {
        if num < 1 || num > 67 {
            crate::fatal(&format!("Bad music number {}", num));
        }
        let name = crate::data::MUSIC_NAMES[num as usize];
        self.play_music(name, looping);
    }

    pub fn stop_music(&mut self) {
        self.music.stop();
    }

    /// Game pause: halts the music clock; melodic notes are silenced, percussion fades out.
    pub fn pause_music(&mut self, paused: bool) {
        self.music.set_paused(paused);
    }

    pub fn music_playing(&self) -> Option<&str> {
        self.music.current_name()
    }

    // ---------------------------------------------------------------- mixing

    /// Window output: sound effects and music, interleaved 16-bit stereo at `rate` frames per second.
    pub fn mix(&mut self, out: &mut [i16], rate: u32) {
        let frames = out.len() / 2;
        let mut acc = vec![0i32; frames * 2];
        self.mix_sfx_into(&mut acc, rate);
        if self.music_enabled {
            self.music.render(&mut acc, rate);
        }
        for (o, a) in out.iter_mut().zip(acc.iter()) {
            *o = (*a).clamp(-32768, 32767) as i16;
        }
    }

    /// Only the sound effects (for `-audioout`), interleaved 16-bit stereo.
    pub fn mix_sfx(&mut self, out: &mut [i16], rate: u32) {
        let frames = out.len() / 2;
        let mut acc = vec![0i32; frames * 2];
        self.mix_sfx_into(&mut acc, rate);
        for (o, a) in out.iter_mut().zip(acc.iter()) {
            *o = (*a).clamp(-32768, 32767) as i16;
        }
    }

    fn mix_sfx_into(&mut self, acc: &mut [i32], rate: u32) {
        let frames = acc.len() / 2;
        let nch = self.channels.len().min(AUDIBLE_CHANNELS);
        for ci in 0..nch {
            if self.channels[ci].sfx == 0 || !self.channels[ci].playing() {
                continue;
            }
            // resampled copy at this rate
            if self.channels[ci].rate != rate || self.channels[ci].rendered.is_none() {
                let sfx = self.channels[ci].sfx as usize;
                let info = &SFX[sfx];
                let lumpsfx = if info.link >= 0 { info.link as usize } else { sfx };
                let r = match &self.resampled[lumpsfx] {
                    Some((rr, v)) if *rr == rate => v.clone(),
                    _ => {
                        let d = self.channels[ci].data.as_ref().unwrap();
                        let v = Arc::new(d.resample(rate));
                        self.resampled[lumpsfx] = Some((rate, v.clone()));
                        v
                    }
                };
                let c = &mut self.channels[ci];
                // keep the progress when the rate changes
                let prog = match &c.rendered {
                    Some(old) if !old.is_empty() => c.pos as f64 / old.len() as f64,
                    _ => c.progress,
                };
                c.pos = (prog * r.len() as f64) as usize;
                c.rendered = Some(r);
                c.rate = rate;
            }
            let c = &mut self.channels[ci];
            let vol = c.vol.clamp(0, 127);
            let sep = c.sep.clamp(0, 254);
            let left = (254 - sep) * vol / 127;
            let right = sep * vol / 127;
            let r = c.rendered.as_ref().unwrap();
            let n = (r.len() - c.pos).min(frames);
            for i in 0..n {
                let s = r[c.pos + i] as i32;
                acc[2 * i] += s * left / 255;
                acc[2 * i + 1] += s * right / 255;
            }
            c.pos += n;
        }
    }
}

#[cfg(test)]
mod tests;

/// `-soundtest <iwad> <out.wav>`: a few sounds and some music into a WAV at 44100 Hz, plus `<out>.sfx11k.wav` made
/// with `AudioOut` (sound effects only, 11025 Hz).
pub fn soundtest(iwad: &str, out: &str) {
    let mut wad = Wad::default();
    if let Err(e) = wad.add_file(iwad) {
        crate::fatal(&e);
    }
    let commercial = wad.check_num("MAP01").is_some();
    let mut snd = SoundSystem::new(&wad, 8);
    let mut rng = Rng::default();
    let song = if commercial { "runnin" } else { "e1m1" };
    snd.play_music(song, true);
    let rate = 44100u32;
    let per_tic = rate as usize / 35;
    let mut w = wav::WavWriter::create(out, rate).unwrap_or_else(|e| crate::fatal(&format!("{}: {}", out, e)));
    let plan: Vec<(usize, i32)> = [(10, 1), (40, 2), (70, 4), (100, 23), (100, 24), (140, 33), (170, 52), (200, 88), (230, 108)]
        .iter()
        .copied()
        .filter(|&(_, s)| wad.check_num(&format!("DS{}", SFX[s as usize].name)).is_some())
        .collect();
    let mut buf = vec![0i16; per_tic * 2];
    for tic in 0..35 * 20 {
        for &(t, s) in plan.iter() {
            if t == tic {
                snd.start_ui_sound(s, &mut rng);
            }
        }
        if tic == 35 * 12 {
            snd.pause_music(true);
        }
        if tic == 35 * 13 {
            snd.pause_music(false);
        }
        snd.mix(&mut buf, rate);
        w.write(&buf);
    }
    w.finish().unwrap();
    println!("wrote {} (display draws: {})", out, rng.rndindex);

    // sound effects only via AudioOut at 11025
    let out2 = format!("{}.sfx11k.wav", out);
    let mut snd = SoundSystem::new(&wad, 8);
    let mut ao = AudioOut::create(&out2).unwrap_or_else(|e| crate::fatal(&format!("{}: {}", out2, e)));
    snd.play_music(song, true); // must not be heard in -audioout
    for tic in 0..35 * 5 {
        for &(t, s) in plan.iter() {
            if t == tic {
                snd.start_ui_sound(s, &mut rng);
            }
        }
        ao.push_picture(&mut snd);
    }
    ao.finish().unwrap();
    println!("wrote {}", out2);
}

/// The window layer shares the system with its audio callback thread (e.g. in an `Arc<Mutex<_>>`).
#[allow(dead_code)]
fn _assert_send() {
    fn f<T: Send>() {}
    f::<SoundSystem>();
}
