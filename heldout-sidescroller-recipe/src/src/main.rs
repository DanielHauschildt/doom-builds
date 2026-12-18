//! Crosscut: a side-scrolling engine for the Freedoom game files.
mod data;
mod fixed;
mod wad;
mod game;
mod ui;
mod render;
mod window;
mod selftest;

use game::{Game, Mode, Version, TicCmd};

pub struct Fatal(pub String);

pub fn fatal(msg: &str) -> ! {
    std::panic::panic_any(Fatal(msg.to_string()))
}

/// Command line (chapter 01 §1.2).
pub struct Args { pub v: Vec<String> }
impl Args {
    pub fn new(raw: Vec<String>) -> Args {
        let mut v = Vec::new();
        for a in raw {
            if let Some(f) = a.strip_prefix('@') {
                match std::fs::read_to_string(f) {
                    Ok(t) => v.extend(split_words(&t)),
                    Err(_) => { eprintln!("No such response file!"); std::process::exit(1); }
                }
            } else { v.push(a); }
        }
        if let Some(i) = v.iter().position(|a| a.eq_ignore_ascii_case("-response")) {
            if let Some(f) = v.get(i + 1).cloned() {
                if let Ok(t) = std::fs::read_to_string(&f) {
                    let words = split_words(&t);
                    v.splice(i..i + 2, words);
                }
            }
        }
        Args { v }
    }
    pub fn find(&self, name: &str) -> Option<usize> { self.v.iter().position(|a| a.eq_ignore_ascii_case(name)) }
    pub fn has(&self, name: &str) -> bool { self.find(name).is_some() }
    pub fn value(&self, name: &str) -> Option<String> { self.find(name).and_then(|i| self.v.get(i + 1).cloned()) }
    pub fn values(&self, name: &str) -> Vec<String> {
        match self.find(name) { Some(i) => self.v[i + 1..].iter().take_while(|a| !a.starts_with('-')).cloned().collect(), None => vec![] }
    }
}

fn split_words(t: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut inq = false;
    let mut has = false;
    for c in t.chars() {
        if c == '"' { inq = !inq; has = true; continue; }
        if c.is_whitespace() && !inq {
            if has { out.push(std::mem::take(&mut cur)); has = false; }
        } else { cur.push(c); has = true; }
    }
    if has { out.push(cur); }
    out
}

fn find_iwad(args: &Args) -> String {
    let names = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"];
    let mut dirs = vec![".".to_string()];
    if let Ok(exe) = std::env::current_exe() { if let Some(d) = exe.parent() { dirs.push(d.display().to_string()); } }
    if let Ok(d) = std::env::var("DOOMWADDIR") { dirs.push(d); }
    if let Ok(p) = std::env::var("DOOMWADPATH") { for d in p.split(':') { dirs.push(d.to_string()); } }
    dirs.push("/usr/share/games/doom".into());
    dirs.push("/usr/local/share/games/doom".into());
    if let Some(w) = args.value("-iwad") {
        if std::path::Path::new(&w).is_file() { return w; }
        for d in &dirs { let p = format!("{}/{}", d, w); if std::path::Path::new(&p).is_file() { return p; } }
        fatal(&format!("IWAD file '{}' not found!", w));
    }
    for d in &dirs { for n in names { let p = format!("{}/{}", d, n); if std::path::Path::new(&p).is_file() { return p; } } }
    fatal("Game mode indeterminate.  No IWAD file was found.");
}

pub struct Setup { pub game: Game, pub args: Args }

fn setup(args: Args) -> Game {
    let iwad = find_iwad(&args);
    let mut w = wad::Wad::new();
    if let Err(e) = w.add_file(&iwad) { fatal(&e); }
    // game by file name, then contents (chapter 16 §16.2)
    let base = std::path::Path::new(&iwad).file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let doom2 = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" | "plutonia.wad" | "tnt.wad" => true,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" | "chex.wad" => false,
        _ => {
            let mut r = None;
            for n in &w.names { if n == "MAP01" { r = Some(true); break; } if n == "E1M1" { r = Some(false); break; } }
            match r { Some(v) => v, None => fatal("Unknown or invalid IWAD file.") }
        }
    };
    let has_not_first = |w: &wad::Wad, n: &str| w.names.iter().skip(1).any(|x| x == n);
    let mut mode = if doom2 { Mode::Commercial } else if has_not_first(&w, "E4M1") { Mode::Retail } else if has_not_first(&w, "E3M1") { Mode::Registered } else { Mode::Shareware };
    let mut version = if mode == Mode::Retail { Version::Ultimate } else {
        let mut v = Version::V1_9;
        for d in ["DEMO1", "DEMO2", "DEMO3"] {
            if let Some(i) = w.names.iter().rposition(|n| n == d) {
                if i == 0 { continue; }
                let b = w.lumps[i].first().copied().unwrap_or(255);
                if b <= 4 || (106..=109).contains(&b) {
                    if b != 109 { eprintln!("warning: game file recordings are of an older version ({b}); using 1.9 rules"); }
                    v = Version::V1_9;
                    break;
                }
            }
        }
        v
    };
    if let Some(gv) = args.value("-gameversion") {
        match gv.as_str() {
            "1.9" => version = Version::V1_9,
            "ultimate" => version = Version::Ultimate,
            "1.2" | "1.666" | "1.7" | "1.8" | "final" | "final2" | "hacx" | "chex" => fatal(&format!("Game version {} is not supported by this engine", gv)),
            _ => { eprintln!("Supported game versions: 1.9, ultimate"); fatal(&format!("Unknown game version '{}'", gv)); }
        }
    }
    if version < Version::Ultimate && mode == Mode::Retail { mode = Mode::Registered; }
    let freedoom = w.find("FREEDOOM").is_some();
    // added files
    let files = args.values("-file");
    if !files.is_empty() {
        if mode == Mode::Shareware && !freedoom { fatal("You cannot -file with the shareware version. Register!"); }
        for f in files { if let Err(e) = w.add_file(&f) { fatal(&e); } }
    }
    for opt in ["-playdemo", "-timedemo"] {
        if let Some(name) = args.value(opt) {
            let path = if name.to_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
            if std::path::Path::new(&path).is_file() { let _ = w.add_file(&path); }
            break;
        }
    }
    let res = game::Res::new(w, mode == Mode::Commercial, mode == Mode::Shareware);
    let mut g = Game::new(res, mode, version);
    if freedoom && !args.has("-nodeh") {
        if let Some(d) = g.res.wad.get("DEHACKED").map(|d| d.to_vec()) { g.apply_dehacked(&d, args.has("-nocheats")); }
    }
    g
}

fn configure(g: &mut Game, args: &Args) {
    let digit = |s: &str| s.chars().next().and_then(|c| c.to_digit(10)).map(|d| d as i32);
    let mut skill = 2; let mut episode = 1; let mut map = 1; let mut autostart = false;
    if let Some(s) = args.value("-skill") { if let Some(d) = digit(&s) { skill = d - 1; autostart = true; } }
    if let Some(s) = args.value("-episode") { if let Some(d) = digit(&s) { episode = d; map = 1; autostart = true; } }
    if let Some(i) = args.find("-warp") {
        if g.mode == Mode::Commercial {
            if let Some(s) = args.v.get(i + 1) { map = s.parse().unwrap_or(1); autostart = true; }
        } else if let Some(s) = args.v.get(i + 1) {
            episode = digit(s).unwrap_or(1);
            map = args.v.get(i + 2).filter(|a| !a.starts_with('-')).and_then(|s| digit(s)).unwrap_or(1);
            autostart = true;
        }
    }
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    if args.has("-deathmatch") { g.deathmatch = 1; }
    if args.has("-altdeath") { g.deathmatch = 2; }
    if let Some(t) = args.value("-timer") { g.timelimit = t.parse().unwrap_or(0); }
    if args.has("-avg") { g.timelimit = 20; }
    if let Some(i) = args.find("-turbo") {
        let n = match args.v.get(i + 1) { Some(s) => s.parse::<i32>().unwrap_or(0), None => 200 };
        g.turbo_scale = n.clamp(10, 400);
    }
    if args.has("-solo-net") { g.netgame = true; g.solonet = true; }
    g.nodraw = args.has("-nodraw");
    g.nofix = args.has("-nofix");
    g.fixall = args.has("-fixall");
    g.finealll = args.has("-fineall");
    g.fixlifts = args.has("-fixlifts");
    g.flow.resave = args.has("-resave");
    if let Some(d) = args.value("-savedir") { g.flow.savedir = d; }
    g.gameskill = skill; g.gameepisode = episode; g.gamemap = map;
    // what to begin with (chapter 01 §1.1 step 5)
    if let Some(n) = args.value("-playdemo") {
        g.flow.singledemo = true;
        g.defered_play_demo(&demo_lump_name(&n));
    } else if let Some(n) = args.value("-timedemo") {
        g.flow.singledemo = true;
        g.flow.timingdemo = true;
        g.defered_play_demo(&demo_lump_name(&n));
    } else if let Some(s) = args.value("-loadgame") {
        g.flow.loadgame_slot = s.chars().next().and_then(|c| c.to_digit(10)).unwrap_or(0) as i32;
        g.gameaction = game::GameAction::LoadGame;
    } else if autostart || args.has("-record") || g.netgame {
        g.init_new(skill, episode, map);
    } else {
        g.start_title();
    }
    if let Some(n) = args.value("-record") {
        let maxdemo = args.value("-maxdemo").and_then(|s| s.parse().ok());
        g.record_demo(&n, maxdemo);
        g.begin_recording();
    }
}

fn demo_lump_name(n: &str) -> String {
    let p = std::path::Path::new(n);
    let stem = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let stem = if stem.to_lowercase().ends_with(".lmp") { stem[..stem.len() - 4].to_string() } else { stem };
    stem.to_uppercase().chars().take(8).collect()
}

fn route_info(g: &mut Game) {
    let maps: Vec<(i32, i32)> = if g.mode == Mode::Commercial { (1..=32).map(|m| (1, m)).collect() } else { (1..=4).flat_map(|e| (1..=9).map(move |m| (e, m))).collect() };
    for (e, m) in maps {
        let t = std::time::Instant::now();
        g.init_new(2, e, m);
        let r = &g.players[0].route;
        let mut highs = Vec::new();
        for k in 1..r.points.len().saturating_sub(1) {
            let (a, b) = (r.points[k], r.points[k + 1]);
            let (sa, sb) = (g.sector_at(a.0, a.1), g.sector_at(b.0, b.1));
            let rise = (g.lv.sectors[sb].floorheight - g.lv.sectors[sa].floorheight) >> 16;
            if rise > 69 { highs.push(format!("{}:{}->{} +{} tags {}/{}", k, sa, sb, rise, g.lv.sectors[sa].tag, g.lv.sectors[sb].tag)); }
        }
        println!("{} L={} pieces={} leads={} ({} ms) high: {}", g.map_name(e, m), r.length >> 16, r.lens.len(), r.leads, t.elapsed().as_millis(), highs.join(", "));
        for l in &g.flow.fixlog { println!("    change: {}", l); }
    }
}

/// A simple player for tests: runs forward, jumps when stuck, shoots targets, uses lines.
pub fn autoplay_cmd(g: &mut Game, stuck: &mut i32) -> TicCmd {
    let mut c = TicCmd::default();
    let p = g.consoleplayer;
    c.sidemove = 50;
    if g.players[p].rspeed.abs() < 2 * 65536 { *stuck += 1; } else { *stuck = 0; }
    if *stuck > 3 && g.leveltime % 2 == 0 { c.buttons |= game::BT_JUMP; }
    if *stuck > 140 && (g.leveltime / 70) % 3 == 0 { c.sidemove = -50; }
    if g.gamestate == game::GameState::Level && g.players[p].mo.is_some() {
        if g.find_target(p).is_some() { c.buttons |= game::BT_ATTACK; }
        if *stuck > 35 && g.leveltime % 3 == 0 { c.buttons |= game::BT_ATTACK; }
        if *stuck % 20 == 6 { c.buttons |= game::BT_USE; }
        if g.players[p].health <= 0 && g.leveltime % 2 == 0 { c.buttons |= game::BT_USE; }
    }
    if g.gamestate != game::GameState::Level && g.gametic % 10 == 0 { c.buttons |= game::BT_ATTACK; }
    c
}

/// Prints what blocks the player's body just ahead on its route (for map tests).
fn diagnose(g: &Game) {
    use game::level::*;
    let p = 0;
    let pl = &g.players[p];
    let Some(mo) = pl.mo else { return };
    let m = &g.mobjs[mo];
    let r = pl.route.leads;
    println!("DIAG {} rpos {}/{} leads {} at ({},{}) z {} gamestate {:?}", g.map_name(g.gameepisode, g.gamemap), pl.rpos >> 16, pl.route.length >> 16, r, m.x >> 16, m.y >> 16, m.z >> 16, g.gamestate);
    for d in [8, 16, 24, 32] {
        let s = (pl.rpos + d * 65536).min(pl.route.length);
        let (x, y) = pl.route.point_at(s);
        let rad = m.radius;
        let b = [y + rad, y - rad, x - rad, x + rad];
        for (i, t) in g.mobjs.iter().enumerate() {
            if i == mo || t.removed || t.flags & game::MF_SOLID == 0 { continue; }
            let bl = t.radius + rad;
            if (t.x - x).abs() < bl && (t.y - y).abs() < bl { println!("  +{} thing {} type {} at ({},{}) flags {:x}", d, i, t.typ, t.x >> 16, t.y >> 16, t.flags); }
        }
        for (i, l) in g.lv.lines.iter().enumerate() {
            if b[BOXRIGHT] <= l.bbox[BOXLEFT] || b[BOXLEFT] >= l.bbox[BOXRIGHT] || b[BOXTOP] <= l.bbox[BOXBOTTOM] || b[BOXBOTTOM] >= l.bbox[BOXTOP] { continue; }
            if game::maputl::box_on_line_side(&b, l) != -1 { continue; }
            match l.backsector {
                None => println!("  +{} one-sided line {} special {}", d, i, l.special),
                Some(bs) => {
                    let (f, k) = (&g.lv.sectors[l.frontsector], &g.lv.sectors[bs]);
                    let top = f.ceilingheight.min(k.ceilingheight) >> 16; let bot = f.floorheight.max(k.floorheight) >> 16;
                    if l.flags & ML_BLOCKING != 0 || top - bot < 56 || bot - (m.z >> 16) > 24 {
                        println!("  +{} line {} special {} tag {} flags {} open {}..{} sectors {}(tag {}) {}(tag {})", d, i, l.special, l.tag, l.flags, bot, top, l.frontsector, f.tag, bs, k.tag);
                    }
                }
            }
        }
    }
}

/// Writes a top view of the level with the route (for map work): lines grey, one-sided white, blocking red,
/// specials yellow, exits green, teleports magenta, the route cyan.
fn map_image(g: &Game, path: &str, mark: Option<(i32, i32)>) {
    use game::level::*;
    let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for v in &g.lv.vertexes { x0 = x0.min(v.x >> 16); x1 = x1.max(v.x >> 16); y0 = y0.min(v.y >> 16); y1 = y1.max(v.y >> 16); }
    let sc = ((x1 - x0).max(y1 - y0) as f64 / 1400.0).max(1.0);
    let w = ((x1 - x0) as f64 / sc) as usize + 20; let h = ((y1 - y0) as f64 / sc) as usize + 20;
    let mut img = vec![0u8; w * h * 3];
    let tr = |x: i32, y: i32| -> (f64, f64) { (((x >> 16) - x0) as f64 / sc + 10.0, (h as f64 - 10.0) - ((y >> 16) - y0) as f64 / sc) };
    let mut line = |img: &mut Vec<u8>, a: (f64, f64), b: (f64, f64), c: [u8; 3]| {
        let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) as usize).max(1);
        for i in 0..=n { let t = i as f64 / n as f64; let (x, y) = ((a.0 + (b.0 - a.0) * t) as usize, (a.1 + (b.1 - a.1) * t) as usize);
            if x < w && y < h { img[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&c); } }
    };
    for l in &g.lv.lines {
        let c = if [11, 52, 51, 124].contains(&l.special) { [0, 255, 0] } else if [39, 97].contains(&l.special) { [255, 0, 255] }
            else if l.special != 0 { [255, 255, 0] } else if l.backsector.is_none() { [255, 255, 255] }
            else if l.flags & ML_BLOCKING != 0 { [255, 60, 60] } else { [110, 110, 110] };
        line(&mut img, tr(l.v1.x, l.v1.y), tr(l.v2.x, l.v2.y), c);
        if [11, 52, 51, 124].contains(&l.special) { let p = tr(l.v1.x, l.v1.y); for d in -5..=5 { line(&mut img, (p.0 + d as f64, p.1 - 5.0), (p.0 + d as f64, p.1 + 5.0), [0, 255, 0]); } }
    }
    let r = &g.players[0].route;
    for k in 1..r.points.len() { line(&mut img, tr(r.points[k - 1].0, r.points[k - 1].1), tr(r.points[k].0, r.points[k].1), [0, 255, 255]); }
    if let Some((mx, my)) = mark { let p = tr(mx << 16, my << 16); for d in -6..=6 { line(&mut img, (p.0 + d as f64, p.1 - 6.0), (p.0 + d as f64, p.1 + 6.0), [255, 128, 0]); } }
    render::write_ppm(path, &img, w, h);
}

/// A hash of the game state, to compare a recording with its playback.
fn state_hash(g: &Game) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut f = |v: i64| { h ^= v as u64; h = h.wrapping_mul(0x100000001b3); };
    f(g.leveltime as i64); f(g.rng.prnd as i64); f(g.gamemap as i64); f(g.gameepisode as i64);
    for m in &g.mobjs { if m.removed { continue; } f(m.x as i64); f(m.y as i64); f(m.z as i64); f(m.health as i64); f(m.state as i64); f(m.typ as i64); }
    for p in 0..4 { if g.playeringame[p] { let pl = &g.players[p]; f(pl.rpos as i64); f(pl.rspeed as i64); f(pl.health as i64); f(pl.killcount as i64); } }
    for s in &g.lv.sectors { f(s.floorheight as i64); f(s.ceilingheight as i64); }
    h
}

fn run_headless(g: &mut Game, args: &Args) {
    if args.has("-routeinfo") { route_info(g); return; }
    if args.has("-selftest") { let f = selftest::selftest(g); std::process::exit(if f == 0 { 0 } else { 1 }); }
    let testgod = args.has("-testgod");
    let autoplay = args.has("-autoplay");
    let mut stuck = 0;
    let verbose = args.has("-verbose");
    let shots = args.value("-shots");
    let every: i64 = args.value("-shotevery").and_then(|s| s.parse().ok()).unwrap_or(35);
    let mut rend = render::Renderer::new(g);
    let mut frame = render::Frame::new();
    let mut rgb = Vec::new();
    let mut lastmap = (-1, -1);
    let maxtics: i64 = args.value("-maxtics").and_then(|s| s.parse().ok()).unwrap_or(i64::MAX);
    let start = std::time::Instant::now();
    g.flow.starttime_ms = 0;
    if args.has("-testfinale") { g.f_start_finale(); }
    let mut n = 0i64;
    let script = args.value("-script").map(|p| window::parse_script(&p)).unwrap_or_default();
    let mut script_i = 0;
    loop {
        g.flow.realtime_ms = start.elapsed().as_millis();
        while script_i < script.len() && script[script_i].0 <= n {
            if script[script_i].1 == ui::Event::KeyDown(-1000) { g.flow.quit = Some((String::new(), 0)); } else { g.responder(script[script_i].1); }
            script_i += 1;
        }
        g.ui_time_step();
        if g.ui.clear_input { g.ui.clear_input = false; g.ui.input.clear(); }
        let mut cmds = [TicCmd::default(); 4];
        if autoplay { cmds[g.consoleplayer] = autoplay_cmd(g, &mut stuck); }
        else { let set = g.ui.set.clone(); let mut inp = std::mem::take(&mut g.ui.input); cmds[g.consoleplayer] = inp.build_cmd(g, &set); g.ui.input = inp; }
        if let Some(t) = args.value("-saveat").and_then(|s| s.parse::<i64>().ok()) {
            if n == t { g.flow.savegame_slot = 0; g.flow.savedescription = "TEST".into(); g.gameaction = game::GameAction::SaveGame; }
        }
        g.flow.key_q_held = g.ui.input.held(g.ui.set.key_demo_quit);
        let map_before = (g.gameepisode, g.gamemap, g.gamestate);
        g.tick(&cmds);
        if testgod && g.gamestate == game::GameState::Level {
            let p = g.consoleplayer;
            g.players[p].cheats |= game::CF_GODMODE;
            g.players[p].health = g.players[p].health.max(100);
            if let Some(mo) = g.players[p].mo { g.mobjs[mo].health = g.mobjs[mo].health.max(100); }
            for a in 0..4 { g.players[p].ammo[a] = g.players[p].maxammo[a]; }
        }
        if args.has("-testexit") && map_before.2 == game::GameState::Level && g.gamestate != game::GameState::Level {
            let pl = &g.players[0];
            println!("COMPLETED {} at tic {} (leveltime {}) kills {}/{} secret {}", g.map_name(map_before.0, map_before.1), g.gametic, g.leveltime, pl.killcount, g.totalkills, g.secretexit);
            std::process::exit(0);
        }
        if verbose {
            if (g.gameepisode, g.gamemap) != lastmap { lastmap = (g.gameepisode, g.gamemap); println!("tic {} level {}", g.gametic, g.map_name(g.gameepisode, g.gamemap)); }
            if g.gametic % 350 == 0 && g.gamestate == game::GameState::Level {
                let pl = &g.players[0];
                println!("tic {} pos {}/{} hp {} kills {}", g.gametic, pl.rpos >> 16, pl.route.length >> 16, pl.health, pl.killcount);
                if g.gametic % 1050 == 700 { if let Some(mo) = pl.mo {
                    let (x, y) = (g.mobjs[mo].x, g.mobjs[mo].y);
                    let s0 = g.sector_of(mo);
                    println!("  at ({}, {}) z {} sector {} f{} c{}", x >> 16, y >> 16, g.mobjs[mo].z >> 16, s0, g.lv.sectors[s0].floorheight>>16, g.lv.sectors[s0].ceilingheight>>16);
                    let mut last = s0;
                    for k in 1..12 {
                        let (nx, ny) = pl.route.point_at((pl.rpos + k * 8 * 65536).min(pl.route.length));
                        let sn = g.sector_at(nx, ny);
                        if sn != last {
                            last = sn;
                            let sd = &g.lv.sectors[sn];
                            println!("  ahead +{} ({}, {}) sector {} f{} c{} tag {} special {} mover {:?}", k * 8, nx >> 16, ny >> 16, sn, sd.floorheight >> 16, sd.ceilingheight >> 16, sd.tag, sd.special, sd.specialdata.is_some());
                            if sd.tag != 0 {
                                for (i, l) in g.lv.lines.iter().enumerate() {
                                    if l.tag == sd.tag && l.special != 0 { println!("     trigger line {} special {} at ({},{})", i, l.special, l.v1.x >> 16, l.v1.y >> 16); }
                                }
                            }
                        }
                    }
                }}
            }
        }
        g.snd.clock += 1;
        if let Some((msg, code)) = g.flow.quit.take() {
            if !msg.is_empty() { println!("{}", msg); }
            if args.has("-statehash") { println!("state {:016x} at gametic {}", state_hash(g), g.gametic); }
            std::process::exit(code);
        }
        if let Some(dir) = &shots {
            if g.gametic as i64 % every == 0 {
                render::render_frame(&mut rend, g, &mut frame);
                render::to_rgb(g, &frame, 0, &mut rgb);
                render::write_ppm(&format!("{}/f{:06}.ppm", dir, g.gametic), &rgb, render::SW, render::SH);
            }
        }
        n += 1;
        if n >= maxtics {
            if args.has("-statehash") { println!("state {:016x} at gametic {}", state_hash(g), g.gametic); }
            if g.flow.rec.is_some() { g.end_recording(); if let Some((m, _)) = g.flow.quit.take() { println!("{}", m); } }
            if verbose { diagnose(g); }
            if let Some(p) = args.value("-mapimage") { let m = g.players[0].mo.map(|m| (g.mobjs[m].x >> 16, g.mobjs[m].y >> 16)); map_image(g, &p, m); }
            break;
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        if info.payload().downcast_ref::<Fatal>().is_some() { return; }
        eprintln!("{}", info);
    }));
    let args = Args::new(std::env::args().skip(1).collect());
    let mut gopt: Option<Game> = None;
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut g = setup(Args::new(args.v.clone()));
        configure(&mut g, &args);
        gopt = Some(g);
        let g = gopt.as_mut().unwrap();
        let config = args.value("-config").unwrap_or_else(|| "default.cfg".into());
        let set = ui::settings::Settings::load(&config);
        g.snd.sfx_volume = set.sfx_volume;
        g.snd.music_volume = set.music_volume;
        g.snd.channels = vec![None; set.snd_channels as usize];
        g.ui.hud.show_messages = set.show_messages != 0;
        g.ui.set = set;
        g.ui.singledemo_start = args.has("-playdemo");
        if args.has("-headless") || args.has("-routeinfo") || args.has("-selftest") {
            run_headless(g, &args);
        } else {
            let opts = window::WindowOpts {
                script: args.value("-script"),
                shots: args.value("-shots"),
                shot_every: args.value("-shotevery").and_then(|s| s.parse().ok()).unwrap_or(0),
                scale: args.value("-scale").and_then(|s| s.parse().ok()).unwrap_or(2),
                config,
            };
            window::run(g, opts);
        }
    }));
    if let Err(e) = r {
        if let Some(g) = gopt.as_mut() { g.flush_recording(); }
        if let Some(f) = e.downcast_ref::<Fatal>() {
            eprintln!("{}", f.0);
        } else {
            eprintln!("internal error");
        }
        std::process::exit(1);
    }
}
