//! A small floating-point approximation of the OPL2 FM chip: 9 two-operator voices with envelopes,
//! waveforms, feedback, key scaling, tremolo and vibrato. Not cycle exact; it only has to sound alike.
use std::f64::consts::PI;

const OPL_CLOCK_RATE: f64 = 49716.0;
const MULT: [f64; 16] = [0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 10.0, 12.0, 12.0, 15.0, 15.0];
/// key scale attenuation (dB) at block 7 by the upper 4 bits of the frequency number
const KSL_DB: [f64; 16] =
    [0.0, 9.0, 12.0, 13.875, 15.0, 16.125, 16.875, 17.625, 18.0, 18.75, 19.125, 19.5, 19.875, 20.25, 20.625, 21.0];
/// how many output units one voice at full level gives
const VOICE_GAIN: f64 = 6000.0;
const SILENT_DB: f64 = 96.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Stage {
    Attack,
    Decay,
    Sustain,
    Release,
    Off,
}

#[derive(Clone, Debug)]
struct Op {
    am: bool,
    vib: bool,
    egt: bool,
    ksr: bool,
    mult: usize,
    ksl: u8,
    tl: u8,
    ar: u8,
    dr: u8,
    sl: u8,
    rr: u8,
    wave: u8,
    phase: f64,
    /// attenuation of the envelope in dB (0 = loudest)
    env: f64,
    stage: Stage,
    out: [f64; 2],
}

impl Default for Op {
    fn default() -> Self {
        Op {
            am: false,
            vib: false,
            egt: false,
            ksr: false,
            mult: 1,
            ksl: 0,
            tl: 63,
            ar: 0,
            dr: 0,
            sl: 0,
            rr: 0,
            wave: 0,
            phase: 0.0,
            env: SILENT_DB,
            stage: Stage::Off,
            out: [0.0; 2],
        }
    }
}

#[derive(Clone, Debug, Default)]
struct Voice {
    ops: [Op; 2],
    fnum: u32,
    block: u32,
    key: bool,
    fb: u8,
    additive: bool,
}

pub struct Opl {
    rate: f64,
    voices: Vec<Voice>,
    lfo_t: f64,
}

fn wave(w: u8, p: f64) -> f64 {
    let p = p - p.floor();
    let s = (2.0 * PI * p).sin();
    match w & 3 {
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
            if (p < 0.25) || (0.5..0.75).contains(&p) {
                s.abs()
            } else {
                0.0
            }
        }
    }
}

impl Op {
    /// effective envelope rate 0..63 with key scaling
    fn eff_rate(&self, r: u8, fnum: u32, block: u32) -> u32 {
        if r == 0 {
            return 0;
        }
        let rof = (block * 2 + ((fnum >> 9) & 1)) >> if self.ksr { 0 } else { 2 };
        (4 * r as u32 + rof).min(63)
    }

    fn step_env(&mut self, dt_ms: f64, fnum: u32, block: u32) {
        match self.stage {
            Stage::Off => {
                self.env = SILENT_DB;
            }
            Stage::Attack => {
                let r = self.eff_rate(self.ar, fnum, block);
                if r >= 60 {
                    self.env = 0.0;
                } else if r > 0 {
                    // time from silence to full ≈ 2826 ms at rate 4, halving every 4 steps
                    let t = 2826.24 / 2f64.powf((r as f64 - 4.0) / 4.0);
                    // ramp the amplitude linearly
                    let amp = 10f64.powf(-self.env / 20.0).max(1e-5) + dt_ms / t;
                    self.env = if amp >= 1.0 { 0.0 } else { -20.0 * amp.log10() };
                }
                if self.env <= 0.0 {
                    self.env = 0.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay | Stage::Sustain | Stage::Release => {
                let sl_db = if self.sl == 15 { 93.0 } else { self.sl as f64 * 3.0 };
                let r = match self.stage {
                    Stage::Decay => self.dr,
                    Stage::Sustain => {
                        if self.egt {
                            0
                        } else {
                            self.rr
                        }
                    }
                    _ => self.rr,
                };
                let r = self.eff_rate(r, fnum, block);
                if r > 0 {
                    let t = 39280.64 / 2f64.powf((r as f64 - 4.0) / 4.0);
                    self.env += SILENT_DB * dt_ms / t;
                }
                if self.stage == Stage::Decay && self.env >= sl_db {
                    self.env = sl_db;
                    self.stage = Stage::Sustain;
                }
                if self.env >= SILENT_DB {
                    self.env = SILENT_DB;
                    self.stage = Stage::Off;
                }
            }
        }
    }

    /// total attenuation in dB
    fn atten(&self, fnum: u32, block: u32, trem_db: f64) -> f64 {
        let ksl = if self.ksl == 0 {
            0.0
        } else {
            let base = (KSL_DB[(fnum >> 6) as usize & 15] - 6.0 * (7.0 - block as f64)).max(0.0);
            base * [0.0, 0.5, 0.25, 1.0][self.ksl as usize & 3]
        };
        self.env + self.tl as f64 * 0.75 + ksl + if self.am { trem_db } else { 0.0 }
    }
}

impl Opl {
    pub fn new(rate: u32) -> Opl {
        Opl { rate: rate.max(1) as f64, voices: vec![Voice::default(); 9], lfo_t: 0.0 }
    }

    pub fn set_rate(&mut self, rate: u32) {
        self.rate = rate.max(1) as f64;
    }

    /// Loads the registers 0x20, 0x40, 0x60, 0x80, 0xE0 of one operator (0 modulator, 1 carrier).
    pub fn set_op(&mut self, v: usize, op: usize, r20: u8, r40: u8, r60: u8, r80: u8, re0: u8) {
        let o = &mut self.voices[v].ops[op];
        o.am = r20 & 0x80 != 0;
        o.vib = r20 & 0x40 != 0;
        o.egt = r20 & 0x20 != 0;
        o.ksr = r20 & 0x10 != 0;
        o.mult = (r20 & 15) as usize;
        o.ksl = r40 >> 6;
        o.tl = r40 & 63;
        o.ar = r60 >> 4;
        o.dr = r60 & 15;
        o.sl = r80 >> 4;
        o.rr = r80 & 15;
        o.wave = re0 & 3;
    }

    /// Register 0x40 of one operator: key scaling and level.
    pub fn set_level(&mut self, v: usize, op: usize, r40: u8) {
        let o = &mut self.voices[v].ops[op];
        o.ksl = r40 >> 6;
        o.tl = r40 & 63;
    }

    /// Register 0xC0: feedback and connection.
    pub fn set_feedback(&mut self, v: usize, c0: u8) {
        self.voices[v].fb = (c0 >> 1) & 7;
        self.voices[v].additive = c0 & 1 != 0;
    }

    /// Registers 0xA0/0xB0: frequency number, block and key.
    pub fn set_freq(&mut self, v: usize, fnum: u32, block: u32, key: bool) {
        let vo = &mut self.voices[v];
        vo.fnum = fnum & 1023;
        vo.block = block & 7;
        if key && !vo.key {
            for o in vo.ops.iter_mut() {
                o.stage = Stage::Attack;
                o.phase = 0.0;
            }
        } else if !key && vo.key {
            for o in vo.ops.iter_mut() {
                if o.stage != Stage::Off {
                    o.stage = Stage::Release;
                }
            }
        }
        vo.key = key;
    }

    /// Adds `n` mono samples to `out` (scaled by `gain`).
    pub fn render_add(&mut self, out: &mut [f64], gain: f64) {
        let dt = 1.0 / self.rate;
        let dt_ms = dt * 1000.0;
        for s in out.iter_mut() {
            self.lfo_t += dt;
            // tremolo 1 dB at 3.7 Hz, vibrato 7 cents at 6.1 Hz
            let trem_db = 0.5 * (1.0 - (2.0 * PI * 3.7 * self.lfo_t).cos());
            let vib = 2f64.powf(7.0 / 1200.0 * (2.0 * PI * 6.1 * self.lfo_t).sin());
            let mut acc = 0.0;
            for v in self.voices.iter_mut() {
                if v.ops[0].stage == Stage::Off && v.ops[1].stage == Stage::Off {
                    continue;
                }
                let base = v.fnum as f64 * OPL_CLOCK_RATE / (1u64 << (20 - v.block)) as f64;
                let (fnum, block) = (v.fnum, v.block);
                // modulator
                let m = &mut v.ops[0];
                m.step_env(dt_ms, fnum, block);
                let fbmod = if v.fb > 0 { (m.out[0] + m.out[1]) * 2f64.powi(v.fb as i32 - 7) } else { 0.0 };
                let mamp = {
                    let a = m.atten(fnum, block, trem_db);
                    if a >= SILENT_DB { 0.0 } else { 10f64.powf(-a / 20.0) }
                };
                let mout = wave(m.wave, m.phase + fbmod) * mamp;
                m.out = [m.out[1], mout];
                m.phase += base * MULT[m.mult] * if m.vib { vib } else { 1.0 } * dt;
                m.phase -= m.phase.floor();
                // carrier
                let c = &mut v.ops[1];
                c.step_env(dt_ms, fnum, block);
                let camp = {
                    let a = c.atten(fnum, block, trem_db);
                    if a >= SILENT_DB { 0.0 } else { 10f64.powf(-a / 20.0) }
                };
                let cout = if v.additive {
                    wave(c.wave, c.phase) * camp + mout
                } else {
                    wave(c.wave, c.phase + mout * 4.0) * camp
                };
                c.phase += base * MULT[c.mult] * if c.vib { vib } else { 1.0 } * dt;
                c.phase -= c.phase.floor();
                acc += cout;
            }
            *s += acc * VOICE_GAIN * gain;
        }
        if self.lfo_t > 1000.0 {
            self.lfo_t -= 1000.0;
        }
    }
}
