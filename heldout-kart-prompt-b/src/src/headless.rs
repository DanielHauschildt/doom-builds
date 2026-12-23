//! Running the app without a window: scripted input, screenshots, timing. Used for testing.
use crate::app::{App, Ev, Key};
use std::time::Instant;

fn parse_key(s: &str) -> Option<Key> {
    Some(match s.to_ascii_lowercase().as_str() {
        "up" => Key::Up,
        "down" => Key::Down,
        "left" => Key::Left,
        "right" => Key::Right,
        "enter" => Key::Enter,
        "escape" | "esc" => Key::Escape,
        "tab" => Key::Tab,
        "space" => Key::Space,
        "ctrl" => Key::Ctrl,
        "shift" => Key::Shift,
        "alt" => Key::Alt,
        "backspace" => Key::Backspace,
        "pause" => Key::Pause,
        "minus" => Key::Minus,
        "equals" => Key::Equals,
        "mousel" => Key::MouseL,
        "mouser" => Key::MouseR,
        "mousem" => Key::MouseM,
        k if k.starts_with('f') && k.len() > 1 => Key::F(k[1..].parse().ok()?),
        k if k.chars().count() == 1 => Key::Char(k.chars().next().unwrap()),
        _ => return None,
    })
}

/// Script lines: `<tic> down|up|press <key>`, `<tic> mouse <dx>`, `<tic> shot <file.png>`, `<tic> quit`.
pub fn run(app: &mut App, script: Option<String>, timedemo: bool, maxtics: Option<u64>, wavout: Option<String>) {
    // optional: mix the game's sound through the real mixer into a WAV file
    let mut mixer = wavout.as_ref().map(|_| crate::sound::Mixer::new(crate::sound::load_sfx(&app.wad, &app.info.sfxnames), 44100));
    let mut wav: Vec<i16> = Vec::new();
    let mut frac = 0.0f64;
    let mut cmds: Vec<(u64, Vec<String>)> = Vec::new();
    if let Some(p) = script {
        let text = std::fs::read_to_string(&p).unwrap_or_else(|e| {
            eprintln!("{}: {}", p, e);
            std::process::exit(1)
        });
        for line in text.lines() {
            let l = line.split('#').next().unwrap().trim();
            if l.is_empty() {
                continue;
            }
            let w: Vec<String> = l.split_whitespace().map(|s| s.to_string()).collect();
            if let Ok(t) = w[0].parse::<u64>() {
                cmds.push((t, w[1..].to_vec()));
            }
        }
    }
    let start = Instant::now();
    let mut tic: u64 = 0;
    let mut releases: Vec<(u64, Key)> = Vec::new();
    let max = maxtics.unwrap_or(if cmds.is_empty() { 35 * 60 * 30 } else { cmds.iter().map(|c| c.0).max().unwrap_or(0) + 1 });
    let mut sounds = 0usize;
    loop {
        for (t, c) in cmds.iter().filter(|c| c.0 == tic) {
            let _ = t;
            match c.first().map(|s| s.as_str()) {
                Some("down") => {
                    if let Some(k) = c.get(1).and_then(|s| parse_key(s)) {
                        app.event(Ev::Down(k));
                    }
                }
                Some("up") => {
                    if let Some(k) = c.get(1).and_then(|s| parse_key(s)) {
                        app.event(Ev::Up(k));
                    }
                }
                Some("press") => {
                    if let Some(k) = c.get(1).and_then(|s| parse_key(s)) {
                        app.event(Ev::Down(k));
                        releases.push((tic + 1, k));
                    }
                }
                Some("mouse") => {
                    let dx = c.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
                    app.event(Ev::MouseMove(dx, 0));
                }
                Some("shot") => {
                    app.draw();
                    if let Some(p) = c.get(1) {
                        if let Err(e) = app.screenshot(p) {
                            eprintln!("{}: {}", p, e);
                        }
                    }
                }
                Some("quit") => app.quit = true,
                Some("save") => {
                    let n = c.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                    if let Err(e) = app.save_game(n) {
                        println!("save failed: {}", e);
                    }
                }
                Some("load") => {
                    let n = c.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                    if let Err(e) = app.load_game(n) {
                        println!("load failed: {}", e);
                    }
                }
                Some("sum") => {
                    if let Some(w) = &app.world {
                        println!("sum tic {} world tic {} checksum {:016x}", tic, w.tic, w.checksum());
                    }
                }
                // hand the player's kart to the computer driver and back
                Some("auto") => app.autoplay = c.get(1).map_or(true, |v| v == "on"),
                Some("log") => {
                    if let Some(w) = &app.world {
                        let k = &w.karts[0];
                        println!("tic {} state {:?} lap {} place {} pos ({:.0},{:.0}) speed {:.1} item {:?} x{} finished {}", tic, app.state, k.lap, k.place, k.x, k.y, k.speed(), k.item, k.item_count, k.finished);
                    } else {
                        println!("tic {} state {:?}", tic, app.state);
                    }
                }
                _ => {}
            }
        }
        for (t, k) in releases.clone() {
            if t == tic {
                app.event(Ev::Up(k));
            }
        }
        releases.retain(|r| r.0 > tic);
        if app.quit || app.demo_done && timedemo {
            break;
        }
        app.tick();
        sounds += app.sounds.len();
        if let Some(m) = mixer.as_mut() {
            for p in app.sounds.drain(..) {
                m.play(p);
            }
            let (e, v, p) = app.engine;
            m.engine(e, if app.paused || app.menu_open() { 0.0 } else { v }, p);
            frac += 44100.0 / 35.0;
            let n = frac as usize;
            frac -= n as f64;
            let mut buf = vec![0i16; n * 2];
            m.mix(&mut buf);
            wav.extend_from_slice(&buf);
        }
        app.sounds.clear();
        if timedemo {
            app.draw();
        }
        tic += 1;
        if tic >= max || app.quit {
            break;
        }
    }
    app.flush_demo();
    if let Some(path) = wavout {
        let peak = wav.iter().map(|v| (*v as i32).abs()).max().unwrap_or(0);
        let rms = (wav.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / wav.len().max(1) as f64).sqrt();
        let mut b = Vec::with_capacity(44 + wav.len() * 2);
        let data_len = (wav.len() * 2) as u32;
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + data_len).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&44100u32.to_le_bytes());
        b.extend_from_slice(&(44100u32 * 4).to_le_bytes());
        b.extend_from_slice(&4u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&data_len.to_le_bytes());
        for v in &wav {
            b.extend_from_slice(&v.to_le_bytes());
        }
        match std::fs::write(&path, b) {
            Ok(()) => println!("wrote {} ({:.1} s, peak {}, rms {:.0})", path, wav.len() as f64 / 2.0 / 44100.0, peak, rms),
            Err(e) => println!("{}: {}", path, e),
        }
    }
    let secs = start.elapsed().as_secs_f64();
    if timedemo {
        println!("timed {} gametics in {} realtics ({:.1} fps)", tic, (secs * 35.0).round(), tic as f64 / secs.max(1e-9));
    }
    if let Some(w) = &app.world {
        println!("checksum {:016x} tic {} sounds {}", w.checksum(), w.tic, sounds);
        let p = &w.karts[0];
        println!("player place {} lap {} finished {} laps {:?}", p.place, p.lap, p.finished, p.lap_tics);
        println!("stats {}", w.stats.iter().map(|(k, v)| format!("{}={}", k, v)).collect::<Vec<_>>().join(" "));
    } else if let Some((c, t)) = app.last_checksum {
        println!("checksum {:016x} tic {} sounds {}", c, t, sounds);
        println!("{}", app.last_player);
        println!("stats {}", app.last_stats);
    } else {
        println!("ended at tic {} state {:?} sounds {}", tic, app.state, sounds);
    }
}

/// Race every map with eight computer drivers and report course statistics.
pub fn course_test(app: &mut App, only: Option<String>, shots: bool) {
    let maps: Vec<(u8, u8)> = if app.game == 2 { (1..=32).map(|m| (1, m)).collect() } else { (1..=4).flat_map(|e| (1..=9).map(move |m| (e, m))).collect() };
    for (e, m) in maps {
        let lump = crate::app::map_lump(app.game, e, m);
        if let Some(o) = &only {
            if !o.split(',').any(|x| x.eq_ignore_ascii_case(&lump)) {
                continue;
            }
        }
        if !app.has_map(e, m) {
            continue;
        }
        app.episode = e;
        app.map = m;
        let t0 = Instant::now();
        if let Err(err) = app.start_race(Some(1)) {
            println!("{} ERROR {}", lump, err);
            continue;
        }
        let build = t0.elapsed().as_secs_f64();
        if std::env::var("START_DEBUG").is_ok() { start_debug(app); }
        let w = app.world.as_mut().unwrap();
        w.autopilot = true;
        let route = w.nav.route_len;
        let fin = w.finish_kind;
        let mut t = 0;
        let mut trails: Vec<Vec<(f64, f64)>> = vec![Vec::new(); 8];
        while !w.karts.iter().all(|k| k.finished) && t < 35 * 60 * 8 {
            w.tick(crate::game::TicCmd::default());
            w.sounds.clear();
            if t % 4 == 0 {
                for (i, k) in w.karts.iter().enumerate() {
                    trails[i].push((k.x, k.y));
                }
            }
            t += 1;
        }
        let finished = w.karts.iter().filter(|k| k.finished).count();
        let best = w.karts.iter().filter(|k| k.finished).map(|k| k.finish_tic).min().unwrap_or(-1);
        let laps: Vec<i32> = w.karts.iter().flat_map(|k| k.lap_tics.iter().cloned()).collect();
        let avg_lap = if laps.is_empty() { 0.0 } else { laps.iter().sum::<i32>() as f64 / laps.len() as f64 / 35.0 };
        println!("{:6} route {:6.0} ({}) build {:.2}s finished {}/8 winner {:6.1}s avg lap {:5.1}s rescues {:3} packs {}", lump, route, fin, build, finished, best as f64 / 35.0, avg_lap, w.rescues, w.mobjs.iter().filter(|m| m.kind == crate::game::MKind::Pack).count());
        let on_route = w.lifts.iter().filter(|l| w.nav.route.iter().any(|&(x, y)| w.level.sector_at(x, y) == l.sector)).count();
        println!("       lifts {} on route {} used {} teleports {}", w.lifts.len(), on_route, w.stats.get("lift").unwrap_or(&0), w.stats.get("teleport").unwrap_or(&0));
        if shots {
            let (iw, ih, img) = crate::debugmap::render(w, 900, &trails);
            let _ = std::fs::write(format!("out/course_{}.png", lump), crate::png::encode_rgb(iw, ih, &img));
        }
    }
}

pub fn start_debug(app: &App) {
    let w = app.world.as_ref().unwrap();
    let (sx, sy, _) = w.start;
    let c = w.nav.cell_of(sx, sy).unwrap();
    let s = w.level.sector_at(sx, sy);
    let sec = &w.level.sectors[s];
    println!("start ({},{}) cell valid {} clear {} dist {} sector {} floor {} ceil {} special {} tag {}", sx, sy, w.nav.valid[c as usize], w.nav.clear[c as usize], w.nav.dist[c as usize], s, sec.floor, sec.ceil, sec.special, sec.tag);
    if let Ok(v) = std::env::var("DBG_LINES") {
        let lifts: Vec<(usize, f64, f64)> = w.lifts.iter().map(|l| (l.sector, l.low, l.high)).collect();
        for l in v.split(',').filter_map(|x| x.parse::<usize>().ok()) {
            let ln = &w.level.lines[l];
            println!("line {} front {} back {:?} flags {} pass f->b {} b->f {} wall {}", l, ln.front, ln.back, ln.flags, crate::game::nav::line_passable(&w.level, &lifts, l, true), crate::game::nav::line_passable(&w.level, &lifts, l, false), crate::game::nav::wall_line(&w.level, l));
        }
    }
    if let Ok(v) = std::env::var("DBG_ROUTE") {
        let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        for (i, &(x, y)) in w.nav.route.iter().enumerate() {
            if x >= p[0] && x <= p[2] && y >= p[1] && y <= p[3] {
                let s = w.level.sector_at(x, y);
                println!("route {} ({},{}) sector {} floor {} dist {:.0}", i, x, y, s, w.level.sectors[s].floor, w.nav.dist_smooth(x, y));
            }
        }
    }
    if let Ok(v) = std::env::var("DBG_EDGE") {
        let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        let lifts: Vec<(usize, f64, f64)> = w.lifts.iter().map(|l| (l.sector, l.low, l.high)).collect();
        let a = w.nav.cell_of(p[0], p[1]).unwrap();
        for (dx, dy) in [(0, 1), (1, 0), (-1, 0), (0, -1)] {
            let b = w.nav.idx(a % w.nav.w + dx, a / w.nav.w + dy).unwrap();
            let (bx, by) = w.nav.center(b);
            println!("edge {:?} -> {:?} sec {} -> {} valid {} {} cost {:?}", w.nav.center(a), (bx, by), w.nav.sector[a as usize], w.nav.sector[b as usize], w.nav.valid[a as usize], w.nav.valid[b as usize], crate::game::nav::edge_cost(&w.nav, &w.level, &lifts, &|_| false, a, b));
            w.level.lines_in_box(p[0].min(bx) - 1.0, p[1].min(by) - 1.0, p[0].max(bx) + 1.0, p[1].max(by) + 1.0, |l| {
                let (lx, ly, ldx, ldy) = w.level.line_vec(l);
                let (ax, ay) = w.nav.center(a);
                if crate::level::seg_intersect(ax, ay, bx - ax, by - ay, lx, ly, ldx, ldy).is_some() { println!("   crosses line {}", l); }
            });
        }
    }
    let (mut cx, mut cy) = (c % w.nav.w, c / w.nav.w);
    if let Ok(v) = std::env::var("DBG_AT") {
        let p: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        let c2 = w.nav.cell_of(p[0], p[1]).unwrap();
        cx = c2 % w.nav.w;
        cy = c2 / w.nav.w;
    }
    for dy in (-16..=16).rev() {
        let mut line = String::new();
        for dx in -16..=16 {
            let Some(n) = w.nav.idx(cx + dx, cy + dy) else { continue };
            let n = n as usize;
            let sec = w.nav.sector[n] as usize;
            line.push(if dx == 0 && dy == 0 { '@' } else if !w.nav.valid[n] { '.' } else if w.nav.dist[n].is_finite() { 'o' } else { (b'a' + (sec % 26) as u8) as char });
        }
        println!("{}", line);
    }
}
