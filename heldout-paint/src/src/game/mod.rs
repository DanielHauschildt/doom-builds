//! The game: everything that decides the game state. Knows nothing about pictures, windows or sound devices.
pub mod deh;
pub mod enemy;
pub mod flow;
pub mod hash;
pub mod inter;
pub mod map;
pub mod math;
pub mod mobj;
pub mod moving;
pub mod paint;
pub mod player;
pub mod pspr;
pub mod save;
pub mod sound;
pub mod spec;
#[rustfmt::skip]
pub mod tables;
pub mod wad;
pub mod wi;

pub use math::*;
pub use tables::{mt, sfx, st, Act};
pub use wad::{fatal, Fatal, Wad};

pub const NONE: usize = usize::MAX;

// object flags
pub const MF_SPECIAL: u32 = 1;
pub const MF_SOLID: u32 = 2;
pub const MF_SHOOTABLE: u32 = 4;
pub const MF_NOSECTOR: u32 = 8;
pub const MF_NOBLOCKMAP: u32 = 0x10;
pub const MF_AMBUSH: u32 = 0x20;
pub const MF_JUSTHIT: u32 = 0x40;
pub const MF_JUSTATTACKED: u32 = 0x80;
pub const MF_SPAWNCEILING: u32 = 0x100;
pub const MF_NOGRAVITY: u32 = 0x200;
pub const MF_DROPOFF: u32 = 0x400;
pub const MF_PICKUP: u32 = 0x800;
pub const MF_NOCLIP: u32 = 0x1000;
pub const MF_FLOAT: u32 = 0x4000;
pub const MF_TELEPORT: u32 = 0x8000;
pub const MF_MISSILE: u32 = 0x10000;
pub const MF_DROPPED: u32 = 0x20000;
pub const MF_SHADOW: u32 = 0x40000;
pub const MF_NOBLOOD: u32 = 0x80000;
pub const MF_CORPSE: u32 = 0x100000;
pub const MF_INFLOAT: u32 = 0x200000;
pub const MF_COUNTKILL: u32 = 0x400000;
pub const MF_COUNTITEM: u32 = 0x800000;
pub const MF_SKULLFLY: u32 = 0x1000000;
pub const MF_NOTDMATCH: u32 = 0x2000000;
pub const MF_SURRENDERED: u32 = 0x1000_0000;
pub const MF_TRANSSHIFT: u32 = 26;

pub const ML_BLOCKING: i16 = 1;
pub const ML_BLOCKMONSTERS: i16 = 2;
pub const ML_TWOSIDED: i16 = 4;
pub const ML_DONTPEGTOP: i16 = 8;
pub const ML_DONTPEGBOTTOM: i16 = 16;
pub const ML_SECRET: i16 = 32;
pub const ML_SOUNDBLOCK: i16 = 64;
pub const ML_DONTDRAW: i16 = 128;
pub const ML_MAPPED: i16 = 256;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_DIVE: u8 = 64;
pub const BT_SPECIAL: u8 = 128;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const ONFLOORZ: i32 = MININT;
pub const ONCEILINGZ: i32 = MAXINT;
pub const VIEWHEIGHT: i32 = 41 * FU;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Cmd {
    pub forward: i8,
    pub side: i8,
    pub turn: i16,
    pub chat: u8,
    pub buttons: u8,
}

#[derive(Clone, Default)]
pub struct Mobj {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub angle: u32,
    pub sprite: i32,
    pub frame: i32,
    pub snext: usize,
    pub sprev: usize,
    pub bnext: usize,
    pub bprev: usize,
    pub subsector: usize,
    pub sector: usize,
    pub floorz: i32,
    pub ceilingz: i32,
    pub radius: i32,
    pub height: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub ty: usize,
    pub tics: i32,
    pub state: usize,
    pub flags: u32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: usize,
    pub reactiontime: i32,
    pub threshold: i32,
    /// player number or -1
    pub player: i32,
    pub lastlook: i32,
    pub spawn: [i16; 5],
    pub tracer: usize,
    pub removed: bool,
    /// number in order of creation, worked out by the state check
    pub ord: i32,
    /// color of puffs and blood, only for the eye: 1 orange, 2 blue
    pub tint: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Life {
    #[default]
    Alive,
    Dead,
    Reborn,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Psp {
    /// -1: empty
    pub state: i32,
    pub tics: i32,
    pub sx: i32,
    pub sy: i32,
}

#[derive(Clone)]
pub struct Player {
    pub mo: usize,
    pub life: Life,
    pub cmd: Cmd,
    pub viewz: i32,
    pub viewheight: i32,
    pub deltaviewheight: i32,
    pub bob: i32,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; 6],
    pub cards: [bool; 6],
    pub backpack: bool,
    pub frags: [i32; 4],
    pub ready: usize,
    pub pending: usize,
    pub owned: [bool; 9],
    pub ammo: [i32; 4],
    pub maxammo: [i32; 4],
    pub attackdown: bool,
    pub usedown: bool,
    pub cheats: i32,
    pub refire: i32,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub message: Option<String>,
    pub damagecount: i32,
    pub bonuscount: i32,
    pub attacker: usize,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub psp: [Psp; 2],
    pub didsecret: bool,
    // the paint variant
    pub storm: i32,
    pub points: i32,
    pub diving: bool,
    pub protect: i32,
    pub covered: i32,
    pub giveup: i32,
    pub usehold: i32,
    /// color under the body: 0 bare, 1 yours, 2 theirs
    pub under: u8,
}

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

pub const PW_INVULN: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVIS: usize = 2;
pub const PW_SUIT: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_VISOR: usize = 5;

impl Default for Player {
    fn default() -> Self {
        Player {
            mo: NONE, life: Life::Alive, cmd: Cmd::default(), viewz: 0, viewheight: 0, deltaviewheight: 0, bob: 0,
            health: 0, armorpoints: 0, armortype: 0, powers: [0; 6], cards: [false; 6], backpack: false, frags: [0; 4],
            ready: 0, pending: 0, owned: [false; 9], ammo: [0; 4], maxammo: [0; 4], attackdown: false, usedown: false,
            cheats: 0, refire: 0, kills: 0, items: 0, secrets: 0, message: None, damagecount: 0, bonuscount: 0,
            attacker: NONE, extralight: 0, fixedcolormap: 0, psp: [Psp { state: -1, ..Default::default() }; 2],
            didsecret: false, storm: 0, points: 0, diving: false, protect: 0, covered: 0, giveup: 0, usehold: 0, under: 0,
        }
    }
}

#[derive(Clone, Default)]
pub struct Sector {
    pub floor: i32,
    pub ceil: i32,
    pub floorpic: i32,
    pub ceilpic: i32,
    pub light: i16,
    pub special: i16,
    pub tag: i16,
    pub soundtraversed: i32,
    pub soundtarget: usize,
    pub org: (i32, i32),
    /// top, bottom, left, right in cells
    pub blockbox: [i32; 4],
    pub things: usize,
    pub mover: usize,
    pub lines: Vec<usize>,
    pub valid: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slope {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone)]
pub struct Line {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub dx: i32,
    pub dy: i32,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    /// NONE if there is no such side
    pub side: [usize; 2],
    /// top, bottom, left, right
    pub bbox: [i32; 4],
    pub slope: Slope,
    pub front: usize,
    pub back: usize,
    pub valid: u32,
}

pub const TOP: usize = 0;
pub const BOTTOM: usize = 1;
pub const LEFT: usize = 2;
pub const RIGHT: usize = 3;

#[derive(Clone, Default)]
pub struct Side {
    pub xoff: i32,
    pub yoff: i32,
    pub top: i32,
    pub bottom: i32,
    pub mid: i32,
    pub sector: usize,
}

#[derive(Clone, Copy)]
pub struct Seg {
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub angle: u32,
    pub line: usize,
    pub side: usize,
    pub offset: i32,
    pub front: usize,
    pub back: usize,
}

#[derive(Clone, Copy)]
pub struct Subsector {
    pub sector: usize,
    pub first: usize,
    pub count: usize,
}

#[derive(Clone, Copy)]
pub struct Node {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
    pub bbox: [[i32; 4]; 2],
    pub child: [u16; 2],
}

/// Who is waiting for its turn, in order of creation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thinker {
    Mobj(usize),
    Mover(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Phase {
    Level,
    Intermission,
    Finale,
    #[default]
    Title,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Pending {
    #[default]
    None,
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

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Edition {
    Shareware,
    Registered,
    Retail,
    Doom2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission {
    Doom,
    Doom2,
    Tnt,
    Plutonia,
}

/// Order of release: comparisons with < and >= mean "before" and "from … on".
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Version {
    V1_2,
    V1_5,
    V1_666,
    V1_7,
    V1_8,
    V1_9,
    Hacx,
    Ultimate,
    Final,
    Final2,
    Chex,
}

/// Results that outlive a rule (chapter 05 §0.2).
#[derive(Clone, Default)]
pub struct Tm {
    pub thing: usize,
    pub flags: u32,
    pub x: i32,
    pub y: i32,
    pub bbox: [i32; 4],
    pub floorz: i32,
    pub ceilingz: i32,
    pub dropoffz: i32,
    pub ceilingline: usize,
    pub spechit: Vec<usize>,
    pub numspechit: i32,
}

#[derive(Clone, Copy)]
pub struct Intercept {
    pub frac: i32,
    pub is_line: bool,
    pub id: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Trace {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Button {
    pub line: usize,
    /// 0 top, 1 middle, 2 bottom
    pub wher: u8,
    pub tex: i32,
    pub timer: i32,
    pub sector: usize,
}

#[derive(Clone, Default)]
pub struct Options {
    pub nomonsters: bool,
    pub respawn: bool,
    pub fast: bool,
    pub solonet: bool,
    pub nodraw: bool,
    pub shorttics: bool,
}

/// A splat that a shot leaves on a wall. Only for the eye.
#[derive(Clone, Copy)]
pub struct WallSplat {
    pub line: usize,
    /// 0 front, 1 back
    pub side: u8,
    /// distance along the line from its first point, in units
    pub along: f32,
    /// height: relative to what the part of the wall moves with
    pub z: f32,
    /// 0: fixed in height, 1: moves with the ceiling of the sector behind, 2: with its floor, 3: with the own ceiling, 4: own floor
    pub rel: u8,
    /// 0 upper, 1 middle, 2 lower part of the wall
    pub part: u8,
    pub radius: f32,
    pub theirs: bool,
    pub seed: u32,
}

/// What happened for the display since it was last looked at.
#[derive(Default)]
pub struct Events {
    /// raised when the local player's body is created
    pub body_created: u32,
    /// raised when a level is started
    pub level_started: u32,
    /// raised when the local player was covered
    pub covered: u32,
    /// raised by teleports of player n
    pub teleported: [u32; 4],
    pub force_wipe: bool,
    pub level_completed: u32,
    pub game_started: u32,
}

pub struct Game {
    pub wad: std::sync::Arc<Wad>,
    pub pat: deh::Patchable,
    pub edition: Edition,
    pub mission: Mission,
    pub version: Version,
    pub opt: Options,
    pub res: map::Names,
    // flow
    pub phase: Phase,
    pub pending: Pending,
    pub gametic: i32,
    pub leveltime: i32,
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub netgame: bool,
    pub deathmatch: i32,
    pub respawnmonsters: bool,
    pub paused: bool,
    pub menuactive: bool,
    pub usergame: bool,
    pub automap_open: bool,
    pub consoleplayer: usize,
    pub displayplayer: usize,
    pub playeringame: [bool; 4],
    pub players: [Player; 4],
    pub local_cmds: [Cmd; 4],
    pub turbodetected: [bool; 4],
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub secretexit: bool,
    pub wminfo_next: i32,
    pub wm: wi::WmInfo,
    pub wi: wi::Wi,
    pub fin: flow::Finale,
    pub title: flow::TitleLoop,
    pub demo: flow::Demo,
    pub save: save::SaveState,
    pub timelimit: i32,
    pub sky: String,
    pub music: Option<(i32, bool)>,
    pub music_serial: u32,
    pub music_paused: bool,
    pub quit: bool,
    pub screenshot: bool,
    /// speeds of the three missiles that fast monsters change
    pub info: Vec<tables::Info>,
    // random sequences
    pub prnd: u8,
    pub mrnd: u8,
    // level
    pub mo: Vec<Mobj>,
    pub movers: Vec<spec::MoverSlot>,
    pub thinkers: Vec<Thinker>,
    /// the last sector is a made-up one
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    pub segs: Vec<Seg>,
    pub ssecs: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub reject: Vec<u8>,
    pub blockmap: Vec<i16>,
    pub blocklinks: Vec<usize>,
    pub bmaporgx: i32,
    pub bmaporgy: i32,
    pub bmapw: i32,
    pub bmaph: i32,
    pub valid: u32,
    pub playerstarts: [[i16; 5]; 4],
    pub dmstarts: Vec<[i16; 5]>,
    pub bodyque: Vec<usize>,
    pub itemque: std::collections::VecDeque<([i16; 5], i32)>,
    pub totalkills: i32,
    pub totalitems: i32,
    pub totalsecrets: i32,
    pub timer: i32,
    pub scrollers: Vec<usize>,
    pub activeceilings: [usize; 30],
    pub activeplats: [usize; 30],
    pub buttons: [Button; 16],
    // shared results
    pub tm: Tm,
    pub floatok: bool,
    pub opentop: i32,
    pub openbottom: i32,
    pub openrange: i32,
    pub lowfloor: i32,
    pub attackrange: i32,
    pub linetarget: usize,
    pub trace: Trace,
    pub intercepts: Vec<Intercept>,
    pub bulletslope: i32,
    pub onground: bool,
    pub crushchange: bool,
    pub nofit: bool,
    pub in_changesector: bool,
    pub braintargets: Vec<usize>,
    pub braintargeton: usize,
    pub brain_easy: i32,
    pub snd: sound::Sound,
    pub ev: Events,
    pub paint: paint::Paint,
}

impl Game {
    /// A draw of the game sequence.
    #[inline]
    pub fn rnd(&mut self) -> i32 {
        self.prnd = self.prnd.wrapping_add(1);
        tables::RANDOM[self.prnd as usize] as i32
    }
    /// The first draw minus the second.
    #[inline]
    pub fn subrnd(&mut self) -> i32 {
        let a = self.rnd();
        a - self.rnd()
    }
    /// A draw of the display sequence.
    #[inline]
    pub fn mrandom(&mut self) -> i32 {
        self.mrnd = self.mrnd.wrapping_add(1);
        tables::RANDOM[self.mrnd as usize] as i32
    }
    pub fn text(&self, key: &str) -> String {
        self.pat.texts.get(key).to_string()
    }
    pub fn doom2(&self) -> bool {
        self.edition == Edition::Doom2
    }
}
