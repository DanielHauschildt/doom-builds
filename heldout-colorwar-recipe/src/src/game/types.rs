//! Basic types shared by the whole game.
pub type Fixed = i32;
pub type Angle = u32;

pub const FRACBITS: i32 = 16;
pub const FRACUNIT: Fixed = 1 << FRACBITS;
pub const MAXINT: i32 = i32::MAX;
pub const MININT: i32 = i32::MIN;

pub const ANG45: Angle = 0x2000_0000;
pub const ANG90: Angle = 0x4000_0000;
pub const ANG180: Angle = 0x8000_0000;
pub const ANG270: Angle = 0xC000_0000;
pub const ANGLETOFINESHIFT: u32 = 19;
pub const FINEANGLES: usize = 8192;
pub const FINEMASK: usize = FINEANGLES - 1;

#[derive(Clone, Copy, Debug)]
pub struct State {
    pub sprite: u16,
    pub frame: u32,
    pub tics: i32,
    pub action: super::info::Action,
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
    pub seesound: usize,
    pub reactiontime: i32,
    pub attacksound: usize,
    pub painstate: usize,
    pub painchance: i32,
    pub painsound: usize,
    pub meleestate: usize,
    pub missilestate: usize,
    pub deathstate: usize,
    pub xdeathstate: usize,
    pub deathsound: usize,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: usize,
    pub flags: u32,
    pub raisestate: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct WeaponInfo {
    pub ammo: usize,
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
    pub link: usize,
    pub pitch: i32,
    pub volume: i32,
}
