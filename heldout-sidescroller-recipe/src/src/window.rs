//! The SDL2 window: picture, keyboard and mouse, timing (chapter 01 §3.5) and sound mixing (chapter 11).
//! The game and the drawing don't depend on this module.
use crate::game::*;
use crate::render::{self, Frame, SH, SW};
use crate::ui::keys::*;
use crate::ui::Event;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event as SdlEvent;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const RATE: i32 = 44100;

#[derive(Clone)]
struct Voice { serial: u64, data: Arc<Vec<u8>>, step: f64, pos: f64, vol: i32, sep: i32 }

struct Mixer { voices: Arc<Mutex<Vec<Option<Voice>>>>, acc: Vec<i32> }

impl AudioCallback for Mixer {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        self.acc.clear();
        self.acc.resize(out.len(), 0);
        let acc = &mut self.acc;
        let mut voices = self.voices.lock().unwrap();
        for slot in voices.iter_mut() {
            let Some(v) = slot else { continue };
            let lv = ((254 - v.sep).max(0) * v.vol) / 127;
            let rv = (v.sep.max(0) * v.vol) / 127;
            let mut i = 0;
            while i + 1 < acc.len() {
                let p = v.pos as usize;
                if p >= v.data.len() { *slot = None; break; }
                // chapter 11 §6.2: each side at left/right ÷ 255 of full scale
                let smp = (v.data[p] as i32 - 128) * 256;
                acc[i] += smp * lv / 255;
                acc[i + 1] += smp * rv / 255;
                v.pos += v.step;
                i += 2;
            }
        }
        for (o, a) in out.iter_mut().zip(acc.iter()) { *o = (*a).clamp(-32768, 32767) as i16; }
    }
}

fn map_key(k: Keycode) -> Option<i32> {
    use Keycode as K;
    Some(match k {
        K::Right => KEY_RIGHTARROW, K::Left => KEY_LEFTARROW, K::Up => KEY_UPARROW, K::Down => KEY_DOWNARROW,
        K::Escape => KEY_ESCAPE, K::Return | K::KpEnter => KEY_ENTER, K::Tab => KEY_TAB,
        K::F1 => KEY_F1, K::F2 => KEY_F2, K::F3 => KEY_F3, K::F4 => KEY_F4, K::F5 => KEY_F5, K::F6 => KEY_F6,
        K::F7 => KEY_F7, K::F8 => KEY_F8, K::F9 => KEY_F9, K::F10 => KEY_F10, K::F11 => KEY_F11, K::F12 => KEY_F12,
        K::Backspace => KEY_BACKSPACE, K::Pause => KEY_PAUSE,
        K::LShift | K::RShift => KEY_RSHIFT, K::LCtrl | K::RCtrl => KEY_RCTRL, K::LAlt | K::RAlt => KEY_RALT,
        K::CapsLock => KEY_CAPSLOCK, K::ScrollLock => KEY_SCRLCK, K::Home => KEY_HOME, K::End => KEY_END,
        K::PageUp => KEY_PGUP, K::PageDown => KEY_PGDN, K::Insert => KEY_INS, K::Delete => KEY_DEL, K::PrintScreen => KEY_PRTSCR,
        K::KpMinus => b'-' as i32, K::KpPlus => b'+' as i32, K::KpMultiply => b'*' as i32,
        _ => {
            let c = k.into_i32();
            if (32..127).contains(&c) { c } else { return None; }
        }
    })
}

/// One line of a script: at time step `t`, a report.
pub fn parse_script(path: &str) -> Vec<(i64, Event)> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|_| crate::fatal(&format!("can't read script {}", path)));
    let mut v = Vec::new();
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 2 || w[0].starts_with('#') { continue; }
        let Ok(t) = w[0].parse::<i64>() else { continue };
        let key = |s: &str| -> i32 {
            match s {
                "right" => KEY_RIGHTARROW, "left" => KEY_LEFTARROW, "up" => KEY_UPARROW, "down" => KEY_DOWNARROW,
                "esc" => KEY_ESCAPE, "enter" => KEY_ENTER, "tab" => KEY_TAB, "space" => b' ' as i32, "ctrl" => KEY_RCTRL,
                "shift" => KEY_RSHIFT, "alt" => KEY_RALT, "backspace" => KEY_BACKSPACE, "pause" => KEY_PAUSE,
                s if s.starts_with('f') && s.len() > 1 && s[1..].parse::<i32>().is_ok() => {
                    let n: i32 = s[1..].parse().unwrap();
                    match n { 11 => KEY_F11, 12 => KEY_F12, n => KEY_F1 + n - 1 }
                }
                s => s.as_bytes()[0] as i32,
            }
        };
        let arg = w.get(2).copied().unwrap_or("");
        let ev = match w[1] {
            "down" => Event::KeyDown(key(arg)),
            "up" => Event::KeyUp(key(arg)),
            "mouse" => Event::Mouse { buttons: arg.parse().unwrap_or(0), dx: w.get(3).and_then(|s| s.parse().ok()).unwrap_or(0), dy: w.get(4).and_then(|s| s.parse().ok()).unwrap_or(0) },
            "quit" => Event::KeyDown(-1000),
            _ => continue,
        };
        v.push((t, ev));
    }
    v
}

pub struct WindowOpts {
    pub script: Option<String>,
    pub shots: Option<String>,
    pub shot_every: i64,
    pub scale: u32,
    pub config: String,
}

pub fn run(g: &mut Game, opts: WindowOpts) {
    let sdl = sdl2::init().unwrap_or_else(|e| crate::fatal(&format!("SDL: {}", e)));
    let video = sdl.video().unwrap_or_else(|e| crate::fatal(&format!("SDL video: {}", e)));
    let window = video.window("Crosscut", SW as u32 * opts.scale, SH as u32 * opts.scale).position_centered().resizable().build()
        .unwrap_or_else(|e| crate::fatal(&format!("SDL window: {}", e)));
    let mut canvas = window.into_canvas().present_vsync().build().unwrap_or_else(|e| crate::fatal(&format!("SDL canvas: {}", e)));
    let _ = canvas.set_logical_size(SW as u32, SH as u32);
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, SW as u32, SH as u32).unwrap();
    let mut pump = sdl.event_pump().unwrap();

    // sound
    let voices: Arc<Mutex<Vec<Option<Voice>>>> = Arc::new(Mutex::new(vec![None; g.snd.channels.len()]));
    let sounds: Vec<Option<(f64, Arc<Vec<u8>>)>> = g.res.sound_data.iter()
        .map(|d| d.as_ref().map(|(rate, s)| (*rate as f64 / RATE as f64, Arc::new(s.clone())))).collect();
    let audio = sdl.audio().ok();
    let _device = audio.as_ref().and_then(|a| {
        let spec = AudioSpecDesired { freq: Some(RATE), channels: Some(2), samples: Some(512) };
        a.open_playback(None, &spec, |_| Mixer { voices: voices.clone(), acc: Vec::new() }).ok()
    });
    if let Some(d) = &_device { d.resume(); }

    let script = opts.script.as_deref().map(parse_script).unwrap_or_default();
    let mut script_i = 0;
    let timing = g.flow.timingdemo;
    let mut frame = Frame::new();
    let mut rend = render::Renderer::new(g);
    let mut rgb = Vec::new();
    let mut cmds_waiting: Vec<TicCmd> = Vec::new();
    let mut events: Vec<Event> = Vec::new();
    let start = Instant::now();
    let mut step_done: i64 = 0;
    let mut first_group = true;
    let mut serials: Vec<u64> = vec![0; g.snd.channels.len()];
    let mut quitting = false;
    let mut last_mouse_buttons = 0;
    let mut frames: u64 = 0;
    let fps_report = std::env::args().any(|a| a == "-fpsreport");

    'main: loop {
        // reports from SDL
        for e in pump.poll_iter() {
            match e {
                SdlEvent::Quit { .. } => {
                    if matches!(g.ui.menu.msg, Some((_, crate::ui::menu::Q::Quit))) { g.flow.quit = Some((String::new(), 0)); }
                    else { quitting = true; }
                }
                SdlEvent::KeyDown { keycode: Some(k), repeat, .. } => { if let Some(c) = map_key(k) { if !repeat || g.ui.menu_active { events.push(Event::KeyDown(c)); } } }
                SdlEvent::KeyUp { keycode: Some(k), .. } => { if let Some(c) = map_key(k) { events.push(Event::KeyUp(c)); } }
                SdlEvent::MouseMotion { xrel, yrel, mousestate, .. } => {
                    let b = mousestate.to_sdl_state() as i32;
                    let b = (b & 1) | ((b >> 2) & 1) << 1 | ((b >> 1) & 1) << 2;
                    events.push(Event::Mouse { buttons: b, dx: xrel, dy: -yrel });
                }
                SdlEvent::MouseButtonDown { mouse_btn, .. } | SdlEvent::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn { sdl2::mouse::MouseButton::Left => 1, sdl2::mouse::MouseButton::Right => 2, sdl2::mouse::MouseButton::Middle => 4, _ => 0 };
                    let down = matches!(e, SdlEvent::MouseButtonDown { .. });
                    last_mouse_buttons = if down { last_mouse_buttons | bit } else { last_mouse_buttons & !bit };
                    events.push(Event::Mouse { buttons: last_mouse_buttons, dx: 0, dy: 0 });
                }
                _ => {}
            }
        }
        if quitting { quitting = false; events.push(Event::KeyDown(KEY_F10)); }
        if events.len() >= 64 { events.clear(); }

        // time steps (chapter 01 §3.5)
        let now_step = if timing { step_done + 1 } else { (start.elapsed().as_millis() as i64) * 35 / 1000 };
        while step_done < now_step {
            step_done += 1;
            while script_i < script.len() && script[script_i].0 <= step_done {
                if script[script_i].1 == Event::KeyDown(-1000) { g.flow.quit = Some((String::new(), 0)); }
                else { events.push(script[script_i].1); }
                script_i += 1;
            }
            for ev in events.drain(..) { g.responder(ev); }
            g.ui_time_step();
            if g.ui.clear_input { g.ui.clear_input = false; g.ui.input.clear(); }
            if cmds_waiting.len() < 3 || timing {
                let set = g.ui.set.clone();
                let mut inp = std::mem::take(&mut g.ui.input);
                let c = inp.build_cmd(g, &set);
                g.ui.input = inp;
                cmds_waiting.push(c);
            }
            if timing { break; }
        }
        if g.flow.quit.is_some() { break 'main; }
        if cmds_waiting.is_empty() {
            std::thread::sleep(Duration::from_millis(1));
            continue;
        }
        for c in std::mem::take(&mut cmds_waiting) {
            let mut cmds = [TicCmd::default(); 4];
            cmds[g.consoleplayer] = c;
            g.flow.realtime_ms = start.elapsed().as_millis();
            g.flow.key_q_held = g.ui.input.held(g.ui.set.key_demo_quit);
            g.tick(&cmds);
            g.snd.clock += 1;
            if g.flow.quit.is_some() { break 'main; }
        }
        g.update_sounds();
        // hand the sounds to the mixer
        {
            let mut vs = voices.lock().unwrap();
            let master = 1;
            for (i, ch) in g.snd.channels.iter().enumerate() {
                match ch {
                    Some(c) => {
                        if serials[i] != c.serial {
                            serials[i] = c.serial;
                            vs[i] = sounds.get(c.sfx).cloned().flatten().map(|(step, data)| Voice { serial: c.serial, data, step, pos: 0.0, vol: c.vol * master, sep: c.sep });
                        } else if let Some(v) = vs[i].as_mut() { v.vol = c.vol; v.sep = c.sep; }
                    }
                    None => { vs[i] = None; serials[i] = 0; }
                }
            }
        }
        if first_group { first_group = false; continue; }
        // the picture
        let melt = render::render_frame(&mut rend, g, &mut frame);
        if let Some(dir) = &opts.shots {
            if opts.shot_every > 0 && g.gametic as i64 % opts.shot_every == 0 {
                render::to_rgb(g, &frame, g.ui.set.usegamma as usize, &mut rgb);
                render::write_ppm(&format!("{}/w{:06}.ppm", dir, g.gametic), &rgb, SW, SH);
            }
        }
        if g.ui.screenshot_request {
            g.ui.screenshot_request = false;
            render::to_rgb(g, &frame, g.ui.set.usegamma as usize, &mut rgb);
            let mut n = 0;
            while std::path::Path::new(&format!("shot{:02}.ppm", n)).exists() { n += 1; }
            render::write_ppm(&format!("shot{:02}.ppm", n), &rgb, SW, SH);
        }
        frames += 1;
        match melt {
            None => {
                present(g, &frame, &mut tex, &mut canvas, &mut rgb);
            }
            Some(mut m) if !timing => {
                let mut last = Instant::now();
                let mut out = Frame::new();
                out.palette = frame.palette;
                loop {
                    let mut tics;
                    loop {
                        tics = (last.elapsed().as_millis() as i64 * 35 / 1000) as i32;
                        if tics > 0 { break; }
                        std::thread::sleep(Duration::from_millis(2));
                        for _ in pump.poll_iter() {}
                    }
                    last = Instant::now();
                    let mut done = true;
                    for _ in 0..tics { if !m.step() { done = false; } }
                    m.compose(&frame.px, &mut out.px);
                    crate::ui::menu::draw_menu(g, &mut out);
                    present(g, &out, &mut tex, &mut canvas, &mut rgb);
                    frames += 1;
                    if done { break; }
                }
                // no tics ran during the melt: start counting time afresh
                step_done = (start.elapsed().as_millis() as i64) * 35 / 1000;
            }
            Some(_) => present(g, &frame, &mut tex, &mut canvas, &mut rgb),
        }
    }
    if fps_report { let t = start.elapsed().as_secs_f64(); println!("{} pictures, {} tics in {:.1} s: {:.1} pictures/s", frames, g.gametic, t, frames as f64 / t); }
    // leaving the program (chapter 01 §7.1)
    let (msg, code) = g.flow.quit.take().unwrap_or_default();
    g.flush_recording();
    g.ui.set.sfx_volume = g.snd.sfx_volume;
    g.ui.set.music_volume = g.snd.music_volume;
    g.ui.set.save(&opts.config);
    if !msg.is_empty() { println!("{}", msg); }
    if code == 0 && msg.is_empty() { print_endoom(g); }
    std::process::exit(code);
}

fn present(g: &Game, f: &Frame, tex: &mut sdl2::render::Texture, canvas: &mut sdl2::render::Canvas<sdl2::video::Window>, rgb: &mut Vec<u8>) {
    render::to_rgb(g, f, g.ui.set.usegamma as usize, rgb);
    let _ = tex.update(None, rgb, SW * 3);
    canvas.clear();
    let _ = canvas.copy(tex, None, None);
    canvas.present();
}

/// The text screen of `ENDOOM`, printed as plain text.
fn print_endoom(g: &Game) {
    let Some(d) = g.res.wad.get("ENDOOM") else { return };
    let mut s = String::new();
    for row in 0..25 {
        let mut line = String::new();
        for col in 0..80 {
            let c = d.get((row * 80 + col) * 2).copied().unwrap_or(32);
            line.push(if (32..127).contains(&c) { c as char } else { ' ' });
        }
        s.push_str(line.trim_end());
        s.push('\n');
    }
    print!("{}", s);
}
