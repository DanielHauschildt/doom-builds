//! Chapter 09: the software renderer.
use crate::data::*;
use crate::game::*;
use crate::math::*;
use crate::p_map::point_on_node_side;
use crate::rdata::RData;
use crate::video::*;
use crate::wad::{i16at, i32at, Wad};

const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = 320 * 64;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXSHORT: i16 = 0x7fff;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const NOMAP: usize = usize::MAX;
const FUZZ: [i8; 50] = [1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1,
    -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1];

/// finetangent followed by finesine, as laid out in the original (§6.4).
fn ft(i: usize) -> i32 { if i < 4096 { FINETANGENT[i] } else { FINESINE[i - 4096] } }

#[derive(Clone)]
struct Visplane { height: i32, picnum: i32, light: i32, minx: i32, maxx: i32, top: [u8; 322], bottom: [u8; 322] }
#[derive(Clone, Copy, PartialEq)]
enum Clip { None, ScreenHeight, NegOne, Pool(i32) }
#[derive(Clone, Copy)]
struct DrawSeg { seg: usize, x1: i32, x2: i32, scale1: i32, scale2: i32, step: i32, sil: i32, bsil: i32, tsil: i32, top: Clip, bottom: Clip, masked: Option<i32> }
#[derive(Clone, Copy, Default)]
struct VisSprite { x1: i32, x2: i32, gx: i32, gy: i32, gz: i32, gzt: i32, startfrac: i32, scale: i32, xiscale: i32, texmid: i32, patch: usize, cmap: usize, flags: i32 }
#[derive(Clone, Copy, PartialEq)]
enum ColFunc { Normal, Fuzz, Trans(usize) }
#[derive(Clone, Copy, Default)]
struct Dc { cmap: usize, x: i32, yl: i32, yh: i32, iscale: i32, texmid: i32 }
/// A column source: bytes of a patch lump or of a texture's composite block.
#[derive(Clone, Copy)]
enum Src { Lump(usize), Comp(usize) }

pub struct Renderer {
    pub fb: Vec<u8>, pub bg: Vec<u8>, pub stbg: Vec<u8>,
    pub skytexture: usize,
    pub setsizeneeded: bool, pub setblocks: i32, pub setdetail: i32,
    pub scaledviewwidth: i32, pub viewwidth: i32, pub viewheight: i32, pub viewwindowx: i32, pub viewwindowy: i32,
    detailshift: i32, centerx: i32, centery: i32, centerxfrac: i32, centeryfrac: i32, projection: i32,
    viewangletox: Vec<i32>, xtoviewangle: Vec<u32>, clipangle: u32,
    pspritescale: i32, pspriteiscale: i32, yslope: Vec<i32>, distscale: Vec<i32>,
    scalelight: [[usize; 48]; 16], zlight: [[usize; 128]; 16],
    viewx: i32, viewy: i32, viewz: i32, viewangle: u32, viewcos: i32, viewsin: i32, extralight: i32, fixedcolormap: usize,
    solidsegs: Vec<(i32, i32)>, newend: usize,
    drawsegs: Vec<DrawSeg>, visplanes: Vec<Visplane>, lastvisplane: usize,
    openings: Vec<i16>, lastopening: i32, ceilingclip: [i16; 320], floorclip: [i16; 320],
    vissprites: Vec<VisSprite>,
    floorplane: Option<usize>, ceilingplane: Option<usize>,
    frontsector: usize, backsector: usize, rw_angle1: u32, rw_scalestep: i32,
    rw_toptexturemid: i32, rw_bottomtexturemid: i32,
    cachedheight: [i32; 200], cacheddistance: [i32; 200], cachedxstep: [i32; 200], cachedystep: [i32; 200],
    basexscale: i32, baseyscale: i32, spanstart: [i32; 201],
    fuzzpos: usize, dc: Dc, colfunc: ColFunc,
    planeheight: i32, planelight: usize, planesrc: usize,
}
impl Default for Renderer { fn default() -> Self { Self::with_screens(0) } }

impl Renderer {
    pub fn new() -> Renderer { Self::with_screens(1) }
    fn with_screens(n: usize) -> Renderer {
        let mut r = Renderer {
            fb: vec![0; W * H * n], bg: vec![0; W * H * n], stbg: vec![0; W * 32 * n], skytexture: 0, setsizeneeded: true, setblocks: 9, setdetail: 0,
            scaledviewwidth: 0, viewwidth: 0, viewheight: 0, viewwindowx: 0, viewwindowy: 0, detailshift: 0, centerx: 0, centery: 0,
            centerxfrac: 0, centeryfrac: 0, projection: 0, viewangletox: vec![], xtoviewangle: vec![], clipangle: 0, pspritescale: 0,
            pspriteiscale: 0, yslope: vec![], distscale: vec![], scalelight: [[0; 48]; 16], zlight: [[0; 128]; 16], viewx: 0, viewy: 0, viewz: 0,
            viewangle: 0, viewcos: 0, viewsin: 0, extralight: 0, fixedcolormap: 0, solidsegs: vec![(0, 0); 400 * n], newend: 0, drawsegs: vec![],
            visplanes: vec![], lastvisplane: 0, openings: vec![0; MAXOPENINGS * 8 * n], lastopening: 0, ceilingclip: [0; 320], floorclip: [0; 320],
            vissprites: vec![], floorplane: None, ceilingplane: None, frontsector: 0, backsector: 0, rw_angle1: 0, rw_scalestep: 0, rw_toptexturemid: 0,
            rw_bottomtexturemid: 0, cachedheight: [0; 200], cacheddistance: [0; 200], cachedxstep: [0; 200], cachedystep: [0; 200], basexscale: 0,
            baseyscale: 0, spanstart: [0; 201], fuzzpos: 0, dc: Dc::default(), colfunc: ColFunc::Normal, planeheight: 0, planelight: 0, planesrc: 0,
        };
        for i in 0..16 {
            for j in 0..128 {
                let s = fixed_div(160 * FRACUNIT, (j as i32 + 1) << 20) >> 12;
                r.zlight[i][j] = ((15 - i as i32) * 4 - s / 2).clamp(0, 31) as usize;
            }
        }
        r
    }
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) { self.setsizeneeded = true; self.setblocks = blocks; self.setdetail = detail; }
    /// §5.2
    pub fn execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        if self.setblocks == 11 { self.scaledviewwidth = 320; self.viewheight = 200; }
        else { self.scaledviewwidth = self.setblocks * 32; self.viewheight = (self.setblocks * 168 / 10) & !7; }
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        let vw = self.viewwidth;
        self.centery = self.viewheight / 2;
        self.centerx = vw / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (168 - self.viewheight) >> 1 };
        // §4.2
        let focal = fixed_div(self.centerxfrac, FINETANGENT[3072]);
        self.viewangletox = (0..4096).map(|i| {
            let t = FINETANGENT[i];
            if t > 2 * FRACUNIT { -1 } else if t < -2 * FRACUNIT { vw + 1 }
            else { ((self.centerxfrac - fixed_mul(t, focal) + FRACUNIT - 1) >> 16).clamp(-1, vw + 1) }
        }).collect();
        self.xtoviewangle = (0..=vw).map(|x| {
            let i = self.viewangletox.iter().position(|&v| v <= x).unwrap_or(0) as u32;
            (i << 19).wrapping_sub(ANG90)
        }).collect();
        for v in self.viewangletox.iter_mut() { if *v == -1 { *v = 0; } else if *v == vw + 1 { *v = vw; } }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * vw / 320;
        self.pspriteiscale = FRACUNIT * 320 / vw;
        self.yslope = (0..self.viewheight).map(|i| {
            let dy = abs32(((i - self.viewheight / 2) << 16) + FRACUNIT / 2);
            fixed_div((vw << self.detailshift) / 2 * FRACUNIT, dy)
        }).collect();
        self.distscale = (0..vw as usize).map(|i| fixed_div(FRACUNIT, abs32(acos(self.xtoviewangle[i])))).collect();
        for i in 0..16 { for j in 0..48 {
            self.scalelight[i][j] = ((15 - i as i32) * 4 - j as i32 * 320 / (vw << self.detailshift) / 2).clamp(0, 31) as usize;
        } }
    }

    // ---- §6 helpers
    fn ang(&self, x: i32, y: i32) -> u32 { point_to_angle(self.viewx, self.viewy, x, y) }
    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let (mut dx, mut dy) = (abs32(x - self.viewx), abs32(y - self.viewy));
        if dy > dx { std::mem::swap(&mut dx, &mut dy); }
        if dx == 0 { return 0; }
        let a = TANTOANGLE[((fixed_div(dy, dx) >> 5) as usize).min(2048)].wrapping_add(ANG90);
        fixed_div(dx, asin(a))
    }
    fn scale_from_angle(&self, vis: u32, normal: u32, dist: i32) -> i32 {
        let sa = asin(ANG90.wrapping_add(vis.wrapping_sub(self.viewangle)));
        let sb = asin(ANG90.wrapping_add(vis.wrapping_sub(normal)));
        let num = fixed_mul(self.projection, sb) << self.detailshift;
        let den = fixed_mul(dist, sa);
        if den > (num >> 16) { fixed_div(num, den).clamp(256, 64 * FRACUNIT) } else { 64 * FRACUNIT }
    }
    fn lights(&self, light: i32, adj: i32) -> &[usize; 48] { &self.scalelight[((light >> 4) + self.extralight + adj).clamp(0, 15) as usize] }
    fn clip(&self, c: Clip, x: i32) -> i32 {
        match c { Clip::ScreenHeight => self.viewheight, Clip::Pool(b) => self.openings[(b + x) as usize] as i32, _ => -1 }
    }

    // ---- §12 drawers
    /// `src[pos + k]`, with the beyond-the-end model of §3.1.
    fn texel_window(src: &[u8], pos: i32, comp: bool, buf: &mut [u8; 128]) {
        for (k, b) in buf.iter_mut().enumerate() {
            let i = pos + k as i32;
            *b = if i < 0 { 0 } else if (i as usize) < src.len() { src[i as usize] } else if comp {
                let al = (src.len() as i32 + 7) & !7;
                match i - al { o @ 0..=3 => (al + 40).to_le_bytes()[o as usize], 16 => 1, o @ 20..=23 => 0x1D4A11i32.to_le_bytes()[(o - 20) as usize], _ => 0 }
            } else { 0 };
        }
    }
    fn column(&mut self, r: &RData, w: &Wad, src: Src, pos: i32) {
        let d = self.dc;
        let maps = &r.colormaps;
        let (sx, low) = (self.viewwindowx + (d.x << self.detailshift), self.detailshift != 0);
        if self.colfunc == ColFunc::Fuzz {
            let yl = d.yl.max(1);
            let yh = if d.yh == self.viewheight - 1 { self.viewheight - 2 } else { d.yh };
            let mut o = ((yl + self.viewwindowy) * 320 + sx) as usize;
            for _ in yl..=yh {
                let f = FUZZ[self.fuzzpos] as isize * 320;
                self.fb[o] = maps[6 * 256 + self.fb[(o as isize + f) as usize] as usize];
                if low { self.fb[o + 1] = maps[6 * 256 + self.fb[(o as isize + 1 + f) as usize] as usize]; }
                self.fuzzpos = (self.fuzzpos + 1) % 50;
                o += 320;
            }
            return;
        }
        if d.yh < d.yl { return; }
        let (data, comp) = match src { Src::Lump(l) => (w.data(l), false), Src::Comp(t) => (&r.textures[t].composite.as_ref().unwrap()[..], true) };
        let cmap = &maps[d.cmap * 256..d.cmap * 256 + 256];
        let mut o = ((d.yl + self.viewwindowy) * 320 + sx) as usize;
        let mut frac = d.texmid + (d.yl - self.centery) * d.iscale;
        if let ColFunc::Trans(t) = self.colfunc {
            let tr = &r.translations[t];
            for _ in d.yl..=d.yh {
                let i = pos + (frac >> 16);
                let s = if i < 0 || (frac >> 16) < 0 { 0 } else { data.get(i as usize).copied().unwrap_or(0) };
                let px = cmap[tr[s as usize] as usize];
                self.fb[o] = px;
                if low { self.fb[o + 1] = px; }
                o += 320; frac += d.iscale;
            }
            return;
        }
        let mut buf = [0u8; 128];
        let win: &[u8] = if pos >= 0 && pos as usize + 128 <= data.len() { &data[pos as usize..pos as usize + 128] } else { Self::texel_window(data, pos, comp, &mut buf); &buf };
        for _ in d.yl..=d.yh {
            let px = cmap[win[((frac >> 16) & 127) as usize] as usize];
            self.fb[o] = px;
            if low { self.fb[o + 1] = px; }
            o += 320; frac += d.iscale;
        }
    }
    /// R_GetColumn
    fn get_column(r: &mut RData, w: &Wad, tex: usize, col: i32) -> (Src, i32) {
        let t = &r.textures[tex];
        let c = (col & t.widthmask) as usize;
        let (l, o) = (t.collump[c], t.colofs[c]);
        if l > 0 { return (Src::Lump(l as usize), o); }
        r.generate_composite(w, tex);
        (Src::Comp(tex), o)
    }
    fn wall_column(&mut self, g: &mut Game, tex: usize, col: i32, yl: i32, yh: i32, texmid: i32) {
        if yh < yl { return; }
        let (s, o) = Self::get_column(&mut g.r, &g.wad, tex, col);
        self.dc.yl = yl; self.dc.yh = yh; self.dc.texmid = texmid;
        self.column(&g.r, &g.wad, s, o);
    }
    /// §9.1. `p` is the position of the first post header, which may lie before the block (Medusa).
    fn masked_column(&mut self, r: &RData, w: &Wad, src: Src, p: i32, scale: i32, topscr: i32, top: Clip, bot: Clip, clips: Option<(&[i32; 320], &[i32; 320])>) {
        if p < 0 { return; }
        let data = match src { Src::Lump(l) => w.data(l), Src::Comp(t) => &r.textures[t].composite.as_ref().unwrap()[..] };
        let base = self.dc.texmid;
        let x = self.dc.x;
        let (ct, cb) = match clips { Some((t, b)) => (t[x as usize], b[x as usize]), None => (self.clip(top, x), self.clip(bot, x)) };
        let mut p = p as usize;
        while p + 1 < data.len() && data[p] != 0xFF {
            let (td, len) = (data[p] as i32, data[p + 1] as i32);
            let ts = topscr + scale * td;
            let bs = ts + scale * len;
            let yl = ((ts + FRACUNIT - 1) >> 16).max(ct + 1);
            let yh = ((bs - 1) >> 16).min(cb - 1);
            if yl <= yh {
                self.dc.yl = yl; self.dc.yh = yh;
                self.dc.texmid = base - (td << 16);
                self.column(r, w, src, p as i32 + 3);
            }
            p += len as usize + 4;
        }
        self.dc.texmid = base;
    }

    // ---- §6.6
    pub fn render_player_view(&mut self, g: &mut Game, pn: usize) {
        let p = &g.players[pn];
        let Some(mo) = g.mobjs.get(p.mo).copied() else { return };
        self.viewx = mo.x; self.viewy = mo.y; self.viewangle = mo.angle; self.viewz = p.viewz;
        self.extralight = p.extralight;
        self.viewsin = asin(self.viewangle); self.viewcos = acos(self.viewangle);
        self.fixedcolormap = if p.fixedcolormap != 0 { p.fixedcolormap as usize } else { NOMAP };
        g.validcount += 1;
        // clear
        self.solidsegs[0] = (-0x7fffffff, -1);
        self.solidsegs[1] = (self.viewwidth, 0x7fffffff);
        self.newend = 2;
        self.drawsegs.clear();
        self.floorclip.fill(self.viewheight as i16);
        self.ceilingclip.fill(-1);
        self.lastvisplane = 0; self.lastopening = 0;
        self.cachedheight.fill(0);
        let a = self.viewangle.wrapping_sub(ANG90);
        self.basexscale = fixed_div(acos(a), self.centerxfrac);
        self.baseyscale = -fixed_div(asin(a), self.centerxfrac);
        self.vissprites.clear();
        self.colfunc = ColFunc::Normal;
        self.bsp_node(g, g.nodes.len() as i32 - 1);
        self.draw_planes(g);
        self.draw_masked(g, pn);
    }

    // ---- §7
    fn bsp_node(&mut self, g: &mut Game, n: i32) {
        if n & NF_SUBSECTOR != 0 { self.subsector(g, if n == -1 { 0 } else { (n & !NF_SUBSECTOR) as usize }); return; }
        let node = g.nodes[n as usize];
        let s = point_on_node_side(self.viewx, self.viewy, &node);
        self.bsp_node(g, node.children[s]);
        if self.check_bbox(&node.bbox[s ^ 1]) { self.bsp_node(g, node.children[s ^ 1]); }
    }
    /// Clips a view-relative angle pair to the view and returns screen columns.
    fn clip_angles(&self, a1: u32, a2: u32, span: u32) -> Option<(i32, i32)> {
        let (mut a1, mut a2) = (a1, a2);
        let ca = self.clipangle;
        let mut t = a1.wrapping_add(ca);
        if t > 2 * ca { t -= 2 * ca; if t >= span { return None; } a1 = ca; }
        t = ca.wrapping_sub(a2);
        if t > 2 * ca { t -= 2 * ca; if t >= span { return None; } a2 = ca.wrapping_neg(); }
        Some((self.viewangletox[(a1.wrapping_add(ANG90) >> 19) as usize], self.viewangletox[(a2.wrapping_add(ANG90) >> 19) as usize]))
    }
    fn check_bbox(&self, b: &[i32; 4]) -> bool {
        const CC: [[usize; 4]; 12] = [[3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0; 4], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0], [0; 4]];
        let bx = if self.viewx <= b[BOXLEFT] { 0 } else if self.viewx < b[BOXRIGHT] { 1 } else { 2 };
        let by = if self.viewy >= b[BOXTOP] { 0 } else if self.viewy > b[BOXBOTTOM] { 1 } else { 2 };
        let pos = by * 4 + bx;
        if pos == 5 { return true; }
        let c = CC[pos];
        let a1 = self.ang(b[c[0]], b[c[1]]).wrapping_sub(self.viewangle);
        let a2 = self.ang(b[c[2]], b[c[3]]).wrapping_sub(self.viewangle);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 { return true; }
        let Some((x1, x2)) = self.clip_angles(a1, a2, span) else { return false };
        if x1 == x2 { return false; }
        let x2 = x2 - 1;
        let mut s = 0;
        while self.solidsegs[s].1 < x2 { s += 1; }
        !(x1 >= self.solidsegs[s].0 && x2 <= self.solidsegs[s].1)
    }
    fn subsector(&mut self, g: &mut Game, n: usize) {
        let sub = g.subsectors[n];
        self.frontsector = sub.sector;
        let s = g.sectors[sub.sector].clone();
        let sky = g.r.skyflatnum;
        self.floorplane = if s.floorheight < self.viewz { Some(self.find_plane(sky, s.floorheight, s.floorpic, s.lightlevel)) } else { None };
        self.ceilingplane = if s.ceilingheight > self.viewz || s.ceilingpic == sky { Some(self.find_plane(sky, s.ceilingheight, s.ceilingpic, s.lightlevel)) } else { None };
        self.add_sprites(g, sub.sector);
        for i in sub.firstline..sub.firstline + sub.numlines { self.add_line(g, i); }
    }
    fn add_line(&mut self, g: &mut Game, i: usize) {
        let seg = g.segs[i];
        let (v1, v2) = (g.vertexes[seg.v1], g.vertexes[seg.v2]);
        let a1 = self.ang(v1.0, v1.1);
        let a2 = self.ang(v2.0, v2.1);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 { return; }
        self.rw_angle1 = a1;
        let Some((x1, x2)) = self.clip_angles(a1.wrapping_sub(self.viewangle), a2.wrapping_sub(self.viewangle), span) else { return };
        if x1 == x2 { return; }
        self.backsector = seg.back;
        if seg.back != NIL {
            let (f, b) = (&g.sectors[self.frontsector], &g.sectors[seg.back]);
            if !(b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight) {
                if b.ceilingheight == f.ceilingheight && b.floorheight == f.floorheight && b.ceilingpic == f.ceilingpic && b.floorpic == f.floorpic
                    && b.lightlevel == f.lightlevel && g.sides[seg.side].mid == 0 { return; }
                self.clip_pass(g, i, x1, x2 - 1);
                return;
            }
        }
        self.clip_solid(g, i, x1, x2 - 1);
    }
    fn clip_solid(&mut self, g: &mut Game, sg: usize, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall(g, sg, first, last);
                let mut n = self.newend;
                self.newend += 1;
                while n != start { self.solidsegs[n] = self.solidsegs[n - 1]; n -= 1; }
                self.solidsegs[n] = (first, last);
                return;
            }
            self.store_wall(g, sg, first, self.solidsegs[start].0 - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 { return; }
        let mut next = start;
        'crunch: {
            while last >= self.solidsegs[next + 1].0 - 1 {
                self.store_wall(g, sg, self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
                next += 1;
                if last <= self.solidsegs[next].1 { self.solidsegs[start].1 = self.solidsegs[next].1; break 'crunch; }
            }
            self.store_wall(g, sg, self.solidsegs[next].1 + 1, last);
            self.solidsegs[start].1 = last;
        }
        if next == start { return; }
        loop {
            let old = next;
            next += 1;
            if old == self.newend { break; }
            start += 1;
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }
    fn clip_pass(&mut self, g: &mut Game, sg: usize, first: i32, last: i32) {
        let mut s = 0;
        while self.solidsegs[s].1 < first - 1 { s += 1; }
        if first < self.solidsegs[s].0 {
            if last < self.solidsegs[s].0 - 1 { self.store_wall(g, sg, first, last); return; }
            self.store_wall(g, sg, first, self.solidsegs[s].0 - 1);
        }
        if last <= self.solidsegs[s].1 { return; }
        while last >= self.solidsegs[s + 1].0 - 1 {
            self.store_wall(g, sg, self.solidsegs[s].1 + 1, self.solidsegs[s + 1].0 - 1);
            s += 1;
            if last <= self.solidsegs[s].1 { return; }
        }
        self.store_wall(g, sg, self.solidsegs[s].1 + 1, last);
    }

    // ---- §8.2
    fn store_wall(&mut self, g: &mut Game, sg: usize, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS { return; }
        let seg = g.segs[sg];
        g.lines[seg.line].flags |= ML_MAPPED;
        let lflags = g.lines[seg.line].flags;
        let side = g.sides[seg.side].clone();
        let (v1, v2) = (g.vertexes[seg.v1], g.vertexes[seg.v2]);
        let normal = seg.angle.wrapping_add(ANG90);
        let off = (abs32(normal.wrapping_sub(self.rw_angle1) as i32) as u32).min(ANG90);
        let hyp = self.point_to_dist(v1.0, v1.1);
        let dist = fixed_mul(hyp, asin(ANG90 - off));
        let stopx = stop + 1;
        let scale1 = self.scale_from_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]), normal, dist);
        let mut scale2 = scale1;
        let mut dstep = 0;
        if stop > start {
            scale2 = self.scale_from_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]), normal, dist);
            self.rw_scalestep = (scale2 - scale1) / (stop - start);
            dstep = self.rw_scalestep;
        }
        let vz = self.viewz;
        let f = g.sectors[self.frontsector].clone();
        let mut ds = DrawSeg { seg: sg, x1: start, x2: stop, scale1, scale2, step: dstep, sil: 0, bsil: 0, tsil: 0, top: Clip::None, bottom: Clip::None, masked: None };
        let mut worldtop = f.ceilingheight - vz;
        let mut worldbottom = f.floorheight - vz;
        let (mut midtex, mut toptex, mut bottex, mut masked) = (0usize, 0usize, 0usize, false);
        let (mut worldhigh, mut worldlow) = (0, 0);
        let (mut markfloor, mut markceiling);
        let mut midmid = 0;
        let sky = g.r.skyflatnum;
        let th = |t: i32| g.r.textures[t as usize].height << 16;
        let tt = |t: i32| g.r.texturetranslation[t as usize] as usize;
        let two = self.backsector != NIL;
        if !two {
            midtex = tt(side.mid);
            markfloor = true; markceiling = true;
            midmid = if lflags & ML_DONTPEGBOTTOM != 0 { f.floorheight + th(side.mid) - vz } else { worldtop } + side.rowoffset;
            ds.sil = 3; ds.top = Clip::ScreenHeight; ds.bottom = Clip::NegOne; ds.bsil = MAXINT; ds.tsil = MININT;
        } else {
            let b = &g.sectors[self.backsector];
            if f.floorheight > b.floorheight { ds.sil = SIL_BOTTOM; ds.bsil = f.floorheight; }
            else if b.floorheight > vz { ds.sil = SIL_BOTTOM; ds.bsil = MAXINT; }
            if f.ceilingheight < b.ceilingheight { ds.sil |= SIL_TOP; ds.tsil = f.ceilingheight; }
            else if b.ceilingheight < vz { ds.sil |= SIL_TOP; ds.tsil = MININT; }
            if b.ceilingheight <= f.floorheight { ds.bottom = Clip::NegOne; ds.bsil = MAXINT; ds.sil |= SIL_BOTTOM; }
            if b.floorheight >= f.ceilingheight { ds.top = Clip::ScreenHeight; ds.tsil = MININT; ds.sil |= SIL_TOP; }
            worldhigh = b.ceilingheight - vz;
            worldlow = b.floorheight - vz;
            if f.ceilingpic == sky && b.ceilingpic == sky { worldtop = worldhigh; }
            markfloor = worldlow != worldbottom || b.floorpic != f.floorpic || b.lightlevel != f.lightlevel;
            markceiling = worldhigh != worldtop || b.ceilingpic != f.ceilingpic || b.lightlevel != f.lightlevel;
            if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight { markceiling = true; markfloor = true; }
            if worldhigh < worldtop {
                toptex = tt(side.top);
                self.rw_toptexturemid = if lflags & ML_DONTPEGTOP != 0 { worldtop } else { b.ceilingheight + th(side.top) - vz };
            }
            if worldlow > worldbottom {
                bottex = tt(side.bottom);
                self.rw_bottomtexturemid = if lflags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
            }
            self.rw_toptexturemid += side.rowoffset;
            self.rw_bottomtexturemid += side.rowoffset;
            if side.mid != 0 {
                masked = true;
                ds.masked = Some(self.lastopening - start);
                self.lastopening += stopx - start;
            }
        }
        let segtextured = midtex | toptex | bottex != 0 || masked;
        let mut rw_offset = 0;
        let mut centerangle = 0u32;
        let mut lights = [0usize; 48];
        if segtextured {
            let d = normal.wrapping_sub(self.rw_angle1);
            let mut oa = if d > ANG180 { d.wrapping_neg() } else { d };
            if oa > ANG90 { oa = ANG90; }
            rw_offset = fixed_mul(hyp, asin(oa));
            if d < ANG180 { rw_offset = -rw_offset; }
            rw_offset += side.textureoffset + seg.offset;
            centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(normal);
            lights = if self.fixedcolormap != NOMAP { [self.fixedcolormap; 48] } else {
                *self.lights(f.lightlevel, if v1.1 == v2.1 { -1 } else if v1.0 == v2.0 { 1 } else { 0 })
            };
        }
        if f.floorheight >= vz { markfloor = false; }
        if f.ceilingheight <= vz && f.ceilingpic != sky { markceiling = false; }
        worldtop >>= 4; worldbottom >>= 4;
        let cy = self.centeryfrac >> 4;
        let step = self.rw_scalestep;
        let topstep = -fixed_mul(step, worldtop);
        let mut topfrac = cy - fixed_mul(worldtop, scale1);
        let bottomstep = -fixed_mul(step, worldbottom);
        let mut bottomfrac = cy - fixed_mul(worldbottom, scale1);
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if two {
            worldhigh >>= 4; worldlow >>= 4;
            if worldhigh < worldtop { pixhigh = cy - fixed_mul(worldhigh, scale1); pixhighstep = -fixed_mul(step, worldhigh); }
            if worldlow > worldbottom { pixlow = cy - fixed_mul(worldlow, scale1); pixlowstep = -fixed_mul(step, worldlow); }
        }
        if markceiling { if let Some(p) = self.ceilingplane { self.ceilingplane = Some(self.check_plane(p, start, stop)); } }
        if markfloor { if let Some(p) = self.floorplane { self.floorplane = Some(self.check_plane(p, start, stop)); } }
        // ---- §8.3
        let mut scale = scale1;
        self.colfunc = ColFunc::Normal;
        for x in start..stopx {
            let xi = x as usize;
            let cc = self.ceilingclip[xi] as i32;
            let fc = self.floorclip[xi] as i32;
            let yl = ((topfrac + 4095) >> 12).max(cc + 1);
            if markceiling {
                let (t, b) = (cc + 1, (yl - 1).min(fc - 1));
                if t <= b { if let Some(p) = self.ceilingplane { let p = &mut self.visplanes[p]; p.top[xi + 1] = t as u8; p.bottom[xi + 1] = b as u8; } }
            }
            let yh = (bottomfrac >> 12).min(fc - 1);
            if markfloor {
                let (t, b) = ((yh + 1).max(cc + 1), fc - 1);
                if t <= b { if let Some(p) = self.floorplane { let p = &mut self.visplanes[p]; p.top[xi + 1] = t as u8; p.bottom[xi + 1] = b as u8; } }
            }
            let mut tc = 0;
            if segtextured {
                let a = (centerangle.wrapping_add(self.xtoviewangle[xi]) >> 19) as usize;
                tc = (rw_offset - fixed_mul(ft(a), dist)) >> 16;
                self.dc.cmap = lights[((scale as u32 >> 12) as usize).min(47)];
                self.dc.x = x;
                self.dc.iscale = (0xFFFF_FFFFu32 / scale as u32) as i32;
            }
            if midtex != 0 {
                self.wall_column(g, midtex, tc, yl, yh, midmid);
                self.ceilingclip[xi] = self.viewheight as i16;
                self.floorclip[xi] = -1;
            } else if !two {
                self.ceilingclip_marks(xi, yl, yh, markceiling, markfloor);
            } else {
                if toptex != 0 {
                    let mid = (pixhigh >> 12).min(fc - 1);
                    pixhigh += pixhighstep;
                    if mid >= yl { self.wall_column(g, toptex, tc, yl, mid, self.rw_toptexturemid); self.ceilingclip[xi] = mid as i16; }
                    else { self.ceilingclip[xi] = (yl - 1) as i16; }
                } else if markceiling { self.ceilingclip[xi] = (yl - 1) as i16; }
                if bottex != 0 {
                    let mid = ((pixlow + 4095) >> 12).max(self.ceilingclip[xi] as i32 + 1);
                    pixlow += pixlowstep;
                    if mid <= yh { self.wall_column(g, bottex, tc, mid, yh, self.rw_bottomtexturemid); self.floorclip[xi] = mid as i16; }
                    else { self.floorclip[xi] = (yh + 1) as i16; }
                } else if markfloor { self.floorclip[xi] = (yh + 1) as i16; }
                if let Some(b) = ds.masked { self.openings[(b + x) as usize] = tc as i16; }
            }
            scale += step; topfrac += topstep; bottomfrac += bottomstep;
        }
        // ----
        if (ds.sil & SIL_TOP != 0 || masked) && ds.top == Clip::None { ds.top = self.save_clip(true, start, stopx); }
        if (ds.sil & SIL_BOTTOM != 0 || masked) && ds.bottom == Clip::None { ds.bottom = self.save_clip(false, start, stopx); }
        if masked && ds.sil & SIL_TOP == 0 { ds.sil |= SIL_TOP; ds.tsil = MININT; }
        if masked && ds.sil & SIL_BOTTOM == 0 { ds.sil |= SIL_BOTTOM; ds.bsil = MAXINT; }
        self.drawsegs.push(ds);
    }
    /// A one-sided wall without a texture goes through the two-sided branch of R_RenderSegLoop.
    fn ceilingclip_marks(&mut self, xi: usize, yl: i32, yh: i32, mc: bool, mf: bool) {
        if mc { self.ceilingclip[xi] = (yl - 1) as i16; }
        if mf { self.floorclip[xi] = (yh + 1) as i16; }
    }
    fn save_clip(&mut self, ceil: bool, start: i32, stopx: i32) -> Clip {
        let base = self.lastopening - start;
        for x in start..stopx { self.openings[(base + x) as usize] = if ceil { self.ceilingclip[x as usize] } else { self.floorclip[x as usize] }; }
        self.lastopening += stopx - start;
        Clip::Pool(base)
    }
    // ---- §8.4
    fn masked_seg(&mut self, g: &mut Game, di: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[di];
        let Some(mbase) = ds.masked else { return };
        let seg = g.segs[ds.seg];
        let side = g.sides[seg.side].clone();
        let tex = g.r.texturetranslation[side.mid as usize] as usize;
        let (v1, v2) = (g.vertexes[seg.v1], g.vertexes[seg.v2]);
        let (f, b) = (&g.sectors[seg.front], &g.sectors[seg.back]);
        let lights = *self.lights(f.lightlevel, if v1.1 == v2.1 { -1 } else if v1.0 == v2.0 { 1 } else { 0 });
        let mut scale = ds.scale1 + (x1 - ds.x1) * ds.step;
        self.dc.texmid = if g.lines[seg.line].flags & ML_DONTPEGBOTTOM != 0 {
            f.floorheight.max(b.floorheight) + (g.r.textures[tex].height << 16) - self.viewz
        } else { f.ceilingheight.min(b.ceilingheight) - self.viewz } + side.rowoffset;
        self.colfunc = ColFunc::Normal;
        for x in x1..=x2 {
            let i = (mbase + x) as usize;
            let tc = self.openings[i];
            if tc != MAXSHORT {
                self.dc.x = x;
                self.dc.cmap = if self.fixedcolormap != NOMAP { self.fixedcolormap } else { lights[((scale as u32 >> 12) as usize).min(47)] };
                let topscr = self.centeryfrac - fixed_mul(self.dc.texmid, scale);
                self.dc.iscale = (0xFFFF_FFFFu32 / scale as u32) as i32;
                let (s, o) = Self::get_column(&mut g.r, &g.wad, tex, tc as i32);
                self.masked_column(&g.r, &g.wad, s, o - 3, scale, topscr, ds.top, ds.bottom, None);
                self.openings[i] = MAXSHORT;
            }
            scale += ds.step;
        }
    }

    // ---- §10
    fn new_plane(&mut self, height: i32, picnum: i32, light: i32, minx: i32, maxx: i32) -> usize {
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        if i == self.visplanes.len() { self.visplanes.push(Visplane { height, picnum, light, minx, maxx, top: [0xFF; 322], bottom: [0; 322] }); }
        let p = &mut self.visplanes[i];
        p.height = height; p.picnum = picnum; p.light = light; p.minx = minx; p.maxx = maxx;
        p.top[1..321].fill(0xFF);
        i
    }
    fn find_plane(&mut self, sky: i32, height: i32, picnum: i32, light: i32) -> usize {
        let (height, light) = if picnum == sky { (0, 0) } else { (height, light) };
        if let Some(i) = self.visplanes[..self.lastvisplane].iter().position(|p| p.height == height && p.picnum == picnum && p.light == light) { return i; }
        if self.lastvisplane >= MAXVISPLANES { fatal("R_FindPlane: no more visplanes"); }
        self.new_plane(height, picnum, light, 320, -1)
    }
    fn check_plane(&mut self, pi: usize, start: i32, stop: i32) -> usize {
        let p = &mut self.visplanes[pi];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        if (intrl..=intrh).all(|x| p.top[(x + 1) as usize] == 0xFF) { p.minx = unionl; p.maxx = unionh; return pi; }
        let (h, n, l) = (p.height, p.picnum, p.light);
        self.new_plane(h, n, l, start, stop)
    }
    fn draw_planes(&mut self, g: &mut Game) {
        if self.lastvisplane > MAXVISPLANES { fatal(&format!("R_DrawPlanes: visplane overflow ({})", self.lastvisplane)); }
        if self.lastopening as usize > MAXOPENINGS { fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening)); }
        self.colfunc = ColFunc::Normal;
        for i in 0..self.lastvisplane {
            let (minx, maxx, pic) = (self.visplanes[i].minx, self.visplanes[i].maxx, self.visplanes[i].picnum);
            if minx > maxx { continue; }
            if pic == g.r.skyflatnum {
                self.dc.iscale = self.pspriteiscale >> self.detailshift;
                self.dc.cmap = 0;
                for x in minx..=maxx {
                    let (t, b) = (self.visplanes[i].top[(x + 1) as usize] as i32, self.visplanes[i].bottom[(x + 1) as usize] as i32);
                    if t <= b {
                        self.dc.x = x;
                        let a = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        self.wall_column(g, self.skytexture, a as i32, t, b, 100 * FRACUNIT);
                    }
                }
                continue;
            }
            self.planesrc = g.r.firstflat + g.r.flattranslation.get(pic as usize).copied().unwrap_or(pic) as usize;
            self.planeheight = abs32(self.visplanes[i].height - self.viewz);
            self.planelight = ((self.visplanes[i].light >> 4) + self.extralight).clamp(0, 15) as usize;
            self.visplanes[i].top[(maxx + 2) as usize] = 0xFF;
            self.visplanes[i].top[minx as usize] = 0xFF;
            for x in minx..=maxx + 1 {
                let p = &self.visplanes[i];
                let xi = x as usize;
                let (mut t1, mut b1, mut t2, mut b2) = (p.top[xi] as i32, p.bottom[xi] as i32, p.top[xi + 1] as i32, p.bottom[xi + 1] as i32);
                while t1 < t2 && t1 <= b1 { self.map_plane(g, t1, self.spanstart[t1 as usize], x - 1); t1 += 1; }
                while b1 > b2 && b1 >= t1 { self.map_plane(g, b1, self.spanstart[b1 as usize], x - 1); b1 -= 1; }
                while t2 < t1 && t2 <= b2 { self.spanstart[t2 as usize] = x; t2 += 1; }
                while b2 > b1 && b2 >= t2 { self.spanstart[b2 as usize] = x; b2 -= 1; }
            }
        }
    }
    fn map_plane(&mut self, g: &Game, y: i32, x1: i32, x2: i32) {
        let yi = y as usize;
        if self.planeheight != self.cachedheight[yi] {
            self.cachedheight[yi] = self.planeheight;
            self.cacheddistance[yi] = fixed_mul(self.planeheight, self.yslope[yi]);
            self.cachedxstep[yi] = fixed_mul(self.cacheddistance[yi], self.basexscale);
            self.cachedystep[yi] = fixed_mul(self.cacheddistance[yi], self.baseyscale);
        }
        let (distance, xstep, ystep) = (self.cacheddistance[yi], self.cachedxstep[yi], self.cachedystep[yi]);
        let len = fixed_mul(distance, self.distscale[x1 as usize]);
        let a = self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]);
        let xfrac = self.viewx + fixed_mul(acos(a), len);
        let yfrac = -self.viewy - fixed_mul(asin(a), len);
        let cm = if self.fixedcolormap != NOMAP { self.fixedcolormap } else { self.zlight[self.planelight][((distance as u32 >> 20) as usize).min(127)] };
        let cmap = &g.r.colormaps[cm * 256..cm * 256 + 256];
        let src = g.wad.data(self.planesrc);
        if src.len() < 4096 { return; }
        // §12.5: packed 6.10 stepping
        let pack = |x: i32, y: i32| (((x as u32) << 10) & 0xFFFF_0000) | (((y >> 6) as u32) & 0xFFFF);
        let mut pos = pack(xfrac, yfrac);
        let step = pack(xstep, ystep);
        let low = self.detailshift != 0;
        let mut o = ((y + self.viewwindowy) * 320 + self.viewwindowx + (x1 << self.detailshift)) as usize;
        for _ in x1..=x2 {
            let px = cmap[src[((pos >> 26) | ((pos >> 4) & 0x0FC0)) as usize] as usize];
            self.fb[o] = px;
            o += 1;
            if low { self.fb[o] = px; o += 1; }
            pos = pos.wrapping_add(step);
        }
    }

    // ---- §11
    fn add_sprites(&mut self, g: &mut Game, s: usize) {
        if g.sectors[s].validcount == g.validcount { return; }
        g.sectors[s].validcount = g.validcount;
        let lights = *self.lights(g.sectors[s].lightlevel, 0);
        let mut t = g.sectors[s].thinglist;
        while t != NIL { self.project_sprite(g, &g.mobjs[t], &lights); t = g.mobjs[t].snext; }
    }
    fn project_sprite(&mut self, g: &Game, th: &Mobj, lights: &[usize; 48]) {
        let (trx, try_) = (th.x - self.viewx, th.y - self.viewy);
        let tz = fixed_mul(trx, self.viewcos) - -fixed_mul(try_, self.viewsin);
        if tz < 4 * FRACUNIT { return; }
        let xscale = fixed_div(self.projection, tz);
        let mut tx = -(fixed_mul(try_, self.viewcos) + -fixed_mul(trx, self.viewsin));
        if abs32(tx) > tz << 2 { return; }
        let Some(fr) = g.r.sprites.get(th.sprite as usize).and_then(|s| s.get((th.frame & 0x7fff) as usize)) else {
            fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", th.sprite, th.frame))
        };
        let rot = if fr.rotate != 0 { (self.ang(th.x, th.y).wrapping_sub(th.angle).wrapping_add((ANG45 / 2) * 9) >> 29) as usize } else { 0 };
        let (lump, flip) = (fr.lump[rot] as usize, fr.flip[rot]);
        tx -= g.r.spriteoffset[lump];
        let x1 = (self.centerxfrac + fixed_mul(tx, xscale)) >> 16;
        if x1 > self.viewwidth { return; }
        tx += g.r.spritewidth[lump];
        let x2 = ((self.centerxfrac + fixed_mul(tx, xscale)) >> 16) - 1;
        if x2 < 0 { return; }
        if self.vissprites.len() == MAXVISSPRITES { return; }
        let iscale = fixed_div(FRACUNIT, xscale);
        let gzt = th.z + g.r.spritetop[lump];
        let mut v = VisSprite { x1: x1.max(0), x2: x2.min(self.viewwidth - 1), gx: th.x, gy: th.y, gz: th.z, gzt, startfrac: 0, scale: xscale << self.detailshift,
            xiscale: iscale, texmid: gzt - self.viewz, patch: lump, cmap: 0, flags: th.flags };
        if flip { v.startfrac = g.r.spritewidth[lump] - 1; v.xiscale = -iscale; }
        if v.x1 > x1 { v.startfrac += v.xiscale * (v.x1 - x1); }
        v.cmap = if th.flags & MF_SHADOW != 0 { NOMAP } else if self.fixedcolormap != NOMAP { self.fixedcolormap } else if th.frame & 0x8000 != 0 { 0 }
            else { lights[((xscale >> (12 - self.detailshift)) as usize).min(47)] };
        self.vissprites.push(v);
    }
    fn draw_vissprite(&mut self, g: &Game, v: &VisSprite, top: Clip, bot: Clip, clips: Option<(&[i32; 320], &[i32; 320])>) {
        let lump = v.patch + g.r.firstsprite;
        let patch = g.wad.data(lump);
        self.colfunc = if v.cmap == NOMAP { ColFunc::Fuzz } else if v.flags & MF_TRANSLATION != 0 { ColFunc::Trans(((v.flags & MF_TRANSLATION) >> MF_TRANSSHIFT) as usize - 1) } else { ColFunc::Normal };
        self.dc.cmap = v.cmap;
        self.dc.iscale = abs32(v.xiscale) >> self.detailshift;
        self.dc.texmid = v.texmid;
        let topscr = self.centeryfrac - fixed_mul(v.texmid, v.scale);
        let mut frac = v.startfrac;
        let w = i16at(patch, 0);
        for x in v.x1..=v.x2 {
            let tc = frac >> 16;
            if tc >= 0 && tc < w {
                self.dc.x = x;
                let o = i32at(patch, 8 + tc as usize * 4);
                self.masked_column(&g.r, &g.wad, Src::Lump(lump), o, v.scale, topscr, top, bot, clips);
            }
            frac += v.xiscale;
        }
        self.colfunc = ColFunc::Normal;
    }
    fn draw_sprite(&mut self, g: &mut Game, v: &VisSprite) {
        let (mut ct, mut cb) = ([-2i32; 320], [-2i32; 320]);
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.x1 > v.x2 || ds.x2 < v.x1 || (ds.sil == 0 && ds.masked.is_none()) { continue; }
            let (r1, r2) = (ds.x1.max(v.x1), ds.x2.min(v.x2));
            let (low, high) = (ds.scale1.min(ds.scale2), ds.scale1.max(ds.scale2));
            if high < v.scale || (low < v.scale && self.seg_side(g, v.gx, v.gy, ds.seg) == 0) {
                if ds.masked.is_some() { self.masked_seg(g, di, r1, r2); }
                continue;
            }
            let mut sil = ds.sil;
            if v.gz >= ds.bsil { sil &= !SIL_BOTTOM; }
            if v.gzt <= ds.tsil { sil &= !SIL_TOP; }
            for x in r1..=r2 {
                let xi = x as usize;
                if sil & SIL_BOTTOM != 0 && cb[xi] == -2 { cb[xi] = self.clip(ds.bottom, x); }
                if sil & SIL_TOP != 0 && ct[xi] == -2 { ct[xi] = self.clip(ds.top, x); }
            }
        }
        for x in v.x1..=v.x2 {
            let xi = x as usize;
            if cb[xi] == -2 { cb[xi] = self.viewheight; }
            if ct[xi] == -2 { ct[xi] = -1; }
        }
        self.draw_vissprite(g, v, Clip::None, Clip::None, Some((&ct, &cb)));
    }
    fn seg_side(&self, g: &Game, x: i32, y: i32, sg: usize) -> usize {
        let s = &g.segs[sg];
        let (a, b) = (g.vertexes[s.v1], g.vertexes[s.v2]);
        point_on_node_side(x, y, &Node { x: a.0, y: a.1, dx: b.0 - a.0, dy: b.1 - a.1, bbox: [[0; 4]; 2], children: [0; 2] })
    }
    fn draw_masked(&mut self, g: &mut Game, pn: usize) {
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for i in order { let v = self.vissprites[i]; self.draw_sprite(g, &v); }
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.masked.is_some() { self.masked_seg(g, di, ds.x1, ds.x2); }
        }
        let p = &g.players[pn];
        let lights = *self.lights(g.sectors[g.mobj_sector(p.mo)].lightlevel, 0);
        for i in 0..2 {
            let psp = g.players[pn].psprites[i];
            if psp.state != 0 { self.draw_psprite(g, &psp, &lights, g.players[pn].powers[PW_INVISIBILITY]); }
        }
    }
    fn draw_psprite(&mut self, g: &Game, psp: &PspDef, lights: &[usize; 48], inv: i32) {
        let st = g.states[psp.state];
        let Some(fr) = g.r.sprites[st.sprite as usize].get((st.frame & 0x7fff) as usize) else { fatal("R_DrawPSprite: invalid sprite frame") };
        let (lump, flip) = (fr.lump[0] as usize, fr.flip[0]);
        let mut tx = psp.sx - 160 * FRACUNIT - g.r.spriteoffset[lump];
        let x1 = (self.centerxfrac + fixed_mul(tx, self.pspritescale)) >> 16;
        if x1 > self.viewwidth { return; }
        tx += g.r.spritewidth[lump];
        let x2 = ((self.centerxfrac + fixed_mul(tx, self.pspritescale)) >> 16) - 1;
        if x2 < 0 { return; }
        let mut v = VisSprite { x1: x1.max(0), x2: x2.min(self.viewwidth - 1), texmid: (100 << 16) + FRACUNIT / 2 - (psp.sy - g.r.spritetop[lump]),
            scale: self.pspritescale << self.detailshift, xiscale: self.pspriteiscale, patch: lump, ..VisSprite::default() };
        if flip { v.xiscale = -self.pspriteiscale; v.startfrac = g.r.spritewidth[lump] - 1; }
        if v.x1 > x1 { v.startfrac += v.xiscale * (v.x1 - x1); }
        v.cmap = if inv > 4 * 32 || inv & 8 != 0 { NOMAP } else if self.fixedcolormap != NOMAP { self.fixedcolormap } else if st.frame & 0x8000 != 0 { 0 } else { lights[47] };
        self.draw_vissprite(g, &v, Clip::NegOne, Clip::ScreenHeight, None);
    }

    // ---- §13
    pub fn fill_back_screen(&mut self, g: &Game) {
        if self.scaledviewwidth == 320 { return; }
        let flat = g.wad.named(if g.commercial() { "GRNROCK" } else { "FLOOR7_2" });
        for y in 0..168 { for x in 0..320 { self.bg[y * 320 + x] = flat[(y & 63) * 64 + (x & 63)]; } }
        let (x0, y0, w, h) = (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight);
        let mut p = |x: i32, y: i32, n: &str| draw_patch(&mut self.bg, x, y, g.wad.named(n), false);
        for x in (0..w).step_by(8) { p(x0 + x, y0 - 8, "BRDR_T"); }
        for x in (0..w).step_by(8) { p(x0 + x, y0 + h, "BRDR_B"); }
        for y in (0..h).step_by(8) { p(x0 - 8, y0 + y, "BRDR_L"); }
        for y in (0..h).step_by(8) { p(x0 + w, y0 + y, "BRDR_R"); }
        p(x0 - 8, y0 - 8, "BRDR_TL"); p(x0 + w, y0 - 8, "BRDR_TR"); p(x0 - 8, y0 + h, "BRDR_BL"); p(x0 + w, y0 + h, "BRDR_BR");
    }
    /// R_VideoErase
    pub fn erase(&mut self, ofs: i32, n: i32) { let r = ofs as usize..(ofs + n) as usize; self.fb[r.clone()].copy_from_slice(&self.bg[r]); }
    pub fn draw_view_border(&mut self) {
        if self.scaledviewwidth == 320 { return; }
        let top = (168 - self.viewheight) / 2;
        let side = (320 - self.scaledviewwidth) / 2;
        self.erase(0, top * 320 + side);
        self.erase((self.viewheight + top) * 320 - side, top * 320 + side);
        let mut ofs = top * 320 + 320 - side;
        for _ in 1..self.viewheight { self.erase(ofs, 2 * side); ofs += 320; }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec09_tables() {
        let mut r = Renderer::new();
        for (blocks, detail, vw) in [(11, 0, 320), (9, 0, 288), (10, 1, 160)] {
            r.set_view_size(blocks, detail);
            r.execute_set_view_size();
            assert_eq!(r.viewwidth, vw);
            assert_eq!(r.clipangle, 0x20080000);
            assert_eq!(r.xtoviewangle[vw as usize], 0xDFF80000);
            assert_eq!(r.xtoviewangle[vw as usize / 2], 0);
        }
        assert_eq!((r.zlight[15][0], r.zlight[0][127], r.zlight[8][9]), (0, 31, 20));
        assert_eq!([0, 4, 9, 19, 39, 127].map(|j| r.zlight[10][j]), [0, 4, 12, 16, 18, 20]);
        r.set_view_size(11, 0);
        r.execute_set_view_size();
        assert_eq!((r.scalelight[10][0], r.scalelight[10][47]), (20, 0));
        assert_eq!(FUZZ.iter().filter(|&&x| x == 1).count() + FUZZ.iter().filter(|&&x| x == -1).count(), 50);
    }
}
