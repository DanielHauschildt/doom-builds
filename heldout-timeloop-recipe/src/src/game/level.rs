//! Map data (chapter 03 §2).
use crate::fixed::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

#[derive(Clone, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i16,
    pub ceilingpic: i16,
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
    pub soundtraversed: i32,
    pub soundtarget: Option<usize>,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<usize>,
    /// attached mover
    pub specialdata: Option<usize>,
    pub linecount: usize,
    /// index into Level::sector_lines
    pub lines_start: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i16,
    pub bottomtexture: i16,
    pub midtexture: i16,
    pub sector: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SlopeType {
    #[default]
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

#[derive(Clone, Copy, Default)]
pub struct Line {
    pub v1x: Fixed,
    pub v1y: Fixed,
    pub v2x: Fixed,
    pub v2y: Fixed,
    pub v1: usize,
    pub v2: usize,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: SlopeType,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

pub const ML_BLOCKING: i16 = 1;
pub const ML_BLOCKMONSTERS: i16 = 2;
pub const ML_TWOSIDED: i16 = 4;
pub const ML_DONTPEGTOP: i16 = 8;
pub const ML_DONTPEGBOTTOM: i16 = 16;
pub const ML_SECRET: i16 = 32;
pub const ML_SOUNDBLOCK: i16 = 64;
pub const ML_DONTDRAW: i16 = 128;
pub const ML_MAPPED: i16 = 256;

#[derive(Clone, Copy, Default)]
pub struct Seg {
    pub v1x: Fixed,
    pub v1y: Fixed,
    pub v2x: Fixed,
    pub v2y: Fixed,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    /// None, or a sector index (possibly the made-up sector at index numsectors)
    pub backsector: Option<usize>,
}

#[derive(Clone, Copy, Default)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

pub const NF_SUBSECTOR: u16 = 0x8000;

#[derive(Clone, Default)]
pub struct Level {
    pub vertexes: Vec<(Fixed, Fixed)>,
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub reject: Vec<u8>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<usize>>,
    pub sector_lines: Vec<usize>,
    pub things: Vec<MapThing>,
}

impl Level {
    /// Line list of a blockmap cell, starting at its offset.
    #[inline]
    pub fn block_offset(&self, cell: usize) -> usize {
        self.blockmap[4 + cell] as u16 as usize
    }
}
