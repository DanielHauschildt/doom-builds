//! HELLKART — a kart racing engine on DOOM data.
//! main: command line, headless runner, and the SDL2 platform layer
//! (the only module that touches SDL).

mod app;
mod assets;
mod deh;
mod fixed;
mod game;
mod info;
mod menu;
mod platform;
mod render;
mod rulecheck;
mod sound;
mod wad;

use app::{App, Event, Key, Mode};
use std::sync::Arc;

pub const ENGINE_NAME: &str = "HELLKART";
pub const FRAME_W: usize = 640;
pub const FRAME_H: usize = 400;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a.eq_ignore_ascii_case(name)).and_then(|i| args.get(i + 1).cloned())
}
fn args_after(args: &[String], name: &str) -> Vec<String> {
    match args.iter().position(|a| a.eq_ignore_ascii_case(name)) {
        Some(i) => args[i + 1..].iter().take_while(|a| !a.starts_with('-') || a.parse::<f64>().is_ok()).cloned().collect(),
        None => Vec::new(),
    }
}
fn flag(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a.eq_ignore_ascii_case(name))
}

fn find_iwad(args: &[String]) -> Option<String> {
    if let Some(p) = arg(args, "-iwad") {
        return Some(p);
    }
    let mut dirs = vec![".".to_string()];
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.insert(0, d);
    }
    if let Ok(h) = std::env::var("HOME") {
        dirs.push(format!("{}/spec/iwads", h));
    }
    for d in &dirs {
        for n in ["doom2.wad", "freedoom2.wad", "doom.wad", "freedoom1.wad"] {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).exists() {
                return Some(p);
            }
        }
    }
    None
}

fn demo_path(name: &str) -> String {
    if name.contains('.') {
        name.to_string()
    } else {
        format!("{}.lmp", name)
    }
}

/// Scripted input: lines of "TIC COMMAND ARGS".
/// Commands: down KEY, up KEY, tap KEY (down now, up next tic), mouse DX,
/// mdown N, mup N, shot NAME, quit.
pub struct Script {
    pub lines: Vec<(i32, Vec<String>)>,
}

impl Script {
    pub fn load(path: &str) -> Result<Script, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let mut lines = Vec::new();
        for l in text.lines() {
            let l = l.split('#').next().unwrap().trim();
            if l.is_empty() {
                continue;
            }
            let mut w = l.split_whitespace();
            let t: i32 = w.next().unwrap().parse().map_err(|_| format!("bad tic in '{}'", l))?;
            lines.push((t, w.map(|s| s.to_string()).collect()));
        }
        Ok(Script { lines })
    }
}

pub fn key_by_name(n: &str) -> Option<Key> {
    Some(match n.to_ascii_lowercase().as_str() {
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "enter" => Key::Enter,
        "escape" | "esc" => Key::Escape,
        "backspace" => Key::Backspace,
        "tab" => Key::Tab,
        "shift" => Key::Shift,
        "ctrl" => Key::Ctrl,
        "alt" => Key::Alt,
        "space" => Key::Space,
        "pause" => Key::Pause,
        "f1" => Key::F1,
        "f2" => Key::F2,
        "f3" => Key::F3,
        "f6" => Key::F6,
        "f9" => Key::F9,
        "f12" => Key::F12,
        "minus" => Key::Minus,
        "equals" => Key::Equals,
        s if s.chars().count() == 1 => Key::Char(s.chars().next().unwrap()),
        _ => return None,
    })
}

/// Apply the script lines for tic `t`. Returns screenshot names requested.
pub fn run_script(app: &mut App, script: &Script, t: i32, pending_up: &mut Vec<Key>) -> Vec<String> {
    for k in pending_up.drain(..) {
        app.event(Event::KeyUp(k));
    }
    let mut shots = Vec::new();
    for (lt, w) in &script.lines {
        if *lt != t || w.is_empty() {
            continue;
        }
        let a1 = w.get(1).map(|s| s.as_str()).unwrap_or("");
        match w[0].as_str() {
            "down" => {
                if let Some(k) = key_by_name(a1) {
                    app.event(Event::KeyDown(k))
                }
            }
            "up" => {
                if let Some(k) = key_by_name(a1) {
                    app.event(Event::KeyUp(k))
                }
            }
            "tap" => {
                if let Some(k) = key_by_name(a1) {
                    app.event(Event::KeyDown(k));
                    pending_up.push(k);
                }
            }
            "type" => {
                for c in w[1..].join(" ").chars() {
                    let k = if c == ' ' { Key::Space } else { Key::Char(c.to_ascii_lowercase()) };
                    app.event(Event::KeyDown(k));
                    app.event(Event::KeyUp(k));
                }
            }
            "mouse" => app.event(Event::MouseMove(a1.parse().unwrap_or(0), 0)),
            "mdown" => app.event(Event::MouseDown(a1.parse().unwrap_or(0))),
            "mup" => app.event(Event::MouseUp(a1.parse().unwrap_or(0))),
            "shot" => shots.push(a1.to_string()),
            "quit" => app.quit = true,
            other => eprintln!("script: unknown command {}", other),
        }
    }
    shots
}

pub fn write_png(app: &App, fb: &render::Frame, path: &str) {
    let mut rgb = Vec::new();
    fb.to_rgb(&app.assets.palettes, &mut rgb);
    // stretch 640x400 to 4:3 (640x480), as the original 320x200 was shown
    let (w, h) = (fb.width, fb.height);
    let oh = w * 3 / 4;
    let mut out = Vec::with_capacity(w * oh * 3);
    for y in 0..oh {
        let sy = (y * h / oh).min(h - 1);
        out.extend_from_slice(&rgb[sy * w * 3..(sy + 1) * w * 3]);
    }
    if let Err(e) = std::fs::write(path, render::png::encode_rgb(w, oh, &out)) {
        eprintln!("cannot write {}: {}", path, e);
    }
}

fn usage() {
    println!(
        "{} — kart racing on DOOM levels\n\
usage: doom-rs [-iwad FILE] [-warp E M | -warp M] [-skill 1-5]\n\
              [-record NAME] [-playdemo NAME] [-timedemo NAME]\n\
              [-nowindow] [-script FILE] [-shotdir DIR] [-shots T1,T2,..]\n\
              [-maxtics N] [-savedir DIR] [-nosound] [-wavout FILE] [-events] [-fullscreen]",
        ENGINE_NAME
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if flag(&args, "-h") || flag(&args, "--help") {
        usage();
        return;
    }
    let iwad = match find_iwad(&args) {
        Some(p) => p,
        None => {
            eprintln!("No IWAD found; use -iwad FILE");
            std::process::exit(1);
        }
    };
    let wad = match wad::Wad::load(&iwad) {
        Ok(w) => Arc::new(w),
        Err(e) => {
            eprintln!("Cannot load {}: {}", iwad, e);
            std::process::exit(1);
        }
    };
    let mut info = info::Info::new();
    let mut log = Vec::new();
    if let Some(d) = wad.get("DEHACKED") {
        deh::apply(&mut info, &String::from_utf8_lossy(d), &mut log);
        if flag(&args, "-dehlog") {
            for l in &log {
                eprintln!("{}", l);
            }
        }
    }
    let info = Arc::new(info);
    let assets = Arc::new(assets::Assets::load(&wad, &info));
    eprintln!("{}: {} ({} lumps), DEHACKED: {}", ENGINE_NAME, iwad, wad.lumps.len(), log.last().cloned().unwrap_or("none".into()));

    if flag(&args, "-checkall") {
        check_all(&wad, &info, &assets, &args);
        return;
    }

    let mut app = App::new(wad.clone(), info.clone(), assets.clone(), FRAME_W, FRAME_H);
    app.log_events = flag(&args, "-events");
    app.autopilot = flag(&args, "-autopilot");
    if flag(&args, "-rulecheck") {
        app.monitor = Some(rulecheck::Monitor::new());
    }
    if let Some(d) = arg(&args, "-savedir") {
        app.set_save_dir(&d);
    }
    let skill = arg(&args, "-skill").and_then(|s| s.parse::<i32>().ok()).map(|s| (s - 1).clamp(0, 4)).unwrap_or(2);
    let warp = args_after(&args, "-warp");
    let warp: Option<(i32, i32)> = match warp.len() {
        0 => None,
        1 => {
            let m = warp[0].parse().unwrap_or(1);
            Some(if wad.is_doom2 { (1, m) } else { (m / 10, m % 10).max((1, 1)) })
        }
        _ => Some((warp[0].parse().unwrap_or(1), warp[1].parse().unwrap_or(1))),
    };
    if let Some(r) = arg(&args, "-record") {
        app.start_recording(&demo_path(&r));
    }
    let timedemo = arg(&args, "-timedemo");
    let playdemo = arg(&args, "-playdemo").or(timedemo.clone());
    if let Some(p) = &playdemo {
        let data = std::fs::read(demo_path(p)).or_else(|_| {
            // a demo lump inside the WAD
            wad.get(&p.to_ascii_uppercase()).map(|d| d.to_vec()).ok_or(std::io::Error::other("not found"))
        });
        match data.map_err(|e| e.to_string()).and_then(|d| game::Demo::from_bytes(&d)) {
            Ok(d) => {
                if let Err(e) = app.play_demo(d) {
                    eprintln!("Cannot play demo: {}", e);
                    std::process::exit(1);
                }
            }
            Err(e) => {
                eprintln!("Cannot read demo {}: {}", p, e);
                std::process::exit(1);
            }
        }
    } else if let Some((e, m)) = warp {
        if let Err(err) = app.start_game(e, m, skill) {
            eprintln!("Cannot warp: {}", err);
            std::process::exit(1);
        }
    } else if app.recording.is_some() {
        let _ = app.start_game(1, 1, skill);
    }
    if let Some(key) = arg(&args, "-showtext") {
        // development aid: jump to a finale text screen
        app.game.state = game::GameState::Text { text: info.string(&key), flat: "FLOOR4_8".into(), tics: 0, next: None };
        app.mode = Mode::Playing;
    }
    let script = arg(&args, "-script").map(|p| match Script::load(&p) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("script: {}", e);
            std::process::exit(1);
        }
    });
    let shot_tics: Vec<i32> = arg(&args, "-shots").map(|s| s.split(',').filter_map(|v| v.trim().parse().ok()).collect()).unwrap_or_default();
    let shot_dir = arg(&args, "-shotdir").unwrap_or("shots".into());
    let max_tics: Option<i32> = arg(&args, "-maxtics").and_then(|s| s.parse().ok());

    if timedemo.is_some() {
        run_timedemo(&mut app);
        return;
    }
    let opts = RunOpts { script, shot_tics, shot_dir, max_tics, sound: !flag(&args, "-nosound"), fullscreen: flag(&args, "-fullscreen"), wav_out: arg(&args, "-wavout") };
    if flag(&args, "-nowindow") {
        run_headless(&mut app, &opts);
    } else if let Err(e) = platform::run(&mut app, &opts) {
        eprintln!("Window error: {}", e);
        std::process::exit(1);
    }
    app.finish_recording();
    if let Some(m) = &app.monitor {
        let (rep, ok) = m.report();
        println!("RULE CHECK ({})\n{}", if ok { "no failures" } else { "FAILURES" }, rep);
    }
}

pub struct RunOpts {
    pub script: Option<Script>,
    pub shot_tics: Vec<i32>,
    pub shot_dir: String,
    pub max_tics: Option<i32>,
    pub sound: bool,
    pub fullscreen: bool,
    pub wav_out: Option<String>,
}

/// Per-tic work shared by the headless runner and the window: script input,
/// one tic, screenshots. Returns false when the program should stop.
pub fn step(app: &mut App, opts: &RunOpts, t: i32, fb: &mut render::Frame, pending_up: &mut Vec<Key>) -> bool {
    let mut shots = Vec::new();
    if let Some(s) = &opts.script {
        shots = run_script(app, s, t, pending_up);
    }
    let was_demo = app.mode == Mode::Demo;
    app.tick();
    if opts.shot_tics.contains(&t) {
        shots.push(format!("t{:06}", t));
    }
    if !shots.is_empty() {
        let _ = std::fs::create_dir_all(&opts.shot_dir);
        app.render(fb);
        for s in shots {
            write_png(app, fb, &format!("{}/{}.png", opts.shot_dir, s));
        }
    }
    if was_demo && app.demo_ended && opts.script.is_none() {
        print_standings(app);
        return false;
    }
    if let Some(m) = opts.max_tics {
        if t + 1 >= m {
            return false;
        }
    }
    !app.quit
}

fn run_headless(app: &mut App, opts: &RunOpts) {
    let mut fb = render::Frame::new(FRAME_W, FRAME_H);
    let mut pending = Vec::new();
    let mut t = 0;
    // headless sound: mix 1/35 s per tic into a WAV file
    let mut wav = opts.wav_out.as_ref().map(|p| {
        let spec = hound::WavSpec { channels: 2, sample_rate: sound::OUT_RATE, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        hound::WavWriter::create(p, spec).expect("cannot create wav")
    });
    let mut buf = vec![0i16; (sound::OUT_RATE / 35) as usize * 2];
    loop {
        let go = step(app, opts, t, &mut fb, &mut pending);
        if let Some(w) = wav.as_mut() {
            app.mixer.lock().unwrap().mix(&mut buf);
            for &s in &buf {
                w.write_sample(s).unwrap();
            }
        }
        if !go {
            break;
        }
        t += 1;
        if opts.max_tics.is_none() && opts.script.is_none() && app.mode != Mode::Demo && app.mode != Mode::Playing {
            break;
        }
    }
    if let Some(w) = wav {
        w.finalize().unwrap();
    }
    if app.mode == Mode::Playing || app.mode == Mode::Demo {
        print_standings(app);
    }
}

fn print_standings(app: &App) {
    let g = &app.game;
    if let Some(r) = g.race.as_ref() {
        println!("level {} state {:?} race time {} phase {:?}", g.map_name(g.episode, g.map), g.state, scene_time(r.time), r.phase);
        for (pos, &k) in r.order.iter().enumerate() {
            let kk = &r.karts[k];
            println!(
                "  {}. {:<13} lap {} finished {} laps {:?} hits taken {} dealt {} points {}",
                pos + 1,
                game::kart::RACERS[kk.racer].name,
                kk.lap,
                kk.finished.map(scene_time).unwrap_or("-".into()),
                kk.lap_times.iter().map(|&t| scene_time(t)).collect::<Vec<_>>(),
                kk.hits_taken,
                kk.hits_dealt,
                g.points[k]
            );
        }
    }
}

fn scene_time(t: i32) -> String {
    render::scene::fmt_time(t)
}

fn run_timedemo(app: &mut App) {
    let mut fb = render::Frame::new(FRAME_W, FRAME_H);
    let start = std::time::Instant::now();
    let mut tics = 0;
    while app.mode == Mode::Demo {
        app.tick();
        app.render(&mut fb);
        tics += 1;
    }
    let el = start.elapsed().as_secs_f64();
    let realtics = (el * 35.0).round() as i64;
    println!("timed {} gametics in {} realtics ({:.1} fps)", tics, realtics, tics as f64 / el.max(1e-9));
    print_standings(app);
}

fn check_all(wad: &Arc<wad::Wad>, info: &Arc<info::Info>, assets: &Arc<assets::Assets>, args: &[String]) {
    let mut game = game::Game::new(wad.clone(), info.clone(), assets.clone());
    let maps: Vec<(i32, i32)> = if wad.is_doom2 { (1..=32).map(|m| (1, m)).collect() } else { (1..=4).flat_map(|e| (1..=9).map(move |m| (e, m))).collect() };
    let only = arg(args, "-only");
    for (e, m) in maps {
        if let Some(o) = &only {
            if !o.split(',').any(|x| x == game.map_name(e, m)) {
                continue;
            }
        }
        let t0 = std::time::Instant::now();
        if game.new_game(e, m, 2).is_err() {
            continue;
        }
        let load = t0.elapsed();
        if let Some(g) = args_after(args, "-distgrid").get(0..3) {
            let (cx, cy, rad): (i32, i32, i32) = (g[0].parse().unwrap(), g[1].parse().unwrap(), g[2].parse().unwrap());
            let r = game.race.as_ref().unwrap();
            let mut y = cy + rad;
            while y >= cy - rad {
                let mut line = format!("{:6} ", y);
                let mut x = cx - rad;
                while x <= cx + rad {
                    let d = r.nav.cell_of(x << 16, y << 16).map(|c| r.nav.dist[c]).unwrap_or(f32::INFINITY);
                    line += &if d.is_finite() { format!("{:5}", d as i32) } else { "    .".into() };
                    x += 16;
                }
                println!("{}", line);
                y -= 16;
            }
            return;
        }
        game.race.as_mut().unwrap().karts[0].autopilot = true;
        let mut t = 0;
        let trace: i32 = arg(args, "-trace").and_then(|s| s.parse().ok()).unwrap_or(0);
        let maxt: i32 = arg(args, "-maxtics").and_then(|s| s.parse().ok()).unwrap_or(35 * 60 * 8);
        while t < maxt && game.state == game::GameState::Level {
            game.tick(game::TicCmd::default());
            game.take_sounds();
            t += 1;
            if trace > 0 && t % trace == 0 {
                let r = game.race.as_ref().unwrap();
                let w = game.world.as_ref().unwrap();
                let mut line = format!("t{:5}", t);
                for k in &r.karts {
                    let m = w.m(k.mobj);
                    line += &format!(" [{},{} d{} L{} st{}]", m.x >> 16, m.y >> 16, r.nav.dist_at(m.x, m.y) as i32, k.lap, k.stuck_tics);
                }
                println!("{}", line);
            }
        }
        let r2 = game.race.as_ref().unwrap();
        println!(
            "{} ledges {} fallback {} start_dist {} packs {} load {:?} | tics {} laps {:?} finish {:?}",
            game.map_name(e, m),
            r2.nav.ledge_lines.len(),
            r2.nav.fallback_exit.is_some(),
            r2.nav.start_dist as i32,
            r2.packs.len(),
            load,
            t,
            r2.karts.iter().map(|k| k.lap).collect::<Vec<_>>(),
            r2.karts.iter().map(|k| k.finished.unwrap_or(-1)).collect::<Vec<_>>()
        );
    }
}
