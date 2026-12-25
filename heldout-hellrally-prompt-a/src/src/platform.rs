//! SDL2 window, input and audio. The only module that uses SDL.

use crate::app::{App, Event, Key, Mode};
use crate::render::Frame;
use crate::sound::{Mixer, OUT_RATE};
use crate::{step, RunOpts, ENGINE_NAME, FRAME_H, FRAME_W};
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event as SdlEvent;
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
            Ok(mut m) => m.mix(out),
            Err(_) => out.iter_mut().for_each(|s| *s = 0),
        }
    }
}

fn map_key(k: Keycode) -> Option<Key> {
    Some(match k {
        Keycode::Up => Key::Up,
        Keycode::Down => Key::Down,
        Keycode::Left => Key::Left,
        Keycode::Right => Key::Right,
        Keycode::Return | Keycode::KpEnter => Key::Enter,
        Keycode::Escape => Key::Escape,
        Keycode::Backspace => Key::Backspace,
        Keycode::Tab => Key::Tab,
        Keycode::LShift | Keycode::RShift => Key::Shift,
        Keycode::LCtrl | Keycode::RCtrl => Key::Ctrl,
        Keycode::LAlt | Keycode::RAlt => Key::Alt,
        Keycode::Space => Key::Space,
        Keycode::Pause => Key::Pause,
        Keycode::F1 => Key::F1,
        Keycode::F2 => Key::F2,
        Keycode::F3 => Key::F3,
        Keycode::F6 => Key::F6,
        Keycode::F9 => Key::F9,
        Keycode::F12 => Key::F12,
        Keycode::Minus | Keycode::KpMinus => Key::Minus,
        Keycode::Equals | Keycode::KpPlus => Key::Equals,
        other => {
            let c = other.into_i32();
            if (0x20..0x7f).contains(&c) {
                Key::Char((c as u8 as char).to_ascii_lowercase())
            } else {
                return None;
            }
        }
    })
}

fn map_button(b: MouseButton) -> Option<u8> {
    match b {
        MouseButton::Left => Some(0),
        MouseButton::Middle => Some(1),
        MouseButton::Right => Some(2),
        _ => None,
    }
}

pub fn run(app: &mut App, opts: &RunOpts) -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let _audio_dev = if opts.sound {
        match sdl.audio() {
            Ok(audio) => {
                let spec = AudioSpecDesired { freq: Some(OUT_RATE as i32), channels: Some(2), samples: Some(512) };
                let mixer = app.mixer.clone();
                match audio.open_playback(None, &spec, |_| Audio { mixer }) {
                    Ok(d) => {
                        d.resume();
                        Some((audio, d))
                    }
                    Err(e) => {
                        eprintln!("No sound: {}", e);
                        None
                    }
                }
            }
            Err(e) => {
                eprintln!("No sound: {}", e);
                None
            }
        }
    } else {
        None
    };
    let mut wb = video.window(ENGINE_NAME, 1280, 960);
    wb.position_centered().resizable();
    if opts.fullscreen {
        wb.fullscreen_desktop();
    }
    let window = wb.build().map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    // 640x400 frame shown at 4:3, like 320x200 on a CRT
    canvas.set_logical_size(640, 480).map_err(|e| e.to_string())?;
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, FRAME_W as u32, FRAME_H as u32).map_err(|e| e.to_string())?;
    let mut events = sdl.event_pump()?;
    let mouse = sdl.mouse();

    let mut fb = Frame::new(FRAME_W, FRAME_H);
    let mut rgb = Vec::new();
    let tic = Duration::from_nanos(1_000_000_000 / 35);
    let start = Instant::now();
    let mut tics_run: i32 = 0;
    let mut pending = Vec::new();
    let mut grabbed = false;
    let mut worst = Duration::ZERO;
    let mut late_tics = 0;
    let mut work_total = Duration::ZERO;
    'main: loop {
        for e in events.poll_iter() {
            let ev = match e {
                SdlEvent::Quit { .. } => Some(Event::Quit),
                SdlEvent::KeyDown { keycode: Some(k), .. } => {
                    if k == Keycode::F12 {
                        let _ = std::fs::create_dir_all(&opts.shot_dir);
                        let p = format!("{}/screen{:06}.png", opts.shot_dir, tics_run);
                        crate::write_png(app, &fb, &p);
                        eprintln!("Saved {}", p);
                    }
                    map_key(k).map(Event::KeyDown)
                }
                SdlEvent::KeyUp { keycode: Some(k), .. } => map_key(k).map(Event::KeyUp),
                SdlEvent::MouseMotion { xrel, yrel, .. } => {
                    if grabbed {
                        Some(Event::MouseMove(xrel, yrel))
                    } else {
                        None
                    }
                }
                SdlEvent::MouseButtonDown { mouse_btn, .. } => map_button(mouse_btn).map(Event::MouseDown),
                SdlEvent::MouseButtonUp { mouse_btn, .. } => map_button(mouse_btn).map(Event::MouseUp),
                _ => None,
            };
            if let Some(ev) = ev {
                app.event(ev);
            }
        }
        // grab the mouse while racing
        let want_grab = app.mode == Mode::Playing && !app.menu.active && !app.paused;
        if want_grab != grabbed {
            mouse.set_relative_mouse_mode(want_grab);
            grabbed = want_grab;
        }
        // run the tics that are due (at most a few, if we fell behind)
        let due = (start.elapsed().as_nanos() / tic.as_nanos()) as i32;
        let mut ran = 0;
        while tics_run < due && ran < 4 {
            let t0 = Instant::now();
            if !step(app, opts, tics_run, &mut fb, &mut pending) {
                break 'main;
            }
            tics_run += 1;
            ran += 1;
            work_total += t0.elapsed();
        }
        if tics_run < due {
            late_tics += due - tics_run;
            tics_run = due; // drop time rather than spiral
        }
        if ran > 0 {
            let t0 = Instant::now();
            app.render(&mut fb);
            fb.to_rgb(&app.assets.palettes, &mut rgb);
            tex.update(None, &rgb, FRAME_W * 3).map_err(|e| e.to_string())?;
            canvas.clear();
            canvas.copy(&tex, None, None)?;
            canvas.present();
            let el = t0.elapsed();
            work_total += el;
            worst = worst.max(el);
        }
        let next = tic * (tics_run as u32 + 1);
        let now = start.elapsed();
        if next > now {
            std::thread::sleep((next - now).min(Duration::from_millis(5)));
        }
    }
    if tics_run > 0 {
        eprintln!(
            "{} tics, average work {:.2} ms/tic (budget 28.57), worst frame {:.2} ms, dropped {}",
            tics_run,
            work_total.as_secs_f64() * 1000.0 / tics_run as f64,
            worst.as_secs_f64() * 1000.0,
            late_tics
        );
    }
    Ok(())
}
