//! Map structures and level loading (chapter 03 §2).
use crate::fixed::*;
use crate::wad::*;

pub type Id = usize;
pub const NONE: usize = usize::MAX;

#[derive(Clone, Copy, Default)]
pub struct Vertex { pub x: Fixed, pub y: Fixed }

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
    pub soundtarget: Option<Id>,
    pub blockbox: [i32; 4],
    pub soundorg: (Fixed, Fixed),
    pub validcount: i32,
    pub thinglist: Id,
    pub specialdata: Option<usize>,
    pub lines_start: usize,
    pub linecount: usize,
    pub bbox: [Fixed; 4],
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

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Slope { #[default] Horizontal, Vertical, Positive, Negative }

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
    pub slopetype: Slope,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

#[derive(Clone, Default)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub side: i32,
    pub frontsector: usize,
    /// index of the back sector; may be the made-up sector at index `numsectors`.
    pub backsector: Option<usize>,
}

#[derive(Clone, Default)]
pub struct Subsector { pub numlines: usize, pub firstline: usize, pub sector: usize }

#[derive(Clone, Default)]
pub struct Node { pub x: Fixed, pub y: Fixed, pub dx: Fixed, pub dy: Fixed, pub bbox: [[Fixed; 4]; 2], pub children: [u16; 2] }

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct MapThing { pub x: i16, pub y: i16, pub angle: i16, pub kind: i16, pub options: i16 }

#[derive(Default, Clone)]
pub struct MapData {
    pub vertexes: Vec<Vertex>,
    /// real sectors are 0..numsectors; one extra made-up sector follows.
    pub sectors: Vec<Sector>,
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    /// sector line lists, one after another
    pub linebuffer: Vec<usize>,
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    /// object list heads per cell number
    pub blocklinks: Vec<Id>,
    pub reject: Vec<u8>,
    pub things: Vec<MapThing>,
}

impl MapData {
    pub fn load(wad: &Wad, lumpnum: usize, textures: &crate::gfx::TextureNames) -> MapData {
        let mut m = MapData::default();
        let lump = |k: usize| wad.data(lumpnum + k);
        // vertexes
        let d = lump(4);
        for i in 0..d.len() / 4 {
            m.vertexes.push(Vertex { x: (rd16(d, i * 4) as i32) << 16, y: (rd16(d, i * 4 + 2) as i32) << 16 });
        }
        // sectors
        let d = lump(8);
        for i in 0..d.len() / 26 {
            let o = i * 26;
            m.sectors.push(Sector {
                floorheight: (rd16(d, o) as i32) << 16,
                ceilingheight: (rd16(d, o + 2) as i32) << 16,
                floorpic: textures.flat_num(wad, &d[o + 4..o + 12]),
                ceilingpic: textures.flat_num(wad, &d[o + 12..o + 20]),
                lightlevel: rd16(d, o + 20) as i32,
                special: rd16(d, o + 22) as i32,
                tag: rd16(d, o + 24) as i32,
                thinglist: NONE,
                ..Default::default()
            });
        }
        m.numsectors = m.sectors.len();
        // made-up sector for two-sided lines without back side
        m.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, thinglist: NONE, ..Default::default() });
        // sides
        let d = lump(3);
        for i in 0..d.len() / 30 {
            let o = i * 30;
            m.sides.push(Side {
                textureoffset: (rd16(d, o) as i32) << 16,
                rowoffset: (rd16(d, o + 2) as i32) << 16,
                toptexture: textures.texture_num(&d[o + 4..o + 12]),
                bottomtexture: textures.texture_num(&d[o + 12..o + 20]),
                midtexture: textures.texture_num(&d[o + 20..o + 28]),
                sector: rd16(d, o + 28) as u16 as usize,
            });
        }
        // lines
        let d = lump(2);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = rd16(d, o) as u16 as usize;
            let v2 = rd16(d, o + 2) as u16 as usize;
            let a = m.vertexes[v1];
            let b = m.vertexes[v2];
            let dx = b.x.wrapping_sub(a.x);
            let dy = b.y.wrapping_sub(a.y);
            let slopetype = if dx == 0 { Slope::Vertical } else if dy == 0 { Slope::Horizontal } else if fdiv(dy, dx) > 0 { Slope::Positive } else { Slope::Negative };
            let s0 = rd16(d, o + 10) as i32;
            let s1 = rd16(d, o + 12) as i32;
            if s0 < 0 || s0 as usize >= m.sides.len() { crate::fatal("line without a front side"); }
            let bbox = [a.y.max(b.y), a.y.min(b.y), a.x.min(b.x), a.x.max(b.x)];
            m.lines.push(Line {
                v1, v2, dx, dy,
                flags: rd16(d, o + 4) as i32,
                special: rd16(d, o + 6) as i32,
                tag: rd16(d, o + 8) as i32,
                sidenum: [s0, s1],
                bbox,
                slopetype,
                frontsector: m.sides[s0 as usize].sector,
                backsector: if s1 != -1 { Some(m.sides[s1 as usize].sector) } else { None },
                validcount: 0,
            });
        }
        // subsectors
        let d = lump(6);
        for i in 0..d.len() / 4 {
            m.subsectors.push(Subsector { numlines: rd16(d, i * 4) as u16 as usize, firstline: rd16(d, i * 4 + 2) as u16 as usize, sector: 0 });
        }
        // nodes
        let d = lump(7);
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let f = |k: usize| (rd16(d, o + k) as i32) << 16;
            m.nodes.push(Node {
                x: f(0), y: f(2), dx: f(4), dy: f(6),
                bbox: [[f(8), f(10), f(12), f(14)], [f(16), f(18), f(20), f(22)]],
                children: [rdu16(d, o + 24), rdu16(d, o + 26)],
            });
        }
        // segs
        let d = lump(5);
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let linedef = rd16(d, o + 6) as u16 as usize;
            let side = rd16(d, o + 8) as i32;
            let ldef = &m.lines[linedef];
            let sn = ldef.sidenum[side as usize & 1];
            if sn < 0 { crate::fatal("seg on a missing side"); }
            let sidedef = sn as usize;
            let frontsector = m.sides[sidedef].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[(side as usize & 1) ^ 1];
                if other != -1 { Some(m.sides[other as usize].sector) } else { Some(m.numsectors) }
            } else { None };
            m.segs.push(Seg {
                v1: rd16(d, o) as u16 as usize,
                v2: rd16(d, o + 2) as u16 as usize,
                angle: ((rd16(d, o + 4) as u16 as u32) << 16),
                linedef,
                side,
                offset: (rd16(d, o + 10) as i32) << 16,
                sidedef,
                frontsector,
                backsector,
            });
        }
        for ss in m.subsectors.iter_mut() {
            ss.sector = m.sides[m.segs[ss.firstline].sidedef].sector;
        }
        // reject
        let rl = wad.len(lumpnum + 9);
        let mut rej = lump(9).to_vec();
        let _ = rl;
        // blockmap
        let d = lump(10);
        m.blockmap = (0..d.len() / 2).map(|i| rd16(d, i * 2)).collect();
        m.bmaporgx = (m.blockmap[0] as i32) << 16;
        m.bmaporgy = (m.blockmap[1] as i32) << 16;
        m.bmapwidth = m.blockmap[2] as i32;
        m.bmapheight = m.blockmap[3] as i32;
        m.blocklinks = vec![NONE; (m.bmapwidth * m.bmapheight).max(0) as usize];
        // sector line lists (group lines)
        let ns = m.numsectors;
        let mut lists: Vec<Vec<usize>> = vec![Vec::new(); ns];
        for (i, l) in m.lines.iter().enumerate() {
            lists[l.frontsector].push(i);
            if let Some(b) = l.backsector { if b != l.frontsector { lists[b].push(i); } }
        }
        for s in 0..ns {
            m.sectors[s].lines_start = m.linebuffer.len();
            m.sectors[s].linecount = lists[s].len();
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            for &li in &lists[s] {
                m.linebuffer.push(li);
                for v in [m.lines[li].v1, m.lines[li].v2] {
                    let p = m.vertexes[v];
                    if p.x < bbox[BOXLEFT] { bbox[BOXLEFT] = p.x; } else if p.x > bbox[BOXRIGHT] { bbox[BOXRIGHT] = p.x; }
                    if p.y < bbox[BOXBOTTOM] { bbox[BOXBOTTOM] = p.y; } else if p.y > bbox[BOXTOP] { bbox[BOXTOP] = p.y; }
                }
            }
            let sec = &mut m.sectors[s];
            if lists[s].is_empty() {
                sec.soundorg = (0, 0);
            } else {
                sec.soundorg = (bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2, bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2);
            }
            sec.bbox = bbox;
            let mut block = (bbox[BOXTOP].wrapping_sub(m.bmaporgy).wrapping_add(32 << 16)) >> 23;
            if block >= m.bmapheight { block = m.bmapheight - 1; }
            sec.blockbox[BOXTOP] = block;
            let mut block = (bbox[BOXBOTTOM].wrapping_sub(m.bmaporgy).wrapping_sub(32 << 16)) >> 23;
            if block < 0 { block = 0; }
            sec.blockbox[BOXBOTTOM] = block;
            let mut block = (bbox[BOXRIGHT].wrapping_sub(m.bmaporgx).wrapping_add(32 << 16)) >> 23;
            if block >= m.bmapwidth { block = m.bmapwidth - 1; }
            sec.blockbox[BOXRIGHT] = block;
            let mut block = (bbox[BOXLEFT].wrapping_sub(m.bmaporgx).wrapping_sub(32 << 16)) >> 23;
            if block < 0 { block = 0; }
            sec.blockbox[BOXLEFT] = block;
        }
        // reject padding (chapter 03 §2.9)
        let need = (ns * ns + 7) / 8;
        if rej.len() < need {
            let mut pad = Vec::new();
            pad.extend_from_slice(&((4 * m.linebuffer.len() + 24) as u32).to_le_bytes());
            pad.extend_from_slice(&0u32.to_le_bytes());
            pad.extend_from_slice(&50u32.to_le_bytes());
            pad.extend_from_slice(&0x1D4A11u32.to_le_bytes());
            let mut k = 0;
            while rej.len() < need { rej.push(if k < 16 { pad[k] } else { 0 }); k += 1; }
        }
        m.reject = rej;
        // things
        let d = lump(1);
        for i in 0..d.len() / 10 {
            let o = i * 10;
            m.things.push(MapThing { x: rd16(d, o), y: rd16(d, o + 2), angle: rd16(d, o + 4), kind: rd16(d, o + 6), options: rd16(d, o + 8) });
        }
        m
    }

    pub fn sector_lines(&self, s: usize) -> &[usize] {
        let sec = &self.sectors[s];
        &self.linebuffer[sec.lines_start..sec.lines_start + sec.linecount]
    }
}
