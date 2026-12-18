//! Program start, the tic, starting games and levels, the title loop (chapter 01).
use super::data;
use super::data::{mt, st};
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::*;

/// The command line (chapter 01 §1.2).
#[derive(Clone, Debug, Default)]
pub struct Args {
    pub words: Vec<String>,
}

impl Args {
    pub fn new(raw: Vec<String>) -> Result<Args, String> {
        let mut words = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let w = &raw[i];
            let file = if let Some(f) = w.strip_prefix('@') {
                Some(f.to_string())
            } else if w.eq_ignore_ascii_case("-response") && i + 1 < raw.len() {
                i += 1;
                Some(raw[i].clone())
            } else {
                None
            };
            if let Some(f) = file {
                let text = std::fs::read_to_string(&f).map_err(|_| format!("\nNo such response file! ({})", f))?;
                let mut cur = String::new();
                let mut inq = false;
                let mut has = false;
                for c in text.chars() {
                    if c == '"' {
                        inq = !inq;
                        has = true;
                    } else if c.is_whitespace() && !inq {
                        if has {
                            words.push(std::mem::take(&mut cur));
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
                    words.push(cur);
                }
            } else {
                words.push(w.clone());
            }
            i += 1;
        }
        if words.len() >= 100 {
            return Err("Too many arguments in response file".into());
        }
        Ok(Args { words })
    }

    pub fn check(&self, name: &str) -> Option<usize> {
        self.words.iter().position(|w| w.eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.check(name).is_some()
    }
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.check(name)?;
        self.words.get(i + 1).cloned()
    }
    /// Words after an option, up to the next one starting with '-'.
    pub fn list(&self, name: &str) -> Vec<String> {
        let Some(i) = self.check(name) else { return vec![] };
        self.words[i + 1..].iter().take_while(|w| !w.starts_with('-')).cloned().collect()
    }
}

/// Title loop state (chapter 01 §7).
#[derive(Clone, Debug)]
pub struct TitleState {
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
}

impl Default for TitleState {
    fn default() -> Self {
        TitleState { advancedemo: false, demosequence: -1, pagetic: 0, pagename: "TITLEPIC".into() }
    }
}

const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150,
    300, 330, 420, 300, 180, 120, 30,
];

const TFOG_SHIFT: [(i32, i32); 8] = [
    (1310700, 500),
    (926460, 927160),
    (-500, 1310700),
    (-927160, 926460),
    (500, 876761216),
    (1311720, -1309700),
    (500, 500),
    (927160, 1311720),
];

fn find_iwad(name: Option<String>) -> Option<String> {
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
        for d in p.split(':') {
            dirs.push(d.into());
        }
    }
    dirs.push("/usr/share/games/doom".into());
    dirs.push("/usr/local/share/games/doom".into());
    if let Some(n) = name {
        if std::path::Path::new(&n).is_file() {
            return Some(n);
        }
        for d in &dirs {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return Some(p);
            }
        }
        return None;
    }
    for d in &dirs {
        for n in [
            "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad",
            "freedoom1.wad", "freedm.wad",
        ] {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return Some(p);
            }
        }
    }
    None
}

impl Game {
    /// Starts the program (chapter 01 §1).
    pub fn new(args: &Args) -> Result<Game, String> {
        let iwad = find_iwad(args.value("-iwad")).ok_or("Game mode indeterminate.  No IWAD file was found.")?;
        let mut wad = wad::Wad::new();
        wad.add_file(&iwad)?;
        let base = std::path::Path::new(&iwad)
            .file_name()
            .map(|s| s.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        // game by name (chapter 16 §16.2.1)
        let mut mission = match base.as_str() {
            "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Mission::Doom2,
            "plutonia.wad" => Mission::Plutonia,
            "tnt.wad" => Mission::Tnt,
            "doom.wad" | "doom1.wad" | "freedoom1.wad" => Mission::Doom,
            "chex.wad" => Mission::Chex,
            "hacx.wad" => Mission::Hacx,
            _ => {
                let mut m = None;
                for l in &wad.lumps {
                    let n = l.name_str();
                    if n.eq_ignore_ascii_case("MAP01") {
                        m = Some(Mission::Doom2);
                        break;
                    }
                    if n.eq_ignore_ascii_case("E1M1") {
                        m = Some(Mission::Doom);
                        break;
                    }
                }
                m.ok_or("Unknown or invalid IWAD file.")?
            }
        };
        let has_not_first = |w: &wad::Wad, n: &str| match w.check(n) {
            Some(i) => i != 0,
            None => false,
        };
        let mut gamemode = match mission {
            Mission::Doom | Mission::Chex => {
                if has_not_first(&wad, "E4M1") {
                    GameMode::Retail
                } else if has_not_first(&wad, "E3M1") {
                    GameMode::Registered
                } else {
                    GameMode::Shareware
                }
            }
            _ => GameMode::Commercial,
        };
        if gamemode == GameMode::Commercial {
            if let Some(p) = args.value("-pack") {
                mission = match p.to_ascii_lowercase().as_str() {
                    "doom2" => Mission::Doom2,
                    "tnt" => Mission::Tnt,
                    "plutonia" => Mission::Plutonia,
                    _ => return Err(format!("Unknown mission pack name: {}", p)),
                };
            }
        }
        let gameversion = if let Some(v) = args.value("-gameversion") {
            match v.as_str() {
                "1.2" => GameVersion::V1_2,
                "1.5" => GameVersion::V1_5,
                "1.666" => GameVersion::V1_666,
                "1.7" => GameVersion::V1_7,
                "1.8" => GameVersion::V1_8,
                "1.9" => GameVersion::V1_9,
                "hacx" => GameVersion::Hacx,
                "ultimate" => GameVersion::Ultimate,
                "final" => GameVersion::Final,
                "final2" => GameVersion::Final2,
                "chex" => GameVersion::Chex,
                _ => {
                    return Err(format!(
                        "Supported game versions: 1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex\nUnknown game version '{}'",
                        v
                    ))
                }
            }
        } else {
            match mission {
                Mission::Chex => GameVersion::Chex,
                Mission::Hacx => GameVersion::Hacx,
                Mission::Tnt | Mission::Plutonia => GameVersion::Final,
                Mission::Doom if gamemode == GameMode::Retail => GameVersion::Ultimate,
                _ => {
                    let mut v = GameVersion::V1_9;
                    for d in ["DEMO1", "DEMO2", "DEMO3"] {
                        let Some(i) = wad.check(d) else { continue };
                        if i == 0 {
                            continue;
                        }
                        let b = wad.data(i).first().copied().unwrap_or(255);
                        let found = match b {
                            0..=4 => Some(GameVersion::V1_2),
                            106 => Some(GameVersion::V1_666),
                            107 => Some(GameVersion::V1_7),
                            108 => Some(GameVersion::V1_8),
                            109 => Some(GameVersion::V1_9),
                            _ => None,
                        };
                        if let Some(f) = found {
                            v = f;
                            break;
                        }
                    }
                    v
                }
            }
        };
        if gameversion < GameVersion::Ultimate && gamemode == GameMode::Retail {
            gamemode = GameMode::Registered;
        }
        if gameversion < GameVersion::Final && (mission == Mission::Tnt || mission == Mission::Plutonia) {
            mission = Mission::Doom2;
        }

        let mut g = Game::blank(wad, gamemode, gameversion, mission);
        g.cfg = Config::load(args);
        g.classic = args.has("-classic");
        g.trace_every = args.value("-trace").and_then(|v| v.parse().ok()).unwrap_or(0);

        // patches (chapter 16 §16.2.4, chapter 15)
        if !args.has("-nodeh") {
            if g.wad.check("FREEDOOM").is_some() {
                if let Some(d) = g.wad.get("DEHACKED").map(|d| d.to_vec()) {
                    g.apply_dehacked(&String::from_utf8_lossy(&d), args.has("-nocheats"));
                }
            }
            if gameversion == GameVersion::Hacx {
                if let Some(d) = g.wad.get("DEHACKED").map(|d| d.to_vec()) {
                    g.apply_dehacked(&String::from_utf8_lossy(&d), args.has("-nocheats"));
                }
            }
        }

        // added files (chapter 01 §1.4)
        let files = args.list("-file");
        if !files.is_empty() {
            let freedoom = base.starts_with("freedoom") || base == "freedm.wad";
            if !freedoom && gamemode == GameMode::Shareware {
                return Err("You cannot -file with the shareware version. Register!".into());
            }
            if !freedoom && gamemode == GameMode::Registered {
                let mut need: Vec<String> = Vec::new();
                for m in 1..=9 {
                    need.push(format!("E2M{}", m));
                }
                for m in [1, 3, 4, 5, 6, 7, 8, 9] {
                    need.push(format!("E3M{}", m));
                }
                for n in ["DPHOOF", "BFGGA0", "HEADA1", "CYBRA1", "SPIDA1D1"] {
                    need.push(n.into());
                }
                if need.iter().any(|n| g.wad.check(n).is_none()) {
                    return Err("\nThis is not the registered version.".into());
                }
            }
            for f in files {
                g.wad.add_file(&f)?;
            }
        }

        // options
        g.nomonsters = args.has("-nomonsters");
        g.respawnparm = args.has("-respawn");
        g.fastparm = args.has("-fast");
        g.devparm = args.has("-devparm");
        g.nodraw = args.has("-nodraw");
        g.solonet = args.has("-solo-net");
        if args.has("-altdeath") {
            g.deathmatch = 2;
        } else if args.has("-deathmatch") {
            g.deathmatch = 1;
        }
        if gameversion == GameVersion::V1_2 && g.deathmatch == 2 {
            g.deathmatch = 1;
        }
        if let Some(i) = args.check("-turbo") {
            let mut scale = 200;
            if let Some(w) = args.words.get(i + 1) {
                scale = w.parse::<i32>().unwrap_or(0);
            }
            g.turbo_scale = scale.clamp(10, 400);
        }
        if let Some(v) = args.value("-skill") {
            let c = v.bytes().next().unwrap_or(b'3');
            g.startskill = (c as i32 - b'1' as i32).max(-1);
            g.autostart = true;
        }
        if let Some(v) = args.value("-episode") {
            g.startepisode = v.bytes().next().unwrap_or(b'1') as i32 - b'0' as i32;
            g.startmap = 1;
            g.autostart = true;
        }
        if let Some(i) = args.check("-timer") {
            if let Some(v) = args.words.get(i + 1) {
                g.timelimit = v.parse().unwrap_or(0);
            }
        }
        if args.has("-avg") {
            g.timelimit = 20;
        }
        if let Some(i) = args.check("-warp") {
            if let Some(w1) = args.words.get(i + 1) {
                if gamemode == GameMode::Commercial {
                    g.startmap = w1.parse().unwrap_or(1);
                } else {
                    g.startepisode = w1.bytes().next().unwrap_or(b'1') as i32 - b'0' as i32;
                    g.startmap = match args.words.get(i + 2) {
                        Some(w2) if !w2.starts_with('-') => w2.bytes().next().unwrap_or(b'1') as i32 - b'0' as i32,
                        _ => 1,
                    };
                }
                g.autostart = true;
            }
        }
        if let Some(v) = args.value("-dup") {
            g.ticdup = v.parse().unwrap_or(0);
            if g.ticdup < 1 {
                return Err("-dup must be at least 1".into());
            }
        }
        if let Some(v) = args.value("-maxdemo") {
            g.maxdemo_size = v.parse::<usize>().unwrap_or(128) * 1024;
        }
        if let Some(d) = args.value("-savedir") {
            g.savedir = d;
        }

        g.init_tables()?;

        if g.solonet {
            g.netgame = true;
        }

        // what to begin with (chapter 01 §1.1 step 5)
        if let Some(name) = args.value("-playdemo") {
            g.load_demo_lump(&name)?;
            g.singledemo = true;
            g.demo.defdemoname = name_for_lump(&name);
            g.gameaction = GameAction::PlayDemo;
        } else if let Some(name) = args.value("-timedemo") {
            g.load_demo_lump(&name)?;
            g.singledemo = true;
            g.timedemo = true;
            g.demo.defdemoname = name_for_lump(&name);
            g.gameaction = GameAction::PlayDemo;
        } else {
            if let Some(name) = args.value("-record") {
                g.record_demo(&name);
                g.autostart = true;
            }
            if let Some(v) = args.value("-loadgame") {
                g.loadgame_slot = v.parse().unwrap_or(0);
                g.gameaction = GameAction::LoadGame;
            } else if g.autostart || g.netgame {
                g.init_new(g.startskill, g.startepisode, g.startmap);
            } else {
                g.start_title();
            }
            if g.demo.recording {
                g.begin_recording();
            }
        }
        Ok(g)
    }

    fn blank(wad: wad::Wad, gamemode: GameMode, gameversion: GameVersion, gamemission: Mission) -> Game {
        Game {
            wad,
            states: data::STATES.to_vec(),
            mobjinfo: data::MOBJINFO.to_vec(),
            weaponinfo: data::WEAPONINFO,
            texts: hud::Texts::new(),
            classic: false,
            trace_every: 0,
            tex: Default::default(),
            firstflat: 0,
            numflats: 0,
            skyflatnum: 0,
            skytexture: 0,
            switchlist: vec![],
            anims: vec![],
            texturetranslation: vec![],
            flattranslation: vec![],
            cheat_codes: cheats::CheatCodes::new(gamemode == GameMode::Commercial),
            cfg: Config::default(),
            gamemode,
            gameversion,
            gamemission,
            nomonsters: false,
            respawnparm: false,
            fastparm: false,
            devparm: false,
            nodraw: false,
            timedemo: false,
            singledemo: false,
            solonet: false,
            turbo_scale: 100,
            ticdup: 1,
            timelimit: 0,
            startskill: 2,
            startepisode: 1,
            startmap: 1,
            autostart: false,
            savedir: ".".into(),
            maxdemo_size: 0x20000,
            rng: Rng::default(),
            players: Default::default(),
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            netgame: false,
            deathmatch: 0,
            respawnmonsters: false,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            paused: false,
            usergame: false,
            viewactive: true,
            leveltime: 0,
            gametic: 0,
            levelstarttic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            wminfo: Default::default(),
            secretexit: false,
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            prev_skill_for_fast: 0,
            playerstarts: Default::default(),
            playerstart_known: [false; MAXPLAYERS],
            deathmatchstarts: vec![],
            bodyque: vec![None; 32],
            bodyqueslot: 0,
            level_timer: false,
            level_time_count: 0,
            turbodetected: [false; MAXPLAYERS],
            brain: Default::default(),
            savegameslot: 0,
            savedescription: String::new(),
            loadgame_slot: 0,
            consistancy: [[0; 128]; MAXPLAYERS],
            maketic: 0,
            map: MapData::default(),
            mobjs: vec![],
            movers: vec![],
            thinkers: vec![],
            validcount: 0,
            activeceilings: [None; 30],
            activeplats: [None; 30],
            buttonlist: Default::default(),
            linespeciallist: vec![],
            itemrespawnque: [MapThing::default(); 128],
            itemrespawntime: [0; 128],
            iquehead: 0,
            iquetail: 0,
            level_loaded: false,
            tm: Default::default(),
            intercepts: vec![],
            trace: Default::default(),
            intercept_count: 0,
            pure_trace: false,
            demo: Default::default(),
            snd: Default::default(),
            hud: Default::default(),
            stbar: Default::default(),
            am: Default::default(),
            menu: Default::default(),
            wi: Default::default(),
            fin: Default::default(),
            view: Default::default(),
            known: Default::default(),
            cheat_state: Default::default(),
            input: Default::default(),
            quit_requested: false,
            quit_at: None,
            messages_out: vec![],
            wipe_requested: false,
            screenshot_requested: false,
            fatal: None,
            exit_message: None,
            demo_title_tic_started: false,
            title: Default::default(),
            start_health: 100,
            start_bullets: 50,
            netcmds: Default::default(),
            local_cmds: Default::default(),
        }
    }

    fn init_tables(&mut self) -> Result<(), String> {
        self.tex = textures::TextureDefs::load(&self.wad)?;
        let fs = self.wad.check("F_START").ok_or("F_START not found")?;
        let fe = self.wad.check("F_END").ok_or("F_END not found")?;
        self.firstflat = fs + 1;
        self.numflats = fe.saturating_sub(fs + 1);
        self.texturetranslation = (0..=self.tex.textures.len() as i32).collect();
        self.flattranslation = (0..=self.numflats as i32).collect();
        self.skyflatnum = self.flat_num_for_name("F_SKY1");
        self.init_switches_and_anims();
        Ok(())
    }

    // ------------------------------------------------------------ the tic (chapter 01 §3)

    /// Runs one tic with the given local command.
    pub fn run_tic(&mut self, local: TicCmd) {
        if self.title.advancedemo {
            self.do_advance_demo();
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            let a = self.gameaction;
            match a {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => self.do_load_game(),
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.screenshot_requested = true;
                    self.players[self.consoleplayer].message = Some("screen shot".into());
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
            if self.gameaction == a && a != GameAction::Nothing {
                // safety: an action that leaves itself pending would loop forever
                if !matches!(a, GameAction::LoadLevel | GameAction::NewGame) {
                    self.gameaction = GameAction::Nothing;
                }
            }
        }
        // commands
        let buf = (self.gametic / self.ticdup.max(1)) as usize % BACKUPTICS;
        self.netcmds[self.consoleplayer] = local;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let mut cmd = if i == self.consoleplayer { self.netcmds[i] } else { self.players[i].cmd };
            if i != self.consoleplayer && !self.demo.playback {
                cmd = self.netcmds[i];
            }
            self.players[i].cmd = cmd;
            if self.demo.playback {
                self.read_demo_ticcmd(i);
                if self.quit_requested {
                    // the program ends at once (chapter 12 §3.3)
                    return;
                }
            }
            if self.demo.recording {
                self.write_demo_ticcmd(i);
            }
            if !self.playeringame[i] {
                continue;
            }
            let c = self.players[i].cmd;
            if c.north as i32 > 50 * 1 || c.east as i32 > 50 {
                // turbo warning (chapter 01 §3.3, variant §1)
                self.turbodetected[i] = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) % MAXPLAYERS as i32) as usize == i && self.turbodetected[i] {
                const NAMES: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let cp = self.consoleplayer;
                self.players[cp].message = Some(format!("{}:  is turbo!", NAMES[i]));
                self.turbodetected[i] = false;
            }
            if self.netgame && !self.demo.playback && self.gametic % self.ticdup.max(1) == 0 {
                let stored = self.consistancy[i][buf % 128];
                if self.gametic > 128 && self.players[i].cmd.consistancy != stored {
                    super::mobj::fatal_error(format!(
                        "consistency failure ({} should be {})",
                        self.players[i].cmd.consistancy, stored
                    ));
                }
                self.consistancy[i][buf % 128] = match self.players[i].mo {
                    Some(m) => (self.mobjs[m].x & 255) as i16,
                    None => self.rng.rndindex as i16,
                };
            }
        }
        // pause and save buttons
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & BT_SPECIALMASK {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        if self.paused {
                            self.s_pause_sound();
                        } else {
                            self.s_resume_sound();
                        }
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
                self.known_update();
                if self.trace_every > 0 && self.leveltime % self.trace_every == 0 {
                    for (i, p) in self.players.iter().enumerate() {
                        if let (true, Some(mo)) = (self.playeringame[i], p.mo) {
                            let m = &self.mobjs[mo];
                            eprintln!(
                                "T {} p{} x {} y {} a {} hp {} kills {} weapon {:?} rnd {}",
                                self.leveltime, i, m.x >> 16, m.y >> 16, m.angle >> 24, p.health, p.killcount,
                                p.readyweapon, self.rng.prndindex
                            );
                        }
                    }
                }
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic += 1;
    }

    /// The level's part of a tic (chapter 04 §1.1).
    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame
            && self.menu.active
            && !self.demo.playback
            && self.players[self.consoleplayer].viewz != 1
        {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].mo.is_some() {
                self.player_think(i);
            }
        }
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(id) => {
                    if !self.mobjs[id].removed {
                        self.mobj_thinker(id);
                    }
                }
                Thinker::Mover(id) => {
                    if !self.movers[id].removed {
                        self.run_mover(id);
                    }
                }
                Thinker::Removed => {}
            }
            i += 1;
        }
        let mobjs = &self.mobjs;
        let movers = &self.movers;
        self.thinkers.retain(|t| match *t {
            Thinker::Mobj(id) => !mobjs[id].removed,
            Thinker::Mover(id) => !movers[id].removed,
            Thinker::Removed => false,
        });
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    // ------------------------------------------------------------ games and levels (chapter 01 §4)

    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.s_resume_sound();
        }
        if skill > 4 {
            skill = 4;
        }
        if self.gameversion >= GameVersion::Ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            if episode < 1 {
                episode = 1;
            }
            if episode > 3 {
                episode = 3;
            }
        }
        if self.gamemode == GameMode::Shareware && episode > 1 {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if self.gamemode != GameMode::Commercial && map > 9 {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        let prev = self.prev_skill_for_fast;
        if self.fastparm || (skill == 4 && prev != 4) {
            for s in 477..=489 {
                self.states[s].tics >>= 1;
            }
            self.mobjinfo[mt::BARON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && prev == 4 {
            for s in 477..=489 {
                self.states[s].tics <<= 1;
            }
            self.mobjinfo[mt::BARON_SHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[mt::CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[mt::IMP_SHOT].speed = 10 * FRACUNIT;
        }
        self.prev_skill_for_fast = skill;
        for i in 0..MAXPLAYERS {
            self.players[i].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demo.playback = false;
        self.am.active = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let skyname = if self.gamemode == GameMode::Commercial {
            if map < 12 {
                "SKY1"
            } else if map < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match episode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.check_texture_num_for_name(skyname).max(0);
        self.do_load_level();
    }

    pub fn do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        self.gamestate = GameState::Level;
        self.wipe_requested = true;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; MAXPLAYERS];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.input.clear();
        self.paused = false;
        self.turbodetected = [false; MAXPLAYERS];
    }

    /// Chapter 03 §3.
    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for i in 0..MAXPLAYERS {
            let p = &mut self.players[i];
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
            p.mo = None;
            p.attacker = None;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.s_start();
        self.thinkers.clear();
        self.mobjs.clear();
        self.movers.clear();
        let name = if self.gamemode == GameMode::Commercial {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        };
        let tex = &self.tex;
        let firstflat = self.firstflat as i32;
        let wad = &self.wad;
        let tf = |n: &[u8]| -> Result<i32, String> {
            let s = wad::name_to_string(n);
            let i = tex.check_num(&s);
            if i < 0 {
                Err(format!("R_TextureNumForName: {} not found", s))
            } else {
                Ok(i)
            }
        };
        let ff = |n: &[u8]| -> Result<i32, String> {
            match wad.check_raw(n) {
                Some(l) => Ok(l as i32 - firstflat),
                None => Err(format!("R_FlatNumForName: {} not found", wad::name_to_string(n))),
            }
        };
        let lk = TexLookup { tex: &tf, flat: &ff };
        match MapData::load(&self.wad, &name, &lk) {
            Ok(m) => self.map = m,
            Err(e) => super::mobj::fatal_error(e),
        }
        self.leveltime = 0;
        self.bodyqueslot = 0;
        self.bodyque = vec![None; 32];
        self.deathmatchstarts.clear();
        self.level_loaded = true;
        let things = self.map.things.clone();
        for t in things.iter() {
            self.spawn_map_thing(t);
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i, true);
                }
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
        self.am_level_init();
        self.known_reset();
        self.brain = enemy::BrainState { easy: self.brain.easy, ..Default::default() };
    }

    pub fn do_new_game(&mut self) {
        self.demo.playback = false;
        self.demo.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..MAXPLAYERS {
            self.playeringame[i] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    /// Asks for a new game (menu, cheat).
    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    // ------------------------------------------------------------ rebirth (chapter 01 §5, chapter 04 §7)

    fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[pn].mo {
            self.mobjs[mo].player = None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(pn, false);
            return;
        }
        let own = self.playerstarts[pn];
        if self.check_spot(pn, &own) {
            self.spawn_player(&own);
            return;
        }
        for i in 0..MAXPLAYERS {
            let mut s = self.playerstarts[i];
            if self.check_spot(pn, &s) {
                s.kind = pn as i16 + 1;
                self.spawn_player(&s);
                return;
            }
        }
        self.spawn_player(&own);
    }

    fn check_spot(&mut self, pn: usize, mthing: &MapThing) -> bool {
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let Some(old) = self.players[pn].mo else {
            for i in 0..pn {
                if !self.playeringame[i] {
                    continue;
                }
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m].x == x && self.mobjs[m].y == y {
                        return false;
                    }
                }
            }
            return true;
        };
        if !self.check_position(old, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            if let Some(b) = self.bodyque[self.bodyqueslot % 32] {
                self.remove_mobj(b);
            }
        }
        self.bodyque[self.bodyqueslot % 32] = Some(old);
        self.bodyqueslot += 1;
        let ss = self.map.point_in_subsector(x, y);
        let sec = self.map.subsectors[ss].sector;
        let idx = ((mthing.angle as i32) / 45).rem_euclid(8) as usize;
        let (dx, dy) = TFOG_SHIFT[idx];
        let fz = self.map.sectors[sec].floorheight;
        let mo = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fz, mt::TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound_mobj(mo, data::sfx::TELEPT);
        }
        true
    }

    fn deathmatch_spawn_player(&mut self, pn: usize, loading: bool) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            super::mobj::fatal_error(format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = (self.rng.p_random() as usize) % selections;
            let mut s = self.deathmatchstarts[i];
            if self.check_spot(pn, &s) {
                s.kind = pn as i16 + 1;
                self.deathmatchstarts[i] = s;
                self.spawn_player(&s);
                return;
            }
        }
        if self.playerstart_known[pn] {
            let s = self.playerstarts[pn];
            self.spawn_player(&s);
        } else if loading {
            super::mobj::fatal_error(format!("No start for player {}", pn + 1));
        }
    }

    // ------------------------------------------------------------ finishing levels (chapter 01 §6)

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.gamemode == GameMode::Commercial && self.wad.check("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let p = &mut self.players[i];
                p.powers = [0; NUMPOWERS];
                p.cards = [false; NUMCARDS];
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
                if let Some(mo) = p.mo {
                    self.mobjs[mo].flags &= !MF_SHADOW;
                }
            }
        }
        if self.am.active {
            self.am_stop();
        }
        if self.gamemode != GameMode::Commercial {
            if self.gamemap == 8 {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for i in 0..MAXPLAYERS {
                    self.players[i].didsecret = true;
                }
            }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.gamemode == GameMode::Commercial {
            if self.secretexit {
                match self.gamemap {
                    15 => self.wminfo.next = 30,
                    31 => self.wminfo.next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => self.wminfo.next = 15,
                    _ => self.wminfo.next = self.gamemap,
                }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode {
                1 => self.wminfo.next = 3,
                2 => self.wminfo.next = 5,
                3 => self.wminfo.next = 6,
                4 => self.wminfo.next = 2,
                _ => {}
            }
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = if self.gamemode == GameMode::Commercial {
            let m = self.gamemap - 1;
            if (0..32).contains(&m) {
                35 * CPARS[m as usize]
            } else if m == 32 {
                -168538955
            } else {
                0
            }
        } else if self.gameepisode < 4 {
            let e = self.gameepisode.clamp(0, 3) as usize;
            let m = self.gamemap.clamp(0, 9) as usize;
            35 * PARS[e][m]
        } else {
            let m = self.gamemap;
            if (0..32).contains(&m) {
                35 * CPARS[m as usize]
            } else {
                0
            }
        };
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer {
                in_game: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
            };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.am.active = false;
        self.wi_start();
    }

    /// The intermission ends (chapter 01 §6.4).
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.gamemode == GameMode::Commercial {
            match self.gamemap {
                15 | 31 => {
                    if self.secretexit {
                        self.f_start_finale();
                    }
                }
                6 | 11 | 20 | 30 => self.f_start_finale(),
                _ => {}
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ------------------------------------------------------------ title loop (chapter 01 §7)

    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.title.demosequence = -1;
        self.title.advancedemo = true;
    }

    pub fn page_ticker(&mut self) {
        self.title.pagetic -= 1;
        if self.title.pagetic < 0 {
            self.title.advancedemo = true;
        }
    }

    fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.title.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let steps = if self.gameversion == GameVersion::Ultimate || self.gameversion == GameVersion::Final { 7 } else { 6 };
        self.title.demosequence = (self.title.demosequence + 1) % steps;
        let commercial = self.gamemode == GameMode::Commercial;
        match self.title.demosequence {
            0 => {
                self.title.pagetic = if commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.title.pagename = "TITLEPIC".into();
                self.change_music(if commercial { data::mus::DM2TTL } else { data::mus::INTRO }, false);
            }
            1 => self.defered_play_demo("DEMO1"),
            2 => {
                self.title.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.title.pagename = "CREDIT".into();
            }
            3 => self.defered_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if commercial {
                    self.title.pagetic = 35 * 11;
                    self.title.pagename = "TITLEPIC".into();
                    self.change_music(data::mus::DM2TTL, false);
                } else {
                    self.title.pagetic = 200;
                    self.title.pagename =
                        if self.gameversion >= GameVersion::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defered_play_demo("DEMO3"),
            6 => self.defered_play_demo("DEMO4"),
            _ => {}
        }
    }

    pub fn defered_play_demo(&mut self, name: &str) {
        self.demo.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }
}

pub const BACKUPTICS: usize = 128;

fn name_for_lump(name: &str) -> String {
    let base = std::path::Path::new(name)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| name.to_string());
    let b = if base.to_ascii_lowercase().ends_with(".lmp") { base[..base.len() - 4].to_string() } else { base };
    b.to_ascii_uppercase()
}

#[allow(unused)]
fn _unused() {
    let _ = st::PLAYER;
}
