//! The game: everything that decides the game state. Doesn't depend on SDL2 or drawing.
pub mod level;
pub mod types;
pub mod specials;
pub mod pmap;
pub mod demo;
pub mod mobj;
pub mod enemy;
pub mod pspr;
pub mod inter;
pub mod user;
pub mod flow;
#[cfg(test)]
mod stealth_tests;
pub mod save;
pub mod cheat;
pub mod dehacked;

use crate::fixed::*;
use crate::random::Random;
use crate::tables;
pub use types::*;
use level::Map;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Edition { Shareware, Registered, Retail, Commercial }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameVersion { V1_9, Ultimate }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState { Level, Intermission, Finale, DemoScreen }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction { Nothing, LoadLevel, NewGame, LoadGame, SaveGame, PlayDemo, Completed, Victory, WorldDone, Screenshot }

/// Mutable copies of the data tables (DEHACKED and fast monsters change them).
#[derive(Clone)]
pub struct Info {
    pub states: Vec<tables::State>,
    pub mobjinfo: Vec<tables::MobjInfo>,
    pub weapons: Vec<tables::WeaponInfo>,
    /// text key -> current text
    pub texts: std::collections::HashMap<String, String>,
    /// cheat key sequences by DEHACKED name
    pub cheats: std::collections::HashMap<String, Vec<u8>>,
    /// finale background overrides (BGFLATE1 ...)
    pub bg_overrides: std::collections::HashMap<String, String>,
    pub initial_health: i32,
    pub initial_bullets: i32,
    /// misc values patchable by DEHACKED (15)
    pub max_health: i32, pub max_armor: i32, pub green_armor_class: i32, pub blue_armor_class: i32,
    pub max_soulsphere: i32, pub soulsphere_health: i32, pub megasphere_health: i32,
    pub god_mode_health: i32, pub idfa_armor: i32, pub idfa_armor_class: i32, pub idkfa_armor: i32, pub idkfa_armor_class: i32,
    pub bfg_cells: i32, pub monsters_infight: bool,
    /// cheats that can never work (shortened two-digit codes)
    pub cheats_broken: std::collections::HashSet<String>,
}

impl Info {
    pub fn new() -> Info {
        let mut texts = std::collections::HashMap::new();
        for (k, v, _) in tables::TEXTS.iter() { texts.insert(k.to_string(), v.to_string()); }
        let mut cheats = std::collections::HashMap::new();
        for (k, v) in [("Change music", "idmus"), ("Chainsaw", "idchoppers"), ("God mode", "iddqd"), ("Ammo & Keys", "idkfa"), ("Ammo", "idfa"),
            ("No Clipping 1", "idspispopd"), ("No Clipping 2", "idclip"), ("Invincibility", "idbeholdv"), ("Berserk", "idbeholds"),
            ("Invisibility", "idbeholdi"), ("Radiation Suit", "idbeholdr"), ("Auto-map", "idbeholda"), ("Lite-Amp Goggles", "idbeholdl"),
            ("BEHOLD menu", "idbehold"), ("Level Warp", "idclev"), ("Player Position", "idmypos"), ("Map cheat", "iddt")] {
            cheats.insert(k.to_string(), v.as_bytes().to_vec());
        }
        Info { states: tables::STATES.to_vec(), mobjinfo: tables::MOBJINFO.to_vec(), weapons: tables::WEAPONINFO.to_vec(), texts, cheats,
            bg_overrides: Default::default(), initial_health: 100, initial_bullets: 50,
            max_health: 200, max_armor: 200, green_armor_class: 1, blue_armor_class: 2, max_soulsphere: 200, soulsphere_health: 100, megasphere_health: 200,
            god_mode_health: 100, idfa_armor: 200, idfa_armor_class: 2, idkfa_armor: 200, idkfa_armor_class: 2, bfg_cells: 40, monsters_infight: false, cheats_broken: Default::default() }
    }
    /// Current text for a DEHACKED patch name (e.g. GOTARMOR).
    pub fn by_patch(&self, name: &str) -> String {
        for (k, _, pn) in tables::TEXTS.iter() { if *pn == name { return self.text(k).to_string(); } }
        String::new()
    }
    /// Current text for a key of texts.json.
    pub fn text(&self, key: &str) -> &str { self.texts.get(key).map(|s| s.as_str()).unwrap_or("") }
}

pub const MAXPLAYERS: usize = 4;

#[derive(Clone, Copy, Debug)]
pub enum Thinker { Mobj(MobjId), Mover(usize), Removed }

/// Everything of the current level.
pub struct Level {
    pub map: Map,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<crate::game::specials::Mover>,
    pub leveltime: i32,
    pub totalkills: i32, pub totalitems: i32, pub totalsecret: i32,
    pub deathmatchstarts: Vec<level::MapThing>,
    pub bodyque: Vec<MobjId>,
    pub bodyqueslot: usize,
    pub itemrespawnque: std::collections::VecDeque<(level::MapThing, i32)>,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub spec: specials::SpecState,
}

/// Data handed to the intermission (01 §6.2).
#[derive(Clone, Debug, Default)]
pub struct WbPlayer { pub in_game: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4], pub score: i32 }
#[derive(Clone, Debug, Default)]
pub struct WbStart {
    pub epsd: i32, // 0-based episode
    pub didsecret: bool,
    pub last: i32, pub next: i32, // 0-based maps
    pub maxkills: i32, pub maxitems: i32, pub maxsecret: i32, pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

/// Options from the command line that affect the game.
#[derive(Clone, Default, Debug)]
pub struct Options {
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub turbo_scale: i32, // percent, 100 normal
    pub timelimit: i32,   // minutes
    pub nodraw: bool,
    pub devparm: bool,
}

/// The whole game state, plus the game-side sound starter.
pub struct Game {
    pub wad: std::sync::Arc<crate::wad::Wad>,
    pub assets: std::sync::Arc<crate::assets::Assets>,
    pub info: Info,
    pub rng: Random,
    pub edition: Edition,
    pub version: GameVersion,
    pub opts: Options,

    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub startskill: i32, pub startepisode: i32, pub startmap: i32,
    pub netgame: bool,
    pub deathmatch: i32,
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub respawnmonsters: bool,
    pub players: [Player; MAXPLAYERS],
    pub level: Option<Level>,
    pub paused: bool,
    /// set by the frontend: the menu is open
    pub menuactive: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub gametic: i32,
    pub wminfo: WbStart,
    pub secretexit: bool,
    pub skytexture: i32,
    pub prev_skill_for_fast: i32,
    /// player starts of the map (kept across levels, 04 §7.2)
    pub playerstarts: [level::MapThing; MAXPLAYERS],
    pub playerstart_known: [bool; MAXPLAYERS],

    /// Results that outlive a rule (00 §5, 05 §0.2)
    pub g: crate::game::pmap::Globals,

    /// demo
    pub demo: crate::game::demo::DemoState,
    /// save/load request data
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgame_path: Option<String>,
    pub save_dir: String,

    /// sound system (output only; never influences the game)
    pub sound: crate::sound::Sound,
    /// messages for the status bar/HUD etc. that the UI picks up
    pub ui_events: Vec<UiEvent>,
    /// Icon of Sin spit switch, never reset (06 §8)
    pub brain_easy: bool,
    pub d_skill: i32, pub d_episode: i32, pub d_map: i32,
    pub title: flow::TitleLoop,
    pub switchlist: Vec<i32>,
    pub anims: Vec<specials::Anim>,
    /// animated texture/flat translation (08 §11), kept across levels
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    /// the menu asked to save: the next command carries the save button
    pub send_save: bool,
    pub send_pause: bool,
    /// print stealth rule events (testing only, no effect on the game)
    pub trace: bool,
    /// the variant's rules (always on; -nostealth only to check the base engine against original recordings)
    pub stealth: bool,
}

/// Things the game tells the user interface.
#[derive(Clone, Debug)]
pub enum UiEvent {
    /// start the intermission with game.wminfo
    StartIntermission,
    /// start the finale
    StartFinale,
    /// a level has started (status bar, automap, hud reset)
    LevelStart,
    /// the local player was (re)spawned: status bar & messages start anew
    PlayerSpawned(usize),
    /// screenshot request
    Screenshot,
    /// the local player died: close the automap
    AutomapStop,
}

impl Level {
    /// A level with the given map and nothing else in it.
    pub fn new(map: Map) -> Level {
        Level { map, mobjs: Vec::new(), thinkers: Vec::new(), movers: Vec::new(), leveltime: 0, totalkills: 0, totalitems: 0, totalsecret: 0,
            deathmatchstarts: Vec::new(), bodyque: Vec::new(), bodyqueslot: 0,
            itemrespawnque: Default::default(), braintargets: Vec::new(), braintargeton: 0, brain_easy: false, level_timer: false, level_time_count: 0, spec: Default::default() }
    }
}

impl Game {
    pub fn new(wad: std::sync::Arc<crate::wad::Wad>, assets: std::sync::Arc<crate::assets::Assets>, edition: Edition, version: GameVersion) -> Game {
        Game {
            wad, assets, info: Info::new(), rng: Random::default(), edition, version, opts: Options { turbo_scale: 100, ..Default::default() },
            gamestate: GameState::DemoScreen, gameaction: GameAction::Nothing, gameskill: 2, gameepisode: 1, gamemap: 1,
            startskill: 2, startepisode: 1, startmap: 1, netgame: false, deathmatch: 0, playeringame: [true, false, false, false],
            consoleplayer: 0, displayplayer: 0, respawnmonsters: false, players: Default::default(), level: None, paused: false,
            menuactive: false, usergame: false, viewactive: true, gametic: 0, wminfo: WbStart::default(), secretexit: false, skytexture: 0,
            prev_skill_for_fast: 0, playerstarts: Default::default(), playerstart_known: [false; 4], g: Default::default(),
            demo: Default::default(), savegameslot: 0, savedescription: String::new(), loadgame_path: None, save_dir: ".".into(),
            sound: crate::sound::Sound::new(), ui_events: Vec::new(), brain_easy: false,
            d_skill: 2, d_episode: 1, d_map: 1, title: Default::default(), switchlist: Vec::new(), anims: Vec::new(),
            texturetranslation: Vec::new(), flattranslation: Vec::new(), send_save: false, send_pause: false, trace: false, stealth: true,
        }
    }
    pub fn commercial(&self) -> bool { self.edition == Edition::Commercial }
    pub fn lvl(&self) -> &Level { self.level.as_ref().unwrap() }
    pub fn lvl_mut(&mut self) -> &mut Level { self.level.as_mut().unwrap() }
}
