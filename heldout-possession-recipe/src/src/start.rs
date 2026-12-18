//! Program start (chapter 01 §1) and the headless loop.
use crate::args::Args;
use crate::game::*;
use crate::info::Info;
use crate::input::*;
use crate::wad::Wad;

thread_local! {
    static GAME_PTR: std::cell::Cell<*mut Game> = const { std::cell::Cell::new(std::ptr::null_mut()) };
}

/// Called by `fatal`: a recording being made is written.
pub fn on_fatal() {
    GAME_PTR.with(|p| {
        let g = p.get();
        if !g.is_null() {
            p.set(std::ptr::null_mut());
            unsafe { (*g).finish_recording(); }
        }
    });
}

pub fn register_game(g: &mut Game) { GAME_PTR.with(|p| p.set(g as *mut Game)); }

fn find_iwad(args: &Args) -> String {
    let dirs: Vec<String> = {
        let mut d = vec![".".to_string()];
        if let Ok(exe) = std::env::current_exe() { if let Some(p) = exe.parent() { d.push(p.to_string_lossy().into()); } }
        if let Ok(v) = std::env::var("DOOMWADDIR") { d.push(v); }
        if let Ok(v) = std::env::var("DOOMWADPATH") { d.extend(v.split(':').map(String::from)); }
        d.push("/usr/share/games/doom".into());
        d.push("/usr/local/share/games/doom".into());
        d
    };
    if let Some(n) = args.value("-iwad") {
        if std::path::Path::new(n).is_file() { return n.to_string(); }
        for d in &dirs { let p = format!("{}/{}", d, n); if std::path::Path::new(&p).is_file() { return p; } }
        crate::fatal(&format!("IWAD file '{}' not found!", n));
    }
    const NAMES: [&str; 11] = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"];
    for d in &dirs {
        for n in NAMES { let p = format!("{}/{}", d, n); if std::path::Path::new(&p).is_file() { return p; } }
    }
    crate::fatal("Game mode indeterminate.  No IWAD file was found.");
}

pub struct Setup {
    pub game: Game,
    pub settings: Settings,
    pub config_path: String,
    pub args: Args,
}

/// Steps 1-5 of chapter 01 §1.1.
pub fn setup() -> Setup {
    let args = Args::from_env();
    let config_path = args.value("-config").map(String::from).unwrap_or_else(|| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let dir = format!("{}/.config/hellgate", home);
        let _ = std::fs::create_dir_all(&dir);
        format!("{}/default.cfg", dir)
    });
    let settings = Settings::load(&config_path);
    let iwad = find_iwad(&args);
    let mut wad = Wad::default();
    if let Err(e) = wad.add_file(&iwad) { crate::fatal(&e); }
    let base = std::path::Path::new(&iwad).file_name().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let doom2 = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" | "plutonia.wad" | "tnt.wad" | "hacx.wad" => true,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" | "chex.wad" => false,
        _ => {
            let mut r = None;
            for l in &wad.lumps {
                let n = crate::wad::name_str(&l.name);
                if n == "MAP01" { r = Some(true); break; }
                if n == "E1M1" { r = Some(false); break; }
            }
            r.unwrap_or_else(|| crate::fatal("Unknown or invalid IWAD file."))
        }
    };
    let has_not_first = |n: &str| wad.lumps.iter().skip(1).any(|l| crate::wad::name_str(&l.name) == n);
    let gamemode = if doom2 { GameMode::Commercial } else if has_not_first("E4M1") { GameMode::Retail } else if has_not_first("E3M1") { GameMode::Registered } else { GameMode::Shareware };
    let version = if gamemode == GameMode::Retail { Version::Ultimate } else { Version::V19 };
    let mut info = Info::new();
    let nocheats = args.has("-nocheats");
    if !args.has("-nodeh") {
        if let Some(l) = wad.check("DEHACKED") { let d = wad.data(l).to_vec(); info.apply_deh(&d, nocheats); }
    }
    for f in args.list("-deh") {
        match std::fs::read(&f) { Ok(d) => info.apply_deh(&d, nocheats), Err(_) => crate::fatal(&format!("couldn't read {}", f)) }
    }
    // added files (§1.4)
    let files = args.list("-file");
    if !files.is_empty() && gamemode == GameMode::Shareware { crate::fatal("You cannot -file with the shareware version. Register!"); }
    for f in &files { if let Err(e) = wad.add_file(f) { crate::fatal(&e); } }
    // the recording named on the command line
    let mut demo_lump = None;
    for opt in ["-playdemo", "-timedemo"] {
        if let Some(n) = args.value(opt) {
            let file = if n.to_ascii_lowercase().ends_with(".lmp") { n.to_string() } else { format!("{}.lmp", n) };
            if std::path::Path::new(&file).is_file() {
                if let Err(e) = wad.add_file(&file) { crate::fatal(&e); }
                let stem = std::path::Path::new(&file).file_stem().unwrap().to_string_lossy().to_string();
                demo_lump = Some(stem);
            } else {
                demo_lump = Some(n.to_string());
            }
            break;
        }
    }
    let tex = crate::gfx::TextureNames::load(&wad);
    let mut g = Game::new(info, wad, tex, gamemode, version);
    g.sound.sfx_volume = settings.sfx_volume.clamp(0, 15);
    g.sound.music_volume = settings.music_volume.clamp(0, 15);
    g.sound.set_channels(settings.snd_channels.max(1) as usize);
    g.sound.pitch_shift = settings.snd_pitchshift != 0;
    g.nodeh = args.has("-nodeh");
    if let Some(d) = args.value("-savedir") { g.savedir = d.to_string(); }

    // options
    let mut skill = 2;
    let mut episode = 1;
    let mut map = 1;
    let mut autostart = false;
    if let Some(v) = args.value("-skill") { skill = (v.as_bytes()[0] as i32 - b'1' as i32).max(-1); autostart = true; }
    if let Some(v) = args.value("-episode") { episode = v.as_bytes()[0] as i32 - b'0' as i32; map = 1; autostart = true; }
    if let Some(i) = args.check("-warp") {
        if let Some(a) = args.words.get(i + 1) {
            if gamemode == GameMode::Commercial { map = a.parse().unwrap_or(1); }
            else {
                episode = a.as_bytes()[0] as i32 - b'0' as i32;
                map = args.words.get(i + 2).filter(|w| !w.starts_with('-')).map(|w| w.as_bytes()[0] as i32 - b'0' as i32).unwrap_or(1);
            }
            autostart = true;
        }
    }
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    if args.has("-deathmatch") { g.deathmatch = 1; }
    if args.has("-altdeath") { g.deathmatch = 2; }
    // The limit only counts in deathmatch (checked at level start), so a recording that
    // switches deathmatch on in its header gets it too.
    if let Some(v) = args.value("-timer") { g.timelimit = v.parse().unwrap_or(0); }
    if args.has("-avg") { g.timelimit = 20; }
    if let Some(i) = args.check("-turbo") {
        let n = match args.words.get(i + 1) { Some(w) => w.parse::<i32>().unwrap_or(0), None => 200 };
        g.turbo_scale = n.clamp(10, 400);
    }
    if let Some(v) = args.value("-dup") { let d: i32 = v.parse().unwrap_or(0); if d < 1 { crate::fatal("-dup must be at least 1"); } g.ticdup = d; }
    if args.has("-solo-net") { g.solonet = true; g.netgame = true; }
    if args.has("-netdemo") { g.netdemo = true; }
    if let Some(v) = args.value("-maxdemo") { g.demo_maxsize = v.parse::<usize>().unwrap_or(128) * 1024; }
    g.nodrawers = args.has("-nodraw");

    if let Some(name) = args.value("-record") { g.record_demo(name); autostart = true; }
    if args.has("-playdemo") {
        g.singledemo = true;
        g.defer_play_demo(demo_lump.as_deref().unwrap());
    } else if args.has("-timedemo") {
        g.singledemo = true;
        g.timingdemo = true;
        g.defer_play_demo(demo_lump.as_deref().unwrap());
    } else {
        if let Some(v) = args.value("-loadgame") { g.load_game(v.parse().unwrap_or(0)); }
        if g.gameaction != GameAction::LoadGame {
            if autostart || g.netgame { g.init_new(skill, episode, map); } else { g.start_title(); }
        }
    }
    if g.demorecording { let lg = g.gameaction == GameAction::LoadGame; g.begin_recording(lg); }
    Setup { game: g, settings, config_path, args }
}

/// A scripted key sequence for tests: lines "<tic> down|up <key>" or "<tic> mouse <dx> <dy>" or "<tic> quit".
pub struct Script { pub events: Vec<(i32, String, Vec<String>)>, pub pos: usize }

impl Script {
    pub fn load(path: &str) -> Script {
        let text = std::fs::read_to_string(path).unwrap_or_else(|_| crate::fatal(&format!("can't read script {}", path)));
        let mut events = Vec::new();
        for l in text.lines() {
            let l = l.split('#').next().unwrap().trim();
            if l.is_empty() { continue; }
            let w: Vec<String> = l.split_whitespace().map(String::from).collect();
            let t: i32 = w[0].parse().unwrap_or_else(|_| crate::fatal(&format!("bad script line {}", l)));
            events.push((t, w.get(1).cloned().unwrap_or_default(), w[2.min(w.len())..].to_vec()));
        }
        events.sort_by_key(|e| e.0);
        Script { events, pos: 0 }
    }
}

/// Runs without window and sound: each step makes one command and runs one tic.
pub fn run_headless(mut s: Setup) {
    register_game(&mut s.game);
    let script = s.args.value("-script").map(Script::load);
    let mut script = script;
    let mut input = InputState::default();
    let maxtics: i64 = s.args.value("-maxtics").and_then(|v| v.parse().ok()).unwrap_or(i64::MAX);
    let dump_every: Option<i32> = s.args.value("-statelog").and_then(|v| v.parse().ok());
    // pictures for tests: -shots t1,t2,... (game clock values) -shotdir dir; -shotall N draws every tic, saves every Nth
    let shots: Vec<i32> = s.args.value("-shots").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let shotall: i32 = s.args.value("-shotall").and_then(|v| v.parse().ok()).unwrap_or(0);
    let shotdir = s.args.value("-shotdir").unwrap_or(".").to_string();
    let drawing = !shots.is_empty() || shotall > 0;
    let shotmelt = s.args.has("-shotmelt");
    let mut fe = if drawing { Some(crate::ui::display::Frontend::new(&s.game, s.settings.clone())) } else { None };
    let mut n: i64 = 0;
    let mut bot = s.args.value("-bot").map(crate::bot::Bot::new);
    if s.args.has("-eventlog") { crate::game::EVENT_LOG.store(true, std::sync::atomic::Ordering::Relaxed); }
    loop {
        let g = &mut s.game;
        if let Some(sc) = script.as_mut() {
            while sc.pos < sc.events.len() && sc.events[sc.pos].0 <= g.gametic {
                let (_, kind, a) = sc.events[sc.pos].clone();
                sc.pos += 1;
                match kind.as_str() {
                    "down" | "up" => {
                        let k = key_name_to_scan(&a[0]).unwrap_or_else(|| crate::fatal(&format!("bad key {}", a[0])));
                        let down = kind == "down";
                        if let Some(f) = fe.as_mut() {
                            // reports go to the UI first (chapter 01 §2.2)
                            let ev = if down { crate::event::Event::KeyDown(k, scan_char(k)) } else { crate::event::Event::KeyUp(k, scan_char(k)) };
                            let used = crate::ui::responder(g, f, &ev);
                            if !down || !used { input.keys[k as usize] = down; }
                        } else {
                            input.keys[k as usize] = down;
                            if down && g.gamestate == GameState::Level { g.cheat_responder(scan_char(k)); }
                        }
                    }
                    "type" => { for c in a[0].bytes() { g.cheat_responder(c); } }
                    "mouse" => { let dx = a[0].parse().unwrap_or(0); let dy = a[1].parse().unwrap_or(0); input.mouse_motion(&s.settings, dx, dy); }
                    "save" => { let slot: i32 = a[0].parse().unwrap_or(0); g.request_save(slot, a.get(1).map(|x| x.as_str()).unwrap_or("test")); }
                    "load" => { let slot: i32 = a[0].parse().unwrap_or(0); g.load_game(slot); }
                    "exit" => { if a.first().map(|x| x.as_str()) == Some("secret") { g.secret_exit_level(); } else { g.exit_level(); } }
                    "quit" => { g.check_demo_status(); g.finish_recording(); return; }
                    _ => crate::fatal(&format!("bad script command {}", kind)),
                }
            }
        }
        crate::ui::menu::ticker(g);
        if g.rebind_level { g.rebind_level = false; input.clear(); }
        g.demo_quit_key = s.settings.key_demo_quit > 0 && input.keys[s.settings.key_demo_quit as usize & 255];
        let (mut sp, mut ss) = (g.sendpause, g.sendsave);
        let mut cmd = input.build_cmd(g, &s.settings, &mut sp, &mut ss);
        if let Some(b) = bot.as_mut() { cmd = b.cmd(g); }
        g.sendpause = sp; g.sendsave = ss;
        g.netcmds[g.consoleplayer] = cmd;
        g.ticker();
        if let Some(e) = dump_every { if e > 0 && g.gametic % e == 0 { eprintln!("{}", crate::start::state_line(g)); if s.args.has("-monlog") { eprintln!("{}", monsters_near(g, 1024)); } } }
        crate::sound::update_sounds(g, &|_, _| false);
        if let Some(f) = fe.as_mut() {
            let mut wiping = crate::ui::display::display(g, f, 1);
            let t = g.gametic;
            // a melt runs to its end at once; -shotmelt saves its pictures
            let mut mi = 0;
            while wiping {
                if shotmelt && (shots.contains(&t) || (shotall > 0 && t % shotall == 0)) {
                    let pal_l = g.wad.get("PLAYPAL");
                    let pal = &g.wad.data(pal_l)[f.palette * 768..f.palette * 768 + 768];
                    let path = format!("{}/shot_{:06}_melt{:03}.png", shotdir, t, mi);
                    crate::png::write_screen(&path, &f.screen.pixels, pal, &crate::data::tables::GAMMA[f.settings.usegamma.clamp(0, 4) as usize]);
                }
                mi += 1;
                wiping = crate::ui::display::display(g, f, 1);
            }
            if shots.contains(&t) || (shotall > 0 && t % shotall == 0) {
                let pal_l = g.wad.get("PLAYPAL");
                let pal = &g.wad.data(pal_l)[f.palette * 768..f.palette * 768 + 768];
                let path = format!("{}/shot_{:06}.png", shotdir, t);
                crate::png::write_screen(&path, &f.screen.pixels, pal, &crate::data::tables::GAMMA[f.settings.usegamma.clamp(0, 4) as usize]);
            }
        }
        if let Some(m) = g.quit_request.take() {
            if !m.is_empty() { println!("{}", m); }
            g.finish_recording();
            return;
        }
        n += 1;
        if n >= maxtics { g.finish_recording(); println!("{}", state_line(g)); return; }
    }
}

/// One line describing the game for tests.
pub fn state_line(g: &Game) -> String {
    let p = &g.players[g.consoleplayer];
    let (x, y, z, a) = p.mo.map(|m| { let m = &g.level.mobjs[m]; (m.x, m.y, m.z, m.angle) }).unwrap_or((0, 0, 0, 0));
    let mut h: u32 = 0;
    for m in &g.level.mobjs { if !m.removed { h = h.wrapping_mul(31).wrapping_add(m.x as u32 ^ (m.y as u32).rotate_left(7) ^ (m.health as u32).rotate_left(13) ^ m.state as u32); } }
    format!("tic {} lt {} map {} p0 x {} y {} z {} ang {:08x} hp {} ar {} kills {}/{} items {}/{} secrets {}/{} possess {} host {:?} rnd {} {} hash {:08x}",
        g.gametic, g.leveltime, g.map, x >> 16, y >> 16, z >> 16, a, p.health, p.armorpoints, p.killcount, g.totalkills, p.itemcount, g.totalitems,
        p.secretcount, g.totalsecret, p.possess_time, p.host.map(|h| { let m = &g.level.mobjs[h]; (m.kind, m.x >> 16, m.y >> 16, m.health, m.state) }), g.rng.prnd, g.rng.rnd, h)
}

pub fn main() {
    if crate::audio::cli_test(&std::env::args().collect::<Vec<_>>()) { return; }
    let s = setup();
    // -nodraw (e.g. -timedemo -nodraw) or HELLGATE_HEADLESS: no window, no sound
    if s.args.has("-nodraw") || std::env::var_os("HELLGATE_HEADLESS").is_some() {
        run_headless(s);
    } else {
        crate::platform::run(s);
    }
}

/// Monsters near the local player's view object: type, distance, angle relative to view, health.
pub fn monsters_near(g: &Game, range: i32) -> String {
    let Some(v) = g.view_object(g.consoleplayer) else { return String::new() };
    let me = &g.level.mobjs[v];
    let mut out = Vec::new();
    for (id, m) in g.level.mobjs.iter().enumerate() {
        if m.removed || id == v || m.flags & crate::data::tables::MF_COUNTS_AS_KILL == 0 || m.health <= 0 { continue; }
        let d = crate::fixed::approx_distance(m.x.wrapping_sub(me.x), m.y.wrapping_sub(me.y)) >> 16;
        if d > range { continue; }
        let a = crate::fixed::point_to_angle2(me.x, me.y, m.x, m.y).wrapping_sub(me.angle);
        let deg = (a as f64) * 360.0 / 4294967296.0;
        let deg = if deg > 180.0 { deg - 360.0 } else { deg };
        out.push(format!("  #{} k{} d{} a{:.0} hp{}/{} st{}", id, m.kind, d, deg, m.health, g.info.things[m.kind].spawnhealth, m.state));
    }
    out.join("\n")
}
