// Core data structures of the game state.
use crate::fixed::*;

pub const NONE: u32 = u32::MAX;
pub type MobjId = u32;

pub const MAXPLAYERS: usize = 4;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const GRAVITY: Fixed = FRACUNIT;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MAPBLOCKSHIFT: i32 = 23;
pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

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

#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoverRef {
    None,
    Ceiling(u32),
    Door(u32),
    Floor(u32),
    Plat(u32),
}

#[derive(Clone)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32, // kept within i16 range by the rules that set it
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: MobjId,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: MobjId,
    pub specialdata: MoverRef,
    pub linecount: usize,
    pub lines_start: usize,
}

#[derive(Clone, Copy)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

/// Line data read by the position check, kept together.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct LineHot {
    pub bbox: [Fixed; 4],
    pub v1x: Fixed,
    pub v1y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub slope: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum SlopeType {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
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

#[derive(Clone, Copy)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

#[derive(Clone, Copy)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Copy)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

#[derive(Clone)]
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
    pub type_: usize,
    pub tics: i32,
    pub state: usize,
    pub flags: u32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: MobjId,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: i32, // -1 none
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: MobjId,
    pub removed: bool,
    /// cell this object is linked in (blocklinks index), or -1
    pub blockcell: i32,
    /// sector whose list it is in (for unlinking), or usize::MAX
    pub insector: usize,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerState {
    Live,
    Dead,
    Reborn,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct PspDef {
    pub state: usize, // 0 = empty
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

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

#[derive(Clone)]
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
    pub attacker: MobjId,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
}

impl Player {
    pub fn new() -> Player {
        Player {
            mo: NONE,
            playerstate: PlayerState::Live,
            cmd: TicCmd::default(),
            viewz: 0,
            viewheight: 0,
            deltaviewheight: 0,
            bob: 0,
            health: 0,
            armorpoints: 0,
            armortype: 0,
            powers: [0; 6],
            cards: [false; 6],
            backpack: false,
            frags: [0; 4],
            readyweapon: 0,
            pendingweapon: 0,
            weaponowned: [false; 9],
            ammo: [0; 4],
            maxammo: [0; 4],
            attackdown: false,
            usedown: false,
            cheats: 0,
            refire: 0,
            killcount: 0,
            itemcount: 0,
            secretcount: 0,
            message: None,
            damagecount: 0,
            bonuscount: 0,
            attacker: NONE,
            extralight: 0,
            fixedcolormap: 0,
            colormap: 0,
            psprites: [PspDef::default(); 2],
            didsecret: false,
        }
    }
}

// ---------------- movers ----------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThinkerKind {
    Mobj,
    Ceiling,
    Door,
    Floor,
    Plat,
    Flash,
    Strobe,
    Glow,
    Fire,
}

#[derive(Clone, Copy, Debug)]
pub struct Thinker {
    pub kind: ThinkerKind,
    pub idx: u32,
    pub removed: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Ceiling {
    pub type_: i32,
    pub sector: usize,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: bool,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
    pub thinker: u32,
    /// slot in the list of active ceilings, or -1
    pub listed: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub type_: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
    pub thinker: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub type_: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
    pub thinker: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Plat {
    pub sector: usize,
    pub speed: Fixed,
    pub low: Fixed,
    pub high: Fixed,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: bool,
    pub tag: i32,
    pub type_: i32,
    pub thinker: u32,
    pub listed: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct Light {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
    pub darktime: i32,
    pub brighttime: i32,
    pub direction: i32,
}

#[derive(Clone, Copy, Debug)]
pub enum SoundOrigin {
    None,
    Mobj(MobjId),
    Sector(usize),
    Switch(usize),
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

#[derive(Clone, Copy, Debug, Default)]
pub struct WbPlayer {
    pub in_: bool,
    pub skills: i32,
    pub sitems: i32,
    pub ssecret: i32,
    pub stime: i32,
    pub frags: [i32; 4],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WbStart {
    pub epsd: i32, // 0-based
    pub didsecret: bool,
    pub last: i32, // 0-based
    pub next: i32,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    pub maxfrags: i32,
    pub partime: i32,
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameMode {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, Debug)]
pub struct SwitchButton {
    pub line: usize,
    pub where_: i32, // 0 top, 1 middle, 2 bottom
    pub btexture: i32,
    pub btimer: i32,
    pub sector: usize, // sound origin: sector in front of the line
    pub used: bool,
}
