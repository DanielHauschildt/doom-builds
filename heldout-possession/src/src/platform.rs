//! SDL2 window, input and audio. The only module that uses SDL.
use crate::event::*;
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use sdl2::event::Event as SEvent;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use std::sync::{Arc, Mutex};

pub type AudioSource = Arc<Mutex<dyn FnMut(&mut [i16]) + Send>>;

struct Cb {
    src: AudioSource,
}
impl AudioCallback for Cb {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        if let Ok(mut f) = self.src.lock() {
            (f)(out);
        } else {
            for s in out.iter_mut() {
                *s = 0;
            }
        }
    }
}

pub struct Platform {
    _sdl: sdl2::Sdl,
    canvas: sdl2::render::Canvas<sdl2::video::Window>,
    creator: sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    pump: sdl2::EventPump,
    audio_sub: Option<sdl2::AudioSubsystem>,
    audio: Option<AudioDevice<Cb>>,
    mouse_buttons: i32,
    pub grabbed: bool,
    timer: sdl2::TimerSubsystem,
    rgb: Vec<u8>,
}

fn map_key(k: Keycode) -> i32 {
    use Keycode as K;
    match k {
        K::Right => KEY_RIGHTARROW,
        K::Left => KEY_LEFTARROW,
        K::Up => KEY_UPARROW,
        K::Down => KEY_DOWNARROW,
        K::Escape => KEY_ESCAPE,
        K::Return | K::KpEnter => KEY_ENTER,
        K::Tab => KEY_TAB,
        K::F1 => KEY_F1,
        K::F2 => KEY_F2,
        K::F3 => KEY_F3,
        K::F4 => KEY_F4,
        K::F5 => KEY_F5,
        K::F6 => KEY_F6,
        K::F7 => KEY_F7,
        K::F8 => KEY_F8,
        K::F9 => KEY_F9,
        K::F10 => KEY_F10,
        K::F11 => KEY_F11,
        K::F12 => KEY_F12,
        K::Backspace | K::Delete => KEY_BACKSPACE,
        K::Pause => KEY_PAUSE,
        K::Equals | K::KpPlus => KEY_EQUALS,
        K::Minus | K::KpMinus => KEY_MINUS,
        K::LShift | K::RShift => KEY_RSHIFT,
        K::LCtrl | K::RCtrl => KEY_RCTRL,
        K::LAlt | K::RAlt | K::LGui | K::RGui => KEY_RALT,
        K::CapsLock => KEY_CAPSLOCK,
        K::ScrollLock => KEY_SCRLCK,
        K::Home => KEY_HOME,
        K::End => KEY_END,
        K::PageUp => KEY_PGUP,
        K::PageDown => KEY_PGDN,
        K::Insert => KEY_INS,
        K::PrintScreen => KEY_PRTSCR,
        other => {
            let c = other.into_i32();
            if (0..128).contains(&c) {
                (c as u8).to_ascii_lowercase() as i32
            } else {
                0
            }
        }
    }
}

impl Platform {
    pub fn new(scale: u32) -> Platform {
        let sdl = sdl2::init().unwrap_or_else(|e| crate::wad::fatal(&format!("SDL: {e}")));
        let video = sdl.video().unwrap_or_else(|e| crate::wad::fatal(&format!("SDL video: {e}")));
        let window = video
            .window("Possession DOOM", 320 * scale, 240 * scale)
            .position_centered()
            .resizable()
            .build()
            .unwrap_or_else(|e| crate::wad::fatal(&format!("SDL window: {e}")));
        let mut canvas = window.into_canvas().present_vsync().build().unwrap_or_else(|e| crate::wad::fatal(&format!("SDL: {e}")));
        let _ = canvas.set_logical_size(320, 240);
        let creator = canvas.texture_creator();
        let pump = sdl.event_pump().unwrap();
        let timer = sdl.timer().unwrap();
        let audio_sub = sdl.audio().ok();
        Platform {
            _sdl: sdl,
            canvas,
            creator,
            pump,
            audio_sub,
            audio: None,
            mouse_buttons: 0,
            grabbed: false,
            timer,
            rgb: vec![0; 320 * 200 * 3],
        }
    }

    pub fn ticks_ms(&self) -> u64 {
        self.timer.ticks64()
    }

    pub fn set_grab(&mut self, on: bool) {
        if on != self.grabbed {
            self.grabbed = on;
            self._sdl.mouse().set_relative_mouse_mode(on);
        }
    }

    pub fn start_audio(&mut self, src: AudioSource) {
        let Some(a) = &self.audio_sub else { return };
        let spec = AudioSpecDesired { freq: Some(11025), channels: Some(2), samples: Some(512) };
        if let Ok(dev) = a.open_playback(None, &spec, |_s| Cb { src }) {
            dev.resume();
            self.audio = Some(dev);
        }
    }

    /// Collect input reports. Returns (events, quit requested).
    pub fn poll(&mut self) -> (Vec<Event>, bool) {
        let mut out = Vec::new();
        let mut quit = false;
        let mut dx = 0;
        let mut dy = 0;
        let mut mouse_changed = false;
        let mut lost = false;
        for e in self.pump.poll_iter() {
            match e {
                SEvent::Quit { .. } => quit = true,
                SEvent::KeyDown { keycode: Some(k), repeat, .. } => {
                    let _ = repeat;
                    let c = map_key(k);
                    if c != 0 {
                        out.push(Event::KeyDown(c));
                    }
                }
                SEvent::KeyUp { keycode: Some(k), .. } => {
                    let c = map_key(k);
                    if c != 0 {
                        out.push(Event::KeyUp(c));
                    }
                }
                SEvent::MouseMotion { xrel, yrel, .. } => {
                    if self.grabbed {
                        dx += xrel;
                        dy -= yrel;
                        mouse_changed = true;
                    }
                }
                SEvent::MouseButtonDown { mouse_btn, .. } => {
                    self.mouse_buttons |= btn_bit(mouse_btn);
                    mouse_changed = true;
                }
                SEvent::MouseButtonUp { mouse_btn, .. } => {
                    self.mouse_buttons &= !btn_bit(mouse_btn);
                    mouse_changed = true;
                }
                SEvent::Window { win_event: sdl2::event::WindowEvent::FocusLost, .. } => {
                    lost = true;
                }
                _ => {}
            }
        }
        if lost {
            self.set_grab(false);
        }
        if mouse_changed {
            // vertical mouse motion moves forward only a little (scaled like the original's)
            out.push(Event::Mouse { buttons: self.mouse_buttons, dx: dx * 2, dy: dy / 2 });
        }
        (out, quit)
    }

    /// Show a 320×200 picture with the given palette (already gamma-corrected RGB).
    pub fn present(&mut self, pixels: &[u8], pal: &[u8; 768]) {
        for i in 0..320 * 200 {
            let c = pixels[i] as usize * 3;
            self.rgb[i * 3] = pal[c];
            self.rgb[i * 3 + 1] = pal[c + 1];
            self.rgb[i * 3 + 2] = pal[c + 2];
        }
        let mut tex = self.creator.create_texture_streaming(PixelFormatEnum::RGB24, 320, 200).unwrap();
        let _ = tex.update(None, &self.rgb, 320 * 3);
        self.canvas.clear();
        let _ = self.canvas.copy(&tex, None, None);
        self.canvas.present();
    }
}

fn btn_bit(b: sdl2::mouse::MouseButton) -> i32 {
    match b {
        sdl2::mouse::MouseButton::Left => 1,
        sdl2::mouse::MouseButton::Right => 2,
        sdl2::mouse::MouseButton::Middle => 4,
        sdl2::mouse::MouseButton::X1 => 8,
        sdl2::mouse::MouseButton::X2 => 16,
        _ => 0,
    }
}
