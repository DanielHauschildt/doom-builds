//! SDL2 window, keyboard and audio device.
use crate::game::Game;
use crate::input::*;
use crate::video::{SCREENHEIGHT, SCREENWIDTH};
use sdl2::event::Event as SdlEvent;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;

pub struct Platform {
    _sdl: sdl2::Sdl,
    canvas: sdl2::render::WindowCanvas,
    events: sdl2::EventPump,
    _audio: Option<Box<dyn std::any::Any>>,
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
        Keycode::F1 => KEY_F1, Keycode::F2 => KEY_F2, Keycode::F3 => KEY_F3, Keycode::F4 => KEY_F4,
        Keycode::F5 => KEY_F5, Keycode::F6 => KEY_F6, Keycode::F7 => KEY_F7, Keycode::F8 => KEY_F8,
        Keycode::F9 => KEY_F9, Keycode::F10 => KEY_F10, Keycode::F11 => KEY_F11, Keycode::F12 => KEY_F12,
        Keycode::Backspace | Keycode::Delete => KEY_BACKSPACE,
        Keycode::Pause => KEY_PAUSE,
        Keycode::Equals | Keycode::KpPlus => KEY_EQUALS,
        Keycode::Minus | Keycode::KpMinus => KEY_MINUS,
        Keycode::LShift | Keycode::RShift => KEY_RSHIFT,
        Keycode::LCtrl | Keycode::RCtrl => KEY_RCTRL,
        Keycode::LAlt | Keycode::RAlt => KEY_RALT,
        k => {
            let c = k.into_i32();
            if (32..127).contains(&c) { (c as u8).to_ascii_lowercase() as i32 } else { return None; }
        }
    })
}

impl Platform {
    pub fn new(g: &mut Game, nosound: bool) -> Option<Platform> {
        sdl2::hint::set("SDL_NO_SIGNAL_HANDLERS", "1");
        let sdl = sdl2::init().ok()?;
        let video = match sdl.video() { Ok(v) => v, Err(e) => { eprintln!("no video: {}", e); return None; } };
        let window = video.window("necromancer", 960, 720).position_centered().resizable().build().ok()?;
        let mut canvas = window.into_canvas().build().ok()?;
        let _ = canvas.set_logical_size(320, 240);
        let events = sdl.event_pump().ok()?;
        let audio = if nosound { None } else { sdl.audio().ok().and_then(|a| crate::sound::open_audio(&a, g)) };
        Some(Platform { _sdl: sdl, canvas, events, _audio: audio })
    }

    /// Takes the waiting reports of the system and posts them as events.
    pub fn pump(&mut self, g: &mut Game) {
        let evs: Vec<SdlEvent> = self.events.poll_iter().collect();
        for e in evs {
            match e {
                SdlEvent::Quit { .. } => g.m_window_close(),
                SdlEvent::KeyDown { keycode: Some(k), .. } => {
                    if let Some(d) = map_key(k) { g.post_event(Event { ty: EvType::KeyDown, data1: d, data2: 0, data3: 0 }); }
                }
                SdlEvent::KeyUp { keycode: Some(k), .. } => {
                    if let Some(d) = map_key(k) { g.post_event(Event { ty: EvType::KeyUp, data1: d, data2: 0, data3: 0 }); }
                }
                _ => {}
            }
        }
    }

    /// Shows the picture.
    pub fn present(&mut self, g: &Game) {
        let rgb = g.screen_rgb();
        let tc = self.canvas.texture_creator();
        let Ok(mut tex) = tc.create_texture_streaming(PixelFormatEnum::RGB24, SCREENWIDTH as u32, SCREENHEIGHT as u32) else { return; };
        let _ = tex.update(None, &rgb, SCREENWIDTH * 3);
        self.canvas.clear();
        let _ = self.canvas.copy(&tex, None, None);
        self.canvas.present();
    }
}
