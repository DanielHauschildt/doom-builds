//! A small emulation of a two-operator FM chip of the OPL2 kind (chapter 11 §8), written from its documented
//! behavior. Not cycle exact: envelopes and modulation are approximated in floating point.

const CHIP_RATE: f64 = 49716.0;
/// Frequency multipliers ×2.
const MULT_X2: [f64; 16] = [1.0, 2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 20.0, 24.0, 24.0, 30.0, 30.0];
const KSL_ROM: [i32; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];
const KSL_SHIFT: [u32; 4] = [8, 1, 2, 0];
/// Envelope maximum, in units of 0.1875 dB.
const ENV_MAX: f64 = 511.0;

#[derive(Clone, Copy, PartialEq)]
enum EgState { Attack, Decay, Sustain, Release, Off }

#[derive(Clone, Copy)]
struct Operator {
    reg20: u8,
    reg40: u8,
    reg60: u8,
    reg80: u8,
    rege0: u8,
    phase: f64,
    env: f64,
    state: EgState,
    out: [f64; 2],
}

impl Default for Operator {
    fn default() -> Self {
        Operator { reg20: 0, reg40: 0x3f, reg60: 0, reg80: 0, rege0: 0, phase: 0.0, env: ENV_MAX, state: EgState::Off, out: [0.0; 2] }
    }
}

#[derive(Clone, Copy, Default)]
struct Channel {
    fnum: u32,
    block: u32,
    key: bool,
    regc0: u8,
    ops: [Operator; 2],
}

pub struct Opl {
    rate: f64,
    channels: [Channel; 9],
    wave_enable: bool,
    nts: bool,
    regbd: u8,
    lfo_t: f64,
    /// DC blocking filter state (the half-wave waveforms have an offset).
    dc_x: f64,
    dc_y: f64,
}

/// Operator register offset → (channel, operator 0 or 1).
fn op_slot(off: u8) -> Option<(usize, usize)> {
    let group = (off / 8) as usize;
    let within = (off % 8) as usize;
    if group > 2 || within > 5 { return None; }
    Some((group * 3 + within % 3, within / 3))
}

fn waveform(w: u8, p: f64) -> f64 {
    let p = p - p.floor();
    let s = (p * std::f64::consts::TAU).sin();
    match w & 3 {
        0 => s,
        1 => if p < 0.5 { s } else { 0.0 },
        2 => s.abs(),
        _ => if (p % 0.5) < 0.25 { s.abs() } else { 0.0 },
    }
}

impl Opl {
    pub fn new(rate: u32) -> Opl {
        Opl { rate: rate as f64, channels: [Channel::default(); 9], wave_enable: false, nts: false, regbd: 0, lfo_t: 0.0, dc_x: 0.0, dc_y: 0.0 }
    }

    pub fn set_rate(&mut self, rate: u32) { self.rate = rate as f64; }

    pub fn write(&mut self, reg: u16, val: u8) {
        let reg = reg & 0xff;
        let r = reg as u8;
        match r {
            0x01 => self.wave_enable = val & 0x20 != 0,
            0x08 => self.nts = val & 0x40 != 0,
            0xbd => self.regbd = val,
            0x20..=0x35 | 0x40..=0x55 | 0x60..=0x75 | 0x80..=0x95 | 0xe0..=0xf5 => {
                let base = r & 0xe0;
                let Some((c, o)) = op_slot(r - base) else { return; };
                let op = &mut self.channels[c].ops[o];
                match base {
                    0x20 => op.reg20 = val,
                    0x40 => op.reg40 = val,
                    0x60 => op.reg60 = val,
                    0x80 => op.reg80 = val,
                    _ => op.rege0 = val,
                }
            }
            0xa0..=0xa8 => {
                let ch = &mut self.channels[(r - 0xa0) as usize];
                ch.fnum = (ch.fnum & 0x300) | val as u32;
            }
            0xb0..=0xb8 => {
                let ch = &mut self.channels[(r - 0xb0) as usize];
                ch.fnum = (ch.fnum & 0xff) | ((val as u32 & 3) << 8);
                ch.block = (val as u32 >> 2) & 7;
                let key = val & 0x20 != 0;
                if key && !ch.key {
                    for op in ch.ops.iter_mut() { op.state = EgState::Attack; op.phase = 0.0; }
                } else if !key && ch.key {
                    for op in ch.ops.iter_mut() { if op.state != EgState::Off { op.state = EgState::Release; } }
                }
                ch.key = key;
            }
            0xc0..=0xc8 => self.channels[(r - 0xc0) as usize].regc0 = val,
            _ => {}
        }
    }

    /// Increment of the envelope per output sample for a rate value 0..15 (0 = none).
    fn eg_inc(&self, rate: u8, ksr_val: u32) -> f64 {
        if rate == 0 { return 0.0; }
        let r = (rate as u32 * 4 + ksr_val).min(63);
        let k = (r >> 2) as i32;
        let f = (r & 3) as f64;
        let per_chip = (4.0 + f) / 4.0 * 2f64.powi(k.min(15) - 13);
        per_chip * CHIP_RATE / self.rate
    }

    /// Adds the output of the chip to `acc` (stereo frames), with `gain` per full-scale voice.
    pub fn render(&mut self, acc: &mut [i32], gain: f64) {
        let frames = acc.len() / 2;
        let dt = 1.0 / self.rate;
        let am_depth = if self.regbd & 0x80 != 0 { 4.8 } else { 1.0 } / 0.1875;
        let vib_depth = if self.regbd & 0x40 != 0 { 14.0 } else { 7.0 };
        for f in 0..frames {
            self.lfo_t += dt;
            if self.lfo_t > 1000.0 { self.lfo_t -= 1000.0; }
            let tri = { let p = (self.lfo_t * 3.7) % 1.0; if p < 0.5 { p * 2.0 } else { 2.0 - p * 2.0 } };
            let trem = tri * am_depth;
            let vib = 2f64.powf(vib_depth / 1200.0 * (self.lfo_t * 6.07 * std::f64::consts::TAU).sin());
            let mut sum = 0.0;
            for c in 0..9 {
                let ch = self.channels[c];
                if ch.ops.iter().all(|o| o.state == EgState::Off) { continue; }
                let base_freq = ch.fnum as f64 * CHIP_RATE / (1u64 << (20 - ch.block)) as f64;
                let ksr_hi = (ch.block << 1) | if self.nts { (ch.fnum >> 8) & 1 } else { (ch.fnum >> 9) & 1 };
                let fb = (ch.regc0 >> 1) & 7;
                let additive = ch.regc0 & 1 != 0;
                let mut outs = [0.0f64; 2];
                for o in 0..2 {
                    let mut op = ch.ops[o];
                    // Envelope.
                    let ksr_val = if op.reg20 & 0x10 != 0 { ksr_hi } else { ksr_hi >> 2 };
                    let sl = { let s = (op.reg80 >> 4) as f64; if s >= 15.0 { 496.0 } else { s * 16.0 } };
                    match op.state {
                        EgState::Attack => {
                            let ar = op.reg60 >> 4;
                            if ar == 15 { op.env = 0.0; }
                            else {
                                let inc = self.eg_inc(ar, ksr_val);
                                let k = (inc * 0.17).min(1.0);
                                op.env -= (op.env + 8.0) * k;
                            }
                            if op.env <= 0.0 { op.env = 0.0; op.state = EgState::Decay; }
                        }
                        EgState::Decay => {
                            op.env += self.eg_inc(op.reg60 & 15, ksr_val);
                            if op.env >= sl {
                                op.env = sl;
                                op.state = if op.reg20 & 0x20 != 0 { EgState::Sustain } else { EgState::Release };
                            }
                        }
                        EgState::Sustain => {}
                        EgState::Release => {
                            op.env += self.eg_inc(op.reg80 & 15, ksr_val);
                            if op.env >= ENV_MAX { op.env = ENV_MAX; op.state = EgState::Off; }
                        }
                        EgState::Off => {}
                    }
                    // Attenuation.
                    let ksl = ((KSL_ROM[(ch.fnum >> 6) as usize & 15] << 2) - ((8 - ch.block as i32) << 5)).max(0);
                    let mut att = op.env + ((op.reg40 & 0x3f) as f64) * 4.0 + (ksl >> KSL_SHIFT[(op.reg40 >> 6) as usize]) as f64;
                    if op.reg20 & 0x80 != 0 { att += trem; }
                    let amp = if att >= ENV_MAX { 0.0 } else { 10f64.powf(-att * 0.1875 / 20.0) };
                    // Phase.
                    let mut freq = base_freq * MULT_X2[(op.reg20 & 15) as usize] / 2.0;
                    if op.reg20 & 0x40 != 0 { freq *= vib; }
                    let modulation = if o == 0 {
                        if fb != 0 { (op.out[0] + op.out[1]) * 2f64.powi(fb as i32 - 7) } else { 0.0 }
                    } else if additive { 0.0 } else { outs[0] * 4.0 };
                    let w = if self.wave_enable { op.rege0 & 3 } else { 0 };
                    let out = if op.state == EgState::Off { 0.0 } else { waveform(w, op.phase + modulation) * amp };
                    op.phase += freq * dt;
                    if op.phase > 1.0e6 { op.phase -= op.phase.floor(); }
                    op.out = [op.out[1], out];
                    outs[o] = out;
                    self.channels[c].ops[o] = op;
                }
                sum += if additive { outs[0] + outs[1] } else { outs[1] };
            }
            let y = sum - self.dc_x + 0.9995 * self.dc_y;
            self.dc_x = sum;
            self.dc_y = y;
            let s = (y * gain) as i32;
            acc[2 * f] += s;
            acc[2 * f + 1] += s;
        }
    }
}
