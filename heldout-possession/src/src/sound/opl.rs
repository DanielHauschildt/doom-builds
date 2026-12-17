//! A compact OPL2 (YM3812) emulation and the GENMIDI voice driver of ch11 §8.
//!
//! The chip model is simplified (floating point, no bit-exact tables) but register-compatible: two-operator FM voices
//! with multiplier, ADSR envelopes with key scaling, level key scaling, waveforms 0..3, feedback, additive connection,
//! tremolo and vibrato. It runs at the chip's native rate (49716 Hz); the caller resamples.

use std::f64::consts::PI;

/// Native sample rate of the OPL2 chip.
pub const OPL_RATE: f64 = 49716.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Attack,
    Decay,
    Sustain,
    Release,
    Off,
}

#[derive(Clone, Copy)]
struct Op {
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
    ws: u8,
    phase: f64,
    env: f64,
    stage: Stage,
    out: [f64; 2],
}

impl Default for Op {
    fn default() -> Op {
        Op {
            am: false,
            vib: false,
            egt: false,
            ksr: false,
            mult: 0,
            ksl: 0,
            tl: 63,
            ar: 0,
            dr: 0,
            sl: 0,
            rr: 0,
            ws: 0,
            phase: 0.0,
            env: 511.0,
            stage: Stage::Off,
            out: [0.0; 2],
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Chan {
    fnum: u16,
    block: u8,
    key: bool,
    fb: u8,
    additive: bool,
}

const MULT: [f64; 16] = [0.5, 1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 10., 12., 12., 15., 15.];
const KSL_ROM: [i32; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];
const KSL_SHIFT: [u32; 4] = [8, 1, 2, 0];
const SINE_BITS: usize = 12;
const SINE_LEN: usize = 1 << SINE_BITS;

/// The chip: 9 two-operator voices.
pub struct Opl {
    ops: [Op; 18],
    ch: [Chan; 9],
    sine: Vec<f64>,
    lfo_t: f64,
}

impl Opl {
    pub fn new() -> Opl {
        let sine = (0..SINE_LEN).map(|i| (2.0 * PI * i as f64 / SINE_LEN as f64).sin()).collect();
        Opl { ops: [Op::default(); 18], ch: [Chan::default(); 9], sine, lfo_t: 0.0 }
    }

    /// Writes a chip register (OPL2 register map; 0x01/0x08/0xBD are accepted and ignored: waveform select is always
    /// enabled, note select is 1 as the DMX driver sets it).
    pub fn write(&mut self, reg: u16, val: u8) {
        let reg = reg as usize;
        match reg {
            0x20..=0x35 | 0x40..=0x55 | 0x60..=0x75 | 0x80..=0x95 | 0xE0..=0xF5 => {
                let off = reg & 0x1f;
                let (grp, s) = (off >> 3, off & 7);
                if s > 5 || grp > 2 {
                    return;
                }
                let idx = (grp * 3 + s % 3) * 2 + s / 3;
                let op = &mut self.ops[idx];
                match reg & 0xE0 {
                    0x20 => {
                        op.am = val & 0x80 != 0;
                        op.vib = val & 0x40 != 0;
                        op.egt = val & 0x20 != 0;
                        op.ksr = val & 0x10 != 0;
                        op.mult = val & 15;
                    }
                    0x40 => {
                        op.ksl = val >> 6;
                        op.tl = val & 63;
                    }
                    0x60 => {
                        op.ar = val >> 4;
                        op.dr = val & 15;
                    }
                    0x80 => {
                        op.sl = val >> 4;
                        op.rr = val & 15;
                    }
                    _ => op.ws = val & 3,
                }
            }
            0xA0..=0xA8 => {
                let c = &mut self.ch[reg - 0xA0];
                c.fnum = (c.fnum & 0x300) | val as u16;
            }
            0xB0..=0xB8 => {
                let i = reg - 0xB0;
                let c = &mut self.ch[i];
                c.fnum = (c.fnum & 0xff) | (((val & 3) as u16) << 8);
                c.block = (val >> 2) & 7;
                let key = val & 0x20 != 0;
                if key && !c.key {
                    for op in &mut self.ops[i * 2..i * 2 + 2] {
                        op.stage = Stage::Attack;
                        op.phase = 0.0;
                    }
                } else if !key && c.key {
                    for op in &mut self.ops[i * 2..i * 2 + 2] {
                        if op.stage != Stage::Off {
                            op.stage = Stage::Release;
                        }
                    }
                }
                c.key = key;
            }
            0xC0..=0xC8 => {
                let c = &mut self.ch[reg - 0xC0];
                c.fb = (val >> 1) & 7;
                c.additive = val & 1 != 0;
            }
            _ => {}
        }
    }

    /// True if any operator still makes sound.
    pub fn active(&self) -> bool {
        self.ops.iter().any(|o| o.stage != Stage::Off)
    }

    #[inline]
    fn wave(&self, ws: u8, p: f64) -> f64 {
        let p = p - p.floor();
        let s = self.sine[((p * SINE_LEN as f64) as usize) & (SINE_LEN - 1)];
        match ws {
            0 => s,
            1 => {
                if p < 0.5 {
                    s
                } else {
                    0.0
                }
            }
            2 => s.abs(),
            _ => {
                if (p * 4.0) as usize & 1 == 0 {
                    s.abs()
                } else {
                    0.0
                }
            }
        }
    }

    /// Envelope units (0.1875 dB) per sample for a 4-bit rate.
    #[inline]
    fn rate(r: u8, ksr: bool, keycode: u8) -> f64 {
        if r == 0 {
            return 0.0;
        }
        let r4 = (4 * r as u32 + if ksr { keycode as u32 } else { keycode as u32 >> 2 }).min(63);
        let (hi, lo) = (r4 >> 2, r4 & 3);
        (4 + lo) as f64 / 4.0 * 2f64.powi(hi as i32 - 13)
    }

    /// One native sample, about -1..1 per sounding voice.
    pub fn sample(&mut self) -> f64 {
        self.lfo_t += 1.0 / OPL_RATE;
        if self.lfo_t > 1000.0 {
            self.lfo_t -= 1000.0;
        }
        let am_tri = {
            let x = (self.lfo_t * 3.7).fract();
            if x < 0.5 {
                x * 2.0
            } else {
                2.0 - x * 2.0
            }
        };
        let am = am_tri * 6.5;
        let vib = (2.0 * PI * 6.1 * self.lfo_t).sin() * 0.004;
        let mut total = 0.0;
        for c in 0..9 {
            let ch = self.ch[c];
            if self.ops[c * 2].stage == Stage::Off && self.ops[c * 2 + 1].stage == Stage::Off {
                continue;
            }
            let keycode = ch.block * 2 + ((ch.fnum >> 8) & 1) as u8;
            let base = ch.fnum as f64 * 2f64.powi(ch.block as i32) / 1048576.0;
            let ksl_base = ((KSL_ROM[(ch.fnum >> 6) as usize] << 2) - ((8 - ch.block as i32) << 5)).max(0);
            let mut outs = [0.0f64; 2];
            for k in 0..2 {
                let i = c * 2 + k;
                // envelope
                let mut op = self.ops[i];
                match op.stage {
                    Stage::Attack => {
                        if op.ar == 15 {
                            op.env = 0.0;
                        } else {
                            let r = Self::rate(op.ar, op.ksr, keycode) * 1.5;
                            op.env -= (op.env / 8.0 + 0.5) * r;
                        }
                        if op.env <= 0.0 {
                            op.env = 0.0;
                            op.stage = Stage::Decay;
                        }
                    }
                    Stage::Decay => {
                        let sl = if op.sl == 15 { 496.0 } else { op.sl as f64 * 16.0 };
                        op.env += Self::rate(op.dr, op.ksr, keycode);
                        if op.env >= sl {
                            op.env = sl;
                            op.stage = Stage::Sustain;
                        }
                    }
                    Stage::Sustain => {
                        if !op.egt {
                            op.env += Self::rate(op.rr, op.ksr, keycode);
                        }
                    }
                    Stage::Release => op.env += Self::rate(op.rr, op.ksr, keycode),
                    Stage::Off => {}
                }
                if op.env >= 511.0 {
                    op.env = 511.0;
                    if op.stage != Stage::Attack {
                        op.stage = Stage::Off;
                    }
                }
                // phase
                let mut inc = base * MULT[op.mult as usize];
                if op.vib {
                    inc *= 1.0 + vib;
                }
                op.phase = (op.phase + inc).fract();
                let att = op.env
                    + op.tl as f64 * 4.0
                    + (ksl_base >> KSL_SHIFT[op.ksl as usize]) as f64
                    + if op.am { am } else { 0.0 };
                let amp = if op.stage == Stage::Off || att >= 511.0 { 0.0 } else { 2f64.powf(-att / 32.0) };
                let pm = if k == 0 {
                    if ch.fb > 0 {
                        (op.out[0] + op.out[1]) * 2f64.powi(ch.fb as i32 - 7)
                    } else {
                        0.0
                    }
                } else if ch.additive {
                    0.0
                } else {
                    outs[0] * 4.0
                };
                let o = self.wave(op.ws, op.phase + pm) * amp;
                op.out = [o, op.out[0]];
                outs[k] = o;
                self.ops[i] = op;
            }
            total += if ch.additive { outs[0] + outs[1] } else { outs[1] };
        }
        total
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// GENMIDI driver (ch11 §8.2)

/// Volume mapping M of ch11 §8.2.
const VOLUME_MAP: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, 25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47,
    49, 50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72, 73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84,
    85, 86, 87, 88, 89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101, 101, 102, 103, 103, 104, 105, 105,
    106, 107, 107, 108, 109, 109, 110, 110, 111, 112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119,
    119, 120, 120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

#[derive(Clone, Copy, Default, Debug)]
struct OpData {
    tremolo: u8,
    attack: u8,
    sustain: u8,
    waveform: u8,
    scale: u8,
    level: u8,
}

impl OpData {
    fn parse(b: &[u8]) -> OpData {
        OpData { tremolo: b[0], attack: b[1], sustain: b[2], waveform: b[3], scale: b[4], level: b[5] }
    }
}

#[derive(Clone, Copy, Default, Debug)]
struct GmVoice {
    modulator: OpData,
    feedback: u8,
    carrier: OpData,
    base_note_offset: i16,
}

#[derive(Clone, Copy, Default, Debug)]
struct Instr {
    flags: u16,
    fine_tuning: u8,
    fixed_note: u8,
    voices: [GmVoice; 2],
}

const FLAG_FIXED: u16 = 1;
const FLAG_2VOICE: u16 = 4;
/// The percussion channel (MUS numbering).
pub const PERCUSSION: usize = 15;

#[derive(Clone, Copy, Default)]
struct Voice {
    /// MUS channel or None when free
    channel: Option<usize>,
    key: u8,
    note: u8,
    instr: usize,
    instr_voice: usize,
    note_volume: u8,
    reg_volume: u32,
    freq: u32,
    loaded: Option<(usize, usize)>,
}

#[derive(Clone, Copy, Default)]
struct Channel {
    instr: usize,
    volume: u8,
    volume_base: u8,
    bend: i32,
}

/// Plays MIDI-like channel events on the emulated chip with the GENMIDI instruments.
pub struct OplDriver {
    pub opl: Opl,
    instrs: Vec<Instr>,
    voices: [Voice; 9],
    free: Vec<usize>,
    alloced: Vec<usize>,
    channels: [Channel; 16],
    music_volume: u8,
    start_volume: u8,
}

const OP1: [u16; 9] = [0x00, 0x01, 0x02, 0x08, 0x09, 0x0A, 0x10, 0x11, 0x12];

impl OplDriver {
    /// `genmidi`: the GENMIDI lump (None or too short: all instruments silent defaults).
    pub fn new(genmidi: Option<&[u8]>) -> OplDriver {
        let mut instrs = vec![Instr::default(); 175];
        if let Some(g) = genmidi {
            if g.len() >= 8 + 175 * 36 {
                for (i, ins) in instrs.iter_mut().enumerate() {
                    let b = &g[8 + i * 36..8 + i * 36 + 36];
                    let mut v = [GmVoice::default(); 2];
                    for (k, vv) in v.iter_mut().enumerate() {
                        let d = &b[4 + k * 16..20 + k * 16];
                        *vv = GmVoice {
                            modulator: OpData::parse(&d[0..6]),
                            feedback: d[6],
                            carrier: OpData::parse(&d[7..13]),
                            base_note_offset: i16::from_le_bytes([d[14], d[15]]),
                        };
                    }
                    *ins = Instr { flags: u16::from_le_bytes([b[0], b[1]]), fine_tuning: b[2], fixed_note: b[3], voices: v };
                }
            }
        }
        let mut d = OplDriver {
            opl: Opl::new(),
            instrs,
            voices: [Voice::default(); 9],
            free: (0..9).collect(),
            alloced: Vec::new(),
            channels: [Channel::default(); 16],
            music_volume: 64,
            start_volume: 64,
        };
        d.opl.write(0x01, 0x20);
        d.opl.write(0x08, 0x40);
        d.opl.write(0xBD, 0);
        d.init_channels();
        d
    }

    /// Start of a track or of a repetition: instrument 0, volume 100 (limited by the music volume), no bend.
    pub fn init_channels(&mut self) {
        self.start_volume = self.music_volume;
        for c in self.channels.iter_mut() {
            *c = Channel { instr: 0, volume: self.music_volume.min(100), volume_base: 100, bend: 0 };
        }
    }

    /// Sets the music volume 0..127 (ch11 §8.2 "loudness").
    pub fn set_music_volume(&mut self, v: u8) {
        if v == self.music_volume {
            return;
        }
        self.music_volume = v;
        for i in 0..16 {
            if i == PERCUSSION {
                self.set_channel_volume(i, v, false);
            } else {
                let b = self.channels[i].volume_base;
                self.set_channel_volume(i, b, false);
            }
        }
    }

    fn set_channel_volume(&mut self, ch: usize, v: u8, clip_start: bool) {
        self.channels[ch].volume_base = v;
        let mut v = v.min(self.music_volume);
        if clip_start {
            v = v.min(self.start_volume);
        }
        self.channels[ch].volume = v;
        for i in self.alloced.clone() {
            if self.voices[i].channel == Some(ch) {
                let nv = self.voices[i].note_volume;
                self.set_voice_volume(i, nv);
            }
        }
    }

    fn load_op(&mut self, op: u16, d: OpData, max_level: bool) {
        let level = d.scale | if max_level { 0x3f } else { d.level };
        self.opl.write(0x40 + op, level);
        self.opl.write(0x20 + op, d.tremolo);
        self.opl.write(0x60 + op, d.attack);
        self.opl.write(0x80 + op, d.sustain);
        self.opl.write(0xE0 + op, d.waveform);
    }

    fn set_voice_instrument(&mut self, v: usize, instr: usize, iv: usize) {
        self.voices[v].instr = instr;
        self.voices[v].instr_voice = iv;
        if self.voices[v].loaded == Some((instr, iv)) {
            return;
        }
        self.voices[v].loaded = Some((instr, iv));
        let data = self.instrs[instr].voices[iv];
        let modulating = data.feedback & 1 == 0;
        self.load_op(OP1[v] + 3, data.carrier, true);
        self.load_op(OP1[v], data.modulator, !modulating);
        self.opl.write(0xC0 + v as u16, data.feedback);
        self.voices[v].reg_volume = 999;
    }

    fn set_voice_volume(&mut self, v: usize, volume: u8) {
        let voice = self.voices[v];
        let Some(ch) = voice.channel else { return };
        self.voices[v].note_volume = volume;
        let data = self.instrs[voice.instr].voices[voice.instr_voice];
        let midi_volume = 2 * (VOLUME_MAP[self.channels[ch].volume.min(127) as usize] as u32 + 1);
        let full = (VOLUME_MAP[volume.min(127) as usize] as u32 * midi_volume) >> 9;
        let car = 0x3f - full.min(0x3f);
        if car != (voice.reg_volume & 0x3f) {
            self.voices[v].reg_volume = car | (data.carrier.scale & 0xc0) as u32;
            self.opl.write(0x40 + OP1[v] + 3, self.voices[v].reg_volume as u8);
            if data.feedback & 1 != 0 && data.modulator.level != 0x3f {
                let m = (data.modulator.level as u32).max(car) | (data.modulator.scale & 0xc0) as u32;
                self.opl.write(0x40 + OP1[v], m as u8);
            }
        }
    }

    fn frequency(&self, v: usize) -> u32 {
        let voice = &self.voices[v];
        let ins = &self.instrs[voice.instr];
        let mut note = voice.note as i32;
        if ins.flags & FLAG_FIXED == 0 {
            note += ins.voices[voice.instr_voice].base_note_offset as i32;
        }
        while note < 0 {
            note += 12;
        }
        while note > 95 {
            note -= 12;
        }
        let bend = voice.channel.map(|c| self.channels[c].bend).unwrap_or(0);
        let mut idx = 64 + 32 * note + bend;
        if voice.instr_voice != 0 {
            idx += ins.fine_tuning as i32 / 2 - 64;
        }
        if idx < 0 {
            idx = 0;
        }
        let (octave, sub) = if idx < 284 { (0, idx) } else { (((idx - 284) / 384).min(7), (idx - 284) % 384 + 284) };
        let fnum = if sub == 667 { 876 } else { (306.8 * 2f64.powf(sub as f64 / 384.0)).round() as u32 };
        ((octave as u32) << 10) | fnum
    }

    fn update_frequency(&mut self, v: usize) {
        let f = self.frequency(v);
        if self.voices[v].freq != f {
            self.opl.write(0xA0 + v as u16, (f & 0xff) as u8);
            self.opl.write(0xB0 + v as u16, ((f >> 8) as u8) | 0x20);
            self.voices[v].freq = f;
        }
    }

    fn key_off(&mut self, v: usize) {
        self.opl.write(0xB0 + v as u16, (self.voices[v].freq >> 8) as u8);
    }

    fn release(&mut self, v: usize) {
        self.voices[v].channel = None;
        self.voices[v].note = 0;
        self.alloced.retain(|&x| x != v);
        self.free.push(v);
    }

    fn voice_key_on(&mut self, ch: usize, instr: usize, iv: usize, note: u8, key: u8, volume: u8) {
        if self.free.is_empty() {
            return;
        }
        let v = self.free.remove(0);
        self.alloced.push(v);
        let ins = self.instrs[instr];
        self.voices[v].channel = Some(ch);
        self.voices[v].key = key;
        self.voices[v].note = if ins.flags & FLAG_FIXED != 0 {
            ins.fixed_note
        } else if ch == PERCUSSION {
            60
        } else {
            note
        };
        self.set_voice_instrument(v, instr, iv);
        self.set_voice_volume(v, volume);
        self.voices[v].freq = 0;
        self.update_frequency(v);
    }

    /// A note starts on MUS channel `ch` (0..15, 15 percussion) with note volume `vol` (0 ends the note).
    pub fn note_on(&mut self, ch: usize, key: u8, vol: u8) {
        if vol == 0 {
            self.note_off(ch, key);
            return;
        }
        let instr = if ch == PERCUSSION {
            if !(35..=81).contains(&key) {
                return;
            }
            128 + key as usize - 35
        } else {
            self.channels[ch].instr
        };
        if self.free.is_empty() {
            // replace an existing voice
            let mut res = self.alloced[0];
            for &v in &self.alloced {
                if self.voices[v].instr_voice != 0 || self.voices[v].channel >= self.voices[res].channel {
                    res = v;
                }
            }
            self.key_off(res);
            self.release(res);
        }
        self.voice_key_on(ch, instr, 0, key, key, vol);
        if self.instrs[instr].flags & FLAG_2VOICE != 0 {
            self.voice_key_on(ch, instr, 1, key, key, vol);
        }
    }

    /// A note ends.
    pub fn note_off(&mut self, ch: usize, key: u8) {
        for v in self.alloced.clone() {
            if self.voices[v].channel == Some(ch) && self.voices[v].key == key {
                self.key_off(v);
                self.release(v);
            }
        }
    }

    /// All notes of a channel end.
    pub fn all_notes_off(&mut self, ch: usize) {
        for v in self.alloced.clone() {
            if self.voices[v].channel == Some(ch) {
                self.key_off(v);
                self.release(v);
            }
        }
    }

    /// All voices stop (end of the music).
    pub fn all_off(&mut self) {
        for v in self.alloced.clone() {
            self.key_off(v);
            self.release(v);
        }
    }

    /// Program change.
    pub fn program(&mut self, ch: usize, p: u8) {
        self.channels[ch].instr = (p & 0x7f) as usize;
    }

    /// Volume controller.
    pub fn volume(&mut self, ch: usize, v: u8) {
        self.set_channel_volume(ch, v.min(127), true);
    }

    /// Pitch bend with the MIDI MSB 0..127 (64 = none).
    pub fn bend(&mut self, ch: usize, msb: u8) {
        self.channels[ch].bend = msb as i32 - 64;
        let mut not_upd = Vec::new();
        let mut upd = Vec::new();
        for v in self.alloced.clone() {
            if self.voices[v].channel == Some(ch) {
                self.update_frequency(v);
                upd.push(v);
            } else {
                not_upd.push(v);
            }
        }
        not_upd.extend(upd);
        self.alloced = not_upd;
    }

    /// Pause: melodic voices are keyed off, percussion fades out by itself.
    pub fn pause(&mut self) {
        for v in 0..9 {
            if self.voices[v].channel.is_some() && self.voices[v].instr < 128 {
                self.key_off(v);
            }
        }
    }
}
