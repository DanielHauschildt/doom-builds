#![allow(non_upper_case_globals, dead_code, arithmetic_overflow)]
mod automap;
mod deh;
mod display;
mod enemy;
mod finale;
mod fixed;
mod game;
mod hash;
mod hud;
mod inter;
mod menu;
mod mobj;
mod pmap;
mod pspr;
mod render;
mod save;
mod setup;
mod sound;
mod spec;
mod stbar;
mod tables;
mod video;
mod wad;
mod wav;
mod wi;
#[cfg(feature = "sdl")]
mod window;

use game::*;
use std::io::Write;
use std::rc::Rc;
use video::{SH, SW};

pub fn fatal(msg: &str) -> ! {
    let _ = std::io::stdout().flush();
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

struct Args(Vec<String>);
impl Args {
    fn has(&self, n: &str) -> bool {
        self.0.iter().any(|a| a.eq_ignore_ascii_case(n))
    }
    fn get(&self, n: &str) -> Option<&str> {
        self.nth(n, 1)
    }
    fn nth(&self, n: &str, k: usize) -> Option<&str> {
        let i = self.0.iter().position(|a| a.eq_ignore_ascii_case(n))?;
        self.0.get(i + k).map(|s| s.as_str())
    }
    fn int(&self, n: &str) -> Option<i32> {
        self.get(n).map(|s| s.parse().unwrap_or_else(|_| fatal(&format!("{}: number expected, got '{}'", n, s))))
    }
}

/// New game from -warp/-skill/-episode, else the title loop.
fn start_game(g: &mut Game, args: &Args) {
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    let skill = args.int("-skill").map(|s| s - 1);
    let mut ep = args.int("-episode");
    let mut map = 1;
    if let Some(a) = args.int("-warp") {
        if g.commercial() {
            map = a;
            ep = ep.or(Some(1));
        } else {
            ep = Some(a);
            map = args.nth("-warp", 2).and_then(|s| s.parse().ok()).unwrap_or_else(|| fatal("-warp <episode> <map>"));
        }
    }
    if skill.is_none() && ep.is_none() {
        g.d_start_title();
    } else {
        g.g_init_new(skill.unwrap_or(2).max(0), ep.unwrap_or(1), map);
    }
}

fn main() {
    let args = Args(std::env::args().skip(1).collect());
    let iwad = args.get("-iwad").unwrap_or_else(|| fatal("Game mode indeterminate. No IWAD given; use -iwad <file>"));
    let mut w = wad::Wad::new();
    w.add_file(iwad);
    let (mode, version) = if w.check("MAP01").is_some() {
        (GameMode::Commercial, EXE_1_9)
    } else if w.check("E4M1").is_some() {
        (GameMode::Retail, EXE_ULTIMATE)
    } else if w.check("E3M1").is_some() {
        (GameMode::Registered, EXE_1_9)
    } else {
        (GameMode::Shareware, EXE_1_9)
    };
    let mut g = Game::new(Rc::new(wad::Res::new(w)), mode, version, args.has("-nodeh"));
    let blocks = args.int("-screenblocks").unwrap_or(9).clamp(3, 11);
    let detail = args.int("-detail").unwrap_or(0).clamp(0, 1);
    if let Some(demo) = args.get("-playdemo") {
        g.singledemo = true;
        g.g_deferred_play_demo(demo);
    }
    // -playdemo is headless unless -window is given
    if !g.singledemo || args.has("-window") {
        if !g.singledemo {
            start_game(&mut g, &args);
        }
        #[cfg(feature = "sdl")]
        {
            let d = display::Display::new(&g, blocks, detail);
            window::run(g, d, menu::Menu::new(blocks, detail));
            return;
        }
        #[cfg(not(feature = "sdl"))]
        fatal("built without the 'sdl' feature: only -playdemo is available");
    }
    let mut hashf = args.get("-statehash").map(|f| {
        std::io::BufWriter::new(std::fs::File::create(f).unwrap_or_else(|e| fatal(&format!("{}: {}", f, e))))
    });
    let statedump = args.int("-statedump");
    let dump_to = args.get("-statehash").unwrap_or("statedump").to_string();
    let nodraw = args.has("-nodraw");
    let framedump = args.int("-framedump").map(|t| (t, args.nth("-framedump", 2).unwrap_or_else(|| fatal("-framedump <tic> <file>"))));
    let create = |f: &str| std::io::BufWriter::new(std::fs::File::create(f).unwrap_or_else(|e| fatal(&format!("{}: {}", f, e))));
    let wfail = |e: std::io::Error| -> () { fatal(&format!("write error: {}", e)) };
    let mut video = args.get("-videoout").map(|f| create(f));
    let mut audio = args.get("-audioout").map(|f| wav::Wav::create(f).unwrap_or_else(|e| fatal(&format!("{}: {}", f, e))));
    let draw = !nodraw && (framedump.is_some() || video.is_some());
    // sounds run (and are mixed) in step with the displayed frames
    g.snd.enabled = !nodraw && audio.is_some();
    let mut disp = if draw { Some(display::Display::new(&g, blocks, detail)) } else { None };
    let playpal = g.res.wad.lump("PLAYPAL").to_vec();
    let mut pcm: Vec<i16> = vec![];
    let max = args.int("-maxtics").unwrap_or(i32::MAX);
    while g.gametic < max {
        g.g_ticker();
        if g.quit {
            break;
        }
        let tic = g.gametic;
        let level = g.gamestate == GameState::Level;
        if level {
            if let Some(f) = hashf.as_mut() {
                f.write_all(g.hash_line().as_bytes()).unwrap_or_else(wfail);
            }
            if statedump == Some(tic) {
                let f = format!("{}.{}.json", dump_to, tic);
                std::fs::write(&f, g.state_json()).unwrap_or_else(wfail);
            }
        }
        g.gametic += 1;
        // the first tic of a level is never displayed
        if nodraw || (level && g.leveltime == 1) {
            continue;
        }
        g.s_update_sounds();
        if let Some(d) = disp.as_mut() {
            if d.draw(&mut g, None) {
                d.v.wipe_finish();
            }
            if level {
                let pal = || d.v.palette(&playpal);
                if let Some(f) = video.as_mut() {
                    let pal = pal();
                    let mut rgb = Vec::with_capacity(SW * SH * 3);
                    for &c in &d.v.screens[0] {
                        let c = c as usize * 3;
                        rgb.extend_from_slice(&pal[c..c + 3]);
                    }
                    f.write_all(&rgb).unwrap_or_else(wfail);
                }
                if let Some((_, f)) = framedump.filter(|f| f.0 == tic) {
                    let mut o = d.v.screens[0].clone();
                    o.extend_from_slice(&pal());
                    std::fs::write(f, o).unwrap_or_else(wfail);
                }
            }
        }
        if let Some(a) = audio.as_mut() {
            pcm.clear();
            g.snd.mix(315, &mut pcm);
            if level {
                a.write(&pcm).unwrap_or_else(wfail);
            }
        }
    }
    for f in [hashf, video].into_iter().flatten() {
        f.into_inner().map(|_| ()).unwrap_or_else(|e| wfail(e.into_error()));
    }
    if let Some(a) = audio {
        a.finish().unwrap_or_else(wfail);
    }
}
