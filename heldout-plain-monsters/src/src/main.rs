//! doom-rs: a complete DOOM engine written from the specification.
mod am;
mod deh;
mod display;
mod enemy;
mod finale;
mod fixed;
mod game;
mod hash;
mod hu;
mod inter;
mod map;
mod menu;
mod mobj;
mod pspr;
mod render;
mod resource;
mod save;
mod setup;
mod sound;
mod spec;
mod st;
mod strings;
mod tables;
mod wad;
mod wi;
#[cfg(feature = "window")]
mod window;

use fixed::fatal;
use game::*;
use std::io::Write;
use wad::Wad;

const USAGE: &str = "usage: doom-rs -iwad <file> [options]
  -playdemo <lump|file>    play a demo, then exit        -timedemo <lump|file>  same, print timing
  -nodraw                  no rendering, no audio        -statehash <file>      one hash line per tic
  -statedump <tic>         JSON state to <file>.<tic>.json
  -maxtics <n>             stop after n tics
  -framedump <tic> <file>  320x200 indices + palette     -videoout <file>       raw RGB24 frames
  -audioout <file.wav>     sound effects in sync with -videoout
  -screenblocks <3..11>    view size (9)                 -detail <0|1>          0 = high
  -gameversion <v>         1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex
  -file <wad|lmp>...  -record <name> [-maxdemo <KB>]  -warp <e> <m>|<map>  -episode <n>  -skill <1..5>
  -nomonsters -respawn -fast -deathmatch -altdeath -timer <min> -avg -turbo <pct> -loadgame <slot>
  -keys <file>             headless input, lines of <tic> <key code> <1|0>
  -allstates               -framedump/-videoout also outside levels (for tests)
  -headless                run without a window (implied by every output option and -nodraw)";

pub struct Args(Vec<String>);
impl Args {
    pub fn has(&self, name: &str) -> bool {
        self.pos(name).is_some()
    }
    fn pos(&self, name: &str) -> Option<usize> {
        self.0.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    /// The k-th argument after `name`.
    fn nth(&self, name: &str, k: usize) -> Option<&str> {
        self.0.get(self.pos(name)? + 1 + k).map(|s| s.as_str())
    }
    fn req(&self, name: &str, k: usize) -> Option<&str> {
        self.has(name).then(|| self.nth(name, k).unwrap_or_else(|| fatal(&format!("{name}: missing argument"))))
    }
    fn num(&self, name: &str) -> Option<i32> {
        self.req(name, 0).map(|v| v.parse().unwrap_or_else(|_| fatal(&format!("{name}: bad number '{v}'"))))
    }
}

fn identify(wad: &Wad, path: &str, args: &Args) -> (GameMode, Mission, Version) {
    let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let (mut hacx, mut chex) = (false, false);
    let mut mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Mission::Doom2,
        "plutonia.wad" => Mission::Plut,
        "tnt.wad" => Mission::Tnt,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => Mission::Doom,
        "chex.wad" => {
            chex = true;
            Mission::Doom
        }
        "hacx.wad" => {
            hacx = true;
            Mission::Doom2
        }
        _ => match wad.lumps.iter().find(|l| &l.name == b"MAP01\0\0\0" || &l.name == b"E1M1\0\0\0\0") {
            Some(l) if l.name[0] == b'M' => Mission::Doom2,
            Some(_) => Mission::Doom,
            None => fatal("Unknown or invalid IWAD file."),
        },
    };
    let mut mode = if mission != Mission::Doom {
        GameMode::Commercial
    } else if wad.check("E4M1") > 0 {
        GameMode::Retail
    } else if wad.check("E3M1") > 0 {
        GameMode::Registered
    } else {
        GameMode::Shareware
    };
    if mode == GameMode::Commercial {
        match args.req("-pack", 0) {
            Some("tnt") => mission = Mission::Tnt,
            Some("plutonia") => mission = Mission::Plut,
            _ => {}
        }
    }
    let version = if let Some(v) = args.req("-gameversion", 0) {
        match v {
            "1.2" => Version::V12,
            "1.5" => Version::V15,
            "1.666" => Version::V1666,
            "1.7" => Version::V17,
            "1.8" => Version::V18,
            "1.9" => Version::V19,
            "hacx" => Version::Hacx,
            "ultimate" => Version::Ultimate,
            "final" => Version::Final,
            "final2" => Version::Final2,
            "chex" => Version::Chex,
            _ => fatal(&format!("Unknown game version '{v}'")),
        }
    } else if chex {
        Version::Chex
    } else if hacx {
        Version::Hacx
    } else if mode == GameMode::Retail {
        Version::Ultimate
    } else if matches!(mission, Mission::Tnt | Mission::Plut) {
        Version::Final
    } else {
        (1..=3)
            .filter_map(|i| Some(wad.check(&format!("demo{i}"))).filter(|&n| n > 0))
            .find_map(|n| match wad.data(n as usize).first() {
                Some(0..=4) => Some(Version::V12),
                Some(106) => Some(Version::V1666),
                Some(107) => Some(Version::V17),
                Some(108) => Some(Version::V18),
                Some(109) => Some(Version::V19),
                _ => None,
            })
            .unwrap_or(Version::V19)
    };
    if version < Version::Ultimate && mode == GameMode::Retail {
        mode = GameMode::Registered;
    }
    if version < Version::Final && matches!(mission, Mission::Tnt | Mission::Plut) {
        mission = Mission::Doom2;
    }
    (mode, mission, version)
}

/// Output files written tic by tic.
struct Outputs {
    hash: Option<(String, std::io::BufWriter<std::fs::File>)>,
    statedump: Option<i32>,
    framedump: Option<(i32, String)>,
    video: Option<std::io::BufWriter<std::fs::File>>,
    audio: Option<(String, Vec<i16>)>,
    /// also write frames outside levels (testing)
    all_states: bool,
}
fn create(path: &str) -> std::io::BufWriter<std::fs::File> {
    let f = std::fs::File::create(path).unwrap_or_else(|e| fatal(&format!("cannot create {path}: {e}")));
    std::io::BufWriter::with_capacity(1 << 20, f)
}
fn check<T>(r: std::io::Result<T>) -> T {
    r.unwrap_or_else(|e| fatal(&format!("write error: {e}")))
}
impl Outputs {
    fn finish(mut self) {
        if let Some((_, f)) = &mut self.hash {
            check(f.flush());
        }
        if let Some(f) = &mut self.video {
            check(f.flush());
        }
        if let Some((path, pcm)) = self.audio {
            let bytes = pcm.len() as u32 * 2;
            let mut f = create(&path);
            let mut h = Vec::with_capacity(44);
            h.extend(b"RIFF");
            h.extend((36 + bytes).to_le_bytes());
            h.extend(b"WAVEfmt ");
            h.extend(16u32.to_le_bytes());
            h.extend(1u16.to_le_bytes());
            h.extend(2u16.to_le_bytes());
            h.extend(11025u32.to_le_bytes());
            h.extend((11025u32 * 4).to_le_bytes());
            h.extend(4u16.to_le_bytes());
            h.extend(16u16.to_le_bytes());
            h.extend(b"data");
            h.extend(bytes.to_le_bytes());
            check(f.write_all(&h));
            for s in pcm {
                check(f.write_all(&s.to_le_bytes()));
            }
            check(f.flush());
        }
    }
}

pub const FRAMES_PER_TIC: usize = 315;

impl Game {
    /// One pass of the main loop's tic part (singletics).
    pub fn run_tic(&mut self) {
        if self.advancedemo {
            self.d_do_advance_demo();
        }
        self.m_ticker();
        self.g_ticker();
    }
}

/// Test input for headless runs: lines of `<tic> <doom key code> <1 down | 0 up>`.
fn read_keys(path: &str) -> Vec<[i32; 3]> {
    let t = std::fs::read_to_string(path).unwrap_or_else(|e| fatal(&format!("cannot read {path}: {e}")));
    let row = |l: &str| {
        let v: Vec<i32> = l.split_whitespace().filter_map(|w| w.parse().ok()).collect();
        v.try_into().unwrap_or_else(|_| fatal(&format!("{path}: bad line '{l}'")))
    };
    t.lines().filter(|l| !l.trim().is_empty()).map(row).collect()
}

fn run_headless(mut g: Game, mut out: Outputs, maxtics: Option<i32>, keys: Option<Vec<[i32; 3]>>) {
    let playpal = g.wad.lump("PLAYPAL").to_vec();
    let mut scratch = vec![];
    let mut first = true;
    let t0 = std::time::Instant::now();
    while !g.quit && maxtics.is_none_or(|m| g.gametic < m) {
        if let Some(keys) = &keys {
            let now = g.gametic;
            for k in keys.iter().filter(|k| k[0] == now) {
                g.key_event(k[1], k[2] != 0);
            }
            g.netcmd = g.g_build_ticcmd();
        }
        g.run_tic();
        if g.quit {
            break;
        }
        let tic = g.gametic;
        g.gametic += 1;
        let hashed = g.gamestate == GameState::Level;
        if hashed {
            let dump = out.statedump == Some(tic);
            if let Some((path, f)) = &mut out.hash {
                let (line, json) = g.state_hash(tic, dump);
                check(writeln!(f, "{line}"));
                if let Some(j) = json {
                    let p = format!("{path}.{tic}.json");
                    std::fs::write(&p, j).unwrap_or_else(|e| fatal(&format!("cannot write {p}: {e}")));
                }
            }
        }
        // The first tic is never displayed.
        if std::mem::take(&mut first) || g.nodraw {
            continue;
        }
        g.s_update_sounds();
        g.d_display();
        if hashed || out.all_states {
            if let Some((t, path)) = &out.framedump {
                if *t == tic {
                    let mut d = g.r.screens[0].clone();
                    d.extend(g.r.rgb_palette(&playpal));
                    std::fs::write(path, d).unwrap_or_else(|e| fatal(&format!("cannot write {path}: {e}")));
                }
            }
            if let Some(f) = &mut out.video {
                let pal = g.r.rgb_palette(&playpal);
                let mut rgb = Vec::with_capacity(192000);
                for &p in &g.r.screens[0] {
                    rgb.extend_from_slice(&pal[p as usize * 3..][..3]);
                }
                check(f.write_all(&rgb));
            }
        }
        match &mut out.audio {
            Some((_, pcm)) if hashed => g.snd.mix(&g.wad, FRAMES_PER_TIC, pcm),
            _ => {
                scratch.clear();
                g.snd.mix(&g.wad, FRAMES_PER_TIC, &mut scratch);
            }
        }
    }
    out.finish();
    if g.demorecording {
        g.g_check_demo_status(); // -maxtics ends a headless recording
    }
    let s = t0.elapsed().as_secs_f64();
    eprintln!("timed {} gametics in {s:.2} s ({:.0} fps)", g.gametic, g.gametic as f64 / s);
}

fn main() {
    let args = Args(std::env::args().skip(1).collect());
    if args.has("-help") || args.has("--help") || args.has("-h") {
        println!("{USAGE}");
        return;
    }
    let Some(iwad) = args.req("-iwad", 0) else {
        eprintln!("{USAGE}");
        std::process::exit(2);
    };
    let mut wad = Wad::default();
    wad.add_file(iwad);
    let (gamemode, mission, version) = identify(&wad, iwad, &args);
    let freedoom = wad.check("FREEDOOM") >= 0 && wad.check("FREEDM") < 0;

    let mut states = tables::STATES.to_vec();
    let mut deh = deh::Deh::default();
    if freedoom && wad.check("DEHACKED") >= 0 {
        deh.apply(wad.lump("DEHACKED"), &mut states);
    }
    let modified = args.has("-file");
    if let Some(p) = args.pos("-file") {
        if gamemode == GameMode::Shareware {
            fatal("You cannot -file with the shareware version. Register!");
        }
        args.0[p + 1..].iter().take_while(|a| !a.starts_with('-')).for_each(|f| wad.add_file(f));
    }
    // A demo argument may be a lump name or a file (with or without .lmp).
    let timedemo = args.has("-timedemo");
    let mut demo = None;
    if let Some(d) = args.req("-playdemo", 0).or(args.req("-timedemo", 0)) {
        let file = [d.to_string(), format!("{d}.lmp")].into_iter().find(|f| std::path::Path::new(f).is_file());
        demo = Some(match file {
            Some(f) => {
                wad.add_file(&f);
                let stem = std::path::Path::new(&f).file_stem().unwrap();
                stem.to_string_lossy().to_ascii_uppercase()
            }
            None => d.to_string(),
        });
    }
    let mut res = resource::Resources::default();
    res.load(&wad, modified);
    let nodraw = args.has("-nodraw");
    if !nodraw {
        res.build_composites(&wad);
    }
    let mut g = Game::new(wad, deh, res, states, gamemode, mission, version);
    g.freedoom = freedoom;
    g.modifiedgame = modified;
    g.nodraw = nodraw;
    g.r = render::Rend::new(
        args.num("-screenblocks").unwrap_or(9).clamp(3, 11),
        args.num("-detail").unwrap_or(0).clamp(0, 1),
    );
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    if args.has("-altdeath") {
        g.deathmatch = if version <= Version::V12 { 1 } else { 2 };
    } else if args.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if args.has("-turbo") {
        g.turbo = args.nth("-turbo", 0).and_then(|s| s.parse().ok()).unwrap_or(200).clamp(10, 400);
    }
    g.sp.timer_minutes = args.num("-timer").or(args.has("-avg").then_some(20));
    g.p_init_specials();

    let digit = |s: &str| s.bytes().next().unwrap_or(b'0') as i32 - b'0' as i32;
    let (mut skill, mut ep, mut map, mut autostart) = (2, 1, 1, false);
    if let Some(s) = args.req("-skill", 0) {
        skill = digit(s) - 1;
        if !(0..=4).contains(&skill) {
            fatal("-skill: 1..5 expected");
        }
        autostart = true;
    }
    if let Some(e) = args.req("-episode", 0) {
        ep = digit(e);
        autostart = true;
    }
    if args.has("-warp") {
        if g.commercial() {
            map = args.num("-warp").unwrap();
        } else {
            ep = digit(args.req("-warp", 0).unwrap());
            map = digit(args.req("-warp", 1).unwrap());
        }
        autostart = true;
    }
    let record = args.req("-record", 0);
    let out = Outputs {
        hash: args.req("-statehash", 0).map(|p| (p.to_string(), create(p))),
        statedump: args.num("-statedump"),
        framedump: args.num("-framedump").map(|t| (t, args.req("-framedump", 1).unwrap().to_string())),
        video: args.req("-videoout", 0).map(create),
        audio: args.req("-audioout", 0).map(|p| (p.to_string(), vec![])),
        all_states: args.has("-allstates"),
    };
    if out.statedump.is_some() && out.hash.is_none() {
        fatal("-statedump needs -statehash <file>");
    }
    if let Some(d) = demo {
        g.singledemo = true;
        g.g_defered_play_demo(&d);
    } else if let Some(c) = args.req("-loadgame", 0) {
        g.loadname = menu::save_name(digit(c) as usize);
        g.gameaction = GameAction::LoadGame;
    } else if autostart || record.is_some() {
        g.g_init_new(skill, ep, map);
        if let Some(r) = record {
            g.recordname = if r.ends_with(".lmp") { r.to_string() } else { format!("{r}.lmp") };
            if let Some(n) = args.num("-maxdemo") {
                g.maxdemo = n.max(1) as usize * 1024;
            }
            g.g_begin_recording();
        }
    } else {
        g.d_start_title();
    }
    let maxtics = args.num("-maxtics");
    let headless = nodraw
        || timedemo
        || args.has("-headless")
        || out.hash.is_some()
        || out.framedump.is_some()
        || out.video.is_some()
        || out.audio.is_some();
    if headless {
        return run_headless(g, out, maxtics, args.req("-keys", 0).map(read_keys));
    }
    #[cfg(feature = "window")]
    window::run(g, maxtics);
    #[cfg(not(feature = "window"))]
    fatal("built without window support; use -nodraw, -statehash, -videoout, ...");
}
