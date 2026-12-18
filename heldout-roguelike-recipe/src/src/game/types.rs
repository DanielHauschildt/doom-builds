//! Objects, players and movers.
use crate::fixed::*;
use crate::level::*;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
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

#[derive(Clone)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: MobjId,
    pub sprev: MobjId,
    pub bnext: MobjId,
    pub bprev: MobjId,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub type_: usize,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: MobjId,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: MobjId,
    pub removed: bool,
    pub thinker: usize,
    /// Cell number this object is linked in, if any (for unlinking after grid changes).
    pub blockcell: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerState {
    Live,
    Dead,
    Reborn,
}

#[derive(Clone, Copy, Default)]
pub struct PspDef {
    pub state: i32, // 0 = empty
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

pub const NUMPOWERS: usize = 6;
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
    pub powers: [i32; NUMPOWERS],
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
    pub attacker: MobjId,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
    pub turbo_marked: bool,
}

impl Player {
    pub fn new() -> Player {
        Player {
            mo: NOMOBJ,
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
            attacker: NOMOBJ,
            extralight: 0,
            fixedcolormap: 0,
            colormap: 0,
            psprites: [PspDef::default(); 2],
            didsecret: false,
            turbo_marked: false,
        }
    }
}

// ---------- movers ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

#[derive(Clone)]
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
    pub listed: bool,
}

#[derive(Clone)]
pub struct Door {
    pub type_: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone)]
pub struct FloorMove {
    pub type_: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}

#[derive(Clone)]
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

#[derive(Clone)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[derive(Clone)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

#[derive(Clone)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[derive(Clone)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

#[derive(Clone)]
pub enum Thinker {
    Mobj(MobjId),
    Ceiling(Ceiling),
    Door(Door),
    Floor(FloorMove),
    Plat(Plat),
    Flicker(FireFlicker),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Removed,
}

// door types
pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30THENOPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISEIN5MINS: i32 = 4;
pub const DOOR_BLAZERAISE: i32 = 5;
pub const DOOR_BLAZEOPEN: i32 = 6;
pub const DOOR_BLAZECLOSE: i32 = 7;

// plat status
pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_INSTASIS: i32 = 3;
// plat types
pub const PLAT_PERPETUAL: i32 = 0;
pub const PLAT_DOWNWAITUPSTAY: i32 = 1;
pub const PLAT_RAISEANDCHANGE: i32 = 2;
pub const PLAT_RAISETONEARESTANDCHANGE: i32 = 3;
pub const PLAT_BLAZEDWUS: i32 = 4;

// floor types
pub const FLOOR_LOWER: i32 = 0;
pub const FLOOR_LOWERTOLOWEST: i32 = 1;
pub const FLOOR_TURBOLOWER: i32 = 2;
pub const FLOOR_RAISE: i32 = 3;
pub const FLOOR_RAISETONEAREST: i32 = 4;
pub const FLOOR_RAISETOTEXTURE: i32 = 5;
pub const FLOOR_LOWERANDCHANGE: i32 = 6;
pub const FLOOR_RAISE24: i32 = 7;
pub const FLOOR_RAISE24ANDCHANGE: i32 = 8;
pub const FLOOR_RAISECRUSH: i32 = 9;
pub const FLOOR_RAISETURBO: i32 = 10;
pub const FLOOR_DONUTRAISE: i32 = 11;
pub const FLOOR_RAISE512: i32 = 12;

// ceiling types
pub const CEIL_LOWERTOFLOOR: i32 = 0;
pub const CEIL_RAISETOHIGHEST: i32 = 1;
pub const CEIL_LOWERANDCRUSH: i32 = 2;
pub const CEIL_CRUSHANDRAISE: i32 = 3;
pub const CEIL_FASTCRUSHANDRAISE: i32 = 4;
pub const CEIL_SILENTCRUSHANDRAISE: i32 = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SoundOrigin {
    None,
    Mobj(MobjId),
    Sector(usize),
    Switch(usize),
}

#[derive(Clone, Copy)]
pub struct SwitchButton {
    pub line: usize,
    pub where_: i32, // 0 top, 1 middle, 2 bottom
    pub btexture: i32,
    pub btimer: i32,
    pub sector: usize,
}
