//! Music: MUS and MIDI lumps (chapter 11 §7) played with the GENMIDI instruments on the FM chip (§8).
use std::sync::{Arc, Mutex};

use super::opl::Opl;

#[derive(Clone, Copy, Debug)]
pub enum Ev {
    NoteOff { ch: u8, key: u8 },
    NoteOn { ch: u8, key: u8, vel: u8 },
    /// Most significant 7 bits of the pitch wheel.
    Bend { ch: u8, msb: u8 },
    Ctrl { ch: u8, num: u8, val: u8 },
    Program { ch: u8, prog: u8 },
}

pub struct Song {
    /// Events in time order, times in microseconds.
    events: Vec<(f64, Ev)>,
    end_us: f64,
    /// MUS channel number of each MIDI channel, for comparing channels (§8.2).
    mus_num: [u8; 16],
}

/// Last note volume of each MIDI channel; kept from program start, across tracks (§7.2).
static VELOCITIES: Mutex<[u8; 16]> = Mutex::new([127; 16]);

fn varlen(d: &[u8], p: &mut usize) -> Option<u32> {
    let mut v: u32 = 0;
    loop {
        let b = *d.get(*p)?;
        *p += 1;
        v = (v << 7) | (b & 0x7f) as u32;
        if b & 0x80 == 0 { return Some(v); }
    }
}

impl Song {
    pub fn parse(d: &[u8]) -> Option<Song> {
        if d.len() >= 4 && &d[0..4] == b"MThd" && d.len() < 98304 { Song::parse_midi(d) } else { Song::parse_mus(d) }
    }

    fn parse_mus(d: &[u8]) -> Option<Song> {
        if d.len() < 16 { return None; }
        let start = u16::from_le_bytes([d[6], d[7]]) as usize;
        let mut p = start;
        let mut tick: u64 = 0;
        let mut map: [i32; 16] = [-1; 16];
        let mut next_free = 0u8;
        let mut events: Vec<(f64, Ev)> = Vec::new();
        let mut vels = VELOCITIES.lock().map(|v| *v).unwrap_or([127; 16]);
        let us = |t: u64| t as f64 * 1_000_000.0 / 140.0;
        loop {
            let b = *d.get(p)?;
            p += 1;
            let muschan = (b & 15) as usize;
            let t = us(tick);
            let ch: u8 = if muschan == 15 {
                9
            } else {
                if map[muschan] < 0 {
                    if next_free == 9 { next_free += 1; }
                    map[muschan] = next_free as i32;
                    next_free += 1;
                    events.push((t, Ev::Ctrl { ch: map[muschan] as u8, num: 123, val: 0 }));
                }
                map[muschan] as u8
            };
            let ty = (b >> 4) & 7;
            match ty {
                0 => { let k = *d.get(p)?; p += 1; events.push((t, Ev::NoteOff { ch, key: k & 0x7f })); }
                1 => {
                    let k = *d.get(p)?;
                    p += 1;
                    if k & 0x80 != 0 { let v = *d.get(p)?; p += 1; vels[ch as usize] = v & 0x7f; }
                    events.push((t, Ev::NoteOn { ch, key: k & 0x7f, vel: vels[ch as usize] }));
                }
                2 => { let v = *d.get(p)?; p += 1; events.push((t, Ev::Bend { ch, msb: v >> 1 })); }
                3 => {
                    let v = *d.get(p)?;
                    p += 1;
                    let num = match v { 10 => 120, 11 => 123, 12 => 126, 13 => 127, 14 => 121, _ => return None };
                    events.push((t, Ev::Ctrl { ch, num, val: 0 }));
                }
                4 => {
                    let n = *d.get(p)?;
                    let v = *d.get(p + 1)?;
                    p += 2;
                    const MAP: [u8; 10] = [0, 32, 1, 7, 10, 11, 91, 93, 64, 67];
                    if n > 9 { return None; }
                    if n == 0 { events.push((t, Ev::Program { ch, prog: v & 0x7f })); }
                    else { events.push((t, Ev::Ctrl { ch, num: MAP[n as usize], val: v.min(127) })); }
                }
                6 => break,
                _ => return None,
            }
            if b & 0x80 != 0 { tick += varlen(d, &mut p)? as u64; }
        }
        if let Ok(mut v) = VELOCITIES.lock() { *v = vels; }
        let mut mus_num = [0u8; 16];
        for (m, &c) in map.iter().enumerate() { if c >= 0 { mus_num[c as usize] = m as u8; } }
        mus_num[9] = 15;
        Some(Song { events, end_us: us(tick), mus_num })
    }

    fn parse_midi(d: &[u8]) -> Option<Song> {
        let be32 = |p: usize| -> Option<u32> { Some(u32::from_be_bytes(d.get(p..p + 4)?.try_into().ok()?)) };
        let be16 = |p: usize| -> Option<u16> { Some(u16::from_be_bytes(d.get(p..p + 2)?.try_into().ok()?)) };
        let hlen = be32(4)? as usize;
        let ntracks = be16(10)? as usize;
        let division = be16(12)?;
        // (tick, order, event or tempo)
        enum Raw { E(Ev), Tempo(u32), End }
        let mut raw: Vec<(u64, usize, Raw)> = Vec::new();
        let mut p = 8 + hlen;
        let mut order = 0usize;
        for _ in 0..ntracks {
            if d.get(p..p + 4)? != b"MTrk" { return None; }
            let len = be32(p + 4)? as usize;
            let tstart = p + 8;
            let tend = (tstart + len).min(d.len());
            let tr = &d[..tend];
            let mut q = tstart;
            let mut tick: u64 = 0;
            let mut status: u8 = 0;
            while q < tend {
                tick += varlen(tr, &mut q)? as u64;
                let mut b = *tr.get(q)?;
                if b & 0x80 != 0 { q += 1; if b < 0xf0 { status = b; } } else { b = status; }
                if b == 0 { return None; }
                let ch = b & 15;
                let mut add = |r: Raw| { raw.push((tick, order, r)); order += 1; };
                match b & 0xf0 {
                    0x80 => { let k = *tr.get(q)?; q += 2; add(Raw::E(Ev::NoteOff { ch, key: k & 0x7f })); }
                    0x90 => {
                        let k = *tr.get(q)?;
                        let v = *tr.get(q + 1)?;
                        q += 2;
                        add(Raw::E(if v == 0 { Ev::NoteOff { ch, key: k & 0x7f } } else { Ev::NoteOn { ch, key: k & 0x7f, vel: v & 0x7f } }));
                    }
                    0xa0 => q += 2,
                    0xb0 => { let n = *tr.get(q)?; let v = *tr.get(q + 1)?; q += 2; add(Raw::E(Ev::Ctrl { ch, num: n & 0x7f, val: v & 0x7f })); }
                    0xc0 => { let v = *tr.get(q)?; q += 1; add(Raw::E(Ev::Program { ch, prog: v & 0x7f })); }
                    0xd0 => q += 1,
                    0xe0 => { let v = *tr.get(q + 1)?; q += 2; add(Raw::E(Ev::Bend { ch, msb: v & 0x7f })); }
                    _ => {
                        if b == 0xff {
                            let ty = *tr.get(q)?;
                            q += 1;
                            let l = varlen(tr, &mut q)? as usize;
                            if ty == 0x51 && l >= 3 {
                                let t = tr.get(q..q + 3)?;
                                add(Raw::Tempo(((t[0] as u32) << 16) | ((t[1] as u32) << 8) | t[2] as u32));
                            }
                            q += l;
                            if ty == 0x2f { add(Raw::End); break; }
                        } else if b == 0xf0 || b == 0xf7 {
                            let l = varlen(tr, &mut q)? as usize;
                            q += l;
                        } else {
                            return None;
                        }
                    }
                }
            }
            p = tstart + len;
        }
        raw.sort_by_key(|r| (r.0, r.1));
        let smpte = division & 0x8000 != 0;
        let tpq = (division & 0x7fff).max(1) as f64;
        let mut us_per_tick = if smpte {
            let fps = (-((division >> 8) as i8) as f64).max(1.0);
            let tpf = ((division & 0xff) as f64).max(1.0);
            1_000_000.0 / (fps * tpf)
        } else { 500_000.0 / tpq };
        let mut last_tick = 0u64;
        let mut now = 0.0f64;
        let mut events = Vec::with_capacity(raw.len());
        for (tick, _, r) in raw {
            now += (tick - last_tick) as f64 * us_per_tick;
            last_tick = tick;
            match r {
                Raw::E(e) => events.push((now, e)),
                Raw::Tempo(t) => if !smpte { us_per_tick = t.max(1) as f64 / tpq; },
                Raw::End => {}
            }
        }
        let mut mus_num = [0u8; 16];
        for (i, m) in mus_num.iter_mut().enumerate() { *m = match i { 9 => 15, 15 => 9, _ => i as u8 }; }
        Some(Song { events, end_us: now, mus_num })
    }
}

// ---------------------------------------------------------------- GENMIDI

#[derive(Clone, Copy, Default)]
struct OpData { tremolo: u8, attack: u8, sustain: u8, waveform: u8, scale: u8, level: u8 }

#[derive(Clone, Copy, Default)]
struct VoiceData { modulator: OpData, feedback: u8, carrier: OpData, base_note_offset: i16 }

#[derive(Clone, Copy, Default)]
struct Instr { flags: u16, fine_tuning: u8, fixed_note: u8, voices: [VoiceData; 2] }

const FLAG_FIXED: u16 = 1;
const FLAG_2VOICE: u16 = 4;

fn parse_genmidi(d: &[u8]) -> Option<Vec<Instr>> {
    if d.len() < 8 + 175 * 36 { return None; }
    let op = |b: &[u8]| OpData { tremolo: b[0], attack: b[1], sustain: b[2], waveform: b[3], scale: b[4], level: b[5] };
    let voice = |b: &[u8]| VoiceData {
        modulator: op(&b[0..6]), feedback: b[6], carrier: op(&b[7..13]), base_note_offset: i16::from_le_bytes([b[14], b[15]]),
    };
    Some((0..175).map(|i| {
        let b = &d[8 + i * 36..8 + i * 36 + 36];
        Instr { flags: u16::from_le_bytes([b[0], b[1]]), fine_tuning: b[2], fixed_note: b[3], voices: [voice(&b[4..20]), voice(&b[20..36])] }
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

/// Frequency number and octave for a pitch index (§8.2).
fn freq_for_index(idx: i32) -> u32 {
    let idx = idx.max(0);
    let curve = |i: i32| -> u32 { if i == 667 { 876 } else { (306.8 * 2f64.powf(i as f64 / 384.0)).round() as u32 } };
    if idx < 284 { return curve(idx); }
    let sub = (idx - 284) % 384;
    let octave = ((idx - 284) / 384).min(7) as u32;
    curve(sub + 284) | (octave << 10)
}

const OP_OFFSETS: [(u16, u16); 9] = [(0x00, 0x03), (0x01, 0x04), (0x02, 0x05), (0x08, 0x0b), (0x09, 0x0c), (0x0a, 0x0d), (0x10, 0x13), (0x11, 0x14), (0x12, 0x15)];

#[derive(Clone, Copy, Default)]
struct ChanState { instr: usize, volume: i32, volume_base: i32, bend: i32 }

#[derive(Clone, Copy, Default)]
struct VoiceState {
    channel: Option<usize>,
    key: i32,
    note: i32,
    instr: Option<usize>,
    instr_voice: usize,
    freq: u32,
    note_volume: i32,
    car_volume: u8,
    mod_volume: u8,
}

pub struct Player {
    opl: Opl,
    rate: u32,
    instrs: Option<Vec<Instr>>,
    song: Option<Arc<Song>>,
    looping: bool,
    paused: bool,
    pos: usize,
    now_us: f64,
    restart_at: Option<f64>,
    channels: [ChanState; 16],
    voices: [VoiceState; 9],
    free: Vec<usize>,
    alloced: Vec<usize>,
    current_volume: i32,
    start_volume: i32,
}

impl Player {
    pub fn new(rate: u32, genmidi: Option<&[u8]>) -> Player {
        let mut p = Player {
            opl: Opl::new(rate),
            rate,
            instrs: genmidi.and_then(parse_genmidi),
            song: None,
            looping: false,
            paused: false,
            pos: 0,
            now_us: 0.0,
            restart_at: None,
            channels: [ChanState::default(); 16],
            voices: [VoiceState::default(); 9],
            free: (0..9).collect(),
            alloced: Vec::new(),
            current_volume: 64,
            start_volume: 64,
        };
        for r in 0x40..=0x55 { p.opl.write(r, 0x3f); }
        p.opl.write(0x01, 0x20);
        p.opl.write(0x08, 0x40);
        p.opl.write(0xbd, 0);
        p
    }

    pub fn set_rate(&mut self, rate: u32) { self.rate = rate; self.opl.set_rate(rate); }

    fn init_channels(&mut self) {
        for c in self.channels.iter_mut() {
            *c = ChanState { instr: 0, volume: self.current_volume.min(100), volume_base: 100, bend: 0 };
        }
    }

    pub fn start(&mut self, song: Option<Arc<Song>>, looping: bool) {
        // The old track ends.
        while !self.alloced.is_empty() { self.release_voice(0); }
        self.song = if self.instrs.is_some() { song } else { None };
        self.looping = looping;
        self.paused = false;
        self.pos = 0;
        self.now_us = 0.0;
        self.restart_at = None;
        self.start_volume = self.current_volume;
        self.init_channels();
    }

    pub fn pause(&mut self, paused: bool) {
        if paused && !self.paused {
            for v in 0..9 {
                if self.voices[v].channel.is_some() && self.voices[v].instr.map_or(false, |i| i < 128) { self.voice_key_off(v); }
            }
        }
        self.paused = paused;
    }

    pub fn set_volume(&mut self, v: i32) {
        self.current_volume = v;
        for c in 0..16 {
            if c == 9 { self.set_channel_volume(c, v, false); }
            else { let b = self.channels[c].volume_base; self.set_channel_volume(c, b, false); }
        }
    }

    fn set_channel_volume(&mut self, c: usize, volume: i32, clip_start: bool) {
        self.channels[c].volume_base = volume;
        let mut v = volume.min(self.current_volume);
        if clip_start { v = v.min(self.start_volume); }
        self.channels[c].volume = v;
        for i in 0..9 {
            if self.voices[i].channel == Some(c) { let nv = self.voices[i].note_volume; self.set_voice_volume(i, nv); }
        }
    }

    fn instr(&self, i: usize) -> Instr { self.instrs.as_ref().map(|v| v[i]).unwrap_or_default() }

    fn voice_key_off(&mut self, v: usize) {
        self.opl.write(0xb0 + v as u16, (self.voices[v].freq >> 8) as u8);
    }

    fn release_voice(&mut self, idx: usize) {
        let v = self.alloced.remove(idx);
        self.voice_key_off(v);
        self.voices[v].channel = None;
        self.voices[v].note = 0;
        self.free.push(v);
    }

    fn get_free_voice(&mut self) -> Option<usize> {
        if self.free.is_empty() { return None; }
        let v = self.free.remove(0);
        self.alloced.push(v);
        Some(v)
    }

    fn mus_num(&self, ch: Option<usize>) -> u8 {
        match (&self.song, ch) { (Some(s), Some(c)) => s.mus_num[c], _ => 0 }
    }

    fn replace_existing_voice(&mut self) {
        if self.alloced.is_empty() { return; }
        let mut result = 0;
        for i in 0..self.alloced.len() {
            let v = self.voices[self.alloced[i]];
            let r = self.voices[self.alloced[result]];
            if v.instr_voice != 0 || self.mus_num(v.channel) >= self.mus_num(r.channel) { result = i; }
        }
        self.release_voice(result);
    }

    fn set_voice_instrument(&mut self, v: usize, instr: usize, iv: usize) {
        if self.voices[v].instr == Some(instr) && self.voices[v].instr_voice == iv { return; }
        self.voices[v].instr = Some(instr);
        self.voices[v].instr_voice = iv;
        let data = self.instr(instr).voices[iv];
        let modulating = data.feedback & 1 == 0;
        let (op1, op2) = OP_OFFSETS[v];
        let load = |opl: &mut Opl, op: u16, d: &OpData, max_level: bool| -> u8 {
            let level = (d.scale & 0xc0) | if max_level { 0x3f } else { d.level & 0x3f };
            opl.write(0x40 + op, level);
            opl.write(0x20 + op, d.tremolo);
            opl.write(0x60 + op, d.attack);
            opl.write(0x80 + op, d.sustain);
            opl.write(0xe0 + op, d.waveform);
            level
        };
        self.voices[v].car_volume = load(&mut self.opl, op2, &data.carrier, true);
        self.voices[v].mod_volume = load(&mut self.opl, op1, &data.modulator, !modulating);
        self.opl.write(0xc0 + v as u16, data.feedback | 0x30);
    }

    fn set_voice_volume(&mut self, v: usize, volume: i32) {
        self.voices[v].note_volume = volume;
        let Some(ch) = self.voices[v].channel else { return; };
        let Some(instr) = self.voices[v].instr else { return; };
        let data = self.instr(instr).voices[self.voices[v].instr_voice];
        let midi_volume = 2 * (VOLUME_MAP[self.channels[ch].volume.clamp(0, 127) as usize] as i32 + 1);
        let full = (VOLUME_MAP[volume.clamp(0, 127) as usize] as i32 * midi_volume) >> 9;
        let car = (0x3f - full).clamp(0, 63) as u8;
        let (op1, op2) = OP_OFFSETS[v];
        if car != self.voices[v].car_volume & 0x3f {
            self.voices[v].car_volume = car | (self.voices[v].car_volume & 0xc0);
            self.opl.write(0x40 + op2, self.voices[v].car_volume);
            if data.feedback & 1 != 0 && data.modulator.level & 0x3f != 0x3f {
                let mut m = data.modulator.level & 0x3f;
                if m < car { m = car; }
                let m = m | (self.voices[v].mod_volume & 0xc0);
                if m != self.voices[v].mod_volume {
                    self.voices[v].mod_volume = m;
                    self.opl.write(0x40 + op1, m | (data.modulator.scale & 0xc0));
                }
            }
        }
    }

    fn frequency_for_voice(&self, v: usize) -> u32 {
        let vs = self.voices[v];
        let Some(instr) = vs.instr else { return 0; };
        let ins = self.instr(instr);
        let mut note = vs.note;
        if ins.flags & FLAG_FIXED == 0 { note += ins.voices[vs.instr_voice].base_note_offset as i32; }
        while note < 0 { note += 12; }
        while note > 95 { note -= 12; }
        let bend = vs.channel.map_or(0, |c| self.channels[c].bend);
        let mut idx = 64 + 32 * note + bend;
        if vs.instr_voice != 0 { idx += (ins.fine_tuning as i32 / 2) - 64; }
        freq_for_index(idx)
    }

    fn update_voice_frequency(&mut self, v: usize) {
        let f = self.frequency_for_voice(v);
        if self.voices[v].freq != f {
            self.opl.write(0xa0 + v as u16, (f & 0xff) as u8);
            self.opl.write(0xb0 + v as u16, ((f >> 8) as u8) | 0x20);
            self.voices[v].freq = f;
        }
    }

    fn voice_key_on(&mut self, ch: usize, instr: usize, iv: usize, note: i32, key: i32, volume: i32) {
        let Some(v) = self.get_free_voice() else { return; };
        self.voices[v].channel = Some(ch);
        self.voices[v].key = key;
        let ins = self.instr(instr);
        self.voices[v].note = if ins.flags & FLAG_FIXED != 0 { ins.fixed_note as i32 } else { note };
        self.set_voice_instrument(v, instr, iv);
        self.set_voice_volume(v, volume);
        self.voices[v].freq = 0;
        self.update_voice_frequency(v);
    }

    fn key_off_event(&mut self, ch: usize, key: i32) {
        let mut i = 0;
        while i < self.alloced.len() {
            let v = self.alloced[i];
            if self.voices[v].channel == Some(ch) && self.voices[v].key == key { self.release_voice(i); } else { i += 1; }
        }
    }

    fn key_on_event(&mut self, ch: usize, key: i32, vel: i32) {
        if vel <= 0 { self.key_off_event(ch, key); return; }
        let (instr, note) = if ch == 9 {
            if !(35..=81).contains(&key) { return; }
            (128 + (key - 35) as usize, 60)
        } else {
            (self.channels[ch].instr, key)
        };
        let double = self.instr(instr).flags & FLAG_2VOICE != 0;
        if self.free.is_empty() { self.replace_existing_voice(); }
        self.voice_key_on(ch, instr, 0, note, key, vel);
        if double && !self.free.is_empty() { self.voice_key_on(ch, instr, 1, note, key, vel); }
    }

    fn event(&mut self, e: Ev) {
        match e {
            Ev::NoteOff { ch, key } => self.key_off_event(ch as usize, key as i32),
            Ev::NoteOn { ch, key, vel } => self.key_on_event(ch as usize, key as i32, vel as i32),
            Ev::Program { ch, prog } => self.channels[ch as usize].instr = prog as usize & 127,
            Ev::Bend { ch, msb } => {
                let ch = ch as usize;
                self.channels[ch].bend = msb as i32 - 64;
                let mut not_updated = Vec::new();
                let mut updated = Vec::new();
                for &v in &self.alloced.clone() {
                    if self.voices[v].channel == Some(ch) { self.update_voice_frequency(v); updated.push(v); } else { not_updated.push(v); }
                }
                not_updated.extend(updated);
                self.alloced = not_updated;
            }
            Ev::Ctrl { ch, num, val } => match num {
                7 => self.set_channel_volume(ch as usize, val as i32, true),
                123 => {
                    let mut i = 0;
                    while i < self.alloced.len() {
                        if self.voices[self.alloced[i]].channel == Some(ch as usize) { self.release_voice(i); } else { i += 1; }
                    }
                }
                _ => {}
            },
        }
    }

    /// Adds the music to `acc` (stereo frames).
    pub fn render(&mut self, acc: &mut [i32]) {
        let frames = acc.len() / 2;
        let us_per_frame = 1_000_000.0 / self.rate as f64;
        let gain = if self.current_volume <= 0 { 0.0 } else { 10000.0 };
        let mut pos = 0;
        while pos < frames {
            let mut n = frames - pos;
            if let (Some(song), false) = (self.song.clone(), self.paused) {
                while self.pos < song.events.len() && song.events[self.pos].0 <= self.now_us {
                    let e = song.events[self.pos].1;
                    self.pos += 1;
                    self.event(e);
                }
                let mut next = None;
                if self.pos < song.events.len() {
                    next = Some(song.events[self.pos].0);
                } else if self.now_us >= song.end_us {
                    if !self.looping { self.song = None; }
                    else {
                        let at = *self.restart_at.get_or_insert(song.end_us + 5000.0);
                        if self.now_us >= at {
                            // A repetition starts.
                            self.pos = 0;
                            self.now_us = 0.0;
                            self.restart_at = None;
                            self.start_volume = self.current_volume;
                            self.init_channels();
                            continue;
                        }
                        next = Some(at);
                    }
                } else {
                    next = Some(song.end_us);
                }
                if let Some(t) = next {
                    let k = ((t - self.now_us) / us_per_frame).ceil().max(1.0) as usize;
                    n = n.min(k);
                }
                self.now_us += n as f64 * us_per_frame;
            }
            self.opl.render(&mut acc[2 * pos..2 * (pos + n)], gain);
            pos += n;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lump(wad: &[u8], name: &str) -> Option<Vec<u8>> {
        let n = u32::from_le_bytes(wad[4..8].try_into().unwrap()) as usize;
        let o = u32::from_le_bytes(wad[8..12].try_into().unwrap()) as usize;
        for i in 0..n {
            let e = &wad[o + 16 * i..o + 16 * i + 16];
            let nm: Vec<u8> = e[8..16].iter().cloned().take_while(|&c| c != 0).collect();
            if nm == name.as_bytes() {
                let p = u32::from_le_bytes(e[0..4].try_into().unwrap()) as usize;
                let s = u32::from_le_bytes(e[4..8].try_into().unwrap()) as usize;
                return Some(wad[p..p + s].to_vec());
            }
        }
        None
    }

    /// Renders a track into a WAV file (set NECRO_MUSIC_TEST=E1M1 etc.).
    #[test]
    fn render_track() {
        let Ok(name) = std::env::var("NECRO_MUSIC_TEST") else { return; };
        let wadpath = std::env::var("NECRO_MUSIC_WAD").unwrap_or_else(|_| format!("{}/spec/iwads/freedoom1.wad", std::env::var("HOME").unwrap()));
        let wad = std::fs::read(wadpath).unwrap();
        let gm = lump(&wad, "GENMIDI").unwrap();
        let song = Song::parse(&lump(&wad, &format!("D_{}", name)).unwrap()).expect("valid song");
        println!("{} events, {:.1} s", song.events.len(), song.end_us / 1e6);
        let mut p = Player::new(44100, Some(&gm));
        p.set_volume(64);
        p.start(Some(Arc::new(song)), true);
        let secs = 20;
        let mut acc = vec![0i32; 44100 * 2 * secs];
        for chunk in acc.chunks_mut(1024) { p.render(chunk); }
        let mut out = Vec::new();
        let len = (acc.len() * 2) as u32;
        out.extend_from_slice(b"RIFF"); out.extend_from_slice(&(36 + len).to_le_bytes()); out.extend_from_slice(b"WAVEfmt ");
        for v in [16u32] { out.extend_from_slice(&v.to_le_bytes()); }
        for v in [1u16, 2] { out.extend_from_slice(&v.to_le_bytes()); }
        for v in [44100u32, 44100 * 4] { out.extend_from_slice(&v.to_le_bytes()); }
        for v in [4u16, 16] { out.extend_from_slice(&v.to_le_bytes()); }
        out.extend_from_slice(b"data"); out.extend_from_slice(&len.to_le_bytes());
        for s in &acc { out.extend_from_slice(&(s.clamp(&-32768, &32767).clone() as i16).to_le_bytes()); }
        std::fs::write(format!("/tmp/sndtest/{}.wav", name), out).unwrap();
    }

    #[test]
    fn mus_parse() {
        let mut d = b"MUS\x1a".to_vec();
        for v in [0u16, 16, 1, 0, 0, 0] { d.extend_from_slice(&v.to_le_bytes()); }
        // play note 60 vol 100 on channel 3, wait 70; release; play note 62 (last volume) on 15; bend; end.
        d.extend_from_slice(&[0x93, 0x80 | 60, 100, 70, 0x03, 60, 0x1f, 62, 0x23, 200, 0x60]);
        let s = Song::parse(&d).expect("valid");
        assert!(matches!(s.events[0].1, Ev::Ctrl { ch: 0, num: 123, .. }));
        assert!(matches!(s.events[1].1, Ev::NoteOn { ch: 0, key: 60, vel: 100 }));
        assert!(matches!(s.events[3].1, Ev::NoteOn { ch: 9, key: 62, vel: 127 }));
        assert!(matches!(s.events[4].1, Ev::Bend { ch: 0, msb: 100 }));
        assert!((s.end_us - 500_000.0).abs() < 1.0);
        let mut bad = d.clone();
        bad[16] = 0x50;
        assert!(Song::parse(&bad[..]).is_none());
        assert!(Song::parse(&d[..d.len() - 1]).is_none());
    }

    #[test]
    fn freq_curve() {
        assert_eq!(freq_for_index(0), 307);
        assert_eq!(freq_for_index(284 + 383), 876 | (0 << 10));
    }
}
