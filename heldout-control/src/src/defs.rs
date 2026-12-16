//! Core data types shared by all game modules.
use crate::info::*;

/// "Null pointer" for every index-based reference.
pub const NIL: usize = usize::MAX;

pub const MAXPLAYERS: usize = 4;
pub const TICRATE: i32 = 35;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_MAPPED: i32 = 256;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

pub const ONFLOORZ: i32 = i32::MIN;
pub const ONCEILINGZ: i32 = i32::MAX;

pub const PW_INVULN: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVIS: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;

pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const AM_NOAMMO: i32 = 5;

pub const WP_FIST: i32 = 0;
pub const WP_PISTOL: i32 = 1;
pub const WP_SHOTGUN: i32 = 2;
pub const WP_CHAINGUN: i32 = 3;
pub const WP_MISSILE: i32 = 4;
pub const WP_PLASMA: i32 = 5;
pub const WP_BFG: i32 = 6;
pub const WP_CHAINSAW: i32 = 7;
pub const WP_SSG: i32 = 8;
pub const WP_NOCHANGE: i32 = 10;

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_CHANGE: u8 = 4;
pub const BT_SPECIAL: u8 = 128;

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i32,
    pub y: i32,
    pub angle: i32,
    pub typ: i32,
    pub options: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Func {
    /// Thinker function is null (plat / ceiling in stasis).
    Null,
    Active,
    Removed,
}

/// What a thinker drives; the payload indexes the matching arena.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Obj {
    Cap,
    Mobj(usize),
    Door(usize),
    Floor(usize),
    Ceiling(usize),
    Plat(usize),
    Flash(usize),
    Strobe(usize),
    Glow(usize),
    Flicker(usize),
}

pub struct Thinker {
    pub prev: usize,
    pub next: usize,
    pub func: Func,
    pub obj: Obj,
}

#[derive(Clone)]
pub struct Mobj {
    pub th: usize,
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
    pub typ: i32,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: usize,
    pub reactiontime: i32,
    pub threshold: i32,
    /// Player number or -1.
    pub player: i32,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: usize,
}

impl Default for Mobj {
    fn default() -> Self {
        Mobj {
            th: 0, x: 0, y: 0, z: 0, snext: NIL, sprev: NIL, angle: 0, sprite: 0, frame: 0, bnext: NIL, bprev: NIL,
            subsector: 0, floorz: 0, ceilingz: 0, radius: 0, height: 0, momx: 0, momy: 0, momz: 0, typ: 0, tics: 0,
            state: 0, flags: 0, health: 0, movedir: 0, movecount: 0, target: NIL, reactiontime: 0, threshold: 0,
            player: -1, lastlook: 0, spawnpoint: MapThing::default(), tracer: NIL,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub buttons: u8,
}

#[derive(Clone, Copy, Default)]
pub struct Psprite {
    /// State number; 0 means "no state".
    pub state: i32,
    pub tics: i32,
    pub sx: i32,
    pub sy: i32,
}

#[derive(Clone)]
pub struct Player {
    pub mo: usize,
    pub playerstate: i32,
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
    pub attacker: usize,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub psprites: [Psprite; 2],
    pub didsecret: bool,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            mo: NIL, playerstate: 0, cmd: TicCmd::default(), viewz: 0, viewheight: 0, deltaviewheight: 0, bob: 0,
            health: 0, armorpoints: 0, armortype: 0, powers: [0; 6], cards: [false; 6], backpack: false, frags: [0; 4],
            readyweapon: 0, pendingweapon: 0, weaponowned: [false; 9], ammo: [0; 4], maxammo: [0; 4],
            attackdown: false, usedown: false, cheats: 0, refire: 0, killcount: 0, itemcount: 0, secretcount: 0,
            message: None, damagecount: 0, bonuscount: 0, attacker: NIL, extralight: 0, fixedcolormap: 0,
            psprites: [Psprite::default(); 2], didsecret: false,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub x: i32,
    pub y: i32,
}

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
    /// Frame stamp of the renderer (kept apart from the game's validcount).
    pub rvalid: i32,
    pub thinglist: usize,
    /// Thinker index of the active mover, or NIL.
    pub specialdata: usize,
    /// Range in `Game::linebuffer`.
    pub linestart: usize,
    pub linecount: usize,
}

#[derive(Clone, Copy)]
pub struct Side {
    pub textureoffset: i32,
    pub rowoffset: i32,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Slope {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone, Copy)]
pub struct Line {
    pub v1: Vertex,
    pub v2: Vertex,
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

#[derive(Clone, Copy)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: i32,
    pub angle: u32,
    pub side: usize,
    pub line: usize,
    pub front: usize,
    pub back: usize,
}

#[derive(Clone, Copy)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Divline {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
}

#[derive(Clone, Copy)]
pub struct Node {
    pub d: Divline,
    pub bbox: [[i32; 4]; 2],
    pub children: [u16; 2],
}

#[derive(Clone, Copy)]
pub struct Intercept {
    pub frac: i32,
    pub isaline: bool,
    /// Line or mobj index.
    pub d: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Door {
    pub typ: i32,
    pub sector: usize,
    pub topheight: i32,
    pub speed: i32,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Floor {
    pub typ: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: i32,
    pub speed: i32,
}

#[derive(Clone, Copy, Default)]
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

#[derive(Clone, Copy, Default)]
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

#[derive(Clone, Copy, Default)]
pub struct Flash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Flicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[derive(Clone, Copy)]
pub struct Button {
    pub line: usize,
    /// 0 = top, 1 = middle, 2 = bottom texture.
    pub place: i32,
    pub texture: i32,
    pub timer: i32,
    pub soundorg: Option<(i32, i32)>,
}
pub const NO_BUTTON: Button = Button { line: NIL, place: 0, texture: 0, timer: 0, soundorg: None };

#[derive(Clone, Copy)]
pub struct WeaponInfo {
    pub ammo: i32,
    pub up: i32,
    pub down: i32,
    pub ready: i32,
    pub atk: i32,
    pub flash: i32,
}

pub static WEAPONINFO: [WeaponInfo; 9] = [
    WeaponInfo { ammo: 5, up: S_PUNCHUP, down: S_PUNCHDOWN, ready: S_PUNCH, atk: S_PUNCH1, flash: S_NULL },
    WeaponInfo { ammo: 0, up: S_PISTOLUP, down: S_PISTOLDOWN, ready: S_PISTOL, atk: S_PISTOL1, flash: S_PISTOLFLASH },
    WeaponInfo { ammo: 1, up: S_SGUNUP, down: S_SGUNDOWN, ready: S_SGUN, atk: S_SGUN1, flash: S_SGUNFLASH1 },
    WeaponInfo { ammo: 0, up: S_CHAINUP, down: S_CHAINDOWN, ready: S_CHAIN, atk: S_CHAIN1, flash: S_CHAINFLASH1 },
    WeaponInfo { ammo: 3, up: S_MISSILEUP, down: S_MISSILEDOWN, ready: S_MISSILE, atk: S_MISSILE1, flash: S_MISSILEFLASH1 },
    WeaponInfo { ammo: 2, up: S_PLASMAUP, down: S_PLASMADOWN, ready: S_PLASMA, atk: S_PLASMA1, flash: S_PLASMAFLASH1 },
    WeaponInfo { ammo: 2, up: S_BFGUP, down: S_BFGDOWN, ready: S_BFG, atk: S_BFG1, flash: S_BFGFLASH1 },
    WeaponInfo { ammo: 5, up: S_SAWUP, down: S_SAWDOWN, ready: S_SAW, atk: S_SAW1, flash: S_NULL },
    WeaponInfo { ammo: 1, up: S_DSGUNUP, down: S_DSGUNDOWN, ready: S_DSGUN, atk: S_DSGUN1, flash: S_DSGUNFLASH1 },
];

/// Where a sound comes from (only audibility matters, see `Game::sound`).
#[derive(Clone, Copy)]
pub enum Org {
    None,
    Mo(usize),
    Pos((i32, i32)),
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
    PlayDemo,
    Completed,
    Victory,
    WorldDone,
}
