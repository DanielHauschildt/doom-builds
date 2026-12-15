//! The interactive main loop (spec ch01 §4) and the configuration file (ch01 §11).
use crate::display::melt_step;
use crate::game::*;
use crate::input::BINDINGS;
use crate::output::SAMPLES;
use crate::sdl::Window;
use std::time::{Duration, Instant};

/// Sleeps until the next 35 Hz tic; skips ahead when far behind.
struct Clock(Instant);
impl Clock {
    fn wait(&mut self) {
        self.0 += Duration::from_nanos(1_000_000_000 / 35);
        let now = Instant::now();
        if self.0 > now {
            std::thread::sleep(self.0 - now);
        } else if now - self.0 > Duration::from_millis(200) {
            self.0 = now;
        }
    }
}

pub fn run(g: &mut Game, uncapped: bool) -> Result<(), String> {
    let mut w = Window::open()?;
    let mut clock = Clock(Instant::now());
    let mut pcm = Vec::new();
    let start = Instant::now();
    while !g.quit {
        if !uncapped {
            clock.wait();
        }
        let Some(events) = w.events() else { break };
        for e in events {
            g.post_event(e);
        }
        g.localcmd = g.build_ticcmd();
        g.run_tic();
        if g.quit {
            break;
        }
        g.s_update();
        let mut sound = |g: &mut Game, w: &mut Window| {
            pcm.clear();
            g.s_mix(SAMPLES, &mut pcm);
            w.queue(&pcm);
        };
        let melt = g.display();
        let pal = g.vid.rgb_palette(&g.gfx.playpal);
        if let Some(mut y) = melt {
            let old = g.vid.screens[2].clone();
            let new = g.vid.screens[0].clone();
            let mut out = new.clone();
            while !melt_step(&mut y, &old, &new, &mut out) {
                w.present(&out, &pal);
                sound(g, &mut w);
                clock.wait();
            }
        }
        w.present(&g.vid.screens[0], &pal);
        sound(g, &mut w);
        let playing = g.gamestate == Gs::Level && !g.menu.active && !g.paused && !g.demoplayback;
        w.grab(playing);
    }
    if uncapped {
        let t = start.elapsed().as_secs_f64();
        eprintln!("timed {} gametics in {} realtics", g.gametic, (t * 35.0) as i64);
    } else if g.usergame {
        // let the quit sound play
        for _ in 0..35 {
            clock.wait();
            pcm.clear();
            g.s_mix(SAMPLES, &mut pcm);
            w.queue(&pcm);
        }
    }
    if g.demorecording {
        g.check_demo_status();
    }
    Ok(())
}

// ------------------------------------------------------------ configuration

fn fields(g: &mut Game) -> Vec<(&'static str, &mut i32)> {
    let o = &mut g.opts;
    vec![
        ("mouse_sensitivity", &mut o.mouse_sens),
        ("sfx_volume", &mut o.sfx_volume),
        ("music_volume", &mut o.music_volume),
        ("screenblocks", &mut o.screenblocks),
        ("detaillevel", &mut o.detail),
    ]
}

fn parse(v: &str) -> Option<i32> {
    match v.strip_prefix("0x") {
        Some(h) => i32::from_str_radix(h, 16).ok(),
        None => v.parse().ok(),
    }
}

pub fn load_config(g: &mut Game, path: &str) {
    let Ok(text) = std::fs::read_to_string(path) else { return };
    for (name, v) in text.lines().filter_map(|l| l.trim().split_once(char::is_whitespace)) {
        let Some(v) = parse(v.trim()) else { continue };
        if let Some(i) = BINDINGS.iter().position(|b| b.0 == name) {
            g.input.keys[i] = v as u8;
        }
        match name {
            "show_messages" => g.opts.show_messages = v != 0,
            "snd_channels" => g.opts.channels = v.clamp(1, 8) as usize,
            "usegamma" => g.opts.usegamma = v.clamp(0, 4) as usize,
            _ => {}
        }
        for (n, f) in fields(g) {
            if n == name {
                *f = v;
            }
        }
    }
    let o = &mut g.opts;
    o.mouse_sens = o.mouse_sens.clamp(0, 9);
    o.sfx_volume = o.sfx_volume.clamp(0, 15);
    o.music_volume = o.music_volume.clamp(0, 15);
    o.screenblocks = o.screenblocks.clamp(3, 11);
    o.detail = o.detail.clamp(0, 1);
}

/// Rewrites the settings; lines of other settings are kept.
pub fn save_config(g: &mut Game, path: &str) {
    let mut new: Vec<(String, i32)> = fields(g).into_iter().map(|(n, v)| (n.to_string(), *v)).collect();
    new.push(("show_messages".into(), g.opts.show_messages as i32));
    new.push(("snd_channels".into(), g.opts.channels as i32));
    new.push(("usegamma".into(), g.opts.usegamma as i32));
    new.extend(BINDINGS.iter().zip(g.input.keys).map(|(b, k)| (b.0.to_string(), k as i32)));
    let old = std::fs::read_to_string(path).unwrap_or_default();
    let mut out: String = new.iter().map(|(n, v)| format!("{n}\t\t{v}\n")).collect();
    for l in old.lines() {
        let name = l.split_whitespace().next().unwrap_or("");
        if !name.is_empty() && !new.iter().any(|(n, _)| n == name) {
            out.push_str(l);
            out.push('\n');
        }
    }
    if let Err(e) = std::fs::write(path, out) {
        eprintln!("could not write {path}: {e}");
    }
}
