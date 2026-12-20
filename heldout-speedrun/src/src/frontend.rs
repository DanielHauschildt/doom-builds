//! Test and window front ends around the game loop.
//!
//! Testing options (not part of the spec):
//! - `-script <file>`: input reports injected at given game tics. Each line:
//!   `<tic> down <key>`, `<tic> up <key>`, `<tic> mouse <buttons> <dx> <dy>`,
//!   `<tic> quit`, `<tic> exit` (end the level as an exit would),
//!   `<tic> kill` (10000 damage to player 0). Keys are numbers or names (see `key_by_name`).
//!   Lines starting with `seq` run one after another and steer the player:
//!   `seq walk x y`, `seq run x y` (turn toward the point with the mouse and
//!   hold forward until within 24 units), `seq use`, `seq wait n`,
//!   `seq press k`, `seq down k`, `seq up k`, `seq quit`.
//! - `-statelog <file>`: one line per tic with the main game values.
//! - `-maxtics <n>`: stop after n tics.
//! - `-wavout <file>`: write the mixed sound effects as a WAV file.
use crate::game::event::*;
use crate::game::Game;
use std::io::Write;

pub fn key_by_name(s: &str) -> Option<i32> {
    let k = match s.to_ascii_lowercase().as_str() {
        "up" => KEY_UPARROW,
        "down" => KEY_DOWNARROW,
        "left" => KEY_LEFTARROW,
        "right" => KEY_RIGHTARROW,
        "esc" | "escape" => KEY_ESCAPE,
        "enter" => KEY_ENTER,
        "tab" => KEY_TAB,
        "space" => b' ' as i32,
        "ctrl" | "fire" => KEY_RCTRL,
        "shift" | "run" => KEY_RSHIFT,
        "alt" | "strafe" => KEY_RALT,
        "backspace" => KEY_BACKSPACE,
        "pause" => KEY_PAUSE,
        "f1" => KEY_F1,
        "f2" => KEY_F2,
        "f3" => KEY_F3,
        "f4" => KEY_F4,
        "f5" => KEY_F5,
        "f6" => KEY_F6,
        "f7" => KEY_F7,
        "f8" => KEY_F8,
        "f9" => KEY_F9,
        "f10" => KEY_F10,
        "f11" => KEY_F11,
        "f12" => KEY_F12,
        "minus" => b'-' as i32,
        "equals" => b'=' as i32,
        x if x.len() == 1 => x.as_bytes()[0] as i32,
        x => return x.parse().ok(),
    };
    Some(k)
}

#[derive(Clone, Debug)]
pub struct Scripted {
    pub tic: i32,
    pub ev: Event,
}

#[derive(Clone, Debug)]
pub enum Step {
    Walk { x: i32, y: i32, run: bool },
    Wait(i32),
    Down(i32),
    Up(i32),
    Press(i32),
    Quit,
    Auto { run: bool },
    Goto { x: i32, y: i32, run: bool },
}

pub fn load_seq(path: &str) -> Vec<Step> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap().trim();
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.first() != Some(&"seq") {
            continue;
        }
        let num = |i: usize| -> i32 { w.get(i).and_then(|v| v.parse().ok()).unwrap_or(0) };
        let key = |i: usize| -> i32 { w.get(i).and_then(|v| key_by_name(v)).unwrap_or(0) };
        let st = match w.get(1).copied() {
            Some("walk") => Step::Walk { x: num(2), y: num(3), run: false },
            Some("run") => Step::Walk { x: num(2), y: num(3), run: true },
            Some("use") => Step::Press(b' ' as i32),
            Some("wait") => Step::Wait(num(2)),
            Some("press") => Step::Press(key(2)),
            Some("down") => Step::Down(key(2)),
            Some("up") => Step::Up(key(2)),
            Some("quit") => Step::Quit,
            Some("auto") => Step::Auto { run: w.get(2) == Some(&"run") },
            Some("goto") => Step::Goto { x: num(2), y: num(3), run: w.get(4) == Some(&"run") },
            _ => crate::fatal(&format!("bad script line {}", line)),
        };
        out.push(st);
    }
    out
}

/// Steering state of the `seq` lines.
#[derive(Default)]
pub struct Pilot {
    steps: Vec<Step>,
    cur: usize,
    started: i32,
    active: bool,
    release: Vec<(i32, i32)>,
    driver: Option<crate::autopilot::Driver>,
}

impl Pilot {
    pub fn new(steps: Vec<Step>) -> Pilot {
        Pilot { steps, ..Default::default() }
    }

    /// Events for this tic.
    pub fn events(&mut self, g: &Game) -> Vec<Event> {
        let mut ev = Vec::new();
        let t = g.gametic;
        self.release.retain(|&(at, k)| {
            if at <= t {
                ev.push(Event::KeyUp(k));
                false
            } else {
                true
            }
        });
        while self.cur < self.steps.len() {
            if !self.active {
                self.active = true;
                self.started = t;
            }
            match self.steps[self.cur].clone() {
                Step::Wait(n) => {
                    if t - self.started < n {
                        return ev;
                    }
                }
                Step::Down(k) => ev.push(Event::KeyDown(k)),
                Step::Up(k) => ev.push(Event::KeyUp(k)),
                Step::Press(k) => {
                    ev.push(Event::KeyDown(k));
                    self.release.push((t + 2, k));
                }
                Step::Quit => ev.push(Event::Quit),
                Step::Auto { run } | Step::Goto { run, .. } => {
                    if self.driver.is_none() {
                        let kind = match self.steps[self.cur] {
                            Step::Goto { x, y, .. } => crate::autopilot::GoalKind::Point(x as f64, y as f64),
                            _ => crate::autopilot::GoalKind::Exit,
                        };
                        self.driver = Some(crate::autopilot::Driver::new(kind, run));
                    }
                    let d = self.driver.as_mut().unwrap();
                    if g.gamestate == crate::game::GameState::Level {
                        d.seen_level = true;
                    }
                    if !d.seen_level {
                        return ev;
                    }
                    if g.gamestate == crate::game::GameState::Level && !d.done {
                        ev.extend(d.events(g));
                        return ev;
                    }
                    if g.gamestate == crate::game::GameState::Level && d.done {
                        // release everything
                        ev.push(Event::KeyUp(g.cfg.key_up));
                        ev.push(Event::KeyUp(g.cfg.key_fire));
                        ev.push(Event::KeyUp(g.cfg.key_use));
                        ev.push(Event::KeyUp(g.cfg.key_speed));
                    } else {
                        // the level ended
                        ev.push(Event::KeyUp(g.cfg.key_up));
                        ev.push(Event::KeyUp(g.cfg.key_fire));
                        ev.push(Event::KeyUp(g.cfg.key_use));
                        ev.push(Event::KeyUp(g.cfg.key_speed));
                    }
                    self.driver = None;
                }
                Step::Walk { x, y, run } => {
                    let Some(mo) = g.players[g.consoleplayer].mo else { return ev };
                    let m = &g.mobjs[mo];
                    let (px, py) = (m.x as f64 / 65536.0, m.y as f64 / 65536.0);
                    let (dx, dy) = (x as f64 - px, y as f64 - py);
                    let dist = (dx * dx + dy * dy).sqrt();
                    let stuck = t - self.started > 35 * 30;
                    if dist > 24.0 && !stuck {
                        let want = (dy.atan2(dx) / (2.0 * std::f64::consts::PI) * 4294967296.0) as i64 as u32;
                        let delta = want.wrapping_sub(m.angle) as i32;
                        let turn = (delta >> 16) as i32;
                        // angleturn = -mousex*8 and mousex = dx*(5+5)/10 at sensitivity 5
                        let s = g.cfg.mouse_sensitivity + 5;
                        let mdx = -turn / 8 * 10 / s;
                        ev.push(Event::Mouse { buttons: 0, dx: mdx, dy: 0 });
                        ev.push(Event::KeyDown(g.cfg.key_up));
                        if run {
                            ev.push(Event::KeyDown(g.cfg.key_speed));
                        }
                        return ev;
                    }
                    ev.push(Event::KeyUp(g.cfg.key_up));
                    ev.push(Event::KeyUp(g.cfg.key_speed));
                }
            }
            self.cur += 1;
            self.active = false;
        }
        ev
    }
}

pub fn load_script(path: &str) -> Vec<Scripted> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|_| crate::fatal(&format!("no script {}", path)));
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        if w[0] == "seq" {
            continue;
        }
        let tic: i32 = w[0].parse().unwrap_or_else(|_| crate::fatal(&format!("bad script line {}", line)));
        let ev = match w.get(1).copied() {
            Some("down") => Event::KeyDown(key_by_name(w[2]).unwrap_or(0)),
            Some("up") => Event::KeyUp(key_by_name(w[2]).unwrap_or(0)),
            Some("press") => {
                // down now, up one tic later
                let k = key_by_name(w[2]).unwrap_or(0);
                out.push(Scripted { tic, ev: Event::KeyDown(k) });
                out.push(Scripted { tic: tic + 1, ev: Event::KeyUp(k) });
                continue;
            }
            Some("mouse") => Event::Mouse {
                buttons: w[2].parse().unwrap_or(0),
                dx: w.get(3).and_then(|v| v.parse().ok()).unwrap_or(0),
                dy: w.get(4).and_then(|v| v.parse().ok()).unwrap_or(0),
            },
            Some("quit") => Event::Quit,
            Some("exit") => Event::KeyDown(SCRIPT_EXIT),
            Some("kill") => Event::KeyDown(SCRIPT_KILL),
            _ => crate::fatal(&format!("bad script line {}", line)),
        };
        out.push(Scripted { tic, ev });
    }
    out.sort_by_key(|s| s.tic);
    out
}

/// Script pseudo key: `<tic> exit` ends the level as an exit switch would (test only).
const SCRIPT_EXIT: i32 = -1000;
/// Script pseudo key: `<tic> kill` gives player 0 10000 damage (test only).
const SCRIPT_KILL: i32 = -1001;

/// Feeds scripted input and writes logs while running without a window.
pub struct Headless {
    script: Vec<Scripted>,
    next: usize,
    pilot: Pilot,
    log: Option<std::io::BufWriter<std::fs::File>>,
    pub shots: crate::shots::Shots,
    /// `-wavout <file>`: the mixed sound effects of every tic
    wav: Option<(crate::platform::mix::Mixer, Vec<i16>)>,
}

/// 16-bit stereo 44100 Hz WAV file.
fn wav_bytes(buf: &[i16]) -> Vec<u8> {
    let n = (buf.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + n as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + n).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&44100u32.to_le_bytes());
    v.extend_from_slice(&(44100u32 * 4).to_le_bytes());
    v.extend_from_slice(&4u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&n.to_le_bytes());
    for s in buf {
        v.extend_from_slice(&s.to_le_bytes());
    }
    v
}

impl Headless {
    pub fn new(g: &mut Game) -> Headless {
        let script = g.args.value("-script").map(|p| load_script(&p)).unwrap_or_default();
        let log = g.args.value("-statelog").map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
        let shots = crate::shots::Shots::new(g);
        let pilot = Pilot::new(g.args.value("-script").map(|p| load_seq(&p)).unwrap_or_default());
        let wav = g.args.value("-wavout").map(|_| (crate::platform::mix::Mixer::new(), Vec::new()));
        Headless { script, next: 0, pilot, log, shots, wav }
    }

    pub fn before_tic(&mut self, g: &mut Game) {
        for ev in self.pilot.events(g) {
            if let Event::Quit = ev {
                g.quit();
            } else {
                g.responder(&ev);
            }
        }
        while self.next < self.script.len() && self.script[self.next].tic <= g.gametic {
            let ev = self.script[self.next].ev.clone();
            self.next += 1;
            match ev {
                Event::Quit => g.quit(),
                Event::KeyDown(SCRIPT_EXIT) => g.exit_level(),
                Event::KeyDown(SCRIPT_KILL) => {
                    if let Some(mo) = g.players[g.consoleplayer].mo {
                        g.damage_mobj(mo, None, None, 10000);
                    }
                }
                _ => {
                    g.responder(&ev);
                }
            }
        }
    }

    pub fn after_tic(&mut self, g: &mut Game) {
        if let Some(l) = &mut self.log {
            let _ = writeln!(l, "{}", state_line(g));
        }
        self.shots.after_tic(g);
        if std::env::var("DUMP_AT").ok().and_then(|v| v.parse::<i32>().ok()) == Some(g.gametic) {
            dump_mobjs(g);
        }
        if let Some((mixer, buf)) = &mut self.wav {
            g.update_sounds();
            for c in g.sound.cmds.iter() {
                mixer.apply(c);
            }
            // one tic of output: 44100 / 35 = 1260 frames
            let start = buf.len();
            buf.resize(start + 1260 * 2, 0);
            mixer.mix(&mut buf[start..]);
        }
        g.sound.cmds.clear();
    }

    pub fn finish(&mut self, g: &mut Game) {
        if let Some(l) = &mut self.log {
            let _ = l.flush();
        }
        self.shots.finish(g);
        if let (Some((_, buf)), Some(path)) = (&self.wav, g.args.value("-wavout")) {
            let _ = std::fs::write(path, wav_bytes(buf));
        }
    }
}

/// Debug: objects within 1024 units of player 0 (env DUMP_AT=<tic>).
fn dump_mobjs(g: &Game) {
    let Some(pm) = g.players[g.consoleplayer].mo else { return };
    let (px, py) = (g.mobjs[pm].x >> 16, g.mobjs[pm].y >> 16);
    for (i, m) in g.mobjs.iter().enumerate() {
        let (x, y) = (m.x >> 16, m.y >> 16);
        if !m.removed && (x - px).abs() < 1024 && (y - py).abs() < 1024 {
            eprintln!("mobj {} type {} at {} {} {} sprite {} frame {} flags {:x} player {:?}", i, m.ty, x, y, m.z >> 16, m.sprite, m.frame, m.flags, m.player);
        }
    }
}

pub fn state_line(g: &Game) -> String {
    let p = &g.players[g.consoleplayer];
    let watch = std::env::var("WATCH_SECTOR")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|&s| s < g.lvl.sectors.len())
        .map(|s| format!(" sec{}=({},{})", s, g.lvl.sectors[s].floorheight >> 16, g.lvl.sectors[s].ceilingheight >> 16))
        .unwrap_or_default();
    let (x, y, z, a) = match p.mo {
        Some(m) => {
            let m = &g.mobjs[m];
            (m.x, m.y, m.z, m.angle)
        }
        None => (0, 0, 0, 0),
    };
    format!(
        "{} st={:?} menu={} pause={} e{}m{} lt={} x={} y={} z={} a={:08x} hp={} ar={} w={} k={} i={} s={} rnd={} mobjs={}",
        g.gametic,
        g.gamestate,
        g.menu_active() as i32,
        g.paused as i32,
        g.gameepisode,
        g.gamemap,
        g.leveltime,
        x >> 16,
        y >> 16,
        z >> 16,
        a,
        p.health,
        p.armorpoints,
        p.readyweapon,
        p.killcount,
        p.itemcount,
        p.secretcount,
        g.rng.prndindex,
        g.mobjs.iter().filter(|m| !m.removed).count()
    ) + &watch
        + &format!(
            " ghost={} hud={:?} wi={:?}",
            g.sr_ghost().is_some() as i32,
            g.sr_hud_lines(),
            g.sr_intermission_line()
        )
}

pub fn run_window(g: &mut Game, start: std::time::Instant) {
    crate::window::run(g, start);
}
