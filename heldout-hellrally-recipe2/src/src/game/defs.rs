//! Data structures of the level and its objects.
#![allow(dead_code)]
use crate::fixed::*;

pub type MobjId = u32;
pub const NONE: u32 = u32::MAX;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

pub const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const GRAVITY: i32 = FRACUNIT;
pub const USERANGE: i32 = 64 * FRACUNIT;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;

pub const MF_SPECIAL: i32 = 1;
pub const MF_PICKUP: i32 = 1;
pub const MF_SOLID: i32 = 2;
pub const MF_SHOOTABLE: i32 = 4;
pub const MF_NOSECTOR: i32 = 8;
pub const MF_NOBLOCKMAP: i32 = 16;
pub const MF_AMBUSH: i32 = 32;
pub const MF_JUSTHIT: i32 = 64;
pub const MF_JUSTATTACKED: i32 = 128;
pub const MF_SPAWNCEILING: i32 = 256;
pub const MF_NOGRAVITY: i32 = 512;
pub const MF_DROPOFF: i32 = 1024;
pub const MF_PICKUP_ITEMS: i32 = 2048;
pub const MF_NOCLIP: i32 = 4096;
pub const MF_SLIDE: i32 = 8192;
pub const MF_FLOAT: i32 = 16384;
pub const MF_TELEPORT: i32 = 32768;
pub const MF_MISSILE: i32 = 65536;
pub const MF_DROPPED: i32 = 131072;
pub const MF_SHADOW: i32 = 262144;
pub const MF_NOBLOOD: i32 = 524288;
pub const MF_CORPSE: i32 = 1048576;
pub const MF_INFLOAT: i32 = 2097152;
pub const MF_COUNTKILL: i32 = 4194304;
pub const MF_COUNTITEM: i32 = 8388608;
pub const MF_SKULLFLY: i32 = 16777216;
pub const MF_NOTDMATCH: i32 = 33554432;
pub const MF_TRANSLATION: i32 = 0x0C00_0000;
pub const MF_TRANSSHIFT: i32 = 26;
pub const MF_FLY_DUMMY: i32 = 0;

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub ty: i16,
    pub options: i16,
}

#[derive(Clone, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<MobjId>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    pub thinglist: MobjId,
    pub specialdata: Option<usize>,
    pub linestart: usize,
    pub linecount: usize,
    // kart: original values kept for reference
}

#[derive(Clone, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: usize,
    pub bottomtexture: usize,
    pub midtexture: usize,
    pub sector: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Slope {
    #[default]
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone, Default)]
pub struct Line {
    pub v1: (Fixed, Fixed),
    pub v2: (Fixed, Fixed),
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: Slope,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Default)]
pub struct Seg {
    pub v1: (Fixed, Fixed),
    pub v2: (Fixed, Fixed),
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub side: usize,
}

#[derive(Clone, Default)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Default)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

#[derive(Clone, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: MobjId,
    pub sprev: MobjId,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub bnext: MobjId,
    pub bprev: MobjId,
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
    pub flags: i32,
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
    pub linked_sector: usize,
    // kart
    pub racer: Option<usize>,
    pub resting: bool,
    pub seeker: bool,
    pub slick: bool,
    pub in_blockmap_cell: i32,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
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
pub const BT_SPECIAL: u8 = 128;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PlayerState {
    #[default]
    Live,
    Dead,
    Reborn,
}

pub const NUMPOWERS: usize = 6;
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

#[derive(Clone, Default)]
pub struct Player {
    pub mo: MobjId,
    pub playerstate: PlayerState,
    pub cmd: TicCmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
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
    pub attacker: Option<MobjId>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub didsecret: bool,
    pub turbo_marked: bool,
}

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

// mobj types used by rules
pub const MT_PLAYER: usize = 0;
pub const MT_POSSESSED: usize = 1;
pub const MT_SHOTGUY: usize = 2;
pub const MT_VILE: usize = 3;
pub const MT_TROOP: usize = 11;
pub const MT_SERGEANT: usize = 12;
pub const MT_SHADOWS: usize = 13;
pub const MT_BRUISER: usize = 15;
pub const MT_KNIGHT: usize = 17;
pub const MT_SKULL: usize = 18;
pub const MT_SPIDER: usize = 19;
pub const MT_CYBORG: usize = 21;
pub const MT_KEEN: usize = 24;
pub const MT_BOSSBRAIN: usize = 25;
pub const MT_BOSSSPIT: usize = 26;
pub const MT_BOSSTARGET: usize = 27;
pub const MT_BARREL: usize = 30;
pub const MT_TROOPSHOT: usize = 31;
pub const MT_HEADSHOT: usize = 32;
pub const MT_ROCKET: usize = 33;
pub const MT_PLASMA: usize = 34;
pub const MT_BFG: usize = 35;
pub const MT_PUFF: usize = 37;
pub const MT_BLOOD: usize = 38;
pub const MT_TFOG: usize = 39;
pub const MT_IFOG: usize = 40;
pub const MT_TELEPORTMAN: usize = 41;
pub const MT_MISC71_BACKPACK: usize = 71;
pub const MT_GIBS: usize = 121;
pub const MT_BRUISERSHOT: usize = 16;

pub const S_PLAY: usize = 149;
pub const S_GIBS: usize = 895;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum GameMode {
    Shareware,
    Registered,
    #[default]
    Retail,
    Commercial,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Default)]
pub enum GameVersion {
    V12,
    V15,
    V1666,
    V17,
    V18,
    #[default]
    V19,
    Hacx,
    Ultimate,
    Final,
    Final2,
    Chex,
}
