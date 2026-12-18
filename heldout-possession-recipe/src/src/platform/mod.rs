//! The SDL2 platform layer: window, keyboard/mouse/joystick reports, sound output and the
//! real-time loop (chapter 01 §3.5). This is the only part of the program that uses SDL.
mod endoom;
mod keys;

use crate::audio::{music_lump_name, Mixer};
use crate::data::tables::{GAMMA, SOUNDS};
use crate::event::Event;
use crate::game::*;
use crate::input::*;
use crate::start::{state_line, Script, Setup};
use crate::ui::display::{display, Frontend};
use crate::video::{SCREENHEIGHT, SCREENWIDTH};
use sdl2::audio::{AudioCallback, AudioDevice, AudioSpecDesired};
use sdl2::event::{Event as SdlEvent, WindowEvent};
use sdl2::mouse::MouseButton;
use sdl2::pixels::{Color, PixelFormatEnum};
use sdl2::rect::Rect;
use sdl2::video::FullscreenType;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Reports wait in a ring of 64 places (§2.1).
const RING: usize = 64;
/// At most 3 commands wait (§3.5).
const MAX_WAITING: usize = 3;

struct AudioCb(Arc<Mutex<Mixer>>);

impl AudioCallback for AudioCb {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        match self.0.lock() { Ok(mut m) => m.mix(out), Err(_) => out.fill(0) }
    }
}

/// Sound and music output: forwards the game's `SoundState` to the mixer.
struct Audio {
    mixer: Arc<Mutex<Mixer>>,
    _dev: AudioDevice<AudioCb>,
    sfx: bool,
    music: bool,
    music_serial: Option<u32>,
    music_paused: Option<bool>,
    music_volume: Option<i32>,
}

impl Audio {
    fn open(sdl: &sdl2::Sdl, g: &Game, sfx: bool, music: bool) -> Option<Audio> {
        let sub = sdl.audio().map_err(|e| eprintln!("{}: no sound: {}", crate::ENGINE_NAME, e)).ok()?;
        let sfx_data: Vec<Option<Vec<u8>>> = SOUNDS.iter().enumerate().map(|(i, s)| {
            if i == 0 || !sfx { return None; }
            g.wad.check(&format!("DS{}", s.name.to_ascii_uppercase())).map(|l| g.wad.data(l).to_vec())
        }).collect();
        let genmidi = if music { g.wad.check("GENMIDI").map(|l| g.wad.data(l).to_vec()) } else { None };
        let desired = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
        let mut shared = None;
        let dev = sub.open_playback(None, &desired, |spec| {
            let m = Arc::new(Mutex::new(Mixer::new(spec.freq as u32, sfx_data, genmidi)));
            shared = Some(m.clone());
            AudioCb(m)
        }).map_err(|e| eprintln!("{}: no sound: {}", crate::ENGINE_NAME, e)).ok()?;
        if dev.spec().channels != 2 { eprintln!("{}: no sound: not stereo", crate::ENGINE_NAME); return None; }
        dev.resume();
        Some(Audio { mixer: shared?, _dev: dev, sfx, music, music_serial: None, music_paused: None, music_volume: None })
    }

    /// Chapter 01 §3.5 step 3 and forwarding to the mixer.
    fn update(&mut self, g: &mut Game) {
        let mut m = self.mixer.lock().unwrap_or_else(|e| e.into_inner());
        if self.sfx {
            // start sounds of the last tics first, so their serials are known to the mixer
            m.sync_sounds(&g.sound.channels, g.sound.sfx_volume);
            crate::sound::update_sounds(g, &|ch, serial| m.finished(ch, serial));
            m.sync_sounds(&g.sound.channels, g.sound.sfx_volume);
        } else {
            crate::sound::update_sounds(g, &|_, _| false);
        }
        if !self.music { return; }
        if self.music_volume != Some(g.sound.music_volume) {
            self.music_volume = Some(g.sound.music_volume);
            m.set_music_volume(g.sound.music_volume);
        }
        if self.music_serial != Some(g.sound.music_serial) {
            self.music_serial = Some(g.sound.music_serial);
            let (lump, looping) = match g.sound.music {
                Some((track, looping)) => {
                    let name = music_lump_name(track, &g.wad);
                    (g.wad.check(&name).map(|l| g.wad.data(l).to_vec()), looping)
                }
                None => (None, false),
            };
            m.play_music(lump, looping);
            self.music_paused = None;
        }
        if self.music_paused != Some(g.sound.music_paused) {
            self.music_paused = Some(g.sound.music_paused);
            m.set_music_paused(g.sound.music_paused);
        }
    }
}

/// Everything of the loop that isn't SDL drawing.
struct Loop {
    input: InputState,
    ring: VecDeque<Event>,
    /// mouse movement collected since the last time step, and buttons held now / last reported
    mouse_dx: i32,
    mouse_dy: i32,
    mbuttons: u8,
    mbuttons_sent: u8,
    grabbed: bool,
    focused: bool,
    joystick: Option<sdl2::joystick::Joystick>,
    joy_sent: (u8, i32, i32),
    script: Option<Script>,
    waiting: VecDeque<TicCmd>,
    start: Instant,
    steps_done: i64,
    ticdup: i32,
    /// "If a Doom II game file has no map MAP01, all input is ignored" (§2.1)
    ignore_input: bool,
    quit: Option<QuitKind>,
    tics_run: i64,
    maxtics: i64,
    statelog: Option<i32>,
    toggle_fullscreen: bool,
}

enum QuitKind {
    /// quit_request of the game, or the window was closed (empty message)
    Message(String),
    /// -maxtics reached: print the state line like the headless loop
    MaxTics,
}

impl Loop {
    fn real_tics(&self) -> i64 { (self.start.elapsed().as_millis() as i64) * 35 / 1000 }
    fn current_step(&self) -> i64 { self.real_tics() / self.ticdup as i64 }

    fn post(&mut self, ev: Event) {
        if self.ignore_input { return; }
        self.ring.push_back(ev);
        // no protection against overflow: 64 waiting reports count as none
        if self.ring.len() >= RING { self.ring.clear(); }
    }

    /// Reads SDL's events and turns them into reports.
    fn pump(&mut self, pump: &mut sdl2::EventPump, s: &Settings) {
        for e in pump.poll_iter() {
            match e {
                SdlEvent::Quit { .. } => { if self.quit.is_none() { self.quit = Some(QuitKind::Message(String::new())); } }
                SdlEvent::KeyDown { scancode: Some(sc), keymod, .. } => {
                    if sc == sdl2::keyboard::Scancode::Return && keymod.intersects(sdl2::keyboard::Mod::LALTMOD | sdl2::keyboard::Mod::RALTMOD) {
                        self.toggle_fullscreen = true;
                        continue;
                    }
                    if let Some(k) = keys::scan_code(sc) { self.post(Event::KeyDown(k, scan_char(k))); }
                }
                SdlEvent::KeyUp { scancode: Some(sc), .. } => {
                    if let Some(k) = keys::scan_code(sc) { self.post(Event::KeyUp(k, scan_char(k))); }
                }
                SdlEvent::MouseMotion { xrel, yrel, .. } => {
                    if self.grabbed { self.mouse_dx += xrel; self.mouse_dy -= yrel; }
                }
                SdlEvent::MouseButtonDown { mouse_btn, .. } => { if let Some(b) = mouse_bit(mouse_btn) { self.mbuttons |= b; } }
                SdlEvent::MouseButtonUp { mouse_btn, .. } => { if let Some(b) = mouse_bit(mouse_btn) { self.mbuttons &= !b; } }
                SdlEvent::Window { win_event: WindowEvent::FocusLost, .. } => {
                    self.focused = false;
                    // keys released elsewhere never send their up report
                    self.input.clear();
                    self.mbuttons = 0;
                }
                SdlEvent::Window { win_event: WindowEvent::FocusGained, .. } => { self.focused = true; }
                _ => {}
            }
        }
        if s.use_mouse == 0 { self.mbuttons = 0; self.mouse_dx = 0; self.mouse_dy = 0; }
    }

    /// One report per time step for the mouse (buttons and the movement collected) and the joystick.
    fn post_mouse_joy(&mut self, s: &Settings) {
        if s.use_mouse != 0 && (self.mouse_dx != 0 || self.mouse_dy != 0 || self.mbuttons != self.mbuttons_sent) {
            let ev = Event::Mouse(self.mbuttons, self.mouse_dx, self.mouse_dy);
            self.mbuttons_sent = self.mbuttons;
            self.mouse_dx = 0;
            self.mouse_dy = 0;
            self.post(ev);
        }
        if let Some(j) = &self.joystick {
            let axis = |a: u32| { let v = j.axis(a).unwrap_or(0) as i32; if v < -10922 { -1 } else if v > 10922 { 1 } else { 0 } };
            let mut b = 0u8;
            for i in 0..j.num_buttons().min(8) { if j.button(i).unwrap_or(false) { b |= 1 << i; } }
            let st = (b, axis(0), axis(1));
            if st != self.joy_sent { self.joy_sent = st; self.post(Event::Joystick(st.0, st.1, st.2)); }
        }
    }

    /// The script of `-script` (same lines as the headless loop), as reports at game tics.
    fn run_script(&mut self, g: &mut Game) {
        let maketic = g.gametic + self.waiting.len() as i32 * self.ticdup;
        let Some(sc) = self.script.as_mut() else { return };
        let mut posts = Vec::new();
        while sc.pos < sc.events.len() && sc.events[sc.pos].0 <= maketic {
            let (_, kind, a) = sc.events[sc.pos].clone();
            sc.pos += 1;
            let arg = |i: usize| a.get(i).cloned().unwrap_or_default();
            match kind.as_str() {
                "down" | "up" => {
                    let k = key_name_to_scan(&arg(0)).unwrap_or_else(|| crate::fatal(&format!("bad key {}", arg(0))));
                    posts.push(if kind == "down" { Event::KeyDown(k, scan_char(k)) } else { Event::KeyUp(k, scan_char(k)) });
                }
                "type" => {
                    for c in arg(0).bytes() {
                        if let Some(k) = (1..128u8).find(|&s| scan_char(s) == c) {
                            posts.push(Event::KeyDown(k, c));
                            posts.push(Event::KeyUp(k, c));
                        }
                    }
                }
                "mouse" => posts.push(Event::Mouse(self.mbuttons, arg(0).parse().unwrap_or(0), arg(1).parse().unwrap_or(0))),
                "mbdown" | "mbup" => {
                    let b: u8 = arg(0).parse().unwrap_or(0);
                    if kind == "mbdown" { self.mbuttons |= 1 << b; } else { self.mbuttons &= !(1 << b); }
                    posts.push(Event::Mouse(self.mbuttons, 0, 0));
                    self.mbuttons_sent = self.mbuttons;
                }
                "save" => { let slot: i32 = arg(0).parse().unwrap_or(0); g.request_save(slot, a.get(1).map(|x| x.as_str()).unwrap_or("test")); }
                "load" => { let slot: i32 = arg(0).parse().unwrap_or(0); g.load_game(slot); }
                "quit" => { g.check_demo_status(); if self.quit.is_none() { self.quit = Some(QuitKind::Message(String::new())); } }
                _ => crate::fatal(&format!("bad script command {}", kind)),
            }
        }
        for p in posts { self.post(p); }
    }

    /// §2.2 step 6: the player's controls.
    fn controls(&mut self, g: &mut Game, s: &Settings, ev: Event) {
        let inp = &mut self.input;
        match ev {
            Event::KeyDown(k, _) => {
                let k32 = k as i32;
                if k32 == s.key_pause { g.sendpause = true; return; }
                if k32 == s.key_nextweapon { inp.next_weapon = 1; }
                if k32 == s.key_prevweapon { inp.next_weapon = -1; }
                inp.keys[k as usize] = true;
            }
            Event::KeyUp(k, _) => { inp.keys[k as usize] = false; }
            Event::Mouse(b, dx, dy) => {
                for i in 0..8 {
                    let down = b & (1 << i) != 0;
                    if down && !inp.mousebuttons[i] {
                        if i as i32 == s.mouseb_nextweapon { inp.next_weapon = 1; }
                        if i as i32 == s.mouseb_prevweapon { inp.next_weapon = -1; }
                    }
                    inp.mousebuttons[i] = down;
                }
                inp.mouse_motion(s, dx, dy);
            }
            Event::Joystick(b, x, y) => {
                for i in 0..8 {
                    let down = b & (1 << i) != 0;
                    if down && !inp.joybuttons[i] {
                        if i as i32 == s.joyb_nextweapon { inp.next_weapon = 1; }
                        if i as i32 == s.joyb_prevweapon { inp.next_weapon = -1; }
                    }
                    inp.joybuttons[i] = down;
                }
                inp.joyx = x;
                inp.joyy = y;
            }
        }
    }

    /// One time step (§3.5): waiting reports, the menu's animation, one command.
    fn time_step(&mut self, g: &mut Game, f: &mut Frontend) {
        self.run_script(g);
        self.post_mouse_joy(&f.settings);
        if g.rebind_level { g.rebind_level = false; self.input.clear(); }
        while let Some(ev) = self.ring.pop_front() {
            if crate::ui::responder(g, f, &ev) { continue; }
            let s = f.settings.clone();
            self.controls(g, &s, ev);
        }
        crate::ui::menu::ticker(g);
        if g.quit_request.is_some() && self.quit.is_none() {
            self.quit = Some(QuitKind::Message(g.quit_request.take().unwrap()));
        }
        if self.waiting.len() < MAX_WAITING {
            let s = &f.settings;
            g.demo_quit_key = s.key_demo_quit > 0 && self.input.keys[s.key_demo_quit as usize & 255];
            let (mut sp, mut ss) = (g.sendpause, g.sendsave);
            if let Some(ch) = g.hud.chat_queue.pop_front() { self.input.chat_queue.push_back(ch); }
            let cmd = self.input.build_cmd(g, s, &mut sp, &mut ss);
            g.sendpause = sp;
            g.sendsave = ss;
            self.waiting.push_back(cmd);
        }
    }

    /// Looks after all time steps that have begun since the last call.
    fn new_steps(&mut self, g: &mut Game, f: &mut Frontend, pump: &mut sdl2::EventPump) {
        self.pump(pump, &f.settings);
        if g.timingdemo {
            // §3.6: one command per repetition, as fast as possible
            if self.waiting.is_empty() { self.time_step(g, f); }
            return;
        }
        let now = self.current_step();
        while self.steps_done < now && self.quit.is_none() {
            self.steps_done += 1;
            self.time_step(g, f);
        }
    }

    /// §3.5 step 2: one tic for every waiting command (with -dup, each command counts for that many tics).
    fn run_tics(&mut self, g: &mut Game) {
        while let Some(cmd) = self.waiting.pop_front() {
            for _ in 0..self.ticdup {
                g.netcmds[g.consoleplayer] = cmd;
                g.ticker();
                self.tics_run += 1;
                if let Some(e) = self.statelog { if e > 0 && g.gametic % e == 0 { eprintln!("{}", state_line(g)); } }
                if let Some(m) = g.quit_request.take() { self.quit = Some(QuitKind::Message(m)); return; }
                if self.tics_run >= self.maxtics { self.quit = Some(QuitKind::MaxTics); return; }
            }
        }
    }

    /// Waits until the next time step begins (or `min(next, real tic)` during a melt).
    fn sleep_until_step(&self, step: i64) {
        let ms = (step * self.ticdup as i64 * 1000 + 34) / 35;
        let target = self.start + Duration::from_millis(ms as u64);
        let now = Instant::now();
        if target > now { std::thread::sleep(target - now); }
    }
}

fn mouse_bit(b: MouseButton) -> Option<u8> {
    match b {
        MouseButton::Left => Some(1),
        MouseButton::Right => Some(2),
        MouseButton::Middle => Some(4),
        MouseButton::X1 => Some(8),
        MouseButton::X2 => Some(16),
        _ => None,
    }
}

/// Chapter 09 §1.3: palette, gamma curve, lowest two bits cleared.
fn to_rgb(f: &Frontend, playpal: &[u8], rgb: &mut [u8]) {
    let pal_n = if (f.palette + 1) * 768 <= playpal.len() { f.palette } else { 0 };
    let pal = &playpal[pal_n * 768..pal_n * 768 + 768];
    let gamma = &GAMMA[f.settings.usegamma.clamp(0, 4) as usize];
    let mut lut = [0u8; 768];
    for i in 0..768 { lut[i] = gamma[pal[i] as usize] & 0xfc; }
    for (i, &p) in f.screen.pixels.iter().enumerate() {
        rgb[i * 3..i * 3 + 3].copy_from_slice(&lut[p as usize * 3..p as usize * 3 + 3]);
    }
}

/// Chapter 09 §1.3, -devparm: dots in row 199 for the real tics since the last picture.
fn devparm_dots(f: &mut Frontend, tics: i64) {
    let n = tics.clamp(0, 20) as usize;
    for i in 0..20 {
        f.screen.pixels[199 * SCREENWIDTH + i * 4] = if i < n { 255 } else { 0 };
    }
}

fn write_shot(g: &Game, f: &Frontend, path: &str) {
    let pal_l = g.wad.get("PLAYPAL");
    let data = g.wad.data(pal_l);
    let pal_n = if (f.palette + 1) * 768 <= data.len() { f.palette } else { 0 };
    let pal = &data[pal_n * 768..pal_n * 768 + 768];
    crate::png::write_screen(path, &f.screen.pixels, pal, &GAMMA[f.settings.usegamma.clamp(0, 4) as usize]);
}

/// A free name for a screenshot in the current folder.
fn screenshot_name() -> Option<String> {
    (0..100).map(|i| format!("HGATE{:02}.png", i)).find(|n| !std::path::Path::new(n).exists())
}

/// Runs the program with a window, sound and the real-time loop.
pub fn run(mut s: Setup) {
    crate::start::register_game(&mut s.game);
    if std::env::var_os("HELLGATE_DUMMY").is_some() {
        // tests without a display: SDL's dummy drivers
        for var in ["SDL_VIDEODRIVER", "SDL_AUDIODRIVER"] {
            if std::env::var_os(var).is_none() { unsafe { std::env::set_var(var, "dummy"); } }
        }
    }
    let args = &s.args;
    let sdl = sdl2::init().unwrap_or_else(|e| crate::fatal(&format!("couldn't start SDL: {}", e)));
    let video = sdl.video().unwrap_or_else(|e| crate::fatal(&format!(
        "couldn't open the video system: {} (without a display, set HELLGATE_HEADLESS=1, or HELLGATE_DUMMY=1 for SDL's dummy drivers)", e)));
    let mut settings = s.settings.clone();
    let scale = settings.window_scale.clamp(1, 16) as u32;
    let mut wb = video.window(crate::ENGINE_NAME, SCREENWIDTH as u32 * scale, 240 * scale);
    wb.position_centered().resizable();
    if settings.fullscreen != 0 { wb.fullscreen_desktop(); }
    let window = wb.build().unwrap_or_else(|e| crate::fatal(&format!("couldn't open a window: {}", e)));
    let mut canvas = window.into_canvas().build().unwrap_or_else(|e| crate::fatal(&format!("couldn't draw in the window: {}", e)));
    let creator = canvas.texture_creator();
    let mut texture = creator.create_texture_streaming(PixelFormatEnum::RGB24, SCREENWIDTH as u32, SCREENHEIGHT as u32)
        .unwrap_or_else(|e| crate::fatal(&format!("couldn't make a texture: {}", e)));
    let mut pump = sdl.event_pump().unwrap_or_else(|e| crate::fatal(&format!("no events: {}", e)));
    let mouse = sdl.mouse();

    let g = &mut s.game;
    let nosound = args.has("-nosound");
    let sfx = !nosound && !args.has("-nosfx");
    let music = !nosound && !args.has("-nomusic");
    let mut audio = if sfx || music { Audio::open(&sdl, g, sfx, music) } else { None };

    let joystick = if settings.use_joystick != 0 {
        sdl.joystick().ok().and_then(|js| if js.num_joysticks().unwrap_or(0) > 0 { js.open(0).ok() } else { None })
    } else { None };

    if settings.window_scale <= 0 { settings.window_scale = 3; }
    let mut f = Frontend::new(g, settings);
    f.devparm = args.has("-devparm");
    let playpal = g.wad.data(g.wad.get("PLAYPAL")).to_vec();

    let shots: Vec<i32> = args.value("-shots").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let mut shots_taken = vec![false; shots.len()];
    let shotall: i32 = args.value("-shotall").and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut shotall_last = -1;
    let shotdir = args.value("-shotdir").unwrap_or(".").to_string();

    let mut lp = Loop {
        input: InputState::default(),
        ring: VecDeque::new(),
        mouse_dx: 0, mouse_dy: 0, mbuttons: 0, mbuttons_sent: 0,
        grabbed: false, focused: true,
        joystick,
        joy_sent: (0, 0, 0),
        script: args.value("-script").map(Script::load),
        waiting: VecDeque::new(),
        start: Instant::now(),
        steps_done: 0,
        ticdup: g.ticdup.max(1),
        ignore_input: g.gamemode == GameMode::Commercial && g.wad.check("MAP01").is_none(),
        quit: None,
        tics_run: 0,
        maxtics: args.value("-maxtics").and_then(|v| v.parse().ok()).unwrap_or(i64::MAX),
        statelog: args.value("-statelog").and_then(|v| v.parse().ok()),
        toggle_fullscreen: false,
    };
    lp.input.lowres_turn = args.has("-shorttics");

    let mut rgb = vec![0u8; SCREENWIDTH * SCREENHEIGHT * 3];
    let mut first = true;
    let mut last_pic = 0i64;
    let mut present = |f: &mut Frontend, canvas: &mut sdl2::render::WindowCanvas| {
        to_rgb(f, &playpal, &mut rgb);
        let _ = texture.update(None, &rgb, SCREENWIDTH * 3);
        canvas.set_draw_color(Color::RGB(0, 0, 0));
        canvas.clear();
        // 4:3 like the original screen: a pixel is 1.2 times as high as wide
        let (w, h) = canvas.output_size().unwrap_or((SCREENWIDTH as u32, 240));
        let (dw, dh) = if w * 3 > h * 4 { (h * 4 / 3, h) } else { (w, w * 3 / 4) };
        let _ = canvas.copy(&texture, None, Some(Rect::new(((w - dw) / 2) as i32, ((h - dh) / 2) as i32, dw.max(1), dh.max(1))));
        canvas.present();
    };

    'main: loop {
        if lp.quit.is_some() { break; }
        if f.wiping {
            // a melt: no tics, no commands; reports wait. At least one real tic per picture.
            lp.pump(&mut pump, &f.settings);
            if lp.quit.is_some() { break; }
            let now = lp.real_tics();
            if now <= last_pic && !g.timingdemo {
                let ms = ((last_pic + 1) * 1000 + 34) / 35;
                let target = lp.start + Duration::from_millis(ms as u64);
                let n = Instant::now();
                if target > n { std::thread::sleep(target - n); }
                continue;
            }
            let elapsed = (now - last_pic).max(1);
            last_pic = now;
            display(g, &mut f, elapsed as i32);
            if f.devparm { devparm_dots(&mut f, elapsed); }
            present(&mut f, &mut canvas);
            continue;
        }
        // 1. wait for a command
        loop {
            lp.new_steps(g, &mut f, &mut pump);
            if lp.quit.is_some() { break 'main; }
            if !lp.waiting.is_empty() { break; }
            lp.sleep_until_step(lp.steps_done + 1);
        }
        // 2. run the tics
        lp.run_tics(g);
        if lp.quit.is_some() { break; }
        // the first group of tics is not followed by a picture
        if first { first = false; continue; }
        // 3. sounds
        match audio.as_mut() {
            Some(a) => a.update(g),
            None => crate::sound::update_sounds(g, &|_, _| false),
        }
        // 4. the picture
        let now = lp.real_tics();
        let elapsed = (now - last_pic).max(0);
        last_pic = now;
        display(g, &mut f, elapsed.max(1) as i32);
        if f.devparm { devparm_dots(&mut f, elapsed); }
        if g.screenshot_request {
            g.screenshot_request = false;
            match screenshot_name() { Some(n) => write_shot(g, &f, &n), None => eprintln!("{}: no free screenshot name", crate::ENGINE_NAME) }
        }
        for (i, &t) in shots.iter().enumerate() {
            if !shots_taken[i] && g.gametic >= t { shots_taken[i] = true; write_shot(g, &f, &format!("{}/shot_{:06}.png", shotdir, t)); }
        }
        if shotall > 0 && g.gametic / shotall != shotall_last {
            shotall_last = g.gametic / shotall;
            write_shot(g, &f, &format!("{}/shot_{:06}.png", shotdir, g.gametic));
        }
        present(&mut f, &mut canvas);
        if f.settings_dirty {
            f.settings_dirty = false;
            sync_volumes(&mut f.settings, g);
            f.settings.save(&s.config_path);
        }
        if lp.toggle_fullscreen {
            lp.toggle_fullscreen = false;
            f.settings.fullscreen = (f.settings.fullscreen == 0) as i32;
            let ft = if f.settings.fullscreen != 0 { FullscreenType::Desktop } else { FullscreenType::Off };
            let _ = canvas.window_mut().set_fullscreen(ft);
        }
        // mouse grab: relative mode while playing a level without the menu
        let want = f.settings.mouse_grab != 0 && f.settings.use_mouse != 0 && lp.focused && g.gamestate == GameState::Level
            && !g.menuactive && !g.paused && !g.demoplayback;
        if want != lp.grabbed {
            lp.grabbed = want;
            mouse.set_relative_mouse_mode(want);
            lp.mouse_dx = 0;
            lp.mouse_dy = 0;
        }
        // new time steps are looked after once more
        if !f.wiping && !g.timingdemo { lp.new_steps(g, &mut f, &mut pump); }
    }

    // §7.1 leaving: the recording, the settings, the message, ENDOOM
    mouse.set_relative_mouse_mode(false);
    // the quit sound plays out (chapter 10 §4)
    if audio.is_some() && g.menu.quit_delay_ms > 0 {
        if let Some(a) = audio.as_mut() { a.update(g); }
        std::thread::sleep(std::time::Duration::from_millis(g.menu.quit_delay_ms as u64));
    }
    drop(audio.take());
    g.finish_recording();
    sync_volumes(&mut f.settings, g);
    f.settings.save(&s.config_path);
    match lp.quit {
        Some(QuitKind::Message(m)) => { if !m.is_empty() { println!("{}", m); } }
        Some(QuitKind::MaxTics) => println!("{}", state_line(g)),
        None => {}
    }
    if let Some(l) = g.wad.check("ENDOOM") { endoom::show(g.wad.data(l)); }
}

fn sync_volumes(s: &mut Settings, g: &Game) {
    s.sfx_volume = g.sound.sfx_volume;
    s.music_volume = g.sound.music_volume;
}
