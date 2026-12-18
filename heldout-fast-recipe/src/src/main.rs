mod am;
mod audio;
mod config;
mod data;
mod defs;
mod deh;
mod enemy;
mod finale;
mod fixed;
mod game;
mod hu;
mod info;
mod input;
mod inter;
mod map;
mod mobj;
mod pspr;
mod sampler;
mod replicas;
mod exec;
mod video;
mod draw;
mod menu;
mod render;
mod saveg;
mod setup;
mod sound;
mod specials;
mod st;
mod ui;
mod user;
mod wad;
mod wi;

use std::sync::atomic::{AtomicPtr, Ordering};

const DEFAULT_THREADS: usize = 12;

static GAME: AtomicPtr<game::G> = AtomicPtr::new(std::ptr::null_mut());

pub fn fatal(msg: &str) -> ! {
    // several copies of the game may run at once: only the first error is reported
    static ONCE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if ONCE.swap(true, Ordering::SeqCst) {
        loop {
            std::thread::park();
        }
    }
    eprintln!("Error: {}", msg);
    let g = GAME.load(Ordering::SeqCst);
    if !g.is_null() {
        // a recording in progress is written
        unsafe { (*g).finish_recording() };
    }
    std::process::exit(1);
}

pub fn finish(code: i32) -> ! {
    sampler::dump();
    use std::io::Write;
    let _ = std::io::stdout().flush();
    std::process::exit(code);
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    sampler::start();
    let threads = threads_arg(&args);
    let timedemo = args.iter().any(|a| a.eq_ignore_ascii_case("-timedemo"));
    let nodraw = args.iter().any(|a| a.eq_ignore_ascii_case("-nodraw"));
    if timedemo && !nodraw && threads > 1 && std::env::var("DOOM_TESTKEYS").is_err() {
        replicas::run(args, threads);
    }
    let mut g = game::G::new(args);
    GAME.store(&mut *g as *mut game::G, Ordering::SeqCst);
    if g.timingdemo {
        // without a clock: one command and one tic per repetition
        // test hook: DOOM_TESTKEYS="tic:scancode,..." presses keys at given tics
        let keys: Vec<(i32, u8)> = std::env::var("DOOM_TESTKEYS")
            .map(|v| {
                v.split(',')
                    .filter_map(|e| {
                        let (a, b) = e.split_once(':')?;
                        Some((a.parse().ok()?, b.parse().ok()?))
                    })
                    .collect()
            })
            .unwrap_or_default();
        g.run_tic();
        loop {
            for &(t, k) in &keys {
                if t == g.gametic {
                    responder(&mut g, input::Event::KeyDown(k));
                    responder(&mut g, input::Event::KeyUp(k));
                }
            }
            g.run_tic();
            g.display();
        }
    }
    realtime_loop(&mut g);
}

fn threads_arg(args: &[String]) -> usize {
    let mut n = None;
    for i in 1..args.len() {
        if args[i].eq_ignore_ascii_case("-threads") {
            n = args.get(i + 1).and_then(|v| v.parse::<usize>().ok());
        }
    }
    n.unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(DEFAULT_THREADS)).max(1)
}

fn now_tic(start: &std::time::Instant) -> i64 {
    (start.elapsed().as_millis() as i64) * 35 / 1000
}

/// G_Responder and the responders before it (chapter 01 §2.2).
fn responder(g: &mut game::G, ev: input::Event) {
    use defs::GameState;
    if menu::responder(g, ev) {
        return;
    }
    if let input::Event::KeyDown(k) = ev {
        if g.gamestate == GameState::Level && k == input::K_F12 && (g.singledemo || g.deathmatch == 0) {
            loop {
                g.displayplayer = (g.displayplayer + 1) % defs::MAXPLAYERS;
                if g.playeringame[g.displayplayer] || g.displayplayer == g.consoleplayer {
                    break;
                }
            }
            return;
        }
    }
    if g.gameaction == defs::GameAction::Nothing && !g.singledemo && (g.demoplayback || g.gamestate == GameState::DemoScreen) {
        let opens = match ev {
            input::Event::KeyDown(_) => true,
            input::Event::Mouse { buttons, .. } => buttons != 0,
            _ => false,
        };
        if opens {
            menu::open(g);
        }
        return;
    }
    if g.gamestate == GameState::Level && am::responder(g, ev) {
        return;
    }
    if g.gamestate == GameState::Finale && finale::responder(g, ev) {
        return;
    }
    input::player_responder(g, ev);
}

fn realtime_loop(g: &mut game::G) {
    let mut video = if g.nodraw { None } else { video::Video::new(false) };
    let start = std::time::Instant::now();
    let mut lasttic = now_tic(&start);
    let mut cmds: std::collections::VecDeque<defs::Ticcmd> = Default::default();
    let mut first = true;
    // test hook: DOOM_TESTINPUT="step:d:scancode,step:u:scancode,..." makes key reports at given time steps
    let testinput: Vec<(i64, bool, u8)> = std::env::var("DOOM_TESTINPUT")
        .map(|v| {
            v.split(',')
                .filter_map(|e| {
                    let mut it = e.split(':');
                    Some((it.next()?.parse().ok()?, it.next()? == "d", it.next()?.parse().ok()?))
                })
                .collect()
        })
        .unwrap_or_default();
    let mut step: i64 = 0;
    loop {
        // new time steps
        let nt = now_tic(&start);
        while lasttic < nt {
            lasttic += 1;
            step += 1;
            for &(s, d, k) in &testinput {
                if s == step {
                    g.inp.events.push_back(if d { input::Event::KeyDown(k) } else { input::Event::KeyUp(k) });
                }
            }
            if let Some(v) = video.as_mut() {
                v.poll(&mut g.inp.events);
                if v.quit_requested {
                    g.finish_recording();
                    finish(0);
                }
            }
            while let Some(ev) = g.inp.events.pop_front() {
                responder(g, ev);
            }
            if g.ui.menu.quit_now {
                g.finish_recording();
                finish(0);
            }
            menu::ticker(g);
            if cmds.len() <= 2 {
                let c = input::build_ticcmd(g);
                cmds.push_back(c);
            }
        }
        if cmds.is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(1));
            continue;
        }
        while let Some(c) = cmds.pop_front() {
            let cp = g.consoleplayer;
            g.netcmds[cp] = c;
            g.run_tic();
        }
        if first {
            first = false;
            continue;
        }
        let wipe = g.display();
        if let Some(v) = video.as_mut() {
            if wipe {
                melt(g, v, &start);
                lasttic = now_tic(&start);
            }
            present(g, v);
        }
    }
}

fn present(g: &mut game::G, v: &mut video::Video) {
    let r = g.rend.as_ref().unwrap();
    let pal = &g.wad.lump_by_name("PLAYPAL")[g.ui.palette as usize * 768..];
    v.present(&r.fb, pal, &data::GAMMA[g.usegamma.clamp(0, 4) as usize]);
}

/// The melt shown in real time (chapter 09 §14.2).
fn melt(g: &mut game::G, v: &mut video::Video, start: &std::time::Instant) {
    let mut r = g.rend.take().unwrap();
    let new = r.fb.clone();
    let mut y = r.melt;
    let mut last = now_tic(start);
    loop {
        let mut t;
        loop {
            t = now_tic(start);
            if t > last {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let mut ticks = t - last;
        last = t;
        let mut done = true;
        while ticks > 0 {
            ticks -= 1;
            for i in 0..160 {
                if y[i] < 0 {
                    y[i] += 1;
                    done = false;
                } else if y[i] < 200 {
                    let mut dy = if y[i] < 16 { y[i] + 1 } else { 8 };
                    if y[i] + dy >= 200 {
                        dy = 200 - y[i];
                    }
                    y[i] += dy;
                    done = false;
                }
            }
        }
        for i in 0..160 {
            let f = y[i].max(0) as usize;
            for x in [2 * i, 2 * i + 1] {
                for row in 0..200 {
                    r.fb[row * 320 + x] = if row < f { new[row * 320 + x] } else { r.old[(row - f) * 320 + x] };
                }
            }
        }
        menu::drawer(&mut r, g);
        g.rend = Some(r);
        present(g, v);
        r = g.rend.take().unwrap();
        if done {
            break;
        }
    }
    g.rend = Some(r);
}

impl game::G {
    pub fn run_tic(&mut self) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        self.ticker();
        self.gametic += 1;
    }
    pub fn display(&mut self) -> bool {
        if self.nodraw {
            return false;
        }
        if self.rend.is_none() {
            self.rend = Some(render::Rend::new(self, 1));
            if let Ok(p) = std::env::var("DOOM_FRAMEHASH") {
                self.framehash = std::fs::File::create(p).ok();
            }
        }
        let mut r = self.rend.take().unwrap();
        let wipe = draw::display(&mut r, self);
        if let Some(f) = self.framehash.as_mut() {
            use std::io::Write;
            let mut h: u64 = 0xcbf29ce484222325;
            for &b in r.fb.iter().chain(std::iter::once(&(self.ui.palette as u8))) {
                h ^= b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
            let _ = writeln!(f, "{} {:016x}", self.gametic, h);
        }
        if let Some(v) = self.shot.clone() {
            if v.split(',').any(|t| t.parse::<i32>().ok() == Some(self.gametic)) {
                let pal = &self.wad.lump_by_name("PLAYPAL")[self.ui.palette as usize * 768..];
                let mut out = format!("P6\n320 200\n255\n").into_bytes();
                for &b in r.fb.iter() {
                    out.extend_from_slice(&pal[b as usize * 3..b as usize * 3 + 3]);
                }
                let _ = std::fs::write(format!("out/shot{}.ppm", self.gametic), out);
            }
        }
        self.rend = Some(r);
        wipe
    }
}
