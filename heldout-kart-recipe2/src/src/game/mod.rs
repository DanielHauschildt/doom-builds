//! The game state and its rules. Nothing here depends on SDL2.
#![allow(dead_code)]
pub mod defs;
pub mod setup;
pub mod mobj;
pub mod map;
pub mod spec;
pub mod kart;
pub mod flow;
pub mod sound;
pub mod demo;
pub mod cheat;
pub mod info;

use crate::fixed::*;
use defs::*;
pub use info::Info;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction {
    Nothing,
    LoadLevel,
    NewGame,
    LoadGame,
    SaveGame,
    PlayDemo,
    Completed,
    Victory,
    WorldDone,
    Screenshot,
}

/// A mover or object in the order of creation.
#[derive(Clone)]
pub enum Thinker {
    Mobj(MobjId),
    Ceiling(spec::Ceiling),
    Door(spec::Door),
    Floor(spec::Floor),
    Plat(spec::Plat),
    LightFlash(spec::LightFlash),
    Strobe(spec::Strobe),
    Glow(spec::Glow),
    Fire(spec::FireFlicker),
    Removed,
}

pub struct Game {
    pub info: Info,
    pub rng: Rng,
    // settings of the game
    pub gamemode: GameMode,
    pub version: GameVersion,
    pub doom2: bool,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub deathmatch: i32,
    pub netgame: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub respawnmonsters: bool,
    pub prev_skill_for_fast: i32,
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub players: [Player; 4],
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub paused: bool,
    pub usergame: bool,
    pub gametic: i32,
    pub leveltime: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo_next: i32,
    pub secretexit: bool,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub skytexture: usize,
    pub rivals_param: i32,
    pub num_rivals: usize,
    pub menuactive: bool,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub viewactive: bool,
    pub automapactive: bool,
    pub nodrawers: bool,

    // the map
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub vertexes: Vec<(Fixed, Fixed)>,
    pub linebuffer: Vec<usize>,
    pub reject: Vec<u8>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blockmap: Vec<i16>,
    pub blocklinks: Vec<MobjId>,
    pub mapthings: Vec<MapThing>,

    // objects and movers
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub validcount: i32,
    pub playerstarts: [Option<MapThing>; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub itemrespawnque: std::collections::VecDeque<(MapThing, i32)>,
    pub bodyque: Vec<MobjId>,
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttonlist: [spec::Button; 16],
    pub scrollers: Vec<usize>,
    pub levelTimer: bool,
    pub levelTimeCount: i32,
    pub timelimit: i32,

    // results of map rules (chapter 05 §0.2)
    pub tmthing: MobjId,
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
    pub crushchange: bool,
    pub nofit: bool,
    pub onground: bool,
    pub blocking_mobj: Option<MobjId>,
    pub bombsource: Option<MobjId>,
    pub bombspot: MobjId,
    pub bombdamage: i32,
    pub sight_zstart: Fixed,
    pub sight_topslope: Fixed,
    pub sight_bottomslope: Fixed,
    pub sight_trace: map::DivLine,
    pub sight_t2x: Fixed,
    pub sight_t2y: Fixed,

    // kart
    pub race: kart::Race,

    // other state
    pub sound: sound::SoundState,
    pub demo: demo::DemoState,
    pub cheats: cheat::CheatState,
    pub flow: flow::FlowState,
    pub levelstarttic: i32,
    pub automap_seen_dirty: bool,
    pub slow_flat: Vec<bool>,
    /// the command made from local input for this tic (chapter 01 §2.5)
    pub local_cmd: TicCmd,
    /// set when a level starts: the platform drops held keys
    pub input_cleared: bool,
    /// print rule events (testing only; never changes the game)
    pub trace: bool,
}

impl Game {
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }
    pub fn p_random(&mut self) -> i32 {
        self.rng.p_random()
    }
    pub fn local_body(&self) -> Option<MobjId> {
        let m = self.players[self.consoleplayer].mo;
        if m == NONE { None } else { Some(m) }
    }
    pub fn tr(&self, what: std::fmt::Arguments) {
        if self.trace {
            println!("T{} {}", self.leveltime, what);
        }
    }
    /// Player message for the local player (only if that player).
    pub fn message(&mut self, pnum: usize, text: &str) {
        self.players[pnum].message = Some(text.to_string());
    }
}
