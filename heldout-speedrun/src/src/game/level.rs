//! Map structures and loading (chapter 03 §2).
use super::fixed::*;
use super::wad::{rd_i16, rd_u16, Wad};

pub type MobjId = usize;
pub const NO_MOBJ: Option<MobjId> = None;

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
pub const MAPBLOCKUNITS: i32 = 128;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SlopeType {
    #[default]
    Horizontal,
    Vertical,
    Positive,
    Negative,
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
    /// 0 = untraversed, 1,2 = sndlines -1
    pub soundtraversed: i32,
    pub soundtarget: Option<MobjId>,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<MobjId>,
    /// thinker index of the attached mover
    pub specialdata: Option<usize>,
    /// start of this sector's lines in `Level::sector_lines`
    pub lines_start: usize,
    pub linecount: usize,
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
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    /// -1 for none
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: SlopeType,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Debug, Default)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    /// may be the made-up sector (index `Level::fake_sector`)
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

pub const NF_SUBSECTOR: u16 = 0x8000;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
    /// number of real sectors; `sectors` may hold one more, the made-up sector
    pub numsectors: usize,
    pub fake_sector: Option<usize>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub sector_lines: Vec<usize>,
    pub rejectmatrix: Vec<u8>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    /// original sizes, for the lists that keep cell numbers (chapter 05 §14.2)
    pub blocklinks: Vec<Option<MobjId>>,
}

fn sector_of_side(sides: &[Side], n: i32) -> Option<usize> {
    if n < 0 { None } else { sides.get(n as usize).map(|s| s.sector) }
}

impl Level {
    pub fn load(wad: &Wad, lumpnum: usize, tex_num: &dyn Fn(&str) -> i32, flat_num: &dyn Fn(&str) -> i32) -> Level {
        let mut l = Level::default();
        let get = |k: usize| wad.lump(lumpnum + k);
        // vertexes
        let d = get(4);
        for i in 0..d.len() / 4 {
            l.vertexes.push(Vertex { x: (rd_i16(d, i * 4) as i32) << 16, y: (rd_i16(d, i * 4 + 2) as i32) << 16 });
        }
        // sectors
        let d = get(8);
        for i in 0..d.len() / 26 {
            let o = i * 26;
            let s = Sector {
                floorheight: (rd_i16(d, o) as i32) << 16,
                ceilingheight: (rd_i16(d, o + 2) as i32) << 16,
                floorpic: flat_num(&super::wad::name_str(&d[o + 4..o + 12])),
                ceilingpic: flat_num(&super::wad::name_str(&d[o + 12..o + 20])),
                lightlevel: rd_i16(d, o + 20) as i32,
                special: rd_i16(d, o + 22) as i32,
                tag: rd_i16(d, o + 24) as i32,
                ..Default::default()
            };
            l.sectors.push(s);
        }
        l.numsectors = l.sectors.len();
        // sides
        let d = get(3);
        for i in 0..d.len() / 30 {
            let o = i * 30;
            l.sides.push(Side {
                textureoffset: (rd_i16(d, o) as i32) << 16,
                rowoffset: (rd_i16(d, o + 2) as i32) << 16,
                toptexture: tex_num(&super::wad::name_str(&d[o + 4..o + 12])),
                bottomtexture: tex_num(&super::wad::name_str(&d[o + 12..o + 20])),
                midtexture: tex_num(&super::wad::name_str(&d[o + 20..o + 28])),
                sector: rd_i16(d, o + 28) as u16 as usize,
            });
        }
        // lines
        let d = get(2);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = rd_u16(d, o) as usize;
            let v2 = rd_u16(d, o + 2) as usize;
            let a = l.vertexes[v1];
            let b = l.vertexes[v2];
            let dx = b.x.wrapping_sub(a.x);
            let dy = b.y.wrapping_sub(a.y);
            let slopetype = if dx == 0 {
                SlopeType::Vertical
            } else if dy == 0 {
                SlopeType::Horizontal
            } else if fixed_div(dy, dx) > 0 {
                SlopeType::Positive
            } else {
                SlopeType::Negative
            };
            let mut bbox = [0; 4];
            if a.x < b.x {
                bbox[BOXLEFT] = a.x;
                bbox[BOXRIGHT] = b.x;
            } else {
                bbox[BOXLEFT] = b.x;
                bbox[BOXRIGHT] = a.x;
            }
            if a.y < b.y {
                bbox[BOXBOTTOM] = a.y;
                bbox[BOXTOP] = b.y;
            } else {
                bbox[BOXBOTTOM] = b.y;
                bbox[BOXTOP] = a.y;
            }
            let s0 = rd_i16(d, o + 10) as i32;
            let s1 = rd_i16(d, o + 12) as i32;
            let fs = match sector_of_side(&l.sides, s0) {
                Some(s) => s,
                None => crate::fatal("line without a front sector"),
            };
            l.lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd_i16(d, o + 4) as i32,
                special: rd_i16(d, o + 6) as i32,
                tag: rd_i16(d, o + 8) as i32,
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector: fs,
                backsector: sector_of_side(&l.sides, s1),
                validcount: 0,
            });
        }
        // subsectors
        let d = get(6);
        for i in 0..d.len() / 4 {
            l.subsectors.push(Subsector {
                numlines: rd_u16(d, i * 4) as usize,
                firstline: rd_u16(d, i * 4 + 2) as usize,
                sector: 0,
            });
        }
        // nodes
        let d = get(7);
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut n = Node {
                x: (rd_i16(d, o) as i32) << 16,
                y: (rd_i16(d, o + 2) as i32) << 16,
                dx: (rd_i16(d, o + 4) as i32) << 16,
                dy: (rd_i16(d, o + 6) as i32) << 16,
                ..Default::default()
            };
            for j in 0..2 {
                for k in 0..4 {
                    n.bbox[j][k] = (rd_i16(d, o + 8 + j * 8 + k * 2) as i32) << 16;
                }
                n.children[j] = rd_u16(d, o + 24 + j * 2);
            }
            l.nodes.push(n);
        }
        // segs
        let d = get(5);
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let linedef = rd_u16(d, o + 6) as usize;
            let side = rd_i16(d, o + 8) as usize;
            let ldef = l.lines[linedef].clone();
            let sidenum = ldef.sidenum[side & 1];
            if sidenum < 0 {
                crate::fatal("wall piece of a side that doesn't exist");
            }
            let frontsector = l.sides[sidenum as usize].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[(side ^ 1) & 1];
                if other < 0 {
                    // the made-up sector
                    let fake = match l.fake_sector {
                        Some(f) => f,
                        None => {
                            l.sectors.push(Sector {
                                floorheight: 1675863,
                                ceilingheight: 7341812,
                                ..Default::default()
                            });
                            let f = l.sectors.len() - 1;
                            l.fake_sector = Some(f);
                            f
                        }
                    };
                    Some(fake)
                } else {
                    Some(l.sides[other as usize].sector)
                }
            } else {
                None
            };
            l.segs.push(Seg {
                v1: rd_u16(d, o) as usize,
                v2: rd_u16(d, o + 2) as usize,
                angle: ((rd_i16(d, o + 4) as i32) << 16) as u32,
                linedef,
                offset: (rd_i16(d, o + 10) as i32) << 16,
                sidedef: sidenum as usize,
                frontsector,
                backsector,
            });
        }
        // blockmap
        let d = get(10);
        l.blockmap = (0..d.len() / 2).map(|i| rd_i16(d, i * 2)).collect();
        if l.blockmap.len() < 4 {
            l.blockmap.resize(4, 0);
        }
        l.bmaporgx = (l.blockmap[0] as i32) << 16;
        l.bmaporgy = (l.blockmap[1] as i32) << 16;
        l.bmapwidth = l.blockmap[2] as i32;
        l.bmapheight = l.blockmap[3] as i32;
        l.blocklinks = vec![None; (l.bmapwidth.max(0) * l.bmapheight.max(0)) as usize];
        // group lines: subsector sectors
        for ss in l.subsectors.iter_mut() {
            ss.sector = l.segs[ss.firstline].frontsector;
        }
        // sector line lists
        let ns = l.numsectors;
        let mut lists: Vec<Vec<usize>> = vec![Vec::new(); ns];
        for (i, li) in l.lines.iter().enumerate() {
            lists[li.frontsector].push(i);
            if let Some(b) = li.backsector {
                if b != li.frontsector {
                    lists[b].push(i);
                }
            }
        }
        for s in 0..ns {
            l.sectors[s].lines_start = l.sector_lines.len();
            l.sectors[s].linecount = lists[s].len();
            l.sector_lines.extend_from_slice(&lists[s]);
            // bounding box
            let mut bbox = [MININT, MAXINT, MAXINT, MININT]; // top, bottom, left, right
            for &li in &lists[s] {
                for v in [l.lines[li].v1, l.lines[li].v2] {
                    let p = l.vertexes[v];
                    if p.x < bbox[BOXLEFT] {
                        bbox[BOXLEFT] = p.x;
                    } else if p.x > bbox[BOXRIGHT] {
                        bbox[BOXRIGHT] = p.x;
                    }
                    if p.y < bbox[BOXBOTTOM] {
                        bbox[BOXBOTTOM] = p.y;
                    } else if p.y > bbox[BOXTOP] {
                        bbox[BOXTOP] = p.y;
                    }
                }
            }
            let sec = &mut l.sectors[s];
            if lists[s].is_empty() {
                sec.soundorg_x = 0;
                sec.soundorg_y = 0;
            } else {
                sec.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                sec.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let mut block = (bbox[BOXTOP].wrapping_sub(l.bmaporgy).wrapping_add(32 * FRACUNIT)) >> MAPBLOCKSHIFT;
            block = if block >= l.bmapheight { l.bmapheight - 1 } else { block };
            sec.blockbox[BOXTOP] = block;
            let mut block = (bbox[BOXBOTTOM].wrapping_sub(l.bmaporgy).wrapping_sub(32 * FRACUNIT)) >> MAPBLOCKSHIFT;
            block = if block < 0 { 0 } else { block };
            sec.blockbox[BOXBOTTOM] = block;
            let mut block = (bbox[BOXRIGHT].wrapping_sub(l.bmaporgx).wrapping_add(32 * FRACUNIT)) >> MAPBLOCKSHIFT;
            block = if block >= l.bmapwidth { l.bmapwidth - 1 } else { block };
            sec.blockbox[BOXRIGHT] = block;
            let mut block = (bbox[BOXLEFT].wrapping_sub(l.bmaporgx).wrapping_sub(32 * FRACUNIT)) >> MAPBLOCKSHIFT;
            block = if block < 0 { 0 } else { block };
            sec.blockbox[BOXLEFT] = block;
        }
        // reject, padded (chapter 03 §2.9)
        let need = (ns * ns + 7) / 8;
        let mut rej = get(9).to_vec();
        if rej.len() < need {
            let mut pad = [0u8; 16];
            let total = l.sector_lines.len() as u32;
            pad[0..4].copy_from_slice(&(4 * total + 24).to_le_bytes());
            pad[8] = 50;
            pad[12..16].copy_from_slice(&0x1D4A11u32.to_le_bytes());
            let mut k = 0;
            while rej.len() < need {
                rej.push(if k < 16 { pad[k] } else { 0 });
                k += 1;
            }
        }
        l.rejectmatrix = rej;
        // things
        let d = get(1);
        for i in 0..d.len() / 10 {
            let o = i * 10;
            l.things.push(MapThing {
                x: rd_i16(d, o),
                y: rd_i16(d, o + 2),
                angle: rd_i16(d, o + 4),
                ty: rd_i16(d, o + 6),
                options: rd_i16(d, o + 8),
            });
        }
        l
    }

    #[inline]
    pub fn sector_line(&self, sec: usize, i: usize) -> usize {
        self.sector_lines[self.sectors[sec].lines_start + i]
    }

    /// Point on side for subsector search (chapter 05 §1.3); 0 front, 1 back.
    pub fn point_on_node_side(&self, x: Fixed, y: Fixed, n: &Node) -> i32 {
        if n.dx == 0 {
            if x <= n.x {
                return (n.dy > 0) as i32;
            }
            return (n.dy < 0) as i32;
        }
        if n.dy == 0 {
            if y <= n.y {
                return (n.dx < 0) as i32;
            }
            return (n.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(n.x);
        let dy = y.wrapping_sub(n.y);
        if ((n.dy ^ n.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
            if ((n.dy ^ dx) as u32) & 0x8000_0000 != 0 {
                return 1;
            }
            return 0;
        }
        let left = fixed_mul(n.dy >> FRACBITS, dx);
        let right = fixed_mul(dy, n.dx >> FRACBITS);
        if right < left { 0 } else { 1 }
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let n = &self.nodes[nodenum as usize];
            let side = self.point_on_node_side(x, y, n);
            nodenum = n.children[side as usize];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }
}
