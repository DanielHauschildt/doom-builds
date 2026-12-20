//! The SDL2 window: keyboard, mouse, joystick, the picture with its palette, 35 tics per second.

use crate::app::App;
use crate::render::screen::{SCREENH, SCREENW};
use crate::ui::keys::*;
use crate::ui::Event;
use sdl2::event::Event as SEvent;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use std::time::{Duration, Instant};

fn map_key(k: Keycode) -> Option<i32> {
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
        Keycode::Backspace => KEY_BACKSPACE,
        Keycode::Pause => KEY_PAUSE,
        Keycode::Equals | Keycode::KpPlus => KEY_EQUALS,
        Keycode::Minus | Keycode::KpMinus => KEY_MINUS,
        Keycode::LShift | Keycode::RShift => KEY_RSHIFT,
        Keycode::LCtrl | Keycode::RCtrl => KEY_RCTRL,
        Keycode::LAlt | Keycode::RAlt => KEY_RALT,
        Keycode::Delete => KEY_BACKSPACE,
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

fn gamma_table(level: i32) -> [u8; 256] {
    let mut t = [0u8; 256];
    let g = 1.0 / (1.0 + 0.125 * level.clamp(0, 4) as f64 * 2.0);
    for (i, v) in t.iter_mut().enumerate() {
        *v = (255.0 * (i as f64 / 255.0).powf(g)).round() as u8;
    }
    t
}

pub fn run(app: &mut App, sdl: &sdl2::Sdl, scale: u32, fullscreen: bool) -> Result<(), String> {
    let video = sdl.video()?;
    let mut wb = video.window("Top-down Freedoom", SCREENW as u32 * scale, SCREENH as u32 * scale);
    wb.position_centered().resizable();
    if fullscreen {
        wb.fullscreen_desktop();
    }
    let window = wb.build().map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;
    canvas.set_logical_size(SCREENW as u32, SCREENH as u32).map_err(|e| e.to_string())?;
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::ARGB8888, SCREENW as u32, SCREENH as u32).map_err(|e| e.to_string())?;
    let mut events = sdl.event_pump()?;
    let joy = sdl.joystick().ok();
    let _stick = joy.as_ref().and_then(|j| if j.num_joysticks().unwrap_or(0) > 0 { j.open(0).ok() } else { None });
    sdl.mouse().set_relative_mouse_mode(true);
    let mut grabbed = true;
    let mut gamma = gamma_table(app.settings.usegamma);
    let tic = Duration::from_nanos(1_000_000_000 / 35);
    let mut next = Instant::now();
    let (mut jx, mut jy, mut jb) = (0i32, 0i32, 0i32);
    let mut mouse_b = 0i32;
    // keys held now, so that they can be let go when the window loses the focus
    let mut held: Vec<i32> = Vec::new();
    while !app.quit {
        let (mut mdx, mut mdy) = (0i32, 0i32);
        let mut mouse_ev = false;
        for e in events.poll_iter() {
            match e {
                SEvent::Quit { .. } => {
                    if app.game.demorecording {
                        app.check_demo_status();
                    }
                    app.quit = true;
                }
                SEvent::KeyDown { keycode: Some(k), repeat, .. } => {
                    if let Some(c) = map_key(k) {
                        if !repeat || app.sh.menuactive || app.sh.chat_on {
                            app.post_event(Event::KeyDown(c));
                        }
                        if !held.contains(&c) {
                            held.push(c);
                        }
                    }
                }
                SEvent::KeyUp { keycode: Some(k), .. } => {
                    if let Some(c) = map_key(k) {
                        held.retain(|&h| h != c);
                        app.post_event(Event::KeyUp(c));
                    }
                }
                SEvent::MouseMotion { xrel, yrel, .. } => {
                    if grabbed {
                        mdx += xrel;
                        mdy -= yrel;
                        mouse_ev = true;
                    }
                }
                SEvent::MouseButtonDown { mouse_btn, .. } | SEvent::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn {
                        sdl2::mouse::MouseButton::Left => 1,
                        sdl2::mouse::MouseButton::Right => 2,
                        sdl2::mouse::MouseButton::Middle => 4,
                        _ => 0,
                    };
                    if let SEvent::MouseButtonDown { .. } = e {
                        mouse_b |= bit;
                        if !grabbed {
                            grabbed = true;
                            sdl.mouse().set_relative_mouse_mode(true);
                        }
                    } else {
                        mouse_b &= !bit;
                    }
                    mouse_ev = true;
                }
                SEvent::Window { win_event: sdl2::event::WindowEvent::FocusLost, .. } => {
                    grabbed = false;
                    sdl.mouse().set_relative_mouse_mode(false);
                    for c in std::mem::take(&mut held) {
                        app.post_event(Event::KeyUp(c));
                    }
                    if mouse_b != 0 {
                        mouse_b = 0;
                        mouse_ev = true;
                    }
                }
                SEvent::JoyAxisMotion { axis_idx, value, .. } => {
                    let v = if value < -12000 { -1 } else if value > 12000 { 1 } else { 0 };
                    if axis_idx == 0 {
                        jx = v;
                    } else if axis_idx == 1 {
                        jy = v;
                    }
                    app.post_event(Event::Joystick { buttons: jb, x: jx, y: jy });
                }
                SEvent::JoyButtonDown { button_idx, .. } => {
                    jb |= 1 << button_idx.min(7);
                    app.post_event(Event::Joystick { buttons: jb, x: jx, y: jy });
                }
                SEvent::JoyButtonUp { button_idx, .. } => {
                    jb &= !(1 << button_idx.min(7));
                    app.post_event(Event::Joystick { buttons: jb, x: jx, y: jy });
                }
                _ => {}
            }
        }
        if mouse_ev {
            // relative motion in window pixels; turn it into pixels of the 640 x 400 picture
            let (ww, _) = canvas.window().size();
            let f = SCREENW as f64 / ww.max(1) as f64;
            app.post_event(Event::Mouse { buttons: mouse_b, dx: (mdx as f64 * f * 2.0).round() as i32, dy: (mdy as f64 * f * 2.0).round() as i32 });
        }
        // run the tics that are due
        let now = Instant::now();
        let mut ran = 0;
        while next <= now && ran < 4 && !app.quit {
            app.tic();
            next += tic;
            ran += 1;
        }
        if next < now {
            next = now;
        }
        if app.gamma_changed {
            app.gamma_changed = false;
            gamma = gamma_table(app.settings.usegamma);
        }
        if ran > 0 {
            app.display();
            let pal_n = app.palette().min(13);
            let pal = &app.gfx.playpal[pal_n * 768..pal_n * 768 + 768];
            let mut lut = [0u32; 256];
            for i in 0..256 {
                let (r, g, b) = (gamma[pal[3 * i] as usize] as u32, gamma[pal[3 * i + 1] as usize] as u32, gamma[pal[3 * i + 2] as usize] as u32);
                lut[i] = 0xff00_0000 | (r << 16) | (g << 8) | b;
            }
            let pixels = &app.screen.pixels;
            tex.with_lock(None, |buf: &mut [u8], pitch: usize| {
                for y in 0..SCREENH {
                    let row = &mut buf[y * pitch..y * pitch + SCREENW * 4];
                    for x in 0..SCREENW {
                        row[x * 4..x * 4 + 4].copy_from_slice(&lut[pixels[y * SCREENW + x] as usize].to_le_bytes());
                    }
                }
            })?;
            canvas.clear();
            canvas.copy(&tex, None, None)?;
            canvas.present();
        } else {
            std::thread::sleep(Duration::from_millis(1));
        }
    }
    Ok(())
}
