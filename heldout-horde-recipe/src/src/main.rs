//! Hordeforge — a Doom-engine game with the Horde rules.
mod audio;
mod bot;
mod game;
mod platform;
mod render;
mod ui;

use game::*;

fn expand_args(raw: Vec<String>) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let a = &raw[i];
        let file = if let Some(f) = a.strip_prefix('@') {
            Some(f.to_string())
        } else if a.eq_ignore_ascii_case("-response") {
            i += 1;
            raw.get(i).cloned()
        } else {
            None
        };
        match file {
            Some(f) => {
                let text = std::fs::read_to_string(&f).map_err(|_| format!("\nNo such response file: {}", f))?;
                let mut cur = String::new();
                let mut inq = false;
                let mut has = false;
                for c in text.chars() {
                    if c == '"' {
                        inq = !inq;
                        has = true;
                    } else if c.is_whitespace() && !inq {
                        if has {
                            out.push(std::mem::take(&mut cur));
                            has = false;
                        }
                    } else {
                        cur.push(c);
                        has = true;
                    }
                }
                if inq {
                    return Err("Quotes unclosed in response file".into());
                }
                if has {
                    out.push(cur);
                }
            }
            None => out.push(a.clone()),
        }
        i += 1;
    }
    if out.len() >= 100 {
        return Err("Too many arguments".into());
    }
    Ok(out)
}

fn find_iwad(opts: &Options) -> Option<String> {
    let names = [
        "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad",
        "freedoom1.wad", "freedm.wad",
    ];
    let mut dirs: Vec<String> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.to_string_lossy().into());
        }
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d);
    }
    if let Ok(p) = std::env::var("DOOMWADPATH") {
        dirs.extend(p.split(':').map(|s| s.to_string()));
    }
    dirs.push("/usr/share/games/doom".into());
    dirs.push("/usr/local/share/games/doom".into());
    if let Some(w) = opts.value("-iwad") {
        if std::path::Path::new(&w).is_file() {
            return Some(w);
        }
        for d in &dirs {
            let p = format!("{}/{}", d, w);
            if std::path::Path::new(&p).is_file() {
                return Some(p);
            }
        }
        return None;
    }
    for d in &dirs {
        for n in names {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return Some(p);
            }
        }
    }
    None
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = match expand_args(raw) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };
    let opts = Options { args };
    let Some(iwad) = find_iwad(&opts) else {
        eprintln!("Game mode indeterminate.  No IWAD file was found.  Try\nspecifying one with the '-iwad' command line parameter.");
        std::process::exit(1);
    };
    std::panic::set_hook(Box::new(|info| {
        let msg = if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else {
            "unknown error".into()
        };
        if let Some(m) = msg.strip_prefix("FATAL: ") {
            eprintln!("{}", m);
        } else {
            eprintln!("internal error: {} ({:?})", msg, info.location());
        }
    }));
    let mut g = match Game::new(opts, &iwad) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{}", e);
            std::process::exit(1);
        }
    };
    g.ui_load_config();
    let ch = g.ui.cfg.snd_channels.max(1) as usize;
    g.snd.set_num_channels(ch);
    let (sv, mv) = (g.ui.cfg.sfx_volume, g.ui.cfg.music_volume);
    g.s_set_sfx_volume(sv);
    g.s_set_music_volume(mv);
    let headless = g.opts.has("-nodraw") || g.opts.has("-maxtics") || g.opts.has("-bot");
    let code = if headless { run_headless(&mut g) } else { run_window(&mut g) };
    std::process::exit(code);
}

fn run_window(g: &mut Game) -> i32 {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        g.d_startup();
        match platform::sdl::Platform::new(g) {
            Ok(mut p) => {
                p.run(g);
                0
            }
            Err(e) => {
                eprintln!("can't open the window: {} (use -nodraw to run without one)", e);
                1
            }
        }
    }));
    g.g_finish_recording();
    if r.is_err() {
        return 1;
    }
    g.ui_save_config();
    if let Some(m) = &g.quit_message {
        println!("{}", m);
    }
    g.exit_code.unwrap_or(0)
}

fn run_headless(g: &mut Game) -> i32 {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        g.d_startup();
        let max = g.opts.value("-maxtics").and_then(|v| v.parse::<i64>().ok()).unwrap_or(i64::MAX);
        // test harness: -pngout <dir> [-pngevery <k>] writes a picture every k tics
        let pngdir = g.opts.value("-pngout");
        let every = g.opts.value("-pngevery").and_then(|v| v.parse::<i64>().ok()).unwrap_or(35).max(1);
        let mut disp = pngdir.as_ref().map(|_| render::frame::Display::new(g));
        let mut bot = if g.opts.has("-bot") { Some(bot::Bot::new()) } else { None };
        let mut n = 0i64;
        while g.exit_code.is_none() && n < max {
            g.netcmds = Default::default();
            if let Some(b) = bot.as_mut() {
                let c = g.consoleplayer;
                g.netcmds[c] = b.think(g);
            }
            g.g_ticker();
            g.s_update_sounds();
            g.snd.drain_commands();
            n += 1;
            if let (Some(dir), Some(d)) = (&pngdir, disp.as_mut()) {
                if n % every == 0 {
                    d.display(g);
                    while d.melting() {
                        d.melt_tick(1);
                    }
                    let pal = render::video::palette_rgb(&g.wad, d.palette, 0);
                    let rgb = render::video::to_rgb(&d.scr, &pal);
                    let _ = std::fs::create_dir_all(dir);
                    let _ = render::video::write_png(&format!("{}/t{:06}.png", dir, n), 320, 200, &rgb);
                }
            }
        }
    }));
    if r.is_err() {
        g.g_finish_recording();
        return 1;
    }
    if std::env::var_os("HORDE_DEBUG").is_some() {
        eprintln!("[state] {}", g.state_hash());
    }
    if let Some(m) = &g.quit_message {
        println!("{}", m);
    }
    g.g_finish_recording();
    g.exit_code.unwrap_or(0)
}
