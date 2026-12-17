//! Map data (chapter 03 §2) and its loading.
use crate::fixed::*;
use crate::textures::Textures;
use crate::wad::*;

pub type MobjId = u32;
pub type MoverId = u32;

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub ty: i16,
    pub options: i16,
}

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
    /// noise value (0, 1, 2)
    pub soundtraversed: i32,
    pub soundtarget: Option<MobjId>,
    /// top, bottom, left, right block numbers
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: Option<MobjId>,
    pub specialdata: Option<MoverId>,
    pub linecount: usize,
    /// index of first line in Level::sector_lines
    pub lines_start: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum SlopeType {
    #[default]
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

#[derive(Clone, Copy, Default)]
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
    pub slopetype: SlopeType,
    pub frontsector: usize,
    pub backsector: Option<usize>,
    pub validcount: i32,
}

pub const ML_BLOCKING: i32 = 1;
pub const ML_BLOCKMONSTERS: i32 = 2;
pub const ML_TWOSIDED: i32 = 4;
pub const ML_DONTPEGTOP: i32 = 8;
pub const ML_DONTPEGBOTTOM: i32 = 16;
pub const ML_SECRET: i32 = 32;
pub const ML_SOUNDBLOCK: i32 = 64;
pub const ML_DONTDRAW: i32 = 128;
pub const ML_MAPPED: i32 = 256;

#[derive(Clone, Copy, Default)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    /// For the renderer: back sector per the two-sided flag. May be `Level::fake_sector()`.
    pub backsector: Option<usize>,
}

#[derive(Clone, Copy, Default)]
pub struct Subsector {
    pub sector: usize,
    pub numlines: usize,
    pub firstline: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Node {
    pub x: Fixed,
    pub y: Fixed,
    pub dx: Fixed,
    pub dy: Fixed,
    pub bbox: [[Fixed; 4]; 2],
    pub children: [u16; 2],
}
pub const NF_SUBSECTOR: u16 = 0x8000;

#[derive(Clone, Default)]
pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub sector_lines: Vec<usize>,
    pub blockmaplump: Vec<i16>,
    /// offset in blockmaplump where the per-block offsets start (4)
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    /// size fixed at load
    pub blocklinks: Vec<Option<MobjId>>,
    pub orig_bmapwidth: i32,
    pub orig_bmapheight: i32,
    pub rejectmatrix: Vec<u8>,
    /// the made-up sector for two-sided lines without a back side is at index sectors.len()-1 when present
    pub numrealsectors: usize,
}

impl Level {
    pub fn load(wad: &Wad, tex: &Textures, mapname: &str) -> Level {
        let lumpnum = match wad.check_num(mapname) {
            Some(n) => n,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", mapname)),
        };
        let lump = |k: usize| wad.lump(lumpnum + k);
        let mut lv = Level::default();
        // vertexes
        let d = lump(4);
        for i in 0..d.len() / 4 {
            lv.vertexes.push(Vertex { x: rd16(d, i * 4) << 16, y: rd16(d, i * 4 + 2) << 16 });
        }
        // sectors
        let d = lump(8);
        for i in 0..d.len() / 26 {
            let o = i * 26;
            let fname = name_str(&name_from_bytes(&d[o + 4..o + 12]));
            let cname = name_str(&name_from_bytes(&d[o + 12..o + 20]));
            lv.sectors.push(Sector {
                floorheight: rd16(d, o) << 16,
                ceilingheight: rd16(d, o + 2) << 16,
                floorpic: tex.flat_num(wad, &fname),
                ceilingpic: tex.flat_num(wad, &cname),
                lightlevel: rd16(d, o + 20),
                special: rd16(d, o + 22),
                tag: rd16(d, o + 24),
                ..Default::default()
            });
        }
        lv.numrealsectors = lv.sectors.len();
        // sides
        let d = lump(3);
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
        let d = lump(2);
        for i in 0..d.len() / 14 {
            let o = i * 14;
            let v1 = lv.vertexes[rd16(d, o) as u16 as usize];
            let v2 = lv.vertexes[rd16(d, o + 2) as u16 as usize];
            let dx = v2.x.wrapping_sub(v1.x);
            let dy = v2.y.wrapping_sub(v1.y);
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
            if v1.x < v2.x {
                bbox[BOXLEFT] = v1.x;
                bbox[BOXRIGHT] = v2.x;
            } else {
                bbox[BOXLEFT] = v2.x;
                bbox[BOXRIGHT] = v1.x;
            }
            if v1.y < v2.y {
                bbox[BOXBOTTOM] = v1.y;
                bbox[BOXTOP] = v2.y;
            } else {
                bbox[BOXBOTTOM] = v2.y;
                bbox[BOXTOP] = v1.y;
            }
            let s0 = rd16(d, o + 10);
            let s1 = rd16(d, o + 12);
            if s0 < 0 {
                crate::fatal("line without a front side");
            }
            let frontsector = lv.sides[s0 as usize].sector;
            let backsector = if s1 != -1 { Some(lv.sides[s1 as u16 as usize].sector) } else { None };
            lv.lines.push(Line {
                v1,
                v2,
                dx,
                dy,
                flags: rd16(d, o + 4),
                special: rd16(d, o + 6),
                tag: rd16(d, o + 8),
                sidenum: [s0, if s1 == -1 { -1 } else { s1 as u16 as i32 }],
                bbox,
                slopetype,
                frontsector,
                backsector,
                validcount: 0,
            });
        }
        // subsectors
        let d = lump(6);
        for i in 0..d.len() / 4 {
            lv.subsectors.push(Subsector { sector: 0, numlines: rdu16(d, i * 4) as usize, firstline: rdu16(d, i * 4 + 2) as usize });
        }
        // nodes
        let d = lump(7);
        for i in 0..d.len() / 28 {
            let o = i * 28;
            let mut bbox = [[0; 4]; 2];
            for j in 0..2 {
                for k in 0..4 {
                    bbox[j][k] = rd16(d, o + 8 + j * 8 + k * 2) << 16;
                }
            }
            lv.nodes.push(Node {
                x: rd16(d, o) << 16,
                y: rd16(d, o + 2) << 16,
                dx: rd16(d, o + 4) << 16,
                dy: rd16(d, o + 6) << 16,
                bbox,
                children: [rdu16(d, o + 24) as u16, rdu16(d, o + 26) as u16],
            });
        }
        // segs
        let d = lump(5);
        let mut need_fake = false;
        for i in 0..d.len() / 12 {
            let o = i * 12;
            let linedef = rd16(d, o + 6) as u16 as usize;
            let side = rd16(d, o + 8) as usize;
            let ldef = lv.lines[linedef];
            let sidenum = ldef.sidenum[side & 1];
            if sidenum < 0 {
                crate::fatal("seg with a missing side");
            }
            let frontsector = lv.sides[sidenum as usize].sector;
            let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                let other = ldef.sidenum[(side ^ 1) & 1];
                if other < 0 {
                    need_fake = true;
                    Some(usize::MAX)
                } else {
                    Some(lv.sides[other as usize].sector)
                }
            } else {
                None
            };
            lv.segs.push(Seg {
                v1: lv.vertexes[rd16(d, o) as u16 as usize],
                v2: lv.vertexes[rd16(d, o + 2) as u16 as usize],
                angle: ((rd16(d, o + 4) as u16 as u32) << 16),
                linedef,
                sidedef: sidenum as usize,
                frontsector,
                backsector,
                offset: rd16(d, o + 10) << 16,
            });
        }
        if need_fake {
            let fake = lv.sectors.len();
            lv.sectors.push(Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() });
            for s in lv.segs.iter_mut() {
                if s.backsector == Some(usize::MAX) {
                    s.backsector = Some(fake);
                }
            }
        }
        for i in 0..lv.subsectors.len() {
            let fl = lv.subsectors[i].firstline;
            lv.subsectors[i].sector = lv.segs[fl].frontsector;
        }
        // blockmap
        let d = lump(10);
        lv.blockmaplump = (0..d.len() / 2).map(|i| rd16(d, i * 2) as i16).collect();
        lv.bmaporgx = (lv.blockmaplump[0] as i32) << 16;
        lv.bmaporgy = (lv.blockmaplump[1] as i32) << 16;
        lv.bmapwidth = lv.blockmaplump[2] as i32;
        lv.bmapheight = lv.blockmaplump[3] as i32;
        lv.orig_bmapwidth = lv.bmapwidth;
        lv.orig_bmapheight = lv.bmapheight;
        lv.blocklinks = vec![None; (lv.bmapwidth.max(0) * lv.bmapheight.max(0)) as usize];
        // things
        let d = lump(1);
        for i in 0..d.len() / 10 {
            let o = i * 10;
            lv.things.push(MapThing {
                x: rd16(d, o) as i16,
                y: rd16(d, o + 2) as i16,
                angle: rd16(d, o + 4) as i16,
                ty: rd16(d, o + 6) as i16,
                options: rd16(d, o + 8) as i16,
            });
        }
        // group lines: sector line lists, centers, block boxes
        let ns = lv.numrealsectors;
        let mut lists: Vec<Vec<usize>> = vec![Vec::new(); ns];
        for (i, l) in lv.lines.iter().enumerate() {
            lists[l.frontsector].push(i);
            if let Some(b) = l.backsector {
                if b != l.frontsector {
                    lists[b].push(i);
                }
            }
        }
        let mut total = 0usize;
        for s in 0..ns {
            lv.sectors[s].lines_start = lv.sector_lines.len();
            lv.sectors[s].linecount = lists[s].len();
            total += lists[s].len();
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN]; // top, bottom, left, right
            for &li in &lists[s] {
                let l = lv.lines[li];
                for v in [l.v1, l.v2] {
                    if v.x < bbox[BOXLEFT] {
                        bbox[BOXLEFT] = v.x;
                    } else if v.x > bbox[BOXRIGHT] {
                        bbox[BOXRIGHT] = v.x;
                    }
                    if v.y < bbox[BOXBOTTOM] {
                        bbox[BOXBOTTOM] = v.y;
                    } else if v.y > bbox[BOXTOP] {
                        bbox[BOXTOP] = v.y;
                    }
                }
            }
            lv.sector_lines.extend_from_slice(&lists[s]);
            let sec = &mut lv.sectors[s];
            if lists[s].is_empty() {
                sec.soundorg_x = 0;
                sec.soundorg_y = 0;
            } else {
                sec.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                sec.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            let mut block = (bbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(32 * FRACUNIT)) >> 23;
            block = if block >= lv.bmapheight { lv.bmapheight - 1 } else { block };
            sec.blockbox[BOXTOP] = block;
            let mut block = (bbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(32 * FRACUNIT)) >> 23;
            block = if block < 0 { 0 } else { block };
            sec.blockbox[BOXBOTTOM] = block;
            let mut block = (bbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(32 * FRACUNIT)) >> 23;
            block = if block >= lv.bmapwidth { lv.bmapwidth - 1 } else { block };
            sec.blockbox[BOXRIGHT] = block;
            let mut block = (bbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(32 * FRACUNIT)) >> 23;
            block = if block < 0 { 0 } else { block };
            sec.blockbox[BOXLEFT] = block;
        }
        // reject
        let d = lump(9);
        let need = (ns * ns + 7) / 8;
        let mut rej = d.to_vec();
        if rej.len() < need {
            let mut pad = Vec::new();
            pad.extend_from_slice(&((total as i32) * 4 + 24).to_le_bytes());
            pad.extend_from_slice(&0i32.to_le_bytes());
            pad.extend_from_slice(&50i32.to_le_bytes());
            pad.extend_from_slice(&0x1D4A11i32.to_le_bytes());
            for b in pad {
                if rej.len() < need {
                    rej.push(b);
                }
            }
            rej.resize(need, 0);
        }
        lv.rejectmatrix = rej;
        lv
    }

    /// Lines of a sector (by index into the global list, chapter 03 §2.8).
    #[inline]
    pub fn sector_line(&self, sec: usize, i: usize) -> usize {
        self.sector_lines[self.sectors[sec].lines_start + i]
    }
    #[inline]
    pub fn side_of_line(&self, line: usize, side: usize) -> &Side {
        &self.sides[self.lines[line].sidenum[side] as usize]
    }
    /// The neighbor across a line (getNextSector): only for two-sided lines.
    pub fn get_next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        Some(l.frontsector)
    }
}
