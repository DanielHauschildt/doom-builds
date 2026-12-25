//! The window: SDL2 video, keyboard, mouse, audio and the clock of 35 tics per second (chapter 01 §3.5).
use crate::engine::Engine;
use crate::render::{SCREENH, SCREENW};
use crate::sound::mixer::Mixer;
use crate::ui::keys::*;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Audio {
    mixer: Arc<Mutex<Mixer>>,
}

impl AudioCallback for Audio {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        match self.mixer.lock() {
            Ok(mut m) => m.render(out),
            Err(_) => out.iter_mut().for_each(|s| *s = 0),
        }
    }
}

fn map_key(k: Keycode) -> Option<i32> {
    Some(match k {
        Keycode::RIGHT => KEY_RIGHTARROW,
        Keycode::LEFT => KEY_LEFTARROW,
        Keycode::UP => KEY_UPARROW,
        Keycode::DOWN => KEY_DOWNARROW,
        Keycode::ESCAPE => KEY_ESCAPE,
        Keycode::RETURN | Keycode::KP_ENTER => KEY_ENTER,
        Keycode::TAB => KEY_TAB,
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
        Keycode::BACKSPACE => KEY_BACKSPACE,
        Keycode::PAUSE => KEY_PAUSE,
        Keycode::LSHIFT | Keycode::RSHIFT => KEY_RSHIFT,
        Keycode::LCTRL | Keycode::RCTRL => KEY_RCTRL,
        Keycode::LALT | Keycode::RALT => KEY_RALT,
        Keycode::KP_MINUS => KEY_MINUS,
        Keycode::KP_PLUS => KEY_EQUALS,
        k => {
            let v = k.into_i32();
            if (32..127).contains(&v) {
                (v as u8).to_ascii_lowercase() as i32
            } else {
                return None;
            }
        }
    })
}

pub fn run(mut e: Engine) {
    let sdl = sdl2::init().unwrap_or_else(|err| crate::fatal(&format!("SDL: {}", err)));
    let video = sdl.video().unwrap_or_else(|err| crate::fatal(&format!("SDL video: {}", err)));
    let scale: u32 = e.args.value("-scale").and_then(|v| v.parse().ok()).unwrap_or(2);
    let window = video
        .window("Kartoom", SCREENW as u32 * scale, SCREENH as u32 * scale)
        .position_centered()
        .resizable()
        .build()
        .unwrap_or_else(|err| crate::fatal(&format!("SDL window: {}", err)));
    let mut canvas = window.into_canvas().present_vsync().build().unwrap_or_else(|err| crate::fatal(&format!("SDL renderer: {}", err)));
    let tc = canvas.texture_creator();
    let mut tex = tc
        .create_texture_streaming(PixelFormatEnum::RGB24, SCREENW as u32, SCREENH as u32)
        .unwrap_or_else(|err| crate::fatal(&format!("SDL texture: {}", err)));
    let mouse_on = !e.args.has("-nomouse");
    if mouse_on {
        sdl.mouse().set_relative_mouse_mode(true);
    }
    // audio
    let rate = 44100;
    let mixer = Arc::new(Mutex::new(Mixer::new(&e.wad, rate)));
    let _audio_dev = if e.args.has("-nosound") {
        None
    } else {
        sdl.audio().ok().and_then(|a| {
            let spec = AudioSpecDesired { freq: Some(rate as i32), channels: Some(2), samples: Some(512) };
            let m = mixer.clone();
            match a.open_playback(None, &spec, |_| Audio { mixer: m }) {
                Ok(d) => {
                    d.resume();
                    Some(d)
                }
                Err(err) => {
                    eprintln!("no audio: {}", err);
                    None
                }
            }
        })
    };
    let mut pump = sdl.event_pump().unwrap_or_else(|err| crate::fatal(&format!("SDL events: {}", err)));
    let start = Instant::now();
    let tic_of = |t: Instant| -> i64 { (t.duration_since(start).as_millis() as i64) * 35 / 1000 };
    let mut last_step = tic_of(Instant::now());
    let mut melt_last = 0i64;
    let timedemo = e.game.timingdemo;
    let mut mouse_buttons = [false; 3];
    let fps_report = e.args.has("-fps");
    let mut frames = 0u64;
    let mut fps_t = Instant::now();
    let mut first = true;
    let quit_after: Option<i64> = e.args.value("-quitafter").and_then(|v| v.parse().ok());
    let winshots: Vec<i64> = e.args.value("-winshots").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let winshot_prefix = e.args.index("-winshots").and_then(|i| e.args.words.get(i + 2).cloned()).unwrap_or_else(|| "win".into());
    let mut frame_times: Vec<f64> = Vec::new();
    'main: loop {
        // input
        let mut dx = 0;
        let mut dy = 0;
        let mut mouse_changed = false;
        for ev in pump.poll_iter() {
            match ev {
                Event::Quit { .. } | Event::Window { win_event: WindowEvent::Close, .. } => {
                    if matches!(e.ui.note, Some((_, Some(crate::ui::Question::Quit)))) {
                        e.key_event(b'y' as i32, true);
                    } else {
                        e.key_event(KEY_F10, true);
                    }
                }
                Event::KeyDown { keycode: Some(k), repeat, .. } => {
                    if let Some(c) = map_key(k) {
                        if !repeat || e.ui.menu_on {
                            e.key_event(c, true);
                        }
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    if let Some(c) = map_key(k) {
                        e.key_event(c, false);
                    }
                }
                Event::MouseMotion { xrel, yrel, .. } if mouse_on => {
                    dx += xrel;
                    dy -= yrel;
                    mouse_changed = true;
                }
                Event::MouseButtonDown { mouse_btn, .. } | Event::MouseButtonUp { mouse_btn, .. } if mouse_on => {
                    let down = matches!(ev, Event::MouseButtonDown { .. });
                    let i = match mouse_btn {
                        MouseButton::Left => 0,
                        MouseButton::Right => 1,
                        MouseButton::Middle => 2,
                        _ => continue,
                    };
                    mouse_buttons[i] = down;
                    mouse_changed = true;
                }
                _ => {}
            }
        }
        if mouse_changed {
            e.ui.mouse(&mut e.game, mouse_buttons, dx, dy);
        }
        if let Some(t) = e.ui.quit_at {
            if t.elapsed() >= Duration::from_millis(1500) {
                break 'main;
            }
        }
        // melt: no tics run
        if e.renderer.melt.is_some() {
            let now = tic_of(Instant::now());
            let steps = (now - melt_last).max(1);
            melt_last = now;
            let mut done = false;
            for _ in 0..steps {
                done = e.renderer.melt_step();
            }
            let pic = e.renderer.melt_picture();
            show(&mut canvas, &mut tex, &e.renderer.rgb_of(&pic, &e.assets, e.ui.settings.usegamma));
            if done {
                e.renderer.melt = None;
                last_step = tic_of(Instant::now());
            }
            continue;
        }
        // tics
        let n = if timedemo {
            1
        } else {
            let now = tic_of(Instant::now());
            let n = (now - last_step).min(3);
            if n <= 0 && !first {
                std::thread::sleep(Duration::from_millis(1));
                continue;
            }
            last_step = now;
            n.max(1)
        };
        first = false;
        for _ in 0..n {
            e.tic();
            if let Some(q) = e.game.flow.quit.take() {
                if !q.is_empty() {
                    println!("{}", q);
                }
                break 'main;
            }
        }
        // sounds of the tics, then volume and direction for the listener
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        e.game.update_sounds(ms);
        let evs: Vec<_> = e.game.sound.events.drain(..).collect();
        if let Ok(mut m) = mixer.lock() {
            for ev in &evs {
                m.handle(ev);
            }
        }
        let t0 = Instant::now();
        e.draw();
        frame_times.push(t0.elapsed().as_secs_f64() * 1000.0);
        if winshots.contains(&e.tics_run) {
            let rgb = e.renderer.rgb(&e.assets, e.ui.settings.usegamma);
            let png = crate::png::encode_rgb(SCREENW, SCREENH, &rgb);
            let _ = std::fs::write(format!("{}{:05}.png", winshot_prefix, e.tics_run), png);
        }
        if quit_after.map(|q| e.tics_run >= q).unwrap_or(false) {
            break 'main;
        }
        if e.renderer.melt.is_some() {
            melt_last = tic_of(Instant::now());
            continue;
        }
        show(&mut canvas, &mut tex, &e.renderer.rgb(&e.assets, e.ui.settings.usegamma));
        frames += 1;
        if fps_report && fps_t.elapsed() >= Duration::from_secs(5) {
            eprintln!("{:.1} frames/s", frames as f64 / fps_t.elapsed().as_secs_f64());
            frames = 0;
            fps_t = Instant::now();
        }
    }
    e.game.end_recording();
    if fps_report && !frame_times.is_empty() {
        frame_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let avg: f64 = frame_times.iter().sum::<f64>() / frame_times.len() as f64;
        eprintln!("draw time: avg {:.2} ms, p95 {:.2} ms, max {:.2} ms over {} frames; tics run {} in {:.1} s",
            avg, frame_times[frame_times.len() * 95 / 100], frame_times[frame_times.len() - 1], frame_times.len(), e.tics_run, start.elapsed().as_secs_f64());
    }
}

fn show(canvas: &mut sdl2::render::Canvas<sdl2::video::Window>, tex: &mut sdl2::render::Texture, rgb: &[u8]) {
    let _ = tex.update(None, rgb, SCREENW * 3);
    canvas.clear();
    let _ = canvas.copy(tex, None, None);
    canvas.present();
}
