//! Global game state and the G_* state machine (spec/01, spec/12, spec/16).
use crate::gfx::Gfx;
use crate::math::*;
use crate::opts::Opts;
use crate::sound::Snd;
use crate::st::{Hu, St};
use crate::strings::STRINGS;
use crate::tables::*;
use crate::types::*;
use crate::video::Video;
use crate::wad::*;
use crate::wi::{Wb, WbPlayer, Wi};
use std::collections::HashMap;

pub const BODYQUESIZE: usize = 32;

pub struct Game {
    pub opts: Opts,
    pub wad: Wad,
    pub gfx: Gfx,
    pub v: Video,
    pub snd: Snd,
    pub st: St,
    pub hu: Hu,
    pub am: crate::am::Am,
    pub menu: crate::menu::Menu,
    pub wi: Wi,
    pub wb: Wb,
    pub fin: crate::finale::Fin,
    pub input: crate::input::Input,
    pub strings: HashMap<&'static str, String>,
    pub pars: [[i32; 10]; 5],
    pub cpars: [i32; 32],

    pub mode: GameMode,
    pub mission: Mission,
    pub ver: Ver,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,

    pub gamestate: GState,
    /// None forces a wipe (the original's -1)
    pub wipegamestate: Option<GState>,
    pub gameaction: GAction,
    pub gametic: i32,
    pub levelstarttic: i32,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub paused: bool,
    pub usergame: bool,
    pub netgame: bool,
    pub netdemo: bool,
    pub deathmatch: i32,
    pub nomonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub respawnmonsters: bool,
    pub secretexit: bool,
    pub skytexture: i32,
    pub d_new: (i32, i32, i32),
    pub quit: bool,

    pub demoplayback: bool,
    pub singledemo: bool,
    pub defdemoname: String,
    pub demo: Vec<u8>,
    pub demo_p: usize,
    pub demorecording: Option<String>,
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: &'static str,

    pub savegameslot: i32,
    pub savedescription: String,
    pub loadname: String,

    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub bodyque: [usize; BODYQUESIZE],
    pub bodyqueslot: usize,

    pub rndindex: u8,
    pub prndindex: u8,

    // level
    pub leveltime: i32,
    pub thinkers: Vec<Th>,
    pub mo: Vec<Mobj>,
    pub sp: Vec<Special>,
    pub vertexes: Vec<(i32, i32)>,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    pub sectors: Vec<Sector>,
    pub subsectors: Vec<Subsector>,
    pub segs: Vec<Seg>,
    pub nodes: Vec<Node>,
    pub linebuf: Vec<usize>,
    pub blockmap: Vec<i16>,
    pub blocklinks: Vec<usize>,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub bmaporgx: i32,
    pub bmaporgy: i32,
    pub reject: Vec<u8>,
    pub skyflatnum: i32,
    pub playerstarts: [MapThing; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub itemrespawnque: [(MapThing, i32); 128],
    pub iquehead: usize,
    pub iquetail: usize,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,

    // specials
    pub activeceilings: [usize; 30],
    pub activeplats: [usize; 30],
    pub buttons: [Button; 16],
    pub linespecials: Vec<usize>,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub switchlist: Vec<i32>,
    pub anims: Vec<Anim>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,

    // movement and collision globals (some persist between calls)
    pub onground: bool,
    pub validcount: i32,
    pub tmthing: usize,
    pub tmflags: i32,
    pub tmx: i32,
    pub tmy: i32,
    pub tmbbox: [i32; 4],
    pub tmfloorz: i32,
    pub tmceilingz: i32,
    pub tmdropoffz: i32,
    pub ceilingline: usize,
    pub floatok: bool,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub crushchange: i32,
    pub nofit: i32,
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    pub linetarget: usize,
    pub shootthing: usize,
    pub shootz: i32,
    pub la_damage: i32,
    pub attackrange: i32,
    pub aimslope: i32,
    pub topslope: i32,
    pub bottomslope: i32,
    pub bulletslope: i32,
    pub trace: Divline,
    pub strace: Divline,
    pub t2x: i32,
    pub t2y: i32,
    pub sightzstart: i32,
    pub intercepts: Vec<Intercept>,
    pub slidemo: usize,
    pub tmxmove: i32,
    pub tmymove: i32,
    pub bestslidefrac: i32,
    pub bestslideline: usize,
    pub usething: usize,
    pub bombspot: usize,
    pub bombsource: usize,
    pub bombdamage: i32,
    pub soundtarget: usize,
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    pub brain_easy: i32,
    pub corpsehit: usize,
    pub viletryx: i32,
    pub viletryy: i32,
}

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

/// spec/16 16.2: mission, mode and executable version for an IWAD
fn identify(wad: &Wad, o: &mut Opts) -> (GameMode, Mission, Ver) {
    let base = std::path::Path::new(&o.iwad).file_name().unwrap_or_default().to_string_lossy().to_ascii_lowercase();
    let mut mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Some(Mission::Doom2),
        "plutonia.wad" => Some(Mission::Plut),
        "tnt.wad" => Some(Mission::Tnt),
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => Some(Mission::Doom),
        "chex.wad" => Some(Mission::Chex),
        "hacx.wad" => Some(Mission::Hacx),
        _ => None,
    };
    if mission.is_none() {
        mission = wad.lumps.iter().find_map(|l| match &l.name {
            b"MAP01\0\0\0" => Some(Mission::Doom2),
            b"E1M1\0\0\0\0" => Some(Mission::Doom),
            _ => None,
        });
    }
    let Some(mut mission) = mission else { panic!("Unknown or invalid IWAD file.") };
    let has = |n: &str| wad.check(n).is_some_and(|l| l > 0);
    let mut mode = if matches!(mission, Mission::Doom | Mission::Chex) {
        if has("E4M1") {
            GameMode::Retail
        } else if has("E3M1") {
            GameMode::Registered
        } else {
            GameMode::Shareware
        }
    } else {
        match o.pack.as_deref() {
            Some("doom2") => mission = Mission::Doom2,
            Some("tnt") => mission = Mission::Tnt,
            Some("plutonia") => mission = Mission::Plut,
            _ => {}
        }
        GameMode::Commercial
    };
    const ARGS: [(&str, Ver); 11] = [
        ("1.2", Ver::V12),
        ("1.5", Ver::V15),
        ("1.666", Ver::V1666),
        ("1.7", Ver::V17),
        ("1.8", Ver::V18),
        ("1.9", Ver::V19),
        ("hacx", Ver::Hacx),
        ("ultimate", Ver::Ultimate),
        ("final", Ver::Final),
        ("final2", Ver::Final2),
        ("chex", Ver::Chex),
    ];
    let ver = if let Some(g) = &o.gameversion {
        match ARGS.iter().find(|a| a.0 == g) {
            Some(a) => a.1,
            None => {
                eprintln!("Supported game versions: {}", ARGS.map(|a| a.0).join(", "));
                panic!("Unknown game version '{g}'");
            }
        }
    } else if mission == Mission::Chex {
        Ver::Chex
    } else if mission == Mission::Hacx {
        Ver::Hacx
    } else if matches!(mode, GameMode::Shareware | GameMode::Registered) || mission == Mission::Doom2 {
        (1..=3)
            .filter_map(|i| wad.check(&format!("DEMO{i}")).filter(|&l| l > 0))
            .find_map(|l| match wad.data(l).first() {
                Some(0..=4) => Some(Ver::V12),
                Some(106) => Some(Ver::V1666),
                Some(107) => Some(Ver::V17),
                Some(108) => Some(Ver::V18),
                Some(109) => Some(Ver::V19),
                _ => None,
            })
            .unwrap_or(Ver::V19)
    } else if mode == GameMode::Retail {
        Ver::Ultimate
    } else {
        Ver::Final
    };
    if ver <= Ver::V12 && o.deathmatch == 2 {
        o.deathmatch = 1;
    }
    if ver < Ver::Ultimate && mode == GameMode::Retail {
        mode = GameMode::Registered;
    }
    if ver < Ver::Final && matches!(mission, Mission::Tnt | Mission::Plut) {
        mission = Mission::Doom2;
    }
    (mode, mission, ver)
}

impl Game {
    pub fn new(mut opts: Opts) -> Game {
        let mut wad = Wad::default();
        let add = |wad: &mut Wad, f: &str| wad.add_file(f).unwrap_or_else(|e| panic!("{e}"));
        add(&mut wad, &opts.iwad);
        let (mode, mission, ver) = identify(&wad, &mut opts);
        // the DEHACKED lump of the IWAD only
        let deh = wad.check("DEHACKED").filter(|_| !opts.nodeh);
        let gfx_wad_lumps = wad.lumps.len();
        for f in opts.files.clone() {
            add(&mut wad, &f);
        }
        if let Some(d) = opts.playdemo.clone() {
            // X.lmp is loaded after the IWAD, so it wins over a lump named X;
            // a plain file X is taken when the name cannot be a lump
            let lmp = format!("{d}.lmp");
            let file = |f: &str| std::path::Path::new(f).is_file();
            let f = if file(&lmp) { lmp } else { d.clone() };
            if f != d || (file(&d) && (d.contains(['/', '.']) || wad.check(&d).is_none())) {
                let data = std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e}"));
                wad.add_lump("\u{1}DEMO", data);
                opts.playdemo = Some("\u{1}DEMO".into());
            }
        }
        let gfx = Gfx::load(&wad, wad.lumps.len() > gfx_wad_lumps && !opts.files.is_empty());
        let cutoff = match mode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
        };
        let (nt, nf) = (gfx.textures.len() as i32, gfx.numflats as i32);
        let skyflatnum = gfx.flat(&wad, b"F_SKY1\0\0");
        let mut g = Game {
            switchlist: gfx.switch_list(cutoff),
            anims: gfx.anims(&wad),
            texturetranslation: (0..=nt).collect(),
            flattranslation: (0..=nf).collect(),
            skyflatnum,
            deathmatch: opts.deathmatch,
            nomonsters: opts.nomonsters,
            respawnparm: opts.respawn,
            fastparm: opts.fast,
            snd: Snd::new(3),
            menu: crate::menu::Menu::new(opts.screenblocks, opts.detail),
            opts,
            wad,
            gfx,
            v: Video::new(),
            st: St::new(),
            hu: Hu::default(),
            am: Default::default(),
            wi: Wi::default(),
            wb: Wb::default(),
            fin: Default::default(),
            input: Default::default(),
            strings: STRINGS.iter().map(|&(k, v)| (k, v.to_string())).collect(),
            pars: PARS,
            cpars: CPARS,
            mode,
            mission,
            ver,
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            gamestate: GState::DemoScreen,
            wipegamestate: Some(GState::DemoScreen),
            gameaction: GAction::Nothing,
            gametic: 0,
            levelstarttic: 0,
            gameskill: 0,
            gameepisode: 1,
            gamemap: 1,
            paused: false,
            usergame: false,
            netgame: false,
            netdemo: false,
            respawnmonsters: false,
            secretexit: false,
            skytexture: 0,
            d_new: (0, 1, 1),
            quit: false,
            demoplayback: false,
            singledemo: false,
            defdemoname: String::new(),
            demo: Vec::new(),
            demo_p: 0,
            demorecording: None,
            advancedemo: false,
            demosequence: -1,
            pagetic: 0,
            pagename: "TITLEPIC",
            savegameslot: 0,
            savedescription: String::new(),
            loadname: String::new(),
            players: std::array::from_fn(|_| Player::new()),
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            bodyque: [NIL; BODYQUESIZE],
            bodyqueslot: 0,
            rndindex: 0,
            prndindex: 0,
            leveltime: 0,
            thinkers: Vec::new(),
            mo: Vec::new(),
            sp: Vec::new(),
            vertexes: Vec::new(),
            lines: Vec::new(),
            sides: Vec::new(),
            sectors: Vec::new(),
            subsectors: Vec::new(),
            segs: Vec::new(),
            nodes: Vec::new(),
            linebuf: Vec::new(),
            blockmap: Vec::new(),
            blocklinks: Vec::new(),
            bmapwidth: 0,
            bmapheight: 0,
            bmaporgx: 0,
            bmaporgy: 0,
            reject: Vec::new(),
            playerstarts: Default::default(),
            deathmatchstarts: Vec::new(),
            itemrespawnque: [(MapThing::default(), 0); 128],
            iquehead: 0,
            iquetail: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            activeceilings: [NIL; 30],
            activeplats: [NIL; 30],
            buttons: [crate::spec::NO_BUTTON; 16],
            linespecials: Vec::new(),
            level_timer: false,
            level_time_count: 0,
            onground: false,
            validcount: 1,
            tmthing: NIL,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: NIL,
            floatok: false,
            spechit: Vec::new(),
            numspechit: 0,
            crushchange: 0,
            nofit: 0,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            linetarget: NIL,
            shootthing: NIL,
            shootz: 0,
            la_damage: 0,
            attackrange: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            bulletslope: 0,
            trace: Divline::default(),
            strace: Divline::default(),
            t2x: 0,
            t2y: 0,
            sightzstart: 0,
            intercepts: Vec::new(),
            slidemo: NIL,
            tmxmove: 0,
            tmymove: 0,
            bestslidefrac: 0,
            bestslideline: NIL,
            usething: NIL,
            bombspot: NIL,
            bombsource: NIL,
            bombdamage: 0,
            soundtarget: NIL,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: 0,
            corpsehit: NIL,
            viletryx: 0,
            viletryy: 0,
        };
        if let Some(l) = deh {
            g.apply_dehacked(l);
        }
        g
    }

    // ---- random numbers --------------------------------------------------------

    pub fn p_random(&mut self) -> i32 {
        self.prndindex = self.prndindex.wrapping_add(1);
        RNDTABLE[self.prndindex as usize] as i32
    }
    /// P_Random() - P_Random(), left call first
    pub fn p_random_diff(&mut self) -> i32 {
        let a = self.p_random();
        a - self.p_random()
    }
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = self.rndindex.wrapping_add(1);
        RNDTABLE[self.rndindex as usize] as i32
    }

    pub fn msg(&mut self, pn: usize, key: &str) {
        let s = self.strings.get(key).cloned().unwrap_or_else(|| key.to_string());
        self.players[pn].message = Some(s);
    }

    // ---- main state machine ----------------------------------------------------

    pub fn g_ticker(&mut self) {
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PState::Reborn {
                self.g_do_reborn(i);
            }
        }
        while self.gameaction != GAction::Nothing {
            match self.gameaction {
                GAction::LoadLevel => self.g_do_load_level(),
                GAction::NewGame => self.g_do_new_game(),
                GAction::LoadGame => self.g_do_load_game(),
                GAction::SaveGame => self.g_do_save_game(),
                GAction::PlayDemo => self.g_do_play_demo(),
                GAction::Completed => self.g_do_completed(),
                GAction::Victory => self.f_start_finale(),
                GAction::WorldDone => self.g_do_world_done(),
                GAction::Screenshot | GAction::Nothing => self.gameaction = GAction::Nothing,
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            // consistancy and chatchar of the local command are never used
            self.players[i].cmd = if i == self.consoleplayer { self.input.cmd } else { TicCmd::default() };
            if self.demoplayback {
                self.g_read_demo_ticcmd(i);
                if self.quit {
                    return;
                }
            }
            if self.demorecording.is_some() {
                self.g_write_demo_ticcmd(i);
            }
            if self.players[i].cmd.forwardmove > 0x32 && self.gametic & 31 == 0 && (self.gametic >> 5) & 3 == i as i32 {
                let name = ["HUSTR_PLRGREEN", "HUSTR_PLRINDIGO", "HUSTR_PLRBROWN", "HUSTR_PLRRED"][i];
                let s = format!("{}is turbo!", self.strings[name]);
                self.players[self.consoleplayer].message = Some(s);
            }
        }
        for i in 0..4 {
            let b = self.players[i].cmd.buttons;
            if self.playeringame[i] && b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => self.paused = !self.paused,
                    2 => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((b & 0x1C) >> 2) as i32;
                        self.gameaction = GAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GState::Level => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            GState::Intermission => self.wi_ticker(),
            GState::Finale => self.f_ticker(),
            GState::DemoScreen => {
                self.pagetic -= 1;
                if self.pagetic < 0 {
                    self.advancedemo = true;
                }
            }
        }
    }

    // ---- new game and level load --------------------------------------------------

    pub fn g_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.paused = false;
        let skill = skill.min(4);
        let mut episode = episode;
        let mut map = map;
        if self.ver >= Ver::Ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            episode = episode.clamp(1, 3);
        }
        if episode > 1 && self.mode == GameMode::Shareware {
            episode = 1;
        }
        map = map.max(1);
        if map > 9 && self.mode != GameMode::Commercial {
            map = 9;
        }
        self.rndindex = 0;
        self.prndindex = 0;
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.states[s].tics >>= 1;
            }
            for t in [MT_BRUISERSHOT, MT_HEADSHOT, MT_TROOPSHOT] {
                self.mobjinfo[t].speed = 20 * FRACUNIT;
            }
        } else if skill != 4 && self.gameskill == 4 {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.states[s].tics <<= 1;
            }
            self.mobjinfo[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        for p in &mut self.players {
            p.playerstate = PState::Reborn;
        }
        self.usergame = true;
        self.demoplayback = false;
        self.am.active = false;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.set_sky();
        self.g_do_load_level();
    }

    pub fn set_sky(&mut self) {
        let name = if self.mode == GameMode::Commercial {
            match self.gamemap {
                ..=11 => "SKY1".to_string(),
                12..=20 => "SKY2".to_string(),
                _ => "SKY3".to_string(),
            }
        } else {
            format!("SKY{}", self.gameepisode.clamp(1, 4))
        };
        self.skytexture = self.gfx.texture(&name8(name.as_bytes()));
    }

    pub fn g_do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        if self.wipegamestate == Some(GState::Level) {
            self.wipegamestate = None;
        }
        self.gamestate = GState::Level;
        for i in 0..4 {
            let p = &mut self.players[i];
            if self.playeringame[i] && p.playerstate == PState::Dead {
                p.playerstate = PState::Reborn;
            }
            p.frags = [0; 4];
        }
        self.p_setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GAction::Nothing;
        self.input.clear();
        self.paused = false;
    }

    pub fn g_defered_init_new(&mut self, skill: i32, ep: i32, map: i32) {
        self.d_new = (skill, ep, map);
        self.gameaction = GAction::NewGame;
    }

    fn g_do_new_game(&mut self) {
        self.demoplayback = false;
        self.g_single_player();
        let (s, e, m) = self.d_new;
        self.g_init_new(s, e, m);
        self.gameaction = GAction::Nothing;
    }

    fn g_single_player(&mut self) {
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [self.playeringame[0], false, false, false];
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
    }

    // ---- players --------------------------------------------------------------------

    pub fn g_player_reborn(&mut self, pn: usize) {
        let o = &self.players[pn];
        let mut p = Player {
            frags: o.frags,
            killcount: o.killcount,
            itemcount: o.itemcount,
            secretcount: o.secretcount,
            cmd: TicCmd::default(),
            ..Player::new()
        };
        p.usedown = true;
        p.attackdown = true;
        p.health = 100;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST] = true;
        p.weaponowned[WP_PISTOL] = true;
        p.ammo[0] = 50;
        p.maxammo = [200, 50, 300, 50];
        self.players[pn] = p;
    }

    fn g_check_spot(&mut self, pn: usize, mt: &MapThing) -> bool {
        let (x, y) = (mt.x << 16, mt.y << 16);
        let mo = self.players[pn].mo;
        if mo == NIL {
            return !(0..pn).any(|i| {
                let m = self.players[i].mo;
                m != NIL && self.mo[m].x == x && self.mo[m].y == y
            });
        }
        if !self.p_check_position(mo, x, y) {
            return false;
        }
        let slot = self.bodyqueslot % BODYQUESIZE;
        if self.bodyqueslot >= BODYQUESIZE {
            self.p_remove_mobj(self.bodyque[slot]);
        }
        self.bodyque[slot] = mo;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let an = (ANG45.wrapping_mul((mt.angle / 45) as u32) >> 19) as usize;
        // the DOS executable indexes before the tables for angles >= 180 degrees
        let (xa, ya) = match an {
            4096 => (FINETANGENT[2048], FINETANGENT[0]),
            5120 => (FINETANGENT[3072], FINETANGENT[1024]),
            6144 => (FINESINE[0], FINETANGENT[2048]),
            7168 => (FINESINE[1024], FINETANGENT[3072]),
            _ => (finecosine(an), finesine(an)),
        };
        let fh = self.sectors[self.subsectors[ss].sector].floorheight;
        let f = self.p_spawn_mobj(x + 20 * xa, y + 20 * ya, fh, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.s_start(Origin::Mobj(f), sfx_telept);
        }
        true
    }

    pub fn g_death_match_spawn_player(&mut self, pn: usize) {
        let n = self.deathmatchstarts.len();
        if n < 4 {
            panic!("Only {n} deathmatch spots, 4 required");
        }
        for _ in 0..20 {
            let i = self.p_random() as usize % n;
            let mt = self.deathmatchstarts[i];
            if self.g_check_spot(pn, &mt) {
                self.deathmatchstarts[i].typ = pn as i32 + 1;
                self.p_spawn_player(self.deathmatchstarts[i]);
                return;
            }
        }
        self.p_spawn_player(self.playerstarts[pn]);
    }

    fn g_do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GAction::LoadLevel;
            return;
        }
        let m = self.players[pn].mo;
        if m != NIL {
            self.mo[m].player = NIL;
        }
        if self.deathmatch != 0 {
            self.g_death_match_spawn_player(pn);
            return;
        }
        let own = self.playerstarts[pn];
        if self.g_check_spot(pn, &own) {
            self.p_spawn_player(own);
            return;
        }
        for i in 0..4 {
            let mut mt = self.playerstarts[i];
            if self.g_check_spot(pn, &mt) {
                mt.typ = pn as i32 + 1;
                self.p_spawn_player(mt);
                self.playerstarts[i].typ = i as i32 + 1;
                return;
            }
        }
        self.p_spawn_player(own);
    }

    // ---- level completion ---------------------------------------------------------------

    pub fn g_exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GAction::Completed;
    }
    pub fn g_secret_exit_level(&mut self) {
        self.secretexit = !(self.mode == GameMode::Commercial && self.wad.check("MAP31").is_none());
        self.gameaction = GAction::Completed;
    }

    fn g_do_completed(&mut self) {
        self.gameaction = GAction::Nothing;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let p = &mut self.players[i];
            p.powers = [0; 6];
            p.cards = [false; 6];
            p.extralight = 0;
            p.fixedcolormap = 0;
            p.damagecount = 0;
            p.bonuscount = 0;
            if p.mo != NIL {
                self.mo[p.mo].flags &= !MF_SHADOW;
            }
        }
        if self.am.active {
            self.am_stop();
        }
        let com = self.mode == GameMode::Commercial;
        if !com {
            if (self.ver == Ver::Chex && self.gamemap == 5) || self.gamemap == 8 {
                self.gameaction = GAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for p in &mut self.players {
                    p.didsecret = true;
                }
            }
        }
        let map = self.gamemap;
        let w = &mut self.wb;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = self.gameepisode - 1;
        w.last = map - 1;
        if com {
            if self.secretexit {
                match map {
                    15 => w.next = 30,
                    31 => w.next = 31,
                    _ => {} // stale value kept
                }
            } else {
                w.next = if map == 31 || map == 32 { 15 } else { map };
            }
        } else if self.secretexit {
            w.next = 8;
        } else if map == 9 {
            w.next = [3, 5, 6, 2][(self.gameepisode - 1).clamp(0, 3) as usize];
        } else {
            w.next = map;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.partime = 35
            * if com {
                self.cpars.get(map as usize - 1).copied().unwrap_or(0)
            } else {
                self.pars.get(self.gameepisode as usize).map_or(0, |p| p[map as usize])
            };
        w.pnum = self.consoleplayer;
        for i in 0..4 {
            let p = &self.players[i];
            w.plyr[i] = WbPlayer {
                ingame: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
            };
        }
        self.gamestate = GState::Intermission;
        self.am.active = false;
        self.wi_start();
    }

    pub fn g_world_done(&mut self) {
        self.gameaction = GAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.mode == GameMode::Commercial
            && (matches!(self.gamemap, 6 | 11 | 20 | 30) || (matches!(self.gamemap, 15 | 31) && self.secretexit))
        {
            self.f_start_finale();
        }
    }

    fn g_do_world_done(&mut self) {
        self.gamestate = GState::Level;
        self.gamemap = self.wb.next + 1;
        self.g_do_load_level();
        self.gameaction = GAction::Nothing;
    }

    // ---- demos ------------------------------------------------------------------------------

    pub fn g_defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GAction::PlayDemo;
    }

    fn g_do_play_demo(&mut self) {
        self.gameaction = GAction::Nothing;
        self.demo = self.wad.get(&self.defdemoname).to_vec();
        let d = &self.demo;
        let code = match self.ver {
            Ver::V1666 => 106,
            Ver::V17 => 107,
            Ver::V18 => 108,
            _ => 109,
        };
        let v = d.first().copied().unwrap_or(0xFF);
        let old = v <= 4 && self.ver <= Ver::V12;
        if v != code && !old {
            panic!("Demo is from a different game version! (read {v}, should be {code})");
        }
        let b = |i: usize| d.get(i).copied().unwrap_or(0) as i32;
        let h = if old { 0 } else { 1 };
        let (skill, ep, map) = (b(h), b(h + 1), b(h + 2));
        let mut o = h + 3;
        if old {
            self.deathmatch = 0;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
        } else {
            self.deathmatch = b(o);
            self.respawnparm = b(o + 1) != 0;
            self.fastparm = b(o + 2) != 0;
            self.nomonsters = b(o + 3) != 0;
            self.consoleplayer = b(o + 4) as usize & 3;
            o += 5;
        }
        self.playeringame = std::array::from_fn(|i| b(o + i) != 0);
        self.demo_p = o + 4;
        if self.playeringame[1] {
            self.netgame = true;
            self.netdemo = true;
        }
        self.g_init_new(skill, ep, map);
        self.usergame = false;
        self.demoplayback = true;
    }

    fn g_read_demo_ticcmd(&mut self, i: usize) {
        let p = self.demo_p;
        if self.demo.get(p).copied().unwrap_or(0x80) == 0x80 || p + 4 > self.demo.len() {
            self.g_check_demo_status();
            return;
        }
        let c = &mut self.players[i].cmd;
        c.forwardmove = self.demo[p] as i8;
        c.sidemove = self.demo[p + 1] as i8;
        c.angleturn = ((self.demo[p + 2] as u16) << 8) as i16;
        c.buttons = self.demo[p + 3];
        self.demo_p += 4;
    }

    pub fn g_check_demo_status(&mut self) -> bool {
        if self.demoplayback {
            if self.singledemo {
                self.quit = true;
                return true;
            }
            self.demoplayback = false;
            self.g_single_player();
            self.advancedemo = true;
            return true;
        }
        if let Some(name) = self.demorecording.take() {
            self.demo.push(0x80);
            match std::fs::write(&name, &self.demo) {
                Ok(()) => println!("Demo {name} recorded"),
                Err(e) => eprintln!("{name}: {e}"),
            }
            self.quit = true;
        }
        false
    }

    /// Header for -record, written when the main loop starts.
    pub fn g_begin_recording(&mut self) {
        self.demo = vec![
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
        self.demo.extend(self.playeringame.iter().map(|&b| b as u8));
    }

    fn g_write_demo_ticcmd(&mut self, i: usize) {
        if self.input.held(b'q') {
            self.g_check_demo_status();
            return;
        }
        let c = &mut self.players[i].cmd;
        let a = ((c.angleturn as i32 + 128) >> 8) as u8;
        c.angleturn = ((a as u16) << 8) as i16;
        let rec = [c.forwardmove as u8, c.sidemove as u8, a, c.buttons];
        self.demo.extend(rec);
    }

    // ---- title loop ---------------------------------------------------------------------------

    pub fn d_start_title(&mut self) {
        self.gameaction = GAction::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }

    pub fn d_do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GAction::Nothing;
        let n = if matches!(self.ver, Ver::Ultimate | Ver::Final) { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let com = self.mode == GameMode::Commercial;
        let mut page = |tics, name| {
            self.gamestate = GState::DemoScreen;
            self.pagetic = tics;
            self.pagename = name;
        };
        match self.demosequence {
            0 => {
                page(if com { 385 } else { 170 }, "TITLEPIC");
                self.s_change_music(if com { mus_dm2ttl } else { mus_intro });
            }
            1 => self.g_defered_play_demo("demo1"),
            2 => page(200, "CREDIT"),
            3 => self.g_defered_play_demo("demo2"),
            4 if com => {
                page(385, "TITLEPIC");
                self.s_change_music(mus_dm2ttl);
            }
            4 => {
                let n = if self.ver >= Ver::Ultimate { "CREDIT" } else { "HELP2" };
                self.gamestate = GState::DemoScreen;
                self.pagetic = 200;
                self.pagename = n;
            }
            5 => self.g_defered_play_demo("demo3"),
            _ => self.g_defered_play_demo("demo4"),
        }
    }
}
