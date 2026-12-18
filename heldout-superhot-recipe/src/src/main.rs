// Hotfoot — a Superhot-variant engine for the Freedoom game files.
mod automap;
mod data;
mod debug;
mod defs;
mod dehacked;
mod enemy;
mod finale;
mod fixed;
mod game;
mod hud;
mod info;
mod inter;
mod level;
mod map;
mod maputl;
mod menu;
mod mobj;
mod pspr;
mod rdata;
mod render;
mod video;
mod display;
mod draw_wi;
mod cheats;
mod input;
mod platform;
mod config;
mod save;
mod sound;
mod spec;
mod stbar;
mod ui;
mod user;
mod wad;
mod wi;

use game::*;

pub struct Args {
    pub v: Vec<String>,
}

impl Args {
    pub fn check(&self, name: &str) -> Option<usize> {
        self.v.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.check(name).is_some()
    }
    pub fn value(&self, name: &str) -> Option<String> {
        let p = self.check(name)?;
        self.v.get(p + 1).cloned()
    }
}

fn expand_response(args: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let file = if let Some(f) = a.strip_prefix('@') {
            Some(f.to_string())
        } else if a.eq_ignore_ascii_case("-response") && i + 1 < args.len() {
            i += 1;
            Some(args[i].clone())
        } else {
            None
        };
        match file {
            Some(f) => {
                let text = match std::fs::read_to_string(&f) {
                    Ok(t) => t,
                    Err(_) => {
                        eprintln!("No such response file: {}", f);
                        std::process::exit(1);
                    }
                };
                let mut cur = String::new();
                let mut inq = false;
                let mut has = false;
                for c in text.chars() {
                    if c == '"' {
                        inq = !inq;
                        has = true;
                    } else if c.is_whitespace() && !inq {
                        if has {
                            out.push(std::mem::take(&mut cur));
                            has = false;
                        }
                    } else {
                        cur.push(c);
                        has = true;
                    }
                }
                if inq {
                    eprintln!("Quotes unclosed in response file '{}'", f);
                    std::process::exit(1);
                }
                if has {
                    out.push(cur);
                }
            }
            None => out.push(a.clone()),
        }
        i += 1;
    }
    if out.len() >= 100 {
        eprintln!("Too many arguments");
        std::process::exit(1);
    }
    out
}

fn find_iwad(args: &Args) -> String {
    let names = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"];
    let mut dirs: Vec<String> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.to_string_lossy().to_string());
        }
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d);
    }
    if let Ok(p) = std::env::var("DOOMWADPATH") {
        for d in p.split(':') {
            dirs.push(d.to_string());
        }
    }
    dirs.push("/usr/share/games/doom".into());
    dirs.push("/usr/local/share/games/doom".into());
    if let Some(name) = args.value("-iwad") {
        if std::path::Path::new(&name).is_file() {
            return name;
        }
        for d in &dirs {
            let p = format!("{}/{}", d, name);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
        fatal_error(&format!("IWAD file '{}' not found!", name));
    }
    for d in &dirs {
        for n in names {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
    }
    fatal_error("Game mode indeterminate.  No IWAD file was found.");
}

fn identify(wad: &wad::Wad, path: &str, args: &Args) -> (GameMode, GameMission, i32) {
    let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mut mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Some(GameMission::Doom2),
        "plutonia.wad" => Some(GameMission::Plutonia),
        "tnt.wad" => Some(GameMission::Tnt),
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => Some(GameMission::Doom),
        "chex.wad" => Some(GameMission::Chex),
        "hacx.wad" => Some(GameMission::Hacx),
        _ => None,
    };
    if mission.is_none() {
        for l in &wad.lumps {
            let n = wad::name_str(&l.name);
            if n == "MAP01" {
                mission = Some(GameMission::Doom2);
                break;
            }
            if n == "E1M1" {
                mission = Some(GameMission::Doom);
                break;
            }
        }
    }
    let mut mission = match mission {
        Some(m) => m,
        None => fatal_error("Unknown or invalid IWAD file."),
    };
    let has = |n: &str| -> bool { wad.lumps.iter().skip(1).any(|l| wad::name_str(&l.name) == n) };
    let mut mode = if mission == GameMission::Doom || mission == GameMission::Chex {
        if has("E4M1") {
            GameMode::Retail
        } else if has("E3M1") {
            GameMode::Registered
        } else {
            GameMode::Shareware
        }
    } else {
        if let Some(p) = args.value("-pack") {
            mission = match p.to_lowercase().as_str() {
                "doom2" => GameMission::Doom2,
                "tnt" => GameMission::Tnt,
                "plutonia" => GameMission::Plutonia,
                _ => fatal_error(&format!("Invalid parameter '{}' for -pack", p)),
            };
        }
        GameMode::Commercial
    };
    let version = if let Some(v) = args.value("-gameversion") {
        match v.as_str() {
            "1.2" => EXE_DOOM_1_2,
            "1.5" => EXE_DOOM_1_5,
            "1.666" => EXE_DOOM_1_666,
            "1.7" => EXE_DOOM_1_7,
            "1.8" => EXE_DOOM_1_8,
            "1.9" => EXE_DOOM_1_9,
            "hacx" => EXE_HACX,
            "ultimate" => EXE_ULTIMATE,
            "final" => EXE_FINAL,
            "final2" => EXE_FINAL2,
            "chex" => EXE_CHEX,
            _ => {
                eprintln!("Supported game versions: 1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex");
                fatal_error(&format!("Unknown game version '{}'", v));
            }
        }
    } else if mission == GameMission::Chex {
        EXE_CHEX
    } else if mission == GameMission::Hacx {
        EXE_HACX
    } else if mode == GameMode::Retail && mission == GameMission::Doom {
        EXE_ULTIMATE
    } else if mission == GameMission::Tnt || mission == GameMission::Plutonia {
        EXE_FINAL
    } else {
        let mut v = EXE_DOOM_1_9;
        for d in ["DEMO1", "DEMO2", "DEMO3"] {
            let idx = match wad.check_num_for_name(d) {
                Some(i) if i != 0 => i,
                _ => continue,
            };
            let b = wad.lump(idx).first().copied().unwrap_or(255);
            let r = match b {
                0..=4 => Some(EXE_DOOM_1_2),
                106 => Some(EXE_DOOM_1_666),
                107 => Some(EXE_DOOM_1_7),
                108 => Some(EXE_DOOM_1_8),
                109 => Some(EXE_DOOM_1_9),
                _ => None,
            };
            if let Some(r) = r {
                v = r;
                break;
            }
        }
        v
    };
    if version < EXE_ULTIMATE && mode == GameMode::Retail {
        mode = GameMode::Registered;
    }
    if version < EXE_FINAL && (mission == GameMission::Tnt || mission == GameMission::Plutonia) {
        mission = GameMission::Doom2;
    }
    (mode, mission, version)
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = Args { v: expand_response(raw) };
    let iwad = find_iwad(&args);
    let mut w = wad::Wad::new();
    if !w.add_file(&iwad) {
        fatal_error(&format!("Couldn't open {}", iwad));
    }
    let (mode, mission, version) = identify(&w, &iwad, &args);
    // added files
    if let Some(p) = args.check("-file") {
        for f in args.v.iter().skip(p + 1) {
            if f.starts_with('-') {
                break;
            }
            w.add_file(f);
        }
    }
    let demo_arg = args.value("-playdemo").or_else(|| args.value("-timedemo"));
    if let Some(d) = &demo_arg {
        let fname = if d.to_lowercase().ends_with(".lmp") { d.clone() } else { format!("{}.lmp", d) };
        if std::path::Path::new(&fname).is_file() {
            w.add_file(&fname);
        }
    }
    let mut g = Game::new(w, mode, mission, version);
    if !args.has("-nodeh") {
        if g.wad.check_num_for_name("FREEDOOM").is_some() {
            if let Some(l) = g.wad.check_num_for_name("DEHACKED") {
                let data = g.wad.lump(l).to_vec();
                g.apply_dehacked(&data, args.has("-nocheats"));
            }
        }
    }
    let cfg = config::config_path(args.value("-config"));
    g.load_config(&cfg);
    g.init();
    g.cheats_init();
    {
        let (b, d) = (g.ui.menu.screenblocks, g.ui.menu.detail);
        g.rend.set_view_size(b, d);
    }
    if args.has("-nosuperhot") {
        g.superhot = false;
    }
    if args.has("-soundlog") {
        g.snd.sound_log = true;
    }
    // game options
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    if args.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if args.has("-altdeath") {
        g.deathmatch = if version == EXE_DOOM_1_2 { 1 } else { 2 };
    }
    let mut autostart = false;
    if let Some(s) = args.value("-skill") {
        g.startskill = s.bytes().next().map(|c| c as i32 - b'1' as i32).unwrap_or(2);
        autostart = true;
    }
    if let Some(s) = args.value("-episode") {
        g.startepisode = s.bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1);
        g.startmap = 1;
        autostart = true;
    }
    // The limit is kept even without -deathmatch on the command line; it only
    // takes effect in deathmatch levels (so a deathmatch demo can use it).
    if let Some(t) = args.value("-timer") {
        g.timelimit = t.parse().unwrap_or(0);
    }
    if args.has("-avg") {
        g.timelimit = 20;
    }
    if let Some(p) = args.check("-warp") {
        if let Some(a) = args.v.get(p + 1) {
            if mode == GameMode::Commercial {
                g.startmap = a.parse().unwrap_or(1);
            } else {
                g.startepisode = a.bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1);
                g.startmap = match args.v.get(p + 2) {
                    Some(m) if !m.starts_with('-') => m.bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1),
                    _ => 1,
                };
            }
            autostart = true;
        }
    }
    if args.has("-solo-net") || args.has("-netdemo") {
        g.netdemo = true;
    }
    g.playeringame[0] = true;
    if args.has("-solo-net") {
        g.netgame = true;
    }
    let nodraw = args.has("-nodraw");
    if let Some(name) = args.value("-record") {
        let maxdemo = args.value("-maxdemo").and_then(|m| m.parse::<usize>().ok()).map(|k| k * 1024);
        g.record_demo(&name, maxdemo);
        autostart = true;
    }
    if let Some(d) = args.value("-playdemo") {
        g.singledemo = true;
        g.defered_play_demo(&lump_name_of(&d));
    } else if let Some(d) = args.value("-timedemo") {
        g.singledemo = true;
        g.timingdemo = true;
        g.defered_play_demo(&lump_name_of(&d));
    } else if let Some(s) = args.value("-loadgame") {
        g.load_game(s.parse().unwrap_or(0));
    } else if autostart || g.netgame {
        let (s, e, m) = (g.startskill, g.startepisode, g.startmap);
        g.init_new(s, e, m);
    } else {
        g.start_title();
    }
    if g.demorecording {
        g.begin_recording();
    }
    let trace = args.value("-trace").and_then(|v| v.parse::<i32>().ok());
    if let Some(f) = args.value("-dumptics") {
        g.dumpfile = Some(std::io::BufWriter::new(std::fs::File::create(f).expect("dump file")));
    }
    if let Some(w) = args.value("-watch") {
        g.watch = w.split(',').filter_map(|x| x.parse().ok()).collect();
    }
    g.disp.nodraw = nodraw;
    // debugging aid: leave the level at the given game tics
    g.debug_exit_at = args.value("-exitat").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let shots = Shots {
        dir: args.value("-shotdir").unwrap_or_else(|| ".".to_string()),
        every: args.value("-shotevery").and_then(|v| v.parse().ok()).unwrap_or(0),
        at: args.value("-shots").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default(),
    };
    if nodraw || args.has("-headless") || g.timingdemo && !args.has("-window") {
        run_headless(&mut g, trace, &shots);
    } else {
        // testing aid: -keys "35:13,40:up" = at time step 35 press Enter, ... ("u" suffix = release)
        let mut script = vec![];
        if let Some(k) = args.value("-keys") {
            for item in k.split(',') {
                let mut it = item.split(':');
                let t: i64 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                let key = it.next().unwrap_or("");
                let (key, down) = match key.strip_suffix('u') {
                    Some(k) if !k.is_empty() => (k, false),
                    _ => (key, true),
                };
                let code: u8 = match key {
                    "up" => input::KEY_UPARROW,
                    "down" => input::KEY_DOWNARROW,
                    "left" => input::KEY_LEFTARROW,
                    "right" => input::KEY_RIGHTARROW,
                    "esc" => input::KEY_ESCAPE,
                    "enter" => input::KEY_ENTER,
                    "tab" => input::KEY_TAB,
                    "ctrl" => input::KEY_RCTRL,
                    "space" => b' ',
                    "shift" => input::KEY_RSHIFT,
                    "pause" => input::KEY_PAUSE,
                    "bksp" => input::KEY_BACKSPACE,
                    k if k.len() >= 2 && k.starts_with('f') && k[1..].parse::<u8>().is_ok() => {
                        let n: u8 = k[1..].parse().unwrap();
                        match n {
                            1..=10 => input::KEY_F1 + n - 1,
                            11 => input::KEY_F11,
                            _ => input::KEY_F12,
                        }
                    }
                    k if k.len() == 1 => k.as_bytes()[0],
                    k => k.parse().unwrap_or(0),
                };
                script.push((t, code, down));
            }
        }
        platform::run_window(&mut g, &shots, &script);
        if trace.is_some() {
            g.print_trace();
        }
        if g.demorecording {
            g.check_demo_status();
        }
        if let Some(m) = &g.demo_ended_msg {
            if !m.is_empty() {
                println!("{}", m);
            }
        }
        g.save_config(&cfg);
    }
}

pub struct Shots {
    pub dir: String,
    pub every: i32,
    pub at: Vec<i32>,
}

impl Shots {
    fn want(&self, tic: i32) -> bool {
        (self.every > 0 && tic % self.every == 0) || self.at.contains(&tic)
    }
    pub fn save(&self, g: &Game, tic: i32) {
        if !self.want(tic) {
            return;
        }
        let rgb = g.video.rgb(&g.gfx.playpal);
        let path = format!("{}/shot{:06}.png", self.dir, tic);
        let _ = video::write_png(&path, 320, 200, &rgb);
    }
}

fn lump_name_of(d: &str) -> String {
    let base = std::path::Path::new(d).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    base.split('.').next().unwrap_or("").to_string()
}

pub fn run_headless(g: &mut Game, trace: Option<i32>, shots: &Shots) {
    let mut first = true;
    loop {
        if g.debug_exit_at.contains(&g.gametic) && g.gamestate == GameState::Level {
            g.exit_level();
        }
        g.ticker();
        if g.quit_requested {
            break;
        }
        if g.dumpfile.is_some() {
            let line = g.dump_line(&g.watch.clone());
            use std::io::Write;
            let _ = writeln!(g.dumpfile.as_mut().unwrap(), "{}", line);
        }
        if let Some(every) = trace {
            if every > 0 && g.gametic % every == 0 {
                g.print_trace();
            }
        }
        g.gametic += 1;
        // the first group of tics isn't followed by a picture (spec 01 §3.5)
        if first {
            first = false;
        } else {
            g.update_sounds();
            g.display();
            g.disp.melt = None;
            shots.save(g, g.gametic);
        }
        if g.gametic > 35 * 3600 * 4 {
            break;
        }
    }
    if trace.is_some() {
        g.print_trace();
    }
    if let Some(m) = &g.demo_ended_msg {
        if !m.is_empty() {
            println!("{}", m);
        }
    }
}

impl Game {
    pub fn print_trace(&self) {
        let p = &self.players[self.consoleplayer];
        let (x, y, z, a) = match p.mo {
            Some(m) if !self.mobjs.is_empty() => {
                let mo = &self.mobjs[m as usize];
                (mo.x >> 16, mo.y >> 16, mo.z >> 16, mo.angle >> 24)
            }
            _ => (0, 0, 0, 0),
        };
        println!(
            "tic {} lt {} st {:?} map {} pos ({},{},{}) ang {} hp {} ar {} wpn {} ammo {:?} kills {}/{} items {}/{} secr {}/{} rnd {} {}",
            self.gametic, self.leveltime, self.gamestate, self.gamemap, x, y, z, a, p.health, p.armorpoints, p.readyweapon, p.ammo, p.killcount, self.totalkills, p.itemcount, self.totalitems, p.secretcount, self.totalsecret, self.rng.prndindex, self.rng.rndindex
        );
    }
}
