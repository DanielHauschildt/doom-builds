mod defs;
mod dehacked;
mod enemy;
mod finale;
mod fixed;
mod flow;
mod game;
mod hud;
mod map;
mod player;
mod setup;
mod spec;
mod statehash;
mod stbar;
mod tables;
mod textures;
mod render;
mod video;
mod pipeline;
mod ring;
mod sampler;
mod affinity;
mod wad;
mod wi;

use std::io::Write;

pub fn fatal(msg: &str) -> ! {
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

struct Args { v: Vec<String> }
impl Args {
    fn find(&self, name: &str) -> Option<usize> {
        self.v.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    fn val(&self, name: &str) -> Option<String> {
        let i = self.find(name)?;
        self.v.get(i + 1).cloned()
    }
    fn has(&self, name: &str) -> bool { self.find(name).is_some() }
}

fn main() {
    let tstart = std::time::Instant::now();
    sampler::start();
    let args = Args { v: std::env::args().collect() };
    let iwad = args.val("-iwad").unwrap_or_else(|| "doom.wad".to_string());
    let mut w = wad::Wad::open(&iwad);
    let nodraw = args.has("-nodraw");
    let maxtics: i64 = args.val("-maxtics").and_then(|s| s.parse().ok()).unwrap_or(i64::MAX);
    let demoname = args.val("-playdemo");
    let mut demo_lump = None;
    if let Some(name) = &demoname {
        let fname = if name.to_ascii_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
        if w.add_file_lump(&fname) { demo_lump = Some(w.lumps.len() - 1); }
        else { demo_lump = Some(w.get_num(name)); }
    }
    let videoout = args.val("-videoout");
    let framedump: Option<(i32, String)> = args.find("-framedump").and_then(|i| {
        let t = args.v.get(i + 1)?.parse().ok()?;
        Some((t, args.v.get(i + 2)?.clone()))
    });
    let draw = !nodraw && (videoout.is_some() || framedump.is_some());
    let setblocks: i32 = args.val("-screenblocks").and_then(|s| s.parse().ok()).unwrap_or(9).clamp(3, 11);
    let detail: i32 = args.val("-detail").and_then(|s| s.parse().ok()).unwrap_or(0).clamp(0, 1);
    let tw = tstart.elapsed().as_secs_f64();
    let mut g = game::Game::new(w, draw);
    let tg = tstart.elapsed().as_secs_f64();
    let threads: usize = args.val("-threads").and_then(|s| s.parse().ok()).unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(16)).max(1);
    let vout: Option<std::fs::File> = videoout.as_ref().map(|f| {
        std::fs::File::create(f).unwrap_or_else(|_| fatal("can't create video file"))
    });
    let mut pipe = if draw { Some(pipeline::Pipeline::new(&g, threads, setblocks, detail, pipeline::Output::new(vout, framedump.clone()))) } else { None };

    let mut hashout: Option<std::io::BufWriter<std::fs::File>> = args.val("-statehash").map(|f| {
        std::io::BufWriter::new(std::fs::File::create(&f).unwrap_or_else(|_| fatal("can't create statehash file")))
    });
    let statedump: Option<i32> = args.val("-statedump").and_then(|s| s.parse().ok());
    let Some(dl) = demo_lump else { fatal("no -playdemo given") };
    g.demo = g.wad.lump(dl).to_vec();
    g.gameaction = defs::GameAction::PlayDemo;
    if std::env::var("DOOMPROF").is_ok() { eprintln!("startup {:.4} (wad {:.4} game {:.4})", tstart.elapsed().as_secs_f64(), tw, tg); }
    let mut tics: i64 = 0;
    let mut prof = [0f64; 4];
    loop {
        if tics >= maxtics { break; }
        let before = g.gametic;
        let t0 = std::time::Instant::now();
        if !g.ticker() { break; }
        prof[0] += t0.elapsed().as_secs_f64();
        g.gametic += 1;
        tics += 1;
        if debug_enabled() {
            for i in 0..4 {
                if !g.playeringame[i] { continue; }
                let p = &g.players[i];
                if p.playerstate != defs::PST_LIVE && tics % 35 == 0 || g.leveltime == 1 || (tics % 700 == 0) {
                    let m = &g.mobjs[p.mo as usize];
                    eprintln!("tic {} lt {} p{} st {} hp {} arm {} x {} y {} k {} i {} s {} w {} ammo {:?}", tics, g.leveltime, i, p.playerstate, p.health, p.armorpoints, m.x >> 16, m.y >> 16, p.killcount, p.itemcount, p.secretcount, p.readyweapon, p.ammo);
                }
            }
        }
        if g.gamestate == defs::GameState::Level {
            if let Some(h) = hashout.as_mut() {
                let line = g.state_hash_line(before);
                h.write_all(line.as_bytes()).unwrap();
            }
            if statedump == Some(before) {
                let base = args.val("-statehash").unwrap_or_else(|| "statedump".to_string());
                let _ = std::fs::write(format!("{}.{}.json", base, before), g.state_dump_json());
            }
        }
        if let Some(p) = pipe.as_mut() {
            if tics >= 2 {
                let t0 = std::time::Instant::now();
                p.frame(&mut g, before);
                prof[1] += t0.elapsed().as_secs_f64();
            }
        }
    }
    if let Some(mut h) = hashout { h.flush().unwrap(); }
    if let Some(p) = pipe { p.finish(); }
    sampler::finish();
    if std::env::var("DOOMPROF").is_ok() { eprintln!("tic {:.3} display {:.3} rgb {:.3} wall {:.3}", prof[0], prof[1], prof[2], tstart.elapsed().as_secs_f64()); }
}
pub fn debug_enabled() -> bool { std::env::var("DOOMDBG").is_ok() }
