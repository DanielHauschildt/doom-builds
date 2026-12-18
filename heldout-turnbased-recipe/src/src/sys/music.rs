//! Music: MUS scores (chapter 11 §7) played by a small two-operator FM synthesizer with the GENMIDI
//! instruments (§8). It approximates the OPL2 chip; §8 allows any synthesizer as a substitute.

#[derive(Clone, Copy, Default)]
struct OpDef {
    mult: f32,
    level: f32, // attenuation factor 0..1 (1 = full)
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    wave: u8,
}

#[derive(Clone, Copy, Default)]
struct VoiceDef {
    m: OpDef,
    c: OpDef,
    feedback: f32,
    additive: bool,
    carrier_level_raw: u8,
    mod_level_raw: u8,
    offset: i32,
}

#[derive(Clone, Copy, Default)]
struct Instrument {
    fixed: bool,
    double: bool,
    fine: i32,
    note: i32,
    v: [VoiceDef; 2],
}

const MULT: [f32; 16] = [0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 10.0, 12.0, 12.0, 15.0, 15.0];

fn rate_time(r: u8, attack: bool) -> f32 {
    if r == 0 {
        return 1.0e9;
    }
    // seconds for a full attack or decay at this rate (rough OPL figures)
    let base = if attack { 2.8 } else { 39.0 };
    base / 2f32.powf(r as f32 - 1.0) * 1.0
}

fn op(d: &[u8]) -> (OpDef, u8) {
    let level_raw = d[5] & 0x3f;
    (
        OpDef {
            mult: MULT[(d[0] & 15) as usize],
            level: 10f32.powf(-(level_raw as f32 * 0.75) / 20.0),
            attack: rate_time(d[1] >> 4, true),
            decay: rate_time(d[1] & 15, false),
            sustain: 10f32.powf(-((d[2] >> 4) as f32 * 3.0) / 20.0),
            release: rate_time(d[2] & 15, false),
            wave: d[3] & 3,
        },
        level_raw,
    )
}

fn parse_genmidi(g: &[u8]) -> Vec<Instrument> {
    let mut v = Vec::new();
    for i in 0..175 {
        let b = 8 + i * 36;
        if b + 36 > g.len() {
            v.push(Instrument::default());
            continue;
        }
        let d = &g[b..b + 36];
        let flags = u16::from_le_bytes([d[0], d[1]]);
        let mut ins = Instrument { fixed: flags & 1 != 0, double: flags & 4 != 0, fine: d[2] as i32, note: d[3] as i32, v: Default::default() };
        for k in 0..2 {
            let vd = &d[4 + k * 16..4 + k * 16 + 16];
            let (m, ml) = op(&vd[0..6]);
            let (c, cl) = op(&vd[7..13]);
            ins.v[k] = VoiceDef {
                m,
                c,
                feedback: ((vd[6] >> 1) & 7) as f32,
                additive: vd[6] & 1 != 0,
                carrier_level_raw: cl,
                mod_level_raw: ml,
                offset: i16::from_le_bytes([vd[14], vd[15]]) as i32,
            };
        }
        v.push(ins);
    }
    v
}

#[derive(Clone, Copy)]
struct Env {
    stage: u8, // 0 attack 1 decay 2 sustain 3 release 4 off
    level: f32,
}

impl Env {
    fn step(&mut self, o: &OpDef, dt: f32) -> f32 {
        match self.stage {
            0 => {
                self.level += dt / o.attack.max(0.0005);
                if self.level >= 1.0 {
                    self.level = 1.0;
                    self.stage = 1;
                }
            }
            1 => {
                self.level -= dt / o.decay * (1.0 - o.sustain).max(0.01);
                if self.level <= o.sustain {
                    self.level = o.sustain;
                    self.stage = 2;
                }
            }
            3 => {
                self.level -= dt / o.release;
                if self.level <= 0.0 {
                    self.level = 0.0;
                    self.stage = 4;
                }
            }
            _ => {}
        }
        self.level
    }
}

#[derive(Clone, Copy)]
struct Voice {
    active: bool,
    channel: usize,
    note: i32,
    def: VoiceDef,
    freq: f32,
    base_note: f32,
    fine: f32,
    gain: f32,
    pm: f32,
    pc: f32,
    fb: [f32; 2],
    em: Env,
    ec: Env,
    age: u64,
    second: bool,
}

fn wave(w: u8, ph: f32) -> f32 {
    let s = (ph * std::f32::consts::TAU).sin();
    match w {
        1 => s.max(0.0),
        2 => s.abs(),
        3 => {
            if (ph.fract() % 0.5) < 0.25 {
                s.abs()
            } else {
                0.0
            }
        }
        _ => s,
    }
}

const VOLUME_MAP: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, 25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47, 49, 50, 52, 54, 55, 57, 59,
    60, 61, 63, 64, 66, 67, 68, 69, 71, 72, 73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84, 85, 86, 87, 88, 89, 90, 91, 92, 92, 93, 94, 95, 96, 96,
    97, 98, 99, 99, 100, 101, 101, 102, 103, 103, 104, 105, 105, 106, 107, 107, 108, 109, 109, 110, 110, 111, 112, 112, 113, 113, 114, 114, 115, 115,
    116, 117, 117, 118, 118, 119, 119, 120, 120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

pub struct MusicPlayer {
    instruments: Vec<Instrument>,
    events: Vec<(f64, Ev)>,
    time: f64,
    pos: usize,
    looping: bool,
    playing: bool,
    pub paused: bool,
    rate: f32,
    voices: [Voice; 9],
    ch_instr: [usize; 16],
    ch_volume: [i32; 16],
    ch_bend: [i32; 16],
    last_vol: [i32; 16],
    age: u64,
    pub volume: i32, // 0..15
}

impl MusicPlayer {
    pub fn new(genmidi: &[u8], rate: f32) -> MusicPlayer {
        let v = Voice {
            active: false,
            channel: 0,
            note: 0,
            def: VoiceDef::default(),
            freq: 0.0,
            base_note: 0.0,
            fine: 0.0,
            gain: 0.0,
            pm: 0.0,
            pc: 0.0,
            fb: [0.0; 2],
            em: Env { stage: 4, level: 0.0 },
            ec: Env { stage: 4, level: 0.0 },
            age: 0,
            second: false,
        };
        MusicPlayer {
            instruments: parse_genmidi(genmidi),
            events: Vec::new(),
            time: 0.0,
            pos: 0,
            looping: false,
            playing: false,
            paused: false,
            rate,
            voices: [v; 9],
            ch_instr: [0; 16],
            ch_volume: [100; 16],
            ch_bend: [128; 16],
            last_vol: [127; 16],
            age: 0,
            volume: 8,
        }
    }

    pub fn play(&mut self, lump: &[u8], looping: bool) {
        self.stop();
        let evs = if lump.len() >= 4 && &lump[0..4] == b"MThd" && lump.len() < 98304 {
            parse_midi(lump)
        } else {
            parse_mus(lump)
        };
        let Some(evs) = evs else { return };
        self.events = evs;
        self.looping = looping;
        self.restart();
        self.playing = true;
    }

    fn restart(&mut self) {
        self.pos = 0;
        self.time = 0.0;
        self.ch_instr = [0; 16];
        self.ch_volume = [100; 16];
        self.ch_bend = [128; 16];
    }

    pub fn stop(&mut self) {
        self.playing = false;
        for v in self.voices.iter_mut() {
            v.active = false;
        }
    }

    fn note_off(&mut self, ch: usize, note: i32) {
        for v in self.voices.iter_mut() {
            if v.active && v.channel == ch && v.note == note && v.ec.stage < 3 {
                v.em.stage = 3;
                v.ec.stage = 3;
            }
        }
    }

    fn set_freq(v: &mut Voice, bend: i32) {
        let n = v.base_note + (bend - 128) as f32 / 64.0 + v.fine;
        v.freq = 440.0 * 2f32.powf((n - 69.0) / 12.0);
    }

    fn alloc_voice(&mut self) -> usize {
        if let Some(i) = (0..9).filter(|&i| !self.voices[i].active).min_by_key(|&i| self.voices[i].age) {
            return i;
        }
        let i = (0..9).min_by_key(|&i| self.voices[i].age).unwrap();
        i
    }

    fn note_on(&mut self, ch: usize, note: i32, vol: i32) {
        if vol == 0 {
            self.note_off(ch, note);
            return;
        }
        let (ins_i, mut play) = if ch == 15 {
            if !(35..=81).contains(&note) {
                return;
            }
            (128 + (note - 35) as usize, 60)
        } else {
            (self.ch_instr[ch], note)
        };
        let ins = self.instruments.get(ins_i).copied().unwrap_or_default();
        if ins.fixed {
            play = ins.note;
        }
        let nv = if ins.double { 2 } else { 1 };
        for k in 0..nv {
            if k == 1 && self.voices.iter().all(|v| v.active) {
                break;
            }
            let vi = self.alloc_voice();
            let d = ins.v[k];
            let mut n = play + if ins.fixed { 0 } else { d.offset };
            while n < 0 {
                n += 12;
            }
            while n > 95 {
                n -= 12;
            }
            let chv = self.ch_volume[ch].min(127).max(0) as usize;
            let level = 63 - (VOLUME_MAP[vol.clamp(0, 127) as usize] as i32 * 2 * (VOLUME_MAP[chv] as i32 + 1) / 512);
            let att = 63 - level;
            let _ = att;
            let gain = 10f32.powf(-((level.max(d.carrier_level_raw as i32)) as f32 * 0.75) / 20.0);
            self.age += 1;
            let v = &mut self.voices[vi];
            *v = Voice {
                active: true,
                channel: ch,
                note,
                def: d,
                freq: 0.0,
                base_note: n as f32,
                fine: if k == 1 { (ins.fine / 2 - 64) as f32 / 32.0 } else { 0.0 },
                gain,
                pm: 0.0,
                pc: 0.0,
                fb: [0.0; 2],
                em: Env { stage: 0, level: 0.0 },
                ec: Env { stage: 0, level: 0.0 },
                age: self.age,
                second: k == 1,
            };
            let b = self.ch_bend[ch];
            Self::set_freq(v, b);
        }
    }

    fn run_event(&mut self, e: Ev) {
        match e {
            Ev::Off(ch, n) => self.note_off(ch as usize, n as i32),
            Ev::On(ch, n, v) => self.note_on(ch as usize, n as i32, v as i32),
            Ev::Bend(ch, b) => {
                let ch = ch as usize;
                self.ch_bend[ch] = b as i32;
                for v in self.voices.iter_mut() {
                    if v.active && v.channel == ch {
                        Self::set_freq(v, b as i32);
                    }
                }
            }
            Ev::AllOff(ch) => {
                for v in self.voices.iter_mut() {
                    if v.channel == ch as usize {
                        v.em.stage = 3;
                        v.ec.stage = 3;
                    }
                }
            }
            Ev::Instr(ch, i) => self.ch_instr[ch as usize] = (i & 127) as usize,
            Ev::Volume(ch, v) => self.ch_volume[ch as usize] = (v as i32).min(127),
            Ev::End => {}
        }
    }

    /// Adds `n` mono samples (scaled to i32 16-bit range) to `out` (stereo interleaved).
    pub fn mix(&mut self, out: &mut [i32]) {
        if self.paused || self.volume == 0 {
            return;
        }
        let dt = 1.0 / self.rate;
        let vol = self.volume as f32 / 15.0 * 3500.0;
        for frame in out.chunks_mut(2) {
            if self.playing {
                while self.playing && self.pos < self.events.len() && self.events[self.pos].0 <= self.time {
                    let e = self.events[self.pos].1;
                    self.pos += 1;
                    self.run_event(e);
                }
                if self.pos >= self.events.len() {
                    if self.looping {
                        self.restart();
                    } else {
                        self.playing = false;
                        for v in self.voices.iter_mut() {
                            v.em.stage = 3;
                            v.ec.stage = 3;
                        }
                    }
                }
                self.time += dt as f64;
            }
            let mut acc = 0.0f32;
            for v in self.voices.iter_mut() {
                if !v.active {
                    continue;
                }
                let d = v.def;
                let em = v.em.step(&d.m, dt);
                let ec = v.ec.step(&d.c, dt);
                if v.ec.stage == 4 {
                    v.active = false;
                    continue;
                }
                let fbk = if d.feedback > 0.0 { (v.fb[0] + v.fb[1]) * 0.5 * 2f32.powf(d.feedback - 9.0) * 4.0 } else { 0.0 };
                let m = wave(d.m.wave, v.pm + fbk) * em * d.m.level;
                v.fb[1] = v.fb[0];
                v.fb[0] = m;
                let c = if d.additive { wave(d.c.wave, v.pc) * ec * v.gain + m * v.gain } else { wave(d.c.wave, v.pc + m * 2.0) * ec * v.gain };
                acc += c;
                v.pm = (v.pm + v.freq * d.m.mult * dt).fract();
                v.pc = (v.pc + v.freq * d.c.mult * dt).fract();
            }
            let s = (acc * vol) as i32;
            frame[0] += s;
            if frame.len() > 1 {
                frame[1] += s;
            }
        }
    }
}

/// Renders 20 seconds of a score into a WAV file (for checking by ear and by numbers).
pub fn write_test_wav(genmidi: &[u8], mus: &[u8], path: &str) {
    let rate = 22050u32;
    let mut m = MusicPlayer::new(genmidi, rate as f32);
    m.volume = 15;
    m.play(mus, false);
    let mut buf = vec![0i32; rate as usize * 2 * 20];
    m.mix(&mut buf);
    let mut out = Vec::new();
    let data_len = (buf.len() * 2) as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    let mut peak = 0;
    for s in &buf {
        peak = peak.max(s.abs());
        out.extend_from_slice(&((*s).clamp(-32768, 32767) as i16).to_le_bytes());
    }
    let _ = std::fs::write(path, out);
    println!("peak {} active-voice-end {}", peak, m.voices.iter().filter(|v| v.active).count());
}

#[derive(Clone, Copy, Debug)]
enum Ev {
    Off(u8, u8),
    On(u8, u8, u8),
    Bend(u8, u8),
    AllOff(u8),
    Instr(u8, u8),
    Volume(u8, u8),
    End,
}

/// MUS score (§7) to a list of timed events (seconds).
fn parse_mus(s: &[u8]) -> Option<Vec<(f64, Ev)>> {
    if s.len() < 16 || &s[0..3] != b"MUS" {
        return None;
    }
    let mut pos = u16::from_le_bytes([s[6], s[7]]) as usize;
    let mut t: u64 = 0;
    let mut out = Vec::new();
    let mut last_vol = [127u8; 16];
    let get = |p: &mut usize| -> u8 {
        let b = *s.get(*p).unwrap_or(&0);
        *p += 1;
        b
    };
    loop {
        if pos >= s.len() {
            break;
        }
        let ev = get(&mut pos);
        let ch = ev & 15;
        let time = t as f64 / 140.0;
        match (ev >> 4) & 7 {
            0 => out.push((time, Ev::Off(ch, get(&mut pos) & 127))),
            1 => {
                let b = get(&mut pos);
                if b & 128 != 0 {
                    last_vol[ch as usize] = get(&mut pos) & 127;
                }
                out.push((time, Ev::On(ch, b & 127, last_vol[ch as usize])));
            }
            2 => out.push((time, Ev::Bend(ch, get(&mut pos)))),
            3 => {
                let b = get(&mut pos);
                if b == 10 || b == 11 {
                    out.push((time, Ev::AllOff(ch)));
                }
            }
            4 => {
                let c = get(&mut pos);
                let v = get(&mut pos);
                match c {
                    0 => out.push((time, Ev::Instr(ch, v))),
                    3 => out.push((time, Ev::Volume(ch, v))),
                    _ => {}
                }
            }
            6 => {
                out.push((time, Ev::End));
                break;
            }
            _ => break,
        }
        if ev & 128 != 0 {
            let mut d: u64 = 0;
            loop {
                let b = get(&mut pos);
                d = (d << 7) | (b & 127) as u64;
                if b & 128 == 0 {
                    break;
                }
            }
            t += d;
        }
    }
    Some(out)
}

fn midi_vlq(s: &[u8], p: &mut usize) -> u32 {
    let mut v = 0u32;
    for _ in 0..4 {
        let b = *s.get(*p).unwrap_or(&0);
        *p += 1;
        v = (v << 7) | (b & 127) as u32;
        if b & 128 == 0 {
            break;
        }
    }
    v
}

/// Standard MIDI file to a list of timed events (seconds); channels 9 and 15 swap (§8).
fn parse_midi(s: &[u8]) -> Option<Vec<(f64, Ev)>> {
    if s.len() < 14 {
        return None;
    }
    let ntracks = u16::from_be_bytes([s[10], s[11]]) as usize;
    let division = u16::from_be_bytes([s[12], s[13]]);
    if division & 0x8000 != 0 || division == 0 {
        return None;
    }
    let ppq = division as f64;
    // raw events with tick times; tempo events kept for the time map
    let mut raw: Vec<(u64, usize, Option<Ev>, Option<u32>)> = Vec::new(); // tick, order, event, tempo
    let mut p = 8 + u32::from_be_bytes([s[4], s[5], s[6], s[7]]) as usize;
    let mut order = 0usize;
    for _ in 0..ntracks {
        if p + 8 > s.len() {
            break;
        }
        let len = u32::from_be_bytes([s[p + 4], s[p + 5], s[p + 6], s[p + 7]]) as usize;
        let is_track = &s[p..p + 4] == b"MTrk";
        let start = p + 8;
        let end = (start + len).min(s.len());
        p = start + len;
        if !is_track {
            continue;
        }
        let mut q = start;
        let mut tick = 0u64;
        let mut status = 0u8;
        while q < end {
            tick += midi_vlq(s, &mut q) as u64;
            if q >= end {
                break;
            }
            let mut b = s[q];
            if b & 0x80 != 0 {
                q += 1;
                if b < 0xf0 {
                    status = b;
                }
            } else {
                b = status;
            }
            let rd = |q: &mut usize| -> u8 {
                let v = *s.get(*q).unwrap_or(&0);
                *q += 1;
                v
            };
            if b == 0xff {
                let typ = rd(&mut q);
                let l = midi_vlq(s, &mut q) as usize;
                if typ == 0x51 && l == 3 && q + 3 <= s.len() {
                    let t = ((s[q] as u32) << 16) | ((s[q + 1] as u32) << 8) | s[q + 2] as u32;
                    raw.push((tick, order, None, Some(t)));
                    order += 1;
                }
                if typ == 0x2f {
                    break;
                }
                q += l;
                continue;
            }
            if b == 0xf0 || b == 0xf7 {
                let l = midi_vlq(s, &mut q) as usize;
                q += l;
                continue;
            }
            let mut ch = b & 15;
            ch = match ch {
                9 => 15,
                15 => 9,
                c => c,
            };
            let ev = match b & 0xf0 {
                0x80 => {
                    let n = rd(&mut q);
                    rd(&mut q);
                    Some(Ev::Off(ch, n & 127))
                }
                0x90 => {
                    let n = rd(&mut q);
                    let v = rd(&mut q);
                    Some(if v == 0 { Ev::Off(ch, n & 127) } else { Ev::On(ch, n & 127, v & 127) })
                }
                0xa0 => {
                    q += 2;
                    None
                }
                0xb0 => {
                    let c = rd(&mut q);
                    let v = rd(&mut q);
                    match c {
                        7 => Some(Ev::Volume(ch, v)),
                        120 | 123 => Some(Ev::AllOff(ch)),
                        _ => None,
                    }
                }
                0xc0 => Some(Ev::Instr(ch, rd(&mut q))),
                0xd0 => {
                    q += 1;
                    None
                }
                0xe0 => {
                    let lo = rd(&mut q) as u32;
                    let hi = rd(&mut q) as u32;
                    Some(Ev::Bend(ch, (((hi << 7) | lo) >> 6) as u8))
                }
                _ => break,
            };
            if let Some(e) = ev {
                raw.push((tick, order, Some(e), None));
                order += 1;
            }
        }
    }
    raw.sort_by_key(|r| (r.0, r.1));
    let mut out = Vec::new();
    let mut tempo = 500000.0f64;
    let mut last_tick = 0u64;
    let mut secs = 0.0f64;
    for (tick, _, ev, t) in raw {
        secs += (tick - last_tick) as f64 * tempo / 1.0e6 / ppq;
        last_tick = tick;
        if let Some(t) = t {
            tempo = t as f64;
        }
        if let Some(e) = ev {
            out.push((secs, e));
        }
    }
    out.push((secs, Ev::End));
    Some(out)
}
