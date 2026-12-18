// Core data structures: map, objects, players, movers.
use crate::fixed::*;

pub const NONE: u32 = u32::MAX;
pub const MAXPLAYERS: usize = 4;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Ticcmd {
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

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

#[derive(Clone, Debug)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: u32,
    pub sprev: u32,
    pub bnext: u32,
    pub bprev: u32,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub subsector: u32,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub type_: i32,
    pub tics: i32,
    pub state: i32,
    pub flags: u32,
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
    pub thinker: u32,
    pub blockcell: i32, // cell index it is linked in, -1 none
}

impl Mobj {
    pub fn blank() -> Self {
        Mobj {
            x: 0, y: 0, z: 0, snext: NONE, sprev: NONE, bnext: NONE, bprev: NONE, angle: 0, sprite: 0, frame: 0,
            subsector: 0, floorz: 0, ceilingz: 0, radius: 0, height: 0, momx: 0, momy: 0, momz: 0, validcount: 0,
            type_: 0, tics: 0, state: 0, flags: 0, health: 0, movedir: 0, movecount: 0, target: NONE, reactiontime: 0,
            threshold: 0, player: -1, lastlook: 0, spawnpoint: MapThing::default(), tracer: NONE, removed: false,
            thinker: NONE, blockcell: -1,
        }
    }
}

#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef {
    pub state: i32, // 0 = none
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

pub const NUMWEAPONS: usize = 9;
pub const NUMAMMO: usize = 4;
pub const NUMPOWERS: usize = 6;
pub const NUMCARDS: usize = 6;
pub const WP_NOCHANGE: i32 = 10;
pub const WP_FIST: i32 = 0;
pub const WP_PISTOL: i32 = 1;
pub const WP_SHOTGUN: i32 = 2;
pub const WP_CHAINGUN: i32 = 3;
pub const WP_MISSILE: i32 = 4;
pub const WP_PLASMA: i32 = 5;
pub const WP_BFG: i32 = 6;
pub const WP_CHAINSAW: i32 = 7;
pub const WP_SUPERSHOTGUN: i32 = 8;
pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const AM_NOAMMO: usize = 5;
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
pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;
pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

#[derive(Clone, Debug)]
pub struct Player {
    pub mo: u32,
    pub playerstate: i32,
    pub cmd: Ticcmd,
    pub viewz: Fixed,
    pub viewheight: Fixed,
    pub deltaviewheight: Fixed,
    pub bob: Fixed,
    pub health: i32,
    pub armorpoints: i32,
    pub armortype: i32,
    pub powers: [i32; NUMPOWERS],
    pub cards: [bool; NUMCARDS],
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
    pub attacker: u32,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
}

impl Player {
    pub fn new() -> Self {
        Player {
            mo: NONE, playerstate: PST_LIVE, cmd: Ticcmd::default(), viewz: 0, viewheight: 0, deltaviewheight: 0, bob: 0,
            health: 0, armorpoints: 0, armortype: 0, powers: [0; NUMPOWERS], cards: [false; NUMCARDS], backpack: false,
            frags: [0; MAXPLAYERS], readyweapon: 0, pendingweapon: 0, weaponowned: [false; NUMWEAPONS], ammo: [0; NUMAMMO],
            maxammo: [0; NUMAMMO], attackdown: false, usedown: false, cheats: 0, refire: 0, killcount: 0, itemcount: 0,
            secretcount: 0, message: None, damagecount: 0, bonuscount: 0, attacker: NONE, extralight: 0, fixedcolormap: 0,
            colormap: 0, psprites: [PspDef::default(); 2], didsecret: false,
        }
    }
}

// ---- map ----
#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone, Debug, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
    pub soundtraversed: i32,
    pub soundtarget: u32,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: u32,
    pub specialdata: u32, // mover index or NONE
    pub linecount: i32,
    pub lines: u32, // index into linebuffer
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i16,
    pub bottomtexture: i16,
    pub midtexture: i16,
    pub sector: u32,
}

pub const ST_HORIZONTAL: u8 = 0;
pub const ST_VERTICAL: u8 = 1;
pub const ST_POSITIVE: u8 = 2;
pub const ST_NEGATIVE: u8 = 3;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

pub const ML_BLOCKING: i16 = 1;
pub const ML_BLOCKMONSTERS: i16 = 2;
pub const ML_TWOSIDED: i16 = 4;
pub const ML_DONTPEGTOP: i16 = 8;
pub const ML_DONTPEGBOTTOM: i16 = 16;
pub const ML_SECRET: i16 = 32;
pub const ML_SOUNDBLOCK: i16 = 64;
pub const ML_DONTDRAW: i16 = 128;
pub const ML_MAPPED: i16 = 256;

#[derive(Clone, Debug, Default)]
pub struct Line {
    pub v1: Vertex,
    pub v2: Vertex,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: u8,
    pub frontsector: u32,
    pub backsector: u32, // NONE if none
    pub validcount: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: u32,
    pub linedef: u32,
    pub frontsector: u32,
    pub backsector: u32, // NONE if none
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Subsector {
    pub sector: u32,
    pub numlines: u32,
    pub firstline: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

pub const NF_SUBSECTOR: u16 = 0x8000;

// ---- movers ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoverKind {
    Ceiling,
    Door,
    Floor,
    Plat,
    LightFlash,
    Strobe,
    Glow,
    FireFlicker,
}

#[derive(Clone, Debug)]
pub struct Mover {
    pub kind: MoverKind,
    pub thinker: u32,
    pub removed: bool,
    pub sector: u32,
    pub type_: i32,
    pub speed: Fixed,
    pub direction: i32,
    // ceiling
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub crush: i32,
    pub tag: i32,
    pub olddirection: i32,
    // door
    pub topwait: i32,
    pub topcountdown: i32,
    // floor
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    // plat
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub in_stasis: bool,
    // lights
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

impl Mover {
    pub fn new(kind: MoverKind, sector: u32) -> Self {
        Mover {
            kind, thinker: NONE, removed: false, sector, type_: 0, speed: 0, direction: 0, bottomheight: 0, topheight: 0,
            crush: 0, tag: 0, olddirection: 0, topwait: 0, topcountdown: 0, newspecial: 0, texture: 0, floordestheight: 0,
            low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, in_stasis: false, maxlight: 0, minlight: 0,
            maxtime: 0, mintime: 0, darktime: 0, brighttime: 0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thinker {
    Mobj(u32),
    Mover(u32),
    Removed,
}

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Commercial,
    Retail,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
    pub score: i32,
}

#[derive(Clone, Copy, Default, Debug)]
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
    pub pnum: i32,
    pub plyr: [WbPlayer; 4],
}
