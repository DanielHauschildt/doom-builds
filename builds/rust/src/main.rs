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
mod spec;
mod tables;
mod user;
mod wad;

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
    let _nodraw = arg("-nodraw").is_some();

    let Some(demo) = val("-playdemo") else {
        eprintln!("usage: doom-rs -iwad <wad> -playdemo <demo> [-nodraw] [-statehash file] [-statedump tic] [-maxtics n]");
        std::process::exit(1);
    };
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
        g.gametic += 1;
        tics += 1;
    }
    if let Some(mut o) = out {
        o.flush().unwrap();
    }
}
