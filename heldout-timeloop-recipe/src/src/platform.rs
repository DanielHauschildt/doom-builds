//! SDL2 window, input, timing and sound output. The only module that uses SDL2.
use crate::game::input::*;
use crate::game::sound::SoundEvent;
use crate::game::{Game, TicCmd};
use crate::tables::GAMMATABLE;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event as SdlEvent;
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

pub const SCREENW: usize = 320;
pub const SCREENH: usize = 200;

/// What draws the pictures; implemented outside this module (no SDL there).
pub trait Frontend {
    /// Draw one picture into the 320x200 indexed buffer. Returns true when a screen melt starts.
    fn draw(&mut self, g: &mut Game, fb: &mut [u8]) -> bool;
    /// Advance the melt by `tics`; returns true when it is finished.
    fn melt_step(&mut self, g: &mut Game, tics: i32, fb: &mut [u8]) -> bool;
    /// Palette number 0..13 to show.
    fn palette(&self, g: &Game) -> usize;
}

struct Voice {
    data: Arc<Vec<u8>>,
    pos: f64,
    step: f64,
    left: i32,
    right: i32,
}

#[derive(Default)]
struct Mixer {
    voices: HashMap<usize, Voice>,
}

struct Output(Arc<Mutex<Mixer>>);

impl AudioCallback for Output {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        let mut m = self.0.lock().unwrap();
        for s in out.iter_mut() {
            *s = 0;
        }
        let mut done = Vec::new();
        for (&ch, v) in m.voices.iter_mut() {
            let n = v.data.len();
            for frame in out.chunks_mut(2) {
                let i = v.pos as usize;
                if i >= n {
                    done.push(ch);
                    break;
                }
                let smp = v.data[i] as i32 - 128; // -128..127
                // full scale for a 255 multiplier: smp*256
                let l = smp * 256 * v.left / 255;
                let r = smp * 256 * v.right / 255;
                frame[0] = (frame[0] as i32 + l).clamp(-32768, 32767) as i16;
                frame[1] = (frame[1] as i32 + r).clamp(-32768, 32767) as i16;
                v.pos += v.step;
            }
        }
        for c in done {
            m.voices.remove(&c);
        }
    }
}

/// Map an SDL key to a Doom key code (chapter 01 key codes).
fn map_key(k: Keycode) -> i32 {
    use Keycode as K;
    match k {
        K::Right => KEY_RIGHTARROW,
        K::Left => KEY_LEFTARROW,
        K::Up => KEY_UPARROW,
        K::Down => KEY_DOWNARROW,
        K::Escape => KEY_ESCAPE,
        K::Return | K::KpEnter => KEY_ENTER,
        K::Tab => KEY_TAB,
        K::Backspace => KEY_BACKSPACE,
        K::Pause => KEY_PAUSE,
        K::LShift | K::RShift => KEY_RSHIFT,
        K::LCtrl | K::RCtrl => KEY_RCTRL,
        K::LAlt | K::RAlt | K::LGui | K::RGui => KEY_RALT,
        K::CapsLock => KEY_CAPSLOCK,
        K::ScrollLock => KEY_SCRLCK,
        K::Home => KEY_HOME,
        K::End => KEY_END,
        K::PageUp => KEY_PGUP,
        K::PageDown => KEY_PGDN,
        K::Insert => KEY_INS,
        K::Delete => KEY_DEL,
        K::PrintScreen => KEY_PRTSCR,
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
        K::F11 => KEY_F11,
        K::F12 => KEY_F12,
        K::KpMinus => '-' as i32,
        K::KpPlus => '+' as i32,
        K::KpMultiply => '*' as i32,
        K::Kp0 => KEY_INS,
        K::Kp1 => KEY_END,
        K::Kp2 => KEY_DOWNARROW,
        K::Kp3 => KEY_PGDN,
        K::Kp4 => KEY_LEFTARROW,
        K::Kp6 => KEY_RIGHTARROW,
        K::Kp7 => KEY_HOME,
        K::Kp8 => KEY_UPARROW,
        K::Kp9 => KEY_PGUP,
        K::KpPeriod => KEY_DEL,
        _ => {
            let c = k.into_i32();
            if (32..127).contains(&c) {
                (c as u8).to_ascii_lowercase() as i32
            } else {
                0
            }
        }
    }
}

/// Decode a DS lump into its playable samples (first/last 16 skipped). None if invalid.
fn decode_sound(lump: &[u8]) -> Option<(u32, Vec<u8>)> {
    if lump.len() < 8 {
        return None;
    }
    let fmt = u16::from_le_bytes([lump[0], lump[1]]);
    let rate = u16::from_le_bytes([lump[2], lump[3]]) as u32;
    let c = u32::from_le_bytes([lump[4], lump[5], lump[6], lump[7]]) as usize;
    if fmt != 3 || c > lump.len() - 8 || c <= 48 {
        return None;
    }
    Some((rate, lump[8 + 16..8 + c - 16].to_vec()))
}

pub struct Platform {
    pub scale: u32,
    pub fullscreen: bool,
    pub grab: bool,
}

/// A scripted input step for testing the window: at time step `step`, do `what`.
pub enum WinAction {
    Ev(Event),
    Shot(String),
    Quit,
}

pub fn load_winscript(path: &str) -> Vec<(i64, WinAction)> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|_| crate::fatal(&format!("no script {}", path)));
    let mut v = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap().trim();
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 2 {
            continue;
        }
        let step: i64 = w[0].parse().unwrap_or(0);
        let n = |i: usize| -> i32 {
            let s = w.get(i).copied().unwrap_or("0");
            if s.len() == 1 && !s.as_bytes()[0].is_ascii_digit() {
                s.as_bytes()[0] as i32
            } else if let Some(h) = s.strip_prefix("0x") {
                i32::from_str_radix(h, 16).unwrap_or(0)
            } else {
                s.parse().unwrap_or(0)
            }
        };
        let a = match w[1] {
            "down" => WinAction::Ev(Event::KeyDown(n(2))),
            "up" => WinAction::Ev(Event::KeyUp(n(2))),
            "mouse" => WinAction::Ev(Event::Mouse { buttons: n(4), dx: n(2), dy: n(3) }),
            "shot" => WinAction::Shot(w.get(2).unwrap_or(&"shot.png").to_string()),
            "quit" => WinAction::Quit,
            _ => continue,
        };
        v.push((step, a));
    }
    v
}

pub fn run(mut g: Game, front: &mut dyn Frontend, timedemo: bool, record_begin: bool, cfg_path: String, nosound: bool, winscript: Vec<(i64, WinAction)>) {
    let mut winscript: VecDeque<(i64, WinAction)> = winscript.into();
    let mut frames: u64 = 0;
    let mut late_frames: u64 = 0;
    let mut last_frame = std::time::Instant::now();
    let sdl = sdl2::init().unwrap_or_else(|e| crate::fatal(&format!("SDL: {}", e)));
    let video = sdl.video().unwrap_or_else(|e| crate::fatal(&format!("SDL video: {}", e)));
    let window = video
        .window("Loopwright", 960, 720)
        .position_centered()
        .resizable()
        .build()
        .unwrap_or_else(|e| crate::fatal(&format!("window: {}", e)));
    let mut canvas = window.into_canvas().present_vsync().build().unwrap_or_else(|e| crate::fatal(&format!("canvas: {}", e)));
    let _ = canvas.set_logical_size(960, 720);
    let tc = canvas.texture_creator();
    let mut tex = tc
        .create_texture_streaming(PixelFormatEnum::RGB24, SCREENW as u32, SCREENH as u32)
        .unwrap_or_else(|e| crate::fatal(&format!("texture: {}", e)));
    let mouse = sdl.mouse();
    mouse.set_relative_mouse_mode(true);
    let mut events = sdl.event_pump().unwrap();

    // sound
    let mixer = Arc::new(Mutex::new(Mixer::default()));
    let audio_sub = if nosound { None } else { sdl.audio().ok() };
    let _device = audio_sub.as_ref().and_then(|a| {
        let want = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
        let m = mixer.clone();
        let d = a.open_playback(None, &want, |_spec| Output(m)).ok()?;
        d.resume();
        Some(d)
    });
    let out_rate = 44100.0;
    let mut cache: HashMap<String, Option<(u32, Arc<Vec<u8>>)>> = HashMap::new();

    let palettes: Vec<u8> = g.wad.check_num("PLAYPAL").map(|i| g.wad.lump(i).to_vec()).unwrap_or_else(|| vec![0; 768 * 14]);
    let mut fb = vec![0u8; SCREENW * SCREENH];
    let mut rgb = vec![0u8; SCREENW * SCREENH * 3];
    let start = std::time::Instant::now();
    let mut cmdq: VecDeque<TicCmd> = VecDeque::new();
    let mut last_step: i64 = 0;
    let mut melting = false;
    let mut first_group = true;
    let mut grabbed = true;
    let mut mouse_dx = 0i32;
    let mut mouse_dy = 0i32;
    let mut mouse_buttons = 0i32;
    let mut mouse_moved = false;
    let mut shot_no = 0;
    let mut queue: VecDeque<Event> = VecDeque::new();
    if record_begin {
        g.begin_recording();
    }

    'outer: loop {
        // --- gather events (they are handled at each new time step) ---
        let mut pending: Vec<Event> = Vec::new();
        for e in events.poll_iter() {
            match e {
                SdlEvent::Quit { .. } => {
                    g.m_window_close();
                }
                SdlEvent::KeyDown { keycode: Some(k), repeat, .. } => {
                    let _ = repeat;
                    let d = map_key(k);
                    if d != 0 {
                        pending.push(Event::KeyDown(d));
                    }
                }
                SdlEvent::KeyUp { keycode: Some(k), .. } => {
                    let d = map_key(k);
                    if d != 0 {
                        pending.push(Event::KeyUp(d));
                    }
                }
                SdlEvent::MouseMotion { xrel, yrel, .. } => {
                    if grabbed {
                        mouse_dx += xrel;
                        mouse_dy -= yrel;
                        mouse_moved = true;
                    }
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
                        mouse_buttons |= bit;
                        if !grabbed {
                            grabbed = true;
                            mouse.set_relative_mouse_mode(true);
                        }
                    } else {
                        mouse_buttons &= !bit;
                    }
                    mouse_moved = true;
                }
                SdlEvent::Window { win_event: sdl2::event::WindowEvent::FocusLost, .. } => {
                    grabbed = false;
                    mouse.set_relative_mouse_mode(false);
                    pending.push(Event::Mouse { buttons: 0, dx: 0, dy: 0 });
                    mouse_buttons = 0;
                }
                _ => {}
            }
        }
        {
            let st = (start.elapsed().as_millis() as i64) * 35 / 1000;
            while winscript.front().map_or(false, |w| w.0 <= st) {
                match winscript.pop_front().unwrap().1 {
                    WinAction::Ev(e) => pending.push(e),
                    WinAction::Quit => g.quit_requested = true,
                    WinAction::Shot(name) => {
                        let pal = &palettes[front.palette(&g).min(13) * 768..][..768];
                        let img = crate::png::indexed_to_rgb(&fb, pal, &GAMMATABLE[g.settings.usegamma.clamp(0, 4) as usize]);
                        let _ = std::fs::write(&name, crate::png::encode_rgb(SCREENW as u32, SCREENH as u32, &img));
                        eprintln!("step {} gametic {} frames {} slow frames {} -> {}", st, g.gametic, frames, late_frames, name);
                    }
                }
            }
        }
        if mouse_moved && g.settings.use_mouse {
            pending.push(Event::Mouse { buttons: mouse_buttons, dx: mouse_dx, dy: mouse_dy });
            mouse_dx = 0;
            mouse_dy = 0;
            mouse_moved = false;
        }
        for e in pending {
            if queue.len() >= 63 {
                queue.clear(); // the ring overflows: all are lost
            } else {
                queue.push_back(e);
            }
        }
        // grab the mouse only while playing a level without the menu
        let want_grab = g.gamestate == crate::game::GameState::Level && !g.menuactive && !g.paused;
        if want_grab != grabbed && (want_grab || grabbed) {
            if !want_grab {
                grabbed = false;
                mouse.set_relative_mouse_mode(false);
            } else if canvas.window().window_flags() & (sdl2::sys::SDL_WindowFlags::SDL_WINDOW_INPUT_FOCUS as u32) != 0 {
                grabbed = true;
                mouse.set_relative_mouse_mode(true);
            }
        }

        if g.quit_requested {
            break 'outer;
        }

        // --- time steps ---
        let dup = g.ticdup.max(1) as i64;
        let now_steps = (start.elapsed().as_millis() as i64) * 35 / 1000;
        g.realtics_now = now_steps;
        g.snd.now = start.elapsed().as_secs_f64();
        if melting {
            let tics = (now_steps - last_step) as i32;
            if tics > 0 {
                last_step = now_steps;
                if front.melt_step(&mut g, tics, &mut fb) {
                    melting = false;
                }
                present(&mut canvas, &mut tex, &fb, &mut rgb, &palettes, front.palette(&g), g.settings.usegamma);
            } else {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            continue;
        }
        if timedemo {
            while let Some(e) = queue.pop_front() {
                g.responder(e);
            }
            g.m_ticker();
            cmdq.push_back(g.build_ticcmd());
        } else {
            while last_step + dup <= now_steps || (first_group && cmdq.is_empty()) {
                last_step = if first_group && cmdq.is_empty() && last_step + dup > now_steps { last_step } else { last_step + dup };
                while let Some(e) = queue.pop_front() {
                    g.responder(e);
                }
                g.m_ticker();
                if cmdq.len() <= 2 {
                    cmdq.push_back(g.build_ticcmd());
                } else {
                    // time beyond that is lost
                    last_step = now_steps;
                }
                if first_group {
                    break;
                }
            }
        }
        if cmdq.is_empty() {
            std::thread::sleep(std::time::Duration::from_micros(500));
            continue;
        }
        while let Some(c) = cmdq.pop_front() {
            for _ in 0..dup {
                g.netcmds[g.consoleplayer] = c;
                g.g_ticker();
                g.gametic += 1;
                if g.quit_requested {
                    break 'outer;
                }
            }
        }
        g.update_sounds();
        play_sound_events(&mut g, &mixer, &mut cache, out_rate);
        if first_group {
            first_group = false;
            continue;
        }
        if front.draw(&mut g, &mut fb) {
            melting = true;
            last_step = ((start.elapsed().as_millis() as i64) * 35 / 1000).max(last_step);
        }
        if g.screenshot_requested {
            g.screenshot_requested = false;
            let pal = &palettes[front.palette(&g) * 768..][..768];
            let img = crate::png::indexed_to_rgb(&fb, pal, &GAMMATABLE[g.settings.usegamma.clamp(0, 4) as usize]);
            loop {
                let name = format!("doom{:02}.png", shot_no);
                shot_no += 1;
                if !std::path::Path::new(&name).exists() || shot_no > 99 {
                    let _ = std::fs::write(&name, crate::png::encode_rgb(SCREENW as u32, SCREENH as u32, &img));
                    break;
                }
            }
        }
        present(&mut canvas, &mut tex, &fb, &mut rgb, &palettes, front.palette(&g), g.settings.usegamma);
        frames += 1;
        if last_frame.elapsed().as_millis() > 60 {
            late_frames += 1;
        }
        last_frame = std::time::Instant::now();
    }
    if g.demorecording {
        g.finish_recording();
    }
    crate::config::save(&g, &cfg_path);
    if let Some(m) = &g.quit_message {
        println!("{}", m);
    }
}


fn present(
    canvas: &mut sdl2::render::WindowCanvas,
    tex: &mut sdl2::render::Texture,
    fb: &[u8],
    rgb: &mut [u8],
    palettes: &[u8],
    pal: usize,
    gamma: i32,
) {
    let p = &palettes[(pal.min(13)) * 768..][..768];
    let gt = &GAMMATABLE[gamma.clamp(0, 4) as usize];
    for (i, &c) in fb.iter().enumerate() {
        let c = c as usize * 3;
        rgb[i * 3] = gt[p[c] as usize];
        rgb[i * 3 + 1] = gt[p[c + 1] as usize];
        rgb[i * 3 + 2] = gt[p[c + 2] as usize];
    }
    let _ = tex.update(None, rgb, SCREENW * 3);
    canvas.clear();
    let _ = canvas.copy(tex, None, None);
    canvas.present();
}

fn play_sound_events(g: &mut Game, mixer: &Arc<Mutex<Mixer>>, cache: &mut HashMap<String, Option<(u32, Arc<Vec<u8>>)>>, out_rate: f64) {
    let evs = std::mem::take(&mut g.snd.events);
    if std::env::var("LW_SNDDEBUG").is_ok() {
        for e in &evs {
            eprintln!("{:?}", e);
        }
    }
    let mut m = mixer.lock().unwrap();
    for e in evs {
        match e {
            SoundEvent::Start { channel, lump, volume, sep, pitch } => {
                if channel >= 16 {
                    continue;
                }
                let s = cache
                    .entry(lump.clone())
                    .or_insert_with(|| g.wad.check_num(&lump).and_then(|i| decode_sound(g.wad.lump(i))).map(|(r, d)| (r, Arc::new(d))))
                    .clone();
                m.voices.remove(&channel);
                if let Some((rate, data)) = s {
                    let v = volume.clamp(0, 127);
                    let sep = sep.clamp(0, 254);
                    m.voices.insert(
                        channel,
                        Voice {
                            data,
                            pos: 0.0,
                            step: rate as f64 / out_rate * (pitch as f64 / 128.0).max(0.01) * 1.0,
                            left: (254 - sep) * v / 127,
                            right: sep * v / 127,
                        },
                    );
                }
            }
            SoundEvent::Stop { channel } => {
                m.voices.remove(&channel);
            }
            SoundEvent::Update { channel, volume, sep } => {
                if let Some(v) = m.voices.get_mut(&channel) {
                    let vol = volume.clamp(0, 127);
                    let sep = sep.clamp(0, 254);
                    v.left = (254 - sep) * vol / 127;
                    v.right = sep * vol / 127;
                }
            }
            _ => {}
        }
    }
}
