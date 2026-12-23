//! SDL2 window, input, timing and audio. The only module that uses SDL.
use crate::app::{App, Ev, Key, SCREEN_H, SCREEN_W};
use crate::sound::Mixer;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Audio(Arc<Mutex<Mixer>>);
impl AudioCallback for Audio {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        if let Ok(mut m) = self.0.lock() {
            m.mix(out);
        } else {
            out.iter_mut().for_each(|s| *s = 0);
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
        Keycode::Tab => Key::Tab,
        Keycode::Space => Key::Space,
        Keycode::LCtrl | Keycode::RCtrl => Key::Ctrl,
        Keycode::LShift | Keycode::RShift => Key::Shift,
        Keycode::LAlt | Keycode::RAlt => Key::Alt,
        Keycode::Backspace => Key::Backspace,
        Keycode::Pause => Key::Pause,
        Keycode::Minus | Keycode::KpMinus => Key::Minus,
        Keycode::Equals | Keycode::KpPlus => Key::Equals,
        Keycode::F1 => Key::F(1),
        Keycode::F2 => Key::F(2),
        Keycode::F3 => Key::F(3),
        Keycode::F4 => Key::F(4),
        Keycode::F10 => Key::F(10),
        Keycode::F12 => Key::F(12),
        other => {
            let n = other.into_i32();
            if (32..127).contains(&n) {
                Key::Char((n as u8 as char).to_ascii_lowercase())
            } else {
                return None;
            }
        }
    })
}

pub struct Options {
    pub timedemo: bool,
    pub fullscreen: bool,
    pub scale: u32,
}

pub fn run(app: &mut App, opts: Options) -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let ww = SCREEN_W as u32 * opts.scale / 2;
    let wh = (SCREEN_H as u32 * 6 / 5) * opts.scale / 2;
    let mut wb = video.window("Gorekart", ww, wh);
    wb.position_centered().resizable();
    if opts.fullscreen {
        wb.fullscreen_desktop();
    }
    let window = wb.build().map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    canvas.set_logical_size(SCREEN_W as u32, SCREEN_H as u32 * 6 / 5).map_err(|e| e.to_string())?;
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, SCREEN_W as u32, SCREEN_H as u32).map_err(|e| e.to_string())?;
    // audio
    let mixer = Arc::new(Mutex::new(Mixer::new(crate::sound::load_sfx(&app.wad, &app.info.sfxnames), 44100)));
    let _audio_dev = sdl.audio().ok().and_then(|a| {
        let spec = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
        let m2 = mixer.clone();
        let dev = a.open_playback(None, &spec, move |s| {
            if let Ok(mut m) = m2.lock() {
                m.rate = s.freq as u32;
            }
            Audio(m2)
        });
        match dev {
            Ok(d) => {
                d.resume();
                Some(d)
            }
            Err(e) => {
                eprintln!("no sound: {}", e);
                None
            }
        }
    });
    let mut pump = sdl.event_pump()?;
    let mouse = sdl.mouse();
    let tic_len = Duration::from_nanos(1_000_000_000 / 35);
    let start = Instant::now();
    let mut next = Instant::now();
    let mut grabbed = false;
    let mut tics = 0u64;
    let mut shot_n = 0;
    loop {
        for e in pump.poll_iter() {
            match e {
                Event::Quit { .. } => app.quit = true,
                Event::KeyDown { keycode: Some(k), repeat: false, .. } => {
                    if k == Keycode::F12 {
                        let p = format!("kart{:03}.png", shot_n);
                        shot_n += 1;
                        let _ = app.screenshot(&p);
                    }
                    if let Some(k) = map_key(k) {
                        app.event(Ev::Down(k));
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    if let Some(k) = map_key(k) {
                        app.event(Ev::Up(k));
                    }
                }
                Event::MouseMotion { xrel, yrel, .. } => {
                    if grabbed {
                        app.event(Ev::MouseMove(xrel, yrel));
                    }
                }
                Event::MouseButtonDown { mouse_btn, .. } => {
                    let k = match mouse_btn {
                        MouseButton::Left => Key::MouseL,
                        MouseButton::Right => Key::MouseR,
                        _ => Key::MouseM,
                    };
                    app.event(Ev::Down(k));
                }
                Event::MouseButtonUp { mouse_btn, .. } => {
                    let k = match mouse_btn {
                        MouseButton::Left => Key::MouseL,
                        MouseButton::Right => Key::MouseR,
                        _ => Key::MouseM,
                    };
                    app.event(Ev::Up(k));
                }
                Event::Window { win_event: sdl2::event::WindowEvent::FocusLost, .. } => {
                    if app.state == crate::app::State::Race && !opts.timedemo && app.demo_play.is_none() && !app.attract {
                        app.paused = true;
                    }
                }
                _ => {}
            }
        }
        if app.quit {
            break;
        }
        let want_grab = app.wants_mouse_grab() && app.settings.mouse_steer;
        if want_grab != grabbed {
            mouse.set_relative_mouse_mode(want_grab);
            grabbed = want_grab;
        }
        let now = Instant::now();
        if !opts.timedemo && now < next {
            std::thread::sleep((next - now).min(Duration::from_millis(5)));
            continue;
        }
        // run due tics (catch up at most 4)
        let mut ran = 0;
        loop {
            app.tick();
            tics += 1;
            ran += 1;
            next += tic_len;
            if opts.timedemo || Instant::now() < next || ran >= 4 {
                break;
            }
        }
        if Instant::now() > next + tic_len * 8 {
            next = Instant::now();
        }
        {
            if let Ok(mut m) = mixer.lock() {
                m.volume = 1.0;
                for p in app.sounds.drain(..) {
                    m.play(p);
                }
                let (e, v, p) = app.engine;
                m.engine(e, if app.paused || app.menu_open() { 0.0 } else { v }, p);
            }
        }
        if app.quit || (opts.timedemo && app.demo_done) {
            break;
        }
        app.draw();
        let rgb = app.frame.to_rgb(app.palette());
        tex.update(None, &rgb, SCREEN_W * 3).map_err(|e| e.to_string())?;
        canvas.clear();
        canvas.copy(&tex, None, None)?;
        canvas.present();
    }
    app.flush_demo();
    if opts.timedemo {
        let secs = start.elapsed().as_secs_f64();
        let realtics = (secs * 35.0).round() as u64;
        println!("timed {} gametics in {} realtics ({:.1} fps)", tics, realtics, tics as f64 / secs.max(1e-9));
        if let Some(w) = &app.world {
            println!("checksum {:016x}", w.checksum());
        } else if let Some((c, _)) = app.last_checksum {
            println!("checksum {:016x}", c);
        }
    }
    Ok(())
}
