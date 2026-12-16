//! Command line, IWAD identification and the main loop (spec ch01 §3-§4, ch14, ch16 §16.2).
use crate::game::*;
use crate::gfx::Gfx;
use crate::output::Output;
use crate::tables::*;
use crate::wad::Wad;

const PARS: [[i32; 10]; 5] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
    [0; 10],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150,
    150, 300, 330, 420, 300, 180, 120, 30,
];

pub struct Args(Vec<String>);

impl Args {
    /// index of the option, if present
    pub fn find(&self, opt: &str) -> Option<usize> {
        (1..self.0.len()).find(|&i| self.0[i].eq_ignore_ascii_case(opt))
    }
    pub fn find_all(&self, opt: &str) -> Vec<usize> {
        (1..self.0.len()).filter(|&i| self.0[i].eq_ignore_ascii_case(opt)).collect()
    }
    pub fn has(&self, opt: &str) -> bool {
        self.find(opt).is_some()
    }
    /// n-th argument after the option
    pub fn arg_n(&self, opt: &str, n: usize) -> Option<&str> {
        self.find(opt).and_then(|i| self.0.get(i + n)).map(|s| s.as_str())
    }
    pub fn arg(&self, opt: &str) -> Option<&str> {
        self.arg_n(opt, 1)
    }
    pub fn num(&self, opt: &str) -> Option<i32> {
        self.arg(opt).and_then(|s| s.trim().parse().ok())
    }
}

/// FindResponseFile
fn expand_response(args: Vec<String>) -> Result<Vec<String>, String> {
    let Some(i) = args.iter().skip(1).position(|a| a.starts_with('@')).map(|i| i + 1) else { return Ok(args) };
    let path = &args[i][1..];
    let data = std::fs::read(path).map_err(|e| format!("No such response file {path}: {e}"))?;
    let mut out = vec![args[0].clone()];
    out.extend(
        data.split(|b| !(0x21..=0x7A).contains(b))
            .filter(|t| !t.is_empty())
            .map(|t| String::from_utf8_lossy(t).into_owned()),
    );
    out.extend_from_slice(&args[i + 1..]);
    Ok(out)
}

fn find_iwad(a: &Args) -> Result<String, String> {
    if let Some(p) = a.arg("-iwad") {
        return Ok(p.to_string());
    }
    let dir = std::env::var("DOOMWADDIR").unwrap_or_else(|_| ".".into());
    [
        "doom2f.wad", "doom2.wad", "plutonia.wad", "tnt.wad", "doomu.wad", "doom.wad", "doom1.wad", "freedoom2.wad",
        "freedoom1.wad",
    ]
    .iter()
    .map(|n| format!("{dir}/{n}"))
    .find(|p| std::path::Path::new(p).is_file())
    .ok_or_else(|| "No IWAD found; use -iwad <file>".to_string())
}

/// (mission, mode, version) as ch16 §16.2 chooses them.
fn identify(wad: &Wad, path: &str, a: &Args) -> Result<(Mission, i32, i32), String> {
    let base = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let mut mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Mission::Doom2,
        "plutonia.wad" => Mission::Plut,
        "tnt.wad" => Mission::Tnt,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => Mission::Doom,
        "chex.wad" => Mission::Chex,
        "hacx.wad" => Mission::Hacx,
        _ => Mission::None,
    };
    if mission == Mission::None {
        mission = wad
            .lumps
            .iter()
            .find_map(|l| match &l.name {
                b"MAP01\0\0\0" => Some(Mission::Doom2),
                b"E1M1\0\0\0\0" => Some(Mission::Doom),
                _ => None,
            })
            .ok_or("Unknown or invalid IWAD file.")?;
    }
    let has = |n: &str| wad.check(n).unwrap_or(0) > 0;
    let mut mode = if matches!(mission, Mission::Doom | Mission::Chex) {
        if has("E4M1") {
            RETAIL
        } else if has("E3M1") {
            REGISTERED
        } else {
            SHAREWARE
        }
    } else {
        match a.arg("-pack") {
            Some("doom2") => mission = Mission::Doom2,
            Some("tnt") => mission = Mission::Tnt,
            Some("plutonia") => mission = Mission::Plut,
            _ => {}
        }
        COMMERCIAL
    };
    const NAMES: [&str; 11] =
        ["1.2", "1.5", "1.666", "1.7", "1.8", "1.9", "hacx", "ultimate", "final", "final2", "chex"];
    let version = if let Some(v) = a.arg("-gameversion") {
        NAMES
            .iter()
            .position(|n| *n == v)
            .ok_or_else(|| format!("Unknown game version '{v}'; valid: {}", NAMES.join(" ")))? as i32
    } else if mission == Mission::Chex {
        EXE_CHEX
    } else if mission == Mission::Hacx {
        EXE_HACX
    } else if mode == RETAIL {
        EXE_ULTIMATE
    } else if mode == COMMERCIAL && mission != Mission::Doom2 {
        EXE_FINAL
    } else {
        (1..=3)
            .find_map(|i| {
                let l = wad.check(&format!("DEMO{i}")).filter(|&l| l > 0)?;
                match wad.data(l).first()? {
                    0..=4 => Some(EXE_1_2),
                    106 => Some(EXE_1_666),
                    107 => Some(EXE_1_7),
                    108 => Some(EXE_1_8),
                    109 => Some(EXE_1_9),
                    _ => None,
                }
            })
            .unwrap_or(EXE_1_9)
    };
    if version < EXE_ULTIMATE && mode == RETAIL {
        mode = REGISTERED;
    }
    if version < EXE_FINAL && mode == COMMERCIAL && matches!(mission, Mission::Tnt | Mission::Plut) {
        mission = Mission::Doom2;
    }
    Ok((mission, mode, version))
}

fn new_game(a: &Args) -> Result<Box<Game>, String> {
    let path = find_iwad(a)?;
    let mut wad = Wad::default();
    wad.add_file(&path)?;
    let (mission, gamemode, gameversion) = identify(&wad, &path, a)?;
    let deh = wad.check("DEHACKED").map(|l| wad.data(l).to_vec());
    let mut modified = false;
    if let Some(i) = a.find("-file") {
        for f in a.0[i + 1..].iter().take_while(|s| !s.starts_with('-')) {
            wad.add_file(f)?;
            modified = true;
        }
    }
    let gfx = Gfx::load(&wad, modified);
    let mut opts = Opts {
        nodraw: a.has("-nodraw"),
        timer: a.num("-timer"),
        avg: a.has("-avg"),
        screenblocks: a.num("-screenblocks").unwrap_or(9).clamp(3, 11),
        detail: a.num("-detail").unwrap_or(0).clamp(0, 1),
        ..Opts::default()
    };
    if a.has("-turbo") {
        opts.turbo = a.num("-turbo").unwrap_or(200).clamp(10, 400);
    }
    let mut deathmatch = if a.has("-altdeath") { 2 } else { a.has("-deathmatch") as i32 };
    if gameversion <= EXE_1_2 && deathmatch == 2 {
        deathmatch = 1;
    }
    let mut g = Box::new(Game {
        wad,
        strings: Default::default(),
        opts,
        states: STATES.to_vec(),
        mobjinfo: MOBJINFO.to_vec(),
        pars: PARS,
        cpars: CPARS,
        gamemode,
        mission,
        gameversion,
        modifiedgame: modified,
        prnd: 0,
        rnd: 0,
        gameaction: Ga::Nothing,
        gamestate: Gs::DemoScreen,
        gameskill: 0,
        gameepisode: 1,
        gamemap: 1,
        respawnmonsters: false,
        respawnparm: a.has("-respawn"),
        fastparm: a.has("-fast"),
        nomonsters: a.has("-nomonsters"),
        paused: false,
        usergame: false,
        netgame: false,
        netdemo: false,
        deathmatch,
        viewactive: false,
        consoleplayer: 0,
        displayplayer: 0,
        gametic: 0,
        totalkills: 0,
        totalitems: 0,
        totalsecret: 0,
        secretexit: false,
        d_skill: 2,
        d_episode: 1,
        d_map: 1,
        wminfo: Default::default(),
        skytexture: 0,
        quit: false,
        advancedemo: false,
        demosequence: 0,
        pagetic: 0,
        pagename: "TITLEPIC",
        wipegamestate: Some(Gs::DemoScreen),
        demobuffer: Vec::new(),
        demo_p: 0,
        demoname: String::new(),
        demoplayback: false,
        demorecording: false,
        singledemo: false,
        savename: String::new(),
        savedescription: String::new(),
        savegameslot: 0,
        sendsave: false,
        sendpause: false,
        players: Default::default(),
        playeringame: [true, false, false, false],
        localcmd: Default::default(),
        input: Default::default(),
        lv: Default::default(),
        leveltime: 0,
        mo: Vec::new(),
        thinkers: Vec::new(),
        specs: Vec::new(),
        playerstarts: Default::default(),
        dmstarts: Vec::new(),
        bodyque: [NIL; 32],
        bodyqueslot: 0,
        itemque: [(MapThing::default(), 0); 128],
        iquehead: 0,
        iquetail: 0,
        onground: false,
        mv: Default::default(),
        sp: Default::default(),
        en: Default::default(),
        validcount: 1,
        gfx,
        vid: Default::default(),
        r: Default::default(),
        st: Default::default(),
        hu: Default::default(),
        am: Default::default(),
        menu: Default::default(),
        wi: Default::default(),
        fin: Default::default(),
        snd: Default::default(),
        disp: Default::default(),
        hash: Default::default(),
    });
    if let (Some(d), false) = (deh, a.has("-nodeh")) {
        crate::deh::apply(&mut g, &d);
    }
    g.init_switches_and_anims();
    let (b, d) = (g.opts.screenblocks, g.opts.detail);
    g.r.set_view_size(b, d);
    Ok(g)
}

/// A demo argument is a lump name or a file (with or without `.lmp`).
fn demo_lump(g: &mut Game, arg: &str) -> Result<String, String> {
    for p in [arg.to_string(), format!("{arg}.lmp")] {
        if std::path::Path::new(&p).is_file() && !p.to_ascii_lowercase().ends_with("wad") {
            g.wad.add_file(&p)?;
            let base = arg.rsplit('/').next().unwrap_or(arg);
            return Ok(base.split('.').next().unwrap_or(base).to_string());
        }
    }
    match g.wad.check(arg) {
        Some(_) => Ok(arg.to_string()),
        None => Err(format!("demo {arg} not found")),
    }
}

fn start(a: &Args) -> Result<i32, String> {
    let mut g = new_game(a)?;
    let bad = |p: &str, e: std::io::Error| format!("could not create {p}: {e}");
    if let Some(p) = a.arg("-statehash") {
        let f = std::fs::File::create(p).map_err(|e| bad(p, e))?;
        g.hash.file = Some(std::io::BufWriter::with_capacity(1 << 16, f));
        g.hash.path = p.to_string();
    }
    if let Some(t) = a.num("-statedump") {
        g.hash.dump_tic = Some(t);
        if g.hash.path.is_empty() {
            g.hash.path = "statedump".into();
        }
    }
    let maxtics = a.num("-maxtics").unwrap_or(i32::MAX);
    let demo = a.arg("-playdemo").or(a.arg("-timedemo")).map(|s| s.to_string());
    if a.has("-turbo") {
        let t = g.opts.turbo;
        g.input.set_turbo(t);
    }
    let headless = ["-nodraw", "-statehash", "-statedump", "-framedump", "-videoout", "-audioout"]
        .iter()
        .any(|o| a.has(o));
    let config = match a.arg("-config") {
        Some(c) => Some(c.to_string()),
        None => std::env::var("HOME").ok().map(|h| format!("{h}/.doomrc")),
    };
    if let (false, Some(c)) = (headless, &config) {
        crate::play::load_config(&mut g, c);
        if let Some(b) = a.num("-screenblocks") {
            g.opts.screenblocks = b.clamp(3, 11);
        }
        if let Some(d) = a.num("-detail") {
            g.opts.detail = d.clamp(0, 1);
        }
        g.vid.gamma = g.opts.usegamma;
        let (b, d) = (g.opts.screenblocks, g.opts.detail);
        g.r.set_view_size(b, d);
    }
    if let Some(d) = demo {
        let lump = demo_lump(&mut g, &d)?;
        g.singledemo = true;
        g.defered_play_demo(&lump);
    } else if let Some(c) = a.arg("-loadgame") {
        g.savename = format!("doomsav{}.dsg", c.chars().next().unwrap_or('0'));
        g.gameaction = Ga::LoadGame;
    } else {
        new_session(&mut g, a)?;
    }
    if !headless {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            crate::play::run(&mut g, a.has("-timedemo"))
        }));
        let Ok(r) = r else { return Ok(1) };
        r?;
        if let Some(c) = &config {
            crate::play::save_config(&mut g, c);
        }
        return Ok(0);
    }
    let trace = a.has("-trace");
    let mut out = Output::default();
    for i in a.find_all("-framedump") {
        match (a.0.get(i + 1).and_then(|t| t.parse().ok()), a.0.get(i + 2)) {
            (Some(t), Some(f)) => out.framedumps.push((t, f.clone())),
            _ => return Err("usage: -framedump <tic> <file>".into()),
        }
    }
    out.open(a.arg("-videoout"), a.arg("-audioout"))?;
    let draw = !g.opts.nodraw;
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        while !g.quit && g.gametic < maxtics {
            let t = g.gametic;
            g.run_tic();
            if g.quit {
                break;
            }
            let level = g.gamestate == Gs::Level;
            if level {
                g.emit_hash(t);
            }
            if draw {
                // the first tic of a level is never displayed (ch14)
                let shown = !(level && g.leveltime == 1);
                g.s_update();
                if shown {
                    g.display();
                }
                out.tic(&mut g, t, shown && level);
            }
            if trace && (g.gametic % 350 == 0 || !level) {
                trace_state(&g);
            }
        }
        out.finish();
    }));
    g.hash.flush();
    Ok(if res.is_ok() { 0 } else { 1 })
}

/// Starts a game from the command line options, or the title loop.
fn new_session(g: &mut Game, a: &Args) -> Result<(), String> {
    let digit = |s: Option<&str>| s.and_then(|s| s.bytes().next()).map(|b| b as i32 - 48);
    let (mut skill, mut ep, mut map, mut auto) = (2, 1, 1, false);
    if a.has("-skill") {
        skill = digit(a.arg("-skill")).filter(|s| (1..=5).contains(s)).ok_or("-skill needs 1..5")? - 1;
        auto = true;
    }
    if let Some(e) = digit(a.arg("-episode")) {
        ep = e;
        auto = true;
    }
    if a.has("-warp") {
        if g.commercial() {
            map = a.num("-warp").ok_or("usage: -warp <map>")?;
        } else {
            ep = digit(a.arg("-warp")).ok_or("usage: -warp <episode> <map>")?;
            map = digit(a.arg_n("-warp", 2)).ok_or("usage: -warp <episode> <map>")?;
        }
        auto = true;
    }
    if let Some(r) = a.arg("-record") {
        g.record_demo(r);
        auto = true;
    }
    if auto {
        let rec = g.demorecording;
        g.init_new(skill, ep, map);
        if rec {
            g.begin_recording();
        }
    } else {
        g.start_title();
    }
    Ok(())
}

fn trace_state(g: &Game) {
    eprint!("t{} {:?} E{}M{}", g.gametic, g.gamestate, g.gameepisode, g.gamemap);
    for i in (0..4).filter(|&i| g.playeringame[i]) {
        let p = &g.players[i];
        let m = &g.mo[p.mo];
        eprint!(
            " | P{i} h{} a{} k{} i{} s{} w{} @{},{}",
            p.health, p.armorpoints, p.killcount, p.itemcount, p.secretcount, p.readyweapon, m.x >> 16, m.y >> 16
        );
    }
    eprintln!(" /{} {} {}", g.totalkills, g.totalitems, g.totalsecret);
}

pub fn run(args: Vec<String>) -> i32 {
    match expand_response(args).and_then(|v| start(&Args(v))) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {e}");
            1
        }
    }
}

#[cfg(test)]
pub fn test_game(args: Vec<String>) -> Box<Game> {
    new_game(&Args(args)).expect("game setup")
}
