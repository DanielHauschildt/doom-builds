//! Music: which track when (chapter 11 §5), MUS and MIDI lumps (§7), and the player driving the synthesizer (§8).
use super::opl::Opl;
use crate::data::MUSIC_NAMES;
use crate::info::GameMode;
use crate::wad::Wad;

// ------------------------------------------------------------------ selection (§5.2)

pub const MUSIC_BUNNY: &str = "bunny";
pub const MUSIC_CAST: &str = "evil";

/// Title picture music: Doom `intro` (`play_music` turns it into `introa` when the IWAD has that), Doom II `dm2ttl`. Doesn't loop.
pub fn music_title(gamemode: GameMode) -> &'static str {
    if gamemode == GameMode::Commercial { "dm2ttl" } else { "intro" }
}
/// Intermission music, loops.
pub fn music_intermission(gamemode: GameMode) -> &'static str {
    if gamemode == GameMode::Commercial { "dm2int" } else { "inter" }
}
/// Story text music, loops.
pub fn music_text(gamemode: GameMode) -> &'static str {
    if gamemode == GameMode::Commercial { "read_m" } else { "victor" }
}

/// Number in `music.json` of a name (without `D_`).
pub fn music_name_index(name: &str) -> Option<usize> {
    let n = name.to_ascii_lowercase();
    MUSIC_NAMES.iter().position(|&m| m == n)
}

/// Level music (loops). Fatal error for a level without music (Doom II from MAP36 on).
pub fn music_for_level(gamemode: GameMode, episode: i32, map: i32) -> &'static str {
    if gamemode == GameMode::Commercial {
        if map < 1 || map > 35 {
            crate::fatal(&format!("Bad music number for MAP{:02}", map));
        }
        return MUSIC_NAMES[33 + map as usize - 1];
    }
    if episode == 4 {
        const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
        if (1..=9).contains(&map) {
            return E4[map as usize - 1];
        }
    } else if (1..=3).contains(&episode) && (1..=9).contains(&map) {
        return MUSIC_NAMES[1 + (episode as usize - 1) * 9 + (map as usize - 1)];
    }
    crate::fatal(&format!("Bad music for E{}M{}", episode, map));
}

/// The music cheat (chapter 01 §9.5). `doom1_numbering`: Doom 1 from Ultimate Doom on (digits are episode and map).
/// `a`, `b` are the key values (character code − '0'). Returns the music number to play (looping), or None for
/// "impossible selection". Fatal error for a place before the first piece.
pub fn idmus_track(doom1_numbering: bool, a: i32, b: i32) -> Option<i32> {
    let num = if doom1_numbering {
        let n = 9 * (a - 1) + (b - 1);
        if n > 31 {
            return None;
        }
        1 + n
    } else {
        let n = 10 * a + b;
        if n > 35 {
            return None;
        }
        33 + n - 1
    };
    if num < 1 {
        crate::fatal("Bad music number");
    }
    Some(num)
}

// ------------------------------------------------------------------ songs

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    NoteOff { ch: u8, key: u8 },
    /// vel None: the last note volume of the channel (MUS)
    NoteOn { ch: u8, key: u8, vel: Option<u8> },
    /// 0..255, 128 = none
    Bend { ch: u8, val: u8 },
    Program { ch: u8, p: u8 },
    /// MIDI controller number
    Ctrl { ch: u8, num: u8, val: u8 },
    End,
}

pub struct Song {
    /// (time in seconds from the start, event)
    pub events: Vec<(f64, Ev)>,
}

/// Parses a music lump: MIDI if it starts with `MThd` and is shorter than 98304 bytes, MUS otherwise.
pub fn parse_song(d: &[u8]) -> Option<Song> {
    if d.len() >= 4 && &d[0..4] == b"MThd" && d.len() < 98304 {
        parse_midi(d)
    } else {
        parse_mus(d)
    }
}

fn parse_mus(d: &[u8]) -> Option<Song> {
    if d.len() < 16 {
        return None;
    }
    let start = u16::from_le_bytes([d[6], d[7]]) as usize;
    let mut p = start;
    let mut next = || -> Option<u8> {
        let b = *d.get(p)?;
        p += 1;
        Some(b)
    };
    let mut map: [Option<u8>; 16] = [None; 16];
    let mut next_midi = 0u8;
    let mut events = Vec::new();
    let mut ticks: u64 = 0;
    loop {
        let b = next()?;
        let last = b & 0x80 != 0;
        let ty = (b >> 4) & 7;
        let musch = b & 15;
        let ch = if musch == 15 {
            9
        } else {
            match map[musch as usize] {
                Some(c) => c,
                None => {
                    if next_midi == 9 {
                        next_midi += 1;
                    }
                    let c = next_midi;
                    next_midi += 1;
                    map[musch as usize] = Some(c);
                    events.push((ticks, Ev::Ctrl { ch: c, num: 123, val: 0 }));
                    c
                }
            }
        };
        if musch == 15 && map[15].is_none() {
            map[15] = Some(9);
        }
        let ev = match ty {
            0 => Ev::NoteOff { ch, key: next()? & 0x7f },
            1 => {
                let n = next()?;
                let vel = if n & 0x80 != 0 { Some(next()? & 0x7f) } else { None };
                Ev::NoteOn { ch, key: n & 0x7f, vel }
            }
            2 => Ev::Bend { ch, val: next()? },
            3 => {
                let s = next()?;
                let num = match s {
                    10 => 120,
                    11 => 123,
                    12 => 126,
                    13 => 127,
                    14 => 121,
                    _ => return None,
                };
                Ev::Ctrl { ch, num, val: 0 }
            }
            4 => {
                let c = next()?;
                let v = next()?;
                if c == 0 {
                    Ev::Program { ch, p: v & 0x7f }
                } else if c <= 9 {
                    const M: [u8; 10] = [0, 32, 1, 7, 10, 11, 91, 93, 64, 67];
                    Ev::Ctrl { ch, num: M[c as usize], val: v.min(127) }
                } else {
                    return None;
                }
            }
            6 => {
                events.push((ticks, Ev::End));
                break;
            }
            _ => return None,
        };
        events.push((ticks, ev));
        if last {
            let mut t: u64 = 0;
            loop {
                let x = next()?;
                t = (t << 7) | (x & 0x7f) as u64;
                if x & 0x80 == 0 {
                    break;
                }
            }
            ticks += t;
        }
    }
    Some(Song { events: events.into_iter().map(|(t, e)| (t as f64 / 140.0, e)).collect() })
}

fn be32(d: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(o..o + 4)?.try_into().ok()?))
}
fn be16(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_be_bytes(d.get(o..o + 2)?.try_into().ok()?))
}

enum Raw {
    Ev(Ev),
    Tempo(u32),
}

fn parse_midi(d: &[u8]) -> Option<Song> {
    let hlen = be32(d, 4)? as usize;
    let ntrks = be16(d, 10)? as usize;
    let div = be16(d, 12)?;
    let mut pos = 8 + hlen;
    let mut raw: Vec<(u64, usize, Raw)> = Vec::new();
    let mut end_tick = 0u64;
    let mut seq = 0usize;
    let mut found = 0;
    while found < ntrks && pos + 8 <= d.len() {
        let id = &d[pos..pos + 4];
        let len = be32(d, pos + 4)? as usize;
        let body_start = pos + 8;
        let body_end = (body_start + len).min(d.len());
        pos = body_start + len;
        if id != b"MTrk" {
            continue;
        }
        found += 1;
        let t = &d[body_start..body_end];
        let mut p = 0usize;
        let mut tick = 0u64;
        let mut status = 0u8;
        let varlen = |p: &mut usize| -> Option<u64> {
            let mut v = 0u64;
            for _ in 0..4 {
                let b = *t.get(*p)?;
                *p += 1;
                v = (v << 7) | (b & 0x7f) as u64;
                if b & 0x80 == 0 {
                    return Some(v);
                }
            }
            Some(v)
        };
        while p < t.len() {
            let Some(delta) = varlen(&mut p) else { break };
            tick += delta;
            let Some(&b0) = t.get(p) else { break };
            if b0 & 0x80 != 0 {
                p += 1;
                if b0 < 0xF0 {
                    status = b0;
                }
                if b0 >= 0xF0 {
                    if b0 == 0xFF {
                        let Some(&ty) = t.get(p) else { break };
                        p += 1;
                        let Some(l) = varlen(&mut p) else { break };
                        let l = l as usize;
                        if ty == 0x51 && l >= 3 && p + 3 <= t.len() {
                            let tempo = ((t[p] as u32) << 16) | ((t[p + 1] as u32) << 8) | t[p + 2] as u32;
                            raw.push((tick, seq, Raw::Tempo(tempo)));
                            seq += 1;
                        }
                        p += l;
                        if ty == 0x2F {
                            break;
                        }
                    } else if b0 == 0xF0 || b0 == 0xF7 {
                        let Some(l) = varlen(&mut p) else { break };
                        p += l as usize;
                    }
                    status = if b0 >= 0xF8 { status } else { 0 };
                    continue;
                }
            } else if status == 0 {
                break;
            }
            let ch = status & 15;
            let nb = if matches!(status & 0xF0, 0xC0 | 0xD0) { 1 } else { 2 };
            if p + nb > t.len() {
                break;
            }
            let a = t[p] & 0x7f;
            let b = if nb == 2 { t[p + 1] & 0x7f } else { 0 };
            p += nb;
            let ev = match status & 0xF0 {
                0x80 => Some(Ev::NoteOff { ch, key: a }),
                0x90 => Some(if b == 0 { Ev::NoteOff { ch, key: a } } else { Ev::NoteOn { ch, key: a, vel: Some(b) } }),
                0xB0 => Some(Ev::Ctrl { ch, num: a, val: b }),
                0xC0 => Some(Ev::Program { ch, p: a }),
                0xE0 => {
                    let v = (a as u16) | ((b as u16) << 7);
                    Some(Ev::Bend { ch, val: (v >> 6) as u8 })
                }
                _ => None,
            };
            if let Some(ev) = ev {
                raw.push((tick, seq, Raw::Ev(ev)));
                seq += 1;
            }
        }
        end_tick = end_tick.max(tick);
    }
    if found == 0 {
        return None;
    }
    raw.sort_by_key(|&(t, s, _)| (t, s));
    // ticks to seconds
    let smpte = div & 0x8000 != 0;
    let sec_per_tick_fixed = if smpte {
        let fps = -((div >> 8) as u8 as i8) as f64;
        let tpf = (div & 0xff) as f64;
        Some(1.0 / (fps.max(1.0) * tpf.max(1.0)))
    } else {
        None
    };
    let tpq = (div.max(1)) as f64;
    let mut tempo = 500000.0f64;
    let mut last_tick = 0u64;
    let mut last_sec = 0.0f64;
    let to_sec = |tick: u64, last_tick: u64, last_sec: f64, tempo: f64| -> f64 {
        match sec_per_tick_fixed {
            Some(s) => tick as f64 * s,
            None => last_sec + (tick - last_tick) as f64 * tempo / 1e6 / tpq,
        }
    };
    let mut events = Vec::with_capacity(raw.len() + 1);
    for (tick, _, r) in raw {
        let sec = to_sec(tick, last_tick, last_sec, tempo);
        match r {
            Raw::Tempo(t) => {
                last_sec = sec;
                last_tick = tick;
                tempo = t as f64;
            }
            Raw::Ev(e) => events.push((sec, e)),
        }
    }
    let end = to_sec(end_tick.max(last_tick), last_tick, last_sec, tempo);
    events.push((end, Ev::End));
    Some(Song { events })
}

// ------------------------------------------------------------------ player

pub struct MusicPlayer {
    synth: Opl,
    song: Option<Song>,
    name: Option<String>,
    looping: bool,
    paused: bool,
    /// seconds since the start of the song (or of the repetition)
    time: f64,
    next: usize,
    /// waiting for the repetition (5 ms after the end), or finished
    restart_at: Option<f64>,
    finished: bool,
    volume: i32,
}

impl MusicPlayer {
    pub fn new(wad: &Wad) -> MusicPlayer {
        let synth = Opl::new(wad.lump_by_name("GENMIDI"));
        MusicPlayer {
            synth,
            song: None,
            name: None,
            looping: false,
            paused: false,
            time: 0.0,
            next: 0,
            restart_at: None,
            finished: false,
            volume: 64,
        }
    }

    pub fn current_name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub fn set_volume(&mut self, v: i32) {
        self.volume = v;
        self.synth.set_music_volume(v);
    }

    pub fn start(&mut self, name: &str, lump: &[u8], looping: bool) {
        self.stop();
        self.name = Some(name.to_string());
        self.song = parse_song(lump);
        self.looping = looping;
        self.paused = false;
        self.time = 0.0;
        self.next = 0;
        self.restart_at = None;
        self.finished = false;
        self.synth.start_track();
    }

    pub fn stop(&mut self) {
        self.synth.all_off(true);
        self.song = None;
        self.name = None;
        self.paused = false;
    }

    pub fn set_paused(&mut self, p: bool) {
        if p == self.paused {
            return;
        }
        self.paused = p;
        if p {
            self.synth.pause();
        }
    }

    fn run_events(&mut self) {
        let Some(song) = &self.song else { return };
        if let Some(r) = self.restart_at {
            if self.time >= r && !self.finished {
                self.time -= r;
                self.next = 0;
                self.restart_at = None;
                self.synth.start_track();
            } else {
                return;
            }
        }
        while self.next < song.events.len() && song.events[self.next].0 <= self.time {
            let ev = song.events[self.next].1;
            self.next += 1;
            match ev {
                Ev::End => {
                    self.synth.all_off(false);
                    if self.looping {
                        self.restart_at = Some(self.time.max(song.events[self.next - 1].0) + 0.005);
                    } else {
                        self.restart_at = Some(f64::INFINITY);
                        self.finished = true;
                    }
                    return;
                }
                e => self.synth.event(e),
            }
        }
        if self.next >= song.events.len() && self.restart_at.is_none() {
            // no end event (can't happen with the parsers, but be safe)
            self.finished = true;
            self.restart_at = Some(f64::INFINITY);
        }
    }

    fn next_time(&self) -> f64 {
        if let Some(r) = self.restart_at {
            return r;
        }
        match &self.song {
            Some(s) if self.next < s.events.len() => s.events[self.next].0,
            _ => f64::INFINITY,
        }
    }

    /// Adds the music to interleaved stereo accumulators.
    pub fn render(&mut self, acc: &mut [i32], rate: u32) {
        let frames = acc.len() / 2;
        let dt = 1.0 / rate as f64;
        let gain = if self.volume <= 0 { 0.0 } else { 1.0 };
        let mut i = 0;
        while i < frames {
            let mut n = frames - i;
            if !self.paused && self.song.is_some() {
                self.run_events();
                let nt = self.next_time();
                if nt.is_finite() {
                    let until = ((nt - self.time) / dt).ceil().max(1.0);
                    if until < n as f64 {
                        n = until as usize;
                    }
                }
            }
            self.synth.render(&mut acc[2 * i..2 * (i + n)], rate, gain);
            if !self.paused && self.song.is_some() {
                self.time += n as f64 * dt;
            }
            i += n;
        }
    }
}
