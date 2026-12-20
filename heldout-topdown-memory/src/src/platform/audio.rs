//! Sound output with SDL2: a callback pulls mixed samples from the shared sound system.

use crate::audio::SoundSystem;
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use std::sync::{Arc, Mutex};

pub const OUTPUT_RATE: i32 = 44100;

struct Callback {
    system: Arc<Mutex<SoundSystem>>,
    rate: u32,
}

impl AudioCallback for Callback {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        match self.system.lock() {
            Ok(mut s) => s.mix(out, self.rate),
            Err(_) => out.fill(0),
        }
    }
}

pub struct Audio {
    _device: AudioDevice<Callback>,
}

impl Audio {
    /// Opens the sound device. Returns an error (and the game stays silent) if there is none.
    pub fn new(sdl: &sdl2::Sdl, system: Arc<Mutex<SoundSystem>>) -> Result<Audio, String> {
        let sub = sdl.audio()?;
        let desired = AudioSpecDesired { freq: Some(OUTPUT_RATE), channels: Some(2), samples: Some(512) };
        let device = sub.open_playback(None, &desired, |spec| {
            Callback { system: system.clone(), rate: spec.freq.max(1) as u32 }
        })?;
        if device.spec().channels != 2 {
            return Err("no stereo sound device".into());
        }
        device.resume();
        Ok(Audio { _device: device })
    }
}
