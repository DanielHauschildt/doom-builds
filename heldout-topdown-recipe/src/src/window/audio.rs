//! SDL2 audio output: a stereo i16 device whose callback mixes with [`crate::audio::Mixer`].
//!
//! Usage from the window loop:
//! ```ignore
//! let rate = 44100;
//! let mixer = Arc::new(Mutex::new(crate::audio::Mixer::new(&game.wad, rate)));
//! let _dev = open_audio(&sdl, mixer.clone()).ok(); // keep alive; None = no sound
//! // after each group of tics, before drawing (not during a melt):
//! game.update_sounds();
//! mixer.lock().unwrap().apply(game.snd.take_commands());
//! ```
use crate::audio::Mixer;
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use std::sync::{Arc, Mutex};

pub struct MixerCallback {
    mixer: Arc<Mutex<Mixer>>,
}

impl AudioCallback for MixerCallback {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        match self.mixer.lock() {
            Ok(mut m) => m.render(out),
            Err(_) => out.fill(0),
        }
    }
}

/// Opens a stereo i16 output at the mixer's rate with a small buffer and starts it.
/// The device plays as long as the returned value is kept.
pub fn open_audio(sdl: &sdl2::Sdl, mixer: Arc<Mutex<Mixer>>) -> Result<AudioDevice<MixerCallback>, String> {
    let audio = sdl.audio()?;
    let rate = mixer.lock().map_err(|e| e.to_string())?.rate();
    let desired = AudioSpecDesired { freq: Some(rate as i32), channels: Some(2), samples: Some(512) };
    let dev = audio.open_playback(None, &desired, |spec| {
        if spec.freq as u32 != rate {
            if let Ok(mut m) = mixer.lock() {
                m.set_rate(spec.freq as u32);
            }
        }
        MixerCallback { mixer }
    })?;
    dev.resume();
    Ok(dev)
}
