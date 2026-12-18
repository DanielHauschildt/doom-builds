//! Music lumps (11 §7): MUS and MIDI parsing into a timed event list, and music selection (11 §5.2).
use crate::tables::MUSIC_NAMES;

/// One event of a song, in MIDI terms (channel 9 = percussion).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MEv {
    NoteOff { ch: u8, note: u8 },
    NoteOn { ch: u8, note: u8, vel: u8 },
    /// Bend 0..255, 128 = none (MIDI pitch wheel >> 6).
    Bend { ch: u8, val: u8 },
    Ctrl { ch: u8, num: u8, val: u8 },
    Program { ch: u8, prog: u8 },
    /// End of the score.
    End,
}

/// A parsed song: events with their time in seconds from the start, ending with `MEv::End`.
#[derive(Clone, Debug)]
pub struct Song {
    pub events: Vec<(f64, MEv)>,
    /// For each MIDI channel, the number by which channels are compared when a voice must give way (11 §8.2):
    /// the MUS channel for MUS lumps; for MIDI files 9 and 15 swapped.
    pub cmp: [u8; 16],
}

/// Parse a music lump (11 §7): MIDI if it starts with `MThd` and is shorter than 98304 bytes, MUS otherwise.
/// `last_vel` is the last note volume per MIDI channel; it carries over between tracks (11 §7.2).
/// None: invalid, no music plays.
pub fn load_song(data: &[u8], last_vel: &mut [u8; 16]) -> Option<Song> {
    if data.len() >= 4 && &data[0..4] == b"MThd" && data.len() < 98304 { parse_midi(data) } else { parse_mus(data, last_vel) }
}

/// MUS → events (11 §7.2, §7.3).
pub fn parse_mus(data: &[u8], last_vel: &mut [u8; 16]) -> Option<Song> {
    if data.len() < 16 { return None; }
    let rd = |o: usize| u16::from_le_bytes([data[o], data[o + 1]]) as usize;
    let start = rd(6);
    let mut p = start;
    let mut ev = Vec::new();
    let mut tick: u64 = 0;
    // MUS channel -> MIDI channel
    let mut map: [i8; 16] = [-1; 16];
    let mut next_midi: u8 = 0;
    let mut cmp = [0u8; 16];
    for i in 0..16 { cmp[i] = i as u8; }
    // Work on a copy so that an invalid lump leaves the carried note volumes alone.
    let mut vel = *last_vel;
    let byte = |p: &mut usize| -> Option<u8> { let b = *data.get(*p)?; *p += 1; Some(b) };
    loop {
        let t = tick as f64 / 140.0;
        let d = byte(&mut p)?;
        let last = d & 0x80 != 0;
        let ty = (d >> 4) & 7;
        let mch = (d & 15) as usize;
        // channel mapping (only for events that carry a channel; "end of score" has none)
        let mut midi_ch = |ev: &mut Vec<(f64, MEv)>| -> u8 {
            if mch == 15 { return 9; }
            if map[mch] < 0 {
                if next_midi == 9 { next_midi += 1; }
                map[mch] = next_midi as i8;
                cmp[next_midi as usize] = mch as u8;
                next_midi += 1;
                ev.push((t, MEv::Ctrl { ch: map[mch] as u8, num: 123, val: 0 }));
            }
            map[mch] as u8
        };
        match ty {
            0 => {
                let n = byte(&mut p)? & 0x7f;
                let ch = midi_ch(&mut ev);
                ev.push((t, MEv::NoteOff { ch, note: n }));
            }
            1 => {
                let n = byte(&mut p)?;
                let v = if n & 0x80 != 0 { Some(byte(&mut p)? & 0x7f) } else { None };
                let ch = midi_ch(&mut ev);
                if let Some(v) = v { vel[ch as usize] = v; }
                ev.push((t, MEv::NoteOn { ch, note: n & 0x7f, vel: vel[ch as usize] }));
            }
            2 => {
                let b = byte(&mut p)?;
                let ch = midi_ch(&mut ev);
                ev.push((t, MEv::Bend { ch, val: b }));
            }
            3 => {
                let s = byte(&mut p)?;
                let num = match s { 10 => 120, 11 => 123, 12 => 126, 13 => 127, 14 => 121, _ => return None };
                let ch = midi_ch(&mut ev);
                ev.push((t, MEv::Ctrl { ch, num, val: 0 }));
            }
            4 => {
                let c = byte(&mut p)?;
                let v = byte(&mut p)?;
                if c > 9 { return None; }
                let ch = midi_ch(&mut ev);
                if c == 0 {
                    ev.push((t, MEv::Program { ch, prog: v & 0x7f }));
                } else {
                    let num = [0u8, 32, 1, 7, 10, 11, 91, 93, 64, 67][c as usize];
                    ev.push((t, MEv::Ctrl { ch, num, val: v.min(127) }));
                }
            }
            6 => {
                ev.push((t, MEv::End));
                *last_vel = vel;
                return Some(Song { events: ev, cmp });
            }
            _ => return None,
        }
        if last {
            let mut w: u64 = 0;
            loop {
                let b = byte(&mut p)?;
                w = (w << 7) | (b & 0x7f) as u64;
                if b & 0x80 == 0 { break; }
            }
            tick += w;
        }
    }
}

/// Standard MIDI file → events.
pub fn parse_midi(data: &[u8]) -> Option<Song> {
    let be16 = |o: usize| -> Option<u32> { Some(u16::from_be_bytes([*data.get(o)?, *data.get(o + 1)?]) as u32) };
    let be32 = |o: usize| -> Option<u32> {
        Some(u32::from_be_bytes([*data.get(o)?, *data.get(o + 1)?, *data.get(o + 2)?, *data.get(o + 3)?]))
    };
    let hlen = be32(4)? as usize;
    let ntracks = be16(10)? as usize;
    let division = be16(12)?;
    // (tick, track, seq, event) ; tempo events as Ctrl with num 255 carry the tempo separately
    #[derive(Clone, Copy)]
    enum Raw { Ev(MEv), Tempo(u32) }
    let mut raw: Vec<(u64, usize, usize, Raw)> = Vec::new();
    let mut end_tick: u64 = 0;
    let mut p = 8 + hlen;
    for tr in 0..ntracks {
        // find next MTrk chunk (skip unknown chunks)
        let (tstart, tend) = loop {
            let id = data.get(p..p + 4)?;
            let len = be32(p + 4)? as usize;
            let s = p + 8;
            p = s.checked_add(len)?;
            if id == b"MTrk" { break (s, p.min(data.len())); }
        };
        let mut q = tstart;
        let mut tick: u64 = 0;
        let mut status: u8 = 0;
        let mut seq = 0usize;
        let varlen = |q: &mut usize| -> Option<u64> {
            let mut v: u64 = 0;
            for _ in 0..4 {
                let b = *data.get(*q)?;
                *q += 1;
                v = (v << 7) | (b & 0x7f) as u64;
                if b & 0x80 == 0 { return Some(v); }
            }
            Some(v)
        };
        while q < tend {
            tick += varlen(&mut q)?;
            let mut b = *data.get(q)?;
            if b & 0x80 != 0 { q += 1; if b < 0xf0 { status = b; } } else { b = status; }
            if b == 0xff {
                let ty = *data.get(q)?;
                q += 1;
                let len = varlen(&mut q)? as usize;
                if ty == 0x51 && len >= 3 {
                    let t = ((*data.get(q)? as u32) << 16) | ((*data.get(q + 1)? as u32) << 8) | *data.get(q + 2)? as u32;
                    raw.push((tick, tr, seq, Raw::Tempo(t)));
                    seq += 1;
                }
                q += len;
                if ty == 0x2f { break; }
                continue;
            }
            if b == 0xf0 || b == 0xf7 {
                let len = varlen(&mut q)? as usize;
                q += len;
                continue;
            }
            if b < 0x80 { return None; }
            let ch = b & 15;
            let d1 = *data.get(q)? & 0x7f;
            let two = !matches!(b & 0xf0, 0xc0 | 0xd0);
            let d2 = if two { *data.get(q + 1)? & 0x7f } else { 0 };
            q += if two { 2 } else { 1 };
            let e = match b & 0xf0 {
                0x80 => Some(MEv::NoteOff { ch, note: d1 }),
                0x90 => Some(if d2 == 0 { MEv::NoteOff { ch, note: d1 } } else { MEv::NoteOn { ch, note: d1, vel: d2 } }),
                0xb0 => Some(MEv::Ctrl { ch, num: d1, val: d2 }),
                0xc0 => Some(MEv::Program { ch, prog: d1 }),
                0xe0 => Some(MEv::Bend { ch, val: ((((d2 as u32) << 7) | d1 as u32) >> 6) as u8 }),
                _ => None,
            };
            if let Some(e) = e { raw.push((tick, tr, seq, Raw::Ev(e))); seq += 1; }
        }
        end_tick = end_tick.max(tick);
    }
    raw.sort_by_key(|r| (r.0, r.1, r.2));
    // ticks -> seconds
    let smpte = division & 0x8000 != 0;
    let sec_per_tick_smpte = if smpte {
        let fps = (256 - (division >> 8)) as f64;
        let tpf = (division & 0xff).max(1) as f64;
        1.0 / (fps * tpf)
    } else { 0.0 };
    let tpq = (division & 0x7fff).max(1) as f64;
    let mut tempo = 500000.0f64;
    let mut last_tick = 0u64;
    let mut time = 0.0f64;
    let adv = |tick: u64, tempo: f64, last_tick: &mut u64, time: &mut f64| {
        let dt = (tick - *last_tick) as f64;
        *time += if smpte { dt * sec_per_tick_smpte } else { dt * tempo / 1e6 / tpq };
        *last_tick = tick;
    };
    let mut ev = Vec::with_capacity(raw.len() + 1);
    for (tick, _, _, r) in raw {
        adv(tick, tempo, &mut last_tick, &mut time);
        match r { Raw::Tempo(t) => tempo = t as f64, Raw::Ev(e) => ev.push((time, e)) }
    }
    adv(end_tick.max(last_tick), tempo, &mut last_tick, &mut time);
    ev.push((time, MEv::End));
    let mut cmp = [0u8; 16];
    for i in 0..16 { cmp[i] = i as u8; }
    cmp[9] = 15;
    cmp[15] = 9;
    Some(Song { events: ev, cmp })
}

/// Number of a music track by its name in music.json (without `D_`), or -1.
pub fn music_number(name: &str) -> i32 {
    MUSIC_NAMES.iter().position(|n| n.eq_ignore_ascii_case(name)).map(|i| i as i32).unwrap_or(-1)
}

/// The music of a level (11 §5.2). Doom II: `runnin` + map − 1 (MAP36 and later give numbers above 67, which
/// change_music rejects as a fatal error). Doom: episodes 1–3 named like the level, episode 4 its own table.
pub fn level_music(commercial: bool, episode: i32, map: i32) -> i32 {
    if commercial {
        return music_number("runnin") + map - 1;
    }
    if episode < 4 {
        return music_number("e1m1") + (episode - 1) * 9 + map - 1;
    }
    const E4: [&str; 9] = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
    match E4.get((map - 1).max(0) as usize) { Some(n) => music_number(n), None => -1 }
}

/// Title picture music (11 §5.2).
pub fn title_music(commercial: bool) -> i32 { music_number(if commercial { "dm2ttl" } else { "intro" }) }
/// Intermission music (loops).
pub fn intermission_music(commercial: bool) -> i32 { music_number(if commercial { "dm2int" } else { "inter" }) }
/// Story text music (loops).
pub fn text_music(commercial: bool) -> i32 { music_number(if commercial { "read_m" } else { "victor" }) }
