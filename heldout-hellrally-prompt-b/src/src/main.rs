//! Gorekart: a kart racing game on the Freedoom IWADs.
// Some format constants and accessors are kept for completeness even where unused.
#![allow(dead_code)]
mod app;
mod debugmap;
mod deh;
mod game;
mod gfx;
mod headless;
mod info;
mod level;
mod platform;
mod png;
mod render;
mod sound;
mod wad;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |n: &str| args.iter().any(|a| a.eq_ignore_ascii_case(n));
    let arg = |n: &str| args.iter().position(|a| a.eq_ignore_ascii_case(n)).and_then(|i| args.get(i + 1)).cloned();
    let iwad = arg("-iwad").unwrap_or_else(|| {
        for c in ["freedoom1.wad", "freedoom2.wad"] {
            if std::path::Path::new(c).exists() {
                return c.to_string();
            }
        }
        eprintln!("usage: doom-rs -iwad <freedoom1.wad|freedoom2.wad> [-warp e m | -warp m] [-skill 1-5] [-record name] [-playdemo name] [-timedemo name]");
        std::process::exit(1);
    });
    let wad = match wad::Wad::load(&iwad) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("cannot load IWAD: {}", e);
            std::process::exit(1);
        }
    };
    let mut app = app::App::new(wad);
    if let Some(s) = arg("-skill").and_then(|s| s.parse::<u8>().ok()) {
        app.skill = s.clamp(1, 5) - 1;
    }
    // -warp
    if let Some(i) = args.iter().position(|a| a == "-warp") {
        let a: Vec<u8> = args[i + 1..].iter().take_while(|s| !s.starts_with('-')).filter_map(|s| s.parse().ok()).collect();
        if app.game == 2 {
            if let Some(&m) = a.first() {
                app.map = m;
            }
        } else if a.len() >= 2 {
            app.episode = a[0];
            app.map = a[1];
        } else if a.len() == 1 {
            app.episode = a[0];
        }
    }
    let demo_name = |s: String| if std::path::Path::new(&s).exists() || s.ends_with(".lmp") { s } else { format!("{}.lmp", s) };
    let mut timedemo = false;
    let start_race = args.iter().any(|a| a == "-warp") || has("-record");
    if let Some(d) = arg("-playdemo").or_else(|| arg("-timedemo")) {
        timedemo = has("-timedemo");
        let path = demo_name(d);
        let bytes = std::fs::read(&path).unwrap_or_else(|e| {
            eprintln!("{}: {}", path, e);
            std::process::exit(1)
        });
        let demo = game::demo::Demo::from_bytes(&bytes).unwrap_or_else(|e| {
            eprintln!("{}: {}", path, e);
            std::process::exit(1)
        });
        if let Err(e) = app.play_demo(demo) {
            eprintln!("{}", e);
            std::process::exit(1);
        }
        app.quit_after_demo = true;
    } else if start_race {
        app.autoplay = has("-autoplay");
        app.quit_after_race = (has("-headless") || has("-nowindow")) && has("-record");
        if let Some(r) = arg("-record") {
            app.demo_record = Some(demo_name(r));
        }
        if let Err(e) = app.start_race(None) {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    }
    if has("-coursetest") {
        headless::course_test(&mut app, arg("-maps"), has("-courseshots"));
        return;
    }
    if has("-headless") || has("-nowindow") {
        headless::run(&mut app, arg("-script"), timedemo, arg("-maxtics").and_then(|s| s.parse().ok()), arg("-wavout"));
        return;
    }
    let opts = platform::Options { timedemo, fullscreen: has("-fullscreen"), scale: arg("-scale").and_then(|s| s.parse().ok()).unwrap_or(4) };
    if let Err(e) = platform::run(&mut app, opts) {
        eprintln!("window error: {} (try -headless)", e);
        std::process::exit(1);
    }
}
