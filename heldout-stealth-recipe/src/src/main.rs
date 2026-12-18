//! Umbra — a stealth engine for Freedoom. Program start (01 §1), the SDL2 front end, and a headless scripted mode.
mod tables;
mod fixed;
mod random;
mod wad;
mod assets;
mod video;
mod game;
mod sound;
mod event;
mod ui;
mod render;
mod config;
mod engine;
mod platform;

use game::*;
use std::sync::Arc;

/// Fatal error (00 §5): message on stderr, exit status 1.
pub fn fatal(msg: &str) -> ! {
    eprintln!("{}", msg);
    // a recording in progress is written with its end marker (01 §7.1)
    if let Ok(mut r) = RECORDING.lock() {
        if let Some((name, data)) = r.take() {
            let mut d = data; d.push(0x80);
            let _ = std::fs::write(&name, &d);
            eprintln!("Demo {} recorded", name);
        }
    }
    std::process::exit(1);
}

/// Copy of a recording in progress, written by `fatal`.
pub static RECORDING: std::sync::Mutex<Option<(String, Vec<u8>)>> = std::sync::Mutex::new(None);

/// Command line with @file expansion (01 §1.2).
pub struct Args { pub v: Vec<String> }
impl Args {
    fn new() -> Args {
        let mut v: Vec<String> = Vec::new();
        for a in std::env::args() {
            if let Some(f) = a.strip_prefix('@') { v.extend(read_response(f)); } else { v.push(a); }
        }
        if let Some(i) = v.iter().position(|a| a.eq_ignore_ascii_case("-response")) {
            if i + 1 < v.len() { let f = v[i + 1].clone(); let words = read_response(&f); v.splice(i..i + 2, words); }
        }
        Args { v }
    }
    pub fn check(&self, name: &str) -> Option<usize> { self.v.iter().skip(1).position(|a| a.eq_ignore_ascii_case(name)).map(|i| i + 1) }
    pub fn has(&self, name: &str) -> bool { self.check(name).is_some() }
    pub fn val(&self, name: &str) -> Option<String> { let i = self.check(name)?; self.v.get(i + 1).cloned() }
    pub fn list(&self, name: &str) -> Vec<String> {
        let Some(i) = self.check(name) else { return vec![] };
        self.v[i + 1..].iter().take_while(|a| !a.starts_with('-')).cloned().collect()
    }
}
fn read_response(f: &str) -> Vec<String> {
    let text = std::fs::read_to_string(f).unwrap_or_else(|_| fatal(&format!("No such response file: {}", f)));
    let mut out = Vec::new(); let mut cur = String::new(); let mut inq = false; let mut has = false;
    for c in text.chars() {
        if c == '"' { inq = !inq; has = true; continue; }
        if c.is_whitespace() && !inq { if has { out.push(std::mem::take(&mut cur)); has = false; } continue; }
        cur.push(c); has = true;
    }
    if inq { fatal("Unclosed quote in response file"); }
    if has { out.push(cur); }
    if out.len() >= 100 { fatal("Too many words in response file"); }
    out
}

fn find_iwad(args: &Args) -> String {
    let names = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"];
    let mut dirs = vec![".".to_string()];
    if let Ok(e) = std::env::current_exe() { if let Some(d) = e.parent() { dirs.push(d.to_string_lossy().into()); } }
    if let Ok(d) = std::env::var("DOOMWADDIR") { dirs.push(d); }
    if let Ok(p) = std::env::var("DOOMWADPATH") { dirs.extend(p.split(':').map(|s| s.to_string())); }
    dirs.extend(["/usr/share/games/doom", "/usr/local/share/games/doom", "/usr/share/doom"].iter().map(|s| s.to_string()));
    if let Some(w) = args.val("-iwad") {
        if std::path::Path::new(&w).is_file() { return w; }
        for d in &dirs { let p = format!("{}/{}", d, w); if std::path::Path::new(&p).is_file() { return p; } }
        fatal(&format!("IWAD file '{}' not found!", w));
    }
    for d in &dirs { for n in names { let p = format!("{}/{}", d, n); if std::path::Path::new(&p).is_file() { return p; } } }
    fatal("Game mode indeterminate.  No IWAD file was found.");
}

/// Edition and version from the game file (01 §1.3, chapter 16).
fn detect(wad: &wad::Wad, iwad: &str, args: &Args) -> (Edition, GameVersion) {
    let ed = if wad.check("MAP01").is_some() { Edition::Commercial }
        else if wad.check("E4M1").is_some() { Edition::Retail }
        else if wad.check("E3M1").is_some() { Edition::Registered } else { Edition::Shareware };
    let _ = iwad;
    let mut ver = if ed == Edition::Retail { GameVersion::Ultimate } else { GameVersion::V1_9 };
    if let Some(v) = args.val("-gameversion") {
        match v.as_str() { "1.9" => ver = GameVersion::V1_9, "ultimate" => ver = GameVersion::Ultimate,
            _ => fatal(&format!("Unsupported game version '{}' (supported: 1.9, ultimate)", v)) }
    }
    (ed, ver)
}

fn main() {
    let raw: Vec<String> = std::env::args().collect();
    match raw.get(1).map(|s| s.as_str()) {
        Some("-rendertest") => { render::debug::render_test_main(&raw[2..]); return; }
        Some("-uitest") => { ui::debug::ui_test_main(&raw[2..]); return; }
        Some("-ui2test") => { ui::debug2::ui2_test_main(&raw[2..]); return; }
        Some("-soundtest") => { sound::debug::sound_test_main(&raw[2..]); return; }
        _ => {}
    }
    let args = Args::new();
    let config_path = args.val("-config").unwrap_or_else(|| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let dir = format!("{}/.config/umbra", home);
        let _ = std::fs::create_dir_all(&dir);
        format!("{}/default.cfg", dir)
    });
    let config = config::Config::load(&config_path);

    let iwad = find_iwad(&args);
    let mut w = wad::Wad::new();
    w.add_file(&iwad).unwrap_or_else(|e| fatal(&e));
    let (edition, version) = detect(&w, &iwad, &args);
    let files = args.list("-file");
    if !files.is_empty() && edition == Edition::Shareware && !iwad.contains("freedoom") { fatal("You cannot -file with the shareware version. Register!"); }
    for f in &files { w.add_file(f).unwrap_or_else(|e| fatal(&e)); }
    let assets = assets::Assets::load(&w);
    let mut game = Game::new(Arc::new(w), Arc::new(assets), edition, version);
    if game.wad.check("FREEDOOM").is_some() && !args.has("-nodeh") {
        if let Some(i) = game.wad.check("DEHACKED") {
            let d = game.wad.data(i).to_vec();
            game::dehacked::apply(&mut game.info, &d, !args.has("-nocheats"));
        }
    }
    game.init_picture_specials();
    game.trace = args.has("-stealthlog");
    game.stealth = !args.has("-nostealth");

    // options (01 §1.2)
    let o = &mut game.opts;
    o.nomonsters = args.has("-nomonsters");
    o.respawnparm = args.has("-respawn");
    o.fastparm = args.has("-fast");
    o.devparm = args.has("-devparm");
    o.nodraw = args.has("-nodraw");
    if let Some(i) = args.check("-turbo") {
        o.turbo_scale = match args.v.get(i + 1) { Some(s) => s.parse::<i32>().unwrap_or(0), None => 200 }.clamp(10, 400);
    }
    if args.has("-deathmatch") { game.deathmatch = 1; }
    if args.has("-altdeath") { game.deathmatch = 2; }
    if let Some(t) = args.val("-timer") { game.opts.timelimit = t.parse().unwrap_or(0); }
    if args.has("-avg") { game.opts.timelimit = 20; }
    if args.has("-solo-net") { game.netgame = true; game.demo.solonet = true; }
    if let Some(d) = args.val("-savedir") { game.save_dir = d; }
    let mut autostart = false;
    if let Some(s) = args.val("-skill") { game.startskill = s.bytes().next().map(|c| c as i32 - b'1' as i32).unwrap_or(2); autostart = true; }
    if let Some(s) = args.val("-episode") { game.startepisode = s.bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1); game.startmap = 1; autostart = true; }
    if let Some(i) = args.check("-warp") {
        if let Some(a) = args.v.get(i + 1) {
            if game.commercial() { game.startmap = a.parse().unwrap_or(1); }
            else {
                game.startepisode = a.bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1);
                game.startmap = args.v.get(i + 2).filter(|s| !s.starts_with('-')).and_then(|s| s.bytes().next()).map(|c| c as i32 - b'0' as i32).unwrap_or(1);
            }
            autostart = true;
        }
    }
    let nosound = args.has("-nosound") || game.opts.nodraw;
    if !nosound { let wad = game.wad.clone(); game.sound.init(&wad, true); }

    let mut eng = engine::Engine::new(game, config, config_path);
    eng.nodraw = eng.game.opts.nodraw;
    eng.am.singledemo = args.has("-playdemo");
    if let Some(d) = args.val("-shotdir") { eng.screenshot_dir = d; }

    // what to begin with (01 §1.1 step 5)
    let g = &mut eng.game;
    let record = args.val("-record");
    if let Some(n) = args.val("-playdemo") { g.demo.singledemo = true; g.defer_play_demo(&n); }
    else if let Some(n) = args.val("-timedemo") { g.demo.timedemo = true; g.demo.singledemo = true; g.defer_play_demo(&n); }
    else if let Some(s) = args.val("-loadgame") {
        let p = g.save_path(s.parse().unwrap_or(0)); g.load_game(&p);
    } else if autostart || record.is_some() || g.netgame {
        let (s, e, m) = (g.startskill, g.startepisode, g.startmap);
        g.init_new(s, e, m);
    } else {
        g.start_title();
    }
    if let Some(r) = record {
        let max = args.val("-maxdemo").and_then(|m| m.parse::<usize>().ok()).map(|m| m * 1024).unwrap_or(131072);
        g.begin_recording(&r, max);
    }

    if args.has("-headless") || g.demo.timedemo && g.opts.nodraw {
        platform::run_headless(&mut eng, &args);
    } else {
        platform::run_sdl(&mut eng, &args);
    }
}
