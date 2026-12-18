//! The game: everything that decides the game state. No SDL here.
pub mod level;
pub mod setup;
pub mod resources;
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
pub mod tick;
pub mod flow;
pub mod savegame;
pub mod cheats;
pub mod timeloop;
pub mod sound;
pub mod stbar;
pub mod hud;
pub mod automap;
pub mod menu;
pub mod wi;
pub mod finale;
pub mod input;

use crate::fixed::*;
use crate::info::Info;
use crate::wad::Wad;
pub use level::*;
use std::rc::Rc;

pub type MRef = Option<usize>;

#[derive(Clone, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: MRef,
    pub sprev: MRef,
    pub bnext: MRef,
    pub bprev: MRef,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub type_: usize,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: MRef,
    pub tracer: MRef,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub removed: bool,
    /// time loop marks: bit 1, 2, 4 for ghosts 1..3 (stored as 2,4,8 in saves)
    pub ghostmarks: u8,
    /// unique id for sound origins
    pub thinker: usize,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PlayerState {
    #[default]
    Live,
    Dead,
    Reborn,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef {
    /// None = empty
    pub state: Option<i32>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const INVULNTICS: i32 = 30 * 35;
pub const INVISTICS: i32 = 60 * 35;
pub const INFRATICS: i32 = 120 * 35;
pub const IRONTICS: i32 = 60 * 35;

pub const WP_FIST: i32 = 0;
pub const WP_PISTOL: i32 = 1;
pub const WP_SHOTGUN: i32 = 2;
pub const WP_CHAINGUN: i32 = 3;
pub const WP_MISSILE: i32 = 4;
pub const WP_PLASMA: i32 = 5;
pub const WP_BFG: i32 = 6;
pub const WP_CHAINSAW: i32 = 7;
pub const WP_SUPERSHOTGUN: i32 = 8;
pub const WP_NOCHANGE: i32 = 10;
pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const AM_NOAMMO: i32 = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;

#[derive(Clone, Default)]
pub struct Player {
    pub mo: MRef,
    pub playerstate: PlayerState,
    pub cmd: TicCmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub killcount: i32,
    pub itemcount: i32,
    pub secretcount: i32,
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: MRef,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
    /// turbo warning mark
    pub turbo_mark: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[derive(Default)]
pub enum GameState {
    #[default]
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[derive(Default)]
pub enum GameAction {
    #[default]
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
    /// time loop: new loop; true = kept
    NewLoop(bool),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[derive(Default)]
pub enum Mode {
    #[default]
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
#[derive(Default)]
pub enum Version {
    #[default]
    V12,
    V15,
    V1666,
    V17,
    V18,
    V19,
    Hacx,
    Ultimate,
    Final,
    Final2,
    Chex,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[derive(Default)]
pub enum Mission {
    #[default]
    Doom,
    Doom2,
    Tnt,
    Plutonia,
}

#[derive(Clone, Copy, Debug)]
pub enum Thinker {
    Mobj(usize),
    Mover(usize),
    Removed,
}

/// The time-loop values (variant §2.1).
#[derive(Clone, Default)]
pub struct TimeLoop {
    pub active: bool,
    pub loop_number: i32,
    pub total_time: i32,
    pub start_position: i32,
    pub entry: EntryValues,
    pub stored: [Option<Vec<[u8; 4]>>; 3],
    pub current: Vec<[u8; 4]>,
    pub length: i32,
}

#[derive(Clone, Default)]
pub struct EntryValues {
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub weaponowned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub backpack: bool,
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub attackdown: bool,
    pub usedown: bool,
}

#[derive(Default)]
pub struct Game {
    pub wad: Rc<Wad>,
    pub info: Info,
    pub res: resources::Resources,
    pub rng: Random,
    pub lev: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<movers::Mover>,
    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,

    pub mode: Mode,
    pub version: Version,
    pub mission: Mission,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub solonet: bool,
    pub paused: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub menuactive: bool,
    pub automapactive: bool,
    pub leveltime: i32,
    pub gametic: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub wminfo: wi::WbStartStruct,
    pub secretexit: bool,
    pub skytexture: i32,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub prev_skill_for_fast: i32,
    pub level_timer: bool,
    pub level_time_count: i32,
    pub timelimit: i32,

    // demos
    pub demoplayback: bool,
    pub demorecording: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub netdemo: bool,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoname: String,
    pub demorec_buf: Vec<u8>,
    pub demorec_name: String,
    pub maxdemo: usize,
    pub defdemoname: String,
    pub turn_carry: i16,
    pub shorttics: bool,
    pub starttime_tics: i64,

    // save/load
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgame_name: String,
    pub savedir: String,

    // results that outlive a rule (chapter 05 §0.2)
    pub tmthing: MRef,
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
    pub linetarget: MRef,
    pub onground: bool,
    pub validcount: i32,
    pub crushchange: bool,
    pub nofit: bool,
    pub bombsource: MRef,
    pub bombspot: MRef,
    pub bombdamage: i32,
    pub shootthing: MRef,
    pub shootz: Fixed,
    pub la_damage: i32,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub usething: MRef,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub slidemo: MRef,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub bulletslope: Fixed,
    pub soundtarget: MRef,
    pub corpsehit: MRef,
    pub vileobj: MRef,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub spec_line_trigger_count: i32,
    // trace
    pub trace: maputl::DivLine,
    pub intercepts: Vec<maputl::Intercept>,
    pub earlyout: bool,
    // sight
    pub sightzstart: Fixed,
    pub strace: maputl::DivLine,
    pub t2x: Fixed,
    pub t2y: Fixed,

    // player starts
    pub playerstarts: [MapThing; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: Vec<usize>,
    pub bodyqueslot: usize,
    pub itemrespawnque: std::collections::VecDeque<(MapThing, i32)>,

    // specials
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub anims: Vec<spec::Anim>,
    pub switchlist: Vec<i32>,
    pub buttonlist: [spec::Button; 16],
    pub linespeciallist: Vec<usize>,
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub skyflatnum: i32,
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    pub brain_easy_toggle: bool,

    // UI state (logic)
    pub snd: sound::SoundState,
    pub st: stbar::StatusBar,
    pub hu: hud::Hud,
    pub am: automap::Automap,
    pub menu: menu::Menu,
    pub wi: wi::Intermission,
    pub fi: finale::Finale,
    pub cheat: cheats::CheatState,
    pub input: input::InputState,
    pub settings: input::Settings,

    // title loop
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,

    pub timeloop: TimeLoop,
    pub wipe_requested: bool,
    pub quit_requested: bool,
    pub quit_at: Option<i32>,
    pub nodraw: bool,
    pub devparm: bool,
    pub screenshot_requested: bool,
    pub turbo_scale: i32,
    pub forwardmove: [i32; 2],
    pub sidemove: [i32; 2],
    pub ticdup: i32,
    pub sendpause: bool,
    pub sendsave: bool,
    pub statcopy: bool,
    pub viewangleoffset: i32,
    pub border_hidden_by_automap: bool,
    pub consistancy: Vec<Vec<i16>>,
    pub joyb_speed: i32,
    pub last_frag_shown: bool,
    pub secret_next_map: i32,
    pub log: Vec<String>,
    pub change_sector_depth: i32,
    pub netcmds: [TicCmd; 4],
    pub realtics_now: i64,
    pub timedemo_start_gametic: i32,
    pub quit_message: Option<String>,
    pub tl_new_loop: bool,
    pub tl_loading: bool,
    /// testing only: -notimeloop plays the unchanged game
    pub timeloop_disabled: bool,
    /// number of commands made so far (for the check value)
    pub maketic: i32,
    pub debug_trace: bool,
}

pub fn fatal(msg: &str) -> ! {
    crate::fatal(msg)
}
