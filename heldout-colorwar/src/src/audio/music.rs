//! Music lumps (chapter 11 §7) and their playing.
use super::synth::Synth;
use crate::game::Wad;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Note {
    Off(u8, u8),
    On(u8, u8, u8),
    /// 64 is the middle of 0 to 127
    Bend(u8, i32),
    Program(u8, u8),
    Volume(u8, u8),
    AllOff(u8),
}

/// Events with their times in seconds, and the length of the piece.
#[derive(Default, Clone)]
pub struct Score {
    pub ev: Vec<(f64, Note)>,
    pub len: f64,
}

pub fn read(d: &[u8], last: &mut [u8; 16]) -> Option<Score> {
    if d.starts_with(b"MThd") && d.len() < 98304 { midi(d) } else { mus(d, last) }
}

fn mus(d: &[u8], last: &mut [u8; 16]) -> Option<Score> {
    let mut p = u16::from_le_bytes([*d.get(6)?, *d.get(7)?]) as usize;
    let mut s = Score::default();
    let mut t = 0u64;
    loop {
        let e = *d.get(p)?;
        p += 1;
        let c = e & 15;
        let mut byte = || {
            p += 1;
            d.get(p - 1).copied()
        };
        let at = t as f64 / 140.0;
        match e >> 4 & 7 {
            0 => s.ev.push((at, Note::Off(c, byte()? & 127))),
            1 => {
                let n = byte()?;
                if n & 128 != 0 {
                    last[c as usize] = byte()? & 127;
                }
                s.ev.push((at, Note::On(c, n & 127, last[c as usize])));
            }
            2 => s.ev.push((at, Note::Bend(c, byte()? as i32 >> 1))),
            3 => match byte()? {
                10 | 11 => s.ev.push((at, Note::AllOff(c))),
                12..=14 => {}
                _ => return None,
            },
            4 => match (byte()?, byte()?) {
                (0, v) => s.ev.push((at, Note::Program(c, v & 127))),
                (3, v) => s.ev.push((at, Note::Volume(c, v.min(127)))),
                (1..=9, _) => {}
                _ => return None,
            },
            6 => {
                s.len = at;
                return Some(s);
            }
            _ => return None,
        }
        if e & 128 != 0 {
            let mut w = 0u64;
            loop {
                let b = byte()?;
                w = w << 7 | (b & 127) as u64;
                if b & 128 == 0 {
                    break;
                }
            }
            t += w;
        }
    }
}

fn midi(d: &[u8]) -> Option<Score> {
    let be = |o: usize, n: usize| d.get(o..o + n).map(|b| b.iter().fold(0usize, |a, x| a << 8 | *x as usize));
    let div = be(12, 2)?;
    let mut p = 8 + be(4, 4)?;
    // events with their times in ticks, and changes of speed
    let mut ev: Vec<(u64, usize, Option<Note>, f64)> = vec![];
    let mut end = 0;
    while p + 8 <= d.len() {
        let len = be(p + 4, 4)?;
        let (is, stop) = (&d[p..p + 4] == b"MTrk", (p + 8 + len).min(d.len()));
        let mut q = p + 8;
        p = stop;
        if !is {
            continue;
        }
        let (mut t, mut run) = (0u64, 0u8);
        while q < stop {
            let var = |q: &mut usize| {
                let mut v = 0u64;
                while let Some(&b) = d.get(*q) {
                    *q += 1;
                    v = v << 7 | (b & 127) as u64;
                    if b & 128 == 0 {
                        break;
                    }
                }
                v
            };
            t += var(&mut q);
            let mut s = *d.get(q)?;
            if s & 128 != 0 { q += 1 } else { s = run }
            if s >= 0xF0 {
                let kind = if s == 0xFF { q += 1; *d.get(q - 1)? } else { 0 };
                let n = var(&mut q) as usize;
                if kind == 0x51 && n == 3 {
                    ev.push((t, ev.len(), None, be(q, 3)? as f64 / 1.0e6));
                }
                q += n;
                if kind == 0x2F {
                    break;
                }
                continue;
            }
            run = s;
            let a = *d.get(q)?;
            let b = d.get(q + 1).copied().unwrap_or(0);
            q += if matches!(s >> 4, 0xC | 0xD) { 1 } else { 2 };
            // percussion has the number 15 in the other format
            let c = match s & 15 {
                9 => 15,
                15 => 9,
                c => c,
            };
            let e = match s >> 4 {
                8 => Note::Off(c, a),
                9 => Note::On(c, a, b),
                0xB if a == 7 => Note::Volume(c, b),
                0xB if a == 120 || a == 123 => Note::AllOff(c),
                0xC => Note::Program(c, a),
                0xE => Note::Bend(c, b as i32),
                _ => continue,
            };
            ev.push((t, ev.len(), Some(e), 0.0));
        }
        end = end.max(t);
    }
    ev.sort_by_key(|e| (e.0, e.1));
    let (mut beat, mut at, mut now) = (0.5, 0.0, 0u64);
    let per = if div & 0x8000 != 0 || div == 0 { 96.0 } else { div as f64 };
    let mut s = Score::default();
    for (t, _, e, b) in ev {
        at += (t - now) as f64 / per * beat;
        now = t;
        match e {
            Some(e) => s.ev.push((at, e)),
            None => beat = b,
        }
    }
    s.len = at + (end.max(now) - now) as f64 / per * beat;
    Some(s)
}

pub struct Player {
    rate: f64,
    synth: Option<Synth>,
    score: Option<Score>,
    looping: bool,
    time: f64,
    next: usize,
    paused: bool,
    last: [u8; 16],
}

impl Player {
    pub fn new(wad: &Wad, rate: i32) -> Player {
        Player { rate: rate as f64, synth: wad.get("GENMIDI").and_then(|g| Synth::new(g, rate as f32)), score: None, looping: false, time: 0.0, next: 0, paused: false, last: [127; 16] }
    }
    pub fn play(&mut self, lump: Option<&[u8]>, looping: bool) {
        self.score = lump.and_then(|d| read(d, &mut self.last));
        self.looping = looping;
        self.paused = false;
        self.restart();
    }
    fn restart(&mut self) {
        self.time = 0.0;
        self.next = 0;
        if let Some(s) = &mut self.synth {
            s.restart();
        }
    }
    pub fn pause(&mut self, on: bool) {
        if on != self.paused {
            self.paused = on;
            if let (true, Some(s)) = (on, &mut self.synth) {
                s.silence();
            }
        }
    }
    pub fn volume(&mut self, v: i32) {
        if let Some(s) = &mut self.synth {
            s.set_volume(v);
        }
    }
    /// Adds the next samples, left and right in turn.
    pub fn add(&mut self, out: &mut [f32]) {
        let (Some(syn), Some(score)) = (&mut self.synth, &self.score) else { return };
        let mut again = false;
        for f in out.chunks_exact_mut(2) {
            if !self.paused && !again {
                while let Some((t, e)) = score.ev.get(self.next) {
                    if *t > self.time {
                        break;
                    }
                    syn.event(*e);
                    self.next += 1;
                }
                self.time += 1.0 / self.rate;
                if self.time >= score.len + 0.005 && self.next >= score.ev.len() {
                    if self.looping && score.len > 0.0 {
                        again = true;
                    } else {
                        syn.silence();
                    }
                }
            }
            let s = syn.sample();
            f[0] += s;
            f[1] += s;
        }
        if again {
            self.restart();
        }
    }
}
