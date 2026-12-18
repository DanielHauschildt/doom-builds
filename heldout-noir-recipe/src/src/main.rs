// Noir Doom engine "Umbra" — entry point.
#![allow(dead_code, clippy::all)]
mod cheats;
mod config;
mod defs;
mod dehacked;
mod enemy;
mod g_game;
mod game;
mod inter;
mod input;
mod maputl;
mod music;
mod math;
mod mobj;
mod platform;
mod pmap;
mod pspr;
mod rdata;
mod render;
mod save;
mod setup;
mod sound;
mod spec;
mod tables;
mod ui;
mod user;
mod wad;

use defs::*;
use game::Game;

pub const ENGINE_NAME: &str = "Umbra";

pub struct FatalError(pub String);

/// a fatal error: ends the program with a message (the recording being made is written first)
pub fn fatal(msg: &str) -> ! {
    std::panic::panic_any(FatalError(msg.to_string()))
}

pub struct Args {
    pub words: Vec<String>,
}

impl Args {
    pub fn new() -> Args {
        let raw: Vec<String> = std::env::args().skip(1).collect();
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
            eprintln!("Too many arguments");
            std::process::exit(1);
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
        let p = self.check(name)?;
        self.words.get(p + 1).cloned()
    }
}

fn read_response(f: &str) -> Vec<String> {
    let text = match std::fs::read_to_string(f) {
        Ok(t) => t,
        Err(_) => {
            eprintln!("No such response file: {}", f);
            std::process::exit(1);
        }
    };
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut inq = false;
    let mut has = false;
    for c in text.chars() {
        if inq {
            if c == '"' {
                inq = false;
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            inq = true;
            has = true;
        } else if c.is_whitespace() {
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
    if let Ok(d) = std::env::var("DOOMWADPATH") {
        dirs.extend(d.split(':').map(|s| s.to_string()));
    }
    dirs.push("/usr/share/games/doom".into());
    dirs.push("/usr/local/share/games/doom".into());
    dirs.push("/usr/share/doom".into());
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
        fatal(&format!("IWAD file '{}' not found!", name));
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
    fatal("Game mode indeterminate.  No IWAD file was found.");
}

/// chapter 16 §16.2
fn identify(g: &mut Game, iwad: &str, args: &Args) {
    let base = std::path::Path::new(iwad).file_name().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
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
        for l in &g.wad.lumps {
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
        None => fatal("Unknown or invalid IWAD file."),
    };
    let has = |g: &Game, n: &str| matches!(g.wad.check(n), Some(i) if i > 0);
    let mode = if mission == GameMission::Doom || mission == GameMission::Chex {
        if has(g, "E4M1") {
            GameMode::Retail
        } else if has(g, "E3M1") {
            GameMode::Registered
        } else {
            GameMode::Shareware
        }
    } else {
        if let Some(p) = args.value("-pack") {
            mission = match p.to_ascii_lowercase().as_str() {
                "doom2" => GameMission::Doom2,
                "tnt" => GameMission::Tnt,
                "plutonia" => GameMission::Plutonia,
                _ => fatal(&format!("Invalid parameter '{}' for -pack", p)),
            };
        }
        GameMode::Commercial
    };
    let mut mode = mode;
    let version = if let Some(v) = args.value("-gameversion") {
        match v.as_str() {
            "1.2" => GameVersion::V1_2,
            "1.5" => GameVersion::V1_5,
            "1.666" => GameVersion::V1_666,
            "1.7" => GameVersion::V1_7,
            "1.8" => GameVersion::V1_8,
            "1.9" => GameVersion::V1_9,
            "hacx" => GameVersion::Hacx,
            "ultimate" => GameVersion::Ultimate,
            "final" => GameVersion::Final,
            "final2" => GameVersion::Final2,
            "chex" => GameVersion::Chex,
            _ => {
                eprintln!("Supported game versions: 1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex");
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
            if let Some(i) = g.wad.check(d) {
                if i == 0 || g.wad.len(i) == 0 {
                    continue;
                }
                let b = g.wad.data(i)[0];
                let found = match b {
                    0..=4 => Some(GameVersion::V1_2),
                    106 => Some(GameVersion::V1_666),
                    107 => Some(GameVersion::V1_7),
                    108 => Some(GameVersion::V1_8),
                    109 => Some(GameVersion::V1_9),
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
    if version < GameVersion::Ultimate && mode == GameMode::Retail {
        mode = GameMode::Registered;
    }
    if version < GameVersion::Final && (mission == GameMission::Tnt || mission == GameMission::Plutonia) {
        mission = GameMission::Doom2;
    }
    g.mission = mission;
    g.mode = mode;
    g.version = version;
}

fn init_game(args: &Args) -> Game {
    let mut g = Game::default();
    g.starttime = game::Clock::default();
    let iwad = find_iwad(args);
    g.iwad_name = iwad.clone();
    if let Err(e) = g.wad.add_file(&iwad) {
        fatal(&e);
    }
    identify(&mut g, &iwad, args);
    // data tables
    g.states = tables::STATES.to_vec();
    g.mobjinfo = tables::MOBJINFO.to_vec();
    g.weaponinfo = tables::WEAPONINFO.to_vec();
    for (k, t, _) in tables::TEXTS.iter() {
        g.texts.insert(k, t.to_string());
    }
    g.deh_initial_health = 100;
    g.deh_initial_bullets = 50;
    g.deh_god_health = 100;
    g.deh_idfa_armor = 200;
    g.deh_idfa_armor_class = 2;
    if !args.has("-nodeh") && g.wad.check("FREEDOOM").is_some() {
        if let Some(i) = g.wad.check("DEHACKED") {
            let d = g.wad.data(i).to_vec();
            g.apply_dehacked(&d, args.has("-nocheats"));
        }
    }
    // added files
    if let Some(p) = args.check("-file") {
        let mut i = p + 1;
        let shareware_ok = g.mode != GameMode::Shareware || iwad.to_ascii_lowercase().contains("freedoom");
        while i < args.words.len() && !args.words[i].starts_with('-') {
            if !shareware_ok {
                fatal("You cannot -file with the shareware version. Register!");
            }
            if let Err(e) = g.wad.add_file(&args.words[i]) {
                eprintln!("{}", e);
            }
            i += 1;
        }
    }
    // recording named on the command line
    for opt in ["-playdemo", "-timedemo"] {
        if let Some(name) = args.value(opt) {
            let file = if name.to_ascii_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
            if std::path::Path::new(&file).is_file() {
                if let Err(e) = g.wad.add_file(&file) {
                    fatal(&e);
                }
            }
            break;
        }
    }
    g.gfx = rdata::GfxData::load(&g.wad, &tables::SPRNAMES, g.version != GameVersion::V1_2);
    g.skyflatnum = g.gfx.flat_num(&g.wad, "F_SKY1");
    g.init_switch_list();
    g.init_pic_anims();
    g.itemrespawnque = vec![MapThing::default(); 128];
    g.itemrespawntime = vec![0; 128];
    g.consistancy = vec![vec![0i16; game::BACKUPTICS]; 4];
    g.netcmds = vec![vec![TicCmd::default(); game::BACKUPTICS]; 4];
    g.ticdup = 1;
    g.screen = vec![0u8; 320 * 200];
    g.demo_max = 0x20000;
    g
}

fn first_char_digit(s: &str) -> i32 {
    s.bytes().next().map(|b| b as i32 - b'0' as i32).unwrap_or(0)
}

fn setup_start(g: &mut Game, args: &Args) {
    let mut startskill = 2;
    let mut startepisode = 1;
    let mut startmap = 1;
    let mut autostart = false;
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    g.devparm = args.has("-devparm");
    g.nodrawers = args.has("-nodraw");
    g.solonet = args.has("-solo-net");
    g.netdemo_parm = args.has("-netdemo");
    g.shorttics = args.has("-shorttics");
    if args.has("-altdeath") {
        g.deathmatch = 2;
    } else if args.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if g.version == GameVersion::V1_2 && g.deathmatch == 2 {
        g.deathmatch = 1;
    }
    if let Some(v) = args.value("-timer") {
        g.timelimit = v.parse().unwrap_or(0);
    }
    if args.has("-avg") {
        g.timelimit = 20;
    }
    if let Some(p) = args.check("-turbo") {
        let scale = match args.words.get(p + 1) {
            Some(w) => w.parse::<i32>().unwrap_or(0),
            None => 200,
        }
        .clamp(10, 400);
        for i in 0..2 {
            g.input.forwardmove[i] = g.input.forwardmove[i] * scale / 100;
            g.input.sidemove[i] = g.input.sidemove[i] * scale / 100;
        }
    }
    if let Some(v) = args.value("-skill") {
        startskill = first_char_digit(&v) - 1;
        autostart = true;
    }
    if let Some(v) = args.value("-episode") {
        startepisode = first_char_digit(&v);
        startmap = 1;
        autostart = true;
    }
    if let Some(p) = args.check("-warp") {
        if let Some(w) = args.words.get(p + 1) {
            if g.is_commercial() {
                startmap = w.parse().unwrap_or(1);
            } else {
                startepisode = first_char_digit(w);
                startmap = match args.words.get(p + 2) {
                    Some(m) if !m.starts_with('-') => first_char_digit(m),
                    _ => 1,
                };
            }
            autostart = true;
        }
    }
    if let Some(v) = args.value("-dup") {
        let n: i32 = v.parse().unwrap_or(0);
        if n < 1 {
            fatal("-dup must be at least 1");
        }
        g.ticdup = n;
        g.input.ticdup = n;
    }
    if let Some(v) = args.value("-maxdemo") {
        g.demo_max = v.parse::<usize>().unwrap_or(128) * 1024;
    }
    if let Some(v) = args.value("-savedir") {
        g.savegamedir = v;
    }
    if g.solonet {
        g.netgame = true;
    }
    g.playeringame[0] = true;
    g.consoleplayer = 0;
    g.d_skill = startskill;
    g.d_episode = startepisode;
    g.d_map = startmap;

    if let Some(name) = args.value("-record") {
        g.record_demo(&name);
        autostart = true;
    }
    let demoname = |n: &str| -> String {
        let b = std::path::Path::new(n).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        b.split('.').next().unwrap_or("").to_string()
    };
    if let Some(name) = args.value("-playdemo") {
        g.singledemo = true;
        g.defered_play_demo(&demoname(&name));
    } else if let Some(name) = args.value("-timedemo") {
        g.singledemo = true;
        g.timingdemo = true;
        g.defered_play_demo(&demoname(&name));
    } else if let Some(v) = args.value("-loadgame") {
        let slot = first_char_digit(&v);
        let f = g.save_file_name(slot);
        g.load_game(&f);
    } else if autostart || g.netgame {
        g.init_new(startskill, startepisode, startmap);
    } else {
        g.start_title();
    }
    if g.demorecording {
        g.begin_recording();
    }
}

fn apply_config(g: &mut Game, cfg: &config::Config) {
    g.input.b = cfg.b.clone();
    g.snd.sfx_volume = cfg.sfx_volume;
    g.snd.music_volume = cfg.music_volume;
    g.snd.numchannels = cfg.snd_channels.max(1) as usize;
    g.snd.channels = vec![None; g.snd.numchannels];
    g.snd.pitchshift = cfg.snd_pitchshift != 0;
    g.usegamma = cfg.usegamma as usize;
    ui_settings(g, cfg);
}

fn read_back_config(g: &Game, cfg: &config::Config) -> config::Config {
    let mut c = cfg.clone();
    c.b.mouse_sensitivity = g.input.b.mouse_sensitivity;
    c.sfx_volume = g.snd.sfx_volume;
    c.music_volume = g.snd.music_volume;
    c.usegamma = g.usegamma as i32;
    ui_settings_back(g, &mut c);
    c
}

fn ui_settings(g: &mut Game, cfg: &config::Config) {
    g.ui.screenblocks = cfg.screenblocks;
    g.ui.detaillevel = cfg.detaillevel;
    g.ui.show_messages = cfg.show_messages != 0;
    g.ui.chat_macros = cfg.chatmacros.clone();
}
fn ui_settings_back(g: &Game, c: &mut config::Config) {
    c.screenblocks = g.ui.screenblocks;
    c.detaillevel = g.ui.detaillevel;
    c.show_messages = g.ui.show_messages as i32;
    c.chatmacros = g.ui.chat_macros.clone();
}

fn run_headless(g: &mut Game, shots: &[i32], shotdir: &str) {
    // without a clock: one command and one tic per repetition (§3.6)
    loop {
        g.m_ticker();
        let ch = g.hu_dequeue_chat_char();
        let cmd = g.build_local_cmd(ch);
        g.run_tic(cmd);
        if g.quit_now {
            return;
        }
        g.s_update_sounds();
        if !shots.is_empty() {
            // test pictures: the frame after this tic, written with the converted (noir) colors
            if g.d_display() {
                while !g.wipe_do(1000) {}
            }
            if shots.contains(&g.gametic) {
                let pal = platform::display_palette(&g.gfx.playpal, g.palette_index, g.usegamma);
                let name = format!("{}/shot{:05}.bmp", shotdir, g.gametic);
                let _ = platform::write_bmp(&name, &g.screen, &pal);
            }
        }
    }
}

fn main() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.payload().downcast_ref::<FatalError>().is_none() {
            default_hook(info);
        }
    }));
    let args = Args::new();
    let mut game: Option<Game> = None;
    let cfg_path = args.value("-config").unwrap_or_else(config::default_path);
    let cfg = config::Config::load(&cfg_path);
    let mut final_cfg = cfg.clone();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let g = game.insert(init_game(&args));
        apply_config(g, &cfg);
        g.r_init();
        g.ui_init();
        let headless = g.nodrawers || std::env::var("UMBRA_HEADLESS").is_ok();
        let mut plat = None;
        if !headless {
            match platform::Platform::new(g, args.has("-nosound")) {
                Ok(p) => plat = Some(p),
                Err(e) => {
                    eprintln!("No window ({}); running without picture and sound", e);
                    g.nodrawers = true;
                }
            }
        }
        if args.has("-nosound") || args.has("-nosfx") {
            g.snd.nosound = true;
        }
        setup_start(g, &args);
        if !g.quit_now {
            match plat.as_mut() {
                Some(p) => {
                    platform::run(g, p);
                    if g.snd.mixer.is_some() && !g.timingdemo && !g.singledemo && !g.demorecording {
                        // let the quit sound play (chapter 10 §4.3)
                        std::thread::sleep(std::time::Duration::from_millis(1500));
                    }
                }
                None => {
                    let shots: Vec<i32> = args
                        .value("-shotat")
                        .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
                        .unwrap_or_default();
                    let dir = args.value("-shotdir").unwrap_or_else(|| ".".into());
                    run_headless(g, &shots, &dir)
                }
            }
        }
        g.finish_recording();
        final_cfg = read_back_config(g, &cfg);
    }));
    final_cfg.save(&cfg_path);
    let mut code = 0;
    match result {
        Ok(()) => {}
        Err(e) => {
            if let Some(g) = game.as_mut() {
                g.finish_recording();
            }
            if let Some(FatalError(msg)) = e.downcast_ref::<FatalError>() {
                eprintln!("Error: {}", msg);
            } else if let Some(s) = e.downcast_ref::<String>() {
                eprintln!("Internal error: {}", s);
            } else if let Some(s) = e.downcast_ref::<&str>() {
                eprintln!("Internal error: {}", s);
            }
            code = 1;
        }
    }
    if let Some(g) = game.as_ref() {
        if let Some(m) = &g.quit_message {
            if !m.is_empty() {
                println!("{}", m);
            }
        }
        if code == 0 {
            code = g.quit_code;
        }
    }
    std::process::exit(code);
}
