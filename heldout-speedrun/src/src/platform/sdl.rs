//! SDL window, input and sound output.
//!
//! The picture of 320 x 200 color numbers is shown with the proportions 4:3
//! (each pixel 1.2 times as high as wide, chapter 09 §1.3), scaled to the
//! window. Mouse movement is passed on as SDL's relative pixels, unscaled;
//! the game applies the mouse sensitivity (chapter 01 §2.2).
use super::Platform;
use crate::game::event::*;
use crate::game::sound::SoundCmd;
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use sdl2::event::{Event as SdlEvent, WindowEvent};
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use sdl2::render::{Canvas, Texture, TextureCreator};
use sdl2::video::{Window, WindowContext};

use super::mix::*;

struct MixCallback {
    mixer: Mixer,
}

impl AudioCallback for MixCallback {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        self.mixer.mix(out);
    }
}

pub struct SdlPlatform {
    _sdl: sdl2::Sdl,
    canvas: Canvas<Window>,
    texture: Texture<'static>,
    events: sdl2::EventPump,
    mouse: sdl2::mouse::MouseUtil,
    audio: Option<AudioDevice<MixCallback>>,
    grabbed: bool,
    want_grab: bool,
    focused: bool,
    rgb: Vec<u8>,
}

impl SdlPlatform {
    pub fn new(scale: i32, fullscreen: bool, title: &str, sound: bool) -> Result<SdlPlatform, String> {
        let sdl = sdl2::init()?;
        let video = sdl.video()?;
        let scale = scale.clamp(1, 8) as u32;
        let mut wb = video.window(title, 320 * scale, 240 * scale);
        wb.position_centered().resizable();
        if fullscreen {
            wb.fullscreen_desktop();
        }
        let window = wb.build().map_err(|e| e.to_string())?;
        let mut canvas = window.into_canvas().accelerated().build().or_else(|_| {
            // fall back to software rendering
            let w = video.window(title, 320 * scale, 240 * scale).position_centered().resizable().build().map_err(|e| e.to_string())?;
            w.into_canvas().software().build().map_err(|e| e.to_string())
        })?;
        sdl2::hint::set("SDL_RENDER_SCALE_QUALITY", "nearest");
        canvas.set_logical_size(320, 240).map_err(|e| e.to_string())?;
        let creator: &'static TextureCreator<WindowContext> = Box::leak(Box::new(canvas.texture_creator()));
        let texture = creator
            .create_texture_streaming(PixelFormatEnum::RGB24, 320, 200)
            .map_err(|e| e.to_string())?;
        let events = sdl.event_pump()?;
        let mouse = sdl.mouse();
        let audio = if sound { Self::open_audio(&sdl).ok() } else { None };
        canvas.set_draw_color(sdl2::pixels::Color::RGB(0, 0, 0));
        canvas.clear();
        canvas.present();
        Ok(SdlPlatform {
            _sdl: sdl,
            canvas,
            texture,
            events,
            mouse,
            audio,
            grabbed: false,
            want_grab: false,
            focused: true,
            rgb: vec![0; 320 * 200 * 3],
        })
    }

    /// Puts a key report into SDL's event queue, as a real key press would
    /// (`-script` in the window, so key mapping and polling are tested too).
    pub fn push_key(&mut self, key: i32, down: bool) -> bool {
        let Some(k) = key_to_keycode(key) else { return false };
        let Ok(ev) = self._sdl.event() else { return false };
        let e = if down {
            SdlEvent::KeyDown { timestamp: 0, window_id: 0, keycode: Some(k), scancode: None, keymod: sdl2::keyboard::Mod::NOMOD, repeat: false }
        } else {
            SdlEvent::KeyUp { timestamp: 0, window_id: 0, keycode: Some(k), scancode: None, keymod: sdl2::keyboard::Mod::NOMOD, repeat: false }
        };
        ev.push_event(e).is_ok()
    }

    fn open_audio(sdl: &sdl2::Sdl) -> Result<AudioDevice<MixCallback>, String> {
        let a = sdl.audio()?;
        let desired = AudioSpecDesired { freq: Some(OUT_RATE), channels: Some(2), samples: Some(512) };
        let dev = a.open_playback(None, &desired, |_spec| MixCallback {
            mixer: Mixer::new(),
        })?;
        dev.resume();
        Ok(dev)
    }

    fn set_grab(&mut self, on: bool) {
        if self.grabbed != on {
            self.grabbed = on;
            self.mouse.set_relative_mouse_mode(on);
            self.mouse.show_cursor(!on);
        }
    }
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
        K::Backspace => KEY_BACKSPACE,
        K::Pause => KEY_PAUSE,
        K::LShift | K::RShift => KEY_RSHIFT,
        K::LCtrl | K::RCtrl => KEY_RCTRL,
        K::LAlt | K::RAlt | K::LGui | K::RGui => KEY_RALT,
        K::CapsLock => KEY_CAPSLOCK,
        K::ScrollLock => KEY_SCRLCK,
        K::Home => KEY_HOME,
        K::PageUp => KEY_PGUP,
        K::End => KEY_END,
        K::PageDown => KEY_PGDN,
        K::Insert => KEY_INS,
        K::Delete => KEY_DEL,
        K::Kp5 => KEY_KP5,
        K::KpMultiply => KEY_KPSTAR,
        K::KpPlus => KEY_KPPLUS,
        K::KpMinus => KEY_KPMINUS,
        K::PrintScreen => KEY_PRTSCR,
        K::Kp8 => KEY_UPARROW,
        K::Kp2 => KEY_DOWNARROW,
        K::Kp4 => KEY_LEFTARROW,
        K::Kp6 => KEY_RIGHTARROW,
        K::KpEquals => KEY_EQUALS,
        _ => {
            let c = k.into_i32();
            if (32..127).contains(&c) {
                (c as u8).to_ascii_lowercase() as i32
            } else {
                -1
            }
        }
    }
}

/// The SDL key that `map_key` turns into `key` (for scripted tests).
fn key_to_keycode(key: i32) -> Option<Keycode> {
    let ascii = (0..128).filter_map(Keycode::from_i32);
    let special = (0..300).filter_map(|sc| Keycode::from_i32(sc | (1 << 30)));
    ascii.chain(special).find(|&k| map_key(k) == key)
}

fn button_bit(b: MouseButton) -> i32 {
    match b {
        MouseButton::Left => 1,
        MouseButton::Right => 2,
        MouseButton::Middle => 4,
        MouseButton::X1 => 8,
        MouseButton::X2 => 16,
        _ => 0,
    }
}

impl Platform for SdlPlatform {
    fn poll_events(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        let mut dx = 0;
        let mut dy = 0;
        let mut mouse_changed = false;
        let mut buttons = 0;
        let pending: Vec<SdlEvent> = self.events.poll_iter().collect();
        for e in pending {
            match e {
                SdlEvent::Quit { .. } => out.push(Event::Quit),
                SdlEvent::KeyDown { keycode: Some(k), .. } => {
                    let key = map_key(k);
                    if key >= 0 {
                        out.push(Event::KeyDown(key));
                    }
                }
                SdlEvent::KeyUp { keycode: Some(k), .. } => {
                    let key = map_key(k);
                    if key >= 0 {
                        out.push(Event::KeyUp(key));
                    }
                }
                SdlEvent::MouseMotion { xrel, yrel, .. } => {
                    if self.grabbed {
                        dx += xrel;
                        dy -= yrel;
                        mouse_changed = true;
                    }
                }
                SdlEvent::MouseButtonDown { .. } | SdlEvent::MouseButtonUp { .. } => {
                    mouse_changed = true;
                }
                SdlEvent::Window { win_event, .. } => match win_event {
                    WindowEvent::FocusLost => {
                        self.focused = false;
                        self.set_grab(false);
                    }
                    WindowEvent::FocusGained => {
                        self.focused = true;
                    }
                    _ => {}
                },
                _ => {}
            }
        }
        if mouse_changed {
            let ms = self.events.mouse_state();
            for b in [MouseButton::Left, MouseButton::Right, MouseButton::Middle, MouseButton::X1, MouseButton::X2] {
                if ms.is_mouse_button_pressed(b) {
                    buttons |= button_bit(b);
                }
            }
            out.push(Event::Mouse { buttons, dx, dy });
        }
        let g = self.want_grab && self.focused;
        self.set_grab(g);
        out
    }

    fn present(&mut self, pixels: &[u8], palette: &[u8; 768]) {
        for (i, &c) in pixels.iter().take(320 * 200).enumerate() {
            let p = c as usize * 3;
            self.rgb[i * 3] = palette[p];
            self.rgb[i * 3 + 1] = palette[p + 1];
            self.rgb[i * 3 + 2] = palette[p + 2];
        }
        let _ = self.texture.update(None, &self.rgb, 320 * 3);
        self.canvas.clear();
        let _ = self.canvas.copy(&self.texture, None, None);
        self.canvas.present();
    }

    fn sound(&mut self, cmds: Vec<SoundCmd>) {
        if let Some(dev) = &mut self.audio {
            if cmds.is_empty() {
                return;
            }
            let mut cb = dev.lock();
            for c in &cmds {
                cb.mixer.apply(c);
            }
        }
    }

    fn grab_mouse(&mut self, grab: bool) {
        self.want_grab = grab;
        let g = grab && self.focused;
        self.set_grab(g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::sound::SfxData;
    use std::sync::Arc;

    #[test]
    fn key_round_trip() {
        for k in [KEY_BACKSPACE, KEY_ESCAPE, KEY_ENTER, KEY_TAB, KEY_F2, KEY_RCTRL, KEY_UPARROW, b'a' as i32, b'=' as i32, b' ' as i32] {
            let kc = key_to_keycode(k).expect("keycode");
            assert_eq!(map_key(kc), k);
        }
    }

    #[test]
    fn volumes() {
        assert_eq!(side_volumes(127, 128), (126, 128));
        assert_eq!(side_volumes(64, 0), (128, 0));
    }

    #[test]
    fn mixer_plays_and_ends() {
        let mut cb = MixCallback { mixer: Mixer::new() };
        let data = SfxData { rate: 11025, samples: Arc::new(vec![255u8; 100]) };
        cb.mixer.apply(&SoundCmd::Start { channel: 0, data, vol: 127, sep: 128, pitch: 128 });
        let mut out = vec![0i16; 2048];
        cb.callback(&mut out);
        assert!(out[0] > 0 && out[1] > 0);
        // 100 samples at 11025 -> about 400 output frames
        assert_eq!(out[2 * 1000], 0);
        assert!(cb.mixer.channels[0].samples.is_none());
    }

    #[test]
    fn init_dummy() {
        std::env::set_var("SDL_VIDEODRIVER", "dummy");
        std::env::set_var("SDL_AUDIODRIVER", "dummy");
        match SdlPlatform::new(1, false, "test", true) {
            Ok(mut p) => {
                p.present(&vec![0u8; 64000], &[0u8; 768]);
                let _ = p.poll_events();
                p.sound(vec![SoundCmd::Stop { channel: 3 }]);
            }
            Err(e) => eprintln!("SDL init failed in test environment: {}", e),
        }
    }
}
