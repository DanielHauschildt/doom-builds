mod assets;
mod bot;
mod cheat;
mod defs;
mod dehacked;
mod enemy;
mod finale;
mod fixed;
mod flow;
mod game;
mod hash;
mod hud;
mod info;
mod inter;
mod map;
mod mobj;
mod pipeline;
mod prof;
mod pspr;
mod render;
mod sight;
mod snap;
mod sound;
mod spec;
mod tables;
mod texts;
mod ui;
mod user;
mod wad;

use defs::*;
use game::{Game, Version};
use std::sync::OnceLock;
use std::time::Instant;

static START: OnceLock<Instant> = OnceLock::new();

/// Time in 35ths of a second since the program started.
pub fn now_tics() -> i64 {
    let s = START.get_or_init(Instant::now);
    (s.elapsed().as_micros() as i64 * 35) / 1_000_000
}

static mut DEMO_ON_FATAL: Option<*mut Game> = None;

/// Fatal error: message, write a recording in progress, end with code 1.
pub fn fatal(msg: &str) -> ! {
    unsafe {
        if let Some(g) = DEMO_ON_FATAL {
            let g = &mut *g;
            if g.demorecording {
                g.write_demo_file();
            }
        }
    }
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

pub struct Args {
    v: Vec<String>,
}

impl Args {
    fn find(&self, name: &str) -> Option<usize> {
        self.v.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.find(name).is_some()
    }
    /// Value after an option, if any.
    pub fn value(&self, name: &str) -> Option<&str> {
        let i = self.find(name)?;
        self.v.get(i + 1).map(|s| s.as_str())
    }
    pub fn values(&self, name: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(i) = self.find(name) {
            for a in &self.v[i + 1..] {
                if a.starts_with('-') {
                    break;
                }
                out.push(a.clone());
            }
        }
        out
    }
}

fn expand_response_files(raw: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut it = raw.into_iter();
    while let Some(a) = it.next() {
        let file = if let Some(f) = a.strip_prefix('@') {
            Some(f.to_string())
        } else if a.eq_ignore_ascii_case("-response") {
            it.next()
        } else {
            None
        };
        match file {
            Some(f) => {
                let text = match std::fs::read_to_string(&f) {
                    Ok(t) => t,
                    Err(_) => fatal(&format!("No such response file: {}", f)),
                };
                let mut word = String::new();
                let mut inq = false;
                let mut have = false;
                for c in text.chars() {
                    if c == '"' {
                        inq = !inq;
                        have = true;
                    } else if c.is_whitespace() && !inq {
                        if have {
                            out.push(std::mem::take(&mut word));
                            have = false;
                        }
                    } else {
                        word.push(c);
                        have = true;
                    }
                }
                if inq {
                    fatal("Quotes unclosed in response file");
                }
                if have {
                    out.push(word);
                }
            }
            None => out.push(a),
        }
    }
    if out.len() >= 100 {
        fatal("too many arguments");
    }
    out
}

fn find_iwad(args: &Args) -> String {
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
    let mut dirs: Vec<String> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.to_string_lossy().into_owned());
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
    for d in ["/usr/share/games/doom", "/usr/local/share/games/doom", "/usr/share/doom"] {
        dirs.push(d.to_string());
    }
    if let Some(name) = args.value("-iwad") {
        if std::path::Path::new(name).is_file() {
            return name.to_string();
        }
        for d in &dirs {
            let p = format!("{}/{}", d, name);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
        fatal(&format!("IWAD file '{}' not found!", name));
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

fn main() {
    START.get_or_init(Instant::now);
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = Args { v: expand_response_files(raw) };

    let iwad = find_iwad(&args);
    let mut wad = wad::Wad::new();
    if !wad.add_file(&iwad) {
        fatal(&format!("could not open {}", iwad));
    }
    let n_iwad_lumps = wad.lumps.len();
    // game by file name, then by contents (chapter 16 §16.2)
    let base = iwad.rsplit('/').next().unwrap_or(&iwad).to_ascii_lowercase();
    let is_doom2 = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" | "plutonia.wad" | "tnt.wad" => true,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" | "chex.wad" | "hacx.wad" => false,
        _ => {
            let mut r = None;
            for l in &wad.lumps {
                if &l.name == b"MAP01\0\0\0" {
                    r = Some(true);
                    break;
                }
                if &l.name == b"E1M1\0\0\0\0" {
                    r = Some(false);
                    break;
                }
            }
            match r {
                Some(x) => x,
                None => fatal("Unknown or invalid IWAD file."),
            }
        }
    };
    let has_lump = |w: &wad::Wad, n: &[u8]| -> bool {
        let un = wad::upper_name(n);
        w.lumps.iter().skip(1).take(n_iwad_lumps.saturating_sub(1)).any(|l| l.name == un)
    };
    let mut gamemode = if is_doom2 {
        GameMode::Commercial
    } else if has_lump(&wad, b"E4M1") {
        GameMode::Retail
    } else if has_lump(&wad, b"E3M1") {
        GameMode::Registered
    } else {
        GameMode::Shareware
    };
    let version = if gamemode == GameMode::Retail {
        Version::Ultimate
    } else {
        let mut v = Version::V19;
        for dn in [b"DEMO1".as_slice(), b"DEMO2", b"DEMO3"] {
            let un = wad::upper_name(dn);
            if let Some(i) = wad.lumps.iter().take(n_iwad_lumps).rposition(|l| l.name == un) {
                if i == 0 || wad.lumps[i].data.is_empty() {
                    continue;
                }
                match wad.lumps[i].data[0] {
                    0..=4 | 106 | 107 | 108 => {
                        eprintln!("warning: game file recordings are from an older version; emulating 1.9");
                        break;
                    }
                    109 => {
                        v = Version::V19;
                        break;
                    }
                    _ => {}
                }
            }
        }
        v
    };
    if version < Version::Ultimate && gamemode == GameMode::Retail {
        gamemode = GameMode::Registered;
    }
    let has_freedoom = wad.lumps.iter().take(n_iwad_lumps).any(|l| &l.name == b"FREEDOOM");
    let dehacked_lump: Option<&'static [u8]> = wad
        .lumps
        .iter()
        .take(n_iwad_lumps)
        .rev()
        .find(|l| &l.name == b"DEHACKED")
        .map(|l| l.data);

    // added files
    let files = args.values("-file");
    if !files.is_empty() && gamemode == GameMode::Shareware && !base.starts_with("freedoom") {
        fatal("You cannot -file with the shareware version. Register!");
    }
    for f in &files {
        wad.add_file(f);
    }
    // recording to play
    let demo_name = args.value("-playdemo").or(args.value("-timedemo")).map(|s| s.to_string());
    let mut demo_lump_name = None;
    if let Some(dn) = &demo_name {
        let lower = dn.to_ascii_lowercase();
        let file = if lower.ends_with(".lmp") { dn.clone() } else { format!("{}.lmp", dn) };
        if std::path::Path::new(&file).is_file() {
            wad.add_file(&file);
            let b = file.rsplit('/').next().unwrap_or(&file);
            demo_lump_name = Some(b.split('.').next().unwrap_or(b).to_string());
        } else {
            demo_lump_name = Some(dn.clone());
        }
    }
    wad.finish();
    let wad: &'static wad::Wad = Box::leak(Box::new(wad));
    let assets: &'static assets::Assets = Box::leak(Box::new(assets::Assets::load(wad, !files.is_empty())));

    let mut g = Box::new(Game::new(wad, assets, gamemode, version));
    unsafe {
        DEMO_ON_FATAL = Some(&mut *g as *mut Game);
    }
    if has_freedoom && !args.has("-nodeh") {
        if let Some(d) = dehacked_lump {
            g.apply_dehacked(d, args.has("-nocheats"));
        }
    }

    // options (chapter 01 §1.2)
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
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
    if args.has("-solo-net") {
        g.netgame = true;
        g.solonet = true;
    }
    let mut autostart = false;
    let mut startskill = 2;
    let mut startepisode = 1;
    let mut startmap = 1;
    if let Some(s) = args.value("-skill") {
        if let Some(c) = s.bytes().next() {
            startskill = c as i32 - b'1' as i32;
            autostart = true;
        }
    }
    if let Some(s) = args.value("-episode") {
        if let Some(c) = s.bytes().next() {
            startepisode = c as i32 - b'0' as i32;
            startmap = 1;
            autostart = true;
        }
    }
    if let Some(i) = args.find("-warp") {
        if let Some(w) = args.v.get(i + 1) {
            if gamemode == GameMode::Commercial {
                startmap = w.parse().unwrap_or(0);
            } else {
                startepisode = w.bytes().next().unwrap_or(b'1') as i32 - b'0' as i32;
                startmap = match args.v.get(i + 2) {
                    Some(m) if !m.starts_with('-') => m.bytes().next().unwrap_or(b'1') as i32 - b'0' as i32,
                    _ => 1,
                };
            }
            autostart = true;
        }
    }
    let nodraw = args.has("-nodraw");
    g.nodrawers = nodraw;
    let threads: usize = args.value("-threads").and_then(|t| t.parse().ok()).unwrap_or(0);

    let timedemo = args.has("-timedemo");
    let playdemo = args.has("-playdemo");
    if timedemo || playdemo {
        let ln = demo_lump_name.unwrap();
        let lump = match wad.check(&ln) {
            Some(l) => l,
            None => fatal(&format!("W_GetNumForName: {} not found!", ln)),
        };
        g.demo_data = wad.data(lump).to_vec();
        g.singledemo = true;
        g.timingdemo = timedemo;
        g.gameaction = GameAction::PlayDemo;
    } else if autostart || g.netgame || args.has("-record") {
        g.d_skill = startskill;
        g.init_new(startskill, startepisode, startmap);
    } else {
        // title loop is not shown without a window; start a game
        g.init_new(startskill, startepisode, startmap);
    }
    if let Some(name) = args.value("-record") {
        g.demo_rec_name = format!("{}.lmp", name);
        if let Some(m) = args.value("-maxdemo") {
            g.demo_maxsize = m.parse::<usize>().unwrap_or(128) * 1024;
        }
        g.begin_recording();
    }

    let timing = args.has("-timing");
    if timing {
        eprintln!("startup done: {:?}", START.get().unwrap().elapsed());
    }
    let statehash = args.has("-statehash");
    let mut cmds = [TicCmd::default(); 4];
    let mut bot = args.value("-bot").map(|t| bot::Bot::new(t.parse().unwrap_or(3000)));
    if let (Some(b), Some(t)) = (bot.as_mut(), args.value("-botthing")) {
        b.thing = t.parse().ok();
    }
    let events = args.has("-events");
    let framehash = args.has("-framehash");
    let dumpdir = args.value("-dumpframes").map(|s| s.to_string());
    let out = pipeline::Output::new(framehash, dumpdir, g.assets.playpal);
    let threads = if threads == 0 { std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(16) } else { threads };
    // Several game instances run the same recording; each makes the pictures of its own stretch
    // of tics and runs the tics before it without pictures (only the display draws).
    let instances: usize = args.value("-instances").and_then(|t| t.parse().ok()).unwrap_or((threads / 4).clamp(1, 8));
    let split = !nodraw && timedemo && threads >= 3 && instances > 1 && !statehash && !events && bot.is_none() && !g.demorecording;
    if split {
        let k = instances.min(threads - 1);
        let painter = pipeline::Painter::new((threads - k).max(2), g.wad, g.assets, g.commercial, out);
        let nplayers = (g.demo_data.get(9..13).map(|h| h.iter().filter(|&&b| b != 0).count()).unwrap_or(1)).max(1);
        // tics until the end mark (or the end of the data)
        let mut ntics = 0usize;
        let mut o = 13usize;
        while o + 4 * nplayers <= g.demo_data.len() && g.demo_data[o] != 0x80 {
            o += 4 * nplayers;
            ntics += 1;
        }
        let est = ntics.max(k) as f64;
        // a tic without picture costs about r of one with
        let r: f64 = std::env::var("SPLITR").ok().and_then(|v| v.parse().ok()).unwrap_or(0.45);
        let t = est * r / (1.0 - (1.0 - r).powi(k as i32));
        let mut bounds = vec![0u64];
        let mut si = 0.0f64;
        for _ in 0..k - 1 {
            si = si * (1.0 - r) + t;
            bounds.push(si as u64);
        }
        bounds.push(u64::MAX);
        let setblocks = painter.setblocks();
        let mut handles = Vec::new();
        for i in 0..k {
            let gi = g.clone();
            let (s0, e0) = (bounds[i], bounds[i + 1]);
            let feeder = painter.feeder().unwrap();
            handles.push(std::thread::spawn(move || run_instance(gi, s0, e0, feeder, setblocks)));
        }
        let mut result = None;
        for h in handles {
            if let Some(r) = h.join().unwrap() {
                result = Some(r);
            }
        }
        let stats = painter.finish();
        if args.has("-renderstats") {
            println!("shadow pixels: objects {} weapon {} below {}", stats.0, stats.1, stats.2);
        }
        if timing {
            eprintln!("loop done: {:?} ({} instances, bounds {:?})", START.get().unwrap().elapsed(), k, &bounds[1..k]);
        }
        if let Some((gt, rt)) = result {
            println!("timed {} gametics in {} realtics", gt, rt);
        }
        return;
    }
    let mut painter = if nodraw { None } else { Some(pipeline::Painter::new(threads, g.wad, g.assets, g.commercial, out)) };
    let mut cache = snap::SnapCache::new();
    let mut first_group = true;
    let pace_start = now_tics();
    let mut paced: u64 = 0;
    let mut t_snap = std::time::Duration::ZERO;
    let mut t_tick = std::time::Duration::ZERO;
    let mut t_submit = std::time::Duration::ZERO;
    let mut last = (GameState::DemoScreen, 0, [PlayerState::Live; 4]);
    loop {
        if events {
            let ps = [g.players[0].playerstate, g.players[1].playerstate, g.players[2].playerstate, g.players[3].playerstate];
            let now = (g.gamestate, g.gamemap, ps);
            if now != last {
                let st: Vec<String> = (0..4).filter(|&i| g.playeringame[i]).map(|i| {
                    let p = &g.players[i];
                    format!("p{} {:?} hp{} k{} i{} s{} w{}", i, p.playerstate, p.health, p.killcount, p.itemcount, p.secretcount, p.readyweapon)
                }).collect();
                println!("tic {} {:?} E{}M{} lt={} {}", g.gametic, g.gamestate, g.gameepisode, g.gamemap, g.leveltime, st.join(" | "));
                last = now;
            }
        }
        if let Some(b) = bot.as_mut() {
            cmds[g.consoleplayer] = g.bot_cmd(b);
        }
        if playdemo && !timedemo {
            // normal speed: one tic per 35th of a second (chapter 12)
            let target = pace_start + paced as i64;
            while now_tics() < target {
                std::thread::sleep(std::time::Duration::from_micros(500));
            }
            paced += 1;
        }
        let tt = Instant::now();
        g.ticker(&cmds);
        t_tick += tt.elapsed();
        if let Some(b) = bot.as_ref() {
            if g.gametic >= b.limit {
                if g.demorecording {
                    g.write_demo_file();
                }
                break;
            }
        }
        if statehash {
            println!("{} {:016x} {:?} lt={} pos={} pb={} hp={} face={} rf={} ri={}", g.gametic, g.state_hash(), g.gamestate, g.leveltime, g.demo_pos, g.demoplayback, g.players[0].health, g.hud.faceindex, g.rng_face, g.rng_inter);
        }
        if g.demo_ended {
            break;
        }
        if first_group {
            first_group = false;
            continue;
        }
        if let Some(p) = painter.as_mut() {
            let t0 = Instant::now();
            let reuse = p.reuse();
            let pic = g.picture(&mut cache, p.setblocks(), reuse, true).unwrap();
            let t1 = Instant::now();
            p.submit(pic);
            t_snap += t1 - t0;
            t_submit += t1.elapsed();
        }
    }
    let stats = painter.map(|p| p.finish());
    prof::report();
    if timing {
        eprintln!("loop done: {:?} (tics {:?}, snapshots {:?}, handing over {:?})", START.get().unwrap().elapsed(), t_tick, t_snap, t_submit);
    }
    if args.has("-renderstats") {
        if let Some((a, b, c)) = stats {
            println!("shadow pixels: objects {} weapon {} below {}", a, b, c);
        }
    }
    if events {
        let st: Vec<String> = (0..4).filter(|&i| g.playeringame[i]).map(|i| {
            let p = &g.players[i];
            format!("p{} {:?} hp{} k{} i{} s{} w{}", i, p.playerstate, p.health, p.killcount, p.itemcount, p.secretcount, p.readyweapon)
        }).collect();
        println!("end {} {:?} E{}M{} lt={} totals k{} i{} s{} {}", g.gametic, g.gamestate, g.gameepisode, g.gamemap, g.leveltime, g.totalkills, g.totalitems, g.totalsecret, st.join(" | "));
    }
    if let Some((gt, rt)) = g.timed_result {
        println!("timed {} gametics in {} realtics", gt, rt);
    }
}


/// One game instance of the split mode: pictures for picture numbers s..e.
fn run_instance(mut g: Box<game::Game>, s: u64, e: u64, mut feeder: pipeline::Feeder, setblocks: i32) -> Option<(i32, i64)> {
    let cmds = [TicCmd::default(); 4];
    let mut cache = snap::SnapCache::new();
    let mut first = true;
    let mut p: u64 = 0;
    loop {
        g.ticker(&cmds);
        if g.demo_ended {
            return if s <= p && p < e { g.timed_result } else { None };
        }
        if first {
            first = false;
            continue;
        }
        if p >= e {
            return None;
        }
        let full = p >= s;
        let reuse = if full { feeder.reuse() } else { None };
        if let Some(pic) = g.picture(&mut cache, setblocks, reuse, full) {
            feeder.submit(p, pic);
        }
        p += 1;
    }
}
