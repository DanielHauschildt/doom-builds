// A small music player (chapter 11 §7). MUS lumps are converted as in §7.3, MIDI files (`MThd`, shorter than 98304 bytes)
// are read directly. A plain synthesizer stands in for the FM chip (chapter 11 §8 allows any synthesizer).
use std::sync::Mutex;

/// Last note volume per MIDI channel (§7.2/§7.3): 127 at program start, carried over from track to track.
static LAST_VEL: Mutex<[u8; 16]> = Mutex::new([127; 16]);

#[derive(Clone, Copy, Debug)]
enum Ev {
    NoteOn(u8, u8, u8),
    NoteOff(u8, u8),
    Bend(u8, u16), // 0..16383, 8192 = none
    Volume(u8, u8),
    AllNotesOff(u8),
    Reset(u8),
}

pub struct Note { chan: u8, note: u8, vel: f32, phase: f32, freq: f32, age: f32, release: Option<f32>, perc: bool, noise: u32 }

pub struct MusicPlayer {
    events: Vec<(f64, Ev)>, // time in seconds from the start of the track
    length: f64,
    idx: usize,
    time: f64,
    looping: bool,
    pub paused: bool,
    notes: Vec<Note>,
    chan_vol: [u8; 16],
    bend: [u16; 16],
    volume: i32,
    done: bool,
}

struct Reader<'a> { d: &'a [u8], p: usize }
impl<'a> Reader<'a> {
    fn u8(&mut self) -> Option<u8> {
        let b = *self.d.get(self.p)?;
        self.p += 1;
        Some(b)
    }
    fn varlen(&mut self) -> Option<u32> {
        let mut t: u32 = 0;
        for _ in 0..5 {
            let b = self.u8()?;
            t = (t << 7) | (b & 127) as u32;
            if b & 128 == 0 {
                return Some(t);
            }
        }
        Some(t)
    }
}

/// MUS (§7.1-§7.3). Any invalid content makes the whole lump invalid: no music.
fn parse_mus(data: &[u8]) -> Option<(Vec<(f64, Ev)>, f64)> {
    if data.len() < 8 {
        return None;
    }
    let start = u16::from_le_bytes([data[6], data[7]]) as usize;
    let mut r = Reader { d: data, p: start };
    let mut ticks: u64 = 0;
    let mut map: [Option<u8>; 16] = [None; 16];
    let mut next_midi = 0u8;
    let mut last_vel = *LAST_VEL.lock().ok()?;
    let mut out = Vec::new();
    loop {
        let ev = r.u8()?;
        let mus_ch = (ev & 15) as usize;
        let ty = (ev >> 4) & 7;
        // MIDI channel of this MUS channel (§7.3)
        let ch = if mus_ch == 15 {
            9
        } else if let Some(c) = map[mus_ch] {
            c
        } else {
            if next_midi == 9 {
                next_midi += 1;
            }
            let c = next_midi.min(15);
            next_midi += 1;
            map[mus_ch] = Some(c);
            out.push((ticks, Ev::AllNotesOff(c)));
            c
        };
        match ty {
            0 => {
                let n = r.u8()? & 127;
                out.push((ticks, Ev::NoteOff(ch, n)));
            }
            1 => {
                let b = r.u8()?;
                if b & 128 != 0 {
                    last_vel[ch as usize] = r.u8()? & 127;
                }
                out.push((ticks, Ev::NoteOn(ch, b & 127, last_vel[ch as usize])));
            }
            2 => {
                let b = r.u8()? as u16;
                out.push((ticks, Ev::Bend(ch, b * 64)));
            }
            3 => {
                let s = r.u8()?;
                match s {
                    10 | 11 => out.push((ticks, Ev::AllNotesOff(ch))),
                    12 | 13 => {}
                    14 => out.push((ticks, Ev::Reset(ch))),
                    _ => return None,
                }
            }
            4 => {
                let c = r.u8()?;
                let v = r.u8()?.min(127);
                if c > 9 {
                    return None;
                }
                if c == 3 {
                    out.push((ticks, Ev::Volume(ch, v)));
                }
            }
            6 => break,
            _ => return None,
        }
        if ev & 128 != 0 {
            ticks += r.varlen()? as u64;
        }
    }
    if let Ok(mut lv) = LAST_VEL.lock() {
        *lv = last_vel;
    }
    let evs = out.into_iter().map(|(t, e)| (t as f64 / 140.0, e)).collect();
    Some((evs, ticks as f64 / 140.0))
}

/// Standard MIDI file, format 0 or 1. Damaged tracks are read up to the damage.
fn parse_midi(data: &[u8]) -> Option<(Vec<(f64, Ev)>, f64)> {
    if data.len() < 14 || &data[0..4] != b"MThd" {
        return None;
    }
    let hlen = u32::from_be_bytes([data[4], data[5], data[6], data[7]]) as usize;
    let ntrks = u16::from_be_bytes([data[10], data[11]]) as usize;
    let division = u16::from_be_bytes([data[12], data[13]]);
    let mut p = 8usize.checked_add(hlen)?;
    // (tick, track, seq, event); tempo changes as Err(us per quarter note)
    let mut all: Vec<(u64, usize, usize, Result<Ev, u32>)> = Vec::new();
    let mut end_tick = 0u64;
    for trk in 0..ntrks {
        if p + 8 > data.len() {
            break;
        }
        let len = u32::from_be_bytes([data[p + 4], data[p + 5], data[p + 6], data[p + 7]]) as usize;
        let body_start = p + 8;
        let body_end = body_start.saturating_add(len).min(data.len());
        let is_trk = &data[p..p + 4] == b"MTrk";
        p = body_start.saturating_add(len);
        if !is_trk {
            continue;
        }
        let mut r = Reader { d: &data[..body_end], p: body_start };
        let mut tick = 0u64;
        let mut status = 0u8;
        let mut seq = 0usize;
        loop {
            let Some(dt) = r.varlen() else { break };
            tick += dt as u64;
            let Some(mut b) = r.u8() else { break };
            if b < 0x80 {
                if status == 0 {
                    break;
                }
                r.p -= 1;
                b = status;
            }
            let ch = b & 15;
            let ev = match b & 0xf0 {
                0x80 | 0x90 | 0xa0 | 0xb0 | 0xe0 => {
                    status = b;
                    let (Some(a), Some(c)) = (r.u8(), r.u8()) else { break };
                    let (a, c) = (a & 127, c & 127);
                    match b & 0xf0 {
                        0x80 => Some(Ok(Ev::NoteOff(ch, a))),
                        0x90 if c == 0 => Some(Ok(Ev::NoteOff(ch, a))),
                        0x90 => Some(Ok(Ev::NoteOn(ch, a, c))),
                        0xb0 => match a {
                            7 => Some(Ok(Ev::Volume(ch, c))),
                            120 | 123 => Some(Ok(Ev::AllNotesOff(ch))),
                            121 => Some(Ok(Ev::Reset(ch))),
                            _ => None,
                        },
                        0xe0 => Some(Ok(Ev::Bend(ch, a as u16 | (c as u16) << 7))),
                        _ => None,
                    }
                }
                0xc0 | 0xd0 => {
                    status = b;
                    if r.u8().is_none() {
                        break;
                    }
                    None
                }
                _ => {
                    // system: sysex or meta, cancels running status
                    status = 0;
                    if b == 0xff {
                        let Some(ty) = r.u8() else { break };
                        let Some(l) = r.varlen() else { break };
                        let l = l as usize;
                        if r.p + l > body_end {
                            break;
                        }
                        let d = &data[r.p..r.p + l];
                        r.p += l;
                        if ty == 0x2f {
                            break;
                        }
                        if ty == 0x51 && l == 3 {
                            Some(Err((d[0] as u32) << 16 | (d[1] as u32) << 8 | d[2] as u32))
                        } else {
                            None
                        }
                    } else if b == 0xf0 || b == 0xf7 {
                        let Some(l) = r.varlen() else { break };
                        r.p = r.p.saturating_add(l as usize);
                        if r.p > body_end {
                            break;
                        }
                        None
                    } else {
                        break;
                    }
                }
            };
            if let Some(e) = ev {
                all.push((tick, trk, seq, e));
                seq += 1;
            }
        }
        end_tick = end_tick.max(tick);
    }
    all.sort_by_key(|&(t, trk, seq, _)| (t, trk, seq));
    // tick -> seconds
    let smpte = division & 0x8000 != 0;
    let (mut sec_per_tick, fixed) = if smpte {
        let fps = (-((division >> 8) as u8 as i8) as i32).max(1) as f64;
        let tpf = ((division & 0xff) as f64).max(1.0);
        (1.0 / (fps * tpf), true)
    } else {
        let tpq = (division as f64).max(1.0);
        (0.5 / tpq, false)
    };
    let tpq = (division as f64).max(1.0);
    let mut out = Vec::new();
    let mut last_tick = 0u64;
    let mut now = 0.0f64;
    for (t, _, _, e) in all {
        now += (t - last_tick) as f64 * sec_per_tick;
        last_tick = t;
        match e {
            Ok(ev) => out.push((now, ev)),
            Err(us) => {
                if !fixed {
                    sec_per_tick = us.max(1) as f64 / 1_000_000.0 / tpq;
                }
            }
        }
    }
    let length = now + end_tick.saturating_sub(last_tick) as f64 * sec_per_tick;
    Some((out, length))
}

impl MusicPlayer {
    pub fn new(data: &[u8], looping: bool, _genmidi: Option<&[u8]>, _rate: u32, volume: i32) -> Option<MusicPlayer> {
        let (events, length) = if data.len() >= 4 && &data[0..4] == b"MThd" && data.len() < 98304 {
            parse_midi(data)?
        } else {
            parse_mus(data)?
        };
        Some(MusicPlayer {
            events,
            length,
            idx: 0,
            time: 0.0,
            looping,
            paused: false,
            notes: Vec::new(),
            chan_vol: [100; 16],
            bend: [8192; 16],
            volume,
            done: false,
        })
    }

    pub fn set_volume(&mut self, v: i32) { self.volume = v; }

    fn step_events(&mut self) {
        while !self.done {
            if self.idx >= self.events.len() {
                if self.time < self.length {
                    return;
                }
                // end of the track (§5.1): repeat or silence
                if self.looping && self.length > 0.0 {
                    self.idx = 0;
                    self.time -= self.length;
                    self.chan_vol = [100; 16];
                    self.bend = [8192; 16];
                    self.notes.clear();
                    continue;
                }
                self.done = true;
                self.notes.clear();
                return;
            }
            let (t, ev) = self.events[self.idx];
            if t > self.time {
                return;
            }
            self.idx += 1;
            match ev {
                Ev::NoteOff(ch, n) => {
                    for x in self.notes.iter_mut() {
                        if x.chan == ch && x.note == n && x.release.is_none() {
                            x.release = Some(x.age);
                        }
                    }
                }
                Ev::NoteOn(ch, n, vel) => {
                    if vel == 0 {
                        continue;
                    }
                    let freq = 440.0 * 2f32.powf((n as f32 - 69.0) / 12.0);
                    if self.notes.len() > 24 {
                        self.notes.remove(0);
                    }
                    self.notes.push(Note { chan: ch, note: n, vel: vel as f32 / 127.0, phase: 0.0, freq, age: 0.0, release: None, perc: ch == 9, noise: 0x1234567 ^ n as u32 });
                }
                Ev::Bend(ch, b) => self.bend[ch as usize] = b,
                Ev::Volume(ch, v) => self.chan_vol[ch as usize] = v.min(127),
                Ev::AllNotesOff(ch) => self.notes.retain(|x| x.chan != ch),
                Ev::Reset(ch) => self.bend[ch as usize] = 8192,
            }
        }
    }

    pub fn render(&mut self, acc: &mut [f32], rate: u32) {
        if self.paused || self.volume <= 0 || self.done {
            return;
        }
        let frames = acc.len() / 2;
        let dt = 1.0 / rate.max(1) as f32;
        let mv = self.volume as f32 / 15.0 * 2500.0;
        for f in 0..frames {
            self.step_events();
            self.time += dt as f64;
            let mut s = 0.0f32;
            for n in self.notes.iter_mut() {
                let env = match n.release {
                    None => (n.age * 200.0).min(1.0) * (1.0 - (n.age * 0.3).min(0.5)),
                    Some(r) => ((1.0 - (n.age - r) * 6.0).max(0.0)) * 0.5,
                };
                let cv = self.chan_vol[n.chan as usize] as f32 / 127.0;
                let v = if n.perc {
                    n.noise ^= n.noise << 13;
                    n.noise ^= n.noise >> 17;
                    n.noise ^= n.noise << 5;
                    let e = (1.0 - n.age * 8.0).max(0.0);
                    ((n.noise & 0xffff) as f32 / 32768.0 - 1.0) * e * 0.6
                } else {
                    // full range ±2 semitones
                    let b = (self.bend[n.chan as usize] as f32 - 8192.0) / 4096.0;
                    let fr = n.freq * 2f32.powf(b / 12.0);
                    n.phase = (n.phase + fr * dt).fract();
                    let tri = 4.0 * (n.phase - 0.5).abs() - 1.0;
                    tri * env
                };
                s += v * n.vel * cv;
                n.age += dt;
            }
            self.notes.retain(|n| match n.release {
                Some(r) => n.age - r < 0.2,
                None => !(n.perc && n.age > 0.2),
            });
            acc[2 * f] += s * mv;
            acc[2 * f + 1] += s * mv;
        }
    }
}
