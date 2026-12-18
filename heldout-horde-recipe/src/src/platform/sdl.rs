//! SDL2 window, keyboard/mouse/joystick and the real-time main loop (chapter 01 §3.5).
use crate::game::*;
use crate::render::frame::Display;
use crate::render::video;
use crate::ui::{self, keys, Event};
use sdl2::event::Event as SdlEvent;
use sdl2::keyboard::Scancode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use std::time::{Duration, Instant};

/// SDL scancode → keyboard number of chapter 01 §8.1.
pub fn map_scancode(s: Scancode) -> Option<i32> {
    use Scancode::*;
    let k = match s {
        Escape => 1,
        Num1 => 2, Num2 => 3, Num3 => 4, Num4 => 5, Num5 => 6, Num6 => 7, Num7 => 8, Num8 => 9, Num9 => 10, Num0 => 11,
        Minus => 12, Equals => 13, Backspace => 14, Tab => 15,
        Q => 16, W => 17, E => 18, R => 19, T => 20, Y => 21, U => 22, I => 23, O => 24, P => 25,
        LeftBracket => 26, RightBracket => 27, Return | KpEnter => 28, LCtrl | RCtrl => 29,
        A => 30, S => 31, D => 32, F => 33, G => 34, H => 35, J => 36, K => 37, L => 38,
        Semicolon => 39, Apostrophe => 40, Grave => 41, LShift | RShift => 54, Backslash => 43,
        Z => 44, X => 45, C => 46, V => 47, B => 48, N => 49, M => 50, Comma => 51, Period => 52, Slash => 53,
        KpMultiply => 55, LAlt | RAlt => 56, Space => 57, CapsLock => 58,
        F1 => 59, F2 => 60, F3 => 61, F4 => 62, F5 => 63, F6 => 64, F7 => 65, F8 => 66, F9 => 67, F10 => 68,
        Pause => 69, ScrollLock => 70, Home | Kp7 => 71, Up | Kp8 => 72, PageUp | Kp9 => 73, KpMinus => 74,
        Left | Kp4 => 75, Kp5 => 76, Right | Kp6 => 77, KpPlus => 78, End | Kp1 => 79, Down | Kp2 => 80,
        PageDown | Kp3 => 81, Insert | Kp0 => 82, Delete | KpPeriod => 83, F11 => 87, F12 => 88, PrintScreen => 126,
        _ => return None,
    };
    Some(k)
}

fn shifted(c: u8) -> u8 {
    match c {
        b'a'..=b'z' => c - 32,
        b'1' => b'!', b'2' => b'@', b'3' => b'#', b'4' => b'$', b'5' => b'%', b'6' => b'^', b'7' => b'&', b'8' => b'*',
        b'9' => b'(', b'0' => b')', b'-' => b'_', b'=' => b'+', b'[' => b'{', b']' => b'}', b';' => b':', b'\'' => b'"',
        b'`' => b'~', b'\\' => b'|', b',' => b'<', b'.' => b'>', b'/' => b'?',
        _ => c,
    }
}

pub struct Platform {
    sdl: sdl2::Sdl,
    canvas: sdl2::render::Canvas<sdl2::video::Window>,
    tex_creator: sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    events: sdl2::EventPump,
    shift: bool,
    mouse_buttons: i32,
    joystick: Option<sdl2::joystick::Joystick>,
    _js: Option<sdl2::JoystickSubsystem>,
    shot_count: u32,
    audio: Option<crate::platform::audio::AudioOut>,
    /// scripted input for tests (-script file): (time step, action)
    script: Vec<(i64, String)>,
    steps: i64,
    shot_request: bool,
}

impl Platform {
    pub fn new(g: &Game) -> Result<Platform, String> {
        let sdl = sdl2::init()?;
        let video = sdl.video()?;
        let window = video
            .window("Hordeforge", 960, 720)
            .position_centered()
            .resizable()
            .build()
            .map_err(|e| e.to_string())?;
        let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;
        canvas.set_logical_size(320, 240).map_err(|e| e.to_string())?;
        let tex_creator = canvas.texture_creator();
        let events = sdl.event_pump()?;
        sdl.mouse().set_relative_mouse_mode(true);
        let js = sdl.joystick().ok();
        let joystick = js.as_ref().and_then(|j| if j.num_joysticks().unwrap_or(0) > 0 { j.open(0).ok() } else { None });
        let audio = crate::platform::audio::AudioOut::new(&sdl, g);
        let mut script = Vec::new();
        if let Some(f) = g.opts.value("-script") {
            let text = std::fs::read_to_string(&f).map_err(|e| format!("{}: {}", f, e))?;
            for l in text.lines() {
                let l = l.trim();
                if l.is_empty() || l.starts_with('#') {
                    continue;
                }
                if let Some((t, rest)) = l.split_once(' ') {
                    if let Ok(t) = t.parse::<i64>() {
                        script.push((t, rest.trim().to_string()));
                    }
                }
            }
        }
        Ok(Platform { sdl, canvas, tex_creator, events, shift: false, mouse_buttons: 0, joystick, _js: js, shot_count: 0, audio, script, steps: 0, shot_request: false })
    }

    fn pump(&mut self, g: &mut Game) {
        let mut evs = Vec::new();
        let mut mdx = 0;
        let mut mdy = 0;
        let mut moved = false;
        for e in self.events.poll_iter() {
            match e {
                SdlEvent::Quit { .. } => {
                    g.ui_window_close();
                }
                SdlEvent::KeyDown { scancode: Some(s), repeat, .. } => {
                    if let Some(code) = map_scancode(s) {
                        if g.ui_quitting() {
                            continue;
                        }
                        if code == keys::SHIFT {
                            self.shift = true;
                        }
                        if code == keys::from_ascii(b'q').unwrap_or(-1) {
                            g.demo.quit_key_held = true;
                        }
                        let mut ch = keys::ascii(code);
                        if self.shift {
                            ch = shifted(ch);
                        }
                        let _ = repeat;
                        evs.push(Event::KeyDown { code, ch });
                    }
                }
                SdlEvent::KeyUp { scancode: Some(s), .. } => {
                    if let Some(code) = map_scancode(s) {
                        if code == keys::SHIFT {
                            self.shift = false;
                        }
                        if code == keys::from_ascii(b'q').unwrap_or(-1) {
                            g.demo.quit_key_held = false;
                        }
                        evs.push(Event::KeyUp { code });
                    }
                }
                SdlEvent::MouseMotion { xrel, yrel, .. } => {
                    mdx += xrel;
                    mdy -= yrel;
                    moved = true;
                }
                SdlEvent::MouseButtonDown { mouse_btn, .. } | SdlEvent::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn {
                        MouseButton::Left => 1,
                        MouseButton::Right => 2,
                        MouseButton::Middle => 4,
                        MouseButton::X1 => 8,
                        MouseButton::X2 => 16,
                        _ => 0,
                    };
                    if matches!(e, SdlEvent::MouseButtonDown { .. }) {
                        self.mouse_buttons |= bit;
                    } else {
                        self.mouse_buttons &= !bit;
                    }
                    evs.push(Event::Mouse { buttons: self.mouse_buttons, dx: 0, dy: 0 });
                }
                SdlEvent::MouseWheel { y, .. } => {
                    // wheel as next / previous weapon buttons 3 and 4 pressed briefly
                    let bit = if y > 0 { 32 } else { 64 };
                    evs.push(Event::Mouse { buttons: self.mouse_buttons | bit, dx: 0, dy: 0 });
                    evs.push(Event::Mouse { buttons: self.mouse_buttons, dx: 0, dy: 0 });
                }
                _ => {}
            }
        }
        if moved {
            evs.push(Event::Mouse { buttons: self.mouse_buttons, dx: mdx * 2, dy: mdy * 2 });
        }
        if let Some(j) = &self.joystick {
            let mut b = 0;
            for i in 0..j.num_buttons().min(31) {
                if j.button(i).unwrap_or(false) {
                    b |= 1 << i;
                }
            }
            let ax = |a: u32| {
                let v = j.axis(a).unwrap_or(0) as i32;
                if v > 16000 {
                    1
                } else if v < -16000 {
                    -1
                } else {
                    0
                }
            };
            evs.push(Event::Joystick { buttons: b, x: ax(0), y: ax(1) });
        }
        // scripted input: "<step> down <key>", "up <key>", "type <text>", "mouse <dx> <dy> <buttons>", "shot", "quit"
        self.steps += 1;
        let now = self.steps;
        let mut i = 0;
        while i < self.script.len() {
            if self.script[i].0 != now {
                i += 1;
                continue;
            }
            let (_, a) = self.script.remove(i);
            let w: Vec<&str> = a.split_whitespace().collect();
            let key = |s: &str| -> i32 {
                match s {
                    "esc" => keys::ESCAPE, "enter" => keys::ENTER, "up" => keys::UP, "down" => keys::DOWN, "left" => keys::LEFT,
                    "right" => keys::RIGHT, "ctrl" => keys::CTRL, "space" => keys::SPACE, "shift" => keys::SHIFT, "alt" => keys::ALT,
                    "tab" => keys::TAB, "backspace" => keys::BACKSPACE, "pause" => keys::PAUSE,
                    s if s.starts_with('f') && s.len() > 1 => s[1..].parse::<i32>().map(|n| if n <= 10 { 58 + n } else { 76 + n }).unwrap_or(0),
                    s => s.parse::<i32>().ok().or_else(|| keys::from_ascii(s.as_bytes()[0])).unwrap_or(0),
                }
            };
            match w.first().copied() {
                Some("down") if w.len() > 1 => {
                    let c = key(w[1]);
                    evs.push(Event::KeyDown { code: c, ch: keys::ascii(c) });
                }
                Some("up") if w.len() > 1 => evs.push(Event::KeyUp { code: key(w[1]) }),
                Some("press") if w.len() > 1 => {
                    let c = key(w[1]);
                    evs.push(Event::KeyDown { code: c, ch: keys::ascii(c) });
                    evs.push(Event::KeyUp { code: c });
                }
                Some("type") => {
                    for ch in a[5..].bytes() {
                        if let Some(c) = keys::from_ascii(ch) {
                            evs.push(Event::KeyDown { code: c, ch });
                            evs.push(Event::KeyUp { code: c });
                        }
                    }
                }
                Some("mouse") if w.len() > 3 => evs.push(Event::Mouse {
                    dx: w[1].parse().unwrap_or(0),
                    dy: w[2].parse().unwrap_or(0),
                    buttons: w[3].parse().unwrap_or(0),
                }),
                Some("shot") => self.shot_request = true,
                Some("quit") => g.exit_code = Some(0),
                _ => eprintln!("bad script line: {}", a),
            }
        }
        for e in evs {
            ui::input::responder(g, &e);
        }
    }

    fn present(&mut self, g: &mut Game, d: &Display) -> Result<(), String> {
        let pal = video::palette_rgb(&g.wad, d.palette, g.ui.cfg.usegamma.clamp(0, 4) as usize);
        let rgb = video::to_rgb(&d.scr, &pal);
        if g.screenshot_pending || self.shot_request {
            g.screenshot_pending = false;
            self.shot_request = false;
            let name = loop {
                let n = format!("shot{:04}.png", self.shot_count);
                self.shot_count += 1;
                if !std::path::Path::new(&n).exists() {
                    break n;
                }
            };
            let _ = video::write_png(&name, 320, 200, &rgb);
        }
        let mut tex = self
            .tex_creator
            .create_texture_streaming(PixelFormatEnum::RGB24, 320, 200)
            .map_err(|e| e.to_string())?;
        tex.update(None, &rgb, 320 * 3).map_err(|e| e.to_string())?;
        self.canvas.clear();
        self.canvas.copy(&tex, None, None)?;
        self.canvas.present();
        Ok(())
    }

    fn audio_update(&mut self, g: &mut Game) {
        g.s_update_sounds();
        if let Some(a) = &mut self.audio {
            a.update(g);
        } else {
            g.snd.drain_commands();
        }
    }

    /// The main loop with a window (chapter 01 §3.5, §3.6).
    pub fn run(&mut self, g: &mut Game) {
        let mut d = Display::new(g);
        let start = Instant::now();
        let dup = g.ticdup.max(1);
        let step = |t: Instant| (t.duration_since(start).as_millis() as i64 * 35 / 1000) / dup as i64;
        let mut last_step = step(Instant::now());
        let mut queue: std::collections::VecDeque<Ticcmd> = Default::default();
        let timedemo = g.timingdemo;
        let mut first = true;
        let _ = &self.sdl;
        while g.exit_code.is_none() {
            // melt: no tics, no commands
            if d.melting() {
                let now = step(Instant::now());
                let n = (now - last_step) as i32;
                if n > 0 {
                    d.melt_frame(g, n * dup);
                    last_step = now;
                }
                let _ = self.present(g, &d);
                std::thread::sleep(Duration::from_millis(2));
                self.events.pump_events();
                continue;
            }
            if timedemo {
                self.pump(g);
                ui::menu::menu_ticker(g);
                let c = ui::input::build_ticcmd(g);
                queue.push_back(c);
            } else {
                // make commands for new time steps
                let now = step(Instant::now());
                while last_step < now {
                    last_step += 1;
                    self.pump(g);
                    ui::menu::menu_ticker(g);
                    if queue.len() <= 2 {
                        let c = ui::input::build_ticcmd(g);
                        queue.push_back(c);
                    }
                }
                if queue.is_empty() {
                    std::thread::sleep(Duration::from_millis(1));
                    continue;
                }
            }
            while let Some(c) = queue.pop_front() {
                for k in 0..dup {
                    let mut c2 = c;
                    if k > 0 {
                        c2.chatchar = 0;
                        if c2.buttons & BT_SPECIAL != 0 {
                            c2.buttons = 0;
                        }
                    }
                    let cp = g.consoleplayer;
                    g.netcmds[cp] = c2;
                    g.g_ticker();
                    if g.exit_code.is_some() {
                        break;
                    }
                }
                if g.exit_code.is_some() {
                    break;
                }
            }
            if g.exit_code.is_some() {
                break;
            }
            self.audio_update(g);
            if first {
                // the first group of tics isn't drawn
                first = false;
                continue;
            }
            if !g.nodrawers {
                d.display(g);
                let _ = self.present(g, &d);
            }
        }
    }
}
