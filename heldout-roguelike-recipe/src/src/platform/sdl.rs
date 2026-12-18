//! The window: SDL2 video, keyboard, mouse, joystick and sound output. The only module that uses SDL.
use crate::draw::{Drawer, Screen};
use crate::game::input::*;
use crate::game::sound::SoundEvent;
use crate::game::Game;
use crate::Options;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::{Event as SdlEvent, WindowEvent};
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use super::mixer::Mixer;
use std::time::{Duration, Instant};

use super::mixer::OUT_RATE;

struct SdlMixer(Mixer);

impl AudioCallback for SdlMixer {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        self.0.mix(out);
    }
}

fn map_key(k: Keycode) -> Option<i32> {
    Some(match k {
        Keycode::Right => KEY_RIGHTARROW,
        Keycode::Left => KEY_LEFTARROW,
        Keycode::Up => KEY_UPARROW,
        Keycode::Down => KEY_DOWNARROW,
        Keycode::Escape => KEY_ESCAPE,
        Keycode::Return | Keycode::KpEnter => KEY_ENTER,
        Keycode::Tab => KEY_TAB,
        Keycode::Backspace | Keycode::Delete => KEY_BACKSPACE,
        Keycode::Pause => KEY_PAUSE,
        Keycode::Equals | Keycode::KpPlus => KEY_EQUALS,
        Keycode::Minus | Keycode::KpMinus => KEY_MINUS,
        Keycode::LShift | Keycode::RShift => KEY_RSHIFT,
        Keycode::LCtrl | Keycode::RCtrl => KEY_RCTRL,
        Keycode::LAlt | Keycode::RAlt | Keycode::LGui | Keycode::RGui => KEY_RALT,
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
        other => {
            let c = other.into_i32();
            if (32..127).contains(&c) {
                (c as u8).to_ascii_lowercase() as i32
            } else {
                return None;
            }
        }
    })
}

pub fn run(g: &mut Game, opts: &Options) -> String {
    match run_window(g, opts) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("SDL: {} — running without a window", e);
            super::headless::run(g, opts)
        }
    }
}

fn run_window(g: &mut Game, opts: &Options) -> Result<String, String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let (w, h) = (opts.width.max(320) as u32, opts.height.max(200) as u32);
    let window = video.window("doom-rs — roguelike", w, h).position_centered().resizable().build().map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().accelerated().build().map_err(|e| e.to_string())?;
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, 320, 200).map_err(|e| e.to_string())?;
    let mut pump = sdl.event_pump()?;
    let mouse = sdl.mouse();
    let mut grabbed = false;

    // sound
    let mut audio_dev = sdl.audio().ok().and_then(|a| {
        let spec = AudioSpecDesired { freq: Some(OUT_RATE), channels: Some(2), samples: Some(512) };
        a.open_playback(None, &spec, |_| SdlMixer(Mixer::default())).ok()
    });
    if let Some(d) = &audio_dev {
        d.resume();
    }
    let mut sfx_cache: std::collections::HashMap<usize, std::sync::Arc<Vec<u8>>> = std::collections::HashMap::new();

    // joystick
    let joy_sys = sdl.joystick().ok();
    let _joy = joy_sys.as_ref().and_then(|j| if j.num_joysticks().unwrap_or(0) > 0 { j.open(0).ok() } else { None });
    let mut joy_state = (0i32, 0i32, 0i32);

    let mut screen = Screen::new();
    let mut drawer = Drawer::new(g);
    drawer.animate_melt = true;
    let start = Instant::now();
    let mut tics_done: i64 = 0;
    let mut last_melt_tic: i64 = 0;
    let mut shot_no = 0;
    let mut script = opts.input_script.iter().peekable();
    let mut mouse_buttons = 0;
    let mut print_screen = false;

    loop {
        // events
        let mut events: Vec<Event> = Vec::new();
        let (mut mdx, mut mdy, mut mouse_moved) = (0, 0, false);
        for ev in pump.poll_iter() {
            match ev {
                SdlEvent::Quit { .. } => events.push(Event::Quit),
                SdlEvent::KeyDown { keycode: Some(Keycode::PrintScreen), .. } => print_screen = true,
                SdlEvent::KeyDown { keycode: Some(k), repeat, .. } => {
                    if let Some(c) = map_key(k) {
                        let _ = repeat;
                        events.push(Event::KeyDown(c));
                    }
                }
                SdlEvent::KeyUp { keycode: Some(k), .. } => {
                    if let Some(c) = map_key(k) {
                        events.push(Event::KeyUp(c));
                    }
                }
                SdlEvent::MouseButtonDown { mouse_btn, .. } | SdlEvent::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn {
                        MouseButton::Left => 1,
                        MouseButton::Right => 2,
                        MouseButton::Middle => 4,
                        _ => 0,
                    };
                    if matches!(ev, SdlEvent::MouseButtonDown { .. }) {
                        mouse_buttons |= bit;
                        if !grabbed {
                            grabbed = true;
                            mouse.set_relative_mouse_mode(true);
                        }
                    } else {
                        mouse_buttons &= !bit;
                    }
                    mouse_moved = true;
                }
                SdlEvent::MouseMotion { xrel, yrel, .. } => {
                    if grabbed {
                        mdx += xrel;
                        mdy += yrel;
                        mouse_moved = true;
                    }
                }
                SdlEvent::MouseWheel { y, .. } => {
                    if y != 0 {
                        events.push(Event::WeaponCycle(if y > 0 { -1 } else { 1 }));
                    }
                }
                SdlEvent::JoyAxisMotion { axis_idx, value, .. } => {
                    let v = if value < -16000 {
                        -1
                    } else if value > 16000 {
                        1
                    } else {
                        0
                    };
                    if axis_idx == 0 {
                        joy_state.1 = v;
                    } else if axis_idx == 1 {
                        joy_state.2 = v;
                    }
                    events.push(Event::Joy(joy_state.0, joy_state.1, joy_state.2));
                }
                SdlEvent::JoyButtonDown { button_idx, .. } if button_idx < 4 => {
                    joy_state.0 |= 1 << button_idx;
                    events.push(Event::Joy(joy_state.0, joy_state.1, joy_state.2));
                }
                SdlEvent::JoyButtonUp { button_idx, .. } if button_idx < 4 => {
                    joy_state.0 &= !(1 << button_idx);
                    events.push(Event::Joy(joy_state.0, joy_state.1, joy_state.2));
                }
                SdlEvent::Window { win_event: WindowEvent::FocusLost, .. } => {
                    grabbed = false;
                    mouse.set_relative_mouse_mode(false);
                }
                _ => {}
            }
        }
        if mouse_moved {
            events.push(Event::Mouse(mouse_buttons, mdx * 4, -mdy * 4));
        }
        // release the mouse when a menu is open and the game paused, so the window can be left
        if grabbed && (g.menu.active || g.menu.message.is_some()) && g.gamestate != crate::game::GameState::Level {
            grabbed = false;
            mouse.set_relative_mouse_mode(false);
        }

        let now_tic = (start.elapsed().as_micros() as i64 * 35 / 1_000_000) as i64;

        // the melt: no tics run, no input is used
        if drawer.melt.is_some() {
            let steps = (now_tic - last_melt_tic).max(1) as i32;
            last_melt_tic = now_tic;
            drawer.melt_step(&mut screen, steps);
            drawer.overlay_menu(g, &mut screen);
            present(&mut canvas, &mut tex, &screen)?;
            tics_done = now_tic;
            std::thread::sleep(Duration::from_millis(5));
            continue;
        }

        for e in events {
            g.responder(e);
        }

        let target = if g.timingdemo { tics_done + 1 } else { now_tic };
        let mut ran = 0;
        while tics_done < target && ran < 10 {
            while let Some((t, ev)) = script.peek() {
                if *t as i64 > tics_done {
                    break;
                }
                g.responder(*ev);
                script.next();
            }
            g.menu_ticker();
            let cmd = g.build_ticcmd();
            g.ticker(cmd);
            g.sound.now_ms = start.elapsed().as_secs_f64() * 1000.0;
            g.update_sounds();
            tics_done += 1;
            ran += 1;
            if g.quit_requested.is_some() {
                break;
            }
            if let Some(m) = opts.maxtics {
                if tics_done >= m as i64 {
                    g.quit_requested = Some(String::new());
                    break;
                }
            }
        }
        if tics_done < target {
            tics_done = target; // too slow: skip ahead instead of running behind
        }
        if let Some(q) = g.quit_requested.take() {
            if g.timingdemo {
                let ms = start.elapsed().as_millis() as i64;
                return Ok(format!("timed {} gametics in {} realtics", g.gametic, ms * 35 / 1000));
            }
            return Ok(q);
        }

        if ran > 0 {
            drawer.display(g, &mut screen);
            g.play_draw_sounds();
            if drawer.melt.is_some() {
                last_melt_tic = now_tic;
                // show the old picture first
                if let Some(m) = &drawer.melt {
                    screen.pixels.copy_from_slice(&m.old);
                }
                drawer.overlay_menu(g, &mut screen);
            }
            if let Some(dir) = &opts.shotdir {
                let t = (tics_done - 1) as i32;
                if (opts.shotevery > 0 && t % opts.shotevery == 0) || opts.shotat.contains(&t) {
                    screen.write_png(&format!("{}/win{:06}.png", dir, t));
                }
            }
            if print_screen {
                print_screen = false;
                g.hu.screenshot_requested = true;
            }
            if g.hu.screenshot_requested {
                g.hu.screenshot_requested = false;
                let name = format!("shot{:02}.png", shot_no);
                shot_no += 1;
                screen.write_png(&name);
            }
            present(&mut canvas, &mut tex, &screen)?;
        }

        // sound events to the mixer
        let evs: Vec<SoundEvent> = std::mem::take(&mut g.sound.events);
        if let Some(dev) = audio_dev.as_mut() {
            let mut m = dev.lock();
            m.0.apply(g, &mut sfx_cache, evs);
            m.0.update_music(g);
        }

        if !g.timingdemo {
            // wait for the next tic
            let next = (tics_done + 1) as f64 / 35.0;
            let el = start.elapsed().as_secs_f64();
            if next > el {
                std::thread::sleep(Duration::from_secs_f64((next - el).min(0.03)));
            }
        }
    }
}

fn present(canvas: &mut sdl2::render::Canvas<sdl2::video::Window>, tex: &mut sdl2::render::Texture, s: &Screen) -> Result<(), String> {
    let rgb = s.rgb();
    tex.update(None, &rgb, 320 * 3).map_err(|e| e.to_string())?;
    canvas.clear();
    // 4:3 picture, centered in the window
    let (ww, wh) = canvas.output_size()?;
    let (mut w, mut h) = (ww, ww * 3 / 4);
    if h > wh {
        h = wh;
        w = wh * 4 / 3;
    }
    let dst = sdl2::rect::Rect::new(((ww - w) / 2) as i32, ((wh - h) / 2) as i32, w, h);
    canvas.copy(tex, None, Some(dst))?;
    canvas.present();
    Ok(())
}
