//! Map geometry: loading and spatial queries.
use crate::gfx::Gfx;
use crate::wad::{name8, rd16, rdu16, Wad};

pub const ML_BLOCKING: u16 = 1;
pub const ML_BLOCKMONSTERS: u16 = 2;
pub const ML_TWOSIDED: u16 = 4;
pub const ML_DONTPEGTOP: u16 = 8;
pub const ML_DONTPEGBOTTOM: u16 = 16;
pub const ML_SECRET: u16 = 32;
pub const ML_SOUNDBLOCK: u16 = 64;
pub const ML_DONTDRAW: u16 = 128;
pub const ML_MAPPED: u16 = 256;

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub v1: usize,
    pub v2: usize,
    pub flags: u16,
    pub special: i32,
    pub tag: i32,
    pub side: [i32; 2],
    pub front: usize,
    pub back: Option<usize>,
    pub bbox: [f64; 4], // minx, miny, maxx, maxy
}

#[derive(Clone, Debug)]
pub struct Side {
    pub xoff: f64,
    pub yoff: f64,
    pub top: usize,
    pub bottom: usize,
    pub mid: usize,
    pub sector: usize,
}

#[derive(Clone, Debug)]
pub struct Sector {
    pub floor: f64,
    pub ceil: f64,
    pub floorpic: usize,
    pub ceilpic: usize,
    pub light: i32,
    pub special: i32,
    pub tag: i32,
    pub lines: Vec<usize>,
    pub bbox: [f64; 4],
    pub orig_floor: f64,
    pub orig_ceil: f64,
    pub orig_light: i32,
}

#[derive(Clone, Debug)]
pub struct Seg {
    pub v1: usize,
    pub v2: usize,
    pub line: usize,
    pub side: usize,
    pub offset: f64,
    pub sidedef: usize,
    pub front: usize,
    pub back: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct SubSector {
    pub first: usize,
    pub count: usize,
    pub sector: usize,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub x: f64,
    pub y: f64,
    pub dx: f64,
    pub dy: f64,
    pub bbox: [[f64; 4]; 2], // top,bottom,left,right
    pub child: [u16; 2],
}

#[derive(Clone, Debug)]
pub struct MapThing {
    pub x: f64,
    pub y: f64,
    pub angle: i32,
    pub kind: i32,
    pub flags: i32,
}

#[derive(Clone)]
pub struct Level {
    pub name: String,
    pub verts: Vec<Vertex>,
    pub lines: Vec<Line>,
    pub sides: Vec<Side>,
    pub sectors: Vec<Sector>,
    pub segs: Vec<Seg>,
    pub subsectors: Vec<SubSector>,
    pub nodes: Vec<Node>,
    pub things: Vec<MapThing>,
    pub bm_x: f64,
    pub bm_y: f64,
    pub bm_w: i32,
    pub bm_h: i32,
    pub blocks: Vec<Vec<usize>>,
    pub sky_tex: usize,
    pub bbox: [f64; 4],
}

impl Level {
    pub fn load(wad: &Wad, gfx: &Gfx, name: &str) -> Result<Level, String> {
        let base = wad.find(name).ok_or_else(|| format!("map {} not found", name))?;
        let lump = |off: usize, expect: &str| -> Result<&[u8], String> {
            let l = &wad.lumps[base + off];
            if l.name != expect {
                return Err(format!("{}: expected {} got {}", name, expect, l.name));
            }
            Ok(&l.data[..])
        };
        let d_things = lump(1, "THINGS")?;
        let d_lines = lump(2, "LINEDEFS")?;
        let d_sides = lump(3, "SIDEDEFS")?;
        let d_verts = lump(4, "VERTEXES")?;
        let d_segs = lump(5, "SEGS")?;
        let d_ss = lump(6, "SSECTORS")?;
        let d_nodes = lump(7, "NODES")?;
        let d_secs = lump(8, "SECTORS")?;
        let d_bm = lump(10, "BLOCKMAP")?;

        let verts: Vec<Vertex> = (0..d_verts.len() / 4).map(|i| Vertex { x: rd16(d_verts, i * 4) as f64, y: rd16(d_verts, i * 4 + 2) as f64 }).collect();
        let mut sectors: Vec<Sector> = (0..d_secs.len() / 26)
            .map(|i| {
                let o = i * 26;
                let f = rd16(d_secs, o) as f64;
                let c = rd16(d_secs, o + 2) as f64;
                let l = rd16(d_secs, o + 20) as i32;
                Sector {
                    floor: f,
                    ceil: c,
                    floorpic: gfx.flat(&name8(&d_secs[o + 4..o + 12])),
                    ceilpic: gfx.flat(&name8(&d_secs[o + 12..o + 20])),
                    light: l,
                    special: rd16(d_secs, o + 22) as i32,
                    tag: rd16(d_secs, o + 24) as i32,
                    lines: Vec::new(),
                    bbox: [f64::MAX, f64::MAX, f64::MIN, f64::MIN],
                    orig_floor: f,
                    orig_ceil: c,
                    orig_light: l,
                }
            })
            .collect();
        let sides: Vec<Side> = (0..d_sides.len() / 30)
            .map(|i| {
                let o = i * 30;
                Side {
                    xoff: rd16(d_sides, o) as f64,
                    yoff: rd16(d_sides, o + 2) as f64,
                    top: gfx.tex(&name8(&d_sides[o + 4..o + 12])),
                    bottom: gfx.tex(&name8(&d_sides[o + 12..o + 20])),
                    mid: gfx.tex(&name8(&d_sides[o + 20..o + 28])),
                    sector: (rdu16(d_sides, o + 28) as usize).min(sectors.len().saturating_sub(1)),
                }
            })
            .collect();
        let mut lines: Vec<Line> = Vec::new();
        for i in 0..d_lines.len() / 14 {
            let o = i * 14;
            let v1 = rdu16(d_lines, o) as usize;
            let v2 = rdu16(d_lines, o + 2) as usize;
            let s0 = rdu16(d_lines, o + 10);
            let s1 = rdu16(d_lines, o + 12);
            let side = [if s0 == 0xffff { -1 } else { s0 as i32 }, if s1 == 0xffff { -1 } else { s1 as i32 }];
            let front = if side[0] >= 0 { sides[side[0] as usize].sector } else { 0 };
            let back = if side[1] >= 0 { Some(sides[side[1] as usize].sector) } else { None };
            let (a, b) = (verts[v1], verts[v2]);
            lines.push(Line {
                v1,
                v2,
                flags: rdu16(d_lines, o + 4),
                special: rd16(d_lines, o + 6) as i32,
                tag: rd16(d_lines, o + 8) as i32,
                side,
                front,
                back,
                bbox: [a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y)],
            });
        }
        for (i, l) in lines.iter().enumerate() {
            let mut add = |s: usize| {
                let sec = &mut sectors[s];
                if !sec.lines.contains(&i) {
                    sec.lines.push(i);
                }
                sec.bbox[0] = sec.bbox[0].min(l.bbox[0]);
                sec.bbox[1] = sec.bbox[1].min(l.bbox[1]);
                sec.bbox[2] = sec.bbox[2].max(l.bbox[2]);
                sec.bbox[3] = sec.bbox[3].max(l.bbox[3]);
            };
            add(l.front);
            if let Some(b) = l.back {
                add(b);
            }
        }
        let segs: Vec<Seg> = (0..d_segs.len() / 12)
            .map(|i| {
                let o = i * 12;
                let line = rdu16(d_segs, o + 6) as usize;
                let side = rd16(d_segs, o + 8) as usize & 1;
                let l = &lines[line];
                let sd = if l.side[side] >= 0 { l.side[side] as usize } else { l.side[0].max(0) as usize };
                let other = l.side[side ^ 1];
                Seg {
                    v1: rdu16(d_segs, o) as usize,
                    v2: rdu16(d_segs, o + 2) as usize,
                    line,
                    side,
                    offset: rd16(d_segs, o + 10) as f64,
                    sidedef: sd,
                    front: sides[sd].sector,
                    back: if other >= 0 && l.flags & ML_TWOSIDED != 0 { Some(sides[other as usize].sector) } else { None },
                }
            })
            .collect();
        let subsectors: Vec<SubSector> = (0..d_ss.len() / 4)
            .map(|i| {
                let count = rdu16(d_ss, i * 4) as usize;
                let first = rdu16(d_ss, i * 4 + 2) as usize;
                SubSector { first, count, sector: if first < segs.len() { segs[first].front } else { 0 } }
            })
            .collect();
        let nodes: Vec<Node> = (0..d_nodes.len() / 28)
            .map(|i| {
                let o = i * 28;
                let r = |k: usize| rd16(d_nodes, o + k) as f64;
                Node {
                    x: r(0),
                    y: r(2),
                    dx: r(4),
                    dy: r(6),
                    bbox: [[r(8), r(10), r(12), r(14)], [r(16), r(18), r(20), r(22)]],
                    child: [rdu16(d_nodes, o + 24), rdu16(d_nodes, o + 26)],
                }
            })
            .collect();
        let things: Vec<MapThing> = (0..d_things.len() / 10)
            .map(|i| {
                let o = i * 10;
                MapThing { x: rd16(d_things, o) as f64, y: rd16(d_things, o + 2) as f64, angle: rd16(d_things, o + 4) as i32, kind: rd16(d_things, o + 6) as i32, flags: rd16(d_things, o + 8) as i32 }
            })
            .collect();
        // blockmap
        let bm_x = rd16(d_bm, 0) as f64;
        let bm_y = rd16(d_bm, 2) as f64;
        let bm_w = rd16(d_bm, 4) as i32;
        let bm_h = rd16(d_bm, 6) as i32;
        let mut blocks = Vec::with_capacity((bm_w * bm_h) as usize);
        for b in 0..(bm_w * bm_h) as usize {
            let mut off = rdu16(d_bm, 8 + 2 * b) as usize * 2;
            let mut v = Vec::new();
            // first entry is a 0 marker
            if off + 1 < d_bm.len() && rdu16(d_bm, off) == 0 {
                off += 2;
            }
            while off + 1 < d_bm.len() {
                let li = rdu16(d_bm, off);
                if li == 0xffff {
                    break;
                }
                if (li as usize) < lines.len() {
                    v.push(li as usize);
                }
                off += 2;
            }
            blocks.push(v);
        }
        let mut bbox = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for v in &verts {
            bbox[0] = bbox[0].min(v.x);
            bbox[1] = bbox[1].min(v.y);
            bbox[2] = bbox[2].max(v.x);
            bbox[3] = bbox[3].max(v.y);
        }
        Ok(Level { name: name.to_string(), verts, lines, sides, sectors, segs, subsectors, nodes, things, bm_x, bm_y, bm_w, bm_h, blocks, sky_tex: 0, bbox })
    }

    pub fn point_on_side(x: f64, y: f64, n: &Node) -> usize {
        let dx = x - n.x;
        let dy = y - n.y;
        if n.dy * dx - n.dx * dy > 0.0 {
            0 // right/front
        } else {
            1
        }
    }

    pub fn subsector_at(&self, x: f64, y: f64) -> usize {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut n = self.nodes.len() - 1;
        loop {
            let node = &self.nodes[n];
            let side = Self::point_on_side(x, y, node);
            let c = node.child[side];
            if c & 0x8000 != 0 {
                return (c & 0x7fff) as usize;
            }
            n = c as usize;
        }
    }
    pub fn sector_at(&self, x: f64, y: f64) -> usize {
        self.subsectors[self.subsector_at(x, y)].sector
    }

    /// Call f for every line in blockmap cells touched by box.
    pub fn lines_in_box(&self, x0: f64, y0: f64, x1: f64, y1: f64, mut f: impl FnMut(usize)) {
        let bx0 = (((x0 - self.bm_x) / 128.0).floor() as i32).max(0);
        let by0 = (((y0 - self.bm_y) / 128.0).floor() as i32).max(0);
        let bx1 = (((x1 - self.bm_x) / 128.0).floor() as i32).min(self.bm_w - 1);
        let by1 = (((y1 - self.bm_y) / 128.0).floor() as i32).min(self.bm_h - 1);
        if bx0 > bx1 || by0 > by1 {
            return;
        }
        // small dedupe using a local vec
        let mut seen: Vec<usize> = Vec::new();
        for by in by0..=by1 {
            for bx in bx0..=bx1 {
                for &l in &self.blocks[(by * self.bm_w + bx) as usize] {
                    if !seen.contains(&l) {
                        seen.push(l);
                        f(l);
                    }
                }
            }
        }
    }

    pub fn line_vec(&self, l: usize) -> (f64, f64, f64, f64) {
        let ln = &self.lines[l];
        let a = self.verts[ln.v1];
        let b = self.verts[ln.v2];
        (a.x, a.y, b.x - a.x, b.y - a.y)
    }

    /// Which side of a line a point is: 0 front (right), 1 back.
    pub fn line_side(&self, l: usize, x: f64, y: f64) -> usize {
        let (x1, y1, dx, dy) = self.line_vec(l);
        if (x - x1) * dy - (y - y1) * dx >= 0.0 {
            0
        } else {
            1
        }
    }

    /// Opening (top, bottom) of a two-sided line, None if one-sided.
    pub fn opening(&self, l: usize) -> Option<(f64, f64)> {
        let ln = &self.lines[l];
        let b = ln.back?;
        let f = &self.sectors[ln.front];
        let bk = &self.sectors[b];
        Some((f.ceil.min(bk.ceil), f.floor.max(bk.floor)))
    }

    /// Lowest/highest neighbouring floor/ceiling.
    pub fn neighbours(&self, s: usize) -> Vec<usize> {
        let mut v = Vec::new();
        for &l in &self.sectors[s].lines {
            let ln = &self.lines[l];
            if let Some(b) = ln.back {
                let o = if ln.front == s { b } else { ln.front };
                if o != s && !v.contains(&o) {
                    v.push(o);
                }
            }
        }
        v
    }
}

/// Distance from point to segment, and closest point parameter.
pub fn point_seg_dist(px: f64, py: f64, x1: f64, y1: f64, dx: f64, dy: f64) -> (f64, f64) {
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((px - x1) * dx + (py - y1) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let cx = x1 + t * dx - px;
    let cy = y1 + t * dy - py;
    ((cx * cx + cy * cy).sqrt(), t)
}

/// Segment intersection: returns t along first segment (0..1) if segments cross.
pub fn seg_intersect(ax: f64, ay: f64, adx: f64, ady: f64, bx: f64, by: f64, bdx: f64, bdy: f64) -> Option<f64> {
    let den = adx * bdy - ady * bdx;
    if den.abs() < 1e-9 {
        return None;
    }
    let t = ((bx - ax) * bdy - (by - ay) * bdx) / den;
    let u = ((bx - ax) * ady - (by - ay) * adx) / den;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(t)
    } else {
        None
    }
}
