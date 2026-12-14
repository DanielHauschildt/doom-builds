//! Map data structures and level loading (spec chapter 03 §2-4).
use crate::fixed::*;
use crate::game::Game;
use crate::wad::{rd16, rdu16};

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const ST_HORIZONTAL: i32 = 0;
pub const ST_VERTICAL: i32 = 1;
pub const ST_POSITIVE: i32 = 2;
pub const ST_NEGATIVE: i32 = 3;

pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;
pub const NF_SUBSECTOR: u32 = 0x8000;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Default, Debug)]
pub struct Sector {
    pub floorheight: i32,
    pub ceilingheight: i32,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<usize>,
    pub blockbox: [i32; 4],
    pub soundorg: (i32, i32),
    pub validcount: i32,
    pub thinglist: Option<usize>,
    pub specialdata: Option<usize>,
    pub lines: Vec<usize>,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Side {
    pub textureoffset: i32,
    pub rowoffset: i32,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub dx: i32,
    pub dy: i32,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [i32; 4],
    pub slopetype: i32,
    pub frontsector: Option<usize>,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: i32,
    pub angle: u32,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Node {
    pub x: i32,
    pub y: i32,
    pub dx: i32,
    pub dy: i32,
    pub bbox: [[i32; 4]; 2],
    pub children: [u32; 2],
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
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
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub reject: Vec<u8>,
    pub blockmaplump: Vec<i16>,
    pub bmaporgx: i32,
    pub bmaporgy: i32,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<usize>>,
    pub things: Vec<MapThing>,
}

impl Level {
    pub fn point_on_side(x: i32, y: i32, node: &Node) -> usize {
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
        if right < left {
            0
        } else {
            1
        }
    }

    pub fn point_in_subsector(&self, x: i32, y: i32) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.nodes.len() - 1) as u32;
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.nodes[nodenum as usize];
            nodenum = node.children[Self::point_on_side(x, y, node)];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }
}

impl Game {
    /// Load map lumps (P_SetupLevel step 9-10). Returns map things.
    pub fn load_level_data(&mut self, lumpnum: usize) {
        let wad = &self.wad;
        let mut lv = Level::default();
        // BLOCKMAP
        {
            let d = wad.data(lumpnum + 10);
            lv.blockmaplump = (0..d.len() / 2).map(|i| rd16(d, i * 2) as i16).collect();
            lv.bmaporgx = (lv.blockmaplump[0] as i32) << FRACBITS;
            lv.bmaporgy = (lv.blockmaplump[1] as i32) << FRACBITS;
            lv.bmapwidth = lv.blockmaplump[2] as i32;
            lv.bmapheight = lv.blockmaplump[3] as i32;
            lv.blocklinks = vec![None; (lv.bmapwidth * lv.bmapheight) as usize];
        }
        // VERTEXES
        {
            let d = wad.data(lumpnum + 4);
            lv.vertexes = (0..d.len() / 4)
                .map(|i| Vertex { x: rd16(d, i * 4) << FRACBITS, y: rd16(d, i * 4 + 2) << FRACBITS })
                .collect();
        }
        // SECTORS
        {
            let d = wad.data(lumpnum + 8);
            for i in 0..d.len() / 26 {
                let o = i * 26;
                let s = Sector {
                    floorheight: rd16(d, o) << FRACBITS,
                    ceilingheight: rd16(d, o + 2) << FRACBITS,
                    floorpic: self.flat_num_for_name(&d[o + 4..o + 12]),
                    ceilingpic: self.flat_num_for_name(&d[o + 12..o + 20]),
                    lightlevel: rd16(d, o + 20),
                    special: rd16(d, o + 22),
                    tag: rd16(d, o + 24),
                    ..Default::default()
                };
                lv.sectors.push(s);
            }
        }
        // SIDEDEFS
        {
            let d = wad.data(lumpnum + 3);
            for i in 0..d.len() / 30 {
                let o = i * 30;
                lv.sides.push(Side {
                    textureoffset: rd16(d, o) << FRACBITS,
                    rowoffset: rd16(d, o + 2) << FRACBITS,
                    toptexture: self.texture_num_for_name(&d[o + 4..o + 12]),
                    bottomtexture: self.texture_num_for_name(&d[o + 12..o + 20]),
                    midtexture: self.texture_num_for_name(&d[o + 20..o + 28]),
                    sector: rd16(d, o + 28) as usize,
                });
            }
        }
        // LINEDEFS
        {
            let d = wad.data(lumpnum + 2);
            for i in 0..d.len() / 14 {
                let o = i * 14;
                let v1 = rd16(d, o) as u16 as usize;
                let v2 = rd16(d, o + 2) as u16 as usize;
                let (p1, p2) = (lv.vertexes[v1], lv.vertexes[v2]);
                let dx = p2.x.wrapping_sub(p1.x);
                let dy = p2.y.wrapping_sub(p1.y);
                let slopetype = if dx == 0 {
                    ST_VERTICAL
                } else if dy == 0 {
                    ST_HORIZONTAL
                } else if fixed_div(dy, dx) > 0 {
                    ST_POSITIVE
                } else {
                    ST_NEGATIVE
                };
                let mut bbox = [0; 4];
                if p1.x < p2.x {
                    bbox[BOXLEFT] = p1.x;
                    bbox[BOXRIGHT] = p2.x;
                } else {
                    bbox[BOXLEFT] = p2.x;
                    bbox[BOXRIGHT] = p1.x;
                }
                if p1.y < p2.y {
                    bbox[BOXBOTTOM] = p1.y;
                    bbox[BOXTOP] = p2.y;
                } else {
                    bbox[BOXBOTTOM] = p2.y;
                    bbox[BOXTOP] = p1.y;
                }
                let s0 = rd16(d, o + 10);
                let s1 = rd16(d, o + 12);
                lv.lines.push(Line {
                    v1,
                    v2,
                    dx,
                    dy,
                    flags: rd16(d, o + 4),
                    special: rd16(d, o + 6),
                    tag: rd16(d, o + 8),
                    sidenum: [s0, s1],
                    bbox,
                    slopetype,
                    frontsector: if s0 != -1 { Some(lv.sides[s0 as usize].sector) } else { None },
                    backsector: if s1 != -1 { Some(lv.sides[s1 as usize].sector) } else { None },
                    validcount: 0,
                });
            }
        }
        // SSECTORS
        {
            let d = wad.data(lumpnum + 6);
            lv.subsectors = (0..d.len() / 4)
                .map(|i| Subsector { sector: 0, numlines: rd16(d, i * 4) as usize, firstline: rd16(d, i * 4 + 2) as u16 as usize })
                .collect();
        }
        // NODES
        {
            let d = wad.data(lumpnum + 7);
            for i in 0..d.len() / 28 {
                let o = i * 28;
                let mut n = Node {
                    x: rd16(d, o) << FRACBITS,
                    y: rd16(d, o + 2) << FRACBITS,
                    dx: rd16(d, o + 4) << FRACBITS,
                    dy: rd16(d, o + 6) << FRACBITS,
                    ..Default::default()
                };
                for j in 0..2 {
                    for k in 0..4 {
                        n.bbox[j][k] = rd16(d, o + 8 + j * 8 + k * 2) << FRACBITS;
                    }
                    n.children[j] = rdu16(d, o + 24 + j * 2);
                }
                lv.nodes.push(n);
            }
        }
        // SEGS
        {
            let d = wad.data(lumpnum + 5);
            for i in 0..d.len() / 12 {
                let o = i * 12;
                let linedef = rd16(d, o + 6) as u16 as usize;
                let side = rd16(d, o + 8) as usize;
                let ldef = lv.lines[linedef];
                let sidedef = ldef.sidenum[side] as usize;
                let back = if ldef.flags & ML_TWOSIDED != 0 {
                    let sn = ldef.sidenum[side ^ 1];
                    if sn >= 0 {
                        Some(lv.sides[sn as usize].sector)
                    } else {
                        None
                    }
                } else {
                    None
                };
                lv.segs.push(Seg {
                    v1: rd16(d, o) as u16 as usize,
                    v2: rd16(d, o + 2) as u16 as usize,
                    angle: (rd16(d, o + 4) as u32) << 16,
                    linedef,
                    offset: rd16(d, o + 10) << FRACBITS,
                    sidedef,
                    frontsector: lv.sides[sidedef].sector,
                    backsector: back,
                });
            }
        }
        // REJECT
        {
            let ns = lv.sectors.len();
            let need = (ns * ns + 7) / 8;
            let mut r = wad.data(lumpnum + 9).to_vec();
            if r.len() < need {
                r.resize(need, 0);
            }
            lv.reject = r;
        }
        // THINGS
        {
            let d = wad.data(lumpnum + 1);
            lv.things = (0..d.len() / 10)
                .map(|i| {
                    let o = i * 10;
                    MapThing {
                        x: rd16(d, o) as i16,
                        y: rd16(d, o + 2) as i16,
                        angle: rd16(d, o + 4) as i16,
                        type_: rd16(d, o + 6) as i16,
                        options: rd16(d, o + 8) as i16,
                    }
                })
                .collect();
        }
        // P_GroupLines
        for i in 0..lv.subsectors.len() {
            let seg = lv.segs[lv.subsectors[i].firstline];
            lv.subsectors[i].sector = lv.sides[seg.sidedef].sector;
        }
        for li in 0..lv.lines.len() {
            let l = lv.lines[li];
            if let Some(f) = l.frontsector {
                lv.sectors[f].lines.push(li);
            }
            if let Some(b) = l.backsector {
                if Some(b) != l.frontsector {
                    lv.sectors[b].lines.push(li);
                }
            }
        }
        // lines lists must be in line index order: they are (pushed in index order)
        for s in 0..lv.sectors.len() {
            let mut bbox = [0i32; 4];
            clear_box(&mut bbox);
            for &li in &lv.sectors[s].lines {
                let l = &lv.lines[li];
                add_to_box(&mut bbox, lv.vertexes[l.v1].x, lv.vertexes[l.v1].y);
                add_to_box(&mut bbox, lv.vertexes[l.v2].x, lv.vertexes[l.v2].y);
            }
            let sec = &mut lv.sectors[s];
            sec.soundorg = (
                bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2,
                bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2,
            );
            let b = (bbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            sec.blockbox[BOXTOP] = if b >= lv.bmapheight { lv.bmapheight - 1 } else { b };
            let b = (bbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            sec.blockbox[BOXBOTTOM] = if b < 0 { 0 } else { b };
            let b = (bbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            sec.blockbox[BOXRIGHT] = if b >= lv.bmapwidth { lv.bmapwidth - 1 } else { b };
            let b = (bbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            sec.blockbox[BOXLEFT] = if b < 0 { 0 } else { b };
        }
        self.lv = lv;
    }
}
