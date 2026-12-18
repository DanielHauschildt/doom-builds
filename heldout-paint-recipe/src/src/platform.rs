//! The SDL2 window, keyboard, mouse and sound output.
use crate::engine::Engine;
use crate::game::sound::sound_samples;
use crate::game::info::SFX;
use crate::input::*;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Clone, Default)]
struct Voice {
    id: u64,
    data: Arc<Vec<u8>>,
    rate: u32,
    pos: f64,
    step_scale: f64,
    left: f32,
    right: f32,
}

#[derive(Default)]
struct Mixer {
    voices: Vec<Option<Voice>>,
    out_rate: u32,
}

struct Callback(Arc<Mutex<Mixer>>);

impl AudioCallback for Callback {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        let mut m = self.0.lock().unwrap();
        let out_rate = m.out_rate as f64;
        for s in out.iter_mut() {
            *s = 0;
        }
        for v in m.voices.iter_mut() {
            let Some(voice) = v else { continue };
            let step = voice.rate as f64 / out_rate * voice.step_scale;
            let mut i = 0;
            while i + 1 < out.len() {
                let p = voice.pos as usize;
                if p >= voice.data.len() {
                    *v = None;
                    break;
                }
                let smp = (voice.data[p] as f32 - 128.0) * 256.0;
                let l = out[i] as f32 + smp * voice.left;
                let r = out[i + 1] as f32 + smp * voice.right;
                out[i] = l.clamp(-32768.0, 32767.0) as i16;
                out[i + 1] = r.clamp(-32768.0, 32767.0) as i16;
                voice.pos += step;
                i += 2;
            }
        }
    }
}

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
        K::Backspace => KEY_BACKSPACE,
        K::Pause => KEY_PAUSE,
        K::Equals | K::KpPlus => KEY_EQUALS,
        K::Minus | K::KpMinus => KEY_MINUS,
        K::LShift | K::RShift => KEY_RSHIFT,
        K::LCtrl | K::RCtrl => KEY_RCTRL,
        K::LAlt | K::RAlt => KEY_RALT,
        K::Home => KEY_HOME,
        K::End => KEY_END,
        K::PageUp => KEY_PGUP,
        K::PageDown => KEY_PGDN,
        K::Insert => KEY_INS,
        K::Delete => KEY_DEL,
        K::CapsLock => KEY_CAPSLOCK,
        K::ScrollLock => KEY_SCRLCK,
        K::PrintScreen => KEY_PRTSCR,
        k => {
            let c = k.into_i32();
            if (32..127).contains(&c) { c } else { 0 }
        }
    }
}

pub fn run(mut e: Engine) -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let window = video.window("Paint Recipe", 1280, 800).position_centered().resizable().build().map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;
    canvas.set_logical_size(640, 400).map_err(|e| e.to_string())?;
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, 640, 400).map_err(|e| e.to_string())?;
    sdl.mouse().set_relative_mouse_mode(true);

    // sound
    let mixer = Arc::new(Mutex::new(Mixer::default()));
    let audio = sdl.audio().ok();
    let _device = audio.as_ref().and_then(|a| {
        let spec = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
        a.open_playback(None, &spec, |s| {
            mixer.lock().unwrap().out_rate = s.freq as u32;
            Callback(mixer.clone())
        })
        .ok()
    });
    if let Some(d) = &_device {
        d.resume();
    }
    let mut sound_cache: Vec<Option<(u32, Arc<Vec<u8>>)>> = vec![None; SFX.len()];

    let mut events = sdl.event_pump()?;
    let start = Instant::now();
    let mut last_step: i64 = 0;
    let mut last_frame = Instant::now();
    let mut buttons = 0i32;
    let mut first = true;
    while !e.quit {
        let mut mdx = 0;
        let mut mdy = 0;
        let mut mouse_report = false;
        for ev in events.poll_iter() {
            match ev {
                Event::Quit { .. } => e.quit = true,
                Event::KeyDown { keycode: Some(k), repeat, .. } => {
                    let key = map_key(k);
                    if key != 0 && !repeat {
                        e.post_event(InputEvent::KeyDown(key));
                    } else if key != 0 && repeat && e.ui.menu_active() {
                        e.post_event(InputEvent::KeyDown(key));
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    let key = map_key(k);
                    if key != 0 {
                        e.post_event(InputEvent::KeyUp(key));
                    }
                }
                Event::MouseMotion { xrel, yrel, .. } => {
                    mdx += xrel;
                    mdy += yrel;
                    mouse_report = true;
                }
                Event::MouseButtonDown { mouse_btn, .. } | Event::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn {
                        sdl2::mouse::MouseButton::Left => 1,
                        sdl2::mouse::MouseButton::Right => 2,
                        sdl2::mouse::MouseButton::Middle => 4,
                        _ => 0,
                    };
                    if matches!(ev, Event::MouseButtonDown { .. }) {
                        buttons |= bit;
                    } else {
                        buttons &= !bit;
                    }
                    mouse_report = true;
                }
                _ => {}
            }
        }
        if mouse_report {
            if e.view >= 2 && e.game.gamestate == crate::game::GameState::Level {
                e.post_event(InputEvent::MouseMotion { dx: mdx, dy: mdy });
                e.post_event(InputEvent::Mouse { buttons, dx: 0, dy: 0 });
            } else {
                e.post_event(InputEvent::Mouse { buttons, dx: mdx * 2, dy: -mdy * 2 });
            }
        }
        if e.timedemo {
            e.make_command();
            e.run_tics();
        } else {
            let now = (start.elapsed().as_millis() as i64) * 35 / 1000;
            if !e.ui.melting() {
                while last_step < now {
                    e.make_command();
                    last_step += 1;
                }
                e.run_tics();
            } else {
                last_step = now;
            }
            if first {
                first = false;
                continue;
            }
        }
        if e.quit {
            break;
        }
        let dt = last_frame.elapsed().as_secs_f64();
        last_frame = Instant::now();
        e.game.update_sounds(dt);
        // sync the mixer with the decided channels
        {
            let mut m = mixer.lock().unwrap();
            let n = e.game.sound.channels.len().min(16);
            m.voices.resize(n, None);
            for i in 0..n {
                let c = &e.game.sound.channels[i];
                if c.left.is_none() {
                    m.voices[i] = None;
                    continue;
                }
                let vol = c.volume.clamp(0, 127) as f32;
                let sep = c.sep.clamp(0, 254) as f32;
                let l = (254.0 - sep) * vol / 127.0 / 255.0;
                let r = sep * vol / 127.0 / 255.0;
                let same = m.voices[i].as_ref().map(|v| v.id == c.id).unwrap_or(false);
                if same {
                    let v = m.voices[i].as_mut().unwrap();
                    v.left = l;
                    v.right = r;
                } else {
                    let sfx = c.sfx;
                    if sound_cache[sfx].is_none() {
                        let mut s = sfx;
                        if SFX[s].link != 0 {
                            s = SFX[s].link;
                        }
                        let name = format!("DS{}", SFX[s].name.to_uppercase());
                        let data = e.game.wad.check_num(&name).and_then(|l| sound_samples(e.game.wad.lump(l)).map(|(r, d)| (r, Arc::new(d.to_vec()))));
                        sound_cache[sfx] = Some(data.unwrap_or((11025, Arc::new(Vec::new()))));
                    }
                    let (rate, data) = sound_cache[sfx].clone().unwrap();
                    let step_scale = 128.0 / (256.0 - c.pitch as f64).max(1.0) * 1.0;
                    let step_scale = if c.pitch == 128 { 1.0 } else { step_scale };
                    m.voices[i] = Some(Voice { id: c.id, data, rate, pos: 0.0, step_scale, left: l, right: r });
                }
            }
        }
        e.draw();
        let (w, h, rgb) = e.frame_rgb();
        if w == 640 && h == 400 {
            tex.update(None, &rgb, w * 3).map_err(|e| e.to_string())?;
        }
        canvas.clear();
        canvas.copy(&tex, None, None)?;
        canvas.present();
    }
    e.shutdown();
    Ok(())
}
