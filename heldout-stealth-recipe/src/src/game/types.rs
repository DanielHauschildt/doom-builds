//! Objects, players, commands (chapters 04, 07, 12).
use crate::fixed::*;
use crate::game::level::MapThing;

pub type MobjId = u32;

#[derive(Clone, Debug, Default)]
pub struct Mobj {
    pub x: Fixed, pub y: Fixed, pub z: Fixed,
    pub snext: Option<MobjId>, pub sprev: Option<MobjId>,
    pub bnext: Option<MobjId>, pub bprev: Option<MobjId>,
    /// cell number the object is linked in (for blockmap list bookkeeping), -1 none
    pub bcell: i32,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub subsector: usize,
    pub floorz: Fixed, pub ceilingz: Fixed,
    pub radius: Fixed, pub height: Fixed,
    pub momx: Fixed, pub momy: Fixed, pub momz: Fixed,
    pub validcount: i32,
    pub typ: usize,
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
    /// removed from the level (references stay readable)
    pub removed: bool,
    /// stealth §4: level clock when a target was last seen/assigned
    pub lastseen: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug, Default)]
pub struct PspDef { pub state: Option<i32>, pub tics: i32, pub sx: Fixed, pub sy: Fixed }

pub const PST_LIVE: i32 = 0;
pub const PST_DEAD: i32 = 1;
pub const PST_REBORN: i32 = 2;

pub const NUMWEAPONS: usize = 9;
pub const WP_FIST: i32 = 0; pub const WP_PISTOL: i32 = 1; pub const WP_SHOTGUN: i32 = 2; pub const WP_CHAINGUN: i32 = 3;
pub const WP_MISSILE: i32 = 4; pub const WP_PLASMA: i32 = 5; pub const WP_BFG: i32 = 6; pub const WP_CHAINSAW: i32 = 7;
pub const WP_SUPERSHOTGUN: i32 = 8; pub const WP_NOCHANGE: i32 = 10;
pub const AM_CLIP: usize = 0; pub const AM_SHELL: usize = 1; pub const AM_CELL: usize = 2; pub const AM_MISL: usize = 3; pub const AM_NOAMMO: i32 = 5;
pub const PW_INVULNERABILITY: usize = 0; pub const PW_STRENGTH: usize = 1; pub const PW_INVISIBILITY: usize = 2;
pub const PW_IRONFEET: usize = 3; pub const PW_ALLMAP: usize = 4; pub const PW_INFRARED: usize = 5;
pub const INVULNTICS: i32 = 30 * 35; pub const INVISTICS: i32 = 60 * 35; pub const INFRATICS: i32 = 120 * 35; pub const IRONTICS: i32 = 60 * 35;
pub const CF_NOCLIP: i32 = 1; pub const CF_GODMODE: i32 = 2; pub const CF_NOMOMENTUM: i32 = 4;
pub const PS_WEAPON: usize = 0; pub const PS_FLASH: usize = 1;

#[derive(Clone, Debug, Default)]
pub struct Player {
    pub mo: Option<MobjId>,
    pub playerstate: i32,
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
    pub weaponowned: [bool; NUMWEAPONS],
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
    pub attacker: Option<MobjId>,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub colormap: i32,
    pub psprites: [PspDef; 2],
    pub didsecret: bool,
    /// turbo warning mark (01 §3.3)
    pub turbo_mark: bool,
}
