//! Running without a window: `-nodraw`, `-timedemo`, and scripted tests (`-nowindow -script file`).
//!
//! Script lines: `<step> <action> [args]`, steps are time steps (35 per second) counted from 0.
//!   down KEY / up KEY / press KEY   (press = down now, up one step later)
//!   type TEXT                       (each character pressed in turn, one per step)
//!   mouse DX DY [BUTTONS]
//!   shot NAME                       (draw a picture and save NAME.png in -shotdir)
//!   quit
//! KEY: a letter, digit or punctuation, or up down left right ctrl shift alt space enter esc tab
//! backspace pause f1..f12 minus equals.

use crate::app::App;
use crate::game::input::*;

pub fn key_by_name(n: &str) -> i32 {
    match n {
        "up" => KEY_UPARROW,
        "down" => KEY_DOWNARROW,
        "left" => KEY_LEFTARROW,
        "right" => KEY_RIGHTARROW,
        "ctrl" => KEY_RCTRL,
        "shift" => KEY_RSHIFT,
        "alt" => KEY_RALT,
        "space" => b' ' as i32,
        "enter" => KEY_ENTER,
        "esc" => KEY_ESCAPE,
        "tab" => KEY_TAB,
        "backspace" => KEY_BACKSPACE,
        "pause" => KEY_PAUSE,
        "minus" => KEY_MINUS,
        "equals" => KEY_EQUALS,
        _ => {
            if let Some(f) = n.strip_prefix('f') {
                if let Ok(k) = f.parse::<i32>() {
                    return match k {
                        11 => KEY_F11,
                        12 => KEY_F12,
                        1..=10 => KEY_F1 + k - 1,
                        _ => 0,
                    };
                }
            }
            n.bytes().next().map(|b| b.to_ascii_lowercase() as i32).unwrap_or(0)
        }
    }
}

#[derive(Clone, Debug)]
enum Act {
    Ev(InputEvent),
    Shot(String),
    Quit,
}

fn parse_script(text: &str) -> Vec<(u64, Act)> {
    let mut v = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let w: Vec<&str> = line.split_whitespace().collect();
        let step: u64 = match w[0].parse() {
            Ok(s) => s,
            Err(_) => continue,
        };
        match w.get(1).copied().unwrap_or("") {
            "down" => v.push((step, Act::Ev(InputEvent::KeyDown(key_by_name(w[2]))))),
            "up" => v.push((step, Act::Ev(InputEvent::KeyUp(key_by_name(w[2]))))),
            "press" => {
                let k = key_by_name(w[2]);
                v.push((step, Act::Ev(InputEvent::KeyDown(k))));
                v.push((step + 1, Act::Ev(InputEvent::KeyUp(k))));
            }
            "type" => {
                let text = line.splitn(3, ' ').nth(2).unwrap_or("");
                for (i, ch) in text.bytes().enumerate() {
                    let k = if ch == b' ' { b' ' as i32 } else { ch.to_ascii_lowercase() as i32 };
                    v.push((step + 2 * i as u64, Act::Ev(InputEvent::KeyDown(k))));
                    v.push((step + 2 * i as u64 + 1, Act::Ev(InputEvent::KeyUp(k))));
                }
            }
            "mouse" => {
                let dx = w.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
                let dy = w.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
                let b = w.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
                v.push((step, Act::Ev(InputEvent::Mouse { buttons: b, dx, dy })));
            }
            "shot" => v.push((step, Act::Shot(w.get(2).unwrap_or(&"shot").to_string()))),
            "quit" => v.push((step, Act::Quit)),
            _ => {}
        }
    }
    v.sort_by_key(|a| a.0);
    v
}

/// Runs the program without a window. Returns when it ends.
pub fn summary(app: &App) -> String {
    let g = &app.game;
    let p = &g.players[0];
    let (x, y, a) = p.mo.map(|m| (g.mobjs[m].x >> 16, g.mobjs[m].y >> 16, g.mobjs[m].angle)).unwrap_or((0, 0, 0));
    format!(
        "gametic {} state {:?} ep {} map {} leveltime {} health {} armor {} weapon {} ammo {:?} kills {}/{} items {}/{} secrets {}/{} pos {},{} angle {:08x} life {:?} running {} waiting {}",
        g.gametic, g.gamestate, g.gameepisode, g.gamemap, g.leveltime, p.health, p.armorpoints, p.readyweapon, p.ammo, p.killcount, g.totalkills,
        p.itemcount, g.totalitems, p.secretcount, g.totalsecret, x, y, a, p.playerstate, g.tb.running_tics, g.tb.waiting_tics
    )
}

fn finish(app: &mut App, tr: &crate::trace::Trace) {
    if let Some(t) = app.game.gl.trace_path.clone() {
        tr.write(&app.game, &t);
    }
    if std::env::var("TS_SUMMARY").is_ok() {
        println!("{}", summary(app));
    }
    app.shutdown();
}

pub fn run(app: &mut App, script: Option<String>, draw_every: Option<u64>) {
    let mut tr = crate::trace::Trace::new();
    let acts = script.map(|s| parse_script(&s)).unwrap_or_default();
    let mut ai = 0;
    let mut step: u64 = 0;
    loop {
        while ai < acts.len() && acts[ai].0 <= step {
            match &acts[ai].1 {
                Act::Ev(e) => app.event(*e),
                Act::Shot(n) => {
                    if !app.nodraw {
                        app.draw();
                        while app.ui.melt_active() {
                            if app.ui.melt_tick(&mut app.game, &mut app.screen, 1) {
                                break;
                            }
                        }
                    }
                    let n = n.clone();
                    app.save_screenshot(Some(&n));
                }
                Act::Quit => {
                    finish(app, &tr);
                    return;
                }
            }
            ai += 1;
        }
        app.time_step();
        if !app.run_tics() {
            finish(app, &tr);
            return;
        }
        if app.game.gl.trace_path.is_some() && app.game.gamestate == crate::game::GameState::Level && step % 4 == 0 {
            tr.record(&app.game);
        }
        if !app.nodraw {
            if let Some(n) = draw_every {
                if step % n == 0 {
                    app.draw();
                    while app.ui.melt_active() {
                        if app.ui.melt_tick(&mut app.game, &mut app.screen, 1) {
                            break;
                        }
                    }
                }
            }
        }
        step += 1;
        if acts.is_empty() && !app.game.gl.demoplayback && !app.game.gl.timingdemo && step > 35 * 3600 {
            finish(app, &tr);
            return;
        }
    }
}
