// Window, input, audio output and the real-time loop (chapter 01 §3.5), palette (VARIANT §1, chapter 09 §1.3).
use crate::game::Game;
use crate::input::*;
use crate::sound::Mixer;
use crate::tables::GAMMATABLE;
use sdl2::audio::{AudioCallback, AudioSpecDesired};
use sdl2::event::Event as SdlEvent;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;
use std::sync::{Arc, Mutex};

/// VARIANT §1: one color of PLAYPAL converted to noir
pub fn noir(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let (r, g, b) = (r as i32, g as i32, b as i32);
    if r >= 80 && r >= 2 * g && r >= 2 * b {
        return (r as u8, (g / 4) as u8, (b / 4) as u8);
    }
    let y = (77 * r + 150 * g + 29 * b) / 256;
    let grey = if y < 128 { y * y / 128 } else { 255 - (255 - y) * (255 - y) / 128 };
    let grey = grey as u8;
    (grey, grey, grey)
}

/// the colors shown for palette `idx` at gamma level `gamma` (noir conversion, gamma curve, lowest two bits cleared)
pub fn display_palette(playpal: &[u8], idx: usize, gamma: usize) -> [u8; 768] {
    let mut out = [0u8; 768];
    let base = idx.min(13) * 768;
    for i in 0..256 {
        let o = base + i * 3;
        let (r, g, b) = if o + 2 < playpal.len() { (playpal[o], playpal[o + 1], playpal[o + 2]) } else { (0, 0, 0) };
        let (r, g, b) = noir(r, g, b);
        let gt = &GAMMATABLE[gamma.min(4)];
        out[i * 3] = gt[r as usize] as u8 & !3;
        out[i * 3 + 1] = gt[g as usize] as u8 & !3;
        out[i * 3 + 2] = gt[b as usize] as u8 & !3;
    }
    out
}

/// writes the screen as a 24-bit BMP with the converted colors
pub fn write_bmp(path: &str, screen: &[u8], pal: &[u8; 768]) -> std::io::Result<()> {
    let (w, h) = (320usize, 200usize);
    let row = w * 3;
    let size = 54 + row * h;
    let mut b = Vec::with_capacity(size);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&(size as u32).to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&(w as i32).to_le_bytes());
    b.extend_from_slice(&(h as i32).to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    b.extend_from_slice(&[0u8; 24]);
    for y in (0..h).rev() {
        for x in 0..w {
            let c = screen[y * w + x] as usize;
            b.push(pal[c * 3 + 2]);
            b.push(pal[c * 3 + 1]);
            b.push(pal[c * 3]);
        }
    }
    std::fs::write(path, b)
}

impl Game {
    pub fn save_screenshot(&mut self) {
        let pal = display_palette(&self.gfx.playpal, self.palette_index, self.usegamma);
        for i in 0..1000 {
            let name = format!("UMBRA{:03}.bmp", i);
            if !std::path::Path::new(&name).exists() {
                let _ = write_bmp(&name, &self.screen, &pal);
                return;
            }
        }
    }

    /// devparm dots (chapter 09 §1.3)
    pub fn devparm_dots(&mut self, tics: i32) {
        if !self.devparm {
            return;
        }
        let n = tics.clamp(0, 20);
        for i in 0..20 {
            self.screen[199 * 320 + (i * 4) as usize] = if i < n { 255 } else { 0 };
        }
    }
}

struct AudioOut {
    mixer: Arc<Mutex<Mixer>>,
}
impl AudioCallback for AudioOut {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        for s in out.iter_mut() {
            *s = 0;
        }
        if let Ok(mut m) = self.mixer.lock() {
            m.mix(out);
        }
    }
}

fn map_key(k: Keycode) -> i32 {
    match k {
        Keycode::RIGHT => KEY_RIGHTARROW,
        Keycode::LEFT => KEY_LEFTARROW,
        Keycode::UP => KEY_UPARROW,
        Keycode::DOWN => KEY_DOWNARROW,
        Keycode::ESCAPE => KEY_ESCAPE,
        Keycode::RETURN | Keycode::KP_ENTER => KEY_ENTER,
        Keycode::TAB => KEY_TAB,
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
        Keycode::BACKSPACE | Keycode::DELETE => KEY_BACKSPACE,
        Keycode::PAUSE => KEY_PAUSE,
        Keycode::EQUALS | Keycode::KP_PLUS => KEY_EQUALS,
        Keycode::MINUS | Keycode::KP_MINUS => KEY_MINUS,
        Keycode::LSHIFT | Keycode::RSHIFT => KEY_RSHIFT,
        Keycode::LCTRL | Keycode::RCTRL => KEY_RCTRL,
        Keycode::LALT | Keycode::RALT | Keycode::LGUI | Keycode::RGUI => KEY_RALT,
        Keycode::CAPSLOCK => KEY_CAPSLOCK,
        Keycode::SCROLLLOCK => KEY_SCRLCK,
        Keycode::HOME => KEY_HOME,
        Keycode::END => KEY_END,
        Keycode::PAGEUP => KEY_PGUP,
        Keycode::PAGEDOWN => KEY_PGDN,
        Keycode::INSERT => KEY_INS,
        Keycode::PRINTSCREEN => KEY_PRTSCR,
        _ => {
            let v = k.into_i32();
            if (32..127).contains(&v) {
                (v as u8).to_ascii_lowercase() as i32
            } else {
                0
            }
        }
    }
}

pub struct Platform {
    _sdl: sdl2::Sdl,
    canvas: sdl2::render::Canvas<sdl2::video::Window>,
    pump: sdl2::EventPump,
    _audio: Option<sdl2::audio::AudioDevice<AudioOut>>,
    mouse: sdl2::mouse::MouseUtil,
    mousebuttons: i32,
    mousedx: i32,
    mousedy: i32,
    grabbed: bool,
    rgb: Vec<u8>,
}

impl Platform {
    pub fn new(g: &mut Game, nosound: bool) -> Result<Platform, String> {
        let sdl = sdl2::init()?;
        let video = sdl.video()?;
        let window = video
            .window(&format!("{} — noir", crate::ENGINE_NAME), 960, 720)
            .position_centered()
            .resizable()
            .build()
            .map_err(|e| e.to_string())?;
        let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;
        canvas.set_logical_size(320, 240).map_err(|e| e.to_string())?;
        let pump = sdl.event_pump()?;
        let mut audio = None;
        if !nosound {
            if let Ok(a) = sdl.audio() {
                let desired = AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(1024) };
                let mixer = Arc::new(Mutex::new(Mixer::default()));
                if let Ok(dev) = a.open_playback(None, &desired, |spec| {
                    mixer.lock().unwrap().rate = spec.freq as u32;
                    AudioOut { mixer: mixer.clone() }
                }) {
                    {
                        let mut m = mixer.lock().unwrap();
                        m.voices = vec![None; g.snd.numchannels.min(16)];
                        m.music_volume = g.snd.music_volume * 8;
                    }
                    dev.resume();
                    g.snd.mixer = Some(mixer);
                    audio = Some(dev);
                }
            }
        }
        let mouse = sdl.mouse();
        Ok(Platform { _sdl: sdl, canvas, pump, _audio: audio, mouse, mousebuttons: 0, mousedx: 0, mousedy: 0, grabbed: false, rgb: vec![0; 320 * 200 * 3] })
    }

    fn set_grab(&mut self, on: bool) {
        if on != self.grabbed {
            self.mouse.set_relative_mouse_mode(on);
            self.grabbed = on;
        }
    }

    /// reads SDL events and hands them to the game (§2.1, §2.2)
    pub fn start_tic(&mut self, g: &mut Game) {
        let want_grab = g.gamestate == crate::defs::GameState::Level && !g.menuactive && !g.demoplayback && g.input.b.use_mouse;
        self.set_grab(want_grab);
        let events: Vec<SdlEvent> = self.pump.poll_iter().collect();
        for e in events {
            match e {
                SdlEvent::Quit { .. } => {
                    g.m_quit_request();
                }
                SdlEvent::KeyDown { keycode: Some(k), repeat: false, .. } => {
                    let key = map_key(k);
                    if key != 0 {
                        if key == KEY_PRTSCR {
                            g.gameaction = crate::defs::GameAction::Screenshot;
                        }
                        g.responder(&Event::key(true, key));
                    }
                }
                SdlEvent::KeyDown { keycode: Some(k), repeat: true, .. } => {
                    let key = map_key(k);
                    if key != 0 && g.menuactive {
                        g.responder(&Event::key(true, key));
                    }
                }
                SdlEvent::KeyUp { keycode: Some(k), .. } => {
                    let key = map_key(k);
                    if key != 0 {
                        g.responder(&Event::key(false, key));
                    }
                }
                SdlEvent::MouseMotion { xrel, yrel, .. } => {
                    if self.grabbed {
                        self.mousedx += xrel;
                        self.mousedy += yrel;
                    }
                }
                SdlEvent::MouseButtonDown { mouse_btn, .. } | SdlEvent::MouseButtonUp { mouse_btn, .. } => {
                    let bit = match mouse_btn {
                        sdl2::mouse::MouseButton::Left => 1,
                        sdl2::mouse::MouseButton::Right => 2,
                        sdl2::mouse::MouseButton::Middle => 4,
                        sdl2::mouse::MouseButton::X1 => 8,
                        sdl2::mouse::MouseButton::X2 => 16,
                        _ => 0,
                    };
                    let down = matches!(e, SdlEvent::MouseButtonDown { .. });
                    if down {
                        self.mousebuttons |= bit;
                    } else {
                        self.mousebuttons &= !bit;
                    }
                    let ev = Event { kind: EvType::Mouse, data1: self.mousebuttons, data2: 0, data3: 0, data4: 0 };
                    if self.grabbed || g.gamestate != crate::defs::GameState::Level || g.menuactive {
                        g.responder(&ev);
                    }
                }
                _ => {}
            }
        }
        if self.mousedx != 0 || self.mousedy != 0 {
            let ev = Event { kind: EvType::Mouse, data1: self.mousebuttons, data2: self.mousedx, data3: -self.mousedy, data4: 0 };
            self.mousedx = 0;
            self.mousedy = 0;
            g.responder(&ev);
        }
    }

    pub fn finish_update(&mut self, g: &Game) {
        let pal = display_palette(&g.gfx.playpal, g.palette_index, g.usegamma);
        for i in 0..320 * 200 {
            let c = g.screen[i] as usize * 3;
            self.rgb[i * 3] = pal[c];
            self.rgb[i * 3 + 1] = pal[c + 1];
            self.rgb[i * 3 + 2] = pal[c + 2];
        }
        let tc = self.canvas.texture_creator();
        let tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, 320, 200);
        if let Ok(mut tex) = tex {
            let _ = tex.update(None, &self.rgb, 320 * 3);
            self.canvas.clear();
            let _ = self.canvas.copy(&tex, None, Some(sdl2::rect::Rect::new(0, 0, 320, 240)));
            self.canvas.present();
            drop(tex);
        }
    }
}

/// draws one picture, with a melt if needed; returns false if the program should end
fn display(g: &mut Game, p: &mut Platform, lastframe: &mut i32) {
    if g.nodrawers {
        return;
    }
    let wipe = g.d_display();
    let now = g.i_get_time();
    g.devparm_dots(now - *lastframe);
    *lastframe = now;
    if g.screenshot_requested {
        g.screenshot_requested = false;
        g.save_screenshot();
    }
    if !wipe {
        p.finish_update(g);
        return;
    }
    // melt: no tics, no commands (§3.5)
    let mut wipestart = g.i_get_time() - 1;
    loop {
        let mut nowtime;
        let mut tics;
        loop {
            nowtime = g.i_get_time();
            tics = nowtime - wipestart;
            if tics > 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        wipestart = nowtime;
        let done = g.wipe_do(tics);
        g.m_drawer();
        p.finish_update(g);
        p.pump.pump_events();
        if done {
            break;
        }
    }
}

/// the real-time loop (§3.5), or one tic per picture with -timedemo (§3.6)
pub fn run(g: &mut Game, p: &mut Platform) {
    let mut cmds: std::collections::VecDeque<crate::defs::TicCmd> = std::collections::VecDeque::new();
    let mut lasttime = g.i_get_time();
    let mut lastframe = lasttime;
    let singletics = g.timingdemo;
    let mut first = true;
    loop {
        if singletics {
            p.start_tic(g);
            g.m_ticker();
            let ch = g.hu_chat_char();
            let cmd = g.build_local_cmd(ch);
            g.run_tic(cmd);
            if g.quit_now {
                return;
            }
            g.s_update_sounds();
            display(g, p, &mut lastframe);
            continue;
        }
        // new time steps
        let now = g.i_get_time();
        let newtics = now - lasttime;
        lasttime = now;
        for _ in 0..newtics {
            p.start_tic(g);
            g.m_ticker();
            if cmds.len() > 2 {
                break;
            }
            let ch = g.hu_chat_char();
            let c = g.build_local_cmd(ch);
            cmds.push_back(c);
        }
        if g.quit_now {
            return;
        }
        if cmds.is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(1));
            continue;
        }
        while let Some(c) = cmds.pop_front() {
            for _ in 0..g.ticdup.max(1) {
                g.run_tic(c);
                if g.quit_now {
                    return;
                }
            }
        }
        g.s_update_sounds();
        if first {
            // nothing is drawn after the first group of tics
            first = false;
            continue;
        }
        display(g, p, &mut lastframe);
    }
}

impl Game {
    /// next waiting chat letter (chapter 10 §2.4)
    pub fn hu_chat_char(&mut self) -> u8 {
        self.hu_dequeue_chat_char()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn noir_rules() {
        // red survives
        assert_eq!(noir(200, 50, 20), (200, 12, 5));
        assert_eq!(noir(80, 40, 40), (80, 10, 10));
        // not red enough: grey with contrast curve
        let (r, g, b) = noir(79, 0, 0);
        let y = 77 * 79 / 256;
        assert_eq!((r, g, b), ((y * y / 128) as u8, (y * y / 128) as u8, (y * y / 128) as u8));
        let (r, _, _) = noir(255, 255, 255);
        assert_eq!(r, 255 - (255 - 255) * (255 - 255) / 128);
        let (r, _, _) = noir(200, 200, 200);
        let y = (77 * 200 + 150 * 200 + 29 * 200) / 256;
        assert_eq!(r as i32, 255 - (255 - y) * (255 - y) / 128);
        // conversion before gamma, then the lowest two bits are cleared
        let mut pal = vec![0u8; 768 * 14];
        pal[3] = 200;
        pal[4] = 50;
        pal[5] = 20;
        let d = display_palette(&pal, 0, 0);
        assert_eq!(d[3], GAMMATABLE[0][200] as u8 & !3);
        assert_eq!(d[4], GAMMATABLE[0][12] as u8 & !3);
    }
    #[test]
    fn light_steps() {
        use crate::render::light_step;
        assert_eq!(light_step(255, 0), 13);
        assert_eq!(light_step(255, 2), 15);
        assert_eq!(light_step(16, 0), -1); // limited to 0 later
        assert_eq!(light_step(0, 1), -1);
    }
}
