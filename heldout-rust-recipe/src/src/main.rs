//! Ironhell: an engine for the Freedoom game files.
#![allow(non_snake_case, clippy::all)]
mod am;
mod app;
mod cheat;
mod defs;
mod dehacked;
mod display;
mod enemy;
mod finale;
mod fixed;
mod game;
mod hu;
mod info;
mod input;
mod inter;
mod level;
mod livestats;
mod map;
mod menu;
mod mobj;
mod platform;
mod pspr;
mod render;
mod resources;
mod savegame;
mod sound;
mod spec;
mod st;
mod tick;
mod ui;
mod user;
mod v;
mod wad;
mod wi;

use defs::*;
use game::*;

static mut GAME_PTR: *mut Game = std::ptr::null_mut();

/// A fatal error: ends the program with a message. A recording being made is written first.
pub fn fatal(msg: &str) -> ! {
    unsafe {
        let g = GAME_PTR;
        GAME_PTR = std::ptr::null_mut();
        if !g.is_null() { (*g).finish_recording(); (*g).write_wav(); }
    }
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

/// Normal end with a message.
pub fn finish(msg: &str, code: i32) -> ! {
    unsafe {
        let g = GAME_PTR;
        GAME_PTR = std::ptr::null_mut();
        if !g.is_null() { (*g).finish_recording(); (*g).write_wav(); }
    }
    if !msg.is_empty() { println!("{}", msg); }
    std::process::exit(code);
}

pub fn trace_on() -> bool { static T: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *T.get_or_init(|| std::env::var("DOOMRS_TRACE").is_ok()) }

static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
/// 35ths of a second since the program started.
pub fn start_instant() -> std::time::Instant { *START.get_or_init(std::time::Instant::now) }

pub fn now_tics() -> i64 {
    let s = START.get_or_init(std::time::Instant::now);
    (s.elapsed().as_millis() as i64) * 35 / 1000
}

// ------------------------------------------------------------ command line
pub struct Args { pub words: Vec<String> }

impl Args {
    fn expand(raw: Vec<String>) -> Vec<String> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let w = &raw[i];
            let file = if let Some(f) = w.strip_prefix('@') { Some(f.to_string()) }
                else if w.eq_ignore_ascii_case("-response") && i + 1 < raw.len() { i += 1; Some(raw[i].clone()) }
                else { None };
            if let Some(f) = file {
                let text = match std::fs::read(&f) { Ok(t) => t, Err(_) => { eprintln!("No such response file: {}", f); std::process::exit(1) } };
                let text = String::from_utf8_lossy(&text).into_owned();
                let mut cur = String::new();
                let mut inq = false;
                let mut has = false;
                for c in text.chars() {
                    if inq {
                        if c == '"' { inq = false; } else { cur.push(c); }
                    } else if c == '"' { inq = true; has = true; }
                    else if c.is_whitespace() { if has || !cur.is_empty() { out.push(std::mem::take(&mut cur)); has = false; } }
                    else { cur.push(c); }
                }
                if inq { eprintln!("Quotes unclosed in response file '{}'", f); std::process::exit(1); }
                if has || !cur.is_empty() { out.push(cur); }
            } else {
                out.push(w.clone());
            }
            i += 1;
        }
        if out.len() >= 100 { eprintln!("Too many arguments"); std::process::exit(1); }
        out
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        self.words.iter().skip(1).position(|w| w.eq_ignore_ascii_case(name)).map(|p| p + 1)
    }
    pub fn has(&self, name: &str) -> bool { self.check(name).is_some() }
    pub fn value(&self, name: &str) -> Option<String> {
        let p = self.check(name)?;
        self.words.get(p + 1).cloned()
    }
}

fn find_iwad(args: &Args) -> String {
    let mut dirs: Vec<String> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() { dirs.push(d.to_string_lossy().into()); }
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") { dirs.push(d); }
    if let Ok(p) = std::env::var("DOOMWADPATH") { for d in p.split(':') { dirs.push(d.into()); } }
    dirs.push("/usr/share/games/doom".into());
    dirs.push("/usr/local/share/games/doom".into());
    if let Some(name) = args.value("-iwad") {
        if std::path::Path::new(&name).is_file() { return name; }
        for d in &dirs {
            let p = format!("{}/{}", d, name);
            if std::path::Path::new(&p).is_file() { return p; }
        }
        fatal(&format!("IWAD file '{}' not found!", name));
    }
    let names = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"];
    for d in &dirs {
        for n in names {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() { return p; }
        }
    }
    fatal("Game mode indeterminate.  No IWAD file was found.  Try\nspecifying one with the '-iwad' command line parameter.");
}

fn identify(g: &mut Game, iwad: &str, args: &Args) {
    let base = std::path::Path::new(iwad).file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => GameMission::Doom2,
        "plutonia.wad" => GameMission::Plutonia,
        "tnt.wad" => GameMission::Tnt,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => GameMission::Doom,
        "chex.wad" => GameMission::Chex,
        "hacx.wad" => GameMission::Hacx,
        _ => {
            let mut m = None;
            for l in g.wad.lumps.iter() {
                let n = wad::name_str(&l.name);
                if n == "MAP01" { m = Some(GameMission::Doom2); break; }
                if n == "E1M1" { m = Some(GameMission::Doom); break; }
            }
            m.unwrap_or_else(|| fatal("Unknown or invalid IWAD file."))
        }
    };
    let has = |g: &Game, n: &str| matches!(g.wad.check_num(n), Some(i) if i != 0);
    let mut mission = mission;
    let mode = if mission == GameMission::Doom || mission == GameMission::Chex {
        if has(g, "E4M1") { GameMode::Retail } else if has(g, "E3M1") { GameMode::Registered } else { GameMode::Shareware }
    } else {
        if let Some(p) = args.value("-pack") {
            mission = match p.to_lowercase().as_str() {
                "doom2" => GameMission::Doom2,
                "tnt" => GameMission::Tnt,
                "plutonia" => GameMission::Plutonia,
                _ => fatal(&format!("Unknown mission pack name: {}", p)),
            };
        }
        GameMode::Commercial
    };
    let names = [
        ("1.2", GameVersion::V1_2), ("1.5", GameVersion::V1_5), ("1.666", GameVersion::V1_666), ("1.7", GameVersion::V1_7),
        ("1.8", GameVersion::V1_8), ("1.9", GameVersion::V1_9), ("hacx", GameVersion::Hacx), ("ultimate", GameVersion::Ultimate),
        ("final", GameVersion::Final), ("final2", GameVersion::Final2), ("chex", GameVersion::Chex),
    ];
    let version = if let Some(v) = args.value("-gameversion") {
        match names.iter().find(|n| n.0 == v) {
            Some(n) => n.1,
            None => {
                for n in names.iter() { eprintln!("\t{}", n.0); }
                fatal(&format!("Unknown game version '{}'", v));
            }
        }
    } else if mission == GameMission::Chex {
        GameVersion::Chex
    } else if mission == GameMission::Hacx {
        GameVersion::Hacx
    } else if mode == GameMode::Retail && mission == GameMission::Doom {
        GameVersion::Ultimate
    } else if mission == GameMission::Tnt || mission == GameMission::Plutonia {
        GameVersion::Final
    } else {
        let mut v = GameVersion::V1_9;
        for d in ["DEMO1", "DEMO2", "DEMO3"] {
            let i = match g.wad.check_num(d) { Some(i) if i != 0 => i, _ => continue };
            let b = g.wad.lump(i).first().copied().unwrap_or(255);
            let found = match b { 0..=4 => Some(GameVersion::V1_2), 106 => Some(GameVersion::V1_666), 107 => Some(GameVersion::V1_7), 108 => Some(GameVersion::V1_8), 109 => Some(GameVersion::V1_9), _ => None };
            if let Some(f) = found { v = f; break; }
        }
        v
    };
    let mut mode = mode;
    if version == GameVersion::V1_2 && g.opts.deathmatch == 2 { g.opts.deathmatch = 1; }
    if version < GameVersion::Ultimate && mode == GameMode::Retail { mode = GameMode::Registered; }
    if version < GameVersion::Final && (mission == GameMission::Tnt || mission == GameMission::Plutonia) { mission = GameMission::Doom2; }
    g.mission = mission;
    g.mode = mode;
    g.version = version;
}

/// C atoi: optional sign and leading digits, 0 without digits.
fn atoi(s: &str) -> i32 {
    let t = s.trim_start();
    let (neg, t) = match t.as_bytes().first() { Some(b'-') => (true, &t[1..]), Some(b'+') => (false, &t[1..]), _ => (false, t) };
    let mut v: i32 = 0;
    for c in t.bytes() { if !c.is_ascii_digit() { break; } v = v.wrapping_mul(10).wrapping_add((c - b'0') as i32); }
    if neg { v.wrapping_neg() } else { v }
}

fn first_digit(s: &str) -> i32 { s.bytes().next().map(|c| c as i32 - '0' as i32).unwrap_or(0) }

fn main() {
    let _ = now_tics();
    let args = Args { words: Args::expand(std::env::args().collect()) };
    let mut g = Box::new(Game::new());
    unsafe { GAME_PTR = &mut *g as *mut Game; }

    g.ui.hu.show_messages = true;
    // options
    g.opts.nomonsters = args.has("-nomonsters");
    g.opts.respawnparm = args.has("-respawn");
    g.opts.fastparm = args.has("-fast");
    g.opts.devparm = args.has("-devparm");
    g.opts.nodraw = args.has("-nodraw");
    g.opts.solonet = args.has("-solo-net") || args.has("-netdemo");
    g.opts.netgame = args.has("-solo-net");
    g.opts.nocheats = args.has("-nocheats");
    g.opts.shorttics = args.has("-shorttics");
    // side screens (09 §3)
    if args.has("-left") { g.r.viewangleoffset = crate::fixed::ANG90; }
    if args.has("-right") { g.r.viewangleoffset = crate::fixed::ANG270; }
    if args.has("-deathmatch") { g.opts.deathmatch = 1; }
    if args.has("-altdeath") { g.opts.deathmatch = 2; }
    if let Some(v) = args.value("-timer") { g.opts.timelimit = atoi(&v); }
    if args.has("-avg") { g.opts.timelimit = 20; }
    if let Some(p) = args.check("-turbo") {
        let mut scale = 200;
        if let Some(w) = args.words.get(p + 1) { scale = atoi(w); }
        g.opts.turbo = scale.clamp(10, 400);
    }
    if let Some(v) = args.value("-dup") {
        let d: i32 = atoi(&v);
        if d < 1 { fatal("-dup must be at least 1"); }
        g.opts.ticdup = d;
    }
    if let Some(d) = args.value("-savedir") { g.savedir = d; }
    g.load_config(&args);

    let iwad = find_iwad(&args);
    if let Err(e) = g.wad.add_file(&iwad) { fatal(&e); }
    g.iwad_name = iwad.clone();
    identify(&mut g, &iwad, &args);
    if !args.has("-nodeh") && g.wad.check_num("FREEDOOM").is_some() {
        if let Some(l) = g.wad.check_num("DEHACKED") {
            let data = g.wad.lump(l).to_vec();
            let nc = g.opts.nocheats;
            g.apply_dehacked(&data, nc);
        }
    }
    // added files
    let mut files = Vec::new();
    if let Some(p) = args.check("-file") {
        for w in args.words.iter().skip(p + 1) {
            if w.starts_with('-') { break; }
            files.push(w.clone());
        }
    }
    let freedoom = g.wad.check_num("FREEDOOM").is_some();
    if !files.is_empty() && !freedoom {
        if g.mode == GameMode::Shareware { fatal("You cannot -file with the shareware version. Register!"); }
    }
    for f in &files {
        if let Err(e) = g.wad.add_file(f) { fatal(&e); }
    }
    g.wad_file_count = 1 + files.len();
    let mut demo_lump: Option<String> = None;
    for opt in ["-playdemo", "-timedemo"] {
        if let Some(name) = args.value(opt) {
            let fname = if name.to_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
            if std::path::Path::new(&fname).is_file() {
                if let Err(e) = g.wad.add_file(&fname) { fatal(&e); }
                let base = std::path::Path::new(&fname).file_name().unwrap().to_string_lossy().to_string();
                demo_lump = Some(base.split('.').next().unwrap().to_string());
            } else {
                demo_lump = Some(name.clone());
            }
            break;
        }
    }
    if g.mode == GameMode::Registered && !freedoom && !files.is_empty() {
        for n in ["E2M1", "E2M2", "E2M3", "E2M4", "E2M5", "E2M6", "E2M7", "E2M8", "E2M9", "E3M1", "E3M3", "E3M4", "E3M5", "E3M6", "E3M7", "E3M8", "E3M9", "DPHOOF", "BFGGA0", "HEADA1", "CYBRA1", "SPIDA1D1"] {
            if g.wad.check_num(n).is_none() { fatal("This is not the registered version."); }
        }
    }
    g.init_resources();
    g.init_display(&args);

    // what to begin with
    let mut startskill = 2;
    let mut startepisode = 1;
    let mut startmap = 1;
    let mut autostart = false;
    if let Some(v) = args.value("-skill") { startskill = first_digit(&v) - 1; autostart = true; }
    if let Some(v) = args.value("-episode") { startepisode = first_digit(&v); startmap = 1; autostart = true; }
    if let Some(p) = args.check("-warp") {
        if let Some(w) = args.words.get(p + 1) {
            if g.mode == GameMode::Commercial {
                startmap = atoi(w);
            } else {
                startepisode = first_digit(w);
                startmap = 1;
                if let Some(w2) = args.words.get(p + 2) { if !w2.starts_with('-') { startmap = first_digit(w2); } }
            }
            autostart = true;
        }
    }
    if let Some(v) = args.value("-maxdemo") { g.demo_maxsize = (atoi(&v).max(0) as usize) * 1024; }
    if let Some(name) = args.value("-record") {
        g.record_demo(&name);
        autostart = true;
    }
    if args.value("-playdemo").is_some() {
        g.opts.singledemo = true;
        g.defered_play_demo(demo_lump.as_deref().unwrap());
    } else if args.value("-timedemo").is_some() {
        g.opts.timedemo = true;
        g.defered_play_demo(demo_lump.as_deref().unwrap());
    } else if let Some(s) = args.value("-loadgame") {
        g.loadgame_slot = atoi(&s);
        g.gameaction = GameAction::LoadGame;
    } else if autostart || g.opts.netgame {
        g.playeringame[0] = true;
        g.init_new(startskill, startepisode, startmap);
    } else {
        g.start_title();
    }
    if g.demorecording { g.begin_recording(); }
    g.run();
}
