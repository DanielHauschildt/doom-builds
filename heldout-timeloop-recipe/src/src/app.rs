//! Program start shared by the window and the headless runner (chapter 01 §1).
use crate::game::*;
use crate::info::Info;
use crate::wad::Wad;
use std::rc::Rc;

pub struct Args {
    pub words: Vec<String>,
}

impl Args {
    pub fn new(raw: Vec<String>) -> Args {
        let mut words = Vec::new();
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
                let Ok(text) = std::fs::read_to_string(&f) else { crate::fatal(&format!("No such response file: {}", f)) };
                let mut cur = String::new();
                let mut inq = false;
                let mut has = false;
                for c in text.chars() {
                    if c == '"' {
                        inq = !inq;
                        has = true;
                    } else if c.is_whitespace() && !inq {
                        if has {
                            words.push(std::mem::take(&mut cur));
                            has = false;
                        }
                    } else {
                        cur.push(c);
                        has = true;
                    }
                }
                if inq {
                    crate::fatal("Quotes unclosed in response file");
                }
                if has {
                    words.push(cur);
                }
            } else {
                words.push(w.clone());
            }
            i += 1;
        }
        if words.len() >= 100 {
            crate::fatal("Too many words in the command line");
        }
        Args { words }
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        self.words.iter().position(|w| w.eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.check(name).is_some()
    }
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.check(name)?;
        self.words.get(i + 1).cloned()
    }
    pub fn values(&self, name: &str) -> Vec<String> {
        let Some(i) = self.check(name) else { return vec![] };
        self.words[i + 1..].iter().take_while(|w| !w.starts_with('-')).cloned().collect()
    }
}

pub struct Startup {
    pub game: Game,
    pub nodraw: bool,
    pub timedemo: bool,
    pub record_begin: bool,
}

fn find_iwad(args: &Args) -> String {
    let names = [
        "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad",
        "freedoom1.wad", "freedm.wad",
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
        crate::fatal(&format!("IWAD file '{}' not found!", w));
    }
    for d in &dirs {
        for n in names {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
    }
    crate::fatal("Game mode indeterminate. No IWAD file was found.");
}

pub fn startup(raw: Vec<String>) -> Startup {
    let args = Args::new(raw);
    let iwad = find_iwad(&args);
    let mut wad = Wad::new();
    if let Err(e) = wad.add_file(&iwad) {
        crate::fatal(&e);
    }
    // edition and version (chapter 16 for the usual files)
    let base = std::path::Path::new(&iwad).file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let (mode, mut version) = if wad.check_num("MAP01").is_some() {
        (Mode::Commercial, Version::V19)
    } else if wad.check_num("E4M1").is_some() {
        (Mode::Retail, Version::Ultimate)
    } else if wad.check_num("E3M1").is_some() {
        (Mode::Registered, Version::V19)
    } else {
        (Mode::Shareware, Version::V19)
    };
    if let Some(gv) = args.value("-gameversion") {
        version = match gv.as_str() {
            "1.2" => Version::V12,
            "1.5" => Version::V15,
            "1.666" => Version::V1666,
            "1.7" => Version::V17,
            "1.8" => Version::V18,
            "1.9" => Version::V19,
            "ultimate" => Version::Ultimate,
            "final" => Version::Final,
            "final2" => Version::Final2,
            "hacx" => Version::Hacx,
            "chex" => Version::Chex,
            _ => version,
        };
    }
    let mission = if mode == Mode::Commercial {
        if base.contains("plutonia") {
            Mission::Plutonia
        } else if base.contains("tnt") {
            Mission::Tnt
        } else {
            Mission::Doom2
        }
    } else {
        Mission::Doom
    };
    let mut info = Info::new();
    if wad.check_num("FREEDOOM").is_some() && !args.has("-nodeh") {
        if let Some(l) = wad.check_num("DEHACKED") {
            let data = wad.lump(l).to_vec();
            info.apply_dehacked(&data, args.has("-nocheats"));
        }
    }
    // added files
    for f in args.values("-file") {
        if let Err(e) = wad.add_file(&f) {
            crate::fatal(&e);
        }
    }
    // recording given on the command line
    let mut demoname = None;
    let mut timedemo = false;
    let mut singledemo = false;
    for opt in ["-playdemo", "-timedemo"] {
        if let Some(n) = args.value(opt) {
            if demoname.is_none() {
                let file = if n.to_lowercase().ends_with(".lmp") { n.clone() } else { format!("{}.lmp", n) };
                let lumpname = if std::path::Path::new(&file).is_file() {
                    let _ = wad.add_file(&file);
                    std::path::Path::new(&file).file_stem().unwrap().to_string_lossy().to_uppercase()
                } else {
                    n.to_uppercase()
                };
                demoname = Some(lumpname);
                timedemo = opt == "-timedemo";
                singledemo = true;
            }
        }
    }
    let mut g = Game::new(Rc::new(wad), info, mode, version, mission);
    g.singledemo = singledemo;
    g.timingdemo = timedemo;
    g.solonet = args.has("-solo-net") || args.has("-netdemo");
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    g.devparm = args.has("-devparm");
    if args.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if args.has("-altdeath") {
        g.deathmatch = 2;
    }
    if let Some(t) = args.value("-timer") {
        g.timelimit = t.parse().unwrap_or(0);
    }
    if args.has("-avg") {
        g.timelimit = 20;
    }
    if let Some(i) = args.check("-turbo") {
        let scale = match args.words.get(i + 1) {
            None => 200,
            Some(w) => w.parse::<i32>().unwrap_or(0),
        }
        .clamp(10, 400);
        g.forwardmove = [25 * scale / 100, 50 * scale / 100];
        g.sidemove = [24 * scale / 100, 40 * scale / 100];
    }
    if let Some(d) = args.value("-dup") {
        let d: i32 = d.parse().unwrap_or(0);
        if d < 1 {
            crate::fatal("Invalid -dup value");
        }
        g.ticdup = d;
    }
    if let Some(m) = args.value("-maxdemo") {
        g.maxdemo = m.parse::<usize>().unwrap_or(128) * 1024;
    }
    g.shorttics = args.has("-shorttics");
    g.timeloop_disabled = args.has("-notimeloop");
    g.debug_trace = args.has("-trace");
    if let Some(d) = args.value("-savedir") {
        g.savedir = d;
    }
    let mut skill = 2;
    let mut episode = 1;
    let mut map = 1;
    let mut autostart = false;
    if let Some(s) = args.value("-skill") {
        skill = s.chars().next().map(|c| c as i32 - '0' as i32).unwrap_or(1) - 1;
        autostart = true;
    }
    if let Some(e) = args.value("-episode") {
        episode = e.chars().next().map(|c| c as i32 - '0' as i32).unwrap_or(1);
        map = 1;
        autostart = true;
    }
    if let Some(i) = args.check("-warp") {
        if let Some(w) = args.words.get(i + 1) {
            if mode == Mode::Commercial {
                map = w.parse().unwrap_or(1);
            } else {
                episode = w.chars().next().map(|c| c as i32 - '0' as i32).unwrap_or(1);
                map = args
                    .words
                    .get(i + 2)
                    .filter(|w| !w.starts_with('-'))
                    .and_then(|w| w.chars().next())
                    .map(|c| c as i32 - '0' as i32)
                    .unwrap_or(1);
            }
            autostart = true;
        }
    }
    g.playeringame[0] = true;
    let mut record_begin = false;
    if let Some(r) = args.value("-record") {
        g.demorec_name = format!("{}.lmp", r);
        g.demorecording = true;
        g.usergame = false;
        autostart = true;
        record_begin = true;
    }
    if let Some(name) = demoname {
        g.defered_play_demo(&name);
    } else if let Some(slot) = args.value("-loadgame") {
        g.loadgame_name = g.save_game_name(slot.parse().unwrap_or(0));
        g.gameaction = GameAction::LoadGame;
    } else if autostart || g.netgame {
        g.init_new(skill, episode, map);
    } else {
        g.start_title();
    }
    Startup { game: g, nodraw: args.has("-nodraw"), timedemo, record_begin }
}
