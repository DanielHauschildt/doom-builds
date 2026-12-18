// Types for the data tables (states, object types, weapons, sounds).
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
    pub spawnstate: usize,
    pub spawnhealth: i32,
    pub seestate: usize,
    pub seesound: i32,
    pub reactiontime: i32,
    pub attacksound: i32,
    pub painstate: usize,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: usize,
    pub missilestate: usize,
    pub deathstate: usize,
    pub xdeathstate: usize,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: u32,
    pub raisestate: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponInfo {
    pub ammo: i32,
    pub upstate: usize,
    pub downstate: usize,
    pub readystate: usize,
    pub atkstate: usize,
    pub flashstate: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct SfxInfo {
    pub name: &'static str,
    pub priority: i32,
    pub link: i32,
    pub pitch: i32,
    pub volume: i32,
}
