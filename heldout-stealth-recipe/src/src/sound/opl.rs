//! FM synthesis with the GENMIDI lump (11 §8): a simple OPL2-like two-operator emulation (free, 00 §1.1) driven by the
//! voice allocation, pitch and loudness rules of 11 §8.2, plus the song sequencer.
use super::music::{MEv, Song};
use std::collections::VecDeque;
use std::sync::Arc;

/// Clock of the real chip, for converting frequency numbers to Hz.
const OPL_RATE: f64 = 49716.0;
const NUM_VOICES: usize = 9;
const PERC: usize = 9;

// ---------------------------------------------------------------- GENMIDI

#[derive(Clone, Copy, Debug, Default)]
pub struct OpDef { pub tremolo: u8, pub attack: u8, pub sustain: u8, pub waveform: u8, pub scale: u8, pub level: u8 }
#[derive(Clone, Copy, Debug, Default)]
pub struct VoiceDef { pub modulator: OpDef, pub feedback: u8, pub carrier: OpDef, pub base_note: i16 }
#[derive(Clone, Copy, Debug, Default)]
pub struct Instr { pub flags: u16, pub fine_tune: u8, pub fixed_note: u8, pub voices: [VoiceDef; 2] }

pub struct Genmidi { pub instrs: Vec<Instr> }

impl Genmidi {
    /// Parse the GENMIDI lump (11 §8.1). None if too short.
    pub fn parse(d: &[u8]) -> Option<Genmidi> {
        if d.len() < 8 + 175 * 36 { return None; }
        let op = |o: usize| OpDef { tremolo: d[o], attack: d[o + 1], sustain: d[o + 2], waveform: d[o + 3], scale: d[o + 4], level: d[o + 5] };
        let voice = |o: usize| VoiceDef {
            modulator: op(o), feedback: d[o + 6], carrier: op(o + 7),
            base_note: i16::from_le_bytes([d[o + 14], d[o + 15]]),
        };
        let instrs = (0..175).map(|i| {
            let o = 8 + i * 36;
            Instr { flags: u16::from_le_bytes([d[o], d[o + 1]]), fine_tune: d[o + 2], fixed_note: d[o + 3], voices: [voice(o + 4), voice(o + 20)] }
        }).collect();
        Some(Genmidi { instrs })
    }
}

/// Volume mapping table of 11 §8.2.
static VOLUME_MAP: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23,
    25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47, 49,
    50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72,
    73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84, 85, 86, 87, 88,
    89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101,
    101, 102, 103, 103, 104, 105, 105, 106, 107, 107, 108, 109, 109, 110, 110, 111,
    112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119, 119, 120,
    120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

/// Chip frequency number for a pitch index 284..=667 or below 284 (11 §8.2).
fn freq_number(index: i32) -> u16 {
    if index == 667 { return 876; }
    (306.8 * (index as f64 / 384.0).exp2()).round() as u16
}

/// Pitch index → (octave, frequency number) (11 §8.2).
pub fn pitch_to_block_fnum(mut index: i32) -> (u8, u16) {
    if index < 0 { index = 0; }
    if index < 284 { return (0, freq_number(index)); }
    let sub = (index - 284) % 384;
    let oct = ((index - 284) / 384).min(7);
    (oct as u8, freq_number(sub + 284))
}

// ---------------------------------------------------------------- operator emulation

const SINE_LEN: usize = 4096;
fn sine_table() -> Arc<Vec<f32>> {
    Arc::new((0..SINE_LEN).map(|i| (i as f64 * std::f64::consts::TAU / SINE_LEN as f64).sin() as f32).collect())
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage { Attack, Decay, Sustain, Release, Off }

const MULT: [f32; 16] = [0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 10.0, 12.0, 12.0, 15.0, 15.0];
const KSL_ROM: [i32; 16] = [0, 32, 40, 45, 48, 51, 53, 55, 56, 58, 59, 60, 61, 62, 63, 64];
const KSL_SHIFT: [u32; 4] = [8, 1, 2, 0];

#[derive(Clone, Copy, Debug)]
struct Op {
    // registers
    am: bool, vib: bool, egt: bool, ksr: bool, mult: f32,
    ar: u8, dr: u8, sl: u8, rr: u8, ws: u8, ksl: u8, tl: u8,
    // derived from frequency
    inc: f32,       // phase increment per output sample (cycles)
    ksl_db: f32,
    rate_a: f32, rate_d: f32, rate_r: f32, // per-sample envelope coefficients
    // state
    phase: f32, env: f32, stage: Stage, out: [f32; 2],
}

impl Op {
    fn new() -> Op {
        Op { am: false, vib: false, egt: false, ksr: false, mult: 1.0, ar: 0, dr: 0, sl: 0, rr: 0, ws: 0, ksl: 0, tl: 63,
             inc: 0.0, ksl_db: 0.0, rate_a: 0.0, rate_d: 0.0, rate_r: 0.0, phase: 0.0, env: 96.0, stage: Stage::Off, out: [0.0; 2] }
    }
    fn set(&mut self, d: &OpDef) {
        self.am = d.tremolo & 0x80 != 0;
        self.vib = d.tremolo & 0x40 != 0;
        self.egt = d.tremolo & 0x20 != 0;
        self.ksr = d.tremolo & 0x10 != 0;
        self.mult = MULT[(d.tremolo & 15) as usize];
        self.ar = d.attack >> 4;
        self.dr = d.attack & 15;
        self.sl = d.sustain >> 4;
        self.rr = d.sustain & 15;
        self.ws = d.waveform & 3;
        self.ksl = d.scale >> 6;
        self.tl = d.level & 63;
    }
    /// Recompute what depends on frequency and output rate.
    fn set_freq(&mut self, block: u8, fnum: u16, rate: f32) {
        let hz = fnum as f64 * OPL_RATE / (1u64 << (20 - block as u32)) as f64;
        self.inc = (hz * self.mult as f64 / rate as f64) as f32;
        let k = ((KSL_ROM[(fnum >> 6) as usize & 15] << 2) - ((8 - block as i32) << 5)).max(0);
        self.ksl_db = (k >> KSL_SHIFT[self.ksl as usize]) as f32 * 0.1875;
        let keycode = (block as i32) * 2 + ((fnum >> 9) & 1) as i32;
        let rof = if self.ksr { keycode } else { keycode >> 2 };
        let eff = |r: u8| -> i32 { if r == 0 { 0 } else { (4 * r as i32 + rof).min(63) } };
        // time in ms for the whole range, from the chip's tables (doubling every 4 steps)
        let time = |re: i32, base: f64| -> f64 { base * 4.0 / ((4 + (re & 3)) as f64 * ((re >> 2) as f64 - 1.0).exp2()) };
        let sr = rate as f64;
        let a = eff(self.ar);
        self.rate_a = if a == 0 { 0.0 } else if a >= 60 { 1.0 } else { (3.34 / (time(a, 2826.0) * sr / 1000.0)).min(1.0) as f32 };
        let dr = |r: u8| -> f32 {
            let e = eff(r);
            if e == 0 { 0.0 } else { (96.0 / (time(e.min(60), 39280.0) * sr / 1000.0)) as f32 }
        };
        self.rate_d = dr(self.dr);
        self.rate_r = dr(self.rr);
    }
    fn key_on(&mut self) {
        self.phase = 0.0;
        self.stage = Stage::Attack;
        if self.rate_a >= 1.0 { self.env = 0.0; self.stage = Stage::Decay; }
    }
    fn key_off(&mut self) { if self.stage != Stage::Off { self.stage = Stage::Release; } }
    #[inline]
    fn step_env(&mut self) {
        match self.stage {
            Stage::Attack => {
                self.env -= (self.env + 3.0) * self.rate_a;
                if self.env <= 0.05 { self.env = 0.0; self.stage = Stage::Decay; }
            }
            Stage::Decay => {
                let sl = if self.sl == 15 { 93.0 } else { self.sl as f32 * 3.0 };
                self.env += self.rate_d;
                if self.env >= sl { self.env = sl; self.stage = Stage::Sustain; }
            }
            Stage::Sustain => { if !self.egt { self.env += self.rate_r; } }
            Stage::Release => { self.env += self.rate_r; }
            Stage::Off => {}
        }
        if self.env >= 96.0 && self.stage != Stage::Attack {
            self.env = 96.0;
            if self.stage == Stage::Release || self.stage == Stage::Sustain { self.stage = Stage::Off; }
        }
    }
    #[inline]
    fn wave(&self, sine: &[f32], ph: f32) -> f32 {
        let f = ph - ph.floor();
        let s = sine[((f * SINE_LEN as f32) as usize) & (SINE_LEN - 1)];
        match self.ws {
            0 => s,
            1 => if f < 0.5 { s } else { 0.0 },
            2 => s.abs(),
            _ => if (f * 2.0).fract() < 0.5 { s.abs() } else { 0.0 },
        }
    }
    /// One output sample with phase offset `pm` (cycles).
    #[inline]
    fn sample(&mut self, sine: &[f32], pm: f32, am_db: f32, vib: f32) -> f32 {
        self.step_env();
        let att = self.env + self.tl as f32 * 0.75 + self.ksl_db + if self.am { am_db } else { 0.0 };
        let out = if att >= 96.0 { 0.0 } else { self.wave(sine, self.phase + pm) * (att * -0.166_096_4).exp2() };
        self.phase += self.inc * if self.vib { vib } else { 1.0 };
        if self.phase >= 1.0 { self.phase -= self.phase.floor(); }
        out
    }
}

// ---------------------------------------------------------------- voices and channels

#[derive(Clone, Copy, Debug)]
struct Voice {
    channel: usize,
    key: u8,
    note_vol: u8,
    instr: usize,
    second: bool,
    /// note after fixed-note / percussion substitution, before the voice's semitones
    note: i32,
    ops: [Op; 2],
    fb: u8,
    conn: bool,
    mod_level: u8, // instrument modulator level
    block: u8,
    fnum: u16,
}

#[derive(Clone, Copy, Debug)]
struct Channel { instr: u8, volume: u8, volume_base: u8, bend: i32 }

pub struct Synth {
    rate: f32,
    sine: Arc<Vec<f32>>,
    pub genmidi: Option<Arc<Genmidi>>,
    voices: [Voice; NUM_VOICES],
    /// in use, longest used first
    alloced: Vec<usize>,
    /// free, longest free first
    free: VecDeque<usize>,
    channels: [Channel; 16],
    cmp: [u8; 16],
    music_volume: u8,
    start_volume: u8,
    lfo_am: f32,
    lfo_vib: f32,
}

impl Synth {
    pub fn new(rate: u32) -> Synth {
        let v = Voice { channel: 0, key: 0, note_vol: 0, instr: 0, second: false, note: 0, ops: [Op::new(); 2], fb: 0, conn: false,
                        mod_level: 63, block: 0, fnum: 0 };
        let mut s = Synth {
            rate: rate as f32, sine: sine_table(), genmidi: None, voices: [v; NUM_VOICES], alloced: Vec::new(),
            free: (0..NUM_VOICES).collect(), channels: [Channel { instr: 0, volume: 100, volume_base: 100, bend: 0 }; 16],
            cmp: [0; 16], music_volume: 64, start_volume: 64, lfo_am: 0.0, lfo_vib: 0.0,
        };
        s.init_channels();
        s
    }
    pub fn set_rate(&mut self, rate: u32) {
        self.rate = rate as f32;
        for i in 0..NUM_VOICES { self.update_freq(i); }
    }

    /// Start of a track or repetition: instrument 0, volume 100, no bend (11 §8.2).
    pub fn init_channels(&mut self) {
        self.start_volume = self.music_volume;
        for c in self.channels.iter_mut() {
            c.instr = 0;
            c.volume_base = 100;
            c.volume = 100.min(self.music_volume);
            c.bend = 0;
        }
    }
    pub fn set_cmp(&mut self, cmp: [u8; 16]) { self.cmp = cmp; }

    pub fn set_music_volume(&mut self, v: u8) {
        self.music_volume = v;
        for ch in 0..16 {
            let base = if ch == PERC { v } else { self.channels[ch].volume_base };
            self.set_channel_volume(ch, base, false);
        }
    }
    fn set_channel_volume(&mut self, ch: usize, v: u8, clip_start: bool) {
        let c = &mut self.channels[ch];
        c.volume_base = v;
        let mut v = v.min(self.music_volume);
        if clip_start { v = v.min(self.start_volume); }
        c.volume = v;
        for i in 0..NUM_VOICES {
            if self.voices[i].channel == ch && self.alloced.contains(&i) { self.update_volume(i); }
        }
    }

    fn update_volume(&mut self, i: usize) {
        let v = &mut self.voices[i];
        let chv = self.channels[v.channel].volume.min(127) as i32;
        let midi_volume = 2 * (VOLUME_MAP[chv as usize] as i32 + 1);
        let full = (VOLUME_MAP[v.note_vol.min(127) as usize] as i32 * midi_volume) >> 9;
        let car = (63 - full).clamp(0, 63) as u8;
        v.ops[1].tl = car;
        if v.conn && v.mod_level != 63 { v.ops[0].tl = v.mod_level.max(car); } else { v.ops[0].tl = v.mod_level; }
    }

    fn update_freq(&mut self, i: usize) {
        let gm = match &self.genmidi { Some(g) => g.clone(), None => return };
        let v = &mut self.voices[i];
        let ins = &gm.instrs[v.instr];
        let vd = &ins.voices[v.second as usize];
        let mut note = v.note;
        if ins.flags & 1 == 0 { note += vd.base_note as i32; }
        while note < 0 { note += 12; }
        while note > 95 { note -= 12; }
        let mut idx = 64 + 32 * note + self.channels[v.channel].bend;
        if v.second { idx += (ins.fine_tune as i32 >> 1) - 64; }
        let (b, f) = pitch_to_block_fnum(idx);
        v.block = b;
        v.fnum = f;
        for o in v.ops.iter_mut() { o.set_freq(b, f, self.rate); }
    }

    fn voice_key_off(&mut self, i: usize) { for o in self.voices[i].ops.iter_mut() { o.key_off(); } }
    fn release_voice(&mut self, i: usize) {
        if let Some(p) = self.alloced.iter().position(|&x| x == i) { self.alloced.remove(p); self.free.push_back(i); }
    }

    fn key_on(&mut self, ch: usize, key: u8, vel: u8) {
        if vel == 0 { self.key_off(ch, key); return; }
        let gm = match &self.genmidi { Some(g) => g.clone(), None => return };
        let (instr_n, note) = if ch == PERC {
            if !(35..=81).contains(&key) { return; }
            (128 + key as usize - 35, 60)
        } else { (self.channels[ch].instr as usize, key as i32) };
        let ins = gm.instrs[instr_n];
        let note = if ins.flags & 1 != 0 { ins.fixed_note as i32 } else { note };
        if self.free.is_empty() { self.replace_existing(); }
        let nvoices = if ins.flags & 4 != 0 { 2 } else { 1 };
        for second in 0..nvoices {
            let Some(i) = self.free.pop_front() else { break };
            self.alloced.push(i);
            let vd = ins.voices[second];
            let v = &mut self.voices[i];
            v.channel = ch;
            v.key = key;
            v.note_vol = vel;
            v.instr = instr_n;
            v.second = second == 1;
            v.note = note;
            v.ops[0].set(&vd.modulator);
            v.ops[1].set(&vd.carrier);
            v.fb = (vd.feedback >> 1) & 7;
            v.conn = vd.feedback & 1 != 0;
            v.mod_level = vd.modulator.level & 63;
            v.ops[0].out = [0.0; 2];
            self.update_volume(i);
            self.update_freq(i);
            for o in self.voices[i].ops.iter_mut() { o.key_on(); }
        }
    }

    /// 11 §8.2 step 2: the voice that gives way.
    fn replace_existing(&mut self) {
        if self.alloced.is_empty() { return; }
        let mut result = self.alloced[0];
        for &i in &self.alloced {
            let v = &self.voices[i];
            if v.second || self.cmp[v.channel] >= self.cmp[self.voices[result].channel] { result = i; }
        }
        self.voice_key_off(result);
        self.release_voice(result);
    }

    fn key_off(&mut self, ch: usize, key: u8) {
        let list: Vec<usize> = self.alloced.iter().copied().filter(|&i| self.voices[i].channel == ch && self.voices[i].key == key).collect();
        for i in list { self.voice_key_off(i); self.release_voice(i); }
    }
    fn all_notes_off(&mut self, ch: usize) {
        let list: Vec<usize> = self.alloced.iter().copied().filter(|&i| self.voices[i].channel == ch).collect();
        for i in list { self.voice_key_off(i); self.release_voice(i); }
    }
    /// Stop everything (new track / stop): key off and free all voices.
    pub fn all_off(&mut self) {
        let list = self.alloced.clone();
        for i in list { self.voice_key_off(i); self.release_voice(i); }
    }
    /// Pause: melodic voices are silenced, percussion fades out (11 §8.2). Voices stay allocated.
    pub fn pause(&mut self) {
        for &i in &self.alloced {
            let v = &mut self.voices[i];
            if v.instr < 128 { for o in v.ops.iter_mut() { o.env = 96.0; o.stage = Stage::Off; } }
            else { for o in v.ops.iter_mut() { o.key_off(); } }
        }
    }

    fn bend(&mut self, ch: usize, val: u8) {
        self.channels[ch].bend = (val as i32 >> 1) - 64;
        let list: Vec<usize> = self.alloced.iter().copied().filter(|&i| self.voices[i].channel == ch).collect();
        self.alloced.retain(|i| !list.contains(i));
        for i in list { self.alloced.push(i); self.update_freq(i); }
    }

    pub fn event(&mut self, e: MEv) {
        match e {
            MEv::NoteOff { ch, note } => self.key_off(ch as usize, note),
            MEv::NoteOn { ch, note, vel } => self.key_on(ch as usize, note, vel),
            MEv::Bend { ch, val } => self.bend(ch as usize, val),
            MEv::Program { ch, prog } => self.channels[ch as usize].instr = prog,
            MEv::Ctrl { ch, num, val } => match num {
                7 => self.set_channel_volume(ch as usize, val, true),
                123 => self.all_notes_off(ch as usize),
                _ => {}
            },
            MEv::End => {}
        }
    }

    /// Add `out.len()` mono samples (full scale ±1.0) to `out`.
    pub fn render(&mut self, out: &mut [f32]) {
        let sine = self.sine.clone();
        let sine = &sine[..];
        let am_inc = 3.7 / self.rate;
        let vib_inc = 6.07 / self.rate;
        let (am0, vib0) = (self.lfo_am, self.lfo_vib);
        for v in self.voices.iter_mut() {
            if v.ops[0].stage == Stage::Off && v.ops[1].stage == Stage::Off { continue; }
            let (mut am_ph, mut vib_ph) = (am0, vib0);
            let fbs = if v.fb == 0 { 0.0 } else { ((v.fb as i32 - 6) as f32).exp2() };
            for s in out.iter_mut() {
                let am_db = 0.5 * (1.0 - (am_ph * std::f32::consts::TAU).cos());
                let vib = 1.0 + 0.004_05 * (vib_ph * std::f32::consts::TAU).sin(); // ±7 cents
                am_ph += am_inc; if am_ph >= 1.0 { am_ph -= 1.0; }
                vib_ph += vib_inc; if vib_ph >= 1.0 { vib_ph -= 1.0; }
                let fbm = (v.ops[0].out[0] + v.ops[0].out[1]) * 0.5 * fbs;
                let m = v.ops[0].sample(sine, fbm, am_db, vib);
                v.ops[0].out = [v.ops[0].out[1], m];
                let o = if v.conn { m + v.ops[1].sample(sine, 0.0, am_db, vib) } else { v.ops[1].sample(sine, m * 4.0, am_db, vib) };
                *s += o;
            }
        }
        let n = out.len() as f32;
        self.lfo_am = (am0 + am_inc * n).fract();
        self.lfo_vib = (vib0 + vib_inc * n).fract();
    }
}

// ---------------------------------------------------------------- sequencer

/// Plays a song through the synth, looping 5 ms after its end if asked.
pub struct MusicPlayer {
    pub synth: Synth,
    song: Option<Arc<Song>>,
    looping: bool,
    paused: bool,
    next: usize,
    /// samples since the start of the current pass
    pos: u64,
    /// when set, the pass ended and the next starts at this sample count
    restart_at: Option<u64>,
}

impl MusicPlayer {
    pub fn new(rate: u32) -> MusicPlayer {
        MusicPlayer { synth: Synth::new(rate), song: None, looping: false, paused: false, next: 0, pos: 0, restart_at: None }
    }
    pub fn play(&mut self, song: Arc<Song>, looping: bool) {
        self.synth.all_off();
        self.synth.set_cmp(song.cmp);
        self.synth.init_channels();
        self.song = Some(song);
        self.looping = looping;
        self.paused = false;
        self.next = 0;
        self.pos = 0;
        self.restart_at = None;
    }
    pub fn stop(&mut self) { self.synth.all_off(); self.song = None; self.paused = false; }
    pub fn pause(&mut self) { if self.song.is_some() && !self.paused { self.paused = true; self.synth.pause(); } }
    pub fn resume(&mut self) { self.paused = false; }
    pub fn is_playing(&self) -> bool { self.song.is_some() }

    /// Add `out.len()` mono samples.
    pub fn render(&mut self, out: &mut [f32]) {
        let rate = self.synth.rate as f64;
        let mut done = 0;
        while done < out.len() {
            let mut chunk = (out.len() - done).min(64);
            if !self.paused {
                if let Some(song) = self.song.clone() {
                    // events due now
                    loop {
                        if let Some(r) = self.restart_at {
                            if self.pos >= r { self.restart_at = None; self.pos = 0; self.next = 0; self.synth.init_channels(); } else { break; }
                        }
                        let Some(&(t, e)) = song.events.get(self.next) else { break };
                        let at = (t * rate) as u64;
                        if at > self.pos { chunk = chunk.min((at - self.pos) as usize); break; }
                        self.next += 1;
                        if e == MEv::End {
                            if self.looping { self.restart_at = Some(self.pos + (0.005 * rate) as u64); }
                            else { self.synth.all_off(); self.song = None; break; }
                        } else { self.synth.event(e); }
                    }
                    if let Some(r) = self.restart_at { if r > self.pos { chunk = chunk.min((r - self.pos) as usize); } }
                    self.pos += chunk as u64;
                }
            }
            self.synth.render(&mut out[done..done + chunk]);
            done += chunk;
        }
    }
}
