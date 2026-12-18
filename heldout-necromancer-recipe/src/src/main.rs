//! necromancer: an engine for the Freedoom game files with the "Necromancer" variant.
#![allow(clippy::all)]
#![allow(dead_code)]

mod args;
mod bot;
mod data;
mod defs;
mod dehacked;
mod enemy;
mod fixed;
mod game;
mod info;
mod init;
mod input;
mod inter;
mod level;
mod map;
mod mobj;
mod movers;
mod pspr;
mod saveg;
mod sound;
mod spec;
mod sys;
mod textures;
mod ui;
mod user;
mod video;
mod render;
mod wad;

use args::Args;
use defs::*;
use game::Game;
use wad::{fatal, Wad};

fn first_digit(s: &str) -> i32 {
    s.bytes().next().map(|b| b as i32 - '0' as i32).unwrap_or(0)
}

fn atoi(s: &str) -> i32 {
    let t = s.trim_start();
    let (neg, t) = if let Some(r) = t.strip_prefix('-') { (true, r) } else { (false, t.strip_prefix('+').unwrap_or(t)) };
    let mut v: i32 = 0;
    for b in t.bytes() { if !b.is_ascii_digit() { break; } v = v.wrapping_mul(10).wrapping_add((b - b'0') as i32); }
    if neg { -v } else { v }
}

fn main() {
    let args = Args::from_env();
    let iwad = init::find_iwad(&args);
    let mut wad = Wad::new();
    if let Err(e) = wad.add_file(&iwad) { fatal(&e); }
    let mut g = Game::new(wad);
    g.identify(&iwad, &args);
    if std::env::var("NECRO_BASE_GAME").map(|v| v == "1").unwrap_or(false) { g.variant = false; }

    // Patch inside the game file.
    if !args.has("-nodeh") && g.wad.check_num("FREEDOOM").is_some() {
        if let Some(l) = g.wad.check_num("DEHACKED") {
            let data = g.wad.lump(l).to_vec();
            g.apply_dehacked(&data, args.has("-nocheats"));
        }
    }

    if std::env::var_os("NECRO_DUMP_DEH").is_some() {
        for i in [47usize, 48, 185, 419, 685, 687, 689] { let st = &g.states[i]; eprintln!("state {} tics {} frame {}", i, st.tics, st.frame); }
        for k in ["pickup green armor", "E1M1 name", "level 1 name", "ask quicksave", "need blue key for door"] { eprintln!("text {:?} = {:?}", k, g.text(k)); }
        for c in ["idspispopd", "idclip", "iddqd"] { eprintln!("cheat {} = {:?}", c, String::from_utf8_lossy(&g.cheat_codes[c])); }
        for b in crate::dehacked::BG_NAMES { if let Some(v) = g.texts.map.get(b) { eprintln!("bg {} = {}", b, v); } }
    }
    // Added files.
    let files = args.values_after("-file");
    if !files.is_empty() {
        if g.gamemode == GameMode::Shareware { fatal("You cannot -file with the shareware version. Register!"); }
        for f in &files { if let Err(e) = g.wad.add_file(f) { eprintln!("{}", e); } }
    }
    // Recording to play.
    let playdemo = args.value("-playdemo");
    let timedemo = args.value("-timedemo");
    let demo_arg = playdemo.clone().or(timedemo.clone());
    let mut demo_lump = None;
    if let Some(d) = &demo_arg {
        let path = if d.to_ascii_lowercase().ends_with(".lmp") { d.clone() } else { format!("{}.lmp", d) };
        if std::path::Path::new(&path).is_file() {
            if let Err(e) = g.wad.add_file(&path) { fatal(&format!("couldn't read demo {}: {}", path, e)); }
            let stem = std::path::Path::new(&path).file_stem().unwrap().to_string_lossy().to_string();
            demo_lump = Some(stem);
        } else {
            demo_lump = Some(d.clone());
        }
    }
    g.init_data();

    // Options.
    g.nodraw = args.has("-nodraw");
    g.devparm = args.has("-devparm");
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    if args.has("-deathmatch") { g.deathmatch = 1; }
    if args.has("-altdeath") { g.deathmatch = if g.gameversion == GameVersion::V1_2 { 1 } else { 2 }; }
    if let Some(v) = args.value("-timer") { if g.deathmatch != 0 { g.timelimit = atoi(&v); } }
    if args.has("-avg") && g.deathmatch != 0 { g.timelimit = 20; }
    if let Some(i) = args.check("-turbo") {
        let n = match args.words.get(i + 1) { Some(w) => atoi(w), None => 200 };
        g.turbo_scale = n.clamp(10, 400);
    }
    if let Some(v) = args.value("-dup") {
        g.ticdup = atoi(&v);
        if g.ticdup < 1 { fatal("Invalid -dup value"); }
    }
    let mut autostart = false;
    let mut startskill = 2;
    let mut startepisode = 1;
    let mut startmap = 1;
    if let Some(v) = args.value("-skill") { startskill = first_digit(&v) - 1; autostart = true; }
    if let Some(v) = args.value("-episode") { startepisode = first_digit(&v); startmap = 1; autostart = true; }
    if let Some(i) = args.check("-warp") {
        if let Some(w) = args.words.get(i + 1) {
            autostart = true;
            if g.gamemode == GameMode::Commercial {
                startmap = atoi(w);
            } else {
                startepisode = first_digit(w);
                startmap = match args.words.get(i + 2) { Some(m) if !m.starts_with('-') => first_digit(m), _ => 1 };
            }
        }
    }
    if args.has("-solo-net") { g.solonet = true; g.netgame = true; autostart = true; }
    let record = args.value("-record");
    if record.is_some() { autostart = true; }
    let maxdemo = args.value("-maxdemo").map(|v| atoi(&v));

    g.video_init();
    g.load_settings(&args);
    g.r_init();
    g.snd.snd_channels = g.input.cfg.snd_channels;
    g.s_init();
    g.ui_init();
    for n in 0..10 { g.ui.hu.chat_macros[n] = Some(g.input.cfg.chatmacro[n].clone()); }
    let nosound = g.nodraw || args.has("-nosound");
    let mut platform = if g.nodraw || std::env::var_os("NECRO_HEADLESS").is_some() { None } else { platform::Platform::new(&mut g, nosound) };

    if let Some(r) = &record { g.g_record_demo(r, maxdemo); }
    if let Some(d) = &demo_lump {
        if timedemo.is_some() { g.g_time_demo(d); } else { g.singledemo = true; g.g_defered_play_demo(d); }
    } else if let Some(slot) = args.value("-loadgame") {
        g.load_game_slot(atoi(&slot));
    } else if autostart || g.netgame {
        g.g_init_new(startskill, startepisode, startmap);
    } else {
        g.d_start_title();
    }
    if record.is_some() { g.g_begin_recording(); }

    let fast = timedemo.is_some() || std::env::var_os("NECRO_FAST").is_some();
    run(&mut g, platform.as_mut(), fast);
}

mod platform;

fn run(g: &mut Game, mut platform: Option<&mut platform::Platform>, timedemo: bool) {
    let mut maketic: i64 = 0;
    let mut lasttime: i64 = -1;
    let start_ms = sys::now_ms();
    let mut first = true;
    let mut bot = bot::Bot::from_env();
    loop {
        if timedemo {
            if let Some(p) = platform.as_deref_mut() { p.pump(g); }
            g.d_process_events();
            g.ui_glue();
            g.build_command(maketic);
            if let Some(b) = bot.as_mut() { g.bot_command(b); }
            maketic += 1;
            run_one_tic(g);
        } else {
            // New time steps.
            loop {
                let now = ((sys::now_ms() - start_ms) * 35 / 1000) as i64 / g.ticdup as i64;
                if lasttime < 0 { lasttime = now - 1; }
                let mut made = false;
                while lasttime < now {
                    lasttime += 1;
                    if let Some(p) = platform.as_deref_mut() { p.pump(g); }
                    g.d_process_events();
                    g.ui_glue();
                    g.menu_ticker();
                    if maketic - (g.gametic as i64 / g.ticdup as i64) > 2 { continue; }
                    g.build_command(maketic);
                    if let Some(b) = bot.as_mut() { g.bot_command(b); }
                    maketic += 1;
                    made = true;
                }
                let waiting = maketic - g.gametic as i64 / g.ticdup as i64;
                if waiting > 0 || made { break; }
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            while (g.gametic as i64) < maketic * g.ticdup as i64 {
                let before = g.gametic;
                run_one_tic(g);
                if g.gametic == before { break; }
            }
        }
        g.s_update_sounds();
        if first { first = false; continue; }
        display(g, platform.as_deref_mut());
    }
}

fn shot_tics() -> Vec<i32> {
    std::env::var("NECRO_SHOTS").map(|v| v.split(',').filter_map(|t| t.trim().parse().ok()).collect()).unwrap_or_default()
}

/// One picture, with a melt if it starts one (chapter 09 §14.2).
fn display(g: &mut Game, platform: Option<&mut platform::Platform>) {
    if g.nodraw { return; }
    g.ui_glue();
    let wipe = g.d_display();
    thread_local! { static SHOTS: std::cell::RefCell<Option<Vec<i32>>> = std::cell::RefCell::new(None); }
    SHOTS.with(|s| {
        let mut s = s.borrow_mut();
        if s.is_none() { *s = Some(shot_tics()); }
        let list = s.as_mut().unwrap();
        if let Some(pos) = list.iter().position(|&t| t <= g.gametic) {
            list.remove(pos);
            let dir = std::env::var("NECRO_SHOTDIR").unwrap_or_else(|_| "out".into());
            let _ = std::fs::create_dir_all(&dir);
            g.write_png(&format!("{}/shot_{:06}.png", dir, g.gametic));
        }
    });
    match platform {
        Some(p) => {
            if wipe {
                let mut wipestart = sys::now_ms() * 35 / 1000;
                loop {
                    let (mut now, mut tics);
                    loop {
                        now = sys::now_ms() * 35 / 1000;
                        tics = now as i64 - wipestart as i64;
                        if tics > 0 { break; }
                        std::thread::sleep(std::time::Duration::from_millis(1));
                    }
                    wipestart = now;
                    let done = g.d_wipe_step(tics as i32);
                    p.present(g);
                    if done { break; }
                }
            } else {
                p.present(g);
            }
        }
        None => {
            if wipe { while !g.d_wipe_step(1) {} }
        }
    }
}

/// One tic of chapter 01 §3.1.
fn run_one_tic(g: &mut Game) {
    if g.advancedemo { g.d_do_advance_demo(); }
    g.g_ticker();
    g.gametic += 1;
}
