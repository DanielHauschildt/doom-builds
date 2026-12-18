//! Map structures and loading a map (chapter 03 §2).

use super::fixed::*;
use super::textures::TextureSet;
use super::wad::*;
use super::{fatal, MobjId};

#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone, Default)]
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

pub const ST_HORIZONTAL: i32 = 0;
pub const ST_VERTICAL: i32 = 1;
pub const ST_POSITIVE: i32 = 2;
pub const ST_NEGATIVE: i32 = 3;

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

#[derive(Clone, Default)]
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
    pub slopetype: i32,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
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

#[derive(Clone, Default)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

#[derive(Clone, Default)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Default)]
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
    pub type_: i16,
    pub options: i16,
}

#[derive(Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>, // includes the made-up sector at the end
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub linebuffer: Vec<usize>,
    pub reject: Vec<u8>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<MobjId>>,
    pub blocklinks_len: usize,
    pub things: Vec<MapThing>,
}

impl Level {
    pub fn load(wad: &Wad, lumpnum: usize, tex: &TextureSet) -> Level {
        let mut lv = Level::default();
        // vertexes
        let d = wad.lump(lumpnum + 4);
        for i in 0..d.len() / 4 {
            lv.vertexes.push(Vertex { x: rd16(d, i * 4) << 16, y: rd16(d, i * 4 + 2) << 16 });
        }
        // sectors
        let d = wad.lump(lumpnum + 8);
        for i in 0..d.len() / 26 {
            let o = i * 26;
            lv.sectors.push(Sector {
                floorheight: rd16(d, o) << 16,
                ceilingheight: rd16(d, o + 2) << 16,
                floorpic: tex.flat_num(wad, &name_from_bytes(&d[o + 4..o + 12])),
                ceilingpic: tex.flat_num(wad, &name_from_bytes(&d[o + 12..o + 20])),
                lightlevel: rd16(d, o + 20),
                special: rd16(d, o + 22),
                tag: rd16(d, o + 24),
                ..Default::default()
            });
        }
        lv.numsectors = lv.sectors.len();
        // made-up sector for two-sided segs without a back side
        lv.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() });
        // sides
        let d = wad.lump(lumpnum + 3);
        for i in 0..d.len() / 30 {
            let o = i * 30;
            lv.sides.push(Side {
                textureoffset: rd16(d, o) << 16,
                rowoffset: rd16(d, o + 2) << 16,
                toptexture: tex.texture_num(&name_from_bytes(&d[o + 4..o + 12])),
                bottomtexture: tex.texture_num(&name_from_bytes(&d[o + 12..o + 20])),
                midtexture: tex.texture_num(&name_from_bytes(&d[o + 20..o + 28])),
                sector: rd16(d, o + 28) as u16 as usize,
            });
        }
        // lines
        let d = wad.lump(lumpnum + 2);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = rd16(d, o) as u16 as usize;
            let v2 = rd16(d, o + 2) as u16 as usize;
            let a = lv.vertexes[v1];
            let b = lv.vertexes[v2];
            let dx = b.x.wrapping_sub(a.x);
            let dy = b.y.wrapping_sub(a.y);
            let slopetype = if dx == 0 {
                ST_VERTICAL
            } else if dy == 0 {
                ST_HORIZONTAL
            } else if fixed_div(dy, dx) > 0 {
                ST_POSITIVE
            } else {
                ST_NEGATIVE
            };
            let bbox = [a.y.max(b.y), a.y.min(b.y), a.x.min(b.x), a.x.max(b.x)];
            let s0 = rd16(d, o + 10);
            let s1 = rd16(d, o + 12);
            if s0 == -1 {
                fatal("line without front side");
            }
            let frontsector = lv.sides[s0 as u16 as usize].sector;
            let backsector = if s1 != -1 { Some(lv.sides[s1 as u16 as usize].sector) } else { None };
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
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // subsectors
        let d = wad.lump(lumpnum + 6);
        for i in 0..d.len() / 4 {
            lv.subsectors.push(Subsector { sector: 0, numlines: rd16(d, i * 4) as u16 as usize, firstline: rd16(d, i * 4 + 2) as u16 as usize });
        }
        // nodes
        let d = wad.lump(lumpnum + 7);
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut n = Node { x: rd16(d, o) << 16, y: rd16(d, o + 2) << 16, dx: rd16(d, o + 4) << 16, dy: rd16(d, o + 6) << 16, ..Default::default() };
            for j in 0..2 {
                for k in 0..4 {
                    n.bbox[j][k] = rd16(d, o + 8 + j * 8 + k * 2) << 16;
                }
                n.children[j] = rdu16(d, o + 24 + j * 2) as u16;
            }
            lv.nodes.push(n);
        }
        // segs
        let d = wad.lump(lumpnum + 5);
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let linedef = rd16(d, o + 6) as u16 as usize;
            let side = rd16(d, o + 8) as usize;
            let ldef = &lv.lines[linedef];
            let sn = ldef.sidenum[side & 1];
            if sn == -1 {
                fatal("seg on a missing side");
            }
            let sidedef = sn as u16 as usize;
            let frontsector = lv.sides[sidedef].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[(side ^ 1) & 1];
                if other == -1 { Some(lv.numsectors) } else { Some(lv.sides[other as u16 as usize].sector) }
            } else {
                None
            };
            lv.segs.push(Seg {
                v1: rd16(d, o) as u16 as usize,
                v2: rd16(d, o + 2) as u16 as usize,
                angle: ((rd16(d, o + 4) as u32) << 16),
                linedef,
                offset: rd16(d, o + 10) << 16,
                sidedef,
                frontsector,
                backsector,
            });
        }
        // blockmap
        let d = wad.lump(lumpnum + 10);
        lv.blockmap = (0..d.len() / 2).map(|i| rd16(d, i * 2) as i16).collect();
        lv.bmaporgx = (lv.blockmap[0] as i32) << 16;
        lv.bmaporgy = (lv.blockmap[1] as i32) << 16;
        lv.bmapwidth = lv.blockmap[2] as i32;
        lv.bmapheight = lv.blockmap[3] as i32;
        lv.blocklinks_len = (lv.bmapwidth.max(0) * lv.bmapheight.max(0)) as usize;
        lv.blocklinks = vec![None; lv.blocklinks_len];
        // groups: subsector sectors
        for i in 0..lv.subsectors.len() {
            let fl = lv.subsectors[i].firstline;
            lv.subsectors[i].sector = lv.sides[lv.segs[fl].sidedef].sector;
        }
        // line lists per sector
        let mut counts = vec![0usize; lv.numsectors];
        for l in lv.lines.iter() {
            counts[l.frontsector] += 1;
            if let Some(b) = l.backsector {
                if b != l.frontsector {
                    counts[b] += 1;
                }
            }
        }
        let mut start = 0;
        for i in 0..lv.numsectors {
            lv.sectors[i].lines_start = start;
            lv.sectors[i].linecount = 0;
            start += counts[i];
        }
        lv.linebuffer = vec![0; start];
        for i in 0..lv.numsectors {
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            let mut n = 0;
            let ls = lv.sectors[i].lines_start;
            for (li, l) in lv.lines.iter().enumerate() {
                if l.frontsector == i || l.backsector == Some(i) {
                    lv.linebuffer[ls + n] = li;
                    n += 1;
                    for v in [l.v1, l.v2] {
                        let p = lv.vertexes[v];
                        // M_AddToBox: "only otherwise"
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
            }
            lv.sectors[i].linecount = n;
            let s = &mut lv.sectors[i];
            s.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
            s.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            if n == 0 {
                s.soundorg_x = 0;
                s.soundorg_y = 0;
            }
            let mut block = (bbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(32 << 16)) >> 23;
            block = if block >= lv.bmapheight { lv.bmapheight - 1 } else { block };
            s.blockbox[BOXTOP] = block;
            let mut block = (bbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(32 << 16)) >> 23;
            block = if block < 0 { 0 } else { block };
            s.blockbox[BOXBOTTOM] = block;
            let mut block = (bbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(32 << 16)) >> 23;
            block = if block >= lv.bmapwidth { lv.bmapwidth - 1 } else { block };
            s.blockbox[BOXRIGHT] = block;
            let mut block = (bbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(32 << 16)) >> 23;
            block = if block < 0 { 0 } else { block };
            s.blockbox[BOXLEFT] = block;
        }
        // reject, with the original's padding
        let d = wad.lump(lumpnum + 9);
        let ns = lv.numsectors;
        let need = (ns * ns + 7) / 8;
        let mut rej = d.to_vec();
        if rej.len() < need {
            let total = (lv.linebuffer.len() as u32).wrapping_mul(4).wrapping_add(24);
            let mut pad = Vec::new();
            pad.extend_from_slice(&total.to_le_bytes());
            pad.extend_from_slice(&0u32.to_le_bytes());
            pad.extend_from_slice(&50u32.to_le_bytes());
            pad.extend_from_slice(&0x1D4A11u32.to_le_bytes());
            let mut k = 0;
            while rej.len() < need {
                rej.push(if k < pad.len() { pad[k] } else { 0 });
                k += 1;
            }
        }
        lv.reject = rej;
        // things
        let d = wad.lump(lumpnum + 1);
        for i in 0..d.len() / 10 {
            let o = i * 10;
            lv.things.push(MapThing {
                x: rd16(d, o) as i16,
                y: rd16(d, o + 2) as i16,
                angle: rd16(d, o + 4) as i16,
                type_: rd16(d, o + 6) as i16,
                options: rd16(d, o + 8) as i16,
            });
        }
        lv
    }

    #[inline]
    pub fn sector_line(&self, sec: usize, i: usize) -> usize {
        self.linebuffer[self.sectors[sec].lines_start + i]
    }

    /// Line i of a sector's list, reading on into the following sectors' lists (chapter 08 §6.2).
    pub fn sector_line_any(&self, sec: usize, i: usize) -> Option<usize> {
        let idx = self.sectors[sec].lines_start + i;
        self.linebuffer.get(idx).cloned()
    }

    pub fn side_of_line(&self, line: usize, side: usize) -> Option<usize> {
        let s = self.lines[line].sidenum[side];
        if s == -1 { None } else { Some(s as u16 as usize) }
    }
}
