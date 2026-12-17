use crate::tables::Action;

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub sprite: u16,
    pub frame: u32,
    pub tics: i32,
    pub action: Action,
    pub next: u16,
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

// mobj types (indices into things.json)
pub const MT_PLAYER: usize = 0;
pub const MT_POSSESSED: usize = 1;
pub const MT_SHOTGUY: usize = 2;
pub const MT_VILE: usize = 3;
pub const MT_FIRE: usize = 4;
pub const MT_UNDEAD: usize = 5;
pub const MT_TRACER: usize = 6;
pub const MT_SMOKE: usize = 7;
pub const MT_FATSO: usize = 8;
pub const MT_FATSHOT: usize = 9;
pub const MT_CHAINGUY: usize = 10;
pub const MT_TROOP: usize = 11;
pub const MT_SERGEANT: usize = 12;
pub const MT_SHADOWS: usize = 13;
pub const MT_HEAD: usize = 14;
pub const MT_BRUISER: usize = 15;
pub const MT_BRUISERSHOT: usize = 16;
pub const MT_KNIGHT: usize = 17;
pub const MT_SKULL: usize = 18;
pub const MT_SPIDER: usize = 19;
pub const MT_BABY: usize = 20;
pub const MT_CYBORG: usize = 21;
pub const MT_PAIN: usize = 22;
pub const MT_WOLFSS: usize = 23;
pub const MT_KEEN: usize = 24;
pub const MT_BOSSBRAIN: usize = 25;
pub const MT_BOSSSPIT: usize = 26;
pub const MT_BOSSTARGET: usize = 27;
pub const MT_SPAWNSHOT: usize = 28;
pub const MT_SPAWNFIRE: usize = 29;
pub const MT_BARREL: usize = 30;
pub const MT_TROOPSHOT: usize = 31;
pub const MT_HEADSHOT: usize = 32;
pub const MT_ROCKET: usize = 33;
pub const MT_PLASMA: usize = 34;
pub const MT_BFG: usize = 35;
pub const MT_ARACHPLAZ: usize = 36;
pub const MT_PUFF: usize = 37;
pub const MT_BLOOD: usize = 38;
pub const MT_TFOG: usize = 39;
pub const MT_IFOG: usize = 40;
pub const MT_TELEPORTMAN: usize = 41;
pub const MT_EXTRABFG: usize = 42;
pub const MT_MISC0: usize = 43;
pub const MT_INV: usize = 56;
pub const MT_INS: usize = 58;
pub const MT_CLIP: usize = 63;
pub const MT_CHAINGUN: usize = 73;
pub const MT_SHOTGUN: usize = 77;
