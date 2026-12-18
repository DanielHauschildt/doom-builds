//! FM synthesis with the GENMIDI lump (chapter 11 §8): instruments, voice allocation and
//! the clock that plays a score (§7) on the OPL chip.
use super::opl::{Opl, OPL_RATE};
use super::score::{Ev, Score};

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct OpData { pub tremolo: u8, pub attack: u8, pub sustain: u8, pub waveform: u8, pub scale: u8, pub level: u8 }

#[derive(Clone, Copy, Default, Debug)]
pub struct GmVoice { pub modulator: OpData, pub feedback: u8, pub carrier: OpData, pub offset: i16 }

#[derive(Clone, Copy, Default, Debug)]
pub struct Instrument { pub flags: u16, pub fine_tune: u8, pub fixed_note: u8, pub voices: [GmVoice; 2] }

pub const FLAG_FIXED: u16 = 1;
pub const FLAG_2VOICE: u16 = 4;
pub const NUM_INSTR: usize = 175;

/// §8.1. None if the lump is too short.
pub fn parse_genmidi(d: &[u8]) -> Option<Vec<Instrument>> {
    if d.len() < 8 + NUM_INSTR * 36 { return None; }
    let op = |b: &[u8]| OpData { tremolo: b[0], attack: b[1], sustain: b[2], waveform: b[3], scale: b[4] & 0xc0, level: b[5] & 0x3f };
    let voice = |b: &[u8]| GmVoice { modulator: op(&b[0..6]), feedback: b[6], carrier: op(&b[7..13]), offset: i16::from_le_bytes([b[14], b[15]]) };
    Some((0..NUM_INSTR).map(|i| {
        let b = &d[8 + i * 36..8 + i * 36 + 36];
        Instrument { flags: u16::from_le_bytes([b[0], b[1]]), fine_tune: b[2], fixed_note: b[3], voices: [voice(&b[4..20]), voice(&b[20..36])] }
    }).collect())
}

const VOLUME_MAP: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23,
    25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47, 49,
    50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72,
    73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84, 85, 86, 87, 88,
    89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101,
    101, 102, 103, 103, 104, 105, 105, 106, 107, 107, 108, 109, 109, 110, 110, 111,
    112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119, 119, 120,
    120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

/// §8.2 frequency number for a pitch index below 668.
fn fnum_for_index(i: i32) -> u32 {
    if i == 667 { return 876; }
    (306.8 * 2f64.powf(i as f64 / 384.0)).round() as u32
}

const MOD_OP: [u8; 9] = [0, 1, 2, 8, 9, 10, 16, 17, 18];

#[derive(Clone, Copy, Default)]
struct ChanState { instr: usize, volume: i32, volume_base: i32, bend: i32 }

#[derive(Clone, Copy, Default)]
struct Voice {
    chan: Option<usize>,
    prio: u8,
    key: u8,
    note: i32,
    instr: Option<usize>,
    instr_voice: usize,
    note_volume: i32,
    freq: u32,
}

pub struct Music {
    opl: Opl,
    instrs: Vec<Instrument>,
    voices: [Voice; 9],
    free: Vec<usize>,
    alloced: Vec<usize>,
    chans: [ChanState; 16],
    /// Current music volume (0..127) and that at the start of the track or repetition.
    cur_vol: i32,
    start_vol: i32,
    /// Last note volume per MIDI channel (§7.2/§7.3), kept across tracks.
    last_note_vol: [u8; 16],
    score: Option<Score>,
    /// Event times in chip samples.
    times: Vec<u64>,
    end_time: u64,
    pos: usize,
    clock: u64,
    looping: bool,
    paused: bool,
    playing: bool,
}

impl Music {
    pub fn new(instrs: Vec<Instrument>) -> Music {
        let mut m = Music {
            opl: Opl::new(), instrs, voices: [Voice::default(); 9], free: (0..9).collect(), alloced: Vec::new(),
            chans: [ChanState::default(); 16], cur_vol: 64, start_vol: 64, last_note_vol: [127; 16], score: None,
            times: Vec::new(), end_time: 0, pos: 0, clock: 0, looping: false, paused: false, playing: false,
        };
        m.init_registers();
        m
    }

    fn init_registers(&mut self) {
        for r in 0x40..=0x55 { self.opl.write(r, 0x3f); }
        for r in 0x60..=0xF5 { self.opl.write(r, 0); }
        for r in 0x01..0x40 { self.opl.write(r, 0); }
        self.opl.write(0x01, 0x20);
        self.opl.write(0x08, 0x40);
    }

    /// Starts a new track (None = silence).
    pub fn play(&mut self, score: Option<Score>, looping: bool) {
        while !self.alloced.is_empty() { self.release_voice(0); }
        self.paused = false;
        self.looping = looping;
        self.playing = score.is_some();
        self.times.clear();
        if let Some(s) = &score {
            self.times = s.events.iter().map(|e| (e.0 * OPL_RATE as f64).round() as u64).collect();
            self.end_time = (s.end * OPL_RATE as f64).round() as u64;
        }
        self.score = score;
        self.restart();
    }

    fn restart(&mut self) {
        self.pos = 0;
        self.clock = 0;
        self.start_vol = self.cur_vol;
        for c in 0..16 { self.init_channel(c); }
    }

    fn init_channel(&mut self, c: usize) {
        let ch = &mut self.chans[c];
        ch.instr = 0;
        ch.volume_base = 100;
        ch.volume = self.cur_vol.min(100);
        ch.bend = 0;
    }

    pub fn set_paused(&mut self, p: bool) {
        if p && !self.paused {
            for &v in self.alloced.clone().iter() {
                if self.voices[v].instr.is_some_and(|i| i < 128) { self.voice_key_off(v); }
            }
        }
        self.paused = p;
    }

    /// `vol` is 0..127 (setting × 8).
    pub fn set_volume(&mut self, vol: i32) {
        self.cur_vol = vol;
        for c in 0..16 {
            let v = if c == 9 { vol } else { self.chans[c].volume_base };
            self.set_channel_volume(c, v, false);
        }
    }

    // ---- voices ----

    fn set_voice_instrument(&mut self, v: usize, instr: usize, iv: usize) {
        let vo = &mut self.voices[v];
        if vo.instr == Some(instr) && vo.instr_voice == iv { return; }
        vo.instr = Some(instr);
        vo.instr_voice = iv;
        let d = self.instrs[instr].voices[iv];
        let modulating = d.feedback & 1 == 0;
        let m = MOD_OP[v];
        self.load_op(m + 3, &d.carrier, true);
        self.load_op(m, &d.modulator, !modulating);
        self.opl.write(0xC0 + v as u8, d.feedback);
    }

    fn load_op(&mut self, op: u8, d: &OpData, max_level: bool) {
        let level = d.scale | if max_level { 0x3f } else { d.level };
        self.opl.write(0x40 + op, level);
        self.opl.write(0x20 + op, d.tremolo);
        self.opl.write(0x60 + op, d.attack);
        self.opl.write(0x80 + op, d.sustain);
        self.opl.write(0xE0 + op, d.waveform);
    }

    fn set_voice_volume(&mut self, v: usize, volume: i32) {
        let vo = &mut self.voices[v];
        vo.note_volume = volume;
        let (Some(c), Some(instr)) = (vo.chan, vo.instr) else { return };
        let d = self.instrs[instr].voices[vo.instr_voice];
        let midi_volume = 2 * (VOLUME_MAP[self.chans[c].volume.clamp(0, 127) as usize] as i32 + 1);
        let full = (VOLUME_MAP[volume.clamp(0, 127) as usize] as i32 * midi_volume) >> 9;
        let car = (0x3f - full).clamp(0, 0x3f) as u8;
        let m = MOD_OP[v];
        self.opl.write(0x40 + m + 3, car | d.carrier.scale);
        if d.feedback & 1 != 0 && d.modulator.level != 0x3f {
            let mv = d.modulator.level.max(car);
            self.opl.write(0x40 + m, mv | d.modulator.scale);
        }
    }

    fn voice_freq(&self, v: usize) -> u32 {
        let vo = &self.voices[v];
        let ins = &self.instrs[vo.instr.unwrap_or(0)];
        let mut note = vo.note;
        if ins.flags & FLAG_FIXED == 0 { note += ins.voices[vo.instr_voice].offset as i32; }
        while note < 0 { note += 12; }
        while note > 95 { note -= 12; }
        let bend = vo.chan.map(|c| self.chans[c].bend).unwrap_or(0);
        let mut idx = 64 + 32 * note + bend;
        if vo.instr_voice != 0 { idx += ins.fine_tune as i32 / 2 - 64; }
        if idx < 0 { idx = 0; }
        if idx < 284 { return fnum_for_index(idx); }
        let sub = (idx - 284) % 384;
        let oct = ((idx - 284) / 384).min(7) as u32;
        fnum_for_index(sub + 284) | (oct << 10)
    }

    fn update_voice_freq(&mut self, v: usize) {
        let f = self.voice_freq(v);
        if self.voices[v].freq != f {
            self.opl.write(0xA0 + v as u8, (f & 0xff) as u8);
            self.opl.write(0xB0 + v as u8, ((f >> 8) as u8) | 0x20);
            self.voices[v].freq = f;
        }
    }

    fn voice_key_off(&mut self, v: usize) {
        self.opl.write(0xB0 + v as u8, (self.voices[v].freq >> 8) as u8);
    }

    fn release_voice(&mut self, i: usize) {
        let v = self.alloced.remove(i);
        self.voice_key_off(v);
        self.voices[v].chan = None;
        self.voices[v].note = 0;
        self.free.push(v);
    }

    fn voice_key_on(&mut self, c: usize, prio: u8, instr: usize, iv: usize, note: i32, key: u8, vol: i32) {
        if self.free.is_empty() { return; }
        let v = self.free.remove(0);
        self.alloced.push(v);
        let ins = self.instrs[instr];
        let vo = &mut self.voices[v];
        vo.chan = Some(c);
        vo.prio = prio;
        vo.key = key;
        vo.note = if ins.flags & FLAG_FIXED != 0 { ins.fixed_note as i32 } else { note };
        self.set_voice_instrument(v, instr, iv);
        self.set_voice_volume(v, vol);
        self.voices[v].freq = 0;
        self.update_voice_freq(v);
    }

    fn replace_existing_voice(&mut self) {
        let mut r = 0;
        for i in 0..self.alloced.len() {
            let a = &self.voices[self.alloced[i]];
            if a.instr_voice != 0 || a.prio >= self.voices[self.alloced[r]].prio { r = i; }
        }
        self.release_voice(r);
    }

    fn key_off_event(&mut self, c: usize, key: u8) {
        let mut i = 0;
        while i < self.alloced.len() {
            let vo = &self.voices[self.alloced[i]];
            if vo.chan == Some(c) && vo.key == key { self.release_voice(i); } else { i += 1; }
        }
    }

    fn all_notes_off(&mut self, c: usize) {
        let mut i = 0;
        while i < self.alloced.len() {
            if self.voices[self.alloced[i]].chan == Some(c) { self.release_voice(i); } else { i += 1; }
        }
    }

    fn key_on_event(&mut self, c: usize, key: u8, vol: i32) {
        if vol <= 0 { self.key_off_event(c, key); return; }
        let (instr, note) = if c == 9 {
            if !(35..=81).contains(&key) { return; }
            (128 + key as usize - 35, 60)
        } else { (self.chans[c].instr, key as i32) };
        let prio = self.score.as_ref().map(|s| s.prio[c]).unwrap_or(c as u8);
        if self.free.is_empty() { self.replace_existing_voice(); }
        self.voice_key_on(c, prio, instr, 0, note, key, vol);
        if self.instrs[instr].flags & FLAG_2VOICE != 0 { self.voice_key_on(c, prio, instr, 1, note, key, vol); }
    }

    fn set_channel_volume(&mut self, c: usize, vol: i32, clip_start: bool) {
        self.chans[c].volume_base = vol;
        let mut v = vol.min(self.cur_vol);
        if clip_start { v = v.min(self.start_vol); }
        self.chans[c].volume = v;
        for i in 0..self.alloced.len() {
            let a = self.alloced[i];
            if self.voices[a].chan == Some(c) { let nv = self.voices[a].note_volume; self.set_voice_volume(a, nv); }
        }
    }

    fn bend_event(&mut self, c: usize, value: u16) {
        self.chans[c].bend = (value >> 7) as i32 - 64;
        let mut upd = Vec::new();
        let mut rest = Vec::new();
        for i in 0..self.alloced.len() {
            let a = self.alloced[i];
            if self.voices[a].chan == Some(c) { self.update_voice_freq(a); upd.push(a); } else { rest.push(a); }
        }
        rest.extend(upd);
        self.alloced = rest;
    }

    fn dispatch(&mut self, e: Ev) {
        match e {
            Ev::NoteOff { ch, note } => self.key_off_event(ch as usize, note),
            Ev::NoteOn { ch, note, vol, mus } => {
                let v = match vol {
                    Some(v) => { if mus { self.last_note_vol[ch as usize] = v; } v }
                    None => self.last_note_vol[ch as usize],
                };
                self.key_on_event(ch as usize, note, v as i32);
            }
            Ev::Bend { ch, value } => self.bend_event(ch as usize, value),
            Ev::Program { ch, prog } => self.chans[ch as usize].instr = (prog & 0x7f) as usize,
            Ev::Controller { ch, num, val } => match num {
                7 => self.set_channel_volume(ch as usize, val as i32, true),
                123 => self.all_notes_off(ch as usize),
                _ => {}
            },
        }
    }

    /// One chip sample (at `OPL_RATE`), advancing the score clock unless paused.
    pub fn sample(&mut self) -> i32 {
        if self.playing && !self.paused {
            while self.pos < self.times.len() && self.times[self.pos] <= self.clock {
                let e = self.score.as_ref().unwrap().events[self.pos].1;
                self.dispatch(e);
                self.pos += 1;
            }
            if self.pos >= self.times.len() && self.clock >= self.end_time {
                if !self.looping { self.playing = false; }
                else if self.clock >= self.end_time + (OPL_RATE as u64 * 5 / 1000) { self.restart(); }
            }
            if self.playing { self.clock += 1; }
        }
        if self.opl.idle() { 0 } else { self.opl.sample() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn freq_table() {
        assert_eq!(fnum_for_index(0), 307);
        assert_eq!(fnum_for_index(667), 876);
        assert_eq!(fnum_for_index(666), (306.8f64 * 2f64.powf(666.0 / 384.0)).round() as u32);
    }
    #[test]
    fn genmidi_parse() {
        let mut d = vec![0u8; 8 + 175 * 36 + 175 * 32];
        let b = 8 + 3 * 36;
        d[b] = 5; d[b + 2] = 130; d[b + 3] = 40;
        d[b + 4..b + 10].copy_from_slice(&[0x21, 0xf2, 0x13, 1, 0x40, 0x22]);
        d[b + 10] = 0x0e;
        d[b + 18..b + 20].copy_from_slice(&(-12i16).to_le_bytes());
        let g = parse_genmidi(&d).unwrap();
        assert_eq!(g.len(), 175);
        let i = g[3];
        assert_eq!(i.flags, 5);
        assert_eq!(i.fine_tune, 130);
        assert_eq!(i.fixed_note, 40);
        assert_eq!(i.voices[0].modulator, OpData { tremolo: 0x21, attack: 0xf2, sustain: 0x13, waveform: 1, scale: 0x40, level: 0x22 });
        assert_eq!(i.voices[0].feedback, 0x0e);
        assert_eq!(i.voices[0].offset, -12);
        assert!(parse_genmidi(&d[..100]).is_none());
    }
    #[test]
    fn voice_stealing() {
        let mut ins = vec![Instrument::default(); 175];
        ins[1].flags = FLAG_2VOICE;
        let mut m = Music::new(ins);
        m.play(Some(Score { events: vec![], end: 10.0, prio: [0, 1, 2, 3, 4, 5, 6, 7, 8, 15, 10, 11, 12, 13, 14, 9] }), false);
        m.chans[2].instr = 1;
        for k in 0..8 { m.key_on_event(0, 40 + k, 100); }
        // two-voice instrument: one voice free -> only first voice
        m.key_on_event(2, 60, 100);
        assert_eq!(m.alloced.len(), 9);
        // no voice free: the last voice in use with channel >= ... is the one of channel 2
        m.key_on_event(1, 70, 100);
        assert!(m.alloced.iter().all(|&v| m.voices[v].chan != Some(2)));
        m.key_off_event(0, 40);
        assert_eq!(m.alloced.len(), 8);
    }
}
