//! The window, keyboard, mouse and sound output with SDL2.

pub mod music;

use crate::app::App;
use crate::draw::video::{SCREENHEIGHT, SCREENWIDTH};
use crate::game::input::*;
use crate::game::sound::SoundCmd;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub fn translate_key(k: Keycode) -> i32 {
    match k {
        Keycode::Right => KEY_RIGHTARROW,
        Keycode::Left => KEY_LEFTARROW,
        Keycode::Up => KEY_UPARROW,
        Keycode::Down => KEY_DOWNARROW,
        Keycode::Escape => KEY_ESCAPE,
        Keycode::Return | Keycode::KpEnter => KEY_ENTER,
        Keycode::Tab => KEY_TAB,
        Keycode::F1 => KEY_F1,
        Keycode::F2 => KEY_F2,
        Keycode::F3 => KEY_F3,
        Keycode::F4 => KEY_F4,
        Keycode::F5 => KEY_F5,
        Keycode::F6 => KEY_F6,
        Keycode::F7 => KEY_F7,
        Keycode::F8 => KEY_F8,
        Keycode::F9 => KEY_F9,
        Keycode::F10 => KEY_F10,
        Keycode::F11 => KEY_F11,
        Keycode::F12 => KEY_F12,
        Keycode::Backspace => KEY_BACKSPACE,
        Keycode::Delete => KEY_DEL,
        Keycode::Insert => KEY_INS,
        Keycode::Home => KEY_HOME,
        Keycode::End => KEY_END,
        Keycode::PageUp => KEY_PGUP,
        Keycode::PageDown => KEY_PGDN,
        Keycode::Pause => KEY_PAUSE,
        Keycode::LShift | Keycode::RShift => KEY_RSHIFT,
        Keycode::LCtrl | Keycode::RCtrl => KEY_RCTRL,
        Keycode::LAlt | Keycode::RAlt => KEY_RALT,
        Keycode::CapsLock => KEY_CAPSLOCK,
        Keycode::ScrollLock => KEY_SCRLCK,
        Keycode::PrintScreen => KEY_PRTSCR,
        Keycode::KpMinus => KEY_MINUS,
        Keycode::KpPlus => KEY_EQUALS,
        Keycode::KpMultiply => KEYP_MULTIPLY,
        _ => {
            let v = k.into_i32();
            if (0..128).contains(&v) {
                (v as u8).to_ascii_lowercase() as i32
            } else {
                0
            }
        }
    }
}

/// One playing sound.
struct Voice {
    data: Arc<Vec<u8>>,
    pos: f64,
    step: f64,
    left: i32,
    right: i32,
}

pub struct Mixer {
    voices: Vec<Option<Voice>>,
    shared: Arc<Mutex<Vec<MixCmd>>>,
    rate: f64,
    music: Option<music::MusicPlayer>,
    mbuf: Vec<i32>,
}

pub enum MixCmd {
    Start { ch: usize, data: Arc<Vec<u8>>, rate: u32, vol: i32, sep: i32, pitch: i32 },
    Stop { ch: usize },
    Update { ch: usize, vol: i32, sep: i32 },
    Music(Arc<Vec<u8>>, bool),
    StopMusic,
    PauseMusic(bool),
    MusicVolume(i32),
}

fn lr(vol: i32, sep: i32) -> (i32, i32) {
    let sep = sep.clamp(0, 254);
    ((254 - sep) * vol / 127, sep * vol / 127)
}

impl AudioCallback for Mixer {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        if let Ok(mut q) = self.shared.try_lock() {
            for c in q.drain(..) {
                match c {
                    MixCmd::Start { ch, data, rate, vol, sep, pitch } => {
                        if ch >= self.voices.len() {
                            self.voices.resize_with(ch + 1, || None);
                        }
                        let (left, right) = lr(vol, sep);
                        let speed = (pitch as f64 / 128.0).max(0.1);
                        self.voices[ch] = Some(Voice { data, pos: 0.0, step: rate as f64 / self.rate * speed, left, right });
                    }
                    MixCmd::Stop { ch } => {
                        if ch < self.voices.len() {
                            self.voices[ch] = None;
                        }
                    }
                    MixCmd::Update { ch, vol, sep } => {
                        if let Some(Some(v)) = self.voices.get_mut(ch) {
                            let (l, r) = lr(vol, sep);
                            v.left = l;
                            v.right = r;
                        }
                    }
                    MixCmd::Music(data, looping) => {
                        if let Some(m) = &mut self.music {
                            m.play(&data, looping);
                        }
                    }
                    MixCmd::StopMusic => {
                        if let Some(m) = &mut self.music {
                            m.stop();
                        }
                    }
                    MixCmd::PauseMusic(p) => {
                        if let Some(m) = &mut self.music {
                            m.paused = p;
                        }
                    }
                    MixCmd::MusicVolume(v) => {
                        if let Some(m) = &mut self.music {
                            m.volume = v;
                        }
                    }
                }
            }
        }
        self.mbuf.clear();
        self.mbuf.resize(out.len(), 0);
        if let Some(m) = &mut self.music {
            m.mix(&mut self.mbuf);
        }
        for (fi, frame) in out.chunks_mut(2).enumerate() {
            let (mut l, mut r) = (self.mbuf[fi * 2] * 2, *self.mbuf.get(fi * 2 + 1).unwrap_or(&0) * 2);
            for slot in self.voices.iter_mut() {
                if let Some(v) = slot {
                    let i = v.pos as usize;
                    if i >= v.data.len() {
                        *slot = None;
                        continue;
                    }
                    let s = (v.data[i] as i32 - 128) * 256;
                    l += s * v.left / 255;
                    r += s * v.right / 255;
                    v.pos += v.step;
                }
            }
            frame[0] = (l / 2).clamp(-32768, 32767) as i16;
            if frame.len() > 1 {
                frame[1] = (r / 2).clamp(-32768, 32767) as i16;
            }
        }
    }
}

/// Decoded sound lumps (chapter 11 §6.1): the played samples and the rate.
fn decode_sound(d: &[u8]) -> Option<(Arc<Vec<u8>>, u32)> {
    if d.len() < 8 || u16::from_le_bytes([d[0], d[1]]) != 3 {
        return None;
    }
    let rate = u16::from_le_bytes([d[2], d[3]]) as u32;
    let c = u32::from_le_bytes([d[4], d[5], d[6], d[7]]) as usize;
    if c <= 48 || c > d.len() - 8 {
        return None;
    }
    Some((Arc::new(d[8 + 16..8 + c - 16].to_vec()), rate))
}

pub fn run(app: &mut App) {
    let sdl = sdl2::init().unwrap_or_else(|e| crate::game::fatal(&format!("SDL: {}", e)));
    let video = sdl.video().unwrap_or_else(|e| crate::game::fatal(&format!("SDL video: {}", e)));
    let scale = app.ui.config.get("window_scale").clamp(1, 8) as u32;
    let mut wb = video.window("Turnstile", 320 * scale, 240 * scale);
    wb.position_centered().resizable();
    if app.ui.config.get("fullscreen") != 0 {
        wb.fullscreen_desktop();
    }
    let window = wb.build().unwrap_or_else(|e| crate::game::fatal(&format!("SDL window: {}", e)));
    let mut canvas = window.into_canvas().build().unwrap_or_else(|e| crate::game::fatal(&format!("SDL renderer: {}", e)));
    let _ = canvas.set_logical_size(320 * 3, 240 * 3);
    let tc = canvas.texture_creator();
    let mut texture = tc
        .create_texture_streaming(PixelFormatEnum::RGB24, SCREENWIDTH as u32, SCREENHEIGHT as u32)
        .unwrap_or_else(|e| crate::game::fatal(&format!("SDL texture: {}", e)));
    let grab = app.ui.config.get("mouse_grab") != 0;
    sdl.mouse().set_relative_mouse_mode(grab);

    // sound output
    let shared: Arc<Mutex<Vec<MixCmd>>> = Arc::new(Mutex::new(Vec::new()));
    let mut sound_cache: std::collections::HashMap<usize, Option<(Arc<Vec<u8>>, u32)>> = std::collections::HashMap::new();
    let genmidi: Option<Vec<u8>> = app.game.wad.check_num("GENMIDI").map(|n| app.game.wad.lump(n).to_vec());
    let music_volume = app.game.sound.music_volume;
    let audio_dev = if app.game.sound.enabled {
        sdl.audio().ok().and_then(|a| {
            let spec = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
            let sh = shared.clone();
            a.open_playback(None, &spec, |s| Mixer {
                voices: Vec::new(),
                shared: sh,
                rate: s.freq as f64,
                music: genmidi.as_ref().map(|g| {
                    let mut m = music::MusicPlayer::new(g, s.freq as f32);
                    m.volume = music_volume;
                    m
                }),
                mbuf: Vec::new(),
            }).ok()
        })
    } else {
        None
    };
    if let Some(d) = &audio_dev {
        d.resume();
    }
    if audio_dev.is_none() {
        app.game.sound.enabled = false;
    }

    let mut pump = sdl.event_pump().unwrap_or_else(|e| crate::game::fatal(&format!("SDL events: {}", e)));
    let start = Instant::now();
    let timing = app.game.gl.timingdemo;
    let mut last_step: i64 = -1;
    let mut mouse_buttons: u8 = 0;
    let mut running = true;
    let mut melt_last = 0i64;
    while running {
        // reports
        let mut mdx = 0;
        let mut mdy = 0;
        let mut mouse_changed = false;
        let mut events = Vec::new();
        for e in pump.poll_iter() {
            match e {
                Event::Quit { .. } => running = false,
                Event::KeyDown { keycode: Some(k), repeat, .. } => {
                    let key = translate_key(k);
                    if key != 0 && !repeat {
                        events.push(InputEvent::KeyDown(key));
                    } else if key != 0 && repeat {
                        // key repeat goes to the menu like a new press
                        events.push(InputEvent::KeyDown(key));
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    let key = translate_key(k);
                    if key != 0 {
                        events.push(InputEvent::KeyUp(key));
                    }
                }
                Event::MouseMotion { xrel, yrel, .. } => {
                    if grab {
                        mdx += xrel;
                        mdy -= yrel;
                        mouse_changed = true;
                    }
                }
                Event::MouseButtonDown { mouse_btn, .. } | Event::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn {
                        MouseButton::Left => 1,
                        MouseButton::Right => 2,
                        MouseButton::Middle => 4,
                        MouseButton::X1 => 8,
                        MouseButton::X2 => 16,
                        _ => 0,
                    };
                    if matches!(e, Event::MouseButtonDown { .. }) {
                        mouse_buttons |= bit;
                    } else {
                        mouse_buttons &= !bit;
                    }
                    mouse_changed = true;
                }
                _ => {}
            }
        }
        if mouse_changed {
            events.push(InputEvent::Mouse { buttons: mouse_buttons, dx: mdx * 4, dy: mdy * 4 });
        }

        let now_step = (start.elapsed().as_millis() as i64) * 35 / 1000;
        if app.ui.melt_active() {
            // no tics and no commands during the melt
            for e in events {
                let _ = e;
            }
            let d = (now_step - melt_last).max(0) as i32;
            if d > 0 {
                melt_last = now_step;
                app.ui.melt_tick(&mut app.game, &mut app.screen, d);
                present(app, &mut canvas, &mut texture);
                last_step = now_step;
            } else {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            continue;
        }
        for e in events {
            app.event(e);
        }
        if timing {
            app.time_step();
        } else {
            if now_step == last_step {
                std::thread::sleep(std::time::Duration::from_millis(1));
                continue;
            }
            let steps = if last_step < 0 { 1 } else { (now_step - last_step).min(4) };
            for _ in 0..steps {
                app.time_step();
            }
            last_step = now_step;
        }
        if !app.run_tics() {
            if app.ui.quit_requested && app.ui.quit_delay_ms > 0 {
                // let the quit sound play
                let sounds: Vec<SoundCmd> = std::mem::take(&mut app.game.sound.cmds);
                if audio_dev.is_some() {
                    let mut q = shared.lock().unwrap();
                    for c in sounds {
                        if let SoundCmd::Start { ch, lump, vol, sep, pitch } = c {
                            let entry = sound_cache.entry(lump).or_insert_with(|| decode_sound(app.game.wad.lump(lump)));
                            if let Some((data, rate)) = entry {
                                q.push(MixCmd::Start { ch, data: data.clone(), rate: *rate, vol, sep, pitch });
                            }
                        }
                    }
                    drop(q);
                    std::thread::sleep(std::time::Duration::from_millis(app.ui.quit_delay_ms as u64));
                }
            }
            break;
        }
        // sounds
        app.game.update_sounds(start.elapsed().as_secs_f64());
        let cmds: Vec<SoundCmd> = std::mem::take(&mut app.game.sound.cmds);
        if audio_dev.is_some() {
            let mut q = shared.lock().unwrap();
            for c in cmds {
                match c {
                    SoundCmd::Start { ch, lump, vol, sep, pitch } => {
                        let entry = sound_cache.entry(lump).or_insert_with(|| decode_sound(app.game.wad.lump(lump)));
                        if let Some((data, rate)) = entry {
                            q.push(MixCmd::Start { ch, data: data.clone(), rate: *rate, vol, sep, pitch });
                        } else {
                            q.push(MixCmd::Stop { ch });
                        }
                    }
                    SoundCmd::Stop { ch } => q.push(MixCmd::Stop { ch }),
                    SoundCmd::Update { ch, vol, sep } => q.push(MixCmd::Update { ch, vol, sep }),
                    SoundCmd::Music { lump, looping } => q.push(MixCmd::Music(Arc::new(app.game.wad.lump(lump).to_vec()), looping)),
                    SoundCmd::StopMusic => q.push(MixCmd::StopMusic),
                    SoundCmd::PauseMusic(p) => q.push(MixCmd::PauseMusic(p)),
                    SoundCmd::MusicVolume(v) => q.push(MixCmd::MusicVolume(v)),
                }
            }
        }
        if !app.nodraw {
            app.draw();
            if app.ui.melt_active() {
                melt_last = (start.elapsed().as_millis() as i64) * 35 / 1000;
            }
            present(app, &mut canvas, &mut texture);
        }
    }
    app.shutdown();
    print!("{}", app.endoom_text());
}

fn present(app: &mut App, canvas: &mut sdl2::render::Canvas<sdl2::video::Window>, texture: &mut sdl2::render::Texture) {
    let pal = app.rgb_palette();
    let rgb = crate::draw::video::to_rgb(&app.screen, &pal);
    let _ = texture.update(None, &rgb, SCREENWIDTH * 3);
    canvas.clear();
    let _ = canvas.copy(texture, None, None);
    canvas.present();
}
