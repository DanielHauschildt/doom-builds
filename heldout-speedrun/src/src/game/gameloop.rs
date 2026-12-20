//! Game flow (chapter 01): start-up, input, commands, pending changes,
//! new games, levels, exits, the title loop.
use super::*;
use crate::game::event::*;
use crate::game::tables::*;
use crate::game::mobj::{MT_TFOG, MT_BRUISERSHOT, MT_HEADSHOT, MT_TROOPSHOT};
use crate::game::sound::sfx;
use crate::game::tables::MUSIC_NAMES;
use std::collections::VecDeque;

pub const NUMKEYS: usize = 256;

/// Held controls and the state of command making (§2).
#[derive(Clone)]
pub struct Input {
    pub gamekeydown: [bool; NUMKEYS],
    pub mousebuttons: [bool; 8],
    pub mousex: i32,
    pub mousey: i32,
    pub joybuttons: [bool; 8],
    pub joyxmove: i32,
    pub joyymove: i32,
    pub joystrafemove: i32,
    pub turnheld: i32,
    pub dclicktime: i32,
    pub dclickstate: bool,
    pub dclicks: i32,
    pub dclicktime2: i32,
    pub dclickstate2: bool,
    pub dclicks2: i32,
    pub next_weapon: i32,
    pub carry: i16,
    pub lowres_turn: bool,
    /// commands made and not yet used (at most 3)
    pub localcmds: VecDeque<TicCmd>,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
    pub ticdup: i32,
}

impl Default for Input {
    fn default() -> Self {
        Input {
            gamekeydown: [false; NUMKEYS],
            mousebuttons: [false; 8],
            mousex: 0,
            mousey: 0,
            joybuttons: [false; 8],
            joyxmove: 0,
            joyymove: 0,
            joystrafemove: 0,
            turnheld: 0,
            dclicktime: 0,
            dclickstate: false,
            dclicks: 0,
            dclicktime2: 0,
            dclickstate2: false,
            dclicks2: 0,
            next_weapon: 0,
            carry: 0,
            lowres_turn: false,
            localcmds: VecDeque::new(),
            forwardmove: [0x19, 0x32],
            sidemove: [0x18, 0x28],
            ticdup: 1,
        }
    }
}

const ANGLETURN: [i32; 3] = [640, 1280, 320];
const SLOWTURNTICS: i32 = 6;

const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150,
    150, 300, 330, 420, 300, 180, 120, 30,
];

fn key_ok(k: i32) -> bool {
    k >= 0 && (k as usize) < NUMKEYS
}

pub fn music_index(name: &str) -> i32 {
    MUSIC_NAMES.iter().position(|n| n.eq_ignore_ascii_case(name)).map(|i| i as i32).unwrap_or(-1)
}

/// Search for the game file (§1.3).
fn find_iwad(args: &Args) -> String {
    let mut dirs: Vec<String> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.to_string_lossy().into_owned());
        }
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d);
    }
    if let Ok(p) = std::env::var("DOOMWADPATH") {
        for d in p.split(':') {
            if !d.is_empty() {
                dirs.push(d.into());
            }
        }
    }
    for d in ["/usr/share/games/doom", "/usr/local/share/games/doom", "/usr/share/doom", "/usr/local/share/doom"] {
        dirs.push(d.into());
    }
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
        fatal(&format!("IWAD file '{}' not found!", name));
    }
    let names = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad",
        "freedoom2.wad", "freedoom1.wad", "freedm.wad"];
    for d in &dirs {
        for n in names {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
    }
    fatal("Game mode indeterminate.  No IWAD file was found.");
}

pub fn default_config_path() -> String {
    if let Ok(x) = std::env::var("XDG_CONFIG_HOME") {
        if !x.is_empty() {
            return format!("{}/ghostrun/default.cfg", x);
        }
    }
    if let Ok(h) = std::env::var("HOME") {
        return format!("{}/.config/ghostrun/default.cfg", h);
    }
    "default.cfg".into()
}

impl Game {
    /// Start of the program up to the choice of the beginning (§1.1 steps 1-3).
    pub fn new(args: Args) -> Game {
        let config_path = args.value("-config").unwrap_or_else(default_config_path);
        let cfg = config::Config::load(&config_path);
        let iwad_path = find_iwad(&args);
        let iwad_name = std::path::Path::new(&iwad_path)
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let mut wad = Wad::default();
        if let Err(e) = wad.add_file(&iwad_path) {
            fatal(&e);
        }
        let mut g = Game::blank(args, wad, cfg);
        g.iwad_name = iwad_name;
        g.iwad_path = iwad_path;
        g.config_path = config_path;
        g.identify_version();
        g.apply_version_patches();
        // added files (§1.4)
        let files = g.args.values("-file");
        for f in &files {
            if g.mode == GameMode::Shareware {
                fatal("You cannot -file with the shareware version. Register!");
            }
            if let Err(e) = g.wad.add_file(f) {
                fatal(&e);
            }
            g.modified_files = true;
        }
        if g.mode == GameMode::Registered && !files.is_empty() {
            let names = ["e2m1", "e2m2", "e2m3", "e2m4", "e2m5", "e2m6", "e2m7", "e2m8", "e2m9", "e3m1", "e3m3", "e3m4",
                "e3m5", "e3m6", "e3m7", "e3m8", "e3m9", "dphoof", "bfgga0", "heada1", "cybra1", "spida1d1"];
            for n in names {
                if g.wad.check_num(n).is_none() {
                    fatal("\nThis is not the registered version.");
                }
            }
        }
        // patches named on the command line (chapter 15)
        for f in g.args.values("-deh") {
            match std::fs::read(&f) {
                Ok(d) => {
                    let nc = !g.args.has("-nocheats");
                    crate::game::dehacked::apply_dehacked(&mut g.info, &d, nc);
                    g.modified_files = true;
                }
                Err(_) => fatal(&format!("Couldn't open dehacked file {}", f)),
            }
        }
        // the recording named on the command line is an added lump
        for opt in ["-playdemo", "-timedemo"] {
            if let Some(name) = g.args.value(opt) {
                let file = if name.to_ascii_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
                if std::path::Path::new(&file).is_file() {
                    let _ = g.wad.add_file(&file);
                }
                break;
            }
        }
        g.tex = Textures::init(&g.wad);
        g.texturetranslation = (0..g.tex.textures.len() as i32 + 1).collect();
        g.flattranslation = (0..g.tex.numflats as i32 + 1).collect();
        g.textureheight = (0..g.tex.textures.len() as i32).map(|t| g.tex.height(t)).collect();
        g.skyflatnum = g.tex.flat_num(&g.wad, "F_SKY1");
        g.init_picanims();
        g.init_switch_list();
        g.sound.sfx_volume = g.cfg.sfx_volume;
        g.sound.music_volume = g.cfg.music_volume;
        let ch = g.cfg.snd_channels.max(1) as usize;
        g.set_channels(ch);
        g.read_options();
        g
    }

    fn blank(args: Args, wad: Wad, cfg: config::Config) -> Game {
        Game {
            info: Info::new(),
            wad,
            tex: Textures::default(),
            rng: Rng::default(),
            args,
            mode: GameMode::default(),
            version: GameVersion::default(),
            mission: GameMission::default(),
            iwad_name: String::new(),
            iwad_path: String::new(),
            modified_files: false,
            lvl: Level::default(),
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            ms: MapState::default(),
            shot: map::ShotState::default(),
            validcount: 1,
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            textureheight: Vec::new(),
            skyflatnum: 0,
            skytexture: 0,
            anims: Vec::new(),
            switchlist: Vec::new(),
            buttonlist: Default::default(),
            scrollers: Vec::new(),
            activeceilings: [None; 30],
            activeplats: [None; 30],
            level_timer: false,
            level_time_count: 0,
            bodyque: [None; 32],
            bodyqueslot: 0,
            itemrespawnque: Vec::new(),
            deathmatchstarts: Vec::new(),
            playerstarts: Default::default(),
            playerstart_set: [false; MAXPLAYERS],
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            players: Default::default(),
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            turbodetected: [false; MAXPLAYERS],
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            gameskill: 0,
            gameepisode: 1,
            gamemap: 1,
            d_skill: 0,
            d_episode: 0,
            d_map: 0,
            prevskill: 0,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            deathmatch: 0,
            netgame: false,
            solonet: false,
            timelimit: 0,
            turbo_scale: 100,
            paused: false,
            sendpause: false,
            sendsave: false,
            savegameslot: 0,
            savedescription: String::new(),
            loadgameslot: -1,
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
            nextmap_persist: 0,
            precache: true,
            nodrawers: false,
            timingdemo: false,
            singledemo: false,
            devparm: false,
            nocheats: false,
            demo: Default::default(),
            savegame_dir: String::new(),
            config_path: String::new(),
            quit_requested: false,
            demosequence: -1,
            pagetic: 0,
            pagename: String::new(),
            advancedemo: false,
            sound: Default::default(),
            ui: Default::default(),
            cheat: Default::default(),
            speedrun: Default::default(),
            cfg,
            wipe_request: false,
            input: Input::default(),
            exit_message: None,
            demo_starttime_ms: 0,
            clock_ms: 0,
            skill_from_args: false,
            screenshot_requested: false,
            starts_this_map: [false; MAXPLAYERS],
        }
    }

    /// Game, edition and version (chapter 16 §16.2).
    fn identify_version(&mut self) {
        let lname = self.iwad_name.to_ascii_lowercase();
        self.mission = match lname.as_str() {
            "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => GameMission::Doom2,
            "plutonia.wad" => GameMission::Plutonia,
            "tnt.wad" => GameMission::Tnt,
            "doom.wad" | "doom1.wad" | "freedoom1.wad" => GameMission::Doom,
            "chex.wad" => GameMission::Chex,
            "hacx.wad" => GameMission::Hacx,
            _ => {
                let mut m = None;
                for i in 0..self.wad.lumps.len() {
                    let n = self.wad.name(i);
                    if n.eq_ignore_ascii_case("MAP01") {
                        m = Some(GameMission::Doom2);
                        break;
                    }
                    if n.eq_ignore_ascii_case("E1M1") {
                        m = Some(GameMission::Doom);
                        break;
                    }
                }
                m.unwrap_or_else(|| fatal("Unknown or invalid IWAD file."))
            }
        };
        let has_not_first = |w: &Wad, n: &str| matches!(w.check_num(n), Some(i) if i > 0);
        self.mode = match self.mission {
            GameMission::Doom | GameMission::Chex => {
                if has_not_first(&self.wad, "E4M1") {
                    GameMode::Retail
                } else if has_not_first(&self.wad, "E3M1") {
                    GameMode::Registered
                } else {
                    GameMode::Shareware
                }
            }
            _ => GameMode::Commercial,
        };
        if self.mode == GameMode::Commercial {
            if let Some(p) = self.args.value("-pack") {
                self.mission = match p.to_ascii_lowercase().as_str() {
                    "doom2" => GameMission::Doom2,
                    "tnt" => GameMission::Tnt,
                    "plutonia" => GameMission::Plutonia,
                    _ => fatal(&format!("Invalid parameter - '{}'", p)),
                };
            }
        }
        let names = [("1.2", GameVersion::V12), ("1.5", GameVersion::V15), ("1.666", GameVersion::V1666),
            ("1.7", GameVersion::V17), ("1.8", GameVersion::V18), ("1.9", GameVersion::V19), ("hacx", GameVersion::Hacx),
            ("ultimate", GameVersion::Ultimate), ("final", GameVersion::Final), ("final2", GameVersion::Final2),
            ("chex", GameVersion::Chex)];
        if let Some(v) = self.args.value("-gameversion") {
            match names.iter().find(|(n, _)| *n == v) {
                Some((_, ver)) => self.version = *ver,
                None => {
                    eprintln!("Supported game versions:");
                    for (n, _) in names {
                        eprintln!("\t{}", n);
                    }
                    fatal(&format!("Unknown game version '{}'", v));
                }
            }
        } else {
            self.version = match self.mission {
                GameMission::Chex => GameVersion::Chex,
                GameMission::Hacx => GameVersion::Hacx,
                GameMission::Tnt | GameMission::Plutonia => GameVersion::Final,
                GameMission::Doom if self.mode == GameMode::Retail => GameVersion::Ultimate,
                _ => {
                    let mut v = GameVersion::V19;
                    for d in ["DEMO1", "DEMO2", "DEMO3"] {
                        if let Some(i) = self.wad.check_num(d) {
                            if i == 0 {
                                continue;
                            }
                            let data = self.wad.lump(i);
                            if data.is_empty() {
                                continue;
                            }
                            let found = match data[0] {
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
                }
            };
        }
        if self.version < GameVersion::Ultimate && self.mode == GameMode::Retail {
            self.mode = GameMode::Registered;
        }
        if self.version < GameVersion::Final && matches!(self.mission, GameMission::Tnt | GameMission::Plutonia) {
            self.mission = GameMission::Doom2;
        }
    }

    /// Options that set game values (§1.2).
    fn read_options(&mut self) {
        let a = &self.args;
        self.nomonsters = a.has("-nomonsters");
        self.respawnparm = a.has("-respawn");
        self.fastparm = a.has("-fast");
        self.devparm = a.has("-devparm");
        self.solonet = a.has("-solo-net");
        if a.has("-deathmatch") {
            self.deathmatch = 1;
        }
        if a.has("-altdeath") {
            self.deathmatch = if self.version == GameVersion::V12 { 1 } else { 2 };
        }
        self.nodrawers = a.has("-nodraw");
        if let Some(v) = a.value("-timer") {
            self.timelimit = v.trim().parse().unwrap_or(0);
        }
        if a.has("-avg") {
            self.timelimit = 20;
        }
        if let Some(i) = a.check("-turbo") {
            let scale = if i + 1 < a.words.len() { atoi(&a.words[i + 1]) } else { 200 };
            let scale = scale.clamp(10, 400);
            self.turbo_scale = scale;
            self.input.forwardmove[0] = 0x19 * scale / 100;
            self.input.forwardmove[1] = 0x32 * scale / 100;
            self.input.sidemove[0] = 0x18 * scale / 100;
            self.input.sidemove[1] = 0x28 * scale / 100;
        }
        if let Some(v) = a.value("-dup") {
            let n = atoi(&v);
            if n < 1 {
                fatal("Invalid -dup value");
            }
            self.input.ticdup = n.min(9);
        }
        self.input.lowres_turn = a.has("-shorttics");
        self.savegame_dir = a.value("-savedir").unwrap_or_else(|| ".".into());
        if self.solonet {
            self.netgame = true;
        }
    }

    /// The starting values of the new game (§1.1 step 5 defaults).
    pub fn start_from_args(&mut self) {
        let mut skill = 2;
        let mut episode = 1;
        let mut map = 1;
        let mut autostart = false;
        if let Some(v) = self.args.value("-skill") {
            skill = v.bytes().next().map(|c| c as i32 - b'1' as i32).unwrap_or(2);
            autostart = true;
        }
        if let Some(v) = self.args.value("-episode") {
            episode = v.bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1);
            map = 1;
            autostart = true;
        }
        if let Some(i) = self.args.check("-warp") {
            if i + 1 < self.args.words.len() {
                if self.mode == GameMode::Commercial {
                    map = atoi(&self.args.words[i + 1]);
                } else {
                    episode = self.args.words[i + 1].bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1);
                    map = 1;
                    if i + 2 < self.args.words.len() && !self.args.words[i + 2].starts_with('-') {
                        map = self.args.words[i + 2].bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1);
                    }
                }
                autostart = true;
            }
        }
        self.skill_from_args = autostart;
        let record = self.args.value("-record");
        if let Some(r) = &record {
            self.record_demo(r);
            autostart = true;
        }
        if let Some(name) = self.args.value("-playdemo") {
            self.singledemo = true;
            self.defer_play_demo(&name);
            return;
        }
        if let Some(name) = self.args.value("-timedemo") {
            self.timingdemo = true;
            self.defer_play_demo(&name);
            return;
        }
        if let Some(v) = self.args.value("-loadgame") {
            let slot = atoi(&v);
            self.request_load_game(slot);
        } else if autostart || self.netgame {
            self.init_new(skill, episode, map);
        } else {
            self.start_title();
        }
        if record.is_some() {
            self.begin_recording();
        }
    }

    // ------------------------------------------------------------------
    // Input (§2.2)

    /// Hand one report to whoever takes it first.
    pub fn responder(&mut self, ev: &Event) {
        if self.menu_responder(ev) {
            return;
        }
        if self.gamestate == GameState::Level {
            if let Event::KeyDown(k) = ev {
                if *k == self.cfg.key_spy && (self.singledemo || self.deathmatch == 0) {
                    loop {
                        self.displayplayer = (self.displayplayer + 1) % MAXPLAYERS;
                        if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                            break;
                        }
                    }
                    return;
                }
            }
        }
        if self.gameaction == GameAction::Nothing
            && !self.singledemo
            && (self.demo.playback || self.gamestate == GameState::DemoScreen)
        {
            let open = match ev {
                Event::KeyDown(_) => true,
                Event::Mouse { buttons, .. } => *buttons != 0,
                Event::Joystick { buttons, .. } => *buttons != 0,
                _ => false,
            };
            if open {
                self.menu_start_control_panel();
            }
            return;
        }
        if self.gamestate == GameState::Level {
            if self.hu_responder(ev) {
                return;
            }
            if let Event::KeyDown(k) = ev {
                if self.sr_restart_key(*k) {
                    return;
                }
                self.cheat_feed(*k);
            }
            if self.am_responder(ev) {
                return;
            }
        }
        if self.gamestate == GameState::Finale && self.f_responder(ev) {
            return;
        }
        match *ev {
            Event::KeyDown(k) => {
                if k == self.cfg.key_pause {
                    self.sendpause = true;
                    return;
                }
                if k == self.cfg.key_prevweapon {
                    self.input.next_weapon = -1;
                } else if k == self.cfg.key_nextweapon {
                    self.input.next_weapon = 1;
                }
                if key_ok(k) {
                    self.input.gamekeydown[k as usize] = true;
                }
            }
            Event::KeyUp(k) => {
                if key_ok(k) {
                    self.input.gamekeydown[k as usize] = false;
                }
            }
            Event::Mouse { buttons, dx, dy } => {
                let prev = self.input.mousebuttons;
                for i in 0..8 {
                    self.input.mousebuttons[i] = buttons & (1 << i) != 0;
                }
                let pb = self.cfg.mouseb_prevweapon;
                let nb = self.cfg.mouseb_nextweapon;
                if (0..8).contains(&pb) && self.input.mousebuttons[pb as usize] && !prev[pb as usize] {
                    self.input.next_weapon = -1;
                } else if (0..8).contains(&nb) && self.input.mousebuttons[nb as usize] && !prev[nb as usize] {
                    self.input.next_weapon = 1;
                }
                let s = self.cfg.mouse_sensitivity + 5;
                self.input.mousex = dx * s / 10;
                self.input.mousey = dy * s / 10;
            }
            Event::Joystick { buttons, x, y, strafe } => {
                let prev = self.input.joybuttons;
                for i in 0..8 {
                    self.input.joybuttons[i] = buttons & (1 << i) != 0;
                }
                let pb = self.cfg.joyb_prevweapon;
                let nb = self.cfg.joyb_nextweapon;
                if (0..8).contains(&pb) && self.input.joybuttons[pb as usize] && !prev[pb as usize] {
                    self.input.next_weapon = -1;
                } else if (0..8).contains(&nb) && self.input.joybuttons[nb as usize] && !prev[nb as usize] {
                    self.input.next_weapon = 1;
                }
                self.input.joyxmove = x;
                self.input.joyymove = y;
                self.input.joystrafemove = strafe;
            }
            Event::Quit => {}
        }
    }

    fn key_held(&self, k: i32) -> bool {
        key_ok(k) && self.input.gamekeydown[k as usize]
    }
    fn mb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.input.mousebuttons[b as usize]
    }
    fn jb(&self, b: i32) -> bool {
        (0..8).contains(&b) && self.input.joybuttons[b as usize]
    }

    fn weapon_selectable(&self, w: i32) -> bool {
        let p = &self.players[self.consoleplayer];
        if w == WP_SUPERSHOTGUN && !self.is_doom2() {
            return false;
        }
        if (w == WP_PLASMA || w == WP_BFG) && self.mode == GameMode::Shareware {
            return false;
        }
        if !p.weaponowned[w as usize] {
            return false;
        }
        if w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0 {
            return false;
        }
        true
    }

    /// §2.6
    fn next_weapon_num(&self, dir: i32) -> i32 {
        const ORDER: [(i32, i32); 9] = [(WP_FIST, WP_FIST), (WP_CHAINSAW, WP_FIST), (WP_PISTOL, WP_PISTOL),
            (WP_SHOTGUN, WP_SHOTGUN), (WP_SUPERSHOTGUN, WP_SHOTGUN), (WP_CHAINGUN, WP_CHAINGUN),
            (WP_MISSILE, WP_MISSILE), (WP_PLASMA, WP_PLASMA), (WP_BFG, WP_BFG)];
        let p = &self.players[self.consoleplayer];
        let w = if p.pendingweapon == WP_NOCHANGE { p.readyweapon } else { p.pendingweapon };
        let mut i = ORDER.iter().position(|o| o.0 == w).unwrap_or(0) as i32;
        let start = i;
        loop {
            i = (i + dir + 9) % 9;
            if i == start || self.weapon_selectable(ORDER[i as usize].0) {
                break;
            }
        }
        ORDER[i as usize].1
    }

    /// G_BuildTiccmd (§2.5)
    pub fn build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let c = self.cfg.clone();
        let strafe = self.key_held(c.key_strafe) || self.mb(c.mouseb_strafe) || self.jb(c.joyb_strafe);
        let speed = (c.joyb_speed >= 20 || self.key_held(c.key_speed) || self.jb(c.joyb_speed) || self.mb(c.mouseb_speed))
            as usize;
        let ticdup = self.input.ticdup;
        let mut forward = 0i32;
        let mut side = 0i32;
        let right = self.key_held(c.key_right) || self.mb(c.mouseb_turnright);
        let left = self.key_held(c.key_left) || self.mb(c.mouseb_turnleft);
        if self.input.joyxmove != 0 || right || left {
            self.input.turnheld += ticdup;
        } else {
            self.input.turnheld = 0;
        }
        let tspeed = if self.input.turnheld < SLOWTURNTICS { 2 } else { speed };
        let fm = self.input.forwardmove;
        let sm = self.input.sidemove;
        let mut angleturn: i32 = 0;
        if strafe {
            if right {
                side += sm[speed];
            }
            if left {
                side -= sm[speed];
            }
            if self.input.joyxmove > 0 {
                side += sm[speed];
            }
            if self.input.joyxmove < 0 {
                side -= sm[speed];
            }
        } else {
            if right {
                angleturn -= ANGLETURN[tspeed];
            }
            if left {
                angleturn += ANGLETURN[tspeed];
            }
            if self.input.joyxmove > 0 {
                angleturn -= ANGLETURN[tspeed];
            }
            if self.input.joyxmove < 0 {
                angleturn += ANGLETURN[tspeed];
            }
        }
        if self.key_held(c.key_up) {
            forward += fm[speed];
        }
        if self.key_held(c.key_down) {
            forward -= fm[speed];
        }
        if self.input.joyymove < 0 {
            forward += fm[speed];
        }
        if self.input.joyymove > 0 {
            forward -= fm[speed];
        }
        if self.key_held(c.key_strafeleft) || self.jb(c.joyb_strafeleft) || self.mb(c.mouseb_strafeleft)
            || self.input.joystrafemove < 0
        {
            side -= sm[speed];
        }
        if self.key_held(c.key_straferight) || self.jb(c.joyb_straferight) || self.mb(c.mouseb_straferight)
            || self.input.joystrafemove > 0
        {
            side += sm[speed];
        }
        cmd.chatchar = self.hu_dequeue_chat_char();
        if self.key_held(c.key_fire) || self.mb(c.mouseb_fire) || self.jb(c.joyb_fire) {
            cmd.buttons |= BT_ATTACK;
        }
        if self.key_held(c.key_use) || self.jb(c.joyb_use) || self.mb(c.mouseb_use) {
            cmd.buttons |= BT_USE;
            self.input.dclicks = 0;
        }
        if self.gamestate == GameState::Level && self.input.next_weapon != 0 {
            let w = self.next_weapon_num(self.input.next_weapon);
            cmd.buttons |= BT_CHANGE;
            cmd.buttons |= (w as u8) << BT_WEAPONSHIFT;
        } else {
            for i in 0..8 {
                if self.key_held(c.key_weapons[i]) {
                    cmd.buttons |= BT_CHANGE;
                    cmd.buttons |= (i as u8) << BT_WEAPONSHIFT;
                    break;
                }
            }
        }
        self.input.next_weapon = 0;
        if self.mb(c.mouseb_forward) {
            forward += fm[speed];
        }
        if self.mb(c.mouseb_backward) {
            forward -= fm[speed];
        }
        if c.dclick_use != 0 {
            let inp = &mut self.input;
            let fwd = (0..8).contains(&c.mouseb_forward) && inp.mousebuttons[c.mouseb_forward as usize];
            if fwd != inp.dclickstate && inp.dclicktime > 1 {
                inp.dclickstate = fwd;
                if inp.dclickstate {
                    inp.dclicks += 1;
                }
                if inp.dclicks == 2 {
                    cmd.buttons |= BT_USE;
                    inp.dclicks = 0;
                } else {
                    inp.dclicktime = 0;
                }
            } else {
                inp.dclicktime += ticdup;
                if inp.dclicktime > 20 {
                    inp.dclicks = 0;
                    inp.dclickstate = false;
                }
            }
            let bstrafe = ((0..8).contains(&c.mouseb_strafe) && inp.mousebuttons[c.mouseb_strafe as usize])
                || ((0..8).contains(&c.joyb_strafe) && inp.joybuttons[c.joyb_strafe as usize]);
            if bstrafe != inp.dclickstate2 && inp.dclicktime2 > 1 {
                inp.dclickstate2 = bstrafe;
                if inp.dclickstate2 {
                    inp.dclicks2 += 1;
                }
                if inp.dclicks2 == 2 {
                    cmd.buttons |= BT_USE;
                    inp.dclicks2 = 0;
                } else {
                    inp.dclicktime2 = 0;
                }
            } else {
                inp.dclicktime2 += ticdup;
                if inp.dclicktime2 > 20 {
                    inp.dclicks2 = 0;
                    inp.dclickstate2 = false;
                }
            }
        }
        forward += self.input.mousey;
        if strafe {
            side += self.input.mousex * 2;
        } else {
            angleturn -= self.input.mousex * 8;
        }
        self.input.mousex = 0;
        self.input.mousey = 0;
        let maxplmove = fm[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = angleturn as i16;
        if self.sendpause {
            self.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if self.sendsave {
            self.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((self.savegameslot as u8) << BTS_SAVESHIFT);
        }
        if self.input.lowres_turn || self.demo.recording {
            let desired = cmd.angleturn.wrapping_add(self.input.carry);
            cmd.angleturn = (desired.wrapping_add(128) as u16 & 0xff00) as i16;
            self.input.carry = desired.wrapping_sub(cmd.angleturn);
        }
        cmd
    }

    // ------------------------------------------------------------------
    // One tic (§3.1)

    /// Make one command for this time step (§3.5) if fewer than 3 wait.
    pub fn make_command(&mut self) {
        self.menu_ticker();
        if self.input.localcmds.len() > 2 {
            return;
        }
        let cmd = self.build_ticcmd();
        self.input.localcmds.push_back(cmd);
    }

    pub fn commands_waiting(&self) -> usize {
        self.input.localcmds.len()
    }

    /// G_Ticker plus the title loop's step (§3.1).
    pub fn ticker(&mut self) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => self.do_load_game(),
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => {
                    self.gameaction = GameAction::Nothing;
                    self.f_start();
                }
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.screenshot_requested = true;
                    self.message(self.consoleplayer, self.text("screenshot"));
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
        }
        let local = self.input.localcmds.pop_front().unwrap_or_default();
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            if i == self.consoleplayer {
                let mut c = local;
                c.consistancy = self.players[i].cmd.consistancy;
                self.players[i].cmd = c;
            }
            if self.demo.playback {
                self.read_demo_ticcmd(i);
            }
            if self.demo.recording {
                self.write_demo_ticcmd(i);
            }
            if !self.playeringame[i] {
                continue;
            }
            if self.players[i].cmd.forwardmove as i32 > 50 {
                self.turbodetected[i] = true;
            }
            if (self.gametic & 31) == 0 && ((self.gametic >> 5) % MAXPLAYERS as i32) as usize == i && self.turbodetected[i]
            {
                let name = self.text(&format!("chat player {}", i));
                let msg = self.text("turbo").replace("%s", &name);
                self.message(self.consoleplayer, msg);
                self.turbodetected[i] = false;
            }
        }
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        self.pause_music(self.paused);
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            self.savedescription = self.text("save name in network game");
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
                self.level_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic += 1;
    }

    // ------------------------------------------------------------------
    // Games and levels (§4)

    /// G_InitNew (§4.1)
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        let mut skill = skill;
        let mut episode = episode;
        let mut map = map;
        if self.paused {
            self.paused = false;
            self.pause_music(false);
        }
        if skill > 4 {
            skill = 4;
        }
        if self.version >= GameVersion::Ultimate {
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
        if episode > 1 && self.mode == GameMode::Shareware {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && self.mode != GameMode::Commercial {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in 477..=489 {
                self.info.states[i].tics >>= 1;
            }
            self.info.mobjinfo[MT_BRUISERSHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[MT_HEADSHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[MT_TROOPSHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in 477..=489 {
                self.info.states[i].tics <<= 1;
            }
            self.info.mobjinfo[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.info.mobjinfo[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.info.mobjinfo[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        for p in self.players.iter_mut() {
            p.playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demo.playback = false;
        self.am_stop_new_game();
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.choose_sky();
        self.sr_new_game();
        self.do_load_level();
    }

    fn choose_sky(&mut self) {
        let name = if self.mode == GameMode::Commercial {
            if self.gamemap < 12 {
                "SKY1"
            } else if self.gamemap < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match self.gameepisode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.tex.texture_num(name);
    }

    /// G_DoLoadLevel (§4.2)
    pub fn do_load_level(&mut self) {
        if self.mode == GameMode::Commercial && matches!(self.version, GameVersion::Final2 | GameVersion::Chex) {
            self.choose_sky();
        }
        self.levelstarttic = self.gametic;
        self.gamestate = GameState::Level;
        self.wipe_request = true;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; MAXPLAYERS];
        }
        self.turbodetected = [false; MAXPLAYERS];
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.input.gamekeydown = [false; NUMKEYS];
        self.input.joyxmove = 0;
        self.input.joyymove = 0;
        self.input.joystrafemove = 0;
        self.input.mousex = 0;
        self.input.mousey = 0;
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
        self.input.mousebuttons = [false; 8];
        self.input.joybuttons = [false; 8];
        self.sr_level_start();
    }

    /// G_DeferedInitNew
    pub fn defer_new_game(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    /// G_DoNewGame (§4.3)
    fn do_new_game(&mut self) {
        self.demo.playback = false;
        self.demo.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame[1] = false;
        self.playeringame[2] = false;
        self.playeringame[3] = false;
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    /// G_PlayerReborn (chapter 04 §7.4)
    pub fn player_reborn(&mut self, pn: usize) {
        let old = &self.players[pn];
        let frags = old.frags;
        let (k, it, s) = (old.killcount, old.itemcount, old.secretcount);
        let mut p = Player::default();
        p.frags = frags;
        p.killcount = k;
        p.itemcount = it;
        p.secretcount = s;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PlayerState::Live;
        p.health = self.info.initial_health;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST as usize] = true;
        p.weaponowned[WP_PISTOL as usize] = true;
        p.ammo[0] = self.info.initial_bullets;
        p.maxammo = [200, 50, 300, 50];
        self.players[pn] = p;
    }

    /// G_CheckSpot (chapter 04 §7.2, §7.3)
    fn check_spot(&mut self, pn: usize, mt: MapThing) -> bool {
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let Some(body) = self.players[pn].mo else {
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
        if !self.check_position(body, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            if let Some(old) = self.bodyque[self.bodyqueslot % 32] {
                self.remove_mobj(old);
            }
        }
        self.bodyque[self.bodyqueslot % 32] = Some(body);
        self.bodyqueslot += 1;
        let ss = self.lvl.point_in_subsector(x, y);
        let fz = self.lvl.sectors[self.lvl.subsectors[ss].sector].floorheight;
        const SHIFT: [(i32, i32); 8] = [(1310700, 500), (926460, 927160), (-500, 1310700), (-927160, 926460),
            (500, 876761216), (1311720, -1309700), (500, 500), (927160, 1311720)];
        let oct = (ANG45.wrapping_mul((mt.angle as i32 / 45) as u32) >> 29) as usize;
        let (dx, dy) = SHIFT[oct];
        let fog = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fz, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound(Some(fog), sfx("telept"));
        }
        true
    }

    /// G_DeathMatchSpawnPlayer (chapter 04 §7.3). Returns whether a body was made.
    fn deathmatch_spawn_player(&mut self, pn: usize, loading: bool) -> bool {
        let n = self.deathmatchstarts.len();
        if n < 4 {
            fatal(&format!("Only {} deathmatch spots, 4 required", n));
        }
        for _ in 0..20 {
            let i = self.p_random() as usize % n;
            let mt = self.deathmatchstarts[i];
            if self.check_spot(pn, mt) {
                self.deathmatchstarts[i].ty = pn as i16 + 1;
                let mt = self.deathmatchstarts[i];
                self.spawn_player(mt);
                return true;
            }
        }
        if self.playerstart_set[pn] {
            let mt = self.playerstarts[pn];
            self.spawn_player(mt);
            return true;
        }
        if loading {
            fatal(&format!("Player {} start missing", pn + 1));
        }
        false
    }

    /// G_DoReborn (§5.1)
    fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(m) = self.players[pn].mo {
            self.mobjs[m].player = None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(pn, false);
            return;
        }
        let own = self.playerstarts[pn];
        if self.check_spot(pn, own) {
            self.spawn_player(own);
            return;
        }
        for i in 0..MAXPLAYERS {
            let mut mt = self.playerstarts[i];
            if self.check_spot(pn, mt) {
                mt.ty = pn as i16 + 1;
                self.spawn_player(mt);
                return;
            }
        }
        self.spawn_player(own);
    }

    /// Players in deathmatch get their bodies while the level loads.
    pub fn deathmatch_spawn_all(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.players[i].mo = None;
                self.deathmatch_spawn_player(i, true);
            }
        }
    }

    // ------------------------------------------------------------------
    // Exits (§6)

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.mode == GameMode::Commercial && self.wad.check_num("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    fn player_finish_level(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.powers = [0; NUMPOWERS];
        p.cards = [false; NUMCARDS];
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
        if let Some(m) = p.mo {
            self.mobjs[m].flags &= !MF_SHADOWED;
        }
    }

    /// G_DoCompleted (§6.2)
    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.sr_level_completed();
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        self.am_stop();
        if self.mode != GameMode::Commercial {
            let last = if self.version == GameVersion::Chex { 5 } else { 8 };
            if self.gamemap == last || self.gamemap == 8 {
                if self.gamemap == last {
                    self.gameaction = GameAction::Victory;
                    return;
                }
            }
            if self.gamemap == 9 {
                for p in self.players.iter_mut() {
                    p.didsecret = true;
                }
            }
        }
        let w = &mut self.wminfo;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = self.gameepisode - 1;
        w.last = self.gamemap - 1;
        if self.mode == GameMode::Commercial {
            if self.secretexit {
                match self.gamemap {
                    15 => w.next = 30,
                    31 => w.next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => w.next = 15,
                    _ => w.next = self.gamemap,
                }
            }
        } else if self.secretexit {
            w.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode {
                1 => w.next = 3,
                2 => w.next = 5,
                3 => w.next = 6,
                4 => w.next = 2,
                _ => {}
            }
        } else {
            w.next = self.gamemap;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.maxfrags = 0;
        w.partime = if self.mode == GameMode::Commercial {
            let m = self.gamemap;
            if (1..=32).contains(&m) {
                35 * CPARS[m as usize - 1]
            } else if m == 33 {
                -168538955
            } else {
                0
            }
        } else if self.version == GameVersion::Chex && self.gameepisode == 1 && (1..=5).contains(&self.gamemap) {
            35 * [120, 360, 480, 200, 360][self.gamemap as usize - 1]
        } else if (1..=3).contains(&self.gameepisode) {
            35 * PARS[self.gameepisode as usize][self.gamemap as usize]
        } else {
            let m = self.gamemap as usize;
            if m < 32 {
                35 * CPARS[m]
            } else {
                0
            }
        };
        w.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            w.plyr[i].in_game = self.playeringame[i];
            w.plyr[i].skills = p.killcount;
            w.plyr[i].sitems = p.itemcount;
            w.plyr[i].ssecret = p.secretcount;
            w.plyr[i].stime = self.leveltime;
            w.plyr[i].frags = p.frags;
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.wi_start();
    }

    /// G_WorldDone: the intermission has ended (§6.4).
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.mode == GameMode::Commercial {
            let m = self.gamemap;
            let text = match m {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if text {
                self.f_start();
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

    // ------------------------------------------------------------------
    // Title loop (§7)

    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advance_demo();
    }

    pub fn advance_demo(&mut self) {
        self.advancedemo = true;
    }

    fn page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.advance_demo();
        }
    }

    fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if matches!(self.version, GameVersion::Ultimate | GameVersion::Final) { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let doom2 = self.mode == GameMode::Commercial;
        match self.demosequence {
            0 => {
                self.pagetic = if doom2 { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                let m = if doom2 { "dm2ttl" } else { "intro" };
                self.change_music(music_index(m), false);
            }
            1 => self.defer_play_demo("demo1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.defer_play_demo("demo2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if doom2 {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.change_music(music_index("dm2ttl"), false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version >= GameVersion::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defer_play_demo("demo3"),
            _ => self.defer_play_demo("demo4"),
        }
    }

    /// Music of the level (chapter 11 §5.2).
    pub fn level_music(&mut self) {
        let n = if self.mode == GameMode::Commercial {
            music_index("runnin") + self.gamemap - 1
        } else if self.gameepisode < 4 {
            music_index("e1m1") + (self.gameepisode - 1) * 9 + self.gamemap - 1
        } else {
            let t = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            match t.get((self.gamemap - 1) as usize) {
                Some(n) => music_index(n),
                None => -1,
            }
        };
        self.change_music(n, true);
    }

    pub fn savegame_path(&self, slot: i32) -> String {
        format!("{}/doomsav{}.dsg", self.savegame_dir, slot)
    }

    pub fn request_load_game(&mut self, slot: i32) {
        self.loadgameslot = slot;
        self.gameaction = GameAction::LoadGame;
    }

    pub fn request_save_game(&mut self, slot: i32, description: String) {
        self.savegameslot = slot;
        self.savedescription = description;
        self.sendsave = true;
    }

    /// Leaving the program (§7.1): settings and a recording being made are written.
    pub fn quit(&mut self) {
        if self.demo.recording {
            self.end_recording();
        }
        let path = self.config_path.clone();
        self.cfg.save(&path);
        self.quit_requested = true;
    }
}

/// C's atoi: optional sign and leading digits, 0 otherwise.
pub fn atoi(s: &str) -> i32 {
    let s = s.trim_start();
    let mut chars = s.chars().peekable();
    let mut neg = false;
    if let Some(&c) = chars.peek() {
        if c == '-' || c == '+' {
            neg = c == '-';
            chars.next();
        }
    }
    let mut v: i64 = 0;
    for c in chars {
        if let Some(d) = c.to_digit(10) {
            v = (v * 10 + d as i64).min(i32::MAX as i64 + 1);
        } else {
            break;
        }
    }
    let v = if neg { -v } else { v };
    v as i32
}
