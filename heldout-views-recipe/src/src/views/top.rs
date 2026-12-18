//! Views 2 (isometric) and 3 (from above), VARIANT §4 to §6.
use super::*;
use crate::data::*;

const W: usize = 640;
const H: usize = 336;

/// Convex floor polygon of every subsector, from the tree of splits and the wall pieces.
pub fn subsector_polys(g: &Game) -> Vec<Vec<(f64, f64)>> {
    let mut out = vec![Vec::new(); g.subsectors.len()];
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for v in &g.vertexes {
        x0 = x0.min(fx(v.x));
        y0 = y0.min(fx(v.y));
        x1 = x1.max(fx(v.x));
        y1 = y1.max(fx(v.y));
    }
    if g.vertexes.is_empty() {
        return out;
    }
    let start = vec![(x0 - 64.0, y0 - 64.0), (x1 + 64.0, y0 - 64.0), (x1 + 64.0, y1 + 64.0), (x0 - 64.0, y1 + 64.0)];
    fn clip(poly: &[(f64, f64)], x: f64, y: f64, dx: f64, dy: f64, front: bool) -> Vec<(f64, f64)> {
        let f = |p: &(f64, f64)| {
            let v = dy * (p.0 - x) - dx * (p.1 - y);
            if front {
                v
            } else {
                -v
            }
        };
        let mut r = vec![];
        for i in 0..poly.len() {
            let a = poly[i];
            let b = poly[(i + 1) % poly.len()];
            let (fa, fb) = (f(&a), f(&b));
            if fa >= 0.0 {
                r.push(a);
            }
            if (fa >= 0.0) != (fb >= 0.0) {
                let t = fa / (fa - fb);
                r.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
        }
        r
    }
    fn rec(g: &Game, n: u16, poly: Vec<(f64, f64)>, out: &mut Vec<Vec<(f64, f64)>>) {
        if n & NF_SUBSECTOR != 0 || g.nodes.is_empty() {
            let ss = if g.nodes.is_empty() { 0 } else { (n & !NF_SUBSECTOR) as usize };
            let mut p = poly;
            let s = &g.subsectors[ss];
            for sg in s.firstline..s.firstline + s.numlines {
                let seg = &g.segs[sg];
                let a = g.vertexes[seg.v1];
                let b = g.vertexes[seg.v2];
                let (ax, ay) = (fx(a.x), fx(a.y));
                let (dx, dy) = (fx(b.x) - ax, fx(b.y) - ay);
                let l = (dx * dx + dy * dy).sqrt().max(1e-9);
                // a little slack so that neighbors meet
                let q = clip(&p, ax - dy / l * 0.5, ay + dx / l * 0.5, dx, dy, true);
                if q.len() >= 3 {
                    p = q;
                }
            }
            out[ss] = p;
            return;
        }
        let nd = &g.nodes[n as usize];
        let (x, y, dx, dy) = (fx(nd.x), fx(nd.y), fx(nd.dx), fx(nd.dy));
        let f = clip(&poly, x, y, dx, dy, true);
        let b = clip(&poly, x, y, dx, dy, false);
        if f.len() >= 3 {
            rec(g, nd.children[0], f, out);
        }
        if b.len() >= 3 {
            rec(g, nd.children[1], b, out);
        }
    }
    let root = if g.nodes.is_empty() { NF_SUBSECTOR } else { (g.nodes.len() - 1) as u16 };
    rec(g, root, start, &mut out);
    out
}

#[derive(Clone, Copy)]
struct Proj {
    view: i32,
    k: f64,
    cx: f64,
    cy: f64,
    cz: f64,
}

impl Proj {
    fn to_screen(&self, x: f64, y: f64, z: f64) -> (f64, f64) {
        let (e, n, h) = (x - self.cx, y - self.cy, z - self.cz);
        if self.view == 2 {
            (320.0 + (e - n) * 0.625 * self.k, 168.0 - (e + n) * 0.3125 * self.k - h * 0.75 * self.k)
        } else {
            (320.0 + e * 0.75 * self.k, 168.0 - n * 0.75 * self.k)
        }
    }
    fn to_map(&self, c: f64, r: f64, z: f64) -> (f64, f64) {
        if self.view == 2 {
            let u = (c - 320.0) / (0.625 * self.k);
            let s = (168.0 - r - (z - self.cz) * 0.75 * self.k) / (0.3125 * self.k);
            (self.cx + (s + u) / 2.0, self.cy + (s - u) / 2.0)
        } else {
            (self.cx + (c - 320.0) / (0.75 * self.k), self.cy + (168.0 - r) / (0.75 * self.k))
        }
    }
    fn depth(&self, x: f64, y: f64, z: f64) -> f64 {
        if self.view == 2 {
            (x - self.cx) + (y - self.cy) - z * 1e-5
        } else {
            y - self.cy
        }
    }
}

/// The steps 0..=n of a line from (sx, sy) to (ex, ey) that can fall on the picture (with a margin).
fn clip_steps(sx: f64, sy: f64, ex: f64, ey: f64, n: i32) -> Option<(i32, i32)> {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    let m = 4.0;
    for (p, q) in [(-(ex - sx), sx + m), (ex - sx, W as f64 + m - sx), (-(ey - sy), sy + m), (ey - sy, H as f64 + m - sy)] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
        }
    }
    if t0 > t1 {
        return None;
    }
    Some((((t0 * n as f64).floor() as i32).max(0), ((t1 * n as f64).ceil() as i32).min(n)))
}

#[derive(Default)]
pub struct Top {
    vis_c: Vec<u8>,
    vis_z: Vec<f64>,
    kn_c: Vec<u8>,
    kn_z: Vec<f64>,
}

struct Ctx<'a> {
    g: &'a Game,
    p: Proj,
    fixed: i32,
    extra: i32,
}

impl Ctx<'_> {
    fn light(&self, lightlevel: i32) -> usize {
        if self.fixed != 0 {
            return self.fixed as usize;
        }
        let q = ((lightlevel >> 4) + self.extra).clamp(0, 15);
        (31 - 2 * q) as usize
    }
    fn dark(&self, cm: usize) -> usize {
        if self.fixed != 0 {
            31
        } else {
            (cm + 12).min(31)
        }
    }
    fn cmap(&self, cm: usize, c: u8) -> u8 {
        self.g.res.colormaps[cm * 256 + c as usize]
    }
}

impl Top {
    fn clear(&mut self) {
        if self.vis_c.len() != W * H {
            self.vis_c = vec![0; W * H];
            self.vis_z = vec![0.0; W * H];
            self.kn_c = vec![0; W * H];
            self.kn_z = vec![0.0; W * H];
        }
        self.vis_z.iter_mut().for_each(|z| *z = f64::INFINITY);
        self.kn_z.iter_mut().for_each(|z| *z = f64::INFINITY);
    }

    /// put a pixel of the level: visible or only known
    #[inline]
    fn put(&mut self, i: usize, z: f64, c: u8, visible: bool) {
        if visible {
            if z < self.vis_z[i] {
                self.vis_z[i] = z;
                self.vis_c[i] = c;
            }
        } else if z < self.kn_z[i] {
            self.kn_z[i] = z;
            self.kn_c[i] = c;
        }
    }

    pub fn render(&mut self, g: &mut Game, out: &mut [u8]) {
        let pn = g.displayplayer;
        let mo = match g.players[pn].mo {
            Some(m) => m,
            None => return,
        };
        let view = g.views.view;
        let k = [0.5, 1.0, 1.5][g.views.zoom.min(2)];
        let m = &g.mobjs[mo as usize];
        let p = Proj { view, k, cx: fx(m.x), cy: fx(m.y), cz: g.views.center_z };
        let pl = &g.players[pn];
        let allmap = pl.powers[PW_ALLMAP] != 0;
        let ctx = Ctx { g, p, fixed: pl.fixedcolormap, extra: pl.extralight };
        self.clear();
        let vis = &g.views.vis;
        let known = &g.views.known[pn];
        let knows = |x: f64, y: f64, s: usize| allmap || known.is_known(x, y, s);
        // floors
        for (ss, poly) in g.views.polys.iter().enumerate() {
            if poly.len() < 3 {
                continue;
            }
            let sec = &g.sectors[g.subsectors[ss].sector];
            let sidx = g.subsectors[ss].sector;
            let fz = fx(sec.floorheight);
            let pts: Vec<(f64, f64)> = poly.iter().map(|&(x, y)| p.to_screen(x, y, fz)).collect();
            let sky = sec.floorpic == g.res.skyflatnum;
            let flat = g.res.flat_data(g.flattranslation[sec.floorpic as usize]);
            let cm = ctx.light(sec.lightlevel);
            let (ymin, ymax) = pts.iter().fold((f64::MAX, f64::MIN), |a, q| (a.0.min(q.1), a.1.max(q.1)));
            let y0 = (ymin - 0.5).ceil().max(0.0) as i32;
            let y1 = (ymax - 0.5).floor().min(H as f64 - 1.0) as i32;
            for y in y0..=y1 {
                let yc = y as f64 + 0.5;
                let (mut xl, mut xr) = (f64::MAX, f64::MIN);
                for i in 0..pts.len() {
                    let a = pts[i];
                    let b = pts[(i + 1) % pts.len()];
                    if (a.1 <= yc && b.1 > yc) || (b.1 <= yc && a.1 > yc) {
                        let x = a.0 + (yc - a.1) / (b.1 - a.1) * (b.0 - a.0);
                        xl = xl.min(x);
                        xr = xr.max(x);
                    }
                }
                if xl > xr {
                    continue;
                }
                let x0 = (xl - 0.5).ceil().max(0.0) as i32;
                let x1 = (xr - 0.5).floor().min(W as f64 - 1.0) as i32;
                for x in x0..=x1 {
                    let (mx, my) = p.to_map(x as f64 + 0.5, yc, fz);
                    let v = vis.visible(mx, my);
                    if !v && !knows(mx, my, sidx) {
                        continue;
                    }
                    let c = if sky {
                        0
                    } else {
                        let spot = (((-my).floor() as i64 & 63) * 64 + (mx.floor() as i64 & 63)) as usize;
                        flat.get(spot).copied().unwrap_or(0)
                    };
                    let cmv = if v { cm } else { ctx.dark(cm) };
                    let col = if sky { 0 } else { ctx.cmap(cmv, c) };
                    self.put(y as usize * W + x as usize, p.depth(mx, my, fz), col, v);
                }
            }
        }
        // dark spots (view 3)
        if view == 3 {
            self.dark_spots(&ctx);
        }
        if view == 2 {
            self.walls(&ctx, &knows);
        } else {
            self.lines(&ctx, &knows);
        }
        // aiming line
        if g.players[pn].health > 0 {
            let m = &g.mobjs[mo as usize];
            let a = fx(sin_a(m.angle)).atan2(fx(cos_a(m.angle)));
            let (ox, oy) = (fx(m.x), fx(m.y));
            let mut len = 1024.0f64;
            for l in &g.lines {
                if !g.blocks_sight(l) {
                    continue;
                }
                let v1 = g.vertexes[l.v1];
                let v2 = g.vertexes[l.v2];
                let (ax, ay, lx, ly) = (fx(v1.x) - ox, fx(v1.y) - oy, fx(v2.x) - fx(v1.x), fx(v2.y) - fx(v1.y));
                let (dx, dy) = (a.cos(), a.sin());
                let den = dx * ly - dy * lx;
                if den.abs() < 1e-9 {
                    continue;
                }
                let t = (ax * ly - ay * lx) / den;
                let u = (ax * dy - ay * dx) / den;
                if (0.0..=1.0).contains(&u) && t > 0.0 && t < len {
                    len = t;
                }
            }
            let fz = fx(m.floorz);
            let (sx, sy) = p.to_screen(ox, oy, fz);
            let (ex, ey) = p.to_screen(ox + a.cos() * len, oy + a.sin() * len, fz);
            let n = ((ex - sx).abs().max((ey - sy).abs())) as i32;
            let red = 189u8;
            for i in (0..n).step_by(8) {
                let t = i as f64 / n.max(1) as f64;
                let (x, y) = (sx + (ex - sx) * t, sy + (ey - sy) * t);
                if x >= 0.0 && y >= 0.0 && (x as usize) < W && (y as usize) < H {
                    let idx = y as usize * W + x as usize;
                    let (mx, my) = (ox + a.cos() * len * t, oy + a.sin() * len * t);
                    self.put(idx, p.depth(mx, my, fz) - 0.5, red, true);
                }
            }
        }
        // objects
        self.objects(&ctx, mo);
        // compose
        for i in 0..W * H {
            out[i] = if self.vis_z[i] < f64::INFINITY {
                self.vis_c[i]
            } else if self.kn_z[i] < f64::INFINITY {
                self.kn_c[i]
            } else {
                0
            };
        }
        // mouse pointer
        let c = &g.views.ctl;
        if c.mouse_aim {
            let white = super::third::brightest(g);
            let (px, py) = (c.px as i32, c.py as i32);
            for d in -4..=4 {
                for (x, y) in [(px + d, py), (px, py + d)] {
                    if (0..640).contains(&x) && (0..336).contains(&y) {
                        out[y as usize * W + x as usize] = white;
                    }
                }
            }
        }
    }

    fn dark_spots(&mut self, ctx: &Ctx) {
        let g = ctx.g;
        let p = ctx.p;
        for s in 0..g.sectors.len() {
            let mut t = g.sectors[s].thinglist;
            while t != NIL {
                let m = &g.mobjs[t as usize];
                t = m.snext;
                if m.z <= m.floorz || !g.views.vis.visible(fx(m.x), fx(m.y)) {
                    continue;
                }
                let (cx, cy) = p.to_screen(fx(m.x), fx(m.y), 0.0);
                let rw = fx(m.radius) * 0.75 * p.k;
                let rh = rw / 2.0;
                for y in (cy - rh) as i32..=(cy + rh) as i32 {
                    for x in (cx - rw) as i32..=(cx + rw) as i32 {
                        if x < 0 || y < 0 || x >= W as i32 || y >= H as i32 {
                            continue;
                        }
                        let (dx, dy) = ((x as f64 - cx) / rw.max(1.0), (y as f64 - cy) / rh.max(1.0));
                        if dx * dx + dy * dy <= 1.0 {
                            let i = y as usize * W + x as usize;
                            if self.vis_z[i] < f64::INFINITY {
                                self.vis_c[i] = g.res.colormaps[10 * 256 + self.vis_c[i] as usize];
                            }
                        }
                    }
                }
            }
        }
    }

    fn lines(&mut self, ctx: &Ctx, knows: &dyn Fn(f64, f64, usize) -> bool) {
        let g = ctx.g;
        let p = ctx.p;
        for l in &g.lines {
            let v1 = g.vertexes[l.v1];
            let v2 = g.vertexes[l.v2];
            let f = &g.sectors[l.frontsector];
            let (col, width) = match l.backsector {
                _ if l.flags & ML_SECRET != 0 => (88u8, 3),
                None => (88, 3),
                Some(b) => {
                    let bs = &g.sectors[b];
                    let open = f.ceilingheight.min(bs.ceilingheight) - f.floorheight.max(bs.floorheight);
                    let dz = (f.floorheight - bs.floorheight).wrapping_abs();
                    if open <= 0 {
                        let c = match l.special {
                            26 | 32 | 99 | 133 | 134 => 200,
                            27 | 34 | 136 | 137 => 231,
                            28 | 33 | 135 => 176,
                            _ => 69,
                        };
                        (c, 3)
                    } else if dz > 24 * FRACUNIT {
                        (96, 2)
                    } else if dz > 0 {
                        (104, 1)
                    } else {
                        continue;
                    }
                }
            };
            let mut cm = ctx.light(f.lightlevel);
            if let Some(b) = l.backsector {
                cm = cm.min(ctx.light(g.sectors[b].lightlevel));
            }
            let (ax, ay, bx, by) = (fx(v1.x), fx(v1.y), fx(v2.x), fx(v2.y));
            let (sx, sy) = p.to_screen(ax, ay, 0.0);
            let (ex, ey) = p.to_screen(bx, by, 0.0);
            let n = ((ex - sx).abs().max((ey - sy).abs())).ceil() as i32 + 1;
            let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt().max(1e-9);
            let (nx, ny) = ((by - ay) / len, -(bx - ax) / len);
            let (i0, i1) = match clip_steps(sx, sy, ex, ey, n) {
                Some(r) => r,
                None => continue,
            };
            for i in i0..=i1 {
                let t = i as f64 / n as f64;
                let (mx, my) = (ax + (bx - ax) * t, ay + (by - ay) * t);
                let vf = g.views.vis.visible(mx + nx, my + ny);
                let vb = l.backsector.is_some() && g.views.vis.visible(mx - nx, my - ny);
                let v = vf || vb;
                if !v && !knows(mx + nx, my + ny, l.frontsector) && !l.backsector.map(|b| knows(mx - nx, my - ny, b)).unwrap_or(false) {
                    continue;
                }
                let c = ctx.cmap(if v { cm } else { ctx.dark(cm) }, col);
                let (x, y) = (sx + (ex - sx) * t, sy + (ey - sy) * t);
                let horiz = (ex - sx).abs() >= (ey - sy).abs();
                for w in 0..width {
                    let o = w - width / 2;
                    let (xx, yy) = if horiz { (x as i32, y as i32 + o) } else { (x as i32 + o, y as i32) };
                    if xx >= 0 && yy >= 0 && (xx as usize) < W && (yy as usize) < H {
                        self.put(yy as usize * W + xx as usize, -1e9, c, v);
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn wall_piece(
        &mut self,
        ctx: &Ctx,
        knows: &dyn Fn(f64, f64, usize) -> bool,
        a: (f64, f64),
        b: (f64, f64),
        z0: f64,
        z1: f64,
        tex: i32,
        u0: f64,
        top: f64,
        sector: usize,
        masked: bool,
    ) {
        if tex <= 0 || z1 <= z0 {
            return;
        }
        let g = ctx.g;
        let p = ctx.p;
        let t = &g.res.textures[tex as usize];
        let th = t.height.max(1) as f64;
        let cm = ctx.light(g.sectors[sector].lightlevel);
        let (c1, _) = p.to_screen(a.0, a.1, 0.0);
        let (c2, _) = p.to_screen(b.0, b.1, 0.0);
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let (nx, ny) = ((b.1 - a.1) / len.max(1e-9), -(b.0 - a.0) / len.max(1e-9));
        let (lo, hi) = if c1 < c2 { (c1, c2) } else { (c2, c1) };
        let x0 = (lo - 0.5).ceil().max(0.0) as i32;
        let x1 = (hi - 0.5).floor().min(W as f64 - 1.0) as i32;
        let mut postmask = [0i16; 256];
        for x in x0..=x1 {
            let tt = if (c2 - c1).abs() < 1e-9 { 0.0 } else { ((x as f64 + 0.5 - c1) / (c2 - c1)).clamp(0.0, 1.0) };
            let (mx, my) = (a.0 + (b.0 - a.0) * tt, a.1 + (b.1 - a.1) * tt);
            let v = g.views.vis.visible(mx + nx, my + ny);
            if !v && !knows(mx + nx, my + ny, sector) {
                continue;
            }
            let cmv = if v { cm } else { ctx.dark(cm) };
            let tc = (u0 + tt * len).floor() as i32;
            let c = (tc & t.widthmask) as usize;
            let (buf, off) = &t.cols[c];
            if masked {
                postmask.iter_mut().for_each(|m| *m = -1);
                if !t.composite[c] && *off >= 3 {
                    let mut pos = *off - 3;
                    while pos + 1 < buf.len() && buf[pos] != 0xff {
                        let td = buf[pos] as usize;
                        let n = buf[pos + 1] as usize;
                        for i in 0..n {
                            if td + i < 256 && pos + 3 + i < buf.len() {
                                postmask[td + i] = buf[pos + 3 + i] as i16;
                            }
                        }
                        pos += n + 4;
                    }
                } else {
                    for i in 0..256 {
                        postmask[i] = *buf.get(off + i).unwrap_or(&0) as i16;
                    }
                }
            }
            let (_, rbot) = p.to_screen(mx, my, z0);
            let (_, rtop) = p.to_screen(mx, my, z1);
            let y0 = (rtop - 0.5).ceil().max(0.0) as i32;
            let y1 = (rbot - 0.5).floor().min(H as f64 - 1.0) as i32;
            for y in y0..=y1 {
                let z = z0 + (rbot - (y as f64 + 0.5)) / (0.75 * p.k);
                let row = (top - z).floor();
                let px = if masked {
                    if row < 0.0 || row >= th {
                        continue;
                    }
                    let v = postmask[row as usize & 255];
                    if v < 0 {
                        continue;
                    }
                    v as u8
                } else {
                    let r = (row as i64).rem_euclid(th as i64) as usize;
                    *buf.get(off + r).unwrap_or(&0)
                };
                self.put(y as usize * W + x as usize, p.depth(mx, my, z), ctx.cmap(cmv, px), v);
            }
        }
    }

    fn walls(&mut self, ctx: &Ctx, knows: &dyn Fn(f64, f64, usize) -> bool) {
        let g = ctx.g;
        let sky = g.res.skyflatnum;
        for l in &g.lines {
            let v1 = g.vertexes[l.v1];
            let v2 = g.vertexes[l.v2];
            for side in 0..2 {
                let sn = l.sidenum[side];
                if sn < 0 {
                    continue;
                }
                let sd = &g.sides[sn as usize];
                let (a, b) = if side == 0 { ((fx(v1.x), fx(v1.y)), (fx(v2.x), fx(v2.y))) } else { ((fx(v2.x), fx(v2.y)), (fx(v1.x), fx(v1.y))) };
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let faces = dx - dy > 0.0;
                let front = sd.sector;
                let back = if side == 0 { l.backsector } else { Some(l.frontsector) };
                let back = if l.backsector.is_none() { None } else { back };
                let fs = &g.sectors[front];
                let ff = fx(fs.floorheight);
                let fc = fx(fs.ceilingheight);
                let u0 = fx(sd.textureoffset);
                let ro = fx(sd.rowoffset);
                let tt = |t: i32| g.texturetranslation[t as usize];
                let th = |t: i32| if t > 0 { g.res.textures[t as usize].height as f64 } else { 0.0 };
                let fence = back.is_some() && l.flags & ML_BLOCKING != 0 && sd.midtexture != 0;
                let closed = back.map(|bb| {
                    let bs = &g.sectors[bb];
                    fs.ceilingheight.min(bs.ceilingheight) <= fs.floorheight.max(bs.floorheight)
                });
                if !faces {
                    if back.is_none() || closed == Some(true) || fence {
                        // foot line
                        let (sx, sy) = ctx.p.to_screen(a.0, a.1, ff);
                        let (ex, ey) = ctx.p.to_screen(b.0, b.1, ff);
                        let n = ((ex - sx).abs().max((ey - sy).abs())).ceil() as i32 + 1;
                        let len = (dx * dx + dy * dy).sqrt().max(1e-9);
                        let (nx, ny) = (dy / len, -dx / len);
                        let cm = ctx.light(fs.lightlevel);
                        let (i0, i1) = match clip_steps(sx, sy, ex, ey, n) {
                            Some(r) => r,
                            None => continue,
                        };
                        for i in i0..=i1 {
                            let t = i as f64 / n as f64;
                            let (mx, my) = (a.0 + dx * t, a.1 + dy * t);
                            let v = g.views.vis.visible(mx + nx, my + ny);
                            if !v && !knows(mx + nx, my + ny, front) {
                                continue;
                            }
                            let c = ctx.cmap(if v { cm } else { ctx.dark(cm) }, 100);
                            let (x, y) = (sx + (ex - sx) * t, sy + (ey - sy) * t);
                            for o in 0..2 {
                                let (xx, yy) = (x as i32, y as i32 + o);
                                if xx >= 0 && yy >= 0 && (xx as usize) < W && (yy as usize) < H {
                                    self.put(yy as usize * W + xx as usize, ctx.p.depth(mx, my, ff) - 0.25, c, v);
                                }
                            }
                        }
                    }
                    continue;
                }
                match back {
                    None => {
                        let t = tt(sd.midtexture);
                        let top = if l.flags & ML_DONTPEGBOTTOM != 0 { ff + th(sd.midtexture) } else { fc } + ro;
                        self.wall_piece(ctx, knows, a, b, ff, fc.min(ff + 96.0), t, u0, top, front, false);
                    }
                    Some(bb) => {
                        let bs = &g.sectors[bb];
                        let bf = fx(bs.floorheight);
                        let bc = fx(bs.ceilingheight);
                        let opening = fc.min(bc) - ff.max(bf);
                        let both_sky = fs.ceilingpic == sky && bs.ceilingpic == sky;
                        let upper_top = if l.flags & ML_DONTPEGTOP != 0 { fc } else { bc + th(sd.toptexture) } + ro;
                        let lower_top = if l.flags & ML_DONTPEGBOTTOM != 0 { fc } else { bf } + ro;
                        let cap = fc.min(ff + 96.0);
                        if opening <= 0.0 {
                            let mid = bf.max(ff).min(cap);
                            self.wall_piece(ctx, knows, a, b, ff, mid, tt(sd.bottomtexture), u0, lower_top, front, false);
                            if !both_sky {
                                self.wall_piece(ctx, knows, a, b, mid, cap, tt(sd.toptexture), u0, upper_top, front, false);
                            }
                        } else {
                            if opening < 56.0 && !both_sky {
                                self.wall_piece(ctx, knows, a, b, fc.min(bc), cap, tt(sd.toptexture), u0, upper_top, front, false);
                            }
                            if bf > ff {
                                self.wall_piece(ctx, knows, a, b, ff, bf, tt(sd.bottomtexture), u0, lower_top, front, false);
                            }
                        }
                        if fence {
                            let t = tt(sd.midtexture);
                            let hf = ff.max(bf);
                            let top = if l.flags & ML_DONTPEGBOTTOM != 0 { hf + th(t) } else { fc.min(bc) } + ro;
                            self.wall_piece(ctx, knows, a, b, hf, hf + 64.0, t, u0, top, front, true);
                        }
                    }
                }
            }
        }
    }

    fn objects(&mut self, ctx: &Ctx, body: MobjId) {
        let g = ctx.g;
        let p = ctx.p;
        let mut list: Vec<MobjId> = vec![];
        for s in 0..g.sectors.len() {
            let mut t = g.sectors[s].thinglist;
            while t != NIL {
                list.push(t);
                t = g.mobjs[t as usize].snext;
            }
        }
        if p.view == 3 {
            list.sort_by(|a, b| g.mobjs[*b as usize].y.cmp(&g.mobjs[*a as usize].y));
        }
        let mut body_item = None;
        for id in list {
            let m = &g.mobjs[id as usize];
            if !g.views.vis.visible(fx(m.x), fx(m.y)) {
                continue;
            }
            if id == body {
                body_item = Some(id);
                if p.view == 2 {
                    continue;
                }
            }
            self.sprite(ctx, id, if p.view == 2 && m.flags & MF_SHOOTABLE != 0 && m.health > 0 { 1 } else { 0 });
        }
        if let Some(b) = body_item {
            self.sprite(ctx, b, if p.view == 2 { 1 } else { 2 });
        }
    }

    /// chess: 0 none, 1 where hidden, 2 always (over everything)
    fn sprite(&mut self, ctx: &Ctx, id: MobjId, chess: u8) {
        let g = ctx.g;
        let p = ctx.p;
        let m = &g.mobjs[id as usize];
        let ang: Angle = if p.view == 2 { ANG45 } else { ANG90 };
        let sd = match g.res.sprites.get(m.sprite as usize) {
            Some(s) => s,
            None => return,
        };
        let fr = match sd.frames.get((m.frame & 0x7fff) as usize) {
            Some(f) => f,
            None => return,
        };
        let rot = (ang.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
        let (lump, flip) = if fr.rotate { (fr.lump[rot], fr.flip[rot]) } else { (fr.lump[0], fr.flip[0]) };
        if lump < 0 {
            return;
        }
        let patch = g.res.sprite_patch(lump);
        let d = &patch.data;
        let (pw, ph) = (patch.width(), patch.height());
        let (lo, to) = (patch.leftoffset(), patch.topoffset());
        let (x, y, z) = (fx(m.x), fx(m.y), fx(m.z));
        let (sx, mut sy) = p.to_screen(x, y, z);
        if p.view == 3 {
            sy -= (z - fx(m.floorz)) * 0.75 * p.k / 2.0;
        }
        let s = 0.75 * p.k;
        let depth = p.depth(x, y, z) - 0.1;
        let sec = &g.sectors[g.subsectors[m.subsector].sector];
        let shadow = m.flags & MF_SHADOWED != 0;
        let cm = if ctx.fixed != 0 {
            ctx.fixed as usize
        } else if m.frame & 0x8000 != 0 {
            0
        } else {
            ctx.light(sec.lightlevel)
        };
        let trans = ((m.flags & crate::render::MF_TRANSLATION) >> 26) as usize;
        let x0 = (sx - lo as f64 * s).floor() as i32;
        let x1 = (sx + (pw - lo) as f64 * s).ceil() as i32;
        let y0 = (sy - to as f64 * s).floor() as i32;
        let y1 = (sy + (ph - to) as f64 * s).ceil() as i32;
        for xx in x0.max(0)..x1.min(W as i32) {
            let mut col = (((xx as f64 + 0.5 - sx) / s) + lo as f64).floor() as i32;
            if col < 0 || col >= pw {
                continue;
            }
            if flip {
                col = pw - 1 - col;
            }
            let mut colpix = [-1i16; 256];
            let mut pos = patch.colofs(col);
            while pos + 1 < d.len() && d[pos] != 0xff {
                let td = d[pos] as usize;
                let n = d[pos + 1] as usize;
                for i in 0..n {
                    if td + i < 256 {
                        colpix[td + i] = *d.get(pos + 3 + i).unwrap_or(&0) as i16;
                    }
                }
                pos += n + 4;
            }
            for yy in y0.max(0)..y1.min(H as i32) {
                let row = (((yy as f64 + 0.5 - sy) / s) + to as f64).floor() as i32;
                if !(0..256).contains(&row) || colpix[row as usize] < 0 {
                    continue;
                }
                let i = yy as usize * W + xx as usize;
                let hidden = p.view == 2 && depth > self.vis_z[i];
                let chessok = (xx + yy) & 1 == 0;
                let drawit = match chess {
                    2 => !hidden || chessok,
                    1 => !hidden || chessok,
                    _ => !hidden,
                };
                if !drawit {
                    continue;
                }
                if shadow {
                    if self.vis_z[i] < f64::INFINITY && !hidden {
                        self.vis_c[i] = g.res.colormaps[6 * 256 + self.vis_c[i] as usize];
                    }
                    continue;
                }
                let mut c = colpix[row as usize] as u8;
                if trans > 0 && (0x70..=0x7f).contains(&c) {
                    c = [0x60, 0x40, 0x20][trans - 1] + (c & 15);
                }
                self.vis_c[i] = ctx.cmap(cm, c);
                if !hidden {
                    self.vis_z[i] = depth;
                }
            }
        }
    }
}
