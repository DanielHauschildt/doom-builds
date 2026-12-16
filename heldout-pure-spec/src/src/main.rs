//! An engine for the game described in the specification: start, options, checking modes.
#![allow(clippy::too_many_arguments, clippy::collapsible_else_if, clippy::needless_range_loop)]
mod automap;
mod cheat;
mod config;
mod deh;
mod display;
mod enemy;
mod finale;
mod fixed;
mod game;
mod hash;
mod hud;
mod input;
mod inter;
mod intermission;
mod level;
mod map;
mod menu;
mod mobj;
mod player;
mod render;
mod save;
mod sound;
mod specials;
mod status;
mod tables;
mod textures;
mod wad;
mod window;

use game::*;
use std::collections::HashMap;
use std::io::Write;
use std::sync::Mutex;

// ---- recordings being written ----
struct Recording { path: String, data: Vec<u8>, max: usize }
static RECORDING: Mutex<Option<Recording>> = Mutex::new(None);

pub fn record_start(name: &str, max: usize, header: &[u8]) {
    *RECORDING.lock().unwrap() = Some(Recording { path: format!("{}.lmp", name), data: header.to_vec(), max });
}
/// false if there is no room left.
pub fn record_cmd(c: &[u8; 4]) -> bool {
    match RECORDING.lock().unwrap().as_mut() {
        Some(r) if r.data.len() + 16 <= r.max => {
            r.data.extend_from_slice(c);
            true
        }
        _ => false,
    }
}
pub fn record_finish() {
    if let Ok(mut r) = RECORDING.lock() {
        if let Some(mut r) = r.take() {
            r.data.push(0x80);
            match std::fs::write(&r.path, &r.data) {
                Ok(()) => println!("Demo {} recorded", r.path),
                Err(e) => eprintln!("{}: {}", r.path, e),
            }
        }
    }
}

/// Ends the program with a message.
pub fn fatal(msg: &str) -> ! {
    record_finish();
    let _ = std::io::stdout().flush();
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

// ---- command line ----
pub struct Args(Vec<String>);
impl Args {
    fn read() -> Args {
        let mut v: Vec<String> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
        let mut i = 1;
        while i < v.len() {
            let (name, n) = if v[i].len() > 1 && v[i].starts_with('@') {
                (v[i][1..].to_string(), 1)
            } else if v[i].eq_ignore_ascii_case("-response") && i + 1 < v.len() {
                (v[i + 1].clone(), 2)
            } else {
                i += 1;
                continue;
            };
            let t = std::fs::read(&name).unwrap_or_else(|_| fatal(&format!("No such response file: {}", name)));
            let words = split_words(&String::from_utf8_lossy(&t));
            let len = words.len();
            v.splice(i..i + n, words);
            i += len;
            if v.len() >= 100 {
                fatal("Too many arguments in response file");
            }
        }
        Args(v)
    }
    fn pos(&self, name: &str) -> Option<usize> {
        self.0.iter().skip(1).position(|a| a.eq_ignore_ascii_case(name)).map(|p| p + 1)
    }
    pub fn has(&self, name: &str) -> bool {
        self.pos(name).is_some()
    }
    /// The word after an option.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.nth(name, 1)
    }
    fn nth(&self, name: &str, n: usize) -> Option<&str> {
        self.pos(name).and_then(|p| self.0.get(p + n)).map(|s| s.as_str())
    }
    fn num(&self, name: &str) -> Option<i32> {
        self.value(name).map(atoi)
    }
}
fn split_words(t: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut it = t.chars().peekable();
    loop {
        while it.next_if(|c| c.is_whitespace()).is_some() {}
        match it.peek() {
            None => return v,
            Some('"') => {
                it.next();
                let mut w = String::new();
                loop {
                    match it.next() {
                        None => fatal("Quotes unclosed in response file"),
                        Some('"') => break,
                        Some(c) => w.push(c),
                    }
                }
                v.push(w);
            }
            _ => {
                let mut w = String::new();
                while let Some(c) = it.next_if(|c| !c.is_whitespace()) {
                    w.push(c);
                }
                v.push(w);
            }
        }
    }
}
pub fn atoi(s: &str) -> i32 {
    let s = s.trim_start();
    let (neg, d) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let mut v = 0i32;
    for c in d.bytes().take_while(|c| c.is_ascii_digit()) {
        v = v.wrapping_mul(10).wrapping_add((c - b'0') as i32);
    }
    if neg { -v } else { v }
}
fn digit(s: &str) -> i32 {
    s.bytes().next().unwrap_or(0) as i32 - '0' as i32
}

// ---- the game file ----
fn find_file(name: &str) -> Option<String> {
    if std::path::Path::new(name).is_file() {
        return Some(name.to_string());
    }
    let mut dirs: Vec<String> = vec![".".into()];
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_string_lossy().into_owned())) {
        dirs.push(d);
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d);
    }
    if let Ok(d) = std::env::var("DOOMWADPATH") {
        dirs.extend(d.split(':').map(|s| s.to_string()));
    }
    for d in ["/usr/share/games/doom", "/usr/local/share/games/doom", "/usr/share/doom", "/usr/local/share/doom"] {
        dirs.push(d.into());
    }
    for d in dirs {
        for n in [name.to_string(), name.to_lowercase(), name.to_uppercase()] {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return Some(p);
            }
        }
    }
    None
}
const IWADS: &[(&str, &str)] = &[
    ("doom2.wad", "doom2"), ("plutonia.wad", "plutonia"), ("tnt.wad", "tnt"), ("doom.wad", "doom"), ("doom1.wad", "doom"),
    ("doom2f.wad", "doom2"), ("chex.wad", "chex"), ("hacx.wad", "hacx"), ("freedoom2.wad", "doom2"), ("freedoom1.wad", "doom"),
    ("freedm.wad", "doom2"),
];

fn identify(w: &wad::Wad, path: &str, args: &Args) -> (Edition, Mission, i32) {
    let base = path.rsplit('/').next().unwrap().to_ascii_lowercase();
    let mut kind = IWADS.iter().find(|i| i.0 == base).map(|i| i.1).unwrap_or_else(|| {
        for l in &w.lumps {
            if l.name == wad::name8("MAP01") {
                return "doom2";
            }
            if l.name == wad::name8("E1M1") {
                return "doom";
            }
        }
        fatal("Unknown or invalid IWAD file.")
    });
    let has = |n: &str| w.find(n).is_some_and(|l| l > 0);
    let mut edition = Edition::Commercial;
    if kind == "doom" || kind == "chex" {
        edition = if has("E4M1") { Edition::Retail } else if has("E3M1") { Edition::Registered } else { Edition::Shareware };
    } else if let Some(p) = args.value("-pack") {
        kind = match p.to_ascii_lowercase().as_str() {
            "doom2" => "doom2",
            "tnt" => "tnt",
            "plutonia" => "plutonia",
            _ => fatal(&format!("Unknown mission pack name: {}", p)),
        };
    }
    let version = if let Some(v) = args.value("-gameversion") {
        match v {
            "1.5" => V15,
            "1.666" => V1666,
            "1.7" => V17,
            "1.8" => V18,
            "1.9" => V19,
            "ultimate" => VULT,
            "final" => VFINAL,
            "final2" => VFINAL2,
            "1.2" | "hacx" | "chex" => fatal(&format!("the game version {} is not supported", v)),
            _ => {
                println!("Supported game versions:\n1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex");
                fatal(&format!("Unknown game version '{}'", v));
            }
        }
    } else {
        match (kind, edition) {
            ("chex", _) => fatal("Chex Quest is not supported"),
            ("hacx", _) => fatal("Hacx is not supported"),
            ("tnt" | "plutonia", _) => VFINAL,
            (_, Edition::Retail) => VULT,
            _ => {
                let mut v = V19;
                for d in ["DEMO1", "DEMO2", "DEMO3"] {
                    let l = match w.find(d) {
                        Some(l) if l > 0 => l,
                        _ => continue,
                    };
                    v = match w.data(l).first() {
                        Some(0..=4) => fatal("Doom 1.2 is not supported"),
                        Some(106) => V1666,
                        Some(107) => V17,
                        Some(108) => V18,
                        Some(109) => V19,
                        _ => continue,
                    };
                    break;
                }
                v
            }
        }
    };
    if version < VULT && edition == Edition::Retail {
        edition = Edition::Registered;
    }
    let mut mission = match kind {
        "doom" | "chex" => Mission::Doom,
        "tnt" => Mission::Tnt,
        "plutonia" => Mission::Plutonia,
        _ => Mission::Doom2,
    };
    if version < VFINAL && (mission == Mission::Tnt || mission == Mission::Plutonia) {
        mission = Mission::Doom2;
    }
    (edition, mission, version)
}

/// Options of the checking modes (spec chapter 14 section 5).
struct Check {
    statehash: Option<std::io::BufWriter<std::fs::File>>,
    statedump: Option<i32>,
    dumpname: String,
    maxtics: Option<i32>,
    framedump: Option<(i32, String)>,
    videoout: Option<std::io::BufWriter<std::fs::File>>,
    audioout: Option<(String, Vec<i16>)>,
}

fn create(path: &str) -> std::io::BufWriter<std::fs::File> {
    match std::fs::File::create(path) {
        Ok(f) => std::io::BufWriter::with_capacity(1 << 20, f),
        Err(e) => fatal(&format!("cannot write {}: {}", path, e)),
    }
}
fn put(f: &mut std::io::BufWriter<std::fs::File>, d: &[u8]) {
    if let Err(e) = f.write_all(d) {
        fatal(&format!("writing failed: {}", e));
    }
}

fn run() {
    let args = Args::read();
    let path = match args.value("-iwad") {
        Some(n) => find_file(n).unwrap_or_else(|| fatal(&format!("IWAD file '{}' not found!", n))),
        None => IWADS.iter().find_map(|i| find_file(i.0)).unwrap_or_else(|| fatal("Game mode indeterminate. No IWAD file was found.")),
    };
    let mut w = wad::Wad::default();
    if !w.add_file(&path) {
        fatal(&format!("cannot read {}", path));
    }
    let (edition, mission, version) = identify(&w, &path, &args);
    let freedoom = w.find("FREEDOOM").is_some();
    let patch = if freedoom && !args.has("-nodeh") { w.find("DEHACKED").map(|l| w.data(l).to_vec()) } else { None };

    // checking modes
    let mut check = Check {
        statehash: args.value("-statehash").map(create),
        statedump: args.num("-statedump"),
        dumpname: args.value("-statehash").unwrap_or("state").to_string(),
        maxtics: args.num("-maxtics"),
        framedump: args.nth("-framedump", 2).map(|f| (args.num("-framedump").unwrap(), f.to_string())),
        videoout: args.value("-videoout").map(create),
        audioout: args.value("-audioout").map(|p| (p.to_string(), Vec::new())),
    };
    let nodraw = args.has("-nodraw");
    let checking = check.statehash.is_some()
        || check.statedump.is_some()
        || check.maxtics.is_some()
        || check.framedump.is_some()
        || check.videoout.is_some()
        || check.audioout.is_some()
        || nodraw;

    // settings
    let mut cfg = config::Config::default();
    if !checking {
        let p = args.value("-config").map(|s| s.to_string()).or_else(|| {
            let base = std::env::var("XDG_CONFIG_HOME").ok().or_else(|| std::env::var("HOME").ok().map(|h| h + "/.config"));
            base.map(|b| b + "/doom-rs/default.cfg")
        });
        if let Some(p) = p {
            cfg.load(&p);
        }
    }
    if let Some(n) = args.num("-screenblocks") {
        cfg.set("screenblocks", n.clamp(3, 11));
    }
    if let Some(n) = args.num("-detail") {
        cfg.set("detaillevel", (n != 0) as i32);
    }

    // added files
    if let Some(p) = args.pos("-file") {
        let files: Vec<String> = args.0[p + 1..].iter().take_while(|a| !a.starts_with('-')).cloned().collect();
        if !files.is_empty() && !freedoom {
            if edition == Edition::Shareware {
                fatal("You cannot -file with the shareware version. Register!");
            }
            if edition == Edition::Registered {
                let mut need: Vec<String> = (1..=9).map(|m| format!("E2M{}", m)).collect();
                need.extend((1..=9).filter(|&m| m != 2).map(|m| format!("E3M{}", m)));
                need.extend(["DPHOOF", "BFGGA0", "HEADA1", "CYBRA1", "SPIDA1D1"].map(String::from));
                if need.iter().any(|n| w.find(n).is_none()) {
                    fatal("This is not the registered version.");
                }
            }
        }
        for f in files {
            let f = find_file(&f).unwrap_or(f);
            w.add_file(&f);
        }
    }
    let timing = args.value("-playdemo").is_none() && args.value("-timedemo").is_some();
    let mut demoname = None;
    if let Some(n) = args.value("-playdemo").or(args.value("-timedemo")) {
        let file = if n.to_ascii_lowercase().ends_with(".lmp") { n.to_string() } else { format!("{}.lmp", n) };
        let mut lump = n.to_string();
        if std::path::Path::new(&file).is_file() && w.add_file(&file) {
            lump = String::from_utf8_lossy(&w.lumps.last().unwrap().name).trim_end_matches('\0').to_string();
        }
        demoname = Some(lump);
    }

    let savedir = match args.value("-savedir") {
        Some(d) => format!("{}/", d.trim_end_matches('/')),
        None if checking => String::new(),
        None => std::env::var("HOME").map(|h| h + "/.local/share/doom-rs/").unwrap_or_default(),
    };
    if !savedir.is_empty() {
        let _ = std::fs::create_dir_all(&savedir);
    }
    let params = Params {
        respawn: args.has("-respawn"),
        fast: args.has("-fast"),
        nomonsters: args.has("-nomonsters"),
        solonet: args.has("-solo-net") || args.has("-netdemo"),
        nodraw,
        devparm: args.has("-devparm"),
        timer: if args.has("-avg") { 20 } else { args.num("-timer").unwrap_or(0) },
        shorttics: args.has("-shorttics"),
        savedir,
        pitchshift: cfg.num("snd_pitchshift") != 0,
    };
    let tex = textures::Textures::load(&w, edition);
    let mut g = Game::create(w, tex, edition, mission, version, params, cfg);
    g.cheats.locked = args.has("-nocheats");
    if patch.is_some() {
        let l = g.wad.find("DEHACKED").unwrap();
        g.apply_patch(l);
    }
    g.snd.enabled = !nodraw && !args.has("-nosound") && !args.has("-nosfx");
    let n = g.cfg.num("snd_channels");
    g.set_channels(n);
    if let Some(p) = args.pos("-turbo") {
        let n = args.0.get(p + 1).map_or(200, |a| atoi(a)).clamp(10, 400);
        for s in g.input.turbo.iter_mut() {
            *s = *s * n / 100;
        }
    }
    if args.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if args.has("-altdeath") {
        g.deathmatch = 2;
    }
    if params_net(&args) {
        g.netgame = true;
    }

    // what to begin with
    let (mut skill, mut episode, mut map) = (2, 1, 1);
    let mut start = args.has("-record") && args.value("-record").is_some();
    if let Some(s) = args.value("-skill") {
        skill = digit(s) - 1;
        start = true;
    }
    if let Some(s) = args.value("-episode") {
        episode = digit(s);
        map = 1;
        start = true;
    }
    if let Some(s) = args.value("-warp") {
        if edition == Edition::Commercial {
            map = atoi(s);
        } else {
            episode = digit(s);
            map = args.nth("-warp", 2).map_or(1, digit);
        }
        start = true;
    }
    if let Some(d) = demoname {
        g.demoname = d;
        g.singledemo = !timing;
        g.timingdemo = timing;
        g.pending = Pending::PlayDemo;
    } else if let Some(s) = args.value("-loadgame") {
        g.saveslot = digit(s);
        g.pending = Pending::LoadGame;
    } else if start || g.netgame {
        g.init_new(skill, episode, map);
    } else {
        g.start_title();
    }
    if let Some(n) = args.value("-record") {
        let max = args.num("-maxdemo").map_or(0x20000, |k| k as usize * 1024);
        g.begin_recording(n, max);
    }
    if checking || timing {
        headless(&mut g, &mut check);
    } else {
        window::run(&mut g, &args);
        g.cfg.save();
    }
    record_finish();
    if timing {
        println!("timed {} gametics", g.gametic);
    }
}
fn params_net(args: &Args) -> bool {
    args.has("-solo-net")
}

/// Runs the game without a clock and writes what was asked for.
fn headless(g: &mut Game, c: &mut Check) {
    let mut tics = 0;
    let trace = std::env::var_os("DOOM_TRACE").is_some();
    let mut mixbuf = vec![0i32; 630];
    while !g.quit && c.maxtics.is_none_or(|m| tics < m) {
        if !g.run_tic(Cmd::default()) {
            break;
        }
        tics += 1;
        let tic = g.gametic - 1;
        if trace {
            for i in (0..4).filter(|&i| g.ingame[i]) {
                let p = &g.players[i];
                let (x, y) = p.mo.map_or((0, 0), |m| (g.m(m).x >> 16, g.m(m).y >> 16));
                let c = p.cmd;
                eprintln!(
                    "{} p{} lt{} {:?} {:?} hp{} k{} i{} s{} pos {} {} cmd {} {} {} {} w{} ammo{:?}",
                    tic, i, g.leveltime, g.phase, p.life, p.health, p.killcount, p.itemcount, p.secretcount, x, y, c.forward,
                    c.side, c.turn >> 8, c.buttons, p.readyweapon, p.ammo
                );
            }
        }
        if g.phase == Phase::Level {
            if let Some(f) = c.statehash.as_mut() {
                put(f, g.hash_line().as_bytes());
            }
            if c.statedump == Some(tic) {
                let mut f = create(&format!("{}.{}.json", c.dumpname, tic));
                put(&mut f, g.dump_json().as_bytes());
            }
        }
        if tics < 2 || g.params.nodraw {
            continue;
        }
        g.update_sounds();
        g.display();
        let level = g.phase == Phase::Level;
        mixbuf.fill(0);
        g.snd.mix(&mut mixbuf, 315);
        if !level {
            continue;
        }
        if let Some((_, v)) = c.audioout.as_mut() {
            v.extend(mixbuf.iter().map(|&s| s.clamp(-32768, 32767) as i16));
        }
        if let Some(f) = c.videoout.as_mut() {
            put(f, &g.rgb());
        }
        if let Some((t, name)) = &c.framedump {
            if *t == tic {
                let mut f = create(name);
                put(&mut f, &g.screen);
                put(&mut f, &g.shown_palette());
            }
        }
    }
    for f in [c.statehash.as_mut(), c.videoout.as_mut()].into_iter().flatten() {
        if let Err(e) = f.flush() {
            fatal(&format!("writing failed: {}", e));
        }
    }
    if let Some((name, v)) = &c.audioout {
        write_wav(name, v);
    }
}

fn write_wav(name: &str, v: &[i16]) {
    let n = v.len() as u32 * 2;
    let mut d = Vec::with_capacity(n as usize + 44);
    d.extend(b"RIFF");
    d.extend((n + 36).to_le_bytes());
    d.extend(b"WAVEfmt ");
    d.extend(16u32.to_le_bytes());
    d.extend(1u16.to_le_bytes());
    d.extend(2u16.to_le_bytes());
    d.extend(11025u32.to_le_bytes());
    d.extend(44100u32.to_le_bytes());
    d.extend(4u16.to_le_bytes());
    d.extend(16u16.to_le_bytes());
    d.extend(b"data");
    d.extend(n.to_le_bytes());
    v.iter().for_each(|s| d.extend(s.to_le_bytes()));
    let mut f = create(name);
    put(&mut f, &d);
    if let Err(e) = f.flush() {
        fatal(&format!("writing failed: {}", e));
    }
}

fn main() {
    let t = std::thread::Builder::new().stack_size(512 << 20).spawn(run).unwrap();
    if t.join().is_err() {
        record_finish();
        std::process::exit(101);
    }
}

impl Game {
    /// The picture as 24-bit colors.
    pub fn rgb(&self) -> Vec<u8> {
        let p = self.shown_palette();
        let mut v = Vec::with_capacity(192000);
        for &c in &self.screen {
            let i = c as usize * 3;
            v.extend_from_slice(&p[i..i + 3]);
        }
        v
    }
    fn create(
        wad: wad::Wad, tex: textures::Textures, edition: Edition, mission: Mission, version: i32, params: Params, cfg: config::Config,
    ) -> Game {
        let mut g = Game {
            wad,
            edition,
            mission,
            version,
            states: tables::STATES.to_vec(),
            infos: tables::INFOS.to_vec(),
            weapons: tables::WEAPONS.to_vec(),
            texts: tables::TEXTS.iter().map(|t| (t.0, t.1.to_string())).collect(),
            deh_extra: HashMap::new(),
            cheats: Default::default(),
            params,
            tex,
            rndindex: 0,
            mrndindex: 0,
            gametic: 0,
            leveltime: 0,
            phase: Phase::Demo,
            pending: Pending::Nothing,
            paused: false,
            skill: 0,
            episode: 0,
            map: 0,
            netgame: false,
            deathmatch: 0,
            consoleplayer: 0,
            displayplayer: 0,
            ingame: [true, false, false, false],
            players: Default::default(),
            usergame: false,
            demoplayback: false,
            singledemo: false,
            timingdemo: false,
            demorecording: false,
            demoname: String::new(),
            demo: Vec::new(),
            demopos: 0,
            demo_ended: false,
            quit: false,
            advancedemo: false,
            demosequence: 0,
            pagetic: 0,
            pagename: "TITLEPIC",
            respawnmonsters: false,
            secretexit: false,
            viewactive: false,
            wipe_force: false,
            d_skill: 0,
            d_episode: 0,
            d_map: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            next_map: 0,
            levelstarttic: 0,
            skytexture: 0,
            turbodetected: [false; 4],
            saveslot: 0,
            savedesc: String::new(),
            lines: Vec::new(),
            sides: Vec::new(),
            sectors: Vec::new(),
            nsec: 0,
            longlines: Vec::new(),
            subsectors: Vec::new(),
            segs: Vec::new(),
            nodes: Vec::new(),
            vertices: Vec::new(),
            blockmap: Vec::new(),
            bmapw: 0,
            bmaph: 0,
            borgx: 0,
            borgy: 0,
            blocklinks: Vec::new(),
            reject: Vec::new(),
            mobjs: Vec::new(),
            movers: Vec::new(),
            order: Vec::new(),
            validcount: 1,
            dmstarts: Vec::new(),
            playerstarts: Default::default(),
            startset: [false; 4],
            startever: [false; 4],
            bodyque: Vec::new(),
            respawnque: Default::default(),
            activeceilings: [None; 30],
            activeplats: [None; 30],
            buttons: Default::default(),
            scrollers: Vec::new(),
            leveltimer: 0,
            tmthing: None,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            spechit: Vec::new(),
            numspechit: 0,
            floatok: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            attackrange: 0,
            linetarget: None,
            crushchange: false,
            nofit: false,
            onground: false,
            bulletslope: 0,
            trace: Default::default(),
            intercepts: Vec::new(),
            shootthing: None,
            shootz: 0,
            la_damage: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            slidemo: 0,
            bestslidefrac: 0,
            bestslideline: 0,
            soundtarget: None,
            braintargets: Vec::new(),
            braintargeton: 0,
            braineasy: false,
            sightzstart: 0,
            t2x: 0,
            t2y: 0,
            screen: vec![0; 64000],
            palette: 0,
            rend: None,
            st: Default::default(),
            hu: Default::default(),
            am: Default::default(),
            wi: Default::default(),
            fin: Default::default(),
            menu: menu::Menu::new(),
            snd: Default::default(),
            disp: Default::default(),
            input: Default::default(),
            cfg,
        };
        g.disp.screenblocks = g.cfg.num("screenblocks").clamp(3, 11);
        g.disp.detail = g.cfg.num("detaillevel") & 1;
        g.disp.gamma = g.cfg.num("usegamma").clamp(0, 4) as usize;
        g.snd.volume = g.cfg.num("sfx_volume").clamp(0, 15) * 8;
        g
    }
}

#[cfg(test)]
mod tests;
