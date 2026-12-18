//! Starting the program (chapter 01 §1, chapter 16 §16.2): command line, game file, patches.
use crate::dehacked::Data;
use crate::game::*;
use crate::res::Resources;
use crate::wad::Wad;
use std::sync::Arc;

pub struct Args {
    pub words: Vec<String>,
}

impl Args {
    pub fn new(raw: Vec<String>) -> Args {
        let mut words = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let w = &raw[i];
            if let Some(f) = w.strip_prefix('@') {
                words.extend(read_response(f));
            } else if w.eq_ignore_ascii_case("-response") && i + 1 < raw.len() {
                words.extend(read_response(&raw[i + 1]));
                i += 1;
            } else {
                words.push(w.clone());
            }
            i += 1;
        }
        if words.len() >= 100 {
            crate::fatal("Too many command line arguments");
        }
        Args { words }
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        self.words.iter().position(|w| w.eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.check(name).is_some()
    }
    pub fn value(&self, name: &str) -> Option<&str> {
        let i = self.check(name)?;
        self.words.get(i + 1).map(|s| s.as_str())
    }
    pub fn values(&self, name: &str) -> Vec<String> {
        match self.check(name) {
            None => vec![],
            Some(i) => self.words[i + 1..].iter().take_while(|w| !w.starts_with('-')).cloned().collect(),
        }
    }
}

fn read_response(f: &str) -> Vec<String> {
    let s = match std::fs::read_to_string(f) {
        Ok(s) => s,
        Err(_) => crate::fatal(&format!("No such response file: {}", f)),
    };
    let mut out = vec![];
    let mut cur = String::new();
    let mut inq = false;
    let mut has = false;
    for c in s.chars() {
        if c == '"' {
            inq = !inq;
            has = true;
            continue;
        }
        if c.is_whitespace() && !inq {
            if has {
                out.push(std::mem::take(&mut cur));
                has = false;
            }
            continue;
        }
        cur.push(c);
        has = true;
    }
    if inq {
        crate::fatal("Quotes unclosed in response file");
    }
    if has {
        out.push(cur);
    }
    out
}

fn find_iwad(args: &Args) -> String {
    let mut dirs: Vec<String> = vec![".".into()];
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
    if let Some(n) = args.value("-iwad") {
        if std::path::Path::new(n).is_file() {
            return n.to_string();
        }
        for d in &dirs {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
        crate::fatal(&format!("IWAD file '{}' not found!", n));
    }
    const NAMES: [&str; 11] = [
        "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad",
    ];
    for d in &dirs {
        for n in NAMES {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
    }
    crate::fatal("Game mode indeterminate.  No IWAD file was found.  Try\nspecifying one with the '-iwad' command line parameter.");
}

/// Builds the game from the command line, ready for the first tic.
pub fn create_game(args: &Args) -> Game {
    let iwad = find_iwad(args);
    let mut wad = Wad::default();
    if let Err(e) = wad.add_file(&iwad) {
        crate::fatal(&e);
    }
    let iwad_lumps = wad.lumps.len();
    let base = std::path::Path::new(&iwad).file_name().unwrap().to_string_lossy().to_ascii_lowercase();
    // §16.2.1
    let (mut mission, chex, hacx) = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => (Mission::Doom2, false, false),
        "plutonia.wad" => (Mission::Plutonia, false, false),
        "tnt.wad" => (Mission::Tnt, false, false),
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => (Mission::Doom, false, false),
        "chex.wad" => (Mission::Doom, true, false),
        "hacx.wad" => (Mission::Doom2, false, true),
        _ => {
            let mut m = None;
            for l in &wad.lumps {
                let n = crate::wad::name_str(&l.name);
                if n == "MAP01" {
                    m = Some(Mission::Doom2);
                    break;
                }
                if n == "E1M1" {
                    m = Some(Mission::Doom);
                    break;
                }
            }
            match m {
                Some(m) => (m, false, false),
                None => crate::fatal("Unknown or invalid IWAD file."),
            }
        }
    };
    let has_lump = |w: &Wad, n: &str| -> bool { w.lumps.iter().enumerate().any(|(i, l)| i > 0 && crate::wad::name_str(&l.name) == n) };
    // §16.2.2
    let mut mode = if mission == Mission::Doom {
        if has_lump(&wad, "E4M1") {
            Mode::Retail
        } else if has_lump(&wad, "E3M1") {
            Mode::Registered
        } else {
            Mode::Shareware
        }
    } else {
        Mode::Commercial
    };
    if mode == Mode::Commercial {
        if let Some(p) = args.value("-pack") {
            mission = match p.to_ascii_lowercase().as_str() {
                "doom2" => Mission::Doom2,
                "tnt" => Mission::Tnt,
                "plutonia" => Mission::Plutonia,
                _ => crate::fatal(&format!("Invalid parameter - '{}'", p)),
            };
        }
    }
    // §16.2.3
    let version = if let Some(v) = args.value("-gameversion") {
        match v {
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
                eprintln!("Supported game versions:\n\t1.2\n\t1.5\n\t1.666\n\t1.7\n\t1.8\n\t1.9\n\thacx\n\tultimate\n\tfinal\n\tfinal2\n\tchex");
                crate::fatal(&format!("Unknown game version '{}'", v))
            }
        }
    } else if chex {
        Version::Chex
    } else if hacx {
        Version::Hacx
    } else if mode == Mode::Retail && mission == Mission::Doom {
        Version::Ultimate
    } else if mission == Mission::Tnt || mission == Mission::Plutonia {
        Version::Final
    } else {
        let mut v = Version::V19;
        for d in ["DEMO1", "DEMO2", "DEMO3"] {
            let idx = wad.lumps.iter().rposition(|l| crate::wad::name_str(&l.name) == d);
            if let Some(i) = idx {
                if i == 0 {
                    continue;
                }
                let b = wad.lumps[i].data[0];
                let r = match b {
                    0..=4 => Some(Version::V12),
                    106 => Some(Version::V1666),
                    107 => Some(Version::V17),
                    108 => Some(Version::V18),
                    109 => Some(Version::V19),
                    _ => None,
                };
                if let Some(r) = r {
                    v = r;
                    break;
                }
            }
        }
        v
    };
    if version < Version::Ultimate && mode == Mode::Retail {
        mode = Mode::Registered;
    }
    if version < Version::Final && (mission == Mission::Tnt || mission == Mission::Plutonia) {
        mission = Mission::Doom2;
    }
    let mut data = Data::new();
    let nodeh = args.has("-nodeh");
    if !nodeh && has_lump(&wad, "FREEDOOM") {
        if let Some(l) = wad.check_num("DEHACKED") {
            let src = wad.lump(l).to_vec();
            data.apply_dehacked(&src, false);
        }
    }
    if !nodeh && hacx {
        if let Some(l) = wad.check_num("DEHACKED") {
            let src = wad.lump(l).to_vec();
            data.apply_dehacked(&src, false);
        }
    }
    // §1.4 added files
    let files = args.values("-file");
    if !files.is_empty() {
        if mode == Mode::Shareware && !base.starts_with("freedoom") {
            crate::fatal("You cannot -file with the shareware version. Register!");
        }
        for f in &files {
            if let Err(e) = wad.add_file(f) {
                eprintln!(" couldn't open {}: {}", f, e);
            }
        }
        if mode == Mode::Registered && !base.starts_with("freedoom") {
            let need = [
                "E2M1", "E2M2", "E2M3", "E2M4", "E2M5", "E2M6", "E2M7", "E2M8", "E2M9", "E3M1", "E3M3", "E3M4", "E3M5", "E3M6", "E3M7", "E3M8", "E3M9",
                "DPHOOF", "BFGGA0", "HEADA1", "CYBRA1", "SPIDA1D1",
            ];
            for n in need {
                if wad.check_num(n).is_none() {
                    crate::fatal("\nThis is not the registered version.");
                }
            }
        }
    }
    // the recording named on the command line is an added lump
    let demo_arg = args.value("-playdemo").or(args.value("-timedemo")).map(|s| s.to_string());
    if let Some(d) = &demo_arg {
        let f = if d.to_ascii_lowercase().ends_with(".lmp") { d.clone() } else { format!("{}.lmp", d) };
        if std::path::Path::new(&f).is_file() {
            let _ = wad.add_file(&f);
        }
    }
    let files_added = wad.lumps.len() > iwad_lumps;
    let wad = Arc::new(wad);
    let res = Arc::new(Resources::new(wad.clone(), files_added));
    let mut g = Game::new(data, wad, res, mode, mission, version);
    g.init_pic_anims();
    g.init_switch_list();
    // options
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    g.devparm = args.has("-devparm");
    if args.has("-altdeath") {
        g.deathmatch = if version == Version::V12 { 1 } else { 2 };
    } else if args.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if let Some(t) = args.value("-timer") {
        g.timelimit = t.parse().unwrap_or(0);
    }
    if args.has("-avg") {
        g.timelimit = 20;
    }
    if let Some(i) = args.check("-turbo") {
        let n = match args.words.get(i + 1) {
            None => 200,
            Some(w) => atoi(w),
        };
        g.turbo_scale = n.clamp(10, 400);
    }
    if let Some(d) = args.value("-dup") {
        let n = atoi(d);
        if n < 1 {
            crate::fatal("-dup: invalid value");
        }
        g.dup = n;
    }
    g.nodraw = args.has("-nodraw");
    if let Some(dir) = args.value("-savedir") {
        g.savedir = dir.to_string();
    }
    let mut startskill = 2;
    let mut startepisode = 1;
    let mut startmap = 1;
    let mut autostart = false;
    if let Some(s) = args.value("-skill") {
        startskill = (s.as_bytes()[0] as i32) - b'1' as i32;
        autostart = true;
    }
    if let Some(e) = args.value("-episode") {
        startepisode = (e.as_bytes()[0] as i32) - b'0' as i32;
        startmap = 1;
        autostart = true;
    }
    if let Some(i) = args.check("-warp") {
        if mode == Mode::Commercial {
            if let Some(m) = args.words.get(i + 1) {
                startmap = atoi(m);
                autostart = true;
            }
        } else if let Some(e) = args.words.get(i + 1) {
            startepisode = (e.as_bytes()[0] as i32) - b'0' as i32;
            startmap = match args.words.get(i + 2) {
                Some(m) if !m.starts_with('-') => (m.as_bytes()[0] as i32) - b'0' as i32,
                _ => 1,
            };
            autostart = true;
        }
    }
    if args.has("-solo-net") {
        g.netgame = true;
    }
    if args.has("-netdemo") {
        g.netdemo = true;
    }
    if let Some(v) = args.value("-view") {
        g.views.view = atoi(v).clamp(0, 3);
    }
    // §1.1 step 5
    if let Some(d) = args.value("-playdemo") {
        g.singledemo = true;
        g.defered_play_demo(&lump_name_of(d));
    } else if let Some(d) = args.value("-timedemo") {
        g.singledemo = true;
        g.timingdemo = true;
        g.defered_play_demo(&lump_name_of(d));
    } else if let Some(s) = args.value("-loadgame") {
        g.loadgame_slot = atoi(s);
        g.gameaction = GameAction::LoadGame;
    } else {
        if let Some(r) = args.value("-record") {
            let maxdemo = args.value("-maxdemo").map(atoi);
            g.record_demo(r, maxdemo);
            autostart = true;
        }
        if autostart || g.netgame {
            g.init_new(startskill, startepisode, startmap);
        } else {
            g.start_title();
        }
    }
    if g.demorecording {
        g.begin_recording();
    }
    g
}

fn lump_name_of(d: &str) -> String {
    let base = std::path::Path::new(d).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let stem = if base.to_ascii_lowercase().ends_with(".lmp") { base[..base.len() - 4].to_string() } else { base };
    stem.to_ascii_uppercase()
}

pub fn atoi(s: &str) -> i32 {
    let s = s.trim();
    let (neg, rest) = if let Some(r) = s.strip_prefix('-') { (true, r) } else { (false, s.strip_prefix('+').unwrap_or(s)) };
    let mut v: i32 = 0;
    for c in rest.bytes() {
        if !c.is_ascii_digit() {
            break;
        }
        v = v.wrapping_mul(10).wrapping_add((c - b'0') as i32);
    }
    if neg {
        -v
    } else {
        v
    }
}

/// Runs the game without window, picture or sound device: one command per tic.
pub fn run_headless(g: &mut Game, max_tics: Option<i64>, mut per_tic: impl FnMut(&mut Game)) {
    let mut n = 0i64;
    loop {

        let cmd = g.build_ticcmd();
        let cp = g.consoleplayer;
        g.netcmds[cp] = cmd;
        g.ticker();
        g.gametic += 1;
        per_tic(g);
        if g.quit_requested {
            break;
        }
        n += 1;
        if let Some(m) = max_tics {
            if n >= m {
                break;
            }
        }
    }
}
