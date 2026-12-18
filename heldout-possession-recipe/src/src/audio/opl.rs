//! A small OPL2 (YM3812) FM chip emulation, register compatible, written from the
//! documented behaviour of the chip (log-sine / exponent tables, 9-bit envelope,
//! 10-bit phase). Runs at the chip's own rate `OPL_RATE`. Rhythm mode is not emulated
//! (Doom never uses it).

pub const OPL_RATE: u32 = 49716;

const MULT_X2: [u32; 16] = [1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 20, 24, 24, 30, 30];
const KSL_ROM: [i32; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];
const KSL_SHIFT: [u32; 4] = [8, 1, 2, 0];
/// Envelope increments per 8-step cycle (rows: rate_lo 0..3 for rates <= 12, then 13, 14, 15).
const EG_INC: [[u8; 8]; 13] = [
    [0, 1, 0, 1, 0, 1, 0, 1], [0, 1, 0, 1, 1, 1, 0, 1], [0, 1, 1, 1, 0, 1, 1, 1], [0, 1, 1, 1, 1, 1, 1, 1],
    [1, 1, 1, 1, 1, 1, 1, 1], [1, 1, 1, 2, 1, 1, 1, 2], [1, 2, 1, 2, 1, 2, 1, 2], [1, 2, 2, 2, 1, 2, 2, 2],
    [2, 2, 2, 2, 2, 2, 2, 2], [2, 2, 2, 4, 2, 2, 2, 4], [2, 4, 2, 4, 2, 4, 2, 4], [2, 4, 4, 4, 2, 4, 4, 4],
    [4, 4, 4, 4, 4, 4, 4, 4],
];
/// Slot (0..17) of each operator register offset (0..0x15), -1 = none.
const SLOT_OF_OFFSET: [i8; 22] = [0, 1, 2, 3, 4, 5, -1, -1, 6, 7, 8, 9, 10, 11, -1, -1, 12, 13, 14, 15, 16, 17];
/// Modulator slot of each channel; the carrier is 3 slots later.
const CHAN_SLOT: [usize; 9] = [0, 1, 2, 6, 7, 8, 12, 13, 14];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Eg { Attack, Decay, Sustain, Release, Off }

#[derive(Clone, Copy)]
struct Slot {
    // registers
    am: bool, vib: bool, egt: bool, ksr: bool, mult: u8,
    ksl: u8, tl: u8, ar: u8, dr: u8, sl: u8, rr: u8, wf: u8,
    // state
    phase: u32,
    env: i32,
    state: Eg,
    out: i32,
    prev_out: i32,
    key: bool,
}

impl Default for Slot {
    fn default() -> Self {
        Slot { am: false, vib: false, egt: false, ksr: false, mult: 0, ksl: 0, tl: 0, ar: 0, dr: 0, sl: 0, rr: 0, wf: 0,
            phase: 0, env: 511, state: Eg::Off, out: 0, prev_out: 0, key: false }
    }
}

#[derive(Clone, Copy, Default)]
struct Chan { fnum: u32, block: u32, fb: u32, additive: bool }

pub struct Opl {
    slots: [Slot; 18],
    chans: [Chan; 9],
    wse: bool,
    nts: bool,
    dam: bool,
    dvb: bool,
    eg_cnt: u32,
    sample_cnt: u32,
    trem_pos: u32,
    vib_pos: u32,
    logsin: [u16; 256],
    exp: [u16; 256],
}

impl Default for Opl { fn default() -> Self { Self::new() } }

impl Opl {
    pub fn new() -> Opl {
        let mut logsin = [0u16; 256];
        let mut exp = [0u16; 256];
        for i in 0..256 {
            let s = (((i as f64) + 0.5) * std::f64::consts::PI / 512.0).sin();
            logsin[i] = (-s.log2() * 256.0).round() as u16;
            exp[i] = (2f64.powf((255 - i) as f64 / 256.0) * 1024.0).round() as u16;
        }
        Opl { slots: [Slot::default(); 18], chans: [Chan::default(); 9], wse: false, nts: false, dam: false, dvb: false,
            eg_cnt: 0, sample_cnt: 0, trem_pos: 0, vib_pos: 0, logsin, exp }
    }

    pub fn write(&mut self, reg: u8, v: u8) {
        let r = reg as usize;
        match r {
            0x01 => self.wse = v & 0x20 != 0,
            0x08 => self.nts = v & 0x40 != 0,
            0xBD => { self.dam = v & 0x80 != 0; self.dvb = v & 0x40 != 0; }
            0x20..=0x35 | 0x40..=0x55 | 0x60..=0x75 | 0x80..=0x95 | 0xE0..=0xF5 => {
                let s = SLOT_OF_OFFSET[r & 0x1f];
                if s < 0 { return; }
                let sl = &mut self.slots[s as usize];
                match r & 0xe0 {
                    0x20 => { sl.am = v & 0x80 != 0; sl.vib = v & 0x40 != 0; sl.egt = v & 0x20 != 0; sl.ksr = v & 0x10 != 0; sl.mult = v & 15; }
                    0x40 => { sl.ksl = v >> 6; sl.tl = v & 0x3f; }
                    0x60 => { sl.ar = v >> 4; sl.dr = v & 15; }
                    0x80 => { sl.sl = v >> 4; sl.rr = v & 15; }
                    _ => { sl.wf = v & 3; }
                }
            }
            0xA0..=0xA8 => { let c = &mut self.chans[r - 0xA0]; c.fnum = (c.fnum & 0x300) | v as u32; }
            0xB0..=0xB8 => {
                let ch = r - 0xB0;
                let c = &mut self.chans[ch];
                c.fnum = (c.fnum & 0xff) | (((v & 3) as u32) << 8);
                c.block = ((v >> 2) & 7) as u32;
                let on = v & 0x20 != 0;
                let m = CHAN_SLOT[ch];
                self.key(m, on);
                self.key(m + 3, on);
            }
            0xC0..=0xC8 => { let c = &mut self.chans[r - 0xC0]; c.fb = ((v >> 1) & 7) as u32; c.additive = v & 1 != 0; }
            _ => {}
        }
    }

    fn key(&mut self, s: usize, on: bool) {
        let sl = &mut self.slots[s];
        if on && !sl.key {
            sl.phase = 0;
            sl.state = Eg::Attack;
        } else if !on && sl.key && sl.state != Eg::Off {
            sl.state = Eg::Release;
        }
        sl.key = on;
    }

    /// Whether every operator is silent (so generation may be skipped).
    pub fn idle(&self) -> bool { self.slots.iter().all(|s| s.state == Eg::Off) }

    #[inline]
    fn calc_exp(&self, level: u32) -> i32 {
        let level = level.min(0x1fff);
        (((self.exp[(level & 0xff) as usize] as u32) << 1) >> (level >> 8)) as i32
    }

    #[inline]
    fn wave(&self, wf: u8, phase: u32, att: u32) -> i32 {
        let phase = phase & 0x3ff;
        let neg = phase & 0x200 != 0;
        let quarter = phase & 0x100 != 0;
        let idx = if quarter { (phase & 0xff) ^ 0xff } else { phase & 0xff } as usize;
        match wf {
            0 => { let v = self.calc_exp(self.logsin[idx] as u32 + att); if neg { -v } else { v } }
            1 => if neg { 0 } else { self.calc_exp(self.logsin[idx] as u32 + att) },
            2 => self.calc_exp(self.logsin[idx] as u32 + att),
            _ => if quarter { 0 } else { self.calc_exp(self.logsin[(phase & 0xff) as usize] as u32 + att) },
        }
    }

    fn envelope(&mut self, s: usize, ksv: u32) {
        let cnt = self.eg_cnt;
        let sl = &mut self.slots[s];
        let ks = if sl.ksr { ksv } else { ksv >> 2 };
        let (reg, attack) = match sl.state {
            Eg::Off => return,
            Eg::Attack => (sl.ar, true),
            Eg::Decay => (sl.dr, false),
            Eg::Sustain => { if sl.egt { return; } (sl.rr, false) }
            Eg::Release => (sl.rr, false),
        };
        if reg == 0 { return; }
        let rate = (reg as u32 * 4 + ks).min(63);
        let (rh, rl) = (rate >> 2, rate & 3);
        if attack && rh == 15 { sl.env = 0; sl.state = Eg::Decay; return; }
        let (shift, row) = if rh <= 12 { (12 - rh, rl as usize) } else { (0, match rh { 13 => 4 + rl as usize, 14 => 8 + rl as usize, _ => 12 }) };
        if cnt & ((1 << shift) - 1) != 0 { return; }
        let inc = EG_INC[row][((cnt >> shift) & 7) as usize] as i32;
        if attack {
            sl.env += ((!sl.env) * inc) >> 3;
            if sl.env <= 0 { sl.env = 0; sl.state = Eg::Decay; }
        } else {
            sl.env += inc;
            let slv = if sl.sl == 15 { 31 * 16 } else { sl.sl as i32 * 16 };
            if sl.state == Eg::Decay && sl.env >= slv { sl.env = slv.min(511); sl.state = Eg::Sustain; }
            if sl.env >= 511 { sl.env = 511; if sl.state == Eg::Release { sl.state = Eg::Off; } }
        }
    }

    fn op(&mut self, s: usize, fnum: u32, block: u32, modulation: i32) -> i32 {
        let trem = if self.dam { self.tremolo() >> 2 } else { self.tremolo() >> 4 };
        let vib_shift = if self.dvb { 0 } else { 1 };
        let vib_pos = self.vib_pos;
        let sl = &mut self.slots[s];
        let mut f = fnum as i32;
        if sl.vib {
            let mut range = ((fnum >> 7) & 7) as i32;
            if vib_pos & 3 == 0 { range = 0; } else if vib_pos & 1 != 0 { range >>= 1; }
            range >>= vib_shift;
            if vib_pos & 4 != 0 { range = -range; }
            f += range;
        }
        let base = ((f as u32) << block) >> 1;
        sl.phase = sl.phase.wrapping_add((base * MULT_X2[sl.mult as usize]) >> 1);
        if sl.state == Eg::Off { sl.prev_out = sl.out; sl.out = 0; return 0; }
        let mut ksl = (KSL_ROM[(fnum >> 6) as usize] << 2) - ((8 - block as i32) << 5);
        if ksl < 0 { ksl = 0; }
        let mut att = sl.env + ((sl.tl as i32) << 2) + (ksl >> KSL_SHIFT[sl.ksl as usize]) + if sl.am { trem as i32 } else { 0 };
        if att > 511 { att = 511; }
        let phase = ((sl.phase >> 9) as i32 + modulation) as u32;
        let wf = if self.wse { sl.wf } else { 0 };
        let v = self.wave(wf, phase, (att as u32) << 3);
        let sl = &mut self.slots[s];
        sl.prev_out = sl.out;
        sl.out = v;
        v
    }

    fn tremolo(&self) -> u32 { if self.trem_pos >= 105 { 210 - self.trem_pos } else { self.trem_pos } }

    /// One sample at `OPL_RATE`, roughly within ±32768 for a busy song.
    pub fn sample(&mut self) -> i32 {
        let mut total = 0;
        for ch in 0..9 {
            let c = self.chans[ch];
            let m = CHAN_SLOT[ch];
            let ksv = (c.block << 1) | if self.nts { (c.fnum >> 8) & 1 } else { (c.fnum >> 9) & 1 };
            self.envelope(m, ksv);
            self.envelope(m + 3, ksv);
            if self.slots[m].state == Eg::Off && self.slots[m + 3].state == Eg::Off {
                // keep phases running cheaply is unnecessary: they reset at key on.
                continue;
            }
            let fbm = if c.fb != 0 { (self.slots[m].prev_out + self.slots[m].out) >> (9 - c.fb) } else { 0 };
            let mo = self.op(m, c.fnum, c.block, fbm);
            if c.additive {
                let co = self.op(m + 3, c.fnum, c.block, 0);
                total += mo + co;
            } else {
                total += self.op(m + 3, c.fnum, c.block, mo);
            }
        }
        self.eg_cnt = self.eg_cnt.wrapping_add(1);
        self.sample_cnt = self.sample_cnt.wrapping_add(1);
        if self.sample_cnt % 64 == 0 { self.trem_pos = (self.trem_pos + 1) % 210; }
        if self.sample_cnt % 1024 == 0 { self.vib_pos = (self.vib_pos + 1) & 7; }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables() {
        let o = Opl::new();
        assert_eq!(o.logsin[0], 0x859);
        assert_eq!(o.logsin[255], 0);
        assert_eq!(o.exp[0], 0x7fa);
        assert_eq!(o.exp[255], 0x400);
    }
    #[test]
    fn sine_tone() {
        let mut o = Opl::new();
        o.write(0x01, 0x20);
        // channel 0: carrier only (additive with silent modulator), mult 1, instant attack
        o.write(0x20, 0x21); o.write(0x23, 0x21);
        o.write(0x40, 0x3f); o.write(0x43, 0x00);
        o.write(0x60, 0xf0); o.write(0x63, 0xf0);
        o.write(0x80, 0x0f); o.write(0x83, 0x0f);
        o.write(0xC0, 0x01);
        // ~440 Hz: fnum = 440 * 2^20 / 49716 / 2^4 (block 4)
        let fnum = (440.0 * (1u32 << 20) as f64 / OPL_RATE as f64 / 16.0).round() as u32;
        o.write(0xA0, (fnum & 0xff) as u8);
        o.write(0xB0, 0x20 | (4 << 2) | (fnum >> 8) as u8);
        let mut crossings = 0;
        let mut last = 0;
        let mut peak = 0;
        for _ in 0..OPL_RATE {
            let s = o.sample();
            if last <= 0 && s > 0 { crossings += 1; }
            last = s;
            peak = peak.max(s.abs());
        }
        assert!((435..=445).contains(&crossings), "{}", crossings);
        assert!(peak > 4000 && peak <= 4200, "{}", peak);
        o.write(0xB0, (4 << 2) | (fnum >> 8) as u8);
        for _ in 0..OPL_RATE { o.sample(); }
        assert!(o.idle());
    }
}
