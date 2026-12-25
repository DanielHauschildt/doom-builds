//! Music playback: MUS / MIDI sequencing driving a software OPL2 (YM3812)
//! with the GENMIDI instrument bank (spec 11, sections 5, 7 and 8).
//!
//! No external dependencies. The chip is emulated at its native rate of
//! 49716 Hz and linearly resampled to the output rate.
#![allow(dead_code)]

use std::collections::VecDeque;

/// Native OPL2 sample rate (14.31818 MHz / 288).
const OPL_RATE: u32 = 49716;
/// Delay before a looping track starts again: 5 ms in chip samples.
const RESTART_DELAY: u64 = (OPL_RATE as u64 * 5 + 500) / 1000;
/// Output gain in 1/256 units (chosen so full-volume music peaks near +-16000).
const OUTPUT_GAIN: i64 = 192;

const NUM_VOICES: usize = 9;
const PERC_CHANNEL: u8 = 15;

// ===========================================================================
// Event list (common to MUS and MIDI)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ev {
    NoteOff { ch: u8, note: u8 },
    NoteOn { ch: u8, note: u8, vel: u8 },
    /// 0..=255, 128 = no bend (MUS units).
    Bend { ch: u8, val: u8 },
    Program { ch: u8, prog: u8 },
    Volume { ch: u8, vol: u8 },
    AllNotesOff { ch: u8 },
    End,
}

/// Event with its time in OPL chip samples since the start of the track.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TEv {
    t: u64,
    ev: Ev,
}

fn mus_ticks_to_samples(ticks: u64) -> u64 {
    (ticks * OPL_RATE as u64 + 70) / 140
}

/// Parse a MUS lump. Channels in the result are MUS channel numbers (15 =
/// percussion). `last_vol` is the persistent "last note volume" per MIDI
/// channel; it is only updated if the whole lump is valid.
fn parse_mus(lump: &[u8], last_vol: &mut [u8; 16]) -> Option<Vec<TEv>> {
    if lump.len() < 16 {
        return None;
    }
    let mut p = u16::from_le_bytes([lump[6], lump[7]]) as usize;
    let mut vols = *last_vol;
    let mut map: [Option<u8>; 16] = [None; 16];
    let mut next_midi: u8 = 0;
    let mut ticks: u64 = 0;
    let mut out = Vec::new();

    loop {
        let desc = *lump.get(p)?;
        p += 1;
        let ch = desc & 0x0f;
        let ty = (desc >> 4) & 7;
        let t = mus_ticks_to_samples(ticks);

        // MUS -> MIDI channel mapping (order of first appearance, 9 skipped).
        let mc = if ch == 15 {
            9
        } else if let Some(m) = map[ch as usize] {
            m
        } else {
            if next_midi == 9 {
                next_midi = 10;
            }
            let m = next_midi.min(15);
            next_midi = next_midi.saturating_add(1);
            map[ch as usize] = Some(m);
            out.push(TEv { t, ev: Ev::AllNotesOff { ch } });
            m
        } as usize;

        match ty {
            0 => {
                let note = *lump.get(p)? & 0x7f;
                p += 1;
                out.push(TEv { t, ev: Ev::NoteOff { ch, note } });
            }
            1 => {
                let k = *lump.get(p)?;
                p += 1;
                if k & 0x80 != 0 {
                    vols[mc] = *lump.get(p)? & 0x7f;
                    p += 1;
                }
                out.push(TEv { t, ev: Ev::NoteOn { ch, note: k & 0x7f, vel: vols[mc] } });
            }
            2 => {
                let val = *lump.get(p)?;
                p += 1;
                out.push(TEv { t, ev: Ev::Bend { ch, val } });
            }
            3 => {
                let v = *lump.get(p)?;
                p += 1;
                match v {
                    11 => out.push(TEv { t, ev: Ev::AllNotesOff { ch } }),
                    10 | 12..=14 => {}
                    _ => return None,
                }
            }
            4 => {
                let num = *lump.get(p)?;
                let val = *lump.get(p + 1)?;
                p += 2;
                match num {
                    0 => out.push(TEv { t, ev: Ev::Program { ch, prog: val & 0x7f } }),
                    3 => out.push(TEv { t, ev: Ev::Volume { ch, vol: val.min(127) } }),
                    1..=9 => {}
                    _ => return None,
                }
            }
            6 => {
                out.push(TEv { t, ev: Ev::End });
                break;
            }
            _ => return None,
        }

        if desc & 0x80 != 0 {
            let mut delay: u64 = 0;
            loop {
                let b = *lump.get(p)?;
                p += 1;
                delay = (delay << 7) | (b & 0x7f) as u64;
                if b & 0x80 == 0 {
                    break;
                }
            }
            ticks += delay;
        }
    }
    *last_vol = vols;
    Some(out)
}

fn read_varlen(d: &[u8], p: &mut usize) -> Option<u32> {
    let mut v: u32 = 0;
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

enum RawKind {
    Ev(Ev),
    Tempo(u32),
}

/// Parse one MTrk chunk body into (tick, event) pairs; returns the end tick.
fn parse_midi_track(d: &[u8], raw: &mut Vec<(u64, RawKind)>) -> u64 {
    let mut p = 0usize;
    let mut tick: u64 = 0;
    let mut running: u8 = 0;
    while p < d.len() {
        let Some(delta) = read_varlen(d, &mut p) else { break };
        tick += delta as u64;
        let Some(&b) = d.get(p) else { break };
        let status = if b & 0x80 != 0 {
            p += 1;
            b
        } else {
            running
        };
        match status {
            0x80..=0xef => {
                running = status;
                let mch = status & 0x0f;
                // Channel 9 counts as 15 and 15 as 9.
                let ch = match mch {
                    9 => 15,
                    15 => 9,
                    x => x,
                };
                let n = if matches!(status >> 4, 0xc | 0xd) { 1 } else { 2 };
                if p + n > d.len() {
                    break;
                }
                let a = d[p] & 0x7f;
                let c = if n == 2 { d[p + 1] & 0x7f } else { 0 };
                p += n;
                let ev = match status >> 4 {
                    0x8 => Some(Ev::NoteOff { ch, note: a }),
                    0x9 => Some(if c == 0 {
                        Ev::NoteOff { ch, note: a }
                    } else {
                        Ev::NoteOn { ch, note: a, vel: c }
                    }),
                    0xb => match a {
                        7 => Some(Ev::Volume { ch, vol: c }),
                        123 => Some(Ev::AllNotesOff { ch }),
                        _ => None,
                    },
                    0xc => Some(Ev::Program { ch, prog: a }),
                    0xe => {
                        let v = ((c as u16) << 7) | a as u16;
                        Some(Ev::Bend { ch, val: (v >> 6) as u8 })
                    }
                    _ => None,
                };
                if let Some(ev) = ev {
                    raw.push((tick, RawKind::Ev(ev)));
                }
            }
            0xf0 | 0xf7 => {
                let Some(len) = read_varlen(d, &mut p) else { break };
                p += len as usize;
            }
            0xff => {
                let Some(&ty) = d.get(p) else { break };
                p += 1;
                let Some(len) = read_varlen(d, &mut p) else { break };
                let len = len as usize;
                if p + len > d.len() {
                    break;
                }
                if ty == 0x2f {
                    break;
                }
                if ty == 0x51 && len >= 3 {
                    let us = ((d[p] as u32) << 16) | ((d[p + 1] as u32) << 8) | d[p + 2] as u32;
                    raw.push((tick, RawKind::Tempo(us)));
                }
                p += len;
            }
            _ => break,
        }
    }
    tick
}

/// Parse a standard MIDI file (format 0, 1; 2 is treated like 1).
fn parse_midi(d: &[u8]) -> Option<Vec<TEv>> {
    if d.len() < 14 || &d[0..4] != b"MThd" {
        return None;
    }
    let be32 = |p: usize| u32::from_be_bytes([d[p], d[p + 1], d[p + 2], d[p + 3]]);
    let hlen = be32(4) as usize;
    if hlen < 6 || 8 + hlen > d.len() {
        return None;
    }
    let division = u16::from_be_bytes([d[12], d[13]]);
    let sec_per_tick_fixed = if division & 0x8000 != 0 {
        let fps = -((division >> 8) as u8 as i8) as f64;
        let tpf = (division & 0xff) as f64;
        if fps <= 0.0 || tpf <= 0.0 {
            return None;
        }
        Some(1.0 / (fps * tpf))
    } else {
        if division == 0 {
            return None;
        }
        None
    };
    let tpq = (division & 0x7fff).max(1) as f64;

    let mut raw: Vec<(u64, RawKind)> = Vec::new();
    let mut p = 8 + hlen;
    let mut end_tick: u64 = 0;
    let mut tracks = 0;
    while p + 8 <= d.len() {
        let len = be32(p + 4) as usize;
        let body_start = p + 8;
        let body_end = body_start.saturating_add(len).min(d.len());
        if &d[p..p + 4] == b"MTrk" {
            tracks += 1;
            end_tick = end_tick.max(parse_midi_track(&d[body_start..body_end], &mut raw));
        }
        p = body_end;
    }
    if tracks == 0 {
        return None;
    }
    raw.sort_by_key(|e| e.0); // stable: ties keep track order

    let mut out = Vec::with_capacity(raw.len() + 1);
    let mut tempo_us = 500_000.0f64;
    let mut last_tick = 0u64;
    let mut secs = 0.0f64;
    let advance = |tick: u64, last_tick: &mut u64, secs: &mut f64, tempo_us: f64| {
        let dt = (tick - *last_tick) as f64;
        *secs += match sec_per_tick_fixed {
            Some(s) => dt * s,
            None => dt * tempo_us / 1e6 / tpq,
        };
        *last_tick = tick;
    };
    for (tick, kind) in raw {
        advance(tick, &mut last_tick, &mut secs, tempo_us);
        match kind {
            RawKind::Tempo(us) => tempo_us = us.max(1) as f64,
            RawKind::Ev(ev) => out.push(TEv { t: (secs * OPL_RATE as f64).round() as u64, ev }),
        }
    }
    advance(end_tick.max(last_tick), &mut last_tick, &mut secs, tempo_us);
    out.push(TEv { t: (secs * OPL_RATE as f64).round() as u64, ev: Ev::End });
    Some(out)
}

// ===========================================================================
// GENMIDI
// ===========================================================================

#[derive(Clone, Copy, Debug, Default)]
struct GmOp {
    tremolo: u8, // reg 0x20
    attack: u8,  // reg 0x60
    sustain: u8, // reg 0x80
    waveform: u8, // reg 0xE0
    scale: u8,   // upper 2 bits of 0x40
    level: u8,   // lower 6 bits of 0x40
}

#[derive(Clone, Copy, Debug, Default)]
struct GmVoice {
    modulator: GmOp,
    feedback: u8,
    carrier: GmOp,
    offset: i16,
}

#[derive(Clone, Copy, Debug, Default)]
struct Instr {
    flags: u16,
    fine_tune: u8,
    fixed_note: u8,
    voices: [GmVoice; 2],
}

const FLAG_FIXED: u16 = 1;
const FLAG_2VOICE: u16 = 4;
const NUM_INSTRS: usize = 175;

fn parse_op(b: &[u8]) -> GmOp {
    GmOp { tremolo: b[0], attack: b[1], sustain: b[2], waveform: b[3], scale: b[4], level: b[5] & 0x3f }
}

fn parse_gm_voice(b: &[u8]) -> GmVoice {
    GmVoice {
        modulator: parse_op(&b[0..6]),
        feedback: b[6],
        carrier: parse_op(&b[7..13]),
        offset: i16::from_le_bytes([b[14], b[15]]),
    }
}

fn parse_genmidi(d: &[u8]) -> Option<Vec<Instr>> {
    if d.len() < 8 + NUM_INSTRS * 36 {
        return None;
    }
    Some(
        (0..NUM_INSTRS)
            .map(|i| {
                let b = &d[8 + i * 36..8 + i * 36 + 36];
                Instr {
                    flags: u16::from_le_bytes([b[0], b[1]]),
                    fine_tune: b[2],
                    fixed_note: b[3],
                    voices: [parse_gm_voice(&b[4..20]), parse_gm_voice(&b[20..36])],
                }
            })
            .collect(),
    )
}

/// Simple instrument bank used when no GENMIDI lump is available.
fn fallback_instrs() -> Vec<Instr> {
    let melodic = Instr {
        flags: 0,
        fine_tune: 128,
        fixed_note: 0,
        voices: [
            GmVoice {
                modulator: GmOp { tremolo: 0x21, attack: 0xf2, sustain: 0x53, waveform: 0, scale: 0, level: 0x1a },
                feedback: 0x0c,
                carrier: GmOp { tremolo: 0x21, attack: 0xf3, sustain: 0x25, waveform: 0, scale: 0, level: 0 },
                offset: 0,
            },
            GmVoice::default(),
        ],
    };
    let perc = Instr {
        flags: FLAG_FIXED,
        fine_tune: 128,
        fixed_note: 48,
        voices: [
            GmVoice {
                modulator: GmOp { tremolo: 0x0f, attack: 0xf8, sustain: 0xf6, waveform: 0, scale: 0, level: 0 },
                feedback: 0x0e,
                carrier: GmOp { tremolo: 0x00, attack: 0xf7, sustain: 0xf7, waveform: 0, scale: 0, level: 0 },
                offset: 0,
            },
            GmVoice::default(),
        ],
    };
    (0..NUM_INSTRS).map(|i| if i < 128 { melodic } else { perc }).collect()
}

// ===========================================================================
// OPL2 emulation (closely modelled on the Nuked OPL3 core, OPL2 subset)
// ===========================================================================

const EG_ATTACK: u8 = 0;
const EG_DECAY: u8 = 1;
const EG_SUSTAIN: u8 = 2;
const EG_RELEASE: u8 = 3;

const KSL_ROM: [u8; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];
const KSL_SHIFT: [u8; 4] = [8, 1, 2, 0];
const MT: [u32; 16] = [1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 20, 24, 24, 30, 30];
const EG_INCSTEP: [[u8; 4]; 4] = [[0, 0, 0, 0], [1, 0, 0, 0], [1, 0, 1, 0], [1, 1, 1, 0]];

#[derive(Clone, Copy, Default)]
struct Slot {
    // register values
    am: bool,
    vib: bool,
    egt: bool,
    ksr: bool,
    mult: u8,
    ksl: u8,
    tl: u8,
    ar: u8,
    dr: u8,
    sl: u8,
    rr: u8,
    wf: u8,
    // state
    key: bool,
    eg_rout: u16,
    eg_out: u16,
    eg_gen: u8,
    eg_ksl: u8,
    pg_phase: u32,
    pg_phase_out: u16,
    pg_reset: bool,
    out: i16,
    prout: i16,
    fbmod: i16,
}

impl Slot {
    fn new() -> Slot {
        Slot { eg_rout: 0x1ff, eg_out: 0x1ff, eg_gen: EG_RELEASE, tl: 63, ..Default::default() }
    }

    #[inline]
    fn calc_fb(&mut self, fb: u8) {
        self.fbmod = if fb != 0 { ((self.prout as i32 + self.out as i32) >> (9 - fb)) as i16 } else { 0 };
        self.prout = self.out;
    }

    #[inline]
    fn envelope(&mut self, ksv: u8, g: &EgGlobals) {
        let eg_out = self.eg_rout as u32
            + ((self.tl as u32) << 2)
            + ((self.eg_ksl as u32) >> KSL_SHIFT[self.ksl as usize])
            + if self.am { g.tremolo as u32 } else { 0 };
        self.eg_out = eg_out.min(0x1ff) as u16;

        let mut reset = false;
        let reg_rate = if self.key && self.eg_gen == EG_RELEASE {
            reset = true;
            self.ar
        } else {
            match self.eg_gen {
                EG_ATTACK => self.ar,
                EG_DECAY => self.dr,
                EG_SUSTAIN => {
                    if self.egt {
                        0
                    } else {
                        self.rr
                    }
                }
                _ => self.rr,
            }
        };
        self.pg_reset = reset;
        let ks = ksv >> if self.ksr { 0 } else { 2 };
        let rate = ks + (reg_rate << 2);
        let mut rate_hi = rate >> 2;
        let rate_lo = rate & 3;
        if rate_hi & 0x10 != 0 {
            rate_hi = 0x0f;
        }
        let mut shift: u8 = 0;
        if reg_rate != 0 {
            if rate_hi < 12 {
                if g.eg_state {
                    match rate_hi + g.eg_add {
                        12 => shift = 1,
                        13 => shift = (rate_lo >> 1) & 1,
                        14 => shift = rate_lo & 1,
                        _ => {}
                    }
                }
            } else {
                shift = (rate_hi & 3) + EG_INCSTEP[rate_lo as usize][g.eg_timer_lo as usize];
                if shift & 4 != 0 {
                    shift = 3;
                }
                if shift == 0 {
                    shift = g.eg_state as u8;
                }
            }
        }
        let mut eg_rout = self.eg_rout as i32;
        let mut eg_inc: i32 = 0;
        if reset && rate_hi == 0x0f {
            eg_rout = 0;
        }
        let eg_off = (self.eg_rout & 0x1f8) == 0x1f8;
        if self.eg_gen != EG_ATTACK && !reset && eg_off {
            eg_rout = 0x1ff;
        }
        match self.eg_gen {
            EG_ATTACK => {
                if self.eg_rout == 0 {
                    self.eg_gen = EG_DECAY;
                } else if self.key && shift > 0 && rate_hi != 0x0f {
                    eg_inc = (!(self.eg_rout as i32)) >> (4 - shift);
                }
            }
            EG_DECAY => {
                if (self.eg_rout >> 4) as u8 == self.sl {
                    self.eg_gen = EG_SUSTAIN;
                } else if !eg_off && !reset && shift > 0 {
                    eg_inc = 1 << (shift - 1);
                }
            }
            _ => {
                if !eg_off && !reset && shift > 0 {
                    eg_inc = 1 << (shift - 1);
                }
            }
        }
        self.eg_rout = ((eg_rout + eg_inc) & 0x1ff) as u16;
        if reset {
            self.eg_gen = EG_ATTACK;
        }
        if !self.key {
            self.eg_gen = EG_RELEASE;
        }
    }

    #[inline]
    fn phase(&mut self, fnum: u16, block: u8, vibpos: u8) {
        let mut f = fnum as u32;
        if self.vib {
            let mut range = ((fnum >> 7) & 7) as i32;
            if vibpos & 3 == 0 {
                range = 0;
            } else if vibpos & 1 != 0 {
                range >>= 1;
            }
            range >>= 1; // DVB = 0
            if vibpos & 4 != 0 {
                range = -range;
            }
            f = (f as i32 + range).max(0) as u32;
        }
        let base = (f << block) >> 1;
        let phase = (self.pg_phase >> 9) as u16;
        if self.pg_reset {
            self.pg_phase = 0;
        }
        self.pg_phase = self.pg_phase.wrapping_add((base * MT[self.mult as usize]) >> 1);
        self.pg_phase_out = phase;
    }

    #[inline]
    fn generate(&mut self, modv: i16, t: &Tables) {
        let phase = (self.pg_phase_out as i32 + modv as i32) as u32 & 0x3ff;
        let env = (self.eg_out as u32) << 3;
        let (lvl, neg) = match self.wf {
            0 => {
                let l = if phase & 0x100 != 0 { t.logsin[(phase & 0xff) as usize ^ 0xff] } else { t.logsin[(phase & 0xff) as usize] };
                (l as u32, phase & 0x200 != 0)
            }
            1 => {
                let l = if phase & 0x200 != 0 {
                    0x1000
                } else if phase & 0x100 != 0 {
                    t.logsin[(phase & 0xff) as usize ^ 0xff]
                } else {
                    t.logsin[(phase & 0xff) as usize]
                };
                (l as u32, false)
            }
            2 => {
                let l = if phase & 0x100 != 0 { t.logsin[(phase & 0xff) as usize ^ 0xff] } else { t.logsin[(phase & 0xff) as usize] };
                (l as u32, false)
            }
            _ => {
                let l = if phase & 0x100 != 0 { 0x1000 } else { t.logsin[(phase & 0xff) as usize] };
                (l as u32, false)
            }
        };
        let level = (lvl + env).min(0x1fff);
        let v = ((t.exp[(level & 0xff) as usize] as i32) << 1) >> (level >> 8);
        self.out = if neg { !(v as i16) } else { v as i16 };
    }
}

struct Tables {
    logsin: [u16; 256],
    exp: [u16; 256],
}

impl Tables {
    fn new() -> Tables {
        let mut logsin = [0u16; 256];
        let mut exp = [0u16; 256];
        for i in 0..256 {
            let s = (((i as f64) + 0.5) * std::f64::consts::PI / 512.0).sin();
            logsin[i] = (-s.log2() * 256.0).round() as u16;
            exp[i] = (1024.0 * 2f64.powf((255 - i) as f64 / 256.0)).round() as u16;
        }
        Tables { logsin, exp }
    }
}

struct EgGlobals {
    eg_state: bool,
    eg_add: u8,
    eg_timer_lo: u8,
    tremolo: u8,
}

#[derive(Clone, Copy)]
struct OplChannel {
    slots: [Slot; 2],
    fnum: u16,
    block: u8,
    ksv: u8,
    fb: u8,
    con: bool,
}

struct Opl {
    ch: [OplChannel; NUM_VOICES],
    tables: Tables,
    timer: u32,
    eg_timer: u64,
    eg_state: bool,
    eg_add: u8,
    eg_timer_lo: u8,
    tremolopos: u8,
    tremolo: u8,
    vibpos: u8,
}

impl Opl {
    fn new() -> Opl {
        let c = OplChannel { slots: [Slot::new(), Slot::new()], fnum: 0, block: 0, ksv: 0, fb: 0, con: false };
        Opl {
            ch: [c; NUM_VOICES],
            tables: Tables::new(),
            timer: 0,
            eg_timer: 0,
            eg_state: false,
            eg_add: 0,
            eg_timer_lo: 0,
            tremolopos: 0,
            tremolo: 0,
            vibpos: 0,
        }
    }

    /// Program an operator (0 = modulator, 1 = carrier) from register values.
    fn set_slot(&mut self, c: usize, s: usize, op: &GmOp, tl: u8) {
        let sl = &mut self.ch[c].slots[s];
        sl.am = op.tremolo & 0x80 != 0;
        sl.vib = op.tremolo & 0x40 != 0;
        sl.egt = op.tremolo & 0x20 != 0;
        sl.ksr = op.tremolo & 0x10 != 0;
        sl.mult = op.tremolo & 0x0f;
        sl.ksl = (op.scale >> 6) & 3;
        sl.tl = tl & 0x3f;
        sl.ar = op.attack >> 4;
        sl.dr = op.attack & 0x0f;
        sl.sl = op.sustain >> 4;
        if sl.sl == 0x0f {
            sl.sl = 0x1f;
        }
        sl.rr = op.sustain & 0x0f;
        sl.wf = op.waveform & 3;
    }

    fn set_tl(&mut self, c: usize, s: usize, tl: u8) {
        self.ch[c].slots[s].tl = tl & 0x3f;
    }

    fn set_fb_con(&mut self, c: usize, v: u8) {
        self.ch[c].fb = (v >> 1) & 7;
        self.ch[c].con = v & 1 != 0;
    }

    /// Write frequency (fnum | block << 10) and key state.
    fn set_freq(&mut self, c: usize, freq: u16, key: bool) {
        let ch = &mut self.ch[c];
        ch.fnum = freq & 0x3ff;
        ch.block = ((freq >> 10) & 7) as u8;
        // NTS = 1 (Doom writes 0x40 to register 0x08): key split uses fnum bit 8.
        ch.ksv = (ch.block << 1) | ((ch.fnum >> 8) & 1) as u8;
        let ksl = ((KSL_ROM[(ch.fnum >> 6) as usize] as i32) << 2) - ((8 - ch.block as i32) << 5);
        let ksl = ksl.max(0) as u8;
        for s in ch.slots.iter_mut() {
            s.eg_ksl = ksl;
            if key {
                s.key = true;
            } else {
                s.key = false;
                // Key-off takes effect at once, so an immediate key-on retriggers.
                s.eg_gen = EG_RELEASE;
            }
        }
    }

    /// Generate one sample at the chip rate.
    fn sample(&mut self) -> i32 {
        let g = EgGlobals { eg_state: self.eg_state, eg_add: self.eg_add, eg_timer_lo: self.eg_timer_lo, tremolo: self.tremolo };
        let vibpos = self.vibpos;
        let t = &self.tables;
        let mut acc: i32 = 0;
        for ch in self.ch.iter_mut() {
            let [m, c] = &mut ch.slots;
            if !m.key
                && !c.key
                && m.eg_rout == 0x1ff
                && c.eg_rout == 0x1ff
                && m.eg_gen == EG_RELEASE
                && c.eg_gen == EG_RELEASE
            {
                m.out = 0;
                m.prout = 0;
                c.out = 0;
                c.prout = 0;
                continue;
            }
            m.calc_fb(ch.fb);
            m.envelope(ch.ksv, &g);
            m.phase(ch.fnum, ch.block, vibpos);
            m.generate(m.fbmod, t);
            c.prout = c.out;
            c.envelope(ch.ksv, &g);
            c.phase(ch.fnum, ch.block, vibpos);
            if ch.con {
                c.generate(0, t);
                acc += m.out as i32 + c.out as i32;
            } else {
                c.generate(m.out, t);
                acc += c.out as i32;
            }
        }

        if self.timer & 0x3f == 0x3f {
            self.tremolopos = (self.tremolopos + 1) % 210;
        }
        // DAM = 0: shift 4 (1 dB depth).
        self.tremolo = if self.tremolopos < 105 { self.tremolopos >> 4 } else { (210 - self.tremolopos) >> 4 };
        if self.timer & 0x3ff == 0x3ff {
            self.vibpos = (self.vibpos + 1) & 7;
        }
        self.timer = self.timer.wrapping_add(1);
        if self.eg_state {
            let tz = self.eg_timer.trailing_zeros();
            self.eg_add = if tz > 12 { 0 } else { tz as u8 + 1 };
            self.eg_timer_lo = (self.eg_timer & 3) as u8;
            self.eg_timer = (self.eg_timer + 1) & 0xf_ffff_ffff;
        }
        self.eg_state = !self.eg_state;
        acc
    }
}

// ===========================================================================
// Sequencer / voice allocation (spec 8.2)
// ===========================================================================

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

fn build_freq_table() -> [u16; 668] {
    let mut t = [0u16; 668];
    for (i, v) in t.iter_mut().enumerate() {
        *v = (306.8 * 2f64.powf(i as f64 / 384.0)).round() as u16;
    }
    t[667] = 876;
    t
}

#[derive(Clone, Copy)]
struct ChanState {
    instr: u8,
    volume: u8,
    volume_base: u8,
    bend: i32,
}

#[derive(Clone, Copy, Default)]
struct Voice {
    channel: u8,
    key: u8,
    note: u8,
    instr: usize,
    vidx: usize,
    note_volume: u8,
    car_level: u8,
    mod_level: u8,
    freq: u16,
}

pub struct Music {
    opl: Opl,
    instrs: Vec<Instr>,
    freq_table: [u16; 668],
    sample_rate: u32,

    events: Vec<TEv>,
    playing: bool,
    looping: bool,
    paused: bool,
    ev_idx: usize,
    pos: u64,
    restart_at: Option<u64>,

    last_vol: [u8; 16],
    channels: [ChanState; 16],
    voices: [Voice; NUM_VOICES],
    alloced: Vec<usize>,
    free: VecDeque<usize>,

    music_volume: i32,
    start_volume: i32,

    rs_phase: u32,
    prev: i32,
    cur: i32,
}

impl Music {
    pub fn new(genmidi: Option<&[u8]>, sample_rate: u32) -> Music {
        let instrs = genmidi.and_then(parse_genmidi).unwrap_or_else(fallback_instrs);
        let mut m = Music {
            opl: Opl::new(),
            instrs,
            freq_table: build_freq_table(),
            sample_rate: if sample_rate == 0 { 44100 } else { sample_rate },
            events: Vec::new(),
            playing: false,
            looping: false,
            paused: false,
            ev_idx: 0,
            pos: 0,
            restart_at: None,
            last_vol: [127; 16],
            channels: [ChanState { instr: 0, volume: 100, volume_base: 100, bend: 0 }; 16],
            voices: [Voice::default(); NUM_VOICES],
            alloced: Vec::with_capacity(NUM_VOICES),
            free: (0..NUM_VOICES).collect(),
            music_volume: 127,
            start_volume: 127,
            rs_phase: 0,
            prev: 0,
            cur: 0,
        };
        m.init_channels();
        m
    }

    /// Start a track (MUS lump, or a standard MIDI file when it starts with "MThd" and is < 98304 bytes). Invalid lumps -> silence.
    pub fn play(&mut self, lump: &[u8], looping: bool) {
        self.stop();
        let events = if lump.len() >= 4 && &lump[0..4] == b"MThd" && lump.len() < 98304 {
            parse_midi(lump)
        } else {
            parse_mus(lump, &mut self.last_vol)
        };
        let Some(events) = events else { return };
        self.events = events;
        self.looping = looping;
        self.paused = false;
        self.playing = true;
        self.start_track();
    }

    pub fn stop(&mut self) {
        while !self.alloced.is_empty() {
            self.release_voice(0);
        }
        self.playing = false;
        self.paused = false;
        self.events.clear();
        self.ev_idx = 0;
        self.pos = 0;
        self.restart_at = None;
    }

    pub fn set_paused(&mut self, paused: bool) {
        if paused == self.paused {
            return;
        }
        self.paused = paused;
        if paused {
            // Melodic voices are keyed off (they stay allocated, as in the
            // original); percussion just fades out.
            for i in 0..self.alloced.len() {
                let v = self.alloced[i];
                if self.voices[v].instr < 128 {
                    self.voice_key_off(v);
                }
            }
        }
    }

    /// Music volume 0..=127 (menu setting * 8). 0 = silence.
    pub fn set_volume(&mut self, vol: i32) {
        let vol = vol.clamp(0, 127);
        self.music_volume = vol;
        for ch in 0..16u8 {
            let v = if ch == PERC_CHANNEL { vol as u8 } else { self.channels[ch as usize].volume_base };
            self.set_channel_volume(ch, v, false);
        }
    }

    /// Mix the next frames into `out` (interleaved stereo, i32 accumulators, ADD to what is there).
    pub fn render(&mut self, out: &mut [i32]) {
        let sr = self.sample_rate;
        let gain = if self.music_volume <= 0 { 0 } else { OUTPUT_GAIN };
        for frame in out.chunks_exact_mut(2) {
            self.rs_phase += OPL_RATE;
            while self.rs_phase >= sr {
                self.rs_phase -= sr;
                self.tick_clock();
                self.prev = self.cur;
                self.cur = self.opl.sample();
            }
            let s = self.prev as i64 + (self.cur - self.prev) as i64 * self.rs_phase as i64 / sr as i64;
            let v = ((s * gain) >> 8) as i32;
            frame[0] += v;
            frame[1] += v;
        }
    }

    // ---------------------------------------------------------------------

    fn init_channels(&mut self) {
        let vol = self.music_volume.min(100) as u8;
        for c in self.channels.iter_mut() {
            *c = ChanState { instr: 0, volume: vol, volume_base: 100, bend: 0 };
        }
    }

    fn start_track(&mut self) {
        self.ev_idx = 0;
        self.pos = 0;
        self.restart_at = None;
        self.start_volume = self.music_volume;
        self.init_channels();
    }

    /// Advance the sequencer by one chip sample.
    fn tick_clock(&mut self) {
        if !self.playing || self.paused {
            return;
        }
        if let Some(r) = self.restart_at {
            if self.pos >= r {
                self.start_track();
            }
        }
        while self.ev_idx < self.events.len() && self.events[self.ev_idx].t <= self.pos {
            let e = self.events[self.ev_idx];
            self.ev_idx += 1;
            self.handle(e);
            if !self.playing {
                return;
            }
        }
        self.pos += 1;
    }

    fn handle(&mut self, e: TEv) {
        match e.ev {
            Ev::NoteOff { ch, note } => self.note_off(ch, note),
            Ev::NoteOn { ch, note, vel } => self.note_on(ch, note, vel),
            Ev::Bend { ch, val } => self.bend(ch, val),
            Ev::Program { ch, prog } => self.channels[ch as usize].instr = prog & 0x7f,
            Ev::Volume { ch, vol } => self.set_channel_volume(ch, vol.min(127), true),
            Ev::AllNotesOff { ch } => {
                let mut i = 0;
                while i < self.alloced.len() {
                    if self.voices[self.alloced[i]].channel == ch {
                        self.release_voice(i);
                    } else {
                        i += 1;
                    }
                }
            }
            Ev::End => {
                if self.looping {
                    self.restart_at = Some(e.t + RESTART_DELAY);
                } else {
                    self.playing = false;
                }
            }
        }
    }

    fn set_channel_volume(&mut self, ch: u8, v: u8, clip_start: bool) {
        let c = &mut self.channels[ch as usize];
        c.volume_base = v;
        let mut vol = (v as i32).min(self.music_volume);
        if clip_start {
            vol = vol.min(self.start_volume);
        }
        c.volume = vol.max(0) as u8;
        for i in 0..self.alloced.len() {
            let vi = self.alloced[i];
            if self.voices[vi].channel == ch {
                let nv = self.voices[vi].note_volume;
                self.set_voice_volume(vi, nv);
            }
        }
    }

    fn set_voice_volume(&mut self, vi: usize, note_volume: u8) {
        let voice = &mut self.voices[vi];
        voice.note_volume = note_volume;
        let gv = self.instrs[voice.instr].voices[voice.vidx];
        let chvol = self.channels[voice.channel as usize].volume.min(127);
        let midi_volume = 2 * (VOLUME_MAP[chvol as usize] as u32 + 1);
        let full = (VOLUME_MAP[note_volume.min(127) as usize] as u32 * midi_volume) >> 9;
        let car = (63 - full.min(63)) as u8;
        if car != voice.car_level {
            voice.car_level = car;
            self.opl.set_tl(vi, 1, car);
            if gv.feedback & 1 != 0 && gv.modulator.level != 0x3f {
                let m = gv.modulator.level.max(car);
                if m != voice.mod_level {
                    voice.mod_level = m;
                    self.opl.set_tl(vi, 0, m);
                }
            }
        }
    }

    fn compute_freq(&self, v: &Voice) -> u16 {
        let instr = &self.instrs[v.instr];
        let gv = &instr.voices[v.vidx];
        let mut note = v.note as i32;
        if instr.flags & FLAG_FIXED == 0 {
            note += gv.offset as i32;
        }
        while note < 0 {
            note += 12;
        }
        while note > 95 {
            note -= 12;
        }
        let mut idx = 64 + 32 * note + self.channels[v.channel as usize].bend;
        if v.vidx != 0 {
            idx += instr.fine_tune as i32 / 2 - 64;
        }
        if idx < 0 {
            idx = 0;
        }
        if idx < 284 {
            return self.freq_table[idx as usize];
        }
        let sub = (idx - 284) % 384;
        let octave = ((idx - 284) / 384).min(7);
        self.freq_table[(sub + 284) as usize] | ((octave as u16) << 10)
    }

    fn update_voice_frequency(&mut self, vi: usize) {
        let f = self.compute_freq(&self.voices[vi]);
        if f != self.voices[vi].freq {
            self.voices[vi].freq = f;
            self.opl.set_freq(vi, f, true);
        }
    }

    fn voice_key_off(&mut self, vi: usize) {
        let f = self.voices[vi].freq;
        self.opl.set_freq(vi, f, false);
    }

    fn release_voice(&mut self, list_idx: usize) {
        let vi = self.alloced.remove(list_idx);
        self.voice_key_off(vi);
        self.free.push_back(vi);
    }

    fn voice_key_on(&mut self, ch: u8, instr: usize, vidx: usize, note: u8, key: u8, volume: u8) {
        let Some(vi) = self.free.pop_front() else { return };
        self.alloced.push(vi);
        let ins = self.instrs[instr];
        let gv = ins.voices[vidx];
        let note = if ins.flags & FLAG_FIXED != 0 { ins.fixed_note } else { note };
        let modulating = gv.feedback & 1 == 0;
        let mod_tl = if modulating { gv.modulator.level } else { 0x3f };
        self.opl.set_slot(vi, 1, &gv.carrier, 0x3f);
        self.opl.set_slot(vi, 0, &gv.modulator, mod_tl);
        self.opl.set_fb_con(vi, gv.feedback);
        self.voices[vi] = Voice {
            channel: ch,
            key,
            note,
            instr,
            vidx,
            note_volume: volume,
            car_level: 0x3f,
            mod_level: mod_tl,
            freq: 0,
        };
        self.set_voice_volume(vi, volume);
        self.update_voice_frequency(vi);
    }

    fn note_off(&mut self, ch: u8, key: u8) {
        let mut i = 0;
        while i < self.alloced.len() {
            let v = &self.voices[self.alloced[i]];
            if v.channel == ch && v.key == key {
                self.release_voice(i);
            } else {
                i += 1;
            }
        }
    }

    fn note_on(&mut self, ch: u8, key: u8, vel: u8) {
        if vel == 0 {
            self.note_off(ch, key);
            return;
        }
        let (instr, note) = if ch == PERC_CHANNEL {
            if !(35..=81).contains(&key) {
                return;
            }
            (128 + (key - 35) as usize, 60u8)
        } else {
            (self.channels[ch as usize].instr as usize, key)
        };
        if self.free.is_empty() {
            self.replace_existing_voice();
        }
        self.voice_key_on(ch, instr, 0, note, key, vel);
        if self.instrs[instr].flags & FLAG_2VOICE != 0 {
            self.voice_key_on(ch, instr, 1, note, key, vel);
        }
    }

    fn replace_existing_voice(&mut self) {
        if self.alloced.is_empty() {
            return;
        }
        let mut result = 0;
        for i in 0..self.alloced.len() {
            let v = &self.voices[self.alloced[i]];
            if v.vidx != 0 || v.channel >= self.voices[self.alloced[result]].channel {
                result = i;
            }
        }
        self.release_voice(result);
    }

    fn bend(&mut self, ch: u8, val: u8) {
        self.channels[ch as usize].bend = (val >> 1) as i32 - 64;
        let mut updated = Vec::new();
        let mut kept = Vec::with_capacity(NUM_VOICES);
        for i in 0..self.alloced.len() {
            let vi = self.alloced[i];
            if self.voices[vi].channel == ch {
                self.update_voice_frequency(vi);
                updated.push(vi);
            } else {
                kept.push(vi);
            }
        }
        if !updated.is_empty() {
            kept.extend(updated);
            self.alloced = kept;
        }
    }
}

// ===========================================================================
// Tests
// ===========================================================================

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a MUS lump from a raw score.
    fn mus(score: &[u8]) -> Vec<u8> {
        let mut v = b"MUS\x1a".to_vec();
        v.extend_from_slice(&(score.len() as u16).to_le_bytes());
        v.extend_from_slice(&16u16.to_le_bytes()); // score offset
        v.extend_from_slice(&[1, 0, 0, 0, 0, 0, 0, 0]);
        v.extend_from_slice(score);
        v
    }

    #[test]
    fn mus_parse_basic() {
        // ch0: program 30; note 60 vol 100 + delay 140; release 60; ch15 note 36 (no vol); end
        let score = [
            0x40, 0, 30, // controller 0 = program 30
            0x90, 0x80 | 60, 100, 0x81, 0x0c, // play note w/ volume, delay 140 (0x81 0x0c = 128+12)
            0x00, 60, // release
            0x1f, 36, // play note ch15, no volume
            0x60,
        ];
        let mut lv = [127u8; 16];
        let ev = parse_mus(&mus(&score), &mut lv).expect("valid");
        assert_eq!(ev[0].ev, Ev::AllNotesOff { ch: 0 });
        assert_eq!(ev[1].ev, Ev::Program { ch: 0, prog: 30 });
        assert_eq!(ev[2], TEv { t: 0, ev: Ev::NoteOn { ch: 0, note: 60, vel: 100 } });
        assert_eq!(ev[3], TEv { t: OPL_RATE as u64, ev: Ev::NoteOff { ch: 0, note: 60 } });
        assert_eq!(ev[4].ev, Ev::NoteOn { ch: 15, note: 36, vel: 127 });
        assert_eq!(ev[5].ev, Ev::End);
        assert_eq!(lv[0], 100);
    }

    #[test]
    fn mus_last_volume_carries_over() {
        let mut lv = [127u8; 16];
        parse_mus(&mus(&[0x10, 0x80 | 60, 50, 0x60]), &mut lv).unwrap();
        let ev = parse_mus(&mus(&[0x13, 62, 0x60]), &mut lv).unwrap();
        // MUS channel 3 maps to MIDI channel 0 too (first to appear).
        assert!(ev.iter().any(|e| e.ev == Ev::NoteOn { ch: 3, note: 62, vel: 50 }));
    }

    #[test]
    fn mus_invalid() {
        let mut lv = [127u8; 16];
        assert!(parse_mus(&mus(&[0x50, 0x60]), &mut lv).is_none()); // type 5
        assert!(parse_mus(&mus(&[0x30, 9, 0x60]), &mut lv).is_none()); // bad system
        assert!(parse_mus(&mus(&[0x40, 10, 0, 0x60]), &mut lv).is_none()); // bad controller
        assert!(parse_mus(&mus(&[0x10, 0x80 | 60, 7]), &mut lv).is_none()); // no end
        // An invalid lump must not change the last volumes.
        assert_eq!(lv, [127u8; 16]);
        let mut m = Music::new(None, 44100);
        m.play(&mus(&[0x50, 0x60]), true);
        let mut buf = vec![0i32; 2048];
        m.render(&mut buf);
        assert!(buf.iter().all(|&x| x == 0));
    }

    #[test]
    fn midi_parse() {
        let mut trk = vec![];
        trk.extend_from_slice(&[0x00, 0xff, 0x51, 0x03, 0x07, 0xa1, 0x20]); // 500000 us
        trk.extend_from_slice(&[0x00, 0x99, 36, 100]); // ch9 -> percussion 15
        trk.extend_from_slice(&[0x60, 0x89, 36, 0]); // 96 ticks = 1 beat later
        trk.extend_from_slice(&[0x00, 0xff, 0x2f, 0x00]);
        let mut f = b"MThd".to_vec();
        f.extend_from_slice(&[0, 0, 0, 6, 0, 0, 0, 1, 0, 96]);
        f.extend_from_slice(b"MTrk");
        f.extend_from_slice(&(trk.len() as u32).to_be_bytes());
        f.extend_from_slice(&trk);
        let ev = parse_midi(&f).unwrap();
        assert_eq!(ev[0], TEv { t: 0, ev: Ev::NoteOn { ch: 15, note: 36, vel: 100 } });
        assert_eq!(ev[1], TEv { t: (OPL_RATE / 2) as u64, ev: Ev::NoteOff { ch: 15, note: 36 } });
        assert_eq!(ev[2].ev, Ev::End);
    }

    #[test]
    fn frequency_numbers() {
        let t = build_freq_table();
        assert_eq!(t[0], 307);
        assert_eq!(t[667], 876);
        let m = Music::new(None, 44100);
        let v = Voice { note: 60, ..Default::default() };
        // index 64 + 32*60 = 1984 -> octave (1984-284)/384 = 4, remainder 164
        let f = m.compute_freq(&v);
        assert_eq!(f >> 10, 4);
        assert_eq!(f & 0x3ff, t[164 + 284]);
    }

    #[test]
    fn plays_and_loops_and_pauses() {
        let score = [0x90, 0x80 | 60, 127, 0x81, 0x0c, 0x00, 60, 0x60];
        let mut m = Music::new(None, 44100);
        m.play(&mus(&score), true);
        let mut buf = vec![0i32; 44100 * 2];
        m.render(&mut buf);
        assert!(buf.iter().any(|&x| x.abs() > 100));
        assert!(buf.iter().all(|&x| x.abs() < 32768));
        // After 1 s the note ended and the track restarted 5 ms later.
        let pos_before = m.pos;
        m.set_paused(true);
        let mut buf2 = vec![0i32; 4410 * 2];
        m.render(&mut buf2);
        assert_eq!(m.pos, pos_before);
        m.set_paused(false);
        m.render(&mut buf2);
        assert_ne!(m.pos, pos_before);
        m.set_volume(0);
        let mut buf3 = vec![0i32; 1000];
        m.render(&mut buf3);
        assert!(buf3.iter().all(|&x| x == 0));
        m.stop();
    }

    #[test]
    fn voice_stealing() {
        // 10 notes on channel 0 at once: the 10th steals a voice.
        let mut score = vec![];
        for n in 0..10u8 {
            score.extend_from_slice(&[0x10, 0x80 | (40 + n), 100]);
        }
        score.push(0x60);
        let mut m = Music::new(None, 44100);
        m.play(&mus(&score), false);
        let mut buf = vec![0i32; 200];
        m.render(&mut buf);
        assert_eq!(m.alloced.len(), NUM_VOICES);
        assert!(m.free.is_empty());
    }
}
