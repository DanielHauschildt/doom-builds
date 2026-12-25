//! Kartoom: a kart racing engine for Freedoom.
mod args;
mod assets;
mod data;
mod engine;
mod fixed;
mod game;
mod platform;
mod png;
mod render;
mod sound;
mod ui;
mod wad;

pub fn fatal(msg: &str) -> ! {
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

fn main() {
    let words: Vec<String> = std::env::args().collect();
    let mut e = engine::Engine::new(words);
    if !e.nodraw && !e.args.has("-headless") && !e.args.has("-shots") && !e.args.has("-maxtics") {
        platform::run(e);
        return;
    }
    let maxtics: Option<i64> = e.args.value("-maxtics").and_then(|v| v.parse().ok());
    // headless run (the window comes later)
    // -shots <tic,tic,...> <prefix>: write PNG pictures after these tics (for testing)
    let shots: Vec<i64> = e.args.value("-shots").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let shot_prefix = e.args.index("-shots").and_then(|i| e.args.words.get(i + 2).cloned()).unwrap_or_else(|| "shot".into());
    // -wavout <file>: mix the sounds and music of a headless run into a WAV file (for testing)
    let mut wav = e.args.value("-wavout").map(|f| {
        let spec = hound::WavSpec { channels: 2, sample_rate: 44100, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        (hound::WavWriter::create(f, spec).expect("wav"), sound::mixer::Mixer::new(&e.wad, 44100), vec![0i16; 2 * 1260])
    });
    let mut n = 0i64;
    loop {
        e.tic();
        n += 1;
        if let Some((w, m, buf)) = wav.as_mut() {
            e.game.update_sounds(n as f64 * 1000.0 / 35.0);
            for ev in e.game.sound.events.drain(..) {
                m.handle(&ev);
            }
            m.render(buf);
            for s in buf.iter() {
                w.write_sample(*s).unwrap();
            }
        } else {
            e.game.sound.events.clear();
        }
        if let Some(cp) = e.args.value("-coursepng") {
            if e.in_level() && e.game.leveltime == 1 {
                course_png(&e.game, &cp);
            }
        }
        if shots.contains(&n) {
            let path = format!("{}{:05}.png", shot_prefix, n);
            e.screenshot(&path);
        }
        if let Some(q) = e.game.flow.quit.take() {
            if !q.is_empty() {
                println!("{}", q);
            }
            break;
        }
        if let Some(every) = e.args.value("-debugrace").and_then(|v| v.parse::<i64>().ok()) {
            if n % every == 0 && e.in_level() {
                debug_race(&e.game);
                if let Some(v) = e.args.value("-near") { let v: Vec<f64> = v.split(',').map(|x| x.parse().unwrap()).collect(); debug_near(&e.game, v[0], v[1], v[2]); }
            }
        }
        if let Some(w) = e.args.value("-watch").and_then(|v| v.parse::<usize>().ok()) {
            let wfrom: i32 = e.args.value("-wfrom").and_then(|v| v.parse().ok()).unwrap_or(100);
            if e.in_level() && e.game.leveltime >= wfrom && e.game.leveltime < wfrom + 40 {
                let g = &e.game;
                let rc = &g.race.racers[w];
                let m = &g.mobjs[rc.mo as usize];
                println!("t{} x {:.2} y {:.2} z {:.2} fz {:.2} mom {:.2},{:.2} ang {:08x} f {:.2} g {:.2} cmd {:?} air {}", g.leveltime, m.x as f64/65536.0, m.y as f64/65536.0, m.z as f64/65536.0, m.floorz as f64/65536.0, m.momx as f64/65536.0, m.momy as f64/65536.0, m.angle, g.racer_f(rc.mo) as f64/65536.0, g.racer_g(rc.mo) as f64/65536.0, rc.cmd, rc.air);
            }
        }
        if maxtics.map(|m| n >= m).unwrap_or(false) {
            break;
        }
    }
    e.game.end_recording();
    if e.args.has("-statehash") {
        println!("statehash {:016x} gametic {} leveltime {}", state_hash(&e.game), e.game.gametic, e.game.leveltime);
    }
    if let Some((w, _, _)) = wav {
        w.finalize().unwrap();
    }
}

fn debug_race(g: &game::Game) {
    let r = &g.race;
    println!("tic {} clock {} D {} laps {} start_sq {} grid_angle {:08x} over {:?}", g.leveltime, g.leveltime - 105, r.d, r.laps, r.start_sq, r.grid_angle, r.over_at);
    for &i in &r.order {
        let rc = &r.racers[i];
        let m = &g.mobjs[rc.mo as usize];
        println!(
            "  pos {} racer {} {:?}{:?} x {:.1} y {:.1} z {:.1} f {:.2} lap {} prog {} pow {} burst {} spin {} drift {} chg {} fin {} best {:?}",
            rc.position, i, rc.player, rc.rival, m.x as f64 / 65536.0, m.y as f64 / 65536.0, m.z as f64 / 65536.0,
            g.racer_f(rc.mo) as f64 / 65536.0, rc.laps, r.progress(i), rc.power, rc.burst, rc.spin, rc.drifting, rc.charge, rc.finished, rc.best_lap
        );
    }
}
#[allow(dead_code)]
pub fn debug_near(g: &game::Game, x: f64, y: f64, r: f64) {
    for (i, m) in g.mobjs.iter().enumerate() {
        if m.removed { continue; }
        let (mx, my) = (m.x as f64 / 65536.0, m.y as f64 / 65536.0);
        if (mx - x).abs() < r && (my - y).abs() < r {
            println!("  mobj {} type {} ({}) at {:.1},{:.1} flags {:x} radius {}", i, m.ty, data::MOBJLABELS[m.ty], mx, my, m.flags, m.radius >> 16);
        }
    }
}

fn state_hash(g: &game::Game) -> u64 {
    let mut h: u64 = 1469598103934665603;
    let mut mix = |v: i64| {
        h ^= v as u64;
        h = h.wrapping_mul(1099511628211);
    };
    for m in &g.mobjs {
        if m.removed { continue; }
        mix(m.x as i64); mix(m.y as i64); mix(m.z as i64); mix(m.angle as i64); mix(m.momx as i64); mix(m.momy as i64);
    }
    mix(g.rng.prnd as i64);
    for r in &g.race.racers { mix(r.laps as i64); mix(r.position as i64); }
    h
}

/// Debug picture of the course (§2.2): squares by distance, goals green, start red, slots blue, lines white.
pub fn course_png(g: &game::Game, path: &str) {
    let r = &g.race;
    let s = 4usize; // pixels per square
    let (w, h) = (r.ncols as usize * s, r.nrows as usize * s);
    let mut rgb = vec![0u8; w * h * 3];
    let maxd = r.dist.iter().copied().max().unwrap_or(1).max(1);
    for sq in 0..r.open.len() {
        let c = sq % r.ncols as usize;
        let row = sq / r.ncols as usize;
        let col: [u8; 3] = if r.goal[sq] {
            [0, 255, 0]
        } else if sq == r.start_sq {
            [255, 0, 0]
        } else if r.dist[sq] >= 0 {
            let t = (r.dist[sq] as i64 * 200 / maxd as i64) as u8;
            [55 + t, 55 + t / 2, 255 - t]
        } else if r.open[sq] {
            [60, 60, 60]
        } else {
            [0, 0, 0]
        };
        for yy in 0..s {
            for xx in 0..s {
                let px = c * s + xx;
                let py = h - 1 - (row * s + yy);
                let o = (py * w + px) * 3;
                rgb[o..o + 3].copy_from_slice(&col);
            }
        }
    }
    let to_px = |x: i32, y: i32| -> (i64, i64) {
        let fx = ((x as i64) - (r.col0 as i64 * 32 << 16)) * s as i64 / (32 << 16);
        let fy = ((y as i64) - (r.row0 as i64 * 32 << 16)) * s as i64 / (32 << 16);
        (fx, h as i64 - 1 - fy)
    };
    let mut plot = |x: i64, y: i64, c: [u8; 3]| {
        if x >= 0 && y >= 0 && (x as usize) < w && (y as usize) < h {
            let o = (y as usize * w + x as usize) * 3;
            rgb[o..o + 3].copy_from_slice(&c);
        }
    };
    for l in &g.lines {
        let (a, b) = (to_px(l.v1.0, l.v1.1), to_px(l.v2.0, l.v2.1));
        let n = (a.0 - b.0).abs().max((a.1 - b.1).abs()).max(1);
        let c = if l.backsector.is_none() { [255, 255, 255] } else if l.flags & 3 != 0 { [255, 128, 0] } else { [140, 140, 140] };
        for i in 0..=n {
            plot(a.0 + (b.0 - a.0) * i / n, a.1 + (b.1 - a.1) * i / n, c);
        }
    }
    for rc in &r.racers {
        let m = &g.mobjs[rc.mo as usize];
        let (x, y) = to_px(m.x, m.y);
        let c = if rc.player.is_some() { [255, 255, 0] } else { [255, 0, 255] };
        for dy in -1..=1 {
            for dx in -1..=1 {
                plot(x + dx, y + dy, c);
            }
        }
    }
    let _ = std::fs::write(path, png::encode_rgb(w, h, &rgb));
}
