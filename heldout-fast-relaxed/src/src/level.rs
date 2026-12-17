// Map structures and loading (chapter 03 §2).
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slope {
    Horizontal,
    Vertical,
    Positive,
    Negative,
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
    pub lightlevel: i32,
    pub special: i32,
    pub tag: i32,
    pub soundtraversed: i32,
    pub soundtarget: i32,
    pub blockbox: [i32; 4],
    pub soundorg_x: Fixed,
    pub soundorg_y: Fixed,
    pub validcount: i32,
    pub thinglist: i32,
    pub specialdata: i32,
    pub linecount: i32,
    pub lines_start: i32,
}

#[derive(Clone)]
pub struct Side {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
    pub sector: i32,
}

#[derive(Clone)]
pub struct Line {
    pub v1: Vertex,
    pub v2: Vertex,
    pub v1i: u32,
    pub v2i: u32,
    pub dx: Fixed,
    pub dy: Fixed,
    pub flags: i32,
    pub special: i32,
    pub tag: i32,
    pub sidenum: [i32; 2],
    pub bbox: [Fixed; 4],
    pub slopetype: Slope,
    pub frontsector: i32,
    pub backsector: i32,
    pub validcount: i32,
}

#[derive(Clone)]
pub struct Seg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: i32,
    pub linedef: i32,
    pub frontsector: i32,
    /// -1 none; otherwise sector index (may be the made-up sector at index numsectors)
    pub backsector: i32,
}

#[derive(Clone, Copy)]
pub struct Subsector {
    pub sector: i32,
    pub numlines: i32,
    pub firstline: i32,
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

#[derive(Clone, Copy, Default, Debug)]
pub struct MapThing {
    pub x: i16,
    pub y: i16,
    pub angle: i16,
    pub type_: i16,
    pub options: i16,
}

pub struct Level {
    pub vertexes: Vec<Vertex>,
    pub sectors: Vec<Sector>, // numsectors + 1 (made-up sector at the end)
    pub numsectors: usize,
    pub sides: Vec<Side>,
    pub lines: Vec<Line>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub linebuffer: Vec<i32>,
    pub reject: Vec<u8>,
    pub blockmaplump: Vec<i32>,
    pub bmaporgx: Fixed,
    pub bmaporgy: Fixed,
    pub bmapwidth: i32,
    pub bmapheight: i32,
    pub blocklinks: Vec<i32>,
    /// point-in-subsector shortcut: per 64x64 cell the BSP node where the descent must start
    /// (bit 31 set: the whole cell is in one subsector)
    pub ssgrid: SsGrid,
    /// validcount marks of lines (kept apart from the line data for cache use)
    pub line_vc: Vec<i32>,
    /// compact data for sight checks
    pub seg_line: Vec<u32>,
    pub sight: Vec<SightLine>,
}

#[derive(Clone, Copy)]
pub struct SightLine {
    pub x1: Fixed,
    pub y1: Fixed,
    pub x2: Fixed,
    pub y2: Fixed,
    pub front: i32,
    /// -1 if the line blocks sight by itself (one-sided)
    pub back: i32,
}

pub struct SsGrid {
    pub x0: Fixed,
    pub y0: Fixed,
    pub w: i32,
    pub h: i32,
    pub cells: Vec<u32>,
}

pub const SSGRID_SHIFT: u32 = 22; // 64 map units

impl SsGrid {
    pub fn build(nodes: &[Node], vertexes: &[Vertex]) -> SsGrid {
        if nodes.is_empty() || vertexes.is_empty() {
            return SsGrid { x0: 0, y0: 0, w: 0, h: 0, cells: Vec::new() };
        }
        let minx = vertexes.iter().map(|v| v.x).min().unwrap();
        let maxx = vertexes.iter().map(|v| v.x).max().unwrap();
        let miny = vertexes.iter().map(|v| v.y).min().unwrap();
        let maxy = vertexes.iter().map(|v| v.y).max().unwrap();
        let w = (((maxx as i64 - minx as i64) >> SSGRID_SHIFT) + 1) as i32;
        let h = (((maxy as i64 - miny as i64) >> SSGRID_SHIFT) + 1) as i32;
        if w as i64 * h as i64 > 1 << 20 {
            return SsGrid { x0: 0, y0: 0, w: 0, h: 0, cells: Vec::new() };
        }
        let mut cells = Vec::with_capacity((w * h) as usize);
        let size = 1i64 << SSGRID_SHIFT;
        for cy in 0..h {
            for cx in 0..w {
                let xa = minx as i64 + cx as i64 * size;
                let ya = miny as i64 + cy as i64 * size;
                let (xb, yb) = (xa + size - 1, ya + size - 1);
                if xb > i32::MAX as i64 || yb > i32::MAX as i64 {
                    cells.push((nodes.len() - 1) as u32);
                    continue;
                }
                let (xa, ya, xb, yb) = (xa as i32, ya as i32, xb as i32, yb as i32);
                let mut n = nodes.len() - 1;
                let entry = loop {
                    let node = &nodes[n];
                    // the side test is monotone in x and in y separately within one quadrant
                    // around the node origin, so equal results at the corners hold inside
                    if node.dx != 0 && node.dy != 0 {
                        let sx = (xa.wrapping_sub(node.x) < 0, xb.wrapping_sub(node.x) < 0);
                        let sy = (ya.wrapping_sub(node.y) < 0, yb.wrapping_sub(node.y) < 0);
                        if sx.0 != sx.1 || sy.0 != sy.1 {
                            break n as u32;
                        }
                    }
                    let s = crate::game::point_on_node_side(xa, ya, node);
                    if crate::game::point_on_node_side(xb, ya, node) != s
                        || crate::game::point_on_node_side(xa, yb, node) != s
                        || crate::game::point_on_node_side(xb, yb, node) != s
                    {
                        break n as u32;
                    }
                    let c = node.children[s];
                    if c & 0x8000 != 0 {
                        break 0x8000_0000 | (c & 0x7fff) as u32;
                    }
                    n = c as usize;
                };
                cells.push(entry);
            }
        }
        SsGrid { x0: minx, y0: miny, w, h, cells }
    }
}

fn i16_at(d: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([d[o], d[o + 1]]) as i32
}
fn u16_at(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}

pub trait TexLookup {
    fn texture_num(&self, name: &[u8]) -> i32;
    fn flat_num(&self, name: &[u8]) -> i32;
}

impl Level {
    pub fn load(wad: &Wad, lumpnum: usize, tl: &dyn TexLookup) -> Level {
        let blk = wad.data(lumpnum + 10);
        let blockmaplump: Vec<i32> = (0..blk.len() / 2).map(|i| i16_at(blk, i * 2)).collect();
        let bmaporgx = blockmaplump[0] << FRACBITS;
        let bmaporgy = blockmaplump[1] << FRACBITS;
        let bmapwidth = blockmaplump[2];
        let bmapheight = blockmaplump[3];
        let blocklinks = vec![-1i32; (bmapwidth * bmapheight).max(0) as usize];

        let vd = wad.data(lumpnum + 4);
        let vertexes: Vec<Vertex> = (0..vd.len() / 4)
            .map(|i| Vertex { x: i16_at(vd, i * 4) << FRACBITS, y: i16_at(vd, i * 4 + 2) << FRACBITS })
            .collect();

        let sd = wad.data(lumpnum + 8);
        let numsectors = sd.len() / 26;
        let mut sectors: Vec<Sector> = (0..numsectors)
            .map(|i| {
                let o = i * 26;
                Sector {
                    floorheight: i16_at(sd, o) << FRACBITS,
                    ceilingheight: i16_at(sd, o + 2) << FRACBITS,
                    floorpic: tl.flat_num(&sd[o + 4..o + 12]),
                    ceilingpic: tl.flat_num(&sd[o + 12..o + 20]),
                    lightlevel: i16_at(sd, o + 20),
                    special: i16_at(sd, o + 22),
                    tag: i16_at(sd, o + 24),
                    soundtraversed: 0,
                    soundtarget: -1,
                    blockbox: [0; 4],
                    soundorg_x: 0,
                    soundorg_y: 0,
                    validcount: 0,
                    thinglist: -1,
                    specialdata: -1,
                    linecount: 0,
                    lines_start: 0,
                }
            })
            .collect();
        // made-up sector for two-sided segs without a back side
        sectors.push(Sector {
            floorheight: 1675863,
            ceilingheight: 7341812,
            floorpic: 0,
            ceilingpic: 0,
            lightlevel: 0,
            special: 0,
            tag: 0,
            soundtraversed: 0,
            soundtarget: -1,
            blockbox: [0; 4],
            soundorg_x: 0,
            soundorg_y: 0,
            validcount: 0,
            thinglist: -1,
            specialdata: -1,
            linecount: 0,
            lines_start: 0,
        });

        let sdd = wad.data(lumpnum + 3);
        let sides: Vec<Side> = (0..sdd.len() / 30)
            .map(|i| {
                let o = i * 30;
                Side {
                    textureoffset: i16_at(sdd, o) << FRACBITS,
                    rowoffset: i16_at(sdd, o + 2) << FRACBITS,
                    toptexture: tl.texture_num(&sdd[o + 4..o + 12]),
                    bottomtexture: tl.texture_num(&sdd[o + 12..o + 20]),
                    midtexture: tl.texture_num(&sdd[o + 20..o + 28]),
                    sector: i16_at(sdd, o + 28),
                }
            })
            .collect();

        let ld = wad.data(lumpnum + 2);
        let lines: Vec<Line> = (0..ld.len() / 14)
            .map(|i| {
                let o = i * 14;
                let v1i = u16_at(ld, o) as u32;
                let v2i = u16_at(ld, o + 2) as u32;
                let v1 = vertexes[v1i as usize];
                let v2 = vertexes[v2i as usize];
                let dx = v2.x.wrapping_sub(v1.x);
                let dy = v2.y.wrapping_sub(v1.y);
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
                let s0 = i16_at(ld, o + 10);
                let s1 = i16_at(ld, o + 12);
                let frontsector = if s0 != -1 { sides[s0 as usize].sector } else { fatal("line without front sector") };
                let backsector = if s1 != -1 { sides[s1 as usize].sector } else { -1 };
                Line {
                    v1,
                    v2,
                    v1i,
                    v2i,
                    dx,
                    dy,
                    flags: i16_at(ld, o + 4),
                    special: i16_at(ld, o + 6),
                    tag: i16_at(ld, o + 8),
                    sidenum: [s0, s1],
                    bbox,
                    slopetype,
                    frontsector,
                    backsector,
                    validcount: 0,
                }
            })
            .collect();

        let ssd = wad.data(lumpnum + 6);
        let mut subsectors: Vec<Subsector> = (0..ssd.len() / 4)
            .map(|i| Subsector { sector: 0, numlines: u16_at(ssd, i * 4) as i32, firstline: u16_at(ssd, i * 4 + 2) as i32 })
            .collect();

        let nd = wad.data(lumpnum + 7);
        let nodes: Vec<Node> = (0..nd.len() / 28)
            .map(|i| {
                let o = i * 28;
                let mut bbox = [[0; 4]; 2];
                for j in 0..2 {
                    for k in 0..4 {
                        bbox[j][k] = i16_at(nd, o + 8 + j * 8 + k * 2) << FRACBITS;
                    }
                }
                Node {
                    x: i16_at(nd, o) << FRACBITS,
                    y: i16_at(nd, o + 2) << FRACBITS,
                    dx: i16_at(nd, o + 4) << FRACBITS,
                    dy: i16_at(nd, o + 6) << FRACBITS,
                    bbox,
                    children: [u16_at(nd, o + 24), u16_at(nd, o + 26)],
                }
            })
            .collect();

        let sgd = wad.data(lumpnum + 5);
        let segs: Vec<Seg> = (0..sgd.len() / 12)
            .map(|i| {
                let o = i * 12;
                let v1 = vertexes[u16_at(sgd, o) as usize];
                let v2 = vertexes[u16_at(sgd, o + 2) as usize];
                let angle = ((i16_at(sgd, o + 4) as u32) << 16) as Angle;
                let linedef = u16_at(sgd, o + 6) as i32;
                let side = i16_at(sgd, o + 8);
                let offset = i16_at(sgd, o + 10) << FRACBITS;
                let ldef = &lines[linedef as usize];
                let sidenum = ldef.sidenum[side as usize];
                if sidenum < 0 {
                    fatal("seg refers to a missing side");
                }
                let frontsector = sides[sidenum as usize].sector;
                let backsector = if ldef.flags & ML_TWOSIDED != 0 {
                    let other = ldef.sidenum[(side ^ 1) as usize];
                    if other < 0 { numsectors as i32 } else { sides[other as usize].sector }
                } else {
                    -1
                };
                Seg { v1, v2, offset, angle, sidedef: sidenum, linedef, frontsector, backsector }
            })
            .collect();

        let td = wad.data(lumpnum + 1);
        let things: Vec<MapThing> = (0..td.len() / 10)
            .map(|i| {
                let o = i * 10;
                MapThing {
                    x: i16_at(td, o) as i16,
                    y: i16_at(td, o + 2) as i16,
                    angle: i16_at(td, o + 4) as i16,
                    type_: i16_at(td, o + 6) as i16,
                    options: i16_at(td, o + 8) as i16,
                }
            })
            .collect();

        // group lines
        for ss in subsectors.iter_mut() {
            ss.sector = sides[segs[ss.firstline as usize].sidedef as usize].sector;
        }
        let mut counts = vec![0i32; numsectors];
        for l in lines.iter() {
            counts[l.frontsector as usize] += 1;
            if l.backsector != -1 && l.backsector != l.frontsector {
                counts[l.backsector as usize] += 1;
            }
        }
        let total: i32 = counts.iter().sum();
        let mut linebuffer = Vec::with_capacity(total as usize);
        // per-sector line lists, in line order
        let mut per: Vec<Vec<i32>> = vec![Vec::new(); numsectors];
        for (li, l) in lines.iter().enumerate() {
            per[l.frontsector as usize].push(li as i32);
            if l.backsector != -1 && l.backsector != l.frontsector {
                per[l.backsector as usize].push(li as i32);
            }
        }
        for si in 0..numsectors {
            let mut bbox = [i32::MIN, i32::MAX, i32::MAX, i32::MIN];
            sectors[si].lines_start = linebuffer.len() as i32;
            sectors[si].linecount = per[si].len() as i32;
            for &li in per[si].iter() {
                linebuffer.push(li);
                let l = &lines[li as usize];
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
            let s = &mut sectors[si];
            if per[si].is_empty() {
                s.soundorg_x = 0;
                s.soundorg_y = 0;
            } else {
                s.soundorg_x = bbox[BOXRIGHT].wrapping_add(bbox[BOXLEFT]) / 2;
                s.soundorg_y = bbox[BOXTOP].wrapping_add(bbox[BOXBOTTOM]) / 2;
            }
            const MAXRADIUS: i32 = 32 << 16;
            let mut b = bbox[BOXTOP].wrapping_sub(bmaporgy).wrapping_add(MAXRADIUS) >> 23;
            if b >= bmapheight {
                b = bmapheight - 1;
            }
            s.blockbox[BOXTOP] = b;
            let mut b = bbox[BOXBOTTOM].wrapping_sub(bmaporgy).wrapping_sub(MAXRADIUS) >> 23;
            if b < 0 {
                b = 0;
            }
            s.blockbox[BOXBOTTOM] = b;
            let mut b = bbox[BOXRIGHT].wrapping_sub(bmaporgx).wrapping_add(MAXRADIUS) >> 23;
            if b >= bmapwidth {
                b = bmapwidth - 1;
            }
            s.blockbox[BOXRIGHT] = b;
            let mut b = bbox[BOXLEFT].wrapping_sub(bmaporgx).wrapping_sub(MAXRADIUS) >> 23;
            if b < 0 {
                b = 0;
            }
            s.blockbox[BOXLEFT] = b;
        }

        // reject with padding
        let rj = wad.data(lumpnum + 9);
        let need = (numsectors * numsectors + 7) / 8;
        let mut reject = rj.to_vec();
        if reject.len() < need {
            let mut pad = Vec::new();
            pad.extend_from_slice(&((4 * total + 24) as u32).to_le_bytes());
            pad.extend_from_slice(&0u32.to_le_bytes());
            pad.extend_from_slice(&50u32.to_le_bytes());
            pad.extend_from_slice(&0x1D4A11u32.to_le_bytes());
            let missing = need - reject.len();
            for i in 0..missing {
                reject.push(if i < 16 { pad[i] } else { 0 });
            }
        }

        let ssgrid = SsGrid::build(&nodes, &vertexes);
        let line_vc = vec![0; lines.len()];
        let seg_line = segs.iter().map(|s| s.linedef as u32).collect();
        let sight = lines
            .iter()
            .map(|l| SightLine {
                x1: l.v1.x,
                y1: l.v1.y,
                x2: l.v2.x,
                y2: l.v2.y,
                front: l.frontsector,
                back: if l.flags & ML_TWOSIDED == 0 || l.backsector == -1 { -1 } else { l.backsector },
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
            reject,
            blockmaplump,
            bmaporgx,
            bmaporgy,
            bmapwidth,
            bmapheight,
            blocklinks,
            ssgrid,
            line_vc,
            seg_line,
            sight,
        }
    }
}
