// Core table types.
use crate::data::Action;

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
    pub seesound: i32,
    pub reactiontime: i32,
    pub attacksound: i32,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: i32,
    pub raisestate: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct SfxInfo {
    pub name: &'static str,
    pub priority: i32,
    pub link: i32,
    pub pitch: i32,
    pub volume: i32,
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

pub const FF_FULLBRIGHT: i32 = 0x8000;
pub const FF_FRAMEMASK: i32 = 0x7fff;

// Mobj flags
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

// Mobj types (indices into things.json)
pub mod mt {
    pub const PLAYER: i32 = 0;
    pub const POSSESSED: i32 = 1;
    pub const SHOTGUY: i32 = 2;
    pub const VILE: i32 = 3;
    pub const FIRE: i32 = 4;
    pub const UNDEAD: i32 = 5;
    pub const TRACER: i32 = 6;
    pub const SMOKE: i32 = 7;
    pub const FATSO: i32 = 8;
    pub const FATSHOT: i32 = 9;
    pub const CHAINGUY: i32 = 10;
    pub const TROOP: i32 = 11;
    pub const SERGEANT: i32 = 12;
    pub const SHADOWS: i32 = 13;
    pub const HEAD: i32 = 14;
    pub const BRUISER: i32 = 15;
    pub const BRUISERSHOT: i32 = 16;
    pub const KNIGHT: i32 = 17;
    pub const SKULL: i32 = 18;
    pub const SPIDER: i32 = 19;
    pub const BABY: i32 = 20;
    pub const CYBORG: i32 = 21;
    pub const PAIN: i32 = 22;
    pub const WOLFSS: i32 = 23;
    pub const KEEN: i32 = 24;
    pub const BOSSBRAIN: i32 = 25;
    pub const BOSSSPIT: i32 = 26;
    pub const BOSSTARGET: i32 = 27;
    pub const SPAWNSHOT: i32 = 28;
    pub const SPAWNFIRE: i32 = 29;
    pub const BARREL: i32 = 30;
    pub const TROOPSHOT: i32 = 31;
    pub const HEADSHOT: i32 = 32;
    pub const ROCKET: i32 = 33;
    pub const PLASMA: i32 = 34;
    pub const BFG: i32 = 35;
    pub const ARACHPLAZ: i32 = 36;
    pub const PUFF: i32 = 37;
    pub const BLOOD: i32 = 38;
    pub const TFOG: i32 = 39;
    pub const IFOG: i32 = 40;
    pub const TELEPORTMAN: i32 = 41;
    pub const EXTRABFG: i32 = 42;
    pub const MISC0: i32 = 43;
    pub const MISC1: i32 = 44;
    pub const MISC2: i32 = 45;
    pub const MISC3: i32 = 46;
    pub const MISC4: i32 = 47;
    pub const MISC5: i32 = 48;
    pub const MISC6: i32 = 49;
    pub const MISC7: i32 = 50;
    pub const MISC8: i32 = 51;
    pub const MISC9: i32 = 52;
    pub const MISC10: i32 = 53;
    pub const MISC11: i32 = 54;
    pub const MISC12: i32 = 55;
    pub const INV: i32 = 56;
    pub const MISC13: i32 = 57;
    pub const INS: i32 = 58;
    pub const MISC14: i32 = 59;
    pub const MISC15: i32 = 60;
    pub const MISC16: i32 = 61;
    pub const MEGA: i32 = 62;
    pub const CLIP: i32 = 63;
    pub const MISC17: i32 = 64;
    pub const MISC18: i32 = 65;
    pub const MISC19: i32 = 66;
    pub const MISC20: i32 = 67;
    pub const MISC21: i32 = 68;
    pub const MISC22: i32 = 69;
    pub const MISC23: i32 = 70;
    pub const MISC24: i32 = 71;
    pub const MISC25: i32 = 72;
    pub const CHAINGUN: i32 = 73;
    pub const MISC26: i32 = 74;
    pub const MISC27: i32 = 75;
    pub const MISC28: i32 = 76;
    pub const SHOTGUN: i32 = 77;
    pub const SUPERSHOTGUN: i32 = 78;
}

// Sprite numbers used by item pickup.
pub mod spr {
    pub const ARM1: i32 = 55; pub const ARM2: i32 = 56;
}
