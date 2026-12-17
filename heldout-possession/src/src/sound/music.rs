//! Music lumps (ch11 §7): MUS and MIDI files parsed into a timed event list, and the sequencer that drives the
//! GENMIDI FM driver (§8).

use super::opl::{OplDriver, OPL_RATE, PERCUSSION};

/// A channel event. Channels are numbered as in MUS (15 = percussion; a MIDI file's channel 9 counts as 15 and 15 as 9).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MEv {
    NoteOff { ch: u8, note: u8 },
    /// `vol` None: the last note volume of MIDI channel `midi_ch` (ch11 §7.2/7.3)
    NoteOn { ch: u8, note: u8, vol: Option<u8>, midi_ch: u8 },
    /// MIDI pitch wheel MSB 0..127
    Bend { ch: u8, msb: u8 },
    Program { ch: u8, p: u8 },
    Volume { ch: u8, v: u8 },
    AllNotesOff { ch: u8 },
}

/// A parsed track: events at times in seconds from the start, and the end time.
#[derive(Clone, Debug, Default)]
pub struct Score {
    pub events: Vec<(f64, MEv)>,
    pub end: f64,
}

/// Parses a music lump: MIDI if it starts with `MThd` and is shorter than 98304 bytes, MUS otherwise.
/// None if invalid (no music plays).
pub fn parse_music(d: &[u8]) -> Option<Score> {
    if d.len() >= 4 && &d[0..4] == b"MThd" && d.len() < 98304 {
        parse_midi(d)
    } else {
        parse_mus(d)
    }
}

/// MUS format (ch11 §7.1, 7.2).
pub fn parse_mus(d: &[u8]) -> Option<Score> {
    if d.len() < 16 {
        return None;
    }
    let mut p = u16::from_le_bytes([d[6], d[7]]) as usize;
    let mut t: u64 = 0;
    let mut ev = Vec::new();
    let mut map: [Option<u8>; 16] = [None; 16];
    let mut next_midi = 0u8;
    let byte = |p: &mut usize| -> Option<u8> {
        let b = *d.get(*p)?;
        *p += 1;
        Some(b)
    };
    loop {
        let b = byte(&mut p)?;
        let ch = b & 15;
        let typ = (b >> 4) & 7;
        let time = t as f64 / 140.0;
        // MIDI channel mapping (only used for the last note volume)
        if map[ch as usize].is_none() {
            let m = if ch as usize == PERCUSSION {
                9
            } else {
                let m = next_midi;
                next_midi += 1;
                if next_midi == 9 {
                    next_midi = 10;
                }
                m
            };
            map[ch as usize] = Some(m.min(15));
            if typ != 6 {
                ev.push((time, MEv::AllNotesOff { ch }));
            }
        }
        let midi_ch = map[ch as usize].unwrap();
        match typ {
            0 => {
                let n = byte(&mut p)?;
                ev.push((time, MEv::NoteOff { ch, note: n & 0x7f }));
            }
            1 => {
                let n = byte(&mut p)?;
                let vol = if n & 0x80 != 0 { Some(byte(&mut p)? & 0x7f) } else { None };
                ev.push((time, MEv::NoteOn { ch, note: n & 0x7f, vol, midi_ch }));
            }
            2 => {
                let b = byte(&mut p)?;
                ev.push((time, MEv::Bend { ch, msb: b >> 1 }));
            }
            3 => {
                let s = byte(&mut p)?;
                match s {
                    11 => ev.push((time, MEv::AllNotesOff { ch })),
                    10 | 12..=14 => {}
                    _ => return None,
                }
            }
            4 => {
                let c = byte(&mut p)?;
                let v = byte(&mut p)?;
                match c {
                    0 => ev.push((time, MEv::Program { ch, p: v & 0x7f })),
                    3 => ev.push((time, MEv::Volume { ch, v: v.min(127) })),
                    1..=9 => {}
                    _ => return None,
                }
            }
            6 => return Some(Score { events: ev, end: time }),
            _ => return None,
        }
        if b & 0x80 != 0 {
            let mut w: u64 = 0;
            loop {
                let x = byte(&mut p)?;
                w = (w << 7) | (x & 0x7f) as u64;
                if x & 0x80 == 0 {
                    break;
                }
            }
            t += w;
        }
    }
}

fn vlq(d: &[u8], p: &mut usize) -> Option<u32> {
    let mut v: u32 = 0;
    for _ in 0..4 {
        let b = *d.get(*p)?;
        *p += 1;
        v = (v << 7) | (b & 0x7f) as u32;
        if b & 0x80 == 0 {
            return Some(v);
        }
    }
    Some(v)
}

/// Standard MIDI file (format 0 or 1; tracks merged).
pub fn parse_midi(d: &[u8]) -> Option<Score> {
    let be32 = |o: usize| -> Option<u32> { Some(u32::from_be_bytes(d.get(o..o + 4)?.try_into().ok()?)) };
    let be16 = |o: usize| -> Option<u16> { Some(u16::from_be_bytes(d.get(o..o + 2)?.try_into().ok()?)) };
    let hlen = be32(4)? as usize;
    let ntrks = be16(10)? as usize;
    let division = be16(12)?;
    // raw events: (tick, track, seq, kind) kind: Ok(ev) or Err(tempo)
    let mut raw: Vec<(u64, usize, usize, Result<MEv, u32>)> = Vec::new();
    let mut p = 8 + hlen;
    let mut end_tick = 0u64;
    for trk in 0..ntrks {
        if p + 8 > d.len() {
            break;
        }
        let len = be32(p + 4)? as usize;
        let is_trk = &d[p..p + 4] == b"MTrk";
        let start = p + 8;
        let stop = (start + len).min(d.len());
        p = start + len;
        if !is_trk {
            continue;
        }
        let mut q = start;
        let mut tick = 0u64;
        let mut running = 0u8;
        let mut seq = 0;
        while q < stop {
            tick += vlq(d, &mut q)? as u64;
            let mut st = *d.get(q)?;
            if st & 0x80 != 0 {
                q += 1;
            } else {
                st = running;
            }
            match st {
                0xFF => {
                    let ty = *d.get(q)?;
                    q += 1;
                    let l = vlq(d, &mut q)? as usize;
                    if ty == 0x51 && l == 3 {
                        let b = d.get(q..q + 3)?;
                        raw.push((tick, trk, seq, Err(((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32)));
                        seq += 1;
                    }
                    q += l;
                    if ty == 0x2F {
                        break;
                    }
                }
                0xF0 | 0xF7 => {
                    let l = vlq(d, &mut q)? as usize;
                    q += l;
                }
                0x80..=0xEF => {
                    running = st;
                    let mch = st & 15;
                    let ch = match mch {
                        9 => 15,
                        15 => 9,
                        c => c,
                    };
                    let a = *d.get(q)?;
                    let two = !matches!(st & 0xF0, 0xC0 | 0xD0);
                    let b = if two { *d.get(q + 1)? } else { 0 };
                    q += if two { 2 } else { 1 };
                    let e = match st & 0xF0 {
                        0x80 => Some(MEv::NoteOff { ch, note: a & 0x7f }),
                        0x90 => Some(if b == 0 {
                            MEv::NoteOff { ch, note: a & 0x7f }
                        } else {
                            MEv::NoteOn { ch, note: a & 0x7f, vol: Some(b & 0x7f), midi_ch: mch }
                        }),
                        0xB0 => match a {
                            7 => Some(MEv::Volume { ch, v: b.min(127) }),
                            123 => Some(MEv::AllNotesOff { ch }),
                            _ => None,
                        },
                        0xC0 => Some(MEv::Program { ch, p: a & 0x7f }),
                        0xE0 => Some(MEv::Bend { ch, msb: b & 0x7f }),
                        _ => None,
                    };
                    if let Some(e) = e {
                        raw.push((tick, trk, seq, Ok(e)));
                        seq += 1;
                    }
                }
                _ => return None,
            }
        }
        end_tick = end_tick.max(tick);
    }
    raw.sort_by_key(|r| (r.0, r.1, r.2));
    // tick -> seconds with the tempo map
    let smpte = division & 0x8000 != 0;
    let mut tempo = 500000.0f64;
    let sec_per_tick = |tempo: f64| -> f64 {
        if smpte {
            let fps = (256 - (division >> 8) as i32) as f64;
            1.0 / (fps * (division & 0xff).max(1) as f64)
        } else {
            tempo / 1e6 / division.max(1) as f64
        }
    };
    let (mut last_tick, mut last_sec) = (0u64, 0.0f64);
    let mut events = Vec::new();
    for (tick, _, _, k) in raw {
        last_sec += (tick - last_tick) as f64 * sec_per_tick(tempo);
        last_tick = tick;
        match k {
            Ok(e) => events.push((last_sec, e)),
            Err(t) => tempo = t as f64,
        }
    }
    let end = last_sec + end_tick.saturating_sub(last_tick) as f64 * sec_per_tick(tempo);
    Some(Score { events, end })
}

/// The sequencer: plays a score on the FM driver, loops, pauses, and renders samples at the output rate.
pub struct MusicPlayer {
    pub driver: OplDriver,
    score: Option<Score>,
    looping: bool,
    pos: usize,
    time: f64,
    playing: bool,
    paused: bool,
    /// last note volume per MIDI channel; carries over between tracks (ch11 §7.2)
    last_vol: [u8; 16],
    out_rate: f64,
    acc: f64,
    music_volume: u8,
    /// DC blocker state (the chip's half/absolute sine waves carry a DC offset that the sound card's output removes)
    dc_x: f64,
    dc_y: f64,
}

impl MusicPlayer {
    pub fn new(genmidi: Option<&[u8]>, out_rate: u32) -> MusicPlayer {
        MusicPlayer {
            driver: OplDriver::new(genmidi),
            score: None,
            looping: false,
            pos: 0,
            time: 0.0,
            playing: false,
            paused: false,
            last_vol: [127; 16],
            out_rate: out_rate as f64,
            acc: 0.0,
            music_volume: 64,
            dc_x: 0.0,
            dc_y: 0.0,
        }
    }

    /// Starts a score from its beginning (None: invalid lump, silence). Not paused.
    pub fn start(&mut self, score: Option<Score>, looping: bool) {
        self.stop();
        self.playing = score.is_some();
        self.score = score;
        self.looping = looping;
        self.pos = 0;
        self.time = 0.0;
        self.paused = false;
        self.driver.init_channels();
    }

    pub fn stop(&mut self) {
        self.driver.all_off();
        self.score = None;
        self.playing = false;
        self.paused = false;
    }

    pub fn pause(&mut self) {
        if self.playing && !self.paused {
            self.paused = true;
            self.driver.pause();
        }
    }

    pub fn resume(&mut self) {
        self.paused = false;
    }

    /// Music volume 0..127.
    pub fn set_volume(&mut self, v: u8) {
        self.music_volume = v;
        self.driver.set_music_volume(v);
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    fn apply(&mut self, e: MEv) {
        let d = &mut self.driver;
        match e {
            MEv::NoteOff { ch, note } => d.note_off(ch as usize, note),
            MEv::NoteOn { ch, note, vol, midi_ch } => {
                let v = match vol {
                    Some(v) => {
                        self.last_vol[midi_ch as usize & 15] = v;
                        v
                    }
                    None => self.last_vol[midi_ch as usize & 15],
                };
                d.note_on(ch as usize, note, v)
            }
            MEv::Bend { ch, msb } => d.bend(ch as usize, msb),
            MEv::Program { ch, p } => d.program(ch as usize, p),
            MEv::Volume { ch, v } => d.volume(ch as usize, v),
            MEv::AllNotesOff { ch } => d.all_notes_off(ch as usize),
        }
    }

    /// Advances the clock by one output sample.
    fn tick(&mut self) {
        if !self.playing || self.paused {
            return;
        }
        self.time += 1.0 / self.out_rate;
        loop {
            let Some(s) = &self.score else { return };
            if self.pos < s.events.len() {
                if s.events[self.pos].0 <= self.time {
                    let e = s.events[self.pos].1;
                    self.pos += 1;
                    self.apply(e);
                    continue;
                }
                return;
            }
            // end of score
            if !self.looping {
                if self.time >= s.end {
                    self.playing = false;
                }
                return;
            }
            let restart = s.end + 0.005;
            if self.time >= restart {
                self.time -= restart;
                self.pos = 0;
                self.driver.init_channels();
                continue;
            }
            return;
        }
    }

    /// Renders one output sample (mono, roughly -1..1 per loud voice) and advances the music.
    pub fn next_sample(&mut self) -> f64 {
        self.tick();
        self.acc += OPL_RATE;
        let mut n = 0;
        let mut sum = 0.0;
        while self.acc >= self.out_rate {
            self.acc -= self.out_rate;
            sum += self.driver.opl.sample();
            n += 1;
        }
        let x = if n == 0 { 0.0 } else { sum / n as f64 };
        self.dc_y = x - self.dc_x + 0.995 * self.dc_y;
        self.dc_x = x;
        if self.music_volume == 0 {
            0.0
        } else {
            self.dc_y
        }
    }
}
