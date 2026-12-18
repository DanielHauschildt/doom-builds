//! Music (chapter 11 §7, §8): MUS and MIDI scores played with the GENMIDI instruments on the FM chip of `opl.rs`.
use super::opl::Opl;
use std::collections::VecDeque;

/// Channel numbers in events are MUS numbers: percussion is 15 (MIDI files: channel 9 counts as 15 and 15 as 9).
const PERC: u8 = 15;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EvKind {
    /// `vel` `None`: the last note volume of MIDI channel `mch` (MUS only)
    NoteOn { note: u8, vel: Option<u8>, mch: u8 },
    NoteOff { note: u8 },
    Program(u8),
    Volume(u8),
    AllNotesOff,
    /// −64..63
    Bend(i32),
}

#[derive(Clone, Copy, Debug)]
pub struct Ev {
    /// seconds from the start of the score
    pub t: f64,
    pub ch: u8,
    pub k: EvKind,
}

#[derive(Clone, Debug)]
pub struct Score {
    pub events: Vec<Ev>,
    /// end of the score in seconds
    pub end: f64,
}

fn rd16(d: &[u8], o: usize) -> Option<usize> {
    Some(u16::from_le_bytes([*d.get(o)?, *d.get(o + 1)?]) as usize)
}

/// Parses a music lump (§7); `None` if it is invalid.
pub fn parse(d: &[u8]) -> Option<Score> {
    if d.len() >= 4 && &d[0..4] == b"MThd" && d.len() < 98304 {
        parse_midi(d)
    } else {
        parse_mus(d)
    }
}

pub fn parse_mus(d: &[u8]) -> Option<Score> {
    let mut p = rd16(d, 6)?;
    let mut ticks: u64 = 0;
    let mut map = [0u8; 16];
    let mut seen = [false; 16];
    let mut next_midi = 0u8;
    let mut events = Vec::new();
    let byte = |p: &mut usize| -> Option<u8> {
        let b = *d.get(*p)?;
        *p += 1;
        Some(b)
    };
    loop {
        let b = byte(&mut p)?;
        let ch = b & 15;
        let typ = (b >> 4) & 7;
        let t = ticks as f64 / 140.0;
        if !seen[ch as usize] {
            seen[ch as usize] = true;
            map[ch as usize] = if ch == 15 {
                9
            } else {
                let m = next_midi.min(15);
                next_midi += 1;
                if next_midi == 9 {
                    next_midi += 1;
                }
                m
            };
            events.push(Ev { t, ch, k: EvKind::AllNotesOff });
        }
        let mch = map[ch as usize];
        match typ {
            0 => {
                let n = byte(&mut p)?;
                events.push(Ev { t, ch, k: EvKind::NoteOff { note: n & 127 } });
            }
            1 => {
                let n = byte(&mut p)?;
                let vel = if n & 0x80 != 0 { Some(byte(&mut p)? & 127) } else { None };
                events.push(Ev { t, ch, k: EvKind::NoteOn { note: n & 127, vel, mch } });
            }
            2 => {
                let v = byte(&mut p)?;
                events.push(Ev { t, ch, k: EvKind::Bend((v >> 1) as i32 - 64) });
            }
            3 => {
                let v = byte(&mut p)?;
                match v {
                    11 => events.push(Ev { t, ch, k: EvKind::AllNotesOff }),
                    10 | 12..=14 => {}
                    _ => return None,
                }
            }
            4 => {
                let c = byte(&mut p)?;
                let v = byte(&mut p)?;
                match c {
                    0 => events.push(Ev { t, ch, k: EvKind::Program(v & 0x7f) }),
                    3 => events.push(Ev { t, ch, k: EvKind::Volume(v.min(127)) }),
                    1..=9 => {}
                    _ => return None,
                }
            }
            6 => {
                return Some(Score { events, end: t });
            }
            _ => return None,
        }
        if b & 0x80 != 0 {
            let mut delay: u64 = 0;
            loop {
                let x = byte(&mut p)?;
                delay = (delay << 7) | (x & 0x7f) as u64;
                if x & 0x80 == 0 {
                    break;
                }
            }
            ticks += delay;
        }
    }
}

pub fn parse_midi(d: &[u8]) -> Option<Score> {
    let be32 = |o: usize| -> Option<u32> { Some(u32::from_be_bytes(d.get(o..o + 4)?.try_into().ok()?)) };
    let be16 = |o: usize| -> Option<u32> { Some(u16::from_be_bytes(d.get(o..o + 2)?.try_into().ok()?) as u32) };
    let hlen = be32(4)? as usize;
    let ntracks = be16(10)?;
    let mut division = be16(12)?;
    if division & 0x8000 != 0 || division == 0 {
        division = 96;
    }
    // (tick, track, seq, ch, kind) and tempo changes (tick, µs per beat)
    let mut raw: Vec<(u64, u32, usize, u8, EvKind)> = Vec::new();
    let mut tempos: Vec<(u64, u32)> = Vec::new();
    let mut end_tick = 0u64;
    let mut p = 8 + hlen;
    let mut track = 0u32;
    while track < ntracks && p + 8 <= d.len() {
        let id = &d[p..p + 4];
        let len = be32(p + 4)? as usize;
        let start = p + 8;
        let stop = (start + len).min(d.len());
        p = start + len;
        if id != b"MTrk" {
            continue;
        }
        let t = &d[start..stop];
        let mut q = 0usize;
        let mut tick = 0u64;
        let mut status = 0u8;
        let varlen = |q: &mut usize| -> Option<u64> {
            let mut v = 0u64;
            for _ in 0..4 {
                let x = *t.get(*q)?;
                *q += 1;
                v = (v << 7) | (x & 0x7f) as u64;
                if x & 0x80 == 0 {
                    return Some(v);
                }
            }
            Some(v)
        };
        while q < t.len() {
            let Some(delta) = varlen(&mut q) else { break };
            tick += delta;
            let Some(&b0) = t.get(q) else { break };
            if b0 & 0x80 != 0 {
                q += 1;
                if b0 < 0xf0 {
                    status = b0;
                }
                if b0 >= 0xf0 {
                    if b0 == 0xff {
                        let Some(&typ) = t.get(q) else { break };
                        q += 1;
                        let Some(l) = varlen(&mut q) else { break };
                        let l = l as usize;
                        if typ == 0x51 && l >= 3 && q + 3 <= t.len() {
                            tempos.push((tick, ((t[q] as u32) << 16) | ((t[q + 1] as u32) << 8) | t[q + 2] as u32));
                        }
                        q += l;
                        if typ == 0x2f {
                            break;
                        }
                    } else if b0 == 0xf0 || b0 == 0xf7 {
                        let Some(l) = varlen(&mut q) else { break };
                        q += l as usize;
                    }
                    continue;
                }
            } else if status == 0 {
                break;
            }
            let ty = status & 0xf0;
            let mch = status & 15;
            let ch = match mch {
                9 => 15,
                15 => 9,
                c => c,
            };
            let nb = if ty == 0xc0 || ty == 0xd0 { 1 } else { 2 };
            if q + nb > t.len() {
                break;
            }
            let a = t[q] & 0x7f;
            let b = if nb == 2 { t[q + 1] & 0x7f } else { 0 };
            q += nb;
            let k = match ty {
                0x80 => Some(EvKind::NoteOff { note: a }),
                0x90 => Some(EvKind::NoteOn { note: a, vel: Some(b), mch }),
                0xb0 => match a {
                    7 => Some(EvKind::Volume(b)),
                    123 => Some(EvKind::AllNotesOff),
                    _ => None,
                },
                0xc0 => Some(EvKind::Program(a)),
                0xe0 => Some(EvKind::Bend((((b as u32) << 7 | a as u32) >> 7) as i32 - 64)),
                _ => None,
            };
            if let Some(k) = k {
                raw.push((tick, track, raw.len(), ch, k));
            }
        }
        end_tick = end_tick.max(tick);
        track += 1;
    }
    raw.sort_by_key(|e| (e.0, e.1, e.2));
    tempos.sort_by_key(|e| e.0);
    let to_sec = |tick: u64| -> f64 {
        let mut sec = 0.0;
        let mut last_tick = 0u64;
        let mut tempo = 500_000u32;
        for &(tt, tp) in &tempos {
            if tt >= tick {
                break;
            }
            sec += (tt - last_tick) as f64 * tempo as f64 / 1e6 / division as f64;
            last_tick = tt;
            tempo = tp;
        }
        sec + (tick - last_tick) as f64 * tempo as f64 / 1e6 / division as f64
    };
    let events = raw.into_iter().map(|(tick, _, _, ch, k)| Ev { t: to_sec(tick), ch, k }).collect();
    Some(Score { events, end: to_sec(end_tick) })
}

#[derive(Clone, Copy, Debug, Default)]
struct OpData {
    r20: u8,
    r60: u8,
    r80: u8,
    re0: u8,
    ksl: u8,
    level: u8,
}

#[derive(Clone, Copy, Debug, Default)]
struct InstrVoice {
    m: OpData,
    fb: u8,
    c: OpData,
    offset: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Instrument {
    flags: u16,
    fine_tune: u8,
    fixed_note: u8,
    voices: [InstrVoice; 2],
}

/// Reads the 175 instruments of `GENMIDI` (§8.1).
pub fn parse_genmidi(d: &[u8]) -> Option<Vec<Instrument>> {
    if d.len() < 8 + 175 * 36 {
        return None;
    }
    let op = |b: &[u8]| OpData { r20: b[0], r60: b[1], r80: b[2], re0: b[3], ksl: b[4] & 0xc0, level: b[5] & 63 };
    Some(
        (0..175)
            .map(|i| {
                let b = &d[8 + i * 36..8 + i * 36 + 36];
                let v = |o: usize| InstrVoice {
                    m: op(&b[o..o + 6]),
                    fb: b[o + 6],
                    c: op(&b[o + 7..o + 13]),
                    offset: i16::from_le_bytes([b[o + 14], b[o + 15]]) as i32,
                };
                Instrument {
                    flags: u16::from_le_bytes([b[0], b[1]]),
                    fine_tune: b[2],
                    fixed_note: b[3],
                    voices: [v(4), v(20)],
                }
            })
            .collect(),
    )
}

/// The volume curve M of §8.2.
const VOLUME_MAP: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, 25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47,
    49, 50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72, 73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84,
    85, 86, 87, 88, 89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101, 101, 102, 103, 103, 104, 105, 105,
    106, 107, 107, 108, 109, 109, 110, 110, 111, 112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119,
    119, 120, 120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

/// Frequency number for a pitch index 284..667 (§8.2).
fn fnum_for(index: i32) -> u32 {
    if index == 667 {
        return 876;
    }
    (306.8 * 2f64.powf(index as f64 / 384.0)).round() as u32
}

/// (frequency number, octave) for a pitch index.
pub fn freq_for_index(index: i32) -> (u32, u32) {
    let index = index.max(0);
    if index < 284 {
        return (fnum_for(index), 0);
    }
    let sub = (index - 284) % 384;
    let oct = ((index - 284) / 384).min(7);
    (fnum_for(sub + 284), oct as u32)
}

#[derive(Clone, Copy, Debug, Default)]
struct Chan {
    instr: usize,
    volume_base: u8,
    volume: u8,
    bend: i32,
}

#[derive(Clone, Copy, Debug, Default)]
struct VoiceState {
    ch: u8,
    key: u8,
    note: i32,
    instr: usize,
    second: bool,
    note_volume: u8,
    /// carrier level written last
    car_level: u8,
}

/// Plays one score at a time on the FM chip.
pub struct MusicPlayer {
    rate: u32,
    instruments: Vec<Instrument>,
    opl: Opl,
    score: Option<Score>,
    looping: bool,
    paused: bool,
    pos: usize,
    /// seconds since the start of the score (negative: waiting before a repetition)
    t: f64,
    chans: [Chan; 16],
    voices: [VoiceState; 9],
    alloced: Vec<usize>,
    free: VecDeque<usize>,
    /// last note volume per MIDI channel (MUS "play note" without a volume)
    last_vol: [u8; 16],
    current_volume: u8,
    start_volume: u8,
}

impl MusicPlayer {
    pub fn new(genmidi: Option<&[u8]>, rate: u32) -> MusicPlayer {
        MusicPlayer {
            rate: rate.max(1),
            instruments: genmidi.and_then(parse_genmidi).unwrap_or_default(),
            opl: Opl::new(rate),
            score: None,
            looping: false,
            paused: false,
            pos: 0,
            t: 0.0,
            chans: [Chan::default(); 16],
            voices: [VoiceState::default(); 9],
            alloced: Vec::new(),
            free: (0..9).collect(),
            last_vol: [127; 16],
            current_volume: 64,
            start_volume: 64,
        }
    }

    pub fn set_rate(&mut self, rate: u32) {
        self.rate = rate.max(1);
        self.opl.set_rate(rate);
    }

    pub fn has_instruments(&self) -> bool {
        !self.instruments.is_empty()
    }

    pub fn is_playing(&self) -> bool {
        self.score.is_some()
    }

    pub fn play(&mut self, data: &[u8], looping: bool) {
        self.stop();
        if !self.has_instruments() {
            return;
        }
        self.score = parse(data);
        self.looping = looping;
        self.paused = false;
        self.start_track();
    }

    pub fn stop(&mut self) {
        for v in 0..9 {
            self.opl.set_level(v, 1, 63);
            self.opl.set_level(v, 0, 63);
            self.opl.set_freq(v, 0, 0, false);
        }
        self.alloced.clear();
        self.free = (0..9).collect();
        self.score = None;
        self.paused = false;
    }

    pub fn pause(&mut self) {
        if self.paused || self.score.is_none() {
            return;
        }
        self.paused = true;
        for &v in self.alloced.clone().iter() {
            if self.voices[v].ch != PERC {
                self.opl.set_level(v, 1, 63);
                self.opl.set_level(v, 0, 63);
            }
            self.key_off(v);
        }
    }

    pub fn resume(&mut self) {
        self.paused = false;
    }

    /// Music volume 0..127.
    pub fn set_volume(&mut self, vol: i32) {
        self.current_volume = vol.clamp(0, 127) as u8;
        for c in 0..16u8 {
            if c == PERC {
                self.set_channel_volume(c, self.current_volume, false);
            } else {
                self.set_channel_volume(c, self.chans[c as usize].volume_base, false);
            }
        }
    }

    fn start_track(&mut self) {
        self.pos = 0;
        self.t = 0.0;
        self.start_volume = self.current_volume;
        for c in self.chans.iter_mut() {
            *c = Chan { instr: 0, volume_base: 100, volume: 100.min(self.current_volume), bend: 0 };
        }
    }

    fn set_channel_volume(&mut self, ch: u8, vol: u8, clip_start: bool) {
        let c = &mut self.chans[ch as usize];
        c.volume_base = vol;
        let mut v = vol.min(self.current_volume);
        if clip_start {
            v = v.min(self.start_volume);
        }
        c.volume = v;
        for &vi in self.alloced.clone().iter() {
            if self.voices[vi].ch == ch {
                self.update_volume(vi);
            }
        }
    }

    fn update_volume(&mut self, v: usize) {
        let vs = self.voices[v];
        let chv = self.chans[vs.ch as usize].volume.min(127) as u32;
        let midi_volume = 2 * (VOLUME_MAP[chv as usize] as u32 + 1);
        let full = (VOLUME_MAP[vs.note_volume.min(127) as usize] as u32 * midi_volume) >> 9;
        let car = 63u32.saturating_sub(full) as u8;
        let iv = self.instruments[vs.instr].voices[vs.second as usize];
        self.voices[v].car_level = car;
        self.opl.set_level(v, 1, car | iv.c.ksl);
        if iv.fb & 1 != 0 && iv.m.level != 63 {
            let mv = iv.m.level.max(car);
            self.opl.set_level(v, 0, mv | iv.m.ksl);
        }
    }

    fn update_freq(&mut self, v: usize, key: bool) {
        let vs = self.voices[v];
        let ins = &self.instruments[vs.instr];
        let iv = ins.voices[vs.second as usize];
        let mut note = vs.note;
        if ins.flags & 1 == 0 {
            note += iv.offset;
        }
        while note < 0 {
            note += 12;
        }
        while note > 95 {
            note -= 12;
        }
        let mut idx = 64 + 32 * note + self.chans[vs.ch as usize].bend;
        if vs.second {
            idx += ins.fine_tune as i32 / 2 - 64;
        }
        let (fnum, oct) = freq_for_index(idx);
        self.opl.set_freq(v, fnum, oct, key);
    }

    fn key_off(&mut self, v: usize) {
        // keep the frequency, release the key
        self.update_freq(v, false);
        if let Some(i) = self.alloced.iter().position(|&x| x == v) {
            self.alloced.remove(i);
            self.free.push_back(v);
        }
    }

    fn note_off(&mut self, ch: u8, key: u8) {
        for &v in self.alloced.clone().iter() {
            if self.voices[v].ch == ch && self.voices[v].key == key {
                self.key_off(v);
            }
        }
    }

    fn start_voice(&mut self, v: usize, ch: u8, key: u8, note: i32, instr: usize, second: bool, vol: u8) {
        let iv = self.instruments[instr].voices[second as usize];
        self.voices[v] = VoiceState { ch, key, note, instr, second, note_volume: vol, car_level: 63 };
        // a fresh key-on: make sure the key is released first
        self.opl.set_freq(v, 0, 0, false);
        self.opl.set_op(v, 0, iv.m.r20, iv.m.ksl | iv.m.level, iv.m.r60, iv.m.r80, iv.m.re0);
        self.opl.set_op(v, 1, iv.c.r20, iv.c.ksl | 63, iv.c.r60, iv.c.r80, iv.c.re0);
        self.opl.set_feedback(v, iv.fb);
        self.alloced.push(v);
        self.update_volume(v);
        self.update_freq(v, true);
    }

    fn note_on(&mut self, ch: u8, key: u8, vol: u8) {
        if vol == 0 {
            self.note_off(ch, key);
            return;
        }
        let (instr, mut note) = if ch == PERC {
            if !(35..=81).contains(&key) {
                return;
            }
            (128 + key as usize - 35, 60)
        } else {
            (self.chans[ch as usize].instr, key as i32)
        };
        let ins = self.instruments[instr];
        if ins.flags & 1 != 0 {
            note = ins.fixed_note as i32;
        }
        if self.free.is_empty() {
            // the voice to give way (§8.2 step 2)
            let mut result = self.alloced[0];
            for &v in &self.alloced {
                if self.voices[v].second || self.voices[v].ch >= self.voices[result].ch {
                    result = v;
                }
            }
            self.key_off(result);
        }
        let v = self.free.pop_front().unwrap();
        self.start_voice(v, ch, key, note, instr, false, vol);
        if ins.flags & 4 != 0 {
            if let Some(v2) = self.free.pop_front() {
                self.start_voice(v2, ch, key, note, instr, true, vol);
            }
        }
    }

    fn event(&mut self, e: Ev) {
        let ch = e.ch & 15;
        match e.k {
            EvKind::NoteOn { note, vel, mch } => {
                let vel = match vel {
                    Some(v) => {
                        self.last_vol[mch as usize & 15] = v;
                        v
                    }
                    None => self.last_vol[mch as usize & 15],
                };
                self.note_on(ch, note, vel);
            }
            EvKind::NoteOff { note } => self.note_off(ch, note),
            EvKind::Program(p) => self.chans[ch as usize].instr = p as usize & 127,
            EvKind::Volume(v) => self.set_channel_volume(ch, v, true),
            EvKind::AllNotesOff => {
                for &v in self.alloced.clone().iter() {
                    if self.voices[v].ch == ch {
                        self.key_off(v);
                    }
                }
            }
            EvKind::Bend(b) => {
                self.chans[ch as usize].bend = b;
                let vs: Vec<usize> = self.alloced.iter().copied().filter(|&v| self.voices[v].ch == ch).collect();
                for v in vs {
                    self.update_freq(v, true);
                    // counts as most recently used
                    if let Some(i) = self.alloced.iter().position(|&x| x == v) {
                        self.alloced.remove(i);
                        self.alloced.push(v);
                    }
                }
            }
        }
    }

    /// Adds the music to `out` (mono, f64 sample units).
    pub fn render_add(&mut self, out: &mut [f64]) {
        let dt = 1.0 / self.rate as f64;
        let gain = if self.current_volume == 0 { 0.0 } else { 1.0 };
        let mut start = 0;
        const BLOCK: usize = 32;
        while start < out.len() {
            let end = (start + BLOCK).min(out.len());
            if !self.paused {
                if let Some(score) = self.score.take() {
                    let mut keep = true;
                    while self.pos < score.events.len() && score.events[self.pos].t <= self.t {
                        let e = score.events[self.pos];
                        self.pos += 1;
                        self.event(e);
                    }
                    if self.pos >= score.events.len() && self.t >= score.end {
                        if self.looping {
                            self.start_track();
                            // the repetition comes 5 ms after the end
                            self.t = -0.005;
                        } else {
                            keep = false;
                            for &v in self.alloced.clone().iter() {
                                self.key_off(v);
                            }
                        }
                    }
                    if keep {
                        self.score = Some(score);
                    }
                    if self.score.is_some() {
                        self.t += dt * (end - start) as f64;
                    }
                }
            }
            self.opl.render_add(&mut out[start..end], gain);
            start = end;
        }
    }
}
