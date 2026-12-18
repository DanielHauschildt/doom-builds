//! Views §3: the third-person picture, 640 × 336, with a depth for every pixel.
use super::camera::Camera;
use super::{Frame, SW, VIEW_H};
use crate::assets::{Assets, Patch};
use crate::data::*;
use crate::fixed::*;
use crate::game::level::*;
use crate::game::*;

const FOCAL: f64 = 320.0;
const CX: f64 = 320.0;
const CY: f64 = 168.0;
const NEAR: f64 = 1.0;

fn f(v: Fixed) -> f64 {
    v as f64 / 65536.0
}

struct Masked {
    x1: usize,
    x2: usize,
    seg: usize,
    // per column: depth, u, top clip (first free row), bottom clip (last free row + 1)
    cols: Vec<(f32, f32, i16, i16)>,
}

pub struct ViewRenderer {
    depth: Vec<f32>,
    ceilclip: Vec<i32>,
    floorclip: Vec<i32>,
    solid_count: usize,
    masked: Vec<Masked>,
    pub seen_lines: Vec<usize>,
}

struct Ctx<'a> {
    g: &'a Game,
    a: &'a Assets,
    cx: f64,
    cy: f64,
    cz: f64,
    cos: f64,
    sin: f64,
    extralight: i32,
    fixed: i32,
    sky_tex: i32,
    view_angle: Angle,
}

impl ViewRenderer {
    pub fn new() -> ViewRenderer {
        ViewRenderer {
            depth: vec![0.0; SW * VIEW_H],
            ceilclip: vec![-1; SW],
            floorclip: vec![VIEW_H as i32; SW],
            solid_count: 0,
            masked: Vec::new(),
            seen_lines: Vec::new(),
        }
    }

    pub fn render(&mut self, fr: &mut Frame, g: &Game, cam: &Camera) {
        self.depth.fill(f32::INFINITY);
        self.ceilclip.fill(-1);
        self.floorclip.fill(VIEW_H as i32);
        self.solid_count = 0;
        self.masked.clear();
        self.seen_lines.clear();
        for p in &mut fr.px[..SW * VIEW_H] {
            *p = 0;
        }
        let pl = &g.players[g.displayplayer];
        let a = cam.angle as f64 * std::f64::consts::TAU / 4294967296.0;
        let ctx = Ctx {
            g,
            a: &g.assets,
            cx: cam.x,
            cy: cam.y,
            cz: cam.z,
            cos: a.cos(),
            sin: a.sin(),
            extralight: pl.extralight,
            fixed: pl.fixedcolormap,
            sky_tex: g.skytexture,
            view_angle: cam.angle,
        };
        if !g.level.nodes.is_empty() {
            self.node(&ctx, fr, g.level.nodes.len() - 1);
        } else if !g.level.subsectors.is_empty() {
            self.subsector(&ctx, fr, 0);
        }
        self.draw_masked(&ctx, fr);
        self.draw_things(&ctx, fr, cam);
    }

    fn node(&mut self, c: &Ctx, fr: &mut Frame, n: usize) {
        if self.solid_count >= SW {
            return;
        }
        let node = &c.g.level.nodes[n];
        let px = (c.cx * 65536.0) as i32;
        let py = (c.cy * 65536.0) as i32;
        let side = point_on_node_side(px, py, node);
        for (k, s) in [side, side ^ 1].into_iter().enumerate() {
            if k == 1 && !self.bbox_visible(c, &node.bbox[s]) {
                continue;
            }
            let child = node.children[s];
            if child & 0x8000 != 0 {
                self.subsector(c, fr, (child & 0x7fff) as usize);
            } else {
                self.node(c, fr, child as usize);
            }
        }
    }

    fn bbox_visible(&self, c: &Ctx, b: &[Fixed; 4]) -> bool {
        let (top, bot, left, right) = (f(b[BOXTOP]), f(b[BOXBOTTOM]), f(b[BOXLEFT]), f(b[BOXRIGHT]));
        if c.cx >= left && c.cx <= right && c.cy >= bot && c.cy <= top {
            return true;
        }
        let corners = [(left, top), (right, top), (left, bot), (right, bot)];
        let mut minx = f64::INFINITY;
        let mut maxx = f64::NEG_INFINITY;
        let mut any_front = false;
        let mut any_behind = false;
        for (x, y) in corners {
            let (dx, dy) = (x - c.cx, y - c.cy);
            let d = dx * c.cos + dy * c.sin;
            let s = dx * c.sin - dy * c.cos;
            if d > NEAR {
                any_front = true;
                let sx = CX + s * FOCAL / d;
                minx = minx.min(sx);
                maxx = maxx.max(sx);
            } else {
                any_behind = true;
                // behind: extends to the edge on its side
                if s < 0.0 {
                    minx = f64::NEG_INFINITY;
                } else {
                    maxx = f64::INFINITY;
                }
            }
        }
        if !any_front {
            return false;
        }
        if any_behind {
            // conservative
            if minx == f64::NEG_INFINITY && maxx == f64::INFINITY {
                return true;
            }
        }
        let x1 = minx.max(0.0).floor() as i64;
        let x2 = maxx.min(SW as f64 - 1.0).ceil() as i64;
        if x2 < 0 || x1 >= SW as i64 || x1 > x2 {
            return false;
        }
        (x1 as usize..=x2 as usize).any(|x| self.ceilclip[x] + 1 < self.floorclip[x])
    }

    fn subsector(&mut self, c: &Ctx, fr: &mut Frame, ss: usize) {
        let s = &c.g.level.subsectors[ss];
        for i in s.firstline..s.firstline + s.numlines {
            self.seg(c, fr, i);
        }
    }

    fn light_q(&self, c: &Ctx, sector: usize) -> i32 {
        (c.g.level.sectors[sector].lightlevel >> 4) + c.extralight
    }

    fn wall_table(&self, c: &Ctx, q: i32, depth: f64) -> usize {
        if c.fixed != 0 {
            return c.fixed as usize;
        }
        let q = q.clamp(0, 15);
        let j = ((2560.0 / depth.max(0.01)) as i32).min(47);
        (60 - 4 * q - j / 2).clamp(0, 31) as usize
    }

    fn flat_table(&self, c: &Ctx, q: i32, depth: f64) -> usize {
        if c.fixed != 0 {
            return c.fixed as usize;
        }
        let q = q.clamp(0, 15);
        let j = ((depth / 16.0) as i32).clamp(0, 127);
        (60 - 4 * q - 80 / (j + 1)).clamp(0, 31) as usize
    }

    fn seg(&mut self, c: &Ctx, fr: &mut Frame, si: usize) {
        let lvl = &c.g.level;
        let seg = &lvl.segs[si];
        let v1 = lvl.vertexes[seg.v1];
        let v2 = lvl.vertexes[seg.v2];
        let (x1, y1, x2, y2) = (f(v1.x), f(v1.y), f(v2.x), f(v2.y));
        // front side only
        if (c.cx - x1) * (y2 - y1) - (c.cy - y1) * (x2 - x1) <= 0.0 {
            return;
        }
        let tr = |x: f64, y: f64| {
            let (dx, dy) = (x - c.cx, y - c.cy);
            (dx * c.cos + dy * c.sin, dx * c.sin - dy * c.cos)
        };
        let (mut d1, mut s1) = tr(x1, y1);
        let (mut d2, mut s2) = tr(x2, y2);
        let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt();
        let side = &lvl.sides[seg.sidedef];
        let u0 = f(seg.offset) + f(side.textureoffset);
        let (mut u1, mut u2) = (u0, u0 + len);
        if d1 < NEAR && d2 < NEAR {
            return;
        }
        if d1 < NEAR {
            let t = (NEAR - d1) / (d2 - d1);
            s1 += (s2 - s1) * t;
            u1 += (u2 - u1) * t;
            d1 = NEAR;
        } else if d2 < NEAR {
            let t = (NEAR - d2) / (d1 - d2);
            s2 += (s1 - s2) * t;
            u2 += (u1 - u2) * t;
            d2 = NEAR;
        }
        let sx1 = CX + s1 * FOCAL / d1;
        let sx2 = CX + s2 * FOCAL / d2;
        if sx2 <= sx1 {
            return;
        }
        let xa = (sx1 - 0.5).ceil().max(0.0) as i64;
        let xb = ((sx2 - 0.5).ceil() as i64).min(SW as i64);
        if xa >= xb {
            return;
        }
        let line = &lvl.lines[seg.linedef];
        let fs_i = seg.frontsector;
        let fs = &lvl.sectors[fs_i];
        let bs_i = seg.backsector;
        let sky = c.a.skyflatnum;
        let mut fceil = f(fs.ceilingheight);
        let ffloor = f(fs.floorheight);
        let (bceil, bfloor) = match bs_i {
            Some(b) => (f(lvl.sectors[b].ceilingheight), f(lvl.sectors[b].floorheight)),
            None => (0.0, 0.0),
        };
        let fsky = fs.ceilingpic == sky;
        let both_sky = bs_i.map(|b| fsky && lvl.sectors[b].ceilingpic == sky).unwrap_or(false);
        if both_sky {
            fceil = bceil;
        }
        let tt = &c.g.tex_trans;
        let trans = |t: i32| -> i32 { if t > 0 { tt.get(t as usize).copied().unwrap_or(t) } else { t } };
        let mid = trans(side.midtexture);
        let top = trans(side.toptexture);
        let bot = trans(side.bottomtexture);
        let textures = &c.a.textures;
        let mut q = self.light_q(c, fs_i);
        if v1.y == v2.y {
            q -= 1;
        } else if v1.x == v2.x {
            q += 1;
        }
        // pegging (texture top edges, map units)
        let peg_top_mid = if line.flags & ML_DONTPEGBOTTOM != 0 {
            ffloor + c.a.texture_height(side.midtexture) as f64
        } else {
            f(fs.ceilingheight)
        };
        let peg_upper = if line.flags & ML_DONTPEGTOP != 0 {
            f(fs.ceilingheight)
        } else {
            bceil + c.a.texture_height(side.toptexture) as f64
        };
        let peg_lower = if line.flags & ML_DONTPEGBOTTOM != 0 { f(fs.ceilingheight) } else { bfloor };
        let rowoff = f(side.rowoffset);
        let ceil_visible = fceil > c.cz || fsky;
        let floor_visible = ffloor < c.cz;
        let mut seen = false;
        let mut masked_cols: Vec<(f32, f32, i16, i16)> = Vec::new();
        let has_masked = bs_i.is_some() && mid > 0;
        let (iz1, iz2) = (1.0 / d1, 1.0 / d2);
        let (uz1, uz2) = (u1 / d1, u2 / d2);
        for x in xa as usize..xb as usize {
            let ct = self.ceilclip[x];
            let fb = self.floorclip[x];
            if ct + 1 >= fb {
                if has_masked {
                    masked_cols.push((0.0, 0.0, 0, 0));
                }
                continue;
            }
            seen = true;
            let t = ((x as f64 + 0.5 - sx1) / (sx2 - sx1)).clamp(0.0, 1.0);
            let iz = iz1 + (iz2 - iz1) * t;
            let depth = 1.0 / iz;
            let u = (uz1 + (uz2 - uz1) * t) / iz;
            let row_of = |h: f64| CY - (h - c.cz) * FOCAL / depth;
            let ytop = row_of(fceil);
            let ybot = row_of(ffloor);
            // first row below the ceiling, last row above the floor
            let a_row = ((ytop - 0.5).ceil() as i32).max(ct + 1);
            let z_row = ((ybot - 0.5).ceil() as i32 - 1).min(fb - 1);
            // ceiling
            if ceil_visible {
                let to = (a_row - 1).min(fb - 1);
                if fsky {
                    self.sky_column(c, fr, x, ct + 1, to, depth as f32);
                } else {
                    self.flat_column(c, fr, x, ct + 1, to, fceil, fs.ceilingpic, q_of(self, c, fs_i));
                }
            }
            if floor_visible {
                let from = (z_row + 1).max(ct + 1);
                if fs.floorpic == sky {
                    self.sky_column(c, fr, x, from, fb - 1, depth as f32);
                } else {
                    self.flat_column(c, fr, x, from, fb - 1, ffloor, fs.floorpic, q_of(self, c, fs_i));
                }
            }
            let table = self.wall_table(c, q, depth);
            match bs_i {
                None => {
                    if mid > 0 {
                        self.wall_column(c, fr, x, a_row, z_row, depth, u, mid, peg_top_mid + rowoff, table);
                    }
                    self.ceilclip[x] = VIEW_H as i32;
                    self.floorclip[x] = -1;
                    self.solid_count += 1;
                }
                Some(_) => {
                    let mut nct = if ceil_visible { (a_row - 1).max(ct) } else { ct };
                    let mut nfb = if floor_visible { (z_row + 1).min(fb) } else { fb };
                    if bceil < fceil && !both_sky {
                        let y = (((row_of(bceil)) - 0.5).ceil() as i32 - 1).min(fb - 1);
                        if top > 0 {
                            if y >= a_row {
                                self.wall_column(c, fr, x, a_row, y, depth, u, top, peg_upper + rowoff, table);
                            }
                            nct = nct.max(y.max(a_row - 1));
                        }
                    }
                    if bfloor > ffloor {
                        let y = (((row_of(bfloor)) - 0.5).ceil() as i32).max(nct + 1);
                        if bot > 0 {
                            if y <= z_row {
                                self.wall_column(c, fr, x, y, z_row, depth, u, bot, peg_lower + rowoff, table);
                            }
                            nfb = nfb.min(y.min(z_row + 1));
                        }
                    }
                    // a closed opening
                    if bceil <= bfloor && !both_sky {
                        let bt = row_of(bceil);
                        let bb = row_of(bfloor);
                        if bt >= bb {
                            nct = VIEW_H as i32;
                            nfb = -1;
                        }
                    }
                    if has_masked {
                        masked_cols.push((depth as f32, u as f32, (nct + 1) as i16, nfb as i16));
                    }
                    if nct + 1 >= nfb && self.ceilclip[x] + 1 < self.floorclip[x] {
                        self.solid_count += 1;
                    }
                    self.ceilclip[x] = nct;
                    self.floorclip[x] = nfb;
                }
            }
        }
        if seen {
            self.seen_lines.push(seg.linedef);
        }
        if has_masked && masked_cols.iter().any(|m| m.0 > 0.0) {
            self.masked.push(Masked { x1: xa as usize, x2: xb as usize, seg: si, cols: masked_cols });
        }
    }

    fn wall_column(&mut self, c: &Ctx, fr: &mut Frame, x: usize, y1: i32, y2: i32, depth: f64, u: f64, tex: i32, top: f64, table: usize) {
        let Some(t) = c.a.textures.get(tex as usize) else { return };
        if t.height <= 0 || t.width <= 0 {
            return;
        }
        let col = ((u.floor() as i64) & t.widthmask as i64) as usize;
        let col = col.min(t.width as usize - 1);
        let pixels = &t.pixels[col * t.height as usize..(col + 1) * t.height as usize];
        let cmap = &c.a.colormaps[table * 256..table * 256 + 256];
        let step = depth / FOCAL;
        let y1 = y1.max(0);
        let y2 = y2.min(VIEW_H as i32 - 1);
        let dz = depth as f32;
        for y in y1..=y2 {
            let wz = c.cz - (y as f64 + 0.5 - CY) * step;
            let row = ((top - wz).floor() as i64).rem_euclid(t.height as i64) as usize;
            let i = y as usize * SW + x;
            fr.px[i] = cmap[pixels[row] as usize];
            self.depth[i] = dz;
        }
    }

    fn sky_column(&mut self, c: &Ctx, fr: &mut Frame, x: usize, y1: i32, y2: i32, dz: f32) {
        let y1 = y1.max(0);
        let y2 = y2.min(VIEW_H as i32 - 1);
        if y1 > y2 {
            return;
        }
        let Some(t) = c.a.textures.get(c.sky_tex as usize) else { return };
        let ang = (x as f64 + 0.5 - CX) / FOCAL;
        let a = c.view_angle.wrapping_sub((ang.atan() * 4294967296.0 / std::f64::consts::TAU) as i32 as u32);
        let col = ((a >> 22) as i64 & t.widthmask as i64) as usize;
        let col = col.min(t.width as usize - 1);
        let h = t.height as usize;
        let pixels = &t.pixels[col * h..(col + 1) * h];
        let cmap = &c.a.colormaps[0..256];
        for y in y1..=y2 {
            let row = ((100.0 + (y as f64 + 0.5 - CY) / 2.0).floor() as i64).rem_euclid(128) as usize;
            let i = y as usize * SW + x;
            fr.px[i] = cmap[pixels[row.min(h - 1) % h.max(1)] as usize];
            self.depth[i] = dz;
        }
    }

    fn flat_column(&mut self, c: &Ctx, fr: &mut Frame, x: usize, y1: i32, y2: i32, h: f64, pic: i32, q: i32) {
        let y1 = y1.max(0);
        let y2 = y2.min(VIEW_H as i32 - 1);
        if y1 > y2 {
            return;
        }
        let pic = c.g.flat_trans.get(pic as usize).copied().unwrap_or(pic);
        let data = c.a.flat_data(&c.g.wad, pic);
        if data.len() < 4096 {
            return;
        }
        let rx = (x as f64 + 0.5 - CX) / FOCAL;
        let dirx = c.cos + c.sin * rx;
        let diry = c.sin - c.cos * rx;
        let dh = c.cz - h;
        for y in y1..=y2 {
            let dy = y as f64 + 0.5 - CY;
            if dy == 0.0 {
                continue;
            }
            let z = dh * FOCAL / dy;
            if z <= 0.0 {
                continue;
            }
            let wx = c.cx + dirx * z;
            let wy = c.cy + diry * z;
            let col = (wx.floor() as i64).rem_euclid(64) as usize;
            let row = ((-wy).floor() as i64).rem_euclid(64) as usize;
            let table = self.flat_table(c, q, z);
            let i = y as usize * SW + x;
            fr.px[i] = c.a.colormaps[table * 256 + data[row * 64 + col] as usize];
            self.depth[i] = z as f32;
        }
    }

    fn draw_masked(&mut self, c: &Ctx, fr: &mut Frame) {
        let masked = std::mem::take(&mut self.masked);
        for m in masked.iter().rev() {
            let lvl = &c.g.level;
            let seg = &lvl.segs[m.seg];
            let line = &lvl.lines[seg.linedef];
            let side = &lvl.sides[seg.sidedef];
            let fs = &lvl.sectors[seg.frontsector];
            let Some(b) = seg.backsector else { continue };
            let bs = &lvl.sectors[b];
            let tex = c.g.tex_trans.get(side.midtexture as usize).copied().unwrap_or(side.midtexture);
            let Some(t) = c.a.textures.get(tex as usize) else { continue };
            let top = if line.flags & ML_DONTPEGBOTTOM != 0 {
                f(fs.floorheight.max(bs.floorheight)) + t.height as f64
            } else {
                f(fs.ceilingheight.min(bs.ceilingheight))
            } + f(side.rowoffset);
            let v1 = lvl.vertexes[seg.v1];
            let v2 = lvl.vertexes[seg.v2];
            let mut q = self.light_q(c, seg.frontsector);
            if v1.y == v2.y {
                q -= 1;
            } else if v1.x == v2.x {
                q += 1;
            }
            for x in m.x1..m.x2 {
                let (dz, u, ylo, yhi) = m.cols[x - m.x1];
                if dz <= 0.0 {
                    continue;
                }
                let depth = dz as f64;
                let table = self.wall_table(c, q, depth);
                let col = ((u.floor() as i64) & t.widthmask as i64) as usize;
                let col = col.min(t.width as usize - 1);
                let h = t.height as usize;
                let step = depth / FOCAL;
                for y in (ylo as i32).max(0)..(yhi as i32).min(VIEW_H as i32) {
                    let wz = c.cz - (y as f64 + 0.5 - CY) * step;
                    let row = (top - wz).floor();
                    if row < 0.0 || row >= h as f64 {
                        continue;
                    }
                    let k = col * h + row as usize;
                    if t.mask[k] == 0 {
                        continue;
                    }
                    let i = y as usize * SW + x;
                    if dz < self.depth[i] {
                        fr.px[i] = c.a.colormaps[table * 256 + t.pixels[k] as usize];
                        self.depth[i] = dz;
                    }
                }
            }
        }
    }

    fn draw_things(&mut self, c: &Ctx, fr: &mut Frame, cam: &Camera) {
        struct Vis {
            depth: f64,
            id: MobjId,
            sprite: usize,
            frame: u32,
            x: f64,
            y: f64,
            z: f64,
            fullbright: bool,
            spark: bool,
        }
        let g = c.g;
        let mut vis: Vec<Vis> = Vec::new();
        for (id, m) in g.mobjs.iter().enumerate() {
            if m.removed || m.flags & mf::NOT_IN_SECTOR_LIST != 0 {
                continue;
            }
            if m.pack && m.flags & mf::PICKUP == 0 {
                continue;
            }
            let (sprite, frame) = racer_picture(g, id as MobjId).unwrap_or((m.sprite, m.frame));
            let (x, y, z) = (f(m.x), f(m.y), f(m.z));
            let (dx, dy) = (x - c.cx, y - c.cy);
            let depth = dx * c.cos + dy * c.sin;
            if depth < 4.0 {
                continue;
            }
            vis.push(Vis { depth, id: id as MobjId, sprite, frame, x, y, z, fullbright: frame & 0x8000 != 0, spark: false });
            // drift sparks
            if let Some(r) = m.racer {
                let rc = &g.kart.racers[r];
                if rc.drifting && rc.charge >= 35 && g.leveltime % 4 == 0 {
                    let a = m.angle as f64 * std::f64::consts::TAU / 4294967296.0;
                    let sx = x - a.cos() * 24.0;
                    let sy = y - a.sin() * 24.0;
                    let d = (sx - c.cx) * c.cos + (sy - c.cy) * c.sin;
                    if d >= 4.0 {
                        let sprite = if rc.charge >= 80 { 18 } else { 17 };
                        vis.push(Vis { depth: d, id: id as MobjId, sprite, frame: 0x8000, x: sx, y: sy, z: z + 4.0, fullbright: true, spark: true });
                    }
                }
            }
        }
        vis.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap());
        let body = g.players[g.displayplayer].mo;
        let body_mode = if cam.body_dist < 24.0 { 0 } else if cam.body_dist < 48.0 { 1 } else { 2 };
        let mut body_vis = None;
        for (k, v) in vis.iter().enumerate() {
            let is_body = Some(v.id) == body && !v.spark;
            if is_body {
                if body_mode == 0 {
                    continue;
                }
                body_vis = Some(k);
            }
            self.draw_sprite(c, fr, v.id, v.sprite, v.frame, v.x, v.y, v.z, v.depth, v.fullbright, v.spark, if is_body && body_mode == 1 { 1 } else { 0 });
        }
        // the player is never lost
        if let Some(k) = body_vis {
            let v = &vis[k];
            self.draw_sprite(c, fr, v.id, v.sprite, v.frame, v.x, v.y, v.z, v.depth, v.fullbright, false, 2);
        }
    }

    /// checker: 0 normal, 1 every second pixel, 2 every second pixel without depth test
    #[allow(clippy::too_many_arguments)]
    fn draw_sprite(&mut self, c: &Ctx, fr: &mut Frame, id: MobjId, sprite: usize, frame: u32, x: f64, y: f64, z: f64, depth: f64, fullbright: bool, spark: bool, checker: u8) {
        let g = c.g;
        let m = &g.mobjs[id as usize];
        let Some(sd) = c.a.sprites.get(sprite) else { return };
        let Some(fr_def) = sd.frames.get((frame & 0x7fff) as usize) else { return };
        let (lump, flip) = if fr_def.rotate && !spark {
            let ang = point_to_angle2((c.cx * 65536.0) as i32, (c.cy * 65536.0) as i32, (x * 65536.0) as i32, (y * 65536.0) as i32);
            let rot = (ang.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (fr_def.lump[rot], fr_def.flip[rot])
        } else {
            (fr_def.lump[0], fr_def.flip[0])
        };
        if lump < 0 {
            return;
        }
        let data = g.wad.lump(c.a.firstsprite + lump as usize);
        if data.len() < 8 {
            return;
        }
        let p = Patch::new(data);
        let (dx, dy) = (x - c.cx, y - c.cy);
        let side = dx * c.sin - dy * c.cos;
        let scale = FOCAL / depth;
        let w = p.width() as f64;
        let sx1 = CX + (side - p.leftoffset() as f64) * scale;
        let sx2 = sx1 + w * scale;
        if sx2 < 0.0 || sx1 >= SW as f64 {
            return;
        }
        let top = z + p.topoffset() as f64 - c.cz;
        let sy1 = CY - top * scale;
        let shadow = m.flags & mf::SHADOWED != 0 && !spark;
        let shield = m.racer.map(|r| g.kart.racers[r].shield != 0).unwrap_or(false);
        let table = if spark || fullbright {
            if c.fixed != 0 { c.fixed as usize } else { 0 }
        } else if shield {
            32
        } else {
            let sec = g.level.subsectors[m.subsector].sector;
            self.wall_table(c, self.light_q(c, sec), depth)
        };
        let table = if shield { 32 } else { table };
        let color = ((m.flags & mf::COLOR) >> 26) as u8;
        let trans_base = [0x70u8, 0x60, 0x40, 0x20][color as usize];
        let cmap = &c.a.colormaps[table * 256..table * 256 + 256];
        let shade = &c.a.colormaps[6 * 256..7 * 256];
        let dz = depth as f32;
        let xa = (sx1 - 0.5).ceil().max(0.0) as i32;
        let xb = ((sx2 - 0.5).ceil() as i32).min(SW as i32);
        for xx in xa..xb {
            let mut col = ((xx as f64 + 0.5 - sx1) / scale).floor() as i32;
            if flip {
                col = p.width() - 1 - col;
            }
            if col < 0 || col >= p.width() {
                continue;
            }
            for (start, pixels) in p.posts(col) {
                let ya = sy1 + start as f64 * scale;
                let yb = ya + pixels.len() as f64 * scale;
                let y1 = ((ya - 0.5).ceil() as i32).max(0);
                let y2 = ((yb - 0.5).ceil() as i32).min(VIEW_H as i32);
                for yy in y1..y2 {
                    if checker != 0 && (xx + yy) & 1 != 0 {
                        continue;
                    }
                    let i = yy as usize * SW + xx as usize;
                    if checker != 2 && dz >= self.depth[i] {
                        continue;
                    }
                    let k = (((yy as f64 + 0.5 - ya) / scale).floor() as usize).min(pixels.len() - 1);
                    if shadow {
                        fr.px[i] = shade[fr.px[i] as usize];
                    } else {
                        let mut px = pixels[k];
                        if color != 0 && (0x70..0x80).contains(&px) {
                            px = trans_base + (px - 0x70);
                        }
                        fr.px[i] = cmap[px as usize];
                    }
                }
            }
        }
    }
}

fn q_of(r: &ViewRenderer, c: &Ctx, s: usize) -> i32 {
    r.light_q(c, s)
}

/// Kart §7: the picture a racer shows (for the eye only).
pub fn racer_picture(g: &Game, id: MobjId) -> Option<(usize, u32)> {
    let m = &g.mobjs[id as usize];
    let r = m.racer?;
    let rc = g.kart.racers.get(r)?;
    let info = &g.mobjinfo[m.type_];
    let st = |s: usize| {
        let s = &g.states[s];
        (s.sprite as usize, s.frame as u32)
    };
    if g.leveltime - rc.fired_at < 8 && rc.fired_at > 0 {
        let s = if info.missilestate != 0 { info.missilestate } else { info.meleestate };
        if s != 0 {
            return Some(st(s));
        }
    }
    if rc.spin != 0 && info.painstate != 0 {
        return Some(st(info.painstate));
    }
    let fwd = g.racer_f(id);
    if fwd.wrapping_abs() < FRACUNIT || info.seestate == 0 {
        return Some(st(info.spawnstate));
    }
    let mut loop_states = vec![info.seestate];
    let mut s = g.states[info.seestate].next as usize;
    while s != info.seestate && s != 0 && loop_states.len() < 16 {
        loop_states.push(s);
        s = g.states[s].next as usize;
    }
    let k = ((g.leveltime / 2) as usize) % loop_states.len();
    Some(st(loop_states[k]))
}
