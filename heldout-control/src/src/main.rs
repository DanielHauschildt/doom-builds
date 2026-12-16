mod defs;
mod display;
mod game;
mod hash;
mod info;
mod interlude;
mod p_enemy;
mod p_inter;
mod p_map;
mod p_maputl;
mod p_mobj;
mod p_setup;
mod p_spec;
mod p_user;
mod render;
mod res;
mod status;
mod tables;
mod trig;
mod wad;

use defs::GameState;
use std::fs::File;
use std::io::{BufWriter, Write};

const USAGE: &str = "usage: doom-rs -iwad <file> -playdemo <lump-or-file> [-nodraw] [-statehash <file>]
       [-statedump <tic>] [-maxtics <n>] [-framedump <tic> <file>] [-videoout <file>]
       [-screenblocks <3..11>] [-detail 0|1]";

#[derive(Default)]
struct Options {
    iwad: String,
    demo: String,
    nodraw: bool,
    statehash: Option<String>,
    statedump: Vec<i32>,
    maxtics: Option<i64>,
    framedump: Vec<(i32, String)>,
    videoout: Option<String>,
    screenblocks: i32,
    detail: i32,
}

fn parse_args() -> Result<Options, String> {
    let mut o = Options { screenblocks: 9, ..Default::default() };
    let mut a = std::env::args().skip(1);
    while let Some(opt) = a.next() {
        let mut next = || a.next().ok_or_else(|| format!("{opt}: missing argument"));
        fn num<T: std::str::FromStr>(s: String) -> Result<T, String> {
            s.parse().map_err(|_| format!("bad number '{s}'"))
        }
        match opt.as_str() {
            "-iwad" => o.iwad = next()?,
            "-playdemo" => o.demo = next()?,
            "-nodraw" => o.nodraw = true,
            "-statehash" => o.statehash = Some(next()?),
            "-statedump" => o.statedump.push(num(next()?)?),
            "-maxtics" => o.maxtics = Some(num(next()?)?),
            "-framedump" => o.framedump.push((num(next()?)?, next()?)),
            "-videoout" => o.videoout = Some(next()?),
            "-screenblocks" => o.screenblocks = num::<i32>(next()?)?.clamp(3, 11),
            "-detail" => o.detail = num::<i32>(next()?)?.clamp(0, 1),
            _ => return Err(format!("unknown option {opt}\n{USAGE}")),
        }
    }
    if o.iwad.is_empty() || o.demo.is_empty() {
        return Err(USAGE.to_string());
    }
    Ok(o)
}

fn create(path: &str) -> Result<BufWriter<File>, String> {
    Ok(BufWriter::new(File::create(path).map_err(|e| format!("{path}: {e}"))?))
}

fn run() -> Result<(), String> {
    let o = parse_args()?;
    let res = res::Res::load(&o.iwad)?;
    let demo = match res.wad.check(&o.demo) {
        Some(l) if o.demo.len() <= 8 => res.wad.lump(l).to_vec(),
        _ => std::fs::read(&o.demo).or_else(|_| std::fs::read(format!("{}.lmp", o.demo)))
            .map_err(|e| format!("demo {}: {e}", o.demo))?,
    };
    let mut display = (!o.nodraw).then(|| display::Display::new(&res, o.screenblocks, o.detail));
    let mut g = game::Game::new(res);
    g.play_demo(demo);
    let mut hashes = o.statehash.as_deref().map(create).transpose()?;
    let mut video = if o.nodraw { None } else { o.videoout.as_deref().map(create).transpose()? };
    let io = |e: std::io::Error| e.to_string();
    let mut tics = 0i64;
    while o.maxtics.map_or(true, |m| tics < m) {
        if g.ticker()? == game::Tick::DemoEnded {
            break;
        }
        tics += 1;
        let in_level = g.gamestate == GameState::Level;
        if in_level {
            if let Some(f) = hashes.as_mut() {
                writeln!(f, "{}", hash::hash_line(&g)).map_err(io)?;
            }
            if o.statedump.contains(&g.gametic) {
                let base = o.statehash.as_deref().unwrap_or("state");
                let path = format!("{base}.{}.json", g.gametic);
                std::fs::write(&path, hash::state_json(&g)).map_err(|e| format!("{path}: {e}"))?;
            }
        }
        // the first tic of a level is never displayed
        if let Some(d) = display.as_mut().filter(|_| !in_level || g.leveltime != 1) {
            d.display(&mut g);
            if in_level {
                if let Some(v) = video.as_mut() {
                    v.write_all(&d.rgb()).map_err(io)?;
                }
                for (_, path) in o.framedump.iter().filter(|f| f.0 == g.gametic) {
                    let mut f = create(path)?;
                    f.write_all(d.frame()).map_err(io)?;
                    f.write_all(d.palette()).map_err(io)?;
                    f.flush().map_err(io)?;
                }
            }
        }
        g.gametic += 1;
    }
    for f in [&mut hashes, &mut video].into_iter().flatten() {
        f.flush().map_err(io)?;
    }
    Ok(())
}

fn main() {
    // Deep recursion (sound flooding, BSP walks) needs more than the default stack on big maps.
    let r = std::thread::Builder::new().stack_size(256 << 20).spawn(run).unwrap().join();
    match r {
        Ok(Ok(())) => {}
        Ok(Err(e)) => {
            eprintln!("doom-rs: {e}");
            std::process::exit(1);
        }
        Err(_) => std::process::exit(2),
    }
}
