//! The game state and its rules. Nothing here depends on SDL.
pub mod level;
pub mod mobj;
pub mod maputl;
pub mod map;
pub mod sight;
pub mod enemy;
pub mod pspr;
pub mod inter;
pub mod user;
pub mod spec;
pub mod doors;
pub mod floors;
pub mod ceilings;
pub mod plats;
pub mod lights;
pub mod switches;
pub mod setup;
pub mod gflow;
pub mod demo;
pub mod save;
pub mod cheats;
pub mod possess;

use crate::fixed::*;
use crate::info::Info;
use crate::wad::Wad;
pub use level::*;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct TicCmd { pub forwardmove: i8, pub sidemove: i8, pub angleturn: i16, pub consistancy: i16, pub chatchar: u8, pub buttons: u8 }

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
/// Variant: the possess button (VARIANT §2).
pub const BT_POSSESS: u8 = 64;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

#[derive(Clone, Default, Debug)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Id,
    pub sprev: Id,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub bnext: Id,
    pub bprev: Id,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub kind: usize,
    pub tics: i32,
    pub state: usize,
    pub flags: u32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<Id>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<Id>,
    /// removed from the level (references may still read it)
    pub removed: bool,
    /// Variant: the player who possesses this object.
    pub possessor: Option<usize>,
    /// position in the thinker list
    pub thinker: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PlayerState { #[default] Live, Dead, Reborn }

#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef { pub state: Option<usize>, pub tics: i32, pub sx: Fixed, pub sy: Fixed }

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const WP_FIST: usize = 0;
pub const WP_PISTOL: usize = 1;
pub const WP_SHOTGUN: usize = 2;
pub const WP_CHAINGUN: usize = 3;
pub const WP_MISSILE: usize = 4;
pub const WP_PLASMA: usize = 5;
pub const WP_BFG: usize = 6;
pub const WP_CHAINSAW: usize = 7;
pub const WP_SUPERSHOTGUN: usize = 8;
pub const WP_NOCHANGE: usize = 10;

pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const AM_NOAMMO: usize = 5;

#[derive(Clone, Default, Debug)]
pub struct Player {
    pub mo: Option<Id>,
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
    pub readyweapon: usize,
    pub pendingweapon: usize,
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
    pub attacker: Option<Id>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
    /// Variant: possession time (VARIANT §1), 0 if nothing is possessed.
    pub possess_time: i32,
    /// Variant: possess button held.
    pub possessdown: bool,
    /// Variant: the host.
    pub host: Option<Id>,
    /// turbo warning mark
    pub turbo_mark: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState { Level, Intermission, Finale, DemoScreen }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction { Nothing, LoadLevel, NewGame, LoadGame, SaveGame, PlayDemo, Completed, Victory, WorldDone, Screenshot }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode { Shareware, Registered, Retail, Commercial }

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Version { V19, Ultimate }

/// Results that outlive a rule (chapter 00 §5, chapter 05 §0.2).
#[derive(Clone, Default)]
pub struct Globals {
    pub tmthing: Id,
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
    pub linetarget: Option<Id>,
    pub onground: bool,
    pub crushchange: bool,
    pub nofit: bool,
    pub bombsource: Option<Id>,
    pub bombspot: Id,
    pub bombdamage: i32,
    pub validcount: i32,
    /// set while a squeeze check of a moving plane runs
    pub in_sector_change: bool,
    pub bulletslope: Fixed,
    pub brain_easy: bool,
}

pub struct Game {
    pub info: Info,
    pub wad: Wad,
    pub tex: crate::gfx::TextureNames,
    pub rng: Rng,
    pub g: Globals,
    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gamemode: GameMode,
    pub version: Version,
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub prev_skill: i32,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub respawnmonsters: bool,
    pub deathmatch: i32,
    pub netgame: bool,
    pub timelimit: i32,
    pub levels_timer: bool,
    pub levels_timecount: i32,
    pub paused: bool,
    pub menuactive: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub automapactive: bool,
    pub gametic: i32,
    pub leveltime: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub skytexture: i32,
    pub level: Level,
    pub sound: crate::sound::SoundState,
    // recordings
    pub demoplayback: bool,
    pub demorecording: bool,
    pub netdemo: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demoname: String,
    pub defdemoname: String,
    pub demo_maxsize: usize,
    pub nodrawers: bool,
    pub solonet: bool,
    // saves
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadgameslot: i32,
    pub savedir: String,
    pub turbo_scale: i32,
    // title loop
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,
    // events for the front end
    pub st_reset: bool,
    pub wipe_request: bool,
    pub quit_request: Option<String>,
    pub mus_request: Option<(usize, bool)>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub anims: Vec<Anim>,
    pub switchlist: Vec<i32>,
    pub cheat_state: cheats::CheatState,
    pub ticdup: i32,
    pub mapbuffer_last: i32,
    pub lastmap_next: i32,
    pub statcopy: bool,
    pub finale: crate::ui::finale::FinaleState,
    pub inter: crate::ui::intermission::InterState,
    pub automap: crate::ui::automap::AutomapState,
    pub hud: crate::ui::hud::HudState,
    pub stbar: crate::ui::stbar::StBarState,
    pub menu: crate::ui::menu::MenuState,
    pub player_starts: [Option<MapThing>; 4],
    pub nodeh: bool,
    /// Commands made by the front end for this tic.
    pub netcmds: [TicCmd; 4],
    pub sendpause: bool,
    pub sendsave: bool,
    /// Front end: forget held keys, mouse and joystick (level start).
    pub rebind_level: bool,
    pub timedemo_start: Option<(std::time::Instant, i32)>,
    pub screenshot_request: bool,
    /// The key that ends a recording is held.
    pub demo_quit_key: bool,
}

#[derive(Clone, Default, Debug)]
pub struct WbPlayer { pub in_game: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4], pub score: i32 }

#[derive(Clone, Default, Debug)]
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

#[derive(Clone, Debug)]
pub struct Anim { pub istexture: bool, pub picnum: i32, pub basepic: i32, pub numpics: i32, pub speed: i32 }

/// A thinker in creation order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thinker { Mobj(Id), Mover(usize), Removed }

#[derive(Clone, Debug)]
pub enum Mover {
    Ceiling(ceilings::Ceiling),
    Door(doors::Door),
    Floor(floors::Floor),
    Plat(plats::Plat),
    Flash(lights::LightFlash),
    Strobe(lights::Strobe),
    Glow(lights::Glow),
    Fire(lights::FireFlicker),
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Button { pub line: usize, pub where_: i32, pub btexture: i32, pub btimer: i32, pub soundorg: Option<usize>, pub used: bool }

/// Everything that belongs to the current level.
#[derive(Default)]
pub struct Level {
    pub m: MapData,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<Option<Mover>>,
    /// thinker index of each mover
    pub mover_thinker: Vec<usize>,
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttons: [Button; 16],
    pub scrollers: Vec<usize>,
    pub deathmatchstarts: Vec<MapThing>,
    pub itemrespawnque: std::collections::VecDeque<(MapThing, i32)>,
    pub bodyque: Vec<Id>,
    pub bodyqueslot: usize,
    pub braintargets: Vec<Id>,
    pub braintargeton: usize,
    pub lumpnum: usize,
    pub sky_flat: i32,
}

pub fn fatal_err(msg: &str) -> ! { crate::fatal(msg) }

/// Test log of variant events (off unless -eventlog).
pub static EVENT_LOG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
#[macro_export]
macro_rules! evlog {
    ($($a:tt)*) => { if $crate::game::EVENT_LOG.load(std::sync::atomic::Ordering::Relaxed) { eprintln!($($a)*); } };
}
