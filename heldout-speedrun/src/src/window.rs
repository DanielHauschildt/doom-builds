//! The window loop (chapter 01 §3.5): 35 time steps per second, commands
//! made per time step, tics run for waiting commands, one picture after each
//! group of tics, the screen melt without tics.
//!
//! Testing options: `-script <file>` feeds input reports at given game tics
//! (as in the headless runner), `-framestats` prints timing statistics at
//! the end, `-shotdir`/`-shotat` save pictures as without a window.
use crate::draw::display::Display;
use crate::frontend::{load_script, Scripted};
use crate::game::event::Event;
use crate::game::{Game, GameState};
use crate::platform::sdl::SdlPlatform;
use crate::platform::Platform;
use std::time::{Duration, Instant};

struct Stats {
    frames: u64,
    tics_run: u64,
    late_tics: u64,
    max_gap_ms: f64,
    last_frame: Option<Instant>,
}

pub fn run(g: &mut Game, start: Instant) {
    let title = "Ghostrun";
    let sound = !g.args.has("-nosound");
    let mut plat = match SdlPlatform::new(g.cfg.window_scale, g.cfg.fullscreen != 0, title, sound) {
        Ok(p) => p,
        Err(e) => crate::fatal(&format!("Could not open the window: {}", e)),
    };
    let mut display = Display::new(g);
    let script: Vec<Scripted> = g.args.value("-script").map(|p| load_script(&p)).unwrap_or_default();
    let mut script_next = 0usize;
    let shotdir = g.args.value("-shotdir");
    let shotat: Vec<i32> = g
        .args
        .value("-shotat")
        .map(|v| v.split(',').filter_map(|s| s.trim().parse().ok()).collect())
        .unwrap_or_default();
    if let Some(d) = &shotdir {
        let _ = std::fs::create_dir_all(d);
    }
    let want_stats = g.args.has("-framestats");
    let mut statelog = g.args.value("-statelog").map(|p| std::io::BufWriter::new(std::fs::File::create(p).unwrap()));
    let mut stats = Stats { frames: 0, tics_run: 0, late_tics: 0, max_gap_ms: 0.0, last_frame: None };

    let now_tic = |start: Instant| -> i64 { (start.elapsed().as_millis() as i64) * 35 / 1000 };
    let mut last_made: i64 = now_tic(start) - 1;
    let mut first_group = true;

    // Handle reports and make commands for every new time step (NetUpdate).
    let mut net_update = |g: &mut Game, plat: &mut SdlPlatform, last_made: &mut i64, script_next: &mut usize| {
        let t = now_tic(start);
        let mut steps = t - *last_made;
        if steps <= 0 {
            return;
        }
        *last_made = t;
        if steps > 20 {
            steps = 20;
        }
        for _ in 0..steps {
            while *script_next < script.len() && script[*script_next].tic <= g.gametic + g.commands_waiting() as i32 {
                let ev = script[*script_next].ev.clone();
                *script_next += 1;
                match ev {
                    Event::Quit => g.quit(),
                    // keys go through SDL's queue like real presses
                    Event::KeyDown(k) if plat.push_key(k, true) => {}
                    Event::KeyUp(k) if plat.push_key(k, false) => {}
                    _ => {
                        g.responder(&ev);
                    }
                }
            }
            for ev in plat.poll_events() {
                if let Event::Quit = ev {
                    // closing the window: through the menu's quit rule
                    g.responder(&ev);
                    if !g.menu_active() {
                        g.quit();
                    }
                    continue;
                }
                g.responder(&ev);
            }
            g.make_command();
        }
    };

    loop {
        // TryRunTics: wait until at least one command waits. Without a
        // clock (-timedemo) exactly one command and one tic (§3.6).
        if g.timingdemo {
            for ev in plat.poll_events() {
                g.responder(&ev);
            }
            g.make_command();
        }
        while !g.timingdemo {
            net_update(g, &mut plat, &mut last_made, &mut script_next);
            if g.commands_waiting() > 0 || g.quit_requested {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        if g.quit_requested {
            break;
        }
        let n = g.commands_waiting();
        if n > 1 {
            stats.late_tics += (n - 1) as u64;
        }
        for _ in 0..n {
            g.clock_ms = start.elapsed().as_millis() as u64;
            g.sound.clock_ms = g.clock_ms;
            g.ticker();
            stats.tics_run += 1;
            if let Some(l) = &mut statelog {
                use std::io::Write;
                let _ = writeln!(l, "{}", crate::frontend::state_line(g));
            }
            if g.quit_requested {
                break;
            }
        }
        if g.quit_requested {
            break;
        }
        g.update_sounds();
        plat.sound(std::mem::take(&mut g.sound.cmds));
        if first_group {
            // nothing is drawn after the first group of tics (§3.5)
            first_group = false;
            continue;
        }
        let grab = g.gamestate == GameState::Level && !g.menu_active() && !g.paused && !g.demo.playback;
        plat.grab_mouse(grab);
        let melt = display.draw(g);
        present(&display, g, &mut plat, &mut stats);
        if let Some(d) = &shotdir {
            if shotat.contains(&g.gametic) {
                let _ = display.save_png(g, &format!("{}/win_{:06}.png", d, g.gametic));
            }
        }
        if melt {
            let mut wipestart = now_tic(start) - 1;
            loop {
                let mut tics;
                loop {
                    tics = now_tic(start) - wipestart;
                    if tics > 0 {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(1));
                }
                wipestart = now_tic(start);
                // reports still reach the menu during the melt
                for ev in plat.poll_events() {
                    g.responder(&ev);
                }
                let done = display.wipe_step(g, tics as i32);
                present(&display, g, &mut plat, &mut stats);
                if done || g.quit_requested {
                    break;
                }
            }
            // no commands were made during the melt
            last_made = now_tic(start) - 1;
        }
    }
    if want_stats {
        println!(
            "frames {} tics {} late_tics {} max_frame_gap_ms {:.1} elapsed_s {:.2}",
            stats.frames,
            stats.tics_run,
            stats.late_tics,
            stats.max_gap_ms,
            start.elapsed().as_secs_f64()
        );
    }
}

fn present(display: &Display, g: &Game, plat: &mut SdlPlatform, stats: &mut Stats) {
    let pal = display.palette_rgb(g);
    plat.present(&display.screen().pixels, &pal);
    let now = Instant::now();
    if let Some(l) = stats.last_frame {
        let gap = now.duration_since(l).as_secs_f64() * 1000.0;
        if gap > stats.max_gap_ms && stats.frames > 5 {
            stats.max_gap_ms = gap;
        }
    }
    stats.last_frame = Some(now);
    stats.frames += 1;
}
