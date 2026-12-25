//! View 1: the third-person picture (§3 of the views).
use super::big::*;
use super::first::splat_base;
use super::gfx::Gfx;
use super::look::{strip_side, strips, Look, Strip};
use crate::game::*;

const MID: f32 = 168.0;
const P: f32 = 320.0;

#[derive(Clone, Copy, Default)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub angle: u32,
    /// distance from the body's middle on the map
    pub away: f32,
}

struct Hole {
    col: usize,
    d: f32,
    u: i32,
    seg: usize,
    light: usize,
}

pub struct Third {
    top: Vec<i32>,
    bot: Vec<i32>,
    open: usize,
    seen: Vec<u32>,
    frame: u32,
    sectors: Vec<usize>,
    holes: Vec<Hole>,
}

impl Default for Third {
    fn default() -> Self {
        Third { top: vec![0; BW], bot: vec![BH as i32; BW], open: BW, seen: vec![], frame: 0, sectors: vec![], holes: vec![] }
    }
}

struct Env<'a> {
    b: &'a mut Big,
    g: &'a Game,
    gfx: &'a Gfx,
    look: &'a Look,
    cam: Camera,
    fx: i32,
    fy: i32,
    /// forward
    cs: f32,
    sn: f32,
    extra: i32,
    fixed: Option<usize>,
    splats: std::collections::HashMap<usize, Vec<usize>>,
    painted: bool,
}

/// Rounds down. Faster than the function of the library, which is called for each pixel.
#[inline]
pub fn ifloor(v: f32) -> i32 {
    let i = v as i32;
    i - ((i as f32) > v) as i32
}
#[inline]
pub fn fl(v: i32) -> f32 {
    v as f32 / 65536.0
}

/// The light table of walls and objects at a distance.
#[inline]
fn wall_light(fixed: Option<usize>, q: i32, d: f32) -> usize {
    if let Some(f) = fixed {
        return f;
    }
    let j = ((2560.0 / d) as i32).min(47);
    (60 - 4 * q.clamp(0, 15) - j / 2).clamp(0, 31) as usize
}

impl Env<'_> {
    fn view(&self, x: i32, y: i32) -> (f32, f32) {
        let (dx, dy) = (fl(x) - self.cam.x, fl(y) - self.cam.y);
        (dx * self.cs + dy * self.sn, dx * self.sn - dy * self.cs)
    }
    fn flat(&mut self, x: usize, y0: i32, y1: i32, sec: &Sector, floor: bool) {
        if y0 >= y1 {
            return;
        }
        let (h, pic) = if floor { (sec.floor, sec.floorpic) } else { (sec.ceil, sec.ceilpic) };
        if pic == self.g.res.skyflat {
            let t = &self.gfx.tex[self.gfx.sky as usize];
            let off = ((x as f32 + 0.5 - P) / P).atan();
            let a = self.cam.angle.wrapping_sub((off as f64 * (2147483648.0 / std::f64::consts::PI)) as i64 as u32);
            let col = (a >> 22) as i32 & t.mask;
            for y in y0..y1 {
                let r = ifloor(100.0 + (y as f32 + 0.5 - MID) / 2.0);
                let i = y as usize * BW + x;
                self.b.px[i] = t.px[(r.rem_euclid(t.h) * t.w + col) as usize];
            }
            return;
        }
        let up = self.cam.z - fl(h);
        if (floor && up <= 0.0) || (!floor && up >= 0.0) {
            return;
        }
        let pic = self.g.res.flattrans.get(pic as usize).copied().unwrap_or(0) as usize;
        let Some(flat) = self.gfx.flats.get(pic) else { return };
        let tint = &self.gfx.flat_tint[pic];
        let q = ((sec.light as i32 >> 4) + self.extra).clamp(0, 15);
        let side = (x as f32 + 0.5 - P) / P;
        let (rx, ry) = (self.cs + self.sn * side, self.sn - self.cs * side);
        for y in y0..y1 {
            let d = up * P / (y as f32 + 0.5 - MID);
            if d <= 0.0 {
                continue;
            }
            let (wx, wy) = (self.cam.x + rx * d, self.cam.y + ry * d);
            let (ix, iy) = (ifloor(wx), ifloor(wy));
            let mut c = flat[((ifloor(-wy) & 63) * 64 + (ix & 63)) as usize];
            if floor && self.painted {
                c = self.look.floor(&self.g.paint, tint, c, ix, iy);
            }
            let lt = self.fixed.unwrap_or_else(|| (60 - 4 * q - 80 / (((d / 16.0) as i32).min(127) + 1)).clamp(0, 31) as usize);
            let i = y as usize * BW + x;
            self.b.px[i] = self.gfx.colormap[lt][c as usize];
            self.b.z[i] = d;
            if floor {
                self.b.floor[i] = h;
            }
        }
    }
    /// One column of a wall. `top` is the height of the texture's upper edge.
    #[allow(clippy::too_many_arguments)]
    fn wall(&mut self, x: usize, y0: i32, y1: i32, tex: i32, u: i32, top: f32, d: f32, lt: usize, splats: &[Strip], part: u8) {
        if y0 >= y1 {
            return;
        }
        let t = &self.gfx.tex[self.g.res.textrans[tex as usize] as usize];
        let col = u & t.mask;
        let map = &self.gfx.colormap[lt];
        for y in y0..y1 {
            let h = self.cam.z - (y as f32 + 0.5 - MID) * d / P;
            let r = (ifloor(top - h)).rem_euclid(t.h);
            let bare = t.px[(r * t.w + col) as usize];
            let c = strip_side(splats, part, h).map_or(bare, |k| t.tint[k][bare as usize]);
            let i = y as usize * BW + x;
            self.b.px[i] = map[c as usize];
            self.b.z[i] = d;
        }
    }
}

impl Third {
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, b: &mut Big, g: &Game, gfx: &Gfx, look: &Look, cam: Camera, who: usize, mark: Option<[f32; 3]>) {
        b.clear();
        self.top.fill(0);
        self.bot.fill(BH as i32);
        self.open = BW;
        self.frame += 1;
        self.seen.resize(g.sectors.len(), 0);
        self.sectors.clear();
        self.holes.clear();
        let p = &g.players[who];
        let rad = cam.angle as f64 * (std::f64::consts::PI / 2147483648.0);
        let mut splats: std::collections::HashMap<usize, Vec<usize>> = Default::default();
        for (i, s) in g.paint.wall.iter().enumerate() {
            splats.entry(s.line).or_default().push(i);
        }
        let mut e = Env {
            b, g, gfx, look, cam,
            fx: (cam.x * 65536.0) as i32, fy: (cam.y * 65536.0) as i32, cs: rad.cos() as f32, sn: rad.sin() as f32,
            extra: p.extralight, fixed: (p.fixedcolormap != 0).then_some(p.fixedcolormap as usize), splats,
            painted: g.paint.n_yours | g.paint.n_theirs != 0,
        };
        self.node(&mut e, g.nodes.len() as i32 - 1);
        self.draw_holes(&mut e);
        self.objects(&mut e, who);
        if let Some(m) = mark {
            let (dx, dy) = (m[0] - cam.x, m[1] - cam.y);
            let (d, s) = (dx * e.cs + dy * e.sn, dx * e.sn - dy * e.cs);
            if d > 1.0 {
                let (x, y) = ((P + s * P / d).round() as i32, (MID - (m[2] - cam.z) * P / d).round() as i32);
                for yy in y - 2..y + 2 {
                    for xx in x - 2..x + 2 {
                        if (0..BW as i32).contains(&xx) && (0..BH as i32).contains(&yy) {
                            e.b.px[yy as usize * BW + xx as usize] = gfx.white;
                        }
                    }
                }
            }
        }
    }

    fn node(&mut self, e: &mut Env, i: i32) {
        if self.open == 0 {
            return;
        }
        if i < 0 {
            return self.subsector(e, 0);
        }
        let n = e.g.nodes[i as usize];
        let side = Game::node_side(e.fx, e.fy, n.x, n.y, n.dx, n.dy);
        for s in [side, side ^ 1] {
            if s != side && !self.may_see(e, &n.bbox[s]) {
                return;
            }
            let c = n.child[s];
            if c & 0x8000 != 0 {
                self.subsector(e, (c & 0x7FFF) as usize);
            } else {
                self.node(e, c as i32);
            }
        }
    }

    fn may_see(&self, e: &Env, b: &[i32; 4]) -> bool {
        let m = 4 * FU;
        if e.fx >= b[LEFT] - m && e.fx <= b[RIGHT] + m && e.fy >= b[BOTTOM] - m && e.fy <= b[TOP] + m {
            return true;
        }
        let c = [e.view(b[LEFT], b[TOP]), e.view(b[RIGHT], b[TOP]), e.view(b[LEFT], b[BOTTOM]), e.view(b[RIGHT], b[BOTTOM])];
        if c.iter().all(|c| c.0 < 0.5) || c.iter().all(|c| c.1 > c.0 + 1.0) || c.iter().all(|c| -c.1 > c.0 + 1.0) {
            return false;
        }
        if c.iter().any(|c| c.0 < 1.0) {
            return true;
        }
        let xs = c.map(|c| P + c.1 * P / c.0);
        let lo = xs.iter().fold(f32::MAX, |a, b| a.min(*b)).floor().max(0.0) as usize;
        let hi = xs.iter().fold(f32::MIN, |a, b| a.max(*b)).ceil().clamp(0.0, BW as f32) as usize;
        (lo.min(hi)..hi).any(|x| self.top[x] < self.bot[x])
    }

    fn subsector(&mut self, e: &mut Env, i: usize) {
        let s = e.g.ssecs[i];
        if self.seen[s.sector] != self.frame {
            self.seen[s.sector] = self.frame;
            self.sectors.push(s.sector);
        }
        for k in s.first..s.first + s.count {
            self.seg(e, k, s.sector);
        }
    }

    fn seg(&mut self, e: &mut Env, k: usize, front: usize) {
        let g = e.g;
        let sg = g.segs[k];
        // the ends of the piece, moved onto the line of the map, which isn't rounded
        let ln = &g.lines[sg.line];
        let (a, b) = (e.view(sg.x1, sg.y1), e.view(sg.x2, sg.y2));
        if a.0 * b.1 - a.1 * b.0 <= 0.0 {
            return;
        }
        let len = ((fl(sg.x2) - fl(sg.x1)).powi(2) + (fl(sg.y2) - fl(sg.y1)).powi(2)).sqrt();
        const NEAR: f32 = 0.5;
        let (mut a, mut b, mut u1, mut u2) = (a, b, 0.0, len);
        if a.0 < NEAR && b.0 < NEAR {
            return;
        }
        if a.0 < NEAR {
            let t = (NEAR - a.0) / (b.0 - a.0);
            u1 = len * t;
            a = (NEAR, a.1 + (b.1 - a.1) * t);
        } else if b.0 < NEAR {
            let t = (NEAR - a.0) / (b.0 - a.0);
            u2 = len * t;
            b = (NEAR, a.1 + (b.1 - a.1) * t);
        }
        let (sx1, sx2) = (P + a.1 * P / a.0, P + b.1 * P / b.0);
        let (x1, x2) = ((sx1 - 0.5).ceil().max(0.0) as i32, (sx2 - 0.5).ceil().min(BW as f32) as i32);
        if x1 >= x2 {
            return;
        }
        let f = &g.sectors[front];
        let sd = &g.sides[sg.side];
        let sky = g.res.skyflat;
        let back = (sg.back != NONE).then(|| &g.sectors[sg.back]);
        let shut = back.is_none_or(|b| b.ceil <= f.floor || b.floor >= f.ceil || b.ceil <= b.floor);
        if let Some(b) = back {
            if !shut && b.ceil == f.ceil && b.floor == f.floor && b.ceilpic == f.ceilpic && b.floorpic == f.floorpic && b.light == f.light && sd.mid == 0 {
                return;
            }
        }
        let mut q = (f.light as i32 >> 4) + e.extra;
        if sg.y1 == sg.y2 {
            q -= 1;
        } else if sg.x1 == sg.x2 {
            q += 1;
        }
        let (i1, i2) = (1.0 / a.0, 1.0 / b.0);
        let th = |t: i32| (g.res.tex_height(t)) as f32 / 65536.0;
        let yo = fl(sd.yoff);
        let (fc, ff) = (fl(f.ceil), fl(f.floor));
        let side = (ln.side[0] != sg.side) as u8;
        let llen = (fl(ln.dx).powi(2) + fl(ln.dy).powi(2)).sqrt();
        let near: Vec<(&WallSplat, f32)> =
            e.splats.get(&sg.line).map_or(vec![], |v| v.iter().map(|&i| &g.paint.wall[i]).filter(|s| s.side == side).map(|s| (s, splat_base(g, s))).collect());
        let mut spl: Vec<Strip> = vec![];
        for x in x1..x2 {
            let xu = x as usize;
            let (t, bt) = (self.top[xu], self.bot[xu]);
            if t >= bt {
                continue;
            }
            let s = (x as f32 + 0.5 - sx1) / (sx2 - sx1);
            let inv = i1 + (i2 - i1) * s;
            let d = 1.0 / inv;
            let along = (u1 * i1 + (u2 * i2 - u1 * i1) * s) * d;
            let uw = along + fl(sg.offset);
            let u = (uw + fl(sd.xoff)).floor() as i32;
            let lt = wall_light(e.fixed, q, d);
            let camz = e.cam.z;
            let row = |h: f32| ((MID - (h - camz) * P * inv - 0.5).ceil() as i32).clamp(t, bt);
            strips(&mut spl, &near, if side == 0 { uw } else { llen - uw });
            let Some(b) = back else {
                let (y0, y1) = (row(fc), row(ff));
                let y1 = y1.max(y0);
                e.flat(xu, t, y0, f, false);
                if sd.mid != 0 {
                    let top = if ln.flags & ML_DONTPEGBOTTOM != 0 { ff + th(sd.mid) } else { fc };
                    e.wall(xu, y0, y1, sd.mid, u, top + yo, d, lt, &spl, 1);
                }
                e.flat(xu, y1, bt, f, true);
                self.top[xu] = bt;
                self.open -= 1;
                continue;
            };
            let (bc, bf) = (fl(b.ceil), fl(b.floor));
            let skies = f.ceilpic == sky && b.ceilpic == sky;
            let y0 = row(if skies { bc } else { fc });
            let y1 = row(ff).max(y0);
            e.flat(xu, t, y0, f, false);
            e.flat(xu, y1, bt, f, true);
            let (mut nt, mut nb) = (y0, y1);
            if !skies && b.ceil < f.ceil && sd.top != 0 {
                let y = row(bc).clamp(y0, y1);
                let top = if ln.flags & ML_DONTPEGTOP != 0 { fc } else { bc + th(sd.top) };
                e.wall(xu, y0, y, sd.top, u, top + yo, d, lt, &spl, 0);
                nt = y;
            }
            if b.floor > f.floor && sd.bottom != 0 {
                let y = row(bf).clamp(nt, y1);
                let top = if ln.flags & ML_DONTPEGBOTTOM != 0 { if skies { bc } else { fc } } else { bf };
                e.wall(xu, y, y1, sd.bottom, u, top + yo, d, lt, &spl, 2);
                nb = y;
            }
            if sd.mid != 0 {
                self.holes.push(Hole { col: xu, d, u, seg: k, light: lt });
            }
            if shut {
                nt = nb;
            }
            self.top[xu] = nt;
            self.bot[xu] = nb;
            if nt >= nb {
                self.open -= 1;
            }
        }
    }

    /// Middle textures of walls with a back sector.
    fn draw_holes(&mut self, e: &mut Env) {
        for h in self.holes.drain(..) {
            let sg = e.g.segs[h.seg];
            let sd = &e.g.sides[sg.side];
            let tx = e.g.res.textrans[sd.mid as usize];
            let t = &e.gfx.tex[tx as usize];
            let (f, b) = (&e.g.sectors[sg.front], &e.g.sectors[sg.back]);
            let top = fl(sd.yoff)
                + if e.g.lines[sg.line].flags & ML_DONTPEGBOTTOM != 0 { fl(f.floor.max(b.floor)) + t.h as f32 } else { fl(f.ceil.min(b.ceil)) };
            let row = |z: f32| ((MID - (z - e.cam.z) * P / h.d - 0.5).ceil().clamp(0.0, BH as f32)) as i32;
            let col = h.u & t.mask;
            for y in row(top)..row(top - t.h as f32) {
                let i = y as usize * BW + h.col;
                if e.b.z[i] <= h.d {
                    continue;
                }
                let z = e.cam.z - (y as f32 + 0.5 - MID) * h.d / P;
                let r = ((top - z) as i32).clamp(0, t.h - 1);
                let k = (r * t.w + col) as usize;
                if t.on[k] {
                    e.b.px[i] = e.gfx.colormap[h.light][t.px[k] as usize];
                    e.b.z[i] = h.d;
                    e.b.floor[i] = MAXINT;
                }
            }
        }
    }

    fn objects(&mut self, e: &mut Env, who: usize) {
        let me = e.g.players[who].mo;
        let mut v = vec![];
        for &s in &self.sectors {
            let mut m = e.g.sectors[s].things;
            while m != NONE {
                let o = &e.g.mo[m];
                let (d, side) = e.view(o.x, o.y);
                if d >= 4.0 && side.abs() <= 2.0 * d + 128.0 {
                    v.push((d, side, m, s));
                }
                m = o.snext;
            }
        }
        // shadows last, because they change what is behind them
        let shadow = |m: usize| e.g.mo[m].flags & MF_SHADOW != 0;
        v.sort_by(|a, b| shadow(a.2).cmp(&shadow(b.2)).then(b.0.total_cmp(&a.0)));
        for (d, side, m, s) in v {
            let o = &e.g.mo[m];
            let mut show = Show::Normal;
            if m == me {
                if e.cam.away < 24.0 {
                    continue;
                }
                show = if e.cam.away < 48.0 { Show::Half } else { Show::Never };
            }
            let from = angle_to(e.fx, e.fy, o.x, o.y);
            let q = (e.g.sectors[s].light as i32 >> 4) + e.extra;
            let scale = P / d;
            for l in pictures(e.g, e.gfx, o, from) {
                let light = if o.flags & MF_SHADOW != 0 {
                    None
                } else if e.fixed.is_some() {
                    e.fixed
                } else if l.full {
                    Some(0)
                } else {
                    Some(wall_light(None, q, d))
                };
                e.b.sprite(e.gfx, &l, o.flags, P + side * scale, MID - (fl(l.z) - e.cam.z) * scale, scale, d, light, show, NONE);
            }
        }
    }
}
