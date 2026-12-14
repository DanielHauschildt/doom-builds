mod data;
mod enemy;
mod fixed;
mod game;
mod hash;
mod inter;
mod level;
mod map;
mod maputl;
mod mobj;
mod pspr;
mod render;
mod sound;
mod spec;
mod tables;
mod ui;
mod user;
mod wad;
#[cfg(feature = "window")]
mod window;

use game::*;
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| -> Option<usize> { args.iter().position(|a| a.eq_ignore_ascii_case(name)) };
    let val = |name: &str| -> Option<String> { arg(name).and_then(|i| args.get(i + 1).cloned()) };

    let iwad = val("-iwad").unwrap_or_else(|| "doom.wad".to_string());
    let mut files = vec![iwad];
    if let Some(i) = arg("-file") {
        for a in &args[i + 1..] {
            if a.starts_with('-') {
                break;
            }
            files.push(a.clone());
        }
    }
    let mut wad = wad::Wad::new();
    for f in &files {
        if let Err(e) = wad.add_file(f) {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
    let mut g = Game::new(wad);
    let statehash = val("-statehash");
    let statedump: Option<i32> = val("-statedump").and_then(|s| s.parse().ok());
    let maxtics: Option<i32> = val("-maxtics").and_then(|s| s.parse().ok());
    let nodraw = arg("-nodraw").is_some();
    let framedump: Option<(i32, String)> = arg("-framedump").and_then(|i| {
        let t = args.get(i + 1)?.parse().ok()?;
        Some((t, args.get(i + 2)?.clone()))
    });
    let videoout = val("-videoout");
    let mut audio = val("-audioout").map(|f| sound::WavWriter::create(&f).expect("audioout file"));
    g.snd.pitch_shift = arg("-pitchshift").is_some();
    let mut video = videoout.as_ref().map(|f| std::io::BufWriter::new(std::fs::File::create(f).expect("videoout file")));
    let mut rend = if nodraw && framedump.is_none() && video.is_none() {
        None
    } else {
        let mut r = render::Renderer::new(&g);
        if let Some(b) = val("-screenblocks").and_then(|s| s.parse::<i32>().ok()) {
            r.setblocks = b.clamp(3, 11);
        }
        if let Some(d) = val("-detail").and_then(|s| s.parse::<i32>().ok()) {
            r.setdetail = d.clamp(0, 1);
        }
        Some(r)
    };

    let demo = val("-playdemo");
    if demo.is_none() || arg("-window").is_some() {
        #[cfg(feature = "window")]
        {
            let mut r = rend.unwrap_or_else(|| render::Renderer::new(&g));
            if let Some(d) = demo.as_ref() {
                g.singledemo = true;
                g.g_defered_play_demo(d);
            } else {
                // new game: -warp e m | -warp m, -skill 1..5
                let skill = val("-skill").and_then(|s| s.parse::<i32>().ok()).unwrap_or(3) - 1;
                let (mut ep, mut map) = (1, 1);
                if let Some(i) = arg("-warp") {
                    let a: Option<i32> = args.get(i + 1).and_then(|s| s.parse().ok());
                    let b: Option<i32> = args.get(i + 2).and_then(|s| s.parse().ok());
                    if g.gamemode == GameMode::Commercial {
                        map = a.unwrap_or(1);
                    } else {
                        ep = a.unwrap_or(1);
                        map = b.unwrap_or(1);
                    }
                }
                g.playeringame[0] = true;
                g.g_defered_init_new(skill.clamp(0, 4), ep, map);
            }
            if let Err(e) = window::run(&mut g, &mut r, demo.is_some()) {
                eprintln!("window: {}", e);
                std::process::exit(1);
            }
            return;
        }
        #[cfg(not(feature = "window"))]
        {
            eprintln!("usage: doom-rs -iwad <wad> -playdemo <demo> [-nodraw] [-statehash file] [-statedump tic] [-maxtics n]");
            std::process::exit(1);
        }
    }
    let demo = demo.unwrap();
    g.singledemo = true;
    g.g_defered_play_demo(&demo);

    let mut out = statehash.as_ref().map(|f| std::io::BufWriter::new(std::fs::File::create(f).expect("statehash file")));
    let mut tics = 0;
    loop {
        if let Some(m) = maxtics {
            if tics >= m {
                break;
            }
        }
        g.g_ticker();
        if g.quit {
            break;
        }
        if g.gamestate == GS_LEVEL {
            let dump = statedump == Some(g.gametic);
            if out.is_some() || dump {
                let (line, json) = g.state_hash(dump);
                if let Some(o) = out.as_mut() {
                    writeln!(o, "{}", line).unwrap();
                }
                if let (Some(j), Some(f)) = (json, statehash.as_ref()) {
                    std::fs::write(format!("{}.{}.json", f, g.gametic), j).unwrap();
                }
            }
        }
        // spec/14: the original never displays the first tic of a level (leveltime 1).
        let hashed = g.gamestate == GS_LEVEL && g.leveltime != 1;
        let tic = g.gametic;
        g.gametic += 1;
        tics += 1;
        g.s_update_sounds();
        if let Some(w) = audio.as_mut() {
            let mut buf = Vec::with_capacity(sound::SAMPLES_PER_TIC * 2);
            g.s_mix(sound::SAMPLES_PER_TIC, Some(&mut buf));
            if hashed {
                w.write(&buf);
            }
        } else {
            g.s_mix(sound::SAMPLES_PER_TIC, None);
        }
        if let Some(r) = rend.as_mut() {
            r.display(&mut g);
            if hashed {
                if let Some((t, f)) = framedump.as_ref() {
                    if *t == tic {
                        let mut d = r.screens[0].clone();
                        d.extend_from_slice(&r.palette_rgb());
                        std::fs::write(f, d).expect("framedump file");
                    }
                }
                if let Some(v) = video.as_mut() {
                    v.write_all(&r.frame_rgb()).unwrap();
                }
                r.frame_no += 1;
            }
        }
    }
    if let Some(mut o) = out {
        o.flush().unwrap();
    }
    if let Some(mut v) = video {
        v.flush().unwrap();
    }
    if let Some(w) = audio {
        w.finish();
    }
}
