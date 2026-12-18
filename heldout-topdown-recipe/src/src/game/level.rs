//! Map data of a level (chapter 03 §2) and the structures that live in it.
use super::fixed::*;
use super::wad::*;

pub type MobjId = usize;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlopeType {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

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
    /// stored in 16 bits with a sign
    pub lightlevel: i16,
    pub special: i16,
    pub tag: i16,
    pub soundtraversed: i32,
    pub soundtarget: Option<MobjId>,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<MobjId>,
    /// attached mover (index into the mover list)
    pub specialdata: Option<usize>,
    pub line_start: usize,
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

#[derive(Clone, Debug)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i16,
    pub special: i16,
    pub tag: i16,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: SlopeType,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SegBack {
    None,
    Sector(usize),
    /// the made-up sector of chapter 03 §2.5
    Fake,
}

#[derive(Clone, Debug)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: Angle,
    pub side: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: SegBack,
}

#[derive(Clone, Debug)]
pub struct Subsector {
    pub numlines: usize,
    pub firstline: usize,
    pub sector: usize,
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

#[derive(Clone, Copy, Debug, Default)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub kind: i16,
    pub options: i16,
}

#[derive(Clone, Default)]
pub struct MapData {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub reject: Vec<u8>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    /// number of cells the block lists were made for
    pub blocklinks: Vec<Option<MobjId>>,
    /// the lists of lines of all sectors, one after another
    pub linebuffer: Vec<usize>,
}

/// Floor and ceiling of the made-up sector (chapter 03 §2.5).
pub const FAKE_FLOOR: Fixed = 1675863;
pub const FAKE_CEIL: Fixed = 7341812;

pub struct TexLookup<'a> {
    pub tex: &'a dyn Fn(&[u8]) -> Result<i32, String>,
    pub flat: &'a dyn Fn(&[u8]) -> Result<i32, String>,
}

impl MapData {
    pub fn load(wad: &Wad, mapname: &str, lk: &TexLookup) -> Result<MapData, String> {
        let base = wad.check(mapname).ok_or_else(|| format!("W_GetNumForName: {} not found!", mapname))?;
        let l = |k: usize| -> &[u8] {
            if base + k < wad.len() {
                wad.data(base + k)
            } else {
                &[]
            }
        };
        // vertexes
        let d = l(4);
        let vertexes: Vec<Vertex> = (0..d.len() / 4)
            .map(|i| Vertex { x: (rd_i16(d, i * 4) as i32) << 16, y: (rd_i16(d, i * 4 + 2) as i32) << 16 })
            .collect();
        // sectors
        let d = l(8);
        let mut sectors = Vec::new();
        for i in 0..d.len() / 26 {
            let o = i * 26;
            sectors.push(Sector {
                floorheight: (rd_i16(d, o) as i32) << 16,
                ceilingheight: (rd_i16(d, o + 2) as i32) << 16,
                floorpic: (lk.flat)(&d[o + 4..o + 12])?,
                ceilingpic: (lk.flat)(&d[o + 12..o + 20])?,
                lightlevel: rd_i16(d, o + 20),
                special: rd_i16(d, o + 22),
                tag: rd_i16(d, o + 24),
                ..Default::default()
            });
        }
        // sides
        let d = l(3);
        let mut sides = Vec::new();
        for i in 0..d.len() / 30 {
            let o = i * 30;
            sides.push(Side {
                textureoffset: (rd_i16(d, o) as i32) << 16,
                rowoffset: (rd_i16(d, o + 2) as i32) << 16,
                toptexture: (lk.tex)(&d[o + 4..o + 12])?,
                bottomtexture: (lk.tex)(&d[o + 12..o + 20])?,
                midtexture: (lk.tex)(&d[o + 20..o + 28])?,
                sector: rd_i16(d, o + 28) as u16 as usize,
            });
        }
        // lines
        let d = l(2);
        let mut lines = Vec::new();
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = rd_u16(d, o) as usize;
            let v2 = rd_u16(d, o + 2) as usize;
            let a = vertexes[v1];
            let b = vertexes[v2];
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
            let s0 = rd_i16(d, o + 10) as i32;
            let s1 = rd_i16(d, o + 12) as i32;
            let bbox = [a.y.max(b.y), a.y.min(b.y), a.x.min(b.x), a.x.max(b.x)];
            if s0 < 0 || s0 as usize >= sides.len() {
                return Err(format!("line {} has no front sector", i));
            }
            let frontsector = sides[s0 as usize].sector;
            let backsector = if s1 != -1 { Some(sides[s1 as usize].sector) } else { None };
            lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd_i16(d, o + 4),
                special: rd_i16(d, o + 6),
                tag: rd_i16(d, o + 8),
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // segs
        let d = l(5);
        let mut segs = Vec::new();
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let linedef = rd_u16(d, o + 6) as usize;
            let side = rd_i16(d, o + 8) as usize & 1;
            let ln = &lines[linedef];
            let sidenum = ln.sidenum[side];
            if sidenum < 0 {
                return Err(format!("seg {} has no side", i));
            }
            let frontsector = sides[sidenum as usize].sector;
            let backsector = if (ln.flags as i32) & ML_TWOSIDED != 0 {
                let other = ln.sidenum[side ^ 1];
                if other >= 0 {
                    SegBack::Sector(sides[other as usize].sector)
                } else {
                    SegBack::Fake
                }
            } else {
                SegBack::None
            };
            segs.push(Seg {
                v1: rd_u16(d, o) as usize,
                v2: rd_u16(d, o + 2) as usize,
                angle: (rd_i16(d, o + 4) as u16 as u32) << 16,
                linedef,
                offset: (rd_i16(d, o + 10) as i32) << 16,
                side: sidenum as usize,
                frontsector,
                backsector,
            });
        }
        // subsectors
        let d = l(6);
        let mut subsectors = Vec::new();
        for i in 0..d.len() / 4 {
            let numlines = rd_u16(d, i * 4) as usize;
            let firstline = rd_u16(d, i * 4 + 2) as usize;
            let sector = if firstline < segs.len() { segs[firstline].frontsector } else { 0 };
            subsectors.push(Subsector { numlines, firstline, sector });
        }
        // nodes
        let d = l(7);
        let mut nodes = Vec::new();
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut bbox = [[0; 4]; 2];
            for j in 0..2 {
                for k in 0..4 {
                    bbox[j][k] = (rd_i16(d, o + 8 + j * 8 + k * 2) as i32) << 16;
                }
            }
            nodes.push(Node {
                x: (rd_i16(d, o) as i32) << 16,
                y: (rd_i16(d, o + 2) as i32) << 16,
                dx: (rd_i16(d, o + 4) as i32) << 16,
                dy: (rd_i16(d, o + 6) as i32) << 16,
                bbox,
                children: [rd_u16(d, o + 24), rd_u16(d, o + 26)],
            });
        }
        // things
        let d = l(1);
        let things = (0..d.len() / 10)
            .map(|i| {
                let o = i * 10;
                MapThing {
                    x: rd_i16(d, o),
                    y: rd_i16(d, o + 2),
                    angle: rd_i16(d, o + 4),
                    kind: rd_i16(d, o + 6),
                    options: rd_i16(d, o + 8),
                }
            })
            .collect();
        // blockmap
        let d = l(10);
        let blockmap: Vec<i16> = (0..d.len() / 2).map(|i| rd_i16(d, i * 2)).collect();
        let (bmaporgx, bmaporgy, bmapwidth, bmapheight) = if blockmap.len() >= 4 {
            ((blockmap[0] as i32) << 16, (blockmap[1] as i32) << 16, blockmap[2] as i32, blockmap[3] as i32)
        } else {
            (0, 0, 0, 0)
        };
        let ncells = (bmapwidth.max(0) * bmapheight.max(0)) as usize;

        // the lists of lines of the sectors
        let mut counts = vec![0usize; sectors.len()];
        for ln in &lines {
            counts[ln.frontsector] += 1;
            if let Some(b) = ln.backsector {
                if b != ln.frontsector {
                    counts[b] += 1;
                }
            }
        }
        let mut start = 0;
        for (i, s) in sectors.iter_mut().enumerate() {
            s.line_start = start;
            s.linecount = 0;
            start += counts[i];
        }
        let mut linebuffer = vec![0usize; start];
        for (li, ln) in lines.iter().enumerate() {
            let f = ln.frontsector;
            linebuffer[sectors[f].line_start + sectors[f].linecount] = li;
            sectors[f].linecount += 1;
            if let Some(b) = ln.backsector {
                if b != f {
                    linebuffer[sectors[b].line_start + sectors[b].linecount] = li;
                    sectors[b].linecount += 1;
                }
            }
        }
        // centers and block ranges
        for s in sectors.iter_mut() {
            let mut west = MAXINT;
            let mut south = MAXINT;
            let mut east = MININT;
            let mut north = MININT;
            for k in 0..s.linecount {
                let ln = &lines[linebuffer[s.line_start + k]];
                for v in [ln.v1, ln.v2] {
                    let p = vertexes[v];
                    if p.x < west {
                        west = p.x;
                    } else if p.x > east {
                        east = p.x;
                    }
                    if p.y < south {
                        south = p.y;
                    } else if p.y > north {
                        north = p.y;
                    }
                }
            }
            if s.linecount == 0 {
                s.soundorg_x = 0;
                s.soundorg_y = 0;
            } else {
                s.soundorg_x = west.wrapping_add(east) / 2;
                s.soundorg_y = south.wrapping_add(north) / 2;
            }
            let mut b = north.wrapping_sub(bmaporgy).wrapping_add(32 << 16) >> 23;
            if b >= bmapheight {
                b = bmapheight - 1;
            }
            s.blockbox[BOXTOP] = b;
            let mut b = south.wrapping_sub(bmaporgy).wrapping_sub(32 << 16) >> 23;
            if b < 0 {
                b = 0;
            }
            s.blockbox[BOXBOTTOM] = b;
            let mut b = east.wrapping_sub(bmaporgx).wrapping_add(32 << 16) >> 23;
            if b >= bmapwidth {
                b = bmapwidth - 1;
            }
            s.blockbox[BOXRIGHT] = b;
            let mut b = west.wrapping_sub(bmaporgx).wrapping_sub(32 << 16) >> 23;
            if b < 0 {
                b = 0;
            }
            s.blockbox[BOXLEFT] = b;
        }
        // sight table, with the bytes after its end (chapter 03 §2.9)
        let mut reject = l(9).to_vec();
        let need = (sectors.len() * sectors.len() + 7) / 8;
        if reject.len() < need {
            let mut pad = Vec::new();
            let v = (4 * linebuffer.len() as u32 + 24).to_le_bytes();
            pad.extend_from_slice(&v);
            pad.extend_from_slice(&[0, 0, 0, 0]);
            pad.extend_from_slice(&[50, 0, 0, 0]);
            pad.extend_from_slice(&[0x11, 0x4A, 0x1D, 0]);
            let mut k = 0;
            while reject.len() < need {
                reject.push(if k < pad.len() { pad[k] } else { 0 });
                k += 1;
            }
        }
        Ok(MapData {
            vertexes,
            sectors,
            sides,
            lines,
            segs,
            subsectors,
            nodes,
            things,
            reject,
            blockmap,
            bmaporgx,
            bmaporgy,
            bmapwidth,
            bmapheight,
            blocklinks: vec![None; ncells],
            linebuffer,
        })
    }

    #[inline]
    pub fn sector_line(&self, sec: usize, k: usize) -> usize {
        self.linebuffer[self.sectors[sec].line_start + k]
    }

    /// The side of a line (chapter 05 §1.1): 0 front, 1 back.
    pub fn point_on_line_side(&self, x: Fixed, y: Fixed, line: usize) -> i32 {
        let ln = &self.lines[line];
        let v1 = self.vertexes[ln.v1];
        point_on_line_side(x, y, v1.x, v1.y, ln.dx, ln.dy)
    }

    /// Subsector of a point (chapter 05 §1.3).
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let node = &self.nodes[nodenum as usize];
            let side = node_point_on_side(x, y, node);
            nodenum = node.children[side];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }
}

/// §1.1 side test for a line given by a point and lengths.
pub fn point_on_line_side(x: Fixed, y: Fixed, lx: Fixed, ly: Fixed, ldx: Fixed, ldy: Fixed) -> i32 {
    if ldx == 0 {
        if x <= lx {
            return (ldy > 0) as i32;
        }
        return (ldy < 0) as i32;
    }
    if ldy == 0 {
        if y <= ly {
            return (ldx < 0) as i32;
        }
        return (ldx > 0) as i32;
    }
    let dx = x.wrapping_sub(lx);
    let dy = y.wrapping_sub(ly);
    let left = fixed_mul(ldy >> FRACBITS, dx);
    let right = fixed_mul(dy, ldx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

/// Side of a point for the tree of splits (chapter 05 §1.3).
pub fn node_point_on_side(x: Fixed, y: Fixed, node: &Node) -> usize {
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
    // the quick sign test of §1.2 step 1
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
