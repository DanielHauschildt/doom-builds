//! The game: everything that decides the game state, and the state of the
//! screens drawn over it. Nothing here depends on SDL or on drawing.
#![allow(clippy::too_many_arguments)]

pub mod tables;
pub mod info;
pub mod fixed;
pub mod wad;
pub mod level;
pub mod defs;
pub mod textures;
pub mod dehacked;
pub mod maputl;
pub mod map;
pub mod sight;
pub mod mobj;
pub mod tick;
pub mod user;
pub mod pspr;
pub mod inter;
pub mod enemy;
pub mod spec;
pub mod switch;
pub mod doors;
pub mod floors;
pub mod ceilings;
pub mod plats;
pub mod lights;
pub mod telept;
pub mod setup;
pub mod gameloop;
pub mod cheats;
pub mod demo;
pub mod savegame;
pub mod sound;
pub mod speedrun;
pub mod ui;
pub mod config;
pub mod event;

use defs::*;
use fixed::*;
use info::Info;
use level::{Level, MapThing, MobjId};
use textures::Textures;
use wad::Wad;

pub use defs::{GameAction, GameMission, GameMode, GameState, GameVersion};

/// Command line options (chapter 01 §1.2).
#[derive(Clone, Default, Debug)]
pub struct Args {
    pub words: Vec<String>,
}

impl Args {
    pub fn new(words: Vec<String>) -> Args {
        Args { words }
    }
    /// position of an option, ignoring case
    pub fn check(&self, name: &str) -> Option<usize> {
        (1..self.words.len()).find(|&i| self.words[i].eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.check(name).is_some()
    }
    /// the value after an option, if any
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.check(name)?;
        self.words.get(i + 1).cloned()
    }
    pub fn values(&self, name: &str) -> Vec<String> {
        let mut v = Vec::new();
        if let Some(i) = self.check(name) {
            for w in &self.words[i + 1..] {
                if w.starts_with('-') {
                    break;
                }
                v.push(w.clone());
            }
        }
        v
    }
}

/// Results of the position check and other rules that later rules read
/// (chapter 05 §0.2).
#[derive(Clone, Default)]
pub struct MapState {
    pub tmthing: Option<MobjId>,
    pub tmflags: i32,
    pub tmx: Fixed,
    pub tmy: Fixed,
    pub tmbbox: [Fixed; 4],
    pub tmfloorz: Fixed,
    pub tmceilingz: Fixed,
    pub tmdropoffz: Fixed,
    pub ceilingline: Option<usize>,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
    pub floatok: bool,
    pub opentop: Fixed,
    pub openbottom: Fixed,
    pub openrange: Fixed,
    pub lowfloor: Fixed,
    pub attackrange: Fixed,
    pub linetarget: Option<MobjId>,
    pub onground: bool,
    /// part of a moving floor or ceiling (chapter 05 §14.1)
    pub in_change_sector: bool,
    pub crushchange: bool,
    pub nofit: bool,
    /// the slope of the player's last aim (P_BulletSlope)
    pub bulletslope: Fixed,
}

pub struct Game {
    pub info: Info,
    pub wad: Wad,
    pub tex: Textures,
    pub rng: Rng,
    pub args: Args,
    pub mode: GameMode,
    pub version: GameVersion,
    pub mission: GameMission,
    /// file name of the game file without folder
    pub iwad_name: String,
    pub iwad_path: String,
    pub modified_files: bool,

    // level
    pub lvl: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub ms: MapState,
    pub shot: map::ShotState,
    pub validcount: i32,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub textureheight: Vec<i32>,
    pub skyflatnum: i32,
    pub skytexture: i32,
    pub anims: Vec<spec::Anim>,
    pub switchlist: Vec<i32>,
    pub buttonlist: [SwitchButton; 16],
    pub scrollers: Vec<usize>,
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub level_timer: bool,
    pub level_time_count: i32,
    pub bodyque: [Option<MobjId>; 32],
    pub bodyqueslot: usize,
    pub itemrespawnque: Vec<(MapThing, i32)>,
    pub deathmatchstarts: Vec<MapThing>,
    pub playerstarts: [MapThing; MAXPLAYERS],
    pub playerstart_set: [bool; MAXPLAYERS],
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    // players
    pub players: [Player; MAXPLAYERS],
    pub playeringame: [bool; MAXPLAYERS],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub turbodetected: [bool; MAXPLAYERS],

    // game flow
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub prevskill: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub solonet: bool,
    pub timelimit: i32,
    pub turbo_scale: i32,
    pub paused: bool,
    pub sendpause: bool,
    pub sendsave: bool,
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgameslot: i32,
    pub usergame: bool,
    pub viewactive: bool,
    pub leveltime: i32,
    pub gametic: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo: ui::wi::WbStartStruct,
    pub secretexit: bool,
    pub nextmap_persist: i32,
    pub precache: bool,
    pub nodrawers: bool,
    pub timingdemo: bool,
    pub singledemo: bool,
    pub devparm: bool,
    pub nocheats: bool,
    pub demo: demo::DemoState,
    pub savegame_dir: String,
    pub config_path: String,
    pub quit_requested: bool,

    // title loop
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,

    pub sound: sound::SoundState,
    pub ui: ui::Ui,
    pub cheat: cheats::CheatState,
    pub speedrun: speedrun::Speedrun,
    pub cfg: config::Config,
    /// a level start happened since the last picture (melt)
    pub wipe_request: bool,
    pub input: gameloop::Input,
    /// message printed when the program ends normally (e.g. "timed ...")
    pub exit_message: Option<String>,
    pub demo_starttime_ms: u64,
    /// milliseconds since the start, set by the frame loop
    pub clock_ms: u64,
    pub skill_from_args: bool,
    pub screenshot_requested: bool,
    pub starts_this_map: [bool; MAXPLAYERS],
}

impl Game {
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id]
    }
    #[inline]
    pub fn p_random(&mut self) -> i32 {
        self.rng.p_random()
    }
    #[inline]
    pub fn p_subrandom(&mut self) -> i32 {
        self.rng.p_subrandom()
    }
    pub fn m_random(&mut self) -> i32 {
        self.rng.m_random()
    }
    pub fn text(&self, key: &str) -> String {
        self.info.text(key).to_string()
    }
    pub fn is_doom2(&self) -> bool {
        self.mode == GameMode::Commercial
    }
    /// set a player message
    pub fn message(&mut self, player: usize, msg: String) {
        self.players[player].message = Some(msg);
    }
}

pub fn fatal(msg: &str) -> ! {
    crate::fatal(msg)
}
