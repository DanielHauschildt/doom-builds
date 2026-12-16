//! Chapter 17 §17.4 to §17.6: isometric and from above.
use super::*;

/// From the map to the screen. `s` is the size chosen with the zoom keys.
struct Proj { iso: bool, s: f64, x: f64, y: f64, h: f64 }
impl Proj {
    #[inline]
    fn to(&self, x: f64, y: f64, h: f64) -> (f64, f64) {
        let (e, n) = (x - self.x, y - self.y);
        if self.iso { (320.0 + (e - n) * 0.625 * self.s, MID - ((e + n) * 0.3125 + (h - self.h) * 0.75) * self.s) } else { (320.0 + e * 0.75 * self.s, MID - n * 0.75 * self.s) }
    }
    /// The point of the map at height `h` that a point of the screen shows.
    #[inline]
    fn from(&self, sx: f64, sy: f64, h: f64) -> (f64, f64) {
        let (a, b) = ((sx - 320.0) / self.s, (MID - sy) / self.s);
        if self.iso {
            let (d, s) = (a * 1.6, (b - (h - self.h) * 0.75) * 3.2);
            (self.x + (s + d) / 2.0, self.y + (s - d) / 2.0)
        } else {
            (self.x + a / 0.75, self.y + b / 0.75)
        }
    }
    /// Larger is nearer to the camera.
    #[inline]
    fn near(&self, x: f64, y: f64) -> f64 { if self.iso { self.x - x + self.y - y } else { self.y - y } }
}
/// 2: visible, 1: known, 0: neither.
struct Seeing<'a> { geo: &'a Geo, sight: &'a Sight, known: &'a Known, all: bool, last: (i32, i64, i64, bool) }
impl Seeing<'_> {
    #[inline]
    fn at(&mut self, sector: i32, x: f64, y: f64) -> i32 {
        if self.sight.visible(self.geo, x, y) {
            return 2;
        }
        if self.all {
            return 1;
        }
        let (cx, cy) = (((x - self.geo.min.0) / 16.0).floor() as i64, ((y - self.geo.min.1) / 16.0).floor() as i64);
        if (self.last.0, self.last.1, self.last.2) != (sector, cx, cy) {
            self.last = (sector, cx, cy, self.known.square(self.geo, sector, cx, cy));
        }
        self.last.3 as i32
    }
}
fn closed(g: &Game, li: usize) -> bool { blocks_sight(g, li) }
fn fence(g: &Game, li: usize, s: usize) -> bool { let l = &g.lines[li]; l.back >= 0 && l.flags & ML_BLOCKING != 0 && g.sides[l.side[s] as usize].mid != 0 }

impl Views {
    pub(super) fn flat_view(&mut self, p: &mut Pict, iso: bool) -> Aim {
        let g = p.g;
        let geo = p.geo;
        p.z.fill(f32::NEG_INFINITY);
        let me = g.players[g.viewplayer].mo;
        let body = &g.obj[me];
        let pr = Proj { iso, s: [0.5, 1.0, 1.5][g.zoom.clamp(0, 2) as usize], x: fl(body.x), y: fl(body.y), h: self.height };
        let mut sight = std::mem::replace(&mut self.sight, Sight::new());
        sight.look(g, geo, pr.x, pr.y);
        let known = std::mem::take(&mut self.known[g.viewplayer]);
        let mut see = Seeing { geo, sight: &sight, known: &known, all: g.players[g.viewplayer].powers[PW_MAP] != 0, last: (-1, 0, 0, false) };
        let fixed = p.fixed;
        let extra = p.extra;
        let table = |light: i16| if fixed != 0 { fixed } else { 31 - 2 * ((light as i32 >> 4) + extra).clamp(0, 15) };
        let dim = |t: i32, seen: i32| if seen == 2 { t } else if fixed != 0 { 31 } else { (t + 12).min(31) } as usize;

        // floors, sector by sector, row by row
        let mut rows: Vec<Vec<(f32, bool)>> = vec![Vec::new(); H];
        for (si, s) in g.sectors.iter().enumerate() {
            let h = fl(s.floor);
            let b = &geo.boxes[si];
            let (mut x1, mut y1, mut x2, mut y2) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for (x, y) in [(b[0], b[1]), (b[0], b[3]), (b[2], b[1]), (b[2], b[3])] {
                let q = pr.to(x, y, h);
                (x1, y1, x2, y2) = (x1.min(q.0), y1.min(q.1), x2.max(q.0), y2.max(q.1));
            }
            if x1 >= W as f64 || x2 <= 0.0 || y1 >= H as f64 || y2 <= 0.0 || b[0] > b[2] {
                continue;
            }
            for &(li, right) in &geo.border[si] {
                let l = &geo.lines[li as usize];
                let (a, b) = (pr.to(l.x, l.y, h), pr.to(l.x + l.dx, l.y + l.dy, h));
                let up = b.1 < a.1;
                let (r1, r2) = (row(a.1.min(b.1)).max(0), row(a.1.max(b.1)).min(H as i32));
                let k = (b.0 - a.0) / (b.1 - a.1);
                for r in r1..r2 {
                    rows[r as usize].push(((a.0 + (r as f64 + 0.5 - a.1) * k) as f32, up == right));
                }
            }
            let black = s.floorpic == g.res.sky_flat;
            let fl = flat(&g.wad, &g.res, g.flattrans.get(s.floorpic as usize).copied().unwrap_or(s.floorpic));
            let tb = table(s.light);
            let maps: [&[u8]; 2] = [&p.maps[dim(tb, 1) * 256..][..256], &p.maps[dim(tb, 2) * 256..][..256]];
            for (y, r) in rows.iter_mut().enumerate() {
                r.sort_by(|a, b| a.0.total_cmp(&b.0));
                for k in 1..r.len() {
                    if !r[k - 1].1 || r[k].1 {
                        continue;
                    }
                    let (a, b) = (row(r[k - 1].0 as f64).max(0), row(r[k].0 as f64).min(W as i32));
                    if a >= b {
                        continue;
                    }
                    let q = pr.from(a as f64 + 0.5, y as f64 + 0.5, h);
                    let e = pr.from(a as f64 + 1.5, y as f64 + 0.5, h);
                    let (sx, sy) = (e.0 - q.0, e.1 - q.1);
                    for x in a..b {
                        let n = (x - a) as f64;
                        let (mx, my) = (q.0 + sx * n, q.1 + sy * n);
                        let i = y * W + x as usize;
                        let near = pr.near(mx, my) as f32;
                        if near + VISIBLE < p.z[i] {
                            continue;
                        }
                        let v = see.at(si as i32, mx, my);
                        if v == 0 {
                            continue;
                        }
                        let near = if v == 2 { near + VISIBLE } else { near };
                        if near < p.z[i] {
                            continue;
                        }
                        p.z[i] = near;
                        p.own[i] = si as i32;
                        let c = fl[((-my).floor() as i32 & 63) as usize * 64 + (mx.floor() as i32 & 63) as usize];
                        p.scr[i] = if black { 0 } else { maps[v as usize - 1][c as usize] };
                    }
                }
                r.clear();
            }
        }
        // what is drawn of the objects
        let mut items = Vec::new();
        for s in &g.sectors {
            let mut id = s.things;
            while id != NIL {
                let o = &g.obj[id];
                let this = id;
                id = o.snext;
                let (x, y) = (fl(o.x), fl(o.y));
                if this != me && !sight.visible(geo, x, y) {
                    continue;
                }
                let (lump, flip) = Self::picture(g, o, if iso { ANG45 } else { ANG90 });
                let (sx, mut sy) = pr.to(x, y, fl(o.z));
                if !(-600.0..=1240.0).contains(&sx) || !(-400.0..=1000.0).contains(&sy) {
                    continue;
                }
                if !iso && o.z > o.floorz {
                    self.spot(p, &pr, sx, sy, fl(o.radius), &table);
                    sy -= (fl(o.z) - fl(o.floorz)) / 2.0 * 0.75 * pr.s;
                }
                let table = if o.flags & MF_SHADOWED != 0 { -1 } else if fixed != 0 { fixed } else if o.frame & 32768 != 0 { 0 } else { table(s.light) };
                items.push(Item { id: this, lump, flip, x: sx, y: sy, scale: 0.75 * pr.s, near: pr.near(x, y) as f32 + VISIBLE, table, color: o.flags >> 26 & 3, floor: s.floor,
                    kept: this == me || iso && living(o), half: false });
            }
        }
        if iso { self.walls(p, &pr, &mut see, &table, &dim) } else { self.map_lines(p, &pr, &mut see) }
        if living(body) {
            self.aim_line(p, &pr, body);
        }
        if !iso {
            // only objects hide each other
            p.z.fill(f32::NEG_INFINITY);
            p.own.fill(-1);
        }
        let pointer = (g.input.mouse_aim && g.screen_controls()).then_some(g.input.pointer);
        let on = self.objects(p, &mut items, pointer);
        self.sight = sight;
        self.known[g.viewplayer] = known;
        let Some((px, py)) = pointer else { return Aim::Nothing };
        for k in -4..=4 {
            for (x, y) in [(px + k, py), (px, py + k)] {
                if (0..W as i32).contains(&x) && (0..H as i32).contains(&y) {
                    p.scr[y as usize * W + x as usize] = self.colors.white;
                }
            }
        }
        match on {
            Some(id) => Aim::Object(id),
            None => {
                let (x, y) = pr.from(px as f64, py as f64, fl(body.floorz));
                Aim::Point(((x - pr.x) * 65536.0) as i32, ((y - pr.y) * 65536.0) as i32)
            }
        }
    }
    // ---- §17.5 ----
    fn walls(&self, p: &mut Pict, pr: &Proj, see: &mut Seeing, table: &dyn Fn(i16) -> i32, dim: &dyn Fn(i32, i32) -> usize) {
        let g = p.g;
        let sky = g.res.sky_flat;
        for (li, l) in g.lines.iter().enumerate() {
            let gl = p.geo.lines[li];
            // the right side looks at the camera if the line runs to the south-east
            let toward = gl.dx - gl.dy;
            for s in 0..2 {
                let (n, f) = if s == 0 { (l.front, l.back) } else { (l.back, l.front) };
                if n < 0 || l.side[s] < 0 {
                    continue;
                }
                let near = &g.sectors[n as usize];
                let (nf, nc) = (fl(near.floor), fl(near.ceil));
                // one unit in front
                let k = if s == 0 { 1.0 } else { -1.0 } / gl.len;
                let (ix, iy) = (gl.dy * k, -gl.dx * k);
                if if s == 0 { toward <= 0.0 } else { toward >= 0.0 } {
                    if f < 0 || closed(g, li) || fence(g, li, 0) || fence(g, li, 1) {
                        self.foot(p, pr, see, &gl, (ix, iy), n, nf, dim);
                    }
                    continue;
                }
                let (a, b) = (pr.to(gl.x, gl.y, nf), pr.to(gl.x + gl.dx, gl.y + gl.dy, nf));
                let (x1, x2) = (row(a.0.min(b.0)).max(0), row(a.0.max(b.0)).min(W as i32));
                if x1 >= x2 || a.1.min(b.1) - 800.0 > H as f64 || a.1.max(b.1) < -400.0 {
                    continue;
                }
                let pa = parts(g, li, s);
                // texture and its row 0, from, to, with holes
                let mut list: Vec<(i32, f64, f64, f64, bool)> = Vec::with_capacity(3);
                let top = nc.min(nf + 96.0);
                if f < 0 {
                    list.extend(pa.mid.map(|t| (t.0, t.1, nf, top, false)));
                } else {
                    let far = &g.sectors[f as usize];
                    let (ff, fc) = (fl(far.floor), fl(far.ceil));
                    let open = nc.min(fc) - nf.max(ff);
                    let skies = near.ceilpic == sky && far.ceilpic == sky;
                    if open <= 0.0 {
                        let m = ff.clamp(nf, top.max(nf));
                        list.extend(pa.low.map(|t| (t.0, t.1, nf, m, false)));
                        if !skies {
                            list.extend(pa.up.map(|t| (t.0, t.1, m, top, false)));
                        }
                    } else {
                        if open < 56.0 && !skies {
                            list.extend(pa.up.map(|t| (t.0, t.1, nc.min(fc), top, false)));
                        }
                        if ff > nf {
                            list.extend(pa.low.map(|t| (t.0, t.1, nf, ff, false)));
                        }
                    }
                    if fence(g, li, s) {
                        let b = nf.max(ff);
                        list.extend(pa.mid.map(|t| (t.0, t.1, b, b + 64.0, true)));
                    }
                }
                if list.is_empty() {
                    continue;
                }
                let tb = table(near.light);
                let px = 0.75 * pr.s;
                for x in x1..x2 {
                    let t = ((x as f64 + 0.5 - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
                    let (mx, my) = (gl.x + gl.dx * t, gl.y + gl.dy * t);
                    let v = see.at(n, mx + ix, my + iy);
                    if v == 0 {
                        continue;
                    }
                    let near = (pr.near(mx, my) + if v == 2 { VISIBLE as f64 } else { 0.0 }) as f32;
                    let map = &p.maps[dim(tb, v) * 256..][..256];
                    let u = if s == 0 { t } else { 1.0 - t } * gl.len + pa.xoff;
                    let foot = a.1 + (b.1 - a.1) * t;
                    for &(tex, from, lo, hi, holes) in &list {
                        let tx = p.t.get(tex);
                        let (y1, y2) = (row(foot - (hi - nf) * px).max(0), row(foot - (lo - nf) * px).min(H as i32));
                        for y in y1..y2 {
                            let i = y as usize * W + x as usize;
                            if near < p.z[i] {
                                continue;
                            }
                            let h = nf + (foot - (y as f64 + 0.5)) / px;
                            let c = if holes {
                                let r = (from - h).floor() as i32;
                                if r < 0 || r >= tx.h {
                                    continue;
                                }
                                let c = tx.clean[((u.floor() as i32 & tx.mask) * tx.h + r) as usize];
                                if c < 0 {
                                    continue;
                                }
                                c
                            } else {
                                texel(tx, u.floor() as i32, from - h).max(0)
                            };
                            p.scr[i] = map[c as usize];
                            p.z[i] = near;
                            p.own[i] = -1;
                        }
                    }
                }
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn foot(&self, p: &mut Pict, pr: &Proj, see: &mut Seeing, gl: &GLine, inside: (f64, f64), sector: i32, h: f64, dim: &dyn Fn(i32, i32) -> usize) {
        let base = if p.fixed != 0 { p.fixed } else { 0 };
        stroke(pr, gl, h, 2, |x, y, t| {
            let (mx, my) = (gl.x + gl.dx * t, gl.y + gl.dy * t);
            let v = see.at(sector, mx + inside.0, my + inside.1);
            let near = (pr.near(mx, my) + 4.0 + if v == 2 { VISIBLE as f64 } else { 0.0 }) as f32;
            let i = y as usize * W + x as usize;
            if v != 0 && near >= p.z[i] {
                p.scr[i] = p.maps[dim(base, v) * 256 + self.colors.dark as usize];
            }
        });
    }
    // ---- §17.6 ----
    fn map_lines(&self, p: &mut Pict, pr: &Proj, see: &mut Seeing) {
        let g = p.g;
        // thin lines first, so that the more important ones stay whole
        for pass in [1, 2, 3] {
            for (li, l) in g.lines.iter().enumerate() {
                let gl = p.geo.lines[li];
                let (w, c) = if l.back < 0 || l.flags & ML_SECRET != 0 {
                    (3, self.colors.light)
                } else if closed(g, li) {
                    (3, match l.special { 26 | 32 | 99 | 133 => self.colors.keys[0], 27 | 34 | 136 | 137 => self.colors.keys[1], 28 | 33 | 134 | 135 => self.colors.keys[2], _ => self.colors.brown })
                } else {
                    match (g.sectors[l.front as usize].floor.wrapping_sub(g.sectors[l.back as usize].floor)).wrapping_abs() {
                        0 => continue,
                        d if d > 24 * U => (2, self.colors.middle),
                        _ => (1, self.colors.dark),
                    }
                };
                if w != pass {
                    continue;
                }
                let k = 1.0 / gl.len;
                let (ix, iy) = (gl.dy * k, -gl.dx * k);
                stroke(pr, &gl, 0.0, w, |x, y, t| {
                    let (mx, my) = (gl.x + gl.dx * t, gl.y + gl.dy * t);
                    let mut v = if l.front >= 0 { see.at(l.front, mx + ix, my + iy) } else { 0 };
                    if v < 2 && l.back >= 0 {
                        v = v.max(see.at(l.back, mx - ix, my - iy));
                    }
                    if v != 0 {
                        let table = if v == 2 { p.fixed } else if p.fixed != 0 { 31 } else { 12 };
                        p.scr[y as usize * W + x as usize] = p.maps[table as usize * 256 + c as usize];
                    }
                });
            }
        }
    }
    /// The dark spot on the floor below an object in the air.
    fn spot(&self, p: &mut Pict, pr: &Proj, cx: f64, cy: f64, radius: f64, table: &dyn Fn(i16) -> i32) {
        let g = p.g;
        let (rx, ry) = (radius * 0.75 * pr.s, radius * 0.375 * pr.s);
        for y in row(cy - ry).max(0)..row(cy + ry).min(H as i32) {
            for x in row(cx - rx).max(0)..row(cx + rx).min(W as i32) {
                let i = y as usize * W + x as usize;
                let (dx, dy) = ((x as f64 + 0.5 - cx) / rx, (y as f64 + 0.5 - cy) / ry);
                // only where the floor is visible, and not twice
                if dx * dx + dy * dy > 1.0 || p.own[i] < 0 || p.z[i] < VISIBLE / 2.0 {
                    continue;
                }
                let s = &g.sectors[p.own[i] as usize];
                p.own[i] = -1;
                if s.floorpic == g.res.sky_flat {
                    continue;
                }
                let (mx, my) = pr.from(x as f64 + 0.5, y as f64 + 0.5, 0.0);
                let f = flat(&g.wad, &g.res, g.flattrans.get(s.floorpic as usize).copied().unwrap_or(s.floorpic));
                let c = f[((-my).floor() as i32 & 63) as usize * 64 + (mx.floor() as i32 & 63) as usize];
                p.scr[i] = p.maps[((table(s.light) + 10).min(31) as usize) * 256 + c as usize];
            }
        }
    }
    /// §17.4: a dotted line on the floor in the direction of the body.
    fn aim_line(&mut self, p: &mut Pict, pr: &Proj, body: &Obj) {
        let g = p.g;
        let a = body.angle as f64 * (std::f64::consts::TAU / 4294967296.0);
        let (dy, dx) = a.sin_cos();
        let mut crossed: Vec<(f64, i32)> = Vec::new();
        let mut end = 1024.0;
        p.geo.ray(pr.x, pr.y, dx, dy, 1024.0, &mut self.cross, |c| {
            let l = &g.lines[c.line as usize];
            let stop = closed(g, c.line as usize);
            if stop {
                end = c.t;
            } else {
                crossed.push((c.t, if c.near == 0 { l.back } else { l.front }));
            }
            !stop
        });
        let (o, e) = (pr.to(pr.x, pr.y, 0.0), pr.to(pr.x + dx, pr.y + dy, 0.0));
        let step = 8.0 / (e.0 - o.0).abs().max((e.1 - o.1).abs());
        let mut t = step;
        let mut k = 0;
        let mut sector = body.sector as i32;
        let c = self.colors.aim;
        while t < end {
            while k < crossed.len() && crossed[k].0 <= t {
                sector = crossed[k].1;
                k += 1;
            }
            let (x, y) = (pr.x + dx * t, pr.y + dy * t);
            let (sx, sy) = pr.to(x, y, fl(g.sectors[sector as usize].floor));
            let (sx, sy) = (sx.floor() as i32, sy.floor() as i32);
            if (0..W as i32).contains(&sx) && (0..H as i32).contains(&sy) {
                let i = sy as usize * W + sx as usize;
                if pr.near(x, y) as f32 + VISIBLE + 4.0 >= p.z[i] {
                    p.scr[i] = p.maps[p.fixed as usize * 256 + c as usize];
                }
            }
            t += step;
        }
    }
}
/// Calls `f` for each pixel of a line `w` pixels wide, with the place along the line from 0 to 1.
fn stroke(pr: &Proj, l: &GLine, h: f64, w: i32, mut f: impl FnMut(i32, i32, f64)) {
    let (a, b) = (pr.to(l.x, l.y, h), pr.to(l.x + l.dx, l.y + l.dy, h));
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let flat = dx.abs() >= dy.abs();
    let major = if flat { dx.abs() } else { dy.abs() };
    if major < 1e-6 {
        return;
    }
    let n = (w as f64 * dx.hypot(dy) / major).round() as i32;
    let more = (w - 1) as f64 / 2.0;
    let (from, d, other, od, most, side) = if flat { (a.0, dx, a.1, dy, W as i32, H as i32) } else { (a.1, dy, a.0, dx, H as i32, W as i32) };
    let lo = from.min(from + d) - more;
    let hi = from.max(from + d) + more;
    // at least one pixel
    let (r1, mut r2) = (row(lo), row(hi));
    r2 = r2.max(r1 + 1);
    for m in r1.max(0)..r2.min(most) {
        let t = (m as f64 + 0.5 - from) / d;
        let c = row(other + od * t - n as f64 / 2.0);
        for k in c.max(0)..(c + n).min(side) {
            let (x, y) = if flat { (m, k) } else { (k, m) };
            f(x, y, t.clamp(0.0, 1.0));
        }
    }
}
