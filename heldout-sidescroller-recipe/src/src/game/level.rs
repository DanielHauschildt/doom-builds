//! Map data (chapter 03 §2) and its loading.
#![allow(dead_code)]
use crate::fixed::*;
use crate::wad::*;
use super::res::Res;
use super::Mid;

#[derive(Clone, Copy, Default, Debug)]
pub struct Vertex { pub x: Fixed, pub y: Fixed }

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
    pub soundtarget: Option<Mid>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    pub thinglist: Option<Mid>,
    pub specialdata: Option<usize>,
    pub lines_start: usize,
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

#[derive(Clone, Default, Debug)]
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
    pub slopetype: i32,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Default, Debug)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    /// None: no back sector. Some(usize::MAX): the made-up sector of chapter 03 §2.5
    pub backsector: Option<usize>,
}

#[derive(Clone, Default, Debug)]
pub struct Subsector { pub numlines: usize, pub firstline: usize, pub sector: usize }

#[derive(Clone, Default, Debug)]
pub struct Node {
    pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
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
    pub linebuffer: Vec<usize>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<Option<Mid>>,
    pub rejectmatrix: Vec<u8>,
    pub things: Vec<super::MapThing>,
    pub name: String,
}

impl Level {
    pub fn load(res: &Res, name: &str) -> Level {
        let w = &res.wad;
        let base = match w.find(name) { Some(i) => i, None => crate::fatal(&format!("W_GetNumForName: {name} not found!")) };
        let l = |k: usize| -> &[u8] { if base + k < w.lumps.len() { w.lump(base + k) } else { &[] } };
        let mut lv = Level { name: name.to_string(), ..Default::default() };
        // vertexes
        let d = l(4);
        for i in 0..d.len() / 4 {
            lv.vertexes.push(Vertex { x: rd16(d, i * 4) << 16, y: rd16(d, i * 4 + 2) << 16 });
        }
        // sectors
        let d = l(8);
        for i in 0..d.len() / 26 {
            let o = i * 26;
            lv.sectors.push(Sector {
                floorheight: rd16(d, o) << 16,
                ceilingheight: rd16(d, o + 2) << 16,
                floorpic: res.flat_num(&upper8(&d[o + 4..o + 12])),
                ceilingpic: res.flat_num(&upper8(&d[o + 12..o + 20])),
                lightlevel: rd16(d, o + 20),
                special: rd16(d, o + 22),
                tag: rd16(d, o + 24),
                ..Default::default()
            });
        }
        // sides
        let d = l(3);
        for i in 0..d.len() / 30 {
            let o = i * 30;
            lv.sides.push(Side {
                textureoffset: rd16(d, o) << 16,
                rowoffset: rd16(d, o + 2) << 16,
                toptexture: res.texture_num(&upper8(&d[o + 4..o + 12])),
                bottomtexture: res.texture_num(&upper8(&d[o + 12..o + 20])),
                midtexture: res.texture_num(&upper8(&d[o + 20..o + 28])),
                sector: rd16(d, o + 28) as u16 as usize,
            });
        }
        // lines
        let d = l(2);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = lv.vertexes[rdu16(d, o) as usize];
            let v2 = lv.vertexes[rdu16(d, o + 2) as usize];
            let dx = v2.x.wrapping_sub(v1.x);
            let dy = v2.y.wrapping_sub(v1.y);
            let slopetype = if dx == 0 { ST_VERTICAL } else if dy == 0 { ST_HORIZONTAL } else if fdiv(dy, dx) > 0 { ST_POSITIVE } else { ST_NEGATIVE };
            let s0 = rd16(d, o + 10);
            let s1 = rd16(d, o + 12);
            let bbox = [v1.y.max(v2.y), v1.y.min(v2.y), v1.x.min(v2.x), v1.x.max(v2.x)];
            if s0 < 0 || s0 as usize >= lv.sides.len() { crate::fatal(&format!("line {i} has no front sector")); }
            let frontsector = lv.sides[s0 as usize].sector;
            let backsector = if s1 >= 0 && (s1 as usize) < lv.sides.len() { Some(lv.sides[s1 as usize].sector) } else { None };
            lv.lines.push(Line {
                v1, v2, dx, dy,
                flags: rdu16(d, o + 4),
                special: rd16(d, o + 6),
                tag: rd16(d, o + 8),
                sidenum: [s0, s1],
                bbox, slopetype, frontsector, backsector, validcount: 0,
            });
        }
        // subsectors
        let d = l(6);
        for i in 0..d.len() / 4 {
            lv.subsectors.push(Subsector { numlines: rdu16(d, i * 4) as usize, firstline: rdu16(d, i * 4 + 2) as usize, sector: 0 });
        }
        // nodes
        let d = l(7);
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut n = Node { x: rd16(d, o) << 16, y: rd16(d, o + 2) << 16, dx: rd16(d, o + 4) << 16, dy: rd16(d, o + 6) << 16, ..Default::default() };
            for j in 0..2 {
                for k in 0..4 { n.bbox[j][k] = rd16(d, o + 8 + j * 8 + k * 2) << 16; }
            }
            n.children = [rdu16(d, o + 24) as u16, rdu16(d, o + 26) as u16];
            lv.nodes.push(n);
        }
        // segs
        let d = l(5);
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let ld = rdu16(d, o + 6) as usize;
            let side = rd16(d, o + 8) as usize & 1;
            let line = &lv.lines[ld];
            let sdn = line.sidenum[side];
            if sdn < 0 { crate::fatal("seg on a missing side"); }
            let sidedef = sdn as usize;
            let frontsector = lv.sides[sidedef].sector;
            let backsector = if line.flags & ML_TWOSIDED != 0 {
                let o2 = line.sidenum[side ^ 1];
                if o2 >= 0 { Some(lv.sides[o2 as usize].sector) } else { Some(usize::MAX) }
            } else { None };
            lv.segs.push(Seg {
                v1: lv.vertexes[rdu16(d, o) as usize],
                v2: lv.vertexes[rdu16(d, o + 2) as usize],
                angle: (rdu16(d, o + 4) as u32) << 16,
                offset: rd16(d, o + 10) << 16,
                sidedef, linedef: ld, frontsector, backsector,
            });
        }
        for ss in lv.subsectors.iter_mut() {
            ss.sector = lv.segs.get(ss.firstline).map(|s| s.frontsector).unwrap_or(0);
        }
        // blockmap
        let d = l(10);
        lv.blockmap = (0..d.len() / 2).map(|i| rd16(d, i * 2) as i16).collect();
        if lv.blockmap.len() < 4 { lv.blockmap.resize(4, 0); }
        lv.bmaporgx = (lv.blockmap[0] as i32) << 16;
        lv.bmaporgy = (lv.blockmap[1] as i32) << 16;
        lv.bmapwidth = lv.blockmap[2] as i32;
        lv.bmapheight = lv.blockmap[3] as i32;
        lv.blocklinks = vec![None; (lv.bmapwidth.max(0) * lv.bmapheight.max(0)) as usize];
        // sector line lists, centers, block boxes
        let mut lists: Vec<Vec<usize>> = vec![vec![]; lv.sectors.len()];
        for (i, li) in lv.lines.iter().enumerate() {
            lists[li.frontsector].push(i);
            if let Some(b) = li.backsector { if b != li.frontsector { lists[b].push(i); } }
        }
        for (s, list) in lists.into_iter().enumerate() {
            let start = lv.linebuffer.len();
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN]; // top,bottom,left,right
            for &li in &list {
                let line = &lv.lines[li];
                for v in [line.v1, line.v2] {
                    if v.x < bbox[BOXLEFT] { bbox[BOXLEFT] = v.x; } else if v.x > bbox[BOXRIGHT] { bbox[BOXRIGHT] = v.x; }
                    if v.y < bbox[BOXBOTTOM] { bbox[BOXBOTTOM] = v.y; } else if v.y > bbox[BOXTOP] { bbox[BOXTOP] = v.y; }
                }
            }
            lv.linebuffer.extend_from_slice(&list);
            let sec = &mut lv.sectors[s];
            sec.lines_start = start;
            sec.linecount = list.len();
            if list.is_empty() {
                sec.soundorg = (0, 0);
            } else {
                sec.soundorg = (bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2, bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2);
            }
            let mut block = (bbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(MAXR)) >> 23;
            block = if block >= lv.bmapheight { lv.bmapheight - 1 } else { block };
            sec.blockbox[BOXTOP] = block;
            let block = (bbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(MAXR)) >> 23;
            sec.blockbox[BOXBOTTOM] = if block < 0 { 0 } else { block };
            let block = (bbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(MAXR)) >> 23;
            sec.blockbox[BOXRIGHT] = if block >= lv.bmapwidth { lv.bmapwidth - 1 } else { block };
            let block = (bbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(MAXR)) >> 23;
            sec.blockbox[BOXLEFT] = if block < 0 { 0 } else { block };
        }
        // reject
        let d = l(9);
        let ns = lv.sectors.len();
        let need = (ns * ns + 7) / 8;
        let mut rej = d.to_vec();
        if rej.len() < need {
            let mut pad: Vec<u8> = vec![];
            let total = lv.linebuffer.len() as u32;
            pad.extend_from_slice(&(4 * total + 24).to_le_bytes());
            pad.extend_from_slice(&0u32.to_le_bytes());
            pad.extend_from_slice(&[50, 0, 0, 0]);
            pad.extend_from_slice(&[0x11, 0x4A, 0x1D, 0]);
            let mut k = 0;
            while rej.len() < need { rej.push(if k < pad.len() { pad[k] } else { 0 }); k += 1; }
        }
        lv.rejectmatrix = rej;
        // things
        let d = l(1);
        for i in 0..d.len() / 10 {
            let o = i * 10;
            lv.things.push(super::MapThing { x: rd16(d, o) as i16, y: rd16(d, o + 2) as i16, angle: rd16(d, o + 4) as i16, typ: rd16(d, o + 6) as i16, options: rd16(d, o + 8) as i16 });
        }
        lv
    }

    /// The lines of a sector, as indices into the global line list.
    #[inline]
    pub fn sec_line(&self, s: usize, i: usize) -> usize { self.linebuffer[self.sectors[s].lines_start + i] }

    pub fn side(&self, line: usize, s: usize) -> Option<&Side> {
        let n = self.lines[line].sidenum[s];
        if n >= 0 { self.sides.get(n as usize) } else { None }
    }
}

const MAXR: i32 = 32 * FRACUNIT;
