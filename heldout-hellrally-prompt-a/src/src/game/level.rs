//! Level geometry loaded from map lumps.

use crate::assets::Assets;
use crate::fixed::*;
use crate::wad::{name8, rd_i16, rd_u16, Wad};

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
#[allow(dead_code)]
pub const ML_SECRET: i32 = 32;
#[allow(dead_code)]
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
#[allow(dead_code)]
pub const ML_MAPPED: i32 = 256;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SlopeType {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone, Debug)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: usize,
    pub ceilingpic: usize,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub specialdata: Option<usize>,
    pub lines: Vec<usize>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    pub orig_floor: Fixed,
}

#[derive(Clone, Debug)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: usize,
    pub bottomtexture: usize,
    pub midtexture: usize,
    pub sector: usize,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub v1: (Fixed, Fixed),
    pub v2: (Fixed, Fixed),
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4], // top, bottom, left, right
    pub slopetype: SlopeType,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

#[derive(Clone, Debug)]
pub struct Seg {
    pub v1: (Fixed, Fixed),
    pub v2: (Fixed, Fixed),
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

pub const NF_SUBSECTOR: u16 = 0x8000;

#[derive(Clone, Debug)]
pub struct MapThing {
    pub x: i32,
    pub y: i32,
    pub angle: i32,
    pub kind: i32,
    pub options: i32,
}

#[derive(Clone)]
pub struct Level {
    pub name: String,
    pub vertexes: Vec<(Fixed, Fixed)>,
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
    pub blockmap: Vec<Vec<usize>>, // lines per block
    pub reject: Vec<u8>,
}

pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;

impl Level {
    pub fn load(wad: &Wad, assets: &Assets, name: &str) -> Result<Level, String> {
        let base = wad.find(name).ok_or_else(|| format!("map {} not found", name))?;
        let lump = |off: usize| -> &[u8] { &wad.lumps[base + off].data[..] };
        // THINGS
        let d = lump(1);
        let mut things = Vec::new();
        for i in 0..d.len() / 10 {
            let p = i * 10;
            things.push(MapThing {
                x: rd_i16(d, p) as i32,
                y: rd_i16(d, p + 2) as i32,
                angle: rd_i16(d, p + 4) as i32,
                kind: rd_i16(d, p + 6) as i32,
                options: rd_i16(d, p + 8) as i32,
            });
        }
        // VERTEXES
        let d = lump(4);
        let vertexes: Vec<(Fixed, Fixed)> =
            (0..d.len() / 4).map(|i| ((rd_i16(d, i * 4) as i32) << 16, (rd_i16(d, i * 4 + 2) as i32) << 16)).collect();
        // SECTORS
        let d = lump(8);
        let mut sectors = Vec::new();
        for i in 0..d.len() / 26 {
            let p = i * 26;
            let fh = (rd_i16(d, p) as i32) << 16;
            sectors.push(Sector {
                floorheight: fh,
                ceilingheight: (rd_i16(d, p + 2) as i32) << 16,
                floorpic: assets.flat_num(&name8(d, p + 4)),
                ceilingpic: assets.flat_num(&name8(d, p + 12)),
                lightlevel: rd_i16(d, p + 20) as i32,
                special: rd_i16(d, p + 22) as i32,
                tag: rd_i16(d, p + 24) as i32,
                soundtraversed: 0,
                specialdata: None,
                lines: Vec::new(),
                blockbox: [0; 4],
                soundorg: (0, 0),
                validcount: 0,
                orig_floor: fh,
            });
        }
        // SIDEDEFS
        let d = lump(3);
        let mut sides = Vec::new();
        for i in 0..d.len() / 30 {
            let p = i * 30;
            sides.push(Side {
                textureoffset: (rd_i16(d, p) as i32) << 16,
                rowoffset: (rd_i16(d, p + 2) as i32) << 16,
                toptexture: assets.texture_num(&name8(d, p + 4)),
                bottomtexture: assets.texture_num(&name8(d, p + 12)),
                midtexture: assets.texture_num(&name8(d, p + 20)),
                sector: (rd_u16(d, p + 28) as usize).min(sectors.len().saturating_sub(1)),
            });
        }
        // LINEDEFS
        let d = lump(2);
        let mut lines = Vec::new();
        for i in 0..d.len() / 14 {
            let p = i * 14;
            let v1 = vertexes[rd_u16(d, p) as usize];
            let v2 = vertexes[rd_u16(d, p + 2) as usize];
            let s0 = rd_u16(d, p + 10);
            let s1 = rd_u16(d, p + 12);
            let sidenum = [if s0 == 0xffff { -1 } else { s0 as i32 }, if s1 == 0xffff { -1 } else { s1 as i32 }];
            let dx = v2.0 - v1.0;
            let dy = v2.1 - v1.1;
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
            let bbox = [v1.1.max(v2.1), v1.1.min(v2.1), v1.0.min(v2.0), v1.0.max(v2.0)];
            let frontsector = if sidenum[0] >= 0 { sides[sidenum[0] as usize].sector } else { 0 };
            let backsector = if sidenum[1] >= 0 { Some(sides[sidenum[1] as usize].sector) } else { None };
            lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd_i16(d, p + 4) as i32,
                special: rd_i16(d, p + 6) as i32,
                tag: rd_i16(d, p + 8) as i32,
                sidenum,
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // SEGS
        let d = lump(5);
        let mut segs = Vec::new();
        for i in 0..d.len() / 12 {
            let p = i * 12;
            let ld = rd_u16(d, p + 6) as usize;
            let side = rd_i16(d, p + 8) as usize;
            let line = &lines[ld];
            let sidenum = line.sidenum[side & 1];
            let sidedef = if sidenum >= 0 { sidenum as usize } else { line.sidenum[0].max(0) as usize };
            let frontsector = sides[sidedef].sector;
            let backsector = if line.flags & ML_TWOSIDED != 0 {
                let o = line.sidenum[(side ^ 1) & 1];
                if o >= 0 {
                    Some(sides[o as usize].sector)
                } else {
                    None
                }
            } else {
                None
            };
            segs.push(Seg {
                v1: vertexes[rd_u16(d, p) as usize],
                v2: vertexes[rd_u16(d, p + 2) as usize],
                angle: ((rd_i16(d, p + 4) as i32) << 16) as u32,
                linedef: ld,
                offset: (rd_i16(d, p + 10) as i32) << 16,
                sidedef,
                frontsector,
                backsector,
            });
        }
        // SSECTORS
        let d = lump(6);
        let mut subsectors = Vec::new();
        for i in 0..d.len() / 4 {
            let numlines = rd_u16(d, i * 4) as usize;
            let firstline = rd_u16(d, i * 4 + 2) as usize;
            let sector = if firstline < segs.len() { segs[firstline].frontsector } else { 0 };
            subsectors.push(Subsector { sector, numlines, firstline });
        }
        // NODES
        let d = lump(7);
        let mut nodes = Vec::new();
        for i in 0..d.len() / 28 {
            let p = i * 28;
            let mut bbox = [[0; 4]; 2];
            for j in 0..2 {
                for k in 0..4 {
                    bbox[j][k] = (rd_i16(d, p + 8 + j * 8 + k * 2) as i32) << 16;
                }
            }
            nodes.push(Node {
                x: (rd_i16(d, p) as i32) << 16,
                y: (rd_i16(d, p + 2) as i32) << 16,
                dx: (rd_i16(d, p + 4) as i32) << 16,
                dy: (rd_i16(d, p + 6) as i32) << 16,
                bbox,
                children: [rd_u16(d, p + 24), rd_u16(d, p + 26)],
            });
        }
        // BLOCKMAP
        let d = lump(10);
        let bmaporgx = (rd_i16(d, 0) as i32) << 16;
        let bmaporgy = (rd_i16(d, 2) as i32) << 16;
        let bmapwidth = rd_i16(d, 4) as i32;
        let bmapheight = rd_i16(d, 6) as i32;
        let mut blockmap = Vec::with_capacity((bmapwidth * bmapheight) as usize);
        for i in 0..(bmapwidth * bmapheight) as usize {
            let off = rd_u16(d, 8 + i * 2) as usize * 2;
            let mut list = Vec::new();
            let mut p = off + 2; // skip leading 0
            while p + 1 < d.len() {
                let v = rd_u16(d, p);
                if v == 0xffff {
                    break;
                }
                if (v as usize) < lines.len() {
                    list.push(v as usize);
                }
                p += 2;
            }
            blockmap.push(list);
        }
        let reject = lump(9).to_vec();
        let mut lv = Level {
            name: name.to_string(),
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
            blockmap,
            reject,
        };
        lv.group_lines();
        Ok(lv)
    }

    fn group_lines(&mut self) {
        for (i, l) in self.lines.iter().enumerate() {
            self.sectors[l.frontsector].lines.push(i);
            if let Some(b) = l.backsector {
                if b != l.frontsector {
                    self.sectors[b].lines.push(i);
                }
            }
        }
        for s in self.sectors.iter_mut() {
            let mut bb = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for &li in &s.lines {
                let l = &self.lines[li];
                for v in [l.v1, l.v2] {
                    bb[BOXTOP] = bb[BOXTOP].max(v.1);
                    bb[BOXBOTTOM] = bb[BOXBOTTOM].min(v.1);
                    bb[BOXLEFT] = bb[BOXLEFT].min(v.0);
                    bb[BOXRIGHT] = bb[BOXRIGHT].max(v.0);
                }
            }
            if s.lines.is_empty() {
                bb = [0; 4];
            }
            s.soundorg = ((bb[BOXRIGHT] / 2).wrapping_add(bb[BOXLEFT] / 2), (bb[BOXTOP] / 2).wrapping_add(bb[BOXBOTTOM] / 2));
            let clampb = |v: i32| v;
            s.blockbox = [
                clampb((bb[BOXTOP] - self.bmaporgy + (32 << 16)) >> MAPBLOCKSHIFT).min(self.bmapheight - 1),
                clampb((bb[BOXBOTTOM] - self.bmaporgy - (32 << 16)) >> MAPBLOCKSHIFT).max(0),
                clampb((bb[BOXLEFT] - self.bmaporgx - (32 << 16)) >> MAPBLOCKSHIFT).max(0),
                clampb((bb[BOXRIGHT] - self.bmaporgx + (32 << 16)) >> MAPBLOCKSHIFT).min(self.bmapwidth - 1),
            ];
        }
    }

    /// R_PointInSubsector
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() as u16 - 1;
        while n & NF_SUBSECTOR == 0 {
            let node = &self.nodes[n as usize];
            let side = point_on_node_side(x, y, node);
            n = node.children[side];
        }
        (n & !NF_SUBSECTOR) as usize
    }

    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize {
        self.subsectors[self.point_in_subsector(x, y)].sector
    }

    pub fn line_side(&self, line: usize, s: usize) -> Option<&Side> {
        let n = self.lines[line].sidenum[s];
        if n >= 0 {
            Some(&self.sides[n as usize])
        } else {
            None
        }
    }
}

pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    if node.dx == 0 {
        return if x <= node.x { (node.dy > 0) as usize } else { (node.dy < 0) as usize };
    }
    if node.dy == 0 {
        return if y <= node.y { (node.dx < 0) as usize } else { (node.dx > 0) as usize };
    }
    let dx = x - node.x;
    let dy = y - node.y;
    if ((node.dy ^ node.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
        if ((node.dy ^ dx) as u32) & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(node.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, node.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

/// P_PointOnLineSide
pub fn point_on_line_side(x: Fixed, y: Fixed, l: &Line) -> usize {
    if l.dx == 0 {
        return if x <= l.v1.0 { (l.dy > 0) as usize } else { (l.dy < 0) as usize };
    }
    if l.dy == 0 {
        return if y <= l.v1.1 { (l.dx < 0) as usize } else { (l.dx > 0) as usize };
    }
    let dx = x - l.v1.0;
    let dy = y - l.v1.1;
    let left = fixed_mul(l.dy >> FRACBITS, dx);
    let right = fixed_mul(dy, l.dx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

/// P_BoxOnLineSide: 0 front, 1 back, -1 both
pub fn box_on_line_side(tmbox: &[Fixed; 4], ld: &Line) -> i32 {
    let (p1, p2);
    match ld.slopetype {
        SlopeType::Horizontal => {
            let mut a = (tmbox[BOXTOP] > ld.v1.1) as i32;
            let mut b = (tmbox[BOXBOTTOM] > ld.v1.1) as i32;
            if ld.dx < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        SlopeType::Vertical => {
            let mut a = (tmbox[BOXRIGHT] < ld.v1.0) as i32;
            let mut b = (tmbox[BOXLEFT] < ld.v1.0) as i32;
            if ld.dy < 0 {
                a ^= 1;
                b ^= 1;
            }
            p1 = a;
            p2 = b;
        }
        SlopeType::Positive => {
            p1 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], ld) as i32;
            p2 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], ld) as i32;
        }
        SlopeType::Negative => {
            p1 = point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], ld) as i32;
            p2 = point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], ld) as i32;
        }
    }
    if p1 == p2 {
        p1
    } else {
        -1
    }
}
