//! The window: SDL2 picture, keyboard, mouse and sound. Game and drawing know nothing of it.
use doomrs::game::flow::Event;
use doomrs::game::Game;
use doomrs::startup::Args;
use doomrs::ui::display::Display;
use sdl2::audio::{AudioQueue, AudioSpecDesired};
use sdl2::event::Event as SdlEvent;
use sdl2::keyboard::Scancode as S;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use std::time::{Duration, Instant};

/// SDL scan code to the keyboard numbers of chapter 01 §8.1
fn doom_key(sc: S) -> u8 {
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

pub fn run(args: &Args, g: &mut Game, script: Vec<(i64, Event)>) {
    let shots: Vec<i64> = args.value("-shots").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let maxtics = args.value("-maxtics").and_then(|v| v.parse::<i64>().ok());
    let mut si = 0usize;
    let mut ticks = 0i64;
    let cfgpath = args.value("-config").unwrap_or("default.cfg").to_string();
    doomrs::config::load(g, &cfgpath);
    let sdl = sdl2::init().unwrap_or_else(|e| doomrs::fatal(&format!("SDL: {}", e)));
    let video = sdl.video().unwrap_or_else(|e| doomrs::fatal(&format!("SDL video: {}", e)));
    let window = video
        .window("Gloam", 1280, 960)
        .position_centered()
        .resizable()
        .build()
        .unwrap_or_else(|e| doomrs::fatal(&format!("SDL window: {}", e)));
    let mut canvas = window.into_canvas().build().unwrap_or_else(|e| doomrs::fatal(&format!("SDL canvas: {}", e)));
    // pixels are 1.2 times as high as wide
    canvas.set_logical_size(640, 480).ok();
    let tc = canvas.texture_creator();
    let mut tex320 = tc.create_texture_streaming(PixelFormatEnum::RGB24, 320, 200).unwrap();
    let mut tex640 = tc.create_texture_streaming(PixelFormatEnum::RGB24, 640, 400).unwrap();
    let mut pump = sdl.event_pump().unwrap();
    if g.ctl.use_mouse {
        sdl.mouse().set_relative_mouse_mode(true);
    }
    let audio = sdl.audio().ok();
    let rate = 44100;
    let queue: Option<AudioQueue<i16>> = audio.as_ref().and_then(|a| {
        let spec = AudioSpecDesired { freq: Some(rate), channels: Some(2), samples: Some(512) };
        a.open_queue(None, &spec).ok()
    });
    if let Some(q) = &queue {
        q.resume();
    }
    let nolimit = args.has("-timedemo");
    let start = Instant::now();
    let step_now = |s: &Instant| -> i64 { (s.elapsed().as_millis() as i64) * 35 / 1000 };
    let mut disp = Display::new();
    let mut last_step = 0i64;
    let mut buttons = 0i32;
    let (mut mdx, mut mdy) = (0i32, 0i32);
    let mut mouse_report = false;
    let mut quit_at: Option<i64> = None;
    let mut melt_last = 0i64;
    let mut close_requested = false;
    'main: loop {
        // input reports
        let mut pending: Vec<Event> = vec![];
        for e in pump.poll_iter() {
            match e {
                SdlEvent::Quit { .. } => close_requested = true,
                SdlEvent::KeyDown { scancode: Some(sc), repeat, .. } => {
                    let k = doom_key(sc);
                    if k != 0 && (!repeat || g.ui.menuactive || g.ui.hu.chat_on) {
                        pending.push(Event::KeyDown(k));
                    }
                }
                SdlEvent::KeyUp { scancode: Some(sc), .. } => {
                    let k = doom_key(sc);
                    if k != 0 {
                        pending.push(Event::KeyUp(k));
                    }
                }
                SdlEvent::MouseMotion { xrel, yrel, .. } if g.ctl.use_mouse => {
                    mdx += xrel;
                    mdy -= yrel;
                    mouse_report = true;
                }
                SdlEvent::MouseButtonDown { mouse_btn, .. } | SdlEvent::MouseButtonUp { mouse_btn, .. } if g.ctl.use_mouse => {
                    let bit = match mouse_btn {
                        MouseButton::Left => 1,
                        MouseButton::Right => 2,
                        MouseButton::Middle => 4,
                        MouseButton::X1 => 8,
                        MouseButton::X2 => 16,
                        _ => 0,
                    };
                    if matches!(e, SdlEvent::MouseButtonDown { .. }) {
                        buttons |= bit;
                    } else {
                        buttons &= !bit;
                    }
                    mouse_report = true;
                }
                _ => {}
            }
        }
        if close_requested {
            close_requested = false;
            if g.window_close() {
                break 'main;
            }
        }
        if disp.melting() {
            let now = step_now(&start);
            let steps = (now - melt_last).max(1) as i32;
            melt_last = now;
            disp.melt_step(g, steps);
            present(&disp, g, &mut canvas, &mut tex320, &mut tex640);
            std::thread::sleep(Duration::from_millis(5));
            last_step = step_now(&start);
            continue;
        }
        let now = if nolimit { last_step + 1 } else { step_now(&start) };
        if now <= last_step {
            for ev in pending {
                g.process_event(ev);
            }
            std::thread::sleep(Duration::from_millis(1));
            continue;
        }
        // one command per new time step, at most 3
        let mut n = 0;
        while last_step < now && n < 3 {
            for ev in pending.drain(..) {
                g.process_event(ev);
            }
            while si < script.len() && script[si].0 <= ticks {
                g.process_event(script[si].1);
                si += 1;
            }
            ticks += 1;
            if mouse_report {
                g.process_event(Event::Mouse(buttons as u8, mdx, mdy));
                mdx = 0;
                mdy = 0;
                mouse_report = false;
            }
            g.m_ticker();
            let cmd = g.build_ticcmd();
            let cp = g.consoleplayer;
            g.netcmds[cp] = cmd;
            g.ticker();
            g.gametic += 1;
            last_step += 1;
            n += 1;
            if g.ui.quit_delay > 0 && quit_at.is_none() {
                quit_at = Some(last_step + 53);
            }
        }
        last_step = now;
        if g.quit_requested {
            break;
        }
        if let Some(q) = quit_at {
            if last_step >= q {
                break;
            }
        }
        g.update_sounds();
        if let Some(q) = &queue {
            while (q.size() as usize) / 4 < 2048 {
                let mut buf = vec![0i16; 1024 * 2];
                g.snd.mix(&mut buf, rate as u32);
                q.queue_audio(&buf).ok();
            }
        }
        disp.draw(g, now);
        if disp.melting() {
            melt_last = step_now(&start);
            disp.melt_step(g, 1);
        }
        present(&disp, g, &mut canvas, &mut tex320, &mut tex640);
        if shots.contains(&ticks) {
            let rgb = disp.rgb(g);
            std::fs::create_dir_all("out").ok();
            let _ = std::fs::write(format!("out/win{:06}.png", ticks), doomrs::png::encode_rgb(disp.out_w, disp.out_h, &rgb));
        }
        if maxtics.map(|m| ticks >= m).unwrap_or(false) {
            break;
        }
        if g.screenshot_requested {
            g.screenshot_requested = false;
            let rgb = disp.rgb(g);
            let _ = std::fs::write(format!("gloam{:05}.png", g.gametic), doomrs::png::encode_rgb(disp.out_w, disp.out_h, &rgb));
        }
    }
    doomrs::config::save(g, &cfgpath);
}

fn present<'a>(disp: &Display, g: &Game, canvas: &mut sdl2::render::Canvas<sdl2::video::Window>, t3: &mut sdl2::render::Texture<'a>, t6: &mut sdl2::render::Texture<'a>) {
    let rgb = disp.rgb(g);
    let t = if disp.out_w == 320 { t3 } else { t6 };
    t.update(None, &rgb, disp.out_w * 3).ok();
    canvas.clear();
    canvas.copy(t, None, None).ok();
    canvas.present();
}
