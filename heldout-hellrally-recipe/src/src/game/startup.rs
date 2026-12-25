//! Chapter 16 §16.2: choosing game, edition and version; creating the game.
use super::*;
use crate::wad::Wad;

pub struct StartOptions {
    pub iwad_name: String,
    pub gameversion: Option<String>,
    pub pack: Option<String>,
    pub nodeh: bool,
    pub nocheats: bool,
}

pub fn detect(wad: &Wad, opts: &StartOptions) -> (GameMode, GameVersion, bool) {
    let base = std::path::Path::new(&opts.iwad_name)
        .file_name()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let doom2 = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" | "plutonia.wad" | "tnt.wad" => true,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" | "chex.wad" | "hacx.wad" => false,
        _ => {
            let mut r = None;
            for l in &wad.lumps {
                let n = l.name_str();
                if n == "MAP01" {
                    r = Some(true);
                    break;
                }
                if n == "E1M1" {
                    r = Some(false);
                    break;
                }
            }
            match r {
                Some(d) => d,
                None => crate::fatal("Unknown or invalid IWAD file."),
            }
        }
    };
    let has = |name: &str| wad.lumps.iter().skip(1).any(|l| l.name_str() == name);
    let mut mode = if doom2 {
        GameMode::Commercial
    } else if has("E4M1") {
        GameMode::Retail
    } else if has("E3M1") {
        GameMode::Registered
    } else {
        GameMode::Shareware
    };
    if let Some(p) = &opts.pack {
        if !["doom2", "tnt", "plutonia"].contains(&p.to_ascii_lowercase().as_str()) {
            crate::fatal(&format!("Invalid parameter '{}' for -pack", p));
        }
    }
    let names = [
        ("1.2", GameVersion::V1_2),
        ("1.5", GameVersion::V1_5),
        ("1.666", GameVersion::V1_666),
        ("1.7", GameVersion::V1_7),
        ("1.8", GameVersion::V1_8),
        ("1.9", GameVersion::V1_9),
        ("hacx", GameVersion::Hacx),
        ("ultimate", GameVersion::Ultimate),
        ("final", GameVersion::Final),
        ("final2", GameVersion::Final2),
        ("chex", GameVersion::Chex),
    ];
    let version = if let Some(v) = &opts.gameversion {
        match names.iter().find(|n| n.0 == v.as_str()) {
            Some(n) => n.1,
            None => {
                eprintln!("Supported game versions:");
                for n in names {
                    eprintln!("\t{}", n.0);
                }
                crate::fatal(&format!("Unknown game version '{}'", v));
            }
        }
    } else if base == "chex.wad" {
        GameVersion::Chex
    } else if base == "hacx.wad" {
        GameVersion::Hacx
    } else if mode == GameMode::Retail {
        GameVersion::Ultimate
    } else if base == "tnt.wad" || base == "plutonia.wad" {
        GameVersion::Final
    } else {
        let mut v = GameVersion::V1_9;
        for d in ["DEMO1", "DEMO2", "DEMO3"] {
            let Some(i) = wad.first_index_named(d) else { continue };
            if i == 0 {
                continue;
            }
            let b = wad.lump(i).first().copied().unwrap_or(255);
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
    };
    if version < GameVersion::Ultimate && mode == GameMode::Retail {
        mode = GameMode::Registered;
    }
    (mode, version, doom2)
}

pub struct NewGameParams {
    pub wad: Arc<Wad>,
    pub assets: Arc<Assets>,
    pub mode: GameMode,
    pub version: GameVersion,
    pub nodeh: bool,
    pub nocheats: bool,
}

impl Game {
    pub fn new(p: NewGameParams) -> Game {
        let mut states: Vec<State> = STATES_INIT.to_vec();
        let mut weapons: Vec<WeaponInfo> = WEAPONS.to_vec();
        let mut texts = std::collections::HashMap::new();
        for &(k, t, _) in TEXTS.iter() {
            texts.insert(k.to_string(), t.to_string());
        }
        let mut cheat_codes = cheats::CheatCodes::default();
        if !p.nodeh && p.wad.check_num("FREEDOOM").is_some() {
            if let Some(d) = p.wad.get("DEHACKED") {
                let d = d.to_vec();
                dehacked::apply(
                    &d,
                    &mut dehacked::Patchable {
                        states: &mut states,
                        weapons: &mut weapons,
                        texts: &mut texts,
                        cheats: &mut cheat_codes,
                        use_cheats: !p.nocheats,
                    },
                );
            }
        }
        let has_map31 = p.wad.check_num("MAP31").is_some();
        let level = Level::empty();
        let mut g = Game {
            wad: p.wad,
            assets: p.assets,
            states,
            mobjinfo: MOBJINFO_INIT.to_vec(),
            texts,
            cheat_codes,
            gamemode: p.mode,
            gameversion: p.version,
            is_doom2: p.mode == GameMode::Commercial,
            has_map31,
            rng: Random::default(),
            level,
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            movers: Vec::new(),
            g: MapGlobals::default(),
            players: Default::default(),
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            playerstarts: [None; 4],
            deathmatchstarts: Vec::new(),
            itemrespawnque: Default::default(),
            activeceilings: Vec::new(),
            activeplats: Vec::new(),
            buttons: Vec::new(),
            linespeciallist: Vec::new(),
            levelclock: 0,
            leveltime: 0,
            gametic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            wminfo: Default::default(),
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            gameskill: 2,
            gameepisode: 1,
            gamemap: 1,
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            prev_skill_for_fast: 0,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            netgame: false,
            deathmatch: 0,
            paused: false,
            usergame: false,
            demoplayback: false,
            demorecording: false,
            viewactive: false,
            menuactive: false,
            automapactive: false,
            secretexit: false,
            wminfo_next: 0,
            skytexture: 0,
            totalrivals: 7,
            rivals_option: None,
            levelstarttic: 0,
            sounds: Vec::new(),
            timelimit: 0,
            leveltimer: None,
            turbo_scale: 100,
            kart: Default::default(),
            course: Default::default(),
            flow: Default::default(),
            demo: Default::default(),
            animations: Vec::new(),
            tex_trans: Vec::new(),
            flat_trans: Vec::new(),
            switchlist: Vec::new(),
            cheat_progress: Default::default(),
            message_queue: Vec::new(),
            weapons,
            stats: Default::default(),
        };
        g.flow.start_health = 100;
        g.flow.start_bullets = 50;
        g.init_picture_animations();
        g
    }
}
