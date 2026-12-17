#![allow(dead_code)]
mod action;
mod assets;
mod cheats;
mod config;
mod defs;
mod dehacked;
mod demo;
mod event;
mod fixed;
mod frontend;
mod game;
mod gameloop;
mod info;
mod json;
mod level;
mod platform;
mod render;
mod savegame;
mod sound;
mod startup;
mod statehash;
mod ui;
mod version;
mod video;
mod wad;

use std::sync::atomic::{AtomicPtr, Ordering};

static FATAL_HOOK: AtomicPtr<gameloop::Game> = AtomicPtr::new(std::ptr::null_mut());

/// Called before the program ends with a fatal error: a recording being made is still written.
pub fn on_fatal() {
    let p = FATAL_HOOK.load(Ordering::SeqCst);
    if !p.is_null() {
        // SAFETY: the game lives for the whole program on the main thread.
        let g = unsafe { &mut *p };
        if let Some(rec) = g.recording.take() {
            rec.finish();
        }
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().collect();
    if let Some(i) = raw.iter().position(|a| a == "--render-test") {
        render::testbed::run(&raw[i + 1..]);
        return;
    }
    let args = gameloop::Args::new(startup::expand_args(raw));
    let iwad = startup::find_iwad(&args);
    let mut wad = startup::load_wads(&iwad, &args);
    let (mission, mode, version) = version::detect(&wad, &iwad, &args);
    let mut info = info::Info::load();
    info.cheats = dehacked::default_cheats();
    let mut deh_extra = dehacked::DehExtra::default();
    if !args.has("-nodeh") && wad.has("FREEDOOM") {
        if let Some(i) = wad.check_num("DEHACKED") {
            let text = wad.lump(i).to_vec();
            dehacked::apply(&mut info, &text, args.has("-nocheats"), &mut deh_extra);
        }
    }
    startup::add_files(&mut wad, &args);
    for f in args.values("-playdemo").into_iter().chain(args.values("-timedemo")).take(1) {
        let _ = f;
    }
    let assets = assets::Assets::load(&wad);
    let mut deathmatch = 0;
    if args.has("-deathmatch") {
        deathmatch = 1;
    }
    if args.has("-altdeath") {
        deathmatch = 2;
    }
    if version == game::GameVersion::V1_2 && deathmatch == 2 {
        deathmatch = 1;
    }
    let opts = game::GameOptions {
        mode,
        mission,
        version,
        skill: 2,
        episode: 1,
        map: 1,
        netgame: args.has("-solo-net"),
        deathmatch,
        nomonsters: args.has("-nomonsters"),
        respawnparm: args.has("-respawn"),
        fastparm: args.has("-fast"),
        respawnmonsters: false,
        consoleplayer: 0,
        displayplayer: 0,
        timelimit: if args.has("-avg") { 20 } else { args.value("-timer").and_then(|v| v.parse().ok()).unwrap_or(0) },
    };
    let cfgpath = args.value("-config").unwrap_or_else(|| "default.cfg".into());
    let cfg = config::Config::load(&cfgpath);
    let mut g = gameloop::Game::new(wad, assets, info, opts, cfg, args.clone());
    g.deh_extra = deh_extra;
    g.w.playeringame[0] = true;
    if let Some(d) = args.value("-savedir") {
        g.savedir = d;
    }
    if let Some(d) = args.value("-dup") {
        let n: i32 = d.parse().unwrap_or(0);
        if n < 1 {
            wad::fatal("-dup must be at least 1");
        }
        g.dup = n;
    }
    let gptr: *mut gameloop::Game = &mut g;
    FATAL_HOOK.store(gptr, Ordering::SeqCst);
    frontend::run(&mut g, &cfgpath);
    FATAL_HOOK.store(std::ptr::null_mut(), Ordering::SeqCst);
}
