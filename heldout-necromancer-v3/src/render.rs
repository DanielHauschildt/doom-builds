//! The software renderer (spec 09).
use crate::game::*;
use crate::math::*;
use crate::p_map::point_on_node_side;
use crate::tables::*;

const FUZZ: u32 = u32::MAX; // "NULL colormap": shadow drawing
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = 320 * 64;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const HEIGHTUNIT: i32 = 4096;
const MAXSHORT: i16 = 0x7fff;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
/// Sign per entry of fuzzoffset[50], in units of one screen row.
const FUZZOFFSET: [i32; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1,
    -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];
const CHECKCOORD: [[usize; 4]; 12] = [
    [3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0; 4], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0], [0; 4],
];

#[derive(Clone)]
struct VisPlane { height: i32, picnum: i32, light: i32, minx: i32, maxx: i32, top: [u8; 322], bottom: [u8; 322] } // index = x + 1
#[derive(Clone, Copy, PartialEq)]
enum Clip { None, Neg, Height, Pool(i32) }
#[derive(Clone, Copy)]
struct DrawSeg {
    x1: i32, x2: i32, seg: usize, scale1: i32, scale2: i32, step: i32, silhouette: i32, bsil: i32, tsil: i32,
    masked: Option<i32>, top: Clip, bottom: Clip,
}
#[derive(Clone, Copy, Default)]
struct VisSprite { x1: i32, x2: i32, gx: i32, gy: i32, gz: i32, gzt: i32, startfrac: i32, scale: i32, xiscale: i32, texturemid: i32, patch: usize, cmap: u32, flags: i32 }
#[derive(Clone, Copy, PartialEq, Default)]
enum ColFunc { #[default] Base, Fuzz, Trans(usize) }
/// Inputs of the column drawers.
#[derive(Clone, Copy, Default)]
struct Dc { x: i32, yl: i32, yh: i32, iscale: i32, texmid: i32, cmap: u32, func: ColFunc }

/// One scalelight row: colormap numbers by scale.
#[derive(Clone, Copy)]
struct Lights([u8; 48]);
impl Default for Lights { fn default() -> Lights { Lights([0; 48]) } }

#[derive(Default)]
pub struct Renderer {
    pub viewwindowx: i32, pub viewwindowy: i32, pub scaledviewwidth: i32, pub viewheight: i32,
    viewwidth: i32, detailshift: i32, centery: i32, centerxfrac: i32, centeryfrac: i32, projection: i32,
    pspritescale: i32, pspriteiscale: i32,
    ft: Vec<i32>, // finetangent[4096] followed by finesine[10240]
    viewangletox: Vec<i32>, xtoviewangle: Vec<u32>, clipangle: u32,
    yslope: Vec<i32>, distscale: Vec<i32>, scalelight: Vec<Lights>, zlight: Vec<[u8; 128]>,
    // frame
    scr: Vec<u8>, fuzzpos: usize,
    viewx: i32, viewy: i32, viewz: i32, viewangle: u32, viewsin: i32, viewcos: i32, extralight: i32, fixedcmap: Option<u32>, viewplayer: usize,
    solidsegs: Vec<(i32, i32)>, newend: usize,
    drawsegs: Vec<DrawSeg>, visplanes: Vec<VisPlane>, lastvisplane: usize, vissprites: Vec<VisSprite>,
    openings: Vec<i16>, lastopening: usize, ceilingclip: Vec<i32>, floorclip: Vec<i32>,
    cachedheight: Vec<i32>, cacheddist: Vec<i32>, cachedx: Vec<i32>, cachedy: Vec<i32>, basex: i32, basey: i32, spanstart: Vec<i32>,
    // current seg / subsector
    frontsector: usize, floorplane: usize, ceilingplane: usize, rw_angle1: u32,
    rw_normalangle: u32, rw_distance: i32, rw_scalestep: i32, walllights: Lights, spritelights: Lights,
    clipbot: Vec<i32>, cliptop: Vec<i32>,
    sprtopscreen: i32, spryscale: i32,
}

impl Renderer {
    pub fn new() -> Renderer {
        let mut r = Renderer::default();
        r.ft = FINETANGENT.iter().chain(FINESINE.iter()).copied().collect();
        r.zlight = (0..16)
            .map(|i| {
                let mut row = [0u8; 128];
                for j in 0..128i32 {
                    let scale = fdiv(160 * FRACUNIT, (j + 1) << 20) >> 12;
                    row[j as usize] = ((15 - i) * 4 - scale / 2).clamp(0, 31) as u8;
                }
                row
            })
            .collect();
        r.openings = vec![0; MAXOPENINGS * 8];
        r.ceilingclip = vec![0; 320];
        r.floorclip = vec![0; 320];
        r.cachedheight = vec![0; 200];
        r.cacheddist = vec![0; 200];
        r.cachedx = vec![0; 200];
        r.cachedy = vec![0; 200];
        r.spanstart = vec![0; 256];
        r.clipbot = vec![0; 320];
        r.cliptop = vec![0; 320];
        r.solidsegs = vec![(0, 0); 400];
        r
    }
    /// R_ExecuteSetViewSize.
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        if blocks == 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.detailshift = detail;
        let vw = self.scaledviewwidth >> detail;
        self.viewwidth = vw;
        self.centery = self.viewheight / 2;
        self.centerxfrac = (vw / 2) << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (168 - self.viewheight) >> 1 };
        // texture mapping
        let focal = fdiv(self.centerxfrac, FINETANGENT[3072]);
        self.viewangletox = FINETANGENT
            .iter()
            .map(|&t| {
                if t > 2 * FRACUNIT { -1 } else if t < -2 * FRACUNIT { vw + 1 } else { ((self.centerxfrac - fmul(t, focal) + FRACUNIT - 1) >> 16).clamp(-1, vw + 1) }
            })
            .collect();
        self.xtoviewangle = (0..=vw)
            .map(|x| {
                let i = self.viewangletox.iter().position(|&t| t <= x).unwrap();
                ((i as u32) << 19).wrapping_sub(ANG90)
            })
            .collect();
        for t in self.viewangletox.iter_mut() { if *t == -1 { *t = 0 } else if *t == vw + 1 { *t = vw } }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * vw / 320;
        self.pspriteiscale = FRACUNIT * 320 / vw;
        self.yslope = (0..self.viewheight)
            .map(|i| fdiv((vw << detail) / 2 * FRACUNIT, abs32(((i - self.viewheight / 2) << 16) + FRACUNIT / 2)))
            .collect();
        self.distscale = (0..vw as usize).map(|i| fdiv(FRACUNIT, abs32(fcos(self.xtoviewangle[i])))).collect();
        self.scalelight = (0..16)
            .map(|i| {
                let mut row = [0u8; 48];
                for j in 0..48i32 { row[j as usize] = ((15 - i) * 4 - j * 320 / (vw << detail) / 2).clamp(0, 31) as u8; }
                Lights(row)
            })
            .collect();
    }
    #[inline]
    fn sine(&self, a: u32) -> i32 { self.ft[4096 + (a >> 19) as usize] }
    #[inline]
    fn cosine(&self, a: u32) -> i32 { self.ft[4096 + 2048 + (a >> 19) as usize] }
    fn to_angle(&self, x: i32, y: i32) -> u32 { point_to_angle(self.viewx, self.viewy, x, y) }

    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let (mut dx, mut dy) = (abs32(x - self.viewx), abs32(y - self.viewy));
        if dy > dx { std::mem::swap(&mut dx, &mut dy); }
        if dx == 0 { return 0; }
        let a = TANTOANGLE[(fdiv(dy, dx) >> 5) as usize].wrapping_add(ANG90);
        fdiv(dx, self.sine(a))
    }
    fn scale_from_angle(&self, visangle: u32) -> i32 {
        let sinea = self.sine(ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle)));
        let sineb = self.sine(ANG90.wrapping_add(visangle.wrapping_sub(self.rw_normalangle)));
        let num = fmul(self.projection, sineb) << self.detailshift;
        let den = fmul(self.rw_distance, sinea);
        if den > num >> 16 { fdiv(num, den).clamp(256, 64 * FRACUNIT) } else { 64 * FRACUNIT }
    }

    // ---- drawers
    #[inline]
    fn dest(&self, x: i32, y: i32) -> usize { ((y + self.viewwindowy) * 320 + self.viewwindowx + x) as usize }
    fn draw_column(&mut self, dc: &Dc, buf: &[u8], pos: usize, g: &Game) {
        let (mut yl, mut yh) = (dc.yl, dc.yh);
        if dc.func == ColFunc::Fuzz {
            if yl == 0 { yl = 1; }
            if yh == self.viewheight - 1 { yh = self.viewheight - 2; }
            if yh < yl { return; }
            let low = self.detailshift;
            let mut o = self.dest(dc.x << low, yl);
            let dark = &g.gfx.colormaps[6 * 256..7 * 256];
            for _ in yl..=yh {
                let d = FUZZOFFSET[self.fuzzpos] * 320;
                self.scr[o] = dark[self.scr[(o as i32 + d) as usize] as usize];
                if low != 0 { self.scr[o + 1] = dark[self.scr[(o as i32 + 1 + d) as usize] as usize]; }
                self.fuzzpos += 1;
                if self.fuzzpos == 50 { self.fuzzpos = 0; }
                o += 320;
            }
            return;
        }
        if yh < yl { return; }
        let cm = &g.gfx.colormaps[dc.cmap as usize..dc.cmap as usize + 256];
        let mut frac = dc.texmid.wrapping_add((yl - self.centery).wrapping_mul(dc.iscale));
        let low = self.detailshift;
        let mut o = self.dest(dc.x << low, yl);
        let put = |scr: &mut [u8], o: usize, v: u8| { scr[o] = v; if low != 0 { scr[o + 1] = v; } };
        if let ColFunc::Trans(t) = dc.func {
            let tr = &g.gfx.trans[t];
            for _ in yl..=yh {
                let i = frac >> 16;
                let s = if i < 0 { 0 } else { buf.get(pos + i as usize).copied().unwrap_or(0) };
                put(&mut self.scr, o, cm[tr[s as usize] as usize]);
                o += 320;
                frac = frac.wrapping_add(dc.iscale);
            }
            return;
        }
        let mut tmp = [0u8; 128];
        let src: &[u8; 128] = match buf.get(pos..pos + 128) {
            Some(s) => s.try_into().unwrap(),
            None => {
                for (k, b) in tmp.iter_mut().enumerate() { *b = buf.get(pos + k).copied().unwrap_or(0); }
                &tmp
            }
        };
        for _ in yl..=yh {
            put(&mut self.scr, o, cm[src[((frac >> 16) & 127) as usize] as usize]);
            o += 320;
            frac = frac.wrapping_add(dc.iscale);
        }
    }
    fn tex_column(&mut self, dc: &Dc, tex: usize, col: i32, g: &Game) {
        let (b, p) = g.gfx.get_column(tex, col);
        self.draw_column(dc, &g.gfx.bufs[b as usize], p as usize, g);
    }
    /// R_DrawMaskedColumn: `p` is the position of the first post header.
    fn masked_column(&mut self, dc: &mut Dc, buf: &[u8], mut p: usize, top: i32, bottom: i32, g: &Game) {
        let base = dc.texmid;
        while p + 1 < buf.len() && buf[p] != 0xff {
            let (td, len) = (buf[p] as i32, buf[p + 1] as i32);
            let ts = self.sprtopscreen.wrapping_add(self.spryscale.wrapping_mul(td));
            let bs = ts.wrapping_add(self.spryscale.wrapping_mul(len));
            dc.yl = ts.wrapping_add(FRACUNIT - 1) >> 16;
            dc.yh = bs.wrapping_sub(1) >> 16;
            if dc.yh >= bottom { dc.yh = bottom - 1; }
            if dc.yl <= top { dc.yl = top + 1; }
            if dc.yl <= dc.yh {
                dc.texmid = base.wrapping_sub(td << 16);
                self.draw_column(dc, buf, p + 3, g);
            }
            p += len as usize + 4;
        }
        dc.texmid = base;
    }

    // ---- frame
    pub fn render_player_view(&mut self, g: &mut Game) {
        let pn = g.displayplayer;
        let p = &g.players[pn];
        let mo = &g.mobjs[p.mo];
        self.viewplayer = pn;
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewz = p.viewz;
        self.viewangle = mo.angle;
        self.extralight = p.extralight;
        self.viewsin = self.sine(self.viewangle);
        self.viewcos = self.cosine(self.viewangle);
        self.fixedcmap = if p.fixedcolormap != 0 { Some(p.fixedcolormap as u32 * 256) } else { None };
        g.validcount += 1;
        for t in 1..g.gfx.textures.len() { if g.gfx.textures[t].cols.is_empty() { g.gfx.ensure_tex(&g.wad, t); } }
        self.scr = std::mem::take(&mut g.gfx.screens[0]);
        // clear
        self.solidsegs[0] = (-0x7fffffff, -1);
        self.solidsegs[1] = (self.viewwidth, MAXINT);
        self.newend = 2;
        self.drawsegs.clear();
        for i in 0..self.viewwidth as usize { self.floorclip[i] = self.viewheight; self.ceilingclip[i] = -1; }
        self.lastvisplane = 0;
        self.lastopening = 0;
        self.cachedheight.fill(0);
        let a = self.viewangle.wrapping_sub(ANG90);
        self.basex = fdiv(self.cosine(a), self.centerxfrac);
        self.basey = -fdiv(self.sine(a), self.centerxfrac);
        self.vissprites.clear();

        let root = g.nodes.len() as i32 - 1;
        self.render_node(g, root);
        self.draw_planes(g);
        self.draw_masked(g);
        g.gfx.screens[0] = std::mem::take(&mut self.scr);
    }

    fn render_node(&mut self, g: &mut Game, num: i32) {
        if num & 0x8000 != 0 {
            self.subsector(g, if num == -1 { 0 } else { (num & 0x7fff) as usize });
            return;
        }
        let node = g.nodes[num as usize];
        let side = point_on_node_side(self.viewx, self.viewy, &node);
        self.render_node(g, node.children[side]);
        if self.check_bbox(&node.bbox[side ^ 1]) { self.render_node(g, node.children[side ^ 1]); }
    }
    /// The two view-edge clips of R_AddLine / R_CheckBBox; returns the screen columns.
    fn clip_angles(&self, mut a1: u32, mut a2: u32, span: u32) -> Option<(i32, i32)> {
        let clip = self.clipangle;
        let t = a1.wrapping_add(clip);
        if t > clip.wrapping_mul(2) {
            if t.wrapping_sub(clip.wrapping_mul(2)) >= span { return None; }
            a1 = clip;
        }
        let t = clip.wrapping_sub(a2);
        if t > clip.wrapping_mul(2) {
            if t.wrapping_sub(clip.wrapping_mul(2)) >= span { return None; }
            a2 = clip.wrapping_neg();
        }
        let x1 = self.viewangletox[(a1.wrapping_add(ANG90) >> 19) as usize];
        let x2 = self.viewangletox[(a2.wrapping_add(ANG90) >> 19) as usize];
        if x1 == x2 { None } else { Some((x1, x2)) }
    }
    fn check_bbox(&self, b: &[i32; 4]) -> bool {
        let bx = if self.viewx <= b[BOXLEFT] { 0 } else if self.viewx < b[BOXRIGHT] { 1 } else { 2 };
        let by = if self.viewy >= b[BOXTOP] { 0 } else if self.viewy > b[BOXBOTTOM] { 1 } else { 2 };
        let pos = (by << 2) + bx;
        if pos == 5 { return true; }
        let c = CHECKCOORD[pos];
        let a1 = self.to_angle(b[c[0]], b[c[1]]).wrapping_sub(self.viewangle);
        let a2 = self.to_angle(b[c[2]], b[c[3]]).wrapping_sub(self.viewangle);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 { return true; }
        let Some((x1, x2)) = self.clip_angles(a1, a2, span) else { return false };
        let x2 = x2 - 1;
        let mut s = 0;
        while self.solidsegs[s].1 < x2 { s += 1; }
        !(x1 >= self.solidsegs[s].0 && x2 <= self.solidsegs[s].1)
    }
    fn subsector(&mut self, g: &mut Game, num: usize) {
        let sub = g.subsectors[num];
        self.frontsector = sub.sector;
        let s = &g.sectors[sub.sector];
        let (fh, ch, fp, cp, ll) = (s.floorheight, s.ceilingheight, s.floorpic, s.ceilingpic, s.lightlevel);
        let sky = g.gfx.skyflatnum;
        self.floorplane = if fh < self.viewz { self.find_plane(fh, fp, ll, sky) } else { NIL };
        self.ceilingplane = if ch > self.viewz || cp == sky { self.find_plane(ch, cp, ll, sky) } else { NIL };
        self.add_sprites(g, sub.sector);
        for i in sub.firstline..sub.firstline + sub.numlines { self.add_line(g, i); }
    }
    fn add_line(&mut self, g: &mut Game, si: usize) {
        let seg = g.segs[si];
        let a1 = self.to_angle(seg.v1.x, seg.v1.y);
        let a2 = self.to_angle(seg.v2.x, seg.v2.y);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 { return; }
        self.rw_angle1 = a1;
        let Some((x1, x2)) = self.clip_angles(a1.wrapping_sub(self.viewangle), a2.wrapping_sub(self.viewangle), span) else { return };
        let mut solid = seg.back == NIL;
        if !solid {
            let (f, b) = (&g.sectors[self.frontsector], &g.sectors[seg.back]);
            if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight {
                solid = true;
            } else if b.ceilingheight == f.ceilingheight && b.floorheight == f.floorheight && b.ceilingpic == f.ceilingpic
                && b.floorpic == f.floorpic && b.lightlevel == f.lightlevel && g.sides[seg.side].mid == 0 {
                return;
            }
        }
        if solid { self.clip_solid(g, si, x1, x2 - 1) } else { self.clip_pass(g, si, x1, x2 - 1) }
    }
    fn clip_solid(&mut self, g: &mut Game, si: usize, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall(g, si, first, last);
                self.newend += 1;
                for n in (start + 1..self.newend).rev() { self.solidsegs[n] = self.solidsegs[n - 1]; }
                self.solidsegs[start] = (first, last);
                return;
            }
            let e = self.solidsegs[start].0 - 1;
            self.store_wall(g, si, first, e);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 { return; }
        let mut next = start;
        let mut crunched = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            self.store_wall(g, si, self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunched = true;
                break;
            }
        }
        if !crunched {
            self.store_wall(g, si, self.solidsegs[next].1 + 1, last);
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
    fn clip_pass(&mut self, g: &mut Game, si: usize, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 { self.store_wall(g, si, first, last); return; }
            let e = self.solidsegs[start].0 - 1;
            self.store_wall(g, si, first, e);
        }
        if last <= self.solidsegs[start].1 { return; }
        while last >= self.solidsegs[start + 1].0 - 1 {
            self.store_wall(g, si, self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            start += 1;
            if last <= self.solidsegs[start].1 { return; }
        }
        self.store_wall(g, si, self.solidsegs[start].1 + 1, last);
    }

    fn wall_lights(&self, g: &Game, sector: usize, seg: &Seg) -> Lights {
        let mut l = (g.sectors[sector].lightlevel >> 4) + self.extralight;
        if seg.v1.y == seg.v2.y { l -= 1 } else if seg.v1.x == seg.v2.x { l += 1 }
        self.scalelight[l.clamp(0, 15) as usize]
    }
    #[inline]
    fn light_cmap(&self, lights: &Lights, index: usize) -> u32 {
        match self.fixedcmap { Some(c) => c, None => lights.0[index.min(47)] as u32 * 256 }
    }
    fn store_wall(&mut self, g: &mut Game, si: usize, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS { return; }
        let seg = g.segs[si];
        let side = g.sides[seg.side];
        g.lines[seg.line].flags |= ML_MAPPED;
        let lflags = g.lines[seg.line].flags;
        let viewz = self.viewz;

        self.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let rel = self.rw_normalangle.wrapping_sub(self.rw_angle1);
        let offs = ((rel as i32).wrapping_abs() as u32).min(ANG90);
        let hyp = self.point_to_dist(seg.v1.x, seg.v1.y);
        self.rw_distance = fmul(hyp, self.sine(ANG90 - offs));

        let rw_stopx = stop + 1;
        let scale1 = self.scale_from_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]));
        let mut ds = DrawSeg {
            x1: start, x2: stop, seg: si, scale1, scale2: scale1, step: 0, silhouette: 0, bsil: 0, tsil: 0, masked: None, top: Clip::None, bottom: Clip::None,
        };
        if stop > start {
            ds.scale2 = self.scale_from_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]));
            self.rw_scalestep = (ds.scale2 - scale1) / (stop - start);
            ds.step = self.rw_scalestep;
        }
        let f = &g.sectors[self.frontsector];
        let sky = g.gfx.skyflatnum;
        let th = |t: i32| g.gfx.textures[t as usize].height << 16;
        let tr = |t: i32| g.gfx.textranslation[t as usize];
        let mut worldtop = f.ceilingheight - viewz;
        let mut worldbottom = f.floorheight - viewz;
        let (mut worldhigh, mut worldlow) = (0, 0);
        let (mut midtex, mut toptex, mut bottex) = (0, 0, 0);
        let (mut midmid, mut topmid, mut botmid) = (0, 0, 0);
        let (mut markfloor, mut markceiling);
        if seg.back == NIL {
            midtex = tr(side.mid);
            markfloor = true;
            markceiling = true;
            midmid = if lflags & ML_DONTPEGBOTTOM != 0 { f.floorheight + th(side.mid) - viewz } else { worldtop };
            midmid += side.rowoffset;
            ds.silhouette = 3;
            ds.top = Clip::Height;
            ds.bottom = Clip::Neg;
            ds.bsil = MAXINT;
            ds.tsil = MININT;
        } else {
            let b = &g.sectors[seg.back];
            if f.floorheight > b.floorheight {
                ds.silhouette = SIL_BOTTOM;
                ds.bsil = f.floorheight;
            } else if b.floorheight > viewz {
                ds.silhouette = SIL_BOTTOM;
                ds.bsil = MAXINT;
            }
            if f.ceilingheight < b.ceilingheight {
                ds.silhouette |= SIL_TOP;
                ds.tsil = f.ceilingheight;
            } else if b.ceilingheight < viewz {
                ds.silhouette |= SIL_TOP;
                ds.tsil = MININT;
            }
            if b.ceilingheight <= f.floorheight { ds.bottom = Clip::Neg; ds.bsil = MAXINT; ds.silhouette |= SIL_BOTTOM; }
            if b.floorheight >= f.ceilingheight { ds.top = Clip::Height; ds.tsil = MININT; ds.silhouette |= SIL_TOP; }
            worldhigh = b.ceilingheight - viewz;
            worldlow = b.floorheight - viewz;
            if f.ceilingpic == sky && b.ceilingpic == sky { worldtop = worldhigh; }
            markfloor = worldlow != worldbottom || b.floorpic != f.floorpic || b.lightlevel != f.lightlevel;
            markceiling = worldhigh != worldtop || b.ceilingpic != f.ceilingpic || b.lightlevel != f.lightlevel;
            if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight { markceiling = true; markfloor = true; }
            if worldhigh < worldtop {
                toptex = tr(side.top);
                topmid = if lflags & ML_DONTPEGTOP != 0 { worldtop } else { b.ceilingheight + th(side.top) - viewz };
            }
            if worldlow > worldbottom {
                bottex = tr(side.bottom);
                botmid = if lflags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
            }
            topmid += side.rowoffset;
            botmid += side.rowoffset;
            if side.mid != 0 {
                ds.masked = Some(self.lastopening as i32 - start);
                self.lastopening += (rw_stopx - start) as usize;
            }
        }
        let masked = ds.masked.is_some();
        let textured = midtex | toptex | bottex != 0 || masked;
        let (mut rw_offset, mut centerangle) = (0, 0u32);
        if textured {
            let mut o = rel;
            if o > ANG180 { o = o.wrapping_neg(); }
            if o > ANG90 { o = ANG90; }
            rw_offset = fmul(hyp, self.sine(o));
            if rel < ANG180 { rw_offset = -rw_offset; }
            rw_offset += side.textureoffset + seg.offset;
            centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(self.rw_normalangle);
            if self.fixedcmap.is_none() { self.walllights = self.wall_lights(g, self.frontsector, &seg); }
        }
        if f.floorheight >= viewz { markfloor = false; }
        if f.ceilingheight <= viewz && f.ceilingpic != sky { markceiling = false; }

        let step = self.rw_scalestep;
        let cy = self.centeryfrac >> 4;
        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = -fmul(step, worldtop);
        let mut topfrac = cy - fmul(worldtop, scale1);
        let botstep = -fmul(step, worldbottom);
        let mut botfrac = cy - fmul(worldbottom, scale1);
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if seg.back != NIL {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop { pixhigh = cy - fmul(worldhigh, scale1); pixhighstep = -fmul(step, worldhigh); }
            if worldlow > worldbottom { pixlow = cy - fmul(worldlow, scale1); pixlowstep = -fmul(step, worldlow); }
        }
        if markceiling { self.ceilingplane = self.check_plane(self.ceilingplane, start, stop); }
        if markfloor { self.floorplane = self.check_plane(self.floorplane, start, stop); }

        // R_RenderSegLoop
        let mut scale = scale1;
        let vh = self.viewheight;
        let mut dc = Dc::default();
        for x in start..rw_stopx {
            let xi = x as usize;
            let (cc, fc) = (self.ceilingclip[xi], self.floorclip[xi]);
            let yl = ((topfrac + HEIGHTUNIT - 1) >> 12).max(cc + 1);
            if markceiling {
                let (top, bottom) = (cc + 1, (yl - 1).min(fc - 1));
                if top <= bottom {
                    let p = &mut self.visplanes[self.ceilingplane];
                    p.top[xi + 1] = top as u8;
                    p.bottom[xi + 1] = bottom as u8;
                }
            }
            let yh = (botfrac >> 12).min(fc - 1);
            if markfloor {
                let (top, bottom) = ((yh + 1).max(cc + 1), fc - 1);
                if top <= bottom {
                    let p = &mut self.visplanes[self.floorplane];
                    p.top[xi + 1] = top as u8;
                    p.bottom[xi + 1] = bottom as u8;
                }
            }
            let mut texcol = 0;
            if textured {
                let a = centerangle.wrapping_add(self.xtoviewangle[xi]) >> 19;
                texcol = (rw_offset - fmul(self.ft[a as usize], self.rw_distance)) >> 16;
                dc.cmap = self.light_cmap(&self.walllights, (scale as u32 >> 12) as usize);
                dc.x = x;
                dc.iscale = (0xffff_ffffu32 / scale as u32) as i32;
            }
            if midtex != 0 {
                dc.yl = yl;
                dc.yh = yh;
                dc.texmid = midmid;
                self.tex_column(&dc, midtex as usize, texcol, g);
                self.ceilingclip[xi] = vh;
                self.floorclip[xi] = -1;
            } else {
                if toptex != 0 {
                    let mid = (pixhigh >> 12).min(fc - 1);
                    pixhigh += pixhighstep;
                    if mid >= yl {
                        dc.yl = yl;
                        dc.yh = mid;
                        dc.texmid = topmid;
                        self.tex_column(&dc, toptex as usize, texcol, g);
                        self.ceilingclip[xi] = mid;
                    } else {
                        self.ceilingclip[xi] = yl - 1;
                    }
                } else if markceiling {
                    self.ceilingclip[xi] = yl - 1;
                }
                if bottex != 0 {
                    let mid = ((pixlow + HEIGHTUNIT - 1) >> 12).max(self.ceilingclip[xi] + 1);
                    pixlow += pixlowstep;
                    if mid <= yh {
                        dc.yl = mid;
                        dc.yh = yh;
                        dc.texmid = botmid;
                        self.tex_column(&dc, bottex as usize, texcol, g);
                        self.floorclip[xi] = mid;
                    } else {
                        self.floorclip[xi] = yh + 1;
                    }
                } else if markfloor {
                    self.floorclip[xi] = yh + 1;
                }
                if let Some(b) = ds.masked { self.openings[(b + x) as usize] = texcol as i16; }
            }
            scale += step;
            topfrac += topstep;
            botfrac += botstep;
        }

        let n = (rw_stopx - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || masked) && ds.top == Clip::None {
            for k in 0..n { self.openings[self.lastopening + k] = self.ceilingclip[start as usize + k] as i16; }
            ds.top = Clip::Pool(self.lastopening as i32 - start);
            self.lastopening += n;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || masked) && ds.bottom == Clip::None {
            for k in 0..n { self.openings[self.lastopening + k] = self.floorclip[start as usize + k] as i16; }
            ds.bottom = Clip::Pool(self.lastopening as i32 - start);
            self.lastopening += n;
        }
        if masked && ds.silhouette & SIL_TOP == 0 { ds.silhouette |= SIL_TOP; ds.tsil = MININT; }
        if masked && ds.silhouette & SIL_BOTTOM == 0 { ds.silhouette |= SIL_BOTTOM; ds.bsil = MAXINT; }
        self.drawsegs.push(ds);
    }

    // ---- planes
    fn new_plane(&mut self, height: i32, picnum: i32, light: i32, minx: i32, maxx: i32) -> usize {
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        if i == self.visplanes.len() {
            self.visplanes.push(VisPlane { height: 0, picnum: 0, light: 0, minx: 0, maxx: 0, top: [0; 322], bottom: [0; 322] });
        }
        let p = &mut self.visplanes[i];
        (p.height, p.picnum, p.light, p.minx, p.maxx) = (height, picnum, light, minx, maxx);
        p.top[1..321].fill(0xff);
        i
    }
    fn find_plane(&mut self, mut height: i32, picnum: i32, mut light: i32, sky: i32) -> usize {
        if picnum == sky { height = 0; light = 0; }
        if let Some(i) = self.visplanes[..self.lastvisplane].iter().position(|p| p.height == height && p.picnum == picnum && p.light == light) { return i; }
        if self.lastvisplane == MAXVISPLANES { panic!("R_FindPlane: no more visplanes"); }
        self.new_plane(height, picnum, light, 320, -1)
    }
    fn check_plane(&mut self, pi: usize, start: i32, stop: i32) -> usize {
        let p = &mut self.visplanes[pi];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh && p.top[(x + 1) as usize] == 0xff { x += 1; }
        if x > intrh { p.minx = unionl; p.maxx = unionh; return pi; }
        let (h, n, l) = (p.height, p.picnum, p.light);
        self.new_plane(h, n, l, start, stop)
    }
    fn draw_planes(&mut self, g: &mut Game) {
        if self.lastvisplane > MAXVISPLANES { panic!("R_DrawPlanes: visplane overflow ({})", self.lastvisplane); }
        if self.lastopening > MAXOPENINGS { panic!("R_DrawPlanes: opening overflow ({})", self.lastopening); }
        for i in 0..self.lastvisplane {
            if self.visplanes[i].minx > self.visplanes[i].maxx { continue; }
            let mut pl = self.visplanes[i].clone();
            if pl.picnum == g.gfx.skyflatnum {
                let mut dc = Dc { iscale: self.pspriteiscale >> self.detailshift, texmid: 100 * FRACUNIT, ..Dc::default() };
                for x in pl.minx..=pl.maxx {
                    dc.yl = pl.top[(x + 1) as usize] as i32;
                    dc.yh = pl.bottom[(x + 1) as usize] as i32;
                    if dc.yl > dc.yh { continue; }
                    dc.x = x;
                    let a = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                    self.tex_column(&dc, g.skytexture as usize, a as i32, g);
                }
                continue;
            }
            let flat = g.wad.data(g.gfx.firstflat + g.gfx.flattranslation[pl.picnum as usize] as usize);
            let ph = abs32(pl.height - self.viewz);
            let light = self.zlight[((pl.light >> 4) + self.extralight).clamp(0, 15) as usize];
            pl.top[(pl.maxx + 2) as usize] = 0xff;
            pl.top[pl.minx as usize] = 0xff;
            for x in pl.minx..=pl.maxx + 1 {
                let k = x as usize;
                let (mut t1, mut b1, mut t2, mut b2) = (pl.top[k] as i32, pl.bottom[k] as i32, pl.top[k + 1] as i32, pl.bottom[k + 1] as i32);
                while t1 < t2 && t1 <= b1 { self.map_plane(t1, x - 1, ph, &light, flat, &g.gfx.colormaps); t1 += 1; }
                while b1 > b2 && b1 >= t1 { self.map_plane(b1, x - 1, ph, &light, flat, &g.gfx.colormaps); b1 -= 1; }
                while t2 < t1 && t2 <= b2 { self.spanstart[t2 as usize] = x; t2 += 1; }
                while b2 > b1 && b2 >= t2 { self.spanstart[b2 as usize] = x; b2 -= 1; }
            }
            // The pads written above are real storage.
            self.visplanes[i].top = pl.top;
        }
    }
    fn map_plane(&mut self, y: i32, x2: i32, ph: i32, light: &[u8; 128], flat: &[u8], cmaps: &[u8]) {
        let yi = y as usize;
        let x1 = self.spanstart[yi];
        if ph != self.cachedheight[yi] {
            self.cachedheight[yi] = ph;
            let d = fmul(ph, self.yslope[yi]);
            self.cacheddist[yi] = d;
            self.cachedx[yi] = fmul(d, self.basex);
            self.cachedy[yi] = fmul(d, self.basey);
        }
        let dist = self.cacheddist[yi];
        let len = fmul(dist, self.distscale[x1 as usize]);
        let a = self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]);
        let xf = self.viewx + fmul(self.cosine(a), len);
        let yf = -self.viewy - fmul(self.sine(a), len);
        let cm = match self.fixedcmap { Some(c) => c as usize, None => light[((dist as u32 >> 20) as usize).min(127)] as usize * 256 };
        let cm = &cmaps[cm..cm + 256];
        let pack = |x: i32, y: i32| ((x << 10) as u32 & 0xffff_0000) | ((y >> 6) as u32 & 0xffff);
        let mut pos = pack(xf, yf);
        let step = pack(self.cachedx[yi], self.cachedy[yi]);
        let low = self.detailshift;
        let mut o = self.dest(x1 << low, y);
        for _ in x1..=x2 {
            let v = cm[flat[((pos >> 26) | ((pos >> 4) & 0xfc0)) as usize] as usize];
            self.scr[o] = v;
            if low != 0 { self.scr[o + 1] = v; o += 1; }
            o += 1;
            pos = pos.wrapping_add(step);
        }
    }

    // ---- things
    fn add_sprites(&mut self, g: &mut Game, sec: usize) {
        if g.sectors[sec].validcount == g.validcount { return; }
        g.sectors[sec].validcount = g.validcount;
        self.spritelights = self.scalelight[((g.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15) as usize];
        let mut t = g.sectors[sec].thinglist;
        while t != NIL {
            self.project_sprite(g, t);
            t = g.mobjs[t].snext;
        }
    }
    fn project_sprite(&mut self, g: &mut Game, t: usize) {
        let th = g.mobjs[t];
        let (tr_x, tr_y) = (th.x - self.viewx, th.y - self.viewy);
        let tz = fmul(tr_x, self.viewcos) + fmul(tr_y, self.viewsin);
        if tz < 4 * FRACUNIT { return; }
        let xscale = fdiv(self.projection, tz);
        let gxt = -fmul(tr_x, self.viewsin);
        let gyt = fmul(tr_y, self.viewcos);
        let mut tx = -(gyt + gxt);
        if abs32(tx) > tz << 2 { return; }
        let frames = &g.gfx.sprites[th.sprite as usize];
        let fr = (th.frame & 0x7fff) as usize;
        if fr >= frames.len() { panic!("R_ProjectSprite: invalid sprite frame {} : {}", th.sprite, fr); }
        let f = frames[fr];
        let rot = if f.rotate != 0 {
            (self.to_angle(th.x, th.y).wrapping_sub(th.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize
        } else {
            0
        };
        let (lump, flip) = (f.lump[rot] as usize, f.flip[rot]);
        g.gfx.ensure_sprite(&g.wad, lump);
        let sp = g.gfx.sprpatch[lump].as_ref().unwrap();
        tx -= sp.left;
        let x1 = (self.centerxfrac + fmul(tx, xscale)) >> 16;
        if x1 > self.viewwidth { return; }
        tx += sp.width;
        let x2 = ((self.centerxfrac + fmul(tx, xscale)) >> 16) - 1;
        if x2 < 0 { return; }
        if self.vissprites.len() == MAXVISSPRITES { return; }
        let gzt = th.z + sp.top;
        let iscale = fdiv(FRACUNIT, xscale);
        let mut v = VisSprite {
            x1: x1.max(0), x2: x2.min(self.viewwidth - 1), gx: th.x, gy: th.y, gz: th.z, gzt,
            startfrac: if flip { sp.width - 1 } else { 0 }, scale: xscale << self.detailshift, xiscale: if flip { -iscale } else { iscale },
            texturemid: gzt - self.viewz, patch: lump, cmap: 0, flags: th.flags,
        };
        if v.x1 > x1 { v.startfrac += v.xiscale * (v.x1 - x1); }
        v.cmap = if th.flags & MF_SHADOW != 0 {
            FUZZ
        } else if let Some(c) = self.fixedcmap {
            c
        } else if th.frame & 0x8000 != 0 || th.flags & MF_THRALL != 0 {
            0
        } else {
            self.spritelights.0[((xscale >> (12 - self.detailshift)) as usize).min(47)] as u32 * 256
        };
        self.vissprites.push(v);
    }
    fn draw_vissprite(&mut self, v: &VisSprite, psprite: bool, g: &Game) {
        let sp = g.gfx.sprpatch[v.patch].as_ref().unwrap();
        let mut dc = Dc { cmap: v.cmap, iscale: abs32(v.xiscale) >> self.detailshift, texmid: v.texturemid, ..Dc::default() };
        if v.cmap == FUZZ {
            dc.func = ColFunc::Fuzz;
        } else if v.flags & MF_TRANSLATION != 0 {
            dc.func = ColFunc::Trans((((v.flags & MF_TRANSLATION) >> 26) - 1) as usize);
        }
        let mut frac = v.startfrac;
        self.spryscale = v.scale;
        self.sprtopscreen = self.centeryfrac - fmul(dc.texmid, v.scale);
        for x in v.x1..=v.x2 {
            let c = frac >> 16;
            if c < 0 || c >= sp.width >> 16 { panic!("R_DrawSpriteRange: bad texturecolumn"); }
            dc.x = x;
            let p = crate::wad::rd_i32(&sp.data, 8 + 4 * c as usize) as usize;
            let (top, bottom) = if psprite { (-1, self.viewheight) } else { (self.cliptop[x as usize], self.clipbot[x as usize]) };
            self.masked_column(&mut dc, &sp.data, p, top, bottom, g);
            frac += v.xiscale;
        }
    }
    fn clip_at(&self, c: Clip, x: i32) -> i32 {
        match c { Clip::Neg => -1, Clip::Height => self.viewheight, Clip::Pool(b) => self.openings[(b + x) as usize] as i32, Clip::None => 0 }
    }
    fn masked_seg_range(&mut self, di: usize, x1: i32, x2: i32, g: &Game) {
        let ds = self.drawsegs[di];
        let Some(base) = ds.masked else { return };
        let seg = g.segs[ds.seg];
        let side = g.sides[seg.side];
        let tex = g.gfx.textranslation[side.mid as usize] as usize;
        self.walllights = self.wall_lights(g, seg.front, &seg);
        self.rw_scalestep = ds.step;
        self.spryscale = ds.scale1 + (x1 - ds.x1) * ds.step;
        let (f, b) = (&g.sectors[seg.front], &g.sectors[seg.back]);
        let mut dc = Dc::default();
        dc.texmid = if g.lines[seg.line].flags & ML_DONTPEGBOTTOM != 0 {
            f.floorheight.max(b.floorheight) + (g.gfx.textures[tex].height << 16) - self.viewz
        } else {
            f.ceilingheight.min(b.ceilingheight) - self.viewz
        } + side.rowoffset;
        for x in x1..=x2 {
            let o = (base + x) as usize;
            if self.openings[o] != MAXSHORT {
                dc.cmap = self.light_cmap(&self.walllights, (self.spryscale as u32 >> 12) as usize);
                self.sprtopscreen = self.centeryfrac - fmul(dc.texmid, self.spryscale);
                dc.iscale = (0xffff_ffffu32 / self.spryscale as u32) as i32;
                dc.x = x;
                let (bi, p) = g.gfx.get_column(tex, self.openings[o] as i32);
                let (top, bottom) = (self.clip_at(ds.top, x), self.clip_at(ds.bottom, x));
                self.masked_column(&mut dc, &g.gfx.bufs[bi as usize], p as usize - 3, top, bottom, g);
                self.openings[o] = MAXSHORT;
            }
            self.spryscale += ds.step;
        }
    }
    fn draw_sprite(&mut self, s: &VisSprite, g: &Game) {
        for x in s.x1..=s.x2 { self.clipbot[x as usize] = -2; self.cliptop[x as usize] = -2; }
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.x1 > s.x2 || ds.x2 < s.x1 || (ds.silhouette == 0 && ds.masked.is_none()) { continue; }
            let (r1, r2) = (ds.x1.max(s.x1), ds.x2.min(s.x2));
            let (low, high) = (ds.scale1.min(ds.scale2), ds.scale1.max(ds.scale2));
            if high < s.scale || (low < s.scale && !self.on_seg_side(s.gx, s.gy, &g.segs[ds.seg])) {
                if ds.masked.is_some() { self.masked_seg_range(di, r1, r2, g); }
                continue;
            }
            let mut sil = ds.silhouette;
            if s.gz >= ds.bsil { sil &= !SIL_BOTTOM; }
            if s.gzt <= ds.tsil { sil &= !SIL_TOP; }
            for x in r1..=r2 {
                let i = x as usize;
                if sil & SIL_BOTTOM != 0 && self.clipbot[i] == -2 { self.clipbot[i] = self.clip_at(ds.bottom, x); }
                if sil & SIL_TOP != 0 && self.cliptop[i] == -2 { self.cliptop[i] = self.clip_at(ds.top, x); }
            }
        }
        for x in s.x1..=s.x2 {
            let i = x as usize;
            if self.clipbot[i] == -2 { self.clipbot[i] = self.viewheight; }
            if self.cliptop[i] == -2 { self.cliptop[i] = -1; }
        }
        self.draw_vissprite(s, false, g);
    }
    /// R_PointOnSegSide != 0
    fn on_seg_side(&self, x: i32, y: i32, s: &Seg) -> bool {
        let n = Node { x: s.v1.x, y: s.v1.y, dx: s.v2.x - s.v1.x, dy: s.v2.y - s.v1.y, bbox: [[0; 4]; 2], children: [0; 2] };
        point_on_node_side(x, y, &n) != 0
    }
    fn draw_masked(&mut self, g: &mut Game) {
        let mut v = std::mem::take(&mut self.vissprites);
        v.sort_by_key(|s| s.scale);
        for s in &v { self.draw_sprite(s, g); }
        self.vissprites = v;
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.masked.is_some() { self.masked_seg_range(di, ds.x1, ds.x2, g); }
        }
        // weapon
        let sec = g.sector_of(g.players[self.viewplayer].mo);
        let lights = self.scalelight[((g.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15) as usize];
        for i in 0..2 {
            let ps = g.players[self.viewplayer].psprites[i];
            if ps.state == 0 { continue; }
            let st = g.states[ps.state as usize];
            let f = g.gfx.sprites[st.sprite as usize][(st.frame & 0x7fff) as usize];
            let (lump, flip) = (f.lump[0] as usize, f.flip[0]);
            g.gfx.ensure_sprite(&g.wad, lump);
            let sp = g.gfx.sprpatch[lump].as_ref().unwrap();
            let mut tx = ps.sx - 160 * FRACUNIT - sp.left;
            let x1 = (self.centerxfrac + fmul(tx, self.pspritescale)) >> 16;
            if x1 > self.viewwidth { continue; }
            tx += sp.width;
            let x2 = ((self.centerxfrac + fmul(tx, self.pspritescale)) >> 16) - 1;
            if x2 < 0 { continue; }
            let mut v = VisSprite {
                x1: x1.max(0), x2: x2.min(self.viewwidth - 1), scale: self.pspritescale << self.detailshift,
                texturemid: (100 << 16) + FRACUNIT / 2 - (ps.sy - sp.top), patch: lump,
                xiscale: if flip { -self.pspriteiscale } else { self.pspriteiscale }, startfrac: if flip { sp.width - 1 } else { 0 },
                ..VisSprite::default()
            };
            if v.x1 > x1 { v.startfrac += v.xiscale * (v.x1 - x1); }
            let inv = g.players[self.viewplayer].powers[PW_INVISIBILITY];
            v.cmap = if inv > 128 || inv & 8 != 0 {
                FUZZ
            } else if let Some(c) = self.fixedcmap {
                c
            } else if st.frame & 0x8000 != 0 {
                0
            } else {
                lights.0[47] as u32 * 256
            };
            self.draw_vissprite(&v, true, g);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_tables() {
        let mut r = Renderer::new();
        assert_eq!(FINETANGENT[3072], 65586);
        for (blocks, detail, focal) in [(10, 0, 10477766), (10, 1, 5238883), (9, 0, 9429989)] {
            r.set_view_size(blocks, detail);
            assert_eq!(fdiv(r.centerxfrac, FINETANGENT[3072]), focal);
            let vw = r.viewwidth as usize;
            assert_eq!((r.clipangle, r.xtoviewangle[vw], r.xtoviewangle[vw / 2]), (0x20080000, 0xDFF80000, 0));
        }
        r.set_view_size(11, 0);
        assert_eq!((r.zlight[15][0], r.zlight[0][127], r.zlight[8][9]), (0, 31, 20));
        assert_eq!([0, 4, 9, 19, 39, 127].map(|j| r.zlight[10][j]), [0, 4, 12, 16, 18, 20]);
        assert_eq!((r.scalelight[10].0[0], r.scalelight[10].0[47]), (20, 0));
    }
}
