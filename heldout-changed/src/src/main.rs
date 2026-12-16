//! Doom engine after the specification; see REPORT.md
mod am;
mod data;
mod display;
mod enemy;
mod finale;
mod game;
mod hash;
mod hu;
mod input;
mod inter;
mod map;
mod menu;
mod mobj;
mod pspr;
mod render;
mod save;
mod sdl;
mod setup;
mod sound;
mod spec;
mod st;
mod user;
mod video;
mod wad;
mod wi;
#[cfg(test)]
mod checks;

use data::*;
use game::*;
use std::io::{BufWriter, Write};

pub fn fatal(msg: &str) -> ! {
    eprintln!("\nError: {msg}");
    RECORDING.with(|r| {
        if let Some((name, data)) = &*r.borrow() {
            let mut d = data.clone();
            d.push(0x80);
            let _ = std::fs::write(name, d);
        }
    });
    std::process::exit(1)
}
thread_local! {
    /// what is recorded so far, for a fatal error
    pub static RECORDING: std::cell::RefCell<Option<(String, Vec<u8>)>> = const { std::cell::RefCell::new(None) };
}

// ---------------------------------------------------------------- command line (01 §1.2)
struct Args(Vec<String>);
impl Args {
    fn new() -> Args {
        let mut a: Vec<String> = std::env::args().collect();
        let mut i = 1;
        while i < a.len() {
            let file = if let Some(f) = a[i].strip_prefix('@') {
                Some((f.to_string(), 1))
            } else if a[i].eq_ignore_ascii_case("-response") && i + 1 < a.len() {
                Some((a[i + 1].clone(), 2))
            } else {
                None
            };
            if let Some((f, n)) = file {
                let Ok(t) = std::fs::read(&f) else { fatal(&format!("No such response file: {f}")) };
                let words = Self::words(&String::from_utf8_lossy(&t));
                let k = words.len();
                a.splice(i..i + n, words);
                if a.len() > 100 {
                    fatal("Too many words on the command line");
                }
                i += k;
            } else {
                i += 1;
            }
        }
        Args(a)
    }
    fn words(t: &str) -> Vec<String> {
        let mut v = vec![];
        let mut c = t.chars().peekable();
        while let Some(&x) = c.peek() {
            if x.is_whitespace() {
                c.next();
            } else if x == '"' {
                c.next();
                let mut w = String::new();
                loop {
                    match c.next() {
                        Some('"') => break,
                        Some(x) => w.push(x),
                        None => fatal("Quotes unclosed in response file"),
                    }
                }
                v.push(w);
            } else {
                let mut w = String::new();
                while let Some(&x) = c.peek() {
                    if x.is_whitespace() {
                        break;
                    }
                    w.push(x);
                    c.next();
                }
                v.push(w);
            }
        }
        v
    }
    fn pos(&self, n: &str) -> Option<usize> {
        (1..self.0.len()).find(|&i| self.0[i].eq_ignore_ascii_case(n))
    }
    fn has(&self, n: &str) -> bool {
        self.pos(n).is_some()
    }
    /// the k-th word after option n
    fn word(&self, n: &str, k: usize) -> Option<&str> {
        self.pos(n).and_then(|i| self.0.get(i + k)).map(|s| s.as_str())
    }
    fn val(&self, n: &str) -> Option<&str> {
        self.word(n, 1)
    }
    fn int(&self, n: &str) -> Option<i32> {
        self.val(n).map(|s| atoi(s.as_bytes()))
    }
}
fn find_iwad(a: &Args) -> String {
    let mut dirs = vec![".".to_string()];
    if let Some(p) = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.to_string_lossy().to_string())) {
        dirs.push(p);
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d);
    }
    if let Ok(d) = std::env::var("DOOMWADPATH") {
        dirs.extend(d.split(':').map(|s| s.to_string()));
    }
    for d in ["/usr/local/share/games/doom", "/usr/share/games/doom", "/usr/local/share/doom", "/usr/share/doom"] {
        dirs.push(d.into());
    }
    if let Some(f) = a.val("-iwad") {
        if std::path::Path::new(f).is_file() {
            return f.to_string();
        }
        for d in &dirs {
            let p = format!("{d}/{f}");
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
        fatal(&format!("IWAD file '{f}' not found!"));
    }
    let names = [
        "doom2.wad",
        "plutonia.wad",
        "tnt.wad",
        "doom.wad",
        "doom1.wad",
        "doom2f.wad",
        "chex.wad",
        "hacx.wad",
        "freedoom2.wad",
        "freedoom1.wad",
        "freedm.wad",
    ];
    for d in &dirs {
        for n in names {
            let p = format!("{d}/{n}");
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
    }
    fatal("Game mode indeterminate. No IWAD file was found. Try specifying one with the '-iwad' command line parameter.")
}

/// chapter 16 §16.2: edition, game, "from Ultimate Doom on", number in recordings
fn identify(w: &wad::Wad, file: &str, a: &Args) -> (Edition, Mission, bool, u8) {
    let base = std::path::Path::new(file).file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    let at = |n: &str| w.lumps.iter().position(|l| l.name == wad::norm(n));
    let mut mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" | "hacx.wad" => Mission::Doom2,
        "plutonia.wad" => Mission::Plut,
        "tnt.wad" => Mission::Tnt,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" | "chex.wad" => Mission::Doom,
        _ => match (at("MAP01"), at("E1M1")) {
            (Some(m), Some(e)) if m < e => Mission::Doom2,
            (Some(_), None) => Mission::Doom2,
            (_, Some(_)) => Mission::Doom,
            _ => fatal("Unknown or invalid IWAD file."),
        },
    };
    if matches!(base.as_str(), "chex.wad" | "hacx.wad") {
        fatal("Chex Quest and Hacx are not supported: the patches they need are not part of the specification.");
    }
    let has = |n: &str| at(n).is_some_and(|i| i > 0);
    let mut ed = if mission == Mission::Doom {
        if has("E4M1") {
            Edition::Retail
        } else if has("E3M1") {
            Edition::Registered
        } else {
            Edition::Shareware
        }
    } else {
        if let Some(p) = a.val("-pack") {
            mission = match p.to_ascii_lowercase().as_str() {
                "doom2" => Mission::Doom2,
                "tnt" => Mission::Tnt,
                "plutonia" => Mission::Plut,
                _ => fatal(&format!("Unknown mission pack name: {p}")),
            };
        }
        Edition::Commercial
    };
    // order of the versions: 1.9 is 6, Ultimate 8
    const NAMES: [(&str, u8); 11] = [
        ("1.2", 0),
        ("1.5", 109),
        ("1.666", 106),
        ("1.7", 107),
        ("1.8", 108),
        ("1.9", 109),
        ("hacx", 109),
        ("ultimate", 109),
        ("final", 109),
        ("final2", 109),
        ("chex", 109),
    ];
    let v = if let Some(g) = a.val("-gameversion") {
        match NAMES.iter().position(|n| n.0 == g) {
            Some(v) => v,
            None => {
                NAMES.iter().for_each(|n| println!("\t{}", n.0));
                fatal(&format!("Unknown game version '{g}'"))
            }
        }
    } else if mission == Mission::Doom && ed == Edition::Retail {
        7
    } else if matches!(mission, Mission::Tnt | Mission::Plut) {
        8
    } else {
        let mut v = 5;
        for d in ["DEMO1", "DEMO2", "DEMO3"] {
            if let Some(i) = at(d).filter(|&i| i > 0) {
                let x = match w.data(i).first() {
                    Some(0..=4) => 0,
                    Some(106) => 2,
                    Some(107) => 3,
                    Some(108) => 4,
                    Some(109) => 5,
                    _ => continue,
                };
                v = x;
                break;
            }
        }
        v
    };
    if !matches!(v, 5 | 7) {
        eprintln!("Note: version {} is emulated only like the nearest of 1.9 and ultimate.", NAMES[v].0);
    }
    if v < 7 && ed == Edition::Retail {
        ed = Edition::Registered;
    }
    if v < 8 && matches!(mission, Mission::Tnt | Mission::Plut) {
        mission = Mission::Doom2;
    }
    (ed, mission, v >= 7, NAMES[v].1)
}

// ---------------------------------------------------------------- outputs of chapter 14
struct Outputs {
    hash: Option<BufWriter<std::fs::File>>,
    hashname: String,
    dump: Option<i32>,
    maxtics: Option<i32>,
    frame: Option<(i32, String)>,
    video: Option<BufWriter<std::fs::File>>,
    audio: Option<(String, Vec<u8>)>,
}
impl Outputs {
    fn new(a: &Args) -> Outputs {
        let open = |o: &str| {
            a.val(o).map(|f| BufWriter::with_capacity(1 << 20, std::fs::File::create(f).unwrap_or_else(|e| fatal(&format!("{f}: {e}")))))
        };
        Outputs {
            hash: open("-statehash"),
            hashname: a.val("-statehash").unwrap_or("state").to_string(),
            dump: a.int("-statedump"),
            maxtics: a.int("-maxtics"),
            frame: a.int("-framedump").and_then(|t| a.word("-framedump", 2).map(|f| (t, f.to_string()))),
            video: open("-videoout"),
            audio: a.val("-audioout").map(|f| (f.to_string(), vec![])),
        }
    }
    fn any(&self) -> bool {
        self.hash.is_some()
            || self.dump.is_some()
            || self.maxtics.is_some()
            || self.frame.is_some()
            || self.video.is_some()
            || self.audio.is_some()
    }
    fn ok(r: std::io::Result<()>) {
        if let Err(e) = r {
            fatal(&format!("can't write: {e}"));
        }
    }
    fn after_tic(&mut self, g: &Game, clock: i32) {
        if g.phase != Phase::Level {
            return;
        }
        if let Some(h) = &mut self.hash {
            Self::ok(h.write_all(g.state_line(clock).as_bytes()));
        }
        if self.dump == Some(clock) {
            Self::ok(std::fs::write(format!("{}.{clock}.json", self.hashname), g.state_dump(clock)));
        }
    }
    fn after_picture(&mut self, g: &mut Game, clock: i32) {
        let pcm = if self.audio.is_some() { g.snd.mix(315) } else { vec![] };
        if g.phase != Phase::Level {
            return;
        }
        if let Some((_, b)) = &mut self.audio {
            b.extend(pcm.iter().flat_map(|s| s.to_le_bytes()));
        }
        if let Some(v) = &mut self.video {
            Self::ok(v.write_all(&g.v.rgb(0)));
        }
        if let Some((t, f)) = &self.frame {
            if *t == clock {
                let mut b = g.v.scr.clone();
                b.extend(g.v.palette(0));
                Self::ok(std::fs::write(f, b));
            }
        }
    }
    fn finish(&mut self) {
        if let Some(h) = &mut self.hash {
            Self::ok(h.flush());
        }
        if let Some(h) = &mut self.video {
            Self::ok(h.flush());
        }
        if let Some((f, b)) = &self.audio {
            let n = b.len() as u32;
            let mut w = b"RIFF".to_vec();
            w.extend((n + 36).to_le_bytes());
            w.extend(b"WAVEfmt ");
            w.extend(16u32.to_le_bytes());
            w.extend([1, 0, 2, 0]);
            w.extend(11025u32.to_le_bytes());
            w.extend((11025u32 * 4).to_le_bytes());
            w.extend([4, 0, 16, 0]);
            w.extend(b"data");
            w.extend(n.to_le_bytes());
            w.extend(b);
            Self::ok(std::fs::write(f, w));
        }
    }
}

fn main() {
    let a = Args::new();
    let file = find_iwad(&a);
    let mut w = wad::Wad::default();
    if !w.add(&file) {
        fatal("IWAD can't be read");
    }
    let (edition, mission, ultimate, demover) = identify(&w, &file, &a);
    let mut d = Data::new();
    if !a.has("-nodeh") && w.check("FREEDOOM").is_some() {
        if let Some(l) = w.check("DEHACKED") {
            let t = w.data(l).to_vec();
            d.dehacked(&t, a.has("-nocheats"));
        }
    }
    let freedoom = w.check("FREEDOOM").is_some();
    let mut has_pwad = false;
    if let Some(i) = a.pos("-file") {
        for f in a.0[i + 1..].iter().take_while(|f| !f.starts_with('-')) {
            has_pwad = true;
            w.add(f);
        }
    }
    if has_pwad && !freedoom {
        if edition == Edition::Shareware {
            fatal("You cannot -file with the shareware version. Register!");
        }
        if edition == Edition::Registered {
            let mut n: Vec<String> = (1..=9).map(|m| format!("E2M{m}")).collect();
            n.extend([1, 3, 4, 5, 6, 7, 8, 9].map(|m| format!("E3M{m}")));
            n.extend(["DPHOOF", "BFGGA0", "HEADA1", "CYBRA1", "SPIDA1D1"].map(String::from));
            if n.iter().any(|n| w.check(n).is_none()) {
                fatal("This is not the registered version.");
            }
        }
    }
    // recording to play
    let timedemo = a.val("-timedemo").is_some() && a.val("-playdemo").is_none();
    let playdemo = a.val("-playdemo").or(a.val("-timedemo")).map(|n| {
        let f = if n.to_ascii_lowercase().ends_with(".lmp") { n.to_string() } else { format!("{n}.lmp") };
        if std::path::Path::new(&f).is_file() && w.add(&f) {
            let b = std::path::Path::new(&f).file_name().unwrap().to_string_lossy().to_string();
            b.split('.').next().unwrap().to_string()
        } else {
            n.to_string()
        }
    });
    let mut out = Outputs::new(&a);
    let nodraw = a.has("-nodraw");
    let check = nodraw || out.any() || timedemo;
    let turbo = match a.pos("-turbo") {
        Some(i) => a.0.get(i + 1).map_or(200, |v| atoi(v.as_bytes())).clamp(10, 400),
        None => 100,
    };
    let opt = Options {
        nomonsters: a.has("-nomonsters"),
        respawn: a.has("-respawn"),
        fast: a.has("-fast"),
        solonet: a.has("-solo-net"),
        nodraw,
        devparm: a.has("-devparm"),
        timelimit: if a.has("-avg") { 20 } else { a.int("-timer").unwrap_or(0) },
        turbo,
        savedir: a.val("-savedir").unwrap_or("").to_string(),
        record: a.val("-record").map(|s| s.to_string()),
        maxdemo: a.int("-maxdemo").map_or(0x20000, |n| n.max(0) as usize * 1024),
        singledemo: playdemo.is_some(),
        playdemo,
        has_pwad,
        demover,
    };
    let blocks = a.int("-screenblocks").unwrap_or(9).clamp(3, 11);
    let detail = a.int("-detail").map_or(0, |d| (d != 0) as i32);
    let playpal = w.get("PLAYPAL").to_vec();
    let window = if check {
        None
    } else {
        match sdl::Sdl::open("doom-rs") {
            Ok(s) => Some(s),
            Err(e) => fatal(&format!("{e}. Use -nodraw or an output option to run without a window.")),
        }
    };
    let snd = sound::Sound::new(8, window.is_some() || out.audio.is_some());
    let mut g = Game::new(w, d, opt, (edition, mission, ultimate), video::Video::new(playpal), snd, menu::Menu::new(blocks, detail));
    g.init_pictures();
    if !nodraw {
        g.r = render::Render::init(&g);
    }
    begin(&mut g, &a);
    match window {
        Some(s) => play(&mut g, &s),
        None => {
            let t0 = std::time::Instant::now();
            run_check(&mut g, &mut out);
            if timedemo {
                println!("timed {} gametics in {} realtics", g.gametic, t0.elapsed().as_millis() * 35 / 1000);
            }
        }
    }
    g.finish_recording();
}

/// 01 §1.1 step 5
fn begin(g: &mut Game, a: &Args) {
    g.respawnparm = g.opt.respawn;
    g.fastparm = g.opt.fast;
    g.nomonsters = g.opt.nomonsters;
    if a.has("-deathmatch") {
        g.deathmatch = 1;
    }
    if a.has("-altdeath") {
        g.deathmatch = 2;
    }
    g.netgame = g.opt.solonet;
    let digit = |s: &str| s.as_bytes().first().map_or(0, |&c| c as i32 - 48);
    let (mut skill, mut e, mut m, mut start) = (2, 1, 1, false);
    if let Some(s) = a.val("-skill") {
        skill = digit(s) - 1;
        start = true;
    }
    if let Some(s) = a.val("-episode") {
        e = digit(s);
        m = 1;
        start = true;
    }
    if let Some(s) = a.val("-warp") {
        if g.doom2() {
            m = atoi(s.as_bytes());
        } else {
            e = digit(s);
            m = a.word("-warp", 2).map_or(1, digit);
        }
        start = true;
    }
    if g.opt.record.is_some() || g.netgame {
        start = true;
    }
    if let Some(d) = g.opt.playdemo.clone() {
        g.action = Action::PlayDemo(d);
    } else if let Some(n) = a.int("-loadgame") {
        g.action = Action::LoadGame(g.save_name(n));
    } else if start {
        g.init_new(skill, e, m);
    } else {
        g.start_title();
    }
    if g.opt.record.is_some() {
        g.begin_recording();
    }
}

/// Runs without a clock: one tic, then one picture. The first tic is never shown.
fn run_check(g: &mut Game, out: &mut Outputs) {
    let mut n = 0;
    while !g.quit && out.maxtics.is_none_or(|m| n < m) {
        let clock = g.gametic;
        let c = g.build_cmd();
        g.localcmds.push_back(c);
        g.menu.tick();
        g.ticker();
        if g.quit {
            break;
        }
        out.after_tic(g, clock);
        if n > 0 && !g.opt.nodraw {
            g.update_sounds();
            g.display();
            g.disp.melt = None;
            out.after_picture(g, clock);
        }
        n += 1;
    }
    out.finish();
}

/// 01 §3.5
fn play(g: &mut Game, s: &sdl::Sdl) {
    let t0 = std::time::Instant::now();
    let now = || (t0.elapsed().as_millis() * 35 / 1000) as i64;
    let mut last = now();
    let mut first = true;
    let mut music_note = false;
    if !music_note {
        eprintln!("Note: this engine plays sound effects but no music.");
        music_note = true;
    }
    let _ = music_note;
    while !g.quit {
        // new time steps
        while let Some(e) = s.poll() {
            match e {
                sdl::Event::Key(k, d) => g.input.post(k, d),
                sdl::Event::Quit => g.menu_quit(),
            }
        }
        if let Some(q) = &mut g.menu.quitting {
            if *q <= 0 {
                return;
            }
        }
        let t = now();
        if t == last {
            std::thread::sleep(std::time::Duration::from_millis(2));
            sound_out(g, s);
            continue;
        }
        while last < t {
            last += 1;
            g.handle_events();
            g.menu.tick();
            if let Some(q) = &mut g.menu.quitting {
                *q -= 1;
            }
            if g.localcmds.len() < 3 {
                let c = g.build_cmd();
                g.localcmds.push_back(c);
            }
        }
        while !g.localcmds.is_empty() && !g.quit {
            g.ticker();
        }
        if std::mem::take(&mut first) {
            continue;
        }
        g.update_sounds();
        g.display();
        if let Some((old, mut y)) = g.disp.melt.take() {
            let new = g.v.scr.clone();
            let pal = g.v.palette(g.v.gamma);
            let mut mt = now();
            loop {
                let n = (now() - mt).max(1);
                mt = now();
                let mut moved = false;
                for _ in 0..n {
                    moved |= Game::melt_step(&mut y);
                }
                s.show(&Game::melt_picture(&old, &new, &y), &pal);
                if !moved {
                    break;
                }
                while now() == mt {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    sound_out(g, s);
                }
            }
            last = last.max(now() - 3);
        }
        s.show(&g.v.scr, &g.v.palette(g.v.gamma));
        sound_out(g, s);
    }
}
fn sound_out(g: &mut Game, s: &sdl::Sdl) {
    match s.waiting() {
        // about a tenth of a second ahead
        Some(n) if n < 1000 => {
            let b = g.snd.mix(1260 - n);
            s.play(&b);
        }
        Some(_) => {}
        None => {
            g.snd.mix(22);
        }
    }
}
