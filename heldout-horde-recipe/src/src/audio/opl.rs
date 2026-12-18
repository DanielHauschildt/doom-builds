//! A YM3812 (OPL2) FM chip emulation, enough for Doom's music (chapter 11 §8):
//! 9 two-operator channels, 4 waveforms, envelopes, key scaling, tremolo, vibrato, feedback.
//! No rhythm mode, timers or CSM. Runs at the chip's own rate.
use std::sync::OnceLock;

pub const OPL_RATE: u32 = 49716;

struct Tables {
    logsin: [u16; 256],
    exp: [u16; 256],
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let mut logsin = [0u16; 256];
        let mut exp = [0u16; 256];
        for i in 0..256 {
            let s = ((i as f64 + 0.5) * std::f64::consts::PI / 512.0).sin();
            logsin[i] = (-s.log2() * 256.0).round() as u16;
            exp[i] = ((2f64).powf((255 - i) as f64 / 256.0) * 1024.0).round() as u16;
        }
        Tables { logsin, exp }
    })
}

const MT: [u32; 16] = [1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 20, 24, 24, 30, 30];
const KSLROM: [i32; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];
const KSLSHIFT: [u32; 4] = [8, 1, 2, 0];
const EG_INC: [i32; 15 * 8] = [
    0, 1, 0, 1, 0, 1, 0, 1, //
    0, 1, 0, 1, 1, 1, 0, 1, //
    0, 1, 1, 1, 0, 1, 1, 1, //
    0, 1, 1, 1, 1, 1, 1, 1, //
    1, 1, 1, 1, 1, 1, 1, 1, //
    1, 1, 1, 2, 1, 1, 1, 2, //
    1, 2, 1, 2, 1, 2, 1, 2, //
    1, 2, 2, 2, 1, 2, 2, 2, //
    2, 2, 2, 2, 2, 2, 2, 2, //
    2, 2, 2, 4, 2, 2, 2, 4, //
    2, 4, 2, 4, 2, 4, 2, 4, //
    2, 4, 4, 4, 2, 4, 4, 4, //
    4, 4, 4, 4, 4, 4, 4, 4, //
    8, 8, 8, 8, 8, 8, 8, 8, //
    0, 0, 0, 0, 0, 0, 0, 0,
];
const MAX_ATT: i32 = 511;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Eg {
    Attack,
    Decay,
    Sustain,
    Release,
    #[default]
    Off,
}

#[derive(Clone, Copy, Default)]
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
    phase: u32,
    env: i32,
    eg: Eg,
    key: bool,
    out: i32,
    prevout: i32,
}

#[derive(Clone, Copy, Default)]
struct Ch {
    fnum: u32,
    block: u32,
    fb: u8,
    cnt: u8,
}

pub struct Opl {
    ops: [Op; 18],
    chs: [Ch; 9],
    wse: bool,
    nts: bool,
    dam: bool,
    dvb: bool,
    eg_cnt: u32,
    timer: u32,
    trem_pos: u32,
    vib_pos: u32,
}

impl Default for Opl {
    fn default() -> Self {
        Self::new()
    }
}

fn reg_op(r: u8) -> Option<usize> {
    let r = r as usize & 0x1f;
    if r % 8 < 6 && r < 22 {
        Some((r / 8) * 6 + r % 8)
    } else {
        None
    }
}

impl Opl {
    pub fn new() -> Opl {
        let mut o = Opl {
            ops: [Op::default(); 18],
            chs: [Ch::default(); 9],
            wse: false,
            nts: false,
            dam: false,
            dvb: false,
            eg_cnt: 0,
            timer: 0,
            trem_pos: 0,
            vib_pos: 0,
        };
        for op in o.ops.iter_mut() {
            op.env = MAX_ATT;
        }
        o
    }

    pub fn write(&mut self, reg: u8, v: u8) {
        match reg {
            0x01 => self.wse = v & 0x20 != 0,
            0x08 => self.nts = v & 0x40 != 0,
            0x20..=0x35 => {
                if let Some(i) = reg_op(reg) {
                    let o = &mut self.ops[i];
                    o.am = v & 0x80 != 0;
                    o.vib = v & 0x40 != 0;
                    o.egt = v & 0x20 != 0;
                    o.ksr = v & 0x10 != 0;
                    o.mult = v & 15;
                }
            }
            0x40..=0x55 => {
                if let Some(i) = reg_op(reg) {
                    self.ops[i].ksl = v >> 6;
                    self.ops[i].tl = v & 63;
                }
            }
            0x60..=0x75 => {
                if let Some(i) = reg_op(reg) {
                    self.ops[i].ar = v >> 4;
                    self.ops[i].dr = v & 15;
                }
            }
            0x80..=0x95 => {
                if let Some(i) = reg_op(reg) {
                    self.ops[i].sl = v >> 4;
                    self.ops[i].rr = v & 15;
                }
            }
            0xE0..=0xF5 => {
                if let Some(i) = reg_op(reg) {
                    self.ops[i].ws = v & 3;
                }
            }
            0xA0..=0xA8 => {
                let c = &mut self.chs[(reg - 0xA0) as usize];
                c.fnum = (c.fnum & 0x300) | v as u32;
            }
            0xB0..=0xB8 => {
                let ci = (reg - 0xB0) as usize;
                let c = &mut self.chs[ci];
                c.fnum = (c.fnum & 0xff) | ((v as u32 & 3) << 8);
                c.block = (v as u32 >> 2) & 7;
                let on = v & 0x20 != 0;
                let m = (ci / 3) * 6 + ci % 3;
                for oi in [m, m + 3] {
                    let o = &mut self.ops[oi];
                    if on && !o.key {
                        o.key = true;
                        o.phase = 0;
                        o.eg = Eg::Attack;
                    } else if !on && o.key {
                        o.key = false;
                        if o.eg != Eg::Off {
                            o.eg = Eg::Release;
                        }
                    }
                }
            }
            0xC0..=0xC8 => {
                let c = &mut self.chs[(reg - 0xC0) as usize];
                c.fb = (v >> 1) & 7;
                c.cnt = v & 1;
            }
            0xBD => {
                self.dam = v & 0x80 != 0;
                self.dvb = v & 0x40 != 0;
            }
            _ => {}
        }
    }

    #[inline]
    fn op_out(t: &Tables, ws: u8, phase: u32, att: i32) -> i32 {
        let phase = phase & 0x3ff;
        let (ls, neg) = match ws {
            0 => {
                let ls = if phase & 0x100 != 0 { t.logsin[(phase as usize & 0xff) ^ 0xff] } else { t.logsin[phase as usize & 0xff] };
                (ls as i32, phase & 0x200 != 0)
            }
            1 => {
                if phase & 0x200 != 0 {
                    return 0;
                }
                let ls = if phase & 0x100 != 0 { t.logsin[(phase as usize & 0xff) ^ 0xff] } else { t.logsin[phase as usize & 0xff] };
                (ls as i32, false)
            }
            2 => {
                let ls = if phase & 0x100 != 0 { t.logsin[(phase as usize & 0xff) ^ 0xff] } else { t.logsin[phase as usize & 0xff] };
                (ls as i32, false)
            }
            _ => {
                if phase & 0x100 != 0 {
                    return 0;
                }
                (t.logsin[phase as usize & 0xff] as i32, false)
            }
        };
        let mut lev = ls + (att << 3);
        if lev > 0x1fff {
            lev = 0x1fff;
        }
        let v = ((t.exp[(lev & 0xff) as usize] as i32) << 1) >> (lev >> 8);
        if neg {
            -v - 1
        } else {
            v
        }
    }

    fn eg_inc(&self, rate: u32) -> i32 {
        let hi = rate >> 2;
        let lo = rate & 3;
        let (sel, idx) = if hi < 13 {
            let shift = 12 - hi;
            if self.eg_cnt & ((1 << shift) - 1) != 0 {
                return 0;
            }
            (lo, (self.eg_cnt >> shift) & 7)
        } else {
            (
                match hi {
                    13 => 4 + lo,
                    14 => 8 + lo,
                    _ => 12,
                },
                self.eg_cnt & 7,
            )
        };
        EG_INC[(sel * 8 + idx) as usize]
    }

    /// One sample at `OPL_RATE`. Range about ±4084 per channel.
    pub fn sample(&mut self) -> i32 {
        let t = tables();
        // low frequency oscillators
        self.timer = self.timer.wrapping_add(1);
        if self.timer & 63 == 0 {
            self.trem_pos = (self.trem_pos + 1) % 210;
        }
        if self.timer & 1023 == 0 {
            self.vib_pos = (self.vib_pos + 1) & 7;
        }
        let trem_raw = if self.trem_pos < 105 { self.trem_pos } else { 210 - self.trem_pos };
        let tremolo = (trem_raw >> if self.dam { 2 } else { 4 }) as i32;
        self.eg_cnt = self.eg_cnt.wrapping_add(1);

        let mut out = 0i32;
        for ci in 0..9 {
            let ch = self.chs[ci];
            let m = (ci / 3) * 6 + ci % 3;
            let ksl_base = ((KSLROM[(ch.fnum >> 6) as usize] << 2) - ((8 - ch.block as i32) << 5)).max(0);
            let ksv = (ch.block << 1) | ((ch.fnum >> if self.nts { 8 } else { 9 }) & 1);
            let mut outs = [0i32; 2];
            for (k, oi) in [m, m + 3].into_iter().enumerate() {
                // envelope
                let rate_of = |r: u8, o: &Op| -> Option<u32> {
                    if r == 0 {
                        None
                    } else {
                        Some((r as u32 * 4 + if o.ksr { ksv } else { ksv >> 2 }).min(63))
                    }
                };
                let o = self.ops[oi];
                let mut env = o.env;
                let mut eg = o.eg;
                match eg {
                    Eg::Attack => {
                        if let Some(r) = rate_of(o.ar, &o) {
                            if r >= 62 {
                                env = 0;
                            } else {
                                let inc = self.eg_inc(r);
                                if inc != 0 {
                                    env += (!env * inc) >> 3;
                                }
                            }
                            if env <= 0 {
                                env = 0;
                                eg = Eg::Decay;
                            }
                        }
                    }
                    Eg::Decay => {
                        if let Some(r) = rate_of(o.dr, &o) {
                            env += self.eg_inc(r);
                        }
                        let sl = if o.sl == 15 { 31 * 16 } else { o.sl as i32 * 16 };
                        if env >= sl {
                            eg = Eg::Sustain;
                        }
                    }
                    Eg::Sustain => {
                        if !o.egt {
                            if let Some(r) = rate_of(o.rr, &o) {
                                env += self.eg_inc(r);
                            }
                            if env >= MAX_ATT {
                                env = MAX_ATT;
                            }
                        }
                    }
                    Eg::Release => {
                        if let Some(r) = rate_of(o.rr, &o) {
                            env += self.eg_inc(r);
                        }
                        if env >= MAX_ATT {
                            env = MAX_ATT;
                            eg = Eg::Off;
                        }
                    }
                    Eg::Off => env = MAX_ATT,
                }
                let o = &mut self.ops[oi];
                o.env = env;
                o.eg = eg;
                // output
                let mut att = env + ((o.tl as i32) << 2) + (ksl_base >> KSLSHIFT[o.ksl as usize]);
                if o.am {
                    att += tremolo;
                }
                if att > MAX_ATT {
                    att = MAX_ATT;
                }
                let ws = if self.wse { o.ws } else { 0 };
                let pm = if k == 0 {
                    if ch.fb != 0 {
                        (o.out + o.prevout) >> (9 - ch.fb as i32)
                    } else {
                        0
                    }
                } else if ch.cnt == 0 {
                    outs[0]
                } else {
                    0
                };
                let v = if eg == Eg::Off { 0 } else { Self::op_out(t, ws, ((o.phase >> 9) as i32 + pm) as u32, att) };
                if k == 0 {
                    o.prevout = o.out;
                    o.out = v;
                }
                outs[k] = v;
                // phase
                let mut f = ch.fnum as i32;
                if o.vib {
                    let mut range = (f >> 7) & 7;
                    if self.vib_pos & 3 == 0 {
                        range = 0;
                    } else if self.vib_pos & 1 != 0 {
                        range >>= 1;
                    }
                    if !self.dvb {
                        range >>= 1;
                    }
                    if self.vib_pos & 4 != 0 {
                        range = -range;
                    }
                    f += range;
                }
                let base = ((f.max(0) as u32) << ch.block) >> 1;
                o.phase = o.phase.wrapping_add((base * MT[o.mult as usize]) >> 1);
            }
            out += if ch.cnt == 0 { outs[1] } else { outs[0] + outs[1] };
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sine_tone() {
        let mut o = Opl::new();
        o.write(0x01, 0x20);
        // channel 0: carrier only, fast attack, full level
        o.write(0x20, 0x01);
        o.write(0x23, 0x21);
        o.write(0x40, 0x3f);
        o.write(0x43, 0x00);
        o.write(0x60, 0xf0);
        o.write(0x63, 0xf0);
        o.write(0x80, 0x00);
        o.write(0x83, 0x0f);
        o.write(0xA0, 0x41);
        o.write(0xB0, 0x20 | (4 << 2) | 2); // 577: ~438 Hz
        let s: Vec<i32> = (0..OPL_RATE).map(|_| o.sample()).collect();
        let max = s.iter().map(|v| v.abs()).max().unwrap();
        assert!(max > 3500 && max <= 4096, "max {}", max);
        let zc = s.windows(2).filter(|w| w[0] < 0 && w[1] >= 0).count();
        assert!((430..446).contains(&zc), "freq {}", zc);
        o.write(0xB0, (4 << 2) | 2);
        for _ in 0..OPL_RATE {
            o.sample();
        }
        assert_eq!(o.sample().abs() < 2, true);
    }
}
