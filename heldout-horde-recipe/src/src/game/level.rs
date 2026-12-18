//! Level data: map geometry, objects, movers (chapters 03, 04, 08).
use super::fixed::*;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone, Default, Debug)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32, // 16-bit signed semantic
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<usize>,
    pub blockbox: [i32; 4], // top,bottom,left,right (cell rows/cols)
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<usize>,
    pub specialdata: Option<usize>, // mover id
    pub lines_start: usize,
    pub linecount: usize,
}

#[derive(Clone, Default, Debug)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Slope {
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

#[derive(Clone, Default, Debug)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: Slope,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

/// Sector index used for the made-up back sector of segs on two-sided lines without a back side.
pub const FAKE_SECTOR: usize = usize::MAX;

#[derive(Clone, Default, Debug)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub side: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>, // may be FAKE_SECTOR
}

#[derive(Clone, Default, Debug)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Default, Debug)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}
pub const NF_SUBSECTOR: u16 = 0x8000;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

#[derive(Clone, Debug, Default)]
pub struct Mobj {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub snext: Option<usize>,
    pub sprev: Option<usize>,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub bnext: Option<usize>,
    pub bprev: Option<usize>,
    pub subsector: usize,
    pub floorz: Fixed,
    pub ceilingz: Fixed,
    pub radius: Fixed,
    pub height: Fixed,
    pub momx: Fixed,
    pub momy: Fixed,
    pub momz: Fixed,
    pub validcount: i32,
    pub type_: usize,
    pub tics: i32,
    pub state: i32,
    pub flags: i32,
    pub health: i32,
    pub movedir: i32,
    pub movecount: i32,
    pub target: Option<usize>,
    pub reactiontime: i32,
    pub threshold: i32,
    pub player: Option<usize>,
    pub lastlook: i32,
    pub spawnpoint: MapThing,
    pub tracer: Option<usize>,
    pub removed: bool,
    /// Horde variant: this monster belongs to the horde.
    pub horde: bool,
}

#[derive(Clone, Debug)]
pub enum Mover {
    Ceiling(Ceiling),
    Door(Door),
    Floor(Floor),
    Plat(Plat),
    Flash(LightFlash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(FireFlicker),
}

#[derive(Clone, Debug, Default)]
pub struct Ceiling {
    pub type_: i32,
    pub sector: usize,
    pub bottomheight: Fixed,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
    pub listed: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Door {
    pub type_: i32,
    pub sector: usize,
    pub topheight: Fixed,
    pub speed: Fixed,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Floor {
    pub type_: i32,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: Fixed,
    pub speed: Fixed,
}

#[derive(Clone, Debug, Default)]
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
    pub type_: i32,
}

#[derive(Clone, Debug, Default)]
pub struct LightFlash {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub maxtime: i32,
    pub mintime: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Strobe {
    pub sector: usize,
    pub count: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub darktime: i32,
    pub brighttime: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

#[derive(Clone, Debug, Default)]
pub struct FireFlicker {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thinker {
    Mobj(usize),
    Mover(usize),
}

#[derive(Clone, Debug, Default)]
pub struct SwitchButton {
    pub line: usize,
    pub where_: i32, // 0 top, 1 middle, 2 bottom
    pub btexture: i32,
    pub btimer: i32,
    pub sector: Option<usize>,
    pub used: bool,
}

/// Everything that belongs to the current level.
#[derive(Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub sector_lines: Vec<usize>,
    pub fake_sector: Sector,
    pub things: Vec<MapThing>,
    pub reject: Vec<u8>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blockmap: Vec<i16>, // whole lump as i16
    pub blocklinks: Vec<Option<usize>>,
    pub mobjs: Vec<Mobj>,
    pub movers: Vec<Option<Mover>>,
    pub thinkers: Vec<Thinker>,
    pub deathmatchstarts: Vec<MapThing>,
    pub itemrespawnque: Vec<(MapThing, i32)>,
    pub bodyque: Vec<usize>,
    pub bodyqueslot: usize,
    pub activeceilings: [Option<usize>; 30],
    pub activeplats: [Option<usize>; 30],
    pub buttons: [SwitchButton; 16],
    pub scrollers: Vec<usize>,
    pub levelstarttic: i32,
    pub leveltimer: bool,
    pub levelcount: i32,
    pub brain_targets: Vec<usize>,
    pub brain_targeton: usize,
    pub sky_flatnum: i32,
}

impl Level {
    #[inline]
    pub fn mo(&self, i: usize) -> &Mobj {
        &self.mobjs[i]
    }
    #[inline]
    pub fn mo_mut(&mut self, i: usize) -> &mut Mobj {
        &mut self.mobjs[i]
    }
    pub fn sector_lines(&self, s: usize) -> &[usize] {
        let sec = &self.sectors[s];
        &self.sector_lines[sec.lines_start..sec.lines_start + sec.linecount]
    }
    pub fn line_side(&self, l: usize, side: usize) -> Option<&Side> {
        let n = self.lines[l].sidenum[side];
        if n < 0 {
            None
        } else {
            self.sides.get(n as usize)
        }
    }
    pub fn seg_backsector(&self, s: &Seg) -> Option<&Sector> {
        match s.backsector {
            None => None,
            Some(FAKE_SECTOR) => Some(&self.fake_sector),
            Some(i) => Some(&self.sectors[i]),
        }
    }
    /// Subsector of a point (chapter 05 §1.3)
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.nodes[nodenum as usize];
            let side = point_on_node_side(x, y, node);
            nodenum = node.children[side];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }
    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize {
        self.subsectors[self.point_in_subsector(x, y)].sector
    }
}

/// Side test for nodes: §1.2 sign shortcut with §1.1 products.
pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        if x <= node.x {
            return (node.dy > 0) as usize;
        }
        return (node.dy < 0) as usize;
    }
    if node.dy == 0 {
        if y <= node.y {
            return (node.dx < 0) as usize;
        }
        return (node.dx > 0) as usize;
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((node.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fmul(node.dy >> FRACBITS, dx);
    let right = fmul(dy, node.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}
