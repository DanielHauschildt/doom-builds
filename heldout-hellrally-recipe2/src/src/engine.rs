//! Start-up and the parts shared by the window and the headless runs. No SDL2 here.
use crate::args::Args;
use crate::assets::Assets;
use crate::game::defs::*;
use crate::game::{Game, GameState, Info};
use crate::wad::Wad;

pub struct Engine {
    pub args: Args,
    pub wad: Wad,
    pub assets: Assets,
    pub game: Game,
    pub iwad_path: String,
    pub nodraw: bool,
    pub renderer: crate::render::Renderer,
    pub autodrive: bool,
    pub ui: crate::ui::Ui,
    /// scripted input for tests: (tic, key, down)
    pub script: Vec<(i64, i32, bool)>,
    pub tics_run: i64,
}

fn find_iwad(args: &Args) -> String {
    let names = [
        "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad",
        "freedoom1.wad", "freedm.wad",
    ];
    let mut dirs: Vec<String> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.to_string_lossy().to_string());
        }
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d);
    }
    if let Ok(p) = std::env::var("DOOMWADPATH") {
        dirs.extend(p.split(':').map(|s| s.to_string()));
    }
    dirs.push("/usr/share/games/doom".into());
    dirs.push("/usr/share/doom".into());
    if let Some(name) = args.value("-iwad") {
        if std::path::Path::new(&name).is_file() {
            return name;
        }
        for d in &dirs {
            let p = format!("{}/{}", d, name);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
        crate::fatal(&format!("IWAD file '{}' not found!", name));
    }
    for d in &dirs {
        for n in names {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
    }
    crate::fatal("Game mode indeterminate.  No IWAD file was found.");
}

fn digit(s: &str) -> Option<i32> {
    s.chars().next().and_then(|c| c.to_digit(10)).map(|d| d as i32)
}

impl Engine {
    pub fn new(words: Vec<String>) -> Engine {
        let args = Args::new(words);
        let iwad_path = find_iwad(&args);
        let mut wad = Wad::new();
        if let Err(e) = wad.add_file(&iwad_path) {
            crate::fatal(&e);
        }
        // chapter 16 §16.2
        let base = std::path::Path::new(&iwad_path).file_name().unwrap().to_string_lossy().to_lowercase();
        let doom2 = match base.as_str() {
            "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" | "plutonia.wad" | "tnt.wad" => true,
            "doom.wad" | "doom1.wad" | "freedoom1.wad" | "chex.wad" | "hacx.wad" => false,
            _ => {
                let mut r = None;
                for i in 0..wad.lumps.len() {
                    let n = wad.name(i);
                    if n == "MAP01" {
                        r = Some(true);
                        break;
                    }
                    if n == "E1M1" {
                        r = Some(false);
                        break;
                    }
                }
                r.unwrap_or_else(|| crate::fatal("Unknown or invalid IWAD file."))
            }
        };
        let has = |n: &str| wad.check_num(n).map(|i| i > 0).unwrap_or(false);
        let mut mode = if doom2 {
            GameMode::Commercial
        } else if has("E4M1") {
            GameMode::Retail
        } else if has("E3M1") {
            GameMode::Registered
        } else {
            GameMode::Shareware
        };
        let mut version = if let Some(v) = args.value("-gameversion") {
            match v.as_str() {
                "1.2" => GameVersion::V12,
                "1.5" => GameVersion::V15,
                "1.666" => GameVersion::V1666,
                "1.7" => GameVersion::V17,
                "1.8" => GameVersion::V18,
                "1.9" => GameVersion::V19,
                "ultimate" => GameVersion::Ultimate,
                "final" => GameVersion::Final,
                "final2" => GameVersion::Final2,
                "hacx" => GameVersion::Hacx,
                "chex" => GameVersion::Chex,
                _ => crate::fatal(&format!("Unknown game version '{}'", v)),
            }
        } else if mode == GameMode::Retail {
            GameVersion::Ultimate
        } else {
            let mut v = GameVersion::V19;
            for d in ["DEMO1", "DEMO2", "DEMO3"] {
                if let Some(i) = wad.check_num(d) {
                    if i == 0 {
                        continue;
                    }
                    let b = wad.lump(i).first().copied().unwrap_or(255);
                    let found = match b {
                        0..=4 => Some(GameVersion::V12),
                        106 => Some(GameVersion::V1666),
                        107 => Some(GameVersion::V17),
                        108 => Some(GameVersion::V18),
                        109 => Some(GameVersion::V19),
                        _ => None,
                    };
                    if let Some(f) = found {
                        v = f;
                        break;
                    }
                }
            }
            v
        };
        if version < GameVersion::Ultimate && mode == GameMode::Retail {
            mode = GameMode::Registered;
        }
        if version == GameVersion::Ultimate && doom2 {
            version = GameVersion::V19;
        }
        let mut info = Info::new();
        if !args.has("-nodeh") && wad.check_num("FREEDOOM").is_some() {
            if let Some(d) = wad.try_lump("DEHACKED") {
                let d = d.to_vec();
                info.apply_dehacked(&d);
            }
        }
        for f in args.values("-file") {
            if let Err(e) = wad.add_file(&f) {
                crate::fatal(&e);
            }
        }
        if let Some(f) = args.value("-deh") {
            match std::fs::read(&f) {
                Ok(b) => info.apply_dehacked(&b),
                Err(_) => crate::fatal(&format!("couldn't open {}", f)),
            }
        }
        let assets = Assets::load(&wad);
        let mut game = Game::new(&wad, &assets, info, mode, version);
        let nodraw = args.has("-nodraw");
        // options
        if let Some(s) = args.value("-skill") {
            game.d_skill = digit(&s).unwrap_or(0) - 1;
        }
        if let Some(e) = args.value("-episode") {
            game.d_episode = digit(&e).unwrap_or(0);
            game.d_map = 1;
        }
        if let Some(i) = args.index("-warp") {
            if doom2 {
                if let Some(m) = args.words.get(i + 1) {
                    game.d_map = m.parse().unwrap_or(0);
                }
            } else if let Some(e) = args.words.get(i + 1) {
                game.d_episode = digit(e).unwrap_or(0);
                game.d_map = args.words.get(i + 2).filter(|w| !w.starts_with('-')).and_then(|w| digit(w)).unwrap_or(1);
            }
        }
        game.nomonsters = args.has("-nomonsters");
        game.respawnparm = args.has("-respawn");
        game.fastparm = args.has("-fast");
        if args.has("-altdeath") {
            game.deathmatch = 2;
        } else if args.has("-deathmatch") {
            game.deathmatch = 1;
        }
        if let Some(r) = args.value("-rivals") {
            game.rivals_param = digit(&r).unwrap_or(0).min(7);
        }
        game.demo.solo_net = args.has("-solo-net") || args.has("-netdemo");
        if args.has("-solo-net") {
            game.netgame = true;
        }
        if let Some(i) = args.index("-turbo") {
            let n = match args.words.get(i + 1) {
                None => 200,
                Some(w) => w.parse::<i32>().unwrap_or(0),
            };
            game.flow.turbo_scale = n.clamp(10, 400);
        }
        if let Some(m) = args.value("-maxdemo") {
            game.demo.maxsize = m.parse::<usize>().unwrap_or(128) * 1024;
        }
        game.compute_rivals();
        game.trace = args.has("-trace");
        let autodrive = args.has("-autodrive");
        let mut e = Engine { args, wad, assets, game, iwad_path, nodraw, renderer: crate::render::Renderer::new(), autodrive, ui: crate::ui::Ui::new(), script: Vec::new(), tics_run: 0 };
        if let Some(f) = e.args.value("-script") {
            e.load_script(&f);
        }
        e.choose_beginning();
        e
    }

    fn load_demo_file(&mut self, name: &str) -> Vec<u8> {
        let fname = if name.to_ascii_lowercase().ends_with(".lmp") { name.to_string() } else { format!("{}.lmp", name) };
        if let Ok(b) = std::fs::read(&fname) {
            return b;
        }
        let stem = std::path::Path::new(name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        match self.wad.try_lump(&stem) {
            Some(b) => b.to_vec(),
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", stem)),
        }
    }

    /// Chapter 01 §1.1 step 5.
    fn choose_beginning(&mut self) {
        let g = &mut self.game;
        if let Some(name) = self.args.value("-playdemo") {
            let d = self.load_demo_file(&name);
            self.game.singledemo = true;
            self.game.defer_play_demo(d, &name);
            return;
        }
        if let Some(name) = self.args.value("-timedemo") {
            let d = self.load_demo_file(&name);
            self.game.singledemo = true;
            self.game.timingdemo = true;
            self.game.defer_play_demo(d, &name);
            return;
        }
        if self.args.has("-loadgame") {
            // there are no saved games
            g.gameaction = crate::game::GameAction::LoadGame;
        }
        let record = self.args.value("-record");
        let a = &self.args;
        if a.has("-skill") || a.has("-episode") || a.has("-warp") || record.is_some() || self.game.netgame {
            let (s, e, m) = (self.game.d_skill, self.game.d_episode, self.game.d_map);
            self.game.init_new(&self.wad, &self.assets, s, e, m);
            if let Some(r) = record {
                self.game.demo.record_name = Some(r);
                self.game.begin_recording();
                self.game.demorecording = true;
            }
            return;
        }
        self.game.start_title();
    }

    /// A script for tests: lines "tic down|up key" or "tic press key" (down now, up 2 tics later).
    fn load_script(&mut self, f: &str) {
        let text = std::fs::read_to_string(f).unwrap_or_else(|_| crate::fatal(&format!("no script {}", f)));
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            if w.len() < 3 || w[0].starts_with('#') {
                continue;
            }
            let Ok(t) = w[0].parse::<i64>() else { continue };
            let Some(k) = crate::ui::keys::key_by_name(w[2]) else { continue };
            match w[1] {
                "down" => self.script.push((t, k, true)),
                "up" => self.script.push((t, k, false)),
                "press" => {
                    self.script.push((t, k, true));
                    self.script.push((t + 2, k, false));
                }
                _ => {}
            }
        }
        self.script.sort_by_key(|e| e.0);
    }

    pub fn key_event(&mut self, key: i32, down: bool) {
        if down {
            self.ui.key_down(&mut self.game, key);
        } else {
            self.ui.key_up(&mut self.game, key);
        }
    }

    /// One time step: make the command and run one tic.
    pub fn tic(&mut self) {
        let t = self.tics_run;
        while let Some(&(st, k, d)) = self.script.first() {
            if st > t {
                break;
            }
            self.script.remove(0);
            self.key_event(k, d);
        }
        self.game.demo.quit_key_held = self.ui.keys[b'q' as usize];
        let cmd = self.ui.build_cmd(&self.game);
        self.game.local_cmd = cmd;
        if self.autodrive && self.in_level() {
            let cp = self.game.consoleplayer;
            self.game.local_cmd = self.game.ai_cmd_for_player(cp);
        }
        self.game.ticker(&self.wad, &self.assets);
        if self.game.input_cleared {
            self.game.input_cleared = false;
            self.ui.clear_input();
        }
        self.ui.tic(&mut self.game);
        if !self.nodraw {
            self.renderer.tic(&self.game);
        }
        self.tics_run += 1;
    }

    /// Draw the picture; a melt begins when the game asks for it (chapter 10 §7).
    pub fn draw(&mut self) {
        let melt = if self.game.flow.wipe {
            self.game.flow.wipe = false;
            let mut y = vec![0i32; 160];
            let mut draws = Vec::with_capacity(320);
            for _ in 0..320 {
                draws.push(self.game.rng.m_random());
            }
            y[0] = -(draws[0] % 16);
            for i in 1..160 {
                let r = (draws[i] % 3) - 1;
                y[i] = y[i - 1] + r;
                if y[i] > 0 {
                    y[i] = 0;
                } else if y[i] == -16 {
                    y[i] = -15;
                }
            }
            Some(y)
        } else {
            None
        };
        // Views §1: each picture of the 3D view marks the lines view 0 would draw.
        if self.in_level() && !self.game.automapactive && melt.is_none() {
            let seen = self.renderer.view.seen_lines(&self.game, &self.assets);
            for l in seen {
                self.game.lines[l].flags |= crate::game::defs::ML_MAPPED;
            }
        }
        self.renderer.draw(&self.game, &self.ui, &self.assets, &self.wad, melt);
    }

    pub fn screenshot(&mut self, path: &str) {
        self.draw();
        self.renderer.melt = None;
        let rgb = self.renderer.rgb(&self.assets, self.ui.settings.usegamma);
        let png = crate::png::encode_rgb(crate::render::SCREENW, crate::render::SCREENH, &rgb);
        if let Err(e) = std::fs::write(path, png) {
            eprintln!("could not write {}: {}", path, e);
        }
    }

    pub fn in_level(&self) -> bool {
        self.game.gamestate == GameState::Level
    }
}
