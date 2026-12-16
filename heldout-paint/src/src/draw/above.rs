//! Views 2 and 3: isometric and from above (§4 to §6 of the views).
use super::big::*;
use super::first::splat_base;
use super::geom::Poly;
use super::gfx::Gfx;
use super::look::{strip_side, strips, Look, Paintwork, Strip};
use super::sight::{Known, Sight};
use super::third::{fl, ifloor};
use crate::game::*;

/// What is only known is farther away than all that is visible.
const FAR: f32 = 1.0e6;

pub struct Scene<'a> {
    pub g: &'a Game,
    pub gfx: &'a Gfx,
    pub look: &'a Look,
    pub sight: &'a Sight,
    pub known: &'a Known,
    pub polys: &'a [Poly],
    pub who: usize,
    /// center of the picture
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub zoom: f32,
    pub iso: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Seen {
    Yes,
    Known,
    No,
}

impl Scene<'_> {
    fn light(&self, sec: usize) -> i32 {
        let p = &self.g.players[self.who];
        31 - 2 * ((self.g.sectors[sec].light as i32 >> 4) + p.extralight).clamp(0, 15)
    }
    fn fixed(&self) -> Option<usize> {
        let f = self.g.players[self.who].fixedcolormap;
        (f != 0).then_some(f as usize)
    }
    /// Light tables of a sector where it is visible and where it is only known.
    fn lights(&self, sec: usize) -> (usize, usize) {
        match self.fixed() {
            Some(f) => (f, 31),
            None => (self.light(sec) as usize, (self.light(sec) + 12).min(31) as usize),
        }
    }
    #[inline]
    fn seen(&self, sec: usize, x: f32, y: f32, all: bool) -> Seen {
        if self.sight.sees(x, y) {
            Seen::Yes
        } else if all || self.known.knows(self.who, sec, ifloor(x), ifloor(y)) {
            Seen::Known
        } else {
            Seen::No
        }
    }
    /// Place on the screen.
    pub fn place(&self, x: f32, y: f32, z: f32) -> (f32, f32) {
        let (e, n, h) = (x - self.x, y - self.y, z - self.z);
        let s = self.zoom;
        if self.iso { (320.0 + (e - n) * 0.625 * s, 168.0 - (e + n) * 0.3125 * s - h * 0.75 * s) } else { (320.0 + e * 0.75 * s, 168.0 - n * 0.75 * s) }
    }

    pub fn render(&self, b: &mut Big) {
        b.clear();
        let all = self.g.players[self.who].powers[PW_ALLMAP] != 0;
        self.floors(b, all);
        if self.iso {
            self.walls(b, all);
            self.aim_line(b);
            self.objects_iso(b);
        } else {
            let mut v = self.objects();
            v.sort_by_key(|o| std::cmp::Reverse(self.g.mo[o.0].y));
            for &(m, _) in &v {
                self.dark_spot(b, m);
            }
            self.lines(b, all);
            self.aim_line(b);
            self.objects_above(b, &v);
        }
    }

    fn floors(&self, b: &mut Big, all: bool) {
        let painted = self.g.paint.n_yours | self.g.paint.n_theirs != 0;
        let s = self.zoom;
        for (i, p) in self.polys.iter().enumerate() {
            if p.len() < 3 {
                continue;
            }
            let sec = self.g.ssecs[i].sector;
            let sc = &self.g.sectors[sec];
            let h = fl(sc.floor);
            let q: Vec<(f32, f32)> = p.iter().map(|p| self.place(p.0 as f32, p.1 as f32, h)).collect();
            let f = |k: fn(f32, f32) -> f32, v: f32, w: usize| q.iter().fold(v, |a, p| k(a, if w == 0 { p.0 } else { p.1 }));
            let (x0, x1, y0, y1) = (f(f32::min, f32::MAX, 0), f(f32::max, f32::MIN, 0), f(f32::min, f32::MAX, 1), f(f32::max, f32::MIN, 1));
            if x1 < 0.0 || x0 > BW as f32 || y1 < 0.0 || y0 > BH as f32 {
                continue;
            }
            let sky = sc.floorpic == self.g.res.skyflat;
            let pic = self.g.res.flattrans.get(sc.floorpic as usize).copied().unwrap_or(0) as usize;
            let Some(flat) = self.gfx.flats.get(pic) else { continue };
            let tint = &self.gfx.flat_tint[pic];
            let (lt, lk) = self.lights(sec);
            let (mv, mk) = (&self.gfx.colormap[lt], &self.gfx.colormap[lk]);
            for y in (y0 - 0.5).ceil().max(0.0) as i32..=((y1 - 0.5).floor().min(BH as f32 - 1.0) as i32) {
                let cy = y as f32 + 0.5;
                let (mut l, mut r) = (f32::MAX, f32::MIN);
                for k in 0..q.len() {
                    let (a, c) = (q[k], q[(k + 1) % q.len()]);
                    if (a.1 <= cy) != (c.1 <= cy) {
                        let x = a.0 + (c.0 - a.0) * (cy - a.1) / (c.1 - a.1);
                        l = l.min(x);
                        r = r.max(x);
                    }
                }
                if l > r {
                    continue;
                }
                let (xa, xb) = ((l - 0.53).ceil().max(0.0) as i32, (r - 0.47).floor().min(BW as f32 - 1.0) as i32);
                let (mut e, mut n, de, dn, key);
                if self.iso {
                    let d = (168.0 - cy - (h - self.z) * 0.75 * s) / (0.3125 * s);
                    let w = (xa as f32 + 0.5 - 320.0) / (0.625 * s);
                    e = self.x + (d + w) / 2.0;
                    n = self.y + (d - w) / 2.0;
                    de = 0.8 / s;
                    dn = -0.8 / s;
                    key = d;
                } else {
                    e = self.x + (xa as f32 + 0.5 - 320.0) / (0.75 * s);
                    n = self.y + (168.0 - cy) / (0.75 * s);
                    de = 1.0 / (0.75 * s);
                    dn = 0.0;
                    key = 0.0;
                }
                for x in xa..=xb {
                    let i = y as usize * BW + x as usize;
                    let (we, wn) = (e, n);
                    e += de;
                    n += dn;
                    if b.z[i] <= key {
                        continue;
                    }
                    let seen = self.seen(sec, we, wn, all);
                    if seen == Seen::No {
                        continue;
                    }
                    let key = if seen == Seen::Yes { key } else { key + FAR };
                    if b.z[i] <= key {
                        continue;
                    }
                    let c = if sky {
                        0
                    } else {
                        let (ix, iy) = (ifloor(we), ifloor(wn));
                        let mut c = flat[((ifloor(-wn) & 63) * 64 + (ix & 63)) as usize];
                        if painted {
                            c = self.look.floor(&self.g.paint, tint, c, ix, iy);
                        }
                        (if seen == Seen::Yes { mv } else { mk })[c as usize]
                    };
                    b.px[i] = c;
                    b.z[i] = key;
                    b.floor[i] = sc.floor;
                }
            }
        }
    }

    fn walls(&self, b: &mut Big, all: bool) {
        let g = self.g;
        let sky = g.res.skyflat;
        let dark = self.gfx.near(88, 88, 88);
        let mut spl: std::collections::HashMap<(usize, u8), Vec<usize>> = Default::default();
        for (i, s) in g.paint.wall.iter().enumerate() {
            spl.entry((s.line, s.side)).or_default().push(i);
        }
        for (li, l) in g.lines.iter().enumerate() {
            let (pa, pb) = (self.place(fl(l.x1), fl(l.y1), self.z), self.place(fl(l.x2), fl(l.y2), self.z));
            if pa.0.max(pb.0) < -2.0 || pa.0.min(pb.0) > BW as f32 + 2.0 {
                continue;
            }
            let len = (fl(l.dx).powi(2) + fl(l.dy).powi(2)).sqrt().max(0.01);
            for side in 0..2 {
                if l.side[side] == NONE {
                    continue;
                }
                let (own, other) = if side == 0 { (l.front, l.back) } else { (l.back, l.front) };
                let f = &g.sectors[own];
                let back = (other != NONE).then(|| &g.sectors[other]);
                let sg = if side == 0 { 1.0 } else { -1.0 };
                let (nx, ny) = (fl(l.dy) / len * sg, -fl(l.dx) / len * sg);
                let sd = &g.sides[l.side[side]];
                let (ff, fc) = (fl(f.floor), fl(f.ceil));
                let open = back.map_or(0, |b| f.ceil.min(b.ceil).wrapping_sub(f.floor.max(b.floor)));
                let fence = back.is_some() && l.flags & ML_BLOCKING != 0 && sd.mid != 0;
                if nx + ny >= -1e-4 {
                    if back.is_none() || open <= 0 || fence {
                        self.foot(b, l, own, (nx, ny), ff, all, dark);
                    }
                    continue;
                }
                // which textures from where to where: texture, upper edge of the texture, from, to, part
                let mut parts: Vec<(i32, f32, f32, f32, u8)> = vec![];
                let th = |t: i32| fl(g.res.tex_height(t));
                let yo = fl(sd.yoff);
                let high = fc.min(ff + 96.0);
                match back {
                    None => {
                        let top = if l.flags & ML_DONTPEGBOTTOM != 0 { ff + th(sd.mid) } else { fc };
                        parts.push((sd.mid, top + yo, ff, high, 1));
                    }
                    Some(bk) => {
                        let (bf, bc) = (fl(bk.floor), fl(bk.ceil));
                        let skies = f.ceilpic == sky && bk.ceilpic == sky;
                        let upper = (sd.top, if l.flags & ML_DONTPEGTOP != 0 { fc } else { bc + th(sd.top) } + yo);
                        let lower = (sd.bottom, if l.flags & ML_DONTPEGBOTTOM != 0 { if skies { bc } else { fc } } else { bf } + yo);
                        if open <= 0 {
                            let m = bf.clamp(ff, high);
                            parts.push((lower.0, lower.1, ff, m, 2));
                            if !skies {
                                parts.push((upper.0, upper.1, m, high, 0));
                            }
                        } else {
                            if open < 56 * FU && !skies {
                                parts.push((upper.0, upper.1, bc.min(fc), high, 0));
                            }
                            if bk.floor > f.floor {
                                parts.push((lower.0, lower.1, ff, bf, 2));
                            }
                        }
                    }
                }
                let (lt, lk) = self.lights(own);
                let mine: Vec<(&WallSplat, f32)> =
                    spl.get(&(li, side as u8)).map_or(vec![], |v| v.iter().map(|&i| &g.paint.wall[i]).map(|s| (s, splat_base(g, s))).collect());
                let mut near: Vec<Strip> = vec![];
                let (x0, x1) = (pa.0.min(pb.0), pa.0.max(pb.0));
                for x in (x0 - 0.5).ceil().max(0.0) as i32..((x1 - 0.5).ceil().min(BW as f32) as i32) {
                    let t = (x as f32 + 0.5 - pa.0) / (pb.0 - pa.0);
                    let (wx, wy) = (fl(l.x1) + fl(l.dx) * t, fl(l.y1) + fl(l.dy) * t);
                    let seen = self.seen(own, wx + nx, wy + ny, all);
                    if seen == Seen::No {
                        continue;
                    }
                    let key = (wx - self.x) + (wy - self.y) - 0.05 + if seen == Seen::Yes { 0.0 } else { FAR };
                    let map = &self.gfx.colormap[if seen == Seen::Yes { lt } else { lk }];
                    let along = len * t;
                    let u = (if side == 0 { along } else { len - along } + fl(sd.xoff)).floor() as i32;
                    let zero = self.place(wx, wy, 0.0).1;
                    let k = 0.75 * self.zoom;
                    strips(&mut near, &mine, along);
                    for &(tex, top, from, to, part) in &parts {
                        if tex == 0 || from >= to {
                            continue;
                        }
                        let tx = &self.gfx.tex[g.res.textrans[tex as usize] as usize];
                        let col = u & tx.mask;
                        for y in (zero - to * k - 0.5).ceil().max(0.0) as i32..((zero - from * k - 0.5).ceil().min(BH as f32) as i32) {
                            let i = y as usize * BW + x as usize;
                            if b.z[i] <= key {
                                continue;
                            }
                            let h = (zero - y as f32 - 0.5) / k;
                            let bare = tx.px[((ifloor(top - h)).rem_euclid(tx.h) * tx.w + col) as usize];
                            let c = strip_side(&near, part, h).map_or(bare, |k| tx.tint[k][bare as usize]);
                            b.px[i] = map[c as usize];
                            b.z[i] = key;
                            b.floor[i] = MAXINT;
                        }
                    }
                    if fence {
                        let bk = back.unwrap();
                        let tx = &self.gfx.tex[g.res.textrans[sd.mid as usize] as usize];
                        let foot = fl(f.floor.max(bk.floor));
                        let top = yo + if l.flags & ML_DONTPEGBOTTOM != 0 { foot + tx.h as f32 } else { fl(f.ceil.min(bk.ceil)) };
                        let (from, to) = (foot.max(top - tx.h as f32), top.min(foot + 64.0));
                        for y in (zero - to * k - 0.5).ceil().max(0.0) as i32..((zero - from * k - 0.5).ceil().min(BH as f32) as i32) {
                            let i = y as usize * BW + x as usize;
                            let h = (zero - y as f32 - 0.5) / k;
                            let j = (((top - h) as i32).clamp(0, tx.h - 1) * tx.w + (u & tx.mask)) as usize;
                            if b.z[i] > key && tx.on[j] {
                                b.px[i] = map[tx.px[j] as usize];
                                b.z[i] = key;
                                b.floor[i] = MAXINT;
                            }
                        }
                    }
                }
            }
        }
    }

    /// The line at the foot of a wall that faces away.
    #[allow(clippy::too_many_arguments)]
    fn foot(&self, b: &mut Big, l: &Line, sec: usize, n: (f32, f32), z: f32, all: bool, color: u8) {
        let (p, q) = (self.place(fl(l.x1), fl(l.y1), z), self.place(fl(l.x2), fl(l.y2), z));
        let (lt, lk) = self.lights(sec);
        self.thick(b, p, q, 2, |t| {
            let (x, y) = (fl(l.x1) + fl(l.dx) * t, fl(l.y1) + fl(l.dy) * t);
            let key = (x - self.x) + (y - self.y) - 1.0;
            match self.seen(sec, x + n.0, y + n.1, all) {
                Seen::Yes => Some((self.gfx.colormap[lt][color as usize], key)),
                Seen::Known => Some((self.gfx.colormap[lk][color as usize], key + FAR)),
                Seen::No => None,
            }
        });
    }

    /// A line of some pixels' width; `f` gives color and distance at a fraction of its length.
    fn thick(&self, b: &mut Big, p: (f32, f32), q: (f32, f32), w: i32, f: impl Fn(f32) -> Option<(u8, f32)>) {
        let (dx, dy) = (q.0 - p.0, q.1 - p.1);
        let flat = dx.abs() >= dy.abs();
        let (a, d, c, dc, lim, limc) = if flat { (p.0, dx, p.1, dy, BW as i32, BH as i32) } else { (p.1, dy, p.0, dx, BH as i32, BW as i32) };
        if d.abs() < 0.01 {
            return;
        }
        let (lo, hi) = (a.min(a + d), a.max(a + d));
        for i in (lo - 0.5).floor().max(0.0) as i32..=((hi - 0.5).ceil().min(lim as f32 - 1.0) as i32) {
            let t = ((i as f32 + 0.5 - a) / d).clamp(0.0, 1.0);
            let m = (c + dc * t - w as f32 / 2.0 + 0.5).floor() as i32;
            if m + w <= 0 || m >= limc {
                continue;
            }
            let Some((color, key)) = f(t) else { continue };
            for j in m.max(0)..(m + w).min(limc) {
                let k = if flat { j as usize * BW + i as usize } else { i as usize * BW + j as usize };
                if b.z[k] > key {
                    b.px[k] = color;
                    b.z[k] = key;
                }
            }
        }
    }

    /// The dotted line along the direction of the body.
    fn aim_line(&self, b: &mut Big) {
        let p = &self.g.players[self.who];
        if p.life != Life::Alive {
            return;
        }
        let o = &self.g.mo[p.mo];
        let a = o.angle as f64 * (std::f64::consts::PI / 2147483648.0);
        let (cs, sn) = (a.cos() as f32, a.sin() as f32);
        let (x, y) = (fl(o.x), fl(o.y));
        let len = super::views::free_way(self.g, x, y, cs, sn, 1024.0, |g, i| g.opening_height(i) <= 0);
        let color = self.gfx.near(150, 10, 10);
        // steps of one pixel on the screen, every eighth is drawn
        let (p0, p1) = (self.place(x, y, 0.0), self.place(x + cs, y + sn, 0.0));
        let per = ((p1.0 - p0.0).powi(2) + (p1.1 - p0.1).powi(2)).sqrt().max(0.05);
        let mut t = 8.0 / per;
        while t < len - 0.5 {
            let (wx, wy) = (x + cs * t, y + sn * t);
            let f = self.g.sectors[self.g.sector_at((wx * 65536.0) as i32, (wy * 65536.0) as i32)].floor;
            let (sx, sy) = self.place(wx, wy, fl(f));
            if sx >= 0.0 && sy >= 0.0 && sx < BW as f32 && sy < BH as f32 {
                let i = sy as usize * BW + sx as usize;
                let key = if self.iso { (wx - self.x) + (wy - self.y) - 1.5 / self.zoom - 2.0 } else { -1.0 };
                if b.z[i] >= key {
                    b.px[i] = color;
                }
            }
            t += 8.0 / per;
        }
    }

    /// All objects whose middle is visible and that are near the picture, with their sectors.
    fn objects(&self) -> Vec<(usize, usize)> {
        let g = self.g;
        let mut v = vec![];
        for s in 0..g.numsectors {
            let mut m = g.sectors[s].things;
            while m != NONE {
                let o = &g.mo[m];
                let (sx, sy) = self.place(fl(o.x), fl(o.y), fl(o.z));
                if (-200.0..840.0).contains(&sx) && (-100.0..600.0).contains(&sy) && (m == g.players[self.who].mo || self.sight.sees(fl(o.x), fl(o.y))) {
                    v.push((m, s));
                }
                m = o.snext;
            }
        }
        v
    }
    fn alive(&self, o: &Mobj) -> bool {
        o.flags & MF_SHOOTABLE != 0 && o.health > 0
    }
    fn one(&self, b: &mut Big, m: usize, s: usize, cx: f32, cy: f32, key: f32, from: u32, show: Show) {
        let o = &self.g.mo[m];
        for l in pictures(self.g, self.gfx, o, from) {
            let light = if o.flags & MF_SHADOW != 0 {
                None
            } else if self.fixed().is_some() {
                self.fixed()
            } else if l.full {
                Some(0)
            } else {
                Some(self.lights(s).0)
            };
            let k = 0.75 * self.zoom;
            let who = if self.alive(o) && l.work != Paintwork::Hidden { m } else { NONE };
            b.sprite(self.gfx, &l, o.flags, cx, cy - fl(l.z.wrapping_sub(o.z)) * k, k, key, light, show, who);
        }
    }
    fn objects_iso(&self, b: &mut Big) {
        let g = self.g;
        let mut v = self.objects();
        let key = |m: usize| (fl(g.mo[m].x) - self.x) + (fl(g.mo[m].y) - self.y);
        v.sort_by(|a, b| {
            let s = |m: usize| g.mo[m].flags & MF_SHADOW != 0;
            s(a.0).cmp(&s(b.0)).then(key(b.0).total_cmp(&key(a.0)))
        });
        for (m, s) in v {
            let o = &g.mo[m];
            let (cx, cy) = self.place(fl(o.x), fl(o.y), fl(o.z));
            let show = if m == g.players[self.who].mo || self.alive(o) { Show::Never } else { Show::Normal };
            self.one(b, m, s, cx, cy, key(m), ANG90 / 2, show);
        }
    }
    fn up(&self, o: &Mobj) -> f32 {
        fl(o.z.wrapping_sub(o.floorz)).clamp(0.0, 4096.0) * 0.375 * self.zoom
    }
    fn dark_spot(&self, b: &mut Big, m: usize) {
        let o = &self.g.mo[m];
        let up = self.up(o);
        if up <= 0.0 || super::look::paintwork(self.g, o) == Paintwork::Hidden {
            return;
        }
        let (cx, cy) = self.place(fl(o.x), fl(o.y), 0.0);
        let (rx, ry) = (fl(o.radius) * 0.75 * self.zoom, fl(o.radius) * 0.375 * self.zoom);
        for y in (cy - ry).max(0.0) as i32..=((cy + ry) as i32).min(BH as i32 - 1) {
            for x in (cx - rx).max(0.0) as i32..=((cx + rx) as i32).min(BW as i32 - 1) {
                let (dx, dy) = ((x as f32 + 0.5 - cx) / rx, (y as f32 + 0.5 - cy) / ry);
                if dx * dx + dy * dy <= 1.0 {
                    let i = y as usize * BW + x as usize;
                    b.px[i] = self.gfx.colormap[10][b.px[i] as usize];
                }
            }
        }
    }
    fn objects_above(&self, b: &mut Big, v: &[(usize, usize)]) {
        // who stands farther south is nearer, and nothing else hides an object
        for (k, &(m, s)) in v.iter().enumerate() {
            let o = &self.g.mo[m];
            let (cx, cy) = self.place(fl(o.x), fl(o.y), 0.0);
            self.one(b, m, s, cx, cy - self.up(o), -10.0 - k as f32, ANG90, Show::Normal);
        }
        // the player is never lost
        let me = self.g.players[self.who].mo;
        if let Some((k, &(m, s))) = v.iter().enumerate().find(|o| o.1 .0 == me) {
            let o = &self.g.mo[m];
            let (cx, cy) = self.place(fl(o.x), fl(o.y), 0.0);
            if o.flags & MF_SHADOW == 0 {
                self.one(b, m, s, cx, cy - self.up(o), -10.0 - k as f32, ANG90, Show::Never);
            }
        }
    }

    fn lines(&self, b: &mut Big, all: bool) {
        let g = self.g;
        let n = |r, gr, bl| self.gfx.near(r, gr, bl);
        let (light, brown, middle, dark) = (n(190, 190, 190), n(140, 92, 52), n(130, 130, 130), n(84, 84, 84));
        let keys = [n(40, 60, 255), n(250, 240, 60), n(240, 20, 20)];
        for (i, l) in g.lines.iter().enumerate() {
            let (p, q) = (self.place(fl(l.x1), fl(l.y1), 0.0), self.place(fl(l.x2), fl(l.y2), 0.0));
            if p.0.max(q.0) < -2.0 || p.0.min(q.0) > BW as f32 + 2.0 || p.1.max(q.1) < -2.0 || p.1.min(q.1) > BH as f32 + 2.0 {
                continue;
            }
            let (w, c) = if l.back == NONE || l.flags & ML_SECRET != 0 {
                (3, light)
            } else {
                let step = (g.sectors[l.front].floor.wrapping_sub(g.sectors[l.back].floor)).wrapping_abs();
                if g.opening_height(i) <= 0 {
                    (3, match l.special {
                        26 | 32 | 99 | 133 => keys[0],
                        27 | 34 | 136 | 137 => keys[1],
                        28 | 33 | 134 | 135 => keys[2],
                        _ => brown,
                    })
                } else if step > 24 * FU {
                    (2, middle)
                } else if step > 0 {
                    (1, dark)
                } else {
                    continue;
                }
            };
            let len = (fl(l.dx).powi(2) + fl(l.dy).powi(2)).sqrt().max(0.01);
            let (nx, ny) = (fl(l.dy) / len, -fl(l.dx) / len);
            self.thick(b, p, q, w, |t| {
                let (x, y) = (fl(l.x1) + fl(l.dx) * t, fl(l.y1) + fl(l.dy) * t);
                let mut best = usize::MAX;
                for (sec, s) in [(l.front, 1.0), (l.back, -1.0)] {
                    if sec != NONE {
                        let (lt, lk) = self.lights(sec);
                        best = best.min(match self.seen(sec, x + nx * s, y + ny * s, all) {
                            Seen::Yes => lt,
                            Seen::Known => lk,
                            Seen::No => usize::MAX,
                        });
                    }
                }
                (best != usize::MAX).then(|| (self.gfx.colormap[best][c as usize], -1.0))
            });
        }
    }
}
