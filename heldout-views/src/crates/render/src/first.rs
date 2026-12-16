//! Chapter 09: the first person view, pixel by pixel.
use crate::tex::{at, flat, strips, Pic, Textures};
use doom_core::map::side_of_node;
use doom_core::math::*;
use doom_core::tables::*;
use doom_core::*;

const BELOW: u8 = 1;
const ABOVE: u8 = 2;
/// Limits of a column that aren't those of the stretch.
#[derive(Clone, Copy, PartialEq)]
enum Limit { Nothing, All, At(usize) }

struct Stretch {
    seg: u32,
    x1: i32,
    x2: i32,
    s1: i32,
    s2: i32,
    step: i32,
    hides: u8,
    /// heights for hiding below and above
    low: i32,
    high: i32,
    upper: Limit,
    lower: Limit,
    /// place of the texture columns of a wall with holes
    holes: Option<usize>,
}
struct Surface { height: i32, pic: i32, light: i32, min: i32, max: i32, top: [i16; 322], bottom: [i16; 322] }
struct Vis {
    x1: i32,
    x2: i32,
    gx: i32,
    gy: i32,
    gz: i32,
    gzt: i32,
    start: i32,
    scale: i32,
    xstep: i32,
    mid: i32,
    lump: i32,
    /// light table, −1 for a shadow
    table: i32,
    color: u32,
}
const FUZZ: &[u8; 50] = b"+-+-++-++-+++-+++----+--++++-+-++--++----++++-++-+";

pub struct First {
    // the size of the view (§2)
    pub blocks: i32,
    pub detail: i32,
    pub vw: i32,
    pub h: i32,
    pub left: i32,
    pub top: i32,
    w: i32,
    c: i32,
    m: i32,
    d: i32,
    toangle: Vec<u32>,
    tocol: Vec<i32>,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    walltable: [[u8; 48]; 16],
    floortable: [[u8; 128]; 16],
    fuzz: usize,
    // one picture
    vx: i32,
    vy: i32,
    vz: i32,
    va: u32,
    vsin: i32,
    vcos: i32,
    extra: i32,
    fixed: i32,
    closed: Vec<bool>,
    areas: i32,
    u: [i16; 320],
    l: [i16; 320],
    surfaces: Vec<Surface>,
    floor: Option<usize>,
    ceiling: Option<usize>,
    stretches: Vec<Stretch>,
    store: Vec<i16>,
    vis: Vec<Vis>,
    seen: Vec<bool>,
    /// only the marks "seen" are wanted (chapter 17 §17.1)
    pub marks_only: bool,
}
pub struct Target<'a> { pub g: &'a mut Game, pub t: &'a mut Textures, pub scr: &'a mut [u8], pub maps: &'a [u8] }

impl First {
    pub fn new() -> First {
        First {
            blocks: 0, detail: -1, vw: 320, h: 168, left: 0, top: 0, w: 320, c: 160, m: 84, d: 1, toangle: vec![], tocol: vec![], yslope: vec![], distscale: vec![],
            walltable: [[0; 48]; 16], floortable: [[0; 128]; 16], fuzz: 0, vx: 0, vy: 0, vz: 0, va: 0, vsin: 0, vcos: 0, extra: 0, fixed: 0, closed: vec![], areas: 2,
            u: [0; 320], l: [0; 320], surfaces: vec![], floor: None, ceiling: None, stretches: vec![], store: vec![], vis: vec![], seen: vec![], marks_only: false,
        }
    }
    /// §2 and §3.1
    pub fn set_size(&mut self, blocks: i32, detail: i32) {
        self.blocks = blocks;
        self.detail = detail;
        (self.vw, self.h) = match blocks { 11 => (320, 200), 10 => (320, 168), b => (b * 32, b * 168 / 10 & !7) };
        self.left = (320 - self.vw) / 2;
        self.top = if self.vw == 320 { 0 } else { (168 - self.h) / 2 };
        self.d = 1 + detail;
        self.w = self.vw / self.d;
        self.c = self.w / 2;
        self.m = self.h / 2;
        let f = fdiv(self.c << 16, TANGENT[3072]);
        self.tocol = TANGENT.iter().map(|&t| {
            if t > 2 * U { 0 } else if t < -2 * U { self.w } else { (((self.c << 16).wrapping_sub(fmul(t, f)).wrapping_add(65535)) >> 16).clamp(0, self.w) }
        }).collect();
        let mut i = 4095usize;
        self.toangle = (0..self.w).map(|x| {
            // the columns fall with the index
            while i < 4096 && self.tocol[i] <= x {
                i = i.wrapping_sub(1);
            }
            let r = i.wrapping_add(1);
            i = r;
            ((r as u32) << 19).wrapping_sub(ANG90)
        }).collect();
        self.yslope = (0..self.h).map(|y| fdiv(self.vw / 2 << 16, (((y - self.m) << 16).wrapping_add(U / 2)).wrapping_abs())).collect();
        self.distscale = self.toangle.iter().map(|&a| fdiv(U, cosine(a).wrapping_abs())).collect();
        for q in 0..16 {
            for j in 0..48 {
                self.walltable[q][j] = (60 - 4 * q as i32 - 160 * j as i32 / self.vw).clamp(0, 31) as u8;
            }
            for j in 0..128 {
                self.floortable[q][j] = (60 - 4 * q as i32 - 80 / (j as i32 + 1)).clamp(0, 31) as u8;
            }
        }
    }
    pub fn draw(&mut self, t: &mut Target) {
        let vp = t.g.viewplayer;
        let p = &t.g.players[vp];
        let o = &t.g.obj[p.mo];
        (self.vx, self.vy, self.vz, self.va) = (o.x, o.y, p.viewz, o.angle.wrapping_add(t.g.opt.turned));
        self.vsin = sine(self.va);
        self.vcos = cosine(self.va);
        self.extra = p.extralight;
        self.fixed = p.fixedcolormap;
        self.closed.clear();
        self.closed.resize(self.w as usize, false);
        self.areas = 2;
        self.u = [-1; 320];
        self.l = [self.h as i16; 320];
        self.surfaces.clear();
        self.stretches.clear();
        self.store.clear();
        self.vis.clear();
        self.seen.clear();
        self.seen.resize(t.g.sectors.len(), false);
        if t.g.nodes.is_empty() { self.subsector(t, 0) } else { self.node(t, t.g.nodes.len() as u32 - 1) }
        if self.marks_only {
            return;
        }
        if self.store.len() > 20480 {
            fatal("too many remembered columns");
        }
        self.draw_surfaces(t);
        self.draw_objects(t);
    }
    // ---- §5.1 ----
    fn node(&mut self, t: &mut Target, n: u32) {
        if n & 0x8000 != 0 {
            return self.subsector(t, (n & 0x7fff) as usize);
        }
        let nd = t.g.nodes[n as usize];
        let s = side_of_node(self.vx, self.vy, &nd);
        self.node(t, nd.child[s] as u32);
        if self.box_visible(&nd.bbox[s ^ 1]) {
            self.node(t, nd.child[s ^ 1] as u32);
        }
    }
    fn box_visible(&self, b: &[i32; 4]) -> bool {
        let (x, y) = (self.vx, self.vy);
        let bx = if x <= b[LEFT] { 0 } else if x < b[RIGHT] { 1 } else { 2 };
        let by = if y >= b[TOP] { 0 } else if y > b[BOTTOM] { 1 } else { 2 };
        let (l, r, t, bo) = (b[LEFT], b[RIGHT], b[TOP], b[BOTTOM]);
        let (x1, y1, x2, y2) = match (bx, by) {
            (1, 1) => return true,
            (0, 0) => (r, t, l, bo),
            (1, 0) => (r, t, l, t),
            (2, 0) => (r, bo, l, t),
            (0, 1) => (l, t, l, bo),
            (2, 1) => (r, bo, r, t),
            (0, 2) => (l, t, r, bo),
            (1, 2) => (l, bo, r, bo),
            _ => (l, bo, r, t),
        };
        let (a, b) = (point_to_angle(x, y, x1, y1), point_to_angle(x, y, x2, y2));
        if a.wrapping_sub(b) >= ANG180 {
            return true;
        }
        match self.columns(a, b) { Some((c1, c2)) => self.closed[c1 as usize..c2 as usize].iter().any(|c| !c), None => false }
    }
    /// Steps 2 to 5: columns from and up to, not including.
    fn columns(&self, b1: u32, b2: u32) -> Option<(i32, i32)> {
        const E: u32 = 0x2008_0000;
        let span = b1.wrapping_sub(b2);
        let mut l = b1.wrapping_sub(self.va);
        let mut r = b2.wrapping_sub(self.va);
        let k = l.wrapping_add(E);
        if k > 2 * E {
            if k - 2 * E >= span {
                return None;
            }
            l = E;
        }
        let k = E.wrapping_sub(r);
        if k > 2 * E {
            if k - 2 * E >= span {
                return None;
            }
            r = 0u32.wrapping_sub(E);
        }
        let x1 = self.tocol[(l.wrapping_add(ANG90) >> 19) as usize];
        let x2 = self.tocol[(r.wrapping_add(ANG90) >> 19) as usize];
        if x1 >= x2 { None } else { Some((x1, x2)) }
    }
    fn surface(&mut self, sky: i32, height: i32, pic: i32, light: i32) -> usize {
        let (height, light) = if pic == sky { (0, 0) } else { (height, light) };
        if let Some(i) = self.surfaces.iter().position(|s| s.height == height && s.pic == pic && s.light == light) {
            return i;
        }
        self.new_surface(height, pic, light)
    }
    fn new_surface(&mut self, height: i32, pic: i32, light: i32) -> usize {
        if self.surfaces.len() >= 128 {
            fatal("too many surfaces");
        }
        self.surfaces.push(Surface { height, pic, light, min: 320, max: -1, top: [i16::MAX; 322], bottom: [0; 322] });
        self.surfaces.len() - 1
    }
    fn check_surface(&mut self, i: usize, x1: i32, x2: i32) -> usize {
        let s = &mut self.surfaces[i];
        let (a, b) = (x1.max(s.min), x2.min(s.max));
        if a <= b && s.top[a as usize + 1..=b as usize + 1].iter().any(|&t| t != i16::MAX) {
            let (h, p, l) = (s.height, s.pic, s.light);
            let n = self.new_surface(h, p, l);
            self.surfaces[n].min = x1;
            self.surfaces[n].max = x2;
            return n;
        }
        s.min = s.min.min(x1);
        s.max = s.max.max(x2);
        i
    }
    fn subsector(&mut self, t: &mut Target, n: usize) {
        let ss = t.g.ssecs[n];
        let si = ss.sector as usize;
        let sec = t.g.sectors[si];
        let sky = t.g.res.sky_flat;
        if !self.marks_only {
            self.floor = if sec.floor < self.vz { Some(self.surface(sky, sec.floor, sec.floorpic, sec.light as i32)) } else { None };
            self.ceiling = if sec.ceil > self.vz || sec.ceilpic == sky { Some(self.surface(sky, sec.ceil, sec.ceilpic, sec.light as i32)) } else { None };
            if !self.seen[si] {
                self.seen[si] = true;
                let mut o = sec.things;
                while o != NIL {
                    self.object(t, o, sec.light as i32);
                    o = t.g.obj[o].snext;
                }
            }
        }
        for k in ss.first..ss.first + ss.num {
            self.piece(t, k, &sec);
        }
        if self.areas > 32 {
            fatal("too many closed areas");
        }
    }
    fn piece(&mut self, t: &mut Target, si: u32, front: &Sector) {
        let g = &*t.g;
        let seg = g.segs[si as usize];
        let (v1, v2) = (g.verts[seg.v1 as usize], g.verts[seg.v2 as usize]);
        let b1 = point_to_angle(self.vx, self.vy, v1.x, v1.y);
        let b2 = point_to_angle(self.vx, self.vy, v2.x, v2.y);
        if b1.wrapping_sub(b2) >= ANG180 {
            return;
        }
        let Some((x1, x2)) = self.columns(b1, b2) else { return };
        let back = back_sector(g, &seg);
        let mid = g.sides[seg.side as usize].mid;
        let solid = match &back {
            None => true,
            Some(b) => {
                if b.ceil <= front.floor || b.floor >= front.ceil {
                    true
                } else {
                    if b.ceil == front.ceil && b.floor == front.floor && b.ceilpic == front.ceilpic && b.floorpic == front.floorpic && b.light == front.light && mid == 0 {
                        return;
                    }
                    false
                }
            }
        };
        let mut x = x1;
        while x < x2 {
            if self.closed[x as usize] {
                x += 1;
                continue;
            }
            let a = x;
            while x < x2 && !self.closed[x as usize] {
                x += 1;
            }
            self.stretch(t, si, &seg, front, back.as_ref(), b1, v1, v2, a, x - 1);
        }
        if solid {
            // §15: closed areas that touch these columns
            let is = |x: i32| x < 0 || x >= self.w || self.closed[x as usize];
            let mut n = 0;
            let mut last = false;
            for x in x1 - 1..=x2 {
                let c = is(x);
                if c && !last {
                    n += 1;
                }
                last = c;
            }
            self.areas += match n { 0 => 1, 1 => 0, n => 2 - n };
            self.closed[x1 as usize..x2 as usize].fill(true);
        }
    }
    /// §5.2: the true scale in a column.
    fn true_scale(&self, x: i32, normal: u32, dist: i32) -> i32 {
        let a = self.toangle[x as usize];
        let g = ANG90.wrapping_add(self.va).wrapping_add(a).wrapping_sub(normal);
        let p = fmul(self.c << 16, sine(g)).wrapping_mul(self.d);
        let w = fmul(dist, sine(ANG90.wrapping_add(a)));
        if w > p >> 16 { fdiv(p, w).clamp(256, 64 * U) } else { 64 * U }
    }
    fn light(&self, sector_light: i32, add: i32) -> usize { ((sector_light >> 4) + self.extra + add).clamp(0, 15) as usize }

    #[allow(clippy::too_many_arguments)]
    fn stretch(&mut self, t: &mut Target, si: u32, seg: &Seg, front: &Sector, back: Option<&Sector>, b1: u32, v1: Vertex, v2: Vertex, x1: i32, x2: i32) {
        if self.stretches.len() >= 256 {
            return;
        }
        let line = t.g.lines[seg.line as usize];
        t.g.lines[seg.line as usize].flags |= ML_MAPPED;
        if self.marks_only {
            self.stretches.push(Stretch { seg: si, x1, x2, s1: 0, s2: 0, step: 0, hides: 0, low: 0, high: 0, upper: Limit::Nothing, lower: Limit::Nothing, holes: None });
            return;
        }
        let side = t.g.sides[seg.side as usize];
        let sky = t.g.res.sky_flat;
        // §5.2
        let n = seg.angle.wrapping_add(ANG90);
        let s = (n.wrapping_sub(b1) as i32).unsigned_abs().min(ANG90);
        let r = point_to_dist(v1.x.wrapping_sub(self.vx), v1.y.wrapping_sub(self.vy));
        let dist = fmul(r, sine(ANG90.wrapping_sub(s)));
        let s1 = self.true_scale(x1, n, dist);
        let (s2, step) = if x2 > x1 {
            let s2 = self.true_scale(x2, n, dist);
            (s2, s2.wrapping_sub(s1) / (x2 - x1))
        } else {
            (s1, 0)
        };
        let solid = back.is_none();
        let shut_low = back.is_some_and(|b| b.ceil <= front.floor);
        let shut_high = back.is_some_and(|b| b.floor >= front.ceil);
        // §9.1
        let mut hides = 0;
        let (mut low, mut high) = (0, 0);
        match back {
            None => {
                hides = BELOW | ABOVE;
                low = i32::MAX;
                high = i32::MIN;
            }
            Some(b) => {
                if front.floor > b.floor {
                    hides |= BELOW;
                    low = front.floor;
                } else if b.floor > self.vz {
                    hides |= BELOW;
                    low = i32::MAX;
                }
                if front.ceil < b.ceil {
                    hides |= ABOVE;
                    high = front.ceil;
                } else if b.ceil < self.vz {
                    hides |= ABOVE;
                    high = i32::MIN;
                }
                if shut_low {
                    hides |= BELOW;
                    low = i32::MAX;
                }
                if shut_high {
                    hides |= ABOVE;
                    high = i32::MIN;
                }
            }
        }
        // §5.3
        let mut ftop = front.ceil;
        if let Some(b) = back {
            if front.ceilpic == sky && b.ceilpic == sky {
                ftop = b.ceil;
            }
        }
        let shown = |g: &Game, n: i32| g.textrans[n as usize];
        let texh = |g: &Game, n: i32| g.res.textures[n as usize].height << 16;
        let (mut mark_c, mut mark_f);
        let (mut mid, mut upper, mut lower) = (0, 0, 0);
        let (mut tm, mut tu, mut tl) = (0i32, 0i32, 0i32);
        match back {
            None => {
                mark_c = true;
                mark_f = true;
                if side.mid != 0 {
                    mid = shown(t.g, side.mid);
                    tm = if line.flags & ML_DONTPEGBOTTOM != 0 { front.floor.wrapping_add(texh(t.g, side.mid)) } else { front.ceil }.wrapping_sub(self.vz).wrapping_add(side.yoff);
                }
            }
            Some(b) => {
                let shut = shut_low || shut_high;
                mark_c = shut || ftop != b.ceil || front.ceilpic != b.ceilpic || front.light != b.light;
                mark_f = shut || front.floor != b.floor || front.floorpic != b.floorpic || front.light != b.light;
                if b.ceil < ftop && side.top != 0 {
                    upper = shown(t.g, side.top);
                    tu = if line.flags & ML_DONTPEGTOP != 0 { ftop } else { b.ceil.wrapping_add(texh(t.g, side.top)) }.wrapping_sub(self.vz).wrapping_add(side.yoff);
                }
                if b.floor > front.floor && side.bottom != 0 {
                    lower = shown(t.g, side.bottom);
                    tl = if line.flags & ML_DONTPEGBOTTOM != 0 { ftop } else { b.floor }.wrapping_sub(self.vz).wrapping_add(side.yoff);
                }
            }
        }
        let has_upper = back.is_some_and(|b| b.ceil < ftop) && side.top != 0;
        let has_lower = back.is_some_and(|b| b.floor > front.floor) && side.bottom != 0;
        let holes = back.is_some() && side.mid != 0;
        if front.floor >= self.vz {
            mark_f = false;
        }
        if front.ceil <= self.vz && front.ceilpic != sky {
            mark_c = false;
        }
        for n in [mid, upper, lower] {
            if n != 0 {
                t.t.need(&t.g.wad, &t.g.res, n);
            }
        }
        let textured = mid != 0 || has_upper || has_lower || holes;
        // §5.5
        let mut o = fmul(r, sine(s));
        if n.wrapping_sub(b1) < ANG180 {
            o = o.wrapping_neg();
        }
        let o = o.wrapping_add(side.xoff).wrapping_add(seg.offset);
        let add = if v1.y == v2.y { -1 } else { (v1.x == v2.x) as i32 };
        let q = self.light(front.light as i32, add);
        // §5.3
        let edge = |h: i32| {
            let k = h.wrapping_sub(self.vz) >> 4;
            ((self.m << 12).wrapping_sub(fmul(k, s1)), fmul(step, k).wrapping_neg())
        };
        let (mut rtop, dtop) = edge(ftop);
        let (mut rbot, dbot) = edge(front.floor);
        let (mut rhigh, dhigh) = back.map_or((0, 0), |b| edge(b.ceil));
        let (mut rlow, dlow) = back.map_or((0, 0), |b| edge(b.floor));
        if mark_c {
            if let Some(c) = self.ceiling {
                self.ceiling = Some(self.check_surface(c, x1, x2));
            } else {
                mark_c = false;
            }
        }
        if mark_f {
            if let Some(c) = self.floor {
                self.floor = Some(self.check_surface(c, x1, x2));
            } else {
                mark_f = false;
            }
        }
        let hole_cols = holes.then(|| {
            let p = self.store.len();
            self.store.resize(p + (x2 - x1 + 1) as usize, 0);
            p
        });
        let va = self.va;
        let mut scale = s1;
        for x in x1..=x2 {
            let xi = x as usize;
            let (u, l) = (self.u[xi] as i32, self.l[xi] as i32);
            let a = (rtop.wrapping_add(4095) >> 12).max(u + 1);
            if mark_c {
                let (y1, y2) = (u + 1, (a - 1).min(l - 1));
                if y1 <= y2 {
                    let s = &mut self.surfaces[self.ceiling.unwrap()];
                    s.top[xi + 1] = y1 as i16;
                    s.bottom[xi + 1] = y2 as i16;
                }
            }
            let z = (rbot >> 12).min(l - 1);
            if mark_f {
                let (y1, y2) = ((z + 1).max(u + 1), l - 1);
                if y1 <= y2 {
                    let s = &mut self.surfaces[self.floor.unwrap()];
                    s.top[xi + 1] = y1 as i16;
                    s.bottom[xi + 1] = y2 as i16;
                }
            }
            let (mut col, mut table, mut v) = (0, 0, 0);
            if textured {
                let g = ANG90.wrapping_add(va).wrapping_add(self.toangle[xi]).wrapping_sub(n);
                col = o.wrapping_sub(fmul(tangent_entry((g >> 19) as usize), dist)) >> 16;
                let j = ((scale as u32) >> 12).min(47) as usize;
                table = if self.fixed != 0 { self.fixed as usize } else { self.walltable[q][j] as usize };
                v = (u32::MAX / (scale as u32).max(1)) as i32;
            }
            if solid {
                if mid != 0 {
                    self.wall_column(t, mid, x, col, a, z, tm, v, table);
                }
                // nothing is visible behind it
            } else {
                let mut nu = u;
                let mut nl = l;
                if has_upper {
                    let y = (rhigh >> 12).min(l - 1);
                    if y >= a {
                        self.wall_column(t, upper, x, col, a, y, tu, v, table);
                        nu = y;
                    } else {
                        nu = a - 1;
                    }
                } else if mark_c {
                    nu = a - 1;
                }
                nu = nu as i16 as i32;
                if has_lower {
                    let y = (rlow.wrapping_add(4095) >> 12).max(nu + 1);
                    if y <= z {
                        self.wall_column(t, lower, x, col, y, z, tl, v, table);
                        nl = y;
                    } else {
                        nl = z + 1;
                    }
                } else if mark_f {
                    nl = z + 1;
                }
                self.u[xi] = nu as i16;
                self.l[xi] = nl as i16;
            }
            if let Some(p) = hole_cols {
                self.store[p + (x - x1) as usize] = col as i16;
            }
            scale = scale.wrapping_add(step);
            rtop = rtop.wrapping_add(dtop);
            rbot = rbot.wrapping_add(dbot);
            rhigh = rhigh.wrapping_add(dhigh);
            rlow = rlow.wrapping_add(dlow);
        }
        // §9.1: the limits kept for what lies behind
        if holes {
            if hides & BELOW == 0 {
                hides |= BELOW;
                low = i32::MAX;
            }
            if hides & ABOVE == 0 {
                hides |= ABOVE;
                high = i32::MIN;
            }
        }
        let keep = |store: &mut Vec<i16>, src: &[i16; 320]| {
            let p = store.len();
            store.extend_from_slice(&src[x1 as usize..=x2 as usize]);
            Limit::At(p)
        };
        let upper = if solid || shut_high { Limit::Nothing } else if hides & ABOVE != 0 { keep(&mut self.store, &self.u) } else { Limit::All };
        let lower = if solid || shut_low { Limit::Nothing } else if hides & BELOW != 0 { keep(&mut self.store, &self.l) } else { Limit::All };
        self.stretches.push(Stretch { seg: si, x1, x2, s1, s2, step, hides, low, high, upper, lower, holes: hole_cols });
    }
    /// A column of a wall or the sky.
    fn wall_column(&self, t: &mut Target, tex: i32, x: i32, col: i32, y1: i32, y2: i32, top: i32, v: i32, table: usize) {
        if y1 > y2 {
            return;
        }
        if y1 < 0 || y2 >= 200 {
            fatal("a wall column leaves the screen");
        }
        let tx = t.t.get(tex);
        let src = &tx.wall[(col & tx.mask) as usize * 128..][..128];
        let map = &t.maps[table * 256..][..256];
        let mut f = top.wrapping_add((y1 - self.m).wrapping_mul(v));
        let sx = (self.left + x * self.d) as usize;
        let mut p = (self.top + y1) as usize * 320 + sx;
        for _ in y1..=y2 {
            let c = map[src[(f >> 16 & 127) as usize] as usize];
            if let Some(d) = t.scr.get_mut(p) {
                *d = c;
            }
            if self.d == 2 {
                t.scr[p + 1] = c;
            }
            p += 320;
            f = f.wrapping_add(v);
        }
    }
    // ---- §6 ----
    fn draw_surfaces(&mut self, t: &mut Target) {
        let sky = t.g.res.sky_flat;
        for k in 0..self.surfaces.len() {
            let s = &self.surfaces[k];
            if s.min > s.max {
                continue;
            }
            let (min, max) = (s.min, s.max);
            if s.pic == sky {
                let tex = t.g.textrans[t.g.sky as usize];
                t.t.need(&t.g.wad, &t.g.res, tex);
                let v = ((320 << 16) / self.w) / self.d;
                for x in min..=max {
                    let (a, b) = (s.top[x as usize + 1], s.bottom[x as usize + 1]);
                    if a != i16::MAX {
                        let col = (self.va.wrapping_add(self.toangle[x as usize]) >> 22) as i32;
                        self.wall_column(t, tex, x, col, a as i32, b as i32, 100 * U, v, 0);
                    }
                }
                continue;
            }
            let fl = flat(&t.g.wad, &t.g.res, t.g.flattrans.get(s.pic as usize).copied().unwrap_or(s.pic));
            let q = self.light(s.light, 0);
            let h = s.height.wrapping_sub(self.vz).wrapping_abs();
            let mut start = [0i32; 200];
            let none = (i16::MAX, 0i16);
            let get = |x: i32| if x < min || x > max { none } else { (s.top[x as usize + 1], s.bottom[x as usize + 1]) };
            let mut old = none;
            for x in min..=max + 1 {
                let new = get(x);
                // rows that end here, then rows that begin here
                for y in old.0 as i32..=old.1 as i32 {
                    if y < new.0 as i32 || y > new.1 as i32 {
                        self.run(t.scr, fl, t.maps, h, q, y, start[y as usize], x - 1);
                    }
                }
                for y in new.0 as i32..=new.1 as i32 {
                    if y < old.0 as i32 || y > old.1 as i32 {
                        start[y as usize] = x;
                    }
                }
                old = new;
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn run(&self, scr: &mut [u8], fl: &[u8], maps: &[u8], h: i32, q: usize, y: i32, x1: i32, x2: i32) {
        let dist = fmul(h, self.yslope[y as usize]);
        let a90 = self.va.wrapping_sub(ANG90);
        let cf = self.c << 16;
        let dx = fmul(dist, fdiv(cosine(a90), cf));
        let dy = fmul(dist, fdiv(sine(a90), cf).wrapping_neg());
        let l = fmul(dist, self.distscale[x1 as usize]);
        let a = self.va.wrapping_add(self.toangle[x1 as usize]);
        let px = self.vx.wrapping_add(fmul(cosine(a), l));
        let py = self.vy.wrapping_neg().wrapping_sub(fmul(sine(a), l));
        let pack = |a: i32, b: i32| ((a as u32) << 10 & 0xffff_0000) | ((b as u32) >> 6 & 0xffff);
        let mut n = pack(px, py);
        let st = pack(dx, dy);
        let table = if self.fixed != 0 { self.fixed as usize } else { self.floortable[q][((dist as u32) >> 20).min(127) as usize] as usize };
        let map = &maps[table * 256..][..256];
        let row = (self.top + y) as usize * 320 + self.left as usize;
        for x in x1..=x2 {
            let c = map[fl[((n >> 4 & 0xfc0) | n >> 26) as usize] as usize];
            if self.d == 1 {
                scr[row + x as usize] = c;
            } else {
                scr[row + 2 * x as usize] = c;
                scr[row + 2 * x as usize + 1] = c;
            }
            n = n.wrapping_add(st);
        }
    }
    // ---- §8 ----
    fn object(&mut self, t: &Target, id: Id, light: i32) {
        let o = &t.g.obj[id];
        let (ox, oy) = (o.x.wrapping_sub(self.vx), o.y.wrapping_sub(self.vy));
        let depth = fmul(ox, self.vcos).wrapping_add(fmul(oy, self.vsin));
        if depth < 4 * U {
            return;
        }
        let a = fdiv(self.c << 16, depth);
        let q = fmul(ox, self.vsin).wrapping_sub(fmul(oy, self.vcos));
        if q.wrapping_abs() > depth.wrapping_shl(2) {
            return;
        }
        let f = sprite_frame(t.g, o.sprite, o.frame);
        let rot = if f.rotate { (point_to_angle(self.vx, self.vy, o.x, o.y).wrapping_sub(o.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize } else { 0 };
        let (lump, flip) = (f.lump[rot], f.flip[rot]);
        let pic = Pic::new(t.g.wad.data(lump as usize));
        let cf = self.c << 16;
        let q = q.wrapping_sub(pic.left << 16);
        let x1 = cf.wrapping_add(fmul(q, a)) >> 16;
        if x1 > self.w {
            return;
        }
        let x2 = (cf.wrapping_add(fmul(q.wrapping_add(pic.w << 16), a)) >> 16) - 1;
        if x2 < 0 || self.vis.len() >= 128 {
            return;
        }
        let i = fdiv(U, a);
        let cx1 = x1.max(0);
        let (mut start, step) = if flip { ((pic.w << 16) - 1, i.wrapping_neg()) } else { (0, i) };
        start = start.wrapping_add(step.wrapping_mul(cx1 - x1));
        let scale = a.wrapping_mul(self.d);
        let gzt = o.z.wrapping_add(pic.top << 16);
        let table = if o.flags & MF_SHADOWED != 0 {
            -1
        } else if self.fixed != 0 {
            self.fixed
        } else if o.frame & 32768 != 0 {
            0
        } else {
            // the index is limited from above only, as a positive scale allows
            self.walltable[self.light(light, 0)][(scale >> 12).clamp(0, 47) as usize] as i32
        };
        self.vis.push(Vis { x1: cx1, x2: x2.min(self.w - 1), gx: o.x, gy: o.y, gz: o.z, gzt, start, scale, xstep: step, mid: gzt.wrapping_sub(self.vz), lump, table, color: o.flags >> 26 & 3 });
    }
    // ---- §9, §10 ----
    fn draw_objects(&mut self, t: &mut Target) {
        let mut order: Vec<usize> = (0..self.vis.len()).collect();
        order.sort_by_key(|&i| self.vis[i].scale);
        for i in order {
            self.draw_object(t, i);
        }
        for k in (0..self.stretches.len()).rev() {
            if self.stretches[k].holes.is_some() {
                let (a, b) = (self.stretches[k].x1, self.stretches[k].x2);
                self.draw_holes(t, k, a, b);
            }
        }
        if t.g.opt.turned == 0 {
            self.draw_weapon(t);
        }
    }
    fn draw_object(&mut self, t: &mut Target, i: usize) {
        let v = &self.vis[i];
        let (x1, x2, scale, gx, gy, gz, gzt) = (v.x1, v.x2, v.scale, v.gx, v.gy, v.gz, v.gzt);
        let mut up = [-2i16; 320];
        let mut lo = [-2i16; 320];
        for k in (0..self.stretches.len()).rev() {
            let s = &self.stretches[k];
            if s.x1 > x2 || s.x2 < x1 || (s.hides == 0 && s.holes.is_none()) {
                continue;
            }
            let (a, b) = (s.x1.max(x1), s.x2.min(x2));
            let (big, small) = (s.s1.max(s.s2), s.s1.min(s.s2));
            if big < scale || (small < scale && !self.on_back(t.g, gx, gy, s.seg)) {
                if s.holes.is_some() {
                    self.draw_holes(t, k, a, b);
                }
                continue;
            }
            let mut hides = s.hides;
            if gz >= s.low {
                hides &= !BELOW;
            }
            if gzt <= s.high {
                hides &= !ABOVE;
            }
            for x in a..=b {
                let xi = x as usize;
                if hides & BELOW != 0 && lo[xi] == -2 {
                    lo[xi] = match s.lower { Limit::Nothing => -1, Limit::All => self.h as i16, Limit::At(p) => self.store[p + (x - s.x1) as usize] };
                }
                if hides & ABOVE != 0 && up[xi] == -2 {
                    up[xi] = match s.upper { Limit::Nothing => self.h as i16, Limit::All => -1, Limit::At(p) => self.store[p + (x - s.x1) as usize] };
                }
            }
        }
        for x in x1..=x2 {
            let xi = x as usize;
            if up[xi] == -2 {
                up[xi] = -1;
            }
            if lo[xi] == -2 {
                lo[xi] = self.h as i16;
            }
        }
        self.draw_vis(t, i, &up, &lo);
    }
    fn on_back(&self, g: &Game, x: i32, y: i32, seg: u32) -> bool {
        let s = &g.segs[seg as usize];
        let (a, b) = (g.verts[s.v1 as usize], g.verts[s.v2 as usize]);
        let n = Node { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y), bbox: [[0; 4]; 2], child: [0; 2] };
        side_of_node(x, y, &n) == 1
    }
    fn draw_vis(&mut self, t: &mut Target, i: usize, up: &[i16; 320], lo: &[i16; 320]) {
        let v = &self.vis[i];
        let (table, color) = (v.table, v.color);
        let step = (v.xstep.wrapping_abs()) >> (self.d - 1);
        let (scale, mid, xstep) = (v.scale, v.mid, v.xstep);
        let wad = std::mem::take(&mut t.g.wad);
        {
            let pic = Pic::new(wad.data(v.lump as usize));
            let mut f = v.start;
            for x in v.x1..=v.x2 {
                let c = f >> 16;
                if c < 0 || c >= pic.w {
                    fatal("a sprite column doesn't exist");
                }
                let ps = PostSet { x, scale, mid, v: step, up: up[x as usize] as i32, lo: lo[x as usize] as i32, table, color };
                strips(pic.d, pic.col(c), |row, p, n| {
                    Self::strip(self.m, self.h, self.left, self.top, self.d, &mut self.fuzz, t.scr, t.maps, pic.d, &ps, row, p, n);
                });
                f = f.wrapping_add(xstep);
            }
        }
        t.g.wad = wad;
    }
    /// §8.3 and §12
    #[allow(clippy::too_many_arguments)]
    fn strip(m: i32, h: i32, left: i32, top: i32, d: i32, fuzz: &mut usize, scr: &mut [u8], maps: &[u8], data: &[u8], s: &PostSet, row: i32, p: usize, n: usize) {
        let e = (m << 16).wrapping_sub(fmul(s.mid, s.scale)).wrapping_add(s.scale.wrapping_mul(row));
        let e2 = e.wrapping_add(s.scale.wrapping_mul(n as i32));
        let mut y1 = e.wrapping_add(65535) >> 16;
        let mut y2 = e2.wrapping_sub(1) >> 16;
        if y2 >= s.lo {
            y2 = s.lo - 1;
        }
        if y1 <= s.up {
            y1 = s.up + 1;
        }
        if y1 > y2 {
            return;
        }
        let sx = (left + s.x * d) as usize;
        if s.table < 0 {
            let y1 = y1.max(1);
            let y2 = y2.min(h - 2);
            let map = &maps[6 * 256..][..256];
            for y in y1..=y2 {
                let q = (top + y) as usize * 320 + sx;
                for q in q..q + d as usize {
                    let from = if FUZZ[*fuzz] == b'+' { q + 320 } else { q.wrapping_sub(320) };
                    scr[q] = map[at(scr, from as i64) as usize];
                }
                *fuzz = (*fuzz + 1) % 50;
            }
            return;
        }
        if y1 < 0 || y2 >= 200 {
            fatal("a sprite column leaves the screen");
        }
        let map = &maps[s.table as usize * 256..][..256];
        let mut f = s.mid.wrapping_sub(row << 16).wrapping_add((y1 - m).wrapping_mul(s.v));
        let to = [0x70, 0x60, 0x40, 0x20][s.color as usize];
        for y in y1..=y2 {
            let k = if s.color != 0 { f >> 16 } else { f >> 16 & 127 };
            let mut c = at(data, p as i64 + k as i64);
            if s.color != 0 && c & 0xf0 == 0x70 {
                c = to | (c & 15);
            }
            let c = map[c as usize];
            let q = (top + y) as usize * 320 + sx;
            if let Some(d) = scr.get_mut(q) {
                *d = c;
            }
            if d == 2 {
                scr[q + 1] = c;
            }
            f = f.wrapping_add(s.v);
        }
    }
    fn draw_holes(&mut self, t: &mut Target, k: usize, a: i32, b: i32) {
        let s = &self.stretches[k];
        let g = &*t.g;
        let seg = g.segs[s.seg as usize];
        let front = g.sectors[seg.front as usize];
        let Some(back) = back_sector(g, &seg) else { return };
        let side = g.sides[seg.side as usize];
        let line = &g.lines[seg.line as usize];
        let tex = g.textrans[side.mid as usize];
        let (v1, v2) = (g.verts[seg.v1 as usize], g.verts[seg.v2 as usize]);
        let add = if v1.y == v2.y { -1 } else { (v1.x == v2.x) as i32 };
        let q = self.light(front.light as i32, add);
        let mid = if line.flags & ML_DONTPEGBOTTOM != 0 { front.floor.max(back.floor).wrapping_add(g.res.textures[tex as usize].height << 16) } else { front.ceil.min(back.ceil) }
            .wrapping_sub(self.vz).wrapping_add(side.yoff);
        t.t.need(&g.wad, &g.res, tex);
        let tx = t.t.get(tex);
        let p = s.holes.unwrap();
        for x in a..=b {
            let xi = (x - s.x1) as usize;
            let col = self.store[p + xi];
            if col == i16::MAX {
                continue;
            }
            self.store[p + xi] = i16::MAX;
            let s = &self.stretches[k];
            let scale = s.s1.wrapping_add((x - s.x1).wrapping_mul(s.step));
            let table = if self.fixed != 0 { self.fixed } else { self.walltable[q][((scale as u32) >> 12).min(47) as usize] as i32 };
            let lim = |l: Limit, none: i32, all: i32| match l { Limit::Nothing => none, Limit::All => all, Limit::At(p) => self.store[p + xi] as i32 };
            let ps = PostSet { x, scale, mid, v: (u32::MAX / (scale as u32).max(1)) as i32, up: lim(s.upper, self.h, -1), lo: lim(s.lower, -1, self.h), table, color: 0 };
            tx.holes(&g.wad, col as i32, |d, row, p, n| {
                Self::strip(self.m, self.h, self.left, self.top, self.d, &mut self.fuzz, t.scr, t.maps, d, &ps, row, p, n);
            });
        }
    }
    // ---- §11 ----
    fn draw_weapon(&mut self, t: &mut Target) {
        let p = &t.g.players[t.g.viewplayer];
        let light = t.g.sectors[t.g.obj[p.mo].sector as usize].light as i32;
        let inv = p.powers[PW_INVIS];
        let up = [-1i16; 320];
        let lo = [self.h as i16; 320];
        for s in p.psp {
            if s.state == 0 {
                continue;
            }
            let st = t.g.states[s.state as usize];
            let f = sprite_frame(t.g, st.sprite, st.frame);
            let (lump, flip) = (f.lump[0], f.flip[0]);
            let pic = Pic::new(t.g.wad.data(lump as usize));
            let a = (self.w << 16) / 320;
            let i = (320 << 16) / self.w;
            let cf = self.c << 16;
            let q = s.x.wrapping_sub(160 * U).wrapping_sub(pic.left << 16);
            let x1 = cf.wrapping_add(fmul(q, a)) >> 16;
            let x2 = (cf.wrapping_add(fmul(q.wrapping_add(pic.w << 16), a)) >> 16) - 1;
            if x1 > self.w || x2 < 0 {
                continue;
            }
            let cx1 = x1.max(0);
            let (start, step) = if flip { ((pic.w << 16) - 1, -i) } else { (0, i) };
            let table = if inv > 128 || inv & 8 != 0 {
                -1
            } else if self.fixed != 0 {
                self.fixed
            } else if st.frame & 32768 != 0 {
                0
            } else {
                self.walltable[self.light(light, 0)][47] as i32
            };
            let mid = (100 * U + U / 2).wrapping_sub(s.y.wrapping_sub(pic.top << 16));
            self.vis.push(Vis { x1: cx1, x2: x2.min(self.w - 1), gx: 0, gy: 0, gz: 0, gzt: 0, start: start + step * (cx1 - x1), scale: a * self.d, xstep: step, mid, lump, table, color: 0 });
            self.draw_vis(t, self.vis.len() - 1, &up, &lo);
        }
    }
}
struct PostSet { x: i32, scale: i32, mid: i32, v: i32, up: i32, lo: i32, table: i32, color: u32 }

pub fn sprite_frame(g: &Game, sprite: i32, frame: i32) -> &doom_core::res::SprFrame {
    g.res.sprites.get(sprite as usize).and_then(|s| s.get((frame & 0x7fff) as usize)).unwrap_or_else(|| fatal(format!("sprite {sprite} has no picture {}", frame & 0x7fff)))
}
/// Chapter 03 §2.5
pub fn back_sector(g: &Game, seg: &Seg) -> Option<Sector> {
    match seg.back {
        -1 => None,
        -2 => Some(Sector { floor: 1675863, ceil: 7341812, floorpic: 0, ceilpic: 0, light: 0, special: 0, tag: 0, ..g.sectors[seg.front as usize] }),
        b => Some(g.sectors[b as usize]),
    }
}
