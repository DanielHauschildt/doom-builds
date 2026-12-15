//! Playing in a window: clock, keyboard, mouse, sound output (spec chapter 01 sections 2 and 3).
use crate::game::*;
use crate::input::*;
use crate::Args;
use sdl2::audio::{AudioQueue, AudioSpecDesired};
use sdl2::event::{Event as Ev, WindowEvent};
use sdl2::keyboard::{Keycode, Scancode};
use sdl2::pixels::{Color, PixelFormatEnum};
use sdl2::rect::Rect;
use sdl2::render::{Canvas, Texture};
use sdl2::video::{FullscreenType, Window};
use std::time::{Duration, Instant};

/// Sample frames that should wait in the sound queue.
const QUEUE: usize = 1100;

struct Out<'a> {
    canvas: Canvas<Window>,
    tex: Texture<'a>,
    audio: Option<AudioQueue<i16>>,
    start: Instant,
}

impl Out<'_> {
    fn now(&self) -> i64 {
        (self.start.elapsed().as_millis() * 35 / 1000) as i64
    }
    fn show(&mut self, g: &Game) {
        if self.tex.update(None, &g.rgb(), 320 * 3).is_err() {
            return;
        }
        let (w, h) = self.canvas.output_size().unwrap_or((960, 720));
        let (vw, vh) = if w * 3 > h * 4 { (h * 4 / 3, h) } else { (w, w * 3 / 4) };
        self.canvas.set_draw_color(Color::RGB(0, 0, 0));
        self.canvas.clear();
        let r = Rect::new(((w - vw) / 2) as i32, ((h - vh) / 2) as i32, vw, vh);
        let _ = self.canvas.copy(&self.tex, None, r);
        self.canvas.present();
    }
    fn feed(&mut self, g: &mut Game) {
        if let Some(a) = &self.audio {
            let have = a.size() as usize / 4;
            if have < QUEUE {
                let n = QUEUE - have;
                let mut buf = vec![0i32; n * 2];
                g.snd.mix(&mut buf, n);
                let v: Vec<i16> = buf.iter().map(|&s| s.clamp(-32768, 32767) as i16).collect();
                let _ = a.queue_audio(&v);
            }
        }
    }
}

fn key_of(k: Option<Keycode>, s: Option<Scancode>) -> u8 {
    let n = match s {
        Some(Scancode::Escape) => 1,
        Some(Scancode::Backspace) => 14,
        Some(Scancode::Tab) => 15,
        Some(Scancode::Return) | Some(Scancode::KpEnter) => 28,
        Some(Scancode::LCtrl) | Some(Scancode::RCtrl) => 29,
        Some(Scancode::LShift) | Some(Scancode::RShift) => 54,
        Some(Scancode::LAlt) | Some(Scancode::RAlt) => 56,
        Some(Scancode::Space) => 57,
        Some(Scancode::CapsLock) => 58,
        Some(Scancode::F1) => 59,
        Some(Scancode::F2) => 60,
        Some(Scancode::F3) => 61,
        Some(Scancode::F4) => 62,
        Some(Scancode::F5) => 63,
        Some(Scancode::F6) => 64,
        Some(Scancode::F7) => 65,
        Some(Scancode::F8) => 66,
        Some(Scancode::F9) => 67,
        Some(Scancode::F10) => 68,
        Some(Scancode::F11) => 87,
        Some(Scancode::F12) => 88,
        Some(Scancode::Pause) => 69,
        Some(Scancode::Home) | Some(Scancode::Kp7) => 71,
        Some(Scancode::Up) | Some(Scancode::Kp8) => 72,
        Some(Scancode::PageUp) | Some(Scancode::Kp9) => 73,
        Some(Scancode::KpMinus) => 74,
        Some(Scancode::Left) | Some(Scancode::Kp4) => 75,
        Some(Scancode::Kp5) => 76,
        Some(Scancode::Right) | Some(Scancode::Kp6) => 77,
        Some(Scancode::KpPlus) => 78,
        Some(Scancode::End) | Some(Scancode::Kp1) => 79,
        Some(Scancode::Down) | Some(Scancode::Kp2) => 80,
        Some(Scancode::PageDown) | Some(Scancode::Kp3) => 81,
        Some(Scancode::Insert) | Some(Scancode::Kp0) => 82,
        Some(Scancode::Delete) | Some(Scancode::KpPeriod) => 83,
        Some(Scancode::KpMultiply) => 55,
        Some(Scancode::PrintScreen) => 126,
        _ => -1,
    };
    if n >= 0 {
        return key_of_scancode(n);
    }
    match k {
        Some(k) if (33..127).contains(&k.into_i32()) => k.into_i32() as u8,
        _ => 0,
    }
}

pub fn run(g: &mut Game, args: &Args) {
    if let Err(e) = play(g, args) {
        crate::fatal(&format!("no window: {}", e));
    }
}

fn play(g: &mut Game, args: &Args) -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    sdl2::hint::set("SDL_RENDER_SCALE_QUALITY", "0");
    let window = video.window("doom-rs", 960, 720).position_centered().resizable().build().map_err(|e| e.to_string())?;
    let canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    let creator = canvas.texture_creator();
    let tex = creator.create_texture_streaming(PixelFormatEnum::RGB24, 320, 200).map_err(|e| e.to_string())?;
    let audio = if g.snd.enabled {
        let want = AudioSpecDesired { freq: Some(11025), channels: Some(2), samples: Some(256) };
        match sdl.audio().and_then(|a| a.open_queue::<i16, _>(None, &want)) {
            Ok(q) => {
                q.resume();
                Some(q)
            }
            Err(e) => {
                eprintln!("no sound: {}", e);
                None
            }
        }
    } else {
        None
    };
    let mut out = Out { canvas, tex, audio, start: Instant::now() };
    if args.has("-fullscreen") || g.cfg.num("fullscreen") != 0 {
        let _ = out.canvas.window_mut().set_fullscreen(FullscreenType::Desktop);
    }
    let mut pump = sdl.event_pump()?;
    let mut last = out.now();
    let mut cmds: std::collections::VecDeque<Cmd> = Default::default();
    let mut groups = 0;
    let usemouse = g.cfg.num("use_mouse") != 0 && !args.has("-nomouse");
    let (mut buttons, mut grabbed, mut focus) = (0, false, true);
    loop {
        // new time steps: reports, menu, command
        let mut steps = out.now() - last;
        while steps <= 0 && cmds.is_empty() {
            std::thread::sleep(Duration::from_millis(1));
            out.feed(g);
            steps = out.now() - last;
        }
        last += steps;
        for _ in 0..steps.min(70) {
            let (mut mx, mut my, mut moved) = (0, 0, false);
            while let Some(e) = pump.poll_event() {
                match e {
                    Ev::Quit { .. } => g.m_close_window(),
                    Ev::Window { win_event: WindowEvent::FocusLost, .. } => focus = false,
                    Ev::Window { win_event: WindowEvent::FocusGained, .. } => focus = true,
                    Ev::KeyDown { keycode, scancode, repeat, keymod, .. } => {
                        if scancode == Some(Scancode::Return) && keymod.intersects(sdl2::keyboard::Mod::LALTMOD) {
                            let full = out.canvas.window().fullscreen_state() == FullscreenType::Off;
                            let t = if full { FullscreenType::Desktop } else { FullscreenType::Off };
                            let _ = out.canvas.window_mut().set_fullscreen(t);
                            continue;
                        }
                        let k = key_of(keycode, scancode);
                        if k != 0 && (!repeat || g.menu.active) {
                            g.responder(Event::Down(k));
                        }
                    }
                    Ev::KeyUp { keycode, scancode, .. } => {
                        let k = key_of(keycode, scancode);
                        if k != 0 {
                            g.responder(Event::Up(k));
                        }
                    }
                    Ev::MouseMotion { xrel, yrel, .. } if grabbed => {
                        mx += xrel * 4;
                        my -= yrel * 4;
                        moved = true;
                    }
                    Ev::MouseButtonDown { mouse_btn, .. } if usemouse => {
                        buttons |= button(mouse_btn);
                        moved = true;
                    }
                    Ev::MouseButtonUp { mouse_btn, .. } if usemouse => {
                        buttons &= !button(mouse_btn);
                        moved = true;
                    }
                    _ => {}
                }
            }
            if moved {
                g.responder(Event::Mouse(buttons, mx, my));
            }
            g.m_ticker();
            if cmds.len() < 3 {
                let c = g.build_cmd();
                cmds.push_back(c);
            }
        }
        if g.quit {
            return Ok(());
        }
        let want = usemouse && focus && g.phase == Phase::Level && !g.menu.active && !g.paused && !g.demoplayback;
        if want != grabbed {
            grabbed = want;
            sdl.mouse().set_relative_mouse_mode(want);
        }
        if g.menu.quitting.is_some() {
            // only the last sound is still heard
            cmds.clear();
            out.feed(g);
            continue;
        }
        while let Some(c) = cmds.pop_front() {
            if !g.run_tic(c) || g.quit {
                return Ok(());
            }
        }
        groups += 1;
        if groups < 2 {
            continue;
        }
        g.update_sounds();
        g.display();
        if g.disp.wiped {
            melt(g, &mut out);
            last = out.now();
        } else {
            out.show(g);
        }
        out.feed(g);
    }
}

fn button(b: sdl2::mouse::MouseButton) -> i32 {
    match b {
        sdl2::mouse::MouseButton::Left => 1,
        sdl2::mouse::MouseButton::Right => 2,
        sdl2::mouse::MouseButton::Middle => 4,
        _ => 0,
    }
}

/// One step of the melt (spec chapter 09 section 14.2). Returns true if a band moved.
pub fn melt_step(ofs: &mut [i32]) -> bool {
    let mut changed = false;
    for f in ofs.iter_mut() {
        if *f < 0 {
            *f += 1;
            changed = true;
        } else if *f < 200 {
            *f = (*f + if *f < 16 { *f + 1 } else { 8 }).min(200);
            changed = true;
        }
    }
    changed
}
pub fn melt_picture(ofs: &[i32], old: &[u8], new: &[u8], out: &mut [u8]) {
    for (b, &f) in ofs.iter().enumerate() {
        let f = f.max(0) as usize;
        for y in 0..200 {
            for x in [2 * b, 2 * b + 1] {
                out[y * 320 + x] = if y < f { new[y * 320 + x] } else { old[(y - f) * 320 + x] };
            }
        }
    }
}

fn melt(g: &mut Game, out: &mut Out) {
    let new = g.screen.clone();
    let old = std::mem::take(&mut g.disp.wipestart);
    let mut ofs = std::mem::take(&mut g.disp.wipeofs);
    let mut last = out.now() - 1;
    loop {
        let mut n = out.now() - last;
        while n <= 0 {
            std::thread::sleep(Duration::from_millis(2));
            out.feed(g);
            n = out.now() - last;
        }
        last += n;
        let mut changed = false;
        for _ in 0..n {
            changed |= melt_step(&mut ofs);
        }
        let mut pic = std::mem::take(&mut g.screen);
        melt_picture(&ofs, &old, &new, &mut pic);
        g.screen = pic;
        g.m_drawer();
        out.show(g);
        out.feed(g);
        if !changed {
            break;
        }
    }
    g.screen = new;
}
