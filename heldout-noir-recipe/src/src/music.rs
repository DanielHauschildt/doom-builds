// MUS music (chapter 11 §7), played by a small software synthesizer (any synthesizer is an acceptable substitute, §8).

#[derive(Clone, Copy, Default)]
struct ChanState {
    instrument: u8,
    volume: u8,
    bend: i32,
}

#[derive(Clone)]
struct SVoice {
    chan: usize,
    note: u8,
    vel: f32,
    phase: f32,
    freq: f32,
    env: f32,
    releasing: bool,
    perc: bool,
    noise: u32,
    age: u32,
}

pub struct MusicPlayer {
    score: Vec<u8>,
    pos: usize,
    looping: bool,
    wait: f64,
    chans: [ChanState; 16],
    last_vol: [u8; 16],
    voices: Vec<SVoice>,
    finished: bool,
}

/// checks the whole score; false if invalid (§7.2)
fn validate(score: &[u8]) -> bool {
    let mut p = 0;
    loop {
        if p >= score.len() {
            return false;
        }
        let ev = score[p];
        p += 1;
        let t = (ev >> 4) & 7;
        match t {
            0 => p += 1,
            1 => {
                if p >= score.len() {
                    return false;
                }
                if score[p] & 0x80 != 0 {
                    p += 1;
                }
                p += 1;
            }
            2 => p += 1,
            3 => {
                if p >= score.len() || !(10..=14).contains(&score[p]) {
                    return false;
                }
                p += 1;
            }
            4 => {
                if p >= score.len() || score[p] > 9 {
                    return false;
                }
                p += 2;
            }
            6 => return true,
            _ => return false,
        }
        if ev & 0x80 != 0 {
            loop {
                if p >= score.len() {
                    return false;
                }
                let b = score[p];
                p += 1;
                if b & 0x80 == 0 {
                    break;
                }
            }
        }
    }
}

impl MusicPlayer {
    pub fn new(lump: &[u8], looping: bool, previous: Option<MusicPlayer>) -> Option<MusicPlayer> {
        if lump.len() < 16 || &lump[0..4] == b"MThd" {
            return None;
        }
        let off = u16::from_le_bytes([lump[6], lump[7]]) as usize;
        if off >= lump.len() {
            return None;
        }
        let score = lump[off..].to_vec();
        if !validate(&score) {
            return None;
        }
        // the last note volume carries over from the track before
        let last_vol = previous.map(|p| p.last_vol).unwrap_or([127; 16]);
        let mut m = MusicPlayer {
            score,
            pos: 0,
            looping,
            wait: 0.0,
            chans: [ChanState { instrument: 0, volume: 100, bend: 128 }; 16],
            last_vol,
            voices: Vec::new(),
            finished: false,
        };
        m.reset_channels();
        Some(m)
    }

    fn reset_channels(&mut self) {
        for c in self.chans.iter_mut() {
            *c = ChanState { instrument: 0, volume: 100, bend: 128 };
        }
    }

    fn note_freq(note: u8, bend: i32) -> f32 {
        let n = note as f32 + (bend - 128) as f32 / 64.0;
        440.0 * 2f32.powf((n - 69.0) / 12.0)
    }

    fn step_events(&mut self) {
        loop {
            if self.pos >= self.score.len() {
                self.finished = true;
                return;
            }
            let ev = self.score[self.pos];
            self.pos += 1;
            let ch = (ev & 15) as usize;
            let get = |s: &mut Self| -> u8 {
                let b = if s.pos < s.score.len() { s.score[s.pos] } else { 0 };
                s.pos += 1;
                b
            };
            match (ev >> 4) & 7 {
                0 => {
                    let note = get(self) & 127;
                    for v in self.voices.iter_mut() {
                        if v.chan == ch && v.note == note && !v.releasing {
                            v.releasing = true;
                        }
                    }
                }
                1 => {
                    let b = get(self);
                    let note = b & 127;
                    if b & 0x80 != 0 {
                        self.last_vol[ch] = get(self) & 127;
                    }
                    let vel = self.last_vol[ch];
                    if vel == 0 {
                        for v in self.voices.iter_mut() {
                            if v.chan == ch && v.note == note {
                                v.releasing = true;
                            }
                        }
                    } else {
                        let perc = ch == 15;
                        if perc && !(35..=81).contains(&note) {
                        } else {
                            if self.voices.len() >= 24 {
                                self.voices.remove(0);
                            }
                            let freq = if perc { 60.0 + (note as f32 - 35.0) * 20.0 } else { Self::note_freq(note, self.chans[ch].bend) };
                            self.voices.push(SVoice {
                                chan: ch,
                                note,
                                vel: vel as f32 / 127.0,
                                phase: 0.0,
                                freq,
                                env: 1.0,
                                releasing: false,
                                perc,
                                noise: 0x1234567 ^ (note as u32 * 7919),
                                age: 0,
                            });
                        }
                    }
                }
                2 => {
                    let b = get(self) as i32;
                    self.chans[ch].bend = b;
                    for v in self.voices.iter_mut() {
                        if v.chan == ch && !v.perc {
                            v.freq = Self::note_freq(v.note, b);
                        }
                    }
                }
                3 => {
                    let s = get(self);
                    if s == 10 || s == 11 {
                        for v in self.voices.iter_mut() {
                            if v.chan == ch {
                                v.releasing = true;
                            }
                        }
                    }
                }
                4 => {
                    let n = get(self);
                    let val = get(self);
                    match n {
                        0 => self.chans[ch].instrument = val & 127,
                        3 => self.chans[ch].volume = val.min(127),
                        _ => {}
                    }
                }
                6 => {
                    if self.looping {
                        self.pos = 0;
                        self.reset_channels();
                        self.wait = 0.005 * 140.0;
                    } else {
                        self.finished = true;
                    }
                    return;
                }
                _ => {
                    self.finished = true;
                    return;
                }
            }
            if ev & 0x80 != 0 {
                let mut t: u32 = 0;
                loop {
                    let b = get(self);
                    t = t.wrapping_mul(128).wrapping_add((b & 127) as u32);
                    if b & 0x80 == 0 {
                        break;
                    }
                }
                self.wait += t as f64;
                if self.wait > 0.0 {
                    return;
                }
            }
        }
    }

    /// adds music into an interleaved stereo float buffer
    pub fn render(&mut self, buf: &mut [f32], rate: u32, music_volume: i32) {
        let rate = rate.max(1) as f32;
        let ticks_per_sample = 140.0 / rate as f64;
        let mv = music_volume.clamp(0, 127) as f32 / 127.0 * 0.25;
        let frames = buf.len() / 2;
        for f in 0..frames {
            if !self.finished {
                while self.wait <= 0.0 && !self.finished {
                    self.step_events();
                }
                self.wait -= ticks_per_sample;
            }
            let mut s = 0.0f32;
            for v in self.voices.iter_mut() {
                let cv = self.chans[v.chan].volume as f32 / 127.0;
                let out;
                if v.perc {
                    v.noise ^= v.noise << 13;
                    v.noise ^= v.noise >> 17;
                    v.noise ^= v.noise << 5;
                    let n = (v.noise as f32 / u32::MAX as f32) * 2.0 - 1.0;
                    v.phase = (v.phase + v.freq / rate).fract();
                    let tone = (v.phase * std::f32::consts::TAU).sin();
                    out = if v.note < 40 { tone * 0.8 + n * 0.2 } else { n * 0.6 + tone * 0.2 };
                    v.env *= 1.0 - 12.0 / rate;
                } else {
                    v.phase = (v.phase + v.freq / rate).fract();
                    let p = v.phase * std::f32::consts::TAU;
                    let inst = self.chans[v.chan].instrument;
                    out = match inst / 8 {
                        0 | 1 => p.sin() * 0.7 + (2.0 * p).sin() * 0.2 + (3.0 * p).sin() * 0.1,
                        3 | 4 => {
                            let sq = if v.phase < 0.5 { 1.0 } else { -1.0 };
                            sq * 0.35 + p.sin() * 0.3
                        }
                        _ => p.sin() * 0.6 + (2.0 * p).sin() * 0.25,
                    };
                    let decay = if inst < 16 { 1.5 } else { 0.3 };
                    v.env *= 1.0 - decay / rate;
                }
                if v.releasing {
                    v.env *= 1.0 - 30.0 / rate;
                }
                v.age += 1;
                s += out * v.env * v.vel * cv;
            }
            self.voices.retain(|v| v.env > 0.001);
            s *= mv;
            buf[f * 2] += s;
            buf[f * 2 + 1] += s;
        }
    }
}
