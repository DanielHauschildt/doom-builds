//! Object types, states, weapons and sounds (tables from the spec's data files).
pub use crate::data::info_data::*;

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub sprite: i32,
    pub frame: i32,
    pub tics: i32,
    pub action: Action,
    pub next: i32,
    pub misc1: i32,
    pub misc2: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct MobjInfo {
    pub doomednum: i32,
    pub spawnstate: i32,
    pub spawnhealth: i32,
    pub seestate: i32,
    pub seesound: usize,
    pub reactiontime: i32,
    pub attacksound: usize,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: usize,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: usize,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: usize,
    pub flags: u32,
    pub raisestate: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponInfo {
    pub ammo: i32,
    pub upstate: i32,
    pub downstate: i32,
    pub readystate: i32,
    pub atkstate: i32,
    pub flashstate: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct SfxInfo {
    pub name: &'static str,
    pub priority: i32,
    pub link: usize,
    pub pitch: i32,
    pub volume: i32,
}

// flags
pub const MF_SPECIAL: u32 = 1;
pub const MF_SOLID: u32 = 2;
pub const MF_SHOOTABLE: u32 = 4;
pub const MF_NOSECTOR: u32 = 8;
pub const MF_NOBLOCKMAP: u32 = 16;
pub const MF_AMBUSH: u32 = 32;
pub const MF_JUSTHIT: u32 = 64;
pub const MF_JUSTATTACKED: u32 = 128;
pub const MF_SPAWNCEILING: u32 = 256;
pub const MF_NOGRAVITY: u32 = 512;
pub const MF_DROPOFF: u32 = 1024;
pub const MF_PICKUP: u32 = 2048;
pub const MF_NOCLIP: u32 = 4096;
pub const MF_SLIDE: u32 = 8192;
pub const MF_FLOAT: u32 = 16384;
pub const MF_TELEPORT: u32 = 32768;
pub const MF_MISSILE: u32 = 65536;
pub const MF_DROPPED: u32 = 131072;
pub const MF_SHADOW: u32 = 262144;
pub const MF_NOBLOOD: u32 = 524288;
pub const MF_CORPSE: u32 = 1048576;
pub const MF_INFLOAT: u32 = 2097152;
pub const MF_COUNTKILL: u32 = 4194304;
pub const MF_COUNTITEM: u32 = 8388608;
pub const MF_SKULLFLY: u32 = 16777216;
pub const MF_NOTDMATCH: u32 = 33554432;
pub const MF_TRANSLATION: u32 = 0x0c000000;
pub const MF_TRANSSHIFT: u32 = 26;
/// Variant: the thrall flag.
pub const MF_THRALL: u32 = 0x10000000;

// some state numbers
pub const S_NULL: i32 = 0;
pub const S_LIGHTDONE: i32 = 1;
pub const S_BLOOD2: i32 = 91;
pub const S_BLOOD3: i32 = 92;
pub const S_PUFF3: i32 = 95;
pub const S_PLAY: i32 = 149;
pub const S_PLAY_RUN1: i32 = 150;
pub const S_PLAY_RUN4: i32 = 153;
pub const S_PLAY_ATK1: i32 = 154;
pub const S_PLAY_ATK2: i32 = 155;
pub const S_VILE_HEAL1: i32 = 266;
pub const S_SAW: i32 = 67;
pub const S_SAWB: i32 = 68;
pub const S_CHAIN1: i32 = 52;
pub const S_CHAINFLASH1: i32 = 55;
pub const S_PLASMAFLASH1: i32 = 79;
pub const S_BRAINEXPLODE1: i32 = 799;
pub const S_GIBS: i32 = 895;

pub const NUMSTATES: usize = 967;
pub const NUMMOBJTYPES: usize = 137;
