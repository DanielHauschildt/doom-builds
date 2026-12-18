//! Sound channel logic (chapter 11 §1–§5). Pure logic; the mixer lives in `crate::audio`,
//! the SDL output in `crate::platform::audio`.
//!
//! The logic produces a queue of [`SndCmd`] (drained once per picture by the output layer, or
//! by the headless loop via [`SoundState::drain_commands`]) and a music request
//! ([`MusicStatus`]) that the output polls. The output reports ended voices through
//! [`SoundState::voice_finished`]. Nothing here changes the game state; the only effect on
//! the rest of the program is the display draw of §3 step 4.
use super::fixed::*;
use super::*;

pub const S_CLIPPING_DIST: Fixed = 1200 * FRACUNIT;
pub const S_CLOSE_DIST: Fixed = 200 * FRACUNIT;
pub const S_ATTENUATOR: i32 = 1000;
pub const NORM_SEP: i32 = 128;
/// Only the first 16 channels can be heard (§1).
pub const MAX_AUDIBLE_CHANNELS: usize = 16;
/// The queue is cut off beyond this (nobody drains it, e.g. headless).
const MAX_QUEUE: usize = 1024;

const SFX_ITEMUP: i32 = 32;
const SFX_TINK: i32 = 87;
const NUMSFX: i32 = 109;
const NUMMUSIC: usize = 67;

/// Commands for the output layer. `vol` is 0..127, `sep` the direction 0..254 (128 = center).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SndCmd {
    /// Start sound `sfx` (the sound whose lump is played, link resolved) on `ch`.
    Start { ch: usize, handle: u32, sfx: usize, vol: i32, sep: i32 },
    Update { ch: usize, handle: u32, vol: i32, sep: i32 },
    Stop { ch: usize, handle: u32 },
    /// Stop every voice (the queue overflowed; earlier commands were dropped).
    StopAll,
}

/// What music should play. The output compares `serial` to notice a new track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MusicStatus {
    pub serial: u32,
    /// lump number of the `D_` lump, None = no music
    pub lump: Option<usize>,
    pub looping: bool,
    pub paused: bool,
    /// 0..127
    pub volume: i32,
}

#[derive(Debug, Clone, Copy)]
struct Channel {
    sfx: i32,
    origin: SndOrigin,
    handle: u32,
    /// the voice ended (or never sounded); the next update frees the channel
    done: bool,
    vol: i32,
    sep: i32,
}

#[derive(Debug, Clone)]
pub struct SoundState {
    channels: Vec<Option<Channel>>,
    /// 0..127 (setting × 8)
    pub sfx_volume: i32,
    /// 0..127 (setting × 8)
    pub music_volume: i32,
    /// True when an output plays sound effects: a missing lump is then fatal (§6.1).
    pub sfx_enabled: bool,
    /// Music number (index in `music.json`) playing, 0 = none.
    pub mus_playing: usize,
    pub music: MusicStatus,
    cmds: Vec<SndCmd>,
    next_handle: u32,
    /// per sound: Some(valid) once its lump was looked at
    lump_valid: Vec<Option<bool>>,
}

impl Default for SoundState {
    fn default() -> Self {
        SoundState {
            channels: vec![None; 8],
            sfx_volume: 64,
            music_volume: 64,
            sfx_enabled: false,
            mus_playing: 0,
            music: MusicStatus { volume: 64, ..Default::default() },
            cmds: Vec::new(),
            next_handle: 1,
            lump_valid: Vec::new(),
        }
    }
}

impl SoundState {
    /// Setting `snd_channels`; call before the first level. Stops all sounds.
    pub fn set_num_channels(&mut self, n: usize) {
        let n = n.max(1);
        for c in 0..self.channels.len() {
            self.stop_channel(c);
        }
        self.channels = vec![None; n];
    }
    pub fn num_channels(&self) -> usize {
        self.channels.len()
    }
    /// Take all commands made since the last call (output layer or headless loop, once per picture).
    pub fn drain_commands(&mut self) -> Vec<SndCmd> {
        std::mem::take(&mut self.cmds)
    }
    /// Feedback from the output: the voice with this handle reached its end.
    pub fn voice_finished(&mut self, handle: u32) {
        for c in self.channels.iter_mut().flatten() {
            if c.handle == handle {
                c.done = true;
            }
        }
    }
    /// (sfx, origin) of a busy channel; for tests and debugging.
    pub fn channel_info(&self, ch: usize) -> Option<(i32, SndOrigin)> {
        self.channels.get(ch).copied().flatten().map(|c| (c.sfx, c.origin))
    }

    fn push(&mut self, c: SndCmd) {
        if self.cmds.len() >= MAX_QUEUE {
            // Nobody drains: forget the old commands. Voices whose start was dropped will never
            // report their end, so their channels end here (output only; no influence on draws).
            self.cmds.clear();
            self.cmds.push(SndCmd::StopAll);
            for c in self.channels.iter_mut().flatten() {
                c.done = true;
            }
        }
        self.cmds.push(c);
    }

    fn stop_channel(&mut self, cnum: usize) {
        if let Some(c) = self.channels[cnum].take() {
            if !c.done && cnum < MAX_AUDIBLE_CHANNELS {
                self.push(SndCmd::Stop { ch: cnum, handle: c.handle });
            }
        }
    }
}

/// Volume and direction of a source for the listener (§2.2, §2.3). None = not audible.
pub fn adjust_sound_params(
    lx: Fixed,
    ly: Fixed,
    langle: Angle,
    sx: Fixed,
    sy: Fixed,
    sfx_volume: i32,
    gamemap: i32,
) -> (bool, i32, i32) {
    let mut dist = approx_dist(lx.wrapping_sub(sx), ly.wrapping_sub(sy));
    if gamemap != 8 && dist > S_CLIPPING_DIST {
        return (false, 0, NORM_SEP);
    }
    let mut angle = point_to_angle2(lx, ly, sx, sy);
    if angle > langle {
        angle = angle.wrapping_sub(langle);
    } else {
        angle = angle.wrapping_add(0xffff_ffffu32.wrapping_sub(langle));
    }
    let sep = 128 - (fmul(96 * FRACUNIT, finesine(fine(angle))) >> FRACBITS);
    let vol = if dist < S_CLOSE_DIST {
        sfx_volume
    } else if gamemap == 8 {
        if dist > S_CLIPPING_DIST {
            dist = S_CLIPPING_DIST;
        }
        15 + ((sfx_volume - 15) * ((S_CLIPPING_DIST - dist) >> FRACBITS)) / S_ATTENUATOR
    } else {
        (sfx_volume * ((S_CLIPPING_DIST.wrapping_sub(dist)) >> FRACBITS)) / S_ATTENUATOR
    };
    (vol > 0, vol, sep)
}

impl Game {
    /// Position of a sound source (§1, chapter 08 §10 / decision 29 for switches).
    fn snd_origin_pos(&self, o: SndOrigin) -> Option<(Fixed, Fixed)> {
        match o {
            SndOrigin::None => None,
            SndOrigin::Mobj(m) => self.lvl.mobjs.get(m).map(|m| (m.x, m.y)),
            SndOrigin::Sector(s) => self.lvl.sectors.get(s).map(|s| (s.soundorg_x, s.soundorg_y)),
            SndOrigin::Button(i) => Some((if i + 1 < self.lvl.buttons.len() { self.lvl.buttons[i + 1].btimer } else { 0 }, 0)),
        }
    }

    /// The listener's body: (object number, x, y, angle).
    fn snd_listener(&self) -> Option<(usize, Fixed, Fixed, Angle)> {
        let id = self.players[self.consoleplayer].mo?;
        let m = self.lvl.mobjs.get(id)?;
        Some((id, m.x, m.y, m.angle))
    }

    /// Is this source the listener itself or nowhere (§2.1)?
    fn snd_is_full(&self, o: SndOrigin, listener: Option<(usize, Fixed, Fixed, Angle)>) -> bool {
        match o {
            SndOrigin::None => true,
            SndOrigin::Mobj(m) => listener.map_or(true, |l| l.0 == m),
            _ => listener.is_none(),
        }
    }

    fn sfx_lump_name(&self, sfx: usize) -> String {
        format!("DS{}", self.info.sfx[sfx].name.to_ascii_uppercase())
    }

    /// The sound whose lump is played for `sfx` (§6.1: a linked sound uses the other one's lump).
    pub fn sfx_lump_sound(&self, sfx: usize) -> usize {
        match self.info.sfx.get(sfx).and_then(|s| s.link) {
            Some(l) => l,
            None => sfx,
        }
    }

    /// §3
    pub fn s_start_sound(&mut self, origin: SndOrigin, sfx: i32) {
        if sfx < 1 || sfx > NUMSFX {
            self.fatal(&format!("Bad sfx #: {}", sfx));
        }
        // sound 109 lies beyond the table: treated as a silent sound without link, priority 0
        let info = self.info.sfx.get(sfx as usize).cloned();
        let sfx_prio = info.as_ref().map_or(0, |s| s.priority);
        let mut volume = self.snd.sfx_volume;
        // 1
        if let Some(s) = info.as_ref() {
            if s.link.is_some() {
                volume += s.volume;
                if volume < 1 {
                    return;
                }
                if volume > self.snd.sfx_volume {
                    volume = self.snd.sfx_volume;
                }
            }
        }
        // 2, 3
        let listener = self.snd_listener();
        let mut sep = NORM_SEP;
        if !self.snd_is_full(origin, listener) {
            let (lid, lx, ly, la) = listener.unwrap();
            let _ = lid;
            let (sx, sy) = self.snd_origin_pos(origin).unwrap_or((lx, ly));
            let (audible, v, s) = adjust_sound_params(lx, ly, la, sx, sy, self.snd.sfx_volume, self.gamemap);
            volume = v;
            sep = s;
            if sx == lx && sy == ly {
                sep = NORM_SEP;
            }
            if !audible {
                return;
            }
        }
        // 4: one display draw (pitch; decision 13: pitch is never varied)
        if sfx != SFX_ITEMUP && sfx != SFX_TINK {
            let _ = self.m_random();
        }
        // 5
        self.s_stop_sound(origin);
        // 6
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
                let ps = self.snd.channels[c].unwrap().sfx;
                let p = self.info.sfx.get(ps as usize).map_or(0, |s| s.priority);
                if p >= sfx_prio {
                    cnum = c;
                    break;
                }
            }
            if cnum == n {
                return;
            }
            self.snd.stop_channel(cnum);
        }
        // 7
        let lumpsfx = if info.is_some() { self.sfx_lump_sound(sfx as usize) } else { usize::MAX };
        let valid = self.sfx_valid(lumpsfx);
        let handle = self.snd.next_handle;
        self.snd.next_handle = self.snd.next_handle.wrapping_add(1).max(1);
        self.snd.channels[cnum] = Some(Channel { sfx, origin, handle, done: !valid, vol: volume, sep });
        if valid && cnum < MAX_AUDIBLE_CHANNELS {
            self.snd.push(SndCmd::Start { ch: cnum, handle, sfx: lumpsfx, vol: volume, sep });
        }
    }

    /// Lump check of §6.1 (cached). A missing lump is fatal if sound effects are on.
    fn sfx_valid(&mut self, lumpsfx: usize) -> bool {
        if lumpsfx >= self.info.sfx.len() {
            return false;
        }
        if self.snd.lump_valid.len() < self.info.sfx.len() {
            self.snd.lump_valid.resize(self.info.sfx.len(), None);
        }
        if let Some(v) = self.snd.lump_valid[lumpsfx] {
            return v;
        }
        let name = self.sfx_lump_name(lumpsfx);
        let v = match self.wad.get(&name) {
            Some(l) => crate::audio::ds::is_valid(l),
            None => {
                if self.snd.sfx_enabled {
                    self.fatal(&format!("W_GetNumForName: {} not found!", name));
                }
                // not cached: with sound switched on later, the error still comes
                return false;
            }
        };
        self.snd.lump_valid[lumpsfx] = Some(v);
        v
    }

    /// Stop the sound of this source (the lowest channel; there is at most one).
    pub fn s_stop_sound(&mut self, origin: SndOrigin) {
        for c in 0..self.snd.channels.len() {
            if let Some(ch) = self.snd.channels[c] {
                if ch.origin == origin {
                    self.snd.stop_channel(c);
                    break;
                }
            }
        }
    }

    /// A level is loaded (also from a saved game or for a recording): all sounds stop, the
    /// level's music starts (§4, §5.2).
    pub fn s_start_level(&mut self) {
        for c in 0..self.snd.channels.len() {
            self.snd.stop_channel(c);
        }
        self.snd.music.paused = false;
        let mnum: i64 = if self.is_doom2() {
            self.music_index("runnin") as i64 + self.gamemap as i64 - 1
        } else if self.gameepisode < 4 {
            self.music_index("e1m1") as i64 + (self.gameepisode as i64 - 1) * 9 + self.gamemap as i64 - 1
        } else {
            const SPMUS: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            match SPMUS.get((self.gamemap - 1).max(0) as usize) {
                Some(n) => self.music_index(n) as i64,
                None => self.fatal(&format!("Bad music number {}", self.gamemap)),
            }
        };
        self.s_change_music_num(mnum, true);
    }

    fn music_index(&self, name: &str) -> usize {
        match self.info.music.iter().position(|m| m.eq_ignore_ascii_case(name)) {
            Some(i) => i,
            None => self.fatal(&format!("Bad music name {}", name)),
        }
    }

    /// Pause: only the music halts (§4, §5.1).
    pub fn s_pause_sound(&mut self) {
        if self.snd.mus_playing != 0 && !self.snd.music.paused {
            self.snd.music.paused = true;
        }
    }
    pub fn s_resume_sound(&mut self) {
        if self.snd.mus_playing != 0 && self.snd.music.paused {
            self.snd.music.paused = false;
        }
    }

    /// §5.1. `name` as in `music.json` (without `D_`).
    pub fn s_change_music(&mut self, name: &str, looping: bool) {
        let n = match self.info.music.iter().position(|m| m.eq_ignore_ascii_case(name)) {
            Some(i) => i as i64,
            None => -1,
        };
        self.s_change_music_num(n, looping);
    }

    /// Change music by number in `music.json` (1..=67), e.g. for the music cheat.
    pub fn s_change_music_num(&mut self, mut n: i64, looping: bool) {
        if n < 1 || n > NUMMUSIC as i64 || n as usize >= self.info.music.len() {
            self.fatal(&format!("Bad music number {}", n));
        }
        // FM synthesis: `intro` becomes `introa` if the game file has it
        if self.info.music[n as usize] == "intro" && self.wad.find("D_INTROA").is_some() {
            if let Some(i) = self.info.music.iter().position(|m| m == "introa") {
                n = i as i64;
            }
        }
        let n = n as usize;
        if self.snd.mus_playing == n {
            return;
        }
        let lname = format!("D_{}", self.info.music[n].to_ascii_uppercase());
        let Some(lump) = self.wad.find(&lname) else { self.fatal(&format!("W_GetNumForName: {} not found!", lname)) };
        self.snd.mus_playing = n;
        let m = &mut self.snd.music;
        m.serial = m.serial.wrapping_add(1);
        m.lump = Some(lump);
        m.looping = looping;
        m.paused = false;
    }

    /// 0..=15
    pub fn s_set_sfx_volume(&mut self, v: i32) {
        let v = v * 8;
        if !(0..=127).contains(&v) {
            self.fatal(&format!("Attempt to set sfx volume at {}", v));
        }
        self.snd.sfx_volume = v;
    }
    /// 0..=15
    pub fn s_set_music_volume(&mut self, v: i32) {
        let v = v * 8;
        if !(0..=127).contains(&v) {
            self.fatal(&format!("Attempt to set music volume at {}", v));
        }
        self.snd.music_volume = v;
        self.snd.music.volume = v;
    }

    /// Volume and direction of all sounds for the listener (chapter 01 §3.5 step 3, chapter 11 §4);
    /// once per picture, not during a screen melt. Makes no draws.
    pub fn s_update_sounds(&mut self) {
        let listener = self.snd_listener();
        for cnum in 0..self.snd.channels.len() {
            let Some(c) = self.snd.channels[cnum] else { continue };
            if c.done {
                self.snd.channels[cnum] = None;
                continue;
            }
            let mut volume = self.snd.sfx_volume;
            if let Some(s) = self.info.sfx.get(c.sfx as usize) {
                if s.link.is_some() {
                    volume += s.volume;
                    if volume < 1 {
                        self.snd.stop_channel(cnum);
                        continue;
                    }
                }
            }
            if self.snd_is_full(c.origin, listener) {
                continue;
            }
            let (_, lx, ly, la) = listener.unwrap();
            let (sx, sy) = self.snd_origin_pos(c.origin).unwrap_or((lx, ly));
            let (audible, vol, sep) = adjust_sound_params(lx, ly, la, sx, sy, self.snd.sfx_volume, self.gamemap);
            if !audible {
                self.snd.stop_channel(cnum);
            } else if vol != c.vol || sep != c.sep {
                let ch = self.snd.channels[cnum].as_mut().unwrap();
                ch.vol = vol;
                ch.sep = sep;
                if cnum < MAX_AUDIBLE_CHANNELS {
                    self.snd.push(SndCmd::Update { ch: cnum, handle: c.handle, vol, sep });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{ds, mixer::Mixer, music};
    use std::sync::Arc;

    fn iwad(n: u32) -> Option<String> {
        let p = format!("{}/spec/iwads/freedoom{}.wad", std::env::var("HOME").ok()?, n);
        std::path::Path::new(&p).is_file().then_some(p)
    }

    fn game(n: u32, demo: &str, tics: usize) -> Option<Game> {
        let p = iwad(n)?;
        let args = vec!["-iwad".to_string(), p.clone(), "-playdemo".into(), demo.into()];
        let mut g = Game::new(Options { args }, &p).ok()?;
        g.d_startup();
        for _ in 0..tics {
            g.netcmds = Default::default();
            g.g_ticker();
        }
        Some(g)
    }

    fn listener(g: &Game) -> usize {
        g.players[g.consoleplayer].mo.unwrap()
    }

    /// Put the sound origin of sector `s` at distance `d` (units) east of the listener.
    fn place(g: &mut Game, s: usize, d: i32) {
        let l = listener(g);
        let (x, y) = (g.lvl.mobjs[l].x, g.lvl.mobjs[l].y);
        g.lvl.sectors[s].soundorg_x = x + d * FRACUNIT;
        g.lvl.sectors[s].soundorg_y = y;
    }

    #[test]
    fn distance_and_draws() {
        let Some(mut g) = game(1, "demo1", 40) else { return };
        g.snd.set_num_channels(8);
        g.snd.drain_commands();
        let pistol = g.info.sfx_num("pistol") as i32;
        place(&mut g, 0, 1200 - 16);
        let r = g.rng.clone();
        g.s_start_sound(SndOrigin::Sector(0), pistol);
        assert_eq!(g.rng.rnd, (r.rnd + 1) & 0xff, "audible sound makes one draw");
        assert_eq!(g.snd.channel_info(0).map(|c| c.0), Some(pistol));
        place(&mut g, 1, 1200 - 15);
        let r = g.rng.clone();
        g.s_start_sound(SndOrigin::Sector(1), pistol);
        assert_eq!(g.rng.rnd, r.rnd, "inaudible: no draw");
        assert_eq!(g.snd.channel_info(1), None);
        // itemup makes no draw
        let r = g.rng.clone();
        g.s_start_sound(SndOrigin::None, 32);
        assert_eq!(g.rng.rnd, r.rnd);
        // the update stops a sound that went out of range
        place(&mut g, 0, 1300);
        g.s_update_sounds();
        assert_eq!(g.snd.channel_info(0), None);
        let cmds = g.snd.drain_commands();
        assert!(matches!(cmds.last(), Some(SndCmd::Stop { ch: 0, .. })), "{:?}", cmds);
        // on map 8 it would stay at volume 15
        let (a, v, _) = adjust_sound_params(0, 0, 0, 5000 * FRACUNIT, 0, 64, 8);
        assert!(a && v == 15);
        let (a, v, _) = adjust_sound_params(0, 0, 0, 700 * FRACUNIT, 0, 64, 1);
        assert!(a && v == 64 * 500 / 1000);
    }

    #[test]
    fn priority_same_source_and_removal() {
        let Some(mut g) = game(1, "demo1", 40) else { return };
        g.snd.set_num_channels(3);
        for s in 0..4 {
            place(&mut g, s, 10);
        }
        let pistol = g.info.sfx_num("pistol") as i32; // 64
        let itemup = g.info.sfx_num("itemup") as i32; // 78
        let pldeth = g.info.sfx_num("pldeth") as i32; // 32
        let prio = |g: &Game, s: i32| g.info.sfx[s as usize].priority;
        assert!(prio(&g, pldeth) < prio(&g, pistol) && prio(&g, pistol) < prio(&g, itemup));
        g.s_start_sound(SndOrigin::Sector(0), pistol);
        g.s_start_sound(SndOrigin::Sector(1), pldeth);
        g.s_start_sound(SndOrigin::Sector(2), itemup);
        // same source: the old one stops, the lowest free channel is taken
        g.s_start_sound(SndOrigin::Sector(0), pldeth);
        assert_eq!(g.snd.channel_info(0), Some((pldeth, SndOrigin::Sector(0))));
        // all busy: the lowest channel with priority number >= the new one's
        g.s_start_sound(SndOrigin::Sector(3), pistol);
        assert_eq!(g.snd.channel_info(2), Some((pistol, SndOrigin::Sector(3))));
        // nothing as unimportant: dropped (the draw still happens)
        let r = g.rng.clone();
        let oof = g.info.sfx_num("oof") as i32;
        g.s_start_sound(SndOrigin::None, oof);
        assert_eq!(g.rng.rnd, (r.rnd + 1) & 0xff);
        assert!((0..3).all(|c| g.snd.channel_info(c).map(|x| x.1) != Some(SndOrigin::None)));
        // the output reports the end: freed at the next update
        let cmds = g.snd.drain_commands();
        let h = cmds.iter().rev().find_map(|c| if let SndCmd::Start { ch: 2, handle, .. } = c { Some(*handle) } else { None }).unwrap();
        g.snd.voice_finished(h);
        g.s_update_sounds();
        assert_eq!(g.snd.channel_info(2), None);
        // removal of an object stops its sound
        let l = listener(&g);
        let mo = g.lvl.mobjs.iter().position(|m| !m.removed && m.type_ != g.lvl.mobjs[l].type_).unwrap();
        g.lvl.mobjs[mo].x = g.lvl.mobjs[l].x;
        g.lvl.mobjs[mo].y = g.lvl.mobjs[l].y;
        g.s_start_sound(SndOrigin::Mobj(mo), pistol);
        assert_eq!(g.snd.channel_info(2), Some((pistol, SndOrigin::Mobj(mo))));
        g.remove_mobj(mo);
        assert_eq!(g.snd.channel_info(2), None);
        // the link of chgun: pistol's lump, volume change 0
        let chgun = g.info.sfx_num("chgun") as i32;
        assert_eq!(g.sfx_lump_sound(chgun as usize), pistol as usize);
        // the queue can't grow without bound
        for _ in 0..5000 {
            g.s_start_sound(SndOrigin::None, pistol);
        }
        assert!(g.snd.drain_commands().len() <= MAX_QUEUE);
    }

    /// Plays a recording without picture, mixing its sounds and music per tic into a WAV file.
    fn render(n: u32, demo: &str, tics: usize, path: &str) -> Option<Vec<i16>> {
        let mut g = game(n, demo, 0)?;
        let rate = 44100u32;
        let mut m = Mixer::new(rate);
        m.music = music::OplMusic::new(g.wad.get("GENMIDI")?, rate);
        let sfx: Vec<Option<Arc<ds::SfxData>>> = (0..g.info.sfx.len())
            .map(|i| g.wad.get(&format!("DS{}", g.info.sfx[i].name.to_ascii_uppercase())).and_then(ds::decode).map(Arc::new))
            .collect();
        g.snd.sfx_enabled = true;
        let mut serial = 0;
        let mut out = Vec::new();
        let mut acc = 0usize;
        for t in 0..tics {
            g.netcmds = Default::default();
            g.g_ticker();
            g.s_update_sounds();
            for c in g.snd.drain_commands() {
                match c {
                    SndCmd::Start { ch, handle, sfx: s, vol, sep } => {
                        if let Some(d) = sfx[s].clone() {
                            m.start(ch, handle, d, vol, sep)
                        }
                    }
                    SndCmd::Update { ch, handle, vol, sep } => {
                        m.update(ch, handle, vol, sep);
                    }
                    SndCmd::Stop { ch, handle } => m.stop(ch, handle),
                    SndCmd::StopAll => m.stop_all(),
                }
            }
            let ms = g.snd.music;
            if ms.serial != serial {
                serial = ms.serial;
                let song = ms.lump.and_then(|l| music::parse_song(g.wad.lump(l)));
                assert!(song.is_some(), "music lump parses");
                m.music.as_mut().unwrap().set_volume(ms.volume);
                m.play_music(song, ms.looping);
            }
            let want = (t + 1) * rate as usize / 35;
            let mut buf = vec![0i16; (want - acc) * 2];
            acc = want;
            m.mix(&mut buf);
            out.extend_from_slice(&buf);
            for h in std::mem::take(&mut m.finished) {
                g.snd.voice_finished(h);
            }
        }
        crate::audio::mixer::write_wav(path, rate, &out).ok()?;
        Some(out)
    }

    #[test]
    fn render_demo_wav() {
        for (n, demo) in [(1, "demo1"), (2, "demo1")] {
            let path = format!("/tmp/hordeforge_fd{}_{}.wav", n, demo);
            let Some(s) = render(n, demo, 35 * 8, &path) else { return };
            let rms = (s.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / s.len() as f64).sqrt();
            let clipped = s.iter().filter(|&&v| v == i16::MAX || v == i16::MIN).count();
            let peak = s.iter().map(|&v| (v as i32).abs()).max().unwrap();
            eprintln!("{}: rms {:.0} peak {} clipped {}", path, rms, peak, clipped);
            assert!(rms > 300.0, "not silent");
            assert!(clipped * 1000 < s.len(), "little clipping");
        }
    }
}

#[cfg(test)]
mod music_tests {
    use crate::audio::{mixer::Mixer, music};
    use crate::game::*;

    /// Every music lump of both game files parses; one track renders to /tmp for listening.
    #[test]
    fn all_music_parses_and_renders() {
        for n in [1, 2] {
            let Ok(home) = std::env::var("HOME") else { return };
            let p = format!("{}/spec/iwads/freedoom{}.wad", home, n);
            if !std::path::Path::new(&p).is_file() {
                return;
            }
            let g = Game::new(Options { args: vec![] }, &p).unwrap();
            let mut count = 0;
            for name in g.info.music.iter().skip(1) {
                if let Some(l) = g.wad.get(&format!("D_{}", name.to_ascii_uppercase())) {
                    let s = music::parse_song(l);
                    assert!(s.as_ref().map_or(false, |s| !s.events.is_empty()), "{} parses", name);
                    count += 1;
                }
            }
            assert!(count >= 32, "count {}", count);
            let track = if n == 1 { "D_E1M1" } else { "D_RUNNIN" };
            let rate = 44100;
            let mut m = Mixer::new(rate);
            m.music = music::OplMusic::new(g.wad.get("GENMIDI").unwrap(), rate);
            m.music.as_mut().unwrap().set_volume(64);
            m.play_music(music::parse_song(g.wad.get(track).unwrap()), true);
            let mut out = vec![0i16; rate as usize * 2 * 10];
            m.mix(&mut out);
            let _ = crate::audio::mixer::write_wav(&format!("/tmp/hordeforge_music_fd{}.wav", n), rate, &out);
            for sec in 0..10 {
                let s = &out[sec * 88200..(sec + 1) * 88200];
                let rms = (s.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / s.len() as f64).sqrt();
                let peak = s.iter().map(|&v| (v as i32).abs()).max().unwrap();
                eprintln!("fd{} {} s{}: rms {:.0} peak {}", n, track, sec, rms, peak);
                if sec > 1 {
                    assert!(rms > 200.0);
                }
            }
        }
    }
}
