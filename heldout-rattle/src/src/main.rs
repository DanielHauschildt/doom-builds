// Hellgate: an engine for the Freedoom IWADs, written in Rattle.
mod defs;
mod automap;
mod config;
mod dehacked;
mod enemy;
mod finale;
mod fixed;
mod game;
mod input;
mod inter;
mod map;
mod maputl;
mod menu;
mod mobj;
mod movers;
mod music;
mod pspr;
mod rdata;
mod render;
mod saveg;
mod setup;
mod sight;
mod sound;
mod spec;
mod sys;
mod tables;
mod ui;
mod user;
mod wad;
mod wi;

use game::*;

pub fn fatal(msg: &str) -> ! {
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

pub fn quit_with(msg: &str, code: i32) -> ! {
    if msg.len() > 0 {
        println!("{}", msg);
    }
    std::process::exit(code);
}

pub struct Args {
    pub v: Vec<String>,
}

impl Args {
    pub fn check(&self, name: &str) -> usize {
        for i in 1..self.v.len() {
            if self.v[i].eq_ignore_ascii_case(name) {
                return i;
            }
        }
        0
    }
    // index of option that has at least n following words
    pub fn check_n(&self, name: &str, n: usize) -> usize {
        let i = self.check(name);
        if i > 0 && i + n < self.v.len() {
            i
        } else {
            0
        }
    }
    pub fn val(&self, name: &str) -> Option<String> {
        let i = self.check_n(name, 1);
        if i > 0 {
            Some(self.v[i + 1].clone())
        } else {
            None
        }
    }
}

fn split_words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = text.as_bytes();
    let mut i = 0;
    while i < b.len() {
        while i < b.len() && (b[i] == b' ' || b[i] == b'\t' || b[i] == b'\n' || b[i] == b'\r') {
            i += 1;
        }
        if i >= b.len() {
            break;
        }
        if b[i] == b'"' {
            let start = i + 1;
            let mut j = start;
            while j < b.len() && b[j] != b'"' {
                j += 1;
            }
            if j >= b.len() {
                fatal("Quotes unclosed in response file");
            }
            out.push(String::from_utf8_lossy(&b[start..j]).to_string());
            i = j + 1;
        } else {
            let start = i;
            while i < b.len() && !(b[i] == b' ' || b[i] == b'\t' || b[i] == b'\n' || b[i] == b'\r') {
                i += 1;
            }
            out.push(String::from_utf8_lossy(&b[start..i]).to_string());
        }
    }
    out
}

fn expand_args(raw: Vec<String>) -> Vec<String> {
    let mut v = raw;
    let mut i = 1;
    while i < v.len() {
        let w = v[i].clone();
        let file = if w.starts_with('@') {
            Some((w[1..].to_string(), 1))
        } else if w.eq_ignore_ascii_case("-response") && i + 1 < v.len() {
            Some((v[i + 1].clone(), 2))
        } else {
            None
        };
        match file {
            Some((f, n)) => {
                let text = match std::fs::read(&f) {
                    Ok(d) => String::from_utf8_lossy(&d).to_string(),
                    Err(_) => fatal(&format!("No such response file: {}", f)),
                };
                let words = split_words(&text);
                let mut nv: Vec<String> = Vec::new();
                for k in 0..i {
                    nv.push(v[k].clone());
                }
                for w2 in words.iter() {
                    nv.push(w2.clone());
                }
                for k in i + n..v.len() {
                    nv.push(v[k].clone());
                }
                if nv.len() >= 100 {
                    fatal("Too many arguments in response file");
                }
                v = nv;
                i += words.len();
            }
            None => i += 1,
        }
    }
    v
}

fn file_exists(p: &str) -> bool {
    std::fs::metadata(p).is_ok()
}

fn search_dirs(argv0: &str) -> Vec<String> {
    let mut d = vec![".".to_string()];
    if let Some(pos) = argv0.rfind('/') {
        d.push(argv0[..pos].to_string());
    }
    if let Ok(x) = std::env::var("DOOMWADDIR") {
        d.push(x);
    }
    if let Ok(x) = std::env::var("DOOMWADPATH") {
        for p in x.split(':') {
            d.push(p.to_string());
        }
    }
    for s in ["/usr/local/share/games/doom", "/usr/share/games/doom", "/usr/local/share/doom", "/usr/share/doom"].iter() {
        d.push(s.to_string());
    }
    d
}

fn find_iwad(args: &Args) -> String {
    let dirs = search_dirs(&args.v[0]);
    if let Some(name) = args.val("-iwad") {
        if file_exists(&name) && !std::fs::metadata(&name).map(|m| m.is_dir()).unwrap_or(false) {
            return name;
        }
        for d in dirs.iter() {
            let p = format!("{}/{}", d, name);
            if file_exists(&p) {
                return p;
            }
        }
        fatal(&format!("IWAD file '{}' not found!", name));
    }
    let names = [
        "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad",
    ];
    for d in dirs.iter() {
        for n in names.iter() {
            let p = format!("{}/{}", d, n);
            if file_exists(&p) {
                return p;
            }
        }
    }
    fatal("Game mode indeterminate.  No IWAD file was found.  Try\nspecifying one with the '-iwad' command line parameter.");
}

fn base_name(p: &str) -> String {
    match p.rfind('/') {
        Some(i) => p[i + 1..].to_string(),
        None => p.to_string(),
    }
}

fn identify(g: &mut Game, args: &Args, iwad: &str) {
    let bn = base_name(iwad).to_lowercase();
    let mut is_doom2 = false;
    let mut mission = -1;
    match bn.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => {
            mission = MISSION_DOOM2;
        }
        "plutonia.wad" => mission = MISSION_PLUTONIA,
        "tnt.wad" => mission = MISSION_TNT,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => mission = MISSION_DOOM,
        "chex.wad" => mission = MISSION_CHEX,
        "hacx.wad" => mission = MISSION_HACX,
        _ => {}
    }
    if mission < 0 {
        for i in 0..g.wad.num_lumps() {
            let n = g.wad.lumps[i].name;
            let s = wad::name_str(&n);
            if s == "MAP01" {
                mission = MISSION_DOOM2;
                break;
            }
            if s == "E1M1" {
                mission = MISSION_DOOM;
                break;
            }
        }
        if mission < 0 {
            fatal("Unknown or invalid IWAD file.");
        }
    }
    let present = |g: &Game, n: &str| g.wad.check_num_for_name(n) > 0;
    if mission == MISSION_DOOM || mission == MISSION_CHEX {
        if present(g, "E4M1") {
            g.gamemode = RETAIL;
        } else if present(g, "E3M1") {
            g.gamemode = REGISTERED;
        } else {
            g.gamemode = SHAREWARE;
        }
    } else {
        g.gamemode = COMMERCIAL;
        is_doom2 = true;
        if let Some(p) = args.val("-pack") {
            match p.to_lowercase().as_str() {
                "doom2" => mission = MISSION_DOOM2,
                "tnt" => mission = MISSION_TNT,
                "plutonia" => mission = MISSION_PLUTONIA,
                _ => fatal(&format!("Invalid parameter - '{}'", p)),
            }
        }
    }
    let _ = is_doom2;
    g.gamemission = mission;
    let names = ["1.2", "1.5", "1.666", "1.7", "1.8", "1.9", "hacx", "ultimate", "final", "final2", "chex"];
    if let Some(v) = args.val("-gameversion") {
        let mut found = -1;
        for (i, n) in names.iter().enumerate() {
            if *n == v.as_str() {
                found = i as i32 + 1;
            }
        }
        if found < 0 {
            eprintln!("Supported game versions:");
            for n in names.iter() {
                eprintln!("\t{}", n);
            }
            fatal(&format!("Unknown game version '{}'", v));
        }
        g.gameversion = found;
    } else if mission == MISSION_CHEX {
        g.gameversion = EXE_CHEX;
    } else if mission == MISSION_HACX {
        g.gameversion = EXE_HACX;
    } else if g.gamemode == SHAREWARE || g.gamemode == REGISTERED || mission == MISSION_DOOM2 {
        g.gameversion = EXE_1_9;
        for dn in ["DEMO1", "DEMO2", "DEMO3"].iter() {
            let l = g.wad.check_num_for_name(dn);
            if l <= 0 {
                continue;
            }
            let d = g.wad.lump(l as usize);
            if d.len() == 0 {
                continue;
            }
            let v = match d[0] {
                0..=4 => EXE_1_2,
                106 => EXE_1_666,
                107 => EXE_1_7,
                108 => EXE_1_8,
                109 => EXE_1_9,
                _ => -1,
            };
            if v >= 0 {
                g.gameversion = v;
                break;
            }
        }
    } else if mission == MISSION_DOOM {
        g.gameversion = EXE_ULTIMATE;
    } else {
        g.gameversion = EXE_FINAL;
    }
    if g.gameversion < EXE_ULTIMATE && g.gamemode == RETAIL {
        g.gamemode = REGISTERED;
    }
    if g.gameversion < EXE_FINAL && (g.gamemission == MISSION_TNT || g.gamemission == MISSION_PLUTONIA) {
        g.gamemission = MISSION_DOOM2;
    }
}

fn first_digit(s: &str) -> i32 {
    match s.bytes().next() {
        Some(c) => c as i32 - b'0' as i32,
        None => 0,
    }
}

fn atoi(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i32 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v.wrapping_mul(10).wrapping_add((b[i] - b'0') as i32);
        i += 1;
    }
    if neg {
        -v
    } else {
        v
    }
}

fn demo_lump_name(arg: &str) -> String {
    let b = base_name(arg);
    let stem = match b.find('.') {
        Some(i) => b[..i].to_string(),
        None => b,
    };
    let mut s = stem.to_uppercase();
    s.truncate(8);
    s
}

fn main() {
    let raw: Vec<String> = std::env::args().collect();
    let args = Args { v: expand_args(raw) };

    let iwad = find_iwad(&args);
    let mut w = wad::Wad::new();
    if !w.add_file(&iwad) {
        fatal(&format!("Could not open {}", iwad));
    }
    let mut g = Game::new(w);
    g.iwadname = iwad.clone();
    identify(&mut g, &args, &iwad);
    if g.gameversion == EXE_1_2 && args.check("-altdeath") > 0 {
        // handled below: altdeath becomes deathmatch
    }
    g.init_patch_defaults();
    if args.check("-nodeh") == 0 {
        if g.wad.check_num_for_name("FREEDOOM") >= 0 {
            let l = g.wad.check_num_for_name("DEHACKED");
            if l >= 0 {
                let d = g.wad.lump(l as usize).to_vec();
                g.apply_dehacked(&d, args.check("-nocheats") > 0);
            }
        }
        if g.gameversion == EXE_HACX {
            let l = g.wad.check_num_for_name("DEHACKED");
            if l >= 0 {
                let d = g.wad.lump(l as usize).to_vec();
                g.apply_dehacked(&d, args.check("-nocheats") > 0);
            }
        }
        if g.gameversion == EXE_CHEX || g.gameversion == EXE_1_2 {
            let n = if g.gameversion == EXE_CHEX { "chex.deh" } else { "doom12.deh" };
            let mut found = false;
            let mut dirs = vec![match iwad.rfind('/') {
                Some(i) => iwad[..i].to_string(),
                None => ".".to_string(),
            }];
            for d in search_dirs(&args.v[0]) {
                dirs.push(d);
            }
            for d in dirs.iter() {
                let p = format!("{}/{}", d, n);
                if let Ok(data) = std::fs::read(&p) {
                    g.apply_dehacked(&data, args.check("-nocheats") > 0);
                    found = true;
                    break;
                }
            }
            if !found {
                fatal(&format!("{} not found; this game version can't be emulated without it", n));
            }
        }
    }

    // added files
    let fi = args.check("-file");
    if fi > 0 {
        let freedoom = g.wad.check_num_for_name("FREEDOOM") >= 0;
        if !freedoom && g.gamemode == SHAREWARE {
            fatal("You cannot -file with the shareware version. Register!");
        }
        let mut k = fi + 1;
        while k < args.v.len() && !args.v[k].starts_with('-') {
            if !g.wad.add_file(&args.v[k]) {
                eprintln!(" couldn't open {}", args.v[k]);
            }
            k += 1;
        }
    }
    // demo file
    let mut demo_arg: Option<String> = None;
    let pd = args.check_n("-playdemo", 1);
    let td = args.check_n("-timedemo", 1);
    if pd > 0 {
        demo_arg = Some(args.v[pd + 1].clone());
    } else if td > 0 {
        demo_arg = Some(args.v[td + 1].clone());
    }
    if let Some(ref d) = demo_arg {
        let file = if d.to_lowercase().ends_with(".lmp") { d.clone() } else { format!("{}.lmp", d) };
        if file_exists(&file) {
            g.wad.add_file(&file);
        }
    }

    // options
    g.nomonsters = args.check("-nomonsters") > 0;
    g.respawnparm = args.check("-respawn") > 0;
    g.fastparm = args.check("-fast") > 0;
    g.io.solo_net = args.check("-solo-net") > 0 || args.check("-netdemo") > 0;
    g.io.log_events = args.check("-logevents") > 0;
    if args.check("-deathmatch") > 0 {
        g.deathmatch = 1;
    }
    if args.check("-altdeath") > 0 {
        g.deathmatch = if g.gameversion == EXE_1_2 { 1 } else { 2 };
    }
    let mut startskill = SK_MEDIUM;
    let mut startepisode = 1;
    let mut startmap = 1;
    let mut autostart = false;
    if let Some(s) = args.val("-skill") {
        startskill = first_digit(&s) - 1;
        autostart = true;
    }
    if let Some(s) = args.val("-episode") {
        startepisode = first_digit(&s);
        startmap = 1;
        autostart = true;
    }
    if let Some(s) = args.val("-timer") {
        if g.deathmatch != 0 {
            g.timelimit = atoi(&s);
        }
    }
    if args.check("-avg") > 0 && g.deathmatch != 0 {
        g.timelimit = 20;
    }
    let wp = args.check("-warp");
    if wp > 0 && wp + 1 < args.v.len() {
        if g.gamemode == COMMERCIAL {
            startmap = atoi(&args.v[wp + 1]);
        } else {
            startepisode = first_digit(&args.v[wp + 1]);
            if wp + 2 < args.v.len() && !args.v[wp + 2].starts_with('-') {
                startmap = first_digit(&args.v[wp + 2]);
            } else {
                startmap = 1;
            }
        }
        autostart = true;
    }
    if g.timelimit > 0 {
        g.level_timer = true;
        g.level_time_count = g.timelimit * 35 * 60;
    }
    let tb = args.check("-turbo");
    if tb > 0 {
        let mut scale = 200;
        if tb + 1 < args.v.len() {
            scale = atoi(&args.v[tb + 1]);
        }
        if scale < 10 {
            scale = 10;
        }
        if scale > 400 {
            scale = 400;
        }
        g.io.turbo = scale;
    }
    if let Some(s) = args.val("-maxdemo") {
        g.demo_maxsize = (atoi(&s).max(0) as usize) * 1024;
    }
    g.nodrawers = args.check("-nodraw") > 0;
    g.io.devparm = args.check("-devparm") > 0;
    g.io.playdemo_parm = pd > 0;

    g.init_data();
    g.init_spec_tables();
    g.init_subsystems(&args);
    if let Some(v) = args.val("-musicwav") {
        g.music_wav_option(&v);
    }

    // what to begin with
    g.playeringame[0] = true;
    g.consoleplayer = 0;
    let rec = args.check_n("-record", 1);
    if rec > 0 {
        let n = args.v[rec + 1].clone();
        g.record_demo(&n);
        autostart = true;
    }
    if pd > 0 {
        g.singledemo = true;
        g.defered_play_demo(&demo_lump_name(&args.v[pd + 1]));
    } else if td > 0 {
        g.singledemo = true;
        g.timingdemo = true;
        g.io.singletics = true;
        g.defered_play_demo(&demo_lump_name(&args.v[td + 1]));
    } else {
        let lg = args.check_n("-loadgame", 1);
        if lg > 0 {
            g.loadgame_name = g.save_game_name(first_digit(&args.v[lg + 1]));
            g.gameaction = GA_LOADGAME;
        } else if autostart || g.netgame {
            g.init_new(startskill, startepisode, startmap);
        } else {
            g.start_title();
        }
    }
    if g.demorecording {
        g.begin_recording();
    }
    g.main_loop();
}
