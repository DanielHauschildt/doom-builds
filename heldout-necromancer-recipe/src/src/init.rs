//! Program start: game file, version, patch, Game construction (chapter 01 §1, chapter 16 §16.2).
use crate::args::Args;
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;
use crate::textures::TexData;
use crate::wad::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const IWAD_NAMES: [&str; 11] = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad",
    "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"];

fn search_dirs() -> Vec<PathBuf> {
    let mut d = vec![PathBuf::from(".")];
    if let Ok(exe) = std::env::current_exe() { if let Some(p) = exe.parent() { d.push(p.to_path_buf()); } }
    if let Ok(v) = std::env::var("DOOMWADDIR") { d.push(PathBuf::from(v)); }
    if let Ok(v) = std::env::var("DOOMWADPATH") { for p in v.split(':') { d.push(PathBuf::from(p)); } }
    for p in ["/usr/share/games/doom", "/usr/local/share/games/doom", "/usr/share/doom", "/usr/local/share/doom"] { d.push(PathBuf::from(p)); }
    d
}

pub fn find_iwad(args: &Args) -> String {
    if let Some(name) = args.value("-iwad") {
        if Path::new(&name).is_file() { return name; }
        for d in search_dirs() { let p = d.join(&name); if p.is_file() { return p.to_string_lossy().to_string(); } }
        fatal(&format!("IWAD file '{}' not found!", name));
    }
    for d in search_dirs() {
        for n in IWAD_NAMES { let p = d.join(n); if p.is_file() { return p.to_string_lossy().to_string(); } }
    }
    fatal("Game mode indeterminate.  No IWAD file was found.");
}

pub fn version_by_name(s: &str) -> Option<GameVersion> {
    Some(match s {
        "1.2" => GameVersion::V1_2, "1.5" => GameVersion::V1_5, "1.666" => GameVersion::V1_666, "1.7" => GameVersion::V1_7,
        "1.8" => GameVersion::V1_8, "1.9" => GameVersion::V1_9, "hacx" => GameVersion::Hacx, "ultimate" => GameVersion::Ultimate,
        "final" => GameVersion::Final, "final2" => GameVersion::Final2, "chex" => GameVersion::Chex, _ => return None,
    })
}

impl Game {
    pub fn new(wad: Wad) -> Game {
        let states: Vec<State> = STATES_INIT.to_vec();
        let mobjinfo: Vec<MobjInfo> = MOBJINFO_INIT.to_vec();
        let weaponinfo: Vec<WeaponInfo> = WEAPONINFO_INIT.to_vec();
        let mut cheat_codes = HashMap::new();
        for (_, c) in crate::dehacked::CHEAT_NAMES.iter() { cheat_codes.insert(*c, c.as_bytes().to_vec()); }
        Game {
            td: TexData::empty(),
            wad,
            states, mobjinfo, weaponinfo,
            texts: Texts::new(),
            cheat_codes,
            gamemode: GameMode::Retail,
            gameversion: GameVersion::Ultimate,
            gamemission: GameMission::Doom,
            skyflatnum: 0, skytexture: 0,
            deh_initial_health: 100, deh_initial_bullets: 50,
            variant: true,
            gameskill: 2, gameepisode: 1, gamemap: 1, deathmatch: 0, netgame: false, netdemo: false, solonet: false,
            respawnparm: false, fastparm: false, nomonsters: false, respawnmonsters: false,
            playeringame: [true, false, false, false], consoleplayer: 0, displayplayer: 0, ticdup: 1,
            timelimit: 0, turbo_scale: 100, nodraw: false, devparm: false,
            gameaction: GameAction::Nothing, gamestate: GameState::DemoScreen, paused: false, menuactive: false,
            automapactive: false, viewactive: true, usergame: false, gametic: 0, leveltime: 0, secretexit: false,
            wminfo: WbStart::default(), d_skill: 2, d_episode: 1, d_map: 1, savegameslot: 0,
            savedescription: String::new(), loadgame_name: String::new(), turbodetected: [false; 4],
            netcmds: [TicCmd::default(); 4], consistancy: [[0; 128]; 4], wipe_pending: false,
            screenshot_requested: false, automap_hides_view: false,
            demoplayback: false, demorecording: false, singledemo: false, timingdemo: false, demobuffer: Vec::new(),
            demo_p: 0, demoname: String::new(), defdemoname: String::new(), demo_maxsize: 0x20000, starttime: 0,
            demo_quit_key: false,
            advancedemo: false, demosequence: -1, pagetic: 0, pagename: String::new(),
            rng: Rng::default(), level: Level::default(), mobjs: Vec::new(), movers: Vec::new(), thinkers: Vec::new(),
            players: Default::default(), totalkills: 0, totalitems: 0, totalsecret: 0,
            playerstarts: [MapThing::default(); 4], playerstart_known: [false; 4], deathmatchstarts: Vec::new(),
            bodyque: [None; BODYQUESIZE], bodyqueslot: 0, itemrespawnque: [MapThing::default(); ITEMQUESIZE],
            itemrespawntime: [0; ITEMQUESIZE], iquehead: 0, iquetail: 0,
            activeceilings: [None; MAXCEILINGS], activeplats: [None; MAXPLATS], buttonlist: [Button::default(); MAXBUTTONS],
            linespeciallist: Vec::new(), level_timer: false, level_time_count: 0, anims: Vec::new(),
            texturetranslation: Vec::new(), flattranslation: Vec::new(), switchlist: Vec::new(),
            braintargets: Vec::new(), braintargeton: 0, brain_easy: false,
            tmthing: None, tmflags: 0, tmx: 0, tmy: 0, tmbbox: [0; 4], tmfloorz: 0, tmceilingz: 0, tmdropoffz: 0,
            ceilingline: None, spechit: Vec::new(), numspechit: 0, floatok: false, opentop: 0, openbottom: 0,
            openrange: 0, lowfloor: 0, validcount: 1, attackrange: 0, linetarget: None, shootthing: None, shootz: 0,
            aimslope: 0, topslope: 0, bottomslope: 0, la_damage: 0, bulletslope: 0, bombsource: None, bombspot: 0,
            bombdamage: 0, crushchange: false, nofit: false, in_change_sector: false, onground: false, usething: 0,
            slidemo: 0, bestslidefrac: 0, secondslidefrac: 0, bestslideline: None, secondslideline: None,
            tmxmove: 0, tmymove: 0, intercepts: Vec::new(), trace: Divline::default(), vileobj: 0, corpsehit: None,
            viletryx: 0, viletryy: 0, sightzstart: 0, s_topslope: 0, s_bottomslope: 0, strace: Divline::default(),
            t2x: 0, t2y: 0, soundtarget_mo: None, level_lumpnum: 0, coop_frags_shown: false,
            snd: Default::default(), video: Default::default(), rend: Default::default(), ui: Default::default(), input: Default::default(),
        }
    }

    /// Chapter 16 §16.2: game, edition, version.
    pub fn identify(&mut self, iwad_path: &str, args: &Args) {
        let fname = Path::new(iwad_path).file_name().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let mission = match fname.as_str() {
            "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => GameMission::Doom2,
            "plutonia.wad" => GameMission::Plutonia,
            "tnt.wad" => GameMission::Tnt,
            "doom.wad" | "doom1.wad" | "freedoom1.wad" => GameMission::Doom,
            "chex.wad" => GameMission::Chex,
            "hacx.wad" => GameMission::Hacx,
            _ => {
                let mut m = None;
                for l in &self.wad.lumps {
                    let n = name_str(&l.name);
                    if n == "MAP01" { m = Some(GameMission::Doom2); break; }
                    if n == "E1M1" { m = Some(GameMission::Doom); break; }
                }
                m.unwrap_or_else(|| fatal("Unknown or invalid IWAD file."))
            }
        };
        let has = |w: &Wad, n: &str| -> bool { matches!(w.check_num(n), Some(i) if i > 0) };
        let mut mission = mission;
        let mode = match mission {
            GameMission::Doom | GameMission::Chex => {
                if has(&self.wad, "E4M1") { GameMode::Retail } else if has(&self.wad, "E3M1") { GameMode::Registered } else { GameMode::Shareware }
            }
            _ => {
                if let Some(p) = args.value("-pack") {
                    mission = match p.to_ascii_lowercase().as_str() {
                        "doom2" => GameMission::Doom2, "tnt" => GameMission::Tnt, "plutonia" => GameMission::Plutonia,
                        _ => fatal(&format!("Invalid parameter '{}' for -pack", p)),
                    };
                }
                GameMode::Commercial
            }
        };
        let version = if let Some(v) = args.value("-gameversion") {
            version_by_name(&v).unwrap_or_else(|| {
                eprintln!("Supported game versions: 1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex");
                fatal(&format!("Unknown game version '{}'", v));
            })
        } else {
            match mission {
                GameMission::Chex => GameVersion::Chex,
                GameMission::Hacx => GameVersion::Hacx,
                GameMission::Tnt | GameMission::Plutonia => GameVersion::Final,
                GameMission::Doom if mode == GameMode::Retail => GameVersion::Ultimate,
                _ => {
                    let mut v = GameVersion::V1_9;
                    for d in ["DEMO1", "DEMO2", "DEMO3"] {
                        let Some(i) = self.wad.check_num(d) else { continue; };
                        if i == 0 { continue; }
                        let Some(&b) = self.wad.lump(i).first() else { continue; };
                        let found = match b { 0..=4 => Some(GameVersion::V1_2), 106 => Some(GameVersion::V1_666),
                            107 => Some(GameVersion::V1_7), 108 => Some(GameVersion::V1_8), 109 => Some(GameVersion::V1_9), _ => None };
                        if let Some(f) = found { v = f; break; }
                    }
                    v
                }
            }
        };
        let mut mode = mode;
        if version < GameVersion::Ultimate && mode == GameMode::Retail { mode = GameMode::Registered; }
        if version < GameVersion::Final && matches!(mission, GameMission::Tnt | GameMission::Plutonia) { mission = GameMission::Doom2; }
        self.gamemode = mode;
        self.gamemission = mission;
        self.gameversion = version;
    }

    /// Everything that needs the final set of lumps.
    pub fn init_data(&mut self) {
        self.td = TexData::load(&self.wad);
        self.init_pic_anims();
        self.init_switch_list();
        self.skyflatnum = match self.wad.check_num("F_SKY1") { Some(l) => l as i32 - self.td.firstflat as i32, None => -1 };
    }
}

#[allow(dead_code)]
fn _unused() -> Fixed { 0 }
