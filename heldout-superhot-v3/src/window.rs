//! SDL2 window, keyboard, mouse and sound output.
use crate::display::Display;
use crate::game::Game;
use crate::input::{Event as Ev, *};
use crate::opts::Opts;
use crate::types::GState;
use sdl2::audio::{AudioQueue, AudioSpecDesired};
use sdl2::event::{Event, WindowEvent};
use sdl2::keyboard::Keycode as K;
use sdl2::mouse::MouseButton;
use sdl2::pixels::PixelFormatEnum;
use std::time::{Duration, Instant};

const FRAMES: usize = 315;

fn keycode(k: K) -> Option<u8> {
    Some(match k {
        K::Right => KEY_RIGHT,
        K::Left => KEY_LEFT,
        K::Up => KEY_UP,
        K::Down => KEY_DOWN,
        K::Escape => KEY_ESCAPE,
        K::Return | K::KpEnter => KEY_ENTER,
        K::Tab => KEY_TAB,
        K::Backspace => KEY_BACKSPACE,
        K::Pause => KEY_PAUSE,
        K::LShift | K::RShift => KEY_RSHIFT,
        K::LCtrl | K::RCtrl => KEY_RCTRL,
        K::LAlt | K::RAlt => KEY_RALT,
        K::KpMinus => b'-',
        K::KpPlus | K::KpEquals | K::Plus => b'=',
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
        _ => return u8::try_from(k.into_i32()).ok().filter(|c| (32..127).contains(c)),
    })
}

struct Screen<'a> {
    canvas: sdl2::render::WindowCanvas,
    texture: sdl2::render::Texture<'a>,
}

impl Screen<'_> {
    fn show(&mut self, g: &Game, pixels: &[u8]) -> Result<(), String> {
        let pal = g.rgb_palette(g.v.gamma);
        self.texture.with_lock(None, |b: &mut [u8], pitch: usize| {
            for (y, row) in pixels.chunks_exact(320).enumerate() {
                for (x, &c) in row.iter().enumerate() {
                    let c = c as usize * 3;
                    b[y * pitch + x * 3..][..3].copy_from_slice(&pal[c..c + 3]);
                }
            }
        })?;
        self.canvas.clear();
        self.canvas.copy(&self.texture, None, None)?;
        self.canvas.present();
        Ok(())
    }
}

pub fn run(g: &mut Game, o: &Opts) -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let (w, h) = (320 * o.scale, 240 * o.scale);
    let window =
        video.window("doom-rs", w, h).position_centered().resizable().build().map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().build().map_err(|e| e.to_string())?;
    // 320x200 shown with the original's 4:3 aspect
    canvas.set_logical_size(w, h).map_err(|e| e.to_string())?;
    let creator = canvas.texture_creator();
    let texture = creator
        .create_texture_streaming(PixelFormatEnum::RGB24, 320, 200)
        .map_err(|e| e.to_string())?;
    let mut screen = Screen { canvas, texture };
    // without a sound device the game runs silently
    let audio: Option<AudioQueue<i16>> = sdl
        .audio()
        .and_then(|a| a.open_queue(None, &AudioSpecDesired { freq: Some(11025), channels: Some(2), samples: Some(512) }))
        .map_err(|e| eprintln!("no sound: {e}"))
        .ok();
    if let Some(a) = &audio {
        a.resume();
    }
    let mut events = sdl.event_pump()?;
    let mut display = Display::new(g);
    g.snd.enabled = true;
    let tic = Duration::from_secs(1) / 35;
    let mut next = Instant::now();
    let mut buttons = 0u8;
    loop {
        let (mut mx, mut my) = (0, 0);
        let mut mouse = false;
        for e in events.poll_iter() {
            match e {
                Event::Quit { .. } => return Ok(()),
                Event::KeyDown { keycode: Some(k), repeat: false, .. } => {
                    if let Some(c) = keycode(k) {
                        g.d_event(Ev::Down(c));
                    }
                }
                Event::KeyUp { keycode: Some(k), .. } => {
                    if let Some(c) = keycode(k) {
                        g.d_event(Ev::Up(c));
                    }
                }
                Event::MouseMotion { xrel, yrel, .. } => {
                    mx += xrel;
                    my -= yrel;
                    mouse = true;
                }
                Event::MouseButtonDown { mouse_btn, .. } | Event::MouseButtonUp { mouse_btn, .. } => {
                    let down = matches!(e, Event::MouseButtonDown { .. });
                    let bit = match mouse_btn {
                        MouseButton::Left => 1,
                        MouseButton::Right => 2,
                        MouseButton::Middle => 4,
                        _ => 0,
                    };
                    buttons = if down { buttons | bit } else { buttons & !bit };
                    mouse = true;
                }
                Event::Window { win_event: WindowEvent::FocusLost, .. } => {
                    g.input.clear();
                    buttons = 0;
                }
                _ => {}
            }
        }
        if mouse {
            g.d_event(Ev::Mouse(buttons, mx * 4, my * 4));
        }
        let play = g.usergame && g.gamestate == GState::Level && !g.menu.active && !g.paused;
        sdl.mouse().set_relative_mouse_mode(play);

        g.input.cmd = g.input.build(g.savegameslot);
        g.tic();
        if g.quit {
            return Ok(());
        }
        g.gametic += 1;
        g.s_update_sounds();
        let wipe = display.display(g);
        let sound = g.snd.mix(FRAMES);
        if let Some(a) = &audio {
            let tic_bytes = (FRAMES * 4) as u32;
            if a.size() == 0 {
                a.queue_audio(&vec![0; FRAMES * 4])?;
            }
            if a.size() < 8 * tic_bytes {
                a.queue_audio(&sound)?;
            }
        }
        if let Some(mut w) = wipe {
            let mut buf = vec![0; 320 * 200];
            while !w.step(&mut buf) {
                screen.show(g, &buf)?;
                std::thread::sleep(tic);
            }
            next = Instant::now();
        }
        screen.show(g, &g.v.screen)?;
        if g.menu.quitting {
            if let Some(a) = &audio {
                a.queue_audio(&g.snd.mix(11025 * 3 / 2))?;
            }
            std::thread::sleep(Duration::from_millis(1500));
            return Ok(());
        }
        next += tic;
        let now = Instant::now();
        if next > now {
            std::thread::sleep(next - now);
        } else if now - next > tic * 5 {
            next = now;
        }
    }
}
