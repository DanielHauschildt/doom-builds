// Music (chapter 11 §5, §7, §8): MUS and MIDI scores played by FM synthesis
// with the GENMIDI instruments on an emulated OPL2 (YM3812) chip.
use crate::game::*;

const CHIP_RATE: u32 = 49716;
const OUT_RATE: u32 = 44100;
const SAMPLES_PER_TICK: u64 = 315; // 44100 / 140
const RESTART_DELAY: u64 = 221; // 5 ms at 44100 Hz
const GENMIDI_SIZE: usize = 8 + 175 * 36;

// score events (times in output samples)
const EV_OFF: u8 = 0;
const EV_ON: u8 = 1;
const EV_BEND: u8 = 2; // a = MIDI pitch wheel MSB (0..127)
const EV_PROG: u8 = 3;
const EV_VOL: u8 = 4;
const EV_NOTESOFF: u8 = 5;
const EV_END: u8 = 6;
const EV_TEMPO: u8 = 7; // only while merging MIDI tracks

#[derive(Clone, Copy)]
struct Ev {
    time: u64,
    kind: u8,
    ch: u8, // channel as the driver compares it: percussion = 15
    a: u8,
    b: u8,
}

// §8.2 table M
const VOLUME_MAP: [i32; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, //
    25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47, 49, //
    50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72, //
    73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84, 85, 86, 87, 88, //
    89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101, //
    101, 102, 103, 103, 104, 105, 105, 106, 107, 107, 108, 109, 109, 110, 110, 111, //
    112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119, 119, 120, //
    120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

// ---------------------------------------------------------------------------
// OPL2 emulation
// ---------------------------------------------------------------------------

const MULT_X2: [u32; 16] = [1, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 20, 24, 24, 30, 30];
const KSL_ROM: [i32; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];
const KSL_SHIFT: [i32; 4] = [8, 1, 2, 0];

const ST_ATTACK: u8 = 0;
const ST_DECAY: u8 = 1;
const ST_SUSTAIN: u8 = 2;
const ST_RELEASE: u8 = 3;
const ST_OFF: u8 = 4;

const INSTANT: u32 = 0xffff_ffff;

#[derive(Clone, Copy)]
struct Op {
    r20: u8,
    r40: u8,
    r60: u8,
    r80: u8,
    ws: u8,
    phase: u32, // 19 bits, upper 10 index the wave
    env: i32,   // 0..511 attenuation, 0.1875 dB steps
    state: u8,
    acc: u32,
    out: i32,
    prev: i32,
    // derived from registers and frequency
    tl4: i32,
    ksl_att: i32,
    ar_inc: u32,
    dr_inc: u32,
    rr_inc: u32,
    sl: i32,
    mult2: u32,
}

fn blank_op() -> Op {
    Op {
        r20: 0,
        r40: 0,
        r60: 0,
        r80: 0,
        ws: 0,
        phase: 0,
        env: 511,
        state: ST_OFF,
        acc: 0,
        out: 0,
        prev: 0,
        tl4: 0,
        ksl_att: 0,
        ar_inc: 0,
        dr_inc: 0,
        rr_inc: 0,
        sl: 0,
        mult2: 1,
    }
}

#[derive(Clone, Copy)]
struct OplChan {
    fnum: u32,
    block: u32,
    key: bool,
    fb: i32,
    additive: bool,
}

pub struct Opl {
    ops: Vec<Op>,
    chans: Vec<OplChan>,
    logsin: Vec<i32>,
    expt: Vec<i32>,
    cnt: u32,
}

// envelope increment per sample (in 1/32768 steps) for an effective rate 0..63
fn rate_inc(r: u32) -> u32 {
    if r < 4 {
        0
    } else if r >= 60 {
        INSTANT
    } else {
        (4 + (r & 3)) << (r >> 2)
    }
}

fn round_pos(x: f64) -> i32 {
    (x + 0.5) as i32
}

impl Opl {
    fn new() -> Opl {
        let mut logsin = vec![0i32; 256];
        let mut expt = vec![0i32; 256];
        for i in 0..256 {
            let x = ((i as f64 + 0.5) * std::f64::consts::PI / 512.0).sin();
            logsin[i] = round_pos(-x.log2() * 256.0);
            expt[i] = round_pos(((255 - i) as f64 / 256.0).exp2() * 2048.0);
        }
        Opl {
            ops: vec![blank_op(); 18],
            chans: vec![OplChan { fnum: 0, block: 0, key: false, fb: 0, additive: false }; 9],
            logsin,
            expt,
            cnt: 0,
        }
    }

    fn recalc(&mut self, c: usize) {
        let ch = self.chans[c];
        let ksv = (ch.block << 1) | ((ch.fnum >> 8) & 1); // keyboard split (NTS) on
        for k in 0..2 {
            let op = &mut self.ops[2 * c + k];
            let add = if op.r20 & 0x10 != 0 { ksv } else { ksv >> 2 };
            let eff = |r: u32| -> u32 {
                if r == 0 {
                    0
                } else {
                    rate_inc((4 * r + add).min(63))
                }
            };
            op.ar_inc = eff((op.r60 >> 4) as u32);
            op.dr_inc = eff((op.r60 & 15) as u32);
            op.rr_inc = eff((op.r80 & 15) as u32);
            let dr = op.dr_inc;
            let rr = op.rr_inc;
            if dr == INSTANT {
                op.dr_inc = 1 << 18;
            }
            if rr == INSTANT {
                op.rr_inc = 1 << 18;
            }
            let mut sl = (op.r80 >> 4) as i32;
            if sl == 15 {
                sl = 31;
            }
            op.sl = sl << 4;
            op.tl4 = ((op.r40 & 0x3f) as i32) << 2;
            let k = (KSL_ROM[((ch.fnum >> 6) & 15) as usize] << 2) - ((8 - ch.block.min(7) as i32) << 5);
            op.ksl_att = if k > 0 { k >> KSL_SHIFT[(op.r40 >> 6) as usize] } else { 0 };
            op.mult2 = MULT_X2[(op.r20 & 15) as usize];
        }
    }

    fn write_op(&mut self, c: usize, k: usize, r20: u8, r40: u8, r60: u8, r80: u8, re0: u8) {
        let op = &mut self.ops[2 * c + k];
        op.r20 = r20;
        op.r40 = r40;
        op.r60 = r60;
        op.r80 = r80;
        op.ws = re0 & 3; // OPL2: two waveform bits
        self.recalc(c);
    }

    fn set_level(&mut self, c: usize, k: usize, r40: u8) {
        self.ops[2 * c + k].r40 = r40;
        self.recalc(c);
    }

    fn set_c0(&mut self, c: usize, v: u8) {
        self.chans[c].fb = ((v >> 1) & 7) as i32;
        self.chans[c].additive = v & 1 != 0;
    }

    fn set_freq(&mut self, c: usize, fnum: u32, block: u32, key: bool) {
        let was = self.chans[c].key;
        self.chans[c].fnum = fnum & 0x3ff;
        self.chans[c].block = block & 7;
        self.chans[c].key = key;
        self.recalc(c);
        if key && !was {
            for k in 0..2 {
                let op = &mut self.ops[2 * c + k];
                op.phase = 0;
                if op.ar_inc == INSTANT {
                    op.env = 0;
                    op.state = ST_DECAY;
                } else {
                    op.state = ST_ATTACK;
                }
            }
        } else if !key && was {
            for k in 0..2 {
                let op = &mut self.ops[2 * c + k];
                if op.state != ST_OFF {
                    op.state = ST_RELEASE;
                }
            }
        }
    }

    fn env_step(op: &mut Op) {
        match op.state {
            ST_ATTACK => {
                if op.ar_inc == INSTANT {
                    op.env = 0;
                    op.state = ST_DECAY;
                } else {
                    op.acc += op.ar_inc;
                    let n = (op.acc >> 15) as i32;
                    op.acc &= 0x7fff;
                    if n > 0 {
                        op.env += ((!op.env) * n) >> 3;
                        if op.env <= 0 {
                            op.env = 0;
                            op.state = ST_DECAY;
                        }
                    }
                }
            }
            ST_DECAY => {
                op.acc += op.dr_inc;
                op.env += (op.acc >> 15) as i32;
                op.acc &= 0x7fff;
                if op.env >= op.sl {
                    op.env = op.sl;
                    op.state = ST_SUSTAIN;
                }
            }
            ST_SUSTAIN => {
                if op.r20 & 0x20 == 0 {
                    op.acc += op.rr_inc;
                    op.env += (op.acc >> 15) as i32;
                    op.acc &= 0x7fff;
                    if op.env >= 511 {
                        op.env = 511;
                        op.state = ST_OFF;
                    }
                }
            }
            ST_RELEASE => {
                op.acc += op.rr_inc;
                op.env += (op.acc >> 15) as i32;
                op.acc &= 0x7fff;
                if op.env >= 511 {
                    op.env = 511;
                    op.state = ST_OFF;
                }
            }
            _ => {}
        }
    }

    // one operator; pm = phase modulation in wave index units
    fn op_calc(&mut self, i: usize, ch: OplChan, vibpos: u32, trem: i32, pm: i32) -> i32 {
        let mut op = self.ops[i];
        Opl::env_step(&mut op);
        let mut f = ch.fnum as i32;
        if op.r20 & 0x40 != 0 {
            let mut range = (f >> 7) & 7;
            if vibpos & 3 == 0 {
                range = 0;
            } else if vibpos & 1 != 0 {
                range >>= 1;
            }
            range >>= 1; // shallow vibrato
            if vibpos & 4 != 0 {
                range = -range;
            }
            f += range;
        }
        let inc = ((((f.max(0) as u32) << ch.block) >> 1) * op.mult2) >> 1;
        let p10 = (op.phase >> 9) as i32;
        op.phase = (op.phase + inc) & 0x7ffff;
        let mut v = 0;
        if op.state != ST_OFF {
            let mut eg = op.env + op.tl4 + op.ksl_att + if op.r20 & 0x80 != 0 { trem } else { 0 };
            if eg > 511 {
                eg = 511;
            }
            v = self.wave(p10.wrapping_add(pm) & 0x3ff, eg, op.ws);
        }
        self.ops[i] = op;
        v
    }

    fn wave(&self, p: i32, eg: i32, ws: u8) -> i32 {
        let mut neg = false;
        match ws {
            0 => neg = p & 0x200 != 0,
            1 => {
                if p & 0x200 != 0 {
                    return 0;
                }
            }
            2 => {}
            _ => {
                if p & 0x100 != 0 {
                    return 0;
                }
            }
        }
        let q = if p & 0x100 != 0 { 255 - (p & 0xff) } else { p & 0xff };
        let att = self.logsin[q as usize] + (eg << 3);
        let sh = att >> 8;
        if sh >= 16 {
            return 0;
        }
        let v = self.expt[(att & 0xff) as usize] >> sh;
        if neg {
            -v
        } else {
            v
        }
    }

    fn sample(&mut self) -> i32 {
        self.cnt = self.cnt.wrapping_add(1);
        let tp = ((self.cnt >> 6) % 210) as i32;
        let trem = (if tp < 105 { tp } else { 209 - tp }) >> 4; // shallow tremolo (about 1 dB)
        let vibpos = (self.cnt >> 10) & 7;
        let mut sum = 0i32;
        for c in 0..9 {
            let i0 = 2 * c;
            if self.ops[i0].state == ST_OFF && self.ops[i0 + 1].state == ST_OFF {
                self.ops[i0].out = 0;
                self.ops[i0].prev = 0;
                continue;
            }
            let ch = self.chans[c];
            let fbm = if ch.fb > 0 { (self.ops[i0].out + self.ops[i0].prev) >> (9 - ch.fb) } else { 0 };
            let m = self.op_calc(i0, ch, vibpos, trem, fbm);
            self.ops[i0].prev = self.ops[i0].out;
            self.ops[i0].out = m;
            if ch.additive {
                let cv = self.op_calc(i0 + 1, ch, vibpos, trem, 0);
                sum += m + cv;
            } else {
                sum += self.op_calc(i0 + 1, ch, vibpos, trem, m);
            }
        }
        sum
    }
}

// ---------------------------------------------------------------------------
// GENMIDI driver
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Voice {
    chan: i32, // -1 = free
    key: u8,
    note: i32,
    instr: usize,
    second: bool,
    note_vol: i32,
    freq: i32, // fnum | block << 10, -1 = not set
}

#[derive(Clone, Copy)]
struct MChan {
    instr: u8,
    volume: i32,
    volume_base: i32,
    bend: i32, // -64..63
}

pub struct MusicState {
    opl: Opl,
    genmidi: Vec<u8>,
    genmidi_tried: bool,
    events: Vec<Ev>,
    ev_pos: usize,
    playing: bool,
    restart_pending: bool,
    restart_at: u64,
    pos: u64,
    voices: Vec<Voice>,
    free_list: Vec<usize>,
    used_list: Vec<usize>,
    chans: Vec<MChan>,
    last_vol: [u8; 16], // per MIDI channel, carried across tracks (§7.2)
    cur_vol: i32,       // music volume 0..120
    start_vol: i32,
    was_paused: bool,
    frac: u32,
    s_prev: i32,
    s_cur: i32,
    freq_curve: Vec<i32>,
}

impl MusicState {
    pub fn new() -> MusicState {
        let mut fc = vec![0i32; 668];
        for i in 0..668 {
            fc[i] = round_pos(306.8 * (i as f64 / 384.0).exp2());
        }
        fc[667] = 876;
        MusicState {
            opl: Opl::new(),
            genmidi: Vec::new(),
            genmidi_tried: false,
            events: Vec::new(),
            ev_pos: 0,
            playing: false,
            restart_pending: false,
            restart_at: 0,
            pos: 0,
            voices: vec![Voice { chan: -1, key: 0, note: 0, instr: 0, second: false, note_vol: 0, freq: -1 }; 9],
            free_list: (0..9).collect(),
            used_list: Vec::new(),
            chans: vec![MChan { instr: 0, volume: 100, volume_base: 100, bend: 0 }; 16],
            last_vol: [127; 16],
            cur_vol: 64,
            start_vol: 64,
            was_paused: false,
            frac: 0,
            s_prev: 0,
            s_cur: 0,
            freq_curve: fc,
        }
    }

    fn gm(&self, instr: usize, off: usize) -> u8 {
        let i = 8 + 36 * instr + off;
        if i < self.genmidi.len() {
            self.genmidi[i]
        } else {
            0
        }
    }

    fn init_channels(&mut self) {
        self.start_vol = self.cur_vol;
        for c in 0..16 {
            let v = self.cur_vol.min(100);
            self.chans[c] = MChan { instr: 0, volume: v, volume_base: 100, bend: 0 };
        }
    }

    fn freq_for(&self, v: usize) -> i32 {
        let vo = self.voices[v];
        let base = 4 + if vo.second { 16 } else { 0 };
        let mut note = vo.note;
        if self.gm(vo.instr, 0) & 1 == 0 {
            let off = (self.gm(vo.instr, base + 14) as u16 | ((self.gm(vo.instr, base + 15) as u16) << 8)) as i16;
            note += off as i32;
        }
        if note < 0 {
            note += ((-note + 11) / 12) * 12;
        }
        if note > 95 {
            note -= ((note - 95 + 11) / 12) * 12;
        }
        let mut idx = 64 + 32 * note + self.chans[vo.chan.max(0) as usize].bend;
        if vo.second {
            idx += (self.gm(vo.instr, 2) as i32) / 2 - 64;
        }
        if idx < 0 {
            idx = 0;
        }
        if idx < 284 {
            return self.freq_curve[idx as usize];
        }
        let sub = (idx - 284) % 384;
        let oct = ((idx - 284) / 384).min(7);
        self.freq_curve[(sub + 284) as usize] | (oct << 10)
    }

    fn write_freq(&mut self, v: usize, key: bool) {
        let f = self.voices[v].freq.max(0) as u32;
        self.opl.set_freq(v, f & 0x3ff, f >> 10, key);
    }

    fn update_freq(&mut self, v: usize) {
        let f = self.freq_for(v);
        if f != self.voices[v].freq {
            self.voices[v].freq = f;
            self.write_freq(v, true);
        }
    }

    fn set_voice_volume(&mut self, v: usize) {
        let vo = self.voices[v];
        let base = 4 + if vo.second { 16 } else { 0 };
        let cv = self.chans[vo.chan.max(0) as usize].volume.max(0).min(127);
        let full = (VOLUME_MAP[vo.note_vol.max(0).min(127) as usize] * 2 * (VOLUME_MAP[cv as usize] + 1)) >> 9;
        let car = (63 - full).max(0);
        let car_scale = self.gm(vo.instr, base + 11) & 0xc0;
        self.opl.set_level(v, 1, car_scale | car as u8);
        let fbc = self.gm(vo.instr, base + 6);
        let mod_level = (self.gm(vo.instr, base + 5) & 0x3f) as i32;
        if fbc & 1 != 0 && mod_level != 63 {
            let ml = mod_level.max(car);
            let mod_scale = self.gm(vo.instr, base + 4) & 0xc0;
            self.opl.set_level(v, 0, mod_scale | ml as u8);
        }
    }

    fn load_instrument(&mut self, v: usize) {
        let vo = self.voices[v];
        let base = 4 + if vo.second { 16 } else { 0 };
        let g = |k: usize| -> u8 { self.gm(vo.instr, base + k) };
        let fbc = g(6);
        let mod_level = if fbc & 1 != 0 { 0x3f } else { g(5) & 0x3f };
        let (m0, m1, m2, m3, m4) = (g(0), g(1), g(2), g(3), g(4));
        let (c0, c1, c2, c3, c4) = (g(7), g(8), g(9), g(10), g(11));
        self.opl.write_op(v, 0, m0, (m4 & 0xc0) | mod_level, m1, m2, m3);
        self.opl.write_op(v, 1, c0, (c4 & 0xc0) | 0x3f, c1, c2, c3);
        self.opl.set_c0(v, fbc);
    }

    fn release_voice(&mut self, v: usize) {
        self.write_freq(v, false);
        self.voices[v].chan = -1;
        self.used_list.retain(|&x| x != v);
        self.free_list.push(v);
    }

    fn stop_all(&mut self) {
        let used = self.used_list.clone();
        for v in used {
            self.release_voice(v);
        }
    }

    fn replace_existing_voice(&mut self) {
        if self.used_list.is_empty() {
            return;
        }
        let mut kept = self.used_list[0];
        for i in 0..self.used_list.len() {
            let v = self.used_list[i];
            if self.voices[v].second || self.voices[v].chan >= self.voices[kept].chan {
                kept = v;
            }
        }
        self.release_voice(kept);
    }

    fn voice_key_on(&mut self, ch: usize, instr: usize, second: bool, note: i32, key: u8, vol: i32) {
        if self.free_list.is_empty() {
            return;
        }
        let v = self.free_list.remove(0);
        self.used_list.push(v);
        let mut n = note;
        if self.gm(instr, 0) & 1 != 0 {
            n = self.gm(instr, 3) as i32;
        }
        self.voices[v] = Voice { chan: ch as i32, key, note: n, instr, second, note_vol: vol, freq: -1 };
        self.load_instrument(v);
        self.set_voice_volume(v);
        self.voices[v].freq = self.freq_for(v);
        self.write_freq(v, true);
    }

    fn key_on(&mut self, ch: usize, key: u8, vol: i32) {
        let (instr, note) = if ch == 15 {
            if key < 35 || key > 81 {
                return;
            }
            (128 + key as usize - 35, 60)
        } else {
            (self.chans[ch].instr as usize & 127, key as i32)
        };
        if self.free_list.is_empty() {
            self.replace_existing_voice();
        }
        self.voice_key_on(ch, instr, false, note, key, vol);
        if self.gm(instr, 0) & 4 != 0 && !self.free_list.is_empty() {
            self.voice_key_on(ch, instr, true, note, key, vol);
        }
    }

    fn key_off(&mut self, ch: usize, key: u8) {
        let used = self.used_list.clone();
        for v in used {
            if self.voices[v].chan == ch as i32 && self.voices[v].key == key {
                self.release_voice(v);
            }
        }
    }

    fn all_notes_off(&mut self, ch: usize) {
        let used = self.used_list.clone();
        for v in used {
            if self.voices[v].chan == ch as i32 {
                self.release_voice(v);
            }
        }
    }

    fn bend(&mut self, ch: usize, msb: u8) {
        self.chans[ch].bend = msb as i32 - 64;
        let used = self.used_list.clone();
        let mut others = Vec::new();
        let mut updated = Vec::new();
        for v in used {
            if self.voices[v].chan == ch as i32 {
                self.update_freq(v);
                updated.push(v);
            } else {
                others.push(v);
            }
        }
        others.extend(updated);
        self.used_list = others;
    }

    fn set_channel_volume(&mut self, ch: usize, vol: i32, clip_start: bool) {
        self.chans[ch].volume_base = vol;
        let mut v = vol.min(self.cur_vol);
        if clip_start {
            v = v.min(self.start_vol);
        }
        self.chans[ch].volume = v;
        for i in 0..self.voices.len() {
            if self.voices[i].chan == ch as i32 {
                self.set_voice_volume(i);
            }
        }
    }

    fn set_music_volume(&mut self, vol: i32) {
        self.cur_vol = vol;
        for c in 0..16 {
            if c == 15 {
                self.set_channel_volume(c, vol, false);
            } else {
                let b = self.chans[c].volume_base;
                self.set_channel_volume(c, b, false);
            }
        }
    }

    fn pause_voices(&mut self) {
        for i in 0..self.used_list.len() {
            let v = self.used_list[i];
            if self.voices[v].instr < 128 {
                self.write_freq(v, false);
            }
        }
    }

    fn process(&mut self, e: Ev) {
        let ch = (e.ch & 15) as usize;
        match e.kind {
            EV_OFF => self.key_off(ch, e.a),
            EV_ON => {
                if e.b == 0 {
                    self.key_off(ch, e.a);
                } else {
                    self.key_on(ch, e.a, e.b as i32);
                }
            }
            EV_BEND => self.bend(ch, e.a),
            EV_PROG => self.chans[ch].instr = e.a & 127,
            EV_VOL => self.set_channel_volume(ch, e.a as i32, true),
            EV_NOTESOFF => self.all_notes_off(ch),
            _ => {}
        }
    }

    // advance the score by one output sample
    fn advance(&mut self, looping: bool) {
        if !self.playing {
            return;
        }
        if self.restart_pending && self.pos >= self.restart_at {
            self.restart_pending = false;
            self.pos = 0;
            self.ev_pos = 0;
            self.init_channels();
        }
        if !self.restart_pending {
            while self.ev_pos < self.events.len() && self.events[self.ev_pos].time <= self.pos {
                let e = self.events[self.ev_pos];
                self.ev_pos += 1;
                if e.kind == EV_END {
                    if looping {
                        self.restart_pending = true;
                        self.restart_at = e.time.saturating_add(RESTART_DELAY);
                    } else {
                        self.stop_all();
                        self.playing = false;
                    }
                    break;
                }
                self.process(e);
            }
        }
        self.pos = self.pos.saturating_add(1);
    }

    fn next_output(&mut self) -> i32 {
        self.frac += CHIP_RATE;
        while self.frac >= OUT_RATE {
            self.frac -= OUT_RATE;
            self.s_prev = self.s_cur;
            self.s_cur = self.opl.sample();
        }
        let d = (self.s_cur as i64 - self.s_prev as i64) * self.frac as i64 / OUT_RATE as i64;
        (self.s_prev as i64 + d) as i32
    }
}

// ---------------------------------------------------------------------------
// score parsing
// ---------------------------------------------------------------------------

fn rd16(d: &[u8], i: usize) -> usize {
    if i + 1 < d.len() {
        d[i] as usize | ((d[i + 1] as usize) << 8)
    } else {
        0
    }
}

fn parse_mus(d: &[u8], last_vol: &mut [u8; 16]) -> Option<Vec<Ev>> {
    if d.len() < 16 {
        return None;
    }
    let mut p = rd16(d, 6);
    let mut map = [-1i32; 16];
    let mut next_midi = 0i32;
    let mut vols = *last_vol;
    let mut t: u64 = 0;
    let mut evs = Vec::new();
    loop {
        if p >= d.len() {
            return None;
        }
        let desc = d[p];
        p += 1;
        let ch = (desc & 15) as usize;
        let ty = (desc >> 4) & 7;
        let mch = if ch == 15 {
            9
        } else {
            if map[ch] < 0 {
                map[ch] = next_midi;
                next_midi += 1;
                if next_midi == 9 {
                    next_midi = 10;
                }
            }
            map[ch].min(15) as usize
        };
        let time = t.saturating_mul(SAMPLES_PER_TICK);
        let mut ev = |kind: u8, a: u8, b: u8| Ev { time, kind, ch: ch as u8, a, b };
        match ty {
            0 => {
                if p >= d.len() {
                    return None;
                }
                let e = ev(EV_OFF, d[p] & 0x7f, 0);
                evs.push(e);
                p += 1;
            }
            1 => {
                if p >= d.len() {
                    return None;
                }
                let k = d[p];
                p += 1;
                if k & 0x80 != 0 {
                    if p >= d.len() {
                        return None;
                    }
                    vols[mch] = d[p] & 0x7f;
                    p += 1;
                }
                let e = ev(EV_ON, k & 0x7f, vols[mch]);
                evs.push(e);
            }
            2 => {
                if p >= d.len() {
                    return None;
                }
                let e = ev(EV_BEND, d[p] >> 1, 0);
                evs.push(e);
                p += 1;
            }
            3 => {
                if p >= d.len() {
                    return None;
                }
                let s = d[p];
                p += 1;
                if s < 10 || s > 14 {
                    return None;
                }
                if s == 11 {
                    let e = ev(EV_NOTESOFF, 0, 0);
                    evs.push(e);
                }
            }
            4 => {
                if p + 1 >= d.len() {
                    return None;
                }
                let num = d[p];
                let val = d[p + 1];
                p += 2;
                if num > 9 {
                    return None;
                }
                if num == 0 {
                    let e = ev(EV_PROG, val & 0x7f, 0);
                    evs.push(e);
                } else if num == 3 {
                    let e = ev(EV_VOL, val.min(127), 0);
                    evs.push(e);
                }
            }
            6 => {
                let e = ev(EV_END, 0, 0);
                evs.push(e);
                *last_vol = vols;
                return Some(evs);
            }
            _ => return None,
        }
        if desc & 0x80 != 0 {
            let mut delay: u64 = 0;
            loop {
                if p >= d.len() {
                    return None;
                }
                let b = d[p];
                p += 1;
                delay = delay.saturating_mul(128).saturating_add((b & 0x7f) as u64);
                if b & 0x80 == 0 {
                    break;
                }
            }
            t = t.saturating_add(delay);
        }
    }
}

fn rd32be(d: &[u8], i: usize) -> usize {
    if i + 3 < d.len() {
        ((d[i] as usize) << 24) | ((d[i + 1] as usize) << 16) | ((d[i + 2] as usize) << 8) | d[i + 3] as usize
    } else {
        0
    }
}

fn varlen(t: &[u8], q: &mut usize) -> Option<u64> {
    let mut v: u64 = 0;
    for _ in 0..4 {
        if *q >= t.len() {
            return None;
        }
        let b = t[*q];
        *q += 1;
        v = (v << 7) | (b & 0x7f) as u64;
        if b & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

// (tick, event with time unused, tempo for EV_TEMPO)
struct TrackEv {
    tick: u64,
    ev: Ev,
    tempo: u64,
}

fn parse_track(t: &[u8], out: &mut Vec<TrackEv>) -> u64 {
    let mut q = 0usize;
    let mut tick: u64 = 0;
    let mut running: u8 = 0;
    while q < t.len() {
        let delta = match varlen(t, &mut q) {
            Some(v) => v,
            None => break,
        };
        tick = tick.saturating_add(delta);
        if q >= t.len() {
            break;
        }
        let mut st = t[q];
        if st & 0x80 != 0 {
            q += 1;
            if st < 0xf0 {
                running = st;
            }
        } else {
            st = running;
            if st == 0 {
                break;
            }
        }
        if st < 0xf0 {
            let n = if st & 0xf0 == 0xc0 || st & 0xf0 == 0xd0 { 1 } else { 2 };
            if q + n > t.len() {
                break;
            }
            let d1 = t[q] & 0x7f;
            let d2 = if n == 2 { t[q + 1] & 0x7f } else { 0 };
            q += n;
            let mc = st & 15;
            let ch = if mc == 9 {
                15
            } else if mc == 15 {
                9
            } else {
                mc
            };
            let kind = match st & 0xf0 {
                0x80 => EV_OFF,
                0x90 => EV_ON,
                0xb0 => {
                    if d1 == 7 {
                        EV_VOL
                    } else if d1 == 123 {
                        EV_NOTESOFF
                    } else {
                        255
                    }
                }
                0xc0 => EV_PROG,
                0xe0 => EV_BEND,
                _ => 255,
            };
            if kind != 255 {
                let (a, b) = match kind {
                    EV_VOL => (d2, 0),
                    EV_BEND => (d2, 0),
                    _ => (d1, d2),
                };
                out.push(TrackEv { tick, ev: Ev { time: 0, kind, ch, a, b }, tempo: 0 });
            }
        } else if st == 0xf0 || st == 0xf7 {
            running = 0;
            let len = match varlen(t, &mut q) {
                Some(v) => v as usize,
                None => break,
            };
            q = q.saturating_add(len);
        } else if st == 0xff {
            if q >= t.len() {
                break;
            }
            let ty = t[q];
            q += 1;
            let len = match varlen(t, &mut q) {
                Some(v) => v as usize,
                None => break,
            };
            if ty == 0x2f {
                break;
            }
            if ty == 0x51 && len >= 3 && q + 3 <= t.len() {
                let tempo = ((t[q] as u64) << 16) | ((t[q + 1] as u64) << 8) | t[q + 2] as u64;
                out.push(TrackEv { tick, ev: Ev { time: 0, kind: EV_TEMPO, ch: 0, a: 0, b: 0 }, tempo });
            }
            q = q.saturating_add(len);
        } else {
            break;
        }
    }
    tick
}

fn parse_midi(d: &[u8]) -> Option<Vec<Ev>> {
    let hlen = rd32be(d, 4);
    let format = rd16be(d, 8);
    let ntrk = rd16be(d, 10);
    let div = rd16be(d, 12) as u64;
    if format > 1 || div == 0 || div & 0x8000 != 0 || hlen < 6 {
        return None;
    }
    let mut tracks: Vec<Vec<TrackEv>> = Vec::new();
    let mut end_tick: u64 = 0;
    let mut p = 8usize.saturating_add(hlen);
    for _ in 0..ntrk {
        if p.saturating_add(8) > d.len() {
            break;
        }
        let len = rd32be(d, p + 4);
        let start = p + 8;
        let stop = start.saturating_add(len).min(d.len());
        let is_trk = &d[p..p + 4] == b"MTrk";
        p = start.saturating_add(len);
        if !is_trk {
            continue;
        }
        let mut evs = Vec::new();
        let e = parse_track(&d[start..stop], &mut evs);
        end_tick = end_tick.max(e);
        tracks.push(evs);
    }
    if tracks.is_empty() {
        return None;
    }
    // merge the tracks in time order, earlier tracks first on ties
    let mut idx = vec![0usize; tracks.len()];
    let mut out = Vec::new();
    let mut tempo: u64 = 500000;
    let mut cur_tick: u64 = 0;
    let mut acc: u64 = 0; // microseconds * div
    let to_samples = |acc: u64| -> u64 { acc.saturating_mul(441) / (10000 * div) };
    loop {
        let mut best = usize::MAX;
        let mut best_tick = u64::MAX;
        for k in 0..tracks.len() {
            if idx[k] < tracks[k].len() && tracks[k][idx[k]].tick < best_tick {
                best_tick = tracks[k][idx[k]].tick;
                best = k;
            }
        }
        if best == usize::MAX {
            break;
        }
        let te = &tracks[best][idx[best]];
        idx[best] += 1;
        acc = acc.saturating_add((te.tick - cur_tick).saturating_mul(tempo));
        cur_tick = te.tick;
        if te.ev.kind == EV_TEMPO {
            tempo = te.tempo;
            continue;
        }
        let mut e = te.ev;
        e.time = to_samples(acc);
        out.push(e);
    }
    let et = end_tick.max(cur_tick);
    acc = acc.saturating_add((et - cur_tick).saturating_mul(tempo));
    out.push(Ev { time: to_samples(acc), kind: EV_END, ch: 0, a: 0, b: 0 });
    Some(out)
}

fn rd16be(d: &[u8], i: usize) -> usize {
    if i + 1 < d.len() {
        ((d[i] as usize) << 8) | d[i + 1] as usize
    } else {
        0
    }
}

// ---------------------------------------------------------------------------
// entry points
// ---------------------------------------------------------------------------

impl Game {
    fn music_sync_volume(&mut self) {
        let v = self.snd.music_volume.max(0).min(15) * 8;
        if v != self.mus.cur_vol {
            self.mus.set_music_volume(v);
        }
    }

    pub fn music_start(&mut self, name: &str, looping: bool) {
        let _ = looping; // the mixer follows self.snd.mus_looping
        if !self.mus.genmidi_tried {
            self.mus.genmidi_tried = true;
            let l = self.wad.check_num_for_name("GENMIDI");
            if l >= 0 {
                let d = self.wad.lump(l as usize);
                if d.len() >= GENMIDI_SIZE {
                    self.mus.genmidi = d.to_vec();
                }
            }
        }
        self.music_sync_volume();
        self.mus.stop_all();
        self.mus.playing = false;
        self.mus.restart_pending = false;
        self.mus.events = Vec::new();
        self.mus.was_paused = false;
        if self.mus.genmidi.is_empty() {
            return;
        }
        let mut lname = name.to_string();
        if name.eq_ignore_ascii_case("D_INTRO") && self.wad.check_num_for_name("D_INTROA") >= 0 {
            lname = "D_INTROA".to_string();
        }
        let l = self.wad.check_num_for_name(&lname);
        if l < 0 {
            return;
        }
        let data = self.wad.lump(l as usize).to_vec();
        let evs = if data.len() >= 4 && &data[0..4] == b"MThd" && data.len() < 98304 {
            parse_midi(&data)
        } else {
            parse_mus(&data, &mut self.mus.last_vol)
        };
        if let Some(e) = evs {
            self.mus.events = e;
            self.mus.ev_pos = 0;
            self.mus.pos = 0;
            self.mus.init_channels();
            self.mus.playing = true;
        }
    }

    /// Adds `n` stereo frames of music at 44100 Hz to `out`.
    pub fn mix_music(&mut self, out: &mut Vec<i32>, n: usize) {
        if self.mus.genmidi.is_empty() {
            return;
        }
        self.music_sync_volume();
        let paused = self.snd.mus_paused;
        if paused && !self.mus.was_paused {
            self.mus.pause_voices();
        }
        self.mus.was_paused = paused;
        let looping = self.snd.mus_looping;
        let silent = self.mus.cur_vol == 0;
        let m = &mut self.mus;
        for i in 0..n {
            if !paused {
                m.advance(looping);
            }
            let s = m.next_output();
            if !silent && 2 * i + 1 < out.len() {
                out[2 * i] += s;
                out[2 * i + 1] += s;
            }
        }
    }

    /// Self-check: renders `seconds` of a music lump to a 16-bit stereo WAV file.
    pub fn music_render_test(&mut self, lump: &str, seconds: u32, path: &str) {
        self.music_render_test_ex(lump, seconds, path, true, (0, 0));
    }

    /// As above; `pause` = (from, to) in seconds pauses the music in between.
    pub fn music_render_test_ex(&mut self, lump: &str, seconds: u32, path: &str, looping: bool, pause: (u32, u32)) {
        let name = if lump.len() > 2 && lump[..2].eq_ignore_ascii_case("D_") { lump.to_uppercase() } else { format!("D_{}", lump.to_uppercase()) };
        self.snd.mus_looping = looping;
        self.snd.mus_paused = false;
        self.music_start(&name, looping);
        let pause_from = pause.0 as usize * OUT_RATE as usize;
        let pause_to = pause.1 as usize * OUT_RATE as usize;
        let total = seconds as usize * OUT_RATE as usize;
        let mut pcm: Vec<u8> = Vec::with_capacity(total * 4);
        let mut done = 0;
        let mut clipped = 0usize;
        let mut peak = 0i32;
        while done < total {
            let n = (total - done).min(1050);
            self.snd.mus_paused = done >= pause_from && done < pause_to;
            let mut mix = vec![0i32; 2 * n];
            self.mix_music(&mut mix, n);
            for v in mix.iter() {
                let a = v.abs();
                if a > peak {
                    peak = a;
                }
                if a > 32767 {
                    clipped += 1;
                }
                let s = (*v).max(-32768).min(32767) as i16;
                pcm.extend_from_slice(&s.to_le_bytes());
            }
            done += n;
        }
        let mut w: Vec<u8> = Vec::new();
        let dlen = pcm.len() as u32;
        w.extend_from_slice(b"RIFF");
        w.extend_from_slice(&(36 + dlen).to_le_bytes());
        w.extend_from_slice(b"WAVEfmt ");
        w.extend_from_slice(&16u32.to_le_bytes());
        w.extend_from_slice(&1u16.to_le_bytes());
        w.extend_from_slice(&2u16.to_le_bytes());
        w.extend_from_slice(&OUT_RATE.to_le_bytes());
        w.extend_from_slice(&(OUT_RATE * 4).to_le_bytes());
        w.extend_from_slice(&4u16.to_le_bytes());
        w.extend_from_slice(&16u16.to_le_bytes());
        w.extend_from_slice(b"data");
        w.extend_from_slice(&dlen.to_le_bytes());
        w.extend_from_slice(&pcm);
        if std::fs::write(path, &w).is_err() {
            crate::fatal(&format!("Could not write {}", path));
        }
        println!(
            "music {}: {} events, playing={}, peak {}, clipped samples {}",
            name,
            self.mus.events.len(),
            self.mus.playing,
            peak,
            clipped
        );
    }

    /// `-musicwav LUMP,SECONDS,FILE[,v=VOLUME][,once][,p=FROM-TO]`: render and exit.
    pub fn music_wav_option(&mut self, arg: &str) {
        let parts: Vec<&str> = arg.split(',').collect();
        if parts.len() < 3 {
            crate::fatal("-musicwav needs LUMP,SECONDS,FILE[,v=VOLUME][,once][,p=FROM-TO]");
        }
        let secs = parts[1].parse::<u32>().unwrap_or(10).min(3600);
        let mut looping = true;
        let mut pause = (0u32, 0u32);
        for o in parts[3..].iter() {
            if *o == "once" {
                looping = false;
            } else if o.starts_with("v=") {
                self.snd.music_volume = o[2..].parse::<i32>().unwrap_or(8).max(0).min(15);
            } else if o.starts_with("p=") {
                let ab: Vec<u32> = o[2..].split('-').map(|x| x.parse::<u32>().unwrap_or(0)).collect();
                if ab.len() == 2 {
                    pause = (ab[0], ab[1]);
                }
            }
        }
        self.music_render_test_ex(parts[0], secs, parts[2], looping, pause);
        crate::quit_with("", 0);
    }
}
