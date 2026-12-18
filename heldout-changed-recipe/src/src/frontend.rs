// The program's main loop: input, tics, pictures, sound device (SDL2), or headless.
use crate::game::*;
use crate::menu::Menu;
use crate::ui::Ui;
use std::sync::{Arc, Mutex};

pub const KEY_RIGHTARROW: i32 = 0xae;
pub const KEY_LEFTARROW: i32 = 0xac;
pub const KEY_UPARROW: i32 = 0xad;
pub const KEY_DOWNARROW: i32 = 0xaf;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_ENTER: i32 = 13;
pub const KEY_TAB: i32 = 9;
pub const KEY_BACKSPACE: i32 = 0x7f;
pub const KEY_PAUSE: i32 = 0xff;
pub const KEY_RSHIFT: i32 = 0x80 + 0x36;
pub const KEY_RCTRL: i32 = 0x80 + 0x1d;
pub const KEY_RALT: i32 = 0x80 + 0x38;
pub const KEY_F1: i32 = 0x80 + 0x3b;
pub const KEY_F11: i32 = 0x80 + 0x57;
pub const KEY_F12: i32 = 0x80 + 0x58;

pub fn key_f(n: i32) -> i32 {
    match n {
        1..=10 => KEY_F1 + n - 1,
        11 => KEY_F11,
        _ => KEY_F12,
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Ev {
    KeyDown(i32),
    KeyUp(i32),
}

pub struct Input {
    pub down: [bool; 256],
    pub turnheld: i32,
    pub carry: i16,
}

impl Input {
    pub fn new() -> Input { Input { down: [false; 256], turnheld: 0, carry: 0 } }
}

const FORWARDMOVE: [i32; 2] = [0x19, 0x32];
const SIDEMOVE: [i32; 2] = [0x18, 0x28];
const ANGLETURN: [i32; 3] = [640, 1280, 320];

/// G_BuildTiccmd for the keyboard (chapter 01 §2.5).
pub fn build_ticcmd(g: &mut Game, inp: &mut Input) -> TicCmd {
    let mut cmd = TicCmd::default();
    let k = |c: i32| inp.down[(c & 255) as usize];
    let strafe = k(KEY_RALT);
    let speed = k(KEY_RSHIFT) as usize;
    let mut forward = 0;
    let mut side = 0;
    if k(KEY_RIGHTARROW) || k(KEY_LEFTARROW) {
        inp.turnheld += 1;
    } else {
        inp.turnheld = 0;
    }
    let tspeed = if inp.turnheld < 6 { 2 } else { speed };
    let mut turn: i32 = 0;
    if strafe {
        if k(KEY_RIGHTARROW) {
            side += SIDEMOVE[speed];
        }
        if k(KEY_LEFTARROW) {
            side -= SIDEMOVE[speed];
        }
    } else {
        if k(KEY_RIGHTARROW) {
            turn -= ANGLETURN[tspeed];
        }
        if k(KEY_LEFTARROW) {
            turn += ANGLETURN[tspeed];
        }
    }
    if k(KEY_UPARROW) {
        forward += FORWARDMOVE[speed];
    }
    if k(KEY_DOWNARROW) {
        forward -= FORWARDMOVE[speed];
    }
    if k('.' as i32) {
        side += SIDEMOVE[speed];
    }
    if k(',' as i32) {
        side -= SIDEMOVE[speed];
    }
    if k(KEY_RCTRL) {
        cmd.buttons |= BT_ATTACK;
    }
    if k(' ' as i32) {
        cmd.buttons |= BT_USE;
    }
    for i in 0..8 {
        if k('1' as i32 + i) {
            cmd.buttons |= BT_CHANGE;
            cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
            break;
        }
    }
    forward = forward.clamp(-FORWARDMOVE[1], FORWARDMOVE[1]);
    side = side.clamp(-FORWARDMOVE[1], FORWARDMOVE[1]);
    cmd.forwardmove = forward as i8;
    cmd.sidemove = side as i8;
    cmd.angleturn = turn as i16;
    if g.sendpause {
        g.sendpause = false;
        cmd.buttons = BT_SPECIAL | BTS_PAUSE;
    }
    if g.sendsave {
        g.sendsave = false;
        cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((g.savegameslot as u8) << BTS_SAVESHIFT);
    }
    if g.demorecording {
        let desired = cmd.angleturn.wrapping_add(inp.carry);
        let rounded = ((desired as i32 + 128) & 0xff00) as i16;
        inp.carry = desired.wrapping_sub(rounded);
        cmd.angleturn = rounded;
    }
    cmd
}

/// Who gets an input report (chapter 01 §2.2).
fn responder(g: &mut Game, ui: &mut Ui, menu: &mut Menu, inp: &mut Input, ev: Ev) {
    if menu.responder(g, ui, ev) {
        return;
    }
    if let Ev::KeyDown(KEY_F12) = ev {
        if g.gamestate == GameState::Level && (g.deathmatch == 0 || g.singledemo) {
            loop {
                g.displayplayer = (g.displayplayer + 1) % 4;
                if g.playeringame[g.displayplayer] || g.displayplayer == g.consoleplayer {
                    break;
                }
            }
            return;
        }
    }
    if g.gameaction == GameAction::Nothing && !g.singledemo && (g.demoplayback || g.gamestate == GameState::DemoScreen) {
        if let Ev::KeyDown(_) = ev {
            menu.start_control_panel(g);
        }
        return;
    }
    if g.gamestate == GameState::Level {
        // chapter 10 §2.3: Enter shows the last message again (HU_Responder)
        if let Ev::KeyDown(KEY_ENTER) = ev {
            if !g.hu.chat_on {
                g.hu.message_on = true;
                g.hu.message_counter = 140;
                return;
            }
        }
        if let Ev::KeyDown(c) = ev {
            crate::cheat::cheat_key(g, c);
        }
        if crate::automap::responder(g, ui, ev) {
            return;
        }
    }
    if g.gamestate == GameState::Finale {
        if let Ev::KeyDown(_) = ev {
            if g.fin.stage == 2 && g.cast_responder() {
                return;
            }
        }
    }
    match ev {
        Ev::KeyDown(KEY_PAUSE) => g.sendpause = true,
        Ev::KeyDown(c) => inp.down[(c & 255) as usize] = true,
        Ev::KeyUp(c) => inp.down[(c & 255) as usize] = false,
    }
}

struct AudioCb(Arc<Mutex<crate::sound::Mixer>>);
impl sdl2::audio::AudioCallback for AudioCb {
    type Channel = i16;
    fn callback(&mut self, out: &mut [i16]) {
        if let Ok(mut m) = self.0.lock() {
            m.mix(out);
        } else {
            out.fill(0);
        }
    }
}

fn map_key(k: sdl2::keyboard::Keycode) -> Option<i32> {
    use sdl2::keyboard::Keycode as K;
    Some(match k {
        K::Right => KEY_RIGHTARROW,
        K::Left => KEY_LEFTARROW,
        K::Up => KEY_UPARROW,
        K::Down => KEY_DOWNARROW,
        K::Escape => KEY_ESCAPE,
        K::Return | K::KpEnter => KEY_ENTER,
        K::Tab => KEY_TAB,
        K::Backspace | K::Delete => KEY_BACKSPACE,
        K::Pause => KEY_PAUSE,
        K::LShift | K::RShift => KEY_RSHIFT,
        K::LCtrl | K::RCtrl => KEY_RCTRL,
        K::LAlt | K::RAlt => KEY_RALT,
        K::F1 => key_f(1),
        K::F2 => key_f(2),
        K::F3 => key_f(3),
        K::F4 => key_f(4),
        K::F5 => key_f(5),
        K::F6 => key_f(6),
        K::F7 => key_f(7),
        K::F8 => key_f(8),
        K::F9 => key_f(9),
        K::F10 => key_f(10),
        K::F11 => key_f(11),
        K::F12 => key_f(12),
        K::KpPlus => '=' as i32,
        K::KpMinus => '-' as i32,
        other => {
            let c = other.into_i32();
            if (32..127).contains(&c) {
                (c as u8).to_ascii_lowercase() as i32
            } else {
                return None;
            }
        }
    })
}

fn get_time(start: std::time::Instant) -> i64 { (start.elapsed().as_micros() as i64) * 35 / 1_000_000 }

fn debug_line(g: &Game) {
    let p = &g.players[0];
    let (x, y, a) = p.mo.map(|m| (g.mobjs[m].x >> 16, g.mobjs[m].y >> 16, g.mobjs[m].angle >> 24)).unwrap_or((0, 0, 0));
    eprintln!("tic {} lt {} mobjs {} p0 {:?} hp {} pos {},{} ang {} cmd {:?} w {} ammo {:?}", g.gametic, g.leveltime, g.mobjs.len(), p.playerstate, p.health, x, y, a, p.cmd, p.readyweapon, p.ammo);
}

pub fn write_ppm(ui: &Ui, g: &Game, path: &str) {
    let mut rgb = vec![0u8; 320 * 200 * 3];
    ui.rgb(g, &mut rgb);
    let mut out = format!("P6\n320 200\n255\n").into_bytes();
    out.extend_from_slice(&rgb);
    let _ = std::fs::write(path, out);
}

/// Runs the game. `window`: open an SDL window (otherwise pictures are only drawn in memory, or not at all with -nodraw).
pub fn run(mut g: Game, window: bool) -> ! {
    let shots: Vec<i32> = std::env::var("IH_SHOTS").ok().map(|s| s.split(',').filter_map(|t| t.trim().parse().ok()).collect()).unwrap_or_default();
    let shotdir = std::env::var("IH_SHOTDIR").unwrap_or_else(|_| ".".into());
    // scripted key reports for testing: IH_KEYS="tic:d:code,tic:u:code,..."
    let scripted: Vec<(i32, bool, i32)> = std::env::var("IH_KEYS")
        .ok()
        .map(|s| {
            s.split(',')
                .filter_map(|t| {
                    let p: Vec<&str> = t.split(':').collect();
                    if p.len() != 3 {
                        return None;
                    }
                    Some((p[0].parse().ok()?, p[1] == "d", p[2].parse().ok()?))
                })
                .collect()
        })
        .unwrap_or_default();
    let exit_at: Vec<i32> = std::env::var("IH_EXIT_AT").ok().map(|s| s.split(',').filter_map(|t| t.trim().parse().ok()).collect()).unwrap_or_default();
    let draw = !g.nodraw;
    let mut ui = if draw { Some(Ui::new(&g)) } else { None };
    let mut menu = Menu::new(&g);
    let mut inp = Input::new();
    let start = std::time::Instant::now();

    // SDL
    let mut sdl_parts = None;
    let mut _audio = None;
    if window {
        sdl2::hint::set("SDL_NO_SIGNAL_HANDLERS", "1");
        match sdl2::init() {
            Ok(sdl) => {
                if let Ok(audio) = sdl.audio() {
                    let spec = sdl2::audio::AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
                    let mixer = Arc::new(Mutex::new(crate::sound::Mixer { voices: (0..8).map(|_| None).collect(), out_rate: 44100, music: None }));
                    let m2 = mixer.clone();
                    if let Ok(dev) = audio.open_playback(None, &spec, move |s| {
                        if let Ok(mut m) = m2.lock() {
                            m.out_rate = s.freq as u32;
                        }
                        AudioCb(m2.clone())
                    }) {
                        dev.resume();
                        g.snd.mixer = Some(mixer);
                        _audio = Some(dev);
                        g.restart_music();
                    }
                }
                match sdl.video() {
                    Ok(video) => {
                        let title = format!("{} — {}", crate::ENGINE_NAME, g.iwad_file);
                        match video.window(&title, 960, 720).position_centered().resizable().build() {
                            Ok(win) => match win.into_canvas().accelerated().build() {
                                Ok(canvas) => {
                                    let pump = sdl.event_pump().expect("event pump");
                                    sdl_parts = Some((sdl, video, canvas, pump));
                                }
                                Err(e) => eprintln!("Could not create a renderer: {}", e),
                            },
                            Err(e) => eprintln!("Could not open a window: {}", e),
                        }
                    }
                    Err(e) => eprintln!("No video: {}", e),
                }
            }
            Err(e) => eprintln!("SDL could not start: {}", e),
        }
    }
    // IH_WAV=<file>: mix the sound output of every tic into a WAV file (testing without a sound device)
    let mut wav = None;
    if let Ok(path) = std::env::var("IH_WAV") {
        if g.snd.mixer.is_none() {
            let mixer = Arc::new(Mutex::new(crate::sound::Mixer { voices: (0..8).map(|_| None).collect(), out_rate: 44100, music: None }));
            g.snd.mixer = Some(mixer);
            g.restart_music();
        }
        let spec = hound::WavSpec { channels: 2, sample_rate: 44100, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        wav = hound::WavWriter::create(path, spec).ok();
    }
    let mut wav_pos: i64 = 0;
    let texture_creator = sdl_parts.as_ref().map(|p| p.2.texture_creator());
    let mut texture = texture_creator.as_ref().map(|tc| tc.create_texture_streaming(sdl2::pixels::PixelFormatEnum::RGB24, 320, 200).expect("texture"));
    let mut rgb = vec![0u8; 320 * 200 * 3];
    let realtime = !g.timingdemo && std::env::var("IH_FAST").is_err();
    let mut tics_run: i64 = 0;
    let mut events: Vec<Ev> = Vec::new();

    macro_rules! present {
        () => {
            if let (Some(parts), Some(tex), Some(u)) = (sdl_parts.as_mut(), texture.as_mut(), ui.as_ref()) {
                u.rgb(&g, &mut rgb);
                let _ = tex.update(None, &rgb, 960);
                let canvas = &mut parts.2;
                let (w, h) = canvas.output_size().unwrap_or((960, 720));
                // keep 4:3
                let (dw, dh) = if w * 3 > h * 4 { (h * 4 / 3, h) } else { (w, w * 3 / 4) };
                let dst = sdl2::rect::Rect::new(((w - dw) / 2) as i32, ((h - dh) / 2) as i32, dw, dh);
                canvas.set_draw_color(sdl2::pixels::Color::RGB(0, 0, 0));
                canvas.clear();
                let _ = canvas.copy(tex, None, Some(dst));
                canvas.present();
            }
        };
    }

    loop {
        // input
        if let Some(parts) = sdl_parts.as_mut() {
            for e in parts.3.poll_iter() {
                use sdl2::event::Event;
                match e {
                    Event::Quit { .. } => {
                        crate::demo::finish_recording_global();
                        std::process::exit(0);
                    }
                    Event::KeyDown { keycode: Some(k), repeat, .. } => {
                        if let Some(c) = map_key(k) {
                            if !repeat || matches!(c, KEY_UPARROW | KEY_DOWNARROW | KEY_LEFTARROW | KEY_RIGHTARROW | KEY_BACKSPACE) {
                                events.push(Ev::KeyDown(c));
                            }
                        }
                    }
                    Event::KeyUp { keycode: Some(k), .. } => {
                        if let Some(c) = map_key(k) {
                            events.push(Ev::KeyUp(c));
                        }
                    }
                    _ => {}
                }
            }
        }
        // tics
        let ntics = if realtime {
            let now = get_time(start);
            let n = now - tics_run;
            if n <= 0 {
                std::thread::sleep(std::time::Duration::from_millis(1));
                continue;
            }
            n.min(10)
        } else {
            1
        };
        for _ in 0..ntics {
            for &(t, d, c) in &scripted {
                if t as i64 == tics_run {
                    events.push(if d { Ev::KeyDown(c) } else { Ev::KeyUp(c) });
                }
            }
            for ev in events.drain(..) {
                if let Some(u) = ui.as_mut() {
                    responder(&mut g, u, &mut menu, &mut inp, ev);
                } else {
                    // no pictures: only the controls
                    match ev {
                        Ev::KeyDown(c) => inp.down[(c & 255) as usize] = true,
                        Ev::KeyUp(c) => inp.down[(c & 255) as usize] = false,
                    }
                }
            }
            if exit_at.contains(&(tics_run as i32)) && g.gamestate == GameState::Level {
                g.exit_level();
            }
            g.demo.quit_key_held = inp.down['q' as usize];
            g.local_cmd = build_ticcmd(&mut g, &mut inp);
            menu.ticker();
            g.ticker();
            tics_run += 1;
            if let (Some(w), Some(m)) = (wav.as_mut(), g.snd.mixer.as_ref()) {
                let target = tics_run * 44100 / 35;
                let frames = (target - wav_pos) as usize;
                wav_pos = target;
                g.snd.clock_ms = Some((wav_pos * 1000 / 44100) as u64);
                let mut buf = vec![0i16; frames * 2];
                m.lock().unwrap().mix(&mut buf);
                for s in buf {
                    let _ = w.write_sample(s);
                }
                if g.quit.is_some() {
                    let _ = wav.take().unwrap().finalize();
                }
            }
            if g.debug_tics && (g.gametic as u64) % g.debug_every == 0 {
                debug_line(&g);
            }
            if let Some(code) = g.quit {
                crate::demo::finish_recording_global();
                std::process::exit(code);
            }
            if let Some(u) = ui.as_mut() {
                menu.apply_settings(&mut g, u);
            }
        }
        if !realtime {
            if let Some(u) = ui.as_mut() {
                let _ = u;
            }
        }
        // positional sounds, once per picture (chapter 11 §4)
        g.update_sounds();
        // picture
        if let Some(u) = ui.as_mut() {
            let wipe = u.display(&mut g, &mut menu);
            if shots.contains(&g.gametic) {
                write_ppm(u, &g, &format!("{}/shot_{:06}.ppm", shotdir, g.gametic));
            }
            if wipe {
                if sdl_parts.is_some() {
                    let mut wipestart = get_time(start) - 1;
                    loop {
                        let mut now;
                        loop {
                            now = get_time(start);
                            if now - wipestart > 0 {
                                break;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(1));
                        }
                        let t = (now - wipestart) as i32;
                        wipestart = now;
                        let u = ui.as_mut().unwrap();
                        let done = u.melt_step(t);
                        menu.drawer(u, &mut g);
                        present!();
                        if done {
                            break;
                        }
                    }
                    tics_run = get_time(start).max(tics_run);
                } else {
                    u.melt_step(1000);
                }
            } else {
                present!();
            }
        }
    }
}
