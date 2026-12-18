// Window, keyboard and mouse via SDL2. Without a display the program runs without a window.
use crate::input::Event;

pub struct Video {
    _sdl: sdl2::Sdl,
    canvas: sdl2::render::Canvas<sdl2::video::Window>,
    tc: sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    pump: sdl2::EventPump,
    mouse_buttons: u8,
    pub quit_requested: bool,
}

fn sc_map(sc: sdl2::keyboard::Scancode) -> u8 {
    use sdl2::keyboard::Scancode as S;
    match sc {
        S::Escape => 1,
        S::Num1 => 2,
        S::Num2 => 3,
        S::Num3 => 4,
        S::Num4 => 5,
        S::Num5 => 6,
        S::Num6 => 7,
        S::Num7 => 8,
        S::Num8 => 9,
        S::Num9 => 10,
        S::Num0 => 11,
        S::Minus => 12,
        S::Equals => 13,
        S::Backspace => 14,
        S::Tab => 15,
        S::Q => 16,
        S::W => 17,
        S::E => 18,
        S::R => 19,
        S::T => 20,
        S::Y => 21,
        S::U => 22,
        S::I => 23,
        S::O => 24,
        S::P => 25,
        S::LeftBracket => 26,
        S::RightBracket => 27,
        S::Return | S::KpEnter => 28,
        S::LCtrl | S::RCtrl => 29,
        S::A => 30,
        S::S => 31,
        S::D => 32,
        S::F => 33,
        S::G => 34,
        S::H => 35,
        S::J => 36,
        S::K => 37,
        S::L => 38,
        S::Semicolon => 39,
        S::Apostrophe => 40,
        S::Grave => 41,
        S::LShift | S::RShift => 54,
        S::Backslash => 43,
        S::Z => 44,
        S::X => 45,
        S::C => 46,
        S::V => 47,
        S::B => 48,
        S::N => 49,
        S::M => 50,
        S::Comma => 51,
        S::Period => 52,
        S::Slash => 53,
        S::KpMultiply => 55,
        S::LAlt | S::RAlt => 56,
        S::Space => 57,
        S::CapsLock => 58,
        S::F1 => 59,
        S::F2 => 60,
        S::F3 => 61,
        S::F4 => 62,
        S::F5 => 63,
        S::F6 => 64,
        S::F7 => 65,
        S::F8 => 66,
        S::F9 => 67,
        S::F10 => 68,
        S::Pause => 69,
        S::ScrollLock => 70,
        S::Home => 71,
        S::Up => 72,
        S::PageUp => 73,
        S::KpMinus => 74,
        S::Left => 75,
        S::Kp5 => 76,
        S::Right => 77,
        S::KpPlus => 78,
        S::End => 79,
        S::Down => 80,
        S::PageDown => 81,
        S::Insert => 82,
        S::Delete => 83,
        S::F11 => 87,
        S::F12 => 88,
        S::PrintScreen => 126,
        _ => 0,
    }
}

impl Video {
    pub fn new(grab_mouse: bool) -> Option<Video> {
        let sdl = sdl2::init().ok()?;
        let vs = sdl.video().ok()?;
        let window = vs.window("doom-rs", 960, 720).position_centered().resizable().build().ok()?;
        let mut canvas = window.into_canvas().build().ok()?;
        let _ = canvas.set_logical_size(320, 240);
        let tc = canvas.texture_creator();
        let pump = sdl.event_pump().ok()?;
        if grab_mouse {
            sdl.mouse().set_relative_mouse_mode(true);
        }
        Some(Video { _sdl: sdl, canvas, tc, pump, mouse_buttons: 0, quit_requested: false })
    }

    pub fn poll(&mut self, out: &mut std::collections::VecDeque<Event>) {
        use sdl2::event::Event as E;
        let mut dx = 0;
        let mut dy = 0;
        let mut mouse = false;
        for ev in self.pump.poll_iter() {
            match ev {
                E::Quit { .. } => self.quit_requested = true,
                E::KeyDown { scancode: Some(sc), repeat, .. } => {
                    let k = sc_map(sc);
                    if k != 0 && !repeat {
                        out.push_back(Event::KeyDown(k));
                    } else if k != 0 {
                        out.push_back(Event::KeyDown(k));
                    }
                }
                E::KeyUp { scancode: Some(sc), .. } => {
                    let k = sc_map(sc);
                    if k != 0 {
                        out.push_back(Event::KeyUp(k));
                    }
                }
                E::MouseMotion { xrel, yrel, .. } => {
                    dx += xrel;
                    dy -= yrel;
                    mouse = true;
                }
                E::MouseButtonDown { mouse_btn, .. } | E::MouseButtonUp { mouse_btn, .. } => {
                    use sdl2::mouse::MouseButton as B;
                    let b = match mouse_btn {
                        B::Left => 0,
                        B::Right => 1,
                        B::Middle => 2,
                        _ => 7,
                    };
                    let down = matches!(ev, E::MouseButtonDown { .. });
                    if down {
                        self.mouse_buttons |= 1 << b;
                    } else {
                        self.mouse_buttons &= !(1 << b);
                    }
                    mouse = true;
                }
                _ => {}
            }
        }
        if mouse {
            out.push_back(Event::Mouse { buttons: self.mouse_buttons, dx, dy });
        }
        // ring of 64: if full, it counts as empty
        if out.len() >= 64 {
            out.clear();
        }
    }

    pub fn present(&mut self, fb: &[u8], pal: &[u8], gamma: &[u8; 256]) {
        let mut tex = match self.tc.create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, 320, 200) {
            Ok(t) => t,
            Err(_) => return,
        };
        let _ = tex.with_lock(None, |buf: &mut [u8], pitch: usize| {
            for y in 0..200 {
                for x in 0..320 {
                    let c = fb[y * 320 + x] as usize;
                    for k in 0..3 {
                        buf[y * pitch + x * 3 + k] = gamma[pal[c * 3 + k] as usize] & 0xfc;
                    }
                }
            }
        });
        self.canvas.clear();
        let _ = self.canvas.copy(&tex, None, Some(sdl2::rect::Rect::new(0, 0, 320, 240)));
        self.canvas.present();
    }
}
