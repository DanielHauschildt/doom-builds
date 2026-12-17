//! Data of movers (chapter 08). Field order follows TEST-INTERFACE §3 T and chapter 12 §5.5.
//! Agent A (chapter 08) owns the meaning of the numbers (types, directions, phases).
use crate::fixed::Fixed;

#[derive(Clone, Copy, Debug, Default)]
pub struct Door {
    pub typ: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Floor {
    pub typ: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Ceiling {
    pub typ: i32,
    pub sector: usize,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
    /// paused (takes no turn)
    pub paused: bool,
}

#[derive(Clone, Copy, Debug, Default)]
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
    pub typ: i32,
    /// paused (takes no turn)
    pub paused: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}
