//! Objects, players, commands and other common structures.
use super::fixed::*;
use super::level::{MapThing, MobjId};

// object flags (flags.json)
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
pub const MF_TRANSLATION: i32 = 201326592;
pub const MF_TRANSSHIFT: i32 = 26;

pub const ONFLOORZ: Fixed = MININT;
pub const ONCEILINGZ: Fixed = MAXINT;

pub const MAXPLAYERS: usize = 4;
pub const MAXHEALTH: i32 = 100;
pub const VIEWHEIGHT: Fixed = 41 * FRACUNIT;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;
pub const USERANGE: Fixed = 64 * FRACUNIT;
pub const MELEERANGE: Fixed = 64 * FRACUNIT;
pub const MISSILERANGE: Fixed = 32 * 64 * FRACUNIT;
pub const FLOATSPEED: Fixed = 4 * FRACUNIT;
pub const MAXMOVE: Fixed = 30 * FRACUNIT;
pub const GRAVITY: Fixed = FRACUNIT;
pub const STOPSPEED: Fixed = 0x1000;
pub const FRICTION: Fixed = 0xe800;

pub const BT_ATTACK: u8 = 1;
pub const BT_USE: u8 = 2;
pub const BT_SPECIAL: u8 = 128;
pub const BT_SPECIALMASK: u8 = 3;
pub const BT_CHANGE: u8 = 4;
pub const BT_WEAPONMASK: u8 = 8 + 16 + 32;
pub const BT_WEAPONSHIFT: u8 = 3;
pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

/// A player's command for one tic (variant §1: north, east, facing).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TicCmd {
    pub north: i8,
    pub east: i8,
    pub facing: u16,
    pub consistancy: i16,
    pub chatchar: u8,
    pub buttons: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerState {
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

pub const INVULNTICS: i32 = 30 * 35;
pub const INVISTICS: i32 = 60 * 35;
pub const INFRATICS: i32 = 120 * 35;
pub const IRONTICS: i32 = 60 * 35;

pub const NUMCARDS: usize = 6;
pub const IT_BLUECARD: usize = 0;
pub const IT_YELLOWCARD: usize = 1;
pub const IT_REDCARD: usize = 2;
pub const IT_BLUESKULL: usize = 3;
pub const IT_YELLOWSKULL: usize = 4;
pub const IT_REDSKULL: usize = 5;

pub const NUMWEAPONS: usize = 9;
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

pub const NUMAMMO: usize = 4;
pub const AM_CLIP: usize = 0;
pub const AM_SHELL: usize = 1;
pub const AM_CELL: usize = 2;
pub const AM_MISL: usize = 3;
pub const AM_NOAMMO: usize = 5;

pub const CF_NOCLIP: i32 = 1;
pub const CF_GODMODE: i32 = 2;
pub const CF_NOMOMENTUM: i32 = 4;

pub const PS_WEAPON: usize = 0;
pub const PS_FLASH: usize = 1;

#[derive(Clone, Copy, Debug, Default)]
pub struct PspDef {
    /// None: empty
    pub state: Option<usize>,
    pub tics: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

#[derive(Clone, Debug)]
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
    pub attacker: Option<MobjId>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            mo: None,
            playerstate: PlayerState::Live,
            cmd: TicCmd::default(),
            viewz: 0,
            viewheight: 0,
            deltaviewheight: 0,
            bob: 0,
            health: 0,
            armorpoints: 0,
            armortype: 0,
            powers: [0; NUMPOWERS],
            cards: [false; NUMCARDS],
            backpack: false,
            frags: [0; MAXPLAYERS],
            readyweapon: 0,
            pendingweapon: 0,
            weaponowned: [false; NUMWEAPONS],
            ammo: [0; NUMAMMO],
            maxammo: [0; NUMAMMO],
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
            attacker: None,
            extralight: 0,
            fixedcolormap: 0,
            colormap: 0,
            psprites: [PspDef::default(); 2],
            didsecret: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<MobjId>,
    pub sprev: Option<MobjId>,
    pub bnext: Option<MobjId>,
    pub bprev: Option<MobjId>,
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
    pub kind: usize,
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
    /// the cell it is linked in, if any (for leaving the list)
    pub linked_block: bool,
    pub linked_sector: bool,
}

impl Mobj {
    pub fn sector<'a>(&self, map: &'a super::level::MapData) -> usize {
        map.subsectors[self.subsector].sector
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Shareware,
    Registered,
    Retail,
    Commercial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GameVersion {
    V1_2,
    V1_5,
    V1_666,
    V1_7,
    V1_8,
    V1_9,
    Hacx,
    Ultimate,
    Final,
    Final2,
    Chex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mission {
    Doom,
    Doom2,
    Tnt,
    Plutonia,
    Chex,
    Hacx,
}
pub const BONUSADD: i32 = 6;
pub const BASETHRESHOLD: i32 = 100;
