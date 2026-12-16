//! The 3D picture (spec chapter 09).
use crate::fixed::*;
use crate::game::*;
use crate::level::point_on_node_side;
use crate::tables::*;

const FUZZ: &[u8; 50] = b"+-+-++-++-+++-+++----+--++++-+-++--++----++++-++-+";
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = 20480;
const HEIGHTUNIT: i32 = 4096;
const NOROWS: i16 = i16::MAX;

#[derive(Clone)]
struct Plane {
    height: i32,
    pic: i32,
    light: i32,
    minx: i32,
    maxx: i32,
    /// per column plus one empty column on both sides
    top: [i16; 322],
    bottom: [i16; 322],
}

#[derive(Clone, Copy, PartialEq)]
enum Limit { None, Const(i16), Array(usize) }

#[derive(Clone, Copy)]
struct Stretch {
    seg: usize,
    x1: i32,
    x2: i32,
    scale1: i32,
    scale2: i32,
    step: i32,
    sil_bottom: bool,
    sil_top: bool,
    bheight: i32,
    theight: i32,
    top: Limit,
    bottom: Limit,
    masked: Option<usize>,
}

#[derive(Clone, Copy)]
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
    pic: usize,
    /// None: shadow
    light: Option<usize>,
    color: usize,
}

#[derive(Clone, Copy, Default)]
struct Run { first: i32, last: i32 }

/// A strip column that is being drawn.
struct Strips<'a> {
    data: &'a [u8],
    start: usize,
    /// reading stops here
    end: usize,
}

pub struct Renderer {
    pub scaledviewwidth: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    detail: i32,
    centerx: i32,
    centery: i32,
    projection: i32,
    angletox: Vec<i32>,
    xtoangle: Vec<u32>,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    fuzzpos: usize,
    colormaps: Vec<u8>,

    screen: Vec<u8>,
    viewx: i32,
    viewy: i32,
    viewz: i32,
    viewangle: u32,
    viewcos: i32,
    viewsin: i32,
    extralight: i32,
    fixed: Option<usize>,

    closed: Vec<Run>,
    newend: usize,
    ceilingclip: [i16; 320],
    floorclip: [i16; 320],
    planes: Vec<Plane>,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    stretches: Vec<Stretch>,
    openings: Vec<i16>,
    vis: Vec<Vis>,
    seen_sectors: Vec<bool>,
    seen_lines: Vec<usize>,
    /// angle to the start of the wall piece, before cutting
    angle1: u32,
    front: usize,
}

impl Default for Renderer {
    fn default() -> Renderer {
        Renderer {
            scaledviewwidth: 0, viewwidth: 0, viewheight: 0, viewwindowx: 0, viewwindowy: 0, detail: 0, centerx: 0, centery: 0,
            projection: 0, angletox: Vec::new(), xtoangle: Vec::new(), yslope: Vec::new(), distscale: Vec::new(), fuzzpos: 0,
            colormaps: Vec::new(), screen: Vec::new(), viewx: 0, viewy: 0, viewz: 0, viewangle: 0, viewcos: 0, viewsin: 0,
            extralight: 0, fixed: None, closed: vec![Run::default(); 1024], newend: 0, ceilingclip: [0; 320], floorclip: [0; 320],
            planes: Vec::new(), floorplane: None, ceilingplane: None, stretches: Vec::new(), openings: Vec::new(), vis: Vec::new(),
            seen_sectors: Vec::new(), seen_lines: Vec::new(), angle1: 0, front: 0,
        }
    }
}

impl Renderer {
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        let blocks = blocks.clamp(3, 11);
        self.detail = detail & 1;
        if blocks == 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.viewwidth = self.scaledviewwidth >> self.detail;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (168 - self.viewheight) >> 1 };
        let w = self.viewwidth;
        self.centerx = w / 2;
        self.centery = self.viewheight / 2;
        self.projection = self.centerx << 16;
        let focal = fdiv(self.projection, tan_i(3072));
        self.angletox = (0..4096)
            .map(|i| {
                let t = tan_i(i);
                if t > 2 * FRACUNIT {
                    0
                } else if t < -2 * FRACUNIT {
                    w
                } else {
                    ((self.projection - fmul(t, focal) + 65535) >> 16).clamp(0, w)
                }
            })
            .collect();
        self.xtoangle = (0..=w)
            .map(|x| {
                let i = self.angletox.iter().position(|&v| v <= x).unwrap_or(4095);
                ((i as u32) << 19).wrapping_sub(ANG90)
            })
            .collect();
        self.yslope = (0..self.viewheight)
            .map(|y| fdiv((self.scaledviewwidth / 2) << 16, (((y - self.centery) << 16) + 32768).abs()))
            .collect();
        self.distscale = (0..w as usize).map(|x| fdiv(FRACUNIT, cos_a(self.xtoangle[x]).abs())).collect();
    }

    // ---- brightness ----
    fn lightstep(&self, light: i32) -> i32 {
        (light >> 4) + self.extralight
    }
    fn wall_light(&self, q: i32, scale: i32) -> usize {
        match self.fixed {
            Some(f) => f,
            None => {
                let j = ((scale as u32) >> 12).min(47) as i32;
                (60 - 4 * q - 160 * j / self.scaledviewwidth).clamp(0, 31) as usize
            }
        }
    }
    fn flat_light(&self, q: i32, dist: i32) -> usize {
        match self.fixed {
            Some(f) => f,
            None => {
                let j = ((dist as u32) >> 20).min(127) as i32;
                (60 - 4 * q - 80 / (j + 1)).clamp(0, 31) as usize
            }
        }
    }

    // ---- pixels ----
    #[inline]
    fn put(&mut self, x: i32, y: i32, c: u8) {
        let o = ((self.viewwindowy + y) * 320 + self.viewwindowx + (x << self.detail)) as usize;
        self.screen[o] = c;
        if self.detail != 0 {
            self.screen[o + 1] = c;
        }
    }
    fn check_rows(&self, x: i32, yl: i32, yh: i32) {
        if yl < 0 || yh >= 200 || x < 0 || x >= self.viewwidth {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
    }
    /// `src` starts at the column's first pixel.
    fn draw_column(&mut self, x: i32, yl: i32, yh: i32, texmid: i32, iscale: i32, light: usize, src: &[u8]) {
        if yh < yl {
            return;
        }
        self.check_rows(x, yl, yh);
        let mut frac = texmid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let mut o = ((self.viewwindowy + yl) * 320 + self.viewwindowx + (x << self.detail)) as usize;
        let map = &self.colormaps[light * 256..light * 256 + 256];
        let src = &src[..128];
        for _ in yl..=yh {
            if o >= self.screen.len() {
                break;
            }
            let c = map[src[(frac >> 16 & 127) as usize] as usize];
            self.screen[o] = c;
            if self.detail != 0 {
                self.screen[o + 1] = c;
            }
            o += 320;
            frac = frac.wrapping_add(iscale);
        }
    }

    /// Draws a column that is made of strips.
    #[allow(clippy::too_many_arguments)]
    fn draw_strips(&mut self, x: i32, s: &Strips, texmid: i32, scale: i32, iscale: i32, light: Option<usize>, color: usize, lim: (i32, i32)) {
        let topscreen = (self.centery << 16).wrapping_sub(fmul(texmid, scale));
        let mut p = s.start;
        while p + 1 < s.end {
            let (t, n) = (s.data[p] as i32, s.data[p + 1] as i32);
            if t == 255 {
                break;
            }
            let e = topscreen.wrapping_add(scale.wrapping_mul(t));
            let b = e.wrapping_add(scale.wrapping_mul(n));
            let yl = (e.wrapping_add(65535) >> 16).max(lim.0 + 1);
            let yh = (b.wrapping_sub(1) >> 16).min(lim.1 - 1);
            if yl <= yh {
                let mid = texmid.wrapping_sub(t << 16);
                let first = p + 3;
                match light {
                    None => self.draw_fuzz(x, yl, yh),
                    Some(l) => {
                        self.check_rows(x, yl, yh);
                        let mut frac = mid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
                        for y in yl..=yh {
                            let i = if color == 0 { frac >> 16 & 127 } else { frac >> 16 };
                            let mut c = s.data.get((first as i32).wrapping_add(i) as usize).copied().unwrap_or(0);
                            if color != 0 && c & 0xf0 == 0x70 {
                                c = [0, 0x60, 0x40, 0x20][color] + (c & 15);
                            }
                            let c = self.colormaps[l * 256 + c as usize];
                            self.put(x, y, c);
                            frac = frac.wrapping_add(iscale);
                        }
                    }
                }
            }
            p += n as usize + 4;
        }
    }
    fn draw_fuzz(&mut self, x: i32, yl: i32, yh: i32) {
        let yl = if yl == 0 { 1 } else { yl };
        let yh = if yh == self.viewheight - 1 { self.viewheight - 2 } else { yh };
        if yl > yh {
            return;
        }
        self.check_rows(x, yl, yh);
        for y in yl..=yh {
            let o = ((self.viewwindowy + y) * 320 + self.viewwindowx + (x << self.detail)) as usize;
            for o in o..=o + self.detail as usize {
                let from = if FUZZ[self.fuzzpos] == b'+' { o + 320 } else { o - 320 };
                self.screen[o] = self.colormaps[6 * 256 + self.screen[from] as usize];
            }
            self.fuzzpos = (self.fuzzpos + 1) % 50;
        }
    }

    // ---- the whole view ----
    pub fn render_player_view(&mut self, g: &mut Game) {
        if self.colormaps.is_empty() {
            self.colormaps = g.wad.lump("COLORMAP").to_vec();
            self.colormaps.resize(self.colormaps.len().max(34 * 256), 0);
        }
        self.screen = std::mem::take(&mut g.screen);
        self.frame(g);
        g.screen = std::mem::take(&mut self.screen);
        for l in self.seen_lines.drain(..) {
            g.lines[l].flags |= 256;
        }
    }
    fn frame(&mut self, g: &Game) {
        let p = &g.players[g.displayplayer];
        let mo = match p.mo {
            Some(m) => g.m(m),
            None => return,
        };
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewz = p.viewz;
        self.viewangle = mo.angle;
        self.viewcos = cos_a(mo.angle);
        self.viewsin = sin_a(mo.angle);
        self.extralight = p.extralight;
        self.fixed = (p.fixedcolormap != 0).then_some(p.fixedcolormap as usize);

        self.closed[0] = Run { first: i32::MIN / 2, last: -1 };
        self.closed[1] = Run { first: self.viewwidth, last: i32::MAX };
        self.newend = 2;
        self.ceilingclip = [-1; 320];
        self.floorclip = [self.viewheight as i16; 320];
        self.planes.clear();
        self.stretches.clear();
        self.openings.clear();
        self.vis.clear();
        self.seen_sectors.clear();
        self.seen_sectors.resize(g.sectors.len(), false);

        if g.nodes.is_empty() {
            self.subsector(g, 0);
        } else {
            self.node(g, g.nodes.len() - 1);
        }
        if self.openings.len() > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.openings.len()));
        }
        for i in 0..self.planes.len() {
            let pl = std::mem::replace(&mut self.planes[i], Plane { height: 0, pic: 0, light: 0, minx: 1, maxx: 0, top: [0; 322], bottom: [0; 322] });
            self.draw_plane(g, &pl);
        }
        self.masked(g, p, mo.sector);
    }

    // ---- visiting the level ----
    fn node(&mut self, g: &Game, n: usize) {
        let b = &g.nodes[n];
        let side = point_on_node_side(self.viewx, self.viewy, b.x, b.y, b.dx, b.dy);
        self.part(g, b.child[side]);
        if self.box_visible(&b.bbox[side ^ 1]) {
            self.part(g, b.child[side ^ 1]);
        }
    }
    fn part(&mut self, g: &Game, c: u16) {
        if c & 0x8000 != 0 {
            self.subsector(g, if c == 0xffff { 0 } else { (c & 0x7fff) as usize });
        } else {
            self.node(g, c as usize);
        }
    }

    /// Columns from the left angle to the right one; None if outside the view.
    fn columns(&self, a1: u32, a2: u32) -> Option<(i32, i32)> {
        let span = a1.wrapping_sub(a2);
        let mut l = a1.wrapping_sub(self.viewangle);
        let mut r = a2.wrapping_sub(self.viewangle);
        let e = self.xtoangle[0];
        let t = l.wrapping_add(e);
        if t > 2 * e {
            if t - 2 * e >= span {
                return None;
            }
            l = e;
        }
        let t = e.wrapping_sub(r);
        if t > 2 * e {
            if t - 2 * e >= span {
                return None;
            }
            r = 0u32.wrapping_sub(e);
        }
        let x1 = self.angletox[fine(l.wrapping_add(ANG90)) & 4095];
        let x2 = self.angletox[fine(r.wrapping_add(ANG90)) & 4095];
        (x1 != x2).then_some((x1, x2 - 1))
    }

    fn angle_to(&self, x: i32, y: i32) -> u32 {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    fn box_visible(&self, b: &[i32; 4]) -> bool {
        let [top, bottom, left, right] = *b;
        let h = if self.viewx <= left { 0 } else if self.viewx < right { 1 } else { 2 };
        let v = if self.viewy >= top { 0 } else if self.viewy > bottom { 1 } else { 2 };
        let (nw, ne, sw, se) = ((left, top), (right, top), (left, bottom), (right, bottom));
        let (l, r) = match (v, h) {
            (0, 0) => (ne, sw),
            (0, 1) => (ne, nw),
            (0, _) => (se, nw),
            (1, 0) => (nw, sw),
            (1, 1) => return true,
            (1, _) => (se, ne),
            (_, 0) => (nw, se),
            (_, 1) => (sw, se),
            _ => (sw, ne),
        };
        let (a1, a2) = (self.angle_to(l.0, l.1), self.angle_to(r.0, r.1));
        if a1.wrapping_sub(a2) >= ANG180 {
            return true;
        }
        match self.columns(a1, a2) {
            None => false,
            Some((x1, x2)) => {
                let c = self.closed.iter().find(|c| c.last >= x2).unwrap();
                !(x1 >= c.first && x2 <= c.last)
            }
        }
    }

    fn find_plane(&mut self, g: &Game, height: i32, pic: i32, light: i32) -> usize {
        let (height, light) = if pic == g.tex.skyflat { (0, 0) } else { (height, light) };
        match self.planes.iter().position(|p| p.height == height && p.pic == pic && p.light == light) {
            Some(p) => p,
            None => self.new_plane(height, pic, light),
        }
    }
    fn new_plane(&mut self, height: i32, pic: i32, light: i32) -> usize {
        if self.planes.len() == MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        self.planes.push(Plane { height, pic, light, minx: 320, maxx: -1, top: [NOROWS; 322], bottom: [0; 322] });
        self.planes.len() - 1
    }
    fn check_plane(&mut self, p: usize, x1: i32, x2: i32) -> usize {
        let pl = &mut self.planes[p];
        if pl.top[x1 as usize + 1..=x2 as usize + 1].iter().all(|&t| t == NOROWS) {
            pl.minx = pl.minx.min(x1);
            pl.maxx = pl.maxx.max(x2);
            return p;
        }
        let (h, c, l) = (pl.height, pl.pic, pl.light);
        let n = self.new_plane(h, c, l);
        self.planes[n].minx = x1;
        self.planes[n].maxx = x2;
        n
    }

    fn subsector(&mut self, g: &Game, n: usize) {
        let sub = g.subsectors[n];
        self.front = sub.sector;
        let s = &g.sectors[sub.sector];
        self.floorplane = (s.floor < self.viewz).then(|| self.find_plane(g, s.floor, s.floorpic, s.light as i32));
        self.ceilingplane =
            (s.ceil > self.viewz || s.ceilpic == g.tex.skyflat).then(|| self.find_plane(g, s.ceil, s.ceilpic, s.light as i32));
        if !self.seen_sectors[sub.sector] {
            self.seen_sectors[sub.sector] = true;
            let q = self.lightstep(s.light as i32).clamp(0, 15);
            let mut t = s.things;
            while let Some(m) = t {
                let m = g.m(m);
                self.look_at(g, m, q);
                t = m.snext;
            }
        }
        for i in sub.first..sub.first + sub.num {
            self.add_seg(g, i);
        }
        if self.newend > 32 {
            crate::fatal(&format!("R_Subsector: solidsegs overflow ({})", self.newend));
        }
    }

    fn add_seg(&mut self, g: &Game, i: usize) {
        let s = &g.segs[i];
        let a1 = self.angle_to(s.v1.x, s.v1.y);
        let a2 = self.angle_to(s.v2.x, s.v2.y);
        if a1.wrapping_sub(a2) >= ANG180 {
            return;
        }
        self.angle1 = a1;
        let (x1, x2) = match self.columns(a1, a2) {
            Some(c) => c,
            None => return,
        };
        let f = &g.sectors[self.front];
        if let Some(b) = s.back {
            let b = &g.sectors[b];
            if !(b.ceil <= f.floor || b.floor >= f.ceil) {
                if b.ceil != f.ceil || b.floor != f.floor {
                    return self.clip_pass(g, i, x1, x2);
                }
                if b.ceilpic == f.ceilpic && b.floorpic == f.floorpic && b.light == f.light && g.sides[s.side].mid == 0 {
                    return;
                }
                return self.clip_pass(g, i, x1, x2);
            }
        }
        self.clip_solid(g, i, x1, x2);
    }

    fn clip_solid(&mut self, g: &Game, seg: usize, first: i32, last: i32) {
        let mut s = 0;
        while self.closed[s].last < first - 1 {
            s += 1;
        }
        if first < self.closed[s].first {
            if last < self.closed[s].first - 1 {
                self.stretch(g, seg, first, last);
                if self.newend + 1 >= self.closed.len() {
                    crate::fatal("R_ClipSolidWallSegment: solidsegs overflow");
                }
                self.closed.copy_within(s..self.newend, s + 1);
                self.newend += 1;
                self.closed[s] = Run { first, last };
                return;
            }
            let e = self.closed[s].first - 1;
            self.stretch(g, seg, first, e);
            self.closed[s].first = first;
        }
        if last <= self.closed[s].last {
            return;
        }
        let mut n = s;
        loop {
            if last >= self.closed[n + 1].first - 1 {
                let (a, b) = (self.closed[n].last + 1, self.closed[n + 1].first - 1);
                self.stretch(g, seg, a, b);
                n += 1;
                if last <= self.closed[n].last {
                    self.closed[s].last = self.closed[n].last;
                    break;
                }
            } else {
                let a = self.closed[n].last + 1;
                self.stretch(g, seg, a, last);
                self.closed[s].last = last;
                break;
            }
        }
        if n == s {
            return;
        }
        // one entry too many is kept, as in the original
        while n != self.newend {
            n += 1;
            s += 1;
            self.closed[s] = self.closed[n];
        }
        self.newend = s + 1;
    }
    fn clip_pass(&mut self, g: &Game, seg: usize, first: i32, last: i32) {
        let mut s = 0;
        while self.closed[s].last < first - 1 {
            s += 1;
        }
        if first < self.closed[s].first {
            if last < self.closed[s].first - 1 {
                return self.stretch(g, seg, first, last);
            }
            let e = self.closed[s].first - 1;
            self.stretch(g, seg, first, e);
        }
        if last <= self.closed[s].last {
            return;
        }
        while last >= self.closed[s + 1].first - 1 {
            let (a, b) = (self.closed[s].last + 1, self.closed[s + 1].first - 1);
            self.stretch(g, seg, a, b);
            s += 1;
            if last <= self.closed[s].last {
                return;
            }
        }
        let a = self.closed[s].last + 1;
        self.stretch(g, seg, a, last);
    }

    // ---- walls ----
    fn true_scale(&self, x: i32, normal: u32, dist: i32) -> i32 {
        let a = self.xtoangle[x as usize];
        let g = ANG90.wrapping_add(self.viewangle).wrapping_add(a).wrapping_sub(normal);
        let p = fmul(self.projection, sin_a(g)).wrapping_shl(self.detail as u32);
        let w = fmul(dist, sin_a(ANG90.wrapping_add(a)));
        if w > p >> 16 { fdiv(p, w).clamp(256, 64 * FRACUNIT) } else { 64 * FRACUNIT }
    }

    fn seg_light(&self, g: &Game, s: &Seg, sector: usize) -> i32 {
        let mut q = self.lightstep(g.sectors[sector].light as i32);
        if s.v1.y == s.v2.y {
            q -= 1;
        } else if s.v1.x == s.v2.x {
            q += 1;
        }
        q.clamp(0, 15)
    }

    fn stretch(&mut self, g: &Game, segi: usize, x1: i32, x2: i32) {
        if x1 > x2 || self.stretches.len() >= MAXDRAWSEGS {
            return;
        }
        let seg = &g.segs[segi];
        let side = &g.sides[seg.side];
        let line = &g.lines[seg.line];
        self.seen_lines.push(seg.line);
        let normal = seg.angle.wrapping_add(ANG90);
        let diff = normal.wrapping_sub(self.angle1);
        let off = ((diff as i32).wrapping_abs() as u32).min(ANG90);
        let hyp = point_to_dist(self.viewx, self.viewy, seg.v1.x, seg.v1.y);
        let dist = fmul(hyp, sin_a(ANG90 - off));
        let scale1 = self.true_scale(x1, normal, dist);
        let (scale2, step) = if x2 > x1 {
            let s2 = self.true_scale(x2, normal, dist);
            (s2, (s2 - scale1) / (x2 - x1))
        } else {
            (scale1, 0)
        };
        let f = &g.sectors[self.front];
        let sky = g.tex.skyflat;
        let vz = self.viewz;
        let mut worldtop = f.ceil.wrapping_sub(vz);
        let worldbottom = f.floor.wrapping_sub(vz);
        let mut ds = Stretch {
            seg: segi, x1, x2, scale1, scale2, step, sil_bottom: true, sil_top: true, bheight: i32::MAX, theight: i32::MIN,
            top: Limit::Const(self.viewheight as i16), bottom: Limit::Const(-1), masked: None,
        };
        let (mut midtex, mut toptex, mut bottomtex) = (0, 0, 0);
        let (mut midmid, mut topmid, mut bottommid) = (0, 0, 0);
        let (mut markfloor, mut markceiling) = (true, true);
        let (mut worldhigh, mut worldlow) = (0, 0);
        let mut masked = false;
        let tr = &g.tex.textrans;
        match seg.back {
            None => {
                midtex = tr[side.mid as usize];
                midmid = if line.flags & 16 != 0 {
                    f.floor.wrapping_add(g.tex.heights[side.mid as usize]).wrapping_sub(vz)
                } else {
                    worldtop
                };
                midmid = midmid.wrapping_add(side.yoff);
            }
            Some(b) => {
                let b = &g.sectors[b];
                ds.top = Limit::None;
                ds.bottom = Limit::None;
                ds.sil_bottom = false;
                ds.sil_top = false;
                if f.floor > b.floor {
                    ds.sil_bottom = true;
                    ds.bheight = f.floor;
                } else if b.floor > vz {
                    ds.sil_bottom = true;
                }
                if f.ceil < b.ceil {
                    ds.sil_top = true;
                    ds.theight = f.ceil;
                } else if b.ceil < vz {
                    ds.sil_top = true;
                }
                if b.ceil <= f.floor {
                    ds.bottom = Limit::Const(-1);
                    ds.bheight = i32::MAX;
                    ds.sil_bottom = true;
                }
                if b.floor >= f.ceil {
                    ds.top = Limit::Const(self.viewheight as i16);
                    ds.theight = i32::MIN;
                    ds.sil_top = true;
                }
                worldhigh = b.ceil.wrapping_sub(vz);
                worldlow = b.floor.wrapping_sub(vz);
                if f.ceilpic == sky && b.ceilpic == sky {
                    worldtop = worldhigh;
                }
                markfloor = worldlow != worldbottom || b.floorpic != f.floorpic || b.light != f.light;
                markceiling = worldhigh != worldtop || b.ceilpic != f.ceilpic || b.light != f.light;
                if b.ceil <= f.floor || b.floor >= f.ceil {
                    markfloor = true;
                    markceiling = true;
                }
                if worldhigh < worldtop {
                    toptex = tr[side.top as usize];
                    topmid =
                        if line.flags & 8 != 0 { worldtop } else { worldhigh.wrapping_add(g.tex.heights[side.top as usize]) };
                }
                if worldlow > worldbottom {
                    bottomtex = tr[side.bottom as usize];
                    bottommid = if line.flags & 16 != 0 { worldtop } else { worldlow };
                }
                topmid = topmid.wrapping_add(side.yoff);
                bottommid = bottommid.wrapping_add(side.yoff);
                if side.mid != 0 {
                    masked = true;
                    ds.masked = Some(self.openings.len());
                    self.openings.resize(self.openings.len() + (x2 - x1 + 1) as usize, 0);
                }
            }
        }
        let centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(normal);
        let mut offset = fmul(hyp, sin_a(off));
        if diff < ANG180 {
            offset = offset.wrapping_neg();
        }
        offset = offset.wrapping_add(side.xoff).wrapping_add(seg.offset);
        let q = self.seg_light(g, seg, self.front);
        if f.floor >= vz {
            markfloor = false;
        }
        if f.ceil <= vz && f.ceilpic != sky {
            markceiling = false;
        }
        let cy = (self.centery << 16) >> 4;
        let edge = |h: i32| {
            let k = h >> 4;
            (cy.wrapping_sub(fmul(k, scale1)), fmul(step, k).wrapping_neg())
        };
        let (mut topfrac, topstep) = edge(worldtop);
        let (mut bottomfrac, bottomstep) = edge(worldbottom);
        let (mut pixhigh, pixhighstep) = edge(worldhigh);
        let (mut pixlow, pixlowstep) = edge(worldlow);
        if markceiling {
            self.ceilingplane = self.ceilingplane.map(|p| self.check_plane(p, x1, x2));
        }
        if markfloor {
            self.floorplane = self.floorplane.map(|p| self.check_plane(p, x1, x2));
        }
        let textured = midtex != 0 || toptex != 0 || bottomtex != 0 || masked;
        let mut scale = scale1;
        for x in x1..=x2 {
            let xi = x as usize;
            let (up, low) = (self.ceilingclip[xi] as i32, self.floorclip[xi] as i32);
            let yl = (topfrac.wrapping_add(HEIGHTUNIT - 1) >> 12).max(up + 1);
            if markceiling {
                let (t, b) = (up + 1, (yl - 1).min(low - 1));
                if t <= b {
                    if let Some(p) = self.ceilingplane {
                        self.planes[p].top[xi + 1] = t as i16;
                        self.planes[p].bottom[xi + 1] = b as i16;
                    }
                }
            }
            let yh = (bottomfrac >> 12).min(low - 1);
            if markfloor {
                let (t, b) = ((yh + 1).max(up + 1), low - 1);
                if t <= b {
                    if let Some(p) = self.floorplane {
                        self.planes[p].top[xi + 1] = t as i16;
                        self.planes[p].bottom[xi + 1] = b as i16;
                    }
                }
            }
            let (mut col, mut light, mut iscale) = (0, 0, 0);
            if textured {
                let a = centerangle.wrapping_add(self.xtoangle[xi]);
                col = offset.wrapping_sub(fmul(tan_i(fine(a)), dist)) >> 16;
                light = self.wall_light(q, scale);
                iscale = (0xffff_ffffu32 / (scale as u32).max(1)) as i32;
            }
            if midtex != 0 {
                self.draw_column(x, yl, yh, midmid, iscale, light, g.tex.column(midtex, col));
                self.ceilingclip[xi] = self.viewheight as i16;
                self.floorclip[xi] = -1;
            } else {
                if toptex != 0 {
                    let mid = (pixhigh >> 12).min(low - 1);
                    if mid >= yl {
                        self.draw_column(x, yl, mid, topmid, iscale, light, g.tex.column(toptex, col));
                        self.ceilingclip[xi] = mid as i16;
                    } else {
                        self.ceilingclip[xi] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xi] = (yl - 1) as i16;
                }
                if bottomtex != 0 {
                    let mid = (pixlow.wrapping_add(HEIGHTUNIT - 1) >> 12).max(self.ceilingclip[xi] as i32 + 1);
                    if mid <= yh {
                        self.draw_column(x, mid, yh, bottommid, iscale, light, g.tex.column(bottomtex, col));
                        self.floorclip[xi] = mid as i16;
                    } else {
                        self.floorclip[xi] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xi] = (yh + 1) as i16;
                }
                if let Some(m) = ds.masked {
                    self.openings[m + (x - x1) as usize] = col as i16;
                }
            }
            scale = scale.wrapping_add(step);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
            pixhigh = pixhigh.wrapping_add(pixhighstep);
            pixlow = pixlow.wrapping_add(pixlowstep);
        }
        let r = x1 as usize..=x2 as usize;
        if (ds.sil_top || masked) && ds.top == Limit::None {
            ds.top = Limit::Array(self.openings.len());
            self.openings.extend_from_slice(&self.ceilingclip[r.clone()]);
        }
        if (ds.sil_bottom || masked) && ds.bottom == Limit::None {
            ds.bottom = Limit::Array(self.openings.len());
            self.openings.extend_from_slice(&self.floorclip[r]);
        }
        if masked && !ds.sil_top {
            ds.sil_top = true;
            ds.theight = i32::MIN;
        }
        if masked && !ds.sil_bottom {
            ds.sil_bottom = true;
            ds.bheight = i32::MAX;
        }
        self.stretches.push(ds);
    }

    // ---- floors, ceilings, sky ----
    fn draw_plane(&mut self, g: &Game, pl: &Plane) {
        if pl.minx > pl.maxx {
            return;
        }
        if pl.pic == g.tex.skyflat {
            let iscale = (FRACUNIT * 320 / self.viewwidth) >> self.detail;
            for x in pl.minx..=pl.maxx {
                let (t, b) = (pl.top[x as usize + 1], pl.bottom[x as usize + 1]);
                if t <= b {
                    let col = self.viewangle.wrapping_add(self.xtoangle[x as usize]) >> 22;
                    self.draw_column(x, t as i32, b as i32, 100 * FRACUNIT, iscale, 0, g.tex.column(g.skytexture, col as i32));
                }
            }
            return;
        }
        let d = g.wad.data(g.tex.firstflat + g.tex.flattrans[pl.pic as usize] as usize);
        let pad: Vec<u8>;
        let flat: &[u8] = if d.len() >= 4096 {
            d
        } else {
            let mut v = d.to_vec();
            v.resize(4096, 0);
            pad = v;
            &pad
        };
        let height = pl.height.wrapping_sub(self.viewz).wrapping_abs();
        let q = self.lightstep(pl.light).clamp(0, 15);
        let a = self.viewangle.wrapping_sub(ANG90);
        let base = (fdiv(cos_a(a), self.projection), fdiv(sin_a(a), self.projection).wrapping_neg());
        let mut start = [0i32; 200];
        let rows = |x: i32| {
            let i = (x + 1) as usize;
            if x < pl.minx || x > pl.maxx || pl.top[i] == NOROWS { (1000, -1) } else { (pl.top[i] as i32, pl.bottom[i] as i32) }
        };
        for x in pl.minx..=pl.maxx + 1 {
            let (mut t1, mut b1) = rows(x - 1);
            let (mut t2, mut b2) = rows(x);
            while t1 < t2 && t1 <= b1 {
                self.draw_run(flat, t1, start[t1 as usize], x - 1, height, q, base);
                t1 += 1;
            }
            while b1 > b2 && b1 >= t1 {
                self.draw_run(flat, b1, start[b1 as usize], x - 1, height, q, base);
                b1 -= 1;
            }
            while t2 < t1 && t2 <= b2 {
                start[t2 as usize] = x;
                t2 += 1;
            }
            while b2 > b1 && b2 >= t2 {
                start[b2 as usize] = x;
                b2 -= 1;
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn draw_run(&mut self, flat: &[u8], y: i32, x1: i32, x2: i32, height: i32, q: i32, base: (i32, i32)) {
        let dist = fmul(height, self.yslope[y as usize]);
        let dx = fmul(dist, base.0);
        let dy = fmul(dist, base.1);
        let len = fmul(dist, self.distscale[x1 as usize]);
        let a = self.viewangle.wrapping_add(self.xtoangle[x1 as usize]);
        let px = self.viewx.wrapping_add(fmul(cos_a(a), len));
        let py = self.viewy.wrapping_neg().wrapping_sub(fmul(sin_a(a), len));
        let light = self.flat_light(q, dist);
        let pack = |a: i32, b: i32| ((a as u32) << 10 & 0xffff_0000) | ((b as u32) >> 6 & 0xffff);
        let mut n = pack(px, py);
        let step = pack(dx, dy);
        for x in x1..=x2 {
            let i = (n >> 4 & 0xfc0 | n >> 26) as usize;
            let c = self.colormaps[light * 256 + flat[i] as usize];
            self.put(x, y, c);
            n = n.wrapping_add(step);
        }
    }

    // ---- objects ----
    fn frame_of<'a>(&self, g: &'a Game, sprite: i32, frame: i32) -> &'a crate::textures::Frame {
        match g.tex.sprites.get(sprite as usize).and_then(|s| s.get((frame & 0x7fff) as usize)) {
            Some(f) => f,
            None => crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, frame)),
        }
    }
    fn look_at(&mut self, g: &Game, m: &Mobj, q: i32) {
        let ox = m.x.wrapping_sub(self.viewx);
        let oy = m.y.wrapping_sub(self.viewy);
        let depth = fmul(ox, self.viewcos).wrapping_add(fmul(oy, self.viewsin));
        if depth < 4 * FRACUNIT {
            return;
        }
        let a = fdiv(self.projection, depth);
        let side = fmul(ox, self.viewsin).wrapping_sub(fmul(oy, self.viewcos));
        if side.wrapping_abs() > depth.wrapping_shl(2) {
            return;
        }
        let f = self.frame_of(g, m.sprite, m.frame);
        let view = if f.rotate == 1 {
            (self.angle_to(m.x, m.y).wrapping_sub(m.angle).wrapping_add(ANG45 / 2 * 9) >> 29) as usize
        } else {
            0
        };
        let (pici, flip) = (f.lump[view] as usize, f.flip[view]);
        let pic = &g.tex.pics[pici];
        let left = side.wrapping_sub(pic.left << 16);
        let x1 = self.projection.wrapping_add(fmul(left, a)) >> 16;
        if x1 > self.viewwidth {
            return;
        }
        let x2 = (self.projection.wrapping_add(fmul(left.wrapping_add(pic.width << 16), a)) >> 16) - 1;
        if x2 < 0 || self.vis.len() >= MAXVISSPRITES {
            return;
        }
        let scale = a.wrapping_shl(self.detail as u32);
        let gzt = m.z.wrapping_add(pic.top << 16);
        let i = fdiv(FRACUNIT, a);
        let (mut startfrac, xiscale) = if flip { ((pic.width << 16) - 1, i.wrapping_neg()) } else { (0, i) };
        let cx1 = x1.max(0);
        startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(cx1 - x1));
        let light = if m.flags & MF_SHADOWED != 0 {
            None
        } else if self.fixed.is_some() {
            self.fixed
        } else if m.frame & 0x8000 != 0 {
            Some(0)
        } else {
            Some(self.wall_light(q, scale))
        };
        self.vis.push(Vis {
            x1: cx1, x2: x2.min(self.viewwidth - 1), gx: m.x, gy: m.y, gz: m.z, gzt, startfrac, scale, xiscale,
            texmid: gzt.wrapping_sub(self.viewz), pic: pici, light, color: (m.flags >> 26 & 3) as usize,
        });
    }

    fn limit(&self, l: Limit, i: usize) -> i32 {
        match l {
            Limit::Array(a) => self.openings[a + i] as i32,
            Limit::Const(c) => c as i32,
            Limit::None => 0,
        }
    }

    fn masked(&mut self, g: &Game, p: &Player, sector: usize) {
        let mut vis = std::mem::take(&mut self.vis);
        vis.sort_by_key(|v| v.scale);
        for v in &vis {
            self.draw_object(g, v);
        }
        self.vis = vis;
        for i in (0..self.stretches.len()).rev() {
            let d = self.stretches[i];
            if d.masked.is_some() {
                self.masked_wall(g, &d, d.x1, d.x2);
            }
        }
        let q = self.lightstep(g.sectors[sector].light as i32).clamp(0, 15);
        for s in &p.psprites {
            if let Some(st) = s.state {
                self.weapon(g, p, &g.states[st], s, q);
            }
        }
    }

    fn draw_object(&mut self, g: &Game, v: &Vis) {
        let mut top = [-2i16; 320];
        let mut bottom = [-2i16; 320];
        for i in (0..self.stretches.len()).rev() {
            let d = self.stretches[i];
            if d.x1 > v.x2 || d.x2 < v.x1 || (!d.sil_top && !d.sil_bottom && d.masked.is_none()) {
                continue;
            }
            let (r1, r2) = (d.x1.max(v.x1), d.x2.min(v.x2));
            let (lo, hi) = (d.scale1.min(d.scale2), d.scale1.max(d.scale2));
            if hi < v.scale || (lo < v.scale && !self.behind_seg(g, v, d.seg)) {
                if d.masked.is_some() {
                    self.masked_wall(g, &d, r1, r2);
                }
                continue;
            }
            let hb = d.sil_bottom && v.gz < d.bheight;
            let ht = d.sil_top && v.gzt > d.theight;
            for x in r1..=r2 {
                let (xi, k) = (x as usize, (x - d.x1) as usize);
                if hb && bottom[xi] == -2 {
                    bottom[xi] = self.limit(d.bottom, k) as i16;
                }
                if ht && top[xi] == -2 {
                    top[xi] = self.limit(d.top, k) as i16;
                }
            }
        }
        for x in v.x1..=v.x2 {
            let xi = x as usize;
            if bottom[xi] == -2 {
                bottom[xi] = self.viewheight as i16;
            }
            if top[xi] == -2 {
                top[xi] = -1;
            }
        }
        self.draw_vis(g, v, &top, &bottom);
    }
    /// true if the object is on the back side of the wall piece
    fn behind_seg(&self, g: &Game, v: &Vis, seg: usize) -> bool {
        let s = &g.segs[seg];
        let (dx, dy) = (s.v2.x.wrapping_sub(s.v1.x), s.v2.y.wrapping_sub(s.v1.y));
        point_on_node_side(v.gx, v.gy, s.v1.x, s.v1.y, dx, dy) != 0
    }

    fn draw_vis(&mut self, g: &Game, v: &Vis, top: &[i16; 320], bottom: &[i16; 320]) {
        let pic = &g.tex.pics[v.pic];
        let iscale = v.xiscale.wrapping_abs() >> self.detail;
        let mut frac = v.startfrac;
        for x in v.x1..=v.x2 {
            let c = frac >> 16;
            if c < 0 || c >= pic.width {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let s = Strips { data: &pic.data, start: pic.col(c), end: pic.data.len() };
            let lim = (top[x as usize] as i32, bottom[x as usize] as i32);
            self.draw_strips(x, &s, v.texmid, v.scale, iscale, v.light, v.color, lim);
            frac = frac.wrapping_add(v.xiscale);
        }
    }

    fn masked_wall(&mut self, g: &Game, d: &Stretch, x1: i32, x2: i32) {
        let seg = &g.segs[d.seg];
        let side = &g.sides[seg.side];
        let f = &g.sectors[seg.front];
        let b = &g.sectors[seg.back.unwrap()];
        let tex = g.tex.textrans[side.mid as usize];
        let q = self.seg_light(g, seg, seg.front);
        let mid = if g.lines[seg.line].flags & 16 != 0 {
            f.floor.max(b.floor).wrapping_add(g.tex.heights[tex as usize])
        } else {
            f.ceil.min(b.ceil)
        };
        let mid = mid.wrapping_sub(self.viewz).wrapping_add(side.yoff);
        let m = d.masked.unwrap();
        let t = &g.tex.textures[tex as usize];
        for x in x1..=x2 {
            let k = (x - d.x1) as usize;
            let c = self.openings[m + k];
            if c == i16::MAX {
                continue;
            }
            self.openings[m + k] = i16::MAX;
            let scale = d.scale1.wrapping_add((x - d.x1).wrapping_mul(d.step));
            let light = self.wall_light(q, scale);
            let iscale = (0xffff_ffffu32 / (scale as u32).max(1)) as i32;
            let col = t.cols[(c as i32 & t.mask) as usize];
            let (data, end): (&[u8], usize) = if col.patch >= 0 {
                let p = &g.tex.patches[col.patch as usize];
                (p, p.len())
            } else {
                (&t.comp, t.compsize)
            };
            if col.ofs < 3 {
                continue;
            }
            let s = Strips { data, start: col.ofs as usize - 3, end };
            let lim = (self.limit(d.top, k), self.limit(d.bottom, k));
            self.draw_strips(x, &s, mid, scale, iscale, Some(light), 0, lim);
        }
    }

    fn weapon(&mut self, g: &Game, p: &Player, st: &State, s: &Psp, q: i32) {
        let f = self.frame_of(g, st.sprite, st.frame);
        let (pici, flip) = (f.lump[0] as usize, f.flip[0]);
        let pic = &g.tex.pics[pici];
        let a = FRACUNIT * self.viewwidth / 320;
        let i = FRACUNIT * 320 / self.viewwidth;
        let left = s.sx.wrapping_sub(160 * FRACUNIT).wrapping_sub(pic.left << 16);
        let x1 = self.projection.wrapping_add(fmul(left, a)) >> 16;
        if x1 > self.viewwidth {
            return;
        }
        let x2 = (self.projection.wrapping_add(fmul(left.wrapping_add(pic.width << 16), a)) >> 16) - 1;
        if x2 < 0 {
            return;
        }
        let (mut startfrac, xiscale) = if flip { ((pic.width << 16) - 1, -i) } else { (0, i) };
        let cx1 = x1.max(0);
        startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(cx1 - x1));
        let inv = p.powers[PW_INVIS];
        let light = if inv > 4 * 32 || inv & 8 != 0 {
            None
        } else if self.fixed.is_some() {
            self.fixed
        } else if st.frame & 0x8000 != 0 {
            Some(0)
        } else {
            Some(self.wall_light(q, 47 << 12))
        };
        let v = Vis {
            x1: cx1, x2: x2.min(self.viewwidth - 1), gx: 0, gy: 0, gz: 0, gzt: 0, startfrac, scale: a << self.detail, xiscale,
            texmid: (100 * FRACUNIT + FRACUNIT / 2).wrapping_sub(s.sy.wrapping_sub(pic.top << 16)), pic: pici, light, color: 0,
        };
        self.draw_vis(g, &v, &[-1; 320], &[self.viewheight as i16; 320]);
    }
}

#[cfg(test)]
impl Renderer {
    /// The values of spec chapter 09 section 17.
    pub fn check_numbers(&mut self) {
        for (b, d, w) in [(11, 0, 320), (9, 0, 288), (10, 1, 160)] {
            self.set_view_size(b, d);
            assert_eq!(self.viewwidth, w);
            assert_eq!(self.xtoangle[0], 0x2008_0000);
            assert_eq!(self.xtoangle[w as usize / 2], 0);
            assert_eq!(self.angletox[2048], w / 2);
        }
        self.set_view_size(10, 0);
        assert_eq!(self.xtoangle[319], 0xE020_0000);
        for (j, l) in [(0, 0), (4, 4), (9, 12), (19, 16), (39, 18), (127, 20)] {
            assert_eq!(self.flat_light(10, j << 20), l);
        }
        assert_eq!(self.flat_light(8, 9 << 20), 20);
        assert_eq!((self.wall_light(10, 0), self.wall_light(10, 47 << 12)), (20, 0));
    }
}
