#![allow(dead_code, non_snake_case)]
mod affinity;
mod dehacked;
mod enemy;
mod fixed;
mod frame;
mod gfx;
mod render;
mod sampler;
mod ring;
mod screen;
mod game;
mod hash;
mod info;
mod inter;
mod level;
mod mem;
mod mobj;
mod pmap;
mod pipeline;
mod pspr;
mod snap;
mod spec;
mod stbar;
mod tables;
mod textures;
mod ticker;
mod user;
mod wad;
mod wi;

use game::*;
use std::io::Write;
use std::sync::Arc;
use wad::{fatal, Wad};

struct Args {
    v: Vec<String>,
}
impl Args {
    fn find(&self, name: &str) -> Option<usize> {
        self.v.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    fn has(&self, name: &str) -> bool {
        self.find(name).is_some()
    }
    fn val(&self, name: &str, k: usize) -> Option<String> {
        let i = self.find(name)?;
        self.v.get(i + k).cloned()
    }
}

fn main() {
    let t0 = std::time::Instant::now();
    let prof = std::env::var("DOOMPROF").is_ok();
    let sample = std::env::var("DOOMSAMPLE").ok();
    if sample.is_some() {
        sampler::start();
    }
    macro_rules! mark { ($n:expr) => { if prof { eprintln!("{:>8.2} ms {}", t0.elapsed().as_secs_f64() * 1e3, $n); } } }
    let args = Args { v: std::env::args().collect() };
    let iwad = match args.val("-iwad", 1) {
        Some(p) => p,
        None => {
            let cands = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "freedoom2.wad", "freedoom1.wad"];
            match cands.iter().find(|c| std::path::Path::new(c).exists()) {
                Some(c) => c.to_string(),
                None => fatal("Game mode indeterminate. No IWAD file was found."),
            }
        }
    };
    let mut wad = Wad::new();
    wad.add_file(&iwad);
    mark!("wad read");
    // game by file name, edition by contents (chapter 16)
    let base = std::path::Path::new(&iwad).file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
    let is_doom2 = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" | "plutonia.wad" | "tnt.wad" => true,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" | "chex.wad" => false,
        _ => {
            let mut r = None;
            for l in wad.lumps.iter() {
                let n = wad::name_str(&l.name);
                if n == "MAP01" {
                    r = Some(true);
                    break;
                }
                if n == "E1M1" {
                    r = Some(false);
                    break;
                }
            }
            match r {
                Some(x) => x,
                None => fatal("Unknown or invalid IWAD file."),
            }
        }
    };
    let has_lump = |w: &Wad, n: &str| match w.check(n) {
        Some(i) => i != 0,
        None => false,
    };
    let mut gamemode = if is_doom2 {
        GameMode::Commercial
    } else if has_lump(&wad, "E4M1") {
        GameMode::Retail
    } else if has_lump(&wad, "E3M1") {
        GameMode::Registered
    } else {
        GameMode::Shareware
    };
    let mut ultimate = gamemode == GameMode::Retail;
    if let Some(v) = args.val("-gameversion", 1) {
        ultimate = v.eq_ignore_ascii_case("ultimate") || v.eq_ignore_ascii_case("final") || v.eq_ignore_ascii_case("final2");
    }
    if !ultimate && gamemode == GameMode::Retail {
        gamemode = GameMode::Registered;
    }
    // recording
    let demo: Option<Vec<u8>> = args.val("-playdemo", 1).map(|name| {
        let fname = if name.to_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
        if let Ok(d) = std::fs::read(&fname) {
            d
        } else {
            match wad.check(&name.to_uppercase()) {
                Some(l) => wad.data(l).to_vec(),
                None => fatal(&format!("W_GetNumForName: {} not found!", name)),
            }
        }
    });
    let wad = Arc::new(wad);
    let mut g = Game::new(wad.clone(), gamemode, ultimate);
    mark!("game new");
    // patch
    if !args.has("-nodeh") && wad.check("FREEDOOM").is_some() {
        if let Some(l) = wad.check("DEHACKED") {
            let mut extra = Vec::new();
            let mut p = dehacked::Patch { states: &mut g.states, weaponinfo: &mut g.weaponinfo, texts: &mut g.texts, extra_texts: &mut extra };
            dehacked::apply(&mut p, wad.data(l));
        }
    }
    let nodraw = args.has("-nodraw");
    let videoout = args.val("-videoout", 1);
    let framedump: Option<(i32, String)> = match (args.val("-framedump", 1), args.val("-framedump", 2)) {
        (Some(t), Some(f)) => t.parse().ok().map(|t| (t, f)),
        _ => None,
    };
    let draw = !nodraw && (videoout.is_some() || framedump.is_some());
    let setblocks: i32 = args.val("-screenblocks", 1).and_then(|s| s.parse().ok()).unwrap_or(9).clamp(3, 11);
    let detail: i32 = args.val("-detail", 1).and_then(|s| s.parse().ok()).unwrap_or(0).clamp(0, 1);
    let mut video: Option<std::fs::File> = if draw {
        videoout.as_ref().map(|f| std::fs::File::create(f).unwrap_or_else(|_| fatal("can't write video")))
    } else {
        None
    };
    mark!("setup");
    let threads: usize = args
        .val("-threads", 1)
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1))
        .max(1);
    let texdefs = if draw { Some(g.texdefs.clone()) } else { None };
    let init = || {
        let gx = gfx::Gfx::new(&wad, texdefs.as_ref().unwrap(), if threads > 1 { 16 } else { 1 });
        let ui = screen::UiGfx::new(&wad, &gx, gamemode == GameMode::Commercial);
        (gx, ui)
    };
    let mut geom: Option<(u32, &'static frame::Geom)> = None;
    let mut first_tic = true;
    let maxtics: Option<i64> = args.val("-maxtics", 1).and_then(|s| s.parse().ok());
    let mut hashfile: Option<std::io::BufWriter<std::fs::File>> = args
        .val("-statehash", 1)
        .map(|f| std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(&f).unwrap_or_else(|_| fatal("can't write statehash"))));
    let hashname = args.val("-statehash", 1).unwrap_or_else(|| "statedump".to_string());
    let dumptic: Option<i32> = args.val("-statedump", 1).and_then(|s| s.parse().ok());

    let Some(demo) = demo else {
        fatal("no -playdemo given; only playback is supported");
    };
    g.demo = demo;
    g.gameaction = GameAction::PlayDemo;
    let have_video = video.is_some();
    let mut tics: i64 = 0;
    let (mut t_make, mut t_send, mut t_tick) = (0f64, 0f64, 0f64);
    let mut spare: Option<frame::Frame> = None;
    let mut snapper = frame::Snapper::new();
    let mut run = |submit: &mut dyn FnMut(pipeline::Job) -> Option<frame::Frame>| {

    let debughealth = args.has("-debughealth");
    loop {
        if let Some(m) = maxtics {
            if tics >= m {
                break;
            }
        }
        let before = g.gametic;
        let tm = prof.then(std::time::Instant::now);
        let more = g.g_ticker();
        t_tick += tm.map_or(0.0, |t| t.elapsed().as_secs_f64());
        if !more {
            break;
        }
        tics += 1;
        if debughealth && g.gamestate == GameState::Level {
            let hs: Vec<String> = (0..4).filter(|&i| g.playeringame[i]).map(|i| g.players[i].health.to_string()).collect();
            eprintln!("{} {}", before, hs.join(" "));
        }
        if g.gamestate == GameState::Level {
            if let Some(f) = hashfile.as_mut() {
                let h = hash::compute(&g, before);
                f.write_all(hash::format_line(&g, before, &h).as_bytes()).unwrap();
            }
            if dumptic == Some(before) {
                let _ = std::fs::write(format!("{}.{}.json", hashname, before), hash::dump_json(&g));
            }
            let want_dump = matches!(&framedump, Some((t, _)) if *t == before);
            if draw && (!first_tic || want_dump) && (have_video || want_dump) {
                if geom.as_ref().map(|(s, _)| *s) != Some(g.level_seq) {
                    geom = Some((g.level_seq, g.make_geom()));
                }
                let tm = prof.then(std::time::Instant::now);
                let fr = g.make_frame(geom.as_ref().unwrap().1, g.level_seq, &mut snapper, spare.take());
                t_make += tm.map_or(0.0, |t| t.elapsed().as_secs_f64());
                let job = pipeline::Job {
                    frame: fr,
                    video: have_video && !first_tic,
                    dump: if want_dump { Some(framedump.as_ref().unwrap().1.clone()) } else { None },
                };
                let tm = prof.then(std::time::Instant::now);
                spare = submit(job);
                t_send += tm.map_or(0.0, |t| t.elapsed().as_secs_f64());
            }
        }
        first_tic = false;
    }
    if prof { eprintln!("tick {:.1} ms make {:.1} ms send {:.1} ms", t_tick*1e3, t_make*1e3, t_send*1e3); }
    };
    if draw {
        pipeline::run(threads, setblocks, detail, &init, video.as_mut().map(|v| v as &mut (dyn Write + Send)), &mut run);
    } else {
        run(&mut |_| None);
    }
    mark!("loop");
    if prof {
        eprintln!("mobjs arena {} live {}", g.mobjs.len(), g.mobjs.iter().filter(|m| !m.removed).count());
    }
    if let Some(p) = &sample {
        sampler::finish(p);
    }
    if let Some(mut f) = hashfile {
        f.flush().unwrap();
    }
    if let Some(mut v) = video {
        v.flush().unwrap();
    }
    mark!("end");
}
