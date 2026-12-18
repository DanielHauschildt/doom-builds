//! The game: everything that decides the game state. No SDL here.
#![allow(clippy::too_many_arguments, clippy::collapsible_if, clippy::collapsible_else_if)]
pub mod assets;
pub mod cheats;
pub mod deh;
pub mod demo;
pub mod enemy;
pub mod finale;
pub mod fixed;
pub mod gameloop;
pub mod info;
pub mod inter;
pub mod level;
pub mod map;
pub mod maputl;
pub mod mobj;
pub mod paint;
pub mod pspr;
pub mod random;
pub mod save;
pub mod sight;
pub mod sound;
pub mod spec;
pub mod switch;
pub mod types;
pub mod user;
pub mod wad;
pub mod wi;

use assets::Assets;
use info::*;
use level::*;
use random::Rng;
use std::sync::Arc;
pub use types::*;

pub type MobjId = u32;

pub fn fatal(msg: &str) -> ! {
    std::panic::panic_any(FatalError(msg.to_string()))
}

#[derive(Debug, Clone)]
pub struct FatalError(pub String);

// ---------------------------------------------------------------------------
// Objects

#[derive(Clone, Debug, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<MobjId>,
    pub sprev: Option<MobjId>,
    pub angle: Angle,
    pub sprite: usize,
    pub frame: u32,
    pub bnext: Option<MobjId>,
    pub bprev: Option<MobjId>,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub ty: usize,
    pub tics: i32,
    pub state: usize,
    pub flags: u32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<MobjId>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<MobjId>,
    pub removed: bool,
    /// order of creation (for drawing patterns that stay on the body)
    pub serial: u32,
}

impl Mobj {
    #[inline]
    pub fn sector(&self, lv: &Level) -> usize {
        lv.subsectors[self.subsector].sector
    }
}

// ---------------------------------------------------------------------------
// Players

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

pub const MAXPLAYERS: usize = 4;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BT_DIVE: u8 = 64;
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlayerState {
    #[default]
    Live,
    Dead,
    Reborn,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PspDef {
    pub state: Option<usize>,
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

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub mo: Option<MobjId>,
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
    pub attacker: Option<MobjId>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
    // --- paint variant ---
    pub storm: i32,
    pub storm_points: i32,
    pub covered: i32,
    pub protection: i32,
    pub giveup: i32,
    pub use_held: i32,
    pub diving: bool,
    /// tics since being covered (for the screen effect), 0 = none
    pub covered_flash: i32,
    pub storm_ready_shown: bool,
    /// tics spent diving in a row (look only)
    pub dive_tics: i32,
}

// ---------------------------------------------------------------------------
// Thinkers

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thinker {
    Mobj(MobjId),
    Mover(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameState {
    #[default]
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameMode {
    #[default]
    Shareware,
    Registered,
    Retail,
    Commercial,
}

/// Results that outlive a rule (chapter 05 §0.2).
#[derive(Clone, Debug, Default)]
pub struct MapGlobals {
    pub tmthing: Option<MobjId>,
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
    pub shootthing: Option<MobjId>,
    pub shootz: Fixed,
    pub la_damage: i32,
    pub aimslope: Fixed,
    pub topslope: Fixed,
    pub bottomslope: Fixed,
    pub usething: Option<MobjId>,
    pub bombsource: Option<MobjId>,
    pub bombspot: Option<MobjId>,
    pub bombdamage: i32,
    pub crushchange: bool,
    pub nofit: bool,
    pub validcount: i32,
    pub onground: bool,
    pub bestslidefrac: Fixed,
    pub secondslidefrac: Fixed,
    pub bestslideline: Option<usize>,
    pub secondslideline: Option<usize>,
    pub slidemo: Option<MobjId>,
    pub tmxmove: Fixed,
    pub tmymove: Fixed,
    pub corpsehit: Option<MobjId>,
    pub vileobj: Option<MobjId>,
    pub viletryx: Fixed,
    pub viletryy: Fixed,
    pub soundtarget: Option<MobjId>,
    pub trace: maputl::Divline,
    pub earlyout: bool,
    pub intercepts_count: usize,
    pub sightzstart: Fixed,
    pub sight_topslope: Fixed,
    pub sight_bottomslope: Fixed,
    pub strace: maputl::Divline,
    pub t2x: Fixed,
    pub t2y: Fixed,
    /// slope of the player's last gun aim (bulletslope)
    pub bulletslope: Fixed,
    /// last hit of a shot (for paint): fraction, or None
    pub shot_hit_frac: Option<Fixed>,
    pub shot_hit_xyz: (Fixed, Fixed, Fixed),
    pub shot_hit_wall: Option<(usize, Fixed, Fixed, Fixed)>,
    pub crush_forced: bool,
    pub in_change_sector: bool,
    pub shot_angle: Angle,
    pub shot_origin: (Fixed, Fixed),
    pub shot_paint: map::ShotPaint,
}

pub struct LevelStats {
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
}

#[derive(Clone, Debug, Default)]
pub struct WbPlayer {
    pub in_game: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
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
    /// paint: share painted in percent
    pub painted: i32,
}

/// Event to the outer layers (status bar, sound, menu)
#[derive(Clone, Debug)]
pub enum GameEvent {
    StartMusic(usize, bool),
    LevelStarted,
    LevelLoaded,
    IntermissionStart,
    FinaleStart,
    DemoEnded,
    Quit(String),
    AutomapClose,
    SaveDone(String),
    Screenshot,
}

#[derive(Default)]
pub struct Game {
    pub wad: Arc<wad::Wad>,
    pub assets: Arc<Assets>,
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: std::collections::HashMap<&'static str, String>,
    pub cheat_codes: Vec<(String, Vec<u8>)>,
    pub gamemode: GameMode,
    pub commercial: bool,
    pub ultimate: bool, // version is Ultimate Doom (or later)
    pub version_19: bool,
    pub gameversion: String,
    pub has_map31: bool,

    pub level: Level,
    pub mobjs: Vec<Mobj>,
    pub thinkers: Vec<Thinker>,
    pub movers: Vec<spec::Mover>,
    pub g: MapGlobals,
    pub rng: Rng,

    pub players: [Player; 4],
    pub playeringame: [bool; 4],
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub playerstarts: [MapThing; 4],
    pub playerstart_known: [bool; 4],
    pub deathmatchstarts: Vec<MapThing>,
    pub bodyque: Vec<MobjId>,
    pub bodyqueslot: usize,
    pub itemrespawnque: std::collections::VecDeque<(MapThing, i32)>,

    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub gameskill: i32,
    pub gameepisode: i32,
    pub gamemap: i32,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub prev_skill_for_fast: i32,
    pub respawnmonsters: bool,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,
    pub netgame: bool,
    pub deathmatch: i32,
    pub solo_net: bool,
    pub paused: bool,
    pub usergame: bool,
    pub viewactive: bool,
    pub leveltime: i32,
    pub gametic: i32,
    pub levelstarttic: i32,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecret: i32,
    pub secretexit: bool,
    pub wminfo: WbStart,
    pub wminfo_next_default: i32,
    pub timelimit: i32,
    pub levelTimer: bool,
    pub levelTimeCount: i32,
    pub skytexture: i32,
    pub menu_active: bool,
    pub turbo_marks: [bool; 4],
    pub dup: i32,

    // specials
    pub activeceilings: Vec<Option<usize>>,
    pub activeplats: Vec<Option<usize>>,
    pub buttonlist: Vec<switch::Button>,
    pub linespeciallist: Vec<usize>,
    pub anims: Vec<spec::Anim>,
    pub texturetranslation: Vec<i32>,
    pub flattranslation: Vec<i32>,
    pub switchlist: Vec<i32>,
    pub braintargets: Vec<MobjId>,
    pub braintargeton: usize,
    pub brain_easy: bool,

    // demo / save
    pub demo: demo::DemoState,
    pub savegame_slot: i32,
    pub savedescription: String,
    pub loadgame_slot: i32,
    pub savedir: String,
    pub sendpause: bool,
    pub sendsave: bool,

    pub events: Vec<GameEvent>,
    pub sound: sound::SoundState,
    pub automapactive: bool,
    pub nodraw: bool,

    // paint variant
    pub paint: paint::Paint,
    pub variant_on: bool,
    pub serial_counter: u32,

    pub wi: wi::WiState,
    pub finale: finale::FinaleState,
    pub wi_demosequence: i32,
    pub advancedemo: bool,
    pub pagetic: i32,
    pub pagename: String,
    pub wipe_pending: bool,
    pub level_ui_tick: bool,
    pub tracelog: bool,
    /// counts of paint rules reached (for tests)
    pub pstats: std::collections::BTreeMap<&'static str, u64>,
    pub finale_next: Option<i32>,
    pub game_exit_requested: bool,
}

impl Game {
    #[inline]
    pub fn pstat(&mut self, k: &'static str) {
        *self.pstats.entry(k).or_insert(0) += 1;
    }
    #[inline]
    pub fn mo(&self, id: MobjId) -> &Mobj {
        &self.mobjs[id as usize]
    }
    #[inline]
    pub fn mo_mut(&mut self, id: MobjId) -> &mut Mobj {
        &mut self.mobjs[id as usize]
    }
    #[inline]
    pub fn info(&self, id: MobjId) -> &MobjInfo {
        &self.mobjinfo[self.mobjs[id as usize].ty]
    }
    pub fn text(&self, key: &str) -> String {
        self.texts.get(key).cloned().unwrap_or_else(|| key.to_string())
    }
    pub fn p_random(&mut self) -> i32 {
        self.rng.p_random()
    }
    pub fn p_subrandom(&mut self) -> i32 {
        self.rng.p_subrandom()
    }
    pub fn is_doom2(&self) -> bool {
        self.commercial
    }
    /// Is this object the body of a player (not an extra body)?
    pub fn is_player_body(&self, id: MobjId) -> bool {
        match self.mobjs[id as usize].player {
            Some(p) => self.players[p].mo == Some(id),
            None => false,
        }
    }
}
