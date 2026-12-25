//! View 0: the first-person picture, exactly as chapter 09 describes it, with the paint of the variant.
use super::gfx::Gfx;
use super::look::{paintwork, strip_side, strips, Strip, Coat, Look, Paintwork};
use crate::game::*;

const E16: i32 = 65536;

pub struct Size {
    /// width and height on the screen, left column, top row
    pub vw: i32,
    pub vh: i32,
    pub left: i32,
    pub top: i32,
    pub d: i32,
    /// columns, middle column, middle row
    pub w: i32,
    pub c: i32,
    pub m: i32,
}

impl Size {
    pub fn new(blocks: i32, low: bool) -> Size {
        let (vw, vh) = match blocks {
            11 => (320, 200),
            10 => (320, 168),
            b => (b * 32, (b * 168 / 10) & !7),
        };
        let d = if low { 2 } else { 1 };
        let top = if vw == 320 { 0 } else { (168 - vh) / 2 };
        Size { vw, vh, left: (320 - vw) / 2, top, d, w: vw / d, c: vw / d / 2, m: vh / 2 }
    }
}

struct Plane {
    height: i32,
    pic: i32,
    light: i32,
    minx: i32,
    maxx: i32,
    top: Vec<u16>,
    bottom: Vec<u16>,
}

struct DrawSeg {
    seg: usize,
    x1: i32,
    x2: i32,
    s1: i32,
    s2: i32,
    step: i32,
    /// 0 none, 1 hides below, 2 above, 3 both
    sil: u8,
    bsil: i32,
    tsil: i32,
    top: Vec<i16>,
    bottom: Vec<i16>,
    masked: Option<Vec<i16>>,
}

struct Vis {
    x1: i32,
    x2: i32,
    gx: i32,
    gy: i32,
    gz: i32,
    gzt: i32,
    startfrac: i32,
    scale: i32,
    xiscale: i32,
    texmid: i32,
    lump: u32,
    flags: u32,
    /// None: a shadow
    cmap: Option<usize>,
    work: Paintwork,
}

pub struct First {
    pub size: Size,
    to_x: Vec<i32>,
    to_angle: Vec<u32>,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    clip: u32,
    fuzz: usize,
    planes: Vec<Plane>,
    segs: Vec<DrawSeg>,
    vis: Vec<Vis>,
    solid: Vec<(i32, i32)>,
    solidcount: i32,
    ceilclip: Vec<i16>,
    floorclip: Vec<i16>,
    seen_sector: Vec<u32>,
    frame: u32,
    // the eye
    x: i32,
    y: i32,
    z: i32,
    angle: u32,
    extra: i32,
    fixed: Option<usize>,
    /// wall splats by line
    splats: std::collections::HashMap<usize, Vec<usize>>,
    /// only mark lines as seen, draw nothing
    dry: bool,
    pub marked: Vec<usize>,
}

const FUZZ: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1, 1, 1,
    1, 1, -1, 1, 1, -1, 1,
];

/// What is drawn with: the screen (320 wide) and the data.
pub struct Ctx<'a> {
    pub px: &'a mut [u8],
    pub gfx: &'a Gfx,
    pub look: &'a Look,
    pub g: &'a Game,
}

fn dist_to(dx: i32, dy: i32) -> i32 {
    let (mut dx, mut dy) = (dx.wrapping_abs(), dy.wrapping_abs());
    if dy > dx {
        std::mem::swap(&mut dx, &mut dy);
    }
    if dx == 0 {
        return 0;
    }
    let a = tables::ARCTAN[(fdiv(dy, dx) >> 5) as usize].wrapping_add(ANG90);
    fdiv(dx, sin(a))
}

impl First {
    pub fn new(size: Size) -> First {
        let (w, c) = (size.w, size.c);
        let f = fdiv(c << 16, tables::TANGENT[3072]);
        let to_x: Vec<i32> = (0..4096)
            .map(|i| {
                let t = tables::TANGENT[i];
                if t > 2 * E16 {
                    0
                } else if t < -2 * E16 {
                    w
                } else {
                    (((c << 16) - fmul(t, f) + E16 - 1) >> 16).clamp(0, w)
                }
            })
            .collect();
        let to_angle: Vec<u32> = (0..=w)
            .map(|x| {
                let i = to_x.iter().position(|&v| v <= x).unwrap_or(4095) as u32;
                (i << 19).wrapping_sub(ANG90)
            })
            .collect();
        let yslope = (0..size.vh)
            .map(|y| fdiv((size.vw / 2) << 16, (((y - size.m) << 16) + E16 / 2).abs()))
            .collect();
        let distscale = (0..w as usize).map(|x| fdiv(E16, cos(to_angle[x]).abs())).collect();
        First {
            clip: to_angle[0],
            size,
            to_x,
            to_angle,
            yslope,
            distscale,
            fuzz: 0,
            planes: vec![],
            segs: vec![],
            vis: vec![],
            solid: vec![],
            solidcount: 0,
            ceilclip: vec![],
            floorclip: vec![],
            seen_sector: vec![],
            frame: 0,
            x: 0,
            y: 0,
            z: 0,
            angle: 0,
            extra: 0,
            fixed: None,
            splats: Default::default(),
            dry: false,
            marked: vec![],
        }
    }
    pub fn keep_fuzz(&mut self, old: &First) {
        self.fuzz = old.fuzz;
    }

    fn light(&self, q: i32, scale: i32) -> usize {
        if let Some(f) = self.fixed {
            return f;
        }
        let q = q.clamp(0, 15);
        let j = ((scale as u32) >> 12).min(47) as i32;
        (60 - 4 * q - 160 * j / self.size.vw).clamp(0, 31) as usize
    }

    /// Draws the view of player `n`. With `dry` only the lines are marked that would be seen.
    pub fn render(&mut self, c: &mut Ctx, n: usize, eye: i32, weapon: bool, dry: bool) {
        let p = &c.g.players[n];
        let o = &c.g.mo[p.mo];
        self.x = o.x;
        self.y = o.y;
        self.z = eye;
        self.angle = o.angle;
        self.extra = p.extralight;
        self.fixed = (p.fixedcolormap != 0).then_some(p.fixedcolormap as usize);
        self.dry = dry;
        self.marked.clear();
        self.planes.clear();
        self.segs.clear();
        self.vis.clear();
        self.solid = vec![(i32::MIN, -1), (self.size.w, i32::MAX)];
        self.solidcount = 2;
        self.ceilclip = vec![-1; self.size.w as usize];
        self.floorclip = vec![self.size.vh as i16; self.size.w as usize];
        self.frame += 1;
        self.seen_sector.resize(c.g.sectors.len(), 0);
        self.splats.clear();
        for (i, s) in c.g.paint.wall.iter().enumerate() {
            self.splats.entry(s.line).or_default().push(i);
        }
        self.node(c, c.g.nodes.len() as i32 - 1);
        if dry {
            return;
        }
        for i in 0..self.planes.len() {
            self.draw_plane(c, i);
        }
        self.draw_sprites(c);
        for i in (0..self.segs.len()).rev() {
            if self.segs[i].masked.is_some() {
                let (a, b) = (self.segs[i].x1, self.segs[i].x2);
                self.masked_range(c, i, a, b);
            }
        }
        if weapon {
            self.draw_weapon(c, n);
        }
    }

    fn node(&mut self, c: &mut Ctx, i: i32) {
        if i < 0 {
            return self.subsector(c, 0);
        }
        let n = c.g.nodes[i as usize];
        let side = Game::node_side(self.x, self.y, n.x, n.y, n.dx, n.dy);
        for s in [side, side ^ 1] {
            if s != side && !self.box_visible(&n.bbox[s]) {
                return;
            }
            let ch = n.child[s];
            if ch & 0x8000 != 0 {
                self.subsector(c, (ch & 0x7FFF) as usize);
            } else {
                self.node(c, ch as i32);
            }
        }
    }

    /// Columns between two angles as seen from the eye.
    fn columns(&self, b1: u32, b2: u32) -> Option<(i32, i32)> {
        let span = b1.wrapping_sub(b2);
        if span >= ANG180 {
            return None;
        }
        let (mut l, mut r) = (b1.wrapping_sub(self.angle), b2.wrapping_sub(self.angle));
        let e = self.clip;
        let t = l.wrapping_add(e);
        if t > e.wrapping_mul(2) {
            if t.wrapping_sub(e.wrapping_mul(2)) >= span {
                return None;
            }
            l = e;
        }
        let t = e.wrapping_sub(r);
        if t > e.wrapping_mul(2) {
            if t.wrapping_sub(e.wrapping_mul(2)) >= span {
                return None;
            }
            r = 0u32.wrapping_sub(e);
        }
        let x1 = self.to_x[fine(l.wrapping_add(ANG90))];
        let x2 = self.to_x[fine(r.wrapping_add(ANG90))];
        (x1 != x2).then_some((x1, x2 - 1))
    }

    fn box_visible(&self, b: &[i32; 4]) -> bool {
        let bx = if self.x <= b[LEFT] { 0 } else if self.x < b[RIGHT] { 1 } else { 2 };
        let by = if self.y >= b[TOP] { 0 } else if self.y > b[BOTTOM] { 1 } else { 2 };
        let (nw, ne, sw, se) = ((b[LEFT], b[TOP]), (b[RIGHT], b[TOP]), (b[LEFT], b[BOTTOM]), (b[RIGHT], b[BOTTOM]));
        let (p, q) = match (by, bx) {
            (0, 0) => (ne, sw),
            (0, 1) => (ne, nw),
            (0, 2) => (se, nw),
            (1, 0) => (nw, sw),
            (1, 1) => return true,
            (1, 2) => (se, ne),
            (2, 0) => (nw, se),
            (2, 1) => (sw, se),
            _ => (sw, ne),
        };
        let (b1, b2) = (angle_to(self.x, self.y, p.0, p.1), angle_to(self.x, self.y, q.0, q.1));
        if b1.wrapping_sub(b2) >= ANG180 {
            return true;
        }
        let Some((a, z)) = self.columns(b1, b2) else { return false };
        !self.solid.iter().any(|s| a >= s.0 && z <= s.1)
    }

    fn find_plane(&mut self, c: &Ctx, height: i32, pic: i32, light: i32) -> usize {
        let (h, l) = if pic == c.g.res.skyflat { (0, 0) } else { (height, light) };
        if let Some(i) = self.planes.iter().position(|p| p.height == h && p.pic == pic && p.light == l) {
            return i;
        }
        self.new_plane(h, pic, l)
    }
    fn new_plane(&mut self, height: i32, pic: i32, light: i32) -> usize {
        // the original has room for 128; here there is enough
        let w = self.size.w as usize;
        self.planes.push(Plane { height, pic, light, minx: self.size.w, maxx: -1, top: vec![0xFFFF; w + 2], bottom: vec![0; w + 2] });
        self.planes.len() - 1
    }
    fn check_plane(&mut self, i: usize, a: i32, z: i32) -> usize {
        let p = &self.planes[i];
        let (lo, hi) = (a.max(p.minx), z.min(p.maxx));
        if (lo..=hi).any(|x| p.top[x as usize + 1] != 0xFFFF) {
            let j = self.new_plane(p.height, p.pic, p.light);
            self.planes[j].minx = a;
            self.planes[j].maxx = z;
            return j;
        }
        let p = &mut self.planes[i];
        p.minx = p.minx.min(a);
        p.maxx = p.maxx.max(z);
        i
    }

    fn subsector(&mut self, c: &mut Ctx, i: usize) {
        let ss = c.g.ssecs[i];
        let s = &c.g.sectors[ss.sector];
        let sky = c.g.res.skyflat;
        let mut fl = (s.floor < self.z).then(|| self.find_plane(c, s.floor, s.floorpic, s.light as i32));
        let mut ce = (s.ceil > self.z || s.ceilpic == sky).then(|| self.find_plane(c, s.ceil, s.ceilpic, s.light as i32));
        if self.seen_sector[ss.sector] != self.frame {
            self.seen_sector[ss.sector] = self.frame;
            if !self.dry {
                self.add_sprites(c, ss.sector);
            }
        }
        for k in ss.first..ss.first + ss.count {
            self.add_line(c, k, ss.sector, &mut fl, &mut ce);
        }
    }

    fn add_line(&mut self, c: &mut Ctx, k: usize, front: usize, fl: &mut Option<usize>, ce: &mut Option<usize>) {
        let sg = c.g.segs[k];
        let b1 = angle_to(self.x, self.y, sg.x1, sg.y1);
        let b2 = angle_to(self.x, self.y, sg.x2, sg.y2);
        let Some((x1, x2)) = self.columns(b1, b2) else { return };
        let f = &c.g.sectors[front];
        let mut solid = sg.back == NONE;
        if !solid {
            let b = &c.g.sectors[sg.back];
            solid = b.ceil <= f.floor || b.floor >= f.ceil;
            if !solid && b.ceil == f.ceil && b.floor == f.floor && b.ceilpic == f.ceilpic && b.floorpic == f.floorpic && b.light == f.light && c.g.sides[sg.side].mid == 0 {
                return;
            }
        }
        // stretches: the columns that aren't closed yet
        let mut x = x1;
        for j in 0..self.solid.len() {
            let (a, z) = self.solid[j];
            if z < x {
                continue;
            }
            if a > x2 {
                break;
            }
            if a > x {
                self.stretch(c, k, front, b1, x, a - 1, fl, ce);
            }
            x = z.saturating_add(1);
            if x > x2 {
                break;
            }
        }
        if x <= x2 {
            self.stretch(c, k, front, b1, x, x2, fl, ce);
        }
        if solid {
            let i = self.solid.iter().position(|s| s.1 >= x1 - 1).unwrap();
            let mut j = i;
            let (mut a, mut z) = (x1, x2);
            while j < self.solid.len() && self.solid[j].0 <= x2 + 1 {
                a = a.min(self.solid[j].0);
                z = z.max(self.solid[j].1);
                j += 1;
            }
            self.solidcount += if j == i { 1 } else { 1 - (j - i) as i32 };
            self.solid.splice(i..j, [(a, z)]);
        }
    }

    fn scale_at(&self, x: i32, normal: u32, dist: i32) -> i32 {
        let va = self.angle.wrapping_add(self.to_angle[x as usize]);
        let a = ANG90.wrapping_add(va).wrapping_sub(normal);
        let b = ANG90.wrapping_add(self.to_angle[x as usize]);
        let num = fmul(self.size.c << 16, sin(a)).wrapping_mul(self.size.d);
        let den = fmul(dist, sin(b));
        if den > num >> 16 { fdiv(num, den).clamp(256, 64 * E16) } else { 64 * E16 }
    }

    fn stretch(&mut self, c: &mut Ctx, k: usize, front: usize, b1: u32, x1: i32, x2: i32, fl: &mut Option<usize>, ce: &mut Option<usize>) {
        if self.segs.len() >= 256 {
            return;
        }
        let g = c.g;
        let sg = g.segs[k];
        self.marked.push(sg.line);
        let ln = &g.lines[sg.line];
        let sd = &g.sides[sg.side];
        let f = &g.sectors[front];
        let normal = sg.angle.wrapping_add(ANG90);
        let off = (normal.wrapping_sub(b1) as i32).unsigned_abs().min(ANG90);
        let hyp = dist_to(sg.x1 - self.x, sg.y1 - self.y);
        let dist = fmul(hyp, sin(ANG90 - off));
        let s1 = self.scale_at(x1, normal, dist);
        let (s2, step) = if x2 > x1 {
            let s2 = self.scale_at(x2, normal, dist);
            (s2, (s2.wrapping_sub(s1)) / (x2 - x1))
        } else {
            (s1, 0)
        };
        let mut ds = DrawSeg { seg: k, x1, x2, s1, s2, step, sil: 0, bsil: i32::MAX, tsil: i32::MIN, top: vec![], bottom: vec![], masked: None };
        let mut wtop = f.ceil.wrapping_sub(self.z);
        let wbot = f.floor.wrapping_sub(self.z);
        let th = |t: i32| g.res.tex_height(t);
        let (mut mid, mut up, mut low) = (0, 0, 0);
        let (mut tm, mut tu, mut tl) = (0i32, 0i32, 0i32);
        let (mut whigh, mut wlow) = (0, 0);
        let (mut markfloor, mut markceil);
        let mut fixed_top = false;
        let mut fixed_bottom = false;
        let sky = g.res.skyflat;
        if sg.back == NONE {
            mid = sd.mid;
            markfloor = true;
            markceil = true;
            tm = if ln.flags & ML_DONTPEGBOTTOM != 0 { f.floor.wrapping_add(th(sd.mid)).wrapping_sub(self.z) } else { wtop };
            tm = tm.wrapping_add(sd.yoff);
            ds.sil = 3;
            fixed_top = true;
            fixed_bottom = true;
            ds.bsil = i32::MAX;
            ds.tsil = i32::MIN;
        } else {
            let b = &g.sectors[sg.back];
            if f.floor > b.floor {
                ds.sil = 1;
                ds.bsil = f.floor;
            } else if b.floor > self.z {
                ds.sil = 1;
                ds.bsil = i32::MAX;
            }
            if f.ceil < b.ceil {
                ds.sil |= 2;
                ds.tsil = f.ceil;
            } else if b.ceil < self.z {
                ds.sil |= 2;
                ds.tsil = i32::MIN;
            }
            if b.ceil <= f.floor {
                fixed_bottom = true;
                ds.bsil = i32::MAX;
                ds.sil |= 1;
            }
            if b.floor >= f.ceil {
                fixed_top = true;
                ds.tsil = i32::MIN;
                ds.sil |= 2;
            }
            whigh = b.ceil.wrapping_sub(self.z);
            wlow = b.floor.wrapping_sub(self.z);
            if f.ceilpic == sky && b.ceilpic == sky {
                wtop = whigh;
            }
            markfloor = wlow != wbot || b.floorpic != f.floorpic || b.light != f.light;
            markceil = whigh != wtop || b.ceilpic != f.ceilpic || b.light != f.light;
            if b.ceil <= f.floor || b.floor >= f.ceil {
                markfloor = true;
                markceil = true;
            }
            if whigh < wtop {
                up = sd.top;
                tu = if ln.flags & ML_DONTPEGTOP != 0 { wtop } else { b.ceil.wrapping_add(th(sd.top)).wrapping_sub(self.z) };
            }
            if wlow > wbot {
                low = sd.bottom;
                tl = if ln.flags & ML_DONTPEGBOTTOM != 0 { wtop } else { wlow };
            }
            tu = tu.wrapping_add(sd.yoff);
            tl = tl.wrapping_add(sd.yoff);
            if sd.mid != 0 {
                ds.masked = Some(vec![0; (x2 - x1 + 1) as usize]);
            }
        }
        let mut o = fmul(hyp, sin(off));
        if normal.wrapping_sub(b1) < ANG180 {
            o = o.wrapping_neg();
        }
        o = o.wrapping_add(sd.xoff).wrapping_add(sg.offset);
        let center = ANG90.wrapping_add(self.angle).wrapping_sub(normal);
        let mut q = (f.light as i32 >> 4) + self.extra;
        if sg.y1 == sg.y2 {
            q -= 1;
        } else if sg.x1 == sg.x2 {
            q += 1;
        }
        if f.floor >= self.z {
            markfloor = false;
        }
        if f.ceil <= self.z && f.ceilpic != sky {
            markceil = false;
        }
        let m4 = self.size.m << 12;
        let edge = |h: i32| {
            let h = h >> 4;
            (fmul(step, h).wrapping_neg(), m4.wrapping_sub(fmul(h, s1)))
        };
        let (tstep, mut tfrac) = edge(wtop);
        let (bstep, mut bfrac) = edge(wbot);
        let (hstep, mut hfrac) = if whigh < wtop { edge(whigh) } else { (0, 0) };
        let (lstep, mut lfrac) = if wlow > wbot { edge(wlow) } else { (0, 0) };
        if markceil {
            *ce = ce.map(|i| self.check_plane(i, x1, x2));
        }
        if markfloor {
            *fl = fl.map(|i| self.check_plane(i, x1, x2));
        }
        // splats on this side of the line
        let side = (ln.side[0] != sg.side) as u8;
        let len = (((ln.dx >> 16) as f32).powi(2) + ((ln.dy >> 16) as f32).powi(2)).sqrt();
        let splats: Vec<(&WallSplat, f32)> = if self.dry {
            vec![]
        } else {
            self.splats.get(&sg.line).map_or(vec![], |v| v.iter().map(|&i| &g.paint.wall[i]).filter(|s| s.side == side).map(|s| (s, splat_base(g, s))).collect())
        };
        let mut spl: Vec<Strip> = vec![];
        let mut scale = s1;
        for x in x1..=x2 {
            let xu = x as usize;
            let mut yl = (tfrac + 4095) >> 12;
            if yl < self.ceilclip[xu] as i32 + 1 {
                yl = self.ceilclip[xu] as i32 + 1;
            }
            if markceil {
                let t = self.ceilclip[xu] as i32 + 1;
                let b = (yl - 1).min(self.floorclip[xu] as i32 - 1);
                if t <= b {
                    if let Some(p) = *ce {
                        self.planes[p].top[xu + 1] = t as u16;
                        self.planes[p].bottom[xu + 1] = b as u16;
                    }
                }
            }
            let mut yh = bfrac >> 12;
            if yh >= self.floorclip[xu] as i32 {
                yh = self.floorclip[xu] as i32 - 1;
            }
            if markfloor {
                let t = (yh + 1).max(self.ceilclip[xu] as i32 + 1);
                let b = self.floorclip[xu] as i32 - 1;
                if t <= b {
                    if let Some(p) = *fl {
                        self.planes[p].top[xu + 1] = t as u16;
                        self.planes[p].bottom[xu + 1] = b as u16;
                    }
                }
            }
            let mut texcol = 0;
            let mut iscale = 0;
            let mut cm = 0;
            if mid != 0 || up != 0 || low != 0 || ds.masked.is_some() {
                let a = fine(center.wrapping_add(self.to_angle[xu]));
                texcol = o.wrapping_sub(fmul(tan_idx(a), dist)) >> 16;
                iscale = (u32::MAX / (scale as u32).max(1)) as i32;
                cm = self.light(q, scale);
            }
            if !splats.is_empty() {
                let u = (texcol - (sd.xoff >> 16)) as f32;
                strips(&mut spl, &splats, if side == 0 { u } else { len - u });
            }
            let draw = |this: &Self, c: &mut Ctx, t: i32, part: u8, y0: i32, y1: i32, texmid: i32| {
                if this.dry || y0 > y1 {
                    return;
                }
                let t = g.res.textrans[t as usize];
                this.wall_column(c, t, texcol, x, y0, y1, texmid, iscale, cm);
                if !spl.is_empty() {
                    this.splat_column(c, &spl, part, t, texcol, x, y0, y1, texmid, iscale, cm);
                }
            };
            if sg.back == NONE {
                if mid != 0 {
                    draw(self, c, mid, 1, yl, yh, tm);
                }
                self.ceilclip[xu] = self.size.vh as i16;
                self.floorclip[xu] = -1;
            } else {
                if up != 0 {
                    let mut y = hfrac >> 12;
                    hfrac = hfrac.wrapping_add(hstep);
                    if y >= self.floorclip[xu] as i32 {
                        y = self.floorclip[xu] as i32 - 1;
                    }
                    if y >= yl {
                        draw(self, c, up, 0, yl, y, tu);
                        self.ceilclip[xu] = y as i16;
                    } else {
                        self.ceilclip[xu] = (yl - 1) as i16;
                    }
                } else if markceil {
                    self.ceilclip[xu] = (yl - 1) as i16;
                }
                if low != 0 {
                    let mut y = (lfrac + 4095) >> 12;
                    lfrac = lfrac.wrapping_add(lstep);
                    if y <= self.ceilclip[xu] as i32 {
                        y = self.ceilclip[xu] as i32 + 1;
                    }
                    if y <= yh {
                        draw(self, c, low, 2, y, yh, tl);
                        self.floorclip[xu] = y as i16;
                    } else {
                        self.floorclip[xu] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xu] = (yh + 1) as i16;
                }
                if let Some(m) = &mut ds.masked {
                    m[(x - x1) as usize] = texcol as i16;
                }
            }
            scale = scale.wrapping_add(step);
            tfrac = tfrac.wrapping_add(tstep);
            bfrac = bfrac.wrapping_add(bstep);
        }
        let h = self.size.vh as i16;
        let r = x1 as usize..x2 as usize + 1;
        ds.top = if fixed_top { vec![h; r.len()] } else { self.ceilclip[r.clone()].to_vec() };
        ds.bottom = if fixed_bottom { vec![-1; r.len()] } else { self.floorclip[r].to_vec() };
        if ds.masked.is_some() {
            if ds.sil & 2 == 0 {
                ds.sil |= 2;
                ds.tsil = i32::MIN;
            }
            if ds.sil & 1 == 0 {
                ds.sil |= 1;
                ds.bsil = i32::MAX;
            }
        }
        self.segs.push(ds);
    }

    #[inline]
    fn put(&self, c: &mut Ctx, x: i32, y: i32, v: u8) {
        let i = ((self.size.top + y) * 320 + self.size.left + x * self.size.d) as usize;
        c.px[i] = v;
        if self.size.d == 2 {
            c.px[i + 1] = v;
        }
    }

    #[inline]
    fn wall_column(&self, c: &mut Ctx, t: i32, texcol: i32, x: i32, y0: i32, y1: i32, texmid: i32, iscale: i32, cm: usize) {
        if y0 < 0 || y1 >= self.size.vh {
            return;
        }
        let gfx = c.gfx;
        let t = &gfx.tex[t as usize];
        let col = &t.cols[(texcol & t.mask) as usize * 128..][..128];
        let map = &gfx.colormap[cm];
        let mut fr = texmid.wrapping_add((y0 - self.size.m).wrapping_mul(iscale));
        for y in y0..=y1 {
            self.put(c, x, y, map[col[(fr >> 16 & 127) as usize] as usize]);
            fr = fr.wrapping_add(iscale);
        }
    }

    fn splat_column(&self, c: &mut Ctx, strips: &[Strip], part: u8, t: i32, texcol: i32, x: i32, y0: i32, y1: i32, texmid: i32, iscale: i32, cm: usize) {
        let gfx = c.gfx;
        let t = &gfx.tex[t as usize];
        let col = &t.cols[(texcol & t.mask) as usize * 128..][..128];
        let per = iscale as f32 / 65536.0;
        let ez = self.z as f32 / 65536.0;
        for y in y0..=y1 {
            let z = ez - (y as f32 + 0.5 - self.size.m as f32) * per;
            if let Some(k) = strip_side(strips, part, z) {
                let fr = texmid.wrapping_add((y - self.size.m).wrapping_mul(iscale));
                let v = t.tint[k][col[(fr >> 16 & 127) as usize] as usize];
                self.put(c, x, y, gfx.colormap[cm][v as usize]);
            }
        }
    }

    // ---- floors, ceilings, sky (§6) ----

    fn draw_plane(&mut self, c: &mut Ctx, i: usize) {
        let p = std::mem::replace(&mut self.planes[i], Plane { height: 0, pic: 0, light: 0, minx: 0, maxx: -1, top: vec![], bottom: vec![] });
        if p.minx > p.maxx {
            return;
        }
        if p.pic == c.g.res.skyflat {
            let t = c.gfx.sky;
            let iscale = ((E16 * 320) / self.size.w) / self.size.d;
            for x in p.minx..=p.maxx {
                let (a, b) = (p.top[x as usize + 1], p.bottom[x as usize + 1]);
                if a != 0xFFFF && a <= b {
                    let col = (self.angle.wrapping_add(self.to_angle[x as usize]) >> 22) as i32;
                    self.wall_column(c, t, col, x, a as i32, b as i32, 100 * E16, iscale, 0);
                }
            }
            return;
        }
        let g = c.g;
        let pic = g.res.flattrans.get(p.pic as usize).copied().unwrap_or(0) as usize;
        let h = p.height.wrapping_sub(self.z).wrapping_abs();
        let is_floor = p.height < self.z;
        let q = ((p.light >> 4) + self.extra).clamp(0, 15);
        let va = self.angle.wrapping_sub(ANG90);
        let cf = self.size.c << 16;
        let (bx, by) = (fdiv(cos(va), cf), fdiv(sin(va), cf).wrapping_neg());
        let mut start = vec![0i32; self.size.vh as usize];
        // rows that are open in the column before
        let (mut pt, mut pb) = (0xFFFFi32, 0i32);
        for x in p.minx..=p.maxx + 1 {
            let (t, b) = if x <= p.maxx { (p.top[x as usize + 1] as i32, p.bottom[x as usize + 1] as i32) } else { (0xFFFF, 0) };
            let (mut t1, mut b1) = (pt, pb);
            let (mut t2, mut b2) = (t, b);
            let mut spans: [(i32, i32); 2] = [(0, -1); 2];
            let s = t1;
            while t1 < t2 && t1 <= b1 {
                t1 += 1;
            }
            spans[0] = (s, t1 - 1);
            let e = b1;
            while b1 > b2 && b1 >= t1 {
                b1 -= 1;
            }
            spans[1] = (b1 + 1, e);
            for (a, z) in spans {
                for y in a..=z {
                    self.span(c, y, start[y as usize], x - 1, h, pic, q, bx, by, is_floor);
                }
            }
            while t2 < t1 && t2 <= b2 {
                start[t2 as usize] = x;
                t2 += 1;
            }
            while b2 > b1 && b2 >= t2 {
                start[b2 as usize] = x;
                b2 -= 1;
            }
            pt = t;
            pb = b;
        }
    }

    fn span(&self, c: &mut Ctx, y: i32, x1: i32, x2: i32, h: i32, pic: usize, q: i32, bx: i32, by: i32, is_floor: bool) {
        if y >= self.size.vh || x1 > x2 {
            return;
        }
        let dist = fmul(h, self.yslope[y as usize]);
        let (dx, dy) = (fmul(dist, bx), fmul(dist, by));
        let len = fmul(dist, self.distscale[x1 as usize]);
        let a = self.angle.wrapping_add(self.to_angle[x1 as usize]);
        let px = self.x.wrapping_add(fmul(cos(a), len));
        let py = self.y.wrapping_neg().wrapping_sub(fmul(sin(a), len));
        let cm = self.fixed.unwrap_or_else(|| {
            let j = ((dist as u32) >> 20).min(127) as i32;
            (60 - 4 * q - 80 / (j + 1)).clamp(0, 31) as usize
        });
        let gfx = c.gfx;
        let Some(flat) = gfx.flats.get(pic) else { return };
        let map = &gfx.colormap[cm];
        let pack = |a: i32, b: i32| ((a as u32) << 10 & 0xFFFF0000) | ((b as u32) >> 6 & 0xFFFF);
        let mut n = pack(px, py);
        let st = pack(dx, dy);
        let painted = is_floor && (c.g.paint.n_yours | c.g.paint.n_theirs) != 0;
        let tint = &gfx.flat_tint[pic];
        let (mut wx, mut wy) = (px, py.wrapping_neg());
        for x in x1..=x2 {
            let mut v = flat[((n >> 4 & 0xFC0) | n >> 26) as usize];
            if painted {
                v = c.look.floor(&c.g.paint, tint, v, wx >> 16, wy >> 16);
                wx = wx.wrapping_add(dx);
                wy = wy.wrapping_sub(dy);
            }
            self.put(c, x, y, map[v as usize]);
            n = n.wrapping_add(st);
        }
    }

    // ---- objects (§8, §9) ----

    fn add_sprites(&mut self, c: &mut Ctx, sec: usize) {
        let g = c.g;
        let mut m = g.sectors[sec].things;
        while m != NONE {
            let o = &g.mo[m];
            self.add_sprite(c, o, sec);
            m = o.snext;
        }
    }

    fn add_sprite(&mut self, c: &mut Ctx, o: &Mobj, sec: usize) {
        let work = paintwork(c.g, o);
        if work == Paintwork::Hidden {
            return;
        }
        let Some(fr) = c.gfx.frames[o.sprite as usize].get((o.frame & 0x7FFF) as usize) else { return };
        let rot = if fr.rot { (angle_to(self.x, self.y, o.x, o.y).wrapping_sub(o.angle).wrapping_add((ANG90 / 4).wrapping_mul(9)) >> 29) as usize } else { 0 };
        let light = c.g.sectors[sec].light as i32;
        let full = o.frame & 0x8000 != 0;
        let lump = fr.lump[rot];
        self.project(c, o, o.z, lump, fr.flip[rot], work, light, full);
        if o.flags & MF_SURRENDERED != 0 {
            let f = c.gfx.flag[((c.g.leveltime / 9 + o.x / FU) & 3) as usize];
            let top = c.gfx.sprites[lump as usize].top;
            self.project(c, o, o.z + (top - 3) * FU, f, false, Paintwork::Plain, light, full);
        }
    }

    fn project(&mut self, c: &Ctx, o: &Mobj, z: i32, lump: u32, flip: bool, work: Paintwork, light: i32, full: bool) {
        let (tx, ty) = (o.x.wrapping_sub(self.x), o.y.wrapping_sub(self.y));
        let (cs, sn) = (cos(self.angle), sin(self.angle));
        let tz = fmul(tx, cs).wrapping_add(fmul(ty, sn));
        if tz < 4 * E16 {
            return;
        }
        let xscale = fdiv(self.size.c << 16, tz);
        let mut q = fmul(tx, sn).wrapping_sub(fmul(ty, cs));
        if q.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let p = &c.gfx.sprites[lump as usize];
        q = q.wrapping_sub(p.left << 16);
        let cf = self.size.c << 16;
        let x1 = cf.wrapping_add(fmul(q, xscale)) >> 16;
        if x1 > self.size.w {
            return;
        }
        let x2 = (cf.wrapping_add(fmul(q.wrapping_add(p.w << 16), xscale)) >> 16) - 1;
        if x2 < 0 || self.vis.len() >= 128 {
            return;
        }
        let isc = fdiv(E16, xscale);
        let (mut start, xi) = if flip { ((p.w << 16) - 1, -isc) } else { (0, isc) };
        let a = x1.max(0);
        start += xi * (a - x1);
        let scale = xscale.wrapping_mul(self.size.d);
        let cmap = if o.flags & MF_SHADOW != 0 {
            None
        } else if let Some(f) = self.fixed {
            Some(f)
        } else if full {
            Some(0)
        } else {
            Some(self.light((light >> 4) + self.extra, scale))
        };
        let gzt = z.wrapping_add(p.top << 16);
        self.vis.push(Vis {
            x1: a, x2: x2.min(self.size.w - 1), gx: o.x, gy: o.y, gz: z, gzt, startfrac: start, scale, xiscale: xi, texmid: gzt.wrapping_sub(self.z),
            lump, flags: o.flags, cmap, work,
        });
    }

    fn draw_sprites(&mut self, c: &mut Ctx) {
        let mut v = std::mem::take(&mut self.vis);
        v.sort_by_key(|s| s.scale);
        for s in &v {
            self.draw_sprite(c, s);
        }
    }

    fn on_front(&self, sg: &Seg, x: i32, y: i32) -> bool {
        Game::node_side(x, y, sg.x1, sg.y1, sg.x2.wrapping_sub(sg.x1), sg.y2.wrapping_sub(sg.y1)) == 0
    }

    fn draw_sprite(&mut self, c: &mut Ctx, s: &Vis) {
        if s.x1 > s.x2 {
            return;
        }
        let n = (s.x2 - s.x1 + 1) as usize;
        let mut bot = vec![-2i16; n];
        let mut top = vec![-2i16; n];
        for i in (0..self.segs.len()).rev() {
            let d = &self.segs[i];
            if d.x1 > s.x2 || d.x2 < s.x1 || (d.sil == 0 && d.masked.is_none()) {
                continue;
            }
            let (r1, r2) = (d.x1.max(s.x1), d.x2.min(s.x2));
            let (lo, hi) = (d.s1.min(d.s2), d.s1.max(d.s2));
            if hi < s.scale || (lo < s.scale && self.on_front(&c.g.segs[d.seg], s.gx, s.gy)) {
                if d.masked.is_some() {
                    self.masked_range(c, i, r1, r2);
                }
                continue;
            }
            let mut sil = d.sil;
            if s.gz >= d.bsil {
                sil &= !1;
            }
            if s.gzt <= d.tsil {
                sil &= !2;
            }
            for x in r1..=r2 {
                let (k, j) = ((x - s.x1) as usize, (x - d.x1) as usize);
                if sil & 1 != 0 && bot[k] == -2 {
                    bot[k] = d.bottom[j];
                }
                if sil & 2 != 0 && top[k] == -2 {
                    top[k] = d.top[j];
                }
            }
        }
        for k in 0..n {
            if bot[k] == -2 {
                bot[k] = self.size.vh as i16;
            }
            if top[k] == -2 {
                top[k] = -1;
            }
        }
        self.draw_vis(c, s, &top, &bot);
    }

    fn draw_vis(&mut self, c: &mut Ctx, s: &Vis, top: &[i16], bot: &[i16]) {
        let gfx = c.gfx;
        let p = &gfx.sprites[s.lump as usize];
        let coat = Coat::new(gfx, s.lump, s.work, s.flags);
        let iscale = s.xiscale.wrapping_abs() / self.size.d;
        let mut fr = s.startfrac;
        for x in s.x1..=s.x2 {
            let col = fr >> 16;
            fr = fr.wrapping_add(s.xiscale);
            if col < 0 || col >= p.w {
                continue;
            }
            let k = (x - s.x1) as usize;
            let mut o = crate::game::map::i32le(&p.raw, 8 + col as usize * 4) as usize;
            let sprtop = (self.size.m << 16).wrapping_sub(fmul(s.texmid, s.scale));
            while o + 1 < p.raw.len() && p.raw[o] != 255 {
                let (t, len) = (p.raw[o] as i32, p.raw[o + 1] as i32);
                let ts = sprtop.wrapping_add(s.scale.wrapping_mul(t));
                let bs = ts.wrapping_add(s.scale.wrapping_mul(len));
                let y0 = (ts.wrapping_add(E16 - 1) >> 16).max(top[k] as i32 + 1);
                let y1 = (bs.wrapping_sub(1) >> 16).min(bot[k] as i32 - 1);
                if y0 <= y1 {
                    match s.cmap {
                        None => self.fuzz_column(c, x, y0, y1),
                        Some(cm) => {
                            let map = &gfx.colormap[cm];
                            let base = s.texmid.wrapping_sub(t << 16);
                            for y in y0..=y1 {
                                let mut i = base.wrapping_add((y - self.size.m).wrapping_mul(iscale)) >> 16;
                                if s.flags >> MF_TRANSSHIFT & 3 == 0 {
                                    i &= 127;
                                }
                                let v = p.raw.get((o as i32 + 3 + i) as usize).copied().unwrap_or(0);
                                let rank = p.rank.get(((t + i) * p.w + col) as usize).copied().unwrap_or(255);
                                self.put(c, x, y, map[coat.color(v, rank) as usize]);
                            }
                        }
                    }
                }
                o += len as usize + 4;
            }
        }
    }

    fn fuzz_column(&mut self, c: &mut Ctx, x: i32, y0: i32, y1: i32) {
        let y0 = y0.max(1);
        let y1 = y1.min(self.size.vh - 2);
        let map = &c.gfx.colormap[6];
        for y in y0..=y1 {
            let i = ((self.size.top + y) * 320 + self.size.left + x * self.size.d) as usize;
            for k in 0..self.size.d as usize {
                let j = (i + k) as i32 + FUZZ[self.fuzz] as i32 * 320;
                c.px[i + k] = map[c.px[j as usize] as usize];
            }
            self.fuzz = (self.fuzz + 1) % 50;
        }
    }

    /// The middle texture of a wall with a back sector (§10).
    fn masked_range(&mut self, c: &mut Ctx, i: usize, x1: i32, x2: i32) {
        let g = c.g;
        let Some(mut cols) = self.segs[i].masked.take() else { return };
        let d = &self.segs[i];
        let sg = g.segs[d.seg];
        let sd = &g.sides[sg.side];
        let t = g.res.textrans[sd.mid as usize];
        let (f, b) = (&g.sectors[sg.front], &g.sectors[sg.back]);
        let mut q = (f.light as i32 >> 4) + self.extra;
        if sg.y1 == sg.y2 {
            q -= 1;
        } else if sg.x1 == sg.x2 {
            q += 1;
        }
        let mut mid = if g.lines[sg.line].flags & ML_DONTPEGBOTTOM != 0 {
            f.floor.max(b.floor).wrapping_add(g.res.tex_height(t)).wrapping_sub(self.z)
        } else {
            f.ceil.min(b.ceil).wrapping_sub(self.z)
        };
        mid = mid.wrapping_add(sd.yoff);
        let gfx = c.gfx;
        let tx = &gfx.tex[t as usize];
        for x in x1..=x2 {
            let j = (x - d.x1) as usize;
            let tc = cols[j];
            if tc == i16::MAX {
                continue;
            }
            cols[j] = i16::MAX;
            let scale = d.s1.wrapping_add((x - d.x1).wrapping_mul(d.step));
            let iscale = (u32::MAX / (scale as u32).max(1)) as i32;
            let map = &gfx.colormap[self.light(q, scale)];
            let col = tc as i32 & tx.mask;
            let sprtop = (self.size.m << 16).wrapping_sub(fmul(mid, scale));
            // put-together columns are read as if they had strips, too
            let (data, mut o) = match tx.strips[col as usize] {
                Some((lump, o)) => (g.wad.data(lump as usize), o as usize),
                None if tx.ofs[col as usize] >= 3 => (&tx.block[..], tx.ofs[col as usize] - 3),
                None => continue,
            };
            while o + 1 < data.len() && data[o] != 255 {
                let (s, len) = (data[o] as i32, data[o + 1] as i32);
                let ts = sprtop.wrapping_add(scale.wrapping_mul(s));
                let bs = ts.wrapping_add(scale.wrapping_mul(len));
                let y0 = (ts.wrapping_add(E16 - 1) >> 16).max(d.top[j] as i32 + 1);
                let y1 = (bs.wrapping_sub(1) >> 16).min(d.bottom[j] as i32 - 1);
                let base = mid.wrapping_sub(s << 16);
                for y in y0.max(0)..=y1.min(self.size.vh - 1) {
                    let r = base.wrapping_add((y - self.size.m).wrapping_mul(iscale)) >> 16 & 127;
                    self.put(c, x, y, map[data.get(o + 3 + r as usize).copied().unwrap_or(0) as usize]);
                }
                o += len as usize + 4;
            }
        }
        self.segs[i].masked = Some(cols);
    }

    // ---- the weapon (§11) ----

    fn draw_weapon(&mut self, c: &mut Ctx, n: usize) {
        let p = &c.g.players[n];
        let light = c.g.sectors[c.g.mo[p.mo].sector].light as i32;
        for (k, s) in p.psp.iter().enumerate() {
            if s.state < 0 {
                continue;
            }
            let st = c.g.pat.states[s.state as usize];
            let Some(fr) = c.gfx.frames[st.sprite as usize].get((st.frame & 0x7FFF) as usize) else { continue };
            let lump = fr.lump[0];
            let pic = &c.gfx.sprites[lump as usize];
            let scale = E16 * self.size.w / 320;
            let isc = E16 * 320 / self.size.w;
            let tx = s.sx.wrapping_sub(160 * E16).wrapping_sub(pic.left << 16);
            let cf = self.size.c << 16;
            let x1 = cf.wrapping_add(fmul(tx, scale)) >> 16;
            let x2 = (cf.wrapping_add(fmul(tx.wrapping_add(pic.w << 16), scale)) >> 16) - 1;
            if x1 > self.size.w || x2 < 0 {
                continue;
            }
            let a = x1.max(0);
            let (mut start, xi) = if fr.flip[0] { ((pic.w << 16) - 1, -isc) } else { (0, isc) };
            start += xi * (a - x1);
            let inv = p.powers[PW_INVIS];
            let cmap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(f) = self.fixed {
                Some(f)
            } else if st.frame & 0x8000 != 0 {
                Some(0)
            } else {
                Some(self.light((light >> 4) + self.extra, 47 << 12))
            };
            let v = Vis {
                x1: a, x2: x2.min(self.size.w - 1), gx: 0, gy: 0, gz: 0, gzt: 0, startfrac: start, scale: scale * self.size.d, xiscale: xi,
                texmid: (100 << 16) + E16 / 2 - (s.sy - (pic.top << 16)), lump, flags: 0, cmap,
                // the flash of a shot of paint is orange
                work: if k == 1 { Paintwork::Side(0) } else { Paintwork::Plain },
            };
            let m = (v.x2 - v.x1 + 1).max(0) as usize;
            self.draw_vis(c, &v, &vec![-1; m], &vec![self.size.vh as i16; m]);
        }
    }
}

/// Height that a wall splat counts from, in units.
pub fn splat_base(g: &Game, s: &WallSplat) -> f32 {
    let l = &g.lines[s.line];
    let (own, other) = if s.side == 0 { (l.front, l.back) } else { (l.back, l.front) };
    let h = match s.rel {
        1 if other != NONE => g.sectors[other].ceil,
        2 if other != NONE => g.sectors[other].floor,
        3 => g.sectors[own].ceil,
        4 => g.sectors[own].floor,
        _ => 0,
    };
    h as f32 / 65536.0
}
