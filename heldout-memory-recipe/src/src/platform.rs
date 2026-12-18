// SDL2 window, keyboard and audio output
use crate::input::*;
use crate::sound::Mixer;
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use sdl2::event::Event as SdlEvent;
use sdl2::keyboard::Keycode;
use std::sync::{Arc, Mutex};

pub struct Platform {
    _sdl: sdl2::Sdl,
    canvas: sdl2::render::Canvas<sdl2::video::Window>,
    creator: sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    pump: sdl2::EventPump,
    _audio: Option<AudioDevice<AudioOut>>,
    pub quit_requested: bool,
}

pub struct AudioOut { mixer: Arc<Mutex<Mixer>> }
impl AudioCallback for AudioOut {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        if let Ok(mut m) = self.mixer.lock() { m.mix(out); } else { out.fill(0); }
    }
}

fn map_key(k: Keycode) -> Option<i32> {
    Some(match k {
        Keycode::Right => KEY_RIGHTARROW,
        Keycode::Left => KEY_LEFTARROW,
        Keycode::Up => KEY_UPARROW,
        Keycode::Down => KEY_DOWNARROW,
        Keycode::Escape => KEY_ESCAPE,
        Keycode::Return | Keycode::KpEnter => KEY_ENTER,
        Keycode::Tab => KEY_TAB,
        Keycode::Backspace => KEY_BACKSPACE,
        Keycode::Pause => KEY_PAUSE,
        Keycode::LShift | Keycode::RShift => KEY_RSHIFT,
        Keycode::LCtrl | Keycode::RCtrl => KEY_RCTRL,
        Keycode::LAlt | Keycode::RAlt => KEY_RALT,
        Keycode::F1 => KEY_F1,
        Keycode::F2 => KEY_F1 + 1,
        Keycode::F3 => KEY_F1 + 2,
        Keycode::F4 => KEY_F1 + 3,
        Keycode::F5 => KEY_F1 + 4,
        Keycode::F6 => KEY_F1 + 5,
        Keycode::F7 => KEY_F1 + 6,
        Keycode::F8 => KEY_F1 + 7,
        Keycode::F9 => KEY_F1 + 8,
        Keycode::F10 => KEY_F1 + 9,
        Keycode::F11 => 0x80 + 0x57,
        Keycode::F12 => 0x80 + 0x58,
        _ => {
            let v = k.into_i32();
            if (32..127).contains(&v) { v.to_ascii_lowercase_i32() } else { return None; }
        }
    })
}

trait Lower { fn to_ascii_lowercase_i32(self) -> i32; }
impl Lower for i32 {
    fn to_ascii_lowercase_i32(self) -> i32 { if (65..=90).contains(&self) { self + 32 } else { self } }
}

impl Platform {
    pub fn new(title: &str, want_audio: bool) -> Result<(Platform, Option<Arc<Mutex<Mixer>>>), String> {
        let sdl = sdl2::init()?;
        let video = sdl.video()?;
        let window = video.window(title, 960, 720).position_centered().resizable().build().map_err(|e| e.to_string())?;
        let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;
        canvas.set_logical_size(320, 240).map_err(|e| e.to_string())?;
        let creator = canvas.texture_creator();
        let pump = sdl.event_pump()?;
        let mut mixer_out = None;
        let mut audio_dev = None;
        if want_audio {
            if let Ok(audio) = sdl.audio() {
                let mixer = Arc::new(Mutex::new(Mixer::default()));
                let desired = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
                let m2 = mixer.clone();
                if let Ok(dev) = audio.open_playback(None, &desired, |spec| {
                    m2.lock().unwrap().out_rate = spec.freq as u32;
                    AudioOut { mixer: m2.clone() }
                }) {
                    dev.resume();
                    audio_dev = Some(dev);
                    mixer_out = Some(mixer);
                }
            }
        }
        Ok((Platform { _sdl: sdl, canvas, creator, pump, _audio: audio_dev, quit_requested: false }, mixer_out))
    }

    pub fn poll(&mut self, out: &mut Vec<Event>) {
        for ev in self.pump.poll_iter() {
            match ev {
                SdlEvent::Quit { .. } => self.quit_requested = true,
                SdlEvent::KeyDown { keycode: Some(k), repeat, .. } => {
                    if let Some(c) = map_key(k) {
                        if !repeat || c == KEY_UPARROW || c == KEY_DOWNARROW || c == KEY_LEFTARROW || c == KEY_RIGHTARROW || c == KEY_BACKSPACE {
                            out.push(Event::KeyDown(c));
                        }
                    }
                }
                SdlEvent::KeyUp { keycode: Some(k), .. } => {
                    if let Some(c) = map_key(k) { out.push(Event::KeyUp(c)); }
                }
                _ => {}
            }
        }
    }

    pub fn present(&mut self, rgb: &[u8]) {
        let Ok(mut tex) = self.creator.create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, 320, 200) else { return };
        let _ = tex.update(None, rgb, 320 * 3);
        self.canvas.clear();
        let _ = self.canvas.copy(&tex, None, Some(sdl2::rect::Rect::new(0, 0, 320, 240)));
        self.canvas.present();
    }
}
