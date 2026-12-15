//! SDL2 front end: window, keyboard, optional mouse, sound queue and the 35 Hz clock.
use crate::game::*;
use crate::menu::*;
use crate::sound::FRAMES_PER_TIC;
use sdl2::event::Event;
use sdl2::keyboard::Keycode as K;
use sdl2::pixels::{Color, PixelFormatEnum};
use sdl2::rect::Rect;
use std::time::{Duration, Instant};

const TIC: Duration = Duration::from_nanos(1_000_000_000 / 35);
/// After a long stall, drop the backlog instead of replaying it.
const MAX_BACKLOG: u32 = 10;

/// DOOM key code of an SDL key.
fn doom_key(k: K) -> Option<i32> {
    Some(match k {
        K::Right => KEY_RIGHT,
        K::Left => KEY_LEFT,
        K::Up => KEY_UP,
        K::Down => KEY_DOWN,
        K::Escape => KEY_ESCAPE,
        K::Return | K::KpEnter => KEY_ENTER,
        K::Tab => KEY_TAB,
        K::Backspace => KEY_BACKSPACE,
        K::Pause => KEY_PAUSE,
        K::LShift | K::RShift => KEY_RSHIFT,
        K::LCtrl | K::RCtrl => KEY_RCTRL,
        K::LAlt | K::RAlt => KEY_RALT,
        K::F1 => KEY_F1,
        K::F2 => KEY_F1 + 1,
        K::F3 => KEY_F1 + 2,
        K::F4 => KEY_F1 + 3,
        K::F5 => KEY_F1 + 4,
        K::F6 => KEY_F1 + 5,
        K::F7 => KEY_F1 + 6,
        K::F8 => KEY_F1 + 7,
        K::F9 => KEY_F1 + 8,
        K::F10 => KEY_F1 + 9,
        K::F11 => KEY_F1 + 10,
        K::F12 => KEY_F1 + 11,
        K::KpMinus => '-' as i32,
        K::KpPlus | K::Plus => '=' as i32,
        k => {
            let c = k.into_i32();
            if (32..127).contains(&c) { c } else { return None }
        }
    })
}

pub fn run(g: &mut Game, scale: u32, mouse: bool) -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let win = video.window("DOOM: Necromancer", 320 * scale, 240 * scale).position_centered().resizable().build().map_err(|e| e.to_string())?;
    let mut canvas = win.into_canvas().build().map_err(|e| e.to_string())?;
    let creator = canvas.texture_creator();
    let mut tex = creator.create_texture_streaming(PixelFormatEnum::RGB24, 320, 200).map_err(|e| e.to_string())?;
    if mouse { sdl.mouse().set_relative_mouse_mode(true); }
    // Play on without sound when there is no audio device.
    let audio = sdl.audio().and_then(|a| {
        a.open_queue::<i16, _>(None, &sdl2::audio::AudioSpecDesired { freq: Some(11025), channels: Some(2), samples: Some(512) })
    });
    let audio = match audio {
        Ok(q) => { q.resume(); Some(q) }
        Err(e) => { eprintln!("no sound: {}", e); None }
    };
    g.snd.enabled = audio.is_some();

    let mut pump = sdl.event_pump()?;
    let mut buttons = [false; 3];
    let mut next = Instant::now();
    while !g.quit {
        let now = Instant::now();
        if now < next { std::thread::sleep(next - now); }
        if now > next + TIC * MAX_BACKLOG { next = now; }

        let (mut dx, mut dy) = (0, 0);
        for ev in pump.poll_iter() {
            match ev {
                Event::Quit { .. } => return Ok(()),
                // Key repeat only helps in menus; toggles in the level must not flicker.
                Event::KeyDown { keycode: Some(k), repeat, .. } if !repeat || g.menuactive => if let Some(k) = doom_key(k) { g.key_event(true, k); },
                Event::KeyUp { keycode: Some(k), .. } => if let Some(k) = doom_key(k) { g.key_event(false, k); },
                Event::MouseButtonDown { mouse_btn, .. } | Event::MouseButtonUp { mouse_btn, .. } if mouse => {
                    let i = match mouse_btn { sdl2::mouse::MouseButton::Left => 0, sdl2::mouse::MouseButton::Right => 1, sdl2::mouse::MouseButton::Middle => 2, _ => continue };
                    buttons[i] = matches!(ev, Event::MouseButtonDown { .. });
                }
                Event::MouseMotion { xrel, yrel, .. } if mouse => { dx += xrel; dy -= yrel; }
                _ => {}
            }
        }
        if mouse && !g.menuactive { g.input.mouse(buttons, dx * 4, dy); }

        // The game stands still while the screen melts (spec 09 §14).
        if g.disp.melt.is_some() {
            g.melt_step();
            g.m_drawer();
        } else {
            g.build_ticcmd();
            g.run_tic();
            g.gametic += 1;
            g.update_sounds();
            g.display();
            if g.disp.melt.is_some() { g.gfx.screens[0] = g.gfx.screens[2].clone(); }
        }
        next += TIC;

        if let Some(q) = &audio {
            let mut buf = [0i16; 2 * FRAMES_PER_TIC];
            g.snd.mix(&g.wad, &mut buf);
            // Keep the latency below about 0.15 s.
            if (q.size() as usize) < buf.len() * 2 * 5 { q.queue_audio(&buf)?; }
        }

        let pal = g.gfx.rgb_palette();
        tex.with_lock(None, |out: &mut [u8], pitch: usize| {
            for (row, src) in out.chunks_mut(pitch).zip(g.gfx.screens[0].chunks(320)) {
                for (o, &p) in row.chunks_exact_mut(3).zip(src) { o.copy_from_slice(&pal[p as usize * 3..p as usize * 3 + 3]); }
            }
        })?;
        // Largest 4:3 rectangle: the 320x200 pixels are 1.2 times as tall as wide.
        let (w, h) = canvas.output_size()?;
        let (vw, vh) = if w * 3 > h * 4 { (h * 4 / 3, h) } else { (w, w * 3 / 4) };
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();
        canvas.copy(&tex, None, Rect::new(((w - vw) / 2) as i32, ((h - vh) / 2) as i32, vw.max(1), vh.max(1)))?;
        canvas.present();
    }
    Ok(())
}
