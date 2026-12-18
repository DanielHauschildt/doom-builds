//! doom-rs: an engine for the Roguelike variant.
mod args;
mod config;
mod data;
mod defs;
mod draw;
mod fixed;
mod game;
mod level;
mod platform;
mod png;
mod render;
mod wad;

use game::input::Event;
use game::{Edition, Game, Mission};

pub struct FatalError(pub String);

pub fn fatal(msg: &str) -> ! {
    std::panic::panic_any(FatalError(msg.to_string()))
}

fn find_iwad(args: &args::Args) -> String {
    let names = [
        "doom2.wad",
        "plutonia.wad",
        "tnt.wad",
        "doom.wad",
        "doom1.wad",
        "doom2f.wad",
        "chex.wad",
        "hacx.wad",
        "freedoom2.wad",
        "freedoom1.wad",
        "freedm.wad",
    ];
    let mut dirs = vec![".".to_string()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.to_string_lossy().into());
        }
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d);
    }
    if let Ok(p) = std::env::var("DOOMWADPATH") {
        dirs.extend(p.split(':').map(|s| s.to_string()));
    }
    dirs.push("/usr/share/games/doom".into());
    dirs.push("/usr/local/share/games/doom".into());
    if let Some(w) = args.value("-iwad") {
        if std::path::Path::new(&w).is_file() {
            return w;
        }
        for d in &dirs {
            let p = format!("{}/{}", d, w);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
        fatal(&format!("IWAD file '{}' not found!", w));
    }
    for d in &dirs {
        for n in names {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
    }
    fatal("Game mode indeterminate.  No IWAD file was found.");
}

fn identify(wad: &wad::Wad, path: &str, args: &args::Args) -> (Mission, Edition, i32) {
    let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let mut mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Mission::Doom2,
        "plutonia.wad" => Mission::Plutonia,
        "tnt.wad" => Mission::Tnt,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => Mission::Doom,
        "chex.wad" => Mission::Chex,
        "hacx.wad" => Mission::Hacx,
        _ => {
            let mut m = None;
            for l in &wad.lumps {
                let n = wad::name_str(&l.name);
                if n == "MAP01" {
                    m = Some(Mission::Doom2);
                    break;
                }
                if n == "E1M1" {
                    m = Some(Mission::Doom);
                    break;
                }
            }
            m.unwrap_or_else(|| fatal("Unknown or invalid IWAD file."))
        }
    };
    let has = |n: &str| wad.check_num(n).map(|i| i > 0).unwrap_or(false);
    let mut edition = match mission {
        Mission::Doom | Mission::Chex => {
            if has("E4M1") {
                Edition::Retail
            } else if has("E3M1") {
                Edition::Registered
            } else {
                Edition::Shareware
            }
        }
        _ => {
            if let Some(p) = args.value("-pack") {
                mission = match p.to_ascii_lowercase().as_str() {
                    "doom2" => Mission::Doom2,
                    "tnt" => Mission::Tnt,
                    "plutonia" => Mission::Plutonia,
                    _ => fatal(&format!("Invalid parameter '{}' for -pack", p)),
                };
            }
            Edition::Commercial
        }
    };
    let names = ["1.2", "1.5", "1.666", "1.7", "1.8", "1.9", "hacx", "ultimate", "final", "final2", "chex"];
    let version = if let Some(v) = args.value("-gameversion") {
        match names.iter().position(|n| n.eq_ignore_ascii_case(&v)) {
            Some(i) => i as i32 + 1,
            None => {
                eprintln!("Supported game versions: {}", names.join(", "));
                fatal(&format!("Unknown game version '{}'", v));
            }
        }
    } else {
        match (mission, edition) {
            (Mission::Chex, _) => 11,
            (Mission::Hacx, _) => 7,
            (Mission::Doom, Edition::Retail) => 8,
            (Mission::Tnt, _) | (Mission::Plutonia, _) => 9,
            _ => {
                let mut v = 6;
                for d in ["DEMO1", "DEMO2", "DEMO3"] {
                    if let Some(i) = wad.check_num(d) {
                        if i == 0 {
                            continue;
                        }
                        let b = wad.lump(i).first().copied().unwrap_or(255);
                        let r = match b {
                            0..=4 => Some(1),
                            106 => Some(3),
                            107 => Some(4),
                            108 => Some(5),
                            109 => Some(6),
                            _ => None,
                        };
                        if let Some(r) = r {
                            v = r;
                            break;
                        }
                    }
                }
                v
            }
        }
    };
    if version < 8 && edition == Edition::Retail {
        edition = Edition::Registered;
    }
    if version < 9 && matches!(mission, Mission::Tnt | Mission::Plutonia) {
        mission = Mission::Doom2;
    }
    (mission, edition, version)
}

pub struct Options {
    pub nodraw: bool,
    pub timedemo: bool,
    pub shotdir: Option<String>,
    pub shotevery: i32,
    pub shotat: Vec<i32>,
    pub input_script: Vec<(i32, Event)>,
    pub maxtics: Option<i32>,
    /// test hook: leave each level after this many tics (also when playing back)
    pub testexit: Option<i32>,
    pub testsecret: bool,
    /// headless: write the mixed sound effects to this WAV file
    pub wavout: Option<String>,
    pub headless: bool,
    pub statdump: bool,
    pub statevery: i32,
    pub width: u32,
    pub height: u32,
}

fn parse_key(s: &str) -> i32 {
    use game::input::*;
    match s.to_ascii_lowercase().as_str() {
        "up" => KEY_UPARROW,
        "down" => KEY_DOWNARROW,
        "left" => KEY_LEFTARROW,
        "right" => KEY_RIGHTARROW,
        "esc" | "escape" => KEY_ESCAPE,
        "enter" => KEY_ENTER,
        "tab" => KEY_TAB,
        "backspace" => KEY_BACKSPACE,
        "space" => b' ' as i32,
        "ctrl" | "fire" => KEY_RCTRL,
        "shift" => KEY_RSHIFT,
        "alt" => KEY_RALT,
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
        "minus" => KEY_MINUS,
        "equals" => KEY_EQUALS,
        k if k.len() == 1 => k.as_bytes()[0] as i32,
        k => k.parse().unwrap_or_else(|_| fatal(&format!("bad key {} in input script", k))),
    }
}

/// Script of input reports: lines "<tic> down <key>", "<tic> up <key>", "<tic> press <key> [tics]",
/// "<tic> mouse <buttons> <dx> <dy>", "<tic> joy <buttons> <x> <y>", "<tic> next", "<tic> prev", "<tic> quit".
fn read_script(path: &str) -> Vec<(i32, Event)> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|_| fatal(&format!("can't read {}", path)));
    let mut v = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        let t: i32 = w[0].parse().unwrap_or_else(|_| fatal(&format!("bad script line {}", line)));
        let num = |i: usize| -> i32 { w.get(i).and_then(|s| s.parse().ok()).unwrap_or(0) };
        match w.get(1).copied().unwrap_or("") {
            "down" => v.push((t, Event::KeyDown(parse_key(w[2])))),
            "up" => v.push((t, Event::KeyUp(parse_key(w[2])))),
            "press" => {
                let k = parse_key(w[2]);
                let d = if w.len() > 3 { num(3) } else { 1 };
                v.push((t, Event::KeyDown(k)));
                v.push((t + d, Event::KeyUp(k)));
            }
            "mouse" => v.push((t, Event::Mouse(num(2), num(3), num(4)))),
            "joy" => v.push((t, Event::Joy(num(2), num(3), num(4)))),
            "next" => v.push((t, Event::WeaponCycle(1))),
            "prev" => v.push((t, Event::WeaponCycle(-1))),
            "quit" => v.push((t, Event::Quit)),
            _ => fatal(&format!("bad script line {}", line)),
        }
    }
    v.sort_by_key(|e| e.0);
    v
}

fn setup(args: &args::Args) -> (Game, Options) {
    let iwad = find_iwad(args);
    let mut wad = wad::Wad::new();
    if let Err(e) = wad.add_file(&iwad) {
        fatal(&e);
    }
    let (mission, edition, version) = identify(&wad, &iwad, args);
    let mut defs = defs::Defs::new();
    if !args.has("-nodeh") {
        if wad.check_num("FREEDOOM").is_some() {
            if let Some(i) = wad.check_num("DEHACKED") {
                let raw = wad.lump(i).to_vec();
                defs.apply_dehacked(&raw, args.has("-nocheats"));
            }
        }
        if mission == Mission::Hacx {
            if let Some(i) = wad.check_num("DEHACKED") {
                let raw = wad.lump(i).to_vec();
                defs.apply_dehacked(&raw, args.has("-nocheats"));
            }
        }
    }
    let files = args.values("-file");
    let freedoom = wad.check_num("FREEDOOM").is_some();
    if !files.is_empty() && !freedoom {
        if edition == Edition::Shareware {
            fatal("You cannot -file with the shareware version. Register!");
        }
    }
    for f in &files {
        if let Err(e) = wad.add_file(f) {
            fatal(&e);
        }
    }
    let playdemo = args.value("-playdemo");
    let timedemo = args.value("-timedemo");
    for name in [&playdemo, &timedemo].into_iter().flatten() {
        let f = if name.to_ascii_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
        if std::path::Path::new(&f).is_file() {
            if let Err(e) = wad.add_file(&f) {
                fatal(&e);
            }
        }
    }
    let mut g = Game::new(wad, defs, edition, mission, version);
    g.nodraw = args.has("-nodraw");
    g.devparm = args.has("-devparm");
    g.solo_net = args.has("-solo-net");
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    if args.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if args.has("-altdeath") {
        g.deathmatch = if version == 1 { 1 } else { 2 };
    }
    if let Some(t) = args.value("-timer") {
        g.timelimit = t.parse().unwrap_or(0);
    }
    if args.has("-avg") {
        g.timelimit = 20;
    }
    if let Some(p) = args.check("-turbo") {
        let n = match args.words.get(p + 1) {
            None => 200,
            Some(w) => w.parse().unwrap_or(0),
        };
        g.turbo_scale = n.clamp(10, 400);
    }
    if let Some(d) = args.value("-dup") {
        let n: i32 = d.parse().unwrap_or(0);
        if n < 1 {
            fatal("-dup must be at least 1");
        }
        g.ticdup = n;
    }
    if let Some(m) = args.value("-maxdemo") {
        g.record_max = m.parse::<usize>().unwrap_or(128) * 1024;
    }
    // Roguelike §1: the seed
    let seed = match args.value("-seed") {
        Some(s) => game::variant::parse_seed(&s).unwrap_or_else(|| fatal("bad seed")),
        None => {
            if args.has("-record") || g.netgame {
                0
            } else {
                (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) % 1_000_000_000) as u32
            }
        }
    };
    g.run.first_seed = seed;
    g.run.seed = seed;
    if g.solo_net {
        g.netgame = true;
    }
    let mut opts = Options {
        nodraw: g.nodraw,
        timedemo: timedemo.is_some(),
        shotdir: args.value("-shotdir"),
        shotevery: args.value("-shotevery").and_then(|s| s.parse().ok()).unwrap_or(0),
        shotat: args.values("-shotat").iter().flat_map(|s| s.split(',').map(|t| t.to_string()).collect::<Vec<_>>()).filter_map(|s| s.parse().ok()).collect(),
        input_script: args.value("-input").map(|f| read_script(&f)).unwrap_or_default(),
        maxtics: args.value("-maxtics").and_then(|s| s.parse().ok()),
        testexit: args.value("-testexit").and_then(|s| s.parse().ok()),
        testsecret: args.has("-testsecret"),
        wavout: args.value("-wavout"),
        headless: args.has("-headless") || args.has("-nodraw") || timedemo.is_some() && args.has("-nodraw"),
        statdump: args.has("-statdump"),
        statevery: args.value("-statevery").and_then(|v| v.parse().ok()).unwrap_or(35),
        width: args.value("-width").and_then(|s| s.parse().ok()).unwrap_or(960),
        height: args.value("-height").and_then(|s| s.parse().ok()).unwrap_or(600),
    };
    if opts.shotdir.is_some() {
        opts.headless = opts.headless || args.has("-headless");
    }
    // what to begin with (§1.1 step 5)
    let mut skill = 2;
    let mut episode = 1;
    let mut map = 1;
    let mut autostart = false;
    if let Some(s) = args.value("-skill") {
        skill = s.bytes().next().map(|b| b as i32 - b'1' as i32).unwrap_or(2);
        autostart = true;
    }
    if let Some(e) = args.value("-episode") {
        episode = e.bytes().next().map(|b| b as i32 - b'0' as i32).unwrap_or(1);
        map = 1;
        autostart = true;
    }
    if let Some(p) = args.check("-warp") {
        autostart = true;
        if g.commercial() {
            map = args.words.get(p + 1).and_then(|w| w.parse().ok()).unwrap_or(1);
        } else {
            episode = args.words.get(p + 1).and_then(|w| w.bytes().next()).map(|b| b as i32 - b'0' as i32).unwrap_or(1);
            map = args
                .words
                .get(p + 2)
                .filter(|w| !w.starts_with('-'))
                .and_then(|w| w.bytes().next())
                .map(|b| b as i32 - b'0' as i32)
                .unwrap_or(1);
        }
    }
    if let Some(r) = args.value("-record") {
        g.record_demo(&r);
        autostart = true;
    }
    if let Some(d) = playdemo {
        g.singledemo = true;
        g.defer_play_demo(&strip_lmp(&d));
    } else if let Some(d) = timedemo {
        g.singledemo = true;
        g.timingdemo = true;
        g.defer_play_demo(&strip_lmp(&d));
    } else if autostart || g.netgame {
        g.variant = g.deathmatch == 0;
        g.start_run_stats(seed, false, episode);
        g.init_new(skill, episode, map);
        g.run.start_episode = if g.commercial() { 1 } else { g.gameepisode };
        if g.demorecording {
            g.begin_recording();
        }
    } else {
        g.start_title();
    }
    g.run.started = autostart || g.netgame;
    (g, opts)
}

fn strip_lmp(name: &str) -> String {
    let base = std::path::Path::new(name).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or(name.to_string());
    let b = if base.to_ascii_lowercase().ends_with(".lmp") { base[..base.len() - 4].to_string() } else { base };
    b.to_ascii_uppercase()
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        if let Some(FatalError(m)) = info.payload().downcast_ref::<FatalError>() {
            eprintln!("Error: {}", m);
        } else {
            eprintln!("{}", info);
        }
    }));
    let raw: Vec<String> = std::env::args().collect();
    let args = match std::panic::catch_unwind(|| args::Args::new(raw)) {
        Ok(a) => a,
        Err(_) => std::process::exit(1),
    };
    let r = std::panic::catch_unwind(|| setup(&args));
    let (mut g, opts) = match r {
        Ok(x) => x,
        Err(_) => std::process::exit(1),
    };
    let cfg_path = args.value("-config").unwrap_or_else(config::default_path);
    let use_cfg = !opts.headless || args.has("-config");
    if use_cfg {
        config::load(&mut g, &cfg_path);
    }
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if opts.headless {
            platform::headless::run(&mut g, &opts)
        } else {
            platform::sdl::run(&mut g, &opts)
        }
    }));
    g.finish_recording();
    match result {
        Ok(msg) => {
            if use_cfg {
                config::save(&g, &cfg_path);
            }
            if !msg.is_empty() {
                println!("{}", msg);
            }
        }
        Err(_) => std::process::exit(1),
    }
}
