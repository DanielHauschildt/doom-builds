//! Runs the game in time steps and makes pictures, for the window and for tests. No SDL here.
use crate::game::defs::*;
use crate::game::flow::Args;
use crate::game::{Event, Game};
use crate::render::{self, Frame};

pub struct ScriptItem {
    pub step: i64,
    pub what: String,
    pub args: Vec<i32>,
    pub name: String,
}

pub fn load_script(path: &str) -> Result<Vec<ScriptItem>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {}", path, e))?;
    let mut v = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        let step: i64 = w[0].parse().map_err(|_| format!("bad line: {}", line))?;
        let what = w.get(1).unwrap_or(&"").to_string();
        let args = w[2..].iter().filter_map(|x| x.parse().ok()).collect();
        let name = w.get(2).unwrap_or(&"").to_string();
        v.push(ScriptItem { step, what, args, name });
    }
    v.sort_by_key(|s| s.step);
    Ok(v)
}

pub struct Driver {
    pub g: Game,
    pub args: Args,
    td: render::topdown::TopDown,
    pub frame: Frame,
    pub waiting: std::collections::VecDeque<TicCmd>,
    pub maketic: i32,
    pub fatal: Option<String>,
    /// the screen melt in progress (chapter 10), only with a window
    pub melt: Option<render::ui::Melt>,
    pub melts_enabled: bool,
    wipe_state: Option<GameState>,
}

fn panic_message(e: Box<dyn std::any::Any + Send>) -> String {
    if let Some(f) = e.downcast_ref::<crate::game::mobj::FatalError>() {
        return f.0.clone();
    }
    if let Some(s) = e.downcast_ref::<String>() {
        return s.clone();
    }
    if let Some(s) = e.downcast_ref::<&str>() {
        return s.to_string();
    }
    "unknown error".into()
}

impl Driver {
    pub fn new(args: Args) -> Result<Driver, String> {
        let g = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| Game::new(&args)))
            .map_err(panic_message)??;
        let td = render::topdown::TopDown::new(&g)?;
        Ok(Driver { g, args, td, frame: Frame::new(), waiting: Default::default(), maketic: 0, fatal: None, melt: None, melts_enabled: false, wipe_state: Some(GameState::DemoScreen) })
    }

    /// Carries out one line of an input script.
    pub fn script_item(&mut self, it: &ScriptItem, outdir: &str) {
        match it.what.as_str() {
            "down" => self.event(Event::KeyDown(it.args[0])),
            "up" => self.event(Event::KeyUp(it.args[0])),
            "tap" => {
                self.event(Event::KeyDown(it.args[0]));
                self.event(Event::KeyUp(it.args[0]));
            }
            "mouse" => self.event(Event::Mouse {
                dx: it.args[0],
                dy: it.args[1],
                buttons: *it.args.get(2).unwrap_or(&0),
            }),
            "shot" => {
                let _ = std::fs::create_dir_all(outdir);
                let n = format!("{}/{}.png", outdir, it.name);
                self.save_png(&n);
            }
            "quit" => self.g.quit_requested = true,
            _ => {}
        }
    }

    pub fn event(&mut self, ev: Event) {
        self.g.responder(ev);
    }

    /// One time step: menu animation, then one command if fewer than 3 wait (chapter 01 §3.5).
    pub fn time_step(&mut self) {
        self.g.menu_ticker();
        if self.waiting.len() < 3 {
            let cmd = self.g.build_ticcmd(self.maketic);
            self.maketic += 1;
            for _ in 0..self.g.ticdup.max(1) {
                self.waiting.push_back(cmd);
            }
        }
    }

    /// Runs a tic for every waiting command. Returns false after a fatal error.
    pub fn run_waiting(&mut self) -> bool {
        while let Some(mut cmd) = self.waiting.pop_front() {
            let first = self.waiting.len() % self.g.ticdup.max(1) as usize == self.g.ticdup.max(1) as usize - 1;
            if !first {
                cmd.chatchar = 0;
                if cmd.buttons & BT_SPECIAL != 0 {
                    cmd.buttons = 0;
                }
            }
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.g.run_tic(cmd)));
            if let Err(e) = r {
                self.fatal = Some(panic_message(e));
                return false;
            }
            if self.g.quit_requested {
                self.waiting.clear();
                break;
            }
        }
        true
    }

    /// Draws the picture. Returns the palette to show it with.
    pub fn draw(&mut self) -> usize {
        let need_wipe = Some(self.g.gamestate) != self.wipe_state || self.g.wipe_requested;
        self.g.wipe_requested = false;
        self.wipe_state = Some(self.g.gamestate);
        let old = if need_wipe && self.melts_enabled { Some(self.frame.clone()) } else { None };
        let g = &mut self.g;
        if g.gamestate == GameState::Level && !g.am.active {
            let info = render::topdown::display_info(g);
            self.td.mark_seen(g);
            let pick = self.td.draw(g, &info, &mut self.frame);
            g.input.pointer_obj = pick.pointer_obj;
        } else {
            for p in self.frame.pixels.iter_mut() {
                *p = 0;
            }
        }
        render::ui::draw_ui(&self.g, &mut self.frame);
        if let Some(old) = old {
            let new = self.frame.clone();
            let m = render::ui::Melt::start(&old, &new, &mut self.g);
            m.draw(&mut self.frame);
            render::ui::draw_menu(&self.g, &mut self.frame);
            self.melt = Some(m);
        }
        render::ui::palette_index(&self.g)
    }

    /// Advances a running melt by some tics and draws it with the menu over it.
    /// Returns the palette, or None when no melt runs.
    pub fn melt_step(&mut self, tics: i32) -> Option<usize> {
        let m = self.melt.as_mut()?;
        let done = if tics > 0 { m.step(tics) } else { false };
        m.draw(&mut self.frame);
        render::ui::draw_menu(&self.g, &mut self.frame);
        if done {
            self.melt = None;
        }
        Some(render::ui::palette_index(&self.g))
    }

    pub fn rgb(&self, palette: usize) -> Vec<u8> {
        render::to_rgb(&self.g.wad, &self.frame, palette, self.g.cfg.usegamma.clamp(0, 4) as usize)
    }

    pub fn save_png(&mut self, path: &str) {
        let pal = self.draw();
        let rgb = self.rgb(pal);
        let _ = std::fs::write(path, render::png::encode_rgb(640, 400, &rgb));
    }

    /// Ends the program: settings, recording, messages. Returns the exit code.
    pub fn shutdown(&mut self) -> i32 {
        let mut code = 0;
        if let Some(m) = self.g.finish_recording() {
            println!("{}", m);
        }
        if let Some(m) = self.g.demo.finished_message.take() {
            if !m.is_empty() {
                println!("{}", m);
            }
        }
        if let Some(f) = self.fatal.take() {
            eprintln!("Error: {}", f);
            code = 1;
        }
        self.g.cfg.save(&self.args);
        code
    }
}

/// Runs without a window: one tic per time step, as fast as possible, with scripted input.
pub fn run_headless(args: Args) -> i32 {
    let script = match args.value("-script") {
        Some(p) => match load_script(&p) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{}", e);
                return 1;
            }
        },
        None => vec![],
    };
    let maxsteps: i64 = args.value("-steps").and_then(|v| v.parse().ok()).unwrap_or(i64::MAX);
    let every: i64 = args.value("-shotevery").and_then(|v| v.parse().ok()).unwrap_or(0);
    let outdir = args.value("-shotdir").unwrap_or_else(|| "out".into());
    let _ = std::fs::create_dir_all(&outdir);
    let mut d = match Driver::new(args) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Error: {}", e);
            return 1;
        }
    };
    let mut si = 0;
    let mut step: i64 = 0;
    loop {
        while si < script.len() && script[si].step <= step {
            let it = &script[si];
            d.script_item(it, &outdir);
            si += 1;
        }
        if d.g.quit_requested || step >= maxsteps {
            break;
        }
        d.time_step();
        if !d.run_waiting() {
            break;
        }
        if !d.g.nodraw && every > 0 && step % every == 0 {
            let n = format!("{}/s{:06}.png", outdir, step);
            d.save_png(&n);
        }
        step += 1;
    }
    let p = &d.g.players[d.g.consoleplayer];
    let mapname = if d.g.gamemode == crate::game::defs::GameMode::Commercial {
        format!("MAP{:02}", d.g.gamemap)
    } else {
        format!("E{}M{}", d.g.gameepisode, d.g.gamemap)
    };
    println!(
        "steps {} gametic {} leveltime {} map {} health {} kills {}/{} items {}/{} secrets {}/{} prnd {}",
        step,
        d.g.gametic,
        d.g.leveltime,
        mapname,
        p.health,
        p.killcount,
        d.g.totalkills,
        p.itemcount,
        d.g.totalitems,
        p.secretcount,
        d.g.totalsecret,
        d.g.rng.prndindex
    );
    d.shutdown()
}
