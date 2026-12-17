//! Map data and loading (chapter 03 §2).
use crate::assets::Assets;
use crate::fixed::*;
use crate::game::MobjId;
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

/// Sector index used for the made-up back sector of a two-sided seg without back side (ch03 §2.5).
pub const DUMMY_SECTOR: usize = usize::MAX;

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
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    /// noise value (ch06 §1): 0, 1 or 2
    pub soundtraversed: i32,
    /// object it heard
    pub soundtarget: Option<MobjId>,
    /// attached mover: index in World::thinkers
    pub specialdata: Option<usize>,
    /// lines of this sector: level.sector_lines[line_start .. line_start+line_count]
    pub line_start: usize,
    pub line_count: usize,
    /// block range [top,bottom,left,right] (ch03 §2.8)
    pub blockbox: [i32; 4],
    /// sound origin (center), z = 0
    pub soundorg: (Fixed, Fixed),
    /// head of the list of objects in this sector
    pub thinglist: Option<MobjId>,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SlopeType {
    #[default]
    Horizontal,
    Vertical,
    Positive,
    Negative,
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
    /// side numbers; -1 for none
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
    /// 0 front, 1 back
    pub side: usize,
    pub frontsector: usize,
    /// None, Some(sector) or Some(DUMMY_SECTOR)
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
    /// [right, left] boxes, each [top,bottom,left,right]
    pub bbox: [[Fixed; 4]; 2],
    /// [right, left]; 0x8000 marks a subsector
    pub children: [u16; 2],
}

pub const NF_SUBSECTOR: u16 = 0x8000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub typ: i16,
    pub options: i16,
}

#[derive(Clone, Default)]
pub struct Level {
    pub name: String,
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>,
    pub dummy_sector: Sector,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    /// all sector line lists one after another (ch03 §2.8)
    pub sector_lines: Vec<usize>,
    /// reject table, padded per ch03 §2.9 (at least the full size)
    pub reject: Vec<u8>,
    /// blockmap as read (signed 16-bit list)
    pub blockmap: Vec<i16>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    /// heads of the object lists of each block
    pub blocklinks: Vec<Option<MobjId>>,
}

impl Level {
    #[inline]
    pub fn sector(&self, i: usize) -> &Sector {
        if i == DUMMY_SECTOR { &self.dummy_sector } else { &self.sectors[i] }
    }
    /// The lines of a sector, in order.
    pub fn sector_lines(&self, s: usize) -> &[usize] {
        let sec = &self.sectors[s];
        &self.sector_lines[sec.line_start..sec.line_start + sec.line_count]
    }
    /// Block list of a block number (index into blockmap list of line numbers, ended by -1).
    pub fn block_lines(&self, bx: i32, by: i32) -> &[i16] {
        let off = self.blockmap[4 + (by * self.bmapwidth + bx) as usize] as u16 as usize;
        let mut end = off;
        while end < self.blockmap.len() && self.blockmap[end] != -1 {
            end += 1;
        }
        &self.blockmap[off..end]
    }
    /// Subsector containing a point (ch03 §2.7, side test of ch05 §1.1)
    pub fn point_in_subsector(&self, x: Fixed, y: Fixed) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = self.nodes.len() - 1;
        loop {
            let node = &self.nodes[nodenum];
            let side = point_on_node_side(x, y, node);
            let child = node.children[side];
            if child & NF_SUBSECTOR != 0 {
                return (child & !NF_SUBSECTOR) as usize;
            }
            nodenum = child as usize;
        }
    }
    pub fn point_in_sector(&self, x: Fixed, y: Fixed) -> usize {
        self.subsectors[self.point_in_subsector(x, y)].sector
    }
}

/// Side of a split line (R_PointOnSide; 0 front/right, 1 back/left).
pub fn point_on_node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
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
    if right < left { 0 } else { 1 }
}

pub fn map_lump_name(commercial: bool, episode: i32, map: i32) -> String {
    if commercial { format!("MAP{:02}", map) } else { format!("E{}M{}", episode, map) }
}

/// Load a map (ch03 §2). Things are only read, not placed.
pub fn load_level(wad: &Wad, assets: &Assets, name: &str) -> Level {
    let base = wad.check_num(name).unwrap_or_else(|| fatal(&format!("W_GetNumForName: {name} not found!")));
    let lump = |k: usize| -> &[u8] { wad.lump(base + k) };
    let mut lv = Level { name: name.to_string(), ..Default::default() };

    // vertexes
    let b = lump(4);
    for i in 0..b.len() / 4 {
        lv.vertexes.push(Vertex { x: (rd_i16(b, i * 4) as i32) << 16, y: (rd_i16(b, i * 4 + 2) as i32) << 16 });
    }
    // sectors
    let b = lump(8);
    for i in 0..b.len() / 26 {
        let o = i * 26;
        lv.sectors.push(Sector {
            floorheight: (rd_i16(b, o) as i32) << 16,
            ceilingheight: (rd_i16(b, o + 2) as i32) << 16,
            floorpic: assets.flat_num_for_name(&b[o + 4..o + 12]),
            ceilingpic: assets.flat_num_for_name(&b[o + 12..o + 20]),
            lightlevel: rd_i16(b, o + 20) as i32,
            special: rd_i16(b, o + 22) as i32,
            tag: rd_i16(b, o + 24) as i32,
            ..Default::default()
        });
    }
    lv.dummy_sector = Sector { floorheight: 1675863, ceilingheight: 7341812, ..Default::default() };
    // nodes
    let b = lump(7);
    for i in 0..b.len() / 28 {
        let o = i * 28;
        let mut n = Node {
            x: (rd_i16(b, o) as i32) << 16,
            y: (rd_i16(b, o + 2) as i32) << 16,
            dx: (rd_i16(b, o + 4) as i32) << 16,
            dy: (rd_i16(b, o + 6) as i32) << 16,
            ..Default::default()
        };
        for j in 0..2 {
            for k in 0..4 {
                n.bbox[j][k] = (rd_i16(b, o + 8 + j * 8 + k * 2) as i32) << 16;
            }
            n.children[j] = rd_u16(b, o + 24 + j * 2);
        }
        lv.nodes.push(n);
    }
    // sides
    let b = lump(3);
    for i in 0..b.len() / 30 {
        let o = i * 30;
        lv.sides.push(Side {
            textureoffset: (rd_i16(b, o) as i32) << 16,
            rowoffset: (rd_i16(b, o + 2) as i32) << 16,
            toptexture: assets.texture_num_for_name(&b[o + 4..o + 12]),
            bottomtexture: assets.texture_num_for_name(&b[o + 12..o + 20]),
            midtexture: assets.texture_num_for_name(&b[o + 20..o + 28]),
            sector: rd_i16(b, o + 28) as u16 as usize,
        });
    }
    // lines
    let b = lump(2);
    for i in 0..b.len() / 14 {
        let o = i * 14;
        let v1 = rd_u16(b, o) as usize;
        let v2 = rd_u16(b, o + 2) as usize;
        let p1 = lv.vertexes[v1];
        let p2 = lv.vertexes[v2];
        let dx = p2.x.wrapping_sub(p1.x);
        let dy = p2.y.wrapping_sub(p1.y);
        let slopetype = if dx == 0 {
            SlopeType::Vertical
        } else if dy == 0 {
            SlopeType::Horizontal
        } else if fixed_div(dy, dx) > 0 {
            SlopeType::Positive
        } else {
            SlopeType::Negative
        };
        let s0 = rd_i16(b, o + 10) as i32;
        let s1 = rd_i16(b, o + 12) as i32;
        if s0 == -1 {
            fatal("line without front side");
        }
        let frontsector = lv.sides[s0 as usize].sector;
        let backsector = if s1 != -1 { Some(lv.sides[s1 as usize].sector) } else { None };
        lv.lines.push(Line {
            v1,
            v2,
            dx,
            dy,
            flags: rd_i16(b, o + 4) as i32,
            special: rd_i16(b, o + 6) as i32,
            tag: rd_i16(b, o + 8) as i32,
            sidenum: [s0, s1],
            bbox: [p1.y.max(p2.y), p1.y.min(p2.y), p1.x.min(p2.x), p1.x.max(p2.x)],
            slopetype,
            frontsector,
            backsector,
            validcount: 0,
        });
    }
    // subsectors
    let b = lump(6);
    let mut subs = Vec::new();
    for i in 0..b.len() / 4 {
        subs.push((rd_i16(b, i * 4) as u16 as usize, rd_i16(b, i * 4 + 2) as u16 as usize));
    }
    // segs
    let b = lump(5);
    for i in 0..b.len() / 12 {
        let o = i * 12;
        let linedef = rd_u16(b, o + 6) as usize;
        let side = rd_i16(b, o + 8) as usize;
        let ldef = &lv.lines[linedef];
        let sidenum = ldef.sidenum[side];
        if sidenum < 0 {
            fatal("seg on a missing side");
        }
        let frontsector = lv.sides[sidenum as usize].sector;
        let backsector = if ldef.flags & ML_TWOSIDED != 0 {
            let other = ldef.sidenum[side ^ 1];
            if other >= 0 { Some(lv.sides[other as usize].sector) } else { Some(DUMMY_SECTOR) }
        } else {
            None
        };
        lv.segs.push(Seg {
            v1: rd_u16(b, o) as usize,
            v2: rd_u16(b, o + 2) as usize,
            angle: (rd_i16(b, o + 4) as u16 as u32) << 16,
            linedef,
            side,
            offset: (rd_i16(b, o + 10) as i32) << 16,
            sidedef: sidenum as usize,
            frontsector,
            backsector,
        });
    }
    for (n, f) in subs {
        let sector = lv.sides[lv.segs[f].sidedef].sector;
        lv.subsectors.push(Subsector { sector, numlines: n, firstline: f });
    }
    // things
    let b = lump(1);
    for i in 0..b.len() / 10 {
        let o = i * 10;
        lv.things.push(MapThing {
            x: rd_i16(b, o),
            y: rd_i16(b, o + 2),
            angle: rd_i16(b, o + 4),
            typ: rd_i16(b, o + 6),
            options: rd_i16(b, o + 8),
        });
    }
    // blockmap
    let b = lump(10);
    lv.blockmap = (0..b.len() / 2).map(|i| rd_i16(b, i * 2)).collect();
    lv.bmaporgx = (lv.blockmap[0] as i32) << 16;
    lv.bmaporgy = (lv.blockmap[1] as i32) << 16;
    lv.bmapwidth = lv.blockmap[2] as i32;
    lv.bmapheight = lv.blockmap[3] as i32;
    lv.blocklinks = vec![None; (lv.bmapwidth * lv.bmapheight).max(0) as usize];

    // sector line lists, centers, block ranges
    let ns = lv.sectors.len();
    let mut lists: Vec<Vec<usize>> = vec![Vec::new(); ns];
    for (i, l) in lv.lines.iter().enumerate() {
        lists[l.frontsector].push(i);
        if let Some(bs) = l.backsector {
            if bs != l.frontsector {
                lists[bs].push(i);
            }
        }
    }
    for s in 0..ns {
        let start = lv.sector_lines.len();
        lv.sector_lines.extend_from_slice(&lists[s]);
        let sec = &mut lv.sectors[s];
        sec.line_start = start;
        sec.line_count = lists[s].len();
        // bounding box (with the original "only otherwise" mistake)
        let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN]; // top,bottom,left,right
        for &li in &lists[s] {
            let l = &lv.lines[li];
            for v in [l.v1, l.v2] {
                let p = lv.vertexes[v];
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
        let sec = &mut lv.sectors[s];
        if lists[s].is_empty() {
            sec.soundorg = (0, 0);
        } else {
            sec.soundorg = (
                bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2,
                bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2,
            );
        }
        let mapblockshift = 16 + 7;
        let r = 32 << 16;
        let mut block = (bbox[BOXTOP].wrapping_sub(lv.bmaporgy).wrapping_add(r)) >> mapblockshift;
        block = if block >= lv.bmapheight { lv.bmapheight - 1 } else { block };
        sec.blockbox[BOXTOP] = block;
        let mut block = (bbox[BOXBOTTOM].wrapping_sub(lv.bmaporgy).wrapping_sub(r)) >> mapblockshift;
        block = if block < 0 { 0 } else { block };
        sec.blockbox[BOXBOTTOM] = block;
        let mut block = (bbox[BOXRIGHT].wrapping_sub(lv.bmaporgx).wrapping_add(r)) >> mapblockshift;
        block = if block >= lv.bmapwidth { lv.bmapwidth - 1 } else { block };
        sec.blockbox[BOXRIGHT] = block;
        let mut block = (bbox[BOXLEFT].wrapping_sub(lv.bmaporgx).wrapping_sub(r)) >> mapblockshift;
        block = if block < 0 { 0 } else { block };
        sec.blockbox[BOXLEFT] = block;
    }

    // reject, padded (ch03 §2.9)
    let b = lump(9);
    let full = (ns * ns + 7) / 8;
    let mut rej = b.to_vec();
    if rej.len() < full {
        let n = lv.sector_lines.len() as u32;
        let mut pad = Vec::new();
        pad.extend_from_slice(&(4 * n + 24).to_le_bytes());
        pad.extend_from_slice(&0u32.to_le_bytes());
        pad.extend_from_slice(&50u32.to_le_bytes());
        pad.extend_from_slice(&0x1D4A11u32.to_le_bytes());
        let mut k = 0;
        while rej.len() < full {
            rej.push(if k < pad.len() { pad[k] } else { 0 });
            k += 1;
        }
    }
    lv.reject = rej;
    lv
}
