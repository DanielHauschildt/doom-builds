//! Map structures and loading (chapter 03 §2).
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

pub const MAPBLOCKSHIFT: i32 = FRACBITS + 7;
pub const MAXRADIUS: i32 = 32 * FRACUNIT;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex { pub x: Fixed, pub y: Fixed }

#[derive(Clone, Default, Debug)]
pub struct Sector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32, // kept within i16 semantics
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: Option<usize>,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<usize>,
    pub specialdata: Option<usize>,
    pub lines_start: usize,
    pub linecount: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slope { Horizontal, Vertical, Positive, Negative }

#[derive(Clone, Debug)]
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
    pub slopetype: Slope,
    pub frontsector: Option<usize>,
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

#[derive(Clone, Debug)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Subsector { pub numlines: usize, pub firstline: usize, pub sector: usize }

#[derive(Clone, Copy, Debug, Default)]
pub struct Node {
    pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapThing { pub x: i16, pub y: i16, pub angle: i16, pub type_: i16, pub options: i16 }

#[derive(Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>, // may contain one extra made-up sector at the end
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub linebuffer: Vec<usize>,
    pub reject: Vec<u8>,
    pub blockmaplump: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<usize>>,
    pub things: Vec<MapThing>,
}

pub trait TexLookup {
    fn texture_num(&self, name: &[u8]) -> i32;
    fn flat_num(&self, name: &[u8]) -> i32;
}

impl Level {
    pub fn empty() -> Level {
        Level { vertexes: vec![], sectors: vec![], numsectors: 0, sides: vec![], lines: vec![], segs: vec![], subsectors: vec![], nodes: vec![], linebuffer: vec![], reject: vec![], blockmaplump: vec![], bmaporgx: 0, bmaporgy: 0, bmapwidth: 0, bmapheight: 0, blocklinks: vec![], things: vec![] }
    }

    pub fn load(wad: &Wad, lumpnum: usize, tex: &dyn TexLookup) -> Level {
        let get = |i: usize| -> std::rc::Rc<Vec<u8>> {
            if lumpnum + i >= wad.lumps.len() { fatal("map lump missing"); }
            wad.lump(lumpnum + i)
        };
        let mut lv = Level::empty();
        // vertexes
        let d = get(4);
        for i in 0..d.len() / 4 {
            lv.vertexes.push(Vertex { x: (rd16(&d, i * 4) as i32) << FRACBITS, y: (rd16(&d, i * 4 + 2) as i32) << FRACBITS });
        }
        // sectors
        let d = get(8);
        for i in 0..d.len() / 26 {
            let o = i * 26;
            lv.sectors.push(Sector {
                floorheight: (rd16(&d, o) as i32) << FRACBITS,
                ceilingheight: (rd16(&d, o + 2) as i32) << FRACBITS,
                floorpic: tex.flat_num(&d[o + 4..o + 12]),
                ceilingpic: tex.flat_num(&d[o + 12..o + 20]),
                lightlevel: rd16(&d, o + 20) as i32,
                special: rd16(&d, o + 22) as i32,
                tag: rd16(&d, o + 24) as i32,
                ..Default::default()
            });
        }
        lv.numsectors = lv.sectors.len();
        // the made-up sector for two-sided segs without a back side
        lv.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() });
        // sides
        let d = get(3);
        for i in 0..d.len() / 30 {
            let o = i * 30;
            let sec = rd16(&d, o + 28) as i32;
            let sec = if sec < 0 || sec as usize >= lv.numsectors { lv.numsectors } else { sec as usize };
            lv.sides.push(Side {
                textureoffset: (rd16(&d, o) as i32) << FRACBITS,
                rowoffset: (rd16(&d, o + 2) as i32) << FRACBITS,
                toptexture: tex.texture_num(&d[o + 4..o + 12]),
                bottomtexture: tex.texture_num(&d[o + 12..o + 20]),
                midtexture: tex.texture_num(&d[o + 20..o + 28]),
                sector: sec,
            });
        }
        // lines
        let d = get(2);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = lv.vertexes[rdu16(&d, o) as usize];
            let v2 = lv.vertexes[rdu16(&d, o + 2) as usize];
            let dx = v2.x.wrapping_sub(v1.x);
            let dy = v2.y.wrapping_sub(v1.y);
            let slopetype = if dx == 0 { Slope::Vertical } else if dy == 0 { Slope::Horizontal } else if fixed_div(dy, dx) > 0 { Slope::Positive } else { Slope::Negative };
            let mut bbox = [0; 4];
            if v1.x < v2.x { bbox[BOXLEFT] = v1.x; bbox[BOXRIGHT] = v2.x; } else { bbox[BOXLEFT] = v2.x; bbox[BOXRIGHT] = v1.x; }
            if v1.y < v2.y { bbox[BOXBOTTOM] = v1.y; bbox[BOXTOP] = v2.y; } else { bbox[BOXBOTTOM] = v2.y; bbox[BOXTOP] = v1.y; }
            let s0 = rd16(&d, o + 10) as i32;
            let s1 = rd16(&d, o + 12) as i32;
            let frontsector = if s0 != -1 { Some(lv.sides[s0 as usize].sector) } else { None };
            if frontsector.is_none() { fatal("line without front sector"); }
            let backsector = if s1 != -1 { Some(lv.sides[s1 as usize].sector) } else { None };
            lv.lines.push(Line {
                v1, v2, dx, dy,
                flags: rd16(&d, o + 4) as i32,
                special: rd16(&d, o + 6) as i32,
                tag: rd16(&d, o + 8) as i32,
                sidenum: [s0, s1], bbox, slopetype, frontsector, backsector, validcount: 0,
            });
        }
        // subsectors
        let d = get(6);
        for i in 0..d.len() / 4 {
            lv.subsectors.push(Subsector { numlines: rdu16(&d, i * 4) as usize, firstline: rdu16(&d, i * 4 + 2) as usize, sector: 0 });
        }
        // nodes
        let d = get(7);
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut n = Node {
                x: (rd16(&d, o) as i32) << FRACBITS, y: (rd16(&d, o + 2) as i32) << FRACBITS,
                dx: (rd16(&d, o + 4) as i32) << FRACBITS, dy: (rd16(&d, o + 6) as i32) << FRACBITS,
                ..Default::default()
            };
            for j in 0..2 {
                n.children[j] = rdu16(&d, o + 24 + j * 2);
                for k in 0..4 { n.bbox[j][k] = (rd16(&d, o + 8 + j * 8 + k * 2) as i32) << FRACBITS; }
            }
            lv.nodes.push(n);
        }
        // segs
        let d = get(5);
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let v1 = lv.vertexes[rdu16(&d, o) as usize];
            let v2 = lv.vertexes[rdu16(&d, o + 2) as usize];
            let angle = ((rd16(&d, o + 4) as i32) << 16) as u32;
            let linedef = rdu16(&d, o + 6) as usize;
            let side = rd16(&d, o + 8) as usize & 1;
            let offset = (rd16(&d, o + 10) as i32) << 16;
            let ldef = &lv.lines[linedef];
            let sn = ldef.sidenum[side];
            if sn < 0 { fatal("seg with missing side"); }
            let sidedef = sn as usize;
            let frontsector = lv.sides[sidedef].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let o = ldef.sidenum[side ^ 1];
                if o >= 0 { Some(lv.sides[o as usize].sector) } else { Some(lv.numsectors) }
            } else { None };
            lv.segs.push(Seg { v1, v2, offset, angle, sidedef, linedef, frontsector, backsector });
        }
        // blockmap
        let d = get(10);
        for i in 0..d.len() / 2 { lv.blockmaplump.push(rd16(&d, i * 2)); }
        if lv.blockmaplump.len() < 4 { lv.blockmaplump.resize(4, 0); }
        lv.bmaporgx = (lv.blockmaplump[0] as i32) << FRACBITS;
        lv.bmaporgy = (lv.blockmaplump[1] as i32) << FRACBITS;
        lv.bmapwidth = lv.blockmaplump[2] as i32;
        lv.bmapheight = lv.blockmaplump[3] as i32;
        lv.blocklinks = vec![None; (lv.bmapwidth.max(0) * lv.bmapheight.max(0)) as usize];
        // things
        let d = get(1);
        for i in 0..d.len() / 10 {
            let o = i * 10;
            lv.things.push(MapThing { x: rd16(&d, o), y: rd16(&d, o + 2), angle: rd16(&d, o + 4), type_: rd16(&d, o + 6), options: rd16(&d, o + 8) });
        }
        lv.group_lines();
        // reject
        let d = get(9);
        lv.reject = d.to_vec();
        let full = (lv.numsectors * lv.numsectors + 7) / 8;
        if lv.reject.len() < full {
            let n = lv.linebuffer.len() as i32;
            let mut pad: Vec<u8> = Vec::new();
            pad.extend_from_slice(&(4 * n + 24).to_le_bytes());
            pad.extend_from_slice(&0i32.to_le_bytes());
            pad.extend_from_slice(&[50, 0, 0, 0]);
            pad.extend_from_slice(&[0x11, 0x4A, 0x1D, 0]);
            for b in pad { if lv.reject.len() < full { lv.reject.push(b); } }
            lv.reject.resize(full, 0);
        }
        lv
    }

    fn group_lines(&mut self) {
        for i in 0..self.subsectors.len() {
            let seg = &self.segs[self.subsectors[i].firstline.min(self.segs.len().saturating_sub(1))];
            self.subsectors[i].sector = self.sides[seg.sidedef].sector;
        }
        let ns = self.numsectors;
        let mut lb = Vec::new();
        for s in 0..ns {
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            let start = lb.len();
            for (li, l) in self.lines.iter().enumerate() {
                if l.frontsector == Some(s) || l.backsector == Some(s) {
                    lb.push(li);
                    for v in [l.v1, l.v2] {
                        if v.x < bbox[BOXLEFT] { bbox[BOXLEFT] = v.x; } else if v.x > bbox[BOXRIGHT] { bbox[BOXRIGHT] = v.x; }
                        if v.y < bbox[BOXBOTTOM] { bbox[BOXBOTTOM] = v.y; } else if v.y > bbox[BOXTOP] { bbox[BOXTOP] = v.y; }
                    }
                }
            }
            let sec = &mut self.sectors[s];
            sec.lines_start = start;
            sec.linecount = lb.len() - start;
            if sec.linecount == 0 {
                sec.soundorg_x = 0; sec.soundorg_y = 0;
            } else {
                sec.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                sec.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let mut b = (bbox[BOXTOP].wrapping_sub(self.bmaporgy).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b >= self.bmapheight { b = self.bmapheight - 1; }
            sec.blockbox[BOXTOP] = b;
            let mut b = (bbox[BOXBOTTOM].wrapping_sub(self.bmaporgy).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b < 0 { b = 0; }
            sec.blockbox[BOXBOTTOM] = b;
            let mut b = (bbox[BOXRIGHT].wrapping_sub(self.bmaporgx).wrapping_add(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b >= self.bmapwidth { b = self.bmapwidth - 1; }
            sec.blockbox[BOXRIGHT] = b;
            let mut b = (bbox[BOXLEFT].wrapping_sub(self.bmaporgx).wrapping_sub(MAXRADIUS)) >> MAPBLOCKSHIFT;
            if b < 0 { b = 0; }
            sec.blockbox[BOXLEFT] = b;
        }
        self.linebuffer = lb;
    }

    /// Lines of a sector.
    #[inline]
    pub fn sector_lines(&self, s: usize) -> &[usize] {
        let sec = &self.sectors[s];
        &self.linebuffer[sec.lines_start..sec.lines_start + sec.linecount]
    }

    /// Line list of a blockmap cell (as offsets into blockmaplump).
    #[inline]
    pub fn block_list_start(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x >= self.bmapwidth || y >= self.bmapheight { return None; }
        let idx = 4 + (y * self.bmapwidth + x) as usize;
        let off = *self.blockmaplump.get(idx)? as u16 as usize;
        Some(off)
    }
}
