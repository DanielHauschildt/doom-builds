// Ironhell: an engine for the Freedoom game files, built from the specification in ~/spec.
mod dehacked;
mod demo;
mod enemy;
mod finale;
mod fixed;
mod game;
mod gameflow;
mod hud;
mod info;
mod inter;
mod map;
mod maputl;
mod mobj;
mod music;
mod pspr;
mod render;
mod ui;
mod menu;
mod automap;
mod frontend;
mod cheat;
mod savegame;
mod setup;
mod sight;
mod sound;
mod spec;
mod tables;
mod textures;
mod user;
mod wad;
mod wi;

use game::*;

pub static VANILLA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Test switch only (IH_VANILLA): original rules where the spec changed them.
pub fn vanilla() -> bool { VANILLA.load(std::sync::atomic::Ordering::Relaxed) }

pub const ENGINE_NAME: &str = "Ironhell";

pub fn fatal(msg: &str) -> ! {
    if let Some(name) = demo::finish_recording_global() {
        println!("Demo {} recorded", name);
    }
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

pub struct Args {
    pub words: Vec<String>,
}

impl Args {
    fn expand(raw: Vec<String>) -> Vec<String> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let w = &raw[i];
            let file = if let Some(f) = w.strip_prefix('@') {
                Some(f.to_string())
            } else if w.eq_ignore_ascii_case("-response") && i + 1 < raw.len() {
                i += 1;
                Some(raw[i].clone())
            } else {
                None
            };
            if let Some(f) = file {
                let Ok(text) = std::fs::read_to_string(&f) else {
                    eprintln!("No such response file: {}", f);
                    std::process::exit(1);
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
            } else {
                out.push(w.clone());
            }
            i += 1;
        }
        if out.len() >= 100 {
            eprintln!("Too many arguments");
            std::process::exit(1);
        }
        out
    }
    pub fn check(&self, name: &str) -> Option<usize> { self.words.iter().position(|w| w.eq_ignore_ascii_case(name)) }
    pub fn has(&self, name: &str) -> bool { self.check(name).is_some() }
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.check(name)?;
        self.words.get(i + 1).cloned()
    }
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

fn identify(wad: &wad::Wad, path: &str, args: &Args) -> (GameMode, Mission, Version) {
    let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mut mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Some(Mission::Doom2),
        "plutonia.wad" => Some(Mission::Plutonia),
        "tnt.wad" => Some(Mission::Tnt),
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => Some(Mission::Doom),
        "chex.wad" => Some(Mission::Chex),
        "hacx.wad" => Some(Mission::Hacx),
        _ => None,
    };
    if mission.is_none() {
        for l in &wad.lumps {
            if l.name == wad::name8("MAP01") {
                mission = Some(Mission::Doom2);
                break;
            }
            if l.name == wad::name8("E1M1") {
                mission = Some(Mission::Doom);
                break;
            }
        }
    }
    let Some(mut mission) = mission else { fatal("Unknown or invalid IWAD file.") };
    let has_not_first = |n: &str| -> bool {
        match wad.check_num(n) {
            Some(i) => i != 0,
            None => false,
        }
    };
    let mut mode = if mission == Mission::Doom || mission == Mission::Chex {
        if has_not_first("E4M1") {
            GameMode::Retail
        } else if has_not_first("E3M1") {
            GameMode::Registered
        } else {
            GameMode::Shareware
        }
    } else {
        if let Some(p) = args.value("-pack") {
            mission = match p.to_lowercase().as_str() {
                "doom2" => Mission::Doom2,
                "tnt" => Mission::Tnt,
                "plutonia" => Mission::Plutonia,
                _ => fatal(&format!("Unknown mission pack name: {}", p)),
            };
        }
        GameMode::Commercial
    };
    let version = if let Some(v) = args.value("-gameversion") {
        match v.as_str() {
            "1.2" => Version::V12,
            "1.5" => Version::V15,
            "1.666" => Version::V1666,
            "1.7" => Version::V17,
            "1.8" => Version::V18,
            "1.9" => Version::V19,
            "hacx" => Version::Hacx,
            "ultimate" => Version::Ultimate,
            "final" => Version::Final,
            "final2" => Version::Final2,
            "chex" => Version::Chex,
            _ => {
                eprintln!("Supported game versions: 1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex");
                fatal(&format!("Unknown game version '{}'", v));
            }
        }
    } else if mission == Mission::Chex {
        Version::Chex
    } else if mission == Mission::Hacx {
        Version::Hacx
    } else if mission == Mission::Doom && mode == GameMode::Retail {
        Version::Ultimate
    } else if mission == Mission::Tnt || mission == Mission::Plutonia {
        Version::Final
    } else {
        let mut v = Version::V19;
        for n in ["DEMO1", "DEMO2", "DEMO3"] {
            if let Some(i) = wad.check_num(n) {
                if i == 0 {
                    continue;
                }
                let d = wad.lump(i);
                if d.is_empty() {
                    continue;
                }
                let found = match d[0] {
                    0..=4 => Some(Version::V12),
                    106 => Some(Version::V1666),
                    107 => Some(Version::V17),
                    108 => Some(Version::V18),
                    109 => Some(Version::V19),
                    _ => None,
                };
                if let Some(f) = found {
                    v = f;
                    break;
                }
            }
        }
        v
    };
    if version < Version::Ultimate && mode == GameMode::Retail {
        mode = GameMode::Registered;
    }
    if version < Version::Final && (mission == Mission::Tnt || mission == Mission::Plutonia) {
        mission = Mission::Doom2;
    }
    (mode, mission, version)
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = Args { words: Args::expand(raw) };
    if std::env::var("IH_VANILLA").is_ok() {
        VANILLA.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    let iwad = find_iwad(&args);
    let mut wad = wad::Wad::new();
    if let Err(e) = wad.add_file(&iwad, true) {
        fatal(&e);
    }
    let (mode, mission, version) = identify(&wad, &iwad, &args);
    let mut info = info::Info::new();
    if vanilla() {
        info.mobjinfo[tables::mt::ZOMBIEMAN].painchance = 200;
        info.mobjinfo[tables::mt::IMP].spawnhealth = 60;
    }
    if !args.has("-nodeh") && wad.check_num("FREEDOOM").is_some() {
        if let Some(l) = wad.check_num("DEHACKED") {
            let d = wad.lump(l).to_vec();
            dehacked::apply(&mut info, &d, false);
        }
    }
    // added files
    if let Some(i) = args.check("-file") {
        let is_freedoom = wad.check_num("FREEDOOM").is_some();
        if !is_freedoom {
            if mode == GameMode::Shareware {
                fatal("You cannot -file with the shareware version. Register!");
            }
        }
        let mut j = i + 1;
        while j < args.words.len() && !args.words[j].starts_with('-') {
            if let Err(e) = wad.add_file(&args.words[j], false) {
                fatal(&e);
            }
            j += 1;
        }
    }
    // the recording named on the command line
    let mut demoname: Option<String> = None;
    for opt in ["-playdemo", "-timedemo"] {
        if let Some(n) = args.value(opt) {
            let file = if n.to_lowercase().ends_with(".lmp") { n.clone() } else { format!("{}.lmp", n) };
            let stem = std::path::Path::new(&file).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or(n.clone());
            if std::path::Path::new(&file).is_file() {
                if let Err(e) = wad.add_file(&file, false) {
                    fatal(&e);
                }
                demoname = Some(stem);
            } else {
                demoname = Some(n.clone());
            }
            break;
        }
    }
    let mut g = Game::new(wad, info, mode, mission, version, iwad.clone());
    g.nodraw = args.has("-nodraw");
    g.debug_tics = std::env::var("IH_DEBUG").is_ok();
    g.debug_every = std::env::var("IH_DEBUG").ok().and_then(|s| s.parse().ok()).unwrap_or(500);
    // options
    let skill_opt = args.value("-skill").and_then(|s| s.chars().next()).map(|c| c as i32 - '0' as i32 - 1);
    let mut skill = 2;
    let mut episode = 1;
    let mut map = 1;
    let mut autostart = false;
    if let Some(s) = skill_opt {
        skill = s;
        autostart = true;
    }
    if let Some(e) = args.value("-episode").and_then(|s| s.chars().next()) {
        episode = e as i32 - '0' as i32;
        map = 1;
        autostart = true;
    }
    if let Some(i) = args.check("-warp") {
        if let Some(w) = args.words.get(i + 1) {
            if mode == GameMode::Commercial {
                map = w.parse().unwrap_or(0);
            } else {
                episode = w.chars().next().map(|c| c as i32 - '0' as i32).unwrap_or(1);
                map = args.words.get(i + 2).filter(|s| !s.starts_with('-')).and_then(|s| s.chars().next()).map(|c| c as i32 - '0' as i32).unwrap_or(1);
            }
            autostart = true;
        }
    }
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    if args.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if args.has("-altdeath") {
        g.deathmatch = 2;
    }
    if g.deathmatch == 2 && version == Version::V12 {
        g.deathmatch = 1;
    }
    if let Some(t) = args.value("-timer") {
        g.timelimit = t.parse().unwrap_or(0);
    }
    if args.has("-avg") {
        g.timelimit = 20;
    }
    if args.has("-solo-net") {
        g.solonet = true;
        g.netgame = true;
    }
    g.netdemo_option = args.has("-netdemo");
    // folder for saved games (chapter 12 §4.1)
    if let Some(d) = args.value("-savedir") {
        g.savedir = d;
    }
    let headless = g.nodraw || args.has("-timedemo");
    let record = args.value("-record");
    if let Some(r) = &record {
        let md = args.value("-maxdemo").and_then(|s| s.parse().ok());
        g.record_demo(r, md);
        autostart = true;
    }
    if let Some(name) = demoname {
        g.singledemo = true;
        if args.has("-timedemo") && args.value("-playdemo").is_none() {
            g.timingdemo = true;
        }
        g.defer_play_demo(&name);
    } else if let Some(slot) = args.value("-loadgame") {
        g.pending_load_slot = slot.parse().unwrap_or(0);
        g.gameaction = GameAction::LoadGame;
    } else if autostart || g.netgame {
        g.init_new(skill, episode, map);
    } else {
        g.start_title();
    }
    if record.is_some() {
        g.begin_recording();
    }
    if let Some(t) = std::env::var("IH_SAVETEST").ok().and_then(|s| s.parse().ok()) {
        savegame::save_selftest(&mut g, t);
    }
    let window = !g.nodraw && std::env::var("IH_HEADLESS").is_err();
    let _ = headless;
    crate::frontend::run(g, window);
}

fn run_headless(g: &mut Game) {
    let realtime = !g.timingdemo;
    let start = std::time::Instant::now();
    let mut tics_done: u64 = 0;
    loop {
        if realtime {
            let now = (start.elapsed().as_millis() as u64) * 35 / 1000;
            if now <= tics_done {
                std::thread::sleep(std::time::Duration::from_millis(2));
                continue;
            }
        }
        g.ticker();
        tics_done += 1;
        if g.debug_tics && tics_done % g.debug_every == 0 {
            let p = &g.players[0];
            let (x, y, a) = p.mo.map(|m| (g.mobjs[m].x >> 16, g.mobjs[m].y >> 16, g.mobjs[m].angle >> 24)).unwrap_or((0, 0, 0));
            eprintln!("tic {} lt {} mobjs {} p0 {:?} hp {} pos {},{} ang {} cmd {:?} w {} ammo {:?}", g.gametic, g.leveltime, g.mobjs.len(), p.playerstate, p.health, x, y, a, p.cmd, p.readyweapon, p.ammo);
        }
        if let Some(code) = g.quit {
            std::process::exit(code);
        }
    }
}
