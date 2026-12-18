// Map data structures and loading (spec chapter 03 §2).
use crate::defs::*;
use crate::fixed::*;
use crate::wad::*;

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
    pub soundtarget: Option<MobjId>,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<MobjId>,
    pub specialdata: Option<u32>,
    pub line_start: usize,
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

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SlopeType {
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

#[derive(Clone, Default, Debug)]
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

#[derive(Clone, Copy, Default, Debug)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

pub const NF_SUBSECTOR: u16 = 0x8000;

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

pub const MAPBLOCKSHIFT: i32 = 23;
pub const MAXRADIUS: Fixed = 32 * FRACUNIT;

#[derive(Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>, // real sectors, then one made-up sector
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub linebuffer: Vec<usize>,
    pub blockmaplump: Vec<i32>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<MobjId>>,
    pub rejectmatrix: Vec<u8>,
    pub things: Vec<MapThing>,
}

pub fn box_add(bx: &mut [Fixed; 4], x: Fixed, y: Fixed) {
    if x < bx[BOXLEFT] {
        bx[BOXLEFT] = x;
    } else if x > bx[BOXRIGHT] {
        bx[BOXRIGHT] = x;
    }
    if y < bx[BOXBOTTOM] {
        bx[BOXBOTTOM] = y;
    } else if y > bx[BOXTOP] {
        bx[BOXTOP] = y;
    }
}

pub fn clear_box() -> [Fixed; 4] {
    let mut b = [0; 4];
    b[BOXTOP] = MININT;
    b[BOXRIGHT] = MININT;
    b[BOXBOTTOM] = MAXINT;
    b[BOXLEFT] = MAXINT;
    b
}

impl Level {
    pub fn load(wad: &Wad, lumpnum: usize, texnum: &dyn Fn(&[u8]) -> i32, flatnum: &dyn Fn(&[u8]) -> i32) -> Level {
        let mut lv = Level::default();
        // vertexes
        let d = wad.lump(lumpnum + 4);
        for i in 0..d.len() / 4 {
            lv.vertexes.push(Vertex { x: rd_i16(d, i * 4) << 16, y: rd_i16(d, i * 4 + 2) << 16 });
        }
        // sectors
        let d = wad.lump(lumpnum + 8);
        for i in 0..d.len() / 26 {
            let p = i * 26;
            lv.sectors.push(Sector {
                floorheight: rd_i16(d, p) << 16,
                ceilingheight: rd_i16(d, p + 2) << 16,
                floorpic: flatnum(&d[p + 4..p + 12]),
                ceilingpic: flatnum(&d[p + 12..p + 20]),
                lightlevel: rd_i16(d, p + 20),
                special: rd_i16(d, p + 22),
                tag: rd_i16(d, p + 24),
                ..Default::default()
            });
        }
        lv.numsectors = lv.sectors.len();
        // made-up sector for two-sided segs without a back side
        lv.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() });
        // nodes
        let d = wad.lump(lumpnum + 7);
        for i in 0..d.len() / 28 {
            let p = i * 28;
            let mut n = Node {
                x: rd_i16(d, p) << 16,
                y: rd_i16(d, p + 2) << 16,
                dx: rd_i16(d, p + 4) << 16,
                dy: rd_i16(d, p + 6) << 16,
                ..Default::default()
            };
            for j in 0..2 {
                n.children[j] = rd_u16(d, p + 24 + j * 2) as u16;
                for k in 0..4 {
                    n.bbox[j][k] = rd_i16(d, p + 8 + j * 8 + k * 2) << 16;
                }
            }
            lv.nodes.push(n);
        }
        // subsectors (sector filled after segs)
        let d = wad.lump(lumpnum + 6);
        for i in 0..d.len() / 4 {
            lv.subsectors.push(Subsector { numlines: rd_i16(d, i * 4) as u16 as usize, firstline: rd_i16(d, i * 4 + 2) as u16 as usize, sector: 0 });
        }
        // sides
        let d = wad.lump(lumpnum + 3);
        for i in 0..d.len() / 30 {
            let p = i * 30;
            lv.sides.push(Side {
                textureoffset: rd_i16(d, p) << 16,
                rowoffset: rd_i16(d, p + 2) << 16,
                toptexture: texnum(&d[p + 4..p + 12]),
                bottomtexture: texnum(&d[p + 12..p + 20]),
                midtexture: texnum(&d[p + 20..p + 28]),
                sector: rd_i16(d, p + 28) as usize,
            });
        }
        // lines
        let d = wad.lump(lumpnum + 2);
        for i in 0..d.len() / 14 {
            let p = i * 14;
            let v1 = rd_i16(d, p) as u16 as usize;
            let v2 = rd_i16(d, p + 2) as u16 as usize;
            let a = lv.vertexes[v1];
            let b = lv.vertexes[v2];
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
            let s0 = rd_i16(d, p + 10);
            let s1 = rd_i16(d, p + 12);
            if s0 == -1 {
                fatal("P_LoadLineDefs: line without front side");
            }
            let frontsector = lv.sides[s0 as usize].sector;
            let backsector = if s1 != -1 { Some(lv.sides[s1 as usize].sector) } else { None };
            lv.lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd_i16(d, p + 4),
                special: rd_i16(d, p + 6),
                tag: rd_i16(d, p + 8),
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // segs
        let d = wad.lump(lumpnum + 5);
        for i in 0..d.len() / 12 {
            let p = i * 12;
            let linedef = rd_i16(d, p + 6) as u16 as usize;
            let side = rd_i16(d, p + 8) as usize & 1;
            let ldef = &lv.lines[linedef];
            let sidenum = ldef.sidenum[side];
            if sidenum < 0 {
                fatal("P_LoadSegs: seg on a missing side");
            }
            let frontsector = lv.sides[sidenum as usize].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let o = ldef.sidenum[side ^ 1];
                if o < 0 { Some(lv.numsectors) } else { Some(lv.sides[o as usize].sector) }
            } else {
                None
            };
            lv.segs.push(Seg {
                v1: rd_i16(d, p) as u16 as usize,
                v2: rd_i16(d, p + 2) as u16 as usize,
                angle: (rd_i16(d, p + 4) as u32) << 16,
                linedef,
                sidedef: sidenum as usize,
                offset: rd_i16(d, p + 10) << 16,
                frontsector,
                backsector,
            });
        }
        for ss in lv.subsectors.iter_mut() {
            ss.sector = lv.sides[lv.segs[ss.firstline].sidedef].sector;
        }
        // blockmap
        let d = wad.lump(lumpnum + 10);
        lv.blockmaplump = (0..d.len() / 2).map(|i| rd_i16(d, i * 2)).collect();
        lv.bmaporgx = lv.blockmaplump[0] << 16;
        lv.bmaporgy = lv.blockmaplump[1] << 16;
        lv.bmapwidth = lv.blockmaplump[2];
        lv.bmapheight = lv.blockmaplump[3];
        lv.blocklinks = vec![None; (lv.bmapwidth * lv.bmapheight).max(0) as usize];
        // group lines
        let nsec = lv.numsectors;
        let mut counts = vec![0usize; nsec];
        for l in &lv.lines {
            counts[l.frontsector] += 1;
            if let Some(b) = l.backsector {
                if b != l.frontsector {
                    counts[b] += 1;
                }
            }
        }
        let mut start = 0;
        for s in 0..nsec {
            lv.sectors[s].line_start = start;
            lv.sectors[s].linecount = 0;
            start += counts[s];
        }
        lv.linebuffer = vec![0; start];
        for (li, l) in lv.lines.iter().enumerate() {
            let f = l.frontsector;
            let s = &mut lv.sectors[f];
            lv.linebuffer[s.line_start + s.linecount] = li;
            s.linecount += 1;
            if let Some(b) = l.backsector {
                if b != f {
                    let s = &mut lv.sectors[b];
                    lv.linebuffer[s.line_start + s.linecount] = li;
                    s.linecount += 1;
                }
            }
        }
        for s in 0..nsec {
            let mut bx = clear_box();
            let (st, cnt) = (lv.sectors[s].line_start, lv.sectors[s].linecount);
            for k in 0..cnt {
                let l = &lv.lines[lv.linebuffer[st + k]];
                let a = lv.vertexes[l.v1];
                let b = lv.vertexes[l.v2];
                box_add(&mut bx, a.x, a.y);
                box_add(&mut bx, b.x, b.y);
            }
            let sec = &mut lv.sectors[s];
            sec.soundorg_x = bx[BOXRIGHT].wrapping_add(bx[BOXLEFT]) / 2;
            sec.soundorg_y = bx[BOXTOP].wrapping_add(bx[BOXBOTTOM]) / 2;
            let mut block = (bx[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if block >= lv.bmapheight {
                block = lv.bmapheight - 1;
            }
            sec.blockbox[BOXTOP] = block;
            let mut block = (bx[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if block < 0 {
                block = 0;
            }
            sec.blockbox[BOXBOTTOM] = block;
            let mut block = (bx[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if block >= lv.bmapwidth {
                block = lv.bmapwidth - 1;
            }
            sec.blockbox[BOXRIGHT] = block;
            let mut block = (bx[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if block < 0 {
                block = 0;
            }
            sec.blockbox[BOXLEFT] = block;
        }
        // reject
        let total = lv.linebuffer.len() as i32;
        let need = (nsec * nsec + 7) / 8;
        let mut rej = wad.lump(lumpnum + 9).to_vec();
        if rej.len() < need {
            let mut pad = vec![];
            pad.extend_from_slice(&(24 + 4 * total).to_le_bytes());
            pad.extend_from_slice(&0i32.to_le_bytes());
            pad.extend_from_slice(&50i32.to_le_bytes());
            pad.extend_from_slice(&0x1D4A11i32.to_le_bytes());
            let mut k = 0;
            while rej.len() < need {
                rej.push(if k < 16 { pad[k] } else { 0 });
                k += 1;
            }
        }
        lv.rejectmatrix = rej;
        // things
        let d = wad.lump(lumpnum + 1);
        for i in 0..d.len() / 10 {
            let p = i * 10;
            lv.things.push(MapThing {
                x: rd_i16(d, p) as i16,
                y: rd_i16(d, p + 2) as i16,
                angle: rd_i16(d, p + 4) as i16,
                typ: rd_i16(d, p + 6) as i16,
                options: rd_i16(d, p + 8) as i16,
            });
        }
        lv
    }

    #[inline]
    pub fn sector_line(&self, k: usize) -> usize {
        self.linebuffer[k]
    }
}
