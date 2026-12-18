//! Platform layer: the SDL2 window/input/audio front end and a headless scripted runner for tests.
use crate::engine::Engine;
use crate::event::*;
use crate::video::{SCREENHEIGHT, SCREENWIDTH};
use crate::Args;
use std::time::{Duration, Instant};

/// Program end: recording, settings, message (01 §7.1, 12 §2).
fn finish(eng: &mut Engine, start: Instant) -> ! {
    eng.game.finish_recording();
    eng.save_config();
    if std::env::var("UMBRA_DEBUG").is_ok() { eprintln!("finish endoom={} req={:?}", eng.show_endoom, eng.game.demo.exit_request); }
    if eng.show_endoom && eng.game.demo.exit_request.is_none() {
        // ENDOOM (01 §7.1): 80x25 character cells, shown as plain text on the terminal
        if let Some(i) = eng.game.wad.check("ENDOOM") {
            let d = eng.game.wad.data(i);
            for row in 0..25 {
                let line: String = (0..80).map(|c| { let b = d.get((row * 80 + c) * 2).copied().unwrap_or(32); if (32..127).contains(&b) { b as char } else { ' ' } }).collect();
                println!("{}", line.trim_end());
            }
        }
    }
    if let Some(m) = eng.game.demo.exit_request.take() {
        let realtics = (start.elapsed().as_millis() * 35 / 1000) as i64;
        let m = m.replace("{REALTICS}", &realtics.to_string());
        if !m.is_empty() { println!("{}", m); }
    }
    std::process::exit(0);
}

fn key_by_name(s: &str) -> i32 {
    match s.to_ascii_lowercase().as_str() {
        "up" => KEY_UPARROW, "down" => KEY_DOWNARROW, "left" => KEY_LEFTARROW, "right" => KEY_RIGHTARROW,
        "esc" | "escape" => KEY_ESCAPE, "enter" => KEY_ENTER, "tab" => KEY_TAB, "space" => b' ' as i32,
        "ctrl" => KEY_RCTRL, "shift" => KEY_RSHIFT, "alt" => KEY_RALT, "backspace" => KEY_BACKSPACE, "pause" => KEY_PAUSE,
        "f1" => KEY_F1, "f2" => KEY_F2, "f3" => KEY_F3, "f4" => KEY_F4, "f5" => KEY_F5, "f6" => KEY_F6, "f7" => KEY_F7,
        "f8" => KEY_F8, "f9" => KEY_F9, "f10" => KEY_F10, "f11" => KEY_F11, "f12" => KEY_F12, "minus" => b'-' as i32, "equals" => b'=' as i32,
        t if t.chars().count() == 1 => t.chars().next().unwrap() as i32,
        t => t.parse().unwrap_or(0),
    }
}

/// Script lines: `<tic> down|up|tap <key>`, `<tic> type <text>`, `<tic> mouse <dx> <dy> <buttons>`, `<tic> shot <file.png>`, `<tic> quit`,
/// `<tic> exec <cmd...>` (debug hooks, see Engine::script_exec).
struct Script { items: Vec<(i32, Vec<String>)> }
impl Script {
    fn load(path: &str) -> Script {
        let text = std::fs::read_to_string(path).unwrap_or_else(|_| crate::fatal(&format!("can't read script {}", path)));
        let mut items = Vec::new();
        for l in text.lines() {
            let l = l.trim();
            if l.is_empty() || l.starts_with('#') { continue; }
            let w: Vec<String> = l.split_whitespace().map(|s| s.to_string()).collect();
            if let Ok(t) = w[0].parse::<i32>() { items.push((t, w[1..].to_vec())); }
        }
        Script { items }
    }
}

/// Feed the script entries of one time step. Returns true for `quit`.
fn script_step(eng: &mut Engine, s: &Script, step: i32, pending_up: &mut Vec<(i32, i32)>, shots: &mut Vec<String>) -> bool {
    for (when, k) in pending_up.iter() { if *when == step { eng.post_event(Event::KeyUp(*k)); } }
    pending_up.retain(|(w, _)| *w > step);
    let mut quit = false;
    for (_, w) in s.items.iter().filter(|(t, _)| *t == step) {
        match w[0].as_str() {
            "down" => eng.post_event(Event::KeyDown(key_by_name(&w[1]))),
            "up" => eng.post_event(Event::KeyUp(key_by_name(&w[1]))),
            "tap" => { let k = key_by_name(&w[1]); eng.post_event(Event::KeyDown(k)); pending_up.push((step + 1, k)); }
            "type" => { for c in w[1..].join(" ").chars() { eng.post_event(Event::KeyDown(c as i32)); eng.post_event(Event::KeyUp(c as i32)); } }
            "mouse" => eng.post_event(Event::Mouse { dx: w[1].parse().unwrap_or(0), dy: w[2].parse().unwrap_or(0), buttons: w.get(3).and_then(|b| b.parse().ok()).unwrap_or(0) }),
            "shot" => shots.push(w[1].clone()),
            "quit" => quit = true,
            _ => eng.script_exec(w),
        }
    }
    quit
}

/// Runs one tic per step with no clock: deterministic. Used for tests (scripted input) and -timedemo -nodraw.
pub fn run_headless(eng: &mut Engine, args: &Args) {
    let start = Instant::now();
    let script = args.val("-script").map(|p| Script::load(&p));
    let maxtics: i64 = args.val("-tics").and_then(|s| s.parse().ok()).unwrap_or(i64::MAX);
    let mut step: i32 = 0;
    let mut pending_up: Vec<(i32, i32)> = Vec::new();
    loop {
        if step as i64 >= maxtics { break; }
        let mut shots = Vec::new();
        if let Some(sc) = &script { if script_step(eng, sc, step, &mut pending_up, &mut shots) { finish(eng, start); } }
        eng.process_events();
        eng.menu_ticker();
        let cmd = eng.build_ticcmd();
        eng.run_tic(cmd);
        if eng.game.demo.exit_request.is_some() || eng.quit_now || eng.quit_at.is_some() { finish(eng, start); }
        if !eng.nodraw {
            if eng.display() { while !eng.melt_step(1) {} }
        }
        for s in shots { eng.write_png(&s); println!("tic {}: wrote {}", step, s); }
        step += 1;
    }
    finish(eng, start);
}

fn sdl_key(k: sdl2::keyboard::Keycode) -> Option<i32> {
    use sdl2::keyboard::Keycode as K;
    Some(match k {
        K::Right => KEY_RIGHTARROW, K::Left => KEY_LEFTARROW, K::Up => KEY_UPARROW, K::Down => KEY_DOWNARROW,
        K::Escape => KEY_ESCAPE, K::Return | K::KpEnter => KEY_ENTER, K::Tab => KEY_TAB, K::Backspace => KEY_BACKSPACE,
        K::Pause => KEY_PAUSE, K::LShift | K::RShift => KEY_RSHIFT, K::LCtrl | K::RCtrl => KEY_RCTRL, K::LAlt | K::RAlt => KEY_RALT,
        K::F1 => KEY_F1, K::F2 => KEY_F2, K::F3 => KEY_F3, K::F4 => KEY_F4, K::F5 => KEY_F5, K::F6 => KEY_F6, K::F7 => KEY_F7,
        K::F8 => KEY_F8, K::F9 => KEY_F9, K::F10 => KEY_F10, K::F11 => KEY_F11, K::F12 => KEY_F12,
        K::Home => KEY_HOME, K::End => KEY_END, K::PageUp => KEY_PGUP, K::PageDown => KEY_PGDN, K::Insert => KEY_INS, K::Delete => KEY_DEL,
        K::CapsLock => KEY_CAPSLOCK, K::ScrollLock => KEY_SCRLCK, K::PrintScreen => KEY_PRTSCR,
        K::KpPlus => KEYP_PLUS, K::KpMinus => KEYP_MINUS, K::KpMultiply => KEYP_MULTIPLY, K::Kp5 => KEYP_5,
        K::Kp8 => KEY_UPARROW, K::Kp2 => KEY_DOWNARROW, K::Kp4 => KEY_LEFTARROW, K::Kp6 => KEY_RIGHTARROW,
        other => {
            let c = other.into_i32();
            if (32..127).contains(&c) { (c as u8).to_ascii_lowercase() as i32 } else { return None; }
        }
    })
}

struct Audio { mixer: std::sync::Arc<std::sync::Mutex<crate::sound::mixer::Mixer>> }
impl sdl2::audio::AudioCallback for Audio {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        match self.mixer.lock() { Ok(mut m) => m.fill(out), Err(_) => out.iter_mut().for_each(|s| *s = 0) }
    }
}

pub fn run_sdl(eng: &mut Engine, args: &Args) {
    eng.show_endoom = true;
    let start = Instant::now();
    let sdl = sdl2::init().unwrap_or_else(|e| crate::fatal(&format!("SDL: {}", e)));
    let video = sdl.video().unwrap_or_else(|e| crate::fatal(&format!("SDL video: {}", e)));
    let scale: u32 = args.val("-scale").and_then(|s| s.parse().ok()).unwrap_or(3);
    let window = video.window("Umbra", SCREENWIDTH as u32 * scale, SCREENHEIGHT as u32 * scale * 6 / 5).position_centered().resizable().build()
        .unwrap_or_else(|e| crate::fatal(&format!("SDL window: {}", e)));
    let mut canvas = window.into_canvas().present_vsync().build().unwrap_or_else(|e| crate::fatal(&format!("SDL canvas: {}", e)));
    canvas.set_logical_size(SCREENWIDTH as u32 * 4, SCREENHEIGHT as u32 * 4 * 6 / 5).ok();
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, SCREENWIDTH as u32, SCREENHEIGHT as u32).unwrap();
    let mut rgb = vec![0u8; SCREENWIDTH * SCREENHEIGHT * 3];
    // audio
    let _audio_dev = if eng.game.sound.is_enabled() {
        sdl.audio().ok().and_then(|a| {
            let spec = sdl2::audio::AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
            let mixer = eng.game.sound.mixer();
            let dev = a.open_playback(None, &spec, |s| { let _ = s; Audio { mixer } }).ok()?;
            eng.game.sound.set_output_rate(dev.spec().freq as u32);
            dev.resume();
            Some(dev)
        })
    } else { None };
    // joystick (01 §2.1): the first one found
    let joy_sys = sdl.joystick().ok();
    let _joy = joy_sys.as_ref().filter(|_| eng.config.get("use_joystick") != 0).and_then(|j| if j.num_joysticks().unwrap_or(0) > 0 { j.open(0).ok() } else { None });
    let mut joy_state = (0i32, 0i32, 0i32); // buttons, x, y
    let mut pump = sdl.event_pump().unwrap();
    let mouse = sdl.mouse();
    let grab = !args.has("-nograb");
    let timedemo = eng.game.demo.timedemo;
    let script = args.val("-script").map(|p| Script::load(&p));
    let t0 = Instant::now();
    let now_step = || (t0.elapsed().as_millis() * 35 / 1000) as i64;
    let mut last_step: i64 = -1;
    let mut queue: std::collections::VecDeque<crate::game::types::TicCmd> = Default::default();
    let mut focus = true;
    let mut present = |eng: &Engine, canvas: &mut sdl2::render::WindowCanvas, tex: &mut sdl2::render::Texture, rgb: &mut Vec<u8>| {
        eng.rgb_frame(rgb, 3);
        tex.update(None, rgb, SCREENWIDTH * 3).ok();
        canvas.clear();
        canvas.copy(tex, None, None).ok();
        canvas.present();
    };
    let mut steps_done: i32 = 0;
    let mut pending_up: Vec<(i32, i32)> = Vec::new();
    loop {
        // window events -> reports
        let mut mdx = 0; let mut mdy = 0; let mut moved = false;
        for ev in pump.poll_iter() {
            use sdl2::event::{Event as E, WindowEvent};
            match ev {
                E::Quit { .. } => { eng.menu.window_close(&mut eng.game); eng.quit_now = true; }
                E::Window { win_event: WindowEvent::FocusGained, .. } => focus = true,
                E::Window { win_event: WindowEvent::FocusLost, .. } => focus = false,
                E::KeyDown { keycode: Some(k), repeat, .. } => { if let Some(c) = sdl_key(k) { let _ = repeat; eng.post_event(Event::KeyDown(c)); } }
                E::KeyUp { keycode: Some(k), .. } => { if let Some(c) = sdl_key(k) { eng.post_event(Event::KeyUp(c)); } }
                E::MouseMotion { xrel, yrel, .. } => { mdx += xrel; mdy += yrel; moved = true; }
                E::MouseButtonDown { .. } | E::MouseButtonUp { .. } => moved = true,
                E::JoyAxisMotion { axis_idx, value, .. } => {
                    let v = if value < -8000 { -1 } else if value > 8000 { 1 } else { 0 };
                    if axis_idx == 0 { joy_state.1 = v; } else if axis_idx == 1 { joy_state.2 = v; }
                    eng.post_event(Event::Joystick { buttons: joy_state.0, x: joy_state.1, y: joy_state.2 });
                }
                E::JoyButtonDown { button_idx, .. } => {
                    joy_state.0 |= 1 << (button_idx & 31);
                    eng.post_event(Event::Joystick { buttons: joy_state.0, x: joy_state.1, y: joy_state.2 });
                }
                E::JoyButtonUp { button_idx, .. } => {
                    joy_state.0 &= !(1 << (button_idx & 31));
                    eng.post_event(Event::Joystick { buttons: joy_state.0, x: joy_state.1, y: joy_state.2 });
                }
                _ => {}
            }
        }
        let want_grab = grab && focus && !eng.menu.is_active() && eng.game.gamestate == crate::game::GameState::Level && !eng.game.paused;
        mouse.set_relative_mouse_mode(want_grab);
        if moved {
            let st = pump.mouse_state();
            let b = (st.left() as i32) | ((st.right() as i32) << 1) | ((st.middle() as i32) << 2);
            let (dx, dy) = if want_grab { (mdx * 4, if args.has("-novert") { 0 } else { -mdy * 4 }) } else { (0, 0) };
            eng.post_event(Event::Mouse { buttons: b, dx, dy });
        }
        if let Some(t) = eng.quit_at { if Instant::now() >= t { eng.quit_now = true; } }
        if eng.quit_now { finish(eng, start); }

        if eng.melting {
            let s = now_step();
            if s > last_step {
                let n = (s - last_step) as i32;
                last_step = s;
                eng.melt_step(n);
                present(eng, &mut canvas, &mut tex, &mut rgb);
            } else { std::thread::sleep(Duration::from_millis(1)); }
            continue;
        }
        // new time steps: reports, menu animation, one command each (01 §3.5)
        let s = if timedemo { last_step + 1 } else { now_step() };
        while last_step < s {
            last_step += 1;
            if let Some(sc) = &script {
                let mut shots = Vec::new();
                if script_step(eng, sc, steps_done, &mut pending_up, &mut shots) { eng.quit_now = true; }
                for s in shots { eng.write_png(&s); }
            }
            steps_done += 1;
            eng.process_events();
            eng.menu_ticker();
            if queue.len() < 3 { let c = eng.build_ticcmd(); queue.push_back(c); }
            if timedemo { break; }
        }
        if queue.is_empty() { std::thread::sleep(Duration::from_millis(1)); continue; }
        while let Some(c) = queue.pop_front() {
            eng.run_tic(c);
            if eng.game.demo.exit_request.is_some() { finish(eng, start); }
        }
        eng.update_sound();
        let melt = eng.display();
        present(eng, &mut canvas, &mut tex, &mut rgb);
        if melt { last_step = now_step(); }
    }
}
