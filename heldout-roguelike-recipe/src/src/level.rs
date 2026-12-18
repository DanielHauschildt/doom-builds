//! Maps and level data (chapter 03 §2), texture definitions (§4.2 to §4.4).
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

pub type MobjId = u32;
pub const NOMOBJ: MobjId = u32::MAX;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slope {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

#[derive(Clone, Copy, Default)]
pub struct Vertex {
    pub x: Fixed,
    pub y: Fixed,
}

#[derive(Clone)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32, // kept within 16 bits with a sign
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: MobjId,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: MobjId,
    pub specialdata: Option<usize>,
    pub line_start: usize,
    pub line_count: usize,
}

#[derive(Clone, Copy)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Copy)]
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
    pub slopetype: Slope,
    pub frontsector: Option<usize>,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Copy)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub side: usize,
    pub frontsector: usize,
    /// Back sector; may be the made-up sector (index `numsectors`).
    pub backsector: Option<usize>,
}

#[derive(Clone, Copy)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Copy)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

pub const NF_SUBSECTOR: u16 = 0x8000;

pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub linebuffer: Vec<usize>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<MobjId>,
    pub rejectmatrix: Vec<u8>,
}

fn s16(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
fn u16_(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}

pub struct TextureDef {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<(i32, i32, Option<usize>)>, // originx, originy, lump
}

pub struct Graphics {
    pub textures: Vec<TextureDef>,
    pub firstflat: usize,
    pub numflats: usize,
    pub skyflatnum: i32,
}

impl Graphics {
    pub fn load(wad: &Wad) -> Graphics {
        // PNAMES
        let pn = wad.lump_name("PNAMES");
        let n = i32::from_le_bytes([pn[0], pn[1], pn[2], pn[3]]).max(0) as usize;
        let mut patchlumps = Vec::with_capacity(n);
        for i in 0..n {
            let nm = norm_name(&pn[4 + i * 8..4 + i * 8 + 8]);
            patchlumps.push((wad.check_num8(&nm), nm));
        }
        let mut textures = Vec::new();
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let Some(li) = wad.check_num(tl) else { continue };
            let d = wad.lump(li);
            let cnt = i32::from_le_bytes([d[0], d[1], d[2], d[3]]).max(0) as usize;
            for i in 0..cnt {
                let off = i32::from_le_bytes([d[4 + i * 4], d[5 + i * 4], d[6 + i * 4], d[7 + i * 4]]);
                if off < 0 || off as usize > d.len() {
                    crate::fatal(&format!("R_InitTextures: bad texture directory in {}", tl));
                }
                let o = off as usize;
                let name = norm_name(&d[o..o + 8]);
                let width = s16(d, o + 12) as i32;
                let height = s16(d, o + 14) as i32;
                let np = s16(d, o + 20).max(0) as usize;
                let mut patches = Vec::new();
                for p in 0..np {
                    let po = o + 22 + p * 10;
                    let ox = s16(d, po) as i32;
                    let oy = s16(d, po + 2) as i32;
                    let pnum = s16(d, po + 4) as i32;
                    let lump = if pnum >= 0 && (pnum as usize) < patchlumps.len() { patchlumps[pnum as usize].0 } else { None };
                    if lump.is_none() {
                        crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                    }
                    patches.push((ox, oy, lump));
                }
                textures.push(TextureDef { name, width, height, patches });
            }
        }
        let fs = wad.check_num("F_START").unwrap_or_else(|| crate::fatal("F_START missing"));
        let fe = wad.check_num("F_END").unwrap_or_else(|| crate::fatal("F_END missing"));
        let firstflat = fs + 1;
        let numflats = fe.saturating_sub(firstflat);
        let mut g = Graphics { textures, firstflat, numflats, skyflatnum: 0 };
        g.skyflatnum = g.flat_num(wad, "F_SKY1");
        g
    }

    pub fn check_texture(&self, name: &[u8; 8]) -> Option<i32> {
        if name[0] == b'-' {
            return Some(0);
        }
        self.textures.iter().position(|t| &t.name == name).map(|i| i as i32)
    }
    pub fn texture_num(&self, name: &[u8; 8]) -> i32 {
        match self.check_texture(name) {
            Some(n) => n,
            None => crate::fatal(&format!("R_TextureNumForName: {} not found", name_str(name))),
        }
    }
    pub fn flat_num(&self, wad: &Wad, name: &str) -> i32 {
        match wad.check_num(name) {
            Some(l) => l as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name)),
        }
    }
    pub fn flat_num8(&self, wad: &Wad, name: &[u8; 8]) -> i32 {
        match wad.check_num8(name) {
            Some(l) => l as i32 - self.firstflat as i32,
            None => crate::fatal(&format!("R_FlatNumForName: {} not found", name_str(name))),
        }
    }
}

impl Level {
    pub fn empty() -> Level {
        Level {
            vertexes: Vec::new(),
            sectors: Vec::new(),
            numsectors: 0,
            sides: Vec::new(),
            lines: Vec::new(),
            segs: Vec::new(),
            subsectors: Vec::new(),
            nodes: Vec::new(),
            things: Vec::new(),
            linebuffer: Vec::new(),
            blockmap: Vec::new(),
            bmaporgx: 0,
            bmaporgy: 0,
            bmapwidth: 0,
            bmapheight: 0,
            blocklinks: Vec::new(),
            rejectmatrix: Vec::new(),
        }
    }

    pub fn load(wad: &Wad, gfx: &Graphics, mapname: &str) -> Level {
        let base = match wad.check_num(mapname) {
            Some(b) => b,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", mapname)),
        };
        if base + 10 >= wad.lumps.len() {
            crate::fatal(&format!("map {} is incomplete", mapname));
        }
        // vertexes
        let d = wad.lump(base + 4);
        let vertexes: Vec<Vertex> = (0..d.len() / 4)
            .map(|i| Vertex { x: (s16(d, i * 4) as i32) << 16, y: (s16(d, i * 4 + 2) as i32) << 16 })
            .collect();
        // sectors
        let d = wad.lump(base + 8);
        let mut sectors: Vec<Sector> = (0..d.len() / 26)
            .map(|i| {
                let o = i * 26;
                Sector {
                    floorheight: (s16(d, o) as i32) << 16,
                    ceilingheight: (s16(d, o + 2) as i32) << 16,
                    floorpic: gfx.flat_num8(wad, &norm_name(&d[o + 4..o + 12])),
                    ceilingpic: gfx.flat_num8(wad, &norm_name(&d[o + 12..o + 20])),
                    lightlevel: s16(d, o + 20) as i32,
                    special: s16(d, o + 22) as i32,
                    tag: s16(d, o + 24) as i32,
                    soundtraversed: 0,
                    soundtarget: NOMOBJ,
                    blockbox: [0; 4],
                    soundorg_x: 0,
                    soundorg_y: 0,
                    validcount: 0,
                    thinglist: NOMOBJ,
                    specialdata: None,
                    line_start: 0,
                    line_count: 0,
                }
            })
            .collect();
        let numsectors = sectors.len();
        // the made-up sector for two-sided pieces without a back side
        sectors.push(Sector {
            floorheight: 1675863,
            ceilingheight: 7341812,
            floorpic: 0,
            ceilingpic: 0,
            lightlevel: 0,
            special: 0,
            tag: 0,
            soundtraversed: 0,
            soundtarget: NOMOBJ,
            blockbox: [0; 4],
            soundorg_x: 0,
            soundorg_y: 0,
            validcount: 0,
            thinglist: NOMOBJ,
            specialdata: None,
            line_start: 0,
            line_count: 0,
        });
        // sides
        let d = wad.lump(base + 3);
        let sides: Vec<Side> = (0..d.len() / 30)
            .map(|i| {
                let o = i * 30;
                Side {
                    textureoffset: (s16(d, o) as i32) << 16,
                    rowoffset: (s16(d, o + 2) as i32) << 16,
                    toptexture: gfx.texture_num(&norm_name(&d[o + 4..o + 12])),
                    bottomtexture: gfx.texture_num(&norm_name(&d[o + 12..o + 20])),
                    midtexture: gfx.texture_num(&norm_name(&d[o + 20..o + 28])),
                    sector: s16(d, o + 28) as u16 as usize,
                }
            })
            .collect();
        // lines
        let d = wad.lump(base + 2);
        let mut lines: Vec<Line> = Vec::with_capacity(d.len() / 14);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = u16_(d, o) as usize;
            let v2 = u16_(d, o + 2) as usize;
            let (a, b) = (vertexes[v1], vertexes[v2]);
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
            let s0 = s16(d, o + 10) as i32;
            let s1 = s16(d, o + 12) as i32;
            let frontsector = if s0 != -1 { Some(sides[s0 as u16 as usize].sector) } else { None };
            let backsector = if s1 != -1 { Some(sides[s1 as u16 as usize].sector) } else { None };
            if frontsector.is_none() {
                crate::fatal(&format!("line {} has no front sector", i));
            }
            lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: s16(d, o + 4) as i32,
                special: s16(d, o + 6) as i32,
                tag: s16(d, o + 8) as i32,
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // subsectors (sector filled after segs)
        let d = wad.lump(base + 6);
        let mut subsectors: Vec<Subsector> = (0..d.len() / 4)
            .map(|i| Subsector { sector: 0, numlines: u16_(d, i * 4) as usize, firstline: u16_(d, i * 4 + 2) as usize })
            .collect();
        // nodes
        let d = wad.lump(base + 7);
        let nodes: Vec<Node> = (0..d.len() / 28)
            .map(|i| {
                let o = i * 28;
                let mut bbox = [[0; 4]; 2];
                for j in 0..2 {
                    for k in 0..4 {
                        bbox[j][k] = (s16(d, o + 8 + j * 8 + k * 2) as i32) << 16;
                    }
                }
                Node {
                    x: (s16(d, o) as i32) << 16,
                    y: (s16(d, o + 2) as i32) << 16,
                    dx: (s16(d, o + 4) as i32) << 16,
                    dy: (s16(d, o + 6) as i32) << 16,
                    bbox,
                    children: [u16_(d, o + 24), u16_(d, o + 26)],
                }
            })
            .collect();
        // segs
        let d = wad.lump(base + 5);
        let mut segs = Vec::with_capacity(d.len() / 12);
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let linedef = u16_(d, o + 6) as usize;
            let side = u16_(d, o + 8) as usize;
            let ldef = &lines[linedef];
            let sn = ldef.sidenum[side & 1];
            if sn == -1 {
                crate::fatal(&format!("seg {} uses a side that doesn't exist", i));
            }
            let sidedef = sn as u16 as usize;
            let frontsector = sides[sidedef].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[(side ^ 1) & 1];
                if other == -1 {
                    Some(numsectors)
                } else {
                    Some(sides[other as u16 as usize].sector)
                }
            } else {
                None
            };
            segs.push(Seg {
                v1: u16_(d, o) as usize,
                v2: u16_(d, o + 2) as usize,
                angle: (s16(d, o + 4) as u16 as u32) << 16,
                linedef,
                side,
                offset: (s16(d, o + 10) as i32) << 16,
                sidedef,
                frontsector,
                backsector,
            });
        }
        for ss in subsectors.iter_mut() {
            ss.sector = segs[ss.firstline].frontsector;
        }
        // reject
        let mut rejectmatrix = wad.lump(base + 9).to_vec();
        // blockmap
        let d = wad.lump(base + 10);
        let blockmap: Vec<i16> = (0..d.len() / 2).map(|i| s16(d, i * 2)).collect();
        let bmaporgx = (blockmap[0] as i32) << 16;
        let bmaporgy = (blockmap[1] as i32) << 16;
        let bmapwidth = blockmap[2] as i32;
        let bmapheight = blockmap[3] as i32;
        let blocklinks = vec![NOMOBJ; (bmapwidth.max(0) * bmapheight.max(0)) as usize];
        // sector line lists
        let mut linebuffer = Vec::new();
        for s in 0..numsectors {
            let start = linebuffer.len();
            for (li, l) in lines.iter().enumerate() {
                if l.frontsector == Some(s) || l.backsector == Some(s) {
                    linebuffer.push(li);
                }
            }
            sectors[s].line_start = start;
            sectors[s].line_count = linebuffer.len() - start;
        }
        for s in 0..numsectors {
            let (mut w, mut so, mut e, mut n) = (MAXINT, MAXINT, MININT, MININT);
            for k in 0..sectors[s].line_count {
                let l = &lines[linebuffer[sectors[s].line_start + k]];
                for v in [l.v1, l.v2] {
                    let p = vertexes[v];
                    if p.x < w {
                        w = p.x;
                    } else if p.x > e {
                        e = p.x;
                    }
                    if p.y < so {
                        so = p.y;
                    } else if p.y > n {
                        n = p.y;
                    }
                }
            }
            if sectors[s].line_count == 0 {
                sectors[s].soundorg_x = 0;
                sectors[s].soundorg_y = 0;
            } else {
                sectors[s].soundorg_x = w.wrapping_add(e) / 2;
                sectors[s].soundorg_y = so.wrapping_add(n) / 2;
            }
            // block range
            let mut top = n.wrapping_sub(bmaporgy).wrapping_add(32 << 16) >> 23;
            if top >= bmapheight {
                top = bmapheight - 1;
            }
            let mut bottom = so.wrapping_sub(bmaporgy).wrapping_sub(32 << 16) >> 23;
            if bottom < 0 {
                bottom = 0;
            }
            let mut right = e.wrapping_add(32 << 16).wrapping_sub(bmaporgx) >> 23;
            if right >= bmapwidth {
                right = bmapwidth - 1;
            }
            let mut left = w.wrapping_sub(bmaporgx).wrapping_sub(32 << 16) >> 23;
            if left < 0 {
                left = 0;
            }
            sectors[s].blockbox = [top, bottom, left, right];
        }
        // reject padding (chapter 03 §2.9)
        let need = (numsectors * numsectors + 7) / 8;
        if rejectmatrix.len() < need {
            let total = linebuffer.len() as u32;
            let mut pad: Vec<u8> = Vec::new();
            pad.extend_from_slice(&(4 * total + 24).to_le_bytes());
            pad.extend_from_slice(&[0, 0, 0, 0]);
            pad.extend_from_slice(&[50, 0, 0, 0]);
            pad.extend_from_slice(&[0x11, 0x4A, 0x1D, 0]);
            let mut k = 0;
            while rejectmatrix.len() < need {
                rejectmatrix.push(if k < pad.len() { pad[k] } else { 0 });
                k += 1;
            }
        }
        // things
        let d = wad.lump(base + 1);
        let things = (0..d.len() / 10)
            .map(|i| {
                let o = i * 10;
                MapThing { x: s16(d, o), y: s16(d, o + 2), angle: s16(d, o + 4), type_: s16(d, o + 6), options: s16(d, o + 8) }
            })
            .collect();
        Level {
            vertexes,
            sectors,
            numsectors,
            sides,
            lines,
            segs,
            subsectors,
            nodes,
            things,
            linebuffer,
            blockmap,
            bmaporgx,
            bmaporgy,
            bmapwidth,
            bmapheight,
            blocklinks,
            rejectmatrix,
        }
    }

    pub fn sector_line(&self, s: usize, k: usize) -> usize {
        self.linebuffer[self.sectors[s].line_start + k]
    }

    /// Side of a point relative to a node line (chapter 05 §1.3).
    pub fn point_on_node_side(x: Fixed, y: Fixed, n: &Node) -> usize {
        if n.dx == 0 {
            if x <= n.x {
                return (n.dy > 0) as usize;
            }
            return (n.dy < 0) as usize;
        }
        if n.dy == 0 {
            if y <= n.y {
                return (n.dx < 0) as usize;
            }
            return (n.dx > 0) as usize;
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
        if right < left {
            0
        } else {
            1
        }
    }

    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (self.nodes.len() - 1) as u16;
        while nodenum & NF_SUBSECTOR == 0 {
            let n = &self.nodes[nodenum as usize];
            let side = Self::point_on_node_side(x, y, n);
            nodenum = n.children[side];
        }
        (nodenum & !NF_SUBSECTOR) as usize
    }
}
