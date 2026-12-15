//! Runtime structures shared by the whole engine.
use crate::math::Divline;

/// Null "pointer" for arena indices.
pub const NIL: usize = usize::MAX;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;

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

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum GameMode {
    Shareware,
    Registered,
    Commercial,
    Retail,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mission {
    Doom,
    Doom2,
    Tnt,
    Plut,
    Chex,
    Hacx,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Ver {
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
pub enum GState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GAction {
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
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PState {
    #[default]
    Live,
    Dead,
    Reborn,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i32,
    pub y: i32,
    pub angle: i32,
    pub typ: i32,
    pub options: i32,
}

#[derive(Clone, Debug)]
pub struct Mobj {
    pub removed: bool,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub snext: usize,
    pub sprev: usize,
    pub angle: u32,
    pub sprite: i32,
    pub frame: i32,
    pub bnext: usize,
    pub bprev: usize,
    pub subsector: usize,
    pub floorz: i32,
    pub ceilingz: i32,
    pub radius: i32,
    pub height: i32,
    pub momx: i32,
    pub momy: i32,
    pub momz: i32,
    pub typ: usize,
    pub tics: i32,
    pub state: usize,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: usize,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: usize,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: usize,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Psp {
    /// NIL when inactive
    pub state: usize,
    pub tics: i32,
    pub sx: i32,
    pub sy: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub mo: usize,
    pub playerstate: PState,
    pub cmd: TicCmd,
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
    pub attacker: usize,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [Psp; 2],
    pub didsecret: bool,
}

impl Player {
    pub fn new() -> Player {
        let none = Psp { state: NIL, ..Default::default() };
        Player { mo: NIL, attacker: NIL, psprites: [none; 2], ..Default::default() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: usize,
    pub blockbox: [i32; 4],
    pub soundorg: (i32, i32),
    pub validcount: i32,
    pub thinglist: usize,
    pub specialdata: usize,
    /// slice [firstline, firstline+linecount) of Game::linebuf
    pub firstline: usize,
    pub linecount: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Side {
    pub textureoffset: i32,
    pub rowoffset: i32,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slope {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub v1: (i32, i32),
    pub v2: (i32, i32),
    pub dx: i32,
    pub dy: i32,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [i32; 4],
    pub slopetype: Slope,
    pub front: usize,
    pub back: usize,
    pub validcount: i32,
}

#[derive(Clone, Debug)]
pub struct Seg {
    pub v1: (i32, i32),
    pub v2: (i32, i32),
    pub offset: i32,
    pub angle: u32,
    pub side: usize,
    pub line: usize,
    pub front: usize,
    pub back: usize,
}

#[derive(Clone, Debug)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub l: Divline,
    pub bbox: [[i32; 4]; 2],
    pub children: [usize; 2],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Th {
    M(usize),
    S(usize),
}

// door types
pub const D_NORMAL: i32 = 0;
pub const D_CLOSE30: i32 = 1;
pub const D_CLOSE: i32 = 2;
pub const D_OPEN: i32 = 3;
pub const D_RAISEIN5: i32 = 4;
pub const D_BLAZERAISE: i32 = 5;
pub const D_BLAZEOPEN: i32 = 6;
pub const D_BLAZECLOSE: i32 = 7;
// floor types
pub const F_LOWER: i32 = 0;
pub const F_LOWERTOLOWEST: i32 = 1;
pub const F_TURBOLOWER: i32 = 2;
pub const F_RAISE: i32 = 3;
pub const F_RAISETONEAREST: i32 = 4;
pub const F_RAISETOTEXTURE: i32 = 5;
pub const F_LOWERANDCHANGE: i32 = 6;
pub const F_RAISE24: i32 = 7;
pub const F_RAISE24CHANGE: i32 = 8;
pub const F_RAISECRUSH: i32 = 9;
pub const F_RAISETURBO: i32 = 10;
pub const F_DONUTRAISE: i32 = 11;
pub const F_RAISE512: i32 = 12;
// ceiling types
pub const C_LOWERTOFLOOR: i32 = 0;
pub const C_RAISETOHIGHEST: i32 = 1;
pub const C_LOWERANDCRUSH: i32 = 2;
pub const C_CRUSHANDRAISE: i32 = 3;
pub const C_FASTCRUSH: i32 = 4;
pub const C_SILENTCRUSH: i32 = 5;
// plats
pub const P_PERPETUAL: i32 = 0;
pub const P_DWUS: i32 = 1;
pub const P_RAISECHANGE: i32 = 2;
pub const P_RAISENEARESTCHANGE: i32 = 3;
pub const P_BLAZEDWUS: i32 = 4;
pub const PS_UP: i32 = 0;
pub const PS_DOWN: i32 = 1;
pub const PS_WAITING: i32 = 2;
pub const PS_STASIS: i32 = 3;

#[derive(Clone, Copy, Default, Debug)]
pub struct Door {
    pub typ: i32,
    pub sector: usize,
    pub topheight: i32,
    pub speed: i32,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Floor {
    pub typ: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub dest: i32,
    pub speed: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Ceiling {
    pub typ: i32,
    pub sector: usize,
    pub bottomheight: i32,
    pub topheight: i32,
    pub speed: i32,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Plat {
    pub sector: usize,
    pub speed: i32,
    pub low: i32,
    pub high: i32,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: i32,
    pub tag: i32,
    pub typ: i32,
}
/// Light flash, strobe, glow and flicker share this record:
/// a = maxtime/darktime, b = mintime/brighttime/direction.
#[derive(Clone, Copy, Default, Debug)]
pub struct Light {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub a: i32,
    pub b: i32,
}

#[derive(Clone, Copy, Debug)]
pub enum Sp {
    Door(Door),
    Floor(Floor),
    Ceiling(Ceiling),
    Plat(Plat),
    Flash(Light),
    Strobe(Light),
    Glow(Light),
    Flicker(Light),
}

#[derive(Clone, Copy, Debug)]
pub struct Special {
    pub removed: bool,
    /// thinker function temporarily NULL (plats and ceilings in stasis)
    pub stasis: bool,
    pub sp: Sp,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Intercept {
    pub frac: i32,
    pub isaline: bool,
    pub d: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct Button {
    pub line: usize,
    pub wher: i32,
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: usize, // sector or NIL
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    None,
    Mobj(usize),
    Sector(usize),
    /// Button return sound: positioned at the map origin (spec/08 12.4), unique per slot
    Zero(usize),
}

pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}
