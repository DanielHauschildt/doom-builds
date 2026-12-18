#![allow(dead_code)]
use super::tables::Action;

#[derive(Clone, Copy, Debug)]
pub struct StateDef {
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
pub struct WeaponInfo {
    pub ammo: i32,
    pub upstate: i32,
    pub downstate: i32,
    pub readystate: i32,
    pub atkstate: i32,
    pub flashstate: i32,
}

#[derive(Clone, Copy, Debug)]
pub struct SoundDef {
    pub name: &'static str,
    pub priority: i32,
    pub link: i32,
    pub pitch: i32,
    pub volume: i32,
}
