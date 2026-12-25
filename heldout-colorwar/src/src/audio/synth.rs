//! The FM chip with the instruments of GENMIDI (chapter 11 §8), as an approximation of its nine voices.
use super::music::Note;

const M: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, 25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47, 49, 50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66,
    67, 68, 69, 71, 72, 73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84, 85, 86, 87, 88, 89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101, 101, 102, 103,
    103, 104, 105, 105, 106, 107, 107, 108, 109, 109, 110, 110, 111, 112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119, 119, 120, 120, 121, 121, 122,
    122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];
/// Key scaling of the level by frequency.
const KSL: [i32; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];

#[derive(Clone, Copy, PartialEq, Default)]
enum Stage {
    Attack,
    Decay,
    Sustain,
    Release,
    #[default]
    Off,
}

#[derive(Clone, Copy, Default)]
struct Op {
    reg: [u8; 6],
    /// level register in use
    level: i32,
    phase: f32,
    step: f32,
    /// decibels below full
    env: f32,
    stage: Stage,
    rates: [f32; 3],
    sustain: f32,
    ksl: f32,
    amp: f32,
}

#[derive(Clone, Copy, Default)]
struct Voice {
    chan: u8,
    note: u8,
    key: i32,
    vel: u8,
    second: bool,
    on: bool,
    fixed: bool,
    semis: i32,
    fine: i32,
    conn: u8,
    m: Op,
    c: Op,
    fb: [f32; 2],
}

#[derive(Clone, Copy)]
struct Chan {
    prog: u8,
    vol: i32,
    bend: i32,
}

pub struct Synth {
    inst: Vec<u8>,
    rate: f32,
    v: [Voice; 9],
    free: Vec<usize>,
    used: Vec<usize>,
    chan: [Chan; 16],
    volume: i32,
    start_volume: i32,
    sine: Vec<f32>,
    lfo: f32,
    n: u32,
    trem: f32,
    vib: f32,
}

impl Op {
    fn start(&mut self, oct: i32, fnum: i32, rate: f32) {
        // faster envelopes for higher notes
        let code = oct * 2 + (fnum >> 9 & 1);
        let ks = if self.reg[0] & 0x10 != 0 { code } else { code >> 2 };
        let time = |r: u8, full: f32| if r == 0 { 0.0 } else { 96.0 / (full / 2f32.powf(((r as i32 * 4 + ks).min(60) - 4) as f32 / 4.0)) / rate };
        self.rates = [time(self.reg[1] >> 4, 2.826), time(self.reg[1] & 15, 39.28), time(self.reg[2] & 15, 39.28)];
        self.sustain = match self.reg[2] >> 4 {
            15 => 93.0,
            s => s as f32 * 3.0,
        };
        self.stage = Stage::Attack;
        self.env = 96.0;
        self.phase = 0.0;
    }
    fn tune(&mut self, oct: i32, fnum: i32, rate: f32) {
        let mult = [0.5, 1., 2., 3., 4., 5., 6., 7., 8., 9., 10., 10., 12., 12., 15., 15.][(self.reg[0] & 15) as usize];
        self.step = fnum as f32 * 2f32.powi(oct) * 49716.0 / 1048576.0 * mult / rate;
        let k = ((KSL[(fnum >> 6 & 15) as usize] << 2) - ((8 - oct) << 5)).max(0);
        self.ksl = match self.reg[4] >> 6 {
            0 => 0.0,
            1 => k as f32 / 2.0,
            2 => k as f32 / 4.0,
            _ => k as f32,
        } * 0.1875;
    }
    fn envelope(&mut self) {
        match self.stage {
            Stage::Attack => {
                if self.reg[1] >> 4 == 15 {
                    self.env = 0.0;
                } else {
                    self.env -= (self.env + 1.0) * self.rates[0] * 0.06;
                }
                if self.env <= 0.05 {
                    self.env = 0.0;
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                self.env += self.rates[1];
                if self.env >= self.sustain {
                    self.env = self.env.min(self.sustain.max(0.0));
                    self.stage = if self.reg[0] & 0x20 != 0 { Stage::Sustain } else { Stage::Release };
                }
            }
            Stage::Release => {
                self.env += self.rates[2];
                if self.env >= 96.0 {
                    self.stage = Stage::Off;
                }
            }
            _ => {}
        }
    }
    #[inline]
    fn out(&mut self, sine: &[f32], push: f32, vib: f32) -> f32 {
        if self.stage == Stage::Off {
            return 0.0;
        }
        let p = self.phase + push;
        let i = ((p - p.floor()) * 1024.0) as usize & 1023;
        let w = sine[i];
        let w = match self.reg[3] & 3 {
            0 => w,
            1 => w.max(0.0),
            2 => w.abs(),
            _ => if i & 256 == 0 { w.abs() } else { 0.0 },
        };
        self.phase += self.step * if self.reg[0] & 0x40 != 0 { vib } else { 1.0 };
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
        }
        w * self.amp
    }
    fn loud(&mut self, trem: f32) {
        let t = if self.reg[0] & 0x80 != 0 { trem } else { 0.0 };
        self.amp = 10f32.powf(-(self.env + self.level as f32 * 0.75 + self.ksl + t) / 20.0);
    }
}

impl Synth {
    pub fn new(lump: &[u8], rate: f32) -> Option<Synth> {
        (lump.len() >= 8 + 175 * 36).then(|| Synth {
            inst: lump[8..8 + 175 * 36].to_vec(),
            rate,
            v: Default::default(),
            free: (0..9).collect(),
            used: vec![],
            chan: [Chan { prog: 0, vol: 100, bend: 64 }; 16],
            volume: 64,
            start_volume: 64,
            sine: (0..1024).map(|i| ((i as f32 + 0.5) / 1024.0 * std::f32::consts::TAU).sin()).collect(),
            lfo: 0.0,
            n: 0,
            trem: 0.0,
            vib: 1.0,
        })
    }
    pub fn restart(&mut self) {
        for i in std::mem::take(&mut self.used) {
            self.key_off(i);
            self.free.push(i);
        }
        self.start_volume = self.volume;
        self.chan = [Chan { prog: 0, vol: 100.min(self.volume), bend: 64 }; 16];
    }
    pub fn silence(&mut self) {
        while let Some(&i) = self.used.first() {
            self.stop(i);
        }
        for v in &mut self.v {
            if v.chan != 15 {
                v.m.stage = Stage::Off;
                v.c.stage = Stage::Off;
            }
        }
    }
    pub fn set_volume(&mut self, v: i32) {
        if v == self.volume {
            return;
        }
        self.volume = v;
        self.start_volume = 127;
        for (i, c) in self.chan.iter_mut().enumerate() {
            c.vol = if i == 15 { v } else { c.vol.min(v) };
        }
        for i in self.used.clone() {
            self.level(i);
        }
    }
    fn key_off(&mut self, i: usize) {
        self.v[i].on = false;
        for o in [&mut self.v[i].m, &mut self.v[i].c] {
            if o.stage != Stage::Off {
                o.stage = Stage::Release;
            }
        }
    }
    fn stop(&mut self, i: usize) {
        self.key_off(i);
        self.used.retain(|u| *u != i);
        self.free.push(i);
    }
    /// Loudness of a voice.
    fn level(&mut self, i: usize) {
        let v = &mut self.v[i];
        let mv = |x: i32| M[x.clamp(0, 127) as usize] as i32;
        let l = 63 - (mv(v.vel as i32) * 2 * (mv(self.chan[v.chan as usize].vol) + 1) >> 9);
        v.c.level = l.clamp(0, 63);
        let own = (v.m.reg[5] & 63) as i32;
        v.m.level = if v.conn & 1 != 0 && own != 63 { own.max(v.c.level) } else { own };
    }
    fn pitch(&mut self, i: usize) -> (i32, i32) {
        let v = &mut self.v[i];
        let mut n = v.key + if v.fixed { 0 } else { v.semis };
        while n < 0 {
            n += 12;
        }
        while n > 95 {
            n -= 12;
        }
        let mut x = 64 + 32 * n + (self.chan[v.chan as usize].bend - 64);
        if v.second {
            x += v.fine / 2 - 64;
        }
        let x = x.max(0);
        let (oct, x) = if x < 284 { (0, x) } else { (((x - 284) / 384).min(7), (x - 284) % 384 + 284) };
        let f = if x == 667 { 876 } else { (306.8 * 2f32.powf(x as f32 / 384.0)).round() as i32 };
        // the table counts for half the octave number of the chip
        let (oct, f) = if f > 1023 { (oct + 1, f / 2) } else { (oct, f) };
        v.m.tune(oct, f, self.rate);
        v.c.tune(oct, f, self.rate);
        (oct, f)
    }
    fn start(&mut self, ins: usize, second: bool, chan: u8, note: u8, key: i32, vel: u8) {
        let i = self.free.remove(0);
        self.used.push(i);
        let d: [u8; 36] = self.inst[ins * 36..ins * 36 + 36].try_into().unwrap();
        let o = if second { 20 } else { 4 };
        let v = &mut self.v[i];
        *v = Voice {
            chan, note, key, vel, second, on: true, fixed: d[0] & 1 != 0, fine: d[2] as i32, semis: i16::from_le_bytes([d[o + 14], d[o + 15]]) as i32, conn: d[o + 6],
            ..Default::default()
        };
        v.m.reg.copy_from_slice(&d[o..o + 6]);
        v.c.reg.copy_from_slice(&d[o + 7..o + 13]);
        if v.fixed {
            v.key = d[3] as i32;
        }
        let (oct, f) = self.pitch(i);
        self.level(i);
        let r = self.rate;
        self.v[i].m.start(oct, f, r);
        self.v[i].c.start(oct, f, r);
    }
    pub fn event(&mut self, e: Note) {
        match e {
            Note::On(c, n, 0) | Note::Off(c, n) => {
                for i in self.used.clone() {
                    if self.v[i].chan == c && self.v[i].note == n {
                        self.stop(i);
                    }
                }
            }
            Note::On(c, n, vel) => {
                let (ins, key) = if c == 15 {
                    if !(35..=81).contains(&n) {
                        return;
                    }
                    (128 + n as usize - 35, 60)
                } else {
                    (self.chan[c as usize].prog as usize, n as i32)
                };
                if self.free.is_empty() {
                    let mut keep = self.used[0];
                    for &i in &self.used {
                        if self.v[i].second || self.v[i].chan >= self.v[keep].chan {
                            keep = i;
                        }
                    }
                    self.stop(keep);
                }
                self.start(ins, false, c, n, key, vel);
                if self.inst[ins * 36] & 4 != 0 && !self.free.is_empty() {
                    self.start(ins, true, c, n, key, vel);
                }
            }
            Note::Bend(c, b) => {
                self.chan[c as usize].bend = b;
                let (a, b): (Vec<usize>, Vec<usize>) = self.used.iter().partition(|i| self.v[**i].chan != c);
                for &i in &b {
                    self.pitch(i);
                }
                self.used = [a, b].concat();
            }
            Note::Program(c, p) => self.chan[c as usize].prog = p & 127,
            Note::Volume(c, v) => {
                self.chan[c as usize].vol = (v as i32).min(self.volume).min(self.start_volume);
                for i in self.used.clone() {
                    if self.v[i].chan == c {
                        self.level(i);
                    }
                }
            }
            Note::AllOff(c) => {
                for i in self.used.clone() {
                    if self.v[i].chan == c {
                        self.stop(i);
                    }
                }
            }
        }
    }
    pub fn sample(&mut self) -> f32 {
        self.lfo += 1.0 / self.rate;
        self.n = self.n.wrapping_add(1);
        // the slow changes are worked out every eighth sample
        let slow = self.n & 7 == 0;
        if slow {
            self.trem = 0.5 + 0.5 * (self.lfo * 3.7 * std::f32::consts::TAU).sin();
            self.vib = 1.0 + 0.004 * (self.lfo * 6.1 * std::f32::consts::TAU).sin();
            if self.lfo > 1000.0 {
                self.lfo = 0.0;
            }
        }
        let mut sum = 0.0;
        for v in &mut self.v {
            if v.c.stage == Stage::Off {
                continue;
            }
            v.m.envelope();
            v.c.envelope();
            if slow || v.c.stage == Stage::Attack || v.m.stage == Stage::Attack {
                v.m.loud(self.trem);
                v.c.loud(self.trem);
            }
            let fb = v.conn >> 1 & 7;
            let push = if fb == 0 { 0.0 } else { (v.fb[0] + v.fb[1]) * 4.0 / (1 << (9 - fb)) as f32 };
            let m = v.m.out(&self.sine, push, self.vib);
            v.fb = [v.fb[1], m];
            sum += if v.conn & 1 != 0 { m + v.c.out(&self.sine, 0.0, self.vib) } else { v.c.out(&self.sine, m * 4.0, self.vib) };
        }
        sum * 5200.0
    }
}
