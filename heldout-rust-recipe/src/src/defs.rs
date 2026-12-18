//! Core data structures of the game state.
#![allow(dead_code)]
use crate::fixed::*;

pub const NIL: usize = usize::MAX;
pub const MAXPLAYERS: usize = 4;
pub const TICRATE: i32 = 35;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = 7 + 16;
pub const MAPBLOCKUNITS: i32 = 128;
pub const VIEWHEIGHT: i32 = 41 * FRACUNIT;
pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;
pub const GRAVITY: i32 = FRACUNIT;
pub const MAXMOVE: i32 = 30 * FRACUNIT;
pub const USERANGE: i32 = 64 * FRACUNIT;
pub const MELEERANGE: i32 = 64 * FRACUNIT;
pub const MISSILERANGE: i32 = 32 * 64 * FRACUNIT;
pub const FLOATSPEED: i32 = 4 * FRACUNIT;
pub const STOPSPEED: i32 = 0x1000;
pub const FRICTION: i32 = 0xe800;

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlopeType { Horizontal, Vertical, Positive, Negative }

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex { pub x: Fixed, pub y: Fixed }

#[derive(Clone, Debug, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<usize>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    pub thinglist: usize,
    pub specialdata: Option<usize>,
    pub lines_start: usize,
    pub linecount: usize,
    // renderer helpers
    pub floor_interp: Fixed,
}

#[derive(Clone, Debug)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub v1: Vertex,
    pub v2: Vertex,
    pub v1i: usize,
    pub v2i: usize,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: SlopeType,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

/// Back sector of a wall piece: none, a real sector, or the made-up one (03 §2.5).
pub const DUMMY_SECTOR: usize = usize::MAX - 1;

#[derive(Clone, Debug)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
pub struct Subsector { pub sector: usize, pub numlines: usize, pub firstline: usize }

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}
pub const NF_SUBSECTOR: u16 = 0x8000;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapThing { pub x: i16, pub y: i16, pub angle: i16, pub type_: i16, pub options: i16 }

#[derive(Clone, Debug)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: usize,
    pub sprev: usize,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub bnext: usize,
    pub bprev: usize,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub type_: i32,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<usize>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<usize>,
    pub removed: bool,
    pub validcount: i32,
}

impl Mobj {
    pub fn sector(&self, subsectors: &[Subsector]) -> usize { subsectors[self.subsector].sector }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
pub const BT_SPECIALMASK: u8 = 3;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PspDef { pub state: i32, pub tics: i32, pub sx: Fixed, pub sy: Fixed }

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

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
pub const NUMWEAPONS: usize = 9;
pub const WP_NOCHANGE: i32 = 10;
// ammo
pub const AM_CLIP: i32 = 0;
pub const AM_SHELL: i32 = 1;
pub const AM_CELL: i32 = 2;
pub const AM_MISL: i32 = 3;
pub const NUMAMMO: usize = 4;
pub const AM_NOAMMO: i32 = 5;
// powers
pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const NUMPOWERS: usize = 6;
pub const INVULNTICS: i32 = 30 * TICRATE;
pub const INVISTICS: i32 = 60 * TICRATE;
pub const INFRATICS: i32 = 120 * TICRATE;
pub const IRONTICS: i32 = 60 * TICRATE;
// cards
pub const IT_BLUECARD: usize = 0;
pub const IT_YELLOWCARD: usize = 1;
pub const IT_REDCARD: usize = 2;
pub const IT_BLUESKULL: usize = 3;
pub const IT_YELLOWSKULL: usize = 4;
pub const IT_REDSKULL: usize = 5;
// cheats
pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub mo: Option<usize>,
    pub playerstate: i32,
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
    pub frags: [i32; MAXPLAYERS],
    pub readyweapon: i32,
    pub pendingweapon: i32,
    pub weaponowned: [bool; NUMWEAPONS],
    pub ammo: [i32; NUMAMMO],
    pub maxammo: [i32; NUMAMMO],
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
    pub attacker: Option<usize>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
}

// ---------------------------------------------------------------- movers
#[derive(Clone, Debug, Default)]
pub struct Ceiling {
    pub type_: i32,
    pub sector: usize,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Door {
    pub type_: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Floor {
    pub type_: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}
#[derive(Clone, Debug, Default)]
pub struct Plat {
    pub sector: usize,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: i32,
    pub tag: i32,
    pub type_: i32,
}
#[derive(Clone, Debug, Default)]
pub struct LightFlash { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Debug, Default)]
pub struct Strobe { pub sector: usize, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Debug, Default)]
pub struct Glow { pub sector: usize, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone, Debug, Default)]
pub struct Fire { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32 }

#[derive(Clone, Debug)]
pub enum Mover {
    Ceiling(Ceiling),
    Door(Door),
    Floor(Floor),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(Fire),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thinker {
    Removed,
    Mobj(usize),
    Mover(usize),
}

// plat status
pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_IN_STASIS: i32 = 3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Button {
    pub line: usize,
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: Option<usize>,
    pub used: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameState { Level, Intermission, Finale, DemoScreen }

#[derive(Clone, Copy, Debug, PartialEq)]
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameMode { Shareware, Registered, Retail, Commercial }

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub enum GameVersion { V1_2, V1_5, V1_666, V1_7, V1_8, V1_9, Hacx, Ultimate, Final, Final2, Chex }

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GameMission { Doom, Doom2, Tnt, Plutonia, Chex, Hacx }

/// Where a sound comes from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SoundOrigin {
    None,
    Mobj(usize),
    Sector(usize),
    Button(usize),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Intercept { pub frac: Fixed, pub is_line: bool, pub idx: usize }

#[derive(Clone, Copy, Debug, Default)]
pub struct DivLine { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed }

#[derive(Clone, Debug, Default)]
pub struct WbPlayer { pub in_: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4], pub score: i32 }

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
