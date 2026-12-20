//! The map data of a level and loading it from the WAD (P_SetupLevel's data part).

use super::fixed::*;
use crate::wad::Wad;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const NF_SUBSECTOR: u16 = 0x8000;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MAPBLOCKUNITS: i32 = 128;
pub const MAPBLOCKSIZE: i32 = MAPBLOCKUNITS * FRACUNIT;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone, Debug, Default)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<u32>,
    /// in map block units
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    /// thinker id of the moving floor/ceiling/door/plat
    pub specialdata: Option<usize>,
    pub lines: Vec<usize>,
    /// bounding box of the sector in map units (fixed)
    pub bbox: [Fixed; 4],
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlopeType {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone, Debug)]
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
    pub slopetype: SlopeType,
    pub frontsector: Option<usize>,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub side: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub kind: i16,
    pub options: i16,
}

#[derive(Clone, Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub reject: Vec<u8>,
    /// the name of the map lump, e.g. "E1M1"
    pub name: String,
}

fn i16_at(d: &[u8], o: usize) -> i16 {
    if o + 2 > d.len() {
        return 0;
    }
    i16::from_le_bytes([d[o], d[o + 1]])
}
fn u16_at(d: &[u8], o: usize) -> u16 {
    i16_at(d, o) as u16
}

/// Texture and flat names, to turn names of the map into numbers.
#[derive(Clone, Default)]
pub struct TextureNames {
    pub textures: Vec<String>,
    pub flats: Vec<String>,
    /// lump numbers of the flats
    pub flat_lumps: Vec<usize>,
    pub texture_heights: Vec<i32>,
    pub texture_widths: Vec<i32>,
}

impl TextureNames {
    pub fn load(wad: &Wad) -> TextureNames {
        let mut t = TextureNames::default();
        for lname in ["TEXTURE1", "TEXTURE2"] {
            if let Some(d) = wad.get(lname) {
                let n = i32::from_le_bytes(d[0..4].try_into().unwrap()) as usize;
                for i in 0..n {
                    let off = i32::from_le_bytes(d[4 + 4 * i..8 + 4 * i].try_into().unwrap()) as usize;
                    t.textures.push(crate::wad::lump_name(&d[off..off + 8]));
                    t.texture_widths.push(i16_at(d, off + 12) as i32);
                    t.texture_heights.push(i16_at(d, off + 14) as i32);
                }
            }
        }
        for i in wad.range("F_START", "F_END") {
            t.flats.push(wad.lumps[i].name.clone());
            t.flat_lumps.push(i);
        }
        t
    }
    pub fn texture_num(&self, name: &str) -> i32 {
        if name.starts_with('-') {
            return 0;
        }
        let up = name.to_ascii_uppercase();
        self.textures.iter().position(|n| *n == up).map(|p| p as i32).unwrap_or(0)
    }
    pub fn check_texture_num(&self, name: &str) -> i32 {
        if name.starts_with('-') {
            return 0;
        }
        let up = name.to_ascii_uppercase();
        self.textures.iter().position(|n| *n == up).map(|p| p as i32).unwrap_or(-1)
    }
    pub fn flat_num(&self, name: &str) -> i32 {
        let up = name.to_ascii_uppercase();
        // the last one of that name wins
        self.flats.iter().rposition(|n| *n == up).map(|p| p as i32).unwrap_or(-1)
    }
}

impl Level {
    pub fn load(wad: &Wad, mapname: &str, tex: &TextureNames) -> Result<Level, String> {
        let base = wad.num(mapname).ok_or_else(|| format!("map {} not found", mapname))?;
        let lump = |o: usize| &wad.lumps[base + o].data[..];
        let mut lv = Level { name: mapname.to_string(), ..Default::default() };

        let d = lump(4);
        for i in 0..d.len() / 4 {
            lv.vertexes.push(Vertex { x: (i16_at(d, 4 * i) as i32) << 16, y: (i16_at(d, 4 * i + 2) as i32) << 16 });
        }
        let d = lump(8);
        for i in 0..d.len() / 26 {
            let o = 26 * i;
            let name = |p: usize| crate::wad::lump_name(&d[o + p..o + p + 8]);
            lv.sectors.push(Sector {
                floorheight: (i16_at(d, o) as i32) << 16,
                ceilingheight: (i16_at(d, o + 2) as i32) << 16,
                floorpic: tex.flat_num(&name(4)).max(0),
                ceilingpic: tex.flat_num(&name(12)).max(0),
                lightlevel: i16_at(d, o + 20) as i32,
                special: i16_at(d, o + 22) as i32,
                tag: i16_at(d, o + 24) as i32,
                ..Default::default()
            });
        }
        let d = lump(3);
        for i in 0..d.len() / 30 {
            let o = 30 * i;
            let name = |p: usize| crate::wad::lump_name(&d[o + p..o + p + 8]);
            lv.sides.push(Side {
                textureoffset: (i16_at(d, o) as i32) << 16,
                rowoffset: (i16_at(d, o + 2) as i32) << 16,
                toptexture: tex.texture_num(&name(4)),
                bottomtexture: tex.texture_num(&name(12)),
                midtexture: tex.texture_num(&name(20)),
                sector: (i16_at(d, o + 28) as u16 as usize).min(lv.sectors.len().saturating_sub(1)),
            });
        }
        let d = lump(2);
        for i in 0..d.len() / 14 {
            let o = 14 * i;
            let v1 = u16_at(d, o) as usize;
            let v2 = u16_at(d, o + 2) as usize;
            let a = lv.vertexes[v1];
            let b = lv.vertexes[v2];
            let dx = b.x - a.x;
            let dy = b.y - a.y;
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
            let s0 = i16_at(d, o + 10) as i32;
            let s1 = i16_at(d, o + 12) as i32;
            let bbox = [a.y.max(b.y), a.y.min(b.y), a.x.min(b.x), a.x.max(b.x)];
            let frontsector = if s0 >= 0 { Some(lv.sides[s0 as usize].sector) } else { None };
            let backsector = if s1 >= 0 { Some(lv.sides[s1 as usize].sector) } else { None };
            lv.lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: i16_at(d, o + 4) as i32,
                special: i16_at(d, o + 6) as i32,
                tag: i16_at(d, o + 8) as i32,
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        let d = lump(6);
        for i in 0..d.len() / 4 {
            lv.subsectors.push(Subsector {
                numlines: u16_at(d, 4 * i) as usize,
                firstline: u16_at(d, 4 * i + 2) as usize,
                sector: 0,
            });
        }
        let d = lump(7);
        for i in 0..d.len() / 28 {
            let o = 28 * i;
            let mut n = Node {
                x: (i16_at(d, o) as i32) << 16,
                y: (i16_at(d, o + 2) as i32) << 16,
                dx: (i16_at(d, o + 4) as i32) << 16,
                dy: (i16_at(d, o + 6) as i32) << 16,
                ..Default::default()
            };
            for j in 0..2 {
                n.children[j] = u16_at(d, o + 24 + 2 * j);
                for k in 0..4 {
                    n.bbox[j][k] = (i16_at(d, o + 8 + 8 * j + 2 * k) as i32) << 16;
                }
            }
            lv.nodes.push(n);
        }
        let d = lump(5);
        for i in 0..d.len() / 12 {
            let o = 12 * i;
            let linedef = u16_at(d, o + 6) as usize;
            let side = u16_at(d, o + 8) as usize & 1;
            let ldef = &lv.lines[linedef];
            let sidedef = ldef.sidenum[side].max(0) as usize;
            let frontsector = lv.sides[sidedef].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 && ldef.sidenum[side ^ 1] >= 0 {
                Some(lv.sides[ldef.sidenum[side ^ 1] as usize].sector)
            } else {
                None
            };
            lv.segs.push(Seg {
                v1: u16_at(d, o) as usize,
                v2: u16_at(d, o + 2) as usize,
                angle: (i16_at(d, o + 4) as i32 as u32) << 16,
                linedef,
                side,
                offset: (i16_at(d, o + 10) as i32) << 16,
                sidedef,
                frontsector,
                backsector,
            });
        }
        let d = lump(1);
        for i in 0..d.len() / 10 {
            let o = 10 * i;
            lv.things.push(MapThing {
                x: i16_at(d, o),
                y: i16_at(d, o + 2),
                angle: i16_at(d, o + 4),
                kind: i16_at(d, o + 6),
                options: i16_at(d, o + 8),
            });
        }
        let d = lump(10);
        lv.blockmap = (0..d.len() / 2).map(|i| i16_at(d, 2 * i)).collect();
        if lv.blockmap.len() >= 4 {
            lv.bmaporgx = (lv.blockmap[0] as i32) << 16;
            lv.bmaporgy = (lv.blockmap[1] as i32) << 16;
            lv.bmapwidth = lv.blockmap[2] as i32;
            lv.bmapheight = lv.blockmap[3] as i32;
        }
        lv.reject = lump(9).to_vec();

        // group lines: subsector sectors, sector line lists, boxes, sound origins
        for ss in lv.subsectors.iter_mut() {
            let seg = &lv.segs[ss.firstline.min(lv.segs.len() - 1)];
            ss.sector = lv.sides[seg.sidedef].sector;
        }
        for (i, l) in lv.lines.iter().enumerate() {
            if let Some(f) = l.frontsector {
                lv.sectors[f].lines.push(i);
            }
            if let Some(b) = l.backsector {
                if Some(b) != l.frontsector {
                    lv.sectors[b].lines.push(i);
                }
            }
        }
        for s in lv.sectors.iter_mut() {
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for &li in &s.lines {
                let l = &lv.lines[li];
                for v in [l.v1, l.v2] {
                    let p = lv.vertexes[v];
                    bbox[BOXTOP] = bbox[BOXTOP].max(p.y);
                    bbox[BOXBOTTOM] = bbox[BOXBOTTOM].min(p.y);
                    bbox[BOXLEFT] = bbox[BOXLEFT].min(p.x);
                    bbox[BOXRIGHT] = bbox[BOXRIGHT].max(p.x);
                }
            }
            if s.lines.is_empty() {
                bbox = [0; 4];
            }
            s.bbox = bbox;
            s.soundorg = ((bbox[BOXRIGHT] / 2).wrapping_add(bbox[BOXLEFT] / 2), (bbox[BOXTOP] / 2).wrapping_add(bbox[BOXBOTTOM] / 2));
            let maxrad = super::MAXRADIUS;
            let mut block = (bbox[BOXTOP] - lv.bmaporgy + maxrad) >> MAPBLOCKSHIFT;
            block = if block >= lv.bmapheight { lv.bmapheight - 1 } else { block };
            s.blockbox[BOXTOP] = block;
            block = (bbox[BOXBOTTOM] - lv.bmaporgy - maxrad) >> MAPBLOCKSHIFT;
            s.blockbox[BOXBOTTOM] = if block < 0 { 0 } else { block };
            block = (bbox[BOXRIGHT] - lv.bmaporgx + maxrad) >> MAPBLOCKSHIFT;
            s.blockbox[BOXRIGHT] = if block >= lv.bmapwidth { lv.bmapwidth - 1 } else { block };
            block = (bbox[BOXLEFT] - lv.bmaporgx - maxrad) >> MAPBLOCKSHIFT;
            s.blockbox[BOXLEFT] = if block < 0 { 0 } else { block };
        }
        Ok(lv)
    }

    /// R_PointInSubsector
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

    pub fn line_v1(&self, l: usize) -> Vertex {
        self.vertexes[self.lines[l].v1]
    }
    pub fn line_v2(&self, l: usize) -> Vertex {
        self.vertexes[self.lines[l].v2]
    }
}

/// R_PointOnSide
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
    if (node.dy ^ node.dx ^ dx ^ dy) as u32 & 0x8000_0000 != 0 {
        if (node.dy ^ dx) as u32 & 0x8000_0000 != 0 {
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
