//! Map data structures and loading (P_SetupLevel minus the things).
use crate::assets::Assets;
use crate::tables::*;
use crate::wad::{name8, rd16, rdu16, Wad};

#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: usize,
    pub ceilingpic: usize,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<usize>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    pub thinglist: Vec<usize>, // mobj ids; iterate newest first (reverse)
    pub specialdata: Option<usize>,
    pub lines: Vec<usize>,
}

#[derive(Clone, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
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

#[derive(Clone, Copy, PartialEq, Eq, Default)]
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

#[derive(Clone, Default)]
pub struct Line {
    pub v1: Vertex,
    pub v2: Vertex,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: SlopeType,
    pub frontsector: Option<usize>,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub side: usize,
    pub linedef: usize,
    pub frontsector: usize,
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

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub typ: i16,
    pub options: i16,
}

pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blockmap_lines: Vec<Vec<usize>>, // per block, line numbers in order (without leading 0)
    pub blocklinks: Vec<Vec<usize>>,     // per block, mobj ids (iterate reversed)
    pub reject: Vec<u8>,
}

pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAPBLOCKUNITS: i32 = 128;

impl Level {
    pub fn load(wad: &Wad, assets: &Assets, mapname: &str) -> Result<Level, String> {
        let base = wad.find(mapname).ok_or_else(|| format!("map {} not found", mapname))?;
        let lump = |o: usize| wad.lump(base + o);
        let vd = lump(4);
        let vertexes: Vec<Vertex> =
            (0..vd.len() / 4).map(|i| Vertex { x: (rd16(vd, 4 * i) as i32) << 16, y: (rd16(vd, 4 * i + 2) as i32) << 16 }).collect();
        let sd = lump(8);
        let mut sectors: Vec<Sector> = (0..sd.len() / 26)
            .map(|i| {
                let o = 26 * i;
                Sector {
                    floorheight: (rd16(sd, o) as i32) << 16,
                    ceilingheight: (rd16(sd, o + 2) as i32) << 16,
                    floorpic: assets.flat_num(&name8(&sd[o + 4..o + 12])),
                    ceilingpic: assets.flat_num(&name8(&sd[o + 12..o + 20])),
                    lightlevel: rd16(sd, o + 20) as i32,
                    special: rd16(sd, o + 22) as i32,
                    tag: rd16(sd, o + 24) as i32,
                    ..Default::default()
                }
            })
            .collect();
        let sdd = lump(3);
        let sides: Vec<Side> = (0..sdd.len() / 30)
            .map(|i| {
                let o = 30 * i;
                Side {
                    textureoffset: (rd16(sdd, o) as i32) << 16,
                    rowoffset: (rd16(sdd, o + 2) as i32) << 16,
                    toptexture: assets.texture_num(&name8(&sdd[o + 4..o + 12])),
                    bottomtexture: assets.texture_num(&name8(&sdd[o + 12..o + 20])),
                    midtexture: assets.texture_num(&name8(&sdd[o + 20..o + 28])),
                    sector: (rd16(sdd, o + 28) as u16 as usize).min(sectors.len().saturating_sub(1)),
                }
            })
            .collect();
        let ld = lump(2);
        let mut lines: Vec<Line> = (0..ld.len() / 14)
            .map(|i| {
                let o = 14 * i;
                let v1 = vertexes[rdu16(ld, o) as usize];
                let v2 = vertexes[rdu16(ld, o + 2) as usize];
                let dx = v2.x - v1.x;
                let dy = v2.y - v1.y;
                let slopetype = if dx == 0 {
                    SlopeType::Vertical
                } else if dy == 0 {
                    SlopeType::Horizontal
                } else if fixed_div(dy, dx) > 0 {
                    SlopeType::Positive
                } else {
                    SlopeType::Negative
                };
                let s0 = rd16(ld, o + 10) as i32;
                let s1 = rd16(ld, o + 12) as i32;
                Line {
                    v1,
                    v2,
                    dx,
                    dy,
                    flags: rd16(ld, o + 4) as i32,
                    special: rd16(ld, o + 6) as i32,
                    tag: rd16(ld, o + 8) as i32,
                    sidenum: [s0, s1],
                    bbox: [v1.y.max(v2.y), v1.y.min(v2.y), v1.x.min(v2.x), v1.x.max(v2.x)],
                    slopetype,
                    frontsector: if s0 >= 0 && (s0 as usize) < sides.len() { Some(sides[s0 as usize].sector) } else { None },
                    backsector: if s1 >= 0 && (s1 as usize) < sides.len() { Some(sides[s1 as usize].sector) } else { None },
                    validcount: 0,
                }
            })
            .collect();
        let ssd = lump(6);
        let segd = lump(5);
        let segs: Vec<Seg> = (0..segd.len() / 12)
            .map(|i| {
                let o = 12 * i;
                let linedef = rdu16(segd, o + 6) as usize;
                let side = rd16(segd, o + 8) as usize & 1;
                let l = &lines[linedef];
                let frontsector = sides[l.sidenum[side] as usize].sector;
                let backsector = if l.flags & ML_TWOSIDED != 0 && l.sidenum[side ^ 1] >= 0 {
                    Some(sides[l.sidenum[side ^ 1] as usize].sector)
                } else {
                    None
                };
                Seg {
                    v1: vertexes[rdu16(segd, o) as usize],
                    v2: vertexes[rdu16(segd, o + 2) as usize],
                    angle: ((rd16(segd, o + 4) as i32) << 16) as u32,
                    linedef,
                    side,
                    offset: (rd16(segd, o + 10) as i32) << 16,
                    frontsector,
                    backsector,
                }
            })
            .collect();
        let subsectors: Vec<Subsector> = (0..ssd.len() / 4)
            .map(|i| {
                let first = rdu16(ssd, 4 * i + 2) as usize;
                Subsector { numlines: rdu16(ssd, 4 * i) as usize, firstline: first, sector: segs[first].frontsector }
            })
            .collect();
        let nd = lump(7);
        let nodes: Vec<Node> = (0..nd.len() / 28)
            .map(|i| {
                let o = 28 * i;
                let mut bbox = [[0; 4]; 2];
                for j in 0..2 {
                    for k in 0..4 {
                        bbox[j][k] = (rd16(nd, o + 8 + j * 8 + k * 2) as i32) << 16;
                    }
                }
                Node {
                    x: (rd16(nd, o) as i32) << 16,
                    y: (rd16(nd, o + 2) as i32) << 16,
                    dx: (rd16(nd, o + 4) as i32) << 16,
                    dy: (rd16(nd, o + 6) as i32) << 16,
                    bbox,
                    children: [rdu16(nd, o + 24), rdu16(nd, o + 26)],
                }
            })
            .collect();
        let td = lump(1);
        let things: Vec<MapThing> = (0..td.len() / 10)
            .map(|i| {
                let o = 10 * i;
                MapThing { x: rd16(td, o), y: rd16(td, o + 2), angle: rd16(td, o + 4), typ: rd16(td, o + 6), options: rd16(td, o + 8) }
            })
            .collect();
        let bd = lump(10);
        let bmaporgx = (rd16(bd, 0) as i32) << 16;
        let bmaporgy = (rd16(bd, 2) as i32) << 16;
        let bmapwidth = rd16(bd, 4) as i32;
        let bmapheight = rd16(bd, 6) as i32;
        let nb = (bmapwidth * bmapheight) as usize;
        let mut blockmap_lines = Vec::with_capacity(nb);
        for b in 0..nb {
            let mut off = rdu16(bd, 8 + 2 * b) as usize * 2;
            let mut v = Vec::new();
            // the leading 0 is iterated as line 0, as in the original
            while off + 1 < bd.len() {
                let l = rd16(bd, off);
                if l == -1 {
                    break;
                }
                if (l as u16 as usize) < lines.len() {
                    v.push(l as u16 as usize);
                }
                off += 2;
            }
            blockmap_lines.push(v);
        }
        let reject = lump(9).to_vec();
        // group lines
        for (i, l) in lines.iter().enumerate() {
            if let Some(f) = l.frontsector {
                sectors[f].lines.push(i);
            }
            if let Some(b) = l.backsector {
                if Some(b) != l.frontsector {
                    sectors[b].lines.push(i);
                }
            }
        }
        for s in sectors.iter_mut() {
            let mut bb = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for &li in &s.lines {
                for v in [lines[li].v1, lines[li].v2] {
                    bb[BOXTOP] = bb[BOXTOP].max(v.y);
                    bb[BOXBOTTOM] = bb[BOXBOTTOM].min(v.y);
                    bb[BOXLEFT] = bb[BOXLEFT].min(v.x);
                    bb[BOXRIGHT] = bb[BOXRIGHT].max(v.x);
                }
            }
            if s.lines.is_empty() {
                bb = [0; 4];
            }
            s.soundorg = ((bb[BOXRIGHT] / 2).wrapping_add(bb[BOXLEFT] / 2), (bb[BOXTOP] / 2).wrapping_add(bb[BOXBOTTOM] / 2));
            let clampb = |v: i32, hi: i32| v.clamp(0, (hi - 1).max(0));
            s.blockbox[BOXTOP] = clampb((bb[BOXTOP] - bmaporgy + 32 * FRACUNIT) >> MAPBLOCKSHIFT, bmapheight);
            s.blockbox[BOXBOTTOM] = clampb((bb[BOXBOTTOM] - bmaporgy - 32 * FRACUNIT) >> MAPBLOCKSHIFT, bmapheight);
            s.blockbox[BOXRIGHT] = clampb((bb[BOXRIGHT] - bmaporgx + 32 * FRACUNIT) >> MAPBLOCKSHIFT, bmapwidth);
            s.blockbox[BOXLEFT] = clampb((bb[BOXLEFT] - bmaporgx - 32 * FRACUNIT) >> MAPBLOCKSHIFT, bmapwidth);
        }
        for l in lines.iter_mut() {
            l.validcount = 0;
        }
        Ok(Level {
            vertexes,
            sectors,
            sides,
            lines,
            segs,
            subsectors,
            nodes,
            things,
            bmaporgx,
            bmaporgy,
            bmapwidth,
            bmapheight,
            blockmap_lines,
            blocklinks: vec![Vec::new(); nb],
            reject,
        })
    }

    /// R_PointOnSide for a node
    pub fn point_on_side(x: Fixed, y: Fixed, node: &Node) -> usize {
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
        if (node.dy ^ node.dx ^ dx ^ dy) as u32 & 0x8000_0000 != 0 {
            if (node.dy ^ dx) as u32 & 0x8000_0000 != 0 {
                return 1;
            }
            return 0;
        }
        let left = fixed_mul(node.dy >> FRACBITS, dx);
        let right = fixed_mul(dy, node.dx >> FRACBITS);
        if right < left { 0 } else { 1 }
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() - 1;
        loop {
            let node = &self.nodes[n];
            let side = Self::point_on_side(x, y, node);
            let c = node.children[side];
            if c & NF_SUBSECTOR != 0 {
                return (c & !NF_SUBSECTOR) as usize;
            }
            n = c as usize;
        }
    }
    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize {
        self.subsectors[self.point_in_subsector(x, y)].sector
    }
    pub fn side_of_line(&self, line: usize, side: usize) -> Option<&Side> {
        let s = self.lines[line].sidenum[side];
        if s < 0 { None } else { self.sides.get(s as usize) }
    }
}
