use crate::fixed::Fixed;

pub const NIL: u32 = u32::MAX;

// mobj flags
pub const MF_SPECIAL: i32 = 1;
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
pub const MF_PICKUP: i32 = 2048;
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
pub const MF_TRANSLATION: i32 = 0x0c000000;
pub const MF_TRANSSHIFT: i32 = 26;

// line flags
pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const ST_HORIZONTAL: u8 = 0;
pub const ST_VERTICAL: u8 = 1;
pub const ST_POSITIVE: u8 = 2;
pub const ST_NEGATIVE: u8 = 3;

pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;

pub const MAXRADIUS: i32 = 32 * 65536;
pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAPBLOCKSIZE: i32 = 128 * 65536;

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

pub const VIEWHEIGHT: i32 = 41 * 65536;

// weapons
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

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_SPECIAL: u8 = 128;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing { pub x: i16, pub y: i16, pub angle: i16, pub typ: i16, pub options: i16 }

#[derive(Clone)]
#[repr(C)]
pub struct Mobj {
    // fields read for every picture first (one cache line)
    pub x: Fixed, pub y: Fixed, pub z: Fixed,
    pub snext: u32,
    pub angle: u32,
    pub sprite: i32, pub frame: i32,
    pub flags: i32,
    pub sprev: u32, pub bnext: u32, pub bprev: u32,
    pub subsector: u32,
    pub floorz: Fixed, pub ceilingz: Fixed,
    pub radius: Fixed, pub height: Fixed,
    pub momx: Fixed, pub momy: Fixed, pub momz: Fixed,
    pub validcount: i32,
    pub typ: usize,
    pub tics: i32,
    pub state: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: u32,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: i32,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: u32,
    pub removed: bool,
    pub th: u32,
}

#[derive(Clone, Copy, Default)]
pub struct TicCmd { pub forwardmove: i8, pub sidemove: i8, pub angleturn: i16, pub consistancy: i16, pub chatchar: u8, pub buttons: u8 }

#[derive(Clone, Copy)]
pub struct Psp { pub state: i32, pub tics: i32, pub sx: Fixed, pub sy: Fixed }
impl Default for Psp { fn default() -> Self { Psp { state: -1, tics: 0, sx: 0, sy: 0 } } }

#[derive(Clone, Default)]
pub struct Player {
    pub mo: u32,
    pub playerstate: i32,
    pub cmd: TicCmd,
    pub viewz: Fixed, pub viewheight: Fixed, pub deltaviewheight: Fixed, pub bob: Fixed,
    pub health: i32, pub armorpoints: i32, pub armortype: i32,
    pub powers: [i32; 6], pub cards: [bool; 6], pub backpack: bool,
    pub frags: [i32; 4],
    pub readyweapon: i32, pub pendingweapon: i32,
    pub weaponowned: [bool; 9],
    pub ammo: [i32; 4], pub maxammo: [i32; 4],
    pub attackdown: bool, pub usedown: bool,
    pub cheats: i32, pub refire: i32,
    pub killcount: i32, pub itemcount: i32, pub secretcount: i32,
    pub message: Option<String>,
    pub damagecount: i32, pub bonuscount: i32,
    pub attacker: u32,
    pub extralight: i32, pub fixedcolormap: i32,
    pub psprites: [Psp; 2],
    pub didsecret: bool,
}

#[derive(Clone, Default)]
pub struct Vertex { pub x: Fixed, pub y: Fixed }

#[derive(Clone, Default)]
#[repr(C)]
pub struct Sector {
    pub floorheight: Fixed, pub ceilingheight: Fixed,
    pub floorpic: i32, pub ceilingpic: i32,
    pub lightlevel: i32,
    pub thinglist: u32,
    pub special: i32, pub tag: i32,
    pub soundtraversed: i32, pub soundtarget: u32,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed, pub soundorg_y: Fixed,
    pub validcount: i32,
    pub specialdata: u32,
    pub linecount: usize,
    pub lines: usize, // start index into linebuffer
}

#[derive(Clone, Default)]
pub struct Side { pub textureoffset: Fixed, pub rowoffset: Fixed, pub toptexture: i32, pub bottomtexture: i32, pub midtexture: i32, pub sector: u32 }

#[derive(Clone, Default)]
pub struct Line {
    pub v1: u32, pub v2: u32,
    pub dx: Fixed, pub dy: Fixed,
    pub flags: i32, pub special: i32, pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: u8,
    pub frontsector: u32, pub backsector: u32,
    pub validcount: i32,
}

#[derive(Clone, Default)]
pub struct Seg {
    pub v1: u32, pub v2: u32,
    pub offset: Fixed, pub angle: u32,
    pub sidedef: u32, pub linedef: u32,
    pub frontsector: u32, pub backsector: u32,
}

#[derive(Clone, Default)]
pub struct Subsector { pub sector: u32, pub numlines: i32, pub firstline: i32 }

#[derive(Clone, Default)]
pub struct Node { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed, pub bbox: [[Fixed; 4]; 2], pub children: [u32; 2] }

pub const NF_SUBSECTOR: u32 = 0x8000;

// movers
#[derive(Clone)]
pub struct Door { pub typ: i32, pub sector: u32, pub topheight: Fixed, pub speed: Fixed, pub direction: i32, pub topwait: i32, pub topcountdown: i32 }
#[derive(Clone)]
pub struct Floor { pub typ: i32, pub crush: i32, pub sector: u32, pub direction: i32, pub newspecial: i32, pub texture: i32, pub floordestheight: Fixed, pub speed: Fixed }
#[derive(Clone)]
pub struct Ceiling { pub typ: i32, pub sector: u32, pub bottomheight: Fixed, pub topheight: Fixed, pub speed: Fixed, pub crush: i32, pub direction: i32, pub tag: i32, pub olddirection: i32 }
#[derive(Clone)]
pub struct Plat { pub sector: u32, pub speed: Fixed, pub low: Fixed, pub high: Fixed, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub typ: i32 }
#[derive(Clone)]
pub struct LightFlash { pub sector: u32, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone)]
pub struct Strobe { pub sector: u32, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone)]
pub struct Glow { pub sector: u32, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone)]
pub struct FireFlicker { pub sector: u32, pub count: i32, pub maxlight: i32, pub minlight: i32 }

#[derive(Clone)]
pub enum MoverKind { Door(Door), Floor(Floor), Ceiling(Ceiling), Plat(Plat), Flash(LightFlash), Strobe(Strobe), Glow(Glow), Fire(FireFlicker) }

#[derive(Clone)]
pub struct Mover { pub kind: MoverKind, pub removed: bool, pub th: u32 }

#[derive(Clone, Copy)]
pub enum Thinker { Mobj(u32), Mover(u32), Removed }

#[derive(Clone, Copy, PartialEq)]
pub enum GameState { Level, Intermission, Finale, DemoScreen }

#[derive(Clone, Copy, PartialEq)]
pub enum GameAction { Nothing, LoadLevel, NewGame, PlayDemo, Completed, Victory, WorldDone }

#[derive(Clone, Copy)]
pub struct Intercept { pub frac: Fixed, pub isaline: bool, pub d: u32 }

#[derive(Clone, Copy, Default)]
pub struct DivLine { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed }

#[derive(Clone, Copy, Default)]
pub struct Button { pub line: u32, pub where_: i32, pub btexture: i32, pub btimer: i32, pub soundorg: u32 /* sector or NIL */ }
