#![allow(dead_code, non_snake_case, clippy::all)]
mod data;
mod fixed;
mod frontend;
mod game;
mod info;
mod input;
mod level;
mod play;
mod render;
mod sound;
mod textures;
mod ui;
mod video;
mod wad;
mod wipe;

pub fn fatal(msg: &str) -> ! {
    eprintln!("{}", msg);
    std::process::exit(1)
}

fn expand_response(args: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let file = if let Some(f) = a.strip_prefix('@') {
            Some(f.to_string())
        } else if a.eq_ignore_ascii_case("-response") && i + 1 < args.len() {
            i += 1;
            Some(args[i].clone())
        } else {
            None
        };
        match file {
            Some(f) => {
                let text = std::fs::read_to_string(&f).unwrap_or_else(|_| fatal(&format!("No such response file: {}", f)));
                let mut word = String::new();
                let mut inq = false;
                let mut has = false;
                for ch in text.chars() {
                    if ch == '"' {
                        inq = !inq;
                        has = true;
                    } else if ch.is_whitespace() && !inq {
                        if has {
                            out.push(std::mem::take(&mut word));
                            has = false;
                        }
                    } else {
                        word.push(ch);
                        has = true;
                    }
                }
                if inq {
                    fatal("unclosed quote in response file");
                }
                if has {
                    out.push(word);
                }
            }
            None => out.push(a.clone()),
        }
        i += 1;
    }
    if out.len() >= 100 {
        fatal("too many command line arguments");
    }
    out
}

struct Args(Vec<String>);
impl Args {
    fn pos(&self, name: &str) -> Option<usize> {
        self.0.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    fn has(&self, name: &str) -> bool {
        self.pos(name).is_some()
    }
    fn val(&self, name: &str) -> Option<String> {
        self.pos(name).and_then(|i| self.0.get(i + 1).cloned())
    }
}

fn first_digit(s: &str) -> i32 {
    s.bytes().next().map(|b| b as i32 - b'0' as i32).unwrap_or(0)
}

fn atoi(s: &str) -> i32 {
    let t = s.trim();
    let mut n: i64 = 0;
    let mut neg = false;
    for (i, c) in t.chars().enumerate() {
        if i == 0 && c == '-' {
            neg = true;
            continue;
        }
        match c.to_digit(10) {
            Some(d) => n = (n * 10 + d as i64).min(1 << 40),
            None => break,
        }
    }
    (if neg { -n } else { n }) as i32
}

fn main() {
    let raw: Vec<String> = std::env::args().collect();
    if let Some(i) = raw.iter().position(|a| a == "-soundtest") {
        if i + 2 < raw.len() {
            sound::soundtest(&raw[i + 1], &raw[i + 2]);
            return;
        }
    }
    if let Some(i) = raw.iter().position(|a| a == "-rendertest") {
        if i + 3 < raw.len() {
            render::debug_render(&raw[i + 1], &raw[i + 2], &raw[i + 3]);
            return;
        }
    }
    if let Some(i) = raw.iter().position(|a| a == "-uitest") {
        if i + 2 < raw.len() {
            ui::uitest::run(&raw[i + 1], &raw[i + 2]);
            return;
        }
    }
    let a = Args(expand_response(raw));
    let iwad = match a.val("-iwad") {
        Some(p) => p,
        None => {
            let names = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "freedoom2.wad", "freedoom1.wad"];
            let mut dirs = vec![".".to_string()];
            if let Ok(d) = std::env::var("DOOMWADDIR") {
                dirs.push(d);
            }
            if let Ok(d) = std::env::var("DOOMWADPATH") {
                dirs.extend(d.split(':').map(|s| s.to_string()));
            }
            dirs.push("/usr/share/games/doom".into());
            let mut found = None;
            'o: for d in &dirs {
                for n in names {
                    let p = format!("{}/{}", d, n);
                    if std::path::Path::new(&p).exists() {
                        found = Some(p);
                        break 'o;
                    }
                }
            }
            found.unwrap_or_else(|| fatal("Game mode indeterminate.  No IWAD file was found."))
        }
    };
    let mut wad = wad::Wad::default();
    if let Err(e) = wad.add_file(&iwad) {
        fatal(&e);
    }
    if let Some(i) = a.pos("-file") {
        for f in a.0[i + 1..].iter().take_while(|s| !s.starts_with('-')) {
            if let Err(e) = wad.add_file(f) {
                fatal(&e);
            }
        }
    }
    let mut o = game::Opts::default();
    o.nodraw = a.has("-nodraw");
    o.statehash = a.val("-statehash");
    o.statedump = a.val("-statedump").map(|s| atoi(&s));
    o.maxtics = a.val("-maxtics").map(|s| atoi(&s));
    if let Some(i) = a.pos("-framedump") {
        if i + 2 < a.0.len() {
            o.framedump = Some((atoi(&a.0[i + 1]), a.0[i + 2].clone()));
        }
    }
    o.videoout = a.val("-videoout");
    o.audioout = a.val("-audioout");
    o.screenblocks = a.val("-screenblocks").map(|s| atoi(&s).clamp(3, 11));
    o.detail = a.val("-detail").map(|s| atoi(&s).clamp(0, 1));
    let demo = a.val("-playdemo").or_else(|| a.val("-timedemo"));
    o.timedemo = a.val("-playdemo").is_none() && a.val("-timedemo").is_some();
    if let Some(d) = demo {
        // a file (with .lmp added) becomes an extra lump; otherwise it names a lump
        let fname = if d.to_lowercase().ends_with(".lmp") { d.clone() } else { format!("{}.lmp", d) };
        let lump = if std::path::Path::new(&fname).exists() {
            if let Err(e) = wad.add_file(&fname) {
                fatal(&e);
            }
            std::path::Path::new(&fname).file_stem().unwrap().to_string_lossy().to_uppercase()
        } else {
            d.to_uppercase()
        };
        o.playdemo = Some(lump);
    }
    o.record = a.val("-record");
    o.maxdemo = a.val("-maxdemo").map(|s| atoi(&s).max(0) as usize);
    if let Some(s) = a.val("-seed") {
        if s.is_empty() || s.len() > 9 || !s.bytes().all(|b| b.is_ascii_digit()) {
            fatal("bad seed");
        }
        o.seed = Some(s.parse().unwrap());
    } else if a.has("-seed") {
        fatal("bad seed");
    }
    o.skill = a.val("-skill").map(|s| first_digit(&s) - 1);
    o.episode = a.val("-episode").map(|s| first_digit(&s));
    if let Some(i) = a.pos("-warp") {
        if let Some(w1) = a.0.get(i + 1) {
            let commercial = wad.check_num("MAP01").is_some();
            if commercial {
                o.warp = Some((1, atoi(w1)));
            } else {
                let m = a.0.get(i + 2).filter(|s| !s.starts_with('-')).map(|s| first_digit(s)).unwrap_or(1);
                o.warp = Some((first_digit(w1), m));
            }
        }
    }
    o.nomonsters = a.has("-nomonsters");
    o.respawn = a.has("-respawn");
    o.fast = a.has("-fast");
    if a.has("-deathmatch") {
        o.deathmatch = 1;
    }
    if a.has("-altdeath") {
        o.deathmatch = 2;
    }
    if let Some(t) = a.val("-timer") {
        o.timer = atoi(&t);
    }
    if a.has("-avg") {
        o.timer = 20;
    }
    if let Some(i) = a.pos("-turbo") {
        let v = a.0.get(i + 1).map(|s| atoi(s)).unwrap_or(200);
        o.turbo = Some(v.clamp(10, 400));
    }
    o.solo_net = a.has("-solo-net");
    o.headless = o.nodraw || o.videoout.is_some() || o.framedump.is_some();
    let mut g = game::Game::new(wad, &iwad, o, a.has("-nodeh"));
    let cfg = a.val("-config").unwrap_or_else(|| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let dir = format!("{}/.doom-rs", home);
        let _ = std::fs::create_dir_all(&dir);
        format!("{}/default.cfg", dir)
    });
    let test_mode = g.opts.headless || g.opts.statehash.is_some();
    if !test_mode {
        g.load_config(&cfg);
    }
    g.start();
    if g.opts.headless {
        frontend::run_headless(&mut g);
    } else {
        frontend::run_window(&mut g);
    }
    g.shutdown();
    if !test_mode {
        g.save_config(&cfg);
        // ENDOOM as plain text (chapter 01 §7.1)
        if let Some(n) = g.wad.check_num("ENDOOM") {
            let d = g.wad.lump(n);
            for row in d.chunks(160).take(25) {
                let line: String = row.chunks(2).map(|c| if (32..127).contains(&c[0]) { c[0] as char } else { ' ' }).collect();
                println!("{}", line.trim_end());
            }
        }
    }
}
