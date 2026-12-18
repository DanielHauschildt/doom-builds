//! SDL2 audio output (chapter 11 §6.2, §8): drains the sound logic's commands once per picture,
//! feeds the mixer that runs in the SDL audio callback and reports ended voices back.
#![allow(dead_code)]
use crate::audio::ds::{self, SfxData};
use crate::audio::mixer::Mixer;
use crate::audio::music::{parse_song, OplMusic};
use crate::game::sound::SndCmd;
use crate::game::Game;
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use std::sync::Arc;

pub const OUTPUT_RATE: i32 = 44100;

pub struct Cb(Mixer);

impl AudioCallback for Cb {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        self.0.mix(out);
    }
}

pub struct AudioOut {
    dev: AudioDevice<Cb>,
    /// decoded lump per sound number (None = invalid or missing: silent)
    sfx: Vec<Option<Arc<SfxData>>>,
    sfx_on: bool,
    music_on: bool,
    music_serial: u32,
    music_paused: bool,
    music_volume: i32,
}

impl AudioOut {
    /// None with `-nosound`, `-nodraw`, or when no audio device can be opened.
    pub fn new(sdl: &sdl2::Sdl, g: &Game) -> Option<AudioOut> {
        if g.opts.has("-nosound") || g.opts.has("-nodraw") || g.nodrawers {
            return None;
        }
        let sfx_on = !g.opts.has("-nosfx");
        let music_on = !g.opts.has("-nomusic");
        let sub = sdl.audio().ok()?;
        let desired = AudioSpecDesired { freq: Some(OUTPUT_RATE), channels: Some(2), samples: Some(512) };
        let genmidi = g.wad.get("GENMIDI").map(|d| d.to_vec());
        let dev = sub
            .open_playback(None, &desired, |spec| {
                let mut m = Mixer::new(spec.freq.max(1) as u32);
                if music_on {
                    m.music = genmidi.as_deref().and_then(|d| OplMusic::new(d, spec.freq.max(1) as u32));
                }
                Cb(m)
            })
            .ok()?;
        if dev.spec().channels != 2 {
            return None;
        }
        let sfx = (0..g.info.sfx.len())
            .map(|i| {
                let name = format!("DS{}", g.info.sfx[i].name.to_ascii_uppercase());
                g.wad.get(&name).and_then(ds::decode).map(Arc::new)
            })
            .collect();
        dev.resume();
        Some(AudioOut { dev, sfx, sfx_on, music_on, music_serial: 0, music_paused: false, music_volume: -1 })
    }

    /// Once per picture, after `g.s_update_sounds()`.
    pub fn update(&mut self, g: &mut Game) {
        g.snd.sfx_enabled = self.sfx_on;
        let cmds = g.snd.drain_commands();
        let ms = g.snd.music;
        let new_song = if self.music_on && ms.serial != self.music_serial {
            self.music_serial = ms.serial;
            Some(ms.lump.and_then(|l| parse_song(g.wad.lump(l))))
        } else {
            None
        };
        let mut finished = Vec::new();
        {
            let mut cb = self.dev.lock();
            let m = &mut cb.0;
            for c in cmds {
                match c {
                    SndCmd::Start { ch, handle, sfx, vol, sep } => match self.sfx.get(sfx).cloned().flatten() {
                        Some(d) if self.sfx_on => m.start(ch, handle, d, vol, sep),
                        _ => finished.push(handle),
                    },
                    SndCmd::Update { ch, handle, vol, sep } => {
                        if !m.update(ch, handle, vol, sep) {
                            finished.push(handle);
                        }
                    }
                    SndCmd::Stop { ch, handle } => m.stop(ch, handle),
                    SndCmd::StopAll => m.stop_all(),
                }
            }
            if let Some(mu) = m.music.as_mut() {
                if ms.volume != self.music_volume {
                    self.music_volume = ms.volume;
                    mu.set_volume(ms.volume);
                }
            }
            if let Some(song) = new_song {
                m.play_music(song, ms.looping);
                self.music_paused = false;
            }
            if let Some(mu) = m.music.as_mut() {
                if ms.paused != self.music_paused {
                    self.music_paused = ms.paused;
                    if ms.paused {
                        mu.pause();
                    } else {
                        mu.resume();
                    }
                }
            }
            finished.append(&mut m.finished);
        }
        for h in finished {
            g.snd.voice_finished(h);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Options, SndOrigin};
    /// Opens the output with SDL's dummy driver and runs a few pictures.
    #[test]
    fn smoke_dummy_driver() {
        let Ok(home) = std::env::var("HOME") else { return };
        let p = format!("{}/spec/iwads/freedoom1.wad", home);
        if !std::path::Path::new(&p).is_file() {
            return;
        }
        std::env::set_var("SDL_AUDIODRIVER", "dummy");
        let Ok(sdl) = sdl2::init() else { return };
        let mut g = Game::new(Options { args: vec!["-iwad".into(), p.clone(), "-playdemo".into(), "demo1".into()] }, &p).unwrap();
        g.d_startup();
        let Some(mut a) = AudioOut::new(&sdl, &g) else {
            eprintln!("audio output not available");
            return;
        };
        eprintln!("audio output opened");
        for _ in 0..20 {
            g.netcmds = Default::default();
            g.g_ticker();
            g.s_start_sound(SndOrigin::None, 1);
            g.s_update_sounds();
            a.update(&mut g);
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(g.snd.drain_commands().is_empty());
    }
}
