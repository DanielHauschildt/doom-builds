//! Map data (chapter 03 §2) and loading.
use crate::assets::Assets;
use crate::fixed::*;
use crate::wad::*;

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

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
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<u32>,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<u32>,
    /// attached mover (index into movers)
    pub specialdata: Option<u32>,
    pub line_start: usize,
    pub line_count: usize,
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

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Slope {
    #[default]
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone, Default, Debug)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub x1: Fixed,
    pub y1: Fixed,
    pub x2: Fixed,
    pub y2: Fixed,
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
    pub backsector: Option<usize>,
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

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

#[derive(Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    /// number of real sectors; one made-up sector may follow
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub linebuffer: Vec<usize>,
    pub reject: Vec<u8>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<u32>>,
}

fn sec_num(n: i32) -> usize {
    n as u16 as usize
}

impl Level {
    pub fn empty() -> Level {
        Level::default()
    }
    pub fn load(wad: &Wad, assets: &Assets, mapname: &str) -> Level {
        let base = match wad.check_num(mapname) {
            Some(b) => b,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", mapname)),
        };
        let lump = |k: usize| -> &[u8] {
            if base + k < wad.lumps.len() { wad.lump(base + k) } else { &[] }
        };
        // vertexes
        let vb = lump(4);
        let vertexes: Vec<Vertex> = (0..vb.len() / 4)
            .map(|i| Vertex { x: (rd_i16(vb, i * 4) as i32) << 16, y: (rd_i16(vb, i * 4 + 2) as i32) << 16 })
            .collect();
        // sectors
        let sb = lump(8);
        let ns = sb.len() / 26;
        let mut sectors: Vec<Sector> = Vec::with_capacity(ns + 1);
        for i in 0..ns {
            let o = i * 26;
            let fname = name_to_string(&name8(sb, o + 4));
            let cname = name_to_string(&name8(sb, o + 12));
            sectors.push(Sector {
                floorheight: (rd_i16(sb, o) as i32) << 16,
                ceilingheight: (rd_i16(sb, o + 2) as i32) << 16,
                floorpic: assets.flat_num(wad, &fname),
                ceilingpic: assets.flat_num(wad, &cname),
                lightlevel: rd_i16(sb, o + 20) as i32,
                special: rd_i16(sb, o + 22) as i32,
                tag: rd_i16(sb, o + 24) as i32,
                ..Default::default()
            });
        }
        // the made-up sector for two-sided lines without a back side
        sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() });
        // sides
        let sdb = lump(3);
        let sides: Vec<Side> = (0..sdb.len() / 30)
            .map(|i| {
                let o = i * 30;
                let tex = |off: usize| -> i32 {
                    let n = name8(sdb, o + off);
                    match assets.texture_num(&n) {
                        Some(t) => t,
                        None => crate::fatal(&format!("R_TextureNumForName: {} not found", name_to_string(&n))),
                    }
                };
                Side {
                    textureoffset: (rd_i16(sdb, o) as i32) << 16,
                    rowoffset: (rd_i16(sdb, o + 2) as i32) << 16,
                    toptexture: tex(4),
                    bottomtexture: tex(12),
                    midtexture: tex(20),
                    sector: sec_num(rd_i16(sdb, o + 28) as i32),
                }
            })
            .collect();
        // lines
        let lb = lump(2);
        let mut lines: Vec<Line> = Vec::with_capacity(lb.len() / 14);
        for i in 0..lb.len() / 14 {
            let o = i * 14;
            let v1 = rd_u16(lb, o) as usize;
            let v2 = rd_u16(lb, o + 2) as usize;
            let a = vertexes.get(v1).copied().unwrap_or_default();
            let b = vertexes.get(v2).copied().unwrap_or_default();
            let dx = b.x.wrapping_sub(a.x);
            let dy = b.y.wrapping_sub(a.y);
            let slopetype = if dx == 0 {
                Slope::Vertical
            } else if dy == 0 {
                Slope::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                Slope::Positive
            } else {
                Slope::Negative
            };
            let s0 = rd_i16(lb, o + 10) as i32;
            let s1 = rd_i16(lb, o + 12) as i32;
            let frontsector = if s0 != -1 {
                sides.get(s0 as u16 as usize).map(|s| s.sector).unwrap_or(0)
            } else {
                crate::fatal("line without front side")
            };
            let backsector = if s1 != -1 { sides.get(s1 as u16 as usize).map(|s| s.sector) } else { None };
            lines.push(Line {
                v1,
                v2,
                x1: a.x,
                y1: a.y,
                x2: b.x,
                y2: b.y,
                dx,
                dy,
                flags: rd_i16(lb, o + 4) as u16 as i32,
                special: rd_i16(lb, o + 6) as i32,
                tag: rd_i16(lb, o + 8) as i32,
                sidenum: [s0, s1],
                bbox: [a.y.max(b.y), a.y.min(b.y), a.x.min(b.x), a.x.max(b.x)],
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // segs
        let gb = lump(5);
        let dummy = ns;
        let mut segs: Vec<Seg> = Vec::with_capacity(gb.len() / 12);
        for i in 0..gb.len() / 12 {
            let o = i * 12;
            let linedef = rd_u16(gb, o + 6) as usize;
            let side = rd_i16(gb, o + 8) as usize & 1;
            let ldef = &lines[linedef.min(lines.len().saturating_sub(1))];
            let sidedef = ldef.sidenum[side];
            if sidedef == -1 {
                crate::fatal("seg on a missing side");
            }
            let sidedef = sidedef as u16 as usize;
            let frontsector = sides[sidedef].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[side ^ 1];
                if other == -1 { Some(dummy) } else { Some(sides[other as u16 as usize].sector) }
            } else {
                None
            };
            segs.push(Seg {
                v1: rd_u16(gb, o) as usize,
                v2: rd_u16(gb, o + 2) as usize,
                angle: (rd_i16(gb, o + 4) as u16 as u32) << 16,
                linedef,
                side,
                offset: (rd_i16(gb, o + 10) as i32) << 16,
                sidedef,
                frontsector,
                backsector,
            });
        }
        // subsectors
        let ssb = lump(6);
        let subsectors: Vec<Subsector> = (0..ssb.len() / 4)
            .map(|i| {
                let numlines = rd_u16(ssb, i * 4) as usize;
                let firstline = rd_u16(ssb, i * 4 + 2) as usize;
                let sector = segs.get(firstline).map(|s| s.frontsector).unwrap_or(0);
                Subsector { sector, numlines, firstline }
            })
            .collect();
        // nodes
        let nb = lump(7);
        let nodes: Vec<Node> = (0..nb.len() / 28)
            .map(|i| {
                let o = i * 28;
                let f = |k: usize| (rd_i16(nb, o + k) as i32) << 16;
                Node {
                    x: f(0),
                    y: f(2),
                    dx: f(4),
                    dy: f(6),
                    bbox: [[f(8), f(10), f(12), f(14)], [f(16), f(18), f(20), f(22)]],
                    children: [rd_u16(nb, o + 24), rd_u16(nb, o + 26)],
                }
            })
            .collect();
        // things
        let tb = lump(1);
        let things: Vec<MapThing> = (0..tb.len() / 10)
            .map(|i| {
                let o = i * 10;
                MapThing {
                    x: rd_i16(tb, o),
                    y: rd_i16(tb, o + 2),
                    angle: rd_i16(tb, o + 4),
                    type_: rd_i16(tb, o + 6),
                    options: rd_i16(tb, o + 8),
                }
            })
            .collect();
        // blockmap
        let bb = lump(10);
        let blockmap: Vec<i16> = (0..bb.len() / 2).map(|i| rd_i16(bb, i * 2)).collect();
        let bmaporgx = (*blockmap.first().unwrap_or(&0) as i32) << 16;
        let bmaporgy = (*blockmap.get(1).unwrap_or(&0) as i32) << 16;
        let bmapwidth = *blockmap.get(2).unwrap_or(&0) as i32;
        let bmapheight = *blockmap.get(3).unwrap_or(&0) as i32;
        let blocklinks = vec![None; (bmapwidth.max(0) * bmapheight.max(0)) as usize];

        // sector line lists, centers, block boxes (chapter 03 §2.8)
        let mut linebuffer = Vec::new();
        for s in 0..ns {
            let start = linebuffer.len();
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for (li, l) in lines.iter().enumerate() {
                if l.frontsector == s || l.backsector == Some(s) {
                    linebuffer.push(li);
                    for (px, py) in [(l.x1, l.y1), (l.x2, l.y2)] {
                        if px < bbox[BOXLEFT] {
                            bbox[BOXLEFT] = px;
                        } else if px > bbox[BOXRIGHT] {
                            bbox[BOXRIGHT] = px;
                        }
                        if py < bbox[BOXBOTTOM] {
                            bbox[BOXBOTTOM] = py;
                        } else if py > bbox[BOXTOP] {
                            bbox[BOXTOP] = py;
                        }
                    }
                }
            }
            let sec = &mut sectors[s];
            sec.line_start = start;
            sec.line_count = linebuffer.len() - start;
            if sec.line_count > 0 {
                sec.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                sec.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let mm = 32 * FRACUNIT;
            let mut block = (bbox[BOXTOP].wrapping_sub(bmaporgy).wrapping_add(mm)) >> 23;
            block = if block >= bmapheight { bmapheight - 1 } else { block };
            sec.blockbox[BOXTOP] = block;
            let mut block = (bbox[BOXBOTTOM].wrapping_sub(bmaporgy).wrapping_sub(mm)) >> 23;
            block = if block < 0 { 0 } else { block };
            sec.blockbox[BOXBOTTOM] = block;
            let mut block = (bbox[BOXRIGHT].wrapping_sub(bmaporgx).wrapping_add(mm)) >> 23;
            block = if block >= bmapwidth { bmapwidth - 1 } else { block };
            sec.blockbox[BOXRIGHT] = block;
            let mut block = (bbox[BOXLEFT].wrapping_sub(bmaporgx).wrapping_sub(mm)) >> 23;
            block = if block < 0 { 0 } else { block };
            sec.blockbox[BOXLEFT] = block;
        }
        sectors[ns].line_start = linebuffer.len();

        // reject, padded (chapter 03 §2.9)
        let mut reject = lump(9).to_vec();
        let need = (ns * ns + 7) / 8;
        if reject.len() < need {
            let mut pad = Vec::new();
            let total = (linebuffer.len() as u32).wrapping_mul(4).wrapping_add(24);
            pad.extend_from_slice(&total.to_le_bytes());
            pad.extend_from_slice(&[0, 0, 0, 0]);
            pad.extend_from_slice(&[50, 0, 0, 0]);
            pad.extend_from_slice(&[0x11, 0x4A, 0x1D, 0]);
            let mut i = 0;
            while reject.len() < need {
                reject.push(if i < 16 { pad[i] } else { 0 });
                i += 1;
            }
        }

        Level {
            vertexes,
            sectors,
            numsectors: ns,
            sides,
            lines,
            segs,
            subsectors,
            nodes,
            things,
            linebuffer,
            reject,
            blockmap,
            bmaporgx,
            bmaporgy,
            bmapwidth,
            bmapheight,
            blocklinks,
        }
    }

    pub fn sector_lines(&self, s: usize) -> &[usize] {
        let sec = &self.sectors[s];
        &self.linebuffer[sec.line_start..sec.line_start + sec.line_count]
    }

    /// Lines of a cell, as stored (with the leading 0)
    pub fn block_lines(&self, bx: i32, by: i32) -> &[i16] {
        if bx < 0 || by < 0 || bx >= self.bmapwidth || by >= self.bmapheight {
            return &[];
        }
        let idx = (by * self.bmapwidth + bx) as usize;
        let off = *self.blockmap.get(4 + idx).unwrap_or(&0) as u16 as usize;
        if off >= self.blockmap.len() {
            return &[];
        }
        let end = self.blockmap[off..].iter().position(|&v| v == -1).map(|p| off + p).unwrap_or(self.blockmap.len());
        &self.blockmap[off..end]
    }

    /// Subsector of a point (chapter 05 §1.3)
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = self.nodes.len() - 1;
        loop {
            let node = &self.nodes[nodenum];
            let side = point_on_node_side(x, y, node);
            let child = node.children[side];
            if child & 0x8000 != 0 {
                return (child & 0x7fff) as usize;
            }
            nodenum = child as usize;
            if nodenum >= self.nodes.len() {
                return 0;
            }
        }
    }

    pub fn sector_at(&self, x: Fixed, y: Fixed) -> usize {
        self.subsectors.get(self.point_in_subsector(x, y)).map(|s| s.sector).unwrap_or(0)
    }

    pub fn reject_bit(&self, s1: usize, s2: usize) -> bool {
        let pnum = s1 * self.numsectors + s2;
        let b = *self.reject.get(pnum >> 3).unwrap_or(&0);
        b & (1 << (pnum & 7)) != 0
    }
}

/// Side test of a point against a node (§1.2 with the products of §1.1).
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
