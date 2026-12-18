//! Creating the game from the game file: game, edition, version, patches (chapter 16 §16.2, chapter 01 §1).

use super::info::Info;
use super::level::Level;
use super::textures::TextureSet;
use super::wad::Wad;
use super::*;

pub struct StartOptions {
    pub iwad: String,
    pub files: Vec<String>,
    pub gameversion: Option<String>,
    pub pack: Option<String>,
    pub nodeh: bool,
    pub nosound: bool,
}

pub fn version_from_name(n: &str) -> Option<GameVersion> {
    Some(match n {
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
        _ => return None,
    })
}

impl Game {
    pub fn new(opts: &StartOptions) -> Game {
        let mut wad = Wad::new();
        if let Err(e) = wad.add_file(&opts.iwad) { fatal(&e); }
        // game, by file name
        let base = std::path::Path::new(&opts.iwad).file_name().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
        let mut mission = match base.as_str() {
            "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => GameMission::Doom2,
            "plutonia.wad" => GameMission::Plutonia,
            "tnt.wad" => GameMission::Tnt,
            "doom.wad" | "doom1.wad" | "freedoom1.wad" => GameMission::Doom,
            "chex.wad" => GameMission::Chex,
            "hacx.wad" => GameMission::Hacx,
            _ => {
                let mut m = None;
                for i in 0..wad.lumps.len() {
                    let n = super::wad::name_str(&wad.lumps[i].name);
                    if n == "MAP01" {
                        m = Some(GameMission::Doom2);
                        break;
                    }
                    if n == "E1M1" {
                        m = Some(GameMission::Doom);
                        break;
                    }
                }
                m.unwrap_or_else(|| fatal("Unknown or invalid IWAD file."))
            }
        };
        // edition
        let mut mode = if mission == GameMission::Doom || mission == GameMission::Chex {
            if wad.check_num("E4M1").is_some() {
                GameMode::Retail
            } else if wad.check_num("E3M1").is_some() {
                GameMode::Registered
            } else {
                GameMode::Shareware
            }
        } else {
            GameMode::Commercial
        };
        if mission == GameMission::Doom2 {
            if let Some(p) = &opts.pack {
                mission = match p.to_lowercase().as_str() {
                    "doom2" => GameMission::Doom2,
                    "tnt" => GameMission::Tnt,
                    "plutonia" => GameMission::Plutonia,
                    _ => fatal(&format!("Unknown pack {}", p)),
                };
            }
        }
        // version
        let version = if let Some(v) = &opts.gameversion {
            match version_from_name(v) {
                Some(v) => v,
                None => {
                    eprintln!("Supported game versions: 1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex");
                    fatal(&format!("Unknown game version '{}'", v))
                }
            }
        } else {
            match mission {
                GameMission::Chex => GameVersion::Chex,
                GameMission::Hacx => GameVersion::Hacx,
                GameMission::Tnt | GameMission::Plutonia => GameVersion::Final,
                GameMission::Doom if mode == GameMode::Retail => GameVersion::Ultimate,
                _ => {
                    let mut v = None;
                    for name in ["DEMO1", "DEMO2", "DEMO3"] {
                        if let Some(l) = wad.check_num(name) {
                            if l == 0 {
                                continue;
                            }
                            let d = wad.lump(l);
                            match d.first() {
                                Some(0..=4) => v = Some(GameVersion::V1_2),
                                Some(106) => v = Some(GameVersion::V1_666),
                                Some(107) => v = Some(GameVersion::V1_7),
                                Some(108) => v = Some(GameVersion::V1_8),
                                Some(109) => v = Some(GameVersion::V1_9),
                                _ => {}
                            }
                            if v.is_some() {
                                break;
                            }
                        }
                    }
                    v.unwrap_or(GameVersion::V1_9)
                }
            }
        };
        if version < GameVersion::Ultimate && mode == GameMode::Retail {
            mode = GameMode::Registered;
        }
        if version < GameVersion::Final && (mission == GameMission::Tnt || mission == GameMission::Plutonia) {
            mission = GameMission::Doom2;
        }
        // patches
        let mut info = Info::new();
        if !opts.nodeh {
            if wad.check_num("FREEDOOM").is_some() {
                if let Some(l) = wad.check_num("DEHACKED") {
                    let d = wad.lump(l).to_vec();
                    info.apply_dehacked(&d, false);
                }
            }
            if mission == GameMission::Hacx {
                if let Some(l) = wad.check_num("DEHACKED") {
                    let d = wad.lump(l).to_vec();
                    info.apply_dehacked(&d, false);
                } else {
                    fatal("Hacx needs its DEHACKED lump");
                }
            }
        }
        // test hook: an extra patch file named by the environment (not part of the game)
        if let Ok(path) = std::env::var("TS_DEH") {
            if let Ok(d) = std::fs::read(&path) {
                info.apply_dehacked(&d, false);
            }
        }
        // added files
        let freedoom = wad.check_num("FREEDOOM").is_some();
        if !opts.files.is_empty() && !freedoom {
            if mode == GameMode::Shareware {
                fatal("You cannot -file with the shareware version. Register!");
            }
            if mode == GameMode::Registered {
                let need = [
                    "e2m1", "e2m2", "e2m3", "e2m4", "e2m5", "e2m6", "e2m7", "e2m8", "e2m9", "e3m1", "e3m3", "e3m4", "e3m5", "e3m6", "e3m7", "e3m8",
                    "e3m9", "dphoof", "bfgga0", "heada1", "cybra1", "spida1d1",
                ];
                for n in need {
                    if wad.check_num(n).is_none() {
                        fatal("This is not the registered version.");
                    }
                }
            }
        }
        for f in &opts.files {
            if let Err(e) = wad.add_file(f) { eprintln!("{}", e); }
        }
        let tex = TextureSet::load(&wad);
        let mut g = Game::blank(wad, info, tex);
        g.gamemode = mode;
        g.gamemission = mission;
        g.gameversion = version;
        g.sound.enabled = !opts.nosound;
        g.skyflatnum = g.tex.flat_num(&g.wad, &super::wad::name8("F_SKY1"));
        g.init_picanims();
        g.init_switch_list();
        g.texturetranslation = (0..g.tex.textures.len() as i32 + 1).collect();
        g.flattranslation = (0..g.tex.numflats as i32 + 1).collect();
        g.classic = cfg!(feature = "classic");
        g
    }

    fn blank(wad: Wad, info: Info, tex: TextureSet) -> Game {
        let config = input::Config::defaults();
        Game {
            wad,
            info,
            tex,
            level: Level::default(),
            levellump: 0,
            gamemode: GameMode::Shareware,
            gamemission: GameMission::Doom,
            gameversion: GameVersion::V1_9,
            rng: Rng::default(),
            mobjs: Vec::new(),
            free_mobjs: Vec::new(),
            thinkers: Vec::new(),
            movers: Vec::new(),
            free_movers: Vec::new(),
            players: Default::default(),
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            gameskill: 0,
            gameepisode: 1,
            gamemap: 1,
            deathmatch: 0,
            netgame: false,
            solo_net: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            respawnmonsters: false,
            prev_skill_for_fast: 0,
            timelimit: 0,
            leveltime: 0,
            gametic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            wminfo: WbStart::default(),
            gameaction: GameAction::Nothing,
            gamestate: GameState::DemoScreen,
            paused: false,
            usergame: false,
            secretexit: false,
            viewactive: true,
            tmthing: None,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            spechit: vec![0; 64],
            numspechit: 0,
            floatok: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            attackrange: 0,
            linetarget: None,
            shootthing: None,
            shootz: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            la_damage: 0,
            validcount: 0,
            crushchange: false,
            nofit: false,
            in_change_sector: false,
            bombsource: None,
            bombspot: None,
            bombdamage: 0,
            usething: None,
            onground: false,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: None,
            secondslideline: None,
            slidemo: None,
            tmxmove: 0,
            tmymove: 0,
            trace: Default::default(),
            intercepts: Vec::new(),
            corpsehit: None,
            vileobj: None,
            viletryx: 0,
            viletryy: 0,
            sight_state: Default::default(),
            playerstarts: Default::default(),
            deathmatchstarts: Vec::new(),
            bodyque: [None; BODYQUESIZE],
            bodyqueslot: 0,
            itemrespawnque: [MapThing::default(); ITEMQUESIZE],
            itemrespawntime: [0; ITEMQUESIZE],
            iquehead: 0,
            iquetail: 0,
            activeceilings: [None; MAXCEILINGS],
            activeplats: [None; MAXPLATS],
            buttonlist: [Button::default(); MAXBUTTONS],
            scrolllines: Vec::new(),
            anims: Vec::new(),
            switchlist: Vec::new(),
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            levelTimer: false,
            levelTimeCount: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            skyflatnum: 0,
            skytexture: 0,
            sound: Default::default(),
            events: Vec::new(),
            tb: Default::default(),
            st_start_pending: false,
            hu_start_pending: false,
            automap_close_request: false,
            wipe_request: false,
            gl: Default::default(),
            input: input::InputState::from_config(&config),
            cheats: Default::default(),
            wi: Default::default(),
            finale: Default::default(),
            bulletslope: 0,
            menuactive: false,
            classic: false,
        }
    }
}
