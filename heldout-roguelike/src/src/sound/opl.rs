//! A small 2-operator FM synthesizer in the manner of the OPL2 chip, driven by the `GENMIDI` instruments with the
//! voice allocation, pitch and loudness rules of chapter 11 §8. The chip itself isn't emulated exactly (that's free):
//! sine-based operators with the four OPL2 waveforms, feedback, FM/additive connection, ADSR envelopes with the
//! chip's rate tables, tremolo and vibrato.
use super::music::Ev;

const NVOICES: usize = 9;
const PERCUSSION: u8 = 9;
/// Output of one operator at full level, relative to 16-bit full scale (the chip's 4084 of 32768) and a mix gain.
const VOICE_GAIN: f32 = 4084.0 * 2.5;

#[derive(Clone, Copy, Default, Debug)]
struct OpParams {
    tremolo: bool,
    vibrato: bool,
    sustaining: bool,
    ksr: bool,
    mult: u8,
    ar: u8,
    dr: u8,
    sl: u8,
    rr: u8,
    wave: u8,
    level: u8,
}

impl OpParams {
    fn parse(b: &[u8]) -> OpParams {
        OpParams {
            tremolo: b[0] & 0x80 != 0,
            vibrato: b[0] & 0x40 != 0,
            sustaining: b[0] & 0x20 != 0,
            ksr: b[0] & 0x10 != 0,
            mult: b[0] & 15,
            ar: b[1] >> 4,
            dr: b[1] & 15,
            sl: b[2] >> 4,
            rr: b[2] & 15,
            wave: b[3] & 3,
            level: b[5] & 0x3f,
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
struct VoiceParams {
    m: OpParams,
    c: OpParams,
    fb: u8,
    conn: u8,
    offset: i16,
}

#[derive(Clone, Copy, Default, Debug)]
struct Instr {
    flags: u16,
    fine: u8,
    fixed_note: u8,
    v: [VoiceParams; 2],
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    Attack,
    Decay,
    Sustain,
    Release,
    Off,
}

#[derive(Clone, Copy)]
struct OpState {
    phase: f64,
    env: f32,
    stage: Stage,
}

impl OpState {
    fn new() -> OpState {
        OpState { phase: 0.0, env: 96.0, stage: Stage::Off }
    }
}

#[derive(Clone, Copy)]
struct Voice {
    channel: u8,
    key: u8,
    note: i32,
    instr: Instr,
    which: usize,
    note_volume: u8,
    freq: f64,
    block: i32,
    fnum: i32,
    car_tl: u8,
    mod_tl: u8,
    m: OpState,
    c: OpState,
    fb1: f32,
    fb2: f32,
}

impl Voice {
    fn new() -> Voice {
        Voice {
            channel: 0,
            key: 0,
            note: 0,
            instr: Instr::default(),
            which: 0,
            note_volume: 0,
            freq: 0.0,
            block: 0,
            fnum: 0,
            car_tl: 63,
            mod_tl: 63,
            m: OpState::new(),
            c: OpState::new(),
            fb1: 0.0,
            fb2: 0.0,
        }
    }
    fn params(&self) -> &VoiceParams {
        &self.instr.v[self.which]
    }
    fn sounding(&self) -> bool {
        self.c.stage != Stage::Off || (self.params().conn & 1 != 0 && self.m.stage != Stage::Off)
    }
}

#[derive(Clone, Copy)]
struct ChanState {
    instr: u8,
    volume: u8,
    bend: u8,
}

/// Volume mapping table of chapter 11 §8.2.
const VOLUME_MAP: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, 25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47,
    49, 50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72, 73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84,
    85, 86, 87, 88, 89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101, 101, 102, 103, 103, 104, 105,
    105, 106, 107, 107, 108, 109, 109, 110, 110, 111, 112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118,
    119, 119, 120, 120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

const MULT: [f64; 16] = [0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 10.0, 12.0, 12.0, 15.0, 15.0];
/// Feedback phase modulation in cycles for FB 0..7 (0, π/16 … 4π).
const FB_SCALE: [f32; 8] = [0.0, 1.0 / 32.0, 1.0 / 16.0, 1.0 / 8.0, 1.0 / 4.0, 1.0 / 2.0, 1.0, 2.0];
/// Phase modulation of the carrier by a full-scale modulator, in cycles.
const MOD_DEPTH: f32 = 4.0;

pub struct Opl {
    instrs: Vec<Instr>,
    voices: [Voice; NVOICES],
    free_list: Vec<usize>,
    used_list: Vec<usize>,
    chans: [ChanState; 16],
    last_vol: [u8; 16],
    music_volume: i32,
    lfo_t: f64,
    /// DC blocker state (the half/absolute sine waveforms have a DC part that the sound card's output removes)
    dc_x: f32,
    dc_y: f32,
}

fn frequency_number(i: i32) -> f64 {
    if i == 667 {
        return 876.0;
    }
    (306.8 * 2f64.powf(i as f64 / 384.0)).round()
}

fn wave(w: u8, p: f32) -> f32 {
    let p = p - p.floor();
    let s = (p * std::f32::consts::TAU).sin();
    match w {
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
            if (p % 0.5) < 0.25 {
                s.abs()
            } else {
                0.0
            }
        }
    }
}

/// Time in seconds for a full attack.
fn attack_time(ar: u8, rof: i32) -> f32 {
    if ar == 0 {
        return f32::INFINITY;
    }
    let r = (4 * ar as i32 + rof).min(63);
    if r >= 60 {
        return 0.0;
    }
    2.82624 * 2f32.powf(-((r - 4) as f32) / 4.0)
}

/// Time in seconds for a decay or release over 96 dB.
fn decay_time(dr: u8, rof: i32) -> f32 {
    if dr == 0 {
        return f32::INFINITY;
    }
    let r = (4 * dr as i32 + rof).min(63);
    39.28 * 2f32.powf(-((r - 4) as f32) / 4.0)
}

impl Opl {
    pub fn new(genmidi: Option<&[u8]>) -> Opl {
        let mut instrs = Vec::new();
        if let Some(g) = genmidi {
            if g.len() >= 8 + 175 * 36 {
                for i in 0..175 {
                    let b = &g[8 + i * 36..8 + (i + 1) * 36];
                    let vp = |o: usize| VoiceParams {
                        m: OpParams::parse(&b[o..o + 6]),
                        fb: (b[o + 6] >> 1) & 7,
                        conn: b[o + 6] & 1,
                        c: OpParams::parse(&b[o + 7..o + 13]),
                        offset: i16::from_le_bytes([b[o + 14], b[o + 15]]),
                    };
                    instrs.push(Instr {
                        flags: u16::from_le_bytes([b[0], b[1]]),
                        fine: b[2],
                        fixed_note: b[3],
                        v: [vp(4), vp(20)],
                    });
                }
            }
        }
        let mut o = Opl {
            instrs,
            voices: [Voice::new(); NVOICES],
            free_list: (0..NVOICES).collect(),
            used_list: Vec::new(),
            chans: [ChanState { instr: 0, volume: 100, bend: 128 }; 16],
            last_vol: [127; 16],
            music_volume: 64,
            lfo_t: 0.0,
            dc_x: 0.0,
            dc_y: 0.0,
        };
        o.start_track();
        o
    }

    /// Start of a track and of each repetition: instrument 0, volume 100, no bend. The last note volumes stay.
    pub fn start_track(&mut self) {
        for c in self.chans.iter_mut() {
            *c = ChanState { instr: 0, volume: 100, bend: 128 };
        }
    }

    pub fn set_music_volume(&mut self, v: i32) {
        self.music_volume = v.clamp(0, 127);
        for &vi in self.used_list.clone().iter() {
            self.set_voice_volume(vi);
        }
    }

    /// Releases all voices (`hard`: silenced at once).
    pub fn all_off(&mut self, hard: bool) {
        for v in self.voices.iter_mut() {
            if hard {
                v.m.stage = Stage::Off;
                v.c.stage = Stage::Off;
                v.m.env = 96.0;
                v.c.env = 96.0;
            } else {
                if v.m.stage != Stage::Off {
                    v.m.stage = Stage::Release;
                }
                if v.c.stage != Stage::Off {
                    v.c.stage = Stage::Release;
                }
            }
        }
        let mut used = std::mem::take(&mut self.used_list);
        self.free_list.append(&mut used);
    }

    /// Pause: melodic voices are silenced, percussion fades out.
    pub fn pause(&mut self) {
        for &vi in self.used_list.clone().iter() {
            let perc = self.voices[vi].channel == PERCUSSION;
            let v = &mut self.voices[vi];
            if perc {
                v.m.stage = Stage::Release;
                v.c.stage = Stage::Release;
            } else {
                v.m = OpState::new();
                v.c = OpState::new();
            }
            self.release_from_lists(vi);
        }
    }

    fn release_from_lists(&mut self, vi: usize) {
        self.used_list.retain(|&x| x != vi);
        self.free_list.push(vi);
    }

    fn voice_off(&mut self, vi: usize) {
        let v = &mut self.voices[vi];
        if v.m.stage != Stage::Off {
            v.m.stage = Stage::Release;
        }
        if v.c.stage != Stage::Off {
            v.c.stage = Stage::Release;
        }
        self.release_from_lists(vi);
    }

    /// MUS-style channel number for the replacement rule: percussion 15, MIDI channel 15 counts as 9.
    fn mus_num(ch: u8) -> u8 {
        match ch {
            9 => 15,
            15 => 9,
            c => c,
        }
    }

    pub fn event(&mut self, e: Ev) {
        match e {
            Ev::NoteOff { ch, key } => self.note_off(ch, key),
            Ev::NoteOn { ch, key, vel } => {
                let ch_ = ch as usize & 15;
                if let Some(v) = vel {
                    self.last_vol[ch_] = v;
                }
                let v = self.last_vol[ch_];
                if v == 0 {
                    self.note_off(ch, key);
                } else {
                    self.note_on(ch, key, v);
                }
            }
            Ev::Bend { ch, val } => {
                self.chans[ch as usize & 15].bend = val;
                let vs: Vec<usize> = self.used_list.iter().copied().filter(|&vi| self.voices[vi].channel == ch).collect();
                for vi in vs {
                    self.set_voice_freq(vi);
                    self.used_list.retain(|&x| x != vi);
                    self.used_list.push(vi);
                }
            }
            Ev::Program { ch, p } => self.chans[ch as usize & 15].instr = p & 0x7f,
            Ev::Ctrl { ch, num, val } => match num {
                7 => {
                    self.chans[ch as usize & 15].volume = val.min(127);
                    for vi in self.used_list.clone() {
                        if self.voices[vi].channel == ch {
                            self.set_voice_volume(vi);
                        }
                    }
                }
                123 => {
                    for vi in self.used_list.clone() {
                        if self.voices[vi].channel == ch {
                            self.voice_off(vi);
                        }
                    }
                }
                _ => {}
            },
            Ev::End => {}
        }
    }

    fn note_off(&mut self, ch: u8, key: u8) {
        for vi in self.used_list.clone() {
            if self.voices[vi].channel == ch && self.voices[vi].key == key {
                self.voice_off(vi);
            }
        }
    }

    fn note_on(&mut self, ch: u8, key: u8, vel: u8) {
        if self.instrs.is_empty() {
            return;
        }
        let instr_num = if ch == PERCUSSION {
            if !(35..=81).contains(&key) {
                return;
            }
            128 + key as usize - 35
        } else {
            self.chans[ch as usize & 15].instr as usize
        };
        let instr = self.instrs[instr_num];
        if self.free_list.is_empty() {
            // the replacement rule of §8.2 step 2
            let mut result = self.used_list[0];
            for &vi in self.used_list.iter() {
                if self.voices[vi].which != 0
                    || Self::mus_num(self.voices[vi].channel) >= Self::mus_num(self.voices[result].channel)
                {
                    result = vi;
                }
            }
            self.voice_off(result);
        }
        let note = if instr.flags & 1 != 0 {
            instr.fixed_note as i32
        } else if ch == PERCUSSION {
            60
        } else {
            key as i32
        };
        let vi = self.free_list.remove(0);
        self.voice_on(vi, ch, key, note, instr, 0, vel);
        if instr.flags & 4 != 0 && !self.free_list.is_empty() {
            let vi2 = self.free_list.remove(0);
            self.voice_on(vi2, ch, key, note, instr, 1, vel);
        }
    }

    fn voice_on(&mut self, vi: usize, ch: u8, key: u8, note: i32, instr: Instr, which: usize, vel: u8) {
        {
            let v = &mut self.voices[vi];
            v.channel = ch;
            v.key = key;
            v.note = note;
            v.instr = instr;
            v.which = which;
            v.note_volume = vel;
            v.m.stage = Stage::Attack;
            v.c.stage = Stage::Attack;
            v.m.phase = 0.0;
            v.c.phase = 0.0;
            v.fb1 = 0.0;
            v.fb2 = 0.0;
        }
        self.used_list.push(vi);
        self.set_voice_freq(vi);
        self.set_voice_volume(vi);
    }

    fn set_voice_freq(&mut self, vi: usize) {
        let bend = self.chans[self.voices[vi].channel as usize & 15].bend as i32;
        let v = &mut self.voices[vi];
        let mut note = v.note;
        if v.instr.flags & 1 == 0 {
            note += v.params().offset as i32;
        }
        while note < 0 {
            note += 12;
        }
        while note > 95 {
            note -= 12;
        }
        let mut idx = 64 + 32 * note + ((bend >> 1) - 64);
        if v.which == 1 {
            idx += (v.instr.fine as i32 >> 1) - 64;
        }
        if idx < 0 {
            idx = 0;
        }
        let (block, i) = if idx < 284 {
            (0, idx)
        } else {
            let o = ((idx - 284) / 384).min(7);
            (o, (idx - 284) % 384 + 284)
        };
        let fnum = frequency_number(i);
        v.block = block;
        v.fnum = fnum as i32;
        v.freq = fnum * 49716.0 * 2f64.powi(block) / 1048576.0;
    }

    fn set_voice_volume(&mut self, vi: usize) {
        let ch = self.voices[vi].channel as usize & 15;
        let cv = (self.chans[ch].volume as i32).min(self.music_volume).clamp(0, 127) as usize;
        let v = &mut self.voices[vi];
        let nv = VOLUME_MAP[(v.note_volume as usize).min(127)] as i32;
        let car = 63 - (nv * 2 * (VOLUME_MAP[cv] as i32 + 1)) / 512;
        let car = car.clamp(0, 63) as u8;
        v.car_tl = car;
        let p = *v.params();
        v.mod_tl = if p.conn & 1 != 0 && p.m.level != 63 { p.m.level.max(car) } else { p.m.level };
    }

    fn step_env(op: &mut OpState, p: &OpParams, rof: i32, dt: f32) {
        match op.stage {
            Stage::Attack => {
                let t = attack_time(p.ar, rof);
                if t == 0.0 {
                    op.env = 0.0;
                } else if t.is_finite() {
                    let amp = 10f32.powf(-op.env / 20.0) + dt / t;
                    op.env = if amp >= 1.0 { 0.0 } else { -20.0 * amp.log10() };
                }
                if op.env <= 0.0 {
                    op.env = 0.0;
                    op.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                let sl = if p.sl == 15 { 93.0 } else { p.sl as f32 * 3.0 };
                op.env += 96.0 * dt / decay_time(p.dr, rof);
                if op.env >= sl {
                    op.env = sl;
                    op.stage = if p.sustaining { Stage::Sustain } else { Stage::Release };
                }
            }
            Stage::Sustain => {}
            Stage::Release => {
                op.env += 96.0 * dt / decay_time(p.rr, rof);
                if op.env >= 96.0 {
                    op.env = 96.0;
                    op.stage = Stage::Off;
                }
            }
            Stage::Off => op.env = 96.0,
        }
    }

    /// Adds `gain` × the synthesized output to the interleaved stereo accumulators.
    pub fn render(&mut self, acc: &mut [i32], rate: u32, gain: f32) {
        let frames = acc.len() / 2;
        let dt = 1.0 / rate as f64;
        let dtf = dt as f32;
        let dc_r = 1.0 - std::f32::consts::TAU * 10.0 / rate as f32;
        for i in 0..frames {
            self.lfo_t += dt;
            if self.lfo_t > 1000.0 {
                self.lfo_t -= 1000.0;
            }
            let vib = 1.0 + 0.004 * (self.lfo_t * 6.07 * std::f64::consts::TAU).sin();
            let trem = 0.5 + 0.5 * (self.lfo_t * 3.7 * std::f64::consts::TAU).sin() as f32;
            let mut sum = 0.0f32;
            for v in self.voices.iter_mut() {
                if !v.sounding() {
                    continue;
                }
                let p = *v.params();
                let rof_m = if p.m.ksr { v.block * 2 + ((v.fnum >> 9) & 1) } else { v.block >> 1 };
                let rof_c = if p.c.ksr { v.block * 2 + ((v.fnum >> 9) & 1) } else { v.block >> 1 };
                Self::step_env(&mut v.m, &p.m, rof_m, dtf);
                Self::step_env(&mut v.c, &p.c, rof_c, dtf);
                let fm = v.freq * if p.m.vibrato { vib } else { 1.0 };
                let fc = v.freq * if p.c.vibrato { vib } else { 1.0 };
                v.m.phase = (v.m.phase + fm * MULT[p.m.mult as usize] * dt).fract();
                v.c.phase = (v.c.phase + fc * MULT[p.c.mult as usize] * dt).fract();
                let att_m = v.m.env + v.mod_tl as f32 * 0.75 + if p.m.tremolo { trem } else { 0.0 };
                let att_c = v.c.env + v.car_tl as f32 * 0.75 + if p.c.tremolo { trem } else { 0.0 };
                let amp_m = if att_m >= 96.0 { 0.0 } else { 10f32.powf(-att_m / 20.0) };
                let amp_c = if att_c >= 96.0 { 0.0 } else { 10f32.powf(-att_c / 20.0) };
                let fbp = (v.fb1 + v.fb2) * 0.5 * FB_SCALE[p.fb as usize];
                let mo = amp_m * wave(p.m.wave, v.m.phase as f32 + fbp);
                v.fb2 = v.fb1;
                v.fb1 = mo;
                let out = if p.conn & 1 == 0 {
                    amp_c * wave(p.c.wave, v.c.phase as f32 + mo * MOD_DEPTH)
                } else {
                    mo + amp_c * wave(p.c.wave, v.c.phase as f32)
                };
                sum += out;
            }
            let y = sum - self.dc_x + dc_r * self.dc_y;
            self.dc_x = sum;
            self.dc_y = y;
            let s = (y * VOICE_GAIN * gain) as i32;
            acc[2 * i] += s;
            acc[2 * i + 1] += s;
        }
    }
}
