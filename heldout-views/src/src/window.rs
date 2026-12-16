//! The window: keyboard, mouse, time, sound device and picture (chapter 01 §2.1 and §3.5).
use crate::args::Args;
use doom_core::game::Event as Report;
use doom_core::mixer::Mixer;
use doom_core::settings::*;
use doom_core::{fatal, Game, Phase};
use doom_render::Display;
use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::{Keycode as K, Mod};
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const RATE: i32 = 44100;
/// Every picture is first enlarged to this with sharp pixels, then smoothly to the window.
const BIG: (usize, usize) = (1280, 800);

fn key(k: K, m: Mod) -> i32 {
    let num = m.contains(Mod::NUMMOD);
    let pad = |digit: char, other: i32| if num { digit as i32 } else { other };
    match k {
        K::Escape => KEY_ESCAPE,
        K::Return | K::KpEnter => KEY_ENTER,
        K::Tab => KEY_TAB,
        K::Backspace => KEY_BACKSPACE,
        K::Left => KEY_LEFT,
        K::Right => KEY_RIGHT,
        K::Up => KEY_UP,
        K::Down => KEY_DOWN,
        K::LCtrl | K::RCtrl => KEY_CTRL,
        K::LShift | K::RShift => KEY_SHIFT,
        K::LAlt | K::RAlt => KEY_ALT,
        K::CapsLock => KEY_CAPS,
        K::F1 => KEY_F1,
        K::F2 => KEY_F2,
        K::F3 => KEY_F3,
        K::F4 => KEY_F4,
        K::F5 => KEY_F5,
        K::F6 => KEY_F6,
        K::F7 => KEY_F7,
        K::F8 => KEY_F8,
        K::F9 => KEY_F9,
        K::F10 => KEY_F10,
        K::F11 => KEY_F11,
        K::F12 => KEY_F12,
        K::Home => KEY_HOME,
        K::End => KEY_END,
        K::PageUp => KEY_PGUP,
        K::PageDown => KEY_PGDN,
        K::Insert => KEY_INS,
        K::Delete => KEY_DEL,
        K::Pause => KEY_PAUSE,
        K::ScrollLock => KEY_SCROLL,
        K::PrintScreen => KEY_PRINT,
        K::KpPlus => KEY_PADPLUS,
        K::KpMultiply => KEY_PADMUL,
        K::KpMinus => '-' as i32,
        K::KpDivide => '/' as i32,
        K::Kp0 => pad('0', KEY_INS),
        K::Kp1 => pad('1', KEY_END),
        K::Kp2 => pad('2', KEY_DOWN),
        K::Kp3 => pad('3', KEY_PGDN),
        K::Kp4 => pad('4', KEY_LEFT),
        K::Kp5 => pad('5', KEY_PAD5),
        K::Kp6 => pad('6', KEY_RIGHT),
        K::Kp7 => pad('7', KEY_HOME),
        K::Kp8 => pad('8', KEY_UP),
        K::Kp9 => pad('9', KEY_PGUP),
        K::KpPeriod => pad('.', KEY_DEL),
        k => {
            let c = k.into_i32();
            if (32..127).contains(&c) { c } else { 0 }
        }
    }
}

struct Window {
    pump: sdl2::EventPump,
    canvas: sdl2::render::WindowCanvas,
    mouse_device: sdl2::mouse::MouseUtil,
    audio: Option<sdl2::audio::AudioQueue<i16>>,
    mixer: Mixer,
    buttons: u32,
    moved: (i32, i32),
    mouse_news: bool,
    reports: VecDeque<Report>,
    /// keys held, and what they were when they went down
    held: Vec<(K, i32)>,
    focus: bool,
    start: Instant,
    last: u64,
    dup: u64,
    frame: Vec<u8>,
    screenshots: i32,
}
impl Window {
    fn new(args: &Args, dup: i32) -> Window {
        let err = |e: String| -> ! { fatal(format!("window: {e}")) };
        // SIGTERM and Ctrl-C end the program at once, without a question
        sdl2::hint::set("SDL_NO_SIGNAL_HANDLERS", "1");
        let sdl = sdl2::init().unwrap_or_else(|e| err(e));
        let video = sdl.video().unwrap_or_else(|e| err(e));
        sdl2::hint::set("SDL_RENDER_SCALE_QUALITY", "1");
        let (w, h) = (args.num("-width").unwrap_or(1280).clamp(320, 8000) as u32, args.num("-height").unwrap_or(960).clamp(200, 8000) as u32);
        let mut b = video.window("doom-rs", w, h);
        b.position_centered().resizable();
        if args.has("-fullscreen") {
            b.fullscreen_desktop();
        }
        let window = b.build().unwrap_or_else(|e| err(e.to_string()));
        let canvas = window.into_canvas().build().unwrap_or_else(|e| err(e.to_string()));
        let audio = if args.has("-nosound") || args.has("-nosfx") {
            None
        } else {
            let spec = sdl2::audio::AudioSpecDesired { freq: Some(RATE), channels: Some(2), samples: Some(512) };
            match sdl.audio().and_then(|a| a.open_queue::<i16, _>(None, &spec)) {
                Ok(q) => {
                    q.resume();
                    Some(q)
                }
                Err(e) => {
                    eprintln!("no sound: {e}");
                    None
                }
            }
        };
        let rate = audio.as_ref().map_or(RATE, |a| a.spec().freq);
        Window {
            pump: sdl.event_pump().unwrap_or_else(|e| err(e)), canvas, mouse_device: sdl.mouse(), audio, mixer: Mixer::new(rate as u32), buttons: 0, moved: (0, 0),
            mouse_news: false, reports: VecDeque::new(), held: vec![], focus: true, start: Instant::now(), last: 0, dup: dup.max(1) as u64, frame: vec![0; BIG.0 * BIG.1 * 4],
            screenshots: 0,
        }
    }
    fn now(&self) -> u64 { self.start.elapsed().as_millis() as u64 * 35 / 1000 / self.dup }
    /// Takes what the system has reported, also while the game stands still.
    fn look(&mut self, game: &Game) {
        let typing = game.menu.active || game.hu.chat;
        let set = |b: &mut u32, n: u32, on: bool| if on { *b |= 1 << n } else { *b &= !(1 << n) };
        let number = |b: MouseButton| match b { MouseButton::Left => Some(0), MouseButton::Right => Some(1), MouseButton::Middle => Some(2), MouseButton::X1 => Some(3), MouseButton::X2 => Some(4), _ => None };
        let events: Vec<Event> = self.pump.poll_iter().collect();
        for e in events {
            match e {
                Event::Quit { .. } => self.reports.push_back(Report::Close),
                Event::KeyDown { keycode: Some(K::Return), keymod, repeat: false, .. } if keymod.intersects(Mod::LALTMOD | Mod::RALTMOD) => {
                    use sdl2::video::FullscreenType as F;
                    let w = self.canvas.window_mut();
                    let to = if w.fullscreen_state() == F::Off { F::Desktop } else { F::Off };
                    let _ = w.set_fullscreen(to);
                }
                Event::KeyDown { keycode: Some(k), keymod, repeat, .. } if !repeat || typing => {
                    let n = key(k, keymod);
                    if n != 0 {
                        if !repeat {
                            self.held.push((k, n));
                        }
                        self.reports.push_back(Report::Down(n));
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    if let Some(i) = self.held.iter().position(|h| h.0 == k) {
                        let n = self.held.remove(i).1;
                        // both Shift keys count as one: it is up when both are
                        if !self.held.iter().any(|h| h.1 == n) {
                            self.reports.push_back(Report::Up(n));
                        }
                    }
                }
                Event::MouseButtonDown { mouse_btn, .. } => {
                    if let Some(n) = number(mouse_btn) {
                        set(&mut self.buttons, n, true);
                        self.mouse_report();
                    }
                }
                Event::MouseButtonUp { mouse_btn, .. } => {
                    if let Some(n) = number(mouse_btn) {
                        set(&mut self.buttons, n, false);
                        self.mouse_report();
                    }
                }
                Event::MouseWheel { y, .. } if y != 0 => {
                    // the wheel counts as buttons 5 and 6, pressed for a moment
                    let b = self.buttons;
                    self.buttons = b | if y > 0 { 32 } else { 64 };
                    self.mouse_report();
                    self.buttons = b;
                    self.mouse_report();
                }
                Event::MouseMotion { xrel, yrel, .. } if self.mouse_device.relative_mouse_mode() => {
                    self.moved.0 += xrel;
                    self.moved.1 -= yrel;
                    self.mouse_news = true;
                }
                Event::Window { win_event: WindowEvent::FocusGained, .. } => self.focus = true,
                Event::Window { win_event: WindowEvent::FocusLost, .. } => {
                    self.focus = false;
                    for (_, n) in std::mem::take(&mut self.held) {
                        self.reports.push_back(Report::Up(n));
                    }
                    self.buttons = 0;
                    self.mouse_report();
                }
                _ => {}
            }
        }
    }
    fn mouse_report(&mut self) {
        let (dx, dy) = std::mem::take(&mut self.moved);
        self.mouse_news = false;
        self.reports.push_back(Report::Mouse { buttons: self.buttons, dx, dy });
    }
    /// The mouse belongs to the game only while it is played.
    fn catch_mouse(&mut self, game: &Game) {
        let want = self.focus && game.set.use_mouse != 0 && game.phase == Phase::Level && !game.menu.active && !game.paused && !game.demo.playing;
        if want != self.mouse_device.relative_mouse_mode() {
            self.mouse_device.set_relative_mouse_mode(want);
            self.moved = (0, 0);
        }
    }
    /// Reports, menu and command of one time step.
    fn step(&mut self, game: &mut Game) {
        if self.mouse_news {
            self.mouse_report();
        }
        // only the last movement of a step counts, so the parts are put together
        let (mut dx, mut dy) = (0, 0);
        for r in std::mem::take(&mut self.reports) {
            match r {
                Report::Mouse { .. } if game.set.use_mouse == 0 => {}
                Report::Mouse { buttons, dx: x, dy: y } if game.phase == Phase::Level && !game.menu.active && !game.screen_controls() => {
                    dx += x;
                    dy += y;
                    game.event(Report::Mouse { buttons, dx, dy });
                }
                r => game.event(r),
            }
        }
        game.menu_tick();
        if game.input.cmds.len() as u64 <= 2 * self.dup {
            game.build_cmd();
        }
    }
    fn new_steps(&mut self, game: &mut Game) -> i32 {
        self.look(game);
        let now = self.now();
        let n = now - self.last;
        self.last = now;
        for _ in 0..n.min(8) {
            self.step(game);
        }
        n as i32
    }
    fn sound(&mut self, game: &mut Game) {
        let cmds = std::mem::take(&mut game.snd.cmds);
        let Some(q) = &self.audio else { return };
        for c in cmds {
            game.snd.finished |= self.mixer.command(&game.wad, c);
        }
        self.fill(game, q.size());
    }
    /// Keeps a little more than one time step of sound waiting.
    fn fill(&mut self, game: &mut Game, waiting: u32) {
        let want = (RATE as u32 / 18) * 4;
        if waiting < want {
            let mut out = vec![0i16; ((want - waiting) / 4 * 2) as usize];
            game.snd.finished |= self.mixer.mix(&mut out);
            if let Some(q) = &self.audio {
                let _ = q.queue_audio(&out);
            }
        }
    }
    fn keep_sound(&mut self, game: &mut Game) {
        if let Some(n) = self.audio.as_ref().map(|q| q.size()) {
            self.fill(game, n);
        }
    }
    fn show(&mut self, texture: &mut sdl2::render::Texture, d: &Display, game: &Game) {
        let pal = d.palette(game, game.set.usegamma);
        let colors: Vec<[u8; 4]> = pal.chunks_exact(3).map(|c| [c[2], c[1], c[0], 255]).collect();
        let (w, h) = d.size();
        let (k, row) = (BIG.0 / w, BIG.0 * 4);
        for y in 0..h {
            let line = &mut self.frame[y * k * row..][..k * row];
            let (first, rest) = line.split_at_mut(row);
            for (p, &c) in first.chunks_exact_mut(4 * k).zip(&d.scr.px[y * w..][..w]) {
                for q in p.chunks_exact_mut(4) {
                    q.copy_from_slice(&colors[c as usize]);
                }
            }
            for r in rest.chunks_exact_mut(row) {
                r.copy_from_slice(first);
            }
        }
        let _ = texture.update(None, &self.frame, row);
        // 4:3 in the middle of the window
        let (ow, oh) = self.canvas.output_size().unwrap_or((1280, 960));
        let (w, h) = if ow * 3 > oh * 4 { (oh * 4 / 3, oh) } else { (ow, ow * 3 / 4) };
        self.canvas.clear();
        let _ = self.canvas.copy(texture, None, sdl2::rect::Rect::new((ow - w) as i32 / 2, (oh - h) as i32 / 2, w.max(1), h.max(1)));
        self.canvas.present();
    }
    fn screenshot(&mut self, d: &Display, game: &mut Game) {
        game.screenshot_wanted = false;
        let mut name = String::new();
        while self.screenshots < 10000 {
            name = format!("doom{:04}.png", self.screenshots);
            self.screenshots += 1;
            if !std::path::Path::new(&name).exists() {
                break;
            }
        }
        let pal = d.palette(game, game.set.usegamma);
        let (w, h) = d.size();
        if let Err(e) = std::fs::write(&name, png(&d.scr.px, w, h, &pal)) {
            eprintln!("{name}: {e}");
        }
    }
}
/// A PNG file with a palette, not compressed.
fn png(px: &[u8], w: usize, h: usize, pal: &[u8]) -> Vec<u8> {
    let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut chunk = |name: &[u8], data: &[u8]| {
        out.extend((data.len() as u32).to_be_bytes());
        let mut crc = !0u32;
        for &b in name.iter().chain(data) {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = crc >> 1 ^ if crc & 1 != 0 { 0xEDB88320 } else { 0 };
            }
        }
        out.extend(name);
        out.extend(data);
        out.extend((!crc).to_be_bytes());
    };
    let mut head = Vec::new();
    head.extend((w as u32).to_be_bytes());
    head.extend((h as u32).to_be_bytes());
    head.extend([8, 3, 0, 0, 0]);
    chunk(b"IHDR", &head);
    chunk(b"PLTE", pal);
    let raw: Vec<u8> = px.chunks_exact(w).flat_map(|r| std::iter::once(0).chain(r.iter().copied())).collect();
    let mut z = vec![0x78, 1];
    let n = raw.chunks(65535).count();
    for (i, c) in raw.chunks(65535).enumerate() {
        z.push((i + 1 == n) as u8);
        z.extend((c.len() as u16).to_le_bytes());
        z.extend((!(c.len() as u16)).to_le_bytes());
        z.extend(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &c in &raw {
        a = (a + c as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend((b << 16 | a).to_be_bytes());
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}

pub fn play(game: &mut Game, args: &Args) {
    let mut w = Window::new(args, game.opt.dup);
    game.snd.wanted = w.audio.is_some();
    let mut display = Display::new(game);
    let creator = w.canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(PixelFormatEnum::ARGB8888, BIG.0 as u32, BIG.1 as u32).unwrap_or_else(|e| fatal(format!("window: {e}")));
    if game.demo.timed {
        return timed(&mut w, game, &mut display, &mut texture);
    }
    let mut first = true;
    let mut shown = 0;
    w.last = w.now();
    'all: while !game.quit {
        // §3.5 step 1
        w.new_steps(game);
        while game.input.cmds.is_empty() && !game.quit {
            std::thread::sleep(Duration::from_millis(1));
            w.keep_sound(game);
            w.new_steps(game);
        }
        for _ in 0..game.input.cmds.len() {
            if game.quit || !game.tic() {
                break 'all;
            }
            display.after_tic(game);
        }
        game.sound_update();
        w.sound(game);
        if std::mem::take(&mut first) {
            continue;
        }
        if game.opt.devparm {
            let now = w.now() as i32;
            display.dots = Some((now - shown).min(20));
            shown = now;
        }
        w.catch_mouse(game);
        let melt = display.draw(game);
        if melt {
            // no tics and no commands; what is reported waits
            let mut last = w.now();
            loop {
                while w.now() == last {
                    std::thread::sleep(Duration::from_millis(1));
                }
                let now = w.now();
                let more = display.melt_step(game, ((now - last) * w.dup) as i32);
                last = now;
                w.look(game);
                w.keep_sound(game);
                w.show(&mut texture, &display, game);
                if !more || w.reports.iter().any(|r| matches!(r, Report::Close)) {
                    display.skip_melt();
                    break;
                }
            }
        } else {
            w.show(&mut texture, &display, game);
        }
        if game.screenshot_wanted {
            w.screenshot(&display, game);
        }
    }
    if game.menu.quit_wait {
        game.sound_update();
        w.sound(game);
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(1500) {
            w.keep_sound(game);
            w.look(game);
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    w.mouse_device.set_relative_mouse_mode(false);
}
/// §3.6: one command and one tic for each picture, as fast as possible.
fn timed(w: &mut Window, game: &mut Game, display: &mut Display, texture: &mut sdl2::render::Texture) {
    let start = Instant::now();
    while !game.quit {
        w.look(game);
        if w.reports.drain(..).any(|r| matches!(r, Report::Close)) {
            return;
        }
        game.build_cmd();
        if !game.tic() {
            break;
        }
        display.after_tic(game);
        game.sound_update();
        w.sound(game);
        display.draw(game);
        display.skip_melt();
        w.show(texture, display, game);
    }
    let t = start.elapsed().as_secs_f64();
    game.quit_msg = format!("timed {} gametics in {} realtics", game.gametic, (t * 35.0) as i64);
}

/// Chapter 01 §7.1: the last text screen, on the terminal the program was started from.
pub fn endoom(game: &Game) {
    use std::io::IsTerminal;
    if !std::io::stdout().is_terminal() {
        return;
    }
    let Some(l) = game.wad.find("ENDOOM") else { return };
    let d = game.wad.data(l);
    if d.len() < 4000 {
        return;
    }
    const HIGH: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■ ";
    const LOW: &str = " ☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼";
    let (high, low): (Vec<char>, Vec<char>) = (HIGH.chars().collect(), LOW.chars().collect());
    let ansi = [0, 4, 2, 6, 1, 5, 3, 7];
    let mut s = String::new();
    for r in d[..4000].chunks_exact(160) {
        for c in r.chunks_exact(2) {
            let (f, b) = (c[1] & 15, c[1] >> 4 & 7);
            s += &format!("\x1b[{};{}m", ansi[f as usize & 7] + if f > 7 { 90 } else { 30 }, ansi[b as usize] + 40);
            s.push(match c[0] { 0..=31 => low[c[0] as usize], 127 => '⌂', c @ 128.. => high[c as usize - 128], c => c as char });
        }
        s += "\x1b[0m\n";
    }
    print!("{s}");
}
