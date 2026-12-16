//! SDL2 window, keyboard and audio output.
use crate::display::melt_step;
use crate::game::*;
use crate::menu::*;
use crate::{fixed::fatal, FRAMES_PER_TIC};
use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::Scancode as S;
use std::time::{Duration, Instant};

/// SDL scancode to Doom key code (letters and digits are ASCII by position).
fn doom_key(s: S) -> Option<i32> {
    let n = s as i32;
    Some(match s {
        S::Num0 => '0' as i32,
        _ if (S::A as i32..=S::Z as i32).contains(&n) => 'a' as i32 + n - S::A as i32,
        _ if (S::Num1 as i32..=S::Num9 as i32).contains(&n) => '1' as i32 + n - S::Num1 as i32,
        _ if (S::F1 as i32..=S::F10 as i32).contains(&n) => KEY_F1 + n - S::F1 as i32,
        S::F11 => KEY_F11,
        S::F12 => KEY_F12,
        S::Tab => KEY_TAB,
        S::Return | S::KpEnter => KEY_ENTER,
        S::Escape => KEY_ESCAPE,
        S::Space => ' ' as i32,
        S::Backspace | S::Delete => KEY_BACKSPACE,
        S::Minus | S::KpMinus => KEY_MINUS,
        S::Equals | S::KpPlus => KEY_EQUALS,
        S::Comma => ',' as i32,
        S::Period => '.' as i32,
        S::Slash => '/' as i32,
        S::Semicolon => ';' as i32,
        S::Apostrophe => '\'' as i32,
        S::LeftBracket => '[' as i32,
        S::RightBracket => ']' as i32,
        S::Left | S::Kp4 => KEY_LEFTARROW,
        S::Right | S::Kp6 => KEY_RIGHTARROW,
        S::Up | S::Kp8 => KEY_UPARROW,
        S::Down | S::Kp2 => KEY_DOWNARROW,
        S::LCtrl | S::RCtrl => KEY_RCTRL,
        S::LShift | S::RShift => KEY_RSHIFT,
        S::LAlt | S::RAlt => KEY_RALT,
        S::Pause => KEY_PAUSE,
        _ => return None,
    })
}

fn ok<T, E: std::fmt::Display>(r: Result<T, E>) -> T {
    r.unwrap_or_else(|e| fatal(&format!("SDL: {e}")))
}

pub fn run(mut g: Game, maxtics: Option<i32>) {
    let sdl = ok(sdl2::init());
    let video = ok(sdl.video());
    let window = ok(video.window("doom-rs", 960, 720).position_centered().resizable().build());
    let mut canvas = ok(window.into_canvas().build());
    // 320x200 shown at 4:3, as on a VGA monitor
    ok(canvas.set_logical_size(320 * 4, 240 * 4));
    let creator = canvas.texture_creator();
    let mut tex = ok(creator.create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, 320, 200));
    sdl.mouse().show_cursor(false);
    // No audio device is not an error: the game then runs silently.
    let want = sdl2::audio::AudioSpecDesired { freq: Some(11025), channels: Some(2), samples: Some(512) };
    let queue = sdl.audio().and_then(|a| a.open_queue::<i16, _>(None, &want));
    let queue = queue.map_err(|e| eprintln!("no sound: {e}")).ok();
    if let Some(q) = &queue {
        q.resume();
    }
    let mut events = ok(sdl.event_pump());
    let playpal = g.wad.lump("PLAYPAL").to_vec();
    let tic = Duration::from_nanos(1_000_000_000 / 35);
    let mut next = Instant::now();
    let mut melt: Option<(Vec<i32>, Vec<u8>)> = None;
    let mut shown = vec![0u8; 64000];
    let mut pcm = vec![];
    loop {
        for e in events.poll_iter() {
            match e {
                Event::Quit { .. } => return,
                Event::KeyDown { scancode: Some(s), repeat, .. } => {
                    // Key repeat matters only in the menus.
                    if let Some(k) = doom_key(s).filter(|_| !repeat || g.menu.active) {
                        g.key_event(k, true);
                    }
                }
                Event::KeyUp { scancode: Some(s), .. } => {
                    if let Some(k) = doom_key(s) {
                        g.key_event(k, false);
                    }
                }
                Event::Window { win_event: WindowEvent::FocusLost, .. } => g.menu.clear_keys(),
                _ => {}
            }
        }
        if let Some((y, start)) = &mut melt {
            // No game tics run during a melt.
            if melt_step(y, start, &g.r.screens[0], &mut shown) {
                melt = None;
            }
        } else {
            g.netcmd = g.g_build_ticcmd();
            g.run_tic();
            g.gametic += 1;
            if g.quit || maxtics.is_some_and(|m| g.gametic >= m) {
                return;
            }
            g.s_update_sounds();
            if g.d_display() {
                melt = Some((g.disp.melt.clone(), g.r.screens[2].clone()));
            } else {
                shown.copy_from_slice(&g.r.screens[0]);
            }
        }
        if let Some(q) = &queue {
            pcm.clear();
            g.snd.mix(&g.wad, FRAMES_PER_TIC, &mut pcm);
            // Drop a tic of sound if the device lags more than ~0.15 s.
            if q.size() < (FRAMES_PER_TIC * 4 * 5) as u32 {
                ok(q.queue_audio(&pcm));
            }
        }
        let pal = g.r.rgb_palette(&playpal);
        ok(tex.with_lock(None, |px, pitch| {
            for (row, src) in px.chunks_mut(pitch).zip(shown.chunks(320)) {
                for (d, &s) in row.chunks_exact_mut(3).zip(src) {
                    d.copy_from_slice(&pal[s as usize * 3..][..3]);
                }
            }
        }));
        canvas.clear();
        ok(canvas.copy(&tex, None, None));
        canvas.present();
        next += tic;
        match next.checked_duration_since(Instant::now()) {
            Some(d) => std::thread::sleep(d),
            None => next = Instant::now(), // too slow: do not try to catch up
        }
    }
}
