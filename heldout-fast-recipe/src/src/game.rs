// Game state and flow: tics, levels, games, recordings, title loop (chapters 01, 12).
use crate::data::*;
use crate::defs::*;
use crate::fixed::*;
use crate::info::Tables;
use crate::wad::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Version {
    V19,
    Ultimate,
}

#[derive(Clone, Copy, Default)]
pub struct Intercept {
    pub frac: Fixed,
    pub isaline: bool,
    pub d: u32, // line or mobj index
}

#[derive(Clone, Copy, Default)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Default)]
pub struct Button {
    pub line: u32,
    pub where_: i32, // 0 top, 1 middle, 2 bottom
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: u32, // sector index or NONE
    pub used: bool,
}

pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

pub struct TexDef {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<(i32, i32, i32)>, // originx, originy, patch index in PNAMES
}

pub struct G {
    pub wad: Wad,
    pub t: Tables,
    pub gamemode: GameMode,
    pub commercial: bool,
    pub version: Version,
    pub iwad_has_map31: bool,
    // textures / flats
    pub textures: Vec<TexDef>,
    pub texturetranslation: Vec<i32>,
    pub pnames: Vec<Option<usize>>,
    pub firstflat: i32,
    pub numflats: i32,
    pub flattranslation: Vec<i32>,
    pub skyflatnum: i32,
    pub skytexture: i32,
    // level
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    /// for each subsector the nodes from it up to the root and the side taken (bit 15), see point_in_subsector_hint
    pub sspath: Vec<u16>,
    pub sspath_at: Vec<(u32, u32)>,
    pub linebuffer: Vec<u32>,
    pub rejectmatrix: Vec<u8>,
    pub blockmaplump: Vec<i16>,
    pub blockmap_off: usize,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<u32>,
    pub blocklinks_cells: i32,
    // objects
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub thinkers_removed: usize,
    pub movers: Vec<Mover>,
    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub netcmds: [Ticcmd; MAXPLAYERS],
    // game
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub gametic: i32,
    pub leveltime: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub deathmatch: i32,
    pub netgame: bool,
    pub netdemo: bool,
    pub solonet: bool,
    pub respawnparm: bool,
    pub respawnmonsters: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub timingdemo: bool,
    pub singledemo: bool,
    pub nodraw: bool,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoname: String,
    pub defdemoname: String,
    pub demo_end: usize,
    pub longtics: bool,
    pub record_turn_carry: i16,
    pub gameaction: GameAction,
    pub gamestate: GameState,
    pub paused: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub starttime: std::time::Instant,
    pub turbodetected: [bool; MAXPLAYERS],
    pub ticdup: i32,
    // title loop
    pub demosequence: i32,
    pub advancedemo: bool,
    pub pagetic: i32,
    pub pagename: &'static str,
    // rng
    pub rng: Rng,
    // player starts & queues
    pub bodyque: [u32; 32],
    pub bodyqueslot: i32,
    pub deathmatchstarts: Vec<MapThing>,
    pub playerstarts: [MapThing; MAXPLAYERS],
    pub itemrespawnque: [MapThing; 128],
    pub itemrespawntime: [i32; 128],
    pub iquehead: usize,
    pub iquetail: usize,
    // map.rs globals (results that outlive a rule)
    pub tmthing: u32,
    pub tmflags: u32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoff: Fixed,
    pub floatok: bool,
    pub ceilingline: u32,
    pub spechit: Vec<u32>,
    pub numspechit: i32,
    pub crushchange: bool,
    pub nofit: bool,
    pub in_changesector: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub linetarget: u32,
    pub attackrange: Fixed,
    pub shootthing: u32,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub la_damage: i32,
    pub bulletslope: Fixed,
    pub intercepts: Vec<Intercept>,
    pub trace: DivLine,
    pub validcount: i32,
    pub bestslideline: u32,
    pub bestslidefrac: Fixed,
    pub slidemo: u32,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub usething: u32,
    pub bombsource: u32,
    pub bombspot: u32,
    pub bombdamage: i32,
    pub sightzstart: Fixed,
    pub sight_topslope: Fixed,
    pub sight_bottomslope: Fixed,
    pub strace: DivLine,
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub soundtarget: u32,
    pub onground: bool,
    pub corpsehit: u32,
    pub vileobj: u32,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    // specials
    pub activeceilings: [u32; 30],
    pub activeplats: [u32; 30],
    pub buttonlist: [Button; 16],
    pub linespeciallist: Vec<u32>,
    pub anims: Vec<Anim>,
    pub switchlist: Vec<i32>,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub braintargets: Vec<u32>,
    pub braintargeton: usize,
    pub brain_easy: bool,
    // sound
    pub snd_sfxvolume: i32,
    pub snd_musicvolume: i32,
    pub mus_playing: i32,
    pub sound: crate::sound::SoundState,
    // ui
    pub ui: crate::ui::Ui,
    pub replica: bool,
    pub shot: Option<String>,
    pub replica_end: Option<i32>,
    pub inp: crate::input::InputState,
    pub rend: Option<Box<crate::render::Rend>>,
    pub framehash: Option<std::fs::File>,
    pub wipegamestate: i32, // -1 forces wipe; else GameState as i32
    pub mapped_lines: Vec<u32>,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub usegamma: i32,
    pub showmessages: bool,
    pub menuactive: bool,
    pub automapactive: bool,
    pub devparm: bool,
    pub args: Vec<String>,
    pub quit: bool,
}

pub fn fatal_noexit() {}

impl G {
    pub fn check_parm(&self, p: &str) -> usize {
        for i in 1..self.args.len() {
            if self.args[i].eq_ignore_ascii_case(p) {
                return i;
            }
        }
        0
    }
    pub fn parm_value(&self, p: &str) -> Option<String> {
        let i = self.check_parm(p);
        if i > 0 && i + 1 < self.args.len() {
            Some(self.args[i + 1].clone())
        } else {
            None
        }
    }

    pub fn new(args: Vec<String>) -> Box<G> {
        let mut g = Box::new(G {
            wad: Wad::new(),
            t: Tables::new(),
            gamemode: GameMode::Retail,
            commercial: false,
            version: Version::Ultimate,
            iwad_has_map31: false,
            textures: Vec::new(),
            texturetranslation: Vec::new(),
            pnames: Vec::new(),
            firstflat: 0,
            numflats: 0,
            flattranslation: Vec::new(),
            skyflatnum: 0,
            skytexture: 0,
            vertexes: Vec::new(),
            sectors: Vec::new(),
            numsectors: 0,
            sides: Vec::new(),
            lines: Vec::new(),
            segs: Vec::new(),
            subsectors: Vec::new(),
            nodes: Vec::new(),
            sspath: Vec::new(),
            sspath_at: Vec::new(),
            linebuffer: Vec::new(),
            rejectmatrix: Vec::new(),
            blockmaplump: Vec::new(),
            blockmap_off: 4,
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blocklinks: Vec::new(),
            blocklinks_cells: 0,
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            thinkers_removed: 0,
            movers: Vec::new(),
            players: [Player::new(), Player::new(), Player::new(), Player::new()],
            playeringame: [false; MAXPLAYERS],
            consoleplayer: 0,
            displayplayer: 0,
            netcmds: [Ticcmd::default(); MAXPLAYERS],
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            gametic: 0,
            leveltime: 0,
            levelstarttic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            deathmatch: 0,
            netgame: false,
            netdemo: false,
            solonet: false,
            respawnparm: false,
            respawnmonsters: false,
            fastparm: false,
            nomonsters: false,
            demoplayback: false,
            demorecording: false,
            timingdemo: false,
            singledemo: false,
            nodraw: false,
            demobuffer: Vec::new(),
            demo_p: 0,
            demoname: String::new(),
            defdemoname: String::new(),
            demo_end: 0,
            longtics: false,
            record_turn_carry: 0,
            gameaction: GameAction::Nothing,
            gamestate: GameState::DemoScreen,
            paused: false,
            usergame: false,
            viewactive: true,
            secretexit: false,
            wminfo: WbStart::default(),
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            starttime: std::time::Instant::now(),
            turbodetected: [false; MAXPLAYERS],
            ticdup: 1,
            demosequence: -1,
            advancedemo: false,
            pagetic: 0,
            pagename: "TITLEPIC",
            rng: Rng::new(),
            bodyque: [NONE; 32],
            bodyqueslot: 0,
            deathmatchstarts: Vec::new(),
            playerstarts: [MapThing::default(); MAXPLAYERS],
            itemrespawnque: [MapThing::default(); 128],
            itemrespawntime: [0; 128],
            iquehead: 0,
            iquetail: 0,
            tmthing: NONE,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoff: 0,
            floatok: false,
            ceilingline: NONE,
            spechit: Vec::new(),
            numspechit: 0,
            crushchange: false,
            nofit: false,
            in_changesector: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            linetarget: NONE,
            attackrange: 0,
            shootthing: NONE,
            shootz: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            la_damage: 0,
            bulletslope: 0,
            intercepts: Vec::with_capacity(256),
            trace: DivLine::default(),
            validcount: 1,
            bestslideline: NONE,
            bestslidefrac: 0,
            slidemo: NONE,
            tmxmove: 0,
            tmymove: 0,
            usething: NONE,
            bombsource: NONE,
            bombspot: NONE,
            bombdamage: 0,
            sightzstart: 0,
            sight_topslope: 0,
            sight_bottomslope: 0,
            strace: DivLine::default(),
            t2x: 0,
            t2y: 0,
            soundtarget: NONE,
            onground: false,
            corpsehit: NONE,
            vileobj: NONE,
            viletryx: 0,
            viletryy: 0,
            activeceilings: [NONE; 30],
            activeplats: [NONE; 30],
            buttonlist: [Button::default(); 16],
            linespeciallist: Vec::new(),
            anims: Vec::new(),
            switchlist: Vec::new(),
            level_timer: false,
            level_time_count: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            snd_sfxvolume: 8,
            snd_musicvolume: 8,
            mus_playing: 0,
            sound: crate::sound::SoundState::new(),
            ui: crate::ui::Ui::new(),
            replica: false,
            shot: std::env::var("DOOM_SHOT").ok(),
            replica_end: None,
            inp: crate::input::InputState::new(),
            rend: None,
            framehash: None,
            wipegamestate: GameState::DemoScreen as i32,
            mapped_lines: Vec::new(),
            screenblocks: 9,
            detaillevel: 0,
            usegamma: 0,
            showmessages: true,
            menuactive: false,
            automapactive: false,
            devparm: false,
            args,
            quit: false,
        });
        g.init();
        g
    }

    fn init(&mut self) {
        // response files
        self.expand_response_files();
        self.nodraw = self.check_parm("-nodraw") > 0;
        self.devparm = self.check_parm("-devparm") > 0;
        self.nomonsters = self.check_parm("-nomonsters") > 0;
        self.respawnparm = self.check_parm("-respawn") > 0;
        self.fastparm = self.check_parm("-fast") > 0;
        self.solonet = self.check_parm("-solo-net") > 0;
        if self.check_parm("-altdeath") > 0 {
            self.deathmatch = 2;
        } else if self.check_parm("-deathmatch") > 0 {
            self.deathmatch = 1;
        }
        let cfg = self.parm_value("-config").unwrap_or_else(|| {
            format!("{}/.doom-rs/default.cfg", std::env::var("HOME").unwrap_or_default())
        });
        crate::config::load(self, &cfg);
        // find the iwad
        let iwad = match self.parm_value("-iwad") {
            Some(p) => p,
            None => {
                let mut found = None;
                for n in ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"] {
                    if std::path::Path::new(n).exists() {
                        found = Some(n.to_string());
                        break;
                    }
                    if let Ok(d) = std::env::var("DOOMWADDIR") {
                        let p = format!("{}/{}", d, n);
                        if std::path::Path::new(&p).exists() {
                            found = Some(p);
                            break;
                        }
                    }
                }
                match found {
                    Some(f) => f,
                    None => crate::fatal("Game mode indeterminate.  No IWAD file was found."),
                }
            }
        };
        let iwad = if std::path::Path::new(&iwad).exists() {
            iwad
        } else if let Ok(d) = std::env::var("DOOMWADDIR") {
            format!("{}/{}", d, iwad)
        } else {
            iwad
        };
        if !self.wad.add_file(&iwad) {
            crate::fatal(&format!("IWAD file '{}' not found!", iwad));
        }
        self.identify(&iwad);
        // patch
        if self.check_parm("-nodeh") == 0 && self.wad.check_num("FREEDOOM").is_some() {
            if let Some(n) = self.wad.check_num("DEHACKED") {
                let raw = self.wad.lump(n).to_vec();
                crate::deh::apply(&mut self.t, &raw);
            }
        }
        // added files
        let fp = self.check_parm("-file");
        if fp > 0 {
            let mut i = fp + 1;
            while i < self.args.len() && !self.args[i].starts_with('-') {
                let f = self.args[i].clone();
                self.wad.add_file(&f);
                i += 1;
            }
        }
        // recordings named on the command line
        let mut demo_parm = None;
        for p in ["-playdemo", "-timedemo"] {
            if let Some(v) = self.parm_value(p) {
                demo_parm = Some((p, v));
                break;
            }
        }
        if let Some((_, ref name)) = demo_parm {
            let fname = if name.to_ascii_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
            if std::path::Path::new(&fname).exists() {
                self.wad.add_file(&fname);
            }
        }
        self.init_data();
        // turbo
        let tp = self.check_parm("-turbo");
        if tp > 0 {
            let mut scale = 200;
            if tp + 1 < self.args.len() {
                scale = self.args[tp + 1].trim().parse::<i32>().unwrap_or(0);
            }
            scale = scale.clamp(10, 400);
            crate::input::set_turbo(self, scale);
        }
        if let Some(v) = self.parm_value("-dup") {
            let d = v.parse::<i32>().unwrap_or(0);
            if d < 1 {
                crate::fatal("-dup must be at least 1");
            }
            self.ticdup = d;
        }
        // starting skill / episode / map
        let mut autostart = false;
        if let Some(v) = self.parm_value("-skill") {
            let c = v.bytes().next().unwrap_or(b'0');
            self.d_skill = c as i32 - b'1' as i32;
            autostart = true;
        }
        if let Some(v) = self.parm_value("-episode") {
            self.d_episode = v.bytes().next().unwrap_or(b'1') as i32 - b'0' as i32;
            self.d_map = 1;
            autostart = true;
        }
        let wp = self.check_parm("-warp");
        if wp > 0 && wp + 1 < self.args.len() {
            if self.commercial {
                self.d_map = self.args[wp + 1].trim().parse::<i32>().unwrap_or(0);
            } else {
                self.d_episode = self.args[wp + 1].bytes().next().unwrap_or(b'1') as i32 - b'0' as i32;
                if wp + 2 < self.args.len() && !self.args[wp + 2].starts_with('-') {
                    self.d_map = self.args[wp + 2].bytes().next().unwrap_or(b'1') as i32 - b'0' as i32;
                } else {
                    self.d_map = 1;
                }
            }
            autostart = true;
        }
        // single computer: player 0 is the local player and is in the game
        self.consoleplayer = 0;
        self.displayplayer = 0;
        self.playeringame[0] = true;
        if self.solonet {
            self.netgame = true;
        }
        let record = self.parm_value("-record");
        if record.is_some() {
            autostart = true;
        }
        // what to begin with
        if let Some(v) = self.parm_value("-playdemo") {
            self.singledemo = true;
            self.defdemoname = demo_lump_name(&v);
            self.gameaction = GameAction::PlayDemo;
            return;
        }
        if let Some(v) = self.parm_value("-timedemo") {
            self.singledemo = true;
            self.timingdemo = true;
            self.defdemoname = demo_lump_name(&v);
            self.gameaction = GameAction::PlayDemo;
            return;
        }
        if let Some(v) = self.parm_value("-loadgame") {
            self.ui.savegame_slot = v.parse::<i32>().unwrap_or(0);
            self.gameaction = GameAction::LoadGame;
            return;
        }
        if autostart || self.netgame {
            let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
            self.init_new(s, e, m);
            if let Some(name) = record {
                self.begin_recording(&name);
            }
            return;
        }
        self.start_title();
    }

    fn expand_response_files(&mut self) {
        let mut out: Vec<String> = Vec::new();
        let mut i = 0;
        let args = self.args.clone();
        while i < args.len() {
            let a = &args[i];
            let file = if a.starts_with('@') {
                Some(a[1..].to_string())
            } else if a.eq_ignore_ascii_case("-response") && i + 1 < args.len() {
                i += 1;
                Some(args[i].clone())
            } else {
                None
            };
            if let Some(f) = file {
                let data = match std::fs::read(&f) {
                    Ok(d) => d,
                    Err(_) => crate::fatal(&format!("No such response file: {}", f)),
                };
                let s = String::from_utf8_lossy(&data).into_owned();
                let mut chars = s.chars().peekable();
                loop {
                    while let Some(&c) = chars.peek() {
                        if c.is_whitespace() { chars.next(); } else { break; }
                    }
                    let c = match chars.peek() { Some(&c) => c, None => break };
                    let mut w = String::new();
                    if c == '"' {
                        chars.next();
                        let mut closed = false;
                        while let Some(c) = chars.next() {
                            if c == '"' { closed = true; break; }
                            w.push(c);
                        }
                        if !closed { crate::fatal("Quotes unclosed in response file"); }
                    } else {
                        while let Some(&c) = chars.peek() {
                            if c.is_whitespace() { break; }
                            w.push(c);
                            chars.next();
                        }
                    }
                    out.push(w);
                }
            } else {
                out.push(a.clone());
            }
            i += 1;
        }
        if out.len() >= 100 && out.len() != self.args.len() {
            crate::fatal("Too many arguments in response file");
        }
        self.args = out;
    }

    fn identify(&mut self, path: &str) {
        let base = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
        let doom2 = match base.as_str() {
            "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" | "plutonia.wad" | "tnt.wad" | "hacx.wad" => Some(true),
            "doom.wad" | "doom1.wad" | "freedoom1.wad" | "chex.wad" => Some(false),
            _ => None,
        };
        let doom2 = match doom2 {
            Some(d) => d,
            None => {
                let mut r = None;
                for l in self.wad.lumps.iter() {
                    let n = name_str(&l.name);
                    if n == "MAP01" { r = Some(true); break; }
                    if n == "E1M1" { r = Some(false); break; }
                }
                match r { Some(d) => d, None => crate::fatal("Unknown or invalid IWAD file.") }
            }
        };
        let has = |w: &Wad, n: &str| -> bool {
            match w.check_num(n) { Some(i) => i != 0, None => false }
        };
        if doom2 {
            self.gamemode = GameMode::Commercial;
            self.commercial = true;
        } else if has(&self.wad, "E4M1") {
            self.gamemode = GameMode::Retail;
        } else if has(&self.wad, "E3M1") {
            self.gamemode = GameMode::Registered;
        } else {
            self.gamemode = GameMode::Shareware;
        }
        // version
        let gv = self.parm_value("-gameversion");
        self.version = match gv.as_deref() {
            Some("ultimate") | Some("final") | Some("final2") | Some("chex") => Version::Ultimate,
            Some("1.9") | Some("1.8") | Some("1.7") | Some("1.666") | Some("1.5") | Some("1.2") | Some("hacx") => Version::V19,
            Some(o) => crate::fatal(&format!("Unknown game version '{}'", o)),
            None => {
                if self.gamemode == GameMode::Retail { Version::Ultimate } else { Version::V19 }
            }
        };
        if self.version != Version::Ultimate && self.gamemode == GameMode::Retail {
            self.gamemode = GameMode::Registered;
        }
        self.iwad_has_map31 = self.wad.check_num("MAP31").is_some();
    }

    fn init_data(&mut self) {
        crate::setup::init_textures(self);
        crate::specials::init_picanims(self);
        crate::specials::init_switchlist(self);
        self.skyflatnum = self.flat_num_for_name("F_SKY1");
    }

    pub fn flat_num_for_name(&self, name: &str) -> i32 {
        match self.wad.check_num(name) {
            Some(n) => n as i32 - self.firstflat,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name)),
        }
    }

    pub fn check_texture_num(&self, name: &[u8; 8]) -> i32 {
        if name[0] == b'-' {
            return 0;
        }
        for (i, t) in self.textures.iter().enumerate() {
            if t.name == *name {
                return i as i32;
            }
        }
        -1
    }

    pub fn texture_num_for_name(&self, name: &[u8; 8]) -> i32 {
        let i = self.check_texture_num(name);
        if i == -1 {
            crate::fatal(&format!("R_TextureNumForName: {} not found", name_str(name)));
        }
        i
    }

    // ---------------- title loop ----------------
    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }

    pub fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if self.version == Version::Ultimate { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        match self.demosequence {
            0 => {
                self.pagetic = if self.commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC";
                if self.commercial { self.start_music(MUS_DM2TTL, false) } else { self.start_music(MUS_INTRO, false) }
            }
            1 => self.defered_play_demo("demo1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT";
            }
            3 => self.defered_play_demo("demo2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if self.commercial {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC";
                    self.start_music(MUS_DM2TTL, false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version == Version::Ultimate { "CREDIT" } else { "HELP2" };
                }
            }
            5 => self.defered_play_demo("demo3"),
            _ => self.defered_play_demo("demo4"),
        }
    }

    pub fn page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.advancedemo = true;
        }
    }

    pub fn defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    // ---------------- recordings ----------------
    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let lump = self.wad.get_num(&self.defdemoname.clone());
        self.demobuffer = self.wad.lump(lump).to_vec();
        self.demo_p = 0;
        let d = &self.demobuffer;
        if d.is_empty() {
            crate::fatal("Demo is empty");
        }
        if d[0] != 109 {
            crate::fatal(&format!("Demo is from a different game version! (read {}, should be 109)", d[0]));
        }
        let hdr: Vec<u8> = (0..13).map(|i| *d.get(i).unwrap_or(&0)).collect();
        let skill = hdr[1] as i32;
        let episode = hdr[2] as i32;
        let map = hdr[3] as i32;
        self.deathmatch = hdr[4] as i32;
        self.respawnparm = hdr[5] != 0;
        self.fastparm = hdr[6] != 0;
        self.nomonsters = hdr[7] != 0;
        self.consoleplayer = (hdr[8] & 3) as usize;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = hdr[9 + i] != 0;
        }
        self.demo_p = 13;
        if self.playeringame[1] || self.solonet || self.check_parm("-netdemo") > 0 {
            self.netgame = true;
            self.netdemo = true;
        }
        self.init_new(skill, episode, map);
        self.usergame = false;
        self.demoplayback = true;
        self.starttime = std::time::Instant::now();
    }

    /// Returns false if the recording ended.
    pub fn read_demo_ticcmd(&mut self, pl: usize) -> bool {
        let p = self.demo_p;
        if p >= self.demobuffer.len() || self.demobuffer[p] == 0x80 {
            self.check_demo_status();
            return false;
        }
        let b = &self.demobuffer;
        let get = |i: usize| -> u8 { *b.get(i).unwrap_or(&0) };
        let cmd = &mut self.players[pl].cmd;
        cmd.forwardmove = get(p) as i8;
        cmd.sidemove = get(p + 1) as i8;
        cmd.angleturn = ((get(p + 2) as u16) << 8) as i16;
        cmd.buttons = get(p + 3);
        self.demo_p += 4;
        true
    }

    pub fn write_demo_ticcmd(&mut self, pl: usize) {
        let cmd = self.players[pl].cmd;
        if crate::input::key_held(self, b'q') {
            self.check_demo_status();
            return;
        }
        if cmd.forwardmove == -128 {
            self.check_demo_status();
            return;
        }
        let limit = self.demo_end;
        if self.demobuffer.len() + 16 > limit {
            self.check_demo_status();
            return;
        }
        self.demobuffer.push(cmd.forwardmove as u8);
        self.demobuffer.push(cmd.sidemove as u8);
        self.demobuffer.push(((cmd.angleturn as u16).wrapping_add(128) >> 8) as u8);
        self.demobuffer.push(cmd.buttons);
        let n = self.demobuffer.len();
        let c = &mut self.players[pl].cmd;
        c.forwardmove = self.demobuffer[n - 4] as i8;
        c.sidemove = self.demobuffer[n - 3] as i8;
        c.angleturn = ((self.demobuffer[n - 2] as u16) << 8) as i16;
        c.buttons = self.demobuffer[n - 1];
    }

    pub fn begin_recording(&mut self, name: &str) {
        self.demoname = format!("{}.lmp", name);
        let maxdemo = self.parm_value("-maxdemo").and_then(|v| v.parse::<usize>().ok()).map(|k| k * 1024).unwrap_or(0x20000);
        self.demo_end = maxdemo;
        self.demobuffer = vec![
            109,
            self.gameskill as u8,
            self.gameepisode as u8,
            self.gamemap as u8,
            self.deathmatch as u8,
            self.respawnparm as u8,
            self.fastparm as u8,
            self.nomonsters as u8,
            self.consoleplayer as u8,
        ];
        for i in 0..MAXPLAYERS {
            self.demobuffer.push(self.playeringame[i] as u8);
        }
        self.demorecording = true;
    }

    pub fn check_demo_status(&mut self) {
        if std::env::var("DOOM_DEBUG").is_ok() {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    let p = &self.players[i];
                    let (x, y) = if p.mo != NONE { (self.mobjs[p.mo as usize].x >> 16, self.mobjs[p.mo as usize].y >> 16) } else { (0, 0) };
                    eprintln!("end tic {} state {:?} E{}M{} p{} health {} kills {}/{} items {}/{} secrets {}/{} pos {},{} lt {}", self.gametic, self.gamestate, self.gameepisode, self.gamemap, i, p.health, p.killcount, self.totalkills, p.itemcount, self.totalitems, p.secretcount, self.totalsecret, x, y, self.leveltime);
                }
            }
        }
        if self.timingdemo && self.replica {
            if self.replica_end.is_none() {
                self.replica_end = Some(self.gametic);
            }
            return;
        }
        if self.timingdemo {
            let realtics = (self.starttime.elapsed().as_millis() as u64 * 35 / 1000) as i32;
            println!("timed {} gametics in {} realtics", self.gametic, realtics);
            crate::finish(0);
        }
        if self.demoplayback {
            if self.singledemo {
                crate::finish(0);
            }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = self.solonet;
            self.deathmatch = 0;
            self.playeringame[1] = false;
            self.playeringame[2] = false;
            self.playeringame[3] = false;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.advancedemo = true;
            return;
        }
        if self.demorecording {
            self.finish_recording();
            eprintln!("Demo {} recorded", self.demoname);
            crate::finish(1);
        }
    }

    pub fn finish_recording(&mut self) {
        if self.demorecording {
            self.demobuffer.push(0x80);
            let _ = std::fs::write(&self.demoname, &self.demobuffer);
            self.demorecording = false;
        }
    }

    // ---------------- games and levels ----------------
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        let mut skill = skill;
        let mut episode = episode;
        let mut map = map;
        if self.paused {
            self.paused = false;
        }
        if skill > 4 {
            skill = 4;
        }
        if self.version == Version::Ultimate {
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
        if map > 9 && !self.commercial {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in 477..=489 {
                self.t.states[i].tics >>= 1;
            }
            self.t.mobjinfo[MT_BARON_SHOT as usize].speed = 20 * FRACUNIT;
            self.t.mobjinfo[MT_CACODEMON_SHOT as usize].speed = 20 * FRACUNIT;
            self.t.mobjinfo[MT_IMP_SHOT as usize].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in 477..=489 {
                self.t.states[i].tics <<= 1;
            }
            self.t.mobjinfo[MT_BARON_SHOT as usize].speed = 15 * FRACUNIT;
            self.t.mobjinfo[MT_CACODEMON_SHOT as usize].speed = 10 * FRACUNIT;
            self.t.mobjinfo[MT_IMP_SHOT as usize].speed = 10 * FRACUNIT;
        }
        for i in 0..MAXPLAYERS {
            self.players[i].playerstate = PST_REBORN;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let skyname = if self.commercial {
            if self.gamemap < 12 { "SKY1" } else if self.gamemap < 21 { "SKY2" } else { "SKY3" }
        } else {
            match self.gameepisode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.texture_num_for_name(&name8(skyname));
        self.do_load_level();
    }

    pub fn do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        if self.wipegamestate == GameState::Level as i32 {
            self.wipegamestate = -1;
        }
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; 4];
        }
        self.turbodetected = [false; 4];
        crate::setup::setup_level(self);
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        crate::input::clear_input(self);
        self.paused = false;
        self.ui.on_level_start(self.gamestate);
    }

    pub fn player_reborn(&mut self, pl: usize) {
        let p = &self.players[pl];
        let frags = p.frags;
        let kc = p.killcount;
        let ic = p.itemcount;
        let sc = p.secretcount;
        let mut np = Player::new();
        np.frags = frags;
        np.killcount = kc;
        np.itemcount = ic;
        np.secretcount = sc;
        np.usedown = true;
        np.attackdown = true;
        np.playerstate = PST_LIVE;
        np.health = self.t.initial_health;
        np.readyweapon = WP_PISTOL;
        np.pendingweapon = WP_PISTOL;
        np.weaponowned[WP_FIST as usize] = true;
        np.weaponowned[WP_PISTOL as usize] = true;
        np.ammo[AM_CLIP] = self.t.initial_bullets;
        np.maxammo = [200, 50, 300, 50];
        self.players[pl] = np;
    }

    pub fn check_spot(&mut self, pl: usize, mt: MapThing) -> bool {
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        if self.players[pl].mo == NONE {
            for i in 0..pl {
                if !self.playeringame[i] {
                    continue;
                }
                let mo = self.players[i].mo;
                if mo != NONE && self.mobjs[mo as usize].x == x && self.mobjs[mo as usize].y == y {
                    return false;
                }
            }
            return true;
        }
        let pmo = self.players[pl].mo;
        if !self.check_position(pmo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[(self.bodyqueslot % 32) as usize];
            self.remove_mobj(old);
        }
        self.bodyque[(self.bodyqueslot % 32) as usize] = pmo;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let floor = self.sectors[self.subsectors[ss as usize].sector as usize].floorheight;
        const SHIFT: [(i32, i32); 8] = [
            (1310700, 500),
            (926460, 927160),
            (-500, 1310700),
            (-927160, 926460),
            (500, 876761216),
            (1311720, -1309700),
            (500, 500),
            (927160, 1311720),
        ];
        let k = (((mt.angle as i32) as u32) / 45) & 7;
        let (xa, ya) = SHIFT[k as usize];
        let mo = self.spawn_mobj(x.wrapping_add(xa), y.wrapping_add(ya), floor, MT_TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound(crate::sound::Origin::Mobj(mo), SFX_TELEPT);
        }
        true
    }

    pub fn deathmatch_spawn_player(&mut self, pl: usize) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            crate::fatal(&format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = (self.rng.p_random() as usize) % selections;
            let mt = self.deathmatchstarts[i];
            if self.check_spot(pl, mt) {
                self.deathmatchstarts[i].type_ = pl as i16 + 1;
                let mt2 = self.deathmatchstarts[i];
                self.spawn_player(mt2);
                return;
            }
        }
        let mt = self.playerstarts[pl];
        if mt.type_ == 0 {
            if self.players[pl].mo == NONE {
                crate::fatal("no player start");
            }
            return;
        }
        self.spawn_player(mt);
    }

    pub fn do_reborn(&mut self, pl: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        let mo = self.players[pl].mo;
        if mo != NONE {
            self.mobjs[mo as usize].player = -1;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(pl);
            return;
        }
        let own = self.playerstarts[pl];
        if self.check_spot(pl, own) {
            self.spawn_player(own);
            return;
        }
        for i in 0..MAXPLAYERS {
            let st = self.playerstarts[i];
            if self.check_spot(pl, st) {
                self.playerstarts[i].type_ = pl as i16 + 1;
                let st2 = self.playerstarts[i];
                self.spawn_player(st2);
                self.playerstarts[i].type_ = i as i16 + 1;
                return;
            }
        }
        self.spawn_player(own);
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial && !self.iwad_has_map31);
        self.gameaction = GameAction::Completed;
    }

    fn player_finish_level(&mut self, pl: usize) {
        let p = &mut self.players[pl];
        p.powers = [0; NUMPOWERS];
        p.cards = [false; NUMCARDS];
        let mo = p.mo;
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
        if mo != NONE {
            self.mobjs[mo as usize].flags &= !MF_SHADOWED;
        }
    }

    pub fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        if std::env::var("DOOM_DEBUG").is_ok() {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    let p = &self.players[i];
                    eprintln!("tic {} completed E{}M{} p{} health {} kills {}/{} items {}/{} secrets {}/{} time {}", self.gametic, self.gameepisode, self.gamemap, i, p.health, p.killcount, self.totalkills, p.itemcount, self.totalitems, p.secretcount, self.totalsecret, self.leveltime);
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        if self.automapactive {
            self.am_stop();
        }
        self.ui.automap_hides_view = true;
        self.ui.palette_reset();
        if !self.commercial {
            match self.gamemap {
                8 => {
                    self.gameaction = GameAction::Victory;
                    return;
                }
                9 => {
                    for i in 0..MAXPLAYERS {
                        self.players[i].didsecret = true;
                    }
                }
                _ => {}
            }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.commercial {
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
        const PARS: [[i32; 9]; 3] = [
            [30, 75, 120, 90, 165, 180, 180, 30, 165],
            [90, 90, 90, 120, 90, 360, 240, 30, 170],
            [90, 45, 90, 150, 90, 90, 165, 30, 135],
        ];
        const CPARS: [i32; 32] = [
            30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150,
            150, 300, 330, 420, 300, 180, 120, 30,
        ];
        if self.commercial {
            let m = self.gamemap;
            self.wminfo.partime = if (1..=32).contains(&m) {
                35 * CPARS[(m - 1) as usize]
            } else if m == 33 {
                -168538955
            } else {
                0
            };
        } else {
            let e = self.gameepisode;
            let m = self.gamemap;
            self.wminfo.partime = if (1..=3).contains(&e) && (1..=9).contains(&m) {
                35 * PARS[(e - 1) as usize][(m - 1) as usize]
            } else if e == 4 && (0..32).contains(&m) {
                35 * CPARS[m as usize]
            } else {
                0
            };
        }
        self.wminfo.pnum = self.consoleplayer as i32;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i].in_ = self.playeringame[i];
            self.wminfo.plyr[i].skills = p.killcount;
            self.wminfo.plyr[i].sitems = p.itemcount;
            self.wminfo.plyr[i].ssecret = p.secretcount;
            self.wminfo.plyr[i].stime = self.leveltime;
            self.wminfo.plyr[i].frags = p.frags;
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        crate::wi::start(self);
    }

    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.commercial {
            let m = self.gamemap;
            let f = match m {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if f {
                crate::finale::start(self);
            }
        }
    }

    pub fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.ui.automap_hides_view = false;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    pub fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame[1] = false;
        self.playeringame[2] = false;
        self.playeringame[3] = false;
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    // ---------------- one tic ----------------
    pub fn ticker(&mut self) {
        // reborns
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                self.do_reborn(i);
            }
        }
        // pending changes
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => crate::saveg::do_load_game(self),
                GameAction::SaveGame => crate::saveg::do_save_game(self),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => crate::finale::start(self),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.ui.want_screenshot = true;
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
        }
        // commands
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            self.players[i].cmd = self.netcmds[i];
            if self.demoplayback {
                if !self.read_demo_ticcmd(i) {
                    // recording ended here; with the title loop the tic goes on
                }
            }
            if self.demorecording {
                self.write_demo_ticcmd(i);
            }
            if self.players[i].cmd.forwardmove as i32 > 50 {
                self.turbodetected[i] = true;
            }
            if (self.gametic & 31) == 0 && ((self.gametic >> 5) & 3) as usize == i && self.turbodetected[i] {
                let colors = ["Green", "Indigo", "Brown", "Red"];
                let msg = format!("{}:  is turbo!", colors[i]);
                let cp = self.consoleplayer;
                self.players[cp].message = Some(msg);
                self.turbodetected[i] = false;
            }
        }
        // special buttons
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && (self.players[i].cmd.buttons & BT_SPECIAL) != 0 {
                let b = self.players[i].cmd.buttons;
                match b & 3 {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                    }
                    BTS_SAVEGAME => {
                        if self.ui.savedescription.is_empty() {
                            self.ui.savedescription = "NET GAME".to_string();
                        }
                        self.ui.savegame_slot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                if !self.nodraw {
                    crate::st::ticker(self);
                }
                self.am_ticker();
                crate::hu::ticker(self);
            }
            GameState::Intermission => crate::wi::ticker(self),
            GameState::Finale => crate::finale::ticker(self),
            GameState::DemoScreen => self.page_ticker(),
        }
    }

    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(m) => self.mobj_thinker(m),
                Thinker::Mover(m) => self.mover_think(m),
                Thinker::Removed => {}
            }
            i += 1;
        }
        // compact if many removed
        if self.thinkers_removed > 64 && self.thinkers_removed * 2 > self.thinkers.len() {
            let mut j = 0;
            for i in 0..self.thinkers.len() {
                let t = self.thinkers[i];
                if t == Thinker::Removed {
                    continue;
                }
                match t {
                    Thinker::Mobj(m) => self.mobjs[m as usize].thinker = j as u32,
                    Thinker::Mover(m) => self.movers[m as usize].thinker = j as u32,
                    _ => {}
                }
                self.thinkers[j] = t;
                j += 1;
            }
            self.thinkers.truncate(j);
            self.thinkers_removed = 0;
        }
    }

    pub fn add_thinker(&mut self, t: Thinker) -> u32 {
        self.thinkers.push(t);
        (self.thinkers.len() - 1) as u32
    }

    pub fn remove_thinker(&mut self, idx: u32) {
        if idx != NONE && (idx as usize) < self.thinkers.len() && self.thinkers[idx as usize] != Thinker::Removed {
            self.thinkers[idx as usize] = Thinker::Removed;
            self.thinkers_removed += 1;
        }
    }

    pub fn player_message(&mut self, pl: usize, text: &str) {
        self.players[pl].message = Some(text.to_string());
    }

    pub fn text(&self, key: &str) -> String {
        self.t.texts.get(key).to_string()
    }
}

/// The lump name of a recording given on the command line: a file loaded as a lump is named after
/// its base name without directory and extension (chapter 12 §2).
fn demo_lump_name(v: &str) -> String {
    let fname = if v.to_ascii_lowercase().ends_with(".lmp") { v.to_string() } else { format!("{}.lmp", v) };
    if std::path::Path::new(&fname).exists() {
        let base = fname.rsplit('/').next().unwrap_or(&fname);
        base.split('.').next().unwrap_or(base).to_string()
    } else {
        v.to_string()
    }
}
