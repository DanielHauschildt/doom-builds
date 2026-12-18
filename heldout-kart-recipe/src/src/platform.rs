//! The SDL2 window, keyboard, mouse and sound output. The only file that knows SDL.
use crate::ui::keys::{self, Event};
use sdl2::audio::{AudioQueue, AudioSpecDesired};
use sdl2::event::Event as SE;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;

pub struct Platform {
    _sdl: sdl2::Sdl,
    canvas: sdl2::render::Canvas<sdl2::video::Window>,
    tc: sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    pump: sdl2::EventPump,
    pub audio: Option<AudioQueue<i16>>,
    mouse_buttons: i32,
    grab: bool,
    timer: sdl2::TimerSubsystem,
}

fn map_key(k: Keycode) -> Option<i32> {
    use Keycode as K;
    Some(match k {
        K::Right => keys::RIGHT,
        K::Left => keys::LEFT,
        K::Up => keys::UP,
        K::Down => keys::DOWN,
        K::Escape => keys::ESCAPE,
        K::Return | K::KpEnter => keys::ENTER,
        K::Tab => keys::TAB,
        K::Backspace => keys::BACKSPACE,
        K::Pause => keys::PAUSE,
        K::F1 => keys::F1,
        K::F2 => keys::F2,
        K::F3 => keys::F3,
        K::F4 => keys::F4,
        K::F5 => keys::F5,
        K::F6 => keys::F6,
        K::F7 => keys::F7,
        K::F8 => keys::F8,
        K::F9 => keys::F9,
        K::F10 => keys::F10,
        K::F11 => keys::F11,
        K::F12 => keys::F12,
        K::LShift | K::RShift => keys::RSHIFT,
        K::LCtrl | K::RCtrl => keys::RCTRL,
        K::LAlt | K::RAlt => keys::RALT,
        K::KpMinus => keys::MINUS,
        K::KpPlus => keys::EQUALS,
        other => {
            let c = other.into_i32();
            if (32..127).contains(&c) {
                (c as u8).to_ascii_lowercase() as i32
            } else {
                return None;
            }
        }
    })
}

impl Platform {
    pub fn new(title: &str, sound: bool) -> Result<Platform, String> {
        let sdl = sdl2::init()?;
        let video = sdl.video()?;
        let window = video
            .window(title, 1280, 960)
            .position_centered()
            .resizable()
            .build()
            .map_err(|e| e.to_string())?;
        let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;
        canvas.set_logical_size(640, 480).map_err(|e| e.to_string())?;
        let tc = canvas.texture_creator();
        let pump = sdl.event_pump()?;
        let timer = sdl.timer()?;
        let audio = if sound {
            sdl.audio().ok().and_then(|a| {
                let spec = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
                let q: Option<AudioQueue<i16>> = a.open_queue(None, &spec).ok();
                if let Some(q) = &q {
                    q.resume();
                }
                q
            })
        } else {
            None
        };
        sdl.mouse().set_relative_mouse_mode(true);
        Ok(Platform { _sdl: sdl, canvas, tc, pump, audio, mouse_buttons: 0, grab: true, timer })
    }

    pub fn ticks_ms(&self) -> u64 {
        self.timer.ticks64()
    }

    pub fn delay(&self, ms: u32) {
        std::thread::sleep(std::time::Duration::from_millis(ms as u64));
    }

    pub fn set_grab(&mut self, grab: bool) {
        if grab != self.grab {
            self._sdl.mouse().set_relative_mouse_mode(grab);
            self.grab = grab;
        }
    }

    pub fn poll(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        let mut dx = 0;
        let mut dy = 0;
        let mut moved = false;
        for e in self.pump.poll_iter() {
            match e {
                SE::Quit { .. } => out.push(Event::Quit),
                SE::KeyDown { keycode: Some(k), repeat: false, .. } => {
                    if let Some(c) = map_key(k) {
                        out.push(Event::KeyDown(c));
                    }
                }
                SE::KeyUp { keycode: Some(k), .. } => {
                    if let Some(c) = map_key(k) {
                        out.push(Event::KeyUp(c));
                    }
                }
                SE::MouseMotion { xrel, yrel, .. } => {
                    dx += xrel;
                    dy -= yrel;
                    moved = true;
                }
                SE::MouseButtonDown { mouse_btn, .. } | SE::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn {
                        sdl2::mouse::MouseButton::Left => 1,
                        sdl2::mouse::MouseButton::Right => 2,
                        sdl2::mouse::MouseButton::Middle => 4,
                        _ => 0,
                    };
                    let down = matches!(e, SE::MouseButtonDown { .. });
                    if down {
                        self.mouse_buttons |= bit;
                    } else {
                        self.mouse_buttons &= !bit;
                    }
                    out.push(Event::Mouse { buttons: self.mouse_buttons, dx: 0, dy: 0 });
                }
                _ => {}
            }
        }
        if moved {
            out.push(Event::Mouse { buttons: self.mouse_buttons, dx, dy });
        }
        out
    }

    pub fn present(&mut self, rgb: &[u8]) -> Result<(), String> {
        let mut tex = self.tc.create_texture_streaming(PixelFormatEnum::RGB24, 640, 400).map_err(|e| e.to_string())?;
        tex.update(None, rgb, 640 * 3).map_err(|e| e.to_string())?;
        self.canvas.clear();
        self.canvas.copy(&tex, None, Some(sdl2::rect::Rect::new(0, 0, 640, 480)))?;
        self.canvas.present();
        Ok(())
    }

    pub fn queue_audio(&mut self, samples: &[i16]) {
        if let Some(q) = &self.audio {
            let _ = q.queue_audio(samples);
        }
    }

    pub fn queued_frames(&self) -> usize {
        self.audio.as_ref().map(|q| q.size() as usize / 4).unwrap_or(0)
    }
}
