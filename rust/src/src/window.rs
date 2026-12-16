//! SDL2 window: keyboard play and demo viewing (spec ch01 §2.5/2.6 for ticcmd building).
use crate::game::*;
use crate::render::Renderer;
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use sdl2::pixels::PixelFormatEnum;

const FORWARDMOVE: [i32; 2] = [0x19, 0x32];
const SIDEMOVE: [i32; 2] = [0x18, 0x28];
const ANGLETURN: [i32; 3] = [640, 1280, 320];
const SLOWTURNTICS: i32 = 6;

#[derive(Default)]
struct Keys {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    strafe: bool,
    speed: bool,
    strafeleft: bool,
    straferight: bool,
    fire: bool,
    use_: bool,
    weapon: [bool; 8],
    turnheld: i32,
    sendpause: bool,
}

impl Keys {
    fn set(&mut self, k: Keycode, down: bool) {
        match k {
            Keycode::Up | Keycode::W => self.up = down,
            Keycode::Down | Keycode::S => self.down = down,
            Keycode::Left => self.left = down,
            Keycode::Right => self.right = down,
            Keycode::RAlt | Keycode::LAlt => self.strafe = down,
            Keycode::RShift | Keycode::LShift => self.speed = down,
            Keycode::Comma | Keycode::A => self.strafeleft = down,
            Keycode::Period | Keycode::D => self.straferight = down,
            Keycode::RCtrl | Keycode::LCtrl | Keycode::F => self.fire = down,
            Keycode::Space | Keycode::E => self.use_ = down,
            Keycode::Num1 => self.weapon[0] = down,
            Keycode::Num2 => self.weapon[1] = down,
            Keycode::Num3 => self.weapon[2] = down,
            Keycode::Num4 => self.weapon[3] = down,
            Keycode::Num5 => self.weapon[4] = down,
            Keycode::Num6 => self.weapon[5] = down,
            Keycode::Num7 => self.weapon[6] = down,
            Keycode::Num8 => self.weapon[7] = down,
            Keycode::Pause | Keycode::P => {
                if down {
                    self.sendpause = true
                }
            }
            _ => {}
        }
    }

    /// G_BuildTiccmd, keyboard subset.
    fn build(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let speed = self.speed as usize;
        let mut forward = 0;
        let mut side = 0;
        if self.left || self.right {
            self.turnheld += 1;
        } else {
            self.turnheld = 0;
        }
        let tspeed = if self.turnheld < SLOWTURNTICS { 2 } else { speed };
        let mut angleturn: i32 = 0;
        if self.strafe {
            if self.right {
                side += SIDEMOVE[speed];
            }
            if self.left {
                side -= SIDEMOVE[speed];
            }
        } else {
            if self.right {
                angleturn -= ANGLETURN[tspeed];
            }
            if self.left {
                angleturn += ANGLETURN[tspeed];
            }
        }
        if self.up {
            forward += FORWARDMOVE[speed];
        }
        if self.down {
            forward -= FORWARDMOVE[speed];
        }
        if self.straferight {
            side += SIDEMOVE[speed];
        }
        if self.strafeleft {
            side -= SIDEMOVE[speed];
        }
        if self.fire {
            cmd.buttons |= BT_ATTACK as u8;
        }
        if self.use_ {
            cmd.buttons |= BT_USE as u8;
        }
        for i in 0..8 {
            if self.weapon[i] {
                cmd.buttons |= (BT_CHANGE as u8) | ((i as u8) << 3);
                break;
            }
        }
        let maxplmove = FORWARDMOVE[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = angleturn as i16;
        if self.sendpause {
            self.sendpause = false;
            cmd.buttons = (BT_SPECIAL | BTS_PAUSE) as u8;
        }
        cmd
    }
}

pub fn run(g: &mut Game, r: &mut Renderer, demo: bool) -> Result<(), String> {
    let sdl = sdl2::init()?;
    let video = sdl.video()?;
    let window = video
        .window("doom-rs", 960, 720)
        .position_centered()
        .resizable()
        .build()
        .map_err(|e| e.to_string())?;
    let mut canvas = window.into_canvas().present_vsync().build().map_err(|e| e.to_string())?;
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(PixelFormatEnum::RGB24, 320, 200).map_err(|e| e.to_string())?;
    let mut pump = sdl.event_pump()?;
    // audio is optional: run silently if no device is available
    let audio = sdl.audio().ok().and_then(|a| {
        let spec = sdl2::audio::AudioSpecDesired { freq: Some(crate::sound::SAMPLERATE as i32), channels: Some(2), samples: Some(512) };
        let q: sdl2::audio::AudioQueue<i16> = a.open_queue(None, &spec).ok()?;
        q.resume();
        Some(q)
    });
    let timer = sdl.timer()?;
    let start = timer.ticks() as u64;
    let mut keys = Keys::default();
    let mut tics_run: u64 = 0;
    'outer: loop {
        for ev in pump.poll_iter() {
            match ev {
                Event::Quit { .. } => break 'outer,
                Event::KeyDown { keycode: Some(Keycode::Escape), .. } => break 'outer,
                Event::KeyDown { keycode: Some(k), repeat: false, .. } => keys.set(k, true),
                Event::KeyUp { keycode: Some(k), .. } => keys.set(k, false),
                _ => {}
            }
        }
        let now = (timer.ticks() as u64 - start) * 35 / 1000;
        let mut ran = 0;
        while tics_run < now && ran < 5 {
            if !demo {
                let cmd = keys.build();
                g.netcmds[g.consoleplayer] = cmd;
            }
            g.g_ticker();
            if g.quit {
                break 'outer;
            }
            g.gametic += 1;
            tics_run += 1;
            g.s_update_sounds();
            if let Some(q) = audio.as_ref() {
                let mut buf = Vec::with_capacity(crate::sound::SAMPLES_PER_TIC * 2);
                g.s_mix(crate::sound::SAMPLES_PER_TIC, Some(&mut buf));
                if q.size() < 11025 {
                    let _ = q.queue_audio(&buf);
                }
            } else {
                g.s_mix(crate::sound::SAMPLES_PER_TIC, None);
            }
            ran += 1;
        }
        if tics_run < now {
            tics_run = now; // drop backlog
        }
        if ran > 0 {
            r.display(g);
            let rgb = r.frame_rgb();
            tex.update(None, &rgb, 320 * 3).map_err(|e| e.to_string())?;
            canvas.clear();
            canvas.copy(&tex, None, None)?;
            canvas.present();
        } else {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    Ok(())
}
