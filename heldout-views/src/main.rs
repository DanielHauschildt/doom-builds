//! doom-rs: the program around the game (doom-core) and the drawing (doom-render).
mod args;
mod check;
mod files;
#[cfg(feature = "window")]
mod window;

use args::Args;
use doom_core::game::Storage;
use doom_core::settings::Settings;
use doom_core::wad::Wad;
use doom_core::{fatal, Fatal, Game, Pending};
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};

fn main() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |p| {
        if p.payload().downcast_ref::<Fatal>().is_none() {
            hook(p);
        }
    }));
    let code = guard(run);
    std::process::exit(code);
}
/// Runs a part of the program. A fatal error gives its message and the exit status 1.
fn guard(f: impl FnOnce() -> i32) -> i32 {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(c) => c,
        Err(p) => match p.downcast::<Fatal>() {
            Ok(f) => {
                eprintln!("{}", f.0);
                1
            }
            Err(p) => resume_unwind(p),
        },
    }
}
fn run() -> i32 {
    let args = Args::new();
    let checking = check::wanted(&args);
    let mut set = Settings::default();
    let cfg = files::settings_path(args.get("-config"));
    if !checking {
        if let Ok(t) = std::fs::read(&cfg) {
            set.read(&t.iter().map(|&c| c as char).collect::<String>());
        }
    }
    if let Some(n) = args.num("-screenblocks") {
        set.screenblocks = n.clamp(3, 11);
    }
    if let Some(n) = args.num("-detail") {
        set.detaillevel = n.clamp(0, 1);
    }
    let path = files::find_game(args.get("-iwad"));
    let mut wad = Wad::default();
    let name = path.to_string_lossy().to_string();
    // the content decides that it is a game file, whatever its name
    wad.add("iwad.wad", files::read(&path));
    let disk = files::Disk { saves: args.get("-savedir").unwrap_or(".").into(), game: path.clone() };
    let opt = args.options();
    let mut game = Game::new(&name, wad, opt, set, Box::new(disk) as Box<dyn Storage>);
    if let Some(z) = args.num("-zoom") {
        game.zoom = z.clamp(0, 2);
    }
    let extra = args.list("-file");
    if !extra.is_empty() {
        game.check_added();
        for f in extra {
            // a name with ~ may be read again at each level start; once is enough here
            let path = f.strip_prefix('~').unwrap_or(f);
            match std::fs::read(path) {
                Ok(d) => game.wad.add(path, d),
                Err(e) => eprintln!("couldn't open {path}: {e}"),
            }
        }
        game.wad.added = true;
    }
    let demo = args.get("-playdemo").map(|n| (n, false)).or(args.get("-timedemo").map(|n| (n, true)));
    if let Some((n, _)) = demo {
        let f = if n.to_ascii_lowercase().ends_with(".lmp") { n.to_string() } else { format!("{n}.lmp") };
        if let Ok(d) = std::fs::read(&f) {
            let added = game.wad.added;
            game.wad.add(&f, d);
            game.wad.added = added;
        }
    }
    game.load_resources();
    begin(&mut game, &args, demo);
    let code = catch_unwind(AssertUnwindSafe(|| {
        if checking || args.has("-nodraw") || args.has("-timedemo") && args.has("-nodraw") {
            check::run(&mut game, &args);
        } else {
            play(&mut game, &args);
        }
    }));
    // a recording is written in every case
    game.finish_recording();
    match code {
        Ok(()) => {
            if !game.quit_msg.is_empty() {
                println!("{}", game.quit_msg);
            }
            if !checking {
                if let Some(d) = cfg.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                let _ = std::fs::write(&cfg, game.set.write());
                #[cfg(feature = "window")]
                window::endoom(&game);
            }
            0
        }
        Err(e) => resume_unwind(e),
    }
}
/// Chapter 01 §1.1 step 5.
fn begin(game: &mut Game, args: &Args, demo: Option<(&str, bool)>) {
    let (mut skill, mut episode, mut map) = (2, 1, 1);
    if let Some(s) = game.opt.start_skill {
        skill = s;
    }
    if let Some((e, m)) = game.opt.start_map {
        (episode, map) = (e, m);
    }
    if game.doom2() {
        episode = 1;
        if let Some(m) = args.num("-warp") {
            map = m;
        }
    }
    if let Some((n, timed)) = demo {
        let n = std::path::Path::new(n).file_name().map_or(n.to_string(), |f| f.to_string_lossy().to_string());
        let n = if n.to_ascii_lowercase().ends_with(".lmp") { n[..n.len() - 4].to_string() } else { n };
        if game.wad.find(&n).is_none() {
            fatal(format!("recording {n} not found"));
        }
        game.demo.name = n;
        game.demo.single = true;
        game.demo.timed = timed;
        game.pending = Pending::PlayDemo;
    } else if let Some(n) = args.num("-loadgame") {
        game.pending = Pending::Load(n);
    } else if game.opt.start_skill.is_some() || game.opt.start_map.is_some() || game.netgame {
        game.init_new(skill, episode, map);
    } else {
        game.start_title();
    }
    if let Some(n) = args.get("-record") {
        let max = args.num("-maxdemo").map_or(0x20000, |n| (n.max(0) as usize) * 1024);
        game.begin_recording(n, max);
    }
}
#[cfg(feature = "window")]
use window::play;
#[cfg(not(feature = "window"))]
fn play(_: &mut Game, _: &Args) { fatal("this build has no window; use the options for checking (chapter 14)") }
