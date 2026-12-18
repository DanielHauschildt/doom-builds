use doomrs::game::flow::{key, Event};
use doomrs::game::Game;
use doomrs::startup::*;
use doomrs::ui::display::Display;

mod frontend;

/// Key name for scripts and the window: a single character or a name.
pub fn key_by_name(n: &str) -> u8 {
    match n {
        "up" => key::UP,
        "down" => key::DOWN,
        "left" => key::LEFT,
        "right" => key::RIGHT,
        "enter" => key::ENTER,
        "escape" | "esc" => key::ESCAPE,
        "tab" => key::TAB,
        "backspace" => key::BACKSPACE,
        "ctrl" => key::CTRL,
        "shift" => key::SHIFT,
        "alt" => key::ALT,
        "space" => key::SPACE,
        "minus" => key::MINUS,
        "equals" => key::EQUALS,
        "pause" => key::PAUSE,
        _ if n.starts_with('f') && n.len() > 1 => match n[1..].parse::<u8>() {
            Ok(i @ 1..=10) => key::F1 + i - 1,
            Ok(11) => key::F11,
            Ok(12) => key::F12,
            _ => 0,
        },
        _ => key::from_char(n.as_bytes()[0]),
    }
}

/// A scripted input: at a time step, an event.
fn load_script(path: &str) -> Vec<(i64, Event)> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|_| doomrs::fatal(&format!("can't read script {}", path)));
    let mut v = vec![];
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 2 || w[0].starts_with('#') {
            continue;
        }
        let t: i64 = w[0].parse().unwrap_or(0);
        match w[1] {
            "down" => v.push((t, Event::KeyDown(key_by_name(w[2])))),
            "up" => v.push((t, Event::KeyUp(key_by_name(w[2])))),
            "press" => {
                v.push((t, Event::KeyDown(key_by_name(w[2]))));
                v.push((t + 1, Event::KeyUp(key_by_name(w[2]))));
            }
            "mouse" => v.push((t, Event::Mouse(w[2].parse().unwrap_or(0), w[3].parse().unwrap_or(0), w[4].parse().unwrap_or(0)))),
            _ => {}
        }
    }
    v.sort_by_key(|e| e.0);
    v
}

fn main() {
    let args = Args::new(std::env::args().skip(1).collect());
    let mut g = create_game(&args);
    if args.has("-headless") || (args.has("-timedemo") || args.has("-shots") || args.has("-bench")) && !args.has("-window") {
        headless(&args, &mut g);
    } else {
        let script = args.value("-script").map(load_script).unwrap_or_default();
        frontend::run(&args, &mut g, script);
    }
    if let Some(m) = &g.quit_message {
        println!("{}", m);
    }
}

fn write_png(path: &str, d: &Display, g: &Game) {
    let rgb = d.rgb(g);
    std::fs::write(path, doomrs::png::encode_rgb(d.out_w, d.out_h, &rgb)).unwrap();
}

fn headless(args: &Args, g: &mut Game) {
    let shots: Vec<i64> = args.value("-shots").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let every = args.value("-shotevery").and_then(|v| v.parse::<i64>().ok());
    let dir = args.value("-shotdir").unwrap_or("out").to_string();
    let prefix = args.value("-shotprefix").unwrap_or("shot").to_string();
    let script = args.value("-script").map(load_script).unwrap_or_default();
    let bench = args.has("-bench");
    let maxtics = args.value("-maxtics").and_then(|v| v.parse::<i64>().ok());
    let draw = !shots.is_empty() || every.is_some() || bench || !script.is_empty() || args.has("-timedemo");
    std::fs::create_dir_all(&dir).ok();
    let mut disp = Display::new();
    let mut si = 0;
    let mut step: i64 = 0;
    let trace = args.has("-trace");
    let mut frames = 0u64;
    let mut draw_time = std::time::Duration::ZERO;
    // -wavout <file>: the mixed sound of every tic, 44100 Hz stereo, written as a WAV file
    let wavout = args.value("-wavout").map(|s| s.to_string());
    let mut wav: Vec<i16> = vec![];
    loop {
        while si < script.len() && script[si].0 <= step {
            g.process_event(script[si].1);
            si += 1;
        }
        g.m_ticker();
        let cmd = g.build_ticcmd();
        let cp = g.consoleplayer;
        g.netcmds[cp] = cmd;
        g.ticker();
        g.gametic += 1;
        step += 1;
        if wavout.is_some() {
            let n = (44100 * step / 35 - 44100 * (step - 1) / 35) as usize;
            let mut buf = vec![0i16; n * 2];
            g.snd.mix(&mut buf, 44100);
            wav.extend_from_slice(&buf);
        }
        let want = shots.contains(&step) || every.map(|e| step % e == 0).unwrap_or(false);
        if draw && (want || bench || shots.is_empty() && every.is_none()) {
            let t0 = std::time::Instant::now();
            disp.draw(g, step);
            while disp.melting() {
                disp.melt_step(g, 1);
            }
            draw_time += t0.elapsed();
            frames += 1;
            if want {
                write_png(&format!("{}/{}{:06}.png", dir, prefix, step), &disp, g);
            }
        }
        if trace && step % 35 == 0 {
            let p = &g.players[0];
            eprintln!("tic {} {:?} E{}M{} health {} kills {}", step, g.gamestate, g.episode, g.map, p.health, p.killcount);
        }
        if g.quit_requested || g.ui.quit_delay > 0 {
            break;
        }
        if let Some(m) = maxtics {
            if step >= m {
                break;
            }
        }
    }
    if g.demorecording {
        g.check_demo_status();
    }
    if let Some(f) = wavout {
        let mut d = Vec::with_capacity(44 + wav.len() * 2);
        let n = (wav.len() * 2) as u32;
        d.extend_from_slice(b"RIFF");
        d.extend_from_slice(&(36 + n).to_le_bytes());
        d.extend_from_slice(b"WAVEfmt ");
        for v in [16u32, 0x0002_0001, 44100, 44100 * 4, 0x0010_0004] {
            d.extend_from_slice(&v.to_le_bytes());
        }
        d.extend_from_slice(b"data");
        d.extend_from_slice(&n.to_le_bytes());
        for v in &wav {
            d.extend_from_slice(&v.to_le_bytes());
        }
        std::fs::write(&f, d).ok();
    }
    if bench && frames > 0 {
        println!("view {}: {} pictures in {:.3}s: {:.1} pictures/s", g.views.view, frames, draw_time.as_secs_f64(), frames as f64 / draw_time.as_secs_f64());
    }
    if trace {
        let p = &g.players[0];
        eprintln!(
            "END {:?} E{}M{} health {} armor {} kills {}/{} items {}/{} secrets {}/{} rnd {} pos {:?} mapped {}",
            g.gamestate, g.episode, g.map, p.health, p.armorpoints, p.killcount, g.totalkills, p.itemcount, g.totalitems, p.secretcount, g.totalsecret, g.rng.prndindex,
            p.mo.map(|m| (g.mobjs[m as usize].x, g.mobjs[m as usize].y, g.mobjs[m as usize].angle)),
            g.lines.iter().filter(|l| l.flags & doomrs::game::types::ML_MAPPED != 0).count()
        );
    }
}
