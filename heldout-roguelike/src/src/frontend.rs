//! The window (SDL2) and the headless runner. Only this file uses SDL2.
use crate::game::{Game, Phase};
use crate::input::*;
use crate::play::world::TicCmd;
use std::time::{Duration, Instant};

/// Test hooks for self-checks (not part of the game): DOOMRS_SCRIPT="tic:exit;tic:secret;tic:kill;tic:keys:idclev12".
fn script_hooks(g: &mut Game, script: &[(i32, String)]) {
    for (t, a) in script {
        if *t != g.w.gametic {
            continue;
        }
        let cp = g.w.consoleplayer;
        if let Some(k) = a.strip_prefix("down:") {
            g.responder(Event::KeyDown(k.parse().unwrap_or(0)), g.w.gametic);
        } else if let Some(k) = a.strip_prefix("up:") {
            g.responder(Event::KeyUp(k.parse().unwrap_or(0)), g.w.gametic);
        } else if let Some(k) = a.strip_prefix("key:") {
            let k: i32 = k.parse().unwrap_or(0);
            g.responder(Event::KeyDown(k), g.w.gametic);
            g.responder(Event::KeyUp(k), g.w.gametic);
        } else if g.phase != Phase::Level {
        } else if a == "exit" {
            g.w.exit_level();
        } else if a == "secret" {
            g.w.secret_exit_level();
        } else if a == "kill" {
            if let Some(mo) = g.w.players[cp].mo {
                g.w.damage_mobj(mo, None, None, 10000);
            }
        } else if let Some(k) = a.strip_prefix("keys:") {
            for c in k.bytes() {
                g.responder(Event::KeyDown(c as i32), 0);
                g.responder(Event::KeyUp(c as i32), 0);
            }
        }
    }
}

pub fn run_headless(g: &mut Game) {
    let mut first = true;
    let mut tics = 0;
    let script: Vec<(i32, String)> = std::env::var("DOOMRS_SCRIPT")
        .unwrap_or_default()
        .split(';')
        .filter_map(|e| e.split_once(':').map(|(t, a)| (t.parse().unwrap_or(-1), a.to_string())))
        .collect();
    loop {
        if !script.is_empty() {
            script_hooks(g, &script);
        }
        if let Some(m) = g.opts.maxtics {
            if tics >= m {
                break;
            }
        }
        let gt = g.w.gametic;
        let cmd = g.build_ticcmd();
        g.run_tic(cmd);
        tics += 1;
        if g.quit {
            break;
        }
        if !g.opts.nodraw && !first {
            g.update_sound();
            if g.display() {
                while !g.wipe_step(1) {}
            }
            g.output_picture(gt);
        }
        first = false;
    }
}

fn translate_key(k: sdl2::keyboard::Keycode) -> Option<i32> {
    use sdl2::keyboard::Keycode as K;
    Some(match k {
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
        K::LShift | K::RShift => KEY_RSHIFT,
        K::LCtrl | K::RCtrl => KEY_RCTRL,
        K::LAlt | K::RAlt => KEY_RALT,
        K::KpMinus => KEY_MINUS,
        K::KpPlus => KEY_EQUALS,
        _ => {
            let c = k.into_i32();
            if (32..127).contains(&c) {
                (c as u8).to_ascii_lowercase() as i32
            } else {
                return None;
            }
        }
    })
}

pub fn run_window(g: &mut Game) {
    let sdl = sdl2::init().unwrap_or_else(|e| crate::fatal(&e));
    let video = sdl.video().unwrap_or_else(|e| crate::fatal(&e));
    let window = video
        .window("doom-rs (roguelike)", 960, 720)
        .position_centered()
        .resizable()
        .build()
        .unwrap_or_else(|e| crate::fatal(&e.to_string()));
    let mut canvas = window.into_canvas().build().unwrap_or_else(|e| crate::fatal(&e.to_string()));
    let _ = canvas.set_logical_size(320 * 4, 240 * 4);
    let tc = canvas.texture_creator();
    let mut tex = tc
        .create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, 320, 200)
        .unwrap_or_else(|e| crate::fatal(&e.to_string()));
    let audio = sdl.audio().ok();
    let queue: Option<sdl2::audio::AudioQueue<i16>> = audio.as_ref().and_then(|a| {
        let spec = sdl2::audio::AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
        a.open_queue(None, &spec).ok()
    });
    if let Some(q) = queue.as_ref() {
        q.resume();
    }
    let mut pump = sdl.event_pump().unwrap_or_else(|e| crate::fatal(&e));
    let mouse = sdl.mouse();
    let start = Instant::now();
    let now_tic = |s: &Instant| (s.elapsed().as_millis() as u64 * 35 / 1000) as i32;
    let mut maketic_time = now_tic(&start);
    let mut waiting: Vec<TicCmd> = Vec::new();
    let mut first = true;
    let mut mbuttons = 0i32;
    let mut grabbed = false;
    let mut mixbuf: Vec<i16> = Vec::new();
    let mut tics_run = 0;
    'main: loop {
        // input
        let want_grab = g.phase == Phase::Level && !g.menu.is_active() && !g.paused && g.demoplay.is_none();
        if want_grab != grabbed {
            mouse.set_relative_mouse_mode(want_grab);
            grabbed = want_grab;
        }
        let mut mdx = 0;
        let mut mdy = 0;
        let mut mouse_ev = false;
        let rt = now_tic(&start);
        for e in pump.poll_iter() {
            use sdl2::event::Event as E;
            match e {
                E::Quit { .. } => {
                    g.quit = true;
                }
                E::KeyDown { keycode: Some(k), repeat, .. } => {
                    if let Some(d) = translate_key(k) {
                        if !repeat || g.menu.is_active() {
                            g.responder(Event::KeyDown(d), rt);
                        }
                    }
                }
                E::KeyUp { keycode: Some(k), .. } => {
                    if let Some(d) = translate_key(k) {
                        g.responder(Event::KeyUp(d), rt);
                    }
                }
                E::MouseButtonDown { mouse_btn, .. } | E::MouseButtonUp { mouse_btn, .. } => {
                    use sdl2::mouse::MouseButton as B;
                    let bit = match mouse_btn {
                        B::Left => 1,
                        B::Right => 2,
                        B::Middle => 4,
                        B::X1 => 8,
                        B::X2 => 16,
                        _ => 0,
                    };
                    if matches!(e, E::MouseButtonDown { .. }) {
                        mbuttons |= bit;
                    } else {
                        mbuttons &= !bit;
                    }
                    mouse_ev = true;
                }
                E::MouseWheel { y, .. } => {
                    // wheel = next/previous weapon
                    g.input.next_weapon_req = if y > 0 { -1 } else { 1 };
                }
                E::MouseMotion { xrel, yrel, .. } => {
                    if grabbed {
                        mdx += xrel;
                        mdy += yrel;
                        mouse_ev = true;
                    }
                }
                _ => {}
            }
        }
        if mouse_ev {
            g.responder(Event::Mouse { buttons: mbuttons, dx: mdx * 4, dy: 0 * mdy }, rt);
        }
        if g.quit {
            break;
        }
        // time steps → commands (§3.5)
        let nt = now_tic(&start);
        while maketic_time < nt {
            maketic_time += 1;
            if waiting.len() > 2 {
                continue;
            }
            g.menu.ticker();
            let c = g.build_ticcmd();
            waiting.push(c);
        }
        if waiting.is_empty() {
            std::thread::sleep(Duration::from_millis(1));
            continue;
        }
        for c in std::mem::take(&mut waiting) {
            g.run_tic(c);
            tics_run += 1;
            if g.quit {
                break 'main;
            }
            if let Some(m) = g.opts.maxtics {
                if tics_run >= m {
                    break 'main;
                }
            }
        }
        if first {
            first = false;
            continue;
        }
        g.update_sound();
        let mut melting = g.display();
        loop {
            let rgb = g.disp.rgb_frame(g.settings.gamma);
            let _ = tex.update(None, &rgb, 320 * 3);
            canvas.clear();
            let _ = canvas.copy(&tex, None, None);
            canvas.present();
            if let Some(q) = queue.as_ref() {
                if let Some(s) = g.snd.as_mut() {
                    let queued = q.size() as usize / 4;
                    let target = 2048;
                    if queued < target {
                        let frames = target - queued;
                        mixbuf.clear();
                        mixbuf.resize(frames * 2, 0);
                        s.mix(&mut mixbuf, 44100);
                        let _ = q.queue_audio(&mixbuf);
                    }
                }
            }
            if !melting {
                break;
            }
            // melt: no tics run; steps follow real time
            let t0 = now_tic(&start);
            let mut t1 = t0;
            while t1 == t0 {
                std::thread::sleep(Duration::from_millis(2));
                t1 = now_tic(&start);
            }
            for _ in pump.poll_iter() {}
            melting = !g.wipe_step(t1 - t0);
            maketic_time = t1;
        }
    }
    mouse.set_relative_mouse_mode(false);
}
