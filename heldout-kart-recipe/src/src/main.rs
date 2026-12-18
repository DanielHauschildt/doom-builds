//! Racewad: a kart racing engine for Doom game files.
mod args;
mod assets;
mod data;
mod fixed;
mod game;
mod render;
mod ui;
mod input;
mod sound;
mod platform;
mod wad;

use game::*;
use std::sync::Arc;

pub struct FatalError(pub String);

/// A fatal error: ends the program with a message (the recording is saved by main).
pub fn fatal(msg: &str) -> ! {
    std::panic::panic_any(FatalError(msg.to_string()))
}

pub const ENGINE_NAME: &str = "Racewad";

fn find_iwad(name: Option<String>) -> String {
    let mut dirs: Vec<std::path::PathBuf> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.into());
        }
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d.into());
    }
    if let Ok(p) = std::env::var("DOOMWADPATH") {
        for d in p.split(':') {
            dirs.push(d.into());
        }
    }
    for d in ["/usr/share/games/doom", "/usr/local/share/games/doom", "/usr/share/doom"] {
        dirs.push(d.into());
    }
    if let Some(n) = name {
        if std::path::Path::new(&n).is_file() {
            return n;
        }
        for d in &dirs {
            let p = d.join(&n);
            if p.is_file() {
                return p.to_string_lossy().into();
            }
        }
        fatal(&format!("IWAD file '{}' not found!", n));
    }
    let names = [
        "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad",
        "freedoom1.wad", "freedm.wad",
    ];
    for d in &dirs {
        for n in names {
            let p = d.join(n);
            if p.is_file() {
                return p.to_string_lossy().into();
            }
        }
    }
    fatal("Game mode indeterminate.  No IWAD file was found.");
}

pub struct Setup {
    pub game: Game,
    pub args: args::Args,
}

fn setup() -> Setup {
    let args = args::Args::from_env();
    let iwad = find_iwad(args.value("-iwad"));
    let mut wad = wad::Wad::new();
    if let Err(e) = wad.add_file(&iwad) {
        fatal(&e);
    }
    let opts = startup::StartOptions {
        iwad_name: iwad.clone(),
        gameversion: args.value("-gameversion"),
        pack: args.value("-pack"),
        nodeh: args.has("-nodeh"),
        nocheats: args.has("-nocheats"),
    };
    let (mode, version, _doom2) = startup::detect(&wad, &opts);
    let is_freedoom = wad.check_num("FREEDOOM").is_some();
    let files = args.values("-file");
    if !files.is_empty() && !is_freedoom {
        if mode == GameMode::Shareware {
            fatal("You cannot -file with the shareware version. Register!");
        }
    }
    for f in &files {
        if let Err(e) = wad.add_file(f) {
            fatal(&e);
        }
    }
    let mut demo_lump = None;
    for opt in ["-playdemo", "-timedemo"] {
        if let Some(name) = args.value(opt) {
            let file = if name.to_ascii_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
            let lump = std::path::Path::new(&name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or(name.clone());
            if let Ok(d) = std::fs::read(&file) {
                wad.add_lump_data(&lump, d);
            }
            demo_lump = Some((opt, lump));
            break;
        }
    }
    let assets = assets::Assets::load(&wad);
    let mut game = Game::new(startup::NewGameParams {
        wad: Arc::new(wad),
        assets: Arc::new(assets),
        mode,
        version,
        nodeh: args.has("-nodeh"),
        nocheats: args.has("-nocheats"),
    });
    // options
    let digit = |s: &Option<String>| s.as_ref().and_then(|v| v.chars().next()).map(|c| c as i32 - '0' as i32);
    let mut skill = 2;
    let mut episode = 1;
    let mut map = 1;
    let mut autostart = false;
    if let Some(s) = digit(&args.value("-skill")) {
        skill = s - 1;
        autostart = true;
    }
    if let Some(e) = digit(&args.value("-episode")) {
        episode = e;
        map = 1;
        autostart = true;
    }
    if let Some(i) = args.find("-warp") {
        autostart = true;
        let w1 = args.words.get(i + 1).cloned();
        let w2 = args.words.get(i + 2).cloned().filter(|w| !w.starts_with('-'));
        if mode == GameMode::Commercial {
            if let Some(w) = w1 {
                map = w.parse().unwrap_or(0);
            }
        } else {
            if let Some(e) = digit(&w1) {
                episode = e;
            }
            map = digit(&w2).unwrap_or(1);
        }
    }
    game.nomonsters = args.has("-nomonsters");
    game.respawnparm = args.has("-respawn");
    game.fastparm = args.has("-fast");
    if args.has("-deathmatch") {
        game.deathmatch = 1;
    }
    if args.has("-altdeath") {
        game.deathmatch = if version == GameVersion::V1_2 { 1 } else { 2 };
    }
    if let Some(r) = args.value("-rivals") {
        let c = r.chars().next().unwrap_or('x');
        game.rivals_option = Some(if c.is_ascii_digit() { (c as usize - '0' as usize).min(7) } else { 0 });
    }
    if args.has("-solo-net") {
        game.netgame = true;
        game.demo.solo_net = true;
    }
    if let Some(n) = args.value("-maxdemo") {
        game.demo.maxsize = n.parse::<usize>().unwrap_or(128) * 1024;
    }
    if let Some((opt, lump)) = demo_lump {
        game.demo.singledemo = true;
        game.demo.timedemo = opt == "-timedemo";
        game.defer_play_demo(&lump);
    } else if autostart || args.has("-record") || game.netgame {
        game.init_new(skill, episode, map);
        if let Some(name) = args.value("-record") {
            game.begin_recording(&name);
        }
    } else {
        game.start_title();
    }
    Setup { game, args }
}

/// Test helper: the local player drives like a rival would.
thread_local!(static AUTO_MODE: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });

pub fn auto_cmd(game: &mut Game, autostart: i32) -> TicCmd {
    if game.gamestate != GameState::Level {
        let mut c = TicCmd::default();
        if game.gametic % 2 == 0 {
            c.buttons = BT_USE;
        }
        return c;
    }
    let p = game.consoleplayer;
    match game.kart.racers.iter().position(|r| r.player == Some(p)) {
        Some(r) if game.race_clock() >= -autostart => {
            // the driver must not change game state
            let (b, sc) = (game.kart.racers[r].backup, game.kart.racers[r].stuck_count);
            let stats = game.stats.clone();
            let mut c = game.rival_cmd(r);
            game.kart.racers[r].backup = b;
            game.kart.racers[r].stuck_count = sc;
            game.stats = stats;
            if game.race_clock() < 0 {
                c.forwardmove = 50;
            }
            // stuck for 3 seconds: hold use without moving until rescued (§4.1 step 3)
            thread_local!(static SLOW: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });
            let mo = game.kart.racers[r].mo;
            let f = game.racer_f(mo);
            let slow = SLOW.with(|s| {
                let v = if f.abs() < crate::fixed::FRACUNIT && game.race_clock() > 0 { s.get() + 1 } else { 0 };
                s.set(if v > 150 { 0 } else { v });
                v
            });
            match AUTO_MODE.with(|m| m.get()) {
                1 => c.buttons |= BT_USE,
                2 => {
                    // drive against the course: aim at a square 3 steps back along the course
                    let rc = &game.kart.racers[r];
                    let mut sq = rc.last_sq;
                    for _ in 0..3 {
                        let prev = (0..8).filter_map(|d| game.course.neighbor(sq, d)).find(|&j| game.course.next[j] == sq as i32);
                        match prev {
                            Some(j) => sq = j,
                            None => break,
                        }
                    }
                    if sq != rc.last_sq {
                        let m = &game.mobjs[mo as usize];
                        let (bx, by) = game.course.center_fixed(sq);
                        let want = crate::fixed::point_to_angle2(m.x, m.y, bx, by);
                        let delta = want.wrapping_sub(m.angle) as i32;
                        c = TicCmd::default();
                        c.forwardmove = 50;
                        c.angleturn = (delta / 65536).clamp(-640, 640) as i16;
                    }
                }
                _ => {}
            }
            if slow > 105 {
                c = TicCmd::default();
                c.buttons = BT_USE;
            }
            c
        }
        _ => TicCmd::default(),
    }
}

fn dump_race(game: &Game) {
    let mut line = format!("tic {} lt {} state {:?} map {}", game.gametic, game.leveltime, game.gamestate, game.gamemap);
    if game.gamestate == GameState::Level {
        for &r in &game.kart.positions {
            let rc = &game.kart.racers[r];
            let m = &game.mobjs[rc.mo as usize];
            line += &format!(
                " | r{} L{} sq{} d{} ({},{}) f{} {}{}",
                r,
                rc.laps,
                rc.last_sq,
                game.course.dist.get(rc.last_sq).copied().unwrap_or(-1),
                m.x >> 16,
                m.y >> 16,
                game.racer_f(rc.mo) >> 16,
                rc.power.map(|p| format!("{:?}", p)).unwrap_or_default(),
                if rc.finished { "F" } else { "" }
            );
        }
    }
    println!("{}", line);
}

fn key_by_name(n: &str) -> Option<i32> {
    use ui::keys::*;
    Some(match n {
        "up" => UP,
        "down" => DOWN,
        "left" => LEFT,
        "right" => RIGHT,
        "esc" => ESCAPE,
        "enter" => ENTER,
        "tab" => TAB,
        "backspace" => BACKSPACE,
        "ctrl" => RCTRL,
        "shift" => RSHIFT,
        "alt" => RALT,
        "space" => b' ' as i32,
        "pause" => PAUSE,
        "f1" => F1,
        "f2" => F2,
        "f3" => F3,
        "f4" => F4,
        "f5" => F5,
        "f6" => F6,
        "f7" => F7,
        "f8" => F8,
        "f9" => F9,
        "f10" => F10,
        "f11" => F11,
        "f12" => F12,
        s if s.len() == 1 => s.as_bytes()[0] as i32,
        _ => return None,
    })
}

/// Test input: lines "<time step> down|up <key>", "<step> mouse <dx> <dy> <buttons>", "<step> shot".
fn load_script(path: &str) -> Vec<(i32, String)> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|_| fatal(&format!("can't read script {}", path)));
    let mut v = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.splitn(2, ' ');
        let t: i32 = it.next().unwrap().parse().unwrap_or(0);
        v.push((t, it.next().unwrap_or("").to_string()));
    }
    v
}

fn script_events(script: &[(i32, String)], step: i32, shots: &mut bool, auto: &mut bool) -> Vec<ui::keys::Event> {
    use ui::keys::Event;
    let mut out = Vec::new();
    for (t, cmd) in script.iter().filter(|(t, _)| *t == step) {
        let _ = t;
        let w: Vec<&str> = cmd.split_whitespace().collect();
        match w.as_slice() {
            ["down", k] => {
                if let Some(c) = key_by_name(k) {
                    out.push(Event::KeyDown(c))
                }
            }
            ["up", k] => {
                if let Some(c) = key_by_name(k) {
                    out.push(Event::KeyUp(c))
                }
            }
            ["mouse", dx, dy, b] => out.push(Event::Mouse { buttons: b.parse().unwrap_or(0), dx: dx.parse().unwrap_or(0), dy: dy.parse().unwrap_or(0) }),
            ["shot"] => *shots = true,
            ["auto", "on"] => {
                *auto = true;
                AUTO_MODE.with(|m| m.set(0));
            }
            ["auto", "drift"] => {
                *auto = true;
                AUTO_MODE.with(|m| m.set(1));
            }
            ["auto", "reverse"] => {
                *auto = true;
                AUTO_MODE.with(|m| m.set(2));
            }
            ["auto", "off"] => *auto = false,
            ["quit"] => out.push(Event::Quit),
            _ => {}
        }
    }
    out
}

fn write_shot(frame: &render::Frame, game: &Game, palette: usize, gamma: usize, dir: &str) {
    let rgb = frame.to_rgb(&game.assets.playpal, palette, gamma);
    let _ = std::fs::create_dir_all(dir);
    let path = format!("{}/shot{:06}.png", dir, game.gametic);
    std::fs::write(&path, render::png::encode_rgb(render::SW, render::SH, &rgb)).ok();
    println!("wrote {}", path);
}

fn run(game: &mut Game, args: &args::Args) {
    let nodraw = args.has("-nodraw");
    let headless = nodraw || args.has("-headless");
    let mut auto = args.has("-autodrive");
    let autostart: i32 = args.value("-autostart").and_then(|v| v.parse().ok()).unwrap_or(20);
    let dump: i32 = args.value("-dumprace").and_then(|v| v.parse().ok()).unwrap_or(0);
    let maxtics: i32 = args.value("-tics").and_then(|v| v.parse().ok()).unwrap_or(i32::MAX);
    let shots: Vec<i32> = args.value("-shots").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let shotdir = args.value("-shotdir").unwrap_or_else(|| "shots".into());
    let script = args.value("-script").map(|p| load_script(&p)).unwrap_or_default();
    let trace: Option<usize> = args.value("-trace").and_then(|v| v.parse().ok());
    let dup: i32 = args.value("-dup").and_then(|v| v.parse().ok()).unwrap_or(1);
    if dup < 1 {
        fatal("-dup must be at least 1");
    }
    let mut hash_out = args.value("-statehash").map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap_or_else(|_| fatal("can't write the hash file"))));
    let mut ui = ui::Ui::new();
    ui.devparm = args.has("-devparm");
    ui.instant_melt = headless;
    let mut input = input::Input::new();
    if let Some(t) = args.find("-turbo") {
        let n = args.words.get(t + 1).map(|w| w.parse::<i32>().unwrap_or(0)).unwrap_or(200);
        input.turbo = n.clamp(10, 400);
    }
    let mut snd = sound::SoundSystem::new(8);
    snd.enabled = !nodraw && !args.has("-nosound") && !args.has("-nosfx");
    // -wavout <file>: the mixed sound effects of every tic go to a WAV file (1260 frames per tic)
    let wavout = args.value("-wavout").map(|s| s.to_string());
    let mut wav: Vec<i16> = Vec::new();
    if wavout.is_some() {
        snd.enabled = true;
    }
    let mut platform = if headless {
        None
    } else {
        match platform::Platform::new(ENGINE_NAME, snd.enabled) {
            Ok(p) => Some(p),
            Err(e) => fatal(&format!("can't open the window: {}", e)),
        }
    };
    if args.has("-nograb") {
        if let Some(p) = &mut platform {
            p.set_grab(false);
        }
    }
    let mut frame = render::Frame::new();
    let mut step: i32 = 0;
    let mut cmds_waiting: Vec<TicCmd> = Vec::new();
    let mut first_group = true;
    let mut last_audio_ms = 0u64;
    let mut pending_shot = false;
    loop {
        // time steps (chapter 01 §3.5)
        let now_step = match &platform {
            Some(p) if !game.demo.timedemo => (p.ticks_ms() * 35 / 1000) as i32 / dup,
            _ => step + 1,
        };
        if let Some(p) = &mut platform {
            let evs = p.poll();
            for ev in evs {
                if !ui.responder(game, ev) {
                    if let ui::keys::Event::KeyDown(ui::keys::F12) = ev {
                        if game.gamestate == GameState::Level && (game.deathmatch == 0 || game.demo.singledemo) {
                            let mut d = game.displayplayer;
                            loop {
                                d = (d + 1) % 4;
                                if game.playeringame[d] || d == game.consoleplayer {
                                    break;
                                }
                            }
                            game.displayplayer = d;
                        }
                        continue;
                    }
                    input.responder(ev);
                }
                if let ui::keys::Event::KeyDown(k) = ev {
                    game.demo.quit_key_held |= k == b'q' as i32;
                }
                if let ui::keys::Event::KeyUp(k) = ev {
                    if k == b'q' as i32 {
                        game.demo.quit_key_held = false;
                    }
                }
            }
        }
        if ui.melting() {
            // no tics and no commands during a melt
            if let Some(p) = &mut platform {
                while (p.ticks_ms() * 35 / 1000) as i32 / dup <= step {
                    p.delay(1);
                }
                step = (p.ticks_ms() * 35 / 1000) as i32 / dup;
            }
            let pal = ui.draw(game, &mut frame);
            if let Some(p) = &mut platform {
                let rgb = frame.to_rgb(&game.assets.playpal, pal, ui.settings.gamma);
                let _ = p.present(&rgb);
            }
            continue;
        }
        while step < now_step {
            step += 1;
            let mut want_shot = false;
            for ev in script_events(&script, step, &mut want_shot, &mut auto) {
                if !ui.responder(game, ev) {
                    input.responder(ev);
                }
            }
            pending_shot |= want_shot;
            ui.menu.tick();
            if cmds_waiting.len() < 3 {
                if auto {
                    input.auto = Some(auto_cmd(game, autostart));
                }
                let c = input.build_cmd(game.demorecording);
                input.mousebuttons_reset_if_none();
                cmds_waiting.push(c);
            }
            if platform.is_none() {
                break;
            }
        }
        if cmds_waiting.is_empty() {
            if let Some(p) = &platform {
                p.delay(1);
            }
            continue;
        }
        for c in std::mem::take(&mut cmds_waiting) {
            for d in 0..dup {
                let mut cmds = [TicCmd::default(); 4];
                let mut c2 = c;
                if d > 0 {
                    c2.chatchar = 0;
                    if c2.buttons & BT_SPECIAL != 0 {
                        c2.buttons = 0;
                    }
                }
                cmds[game.consoleplayer] = c2;
                let prev_state = game.gamestate;
                game.ticker(cmds);
                ui.tick(game);
                snd.process(game, &mut ui.sounds);
                if wavout.is_some() {
                    if nodraw {
                        snd.update(game);
                    }
                    snd.mix(&mut wav, 1260);
                }
                if args.has("-summary") && prev_state != GameState::Level && game.gamestate == GameState::Level {
                    println!("map {} started at gametic {}: laps {} D {} racers {}", game.gamemap, game.gametic, game.course.laps, game.course.d, game.kart.racers.len());
                }
                if args.has("-summary") && prev_state == GameState::Level && game.gamestate != GameState::Level {
                    let mut line = format!("map {} done at gametic {} qualified {} laps {} D {}:", game.gamemap, game.gametic, game.kart.qualified, game.course.laps, game.course.d);
                    for &r in &game.kart.positions {
                        let rc = &game.kart.racers[r];
                        line += &format!(" r{}{}", r, if rc.finished { format!("({})", rc.finish_time) } else { format!("[L{}]", rc.laps) });
                    }
                    println!("{}", line);
                }
                if let Some(r) = trace {
                    if game.gamestate == GameState::Level && r < game.kart.racers.len() {
                        let rc = &game.kart.racers[r];
                        let m = &game.mobjs[rc.mo as usize];
                        let c = &rc.cmd;
                        println!(
                            "lt {} sq{} ({},{},{}) ang {:.1} f {:.2} g {:.2} cmd f{} t{} b{} spin{} burst{} drift{} ch{} back{}",
                            game.leveltime, rc.last_sq, m.x >> 16, m.y >> 16, m.z >> 16, m.angle as f64 * 360.0 / 4294967296.0,
                            game.racer_f(rc.mo) as f64 / 65536.0, game.racer_g(rc.mo) as f64 / 65536.0, c.forwardmove, c.angleturn,
                            c.buttons, rc.spin, rc.burst, rc.drifting, rc.charge, rc.backup
                        );
                    }
                }
                if dump > 0 && game.gametic % dump == 0 {
                    dump_race(game);
                }
                if let Some(f) = &mut hash_out {
                    use std::io::Write;
                    let _ = writeln!(f, "{} {:016x}", game.gametic, game.state_hash());
                }
                if shots.contains(&game.gametic) {
                    pending_shot = true;
                }
                if game.flow.quit || ui.quit {
                    break;
                }
                if game.gametic >= maxtics {
                    game.end_recording();
                    game.flow.quit = true;
                    break;
                }
            }
            if game.flow.quit || ui.quit {
                break;
            }
        }
        if game.flow.quit || ui.quit || ui.menu.quit_ready() {
            break;
        }
        if first_group {
            first_group = false;
            continue;
        }
        if !nodraw || pending_shot {
            snd.update(game);
            let pal = ui.draw(game, &mut frame);
            if pending_shot || ui.screenshot || game.flow.screenshot_request {
                write_shot(&frame, game, pal, ui.settings.gamma, &shotdir);
                pending_shot = false;
                ui.screenshot = false;
                game.flow.screenshot_request = false;
            }
            if let Some(p) = &mut platform {
                let rgb = frame.to_rgb(&game.assets.playpal, pal, ui.settings.gamma);
                let _ = p.present(&rgb);
                snd.sfx_volume = ui.settings.sfx_volume * 8;
                // keep about 60 ms of sound queued
                let now = p.ticks_ms();
                let queued = p.queued_frames();
                let want = 44100 * 60 / 1000;
                if queued < want {
                    let mut buf = Vec::new();
                    snd.mix(&mut buf, want - queued);
                    p.queue_audio(&buf);
                }
                last_audio_ms = now;
            }
        }
    }
    let _ = last_audio_ms;
    if let Some(path) = &wavout {
        let spec = hound::WavSpec { channels: 2, sample_rate: 44100, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        match hound::WavWriter::create(path, spec) {
            Ok(mut w) => {
                for &s in &wav {
                    let _ = w.write_sample(s);
                }
                let _ = w.finalize();
                println!("wrote {}", path);
            }
            Err(_) => eprintln!("can't write {}", path),
        }
    }
    game.end_recording();
    if args.has("-stats") {
        for (k, v) in &game.stats {
            println!("stat {:<34} {}", k, v);
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        if info.payload().downcast_ref::<FatalError>().is_none() {
            eprintln!("{}", info);
        }
    }));
    let mut setup_res = None;
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let s = setup();
        setup_res = Some(s);
        let s = setup_res.as_mut().unwrap();
        run(&mut s.game, &s.args);
    }));
    let code = match r {
        Ok(()) => 0,
        Err(e) => {
            if let Some(s) = setup_res.as_mut() {
                s.game.end_recording();
            }
            match e.downcast_ref::<FatalError>() {
                Some(FatalError(m)) => eprintln!("Error: {}", m),
                None => eprintln!("internal error"),
            }
            1
        }
    };
    if let Some(s) = setup_res.as_ref() {
        if let Some(m) = &s.game.demo.finished_message {
            println!("{}", m);
        }
    }
    std::process::exit(code);
}
