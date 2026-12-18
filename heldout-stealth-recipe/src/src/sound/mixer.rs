//! Mixing sound channels and music into interleaved stereo 16-bit PCM (11 §6.2). The game thread never touches the
//! mixing state directly: it queues commands, which `Mixer::fill` takes over at the start of each call.
use super::music::Song;
use super::opl::{Genmidi, MusicPlayer};
use std::sync::{Arc, Mutex};

/// Number of channels that can be heard (11 §1).
pub const AUDIBLE_CHANNELS: usize = 16;
pub const DEFAULT_RATE: u32 = 44100;
/// Loudness of the music synth: one operator at full level, as a fraction of full scale.
const MUSIC_GAIN: f32 = 0.2;

/// The playable samples of a sound lump (first and last 16 removed), unsigned 8-bit.
#[derive(Clone)]
pub struct SfxData { pub samples: Arc<Vec<u8>>, pub rate: u32 }

pub enum Cmd {
    SetRate(u32),
    SetGenmidi(Arc<Genmidi>),
    /// Start a sound on channel `ch` (replacing what plays there). speed: playback speed factor from pitch.
    StartSfx { ch: usize, data: SfxData, speed: f64, vol: i32, sep: i32 },
    UpdateSfx { ch: usize, vol: i32, sep: i32 },
    StopSfx { ch: usize },
    StopAllSfx,
    PlayMusic { song: Arc<Song>, looping: bool },
    StopMusic,
    PauseMusic,
    ResumeMusic,
    MusicVolume(u8),
}

#[derive(Clone, Default)]
struct Voice { data: Option<SfxData>, pos: f64, step: f64, left: f32, right: f32, speed: f64 }

pub struct Mixer {
    rate: u32,
    queue: Arc<Mutex<Vec<Cmd>>>,
    voices: Vec<Voice>,
    music: MusicPlayer,
    mbuf: Vec<f32>,
    cmds: Vec<Cmd>,
}

/// Side gains of 11 §6.2: volume v 0..127, direction d 0..254 → fraction of full scale for left and right.
pub fn side_gains(vol: i32, sep: i32) -> (f32, f32) {
    let v = vol.clamp(0, 127);
    let d = sep.clamp(0, 254);
    let l = (254 - d) * v / 127;
    let r = d * v / 127;
    (l as f32 / 255.0, r as f32 / 255.0)
}

impl Mixer {
    pub(crate) fn new(queue: Arc<Mutex<Vec<Cmd>>>) -> Mixer {
        Mixer { rate: DEFAULT_RATE, queue, voices: vec![Voice::default(); AUDIBLE_CHANNELS], music: MusicPlayer::new(DEFAULT_RATE),
                mbuf: Vec::new(), cmds: Vec::new() }
    }
    /// Output sample rate (frames per second).
    pub fn rate(&self) -> u32 { self.rate }

    fn apply(&mut self, c: Cmd) {
        match c {
            Cmd::SetRate(r) => {
                let r = r.max(1000);
                for v in self.voices.iter_mut() { if let Some(d) = &v.data { v.step = d.rate as f64 / r as f64 * v.speed; } }
                self.rate = r;
                self.music.synth.set_rate(r);
            }
            Cmd::SetGenmidi(g) => self.music.synth.genmidi = Some(g),
            Cmd::StartSfx { ch, data, speed, vol, sep } => {
                if ch >= AUDIBLE_CHANNELS { return; }
                let (l, r) = side_gains(vol, sep);
                let step = data.rate as f64 / self.rate as f64 * speed;
                self.voices[ch] = Voice { data: Some(data), pos: 0.0, step, left: l, right: r, speed };
            }
            Cmd::UpdateSfx { ch, vol, sep } => {
                if ch >= AUDIBLE_CHANNELS { return; }
                let (l, r) = side_gains(vol, sep);
                self.voices[ch].left = l;
                self.voices[ch].right = r;
            }
            Cmd::StopSfx { ch } => { if ch < AUDIBLE_CHANNELS { self.voices[ch].data = None; } }
            Cmd::StopAllSfx => { for v in self.voices.iter_mut() { v.data = None; } }
            Cmd::PlayMusic { song, looping } => self.music.play(song, looping),
            Cmd::StopMusic => self.music.stop(),
            Cmd::PauseMusic => self.music.pause(),
            Cmd::ResumeMusic => self.music.resume(),
            Cmd::MusicVolume(v) => self.music.synth.set_music_volume(v),
        }
    }

    /// Fill `out` with interleaved stereo frames (left, right) at `rate()`.
    pub fn fill(&mut self, out: &mut [i16]) {
        {
            let mut q = self.queue.lock().unwrap_or_else(|e| e.into_inner());
            std::mem::swap(&mut *q, &mut self.cmds);
        }
        let cmds = std::mem::take(&mut self.cmds);
        for c in cmds { self.apply(c); }
        let frames = out.len() / 2;
        self.mbuf.clear();
        self.mbuf.resize(frames, 0.0);
        self.music.render(&mut self.mbuf);
        const FS: f32 = 32767.0;
        for (i, m) in self.mbuf.iter().enumerate() {
            let mono = m * MUSIC_GAIN * FS;
            let (mut l, mut r) = (mono, mono);
            for v in self.voices.iter_mut() {
                let Some(d) = &v.data else { continue };
                let n = d.samples.len();
                let ip = v.pos as usize;
                if ip >= n { v.data = None; continue; }
                let a = d.samples[ip] as f32 - 128.0;
                let b = if ip + 1 < n { d.samples[ip + 1] as f32 - 128.0 } else { a };
                let s = (a + (b - a) * (v.pos - ip as f64) as f32) * (FS / 128.0);
                l += s * v.left;
                r += s * v.right;
                v.pos += v.step;
            }
            out[2 * i] = l.clamp(-32768.0, 32767.0) as i16;
            out[2 * i + 1] = r.clamp(-32768.0, 32767.0) as i16;
        }
        if out.len() % 2 == 1 { let k = out.len() - 1; out[k] = 0; }
    }
}
