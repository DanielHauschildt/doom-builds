// Interactive SDL2 front end: window, keyboard/mouse input, audio output.
use crate::display::Display;
use crate::game::*;
use crate::input::*;
use sdl2::audio::AudioSpecDesired;
use sdl2::event::Event as SdlEvent;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use std::time::{Duration, Instant};

fn map_key(k: Keycode) -> Option<i32> {
    use crate::am::*;
    use crate::menu::*;
    Some(match k {
        Keycode::Right => KEY_RIGHTARROW,
        Keycode::Left => KEY_LEFTARROW,
        Keycode::Up => KEY_UPARROW,
        Keycode::Down => KEY_DOWNARROW,
        Keycode::Escape => KEY_ESCAPE,
        Keycode::Return | Keycode::KpEnter => KEY_ENTER,
        Keycode::Tab => KEY_TAB,
        Keycode::Backspace | Keycode::Delete => KEY_BACKSPACE,
        Keycode::F1 => KEY_F1, Keycode::F2 => KEY_F2, Keycode::F3 => KEY_F3, Keycode::F4 => KEY_F4,
        Keycode::F5 => KEY_F5, Keycode::F6 => KEY_F6, Keycode::F7 => KEY_F7, Keycode::F8 => KEY_F8,
        Keycode::F9 => KEY_F9, Keycode::F10 => KEY_F10, Keycode::F11 => KEY_F11, Keycode::F12 => KEY_F12,
        Keycode::LShift | Keycode::RShift => KEY_RSHIFT,
        Keycode::LCtrl | Keycode::RCtrl => KEY_RCTRL,
        Keycode::LAlt | Keycode::RAlt => KEY_RALT,
        Keycode::Pause => KEY_PAUSE,
        Keycode::KpMinus => b'-' as i32,
        Keycode::KpPlus => b'=' as i32,
        other => {
            let v = other.into_i32();
            if (32..127).contains(&v) { (v as u8).to_ascii_lowercase() as i32 } else { return None; }
        }
    })
}

pub fn run(mut g: Game, mut disp: Display) {
    let sdl = sdl2::init().unwrap_or_else(|e| crate::fatal(&format!("SDL init failed: {}", e)));
    let video = sdl.video().unwrap_or_else(|e| crate::fatal(&format!("SDL video failed: {}", e)));
    let window = video.window("doom-rs", 960, 720).position_centered().resizable().build()
        .unwrap_or_else(|e| crate::fatal(&format!("cannot create window: {}", e)));
    let mut canvas = window.into_canvas().present_vsync().build().unwrap_or_else(|e| crate::fatal(&format!("canvas: {}", e)));
    let _ = canvas.set_logical_size(320, 240);
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, 320, 200).unwrap();
    let audio = sdl.audio().ok();
    let queue = audio.as_ref().and_then(|a| {
        a.open_queue::<i16, _>(None, &AudioSpecDesired { freq: Some(11025), channels: Some(2), samples: Some(512) }).ok()
    });
    if let Some(q) = &queue { q.resume(); }
    sdl.mouse().set_relative_mouse_mode(true);
    let mut pump = sdl.event_pump().unwrap();
    let start = Instant::now();
    let mut tics_run: u64 = 0;
    let mut quit_at: Option<Instant> = None;
    let mut mstate = 0i32;
    'main: loop {
        let mut mdx = 0;
        let mut mbuttons = 0;
        let mut mouse_ev = false;
        for e in pump.poll_iter() {
            match e {
                SdlEvent::Quit { .. } => break 'main,
                SdlEvent::KeyDown { keycode: Some(k), repeat, .. } => {
                    if let Some(c) = map_key(k) {
                        if repeat && !g.menuactive { continue; }
                        g.process_event(Event { ty: EvType::KeyDown, data1: c, data2: 0, data3: 0 });
                    }
                }
                SdlEvent::KeyUp { keycode: Some(k), .. } => {
                    if let Some(c) = map_key(k) { g.process_event(Event { ty: EvType::KeyUp, data1: c, data2: 0, data3: 0 }); }
                }
                SdlEvent::MouseMotion { xrel, mousestate, .. } => {
                    mdx += xrel;
                    let _ = mousestate;
                    mbuttons = mstate;
                    mouse_ev = true;
                }
                SdlEvent::MouseButtonDown { mouse_btn, .. } => {
                    mstate |= btn_bit(mouse_btn);
                    mbuttons = mstate;
                    mouse_ev = true;
                }
                SdlEvent::MouseButtonUp { mouse_btn, .. } => {
                    mstate &= !btn_bit(mouse_btn);
                    mbuttons = mstate;
                    mouse_ev = true;
                }
                _ => {}
            }
        }
        if mouse_ev {
            g.process_event(Event { ty: EvType::Mouse, data1: mbuttons, data2: mdx * 4, data3: 0 });
        }
        let target = (start.elapsed().as_secs_f64() * 35.0) as u64;
        let mut ran = 0;
        while tics_run < target && ran < 5 {
            if g.advancedemo { g.d_do_advance_demo(); }
            g.m_ticker();
            let cp = g.consoleplayer;
            g.netcmds[cp] = g.g_build_ticcmd();
            g.g_ticker();
            if g.quit { break 'main; }
            g.gametic += 1;
            tics_run += 1;
            ran += 1;
            let mut chunk = Vec::with_capacity(630);
            g.s_update_sounds();
            g.mix_audio(315, &mut chunk);
            if let Some(q) = &queue {
                if q.size() < 11025 * 4 / 4 { let _ = q.queue_audio(&chunk); }
            }
        }
        if tics_run < target { tics_run = target; }
        disp.display(&mut g);
        let pal = disp.palette_rgb(&g);
        let scr = &disp.r.screens[0];
        tex.with_lock(None, |buf: &mut [u8], pitch: usize| {
            for y in 0..200 {
                for x in 0..320 {
                    let p = scr[y * 320 + x] as usize * 3;
                    let o = y * pitch + x * 3;
                    buf[o..o + 3].copy_from_slice(&pal[p..p + 3]);
                }
            }
        }).unwrap();
        canvas.clear();
        let _ = canvas.copy(&tex, None, None);
        canvas.present();
        if g.mn.quit_requested && quit_at.is_none() { quit_at = Some(Instant::now() + Duration::from_millis(1500)); }
        if let Some(t) = quit_at { if Instant::now() >= t { break 'main; } }
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn btn_bit(b: sdl2::mouse::MouseButton) -> i32 {
    match b { sdl2::mouse::MouseButton::Left => 1, sdl2::mouse::MouseButton::Right => 2, sdl2::mouse::MouseButton::Middle => 4, _ => 0 }
}
