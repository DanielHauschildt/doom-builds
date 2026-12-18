//! Core runtime structures: objects, players, movers.
use crate::fixed::*;
use crate::level::MapThing;

pub const MAXPLAYERS: usize = 4;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const ONFLOORZ: Fixed = i32::MIN;
pub const ONCEILINGZ: Fixed = i32::MAX;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;
pub const GRAVITY: Fixed = FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const MAXHEALTH: i32 = 100;

#[derive(Clone, Debug, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<usize>,
    pub sprev: Option<usize>,
    pub bnext: Option<usize>,
    pub bprev: Option<usize>,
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
    pub validcount: i32,
    pub type_: usize,
    pub tics: i32,
    pub state: i32,
    pub flags: u32,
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
    pub thinker: usize,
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
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PlayerState { #[default] Live, Dead, Reborn }

#[derive(Clone, Copy, Debug, Default)]
pub struct PspDef {
    pub state: Option<i32>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

// weapons
pub const WP_FIST: usize = 0;
pub const WP_PISTOL: usize = 1;
pub const WP_SHOTGUN: usize = 2;
pub const WP_CHAINGUN: usize = 3;
pub const WP_MISSILE: usize = 4;
pub const WP_PLASMA: usize = 5;
pub const WP_BFG: usize = 6;
pub const WP_CHAINSAW: usize = 7;
pub const WP_SUPERSHOTGUN: usize = 8;
pub const NUMWEAPONS: usize = 9;
pub const WP_NOCHANGE: usize = 10;

pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const AM_NOAMMO: i32 = 5;
pub const NUMAMMO: usize = 4;
pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];
pub const CLIPAMMO: [i32; 4] = [10, 4, 20, 1];

pub const PW_INVULNERABILITY: usize = 0;
pub const PW_STRENGTH: usize = 1;
pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3;
pub const PW_ALLMAP: usize = 4;
pub const PW_INFRARED: usize = 5;
pub const NUMPOWERS: usize = 6;
pub const INVULNTICS: i32 = 30 * 35;
pub const INVISTICS: i32 = 60 * 35;
pub const INFRATICS: i32 = 120 * 35;
pub const IRONTICS: i32 = 60 * 35;

pub const IT_BLUECARD: usize = 0;
pub const IT_YELLOWCARD: usize = 1;
pub const IT_REDCARD: usize = 2;
pub const IT_BLUESKULL: usize = 3;
pub const IT_YELLOWSKULL: usize = 4;
pub const IT_REDSKULL: usize = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub mo: Option<usize>,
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
    pub frags: [i32; MAXPLAYERS],
    pub readyweapon: usize,
    pub pendingweapon: usize,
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

// ---- movers (chapter 08) ----
#[derive(Clone, Debug)]
pub struct Ceiling {
    pub type_: i32, pub sector: usize, pub bottomheight: Fixed, pub topheight: Fixed, pub speed: Fixed,
    pub crush: bool, pub direction: i32, pub tag: i32, pub olddirection: i32,
}
#[derive(Clone, Debug)]
pub struct Door {
    pub type_: i32, pub sector: usize, pub topheight: Fixed, pub speed: Fixed, pub direction: i32,
    pub topwait: i32, pub topcountdown: i32,
}
#[derive(Clone, Debug)]
pub struct Floor {
    pub type_: i32, pub crush: i32, pub sector: usize, pub direction: i32, pub newspecial: i32,
    pub texture: i32, pub floordestheight: Fixed, pub speed: Fixed,
}
#[derive(Clone, Debug)]
pub struct Plat {
    pub sector: usize, pub speed: Fixed, pub low: Fixed, pub high: Fixed, pub wait: i32, pub count: i32,
    pub status: i32, pub oldstatus: i32, pub crush: bool, pub tag: i32, pub type_: i32,
}
#[derive(Clone, Debug)]
pub struct LightFlash { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Debug)]
pub struct Strobe { pub sector: usize, pub count: i32, pub minlight: i32, pub maxlight: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Debug)]
pub struct Glow { pub sector: usize, pub minlight: i32, pub maxlight: i32, pub direction: i32 }
#[derive(Clone, Debug)]
pub struct FireFlicker { pub sector: usize, pub count: i32, pub maxlight: i32, pub minlight: i32 }

#[derive(Clone, Debug)]
pub enum MoverKind {
    Ceiling(Ceiling),
    Door(Door),
    Floor(Floor),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
}

#[derive(Clone, Debug)]
pub struct Mover { pub kind: MoverKind, pub removed: bool, pub thinker: usize }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thinker { Mobj(usize), Mover(usize) }

// plat status
pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_INSTASIS: i32 = 3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Button { pub line: Option<usize>, pub where_: i32, pub btexture: i32, pub btimer: i32, pub soundorg: Option<usize> }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoundOrigin { None, Mobj(usize), Sector(usize), Button(usize) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode { Shareware, Registered, Retail, Commercial }

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GameVersion { V1_2, V1_5, V1_666, V1_7, V1_8, V1_9, Hacx, Ultimate, Final, Final2, Chex }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMission { Doom, Doom2, Tnt, Plutonia, Chex, Hacx }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameAction { Nothing, LoadLevel, NewGame, LoadGame, SaveGame, PlayDemo, Completed, Victory, WorldDone, Screenshot }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState { Level, Intermission, Finale, DemoScreen }

#[derive(Clone, Copy, Debug, Default)]
pub struct WbPlayer { pub in_: bool, pub skills: i32, pub sitems: i32, pub ssecret: i32, pub stime: i32, pub frags: [i32; 4], pub score: i32 }

#[derive(Clone, Copy, Debug, Default)]
pub struct WbStart {
    pub epsd: i32, pub didsecret: bool, pub last: i32, pub next: i32,
    pub maxkills: i32, pub maxitems: i32, pub maxsecret: i32, pub maxfrags: i32, pub partime: i32,
    pub pnum: usize, pub plyr: [WbPlayer; 4],
}
