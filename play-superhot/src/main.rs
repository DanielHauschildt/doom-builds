//! doom-rs: DOOM engine written from the specification, with the chapter 17 override.
#![allow(non_upper_case_globals, dead_code)]
mod am; mod data; mod finale; mod g_game; mod game; mod hash; mod info; mod input; mod math; mod menu;
mod p_enemy; mod p_inter; mod p_map; mod p_mobj; mod p_pspr; mod p_setup; mod p_spec;
mod rdata; mod render; mod saveg; mod sound; mod st; mod strings; mod strings_data; mod ui; mod video; mod wad; mod wi;
#[cfg(feature = "window")] mod window;
#[cfg(test)] mod tests;
use game::*;
use math::{fatal, FatalError};
use std::io::Write;

pub struct Args(Vec<String>);
impl Args {
    pub fn has(&self, n: &str) -> bool { self.0.iter().any(|a| a.eq_ignore_ascii_case(n)) }
    pub fn val(&self, n: &str, k: usize) -> Option<&str> {
        let i = self.0.iter().position(|a| a.eq_ignore_ascii_case(n))?;
        self.0.get(i + k).map(|s| s.as_str())
    }
    fn req(&self, n: &str, k: usize) -> Option<&str> {
        if !self.has(n) { return None; }
        Some(self.val(n, k).unwrap_or_else(|| fatal(&format!("missing argument for {n}"))))
    }
    fn num(&self, n: &str) -> Option<i32> { self.req(n, 1).map(|v| v.parse().unwrap_or_else(|_| fatal(&format!("bad number for {n}: {v}")))) }
}

/// Chapter 16 §16.2
fn identify(w: &wad::Wad, path: &str, a: &Args) -> (Mission, GameMode, Version) {
    let base = std::path::Path::new(path).file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    let mut mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Mission::Doom2,
        "plutonia.wad" => Mission::Plut, "tnt.wad" => Mission::Tnt,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => Mission::Doom,
        _ => Mission::None,
    };
    if mission == Mission::None {
        mission = match w.lumps.iter().find(|l| &l.name == b"MAP01\0\0\0" || &l.name == b"E1M1\0\0\0\0") {
            Some(l) if l.name[0] == b'M' => Mission::Doom2,
            Some(_) => Mission::Doom,
            None => fatal("Unknown or invalid IWAD file."),
        };
    }
    let mut mode = if mission == Mission::Doom {
        if w.check("E4M1") > 0 { GameMode::Retail } else if w.check("E3M1") > 0 { GameMode::Registered } else { GameMode::Shareware }
    } else {
        match a.val("-pack", 1) { Some("doom2") => mission = Mission::Doom2, Some("tnt") => mission = Mission::Tnt, Some("plutonia") => mission = Mission::Plut, _ => {} }
        GameMode::Commercial
    };
    let ver = if let Some(v) = a.req("-gameversion", 1) {
        match v {
            "1.2" => Version::V1_2, "1.5" => Version::V1_5, "1.666" => Version::V1_666, "1.7" => Version::V1_7, "1.8" => Version::V1_8, "1.9" => Version::V1_9,
            "hacx" => Version::Hacx, "ultimate" => Version::Ultimate, "final" => Version::Final, "final2" => Version::Final2, "chex" => Version::Chex,
            _ => fatal(&format!("Unknown game version '{v}' (1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex)")),
        }
    } else if mode == GameMode::Retail { Version::Ultimate }
    else if mode == GameMode::Commercial && mission != Mission::Doom2 { Version::Final }
    else {
        (1..=3).filter_map(|i| { let n = w.check(&format!("DEMO{i}")); if n > 0 { w.data(n as usize).first().copied() } else { None } })
            .find_map(|b| match b { 0..=4 => Some(Version::V1_2), 106 => Some(Version::V1_666), 107 => Some(Version::V1_7), 108 => Some(Version::V1_8), 109 => Some(Version::V1_9), _ => None })
            .unwrap_or(Version::V1_9)
    };
    if ver < Version::Ultimate && mode == GameMode::Retail { mode = GameMode::Registered; }
    if ver < Version::Final && matches!(mission, Mission::Tnt | Mission::Plut) { mission = Mission::Doom2; }
    (mission, mode, ver)
}
fn find_iwad(a: &Args) -> String {
    if let Some(p) = a.req("-iwad", 1) { return p.to_string(); }
    let dir = std::env::var("DOOMWADDIR").unwrap_or_else(|_| ".".into());
    for n in ["doom2f.wad", "doom2.wad", "plutonia.wad", "tnt.wad", "doomu.wad", "doom.wad", "doom1.wad", "freedoom2.wad", "freedoom1.wad"] {
        let p = format!("{dir}/{n}");
        if std::path::Path::new(&p).exists() { return p; }
    }
    fatal("no IWAD found: use -iwad <file>")
}

impl Game {
    pub fn new(a: &Args) -> Game {
        let path = find_iwad(a);
        let mut wad = wad::Wad::default();
        wad.add_file(&path);
        let (mission, mode, version) = identify(&wad, &path, a);
        let mut g = Game {
            wad, r: Default::default(), states: data::STATES.to_vec(), mobjinfo: data::MOBJINFO.to_vec(), strings: Default::default(), mode, mission, version,
            rndindex: 0, prndindex: 0, thinkers: vec![], mobjs: vec![], sectors: vec![], sides: vec![], lines: vec![], linebuf: vec![], vertexes: vec![],
            segs: vec![], subsectors: vec![], nodes: vec![], reject: vec![], blockmaplump: vec![], bmapwidth: 0, bmapheight: 0, bmaporgx: 0, bmaporgy: 0,
            blocklinks: vec![], playerstarts: Default::default(), dmstarts: vec![], itemrespawnque: [MapThing::default(); 128], itemrespawntime: [0; 128],
            iquehead: 0, iquetail: 0, bodyque: [NIL; 32], bodyqueslot: 0, totalkills: 0, totalitems: 0, totalsecret: 0, leveltime: 0, validcount: 1,
            tmthing: NIL, tmflags: 0, tmx: 0, tmy: 0, tmbbox: [0; 4], tmfloorz: 0, tmceilingz: 0, tmdropoffz: 0, ceilingline: NIL, floatok: false,
            spechit: vec![], numspechit: 0, opentop: 0, openbottom: 0, openrange: 0, lowfloor: 0, linetarget: NIL, shootthing: NIL, shootz: 0, la_damage: 0,
            attackrange: 0, aimslope: 0, topslope: 0, bottomslope: 0, trace: DivLine::default(), intercepts: vec![], earlyout: false, bestslidefrac: 0,
            secondslidefrac: 0, bestslideline: NIL, slidemo: NIL, tmxmove: 0, tmymove: 0, bombspot: NIL, bombsource: NIL, bombdamage: 0, crushchange: 0, nofit: 0,
            sightzstart: 0, strace: DivLine::default(), t2x: 0, t2y: 0, usething: NIL, bulletslope: 0, onground: false, soundtarget: NIL, corpsehit: NIL,
            viletryx: 0, viletryy: 0, braintargets: vec![], braintargeton: 0, brain_easy: 0, activeceilings: [NIL; 30], activeplats: [NIL; 30],
            buttons: Default::default(), linespecials: vec![], switchlist: vec![], anims: vec![], level_timer: false, level_time_count: 0,
            players: Default::default(), playeringame: [true, false, false, false], gameaction: GameAction::Nothing, gamestate: GameState::DemoScreen,
            gameskill: 0, gameepisode: 1, gamemap: 1, respawnmonsters: false, respawnparm: a.has("-respawn"), fastparm: a.has("-fast"), nomonsters: a.has("-nomonsters"),
            deathmatch: if a.has("-altdeath") { if version <= Version::V1_2 { 1 } else { 2 } } else { a.has("-deathmatch") as i32 },
            netgame: false, netdemo: false, usergame: false, paused: false, viewactive: false, automapactive: false, menuactive: false, consoleplayer: 0, displayplayer: 0,
            gametic: 0, levelstarttic: 0, secretexit: false, wminfo: WbStart::default(), demoplayback: false, demorecording: false, singledemo: false, demo: vec![],
            demo_p: 0, defdemo: String::new(), demo_ended: false, d_skill: 2, d_episode: 1, d_map: 1, netcmd: TicCmd::default(), timer_minutes: 0, advancedemo: false,
            demosequence: -1, pagetic: 0, pagename: "", savename: String::new(), savegameslot: 0, savedescription: String::new(), sendsave: false, sendpause: false,
            quit: false, snd: sound::Sound::new(3), ui: Default::default(), input: Default::default(), rend: render::Renderer::new(),
        };
        g.load_dehacked();
        if let Some(i) = a.0.iter().position(|x| x.eq_ignore_ascii_case("-file")) {
            for f in a.0[i + 1..].iter().take_while(|f| !f.starts_with('-')) { g.wad.add_file(f); }
        }
        g.r = rdata::RData::load(&g.wad);
        g.init_switches_and_anims();
        if a.has("-avg") { g.timer_minutes = 20; }
        if let Some(n) = a.num("-timer") { g.timer_minutes = n; }
        if a.has("-turbo") { g.input.set_turbo(a.val("-turbo", 1).and_then(|v| v.parse().ok()).unwrap_or(200)); }
        let (b, d) = (a.num("-screenblocks").unwrap_or(9).clamp(3, 11), a.num("-detail").unwrap_or(0).clamp(0, 1));
        g.ui.menu.blocks = b; g.ui.menu.detail = d;
        g.rend.set_view_size(b, d);
        g.rend.skytexture = g.r.texture_num(b"SKY1") as usize;
        g
    }
    /// The tail of D_DoomMain: what the first tic does.
    fn start(&mut self, a: &Args) {
        let (mut skill, mut ep, mut map, mut auto) = (2, 1, 1, false);
        if let Some(v) = a.num("-skill") { skill = v - 1; auto = true; if !(0..=4).contains(&skill) { fatal("-skill must be 1..5"); } }
        if let Some(v) = a.num("-episode") { ep = v; auto = true; }
        if let Some(v) = a.num("-warp") {
            if self.commercial() { map = v; } else { ep = v; map = a.val("-warp", 2).and_then(|m| m.parse().ok()).unwrap_or_else(|| fatal("-warp needs <episode> <map>")); }
            auto = true;
        }
        if let Some(d) = a.req("-playdemo", 1) {
            self.singledemo = true;
            let name = if self.wad.check(d) >= 0 { d.to_string() } else {
                let p = if std::path::Path::new(d).exists() { d.to_string() } else { format!("{d}.lmp") };
                self.wad.add_file(&p);
                std::path::Path::new(&p).file_stem().unwrap_or_default().to_string_lossy().to_string()
            };
            self.defered_play_demo(&name);
        } else if let Some(s) = a.req("-loadgame", 1) { self.load_game(&format!("doomsav{}.dsg", &s[..1])); }
        else if auto { self.init_new(skill, ep, map); }
        else { self.start_title(); }
    }
}

/// Conformance outputs of chapter 14 plus `-audioout`.
pub struct Outputs {
    hash: Option<std::io::BufWriter<std::fs::File>>, hashname: String, statedump: Option<i32>, framedump: Option<(i32, String)>,
    video: Option<std::io::BufWriter<std::fs::File>>, audio: Option<sound::WavOut>, frames: u32, scratch: Vec<i16>,
}
fn create(p: &str) -> std::io::BufWriter<std::fs::File> {
    std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(p).unwrap_or_else(|e| fatal(&format!("cannot create {p}: {e}"))))
}
fn io<T>(r: std::io::Result<T>) -> T { r.unwrap_or_else(|e| fatal(&format!("write error: {e}"))) }
impl Outputs {
    fn new(a: &Args) -> Outputs {
        let hashname = a.req("-statehash", 1).unwrap_or("state").to_string();
        Outputs {
            hash: a.req("-statehash", 1).map(create), hashname, statedump: a.num("-statedump"),
            framedump: a.num("-framedump").map(|t| (t, a.req("-framedump", 2).unwrap().to_string())),
            video: a.req("-videoout", 1).map(create), audio: a.req("-audioout", 1).map(|p| io(sound::WavOut::create(p))), frames: 0, scratch: vec![],
        }
    }
    /// After a tic: hash line and state dump.
    fn tic(&mut self, g: &Game) {
        if g.gamestate != GameState::Level { return; }
        if let Some(f) = &mut self.hash { io(f.write_all(g.hash_line().as_bytes())); }
        if self.statedump == Some(g.gametic) { io(std::fs::write(format!("{}.{}.json", self.hashname, g.gametic), g.state_json())); }
    }
    /// After the frame of tic `tic` was drawn.
    fn frame(&mut self, g: &mut Game, tic: i32) {
        self.scratch.clear();
        if self.audio.is_some() { g.snd.mix(315, &mut self.scratch); }
        if g.gamestate != GameState::Level { return; }
        self.frames += 1;
        let pal = g.palette_rgb();
        if let Some((t, p)) = &self.framedump {
            if *t == tic { let mut d = g.rend.fb.clone(); d.extend_from_slice(&pal); io(std::fs::write(p, d)); }
        }
        if let Some(v) = &mut self.video {
            let mut rgb = Vec::with_capacity(192000);
            for &i in &g.rend.fb { rgb.extend_from_slice(&pal[i as usize * 3..i as usize * 3 + 3]); }
            io(v.write_all(&rgb));
        }
        if let Some(w) = &mut self.audio { io(w.write(&self.scratch)); }
    }
    fn finish(&mut self) {
        if let Some(f) = &mut self.hash { io(f.flush()); }
        if let Some(f) = &mut self.video { io(f.flush()); }
        if let Some(w) = self.audio.take() { io(w.finish()); }
    }
}
impl Game {
    /// One tic: D_DoAdvanceDemo, M_Ticker, G_Ticker, outputs. False when the program should end.
    pub fn run_tic(&mut self, out: &mut Outputs) -> bool {
        if self.advancedemo { self.do_advance_demo(); }
        self.m_ticker();
        self.g_ticker();
        if self.quit { return false; }
        out.tic(self);
        self.gametic += 1;
        true
    }
    /// The first tic of a level is never displayed (chapter 14).
    pub fn displayable(&self) -> bool { !(self.gamestate == GameState::Level && self.leveltime == 1 && self.gametic <= 1) }
}
fn headless(g: &mut Game, out: &mut Outputs, a: &Args, draw: bool) {
    let max = a.num("-maxtics").unwrap_or(i32::MAX);
    while g.gametic < max {
        if !g.run_tic(out) { break; }
        if draw && g.displayable() {
            g.update_sounds();
            g.display();
            out.frame(g, g.gametic - 1);
        }
    }
}
fn run(a: &Args, out: &mut Outputs) {
    let nodraw = a.has("-nodraw");
    let mut g = Game::new(a);
    g.snd.enabled = !nodraw;
    g.start(a);
    let files = ["-statehash", "-statedump", "-framedump", "-videoout", "-audioout", "-maxtics"].iter().any(|o| a.has(o));
    if nodraw || files || cfg!(not(feature = "window")) {
        if !nodraw && !files { fatal("this build has no window: build with --features window, or use -nodraw / -videoout / -framedump / -statehash"); }
        if !g.singledemo && !a.has("-maxtics") { fatal("a headless run needs -playdemo or -maxtics"); }
        headless(&mut g, out, a, !nodraw);
        return;
    }
    #[cfg(feature = "window")]
    window::run(&mut g, out);
}
fn main() {
    std::panic::set_hook(Box::new(|i| if i.payload().downcast_ref::<FatalError>().is_none() { eprintln!("internal error: {i}"); }));
    let a = Args(std::env::args().skip(1).collect());
    // the outputs written so far must survive a fatal error
    let mut out = None;
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { out = Some(Outputs::new(&a)); run(&a, out.as_mut().unwrap()); }));
    let f = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| if let Some(o) = &mut out { o.finish(); }));
    for e in [r, f].into_iter().filter_map(|x| x.err()) {
        if let Some(FatalError(m)) = e.downcast_ref() { eprintln!("Error: {m}"); }
        std::process::exit(1);
    }
}
