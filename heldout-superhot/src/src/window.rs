//! SDL2 front end: 35 Hz loop, keyboard, scaled 4:3 picture, sound effects.
use crate::game::*;
use crate::input::*;
use crate::math::fatal;
use crate::Outputs;
use sdl2::event::Event;
use sdl2::keyboard::Keycode as K;
use std::time::{Duration, Instant};

fn doom_key(k: K) -> Option<u8> {
    Some(match k {
        K::Right => KEY_RIGHT, K::Left => KEY_LEFT, K::Up => KEY_UP, K::Down => KEY_DOWN,
        K::Escape => KEY_ESC, K::Return | K::KpEnter => KEY_ENTER, K::Tab => KEY_TAB, K::Backspace => KEY_BACKSPACE, K::Pause => KEY_PAUSE,
        K::LShift | K::RShift => KEY_SHIFT, K::LCtrl | K::RCtrl => KEY_CTRL, K::LAlt | K::RAlt => KEY_ALT,
        K::F11 => KEY_F11, K::F12 => KEY_F12, K::KpMinus => b'-', K::KpPlus => b'=',
        _ => {
            let c = k.into_i32();
            let (f1, f10) = (K::F1.into_i32(), K::F10.into_i32());
            if (f1..=f10).contains(&c) { KEY_F1 + (c - f1) as u8 } else if (32..127).contains(&c) { c as u8 } else { return None }
        }
    })
}
fn ok<T, E: std::fmt::Display>(r: Result<T, E>) -> T { r.unwrap_or_else(|e| fatal(&format!("SDL: {e}"))) }

pub fn run(g: &mut Game, out: &mut Outputs) {
    let sdl = ok(sdl2::init());
    let video = ok(sdl.video());
    let win = ok(video.window("doom-rs", 960, 720).position_centered().resizable().build());
    let mut canvas = ok(win.into_canvas().build());
    ok(canvas.set_logical_size(960, 720));
    let tc = canvas.texture_creator();
    let mut tex = ok(tc.create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, 320, 200));
    let mut pump = ok(sdl.event_pump());
    // playing without a sound device is fine
    let queue = sdl.audio().ok().and_then(|a| {
        a.open_queue::<i16, _>(None, &sdl2::audio::AudioSpecDesired { freq: Some(11025), channels: Some(2), samples: Some(512) }).ok()
    });
    if let Some(q) = &queue { q.resume(); }
    let tic = Duration::from_nanos(1_000_000_000 / 35);
    let mut next = Instant::now();
    let mut pcm = Vec::new();
    let mut shown = vec![0u8; 64000];
    loop {
        for e in pump.poll_iter() {
            match e {
                Event::Quit { .. } => return,
                Event::KeyDown { keycode: Some(k), repeat, .. } => if let Some(k) = doom_key(k) {
                    // key repeat is useful only inside menus
                    if !repeat || g.menuactive { g.key_event(true, k); }
                },
                Event::KeyUp { keycode: Some(k), .. } => if let Some(k) = doom_key(k) { g.key_event(false, k); },
                _ => {}
            }
        }
        // after a stall, catch up at most a few tics
        let now = Instant::now();
        if now > next + tic * 6 { next = now; }
        let mut n = 0;
        while Instant::now() >= next && n < 6 {
            g.build_ticcmd();
            if !g.run_tic(out) || g.quit { return; }
            g.update_sounds();
            pcm.clear();
            g.snd.mix(315, &mut pcm);
            if let Some(q) = &queue { if q.size() < 315 * 4 * 6 { let _ = q.queue_audio(&pcm); } }
            next += tic;
            n += 1;
        }
        if n == 0 { std::thread::sleep((next - Instant::now().min(next)).min(Duration::from_millis(5))); continue; }
        g.display();
        let pal = g.palette_rgb();
        let mut present = |fb: &[u8]| {
            ok(tex.with_lock(None, |d: &mut [u8], pitch| {
                for y in 0..200 { for x in 0..320 { let c = fb[y * 320 + x] as usize * 3; d[y * pitch + x * 3..y * pitch + x * 3 + 3].copy_from_slice(&pal[c..c + 3]); } }
            }));
            canvas.clear();
            ok(canvas.copy(&tex, None, None));
            canvas.present();
        };
        if let Some((start, mut y)) = g.ui.disp.wipe.take() {
            while !crate::ui::melt_step(&mut y, &start, &g.rend.fb, &mut shown) {
                present(&shown);
                pump.pump_events();
                std::thread::sleep(tic);
            }
            next = Instant::now();
        }
        present(&g.rend.fb);
    }
}
