//! The SDL2 window: input, timing at 35 tics per second, showing the pictures.
use crate::driver::{load_script, Driver};
use crate::game::flow::Args;
use crate::game::Event;
use sdl2::event::Event as SEvent;
use sdl2::keyboard::Scancode as S;
use sdl2::pixels::PixelFormatEnum;

/// SDL scancode to the keyboard numbers of chapter 01 §8.1.
fn dos_scancode(s: S) -> Option<i32> {
    Some(match s {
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
        _ => return None,
    })
}

pub fn run(args: Args) -> i32 {
    let mut d = match Driver::new(args.clone()) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error: {}", e);
            return 1;
        }
    };
    let shotdir = args.value("-shotdir").unwrap_or_else(|| "out".into());
    let script = match args.value("-script") {
        Some(p) => load_script(&p).unwrap_or_default(),
        None => vec![],
    };
    let sdl = match sdl2::init() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("SDL: {}", e);
            return 1;
        }
    };
    let video = sdl.video().unwrap();
    let title = "Overhead — a top-down engine";
    let window = video.window(title, 1280, 800).resizable().position_centered().build().unwrap();
    let mut canvas = window.into_canvas().accelerated().present_vsync().build().unwrap_or_else(|_| {
        video.window(title, 1280, 800).resizable().build().unwrap().into_canvas().software().build().unwrap()
    });
    let _ = canvas.set_logical_size(640, 480);
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, 640, 400).unwrap();
    sdl.mouse().set_relative_mouse_mode(true);
    let mut pump = sdl.event_pump().unwrap();
    d.melts_enabled = !d.g.timedemo && !args.has("-nomelt");
    let nosound = args.has("-nosound") || d.g.nodraw;
    let nosfx = args.has("-nosfx");
    // the first joystick, if any (only used when use_joystick is set)
    let joy_sys = sdl.joystick().ok();
    let _joy = joy_sys.as_ref().and_then(|j| if j.num_joysticks().unwrap_or(0) > 0 { j.open(0).ok() } else { None });
    let mut joy_state = (0i32, 0i32, 0i32);
    let nomusic = args.has("-nomusic");
    let mixer = std::sync::Arc::new(std::sync::Mutex::new(crate::audio::Mixer::new(&d.g.wad, 44100)));
    let _audio_dev = if nosound { None } else { super::audio::open_audio(&sdl, mixer.clone()).ok() };
    let timedemo = d.g.timedemo;
    let start = std::time::Instant::now();
    let mut laststep: i64 = -1;
    let mut buttons = 0i32;
    let mut si = 0;
    let mut step_count: i64 = 0;
    let mut mouse_acc = (0i32, 0i32);
    'main: loop {
        // reports
        for ev in pump.poll_iter() {
            match ev {
                SEvent::Quit { .. } => {
                    d.event(Event::Quit);
                }
                SEvent::KeyDown { scancode: Some(s), repeat, .. } => {
                    if let Some(k) = dos_scancode(s) {
                        if !repeat || true {
                            d.event(Event::KeyDown(k));
                        }
                    }
                }
                SEvent::KeyUp { scancode: Some(s), .. } => {
                    if let Some(k) = dos_scancode(s) {
                        d.event(Event::KeyUp(k));
                    }
                }
                SEvent::MouseMotion { xrel, yrel, .. } => {
                    mouse_acc.0 += xrel;
                    mouse_acc.1 += yrel;
                }
                SEvent::MouseButtonDown { mouse_btn, .. } | SEvent::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn {
                        sdl2::mouse::MouseButton::Left => 1,
                        sdl2::mouse::MouseButton::Right => 2,
                        sdl2::mouse::MouseButton::Middle => 4,
                        _ => 0,
                    };
                    if matches!(ev, SEvent::MouseButtonDown { .. }) {
                        buttons |= bit;
                    } else {
                        buttons &= !bit;
                    }
                    d.event(Event::Mouse { buttons, dx: 0, dy: 0 });
                }
                SEvent::JoyAxisMotion { axis_idx, value, .. } if axis_idx < 2 => {
                    let v = if value > 16384 { 1 } else if value < -16384 { -1 } else { 0 };
                    if axis_idx == 0 {
                        joy_state.1 = v;
                    } else {
                        joy_state.2 = v;
                    }
                    d.event(Event::Joystick { buttons: joy_state.0, x: joy_state.1, y: joy_state.2 });
                }
                SEvent::JoyButtonDown { button_idx, .. } | SEvent::JoyButtonUp { button_idx, .. } if button_idx < 8 => {
                    let bit = 1 << button_idx;
                    if matches!(ev, SEvent::JoyButtonDown { .. }) {
                        joy_state.0 |= bit;
                    } else {
                        joy_state.0 &= !bit;
                    }
                    d.event(Event::Joystick { buttons: joy_state.0, x: joy_state.1, y: joy_state.2 });
                }
                SEvent::MouseWheel { y, .. } => {
                    if y != 0 {
                        d.g.input.next_weapon_req = if y > 0 { -1 } else { 1 };
                    }
                }
                _ => {}
            }
        }
        if mouse_acc != (0, 0) {
            // window pixels to picture pixels
            let (ww, _) = canvas.output_size().unwrap_or((1280, 800));
            let scale = (ww as f64 / 640.0).max(0.25);
            let dx = (mouse_acc.0 as f64 / scale).round() as i32;
            let dy = (mouse_acc.1 as f64 / scale).round() as i32;
            d.event(Event::Mouse { buttons, dx, dy: -dy });
            mouse_acc = (0, 0);
        }
        if d.g.quit_requested {
            break 'main;
        }

        // time steps
        let now = start.elapsed().as_millis() as i64 * 35 / 1000;
        let mut new_steps = if timedemo { 1 } else { now - laststep };
        if laststep < 0 {
            new_steps = 1;
        }
        if new_steps > 0 {
            laststep = if timedemo { laststep + 1 } else { now };
            let melting = d.melt.is_some();
            for _ in 0..(if melting { 0 } else { new_steps.min(4) }) {
                while si < script.len() && script[si].step <= step_count {
                    let it = &script[si];
                    d.script_item(it, &shotdir);
                    si += 1;
                }
                d.time_step();
                step_count += 1;
            }
            if !d.run_waiting() {
                break 'main;
            }
            if d.g.quit_requested {
                break 'main;
            }
            if !melting {
                // no sound changes while the screen melts (chapter 11 §4)
                d.g.update_sounds();
                let cmds: Vec<_> = d
                    .g
                    .snd
                    .take_commands()
                    .into_iter()
                    .filter(|c| {
                        use crate::game::sound::SoundCmd::*;
                        match c {
                            Start { .. } | Update { .. } | Stop { .. } => !nosfx,
                            _ => !nomusic,
                        }
                    })
                    .collect();
                if let Ok(mut m) = mixer.lock() {
                    m.apply(cmds);
                }
            }
            if !d.g.nodraw {
                let pal = match d.melt_step(if melting { new_steps as i32 } else { 0 }) {
                    Some(p) if melting => p,
                    _ => d.draw(),
                };
                let rgb = d.rgb(pal);
                let _ = tex.update(None, &rgb, 640 * 3);
                canvas.set_draw_color(sdl2::pixels::Color::RGB(0, 0, 0));
                canvas.clear();
                // 640×400 shown with the 4:3 aspect of the original screen
                let _ = canvas.copy(&tex, None, Some(sdl2::rect::Rect::new(0, 0, 640, 480)));
                canvas.present();
            }
        } else {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    d.shutdown()
}
