//! The window: SDL2 video, keyboard, mouse and sound around the engine.
mod assets;
mod automap;
mod dehacked;
mod doom;
mod game;
mod hud;
mod info;
mod level;
mod menu;
mod png;
mod render;
mod sound;
mod tables;
mod wad;
#[cfg(test)]
mod shots_test;

use doom::{keys::*, Doom, Event};
use std::rc::Rc;

struct Args(Vec<String>);
impl Args {
    fn has(&self, s: &str) -> bool {
        self.0.iter().any(|a| a.eq_ignore_ascii_case(s))
    }
    fn val(&self, s: &str, k: usize) -> Option<&str> {
        let i = self.0.iter().position(|a| a.eq_ignore_ascii_case(s))?;
        self.0.get(i + k).map(|x| x.as_str())
    }
}

fn gamma_table(level: i32) -> [u8; 256] {
    let mut t = [0u8; 256];
    let g = [1.0, 0.85, 0.7, 0.55, 0.45][level.clamp(0, 4) as usize];
    for i in 0..256 {
        t[i] = ((i as f64 / 255.0).powf(g) * 255.0).round() as u8;
    }
    t
}

fn main() {
    let args = Args(std::env::args().collect());
    let Some(iwad) = args.val("-iwad", 1) else {
        eprintln!("usage: doom-rs -iwad <file> [options]");
        std::process::exit(1);
    };
    let wad = match wad::Wad::load(iwad) {
        Ok(w) => Rc::new(w),
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };
    let sprn: Vec<&str> = info::SPRNAMES.to_vec();
    let assets = Rc::new(assets::Assets::load(&wad, &sprn));
    let mode = if wad.find("MAP01").is_some() { game::GameMode::Commercial } else { game::GameMode::Retail };
    let mut g = game::Game::new(wad.clone(), assets, mode);
    if let Some(d) = wad.get("DEHACKED") {
        let text = String::from_utf8_lossy(d).to_string();
        dehacked::apply(&mut g, &text);
    } else {
        dehacked::apply(&mut g, "");
    }
    let mut d = Doom::new(g);
    // options
    d.g.nomonsters = args.has("-nomonsters");
    d.g.fastparm = args.has("-fast");
    d.g.respawnparm = args.has("-respawn");
    if args.has("-deathmatch") {
        d.g.deathmatch = 1;
    }
    if args.has("-altdeath") {
        d.g.deathmatch = 2;
    }
    if let Some(r) = args.val("-rivals", 1) {
        let c = r.chars().next().unwrap_or('x');
        d.rival_opt = if c.is_ascii_digit() { (c as i32 - '0' as i32).min(7) } else { 0 };
    }
    let mut skill = 2;
    if let Some(s) = args.val("-skill", 1) {
        skill = s.chars().next().map(|c| c as i32 - '1' as i32).unwrap_or(2).clamp(0, 4);
    }
    let mut episode = 1;
    if let Some(e) = args.val("-episode", 1) {
        episode = e.parse().unwrap_or(1);
    }
    let mut map = 1;
    let mut autostart = false;
    if args.has("-warp") {
        autostart = true;
        if mode == game::GameMode::Commercial {
            map = args.val("-warp", 1).and_then(|s| s.parse().ok()).unwrap_or(1);
        } else {
            episode = args.val("-warp", 1).and_then(|s| s.parse().ok()).unwrap_or(1);
            map = args.val("-warp", 2).and_then(|s| s.parse().ok()).unwrap_or(1);
        }
    }
    if args.has("-skill") || args.has("-episode") {
        autostart = true;
    }
    let headless = args.has("-headless");
    d.autopilot = args.has("-autopilot");
    if std::env::var("KART_TRACE").is_ok() || args.has("-trace") {
        game::kart::TRACE.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let shots: Vec<i32> = args.val("-shots", 1).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let shotdir = args.val("-shotdir", 1).unwrap_or("shots").to_string();
    let maxtics: i64 = args.val("-maxtics", 1).and_then(|s| s.parse().ok()).unwrap_or(i64::MAX);
    let script = args.val("-script", 1).map(|p| load_script(p)).unwrap_or_default();

    if let Some(name) = args.val("-record", 1) {
        d.record_name = Some(name.to_string());
        autostart = true;
    }
    if let Some(name) = args.val("-playdemo", 1) {
        d.singledemo = true;
        d.defered_play_demo(name);
    } else if let Some(name) = args.val("-timedemo", 1) {
        d.singledemo = true;
        d.timingdemo = true;
        d.defered_play_demo(name);
    } else if autostart {
        d.init_new(skill, episode, map);
        if d.record_name.is_some() {
            d.begin_recording();
        }
    } else {
        d.start_title();
    }
    if let Some(e) = d.fatal.clone() {
        eprintln!("{}", e);
        std::process::exit(1);
    }
    if headless {
        run_headless(&mut d, &shots, &shotdir, maxtics, &script);
    } else if let Err(e) = run_window(&mut d, &shots, &shotdir, maxtics, &script, &args) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
    if let Some(e) = d.fatal.clone() {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn load_script(path: &str) -> Vec<(i32, Event)> {
    let mut v = Vec::new();
    let Ok(t) = std::fs::read_to_string(path) else { return v };
    for l in t.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        if w.len() < 3 || w[0].starts_with('#') {
            continue;
        }
        let Ok(tic) = w[0].parse::<i32>() else { continue };
        let key = match w[2] {
            "up" => UPARROW,
            "down" => DOWNARROW,
            "left" => LEFTARROW,
            "right" => RIGHTARROW,
            "ctrl" => RCTRL,
            "shift" => RSHIFT,
            "alt" => RALT,
            "space" => b' ' as i32,
            "enter" => ENTER,
            "esc" => ESCAPE,
            "tab" => TAB,
            "backspace" => BACKSPACE,
            "pause" => PAUSE,
            "minus" => MINUS,
            "equals" => EQUALS,
            s if s.starts_with('F') && s.len() > 1 => F1 + s[1..].parse::<i32>().unwrap_or(1) - 1 + if s == "F11" || s == "F12" { 0x57 - 0x3b - 10 } else { 0 },
            s if s.starts_with("mouse") => {
                // mouseDX,DY,BUTTONS
                let p: Vec<i32> = s[5..].split(',').filter_map(|x| x.parse().ok()).collect();
                v.push((tic, Event::Mouse { dx: p.first().copied().unwrap_or(0), dy: p.get(1).copied().unwrap_or(0), buttons: p.get(2).copied().unwrap_or(0) as u8 }));
                continue;
            }
            s => s.chars().next().unwrap() as i32,
        };
        v.push((tic, if w[1] == "press" || w[1] == "keydown" { Event::KeyDown(key) } else { Event::KeyUp(key) }));
    }
    v
}

fn script_events(script: &[(i32, Event)], tic: i32) -> Vec<Event> {
    script.iter().filter(|(t, _)| *t == tic).map(|(_, e)| *e).collect()
}

fn save_shot(d: &Doom, fb: &[u8], pal: usize, dir: &str, tic: i32) {
    let _ = std::fs::create_dir_all(dir);
    let p = &d.g.assets.playpal[pal.min(d.g.assets.playpal.len() - 1)];
    png::write_indexed(&format!("{}/shot_{:06}.png", dir, tic), 640, 400, fb, p);
}

fn run_headless(d: &mut Doom, shots: &[i32], shotdir: &str, maxtics: i64, script: &[(i32, Event)]) {
    let mut display = hud::Display::default();
    let mut fb = vec![0u8; 640 * 400];
    let draw_all = !shots.is_empty() || d.timingdemo;
    if !draw_all {
        d.nodrawers = true;
    }
    let mut n: i64 = 0;
    while !d.quit && d.fatal.is_none() && n < maxtics {
        if display.melting() {
            display.draw(d, &mut fb);
            continue;
        }
        let ev = script_events(script, d.gametic);
        d.run_tic(&ev);
        d.out_sounds.clear();
        n += 1;
        if draw_all {
            let pal = display.draw(d, &mut fb);
            if shots.contains(&(d.gametic)) {
                save_shot(d, &fb, pal, shotdir, d.gametic);
            }
        }
    }
    if d.demorecording {
        d.check_demo_status();
    }
}

fn map_key(k: sdl2::keyboard::Keycode) -> Option<i32> {
    use sdl2::keyboard::Keycode as K;
    Some(match k {
        K::Right => RIGHTARROW,
        K::Left => LEFTARROW,
        K::Up => UPARROW,
        K::Down => DOWNARROW,
        K::Escape => ESCAPE,
        K::Return | K::KpEnter => ENTER,
        K::Tab => TAB,
        K::Backspace => BACKSPACE,
        K::Pause => PAUSE,
        K::Equals | K::KpPlus => EQUALS,
        K::Minus | K::KpMinus => MINUS,
        K::LShift | K::RShift => RSHIFT,
        K::LCtrl | K::RCtrl => RCTRL,
        K::LAlt | K::RAlt => RALT,
        K::F1 => F1,
        K::F2 => F2,
        K::F3 => F3,
        K::F4 => F4,
        K::F5 => F5,
        K::F6 => F6,
        K::F7 => F7,
        K::F8 => F8,
        K::F9 => F9,
        K::F10 => F10,
        K::F11 => F11,
        K::F12 => F12,
        k => {
            let c = k.into_i32();
            if (32..127).contains(&c) {
                (c as u8).to_ascii_lowercase() as i32
            } else {
                return None;
            }
        }
    })
}

fn run_window(d: &mut Doom, shots: &[i32], shotdir: &str, maxtics: i64, script: &[(i32, Event)], args: &Args) -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let scale: u32 = args.val("-scale", 1).and_then(|s| s.parse().ok()).unwrap_or(2);
    let mut wb = video.window("Rocket Kart", 640 * scale, 400 * scale * 6 / 5);
    wb.position_centered().resizable();
    if args.has("-fullscreen") {
        wb.fullscreen_desktop();
    }
    let window = wb.build().map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;
    canvas.set_logical_size(640, 480).map_err(|e| e.to_string())?;
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, 640, 400).map_err(|e| e.to_string())?;
    let mut sound = if args.has("-nosound") || args.has("-nosfx") { None } else { sound::Sound::new(&sdl, &d.g).ok() };
    let mut pump = sdl.event_pump()?;
    let mouse = sdl.mouse();
    let mut display = hud::Display::default();
    let mut fb = vec![0u8; 640 * 400];
    let mut rgb = vec![0u8; 640 * 400 * 3];
    let start = std::time::Instant::now();
    let mut tics_done: i64 = 0;
    let mut buttons: u8 = 0;
    let mut grabbed = false;
    let mut pal = 0;
    let timedemo = d.timingdemo;
    while !d.quit && d.fatal.is_none() && tics_done < maxtics {
        let mut events = Vec::new();
        let (mut dx, mut dy) = (0, 0);
        let mut mouse_ev = false;
        for e in pump.poll_iter() {
            use sdl2::event::Event as E;
            match e {
                E::Quit { .. } => {
                    if d.demorecording {
                        d.check_demo_status();
                    }
                    d.quit = true;
                }
                E::KeyDown { keycode: Some(k), repeat, .. } => {
                    if let Some(c) = map_key(k) {
                        if !repeat || d.menu.active {
                            events.push(Event::KeyDown(c));
                        }
                    }
                }
                E::KeyUp { keycode: Some(k), .. } => {
                    if let Some(c) = map_key(k) {
                        events.push(Event::KeyUp(c));
                    }
                }
                E::MouseMotion { xrel, yrel, .. } => {
                    if grabbed {
                        dx += xrel;
                        dy -= yrel;
                        mouse_ev = true;
                    }
                }
                E::MouseButtonDown { mouse_btn, .. } | E::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn {
                        sdl2::mouse::MouseButton::Left => 1,
                        sdl2::mouse::MouseButton::Right => 2,
                        sdl2::mouse::MouseButton::Middle => 4,
                        _ => 0,
                    };
                    if matches!(e, E::MouseButtonDown { .. }) {
                        buttons |= bit;
                    } else {
                        buttons &= !bit;
                    }
                    mouse_ev = true;
                }
                _ => {}
            }
        }
        if mouse_ev {
            events.push(Event::Mouse { buttons, dx, dy });
        }
        // grab the mouse while playing
        let want_grab = d.gamestate == doom::GameState::Level && !d.menu.active && !d.paused && !d.demoplayback;
        if want_grab != grabbed {
            mouse.set_relative_mouse_mode(want_grab);
            grabbed = want_grab;
        }
        // how many tics are due
        let due = if timedemo { tics_done + 1 } else { (start.elapsed().as_secs_f64() * 35.0) as i64 };
        let mut ran = false;
        let mut pending = Some(events);
        while tics_done < due && !d.quit {
            if display.melting() {
                pal = display.draw(d, &mut fb);
                tics_done += 1;
                ran = true;
                continue;
            }
            let mut ev = pending.take().unwrap_or_default();
            ev.extend(script_events(script, d.gametic));
            d.run_tic(&ev);
            if let Some(s) = &mut sound {
                let evs: Vec<_> = d.out_sounds.drain(..).collect();
                s.update(&d.g, &evs, d.cfg.sfx_volume);
            } else {
                d.out_sounds.clear();
            }
            tics_done += 1;
            ran = true;
            pal = display.draw(d, &mut fb);
            if shots.contains(&d.gametic) {
                save_shot(d, &fb, pal, shotdir, d.gametic);
            }
            if tics_done + 8 < due && !timedemo {
                // far behind: don't try to catch up
                tics_done = due;
            }
        }
        if let Some(ev) = pending {
            // no tic ran: keep the events for the next one
            for e in ev {
                if d.menu_active_responder(e) {
                    continue;
                }
                d.responder(e);
            }
        }
        if ran {
            let gt = gamma_table(d.cfg.usegamma);
            let p = &d.g.assets.playpal[pal.min(d.g.assets.playpal.len() - 1)];
            for (i, &c) in fb.iter().enumerate() {
                let o = c as usize * 3;
                rgb[i * 3] = gt[p[o] as usize];
                rgb[i * 3 + 1] = gt[p[o + 1] as usize];
                rgb[i * 3 + 2] = gt[p[o + 2] as usize];
            }
            tex.update(None, &rgb, 640 * 3).map_err(|e| e.to_string())?;
            canvas.clear();
            canvas.copy(&tex, None, None)?;
            canvas.present();
        } else {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    if d.demorecording {
        d.check_demo_status();
    }
    Ok(())
}
