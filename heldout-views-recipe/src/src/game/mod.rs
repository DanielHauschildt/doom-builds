//! The game: everything that decides the game state, plus the flow of
//! phases (level, intermission, finale, title loop) and the UI state machines.
pub mod types;
pub mod level;
pub mod mobj;
pub mod maputl;
pub mod map;
pub mod sight;
pub mod enemy;
pub mod pspr;
pub mod inter;
pub mod spec;
pub mod movers;
pub mod user;
pub mod flow;
pub mod demo;
pub mod save;
pub mod cheat;

use crate::dehacked::Data;
use crate::fixed::*;
use crate::res::Resources;
use crate::sound::SoundSystem;
use crate::wad::Wad;
use std::collections::VecDeque;
use std::sync::Arc;
pub use types::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct DivLine {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
}

#[derive(Clone, Copy, Debug)]
pub struct Intercept {
    pub frac: Fixed,
    pub isaline: bool,
    pub line: usize,
    pub thing: MobjId,
}

/// Results that outlive a rule (chapter 05 §0.2) and other globals of the movement code.
#[derive(Clone, Debug, Default)]
pub struct MapGlobals {
    pub tmthing: MobjId,
    pub tmflags: u32,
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
    pub shootthing: MobjId,
    pub shootz: Fixed,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub la_damage: i32,
    pub usething: MobjId,
    pub bombsource: Option<MobjId>,
    pub bombspot: MobjId,
    pub bombdamage: i32,
    pub crushchange: bool,
    pub nofit: bool,
    pub validcount: i32,
    pub trace: DivLine,
    pub earlyout: bool,
    pub intercepts: Vec<Intercept>,
    pub bulletslope: Fixed,
    // sight
    pub sightzstart: Fixed,
    pub s_topslope: Fixed,
    pub s_bottomslope: Fixed,
    pub strace: DivLine,
    pub t2x: Fixed,
    pub t2y: Fixed,
    pub sightcounts: [i32; 2],
    // slide
    pub slidemo: MobjId,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    // vile
    pub corpsehit: MobjId,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    // no-globals mode (for the views): don't touch results
    pub pure: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Button {
    pub line: usize,
    pub where_: i32, // 0 top 1 middle 2 bottom
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg_sector: Option<usize>,
    pub used: bool,
}

#[derive(Clone, Debug, Default)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

#[derive(Clone, Debug, Default)]
pub struct WbStart {
    pub epsd: i32,
    pub didsecret: bool,
    pub last: i32,
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

pub struct Game {
    pub d: Data,
    pub wad: Arc<Wad>,
    pub res: Arc<Resources>,
    pub mode: Mode,
    pub mission: Mission,
    pub version: Version,
    pub rng: Random,

    // ---- level data
    pub vertexes: Vec<Vertex>,
    pub segs: Vec<Seg>,
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    pub linebuffer: Vec<usize>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<MobjId>,
    pub rejectmatrix: Vec<u8>,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<ThinkerRef>,
    pub ceilings: Vec<Ceiling>,
    pub doors: Vec<Door>,
    pub floors: Vec<FloorMove>,
    pub plats: Vec<Plat>,
    pub lights: Vec<Light>,
    pub activeceilings: [Option<u32>; 30],
    pub activeplats: [Option<u32>; 30],
    pub playerstarts: [MapThing; 4],
    pub playerstart_seen: [bool; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub itemrespawnque: VecDeque<(MapThing, i32)>,
    pub bodyque: [Option<MobjId>; 32],
    pub bodyqueslot: usize,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub leveltime: i32,
    pub m: MapGlobals,

    // specials
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub anims: Vec<Anim>,
    pub switchlist: Vec<i32>,
    pub numswitches: usize,
    pub buttonlist: [Button; 16],
    pub scrollers: Vec<usize>,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,
    pub skytexture: i32,
    pub onground: bool,

    // ---- game flow
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub deathmatch: i32,
    pub netgame: bool,
    pub playeringame: [bool; 4],
    pub players: [Player; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub start_consoleplayer: usize,
    pub paused: bool,
    pub usergame: bool,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub netdemo: bool,
    pub gametic: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub prev_skill_nightmare: bool,
    pub prev_skill: i32,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub nextmap_saved: i32,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub timelimit: i32,
    pub turbo_warned: [bool; 4],
    pub dup: i32,
    pub nodraw: bool,
    pub devparm: bool,
    pub frags_shown_last: bool,
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgame_slot: i32,
    pub savedir: String,
    pub sendpause: bool,
    pub sendsave: bool,
    pub demoname: String,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demo_maxsize: usize,
    pub demoend_quit: bool,
    pub turbo_scale: i32,
    pub statcopy: bool,
    pub quit_requested: bool,
    pub quit_message: Option<String>,
    pub timedemo_start: Option<std::time::Instant>,
    pub timedemo_starttic: i32,
    pub level_start_flag: bool,
    pub screenshot_requested: bool,
    pub no_deh: bool,

    // ---- display-side state machines that live with the game loop
    pub snd: SoundSystem,
    pub ui: crate::ui::UiState,
    pub cheats: cheat::Cheats,
    pub views: crate::views::ViewState,

    pub ctl: flow::Controls,
    pub inp: flow::InputState,
    pub netcmds: [TicCmd; 4],
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: &'static str,
    pub defdemoname: String,
    pub demo_lump: Option<usize>,
    pub sky_set: bool,
    pub demo_header_skip: bool,
}

pub fn fatal(s: &str) -> ! {
    crate::fatal(s)
}

impl Game {
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }
    pub fn p_random(&mut self) -> i32 {
        self.rng.p_random()
    }
    pub fn text(&self, k: &str) -> String {
        self.d.text(k)
    }
    pub fn is_doom2(&self) -> bool {
        self.mode == Mode::Commercial
    }
    pub fn state(&self, s: i32) -> &crate::data::State {
        &self.d.states[s as usize]
    }
}
