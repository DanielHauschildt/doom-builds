//! The window: SDL2 for keys, mouse, picture and sound. Everything else is in the library.
use crate::Args;
use doom::app::App;
use doom::audio::Mixer;
use doom::game::{tables, Phase};
use doom::ui::input::Event as Report;
use doom::ui::settings::key;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::Keycode as K;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use sdl2::rect::Rect;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Out(Arc<Mutex<Mixer>>);
impl AudioCallback for Out {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        match self.0.lock() {
            Ok(mut m) => m.mix(out, true),
            Err(_) => out.fill(0),
        }
    }
}

fn key_number(k: K) -> u8 {
    match k {
        K::Right => key::RIGHT,
        K::Left => key::LEFT,
        K::Up => key::UP,
        K::Down => key::DOWN,
        K::Escape => key::ESC,
        K::Return | K::KpEnter => key::ENTER,
        K::Tab => key::TAB,
        K::Backspace => key::BACK,
        K::Pause => key::PAUSE,
        K::LShift | K::RShift => key::SHIFT,
        K::LCtrl | K::RCtrl => key::CTRL,
        K::LAlt | K::RAlt => key::ALT,
        K::CapsLock => key::CAPS,
        K::ScrollLock => key::SCROLL,
        K::Home => key::HOME,
        K::End => key::END,
        K::PageUp => key::PGUP,
        K::PageDown => key::PGDN,
        K::Insert => key::INS,
        K::Delete => key::DEL,
        K::PrintScreen => key::PRINT,
        K::F1 => key::F1,
        K::F2 => key::F2,
        K::F3 => key::F3,
        K::F4 => key::F4,
        K::F5 => key::F5,
        K::F6 => key::F6,
        K::F7 => key::F7,
        K::F8 => key::F8,
        K::F9 => key::F9,
        K::F10 => key::F10,
        K::F11 => key::F11,
        K::F12 => key::F12,
        K::KpPlus => b'+',
        K::KpMinus => b'-',
        K::KpMultiply => b'*',
        k => {
            let n = k.into_i32();
            if (32..127).contains(&n) { n as u8 } else { 0 }
        }
    }
}

/// Keys and mouse since the last time step.
#[derive(Default)]
struct Hands {
    buttons: u32,
    dx: i32,
    dy: i32,
    changed: bool,
    grab: bool,
    /// keys that are down, to let them go when the window loses the keyboard
    down: Vec<u8>,
}

impl Hands {
    fn poll(&mut self, pump: &mut sdl2::EventPump, app: &mut App) {
        for e in pump.poll_iter() {
            match e {
                Event::Quit { .. } => app.ask_quit(),
                Event::KeyDown { keycode: Some(k), repeat, keymod, .. } => {
                    if k == K::Return && keymod.intersects(sdl2::keyboard::Mod::LALTMOD) {
                        app.toggle_fullscreen = true;
                        continue;
                    }
                    let n = key_number(k);
                    if n == 0 || (repeat && !app.menu.active() && !app.hud.chat) {
                        continue;
                    }
                    if n == key::SHIFT {
                        app.shift = true;
                    }
                    if n == key::ALT {
                        app.alt = true;
                    }
                    self.flush(app);
                    self.down.push(n);
                    app.event(Report::Down(n));
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    let n = key_number(k);
                    if n == key::SHIFT {
                        app.shift = false;
                    }
                    if n == key::ALT {
                        app.alt = false;
                    }
                    self.down.retain(|d| *d != n);
                    if n != 0 {
                        app.event(Report::Up(n));
                    }
                }
                Event::MouseMotion { xrel, yrel, .. } if self.grab || app.menu.active() => {
                    self.dx += xrel;
                    self.dy -= yrel;
                    self.changed = true;
                }
                Event::MouseButtonDown { mouse_btn, .. } => self.button(mouse_btn, true),
                Event::MouseButtonUp { mouse_btn, .. } => self.button(mouse_btn, false),
                Event::MouseWheel { y, .. } if y != 0 => app.input.wheel(y),
                Event::Window { win_event: WindowEvent::FocusLost, .. } => {
                    for n in self.down.drain(..) {
                        app.event(Report::Up(n));
                    }
                    (app.shift, app.alt) = (false, false);
                    self.buttons = 0;
                    self.changed = true;
                }
                _ => {}
            }
        }
        self.flush(app);
    }
    fn button(&mut self, b: MouseButton, on: bool) {
        let n = match b {
            MouseButton::Left => 0,
            MouseButton::Right => 1,
            MouseButton::Middle => 2,
            MouseButton::X1 => 3,
            MouseButton::X2 => 4,
            _ => return,
        };
        if on { self.buttons |= 1 << n } else { self.buttons &= !(1 << n) }
        self.changed = true;
    }
    fn flush(&mut self, app: &mut App) {
        if self.changed {
            app.event(Report::Mouse(self.buttons, self.dx, self.dy));
            (self.dx, self.dy, self.changed) = (0, 0, false);
        }
    }
}

struct Music {
    serial: u32,
    paused: bool,
    volume: i32,
}

/// Tells the sound device what is running now.
fn hear(app: &mut App, mixer: &Arc<Mutex<Mixer>>, m: &mut Music, device: bool, sound: bool) {
    let Ok(mut x) = mixer.lock() else { return };
    if sound {
        x.set(&app.g.snd.chan);
    }
    if m.volume != app.g.snd.music_volume {
        m.volume = app.g.snd.music_volume;
        x.music.volume(m.volume * 8);
    }
    if m.serial != app.g.music_serial {
        m.serial = app.g.music_serial;
        m.paused = false;
        if let Some((n, looping)) = app.g.music {
            let name = tables::MUSIC[n as usize];
            let lump = if name == "intro" { app.g.wad.get("D_INTROA").or(app.g.wad.get("D_INTRO")) } else { app.g.wad.get(&format!("D_{name}")) };
            x.music.play(lump.filter(|_| device), looping);
        }
    }
    if m.paused != app.g.music_paused {
        m.paused = app.g.music_paused;
        x.music.pause(m.paused);
    }
}

pub fn run(a: &Args, app: &mut App) {
    let die = |e: String| -> ! { doom::game::fatal(&format!("SDL: {e}")) };
    sdl2::hint::set("SDL_RENDER_SCALE_QUALITY", "linear");
    sdl2::hint::set("SDL_VIDEO_X11_NET_WM_BYPASS_COMPOSITOR", "0");
    let sdl = sdl2::init().unwrap_or_else(|e| die(e));
    let video = sdl.video().unwrap_or_else(|e| die(e));
    let (w, h) = (app.set.num("window_width").clamp(320, 8192) as u32, app.set.num("window_height").clamp(240, 8192) as u32);
    let mut win = video.window("doom-rs: Paint", w, h).position_centered().resizable().build().unwrap_or_else(|e| die(e.to_string()));
    let mut full = (app.set.num("fullscreen") != 0 || a.has("-fullscreen")) && !a.has("-window");
    if full {
        let _ = win.set_fullscreen(sdl2::video::FullscreenType::Desktop);
    }
    let mut canvas = win.into_canvas().build().unwrap_or_else(|e| die(e.to_string()));
    let maker = canvas.texture_creator();
    // the picture is enlarged sharply to this size first, and smoothly from there to the window
    const TW: usize = 1280;
    const TH: usize = 800;
    let mut tex = maker.create_texture_streaming(PixelFormatEnum::ARGB8888, TW as u32, TH as u32).unwrap_or_else(|e| die(e.to_string()));
    let mut pump = sdl.event_pump().unwrap_or_else(|e| die(e));

    let quiet = a.has("-nosound");
    let mixer = Arc::new(Mutex::new(Mixer::new(app.g.wad.clone(), 44100, true)));
    let device = (!quiet)
        .then(|| {
            let want = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
            sdl.audio().and_then(|s| s.open_playback(None, &want, |_| Out(mixer.clone())))
        })
        .and_then(|d| d.map_err(|e| eprintln!("No sound: {e}")).ok());
    if let Some(d) = &device {
        d.resume();
    }
    let (music_on, sound_on) = (!a.has("-nomusic") && device.is_some(), !a.has("-nosfx") && device.is_some());
    let mut music = Music { serial: 0, paused: false, volume: -1 };

    // with -record, the state lines of the game as it is played
    let mut hash = a.val("-statehash").map(crate::create);
    let mut hands = Hands::default();
    let timed = app.g.demo.timed;
    let show = std::env::var_os("DOOM_RS_TIMES").is_some();
    let (mut pictures, mut busy, mut slow) = (0u32, 0.0f64, 0.0f64);
    let begin = Instant::now();
    let clock = || begin.elapsed().as_millis() as i64 * 35 / 1000;
    let mut step = clock();
    let mut last_draw = step;
    let mut waiting: Vec<doom::game::Cmd> = vec![];
    let mut first = true;
    let mut start = None;
    'all: loop {
        // ---- input: once for each new time step ----
        let now = clock();
        if now > step || timed {
            let steps = if timed { 1 } else { now - step };
            step = now;
            hands.poll(&mut pump, app);
            let grab = canvas.window().has_input_focus() && app.g.phase == Phase::Level && !app.menu.active() && !app.g.paused && !app.g.demo.playing && app.set.num("use_mouse") != 0;
            if grab != hands.grab {
                hands.grab = grab;
                sdl.mouse().set_relative_mouse_mode(grab);
                // the jump of the pointer isn't a movement
                pump.pump_events();
                let _ = pump.relative_mouse_state();
            }
            if std::mem::take(&mut app.toggle_fullscreen) {
                full = !full;
                app.set.set("fullscreen", full as i32);
                let _ = canvas.window_mut().set_fullscreen(if full { sdl2::video::FullscreenType::Desktop } else { sdl2::video::FullscreenType::Off });
            }
            if let Some(n) = &mut app.menu.leaving {
                *n -= steps as i32;
                if *n <= 0 {
                    break;
                }
            }
            if app.melt.is_none() {
                for _ in 0..steps.min(3) {
                    app.menu.tic();
                    if waiting.len() < 3 {
                        waiting.push(app.make_command());
                    }
                }
            }
        } else if waiting.is_empty() {
            std::thread::sleep(Duration::from_millis(1));
            continue;
        }
        let t = Instant::now();
        // ---- the game ----
        if app.melt.is_none() && app.menu.leaving.is_none() {
            for c in waiting.drain(..) {
                app.g.local_cmds[app.g.consoleplayer] = c;
                if !app.tic() || app.g.quit {
                    break 'all;
                }
                start.get_or_insert(Instant::now());
                if let (Some(w), Phase::Level) = (&mut hash, app.g.phase) {
                    use std::io::Write;
                    let _ = writeln!(w, "{}", app.g.state_line(false).0);
                }
            }
            if std::mem::take(&mut first) {
                continue;
            }
            let steps = (clock() - last_draw).max(1) as i32;
            last_draw = clock();
            app.g.update_sounds(steps);
            hear(app, &mixer, &mut music, music_on, sound_on);
            app.draw();
            if app.melt.is_some() {
                app.melt_steps(1);
            }
            if std::mem::take(&mut app.g.screenshot) {
                screenshot(app);
            }
        } else if app.melt.is_some() {
            let steps = (clock() - last_draw).max(1) as i32;
            last_draw = clock();
            app.melt_steps(steps);
        }
        // ---- to the screen ----
        let p = &app.out;
        let colors: Vec<u32> = p.pal.chunks_exact(3).map(|c| 0xFF000000 | (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32).collect();
        let k = TW / p.w;
        let _ = tex.with_lock(None, |b, pitch| {
            for y in 0..p.h {
                let line = &mut b[y * k * pitch..][..k * pitch];
                for (c, o) in p.px[y * p.w..(y + 1) * p.w].iter().zip(line.chunks_exact_mut(4 * k)) {
                    let v = colors[*c as usize].to_ne_bytes();
                    o.chunks_exact_mut(4).for_each(|o| o.copy_from_slice(&v));
                }
                for r in 1..k {
                    line.copy_within(0..TW * 4, r * pitch);
                }
            }
        });
        // pixels are 1.2 times as high as wide
        let (ow, oh) = canvas.output_size().unwrap_or((w, h));
        let (dw, dh) = if ow * 3 > oh * 4 { (oh * 4 / 3, oh) } else { (ow, ow * 3 / 4) };
        canvas.set_draw_color((0, 0, 0));
        canvas.clear();
        let _ = canvas.copy(&tex, None, Rect::new((ow as i32 - dw as i32) / 2, (oh as i32 - dh as i32) / 2, dw, dh));
        canvas.present();
        let used = t.elapsed().as_secs_f64();
        pictures += 1;
        busy += used;
        slow = slow.max(used);
    }
    if timed {
        let t = start.map_or(0, |s| s.elapsed().as_millis() as i64 * 35 / 1000);
        println!("timed {} gametics in {} realtics", app.g.gametic, t);
    }
    if show {
        eprintln!("{pictures} pictures in {:.1} s, {:.2} ms each, at most {:.1} ms", begin.elapsed().as_secs_f64(), busy * 1000.0 / pictures.max(1) as f64, slow * 1000.0);
    }
    if !full {
        let (w, h) = canvas.window().size();
        app.set.set("window_width", w as i32);
        app.set.set("window_height", h as i32);
    }
    drop(device);
    sdl.mouse().set_relative_mouse_mode(false);
    drop(canvas);
    if let Some(d) = app.g.wad.get("ENDOOM").filter(|d| d.len() >= 4000) {
        endoom(d);
    }
}

/// Saves the picture as a PNG file in the folder of the saved games.
fn screenshot(app: &App) {
    let p = &app.out;
    let rgb: Vec<u8> = p.px.iter().flat_map(|&c| p.pal[c as usize * 3..c as usize * 3 + 3].iter().copied()).collect();
    let dir = &app.g.save.dir;
    let _ = std::fs::create_dir_all(dir);
    if let Some(f) = (0..10000).map(|i| dir.join(format!("doom{i:04}.png"))).find(|f| !f.exists()) {
        if let Err(e) = std::fs::write(&f, doom::draw::png::encode(p.w, p.h, &rgb)) {
            eprintln!("Cannot write {}: {e}", f.display());
        }
    }
}

/// The text screen at the end, if there is a terminal to show it.
fn endoom(d: &[u8]) {
    use std::io::IsTerminal;
    if !std::io::stdout().is_terminal() {
        return;
    }
    const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■ ";
    let high: Vec<char> = HIGH.chars().collect();
    const ANSI: [u8; 8] = [0, 4, 2, 6, 1, 5, 3, 7];
    let mut s = String::new();
    for row in d[..4000].chunks_exact(160) {
        for c in row.chunks_exact(2) {
            let (f, b) = (c[1] & 15, c[1] >> 4 & 7);
            let fore = ANSI[(f & 7) as usize] + if f & 8 != 0 { 90 } else { 30 };
            let ch = match c[0] {
                0..=31 | 127 => ' ',
                32..=126 => c[0] as char,
                n => high.get(n as usize - 128).copied().unwrap_or(' '),
            };
            s += &format!("\x1b[{};{}m{}", fore, ANSI[b as usize] + 40, ch);
        }
        s += "\x1b[0m\n";
    }
    print!("{s}");
}
