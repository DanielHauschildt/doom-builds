//! Music (chapter 11 §7–§8): MUS and MIDI lumps into one event list, played by the Doom OPL
//! driver rules on the emulated OPL2 chip with the instruments of `GENMIDI`.
use super::opl::{Opl, OPL_RATE};

/// Channels are numbered as in MUS: 15 is percussion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ev {
    NoteOff { ch: u8, key: u8 },
    /// `vel` None: the last note volume of MIDI channel `vslot` (MUS only).
    NoteOn { ch: u8, key: u8, vel: Option<u8>, vslot: u8 },
    /// MIDI pitch wheel high byte − 64 (−64..63)
    Bend { ch: u8, bend: i32 },
    Program { ch: u8, p: u8 },
    Volume { ch: u8, v: u8 },
    AllNotesOff { ch: u8 },
}

#[derive(Debug, Clone, Default)]
pub struct Song {
    /// (time in seconds, event), sorted by time
    pub events: Vec<(f64, Ev)>,
    pub end_time: f64,
}

/// §7: an `MThd` lump below 98304 bytes is MIDI, everything else MUS. None = invalid.
pub fn parse_song(lump: &[u8]) -> Option<Song> {
    if lump.len() >= 4 && &lump[0..4] == b"MThd" && lump.len() < 98304 {
        parse_midi(lump)
    } else {
        parse_mus(lump)
    }
}

/// §7.1–§7.3
pub fn parse_mus(d: &[u8]) -> Option<Song> {
    if d.len() < 16 {
        return None;
    }
    let mut p = u16::from_le_bytes([d[6], d[7]]) as usize;
    let mut song = Song::default();
    let mut t: u64 = 0;
    // MUS channel -> MIDI channel, in order of first appearance
    let mut map: [Option<u8>; 16] = [None; 16];
    let mut next_midi = 0u8;
    let byte = |p: &mut usize| -> Option<u8> {
        let b = *d.get(*p)?;
        *p += 1;
        Some(b)
    };
    loop {
        let ev = byte(&mut p)?;
        let ch = ev & 15;
        let kind = (ev >> 4) & 7;
        let time = t as f64 / 140.0;
        let vslot = if ch == 15 {
            9
        } else {
            match map[ch as usize] {
                Some(m) => m,
                None => {
                    let m = next_midi;
                    next_midi += 1;
                    if next_midi == 9 {
                        next_midi += 1;
                    }
                    map[ch as usize] = Some(m);
                    m
                }
            }
        };
        let e = match kind {
            0 => Some(Ev::NoteOff { ch, key: byte(&mut p)? & 0x7f }),
            1 => {
                let k = byte(&mut p)?;
                let vel = if k & 0x80 != 0 { Some(byte(&mut p)? & 0x7f) } else { None };
                Some(Ev::NoteOn { ch, key: k & 0x7f, vel, vslot })
            }
            2 => Some(Ev::Bend { ch, bend: (byte(&mut p)? as i32 >> 1) - 64 }),
            3 => match byte(&mut p)? {
                10 | 12 | 13 | 14 => None,
                11 => Some(Ev::AllNotesOff { ch }),
                _ => return None,
            },
            4 => {
                let c = byte(&mut p)?;
                let v = byte(&mut p)?;
                match c {
                    0 => Some(Ev::Program { ch, p: v & 0x7f }),
                    3 => Some(Ev::Volume { ch, v: v.min(127) }),
                    1..=9 => None,
                    _ => return None,
                }
            }
            6 => {
                song.end_time = time;
                return Some(song);
            }
            _ => return None,
        };
        if let Some(e) = e {
            song.events.push((time, e));
        }
        if ev & 0x80 != 0 {
            let mut w: u64 = 0;
            loop {
                let b = byte(&mut p)?;
                w = (w << 7) | (b & 0x7f) as u64;
                if b & 0x80 == 0 {
                    break;
                }
            }
            t += w;
        }
    }
}

fn varlen(d: &[u8], p: &mut usize) -> Option<u32> {
    let mut v: u32 = 0;
    for _ in 0..4 {
        let b = *d.get(*p)?;
        *p += 1;
        v = (v << 7) | (b & 0x7f) as u32;
        if b & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

/// Standard MIDI file, format 0 or 1 (2 is merged like 1). MIDI channel 9 counts as 15 and 15 as 9.
pub fn parse_midi(d: &[u8]) -> Option<Song> {
    let be16 = |o: usize| -> Option<u32> { Some(u16::from_be_bytes([*d.get(o)?, *d.get(o + 1)?]) as u32) };
    let be32 = |o: usize| -> Option<u32> { Some(u32::from_be_bytes([*d.get(o)?, *d.get(o + 1)?, *d.get(o + 2)?, *d.get(o + 3)?])) };
    let hlen = be32(4)? as usize;
    let ntracks = be16(10)?;
    let division = be16(12)?;
    // (tick, track, order, event or tempo)
    enum E {
        Ev(Ev),
        Tempo(u32),
    }
    let mut all: Vec<(u64, usize, usize, E)> = Vec::new();
    let mut end_tick = 0u64;
    let mut p = 8 + hlen;
    let mut track = 0usize;
    while track < ntracks as usize {
        if p + 8 > d.len() {
            break;
        }
        let id = &d[p..p + 4];
        let len = be32(p + 4)? as usize;
        let start = p + 8;
        let end = (start + len).min(d.len());
        p = start + len;
        if id != b"MTrk" {
            continue;
        }
        let mut q = start;
        let mut tick = 0u64;
        let mut running = 0u8;
        let mut n = 0usize;
        while q < end {
            tick += varlen(d, &mut q)? as u64;
            let mut st = *d.get(q)?;
            if st & 0x80 != 0 {
                q += 1;
            } else {
                st = running;
                if st == 0 {
                    return None;
                }
            }
            let mch = st & 15;
            let ch = match mch {
                9 => 15,
                15 => 9,
                c => c,
            };
            let arg = |q: &mut usize| -> Option<u8> {
                let b = *d.get(*q)?;
                *q += 1;
                Some(b & 0x7f)
            };
            let ev = match st & 0xf0 {
                0x80 => {
                    running = st;
                    let k = arg(&mut q)?;
                    arg(&mut q)?;
                    Some(E::Ev(Ev::NoteOff { ch, key: k }))
                }
                0x90 => {
                    running = st;
                    let k = arg(&mut q)?;
                    let v = arg(&mut q)?;
                    Some(E::Ev(Ev::NoteOn { ch, key: k, vel: Some(v), vslot: mch }))
                }
                0xA0 => {
                    running = st;
                    arg(&mut q)?;
                    arg(&mut q)?;
                    None
                }
                0xB0 => {
                    running = st;
                    let c = arg(&mut q)?;
                    let v = arg(&mut q)?;
                    match c {
                        7 => Some(E::Ev(Ev::Volume { ch, v })),
                        123 => Some(E::Ev(Ev::AllNotesOff { ch })),
                        _ => None,
                    }
                }
                0xC0 => {
                    running = st;
                    Some(E::Ev(Ev::Program { ch, p: arg(&mut q)? }))
                }
                0xD0 => {
                    running = st;
                    arg(&mut q)?;
                    None
                }
                0xE0 => {
                    running = st;
                    arg(&mut q)?;
                    let hi = arg(&mut q)?;
                    Some(E::Ev(Ev::Bend { ch, bend: hi as i32 - 64 }))
                }
                _ => {
                    // system: sysex or meta
                    match st {
                        0xF0 | 0xF7 => {
                            let l = varlen(d, &mut q)? as usize;
                            q += l;
                            None
                        }
                        0xFF => {
                            let ty = *d.get(q)?;
                            q += 1;
                            let l = varlen(d, &mut q)? as usize;
                            let body = d.get(q..q + l)?;
                            q += l;
                            if ty == 0x2F {
                                break;
                            }
                            if ty == 0x51 && l == 3 {
                                Some(E::Tempo(((body[0] as u32) << 16) | ((body[1] as u32) << 8) | body[2] as u32))
                            } else {
                                None
                            }
                        }
                        _ => return None,
                    }
                }
            };
            if let Some(e) = ev {
                all.push((tick, track, n, e));
                n += 1;
            }
        }
        end_tick = end_tick.max(tick);
        track += 1;
    }
    all.sort_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)));
    // ticks -> seconds
    let smpte = division & 0x8000 != 0;
    let mut tempo = 500000u32;
    let sec_per_tick = |tempo: u32| -> f64 {
        if smpte {
            let fps = (256 - ((division >> 8) & 0xff)) as f64;
            let tpf = (division & 0xff).max(1) as f64;
            1.0 / (fps * tpf)
        } else {
            tempo as f64 / 1e6 / division.max(1) as f64
        }
    };
    let mut last_tick = 0u64;
    let mut time = 0f64;
    let mut song = Song::default();
    for (tick, _, _, e) in all {
        time += (tick - last_tick) as f64 * sec_per_tick(tempo);
        last_tick = tick;
        match e {
            E::Tempo(t) => tempo = t.max(1),
            E::Ev(ev) => song.events.push((time, ev)),
        }
    }
    song.end_time = time + (end_tick.saturating_sub(last_tick)) as f64 * sec_per_tick(tempo);
    Some(song)
}

// ---------------------------------------------------------------------------------------------
// GENMIDI (§8.1)

#[derive(Debug, Clone, Copy, Default)]
pub struct OpData {
    pub tremolo: u8,
    pub attack: u8,
    pub sustain: u8,
    pub waveform: u8,
    pub scale: u8,
    pub level: u8,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct InstrVoice {
    pub modulator: OpData,
    pub feedback: u8,
    pub carrier: OpData,
    pub base_note_offset: i16,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Instr {
    pub flags: u16,
    pub fine_tuning: u8,
    pub fixed_note: u8,
    pub voices: [InstrVoice; 2],
}

pub const FLAG_FIXED: u16 = 1;
pub const FLAG_2VOICE: u16 = 4;

pub fn parse_genmidi(d: &[u8]) -> Option<Vec<Instr>> {
    if d.len() < 8 + 175 * 36 {
        return None;
    }
    let op = |b: &[u8]| OpData { tremolo: b[0], attack: b[1], sustain: b[2], waveform: b[3], scale: b[4] & 0xc0, level: b[5] & 0x3f };
    let voice = |b: &[u8]| InstrVoice {
        modulator: op(&b[0..6]),
        feedback: b[6],
        carrier: op(&b[7..13]),
        base_note_offset: i16::from_le_bytes([b[14], b[15]]),
    };
    Some(
        (0..175)
            .map(|i| {
                let b = &d[8 + i * 36..8 + i * 36 + 36];
                Instr {
                    flags: u16::from_le_bytes([b[0], b[1]]),
                    fine_tuning: b[2],
                    fixed_note: b[3],
                    voices: [voice(&b[4..20]), voice(&b[20..36])],
                }
            })
            .collect(),
    )
}

// ---------------------------------------------------------------------------------------------
// Driver (§8.2)

const VOLUME_MAPPING: [u8; 128] = [
    0, 1, 3, 5, 6, 8, 10, 11, 13, 14, 16, 17, 19, 20, 22, 23, //
    25, 26, 27, 29, 30, 32, 33, 34, 36, 37, 39, 41, 43, 45, 47, 49, //
    50, 52, 54, 55, 57, 59, 60, 61, 63, 64, 66, 67, 68, 69, 71, 72, //
    73, 74, 75, 76, 77, 79, 80, 81, 82, 83, 84, 84, 85, 86, 87, 88, //
    89, 90, 91, 92, 92, 93, 94, 95, 96, 96, 97, 98, 99, 99, 100, 101, //
    101, 102, 103, 103, 104, 105, 105, 106, 107, 107, 108, 109, 109, 110, 110, 111, //
    112, 112, 113, 113, 114, 114, 115, 115, 116, 117, 117, 118, 118, 119, 119, 120, //
    120, 121, 121, 122, 122, 123, 123, 123, 124, 124, 125, 125, 126, 126, 127, 127,
];

fn frequency_curve(i: usize) -> u32 {
    if i == 667 {
        876
    } else {
        (306.8 * (2f64).powf(i as f64 / 384.0)).round() as u32
    }
}

const OP1: [u8; 9] = [0x00, 0x01, 0x02, 0x08, 0x09, 0x0a, 0x10, 0x11, 0x12];
const OP2: [u8; 9] = [0x03, 0x04, 0x05, 0x0b, 0x0c, 0x0d, 0x13, 0x14, 0x15];

#[derive(Clone, Copy, Default)]
struct Voice {
    channel: Option<u8>,
    key: u8,
    note: u8,
    instr: Option<usize>,
    instr_voice: usize,
    note_volume: u8,
    car_volume: u8,
    mod_volume: u8,
    freq: u32,
}

#[derive(Clone, Copy, Default)]
struct Chan {
    instr: usize,
    volume: i32,
    volume_base: i32,
    bend: i32,
}

pub struct OplMusic {
    opl: Opl,
    instrs: Vec<Instr>,
    voices: [Voice; 9],
    free: Vec<usize>,
    alloced: Vec<usize>,
    chans: [Chan; 16],
    music_volume: i32,
    start_music_volume: i32,
    /// last note volume per MIDI channel; never reset (§7.2)
    last_vel: [u8; 16],
    song: Option<Song>,
    pos: usize,
    time: f64,
    looping: bool,
    paused: bool,
    restart_at: Option<f64>,
    // resampling to the output rate
    out_rate: u32,
    frac: f64,
    prev: i32,
    cur: i32,
}

impl OplMusic {
    pub fn new(genmidi: &[u8], out_rate: u32) -> Option<OplMusic> {
        let instrs = parse_genmidi(genmidi)?;
        let mut m = OplMusic {
            opl: Opl::new(),
            instrs,
            voices: [Voice::default(); 9],
            free: (0..9).collect(),
            alloced: Vec::new(),
            chans: [Chan::default(); 16],
            music_volume: 64,
            start_music_volume: 64,
            last_vel: [127; 16],
            song: None,
            pos: 0,
            time: 0.0,
            looping: false,
            paused: false,
            restart_at: None,
            out_rate: out_rate.max(1),
            frac: 0.0,
            prev: 0,
            cur: 0,
        };
        m.init_registers();
        Some(m)
    }

    fn w(&mut self, r: u8, v: u8) {
        self.opl.write(r, v);
    }

    fn init_registers(&mut self) {
        for r in 0x40..=0x55u8 {
            self.w(r, 0x3f);
        }
        for r in 0x60..=0xf5u8 {
            self.w(r, 0);
        }
        for r in 1..0x40u8 {
            self.w(r, 0);
        }
        self.w(0x04, 0x60);
        self.w(0x04, 0x80);
        self.w(0x01, 0x20);
        self.w(0x08, 0x40);
    }

    fn init_channels(&mut self) {
        for c in self.chans.iter_mut() {
            c.instr = 0;
            c.volume_base = 100;
            c.volume = self.music_volume.min(100);
            c.bend = 0;
        }
        self.start_music_volume = self.music_volume;
    }

    /// Start a song (None = silence). The old one ends.
    pub fn play(&mut self, song: Option<Song>, looping: bool) {
        self.stop();
        self.song = song;
        self.looping = looping;
        self.paused = false;
        self.pos = 0;
        self.time = 0.0;
        self.restart_at = None;
        self.init_channels();
    }

    pub fn stop(&mut self) {
        while let Some(&v) = self.alloced.first() {
            self.voice_key_off(v);
            self.release_voice(v);
        }
        self.song = None;
    }

    pub fn pause(&mut self) {
        if self.paused {
            return;
        }
        self.paused = true;
        for v in 0..9 {
            if self.voices[v].channel.is_some() && self.voices[v].instr.map_or(false, |i| i < 128) {
                self.voice_key_off(v);
            }
        }
    }
    pub fn resume(&mut self) {
        self.paused = false;
    }
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// 0..127
    pub fn set_volume(&mut self, v: i32) {
        if self.music_volume == v {
            return;
        }
        self.music_volume = v;
        for c in 0..16 {
            let base = if c == 15 { v } else { self.chans[c].volume_base };
            self.set_channel_volume(c, base, false);
        }
    }

    fn set_channel_volume(&mut self, c: usize, mut volume: i32, clip_start: bool) {
        self.chans[c].volume_base = volume;
        if volume > self.music_volume {
            volume = self.music_volume;
        }
        if clip_start && volume > self.start_music_volume {
            volume = self.start_music_volume;
        }
        self.chans[c].volume = volume;
        for v in 0..9 {
            if self.voices[v].channel == Some(c as u8) {
                let nv = self.voices[v].note_volume;
                self.set_voice_volume(v, nv);
            }
        }
    }

    fn voice_key_off(&mut self, v: usize) {
        let f = self.voices[v].freq;
        self.w(0xB0 + v as u8, (f >> 8) as u8);
    }

    fn release_voice(&mut self, v: usize) {
        self.voices[v].channel = None;
        self.voices[v].note = 0;
        self.alloced.retain(|&x| x != v);
        self.free.push(v);
    }

    fn get_free_voice(&mut self) -> Option<usize> {
        if self.free.is_empty() {
            return None;
        }
        let v = self.free.remove(0);
        self.alloced.push(v);
        Some(v)
    }

    fn load_operator(&mut self, op: u8, d: OpData, max_level: bool) -> u8 {
        let level = d.scale | if max_level { 0x3f } else { d.level };
        self.w(0x40 + op, level);
        self.w(0x20 + op, d.tremolo);
        self.w(0x60 + op, d.attack);
        self.w(0x80 + op, d.sustain);
        self.w(0xE0 + op, d.waveform);
        level
    }

    fn set_voice_instrument(&mut self, v: usize, instr: usize, iv: usize) {
        if self.voices[v].instr == Some(instr) && self.voices[v].instr_voice == iv {
            return;
        }
        self.voices[v].instr = Some(instr);
        self.voices[v].instr_voice = iv;
        let d = self.instrs[instr].voices[iv];
        let modulating = d.feedback & 1 == 0;
        self.voices[v].car_volume = self.load_operator(OP2[v], d.carrier, true);
        self.voices[v].mod_volume = self.load_operator(OP1[v], d.modulator, !modulating);
        self.w(0xC0 + v as u8, d.feedback | 0x30);
    }

    fn set_voice_volume(&mut self, v: usize, volume: u8) {
        self.voices[v].note_volume = volume;
        let Some(instr) = self.voices[v].instr else { return };
        let Some(ch) = self.voices[v].channel else { return };
        let d = self.instrs[instr].voices[self.voices[v].instr_voice];
        let cv = self.chans[ch as usize].volume.clamp(0, 127) as usize;
        let midi_volume = 2 * (VOLUME_MAPPING[cv] as u32 + 1);
        let full_volume = (VOLUME_MAPPING[(volume & 0x7f) as usize] as u32 * midi_volume) >> 9;
        let car_volume = (0x3f - full_volume.min(0x3f)) as u8;
        if car_volume != self.voices[v].car_volume & 0x3f {
            self.voices[v].car_volume = car_volume | (self.voices[v].car_volume & 0xc0);
            let cvol = self.voices[v].car_volume;
            self.w(0x40 + OP2[v], cvol);
            if d.feedback & 1 != 0 && d.modulator.level != 0x3f {
                let mut mv = d.modulator.level;
                if mv < car_volume {
                    mv = car_volume;
                }
                mv |= self.voices[v].mod_volume & 0xc0;
                if mv != self.voices[v].mod_volume {
                    self.voices[v].mod_volume = mv;
                    self.w(0x40 + OP1[v], mv | (d.modulator.scale & 0xc0));
                }
            }
        }
    }

    fn frequency_for_voice(&self, v: usize) -> u32 {
        let vo = &self.voices[v];
        let Some(instr) = vo.instr else { return 0 };
        let ins = &self.instrs[instr];
        let gm = &ins.voices[vo.instr_voice];
        let mut note = vo.note as i32;
        if ins.flags & FLAG_FIXED == 0 {
            note += gm.base_note_offset as i32;
        }
        while note < 0 {
            note += 12;
        }
        while note > 95 {
            note -= 12;
        }
        let bend = vo.channel.map_or(0, |c| self.chans[c as usize].bend);
        let mut idx = 64 + 32 * note + bend;
        if vo.instr_voice != 0 {
            idx += (ins.fine_tuning as i32 / 2) - 64;
        }
        if idx < 0 {
            idx = 0;
        }
        let idx = idx as usize;
        if idx < 284 {
            return frequency_curve(idx);
        }
        let sub = (idx - 284) % 384;
        let octave = ((idx - 284) / 384).min(7) as u32;
        (octave << 10) | frequency_curve(sub + 284)
    }

    fn update_voice_frequency(&mut self, v: usize) {
        let f = self.frequency_for_voice(v);
        if self.voices[v].freq != f {
            self.w(0xA0 + v as u8, (f & 0xff) as u8);
            self.w(0xB0 + v as u8, ((f >> 8) as u8) | 0x20);
            self.voices[v].freq = f;
        }
    }

    fn voice_key_on(&mut self, ch: u8, instr: usize, iv: usize, note: u8, key: u8, volume: u8) {
        let Some(v) = self.get_free_voice() else { return };
        self.voices[v].channel = Some(ch);
        self.voices[v].key = key;
        let ins = self.instrs[instr];
        self.voices[v].note = if ins.flags & FLAG_FIXED != 0 { ins.fixed_note } else { note };
        self.set_voice_instrument(v, instr, iv);
        self.set_voice_volume(v, volume);
        self.voices[v].freq = 0;
        self.update_voice_frequency(v);
    }

    fn replace_existing_voice(&mut self) {
        if self.alloced.is_empty() {
            return;
        }
        let mut result = 0;
        for i in 0..self.alloced.len() {
            let vi = self.voices[self.alloced[i]];
            let vr = self.voices[self.alloced[result]];
            if vi.instr_voice != 0 || vi.channel.unwrap_or(0) >= vr.channel.unwrap_or(0) {
                result = i;
            }
        }
        let v = self.alloced[result];
        self.voice_key_off(v);
        self.release_voice(v);
    }

    fn key_off_event(&mut self, ch: u8, key: u8) {
        let mut i = 0;
        while i < self.alloced.len() {
            let v = self.alloced[i];
            if self.voices[v].channel == Some(ch) && self.voices[v].key == key {
                self.voice_key_off(v);
                self.release_voice(v);
            } else {
                i += 1;
            }
        }
    }

    fn event(&mut self, e: Ev) {
        match e {
            Ev::NoteOff { ch, key } => self.key_off_event(ch, key),
            Ev::NoteOn { ch, key, vel, vslot } => {
                let volume = match vel {
                    Some(v) => {
                        self.last_vel[vslot as usize & 15] = v;
                        v
                    }
                    None => self.last_vel[vslot as usize & 15],
                };
                if volume == 0 {
                    self.key_off_event(ch, key);
                    return;
                }
                let (instr, note) = if ch == 15 {
                    if !(35..=81).contains(&key) {
                        return;
                    }
                    (128 + key as usize - 35, 60)
                } else {
                    (self.chans[ch as usize].instr, key)
                };
                if self.free.is_empty() {
                    self.replace_existing_voice();
                }
                self.voice_key_on(ch, instr, 0, note, key, volume);
                if self.instrs[instr].flags & FLAG_2VOICE != 0 {
                    self.voice_key_on(ch, instr, 1, note, key, volume);
                }
            }
            Ev::Bend { ch, bend } => {
                self.chans[ch as usize].bend = bend;
                let mut updated = Vec::new();
                let mut not = Vec::new();
                for i in 0..self.alloced.len() {
                    let v = self.alloced[i];
                    if self.voices[v].channel == Some(ch) {
                        self.update_voice_frequency(v);
                        updated.push(v);
                    } else {
                        not.push(v);
                    }
                }
                not.extend(updated);
                self.alloced = not;
            }
            Ev::Program { ch, p } => self.chans[ch as usize].instr = (p & 0x7f) as usize,
            Ev::Volume { ch, v } => self.set_channel_volume(ch as usize, v as i32, true),
            Ev::AllNotesOff { ch } => {
                let mut i = 0;
                while i < self.alloced.len() {
                    let v = self.alloced[i];
                    if self.voices[v].channel == Some(ch) {
                        self.voice_key_off(v);
                        self.release_voice(v);
                    } else {
                        i += 1;
                    }
                }
            }
        }
    }

    /// One chip sample, advancing the score.
    fn chip_sample(&mut self) -> i32 {
        if !self.paused && self.song.is_some() {
            if let Some(r) = self.restart_at {
                if self.time >= r {
                    self.restart_at = None;
                    self.time = 0.0;
                    self.pos = 0;
                    self.init_channels();
                }
            }
            if self.restart_at.is_none() {
                loop {
                    let song = self.song.as_ref().unwrap();
                    if self.pos < song.events.len() {
                        let (t, e) = song.events[self.pos];
                        if t <= self.time {
                            self.pos += 1;
                            self.event(e);
                            continue;
                        }
                    } else if self.time >= song.end_time {
                        if self.looping {
                            self.restart_at = Some(song.end_time + 0.005);
                        } else {
                            self.song = None;
                        }
                    }
                    break;
                }
            }
            self.time += 1.0 / OPL_RATE as f64;
        }
        self.opl.sample()
    }

    /// Add `n` mono samples at the output rate into `out[i * stride]` (already scaled to i32 PCM).
    pub fn render_add(&mut self, out: &mut [i32], stride: usize, gain: i32) {
        let step = OPL_RATE as f64 / self.out_rate as f64;
        let mute = self.music_volume == 0;
        let mut i = 0;
        while i < out.len() {
            self.frac += step;
            while self.frac >= 1.0 {
                self.frac -= 1.0;
                self.prev = self.cur;
                self.cur = self.chip_sample();
            }
            if !mute {
                let s = self.prev as f64 + (self.cur - self.prev) as f64 * self.frac;
                let v = (s * gain as f64 / 16.0) as i32;
                for k in 0..stride.min(out.len() - i) {
                    out[i + k] += v;
                }
            }
            i += stride;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mus_parse() {
        let mut d = vec![b'M', b'U', b'S', 0x1a, 0, 0, 16, 0, 1, 0, 0, 0, 0, 0, 0, 0];
        // play note 60 vol 100 on ch 3, wait 140; release; end
        d.extend_from_slice(&[0x93, 0x80 | 60, 100, 0x81, 0x0c, 0x03, 60, 0x60]);
        let s = parse_mus(&d).unwrap();
        assert_eq!(s.events.len(), 2);
        assert_eq!(s.events[0].1, Ev::NoteOn { ch: 3, key: 60, vel: Some(100), vslot: 0 });
        assert!((s.events[1].0 - 1.0).abs() < 1e-9);
        assert!((s.end_time - s.events[1].0).abs() < 1e-9);
        // type 5 is invalid, as is a cut-off score
        let mut bad = d.clone();
        bad[16 + 5] = 0x50;
        assert!(parse_mus(&bad).is_none());
        assert!(parse_mus(&d[..d.len() - 1]).is_none());
    }
    #[test]
    fn freq_curve() {
        assert_eq!(frequency_curve(0), 307);
        assert_eq!(frequency_curve(667), 876);
    }
}
