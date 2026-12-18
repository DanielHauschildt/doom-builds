// SDL2 window, keyboard, mouse and sound output; the real-time loop (spec chapter 01 §3.5).
use crate::game::*;
use crate::input::*;
use crate::sound::Mixer;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event as SdlEvent;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use std::sync::{Arc, Mutex};

struct AudioOut {
    mixer: Arc<Mutex<Mixer>>,
}

impl AudioCallback for AudioOut {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        if let Ok(mut m) = self.mixer.lock() {
            m.mix(out);
        } else {
            for s in out.iter_mut() {
                *s = 0;
            }
        }
    }
}

fn map_key(k: Keycode) -> Option<u8> {
    Some(match k {
        Keycode::Right => KEY_RIGHTARROW,
        Keycode::Left => KEY_LEFTARROW,
        Keycode::Up => KEY_UPARROW,
        Keycode::Down => KEY_DOWNARROW,
        Keycode::Escape => KEY_ESCAPE,
        Keycode::Return | Keycode::KpEnter => KEY_ENTER,
        Keycode::Tab => KEY_TAB,
        Keycode::F1 => KEY_F1,
        Keycode::F2 => KEY_F2,
        Keycode::F3 => KEY_F3,
        Keycode::F4 => KEY_F4,
        Keycode::F5 => KEY_F5,
        Keycode::F6 => KEY_F6,
        Keycode::F7 => KEY_F7,
        Keycode::F8 => KEY_F8,
        Keycode::F9 => KEY_F9,
        Keycode::F10 => KEY_F10,
        Keycode::F11 => KEY_F11,
        Keycode::F12 => KEY_F12,
        Keycode::Backspace | Keycode::Delete => KEY_BACKSPACE,
        Keycode::Pause => KEY_PAUSE,
        Keycode::LShift | Keycode::RShift => KEY_RSHIFT,
        Keycode::LCtrl | Keycode::RCtrl => KEY_RCTRL,
        Keycode::LAlt | Keycode::RAlt => KEY_RALT,
        Keycode::KpMinus => KEY_MINUS,
        Keycode::KpPlus => KEY_EQUALS,
        other => {
            let c = other.into_i32();
            if (32..127).contains(&c) {
                (c as u8).to_ascii_lowercase()
            } else {
                return None;
            }
        }
    })
}

pub fn run_window(g: &mut Game, shots: &crate::Shots, script: &[(i64, u8, bool)]) {
    let sdl = match sdl2::init() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("SDL init failed: {}; running without a window", e);
            crate::run_headless(g, None, &crate::Shots { dir: ".".into(), every: 0, at: vec![] });
            return;
        }
    };
    let video = sdl.video().expect("SDL video");
    let window = video
        .window("Hotfoot", 960, 720)
        .position_centered()
        .resizable()
        .build()
        .expect("window");
    let mut canvas = window.into_canvas().present_vsync().build().expect("canvas");
    let _ = canvas.set_logical_size(320, 240);
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, 320, 200).expect("texture");
    // sound output
    let _audio_dev = sdl.audio().ok().and_then(|audio| {
        let desired = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
        let mixer = Arc::new(Mutex::new(Mixer::default()));
        let m2 = mixer.clone();
        let dev = audio
            .open_playback(None, &desired, move |spec| {
                m2.lock().unwrap().out_rate = spec.freq as u32;
                AudioOut { mixer: m2.clone() }
            })
            .ok()?;
        dev.resume();
        g.snd.mixer = Some(mixer);
        Some(dev)
    });
    let mut pump = sdl.event_pump().expect("events");
    sdl.mouse().show_cursor(true);

    let start = std::time::Instant::now();
    let now_tic = |s: &std::time::Instant| (s.elapsed().as_millis() as u64 * 35 / 1000) as i64;
    let mut lasttic = now_tic(&start);
    let mut cmds: std::collections::VecDeque<crate::defs::TicCmd> = Default::default();
    let present = |canvas: &mut sdl2::render::Canvas<sdl2::video::Window>, tex: &mut sdl2::render::Texture, rgb: &[u8]| {
        let _ = tex.update(None, rgb, 320 * 3);
        canvas.clear();
        let _ = canvas.copy(tex, None, Some(sdl2::rect::Rect::new(0, 0, 320, 240)));
        canvas.present();
    };
    let mut first_group = true;
    let (mut mouse_dx, mut mouse_dy, mut mouse_buttons, mut mouse_dirty) = (0i32, 0i32, 0u8, false);
    let mut grabbed = false;
    let mut script_pos = 0usize;
    'main: loop {
        // input reports
        for e in pump.poll_iter() {
            match e {
                SdlEvent::Quit { .. } => {
                    if g.ui.menu.msg.is_some() && g.ui.menu.msg_routine == crate::menu::Answer::Quit {
                        break 'main;
                    }
                    g.post_event(Event::KeyDown(KEY_F10));
                }
                SdlEvent::KeyDown { keycode: Some(k), repeat, .. } => {
                    if let Some(c) = map_key(k) {
                        if !repeat || !matches!(c, KEY_RCTRL | KEY_RSHIFT | KEY_RALT) {
                            g.post_event(Event::KeyDown(c));
                        }
                    }
                }
                SdlEvent::KeyUp { keycode: Some(k), .. } => {
                    if let Some(c) = map_key(k) {
                        g.post_event(Event::KeyUp(c));
                    }
                }
                SdlEvent::MouseMotion { xrel, yrel, mousestate, .. } => {
                    mouse_dx += xrel;
                    mouse_dy -= yrel;
                    let _ = mousestate;
                    mouse_dirty = true;
                }
                SdlEvent::MouseButtonDown { .. } | SdlEvent::MouseButtonUp { .. } => {
                    mouse_dirty = true;
                }
                _ => {}
            }
        }
        let ms = pump.mouse_state();
        if mouse_dirty {
            mouse_buttons = (ms.left() as u8) | ((ms.right() as u8) << 1) | ((ms.middle() as u8) << 2);
            g.post_event(Event::Mouse { buttons: mouse_buttons, dx: mouse_dx * 2, dy: mouse_dy * 2 });
            mouse_dx = 0;
            mouse_dy = 0;
            mouse_dirty = false;
        }
        let want_grab = g.gamestate == GameState::Level && !g.menuactive && !g.demoplayback;
        if want_grab != grabbed {
            sdl.mouse().set_relative_mouse_mode(want_grab);
            grabbed = want_grab;
        }
        // scripted keys (testing aid): (time step, key, down)
        let nt = now_tic(&start);
        while script_pos < script.len() && script[script_pos].0 <= nt {
            let (_, k, down) = script[script_pos];
            g.post_event(if down { Event::KeyDown(k) } else { Event::KeyUp(k) });
            script_pos += 1;
        }
        // new time steps: one command each, at most 3 waiting
        while lasttic < nt {
            lasttic += 1;
            g.process_events();
            g.m_ticker();
            if cmds.len() > 2 {
                continue;
            }
            cmds.push_back(g.build_ticcmd());
        }
        if let Some(t) = g.ui.menu.quit_at_ms {
            if now_ms() >= t {
                break;
            }
        }
        if cmds.is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(1));
            continue;
        }
        while let Some(c) = cmds.pop_front() {
            let cp = g.consoleplayer;
            g.localcmds[cp] = c;
            if g.debug_exit_at.contains(&g.gametic) && g.gamestate == GameState::Level {
                g.exit_level();
            }
            g.ticker();
            if g.quit_requested {
                break 'main;
            }
            g.gametic += 1;
        }
        if first_group {
            first_group = false;
            continue;
        }
        g.update_sounds();
        let wipe = g.display();
        if wipe {
            // the melt, in real time; no tics run
            let mut out = vec![0u8; 320 * 200];
            let mut last = now_tic(&start);
            loop {
                let mut now = now_tic(&start);
                while now == last {
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    now = now_tic(&start);
                }
                let steps = now - last;
                last = now;
                let mut done = false;
                for _ in 0..steps {
                    done = g.melt_step(&mut out);
                    if done {
                        break;
                    }
                }
                let saved = std::mem::replace(&mut g.video.screen, out.clone());
                g.m_drawer();
                let rgb = g.video.rgb(&g.gfx.playpal);
                g.video.screen = saved;
                present(&mut canvas, &mut tex, &rgb);
                for _ in pump.poll_iter() {}
                if done {
                    break;
                }
            }
            lasttic = now_tic(&start);
        } else {
            let rgb = g.video.rgb(&g.gfx.playpal);
            present(&mut canvas, &mut tex, &rgb);
        }
        shots.save(g, g.gametic);
        if script.last().map(|l| nt > l.0 + 70).unwrap_or(false) && std::env::var("HOTFOOT_SCRIPT_EXIT").is_ok() {
            break;
        }
    }
}
