mod app;
mod audio;
mod game;
mod platform;
mod render;
mod ui;
mod wad;

use std::rc::Rc;
use std::sync::{Arc, Mutex};

struct Args(Vec<String>);
impl Args {
    fn has(&self, n: &str) -> bool {
        self.0.iter().any(|a| a.eq_ignore_ascii_case(n))
    }
    fn val(&self, n: &str) -> Option<String> {
        let i = self.0.iter().position(|a| a.eq_ignore_ascii_case(n))?;
        self.0.get(i + 1).filter(|v| !v.starts_with('-') || v.parse::<i32>().is_ok()).cloned()
    }
    fn vals(&self, n: &str, count: usize) -> Vec<String> {
        let Some(i) = self.0.iter().position(|a| a.eq_ignore_ascii_case(n)) else { return vec![] };
        self.0[i + 1..].iter().take(count).take_while(|v| !v.starts_with('-')).cloned().collect()
    }
}

fn main() {
    let args = Args(std::env::args().collect());
    let iwad = args.val("-iwad").unwrap_or_else(|| "freedoom2.wad".into());
    let wad = match wad::Wad::load(&iwad) {
        Ok(w) => Rc::new(w),
        Err(e) => {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    };
    let mut app = app::App::new(wad);
    let g = &mut app.game;
    if let Some(d) = args.val("-savedir") {
        g.savedir = d;
    }
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    if args.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if args.has("-altdeath") {
        g.deathmatch = 2;
    }
    if let Some(t) = args.val("-turbo") {
        app.turbo = t.parse::<i32>().unwrap_or(200).clamp(10, 255);
    } else if args.has("-turbo") {
        app.turbo = 200;
    }
    let g = &mut app.game;
    let mut skill = game::Skill::Medium;
    let mut episode = 1;
    let mut map = 1;
    let mut autostart = false;
    if let Some(s) = args.val("-skill") {
        skill = game::Skill::from_i32(s.parse::<i32>().unwrap_or(3) - 1);
        autostart = true;
    }
    if let Some(e) = args.val("-episode") {
        episode = e.parse().unwrap_or(1);
        map = 1;
        autostart = true;
    }
    let w = args.vals("-warp", 2);
    if !w.is_empty() {
        if g.is_commercial() {
            map = w[0].parse().unwrap_or(1);
        } else {
            episode = w[0].parse().unwrap_or(1);
            map = w.get(1).and_then(|m| m.parse().ok()).unwrap_or(1);
        }
        autostart = true;
    }
    if let Some(z) = args.val("-zoom") {
        app.settings.zoom = z.parse::<usize>().unwrap_or(1).min(2);
    }
    if let Some(s) = args.val("-script") {
        match std::fs::read_to_string(&s) {
            Ok(t) => app.script = app::parse_script(&t),
            Err(e) => {
                eprintln!("Error: can't read {}: {}", s, e);
                std::process::exit(1);
            }
        }
    }
    if let Some(t) = args.val("-trace") {
        app.trace = std::fs::File::create(&t).ok().map(std::io::BufWriter::new);
    }
    let headless = args.has("-headless");
    let record = args.val("-record");
    if record.is_some() {
        autostart = true;
    }
    if let Some(d) = args.val("-playdemo") {
        app.singledemo = true;
        app.deferred_play_demo(&d, true);
    } else if let Some(d) = args.val("-timedemo") {
        app.singledemo = true;
        app.timingdemo = true;
        app.nodrawers = args.has("-nodraw");
        app.deferred_play_demo(&d, true);
    } else if let Some(slot) = args.val("-loadgame") {
        app.game.deferred_load_game(slot.parse().unwrap_or(0));
    } else if autostart {
        if let Err(e) = app.game.init_new(skill, episode, map) {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
        if let Some(r) = &record {
            app.begin_recording(r);
        }
    } else {
        app.start_title();
    }

    if headless {
        // no window: run the tics as fast as possible (for -timedemo and scripted tests)
        let limit: i64 = args.val("-maxtics").and_then(|v| v.parse().ok()).unwrap_or(35 * 60 * 60);
        while !app.quit && app.apptic < limit {
            app.tic();
            if !app.nodrawers {
                app.display();
            }
        }
        if app.game.demorecording {
            app.check_demo_status();
        }
    } else {
        let sdl = match sdl2::init() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("Error: can't start SDL2: {}", e);
                std::process::exit(1);
            }
        };
        let mut _audio = None;
        if !args.has("-nosound") && !args.has("-nosfx") {
            let sys = Arc::new(Mutex::new(audio::SoundSystem::new(&app.game.wad, &app.game.info)));
            match platform::audio::Audio::new(&sdl, sys.clone()) {
                Ok(a) => {
                    _audio = Some(a);
                    app.sound = Some(sys);
                }
                Err(e) => eprintln!("no sound: {}", e),
            }
        }
        let scale = args.val("-scale").and_then(|s| s.parse().ok()).unwrap_or(2);
        if let Err(e) = platform::window::run(&mut app, &sdl, scale, args.has("-fullscreen")) {
            eprintln!("Error: {}", e);
            std::process::exit(1);
        }
    }
    if let Some(t) = app.trace.as_mut() {
        use std::io::Write;
        let _ = t.flush();
    }
    if let Some(m) = &app.exit_message {
        if app.exit_code != 0 {
            eprintln!("Error: {}", m);
        } else {
            println!("{}", m);
        }
    }
    std::process::exit(app.exit_code);
}
