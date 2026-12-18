//! SDL2 window, keyboard/mouse and audio output.
use crate::app::Event;
use crate::defs::*;
use crate::game::*;
use sdl2::keyboard::Scancode as S;
use std::collections::VecDeque;

fn map_scancode(s: S) -> Option<usize> {
    Some(match s {
        S::Escape => 1, S::Num1 => 2, S::Num2 => 3, S::Num3 => 4, S::Num4 => 5, S::Num5 => 6, S::Num6 => 7, S::Num7 => 8,
        S::Num8 => 9, S::Num9 => 10, S::Num0 => 11, S::Minus => 12, S::Equals => 13, S::Backspace => 14, S::Tab => 15,
        S::Q => 16, S::W => 17, S::E => 18, S::R => 19, S::T => 20, S::Y => 21, S::U => 22, S::I => 23, S::O => 24, S::P => 25,
        S::LeftBracket => 26, S::RightBracket => 27, S::Return | S::KpEnter => 28, S::LCtrl | S::RCtrl => 29,
        S::A => 30, S::S => 31, S::D => 32, S::F => 33, S::G => 34, S::H => 35, S::J => 36, S::K => 37, S::L => 38,
        S::Semicolon => 39, S::Apostrophe => 40, S::Grave => 41, S::LShift | S::RShift => 54, S::Backslash => 43,
        S::Z => 44, S::X => 45, S::C => 46, S::V => 47, S::B => 48, S::N => 49, S::M => 50, S::Comma => 51, S::Period => 52,
        S::Slash => 53, S::KpMultiply => 55, S::LAlt | S::RAlt => 56, S::Space => 57, S::CapsLock => 58,
        S::F1 => 59, S::F2 => 60, S::F3 => 61, S::F4 => 62, S::F5 => 63, S::F6 => 64, S::F7 => 65, S::F8 => 66, S::F9 => 67, S::F10 => 68,
        S::Pause => 69, S::ScrollLock => 70, S::Home => 71, S::Up => 72, S::PageUp => 73, S::KpMinus => 74, S::Left => 75,
        S::Kp5 => 76, S::Right => 77, S::KpPlus => 78, S::End => 79, S::Down => 80, S::PageDown => 81, S::Insert => 82,
        S::Delete => 83, S::F11 => 87, S::F12 => 88, S::PrintScreen => 126,
        _ => return None,
    })
}

pub fn run_sdl(g: &mut Game) {
    let fail = |what: &str, e: String| eprintln!("{}: {} (running without a window)", what, e);
    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("SDL_VIDEODRIVER").is_none() {
        return fail("SDL", "no display".into());
    }
    sdl2::hint::set("SDL_NO_SIGNAL_HANDLERS", "1");
    let sdl = match sdl2::init() { Ok(s) => s, Err(e) => return fail("SDL", e) };
    let video = match sdl.video() { Ok(v) => v, Err(e) => return fail("SDL video", e) };
    let window = match video.window("Ironhell", 960, 600).position_centered().resizable().build() {
        Ok(w) => w, Err(e) => return fail("SDL window", e.to_string()),
    };
    let mut canvas = match window.into_canvas().build() { Ok(c) => c, Err(e) => return fail("SDL canvas", e.to_string()) };
    canvas.set_logical_size(320, 200).ok();
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, 320, 200)
        .unwrap_or_else(|e| crate::fatal(&format!("SDL texture: {}", e)));
    let audio = sdl.audio().ok().and_then(|a| {
        let spec = sdl2::audio::AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
        a.open_queue::<i16, _>(None, &spec).ok()
    });
    let audio = if g.platform.nosfx { None } else { audio };
    if let Some(q) = &audio {
        g.sound.output_rate = q.spec().freq as u32;
        g.sound.enabled = true;
        q.resume();
    }
    let mut pump = sdl.event_pump().unwrap_or_else(|e| crate::fatal(&format!("SDL events: {}", e)));
    let mouse = sdl.mouse();
    let mut grabbed = false;
    let mut queue: VecDeque<TicCmd> = VecDeque::new();
    let mut lasttime = crate::now_tics();
    let mut first = true;
    let mut mixbuf: Vec<i16> = Vec::new();

    let mut present = |g: &mut Game, pixels: &[u8], canvas: &mut sdl2::render::WindowCanvas, tex: &mut sdl2::render::Texture| {
        let rgb = g.screen_rgb(pixels);
        tex.update(None, &rgb, 320 * 3).ok();
        canvas.clear();
        canvas.copy(tex, None, None).ok();
        canvas.present();
    };
    let feed_audio = |g: &mut Game, mixbuf: &mut Vec<i16>| {
        if let Some(q) = &audio {
            let want = (g.sound.output_rate as usize / 35) * 3 * 2 * 2;
            let have = q.size() as usize;
            if have < want {
                mixbuf.clear();
                let frames = (want - have) / 4;
                g.mix_sound(frames, mixbuf);
                q.queue_audio(mixbuf).ok();
            }
        }
    };

    loop {
        // new time steps: reports, menu animation, one command each (01 §3.5)
        loop {
            let now = crate::now_tics();
            let mut steps = now - lasttime;
            lasttime = now;
            while steps > 0 {
                steps -= 1;
                for ev in pump.poll_iter() {
                    use sdl2::event::Event as E;
                    match ev {
                        E::Quit { .. } => {
                            if matches!(g.ui.menu.message, Some((_, crate::menu::Ask::Quit))) { crate::finish("", 0); }
                            g.close_window_request();
                        }
                        E::KeyDown { scancode: Some(s), repeat: false, .. } => {
                            if let Some(k) = map_scancode(s) { g.responder(Event::KeyDown(k)); }
                        }
                        E::KeyUp { scancode: Some(s), .. } => {
                            if let Some(k) = map_scancode(s) { g.responder(Event::KeyUp(k)); }
                        }
                        E::MouseButtonDown { .. } if !grabbed && g.gamestate == GameState::Level && !g.menuactive => {
                            grabbed = true;
                            mouse.set_relative_mouse_mode(true);
                        }
                        _ => {}
                    }
                }
                if grabbed && (g.menuactive || g.gamestate != GameState::Level || g.paused) {
                    grabbed = false;
                    mouse.set_relative_mouse_mode(false);
                }
                if grabbed {
                    let ms = pump.relative_mouse_state();
                    let b = [ms.left(), ms.right(), ms.middle()];
                    g.responder(Event::Mouse { buttons: b, dx: ms.x() * 4, dy: -ms.y() * 4 });
                }
                g.m_ticker();
                if queue.len() <= 2 { let c = g.build_ticcmd(); queue.push_back(c); }
            }
            if !queue.is_empty() { break; }
            feed_audio(g, &mut mixbuf);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        g.rt_run_tics(&mut queue);
        if first { first = false; continue; }
        g.update_sounds();
        feed_audio(g, &mut mixbuf);
        if g.d_display() {
            // melt: real time steps, no tics, no input
            let mut out = Vec::new();
            let mut last = crate::now_tics();
            let mut steps = 1;
            loop {
                let done = g.melt_step(steps, &mut out);
                let saved = std::mem::replace(&mut g.r.screen, out.clone());
                g.m_drawer();
                let shown = std::mem::replace(&mut g.r.screen, saved);
                present(g, &shown, &mut canvas, &mut tex);
                feed_audio(g, &mut mixbuf);
                if done { break; }
                loop {
                    let now = crate::now_tics();
                    if now > last { steps = (now - last) as i32; last = now; break; }
                    std::thread::sleep(std::time::Duration::from_millis(2));
                }
                for _ in pump.poll_iter() {}
            }
            lasttime = crate::now_tics();
        }
        g.dev_dots(crate::now_tics());
        let scr = g.r.screen.clone();
        present(g, &scr, &mut canvas, &mut tex);
        g.rt_after_display();
        if g.ui.menu.quit_pending {
            let end = std::time::Instant::now() + std::time::Duration::from_millis(1500);
            while std::time::Instant::now() < end {
                feed_audio(g, &mut mixbuf);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            crate::finish("", 0);
        }
    }
}
