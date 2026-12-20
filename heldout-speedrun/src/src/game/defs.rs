//! Objects, players and movers.
use super::fixed::*;
use super::level::{MapThing, MobjId};

pub const MAXPLAYERS: usize = 4;
pub const NUMPOWERS: usize = 6;
pub const NUMCARDS: usize = 6;
pub const NUMWEAPONS: usize = 9;
pub const NUMAMMO: usize = 4;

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

pub const AM_CLIP: i32 = 0;
pub const AM_SHELL: i32 = 1;
pub const AM_CELL: i32 = 2;
pub const AM_MISL: i32 = 3;
pub const AM_NOAMMO: i32 = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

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

pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MAXHEALTH: i32 = 100;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct TicCmd {
    pub forwardmove: i8,
    pub sidemove: i8,
    pub angleturn: i16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Debug, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<MobjId>,
    pub sprev: Option<MobjId>,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub bnext: Option<MobjId>,
    pub bprev: Option<MobjId>,
    /// cell the object is linked in (for unlinking), -1 none
    pub bcell: i32,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub ty: usize,
    pub tics: i32,
    pub state: i32,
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
    /// index in the thinker list
    pub thinker: usize,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum PlayerState {
    #[default]
    Live,
    Dead,
    Reborn,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Pspr {
    /// state number, 0 = empty
    pub state: i32,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub mo: Option<MobjId>,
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
    pub attacker: Option<MobjId>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [Pspr; 2],
    pub didsecret: bool,
}

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

// ---- movers ----

#[derive(Clone, Debug, Default)]
pub struct Ceiling {
    pub ty: i32,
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
    pub ty: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Floor {
    pub ty: i32,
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
    pub ty: i32,
}

#[derive(Clone, Debug, Default)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

#[derive(Clone, Debug, Default)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[derive(Clone, Debug)]
pub enum Thinker {
    Removed,
    Mobj(MobjId),
    Ceiling(Ceiling),
    Door(Door),
    Floor(Floor),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SwitchButton {
    pub line: usize,
    /// 0 top, 1 middle, 2 bottom
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
    /// sector whose sound origin is used (front sector of the line)
    pub soundorg: usize,
    pub used: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameMode {
    Shareware,
    Registered,
    #[default]
    Retail,
    Commercial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameMission {
    #[default]
    Doom,
    Doom2,
    Tnt,
    Plutonia,
    Chex,
    Hacx,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    #[default]
    DemoScreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GameAction {
    #[default]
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

// Mover kinds (vanilla enum order).
pub mod door {
    pub const NORMAL: i32 = 0;
    pub const CLOSE30_THEN_OPEN: i32 = 1;
    pub const CLOSE: i32 = 2;
    pub const OPEN: i32 = 3;
    pub const RAISE_IN_5_MINS: i32 = 4;
    pub const BLAZE_RAISE: i32 = 5;
    pub const BLAZE_OPEN: i32 = 6;
    pub const BLAZE_CLOSE: i32 = 7;
}
pub mod floor {
    pub const LOWER_FLOOR: i32 = 0;
    pub const LOWER_FLOOR_TO_LOWEST: i32 = 1;
    pub const TURBO_LOWER: i32 = 2;
    pub const RAISE_FLOOR: i32 = 3;
    pub const RAISE_FLOOR_TO_NEAREST: i32 = 4;
    pub const RAISE_TO_TEXTURE: i32 = 5;
    pub const LOWER_AND_CHANGE: i32 = 6;
    pub const RAISE_FLOOR_24: i32 = 7;
    pub const RAISE_FLOOR_24_AND_CHANGE: i32 = 8;
    pub const RAISE_FLOOR_CRUSH: i32 = 9;
    pub const RAISE_FLOOR_TURBO: i32 = 10;
    pub const DONUT_RAISE: i32 = 11;
    pub const RAISE_FLOOR_512: i32 = 12;
}
pub mod ceiling {
    pub const LOWER_TO_FLOOR: i32 = 0;
    pub const RAISE_TO_HIGHEST: i32 = 1;
    pub const LOWER_AND_CRUSH: i32 = 2;
    pub const CRUSH_AND_RAISE: i32 = 3;
    pub const FAST_CRUSH_AND_RAISE: i32 = 4;
    pub const SILENT_CRUSH_AND_RAISE: i32 = 5;
}
pub mod plat {
    pub const PERPETUAL_RAISE: i32 = 0;
    pub const DOWN_WAIT_UP_STAY: i32 = 1;
    pub const RAISE_AND_CHANGE: i32 = 2;
    pub const RAISE_TO_NEAREST_AND_CHANGE: i32 = 3;
    pub const BLAZE_DWUS: i32 = 4;
}
