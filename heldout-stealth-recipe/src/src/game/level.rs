//! Map structures and loading (chapter 03 §2).
use crate::fixed::*;
use crate::wad::{rd_i16, rd_u16, Wad};

pub const NO_INDEX: usize = usize::MAX;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex { pub x: Fixed, pub y: Fixed }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlopeType { Horizontal, Vertical, Positive, Negative }

#[derive(Clone, Debug)]
pub struct Line {
    pub v1: usize, pub v2: usize,
    pub dx: Fixed, pub dy: Fixed,
    pub flags: i16, pub special: i16, pub tag: i16,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4], // top, bottom, left, right
    pub slopetype: SlopeType,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}
pub const BOXTOP: usize = 0; pub const BOXBOTTOM: usize = 1; pub const BOXLEFT: usize = 2; pub const BOXRIGHT: usize = 3;

pub const ML_BLOCKING: i16 = 1; pub const ML_BLOCKMONSTERS: i16 = 2; pub const ML_TWOSIDED: i16 = 4;
pub const ML_DONTPEGTOP: i16 = 8; pub const ML_DONTPEGBOTTOM: i16 = 16; pub const ML_SECRET: i16 = 32;
pub const ML_SOUNDBLOCK: i16 = 64; pub const ML_DONTDRAW: i16 = 128; pub const ML_MAPPED: i16 = 256;

#[derive(Clone, Debug)]
pub struct Side {
    pub textureoffset: Fixed, pub rowoffset: Fixed,
    pub toptexture: i32, pub bottomtexture: i32, pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Debug)]
pub struct Sector {
    pub floorheight: Fixed, pub ceilingheight: Fixed,
    pub floorpic: i32, pub ceilingpic: i32,
    pub lightlevel: i16, pub special: i16, pub tag: i16,
    pub soundtraversed: i32,
    pub soundtarget: Option<u32>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    pub thinglist: Option<u32>,
    pub specialdata: Option<usize>, // mover index
    pub lines_start: usize, pub linecount: usize, // into Level::sector_lines
    /// stealth: set while spreading the current shot's noise
    pub noise_reached: bool,
}

#[derive(Clone, Debug)]
pub struct Seg {
    pub v1: usize, pub v2: usize,
    pub offset: Fixed, pub angle: Angle,
    pub sidedef: usize, pub linedef: usize,
    pub frontsector: usize, pub backsector: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Subsector { pub sector: usize, pub numlines: usize, pub firstline: usize }

#[derive(Clone, Debug)]
pub struct Node {
    pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}
pub const NF_SUBSECTOR: u16 = 0x8000;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapThing { pub x: i16, pub y: i16, pub angle: i16, pub typ: i16, pub options: i16 }

/// Static and dynamic map geometry.
pub struct Map {
    pub vertexes: Vec<Vertex>,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    pub sectors: Vec<Sector>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub sector_lines: Vec<usize>,
    pub reject: Vec<u8>,
    pub blockmap: Vec<i16>, // whole lump as i16s (offsets index into this)
    pub bmaporgx: Fixed, pub bmaporgy: Fixed,
    pub bmapwidth: i32, pub bmapheight: i32,
    pub blocklinks: Vec<Option<u32>>,
    /// made-up sector for two-sided segs without a back side (03 §2.5)
    pub dummy_sector: usize,
}

pub struct FlatInfo { pub firstflat: i32 }

/// Callbacks to resolve names to texture and flat numbers (owned by the asset tables).
pub trait NameResolver {
    fn texture_num(&self, name: &[u8]) -> i32;
    fn flat_num(&self, name: &[u8]) -> i32;
}

impl Map {
    pub fn load(wad: &Wad, mapname: &str, res: &dyn NameResolver) -> Map {
        let base = wad.check(mapname).unwrap_or_else(|| crate::fatal(&format!("map {} not found", mapname)));
        let l = |k: usize| wad.data(base + k);
        // vertexes
        let vd = l(4);
        let vertexes: Vec<Vertex> = (0..vd.len() / 4).map(|i| Vertex { x: (rd_i16(vd, i * 4) as i32) << 16, y: (rd_i16(vd, i * 4 + 2) as i32) << 16 }).collect();
        // sectors
        let sd = l(8);
        let mut sectors: Vec<Sector> = (0..sd.len() / 26).map(|i| {
            let o = i * 26;
            Sector {
                floorheight: (rd_i16(sd, o) as i32) << 16, ceilingheight: (rd_i16(sd, o + 2) as i32) << 16,
                floorpic: res.flat_num(&sd[o + 4..o + 12]), ceilingpic: res.flat_num(&sd[o + 12..o + 20]),
                lightlevel: rd_i16(sd, o + 20), special: rd_i16(sd, o + 22), tag: rd_i16(sd, o + 24),
                soundtraversed: 0, soundtarget: None, blockbox: [0; 4], soundorg: (0, 0), validcount: 0, thinglist: None,
                specialdata: None, lines_start: 0, linecount: 0, noise_reached: false,
            }
        }).collect();
        let dummy_sector = sectors.len();
        sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, floorpic: 0, ceilingpic: 0, lightlevel: 0, special: 0, tag: 0,
            soundtraversed: 0, soundtarget: None, blockbox: [0; 4], soundorg: (0, 0), validcount: 0, thinglist: None, specialdata: None,
            lines_start: 0, linecount: 0, noise_reached: false });
        // sides
        let sdd = l(3);
        let sides: Vec<Side> = (0..sdd.len() / 30).map(|i| {
            let o = i * 30;
            Side {
                textureoffset: (rd_i16(sdd, o) as i32) << 16, rowoffset: (rd_i16(sdd, o + 2) as i32) << 16,
                toptexture: res.texture_num(&sdd[o + 4..o + 12]), bottomtexture: res.texture_num(&sdd[o + 12..o + 20]),
                midtexture: res.texture_num(&sdd[o + 20..o + 28]), sector: rd_i16(sdd, o + 28) as u16 as usize,
            }
        }).collect();
        // lines
        let ld = l(2);
        let lines: Vec<Line> = (0..ld.len() / 14).map(|i| {
            let o = i * 14;
            let v1 = rd_u16(ld, o) as usize; let v2 = rd_u16(ld, o + 2) as usize;
            let a = vertexes[v1]; let b = vertexes[v2];
            let dx = b.x.wrapping_sub(a.x); let dy = b.y.wrapping_sub(a.y);
            let slopetype = if dx == 0 { SlopeType::Vertical } else if dy == 0 { SlopeType::Horizontal }
                else if fixed_div(dy, dx) > 0 { SlopeType::Positive } else { SlopeType::Negative };
            let s0 = rd_i16(ld, o + 10) as i32; let s1 = rd_i16(ld, o + 12) as i32;
            if s0 < 0 || s0 as usize >= sides.len() { crate::fatal(&format!("line {} has no front side", i)); }
            let frontsector = sides[s0 as usize].sector;
            let backsector = if s1 != -1 { Some(sides[s1 as usize].sector) } else { None };
            Line { v1, v2, dx, dy, flags: rd_i16(ld, o + 4), special: rd_i16(ld, o + 6), tag: rd_i16(ld, o + 8), sidenum: [s0, s1],
                bbox: [a.y.max(b.y), a.y.min(b.y), a.x.min(b.x), a.x.max(b.x)], slopetype, frontsector, backsector, validcount: 0 }
        }).collect();
        // segs
        let gd = l(5);
        let segs: Vec<Seg> = (0..gd.len() / 12).map(|i| {
            let o = i * 12;
            let linedef = rd_u16(gd, o + 6) as usize;
            let side = rd_i16(gd, o + 8) as usize;
            let ln = &lines[linedef];
            let sn = ln.sidenum[side];
            if sn < 0 { crate::fatal("seg refers to missing side"); }
            let frontsector = sides[sn as usize].sector;
            let backsector = if ln.flags & ML_TWOSIDED != 0 {
                let other = ln.sidenum[side ^ 1];
                if other >= 0 { Some(sides[other as usize].sector) } else { Some(dummy_sector) }
            } else { None };
            Seg { v1: rd_u16(gd, o) as usize, v2: rd_u16(gd, o + 2) as usize, angle: (rd_i16(gd, o + 4) as u16 as u32) << 16,
                offset: (rd_i16(gd, o + 10) as i32) << 16, sidedef: sn as usize, linedef, frontsector, backsector }
        }).collect();
        // subsectors
        let ssd = l(6);
        let subsectors: Vec<Subsector> = (0..ssd.len() / 4).map(|i| {
            let numlines = rd_u16(ssd, i * 4) as usize; let firstline = rd_u16(ssd, i * 4 + 2) as usize;
            Subsector { sector: segs.get(firstline).map(|s| s.frontsector).unwrap_or(0), numlines, firstline }
        }).collect();
        // nodes
        let nd = l(7);
        let nodes: Vec<Node> = (0..nd.len() / 28).map(|i| {
            let o = i * 28;
            let f = |k: usize| (rd_i16(nd, o + k) as i32) << 16;
            Node { x: f(0), y: f(2), dx: f(4), dy: f(6),
                bbox: [[f(8), f(10), f(12), f(14)], [f(16), f(18), f(20), f(22)]],
                children: [rd_u16(nd, o + 24), rd_u16(nd, o + 26)] }
        }).collect();
        // things
        let td = l(1);
        let things: Vec<MapThing> = (0..td.len() / 10).map(|i| {
            let o = i * 10;
            MapThing { x: rd_i16(td, o), y: rd_i16(td, o + 2), angle: rd_i16(td, o + 4), typ: rd_i16(td, o + 6), options: rd_i16(td, o + 8) }
        }).collect();
        // blockmap
        let bd = l(10);
        let blockmap: Vec<i16> = (0..bd.len() / 2).map(|i| rd_i16(bd, i * 2)).collect();
        let bmaporgx = (blockmap[0] as i32) << 16; let bmaporgy = (blockmap[1] as i32) << 16;
        let bmapwidth = blockmap[2] as i32; let bmapheight = blockmap[3] as i32;
        let blocklinks = vec![None; (bmapwidth.max(0) * bmapheight.max(0)) as usize];
        // sector line lists
        let mut sector_lines = Vec::new();
        let nsec = dummy_sector;
        let mut per: Vec<Vec<usize>> = vec![Vec::new(); nsec];
        for (i, ln) in lines.iter().enumerate() {
            per[ln.frontsector].push(i);
            if let Some(b) = ln.backsector { if b != ln.frontsector { per[b].push(i); } }
        }
        for s in 0..nsec {
            sectors[s].lines_start = sector_lines.len();
            sectors[s].linecount = per[s].len();
            sector_lines.extend_from_slice(&per[s]);
            // center and block box
            let (mut west, mut south, mut east, mut north) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
            for &li in &per[s] {
                for v in [lines[li].v1, lines[li].v2] {
                    let p = vertexes[v];
                    if p.x < west { west = p.x } else if p.x > east { east = p.x }
                    if p.y < south { south = p.y } else if p.y > north { north = p.y }
                }
            }
            if per[s].is_empty() { sectors[s].soundorg = (0, 0); } else {
                sectors[s].soundorg = (east.wrapping_add(west) / 2, north.wrapping_add(south) / 2);
            }
            let mut top = (north.wrapping_sub(bmaporgy).wrapping_add(32 << 16)) >> 23;
            if top >= bmapheight { top = bmapheight - 1; }
            let mut bottom = (south.wrapping_sub(bmaporgy).wrapping_sub(32 << 16)) >> 23;
            if bottom < 0 { bottom = 0; }
            let mut right = (east.wrapping_sub(bmaporgx).wrapping_add(32 << 16)) >> 23;
            if right >= bmapwidth { right = bmapwidth - 1; }
            let mut left = (west.wrapping_sub(bmaporgx).wrapping_sub(32 << 16)) >> 23;
            if left < 0 { left = 0; }
            sectors[s].blockbox = [top, bottom, left, right];
        }
        // reject with overflow padding (03 §2.9)
        let mut reject = wad.data(base + 9).to_vec();
        let need = (nsec * nsec + 7) / 8;
        if reject.len() < need {
            let total = sector_lines.len() as u32;
            let mut pad = Vec::new();
            pad.extend_from_slice(&(4 * total + 24).to_le_bytes());
            pad.extend_from_slice(&0u32.to_le_bytes());
            pad.extend_from_slice(&50u32.to_le_bytes());
            pad.extend_from_slice(&0x1D4A11u32.to_le_bytes());
            let mut i = 0;
            while reject.len() < need { reject.push(if i < 16 { pad[i] } else { 0 }); i += 1; }
        }
        Map { vertexes, lines, sides, sectors, segs, subsectors, nodes, things, sector_lines, reject, blockmap, bmaporgx, bmaporgy,
            bmapwidth, bmapheight, blocklinks, dummy_sector }
    }

    /// Number of real sectors (excluding the made-up one).
    pub fn numsectors(&self) -> usize { self.dummy_sector }

    pub fn sector_line(&self, sector: usize, i: usize) -> usize { self.sector_lines[self.sectors[sector].lines_start + i] }

    /// Side test of 05 §1.3 (node side).
    pub fn point_on_node_side(x: Fixed, y: Fixed, n: &Node) -> usize {
        if n.dx == 0 { return if x <= n.x { (n.dy > 0) as usize } else { (n.dy < 0) as usize }; }
        if n.dy == 0 { return if y <= n.y { (n.dx < 0) as usize } else { (n.dx > 0) as usize }; }
        let dx = x.wrapping_sub(n.x); let dy = y.wrapping_sub(n.y);
        if ((n.dy ^ n.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
            return if ((n.dy ^ dx) as u32) & 0x8000_0000 != 0 { 1 } else { 0 };
        }
        let left = fixed_mul(n.dy >> 16, dx);
        let right = fixed_mul(dy, n.dx >> 16);
        if right < left { 0 } else { 1 }
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() { return 0; }
        let mut nodenum = (self.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let n = &self.nodes[nodenum as usize];
            let side = Self::point_on_node_side(x, y, n);
            nodenum = n.children[side];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }
    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize { self.subsectors[self.point_in_subsector(x, y)].sector }
}
