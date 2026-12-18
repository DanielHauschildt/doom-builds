//! Map data and loading (chapter 03 §2).
use super::assets::Assets;
use super::types::*;
use super::wad::*;
use super::fixed::*;
use super::MobjId;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;

#[derive(Clone, Copy, Debug, Default)]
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
    pub soundtarget: Option<MobjId>,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<MobjId>,
    pub specialdata: Option<usize>,
    pub lines_start: usize,
    pub linecount: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SlopeType {
    #[default]
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone, Debug, Default)]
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
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub side: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Debug, Default)]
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
    pub ty: i16,
    pub options: i16,
}

#[derive(Clone, Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub linebuffer: Vec<usize>,
    pub blockmaplump: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<MobjId>>,
    pub reject: Vec<u8>,
    pub things: Vec<MapThing>,
    pub mapname: String,
}

fn fatal(s: &str) -> ! {
    crate::game::fatal(s)
}

impl Level {
    pub fn load(wad: &Wad, assets: &Assets, lumpnum: usize) -> Level {
        let mut lv = Level::default();
        lv.mapname = wad.lumps[lumpnum].name_str();
        // vertexes
        let d = wad.lump(lumpnum + 4);
        for i in 0..d.len() / 4 {
            lv.vertexes.push(Vertex { x: (rd_i16(d, i * 4) as i32) << FRACBITS, y: (rd_i16(d, i * 4 + 2) as i32) << FRACBITS });
        }
        // sectors
        let d = wad.lump(lumpnum + 8);
        for i in 0..d.len() / 26 {
            let o = i * 26;
            lv.sectors.push(Sector {
                floorheight: (rd_i16(d, o) as i32) << FRACBITS,
                ceilingheight: (rd_i16(d, o + 2) as i32) << FRACBITS,
                floorpic: assets.flat_num8(wad, &name8_bytes(&d[o + 4..o + 12])),
                ceilingpic: assets.flat_num8(wad, &name8_bytes(&d[o + 12..o + 20])),
                lightlevel: rd_i16(d, o + 20) as i32,
                special: rd_i16(d, o + 22) as i32,
                tag: rd_i16(d, o + 24) as i32,
                ..Default::default()
            });
        }
        lv.numsectors = lv.sectors.len();
        // the made-up sector for two-sided segs without a back side
        lv.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() });
        // sides
        let d = wad.lump(lumpnum + 3);
        for i in 0..d.len() / 30 {
            let o = i * 30;
            let sector = rd_i16(d, o + 28) as i32;
            lv.sides.push(Side {
                textureoffset: (rd_i16(d, o) as i32) << FRACBITS,
                rowoffset: (rd_i16(d, o + 2) as i32) << FRACBITS,
                toptexture: assets.texture_num(&name8_bytes(&d[o + 4..o + 12])),
                bottomtexture: assets.texture_num(&name8_bytes(&d[o + 12..o + 20])),
                midtexture: assets.texture_num(&name8_bytes(&d[o + 20..o + 28])),
                sector: if sector >= 0 && (sector as usize) < lv.numsectors { sector as usize } else { 0 },
            });
        }
        // lines
        let d = wad.lump(lumpnum + 2);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = lv.vertexes[rd_u16(d, o) as usize % lv.vertexes.len().max(1)];
            let v2 = lv.vertexes[rd_u16(d, o + 2) as usize % lv.vertexes.len().max(1)];
            let dx = v2.x.wrapping_sub(v1.x);
            let dy = v2.y.wrapping_sub(v1.y);
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
            let s0 = rd_i16(d, o + 10) as i32;
            let s1 = rd_i16(d, o + 12) as i32;
            let mut bbox = [0; 4];
            if v1.x < v2.x {
                bbox[BOXLEFT] = v1.x;
                bbox[BOXRIGHT] = v2.x;
            } else {
                bbox[BOXLEFT] = v2.x;
                bbox[BOXRIGHT] = v1.x;
            }
            if v1.y < v2.y {
                bbox[BOXBOTTOM] = v1.y;
                bbox[BOXTOP] = v2.y;
            } else {
                bbox[BOXBOTTOM] = v2.y;
                bbox[BOXTOP] = v1.y;
            }
            if s0 == -1 || s0 as usize >= lv.sides.len() {
                fatal(&format!("line {} has no front side", i));
            }
            let frontsector = lv.sides[s0 as usize].sector;
            let backsector = if s1 != -1 && (s1 as usize) < lv.sides.len() { Some(lv.sides[s1 as usize].sector) } else { None };
            lv.lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd_i16(d, o + 4) as i32 & 0xffff,
                special: rd_i16(d, o + 6) as i32,
                tag: rd_i16(d, o + 8) as i32,
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // subsectors
        let d = wad.lump(lumpnum + 6);
        for i in 0..d.len() / 4 {
            lv.subsectors.push(Subsector { sector: 0, numlines: rd_u16(d, i * 4) as usize, firstline: rd_u16(d, i * 4 + 2) as usize });
        }
        // nodes
        let d = wad.lump(lumpnum + 7);
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut n = Node {
                x: (rd_i16(d, o) as i32) << FRACBITS,
                y: (rd_i16(d, o + 2) as i32) << FRACBITS,
                dx: (rd_i16(d, o + 4) as i32) << FRACBITS,
                dy: (rd_i16(d, o + 6) as i32) << FRACBITS,
                ..Default::default()
            };
            for j in 0..2 {
                for k in 0..4 {
                    n.bbox[j][k] = (rd_i16(d, o + 8 + j * 8 + k * 2) as i32) << FRACBITS;
                }
                n.children[j] = rd_u16(d, o + 24 + j * 2);
            }
            lv.nodes.push(n);
        }
        // segs
        let d = wad.lump(lumpnum + 5);
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let v1 = lv.vertexes[rd_u16(d, o) as usize % lv.vertexes.len().max(1)];
            let v2 = lv.vertexes[rd_u16(d, o + 2) as usize % lv.vertexes.len().max(1)];
            let angle = ((rd_i16(d, o + 4) as i32) << 16) as u32;
            let linedef = rd_u16(d, o + 6) as usize;
            let side = rd_i16(d, o + 8) as i32;
            let offset = (rd_i16(d, o + 10) as i32) << FRACBITS;
            let ld = &lv.lines[linedef];
            let side = (side & 1) as usize;
            let sn = ld.sidenum[side];
            if sn < 0 || sn as usize >= lv.sides.len() {
                fatal(&format!("seg {} refers to a missing side", i));
            }
            let frontsector = lv.sides[sn as usize].sector;
            let backsector = if ld.flags & ML_TWOSIDED != 0 {
                let bs = ld.sidenum[side ^ 1];
                if bs >= 0 && (bs as usize) < lv.sides.len() { Some(lv.sides[bs as usize].sector) } else { Some(lv.numsectors) }
            } else {
                None
            };
            lv.segs.push(Seg { v1, v2, offset, angle, sidedef: sn as usize, linedef, side, frontsector, backsector });
        }
        // blockmap
        let d = wad.lump(lumpnum + 10);
        lv.blockmaplump = (0..d.len() / 2).map(|i| rd_i16(d, i * 2)).collect();
        lv.bmaporgx = (lv.blockmaplump[0] as i32) << FRACBITS;
        lv.bmaporgy = (lv.blockmaplump[1] as i32) << FRACBITS;
        lv.bmapwidth = lv.blockmaplump[2] as i32;
        lv.bmapheight = lv.blockmaplump[3] as i32;
        lv.blocklinks = vec![None; (lv.bmapwidth.max(0) * lv.bmapheight.max(0)) as usize];
        // group lines
        for ss in lv.subsectors.iter_mut() {
            ss.sector = lv.segs.get(ss.firstline).map(|s| s.frontsector).unwrap_or(0);
        }
        let mut counts = vec![0usize; lv.numsectors];
        for l in &lv.lines {
            counts[l.frontsector] += 1;
            if let Some(b) = l.backsector {
                if b != l.frontsector {
                    counts[b] += 1;
                }
            }
        }
        let mut start = 0;
        for (i, s) in lv.sectors.iter_mut().take(lv.numsectors).enumerate() {
            s.lines_start = start;
            s.linecount = 0;
            start += counts[i];
        }
        lv.linebuffer = vec![0; start];
        for (li, l) in lv.lines.iter().enumerate() {
            let f = l.frontsector;
            let s = &mut lv.sectors[f];
            lv.linebuffer[s.lines_start + s.linecount] = li;
            s.linecount += 1;
            if let Some(b) = l.backsector {
                if b != f {
                    let s = &mut lv.sectors[b];
                    lv.linebuffer[s.lines_start + s.linecount] = li;
                    s.linecount += 1;
                }
            }
        }
        let total_lines = lv.linebuffer.len();
        for si in 0..lv.numsectors {
            let mut bbox = [MININT, MAXINT, MAXINT, MININT]; // top, bottom, left, right
            let (ls, lc) = (lv.sectors[si].lines_start, lv.sectors[si].linecount);
            for k in 0..lc {
                let l = &lv.lines[lv.linebuffer[ls + k]];
                for v in [l.v1, l.v2] {
                    if v.x < bbox[BOXLEFT] {
                        bbox[BOXLEFT] = v.x;
                    } else if v.x > bbox[BOXRIGHT] {
                        bbox[BOXRIGHT] = v.x;
                    }
                    if v.y < bbox[BOXBOTTOM] {
                        bbox[BOXBOTTOM] = v.y;
                    } else if v.y > bbox[BOXTOP] {
                        bbox[BOXTOP] = v.y;
                    }
                }
            }
            let s = &mut lv.sectors[si];
            if lc == 0 {
                s.soundorg_x = 0;
                s.soundorg_y = 0;
            } else {
                s.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                s.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let mut block = (bbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(32 * FRACUNIT)) >> MAPBLOCKSHIFT;
            block = if block >= lv.bmapheight { lv.bmapheight - 1 } else { block };
            s.blockbox[BOXTOP] = block;
            let mut block = (bbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(32 * FRACUNIT)) >> MAPBLOCKSHIFT;
            block = if block < 0 { 0 } else { block };
            s.blockbox[BOXBOTTOM] = block;
            let mut block = (bbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(32 * FRACUNIT)) >> MAPBLOCKSHIFT;
            block = if block >= lv.bmapwidth { lv.bmapwidth - 1 } else { block };
            s.blockbox[BOXRIGHT] = block;
            let mut block = (bbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(32 * FRACUNIT)) >> MAPBLOCKSHIFT;
            block = if block < 0 { 0 } else { block };
            s.blockbox[BOXLEFT] = block;
        }
        // reject, padded per chapter 03 §2.9
        let d = wad.lump(lumpnum + 9);
        let ns = lv.numsectors;
        let need = (ns * ns).div_ceil(8);
        let mut rej = d.to_vec();
        if rej.len() < need {
            let mut pad = Vec::new();
            pad.extend_from_slice(&((4 * total_lines + 24) as u32).to_le_bytes());
            pad.extend_from_slice(&0u32.to_le_bytes());
            pad.extend_from_slice(&50u32.to_le_bytes());
            pad.extend_from_slice(&0x1D4A11u32.to_le_bytes());
            let mut i = 0;
            while rej.len() < need {
                rej.push(if i < 16 { pad[i] } else { 0 });
                i += 1;
            }
        }
        lv.reject = rej;
        // things
        let d = wad.lump(lumpnum + 1);
        for i in 0..d.len() / 10 {
            let o = i * 10;
            lv.things.push(MapThing { x: rd_i16(d, o), y: rd_i16(d, o + 2), angle: rd_i16(d, o + 4), ty: rd_i16(d, o + 6), options: rd_i16(d, o + 8) });
        }
        lv
    }

    #[inline]
    pub fn sector_lines(&self, s: usize) -> &[usize] {
        let sec = &self.sectors[s];
        &self.linebuffer[sec.lines_start..sec.lines_start + sec.linecount]
    }

    /// Point on side for map nodes, chapter 05 §1.3.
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
        let left = fixed_mul(node.dy >> FRACBITS, dx);
        let right = fixed_mul(dy, node.dx >> FRACBITS);
        if right < left { 0 } else { 1 }
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = self.nodes.len() - 1;
        loop {
            let node = &self.nodes[nodenum];
            let side = Self::point_on_node_side(x, y, node);
            let child = node.children[side];
            if child & 0x8000 != 0 {
                return (child & 0x7fff) as usize;
            }
            nodenum = child as usize;
        }
    }
}
