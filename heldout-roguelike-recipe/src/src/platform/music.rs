//! Music player for Doom MUS lumps, synthesized with a 2-operator FM
//! approximation of the OPL2 chip using the instruments of the GENMIDI lump
//! (spec 11, sections 7 and 8). Self-contained: no SDL types.
//! Standard MIDI files (as used by Freedoom) are played through the same synth.

// Not yet wired into the game loop / audio callback.

const OUT_RATE: f64 = 44100.0;
const OPL_CLOCK_RATE: f64 = 49716.0;
/// 44100 / 140
const SAMPLES_PER_TICK: u32 = 315;
/// A repetition starts 5 ms after the end of the score.
const LOOP_DELAY_SAMPLES: u32 = 221;
const NUM_VOICES: usize = 9;
const PERC_CH: usize = 15;
const NUM_INSTRS: usize = 175;
/// Output scale of the sum of all voices (each voice is at most +-1.0).
const GAIN: f32 = 8000.0;

/// The M table of spec 8.2.
const VOLUME_MAP: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, //
    25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47, 49, //
    50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72, //
    73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84, 85, 86, 87, 88, //
    89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101, //
    101, 102, 103, 103, 104, 105, 105, 106, 107, 107, 108, 109, 109, 110, 110, 111, //
    112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119, 119, 120, //
    120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

/// OPL frequency multiplier, times two (0.5, 1, 2, ... 15).
const MULT_X2: [u32; 16] = [1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 20, 24, 24, 30, 30];

/// Key scale level attenuation (dB) at block 7 by the top 4 bits of fnum.
const KSL_DB: [f32; 16] = [
    0.0, 9.0, 12.0, 13.875, 15.0, 16.125, 16.875, 17.625, 18.0, 18.75, 19.125, 19.5, 19.875,
    20.25, 20.625, 21.0,
];
/// KSL register value -> fraction of 6 dB/octave (0, 3, 1.5, 6 dB/oct).
const KSL_FACTOR: [f32; 4] = [0.0, 0.5, 0.25, 1.0];

/// Attenuation unit of the envelope / amplitude table: 0.1875 dB (OPL EG step).
const ATT_STEP_DB: f64 = 0.1875;
const ENV_MAX: f32 = 511.0;
const AMP_TABLE_LEN: usize = 1024;
const WAVE_LEN: usize = 1024;

// ---------------------------------------------------------------------------
// Instruments

#[derive(Clone, Copy, Default)]
struct OpDef {
    am: bool,
    vib: bool,
    egt: bool,
    ksr: bool,
    mult: u8,
    ar: u8,
    dr: u8,
    sl: u8,
    rr: u8,
    wave: u8,
    ksl: u8,
    level: u8,
}

impl OpDef {
    fn parse(b: &[u8]) -> OpDef {
        let t = b[0];
        OpDef {
            am: t & 0x80 != 0,
            vib: t & 0x40 != 0,
            egt: t & 0x20 != 0,
            ksr: t & 0x10 != 0,
            mult: t & 0x0f,
            ar: b[1] >> 4,
            dr: b[1] & 0x0f,
            sl: b[2] >> 4,
            rr: b[2] & 0x0f,
            wave: b[3] & 3,
            ksl: b[4] >> 6,
            level: b[5] & 0x3f,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct VoiceDef {
    modulator: OpDef,
    carrier: OpDef,
    feedback: u8,
    additive: bool,
    offset: i16,
}

impl VoiceDef {
    fn parse(b: &[u8]) -> VoiceDef {
        VoiceDef {
            modulator: OpDef::parse(&b[0..6]),
            feedback: (b[6] >> 1) & 7,
            additive: b[6] & 1 != 0,
            carrier: OpDef::parse(&b[7..13]),
            offset: i16::from_le_bytes([b[14], b[15]]),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Instrument {
    fixed: bool,
    double: bool,
    fine_tune: u8,
    fixed_note: u8,
    voices: [VoiceDef; 2],
}

fn parse_genmidi(data: &[u8]) -> Vec<Instrument> {
    if data.len() < 8 + NUM_INSTRS * 36 {
        return Vec::new();
    }
    (0..NUM_INSTRS)
        .map(|i| {
            let b = &data[8 + i * 36..8 + i * 36 + 36];
            let flags = u16::from_le_bytes([b[0], b[1]]);
            Instrument {
                fixed: flags & 1 != 0,
                double: flags & 4 != 0,
                fine_tune: b[2],
                fixed_note: b[3],
                voices: [VoiceDef::parse(&b[4..20]), VoiceDef::parse(&b[20..36])],
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// MUS score

#[derive(Clone, Copy)]
enum Ev {
    NoteOff { ch: u8, key: u8 },
    NoteOn { ch: u8, key: u8, vel: u8 },
    Bend { ch: u8, bend: u8 },
    AllNotesOff { ch: u8 },
    Instrument { ch: u8, instr: u8 },
    Volume { ch: u8, vol: u8 },
    Nop,
    End,
}

#[derive(Clone, Copy)]
struct Event {
    ev: Ev,
    /// waiting time after the event, in output samples
    delay: u32,
}

/// Parses a MUS lump into events. `note_vol` is the last note volume per MIDI
/// channel (updated only if the whole lump is valid). None = invalid.
fn parse_mus(lump: &[u8], note_vol: &mut [u8; 16]) -> Option<Vec<Event>> {
    if lump.len() < 16 {
        return None;
    }
    let start = u16::from_le_bytes([lump[6], lump[7]]) as usize;
    let mut vols = *note_vol;
    let mut midi_map: [Option<u8>; 16] = [None; 16];
    let mut next_midi: u8 = 0;
    let mut events = Vec::new();
    let mut p = start;
    let byte = |p: &mut usize| -> Option<u8> {
        let b = *lump.get(*p)?;
        *p += 1;
        Some(b)
    };
    loop {
        let desc = byte(&mut p)?;
        let ch = desc & 0x0f;
        let midi_ch = match midi_map[ch as usize] {
            Some(m) => m,
            None => {
                let m = if ch as usize == PERC_CH {
                    9
                } else {
                    if next_midi == 9 {
                        next_midi += 1;
                    }
                    let m = next_midi;
                    next_midi += 1;
                    m
                };
                midi_map[ch as usize] = Some(m);
                m
            }
        } as usize
            & 15;
        let ev = match (desc >> 4) & 7 {
            0 => Ev::NoteOff { ch, key: byte(&mut p)? & 0x7f },
            1 => {
                let k = byte(&mut p)?;
                if k & 0x80 != 0 {
                    vols[midi_ch] = byte(&mut p)? & 0x7f;
                }
                Ev::NoteOn { ch, key: k & 0x7f, vel: vols[midi_ch] }
            }
            2 => Ev::Bend { ch, bend: byte(&mut p)? },
            3 => match byte(&mut p)? {
                11 => Ev::AllNotesOff { ch },
                10 | 12..=14 => Ev::Nop,
                _ => return None,
            },
            4 => {
                let num = byte(&mut p)?;
                let val = byte(&mut p)?;
                match num {
                    0 => Ev::Instrument { ch, instr: val & 0x7f },
                    3 => Ev::Volume { ch, vol: val.min(127) },
                    1..=9 => Ev::Nop,
                    _ => return None,
                }
            }
            6 => Ev::End,
            _ => return None,
        };
        let mut delay = 0u32;
        if desc & 0x80 != 0 {
            loop {
                let b = byte(&mut p)?;
                delay = delay.saturating_mul(128).saturating_add((b & 0x7f) as u32);
                if b & 0x80 == 0 {
                    break;
                }
            }
        }
        events.push(Event { ev, delay: delay.saturating_mul(SAMPLES_PER_TICK) });
        if let Ev::End = ev {
            break;
        }
    }
    *note_vol = vols;
    Some(events)
}

/// Reads a MIDI variable-length number.
fn read_vlq(d: &[u8], p: &mut usize) -> Option<u32> {
    let mut v = 0u32;
    for _ in 0..4 {
        let b = *d.get(*p)?;
        *p += 1;
        v = (v << 7) | (b & 0x7f) as u32;
        if b & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

/// Parses a standard MIDI file (format 0 or 1) into events. Channel 9 is
/// mapped to the percussion channel 15 and 15 to 9 (spec 8.2). None = invalid.
fn parse_midi(d: &[u8]) -> Option<Vec<Event>> {
    let be16 = |o: usize| -> Option<u32> { Some(u16::from_be_bytes([*d.get(o)?, *d.get(o + 1)?]) as u32) };
    let be32 = |o: usize| -> Option<u32> {
        Some(u32::from_be_bytes([*d.get(o)?, *d.get(o + 1)?, *d.get(o + 2)?, *d.get(o + 3)?]))
    };
    let hlen = be32(4)? as usize;
    let ntracks = be16(10)? as usize;
    let division = be16(12)?;
    // (tick, order, event); tempo changes are Ev::Nop with Some(tempo)
    let mut raw: Vec<(u64, usize, Ev, Option<u32>)> = Vec::new();
    let mut end_tick = 0u64;
    let mut p = 8 + hlen;
    let mut found = 0;
    while found < ntracks && p + 8 <= d.len() {
        let len = be32(p + 4)? as usize;
        let body_start = p + 8;
        let body_end = (body_start + len).min(d.len());
        let is_track = &d[p..p + 4] == b"MTrk";
        p = body_start + len;
        if !is_track {
            continue;
        }
        found += 1;
        let t = &d[..body_end];
        let mut q = body_start;
        let mut tick = 0u64;
        let mut status = 0u8;
        while q < body_end {
            tick += read_vlq(t, &mut q)? as u64;
            let mut b = *t.get(q)?;
            if b & 0x80 != 0 {
                q += 1;
                if b < 0xf0 {
                    status = b;
                }
            } else {
                b = status;
                if b == 0 {
                    return None;
                }
            }
            let order = raw.len();
            let ch_of = |s: u8| -> u8 {
                match s & 15 {
                    9 => 15,
                    15 => 9,
                    c => c,
                }
            };
            match b & 0xf0 {
                0x80 | 0x90 | 0xa0 | 0xb0 | 0xe0 => {
                    let a = *t.get(q)? & 0x7f;
                    let c = *t.get(q + 1)? & 0x7f;
                    q += 2;
                    let ch = ch_of(b);
                    let ev = match b & 0xf0 {
                        0x80 => Ev::NoteOff { ch, key: a },
                        0x90 => Ev::NoteOn { ch, key: a, vel: c },
                        0xb0 => match a {
                            7 => Ev::Volume { ch, vol: c },
                            123 => Ev::AllNotesOff { ch },
                            _ => Ev::Nop,
                        },
                        0xe0 => Ev::Bend { ch, bend: ((((c as u32) << 7) | a as u32) >> 6) as u8 },
                        _ => Ev::Nop,
                    };
                    raw.push((tick, order, ev, None));
                }
                0xc0 | 0xd0 => {
                    let a = *t.get(q)? & 0x7f;
                    q += 1;
                    if b & 0xf0 == 0xc0 {
                        raw.push((tick, order, Ev::Instrument { ch: ch_of(b), instr: a }, None));
                    }
                }
                _ => match b {
                    0xf0 | 0xf7 => {
                        let l = read_vlq(t, &mut q)? as usize;
                        q += l;
                    }
                    0xff => {
                        let typ = *t.get(q)?;
                        q += 1;
                        let l = read_vlq(t, &mut q)? as usize;
                        if typ == 0x51 && l >= 3 {
                            let tempo = ((*t.get(q)? as u32) << 16)
                                | ((*t.get(q + 1)? as u32) << 8)
                                | *t.get(q + 2)? as u32;
                            raw.push((tick, order, Ev::Nop, Some(tempo)));
                        }
                        q += l;
                        if typ == 0x2f {
                            break;
                        }
                    }
                    _ => return None,
                },
            }
        }
        end_tick = end_tick.max(tick);
    }
    if found == 0 {
        return None;
    }
    raw.sort_by_key(|e| (e.0, e.1));
    // ticks -> output samples
    let mut tempo = 500_000u32; // microseconds per quarter note
    let samples_per_tick = |tempo: u32| -> f64 {
        if division & 0x8000 != 0 {
            let fps = (256 - (division >> 8)) as f64;
            let tpf = (division & 0xff).max(1) as f64;
            OUT_RATE / (fps * tpf)
        } else {
            tempo as f64 * 1e-6 * OUT_RATE / division.max(1) as f64
        }
    };
    let mut last_tick = 0u64;
    let mut time = 0.0f64;
    let mut times: Vec<(f64, Ev)> = Vec::with_capacity(raw.len() + 1);
    for &(tick, _, ev, tchange) in &raw {
        time += (tick - last_tick) as f64 * samples_per_tick(tempo);
        last_tick = tick;
        if let Some(t) = tchange {
            tempo = t;
        } else {
            times.push((time, ev));
        }
    }
    time += end_tick.saturating_sub(last_tick) as f64 * samples_per_tick(tempo);
    times.push((time, Ev::End));
    let mut events = Vec::with_capacity(times.len());
    for i in 0..times.len() {
        let next = if i + 1 < times.len() { times[i + 1].0 } else { times[i].0 };
        let delay = (next.round() - times[i].0.round()).max(0.0).min(u32::MAX as f64) as u32;
        events.push(Event { ev: times[i].1, delay });
    }
    Some(events)
}

// ---------------------------------------------------------------------------
// Synthesis

#[derive(Clone, Copy, PartialEq)]
enum EgState {
    Attack,
    Decay,
    Sustain,
    Release,
    Off,
}

#[derive(Clone, Copy)]
struct Operator {
    def: OpDef,
    phase: u32,
    inc: u32,
    /// attenuation in 0.1875 dB units, 0..=511
    env: f32,
    state: EgState,
    /// per-sample multiplier during attack (0 = instant, 1 = never)
    attack_mul: f32,
    decay_inc: f32,
    release_inc: f32,
    sustain_att: f32,
    /// total level * 4
    tl_att: f32,
    ksl_att: f32,
}

impl Operator {
    fn new() -> Operator {
        Operator {
            def: OpDef::default(),
            phase: 0,
            inc: 0,
            env: ENV_MAX,
            state: EgState::Off,
            attack_mul: 1.0,
            decay_inc: 0.0,
            release_inc: 0.0,
            sustain_att: 0.0,
            tl_att: 252.0,
            ksl_att: 0.0,
        }
    }

    fn set_level(&mut self, level: u8) {
        self.tl_att = (level & 63) as f32 * 4.0;
    }

    /// Updates frequency-dependent values (phase increment, KSL, rate scaling).
    fn set_freq(&mut self, fnum: u32, block: u32) {
        let hz = fnum as f64 * OPL_CLOCK_RATE / (1u64 << (20 - block)) as f64;
        let inc = hz * MULT_X2[self.def.mult as usize] as f64 * 0.5 / OUT_RATE * 4294967296.0;
        self.inc = inc.min(u32::MAX as f64) as u32;

        let ksl_db = (KSL_DB[(fnum >> 6) as usize & 15] - 6.0 * (7 - block) as f32).max(0.0);
        self.ksl_att = ksl_db * KSL_FACTOR[self.def.ksl as usize] / ATT_STEP_DB as f32;

        let keycode = (block * 2 + ((fnum >> 9) & 1)) as u8;
        let rof = if self.def.ksr { keycode } else { keycode >> 2 };
        let eff = |r: u8| if r == 0 { 0 } else { (r * 4 + rof).min(63) };
        let ar = eff(self.def.ar);
        self.attack_mul = if ar == 0 {
            1.0
        } else if ar >= 60 {
            0.0
        } else {
            let t = 2.82624 / (1u32 << ((ar >> 2) - 1)) as f64 / (1.0 + (ar & 3) as f64 * 0.25);
            (-(1022.0f64.ln()) / (t * OUT_RATE)).exp() as f32
        };
        self.decay_inc = decay_inc(eff(self.def.dr));
        self.release_inc = decay_inc(eff(self.def.rr));
        self.sustain_att = if self.def.sl == 15 { 496.0 } else { self.def.sl as f32 * 16.0 };
    }

    fn key_on(&mut self) {
        self.phase = 0;
        if self.attack_mul == 0.0 {
            self.env = 0.0;
            self.state = EgState::Decay;
        } else {
            self.state = EgState::Attack;
        }
    }

    fn key_off(&mut self) {
        if self.state != EgState::Off {
            self.state = EgState::Release;
        }
    }

    fn cut(&mut self) {
        self.env = ENV_MAX;
        self.state = EgState::Off;
    }

    /// Advances the envelope by one sample and returns the total attenuation.
    #[inline]
    fn step_env(&mut self, am: f32) -> f32 {
        match self.state {
            EgState::Attack => {
                self.env *= self.attack_mul;
                if self.env < 0.5 {
                    self.env = 0.0;
                    self.state = EgState::Decay;
                }
            }
            EgState::Decay => {
                self.env += self.decay_inc;
                if self.env >= self.sustain_att {
                    self.env = self.sustain_att;
                    self.state = EgState::Sustain;
                }
            }
            EgState::Sustain => {
                if !self.def.egt {
                    self.env += self.release_inc;
                    if self.env >= ENV_MAX {
                        self.cut();
                    }
                }
            }
            EgState::Release => {
                self.env += self.release_inc;
                if self.env >= ENV_MAX {
                    self.cut();
                }
            }
            EgState::Off => {}
        }
        let mut att = self.env + self.tl_att + self.ksl_att;
        if self.def.am {
            att += am;
        }
        att
    }

    #[inline]
    fn advance(&mut self, vib: f32) {
        if self.def.vib {
            let d = (self.inc as f32 * vib) as i32;
            self.phase = self.phase.wrapping_add(self.inc.wrapping_add(d as u32));
        } else {
            self.phase = self.phase.wrapping_add(self.inc);
        }
    }
}

fn decay_inc(rate: u8) -> f32 {
    if rate == 0 {
        return 0.0;
    }
    let t = if rate >= 60 {
        0.0024
    } else {
        39.28 / (1u32 << ((rate >> 2) - 1)) as f64 / (1.0 + (rate & 3) as f64 * 0.25)
    };
    (512.0 / (t * OUT_RATE)) as f32
}

#[derive(Clone, Copy)]
struct Voice {
    // allocation state
    in_use: bool,
    channel: usize,
    key: u8,
    note: i32,
    note_volume: u8,
    instr: usize,
    second: bool,
    // synthesis state
    ops: [Operator; 2],
    vdef: VoiceDef,
    fb_scale: f32,
    fb_hist: [f32; 2],
}

impl Voice {
    fn new() -> Voice {
        Voice {
            in_use: false,
            channel: 0,
            key: 0,
            note: 0,
            note_volume: 0,
            instr: 0,
            second: false,
            ops: [Operator::new(); 2],
            vdef: VoiceDef::default(),
            fb_scale: 0.0,
            fb_hist: [0.0; 2],
        }
    }

    fn active(&self) -> bool {
        self.ops[1].state != EgState::Off
            || (self.vdef.additive && self.ops[0].state != EgState::Off)
    }

    fn cut(&mut self) {
        self.ops[0].cut();
        self.ops[1].cut();
        self.fb_hist = [0.0; 2];
    }
}

#[derive(Clone, Copy)]
struct Channel {
    instrument: u8,
    volume_base: u8,
    volume: u8,
    bend: u8,
}

/// Note + bend (+ fine tune) -> (frequency number, block), spec 8.2.
fn pitch(note: i32, bend: u8, fine_tune: Option<u8>) -> (u32, u32) {
    let mut index = 64 + 32 * note + (bend as i32 / 2 - 64);
    if let Some(f) = fine_tune {
        index += f as i32 / 2 - 64;
    }
    if index < 0 {
        index = 0;
    }
    let mut octave = 0;
    if index >= 284 {
        octave = ((index - 284) / 384).min(7);
        index = (index - 284) % 384 + 284;
    }
    let fnum = if index == 667 {
        876
    } else {
        (306.8 * 2f64.powf(index as f64 / 384.0)).round() as u32
    };
    (fnum.min(1023), octave as u32)
}

// ---------------------------------------------------------------------------
// Player

pub struct MusicPlayer {
    instrs: Vec<Instrument>,
    waves: Vec<f32>,
    amp: Vec<f32>,
    voices: [Voice; NUM_VOICES],
    free_q: Vec<usize>,
    alloc_q: Vec<usize>,
    channels: [Channel; 16],
    events: Vec<Event>,
    pos: usize,
    wait: u32,
    restart_pending: bool,
    playing: bool,
    looping: bool,
    paused: bool,
    music_vol: i32,
    start_vol: i32,
    midi_note_vol: [u8; 16],
    am_phase: f32,
    vib_phase: f32,
}

impl MusicPlayer {
    /// genmidi: raw bytes of the GENMIDI lump (may be empty/invalid -> player stays silent)
    pub fn new(genmidi: &[u8]) -> MusicPlayer {
        let mut waves = vec![0.0f32; 4 * WAVE_LEN];
        for i in 0..WAVE_LEN {
            let s = (i as f64 * std::f64::consts::TAU / WAVE_LEN as f64).sin() as f32;
            waves[i] = s;
            waves[WAVE_LEN + i] = s.max(0.0);
            waves[2 * WAVE_LEN + i] = s.abs();
            waves[3 * WAVE_LEN + i] = if (i / (WAVE_LEN / 4)) % 2 == 0 { s.abs() } else { 0.0 };
        }
        let amp = (0..AMP_TABLE_LEN)
            .map(|i| {
                if i >= 512 + 256 {
                    0.0
                } else {
                    10f64.powf(-(i as f64 * ATT_STEP_DB) / 20.0) as f32
                }
            })
            .collect();
        MusicPlayer {
            instrs: parse_genmidi(genmidi),
            waves,
            amp,
            voices: [Voice::new(); NUM_VOICES],
            free_q: (0..NUM_VOICES).collect(),
            alloc_q: Vec::with_capacity(NUM_VOICES),
            channels: [Channel { instrument: 0, volume_base: 100, volume: 100, bend: 128 }; 16],
            events: Vec::new(),
            pos: 0,
            wait: 0,
            restart_pending: false,
            playing: false,
            looping: false,
            paused: false,
            music_vol: 64,
            start_vol: 64,
            midi_note_vol: [127; 16],
            am_phase: 0.0,
            vib_phase: 0.0,
        }
    }

    /// start a music lump (MUS format; a lump starting with "MThd" may simply be ignored = silence). Replaces what plays.
    /// (MIDI files starting with "MThd" shorter than 98304 bytes are played too.)
    pub fn start(&mut self, lump: &[u8], looping: bool) {
        self.stop();
        if self.instrs.is_empty() {
            return;
        }
        let parsed = if lump.starts_with(b"MThd") && lump.len() < 98304 {
            parse_midi(lump)
        } else {
            parse_mus(lump, &mut self.midi_note_vol)
        };
        let events = match parsed {
            Some(e) => e,
            None => return,
        };
        self.events = events;
        self.pos = 0;
        self.wait = 0;
        self.restart_pending = false;
        self.looping = looping;
        self.playing = true;
        self.init_channels();
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.events.clear();
        self.pos = 0;
        self.wait = 0;
        self.restart_pending = false;
        for v in self.voices.iter_mut() {
            v.in_use = false;
            v.cut();
        }
        self.free_q.clear();
        self.free_q.extend(0..NUM_VOICES);
        self.alloc_q.clear();
    }

    pub fn set_paused(&mut self, paused: bool) {
        if paused && !self.paused {
            // melodic voices fall silent, percussion fades out
            for &vi in &self.alloc_q {
                if self.voices[vi].instr < 128 {
                    self.voices[vi].cut();
                }
            }
        }
        self.paused = paused;
    }

    /// music volume 0..=127 (menu setting * 8)
    pub fn set_volume(&mut self, vol: i32) {
        let vol = vol.clamp(0, 127);
        if vol == self.music_vol {
            return;
        }
        self.music_vol = vol;
        for ch in 0..16 {
            let c = &mut self.channels[ch];
            if ch == PERC_CH {
                c.volume_base = vol as u8;
            }
            c.volume = c.volume_base.min(vol as u8);
        }
        for i in 0..self.alloc_q.len() {
            let vi = self.alloc_q[i];
            let nv = self.voices[vi].note_volume;
            self.set_voice_volume(vi, nv);
        }
    }

    /// ADD the music into `out`: interleaved stereo i16 at 44100 Hz (saturating add), advancing the score clock (140 ticks/s for MUS).
    pub fn render(&mut self, out: &mut [i16]) {
        let frames = out.len() / 2;
        let mut f = 0;
        while f < frames {
            let clock = self.playing && !self.paused;
            if clock {
                while self.wait == 0 && self.playing {
                    self.step_event();
                }
            }
            let clock = self.playing && !self.paused;
            let n = if clock { (self.wait as usize).min(frames - f) } else { frames - f };
            self.synth(&mut out[f * 2..(f + n) * 2]);
            if clock {
                self.wait -= n as u32;
            }
            f += n;
        }
    }

    // --- score ---------------------------------------------------------

    fn init_channels(&mut self) {
        self.start_vol = self.music_vol;
        let v = (100.min(self.music_vol)) as u8;
        for c in self.channels.iter_mut() {
            *c = Channel { instrument: 0, volume_base: 100, volume: v, bend: 128 };
        }
    }

    fn step_event(&mut self) {
        if self.restart_pending {
            self.restart_pending = false;
            self.pos = 0;
            self.init_channels();
            return;
        }
        let Some(&Event { ev, delay }) = self.events.get(self.pos) else {
            self.playing = false;
            return;
        };
        self.pos += 1;
        self.wait = delay;
        match ev {
            Ev::NoteOff { ch, key } => self.note_off(ch as usize, key),
            Ev::NoteOn { ch, key, vel } => self.note_on(ch as usize, key, vel),
            Ev::Bend { ch, bend } => self.bend(ch as usize, bend),
            Ev::AllNotesOff { ch } => self.all_notes_off(ch as usize),
            Ev::Instrument { ch, instr } => self.channels[ch as usize].instrument = instr,
            Ev::Volume { ch, vol } => self.channel_volume(ch as usize, vol),
            Ev::Nop => {}
            Ev::End => {
                if self.looping {
                    self.restart_pending = true;
                    self.wait = LOOP_DELAY_SAMPLES;
                } else {
                    self.playing = false;
                }
            }
        }
    }

    fn release_voice(&mut self, vi: usize) {
        self.voices[vi].ops[0].key_off();
        self.voices[vi].ops[1].key_off();
        self.voices[vi].in_use = false;
        self.alloc_q.retain(|&x| x != vi);
        self.free_q.push(vi);
    }

    fn note_off(&mut self, ch: usize, key: u8) {
        let mut i = 0;
        while i < self.alloc_q.len() {
            let vi = self.alloc_q[i];
            if self.voices[vi].channel == ch && self.voices[vi].key == key {
                self.release_voice(vi);
            } else {
                i += 1;
            }
        }
    }

    fn all_notes_off(&mut self, ch: usize) {
        let mut i = 0;
        while i < self.alloc_q.len() {
            let vi = self.alloc_q[i];
            if self.voices[vi].channel == ch {
                self.release_voice(vi);
            } else {
                i += 1;
            }
        }
    }

    fn note_on(&mut self, ch: usize, key: u8, vel: u8) {
        if vel == 0 {
            self.note_off(ch, key);
            return;
        }
        let (instr, note) = if ch == PERC_CH {
            if !(35..=81).contains(&key) {
                return;
            }
            (128 + key as usize - 35, 60)
        } else {
            (self.channels[ch].instrument as usize, key)
        };
        if self.free_q.is_empty() {
            // steal a voice
            let mut res = self.alloc_q[0];
            for &vi in &self.alloc_q {
                if self.voices[vi].second || self.voices[vi].channel >= self.voices[res].channel {
                    res = vi;
                }
            }
            self.release_voice(res);
        }
        self.voice_key_on(ch, instr, false, note, key, vel);
        if self.instrs[instr].double && !self.free_q.is_empty() {
            self.voice_key_on(ch, instr, true, note, key, vel);
        }
    }

    fn voice_key_on(&mut self, ch: usize, instr: usize, second: bool, note: u8, key: u8, vel: u8) {
        let vi = self.free_q.remove(0);
        self.alloc_q.push(vi);
        let ins = self.instrs[instr];
        let vdef = ins.voices[second as usize];
        let mut n = if ins.fixed { ins.fixed_note as i32 } else { note as i32 + vdef.offset as i32 };
        while n < 0 {
            n += 12;
        }
        while n > 95 {
            n -= 12;
        }
        let v = &mut self.voices[vi];
        v.in_use = true;
        v.channel = ch;
        v.key = key;
        v.note = n;
        v.instr = instr;
        v.second = second;
        v.vdef = vdef;
        v.ops[0].def = vdef.modulator;
        v.ops[1].def = vdef.carrier;
        v.fb_scale = if vdef.feedback == 0 {
            0.0
        } else {
            4096.0 / (1u32 << (9 - vdef.feedback as u32)) as f32
        };
        self.set_voice_volume(vi, vel);
        self.update_freq(vi);
        let v = &mut self.voices[vi];
        v.fb_hist = [0.0; 2];
        v.ops[0].key_on();
        v.ops[1].key_on();
    }

    fn set_voice_volume(&mut self, vi: usize, note_vol: u8) {
        let chvol = self.channels[self.voices[vi].channel].volume;
        let v = &mut self.voices[vi];
        v.note_volume = note_vol;
        let full = VOLUME_MAP[note_vol as usize & 127] as u32
            * 2
            * (VOLUME_MAP[chvol as usize & 127] as u32 + 1)
            / 512;
        let car = 63 - full.min(63) as u8;
        v.ops[1].set_level(car);
        let mlev = v.vdef.modulator.level;
        let m = if v.vdef.additive && mlev != 63 { mlev.max(car) } else { mlev };
        v.ops[0].set_level(m);
    }

    fn update_freq(&mut self, vi: usize) {
        let v = &self.voices[vi];
        let fine = if v.second { Some(self.instrs[v.instr].fine_tune) } else { None };
        let (fnum, block) = pitch(v.note, self.channels[v.channel].bend, fine);
        let v = &mut self.voices[vi];
        v.ops[0].set_freq(fnum, block);
        v.ops[1].set_freq(fnum, block);
    }

    fn bend(&mut self, ch: usize, bend: u8) {
        self.channels[ch].bend = bend;
        let mut moved = Vec::new();
        let mut i = 0;
        while i < self.alloc_q.len() {
            let vi = self.alloc_q[i];
            if self.voices[vi].channel == ch {
                self.update_freq(vi);
                moved.push(self.alloc_q.remove(i));
            } else {
                i += 1;
            }
        }
        self.alloc_q.extend(moved);
    }

    fn channel_volume(&mut self, ch: usize, vol: u8) {
        let c = &mut self.channels[ch];
        c.volume_base = vol;
        c.volume = vol.min(self.music_vol as u8).min(self.start_vol as u8);
        for i in 0..self.alloc_q.len() {
            let vi = self.alloc_q[i];
            if self.voices[vi].channel == ch {
                let nv = self.voices[vi].note_volume;
                self.set_voice_volume(vi, nv);
            }
        }
    }

    // --- synthesis -----------------------------------------------------

    fn synth(&mut self, out: &mut [i16]) {
        if !self.voices.iter().any(|v| v.active()) {
            return;
        }
        let am_inc = (3.7 / OUT_RATE) as f32;
        let vib_inc = (6.1 / OUT_RATE) as f32;
        // tremolo depth 1 dB, vibrato depth 7 cents
        let am_depth = (1.0 / ATT_STEP_DB) as f32;
        let vib_depth = 2f32.powf(7.0 / 1200.0) - 1.0;
        let audible = self.music_vol > 0;
        let waves = &self.waves[..];
        let amp = &self.amp[..];
        let lookup_amp = |att: f32| -> f32 {
            let i = att as usize;
            if i < AMP_TABLE_LEN {
                amp[i]
            } else {
                0.0
            }
        };
        for frame in out.chunks_exact_mut(2) {
            self.am_phase += am_inc;
            if self.am_phase >= 1.0 {
                self.am_phase -= 1.0;
            }
            self.vib_phase += vib_inc;
            if self.vib_phase >= 1.0 {
                self.vib_phase -= 1.0;
            }
            let am = (1.0 - (2.0 * self.am_phase - 1.0).abs()) * am_depth;
            let vib = (4.0 * (self.vib_phase - 0.5).abs() - 1.0) * vib_depth;

            let mut sum = 0.0f32;
            for v in self.voices.iter_mut() {
                if !v.active() {
                    continue;
                }
                let m_amp = lookup_amp(v.ops[0].step_env(am));
                let c_amp = lookup_amp(v.ops[1].step_env(am));

                let fb = ((v.fb_hist[0] + v.fb_hist[1]) * v.fb_scale) as i32;
                let mw = v.vdef.modulator.wave as usize * WAVE_LEN;
                let mi = (((v.ops[0].phase >> 22) as i32 + fb) & (WAVE_LEN as i32 - 1)) as usize;
                let mo = waves[mw + mi] * m_amp;
                v.fb_hist[0] = v.fb_hist[1];
                v.fb_hist[1] = mo;

                let cw = v.vdef.carrier.wave as usize * WAVE_LEN;
                let out = if v.vdef.additive {
                    let ci = (v.ops[1].phase >> 22) as usize;
                    mo + waves[cw + ci] * c_amp
                } else {
                    let pm = (mo * 4096.0) as i32;
                    let ci = (((v.ops[1].phase >> 22) as i32 + pm) & (WAVE_LEN as i32 - 1)) as usize;
                    waves[cw + ci] * c_amp
                };
                sum += out;
                v.ops[0].advance(vib);
                v.ops[1].advance(vib);
            }
            if audible {
                let s = (sum * GAIN) as i32;
                frame[0] = (frame[0] as i32 + s).clamp(-32768, 32767) as i16;
                frame[1] = (frame[1] as i32 + s).clamp(-32768, 32767) as i16;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lump<'a>(wad: &'a [u8], name: &str) -> &'a [u8] {
        let rd = |o: usize| i32::from_le_bytes(wad[o..o + 4].try_into().unwrap()) as usize;
        assert_eq!(&wad[0..4], b"IWAD");
        let (n, dir) = (rd(4), rd(8));
        for i in 0..n {
            let e = dir + i * 16;
            let nm = &wad[e + 8..e + 16];
            let len = nm.iter().position(|&b| b == 0).unwrap_or(8);
            if &nm[..len] == name.as_bytes() {
                let (pos, size) = (rd(e), rd(e + 4));
                return &wad[pos..pos + size];
            }
        }
        panic!("lump {} not found", name);
    }

    #[test]
    fn music_renders_e1m1() {
        let wad = std::fs::read("/home/doombuild87/spec/iwads/freedoom1.wad").unwrap();
        let mut player = MusicPlayer::new(lump(&wad, "GENMIDI"));
        player.set_volume(64);
        player.start(lump(&wad, "D_E1M1"), true);
        assert!(player.playing, "MUS lump rejected");

        let total_frames = 44100 * 10;
        let mut samples: Vec<i16> = Vec::with_capacity(total_frames * 2);
        let mut buf = vec![0i16; 1024 * 2];
        while samples.len() < total_frames * 2 {
            buf.iter_mut().for_each(|s| *s = 0);
            player.render(&mut buf);
            samples.extend_from_slice(&buf);
        }
        samples.truncate(total_frames * 2);

        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 44100,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create("/tmp/music_test.wav", spec).unwrap();
        for &s in &samples {
            w.write_sample(s).unwrap();
        }
        w.finalize().unwrap();

        let peak = samples.iter().map(|&s| (s as i32).abs()).max().unwrap();
        let rms = (samples.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>()
            / samples.len() as f64)
            .sqrt();
        let clipped = samples.iter().filter(|&&s| s == i16::MAX || s == i16::MIN).count();
        println!("music test: peak {} rms {:.1} clipped {} of {}", peak, rms, clipped, samples.len());
        assert!(peak > 2000, "too quiet: peak {}", peak);
        assert!(rms > 300.0, "too quiet: rms {}", rms);
        assert!(clipped * 1000 < samples.len(), "clipping: {}", clipped);
    }

    fn rms_of(s: &[i16]) -> f64 {
        (s.iter().map(|&x| (x as f64) * (x as f64)).sum::<f64>() / s.len().max(1) as f64).sqrt()
    }

    /// A hand-made MUS lump: instrument change, volume, melodic notes with and
    /// without volume byte, a bend, percussion and end of score.
    fn small_mus() -> Vec<u8> {
        let score: Vec<u8> = vec![
            0x40, 0, 30,        // ch0 controller 0 (instrument) = 30
            0x40, 3, 120,       // ch0 controller 3 (volume) = 120
            0x10 | 0x80, 0x80 | 48, 110, 70, // ch0 play note 48 vol 110, wait 70
            0x9f, 0x80 | 36, 127, 35, // ch15 play note 36 (kick) vol 127, wait 35
            0x11 | 0x80, 55, 35, // ch1 play note 55 (last vol 127), wait 35
            0x20 | 0x80, 160, 70, // ch0 bend up, wait 70
            0x00, 48,           // ch0 release 48
            0x01 | 0x80, 55, 20, // ch1 release 55, wait 20
            0x60,               // end
        ];
        let mut lump = b"MUS\x1a".to_vec();
        let start = 16u16 + 2;
        lump.extend_from_slice(&(score.len() as u16).to_le_bytes());
        lump.extend_from_slice(&start.to_le_bytes());
        lump.extend_from_slice(&2u16.to_le_bytes());
        lump.extend_from_slice(&0u16.to_le_bytes());
        lump.extend_from_slice(&1u16.to_le_bytes());
        lump.extend_from_slice(&0u16.to_le_bytes());
        lump.extend_from_slice(&30u16.to_le_bytes());
        lump.extend_from_slice(&score);
        lump
    }

    #[test]
    fn music_mus_format() {
        let wad = std::fs::read("/home/doombuild87/spec/iwads/freedoom1.wad").unwrap();
        let mut player = MusicPlayer::new(lump(&wad, "GENMIDI"));
        player.set_volume(64);
        let mus = small_mus();
        player.start(&mus, true);
        assert!(player.playing, "valid MUS lump rejected");
        let mut buf = vec![0i16; 44100 * 2 * 2];
        player.render(&mut buf);
        let r = rms_of(&buf);
        println!("music MUS test: rms {:.1}", r);
        assert!(r > 100.0);

        // pause: clock halts, melodic voices are silenced
        player.set_paused(true);
        let mut buf = vec![0i16; 44100];
        player.render(&mut buf);
        player.set_paused(false);
        player.render(&mut buf);

        // volume 0 is silence
        player.set_volume(0);
        let mut buf = vec![0i16; 44100];
        player.render(&mut buf);
        assert!(buf.iter().all(|&s| s == 0));
        player.set_volume(64);

        // invalid: type 5 event -> nothing plays
        let mut bad = mus.clone();
        let n = bad.len();
        bad[n - 1] = 0x50;
        player.start(&bad, false);
        assert!(!player.playing);
        // truncated (no end of score) -> invalid
        player.start(&mus[..mus.len() - 1], false);
        assert!(!player.playing);
        // empty GENMIDI -> silent
        let mut silent = MusicPlayer::new(&[]);
        silent.start(&mus, true);
        let mut buf = vec![0i16; 8820];
        silent.render(&mut buf);
        assert!(buf.iter().all(|&s| s == 0));
    }
}
