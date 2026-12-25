//! The program: command line, checking without a window (chapter 14), and starting the window.
use doom::app::App;
use doom::ui::settings::Settings;
use doom::game::flow::{Setup, VERSIONS};
use doom::game::wad::{fatal, Fatal, Wad};
use doom::game::{Game, Phase};
use std::io::Write;
use std::path::{Path, PathBuf};

#[cfg(feature = "window")]
mod window;

pub struct Args {
    pub v: Vec<String>,
}

impl Args {
    /// Reads the words; `@file` and `-response file` stand for the words in a file (chapter 01 §1.2).
    fn read() -> Args {
        let mut v = vec![];
        let mut it = std::env::args().skip(1);
        while let Some(a) = it.next() {
            let file = if let Some(f) = a.strip_prefix('@') {
                f.to_string()
            } else if a.eq_ignore_ascii_case("-response") {
                it.next().unwrap_or_default()
            } else {
                v.push(a);
                continue;
            };
            let t = std::fs::read(&file).unwrap_or_else(|_| fatal(&format!("No such response file: {file}")));
            let t = String::from_utf8_lossy(&t).into_owned();
            let mut c = t.chars().peekable();
            while let Some(&x) = c.peek() {
                if x.is_whitespace() {
                    c.next();
                    continue;
                }
                let mut w = String::new();
                if x == '"' {
                    c.next();
                    loop {
                        match c.next() {
                            Some('"') => break,
                            Some(x) if x != '\n' => w.push(x),
                            _ => fatal("Quotes unclosed in response file"),
                        }
                    }
                } else {
                    while let Some(x) = c.next_if(|x| !x.is_whitespace()) {
                        w.push(x);
                    }
                }
                v.push(w);
            }
        }
        if v.len() >= 100 {
            fatal("Too many arguments");
        }
        Args { v }
    }
    pub fn pos(&self, name: &str) -> Option<usize> {
        self.v.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.pos(name).is_some()
    }
    pub fn val(&self, name: &str) -> Option<&str> {
        self.word(name, 1)
    }
    fn word(&self, name: &str, n: usize) -> Option<&str> {
        self.v.get(self.pos(name)? + n).map(|s| s.as_str())
    }
    pub fn num(&self, name: &str) -> Option<i32> {
        self.val(name).map(number)
    }
}

fn number(s: &str) -> i32 {
    let (neg, d) = s.strip_prefix('-').map_or((false, s), |d| (true, d));
    let n = d.bytes().take_while(u8::is_ascii_digit).fold(0i64, |a, c| (a * 10 + (c - b'0') as i64).min(1 << 31));
    (if neg { -n } else { n }) as i32
}

const NAMES: [&str; 11] = [
    "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad",
    "freedm.wad",
];

fn find_iwad(a: &Args) -> PathBuf {
    let mut dirs = vec![PathBuf::from(".")];
    if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
        dirs.push(d);
    }
    if let Some(d) = std::env::var_os("DOOMWADDIR") {
        dirs.push(d.into());
    }
    if let Some(d) = std::env::var_os("DOOMWADPATH") {
        dirs.extend(std::env::split_paths(&d));
    }
    if let Some(h) = std::env::var_os("HOME") {
        dirs.push(Path::new(&h).join(".local/share/games/doom"));
    }
    dirs.extend(["/usr/local/share/games/doom", "/usr/share/games/doom", "/usr/share/doom"].map(PathBuf::from));
    if let Some(f) = a.val("-iwad") {
        if Path::new(f).is_file() {
            return f.into();
        }
        for d in &dirs {
            if d.join(f).is_file() {
                return d.join(f);
            }
        }
        fatal(&format!("IWAD file '{f}' not found!"));
    }
    for d in &dirs {
        for n in NAMES {
            if d.join(n).is_file() {
                return d.join(n);
            }
        }
    }
    fatal("Game mode indeterminate. No IWAD file was found. Try specifying one with the '-iwad' command line parameter.")
}

fn read_file(p: &Path) -> Vec<u8> {
    std::fs::read(p).unwrap_or_else(|e| fatal(&format!("couldn't open {}: {e}", p.display())))
}

/// Reads the files and starts whatever the command line asks for (chapter 01 §1.1).
fn start(a: &Args) -> Game {
    let iwad = find_iwad(a);
    let mut wad = Wad::default();
    // the name decides how a file is read, and a game file may have any name
    let name = iwad.file_name().unwrap().to_string_lossy().into_owned();
    let data = read_file(&iwad);
    let as_wad = if name.to_ascii_lowercase().ends_with("wad") { name } else { format!("{name}.wad") };
    if let Err(e) = wad.add(&as_wad, data) {
        fatal(&e);
    }
    let mut files = vec![];
    if let Some(p) = a.pos("-file") {
        for f in a.v[p + 1..].iter().take_while(|f| !f.starts_with('-')) {
            files.push((f.clone(), read_file(Path::new(f))));
        }
    }
    // the recording: a file, or a lump of this name
    let demo = a.val("-playdemo").map(|n| (n, false)).or(a.val("-timedemo").map(|n| (n, true)));
    let mut lump = String::new();
    if let Some((n, _)) = demo {
        let with = if n.to_ascii_lowercase().ends_with(".lmp") { n.to_string() } else { format!("{n}.lmp") };
        let path = [with.as_str(), n].into_iter().find(|p| Path::new(p).is_file());
        match path {
            Some(p) => {
                lump = "DEMOFILE".into();
                files.push(("DEMOFILE.lmp".into(), read_file(Path::new(p))));
            }
            None => lump = n.to_string(),
        }
    }
    let mut s = Setup {
        gameversion: a.val("-gameversion").map(String::from),
        pack: a.val("-pack").map(String::from),
        nodeh: a.has("-nodeh"),
        deathmatch: if a.has("-altdeath") { 2 } else { a.has("-deathmatch") as i32 },
        timelimit: if a.has("-avg") { 20 } else { a.num("-timer").unwrap_or(0) },
        ..Default::default()
    };
    s.opt.nomonsters = a.has("-nomonsters");
    s.opt.respawn = a.has("-respawn");
    s.opt.fast = a.has("-fast");
    s.opt.solonet = a.has("-solo-net") || a.has("-netdemo");
    s.opt.nodraw = a.has("-nodraw");
    s.opt.shorttics = a.has("-shorttics");
    let mut g = Game::new(wad, files, &s);
    g.save.dir = a.val("-savedir").map_or_else(data_dir, PathBuf::from);
    if let Some((_, timed)) = demo {
        g.demo.name = lump;
        g.demo.single = true;
        g.demo.timed = timed;
        g.pending = doom::game::Pending::PlayDemo;
        return g;
    }
    if let Some(n) = a.num("-loadgame") {
        g.save.load_slot = n;
        g.pending = doom::game::Pending::LoadGame;
    } else {
        let digit = |s: &str| s.bytes().next().unwrap_or(b'0') as i32 - b'0' as i32;
        let (mut skill, mut ep, mut map, mut auto) = (2, 1, 1, g.netgame || g.deathmatch != 0);
        if let Some(v) = a.val("-skill") {
            skill = digit(v) - 1;
            auto = true;
        }
        if let Some(v) = a.val("-episode") {
            ep = digit(v);
            map = 1;
            auto = true;
        }
        if let Some(v) = a.val("-warp") {
            auto = true;
            if g.doom2() {
                map = number(v);
            } else {
                ep = digit(v);
                map = a.word("-warp", 2).filter(|w| !w.starts_with('-')).map_or(1, digit);
            }
        }
        if auto || a.has("-record") {
            g.init_new(skill, ep, map);
        } else {
            g.start_title();
        }
    }
    if a.val("-record").is_some() {
        g.start_recording(a.num("-maxdemo").map_or(131072, |n| n.max(0) as usize * 1024));
    }
    g
}

pub fn data_dir() -> PathBuf {
    match std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or(std::env::var_os("HOME").map(|h| Path::new(&h).join(".local/share"))) {
        Some(d) => d.join("doom-rs-paint"),
        None => ".".into(),
    }
}

/// Writes a recording that is being made.
pub fn finish_recording(g: &mut Game, name: &str) {
    if !g.demo.recording {
        return;
    }
    g.demo.recording = false;
    g.demo.buf.push(0x80);
    let f = format!("{name}.lmp");
    match std::fs::write(&f, &g.demo.buf) {
        Ok(_) => eprintln!("Demo {f} recorded"),
        Err(e) => eprintln!("Cannot write {f}: {e}"),
    }
}

pub fn create(f: &str) -> std::io::BufWriter<std::fs::File> {
    let w = std::fs::File::create(f).unwrap_or_else(|e| fatal(&format!("Cannot write {f}: {e}")));
    std::io::BufWriter::with_capacity(1 << 18, w)
}

/// The picture as a file: numbers of colors, then the palette (chapter 14 §5).
fn dump_picture(f: &str, p: &doom::app::Picture) {
    let mut w = create(f);
    let _ = w.write_all(&p.px).and_then(|_| w.write_all(&p.pal)).and_then(|_| w.flush());
}

/// Plays without a window, and writes what the options for checking ask for.
fn headless(a: &Args, app: &mut App) {
    let mut hash = a.val("-statehash").map(|f| (create(f), f.to_string()));
    let mut video = a.val("-videoout").map(create);
    let mut audio = a.val("-audioout").map(|f| (f.to_string(), doom::audio::Mixer::new(app.g.wad.clone(), 11025, false), Vec::<i16>::new()));
    let shot = a.num("-framedump").zip(a.word("-framedump", 2).map(String::from));
    let dump = a.num("-statedump");
    let max = a.num("-maxtics").unwrap_or(i32::MAX);
    let draws = !app.g.opt.nodraw;
    let mut n = 0;
    let begin = std::time::Instant::now();
    while n < max {
        if !(if draws { app.tic() } else { app.g.tic() }) {
            break;
        }
        n += 1;
        let tic = app.g.gametic - 1;
        if app.g.phase == Phase::Level {
            if let Some((w, f)) = &mut hash {
                let (line, json) = app.g.state_line(dump == Some(tic));
                let _ = writeln!(w, "{line}");
                if let Some(j) = json {
                    let _ = std::fs::write(format!("{f}.{tic}.json"), j);
                }
            }
        }
        // the very first tic is never shown
        if draws && n > 1 {
            app.g.update_sounds(1);
            app.draw();
            app.melt = None;
            if app.g.phase == Phase::Level {
                if let Some((t, f)) = &shot {
                    if *t == tic {
                        dump_picture(f, &app.out);
                    }
                }
                if let Some(w) = &mut video {
                    let rgb: Vec<u8> = app.out.px.iter().flat_map(|&c| app.out.pal[c as usize * 3..c as usize * 3 + 3].iter().copied()).collect();
                    let _ = w.write_all(&rgb);
                }
                if let Some((_, m, d)) = &mut audio {
                    m.set(&app.g.snd.chan);
                    let n = d.len();
                    d.resize(n + 630, 0);
                    m.mix(&mut d[n..], false);
                }
            }
        }
        if app.g.quit {
            break;
        }
    }
    if app.g.demo.timed {
        println!("timed {} gametics in {} realtics", app.g.gametic, begin.elapsed().as_millis() * 35 / 1000);
    }
    if let Some((f, _, d)) = &audio {
        if let Err(e) = std::fs::write(f, doom::audio::wav(d)) {
            fatal(&format!("Cannot write {f}: {e}"));
        }
    }
    if let Some((w, _)) = &mut hash {
        let _ = w.flush();
    }
    if let Some(w) = &mut video {
        let _ = w.flush();
    }
}

/// The settings: from the file, or only the defaults when the program runs for a check.
fn settings(a: &Args, g: &Game, defaults: bool) -> Settings {
    let mut s = Settings::new((0..10).map(|i| g.text(&format!("chat macro {i}"))).collect());
    if !defaults {
        let (f, e) = setting_files(a);
        s.read(&e);
        s.read(&f);
    }
    if let Some(n) = a.num("-screenblocks") {
        s.set("screenblocks", n.clamp(3, 11));
    }
    if let Some(n) = a.num("-detail") {
        s.set("detaillevel", (n != 0) as i32);
    }
    s
}

fn setting_files(a: &Args) -> (PathBuf, PathBuf) {
    let dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or(std::env::var_os("HOME").map(|h| Path::new(&h).join(".config")))
        .map_or(".".into(), |d| d.join("doom-rs-paint"));
    (a.val("-config").map_or(dir.join("default.cfg"), PathBuf::from), a.val("-extraconfig").map_or(dir.join("extra.cfg"), PathBuf::from))
}

fn main() {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |i| {
        if !i.payload().is::<Fatal>() {
            hook(i);
        }
    }));
    let _ = VERSIONS;
    let mut game: Option<App> = None;
    let mut record = None;
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let a = Args::read();
        record = a.val("-record").map(String::from);
        let g = start(&a);
        let check = ["-statehash", "-statedump", "-framedump", "-videoout", "-audioout", "-nodraw", "-maxtics"].iter().any(|o| a.has(o)) && !a.has("-record");
        let set = settings(&a, &g, check);
        let view = a.num("-view").unwrap_or(1).clamp(0, 3) as u8;
        let app = game.insert(App::new(g, set, view));
        app.input.turbo = if a.has("-turbo") { a.num("-turbo").unwrap_or(if a.word("-turbo", 1).is_some() { 0 } else { 200 }).clamp(10, 400) } else { 100 };
        app.devparm = a.has("-devparm");
        #[cfg(feature = "window")]
        if !check {
            window::run(&a, app);
            let (f, e) = setting_files(&a);
            app.set.write(&f, |n| !Settings::extra(n));
            app.set.write(&e, Settings::extra);
            return;
        }
        headless(&a, app);
    }));
    if let (Some(g), Some(n)) = (&mut game, &record) {
        finish_recording(&mut g.g, n);
    }
    if let Err(e) = r {
        if let Some(Fatal(m)) = e.downcast_ref::<Fatal>() {
            eprintln!("\nError: {m}");
        }
        std::process::exit(1);
    }
}
