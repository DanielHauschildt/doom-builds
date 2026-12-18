//! Deciding which sounds play (chapter 11 §1-5). No output here: the platform layer
//! reads `SoundState` and mixes.
use crate::data::tables::*;
use crate::fixed::*;
use crate::game::{Game, GameMode, Id};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin { None, Mobj(Id), Sector(usize), Button(usize) }

#[derive(Clone, Copy, Debug)]
pub struct Channel {
    pub origin: Origin,
    pub sfx: usize,
    pub priority: i32,
    pub vol: i32,
    pub sep: i32,
    pub pitch: i32,
    /// Increased every time a new sound starts on this channel.
    pub serial: u32,
    pub playing: bool,
}

impl Default for Channel {
    fn default() -> Self { Channel { origin: Origin::None, sfx: 0, priority: 0, vol: 0, sep: 128, pitch: 128, serial: 0, playing: false } }
}

pub struct SoundState {
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub channels: Vec<Channel>,
    pub pitch_shift: bool,
    /// Track wanted now (index into MUSIC) and whether it loops.
    pub music: Option<(usize, bool)>,
    pub music_paused: bool,
    /// Number of times a different track was started (so the platform sees restarts).
    pub music_serial: u32,
    /// Length in samples of each sound lump's data (set by platform, used to free channels headless).
    pub serial_counter: u32,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState { sfx_volume: 8, music_volume: 8, channels: vec![Channel::default(); 8], pitch_shift: false, music: None, music_paused: false, music_serial: 0, serial_counter: 0 }
    }
}

impl SoundState {
    pub fn set_channels(&mut self, n: usize) { self.channels = vec![Channel::default(); n.max(1)]; }
    pub fn stop_all(&mut self) { for c in self.channels.iter_mut() { c.playing = false; } }
}

fn origin_pos(g: &Game, o: Origin) -> Option<(Fixed, Fixed)> {
    match o {
        Origin::None => None,
        Origin::Mobj(id) => { let m = &g.level.mobjs[id]; Some((m.x, m.y)) }
        Origin::Sector(s) => Some(g.level.m.sectors[s].soundorg),
        Origin::Button(i) => {
            let x = if i + 1 < g.level.buttons.len() { g.level.buttons[i + 1].btimer } else { 0 };
            Some((x, 0))
        }
    }
}

fn listener(g: &Game) -> Option<Id> {
    g.view_object(g.consoleplayer)
}

/// §2: returns (audible, vol, sep). `start` selects the centering rule of §3 step 2.
fn adjust(g: &Game, lis: Id, sx: Fixed, sy: Fixed, start: bool) -> (bool, i32, i32) {
    let l = &g.level.mobjs[lis];
    let adx = (l.x.wrapping_sub(sx)).wrapping_abs();
    let ady = (l.y.wrapping_sub(sy)).wrapping_abs();
    let approx = adx.wrapping_add(ady).wrapping_sub((if adx < ady { adx } else { ady }) >> 1);
    let map8 = g.map == 8;
    let v = g.sound.sfx_volume * 8;
    if !map8 && approx > 1200 * FRACUNIT { return (false, 0, 128); }
    // direction
    let mut angle = point_to_angle2(l.x, l.y, sx, sy);
    if angle > l.angle { angle = angle.wrapping_sub(l.angle); } else { angle = angle.wrapping_add(0xffffffffu32.wrapping_sub(l.angle)); }
    let sep = 128 - (fmul(96 * FRACUNIT, finesine((angle >> 19) as usize)) >> 16);
    let sep = if start && sx == l.x && sy == l.y { 128 } else { sep };
    let vol = if approx < 200 * FRACUNIT { v } else if map8 {
        let a = if approx > 1200 * FRACUNIT { 1200 * FRACUNIT } else { approx };
        15 + ((v - 15) * ((1200 * FRACUNIT - a) >> 16)) / 1000
    } else {
        (v * ((1200 * FRACUNIT - approx) >> 16)) / 1000
    };
    (vol > 0, vol, sep)
}

pub fn start_sound_at(g: &mut Game, origin: Origin, sfx: i32) {
    if sfx < 1 || sfx > 108 { crate::fatal(&format!("Bad sfx #: {}", sfx)); }
    let sfx = sfx as usize;
    let mut sfx_id = sfx;
    let mut volume = g.sound.sfx_volume * 8;
    let mut pitch = 128;
    let mut priority = SOUNDS[sfx].priority;
    if SOUNDS[sfx].link >= 0 {
        pitch = SOUNDS[sfx].pitch;
        priority = SOUNDS[sfx].priority;
        volume += SOUNDS[sfx].volume;
        if volume < 1 { return; }
        if volume > g.sound.sfx_volume * 8 { volume = g.sound.sfx_volume * 8; }
        sfx_id = SOUNDS[sfx].link as usize;
    }
    let lis = listener(g);
    let mut sep = 128;
    let is_listener = matches!(origin, Origin::Mobj(id) if Some(id) == lis);
    if origin != Origin::None && !is_listener {
        let Some(l) = lis else { return };
        let (sx, sy) = origin_pos(g, origin).unwrap();
        let (aud, v, s) = adjust(g, l, sx, sy, true);
        if !aud { return; }
        volume = v;
        sep = s;
    }
    if sfx as i32 != SFX_ITEMUP && sfx as i32 != SFX_TINK {
        let r = g.rng.m();
        if g.sound.pitch_shift {
            if (SFX_SAWUP..=SFX_SAWHIT).contains(&(sfx as i32)) { pitch += 8 - (r & 15); } else { pitch += 16 - (r & 31); }
        }
    }
    pitch = pitch.clamp(0, 255);
    // §3 step 5
    for c in g.sound.channels.iter_mut() {
        if c.playing && c.origin == origin { c.playing = false; break; }
    }
    // step 6
    let n = g.sound.channels.len();
    let mut ch = g.sound.channels.iter().position(|c| !c.playing);
    if ch.is_none() {
        ch = g.sound.channels.iter().position(|c| c.priority >= priority);
    }
    let Some(ch) = ch else { return };
    let _ = n;
    g.sound.serial_counter = g.sound.serial_counter.wrapping_add(1);
    g.sound.channels[ch] = Channel { origin, sfx: sfx_id, priority, vol: volume, sep, pitch, serial: g.sound.serial_counter, playing: true };
}

pub fn stop_sound(g: &mut Game, origin: Origin) {
    for c in g.sound.channels.iter_mut() {
        if c.playing && c.origin == origin { c.playing = false; break; }
    }
}

/// §4: called once per displayed picture (not during a melt). `finished(ch, serial)` tells
/// whether the platform has played the sound to its end.
pub fn update_sounds(g: &mut Game, finished: &dyn Fn(usize, u32) -> bool) {
    let lis = listener(g);
    for i in 0..g.sound.channels.len() {
        let c = g.sound.channels[i];
        if !c.playing { continue; }
        if finished(i, c.serial) { g.sound.channels[i].playing = false; continue; }
        if c.origin == Origin::None { continue; }
        if matches!(c.origin, Origin::Mobj(id) if Some(id) == lis) { continue; }
        let Some(l) = lis else { continue };
        let (sx, sy) = origin_pos(g, c.origin).unwrap();
        let (aud, v, s) = adjust(g, l, sx, sy, false);
        if !aud { g.sound.channels[i].playing = false; } else { g.sound.channels[i].vol = v; g.sound.channels[i].sep = s; }
    }
}

/// Stops all sounds and chooses the level's music (chapter 03 §3 step 3).
pub fn level_start(g: &mut Game) {
    g.sound.stop_all();
    let m = if g.gamemode == GameMode::Commercial {
        let idx = 33 + g.map as usize - 1; // runnin is index 33
        if g.map < 1 || idx > 67 { crate::fatal("Bad music number"); }
        idx
    } else if g.episode < 4 {
        ((g.episode - 1) * 9 + g.map) as usize
    } else {
        const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
        music_num(E4[(g.map as usize).clamp(1, 9) - 1])
    };
    g.sound.music_paused = false;
    change_music(g, m, true);
}

pub fn music_num(name: &str) -> usize { MUSIC.iter().position(|m| *m == name).unwrap_or(0) }

pub fn change_music(g: &mut Game, m: usize, looping: bool) {
    if m < 1 || m > 67 { crate::fatal(&format!("Bad music number {}", m)); }
    if let Some((cur, _)) = g.sound.music { if cur == m { return; } }
    let name = format!("D_{}", MUSIC[m].to_uppercase());
    if g.wad.check(&name).is_none() { crate::fatal(&format!("W_GetNumForName: {} not found!", name)); }
    g.sound.music = Some((m, looping));
    g.sound.music_serial = g.sound.music_serial.wrapping_add(1);
}

impl Game {
    pub fn start_sound(&mut self, origin: Option<Id>, sfx: i32) {
        let o = match origin { Some(id) => Origin::Mobj(id), None => Origin::None };
        start_sound_at(self, o, sfx);
    }
}
