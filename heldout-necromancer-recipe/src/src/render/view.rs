//! Walls, surfaces, objects and the weapon (chapter 09 §3–§13).
use super::data::ColSrc;
use super::draw::*;
use super::*;
use crate::fixed::*;
use crate::info::{MF_SHADOW, MF_THRALL, MF_TRANSLATION, MF_TRANSSHIFT};
use crate::level::{Node, ML_DONTPEGBOTTOM, ML_DONTPEGTOP};
use crate::map::point_on_node_side;
use crate::wad::{fatal, rd16};

const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MAXDRAWSEGS: usize = 256;
const MAXVISPLANES: usize = 128;
const MAXVISSPRITES: usize = 128;
const MAXOPENINGS: i32 = 320 * 64;
const MINZ: i32 = 4 * FRACUNIT;
const HEIGHTUNIT: i32 = 1 << 12;

#[inline]
fn tangent_ext(i: usize) -> i32 {
    // The tangent table is followed by the sine table (chapter 02 §4).
    if i < 4096 { FINETANGENT[i] } else { *FINESINE.get(i - 4096).unwrap_or(&0) }
}

/// Values of the stretch being drawn (R_StoreWallRange / R_RenderSegLoop).
#[derive(Default)]
struct SegVars {
    rw_x: i32,
    rw_stopx: i32,
    rw_scale: i32,
    rw_scalestep: i32,
    rw_distance: i32,
    rw_normalangle: u32,
    rw_centerangle: u32,
    rw_offset: i32,
    rw_midtexturemid: i32,
    rw_toptexturemid: i32,
    rw_bottomtexturemid: i32,
    midtexture: i32,
    toptexture: i32,
    bottomtexture: i32,
    maskedtexture: bool,
    maskedtexturecol: i32,
    segtextured: bool,
    markfloor: bool,
    markceiling: bool,
    walllight: usize, // index into scalelight, or usize::MAX for fixed
    topfrac: i32,
    topstep: i32,
    bottomfrac: i32,
    bottomstep: i32,
    pixhigh: i32,
    pixhighstep: i32,
    pixlow: i32,
    pixlowstep: i32,
}

impl RenderState {
    /// R_ExecuteSetViewSize after the sizes are known: tables of §3.1, §4, §6.
    pub(super) fn setup_geometry(&mut self) {
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (168 - self.viewheight) >> 1 };
        // R_InitTextureMapping
        let vw = self.viewwidth;
        let focallength = fixed_div(self.centerxfrac, FINETANGENT[2048 + 1024]);
        let mut vtox = vec![0i32; 4096];
        for i in 0..4096 {
            let t = FINETANGENT[i];
            vtox[i] = if t > FRACUNIT * 2 {
                -1
            } else if t < -FRACUNIT * 2 {
                vw + 1
            } else {
                let t = fixed_mul(t, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> 16;
                t.clamp(-1, vw + 1)
            };
        }
        let mut xtoa = vec![0u32; vw as usize + 1];
        for x in 0..=vw {
            let mut i = 0;
            while i < 4095 && vtox[i] > x { i += 1; }
            xtoa[x as usize] = ((i as u32) << 19).wrapping_sub(ANG90);
        }
        for v in vtox.iter_mut() {
            if *v == -1 { *v = 0; } else if *v == vw + 1 { *v = vw; }
        }
        self.clipangle = xtoa[0];
        self.viewangletox = vtox;
        self.xtoviewangle = xtoa;
        self.pspritescale = FRACUNIT * vw / 320;
        self.pspriteiscale = FRACUNIT * 320 / vw;
        // yslope, distscale
        self.yslope = (0..self.viewheight)
            .map(|i| {
                let dy = ((i - self.viewheight / 2) << 16) + FRACUNIT / 2;
                fixed_div((vw << self.detailshift) / 2 * FRACUNIT, dy.wrapping_abs())
            })
            .collect();
        self.distscale = (0..vw as usize)
            .map(|i| {
                let cosadj = FINESINE[(self.xtoviewangle[i] >> 19) as usize + 2048].wrapping_abs();
                fixed_div(FRACUNIT, cosadj)
            })
            .collect();
        // light tables (§4)
        let v = self.scaledviewwidth;
        self.scalelight = (0..16)
            .map(|q| {
                let mut a = [0u8; 48];
                for j in 0..48 { a[j] = (60 - 4 * q - (160 * j as i32) / v).clamp(0, 31) as u8; }
                a
            })
            .collect();
        self.zlight = (0..16)
            .map(|q| {
                let mut a = [0u8; 128];
                for j in 0..128 { a[j] = (60 - 4 * q - 80 / (j as i32 + 1)).clamp(0, 31) as u8; }
                a
            })
            .collect();
        self.floorclip = vec![0; vw as usize];
        self.ceilingclip = vec![0; vw as usize];
        self.spanstart = vec![0; 256];
    }

    fn geom(&self) -> Geom {
        Geom { wx: self.viewwindowx, wy: self.viewwindowy, detailshift: self.detailshift, centery: self.centery, viewheight: self.viewheight }
    }

    fn cmap(&self, n: usize) -> &[u8] { &self.data.colormaps[n * 256..n * 256 + 256] }

    fn point_to_angle(&self, x: i32, y: i32) -> u32 { point_to_angle2(self.viewx, self.viewy, x, y) }

    /// Distance for drawing walls (chapter 02 §7).
    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dx == 0 && dy == 0 { return 0; }
        if dy > dx { std::mem::swap(&mut dx, &mut dy); }
        let idx = ((fixed_div(dy, dx) as u32) >> 5) as usize;
        let ang = TANTOANGLE[idx.min(2048)].wrapping_add(ANG90);
        fixed_div(dx, FINESINE[(ang >> 19) as usize])
    }

    fn light_index(&self, lightlevel: i32, adjust: i32) -> usize {
        ((lightlevel >> 4) + self.extralight + adjust).clamp(0, 15) as usize
    }

    // ------------------------------------------------------------------ frame

    pub(super) fn render_player_view(&mut self, g: &Game, player: usize) {
        let p = &g.players[player];
        let mo = &g.mobjs[p.mo.unwrap()];
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewangle = mo.angle.wrapping_add(self.viewangleoffset);
        self.extralight = p.extralight;
        self.viewz = p.viewz;
        self.viewsin = FINESINE[(self.viewangle >> 19) as usize];
        self.viewcos = FINESINE[(self.viewangle >> 19) as usize + 2048];
        self.fixedcolormap = if p.fixedcolormap != 0 { Some(p.fixedcolormap as usize) } else { None };
        self.framecount = self.framecount.wrapping_add(1);
        if self.sector_frame.len() != g.level.sectors.len() { self.sector_frame = vec![0; g.level.sectors.len()]; }
        if self.framecount == 0 {
            self.framecount = 1;
            for v in self.sector_frame.iter_mut() { *v = 0; }
        }
        // R_ClearClipSegs
        self.solidsegs.clear();
        self.solidsegs.push((-0x7fffffff, -1));
        self.solidsegs.push((self.viewwidth, 0x7fffffff));
        self.solidsegs.resize(8, (0, 0));
        self.newend = 2;
        // R_ClearDrawSegs, R_ClearPlanes, R_ClearSprites
        self.drawsegs.clear();
        self.openings.clear();
        self.lastopening = 0;
        for x in 0..self.viewwidth as usize {
            self.floorclip[x] = self.viewheight as i16;
            self.ceilingclip[x] = -1;
        }
        self.lastvisplane = 0;
        let a = (self.viewangle.wrapping_sub(ANG90) >> 19) as usize;
        self.basexscale = fixed_div(FINESINE[a + 2048], self.centerxfrac);
        self.baseyscale = fixed_div(FINESINE[a], self.centerxfrac).wrapping_neg();
        self.vissprites.clear();

        // walls (§5)
        if g.level.nodes.is_empty() {
            self.subsector(g, 0);
        } else {
            self.render_bsp_node(g, g.level.nodes.len() - 1);
        }
        // §15 limits checked before the surfaces
        if self.lastopening > MAXOPENINGS {
            fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        self.draw_planes(g);
        self.draw_masked(g, player);
    }

    // ------------------------------------------------------------------ bsp (§5.1)

    fn render_bsp_node(&mut self, g: &Game, bspnum: usize) {
        if bspnum & 0x8000 != 0 {
            self.subsector(g, bspnum & 0x7fff);
            return;
        }
        let node = &g.level.nodes[bspnum];
        let side = point_on_node_side(self.viewx, self.viewy, node) as usize;
        self.render_bsp_node(g, node.children[side] as usize);
        if self.check_bbox(&node.bbox[side ^ 1]) {
            self.render_bsp_node(g, node.children[side ^ 1] as usize);
        }
    }

    fn check_bbox(&self, bb: &[i32; 4]) -> bool {
        const CHECK: [[usize; 4]; 11] = [
            [3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0, 0, 0, 0],
            [2, 0, 2, 1], [0, 0, 0, 0], [3, 1, 3, 0], [0, 0, 0, 0],
            [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0],
        ];
        let boxx = if self.viewx <= bb[2] { 0 } else if self.viewx < bb[3] { 1 } else { 2 };
        let boxy = if self.viewy >= bb[0] { 0 } else if self.viewy > bb[1] { 1 } else { 2 };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 { return true; }
        let c = CHECK[boxpos];
        let mut angle1 = self.point_to_angle(bb[c[0]], bb[c[1]]).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(bb[c[2]], bb[c[3]]).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return true; }
        let clip = self.clipangle;
        let mut tspan = angle1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return false; }
            angle1 = clip;
        }
        tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return false; }
            angle2 = clip.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> 19) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> 19) as usize;
        let sx1 = self.viewangletox[a1 & 4095];
        let mut sx2 = self.viewangletox[a2 & 4095];
        if sx1 == sx2 { return false; }
        sx2 -= 1;
        let mut s = 0;
        while self.solidsegs[s].1 < sx2 { s += 1; }
        if sx1 >= self.solidsegs[s].0 && sx2 <= self.solidsegs[s].1 { return false; }
        true
    }

    fn subsector(&mut self, g: &Game, num: usize) {
        let Some(sub) = g.level.subsectors.get(num) else { fatal(&format!("R_Subsector: ss {} with numss = {}", num, g.level.subsectors.len())) };
        let sub = *sub;
        let fs = sub.sector;
        self.frontsector = fs;
        let sec = &g.level.sectors[fs];
        self.floorplane = if sec.floorheight < self.viewz { Some(self.find_plane(g, sec.floorheight, sec.floorpic, sec.lightlevel)) } else { None };
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == g.skyflatnum {
            Some(self.find_plane(g, sec.ceilingheight, sec.ceilingpic, sec.lightlevel))
        } else { None };
        self.add_sprites(g, fs);
        for i in 0..sub.numlines {
            let segnum = sub.firstline + i;
            if segnum >= g.level.segs.len() { break; }
            self.add_line(g, segnum);
        }
        if self.newend > 32 {
            fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, g: &Game, segnum: usize) {
        let seg = &g.level.segs[segnum];
        let mut angle1 = self.point_to_angle(seg.v1.x, seg.v1.y);
        let mut angle2 = self.point_to_angle(seg.v2.x, seg.v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return; }
        let rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clip = self.clipangle;
        let mut tspan = angle1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return; }
            angle1 = clip;
        }
        tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return; }
            angle2 = clip.wrapping_neg();
        }
        let x1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> 19) as usize & 4095];
        let x2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> 19) as usize & 4095];
        if x1 == x2 { return; }
        let front = &g.level.sectors[self.frontsector];
        match seg.backsector {
            None => self.clip_solid(g, segnum, rw_angle1, x1, x2 - 1),
            Some(b) => {
                let back = &g.level.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    self.clip_solid(g, segnum, rw_angle1, x1, x2 - 1);
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    self.clip_pass(g, segnum, rw_angle1, x1, x2 - 1);
                } else if back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic
                    && back.lightlevel == front.lightlevel && g.level.sides[seg.sidedef].midtexture == 0
                {
                } else {
                    self.clip_pass(g, segnum, rw_angle1, x1, x2 - 1);
                }
            }
        }
    }

    fn ensure_ss(&mut self) {
        while self.solidsegs.len() < self.newend + 2 { self.solidsegs.push((0, 0)); }
    }

    /// R_ClipSolidWallSegment, with the list kept exactly as the original (including the extra entry
    /// that remains after merging, §15).
    fn clip_solid(&mut self, g: &Game, seg: usize, a1: u32, first: i32, last: i32) {
        self.ensure_ss();
        let mut start = 0usize;
        while self.solidsegs[start].1 < first.wrapping_sub(1) { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0.wrapping_sub(1) {
                self.store_wall_range(g, seg, a1, first, last);
                let mut next = self.newend;
                self.newend += 1;
                self.ensure_ss();
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = (first, last);
                return;
            }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, seg, a1, first, f - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 { return; }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0.wrapping_sub(1) {
            let (a, b) = (self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            self.store_wall_range(g, seg, a1, a, b);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].1 + 1;
            self.store_wall_range(g, seg, a1, a, last);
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
        self.ensure_ss();
    }

    fn clip_pass(&mut self, g: &Game, seg: usize, a1: u32, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first.wrapping_sub(1) { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0.wrapping_sub(1) {
                self.store_wall_range(g, seg, a1, first, last);
                return;
            }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, seg, a1, first, f - 1);
        }
        if last <= self.solidsegs[start].1 { return; }
        while last >= self.solidsegs[start + 1].0.wrapping_sub(1) {
            let (a, b) = (self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            self.store_wall_range(g, seg, a1, a, b);
            start += 1;
            if last <= self.solidsegs[start].1 { return; }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, seg, a1, a, last);
    }

    // ------------------------------------------------------------------ planes (§6)

    fn new_plane(&mut self, height: i32, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.lastvisplane == MAXVISPLANES { fatal("R_FindPlane: no more visplanes"); }
        let pl = Visplane { height, picnum, lightlevel, minx, maxx, top: [0xff; 322], bottom: [0; 322] };
        if self.visplanes.len() <= self.lastvisplane { self.visplanes.push(pl); } else { self.visplanes[self.lastvisplane] = pl; }
        self.lastvisplane += 1;
        self.lastvisplane - 1
    }

    fn find_plane(&mut self, g: &Game, mut height: i32, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == g.skyflatnum { height = 0; lightlevel = 0; }
        for i in 0..self.lastvisplane {
            let p = &self.visplanes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel { return i; }
        }
        self.new_plane(height, picnum, lightlevel, 320, -1)
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != 0xff { break; }
            x += 1;
        }
        if x > intrh {
            let p = &mut self.visplanes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let (h, pic, l) = (p.height, p.picnum, p.lightlevel);
        self.new_plane(h, pic, l, start, stop)
    }

    fn draw_planes(&mut self, g: &Game) {
        let geom = self.geom();
        for i in 0..self.lastvisplane {
            let (minx, maxx) = (self.visplanes[i].minx, self.visplanes[i].maxx);
            if minx > maxx { continue; }
            if self.visplanes[i].picnum == g.skyflatnum {
                let iscale = self.pspriteiscale >> self.detailshift;
                for x in minx..=maxx {
                    let yl = self.visplanes[i].top[(x + 1) as usize] as i32;
                    let yh = self.visplanes[i].bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let src = self.data.get_column(&g.wad, g.skytexture, angle as i32);
                        let cm = &self.data.colormaps[0..256];
                        draw_column(&mut self.screen, &geom, x, yl, yh, 100 * FRACUNIT, iscale, src, cm);
                    }
                }
                continue;
            }
            let pic = self.visplanes[i].picnum;
            let tpic = if pic >= 0 && (pic as usize) < g.flattranslation.len() { g.flattranslation[pic as usize] } else { pic };
            let lump = g.td.firstflat as i64 + tpic as i64;
            let empty: Vec<u8> = Vec::new();
            let flatrc = if lump >= 0 && (lump as usize) < g.wad.lumps.len() { g.wad.lumps[lump as usize].data.clone() } else { std::rc::Rc::new(empty) };
            let planeheight = self.visplanes[i].height.wrapping_sub(self.viewz).wrapping_abs();
            let light = self.light_index(self.visplanes[i].lightlevel, 0);
            {
                let p = &mut self.visplanes[i];
                p.top[(maxx + 2) as usize] = 0xff;
                p.top[minx as usize] = 0xff;
            }
            let stop = maxx + 1;
            for x in minx..=stop {
                let p = &self.visplanes[i];
                let mut t1 = p.top[x as usize] as i32;
                let mut b1 = p.bottom[x as usize] as i32;
                let mut t2 = p.top[(x + 1) as usize] as i32;
                let mut b2 = p.bottom[(x + 1) as usize] as i32;
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(&geom, &flatrc, planeheight, light, t1, self.spanstart[t1 as usize], x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(&geom, &flatrc, planeheight, light, b1, self.spanstart[b1 as usize], x - 1);
                    b1 -= 1;
                }
                while t2 < t1 && t2 <= b2 {
                    self.spanstart[t2 as usize] = x;
                    t2 += 1;
                }
                while b2 > b1 && b2 >= t2 {
                    self.spanstart[b2 as usize] = x;
                    b2 -= 1;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn map_plane(&mut self, geom: &Geom, flat: &[u8], planeheight: i32, light: usize, y: i32, x1: i32, x2: i32) {
        if y < 0 || y as usize >= self.yslope.len() || x1 < 0 || x2 >= self.viewwidth || x2 < x1 { return; }
        let distance = fixed_mul(planeheight, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]) >> 19) as usize;
        let xfrac = self.viewx.wrapping_add(fixed_mul(FINESINE[angle + 2048], length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(FINESINE[angle], length));
        let cm = match self.fixedcolormap {
            Some(f) => f,
            None => {
                let index = ((distance as u32) >> 20).min(127) as usize;
                self.zlight[light][index] as usize
            }
        };
        let cmap = &self.data.colormaps[cm * 256..cm * 256 + 256];
        draw_span(&mut self.screen, geom, y, x1, x2, xfrac, yfrac, xstep, ystep, flat, cmap);
    }

    // ------------------------------------------------------------------ walls (§5.2–§5.5)

    fn scale_from_global_angle(&self, visangle: u32, normal: u32, distance: i32) -> i32 {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normal));
        let sinea = FINESINE[(anglea >> 19) as usize];
        let sineb = FINESINE[(angleb >> 19) as usize];
        let num = fixed_mul(self.projection, sineb).wrapping_shl(self.detailshift as u32);
        let den = fixed_mul(distance, sinea);
        if den > num >> 16 {
            let s = fixed_div(num, den);
            s.clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    fn clip_value(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::None => -2,
            Clip::ScreenHeight => self.viewheight as i16,
            Clip::NegOne => -1,
            Clip::Open(base) => *self.openings.get((base + x) as usize).unwrap_or(&0),
        }
    }

    fn alloc_openings(&mut self, n: i32) -> i32 {
        let at = self.lastopening;
        self.lastopening += n;
        if self.openings.len() < self.lastopening as usize { self.openings.resize(self.lastopening as usize, 0); }
        at
    }

    fn store_wall_range(&mut self, g: &Game, segnum: usize, rw_angle1: u32, start: i32, stop: i32) {
        if self.drawsegs.len() >= MAXDRAWSEGS { return; }
        let seg = &g.level.segs[segnum];
        let side = &g.level.sides[seg.sidedef];
        let linedef = &g.level.lines[seg.linedef];
        self.mapped.push(seg.linedef);
        let front = &g.level.sectors[self.frontsector];
        let back = seg.backsector.map(|b| &g.level.sectors[b]);
        let mut v = SegVars::default();
        v.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (v.rw_normalangle.wrapping_sub(rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 { offsetangle = ANG90; }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(seg.v1.x, seg.v1.y);
        let sineval = FINESINE[(distangle >> 19) as usize];
        v.rw_distance = fixed_mul(hyp, sineval);
        let mut ds = DrawSeg {
            curline: segnum, x1: start, x2: stop, scale1: 0, scale2: 0, scalestep: 0, silhouette: 0,
            bsilheight: 0, tsilheight: 0, sprtopclip: Clip::None, sprbottomclip: Clip::None, maskedtexturecol: None,
        };
        v.rw_x = start;
        v.rw_stopx = stop + 1;
        v.rw_scale = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]), v.rw_normalangle, v.rw_distance);
        ds.scale1 = v.rw_scale;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]), v.rw_normalangle, v.rw_distance);
            v.rw_scalestep = ds.scale2.wrapping_sub(v.rw_scale) / (stop - start);
            ds.scalestep = v.rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }
        let viewz = self.viewz;
        let mut worldtop = front.ceilingheight.wrapping_sub(viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(viewz);
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let tt = &g.texturetranslation;
        let trans = |t: i32| -> i32 { if t >= 0 && (t as usize) < tt.len() { tt[t as usize] } else { t } };
        let texheight = |t: i32| -> i32 { self.data.textures.get(t as usize).map(|x| x.height).unwrap_or(0) };
        match back {
            None => {
                v.midtexture = trans(side.midtexture);
                v.markfloor = true;
                v.markceiling = true;
                v.rw_midtexturemid = if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                    front.floorheight.wrapping_add(texheight(side.midtexture)).wrapping_sub(viewz)
                } else { worldtop };
                v.rw_midtexturemid = v.rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::ScreenHeight;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(back) => {
                if front.floorheight > back.floorheight {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = front.floorheight;
                } else if back.floorheight > viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = i32::MAX;
                }
                if front.ceilingheight < back.ceilingheight {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = front.ceilingheight;
                } else if back.ceilingheight < viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = i32::MIN;
                }
                if back.ceilingheight <= front.floorheight {
                    ds.sprbottomclip = Clip::NegOne;
                    ds.bsilheight = i32::MAX;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floorheight >= front.ceilingheight {
                    ds.sprtopclip = Clip::ScreenHeight;
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(viewz);
                worldlow = back.floorheight.wrapping_sub(viewz);
                if front.ceilingpic == g.skyflatnum && back.ceilingpic == g.skyflatnum { worldtop = worldhigh; }
                v.markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                v.markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    v.markceiling = true;
                    v.markfloor = true;
                }
                if worldhigh < worldtop {
                    v.toptexture = trans(side.toptexture);
                    v.rw_toptexturemid = if linedef.flags & ML_DONTPEGTOP != 0 { worldtop } else {
                        back.ceilingheight.wrapping_add(texheight(side.toptexture)).wrapping_sub(viewz)
                    };
                }
                if worldlow > worldbottom {
                    v.bottomtexture = trans(side.bottomtexture);
                    v.rw_bottomtexturemid = if linedef.flags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
                }
                v.rw_toptexturemid = v.rw_toptexturemid.wrapping_add(side.rowoffset);
                v.rw_bottomtexturemid = v.rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    v.maskedtexture = true;
                    let at = self.alloc_openings(v.rw_stopx - v.rw_x);
                    v.maskedtexturecol = at - v.rw_x;
                    ds.maskedtexturecol = Some(v.maskedtexturecol);
                }
            }
        }
        v.segtextured = v.midtexture != 0 || v.toptexture != 0 || v.bottomtexture != 0 || v.maskedtexture;
        if v.segtextured {
            let mut offsetangle = v.rw_normalangle.wrapping_sub(rw_angle1);
            if offsetangle > ANG180 { offsetangle = offsetangle.wrapping_neg(); }
            if offsetangle > ANG90 { offsetangle = ANG90; }
            let sineval = FINESINE[(offsetangle >> 19) as usize];
            v.rw_offset = fixed_mul(hyp, sineval);
            if v.rw_normalangle.wrapping_sub(rw_angle1) < ANG180 { v.rw_offset = v.rw_offset.wrapping_neg(); }
            v.rw_offset = v.rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            v.rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(v.rw_normalangle);
            v.walllight = if self.fixedcolormap.is_some() { usize::MAX } else {
                let adj = if seg.v1.y == seg.v2.y { -1 } else if seg.v1.x == seg.v2.x { 1 } else { 0 };
                self.light_index(front.lightlevel, adj)
            };
        }
        if front.floorheight >= viewz { v.markfloor = false; }
        if front.ceilingheight <= viewz && front.ceilingpic != g.skyflatnum { v.markceiling = false; }
        worldtop >>= 4;
        worldbottom >>= 4;
        v.topstep = fixed_mul(v.rw_scalestep, worldtop).wrapping_neg();
        v.topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, v.rw_scale));
        v.bottomstep = fixed_mul(v.rw_scalestep, worldbottom).wrapping_neg();
        v.bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, v.rw_scale));
        if back.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                v.pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, v.rw_scale));
                v.pixhighstep = fixed_mul(v.rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                v.pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, v.rw_scale));
                v.pixlowstep = fixed_mul(v.rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if v.markceiling {
            if let Some(cp) = self.ceilingplane { self.ceilingplane = Some(self.check_plane(cp, v.rw_x, v.rw_stopx - 1)); }
        }
        if v.markfloor {
            if let Some(fp) = self.floorplane { self.floorplane = Some(self.check_plane(fp, v.rw_x, v.rw_stopx - 1)); }
        }
        self.render_seg_loop(g, &mut v);
        if (ds.silhouette & SIL_TOP != 0 || v.maskedtexture) && ds.sprtopclip == Clip::None {
            let n = v.rw_stopx - start;
            let at = self.alloc_openings(n);
            for k in 0..n { self.openings[(at + k) as usize] = self.ceilingclip[(start + k) as usize]; }
            ds.sprtopclip = Clip::Open(at - start);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || v.maskedtexture) && ds.sprbottomclip == Clip::None {
            let n = v.rw_stopx - start;
            let at = self.alloc_openings(n);
            for k in 0..n { self.openings[(at + k) as usize] = self.floorclip[(start + k) as usize]; }
            ds.sprbottomclip = Clip::Open(at - start);
        }
        if v.maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if v.maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
    }

    fn render_seg_loop(&mut self, g: &Game, v: &mut SegVars) {
        let geom = self.geom();
        let mut texturecolumn = 0;
        let mut cm: usize = 0;
        let mut iscale = 0;
        while v.rw_x < v.rw_stopx {
            let x = v.rw_x as usize;
            let mut yl = v.topfrac.wrapping_add(HEIGHTUNIT - 1) >> 12;
            let cc = self.ceilingclip[x] as i32;
            let fc = self.floorclip[x] as i32;
            if yl < cc + 1 { yl = cc + 1; }
            if v.markceiling {
                let top = cc + 1;
                let mut bottom = yl - 1;
                if bottom >= fc { bottom = fc - 1; }
                if top <= bottom {
                    if let Some(cp) = self.ceilingplane {
                        self.visplanes[cp].top[x + 1] = top as u8;
                        self.visplanes[cp].bottom[x + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = v.bottomfrac >> 12;
            if yh >= fc { yh = fc - 1; }
            if v.markfloor {
                let mut top = yh + 1;
                let bottom = fc - 1;
                if top <= cc { top = cc + 1; }
                if top <= bottom {
                    if let Some(fp) = self.floorplane {
                        self.visplanes[fp].top[x + 1] = top as u8;
                        self.visplanes[fp].bottom[x + 1] = bottom as u8;
                    }
                }
            }
            if v.segtextured {
                let angle = (v.rw_centerangle.wrapping_add(self.xtoviewangle[x]) >> 19) as usize;
                texturecolumn = v.rw_offset.wrapping_sub(fixed_mul(tangent_ext(angle), v.rw_distance)) >> 16;
                cm = match self.fixedcolormap {
                    Some(f) => f,
                    None => {
                        let index = ((v.rw_scale as u32) >> 12).min(47) as usize;
                        self.scalelight[v.walllight][index] as usize
                    }
                };
                iscale = (0xffff_ffffu32 / (v.rw_scale as u32).max(1)) as i32;
            }
            if v.midtexture != 0 {
                let src = self.data.get_column(&g.wad, v.midtexture, texturecolumn);
                let cmap = &self.data.colormaps[cm * 256..cm * 256 + 256];
                draw_column(&mut self.screen, &geom, v.rw_x, yl, yh, v.rw_midtexturemid, iscale, src, cmap);
                self.ceilingclip[x] = self.viewheight as i16;
                self.floorclip[x] = -1;
            } else {
                if v.toptexture != 0 {
                    let mut mid = v.pixhigh >> 12;
                    v.pixhigh = v.pixhigh.wrapping_add(v.pixhighstep);
                    if mid >= fc { mid = fc - 1; }
                    if mid >= yl {
                        let src = self.data.get_column(&g.wad, v.toptexture, texturecolumn);
                        let cmap = &self.data.colormaps[cm * 256..cm * 256 + 256];
                        draw_column(&mut self.screen, &geom, v.rw_x, yl, mid, v.rw_toptexturemid, iscale, src, cmap);
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if v.markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }
                if v.bottomtexture != 0 {
                    let mut mid = v.pixlow.wrapping_add(HEIGHTUNIT - 1) >> 12;
                    v.pixlow = v.pixlow.wrapping_add(v.pixlowstep);
                    let cc2 = self.ceilingclip[x] as i32;
                    if mid <= cc2 { mid = cc2 + 1; }
                    if mid <= yh {
                        let src = self.data.get_column(&g.wad, v.bottomtexture, texturecolumn);
                        let cmap = &self.data.colormaps[cm * 256..cm * 256 + 256];
                        draw_column(&mut self.screen, &geom, v.rw_x, mid, yh, v.rw_bottomtexturemid, iscale, src, cmap);
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if v.markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }
                if v.maskedtexture {
                    let i = (v.maskedtexturecol + v.rw_x) as usize;
                    self.openings[i] = texturecolumn as i16;
                }
            }
            v.rw_scale = v.rw_scale.wrapping_add(v.rw_scalestep);
            v.topfrac = v.topfrac.wrapping_add(v.topstep);
            v.bottomfrac = v.bottomfrac.wrapping_add(v.bottomstep);
            v.rw_x += 1;
        }
    }

    // ------------------------------------------------------------------ objects (§8, §9)

    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_frame[sec] == self.framecount { return; }
        self.sector_frame[sec] = self.framecount;
        let light = self.light_index(g.level.sectors[sec].lightlevel, 0);
        let mut t = g.level.sectors[sec].thinglist;
        let mut guard = 0;
        while let Some(i) = t {
            self.project_sprite(g, i, light);
            t = g.mobjs[i].snext;
            guard += 1;
            if guard > 1_000_000 { break; }
        }
    }

    fn sprite_frame(&self, g: &Game, sprite: i32, frame: i32) -> super::data::SpriteFrame {
        let Some(def) = self.data.sprites.get(sprite as usize) else {
            fatal(&format!("R_ProjectSprite: invalid sprite number {}", sprite))
        };
        let f = (frame & 0x7fff) as usize;
        if f >= def.frames.len() {
            fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, frame));
        }
        let _ = g;
        def.frames[f]
    }

    fn project_sprite(&mut self, g: &Game, idx: usize, light: usize) {
        let thing = &g.mobjs[idx];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < MINZ { return; }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) { return; }
        let sf = self.sprite_frame(g, thing.sprite, thing.frame);
        let (lump, flip) = if sf.rotate {
            let ang = self.point_to_angle(thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        let p = &g.wad.lumps[lump].data;
        let width = (rd16(p, 0) as i32) << 16;
        let leftoff = (rd16(p, 4) as i32) << 16;
        let topoff = (rd16(p, 6) as i32) << 16;
        tx = tx.wrapping_sub(leftoff);
        let x1 = self.centerxfrac.wrapping_add(fixed_mul(tx, xscale)) >> 16;
        if x1 > self.viewwidth { return; }
        tx = tx.wrapping_add(width);
        let x2 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale)) >> 16) - 1;
        if x2 < 0 { return; }
        if self.vissprites.len() >= MAXVISSPRITES { return; }
        let mut vis = VisSprite {
            mobjflags: thing.flags,
            scale: xscale.wrapping_shl(self.detailshift as u32),
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt: thing.z.wrapping_add(topoff),
            ..Default::default()
        };
        vis.texturemid = vis.gzt.wrapping_sub(self.viewz);
        vis.x1 = x1.max(0);
        vis.x2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
        let iscale = fixed_div(FRACUNIT, xscale);
        if flip {
            vis.startfrac = width - 1;
            vis.xiscale = iscale.wrapping_neg();
        } else {
            vis.startfrac = 0;
            vis.xiscale = iscale;
        }
        if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
        vis.patch = lump;
        vis.colormap = if thing.flags & MF_SHADOW != 0 {
            None
        } else if let Some(f) = self.fixedcolormap {
            Some(f)
        } else if thing.frame & 0x8000 != 0 || thing.flags & MF_THRALL != 0 {
            Some(0)
        } else {
            let index = (xscale >> (12 - self.detailshift)).clamp(0, 47) as usize;
            Some(self.scalelight[light][index] as usize)
        };
        self.vissprites.push(vis);
    }

    /// R_DrawMaskedColumn: strips of a column (§8.3) between the limits.
    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(&mut self, x: i32, data: &[u8], colpos: isize, stop_at: usize, sprtopscreen: i32, spryscale: i32,
        texturemid: i32, iscale: i32, cmap: Option<usize>, translation: usize, floorclip: i16, ceilingclip: i16) {
        let geom = self.geom();
        let mut pos = colpos;
        loop {
            if pos < 0 || pos as usize >= stop_at || pos as usize >= data.len() { break; }
            let top = data[pos as usize];
            if top == 0xff { break; }
            let len = *data.get(pos as usize + 1).unwrap_or(&0) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(top as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(len));
            let mut yl = topscreen.wrapping_add(FRACUNIT - 1) >> 16;
            let mut yh = bottomscreen.wrapping_sub(1) >> 16;
            if yh >= floorclip as i32 { yh = floorclip as i32 - 1; }
            if yl <= ceilingclip as i32 { yl = ceilingclip as i32 + 1; }
            if yl <= yh {
                let src = ColSrc { data, base: pos + 3 };
                let tm = texturemid.wrapping_sub((top as i32) << 16);
                match cmap {
                    None => {
                        let cm6 = &self.data.colormaps[6 * 256..7 * 256];
                        draw_fuzz_column(&mut self.screen, &geom, x, yl, yh, &mut self.fuzzpos, cm6);
                    }
                    Some(c) => {
                        let cm = &self.data.colormaps[c * 256..c * 256 + 256];
                        if translation != 0 {
                            let tr = &self.data.translations[(translation - 1) * 256..translation * 256];
                            draw_translated_column(&mut self.screen, &geom, x, yl, yh, tm, iscale, src, cm, tr);
                        } else {
                            draw_column(&mut self.screen, &geom, x, yl, yh, tm, iscale, src, cm);
                        }
                    }
                }
            }
            pos += len as isize + 4;
        }
    }

    fn draw_vis_sprite(&mut self, g: &Game, vis: &VisSprite, clipbot: &[i16], cliptop: &[i16]) {
        let lumpdata = g.wad.lumps[vis.patch].data.clone();
        let p: &[u8] = &lumpdata;
        let pwidth = rd16(p, 0) as i32;
        let translation = if vis.colormap.is_some() && vis.mobjflags & MF_TRANSLATION != 0 {
            ((vis.mobjflags & MF_TRANSLATION) >> MF_TRANSSHIFT) as usize
        } else { 0 };
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> 16;
            if texturecolumn < 0 || texturecolumn >= pwidth {
                fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let colofs = crate::wad::rd32(p, 8 + texturecolumn as usize * 4) as isize;
            let i = (x - vis.x1) as usize;
            self.draw_masked_column(x, p, colofs, usize::MAX, sprtopscreen, spryscale, vis.texturemid, iscale,
                vis.colormap, translation, clipbot[i], cliptop[i]);
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    fn draw_masked(&mut self, g: &Game, player: usize) {
        // R_SortVisSprites: by scale, smallest first, stable.
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for &i in &order {
            let spr = self.vissprites[i];
            self.draw_sprite(g, &spr);
        }
        for d in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[d].maskedtexturecol.is_some() {
                let (x1, x2) = (self.drawsegs[d].x1, self.drawsegs[d].x2);
                self.render_masked_seg_range(g, d, x1, x2);
            }
        }
        if self.viewangleoffset == 0 {
            self.draw_player_sprites(g, player);
        }
    }

    fn draw_sprite(&mut self, g: &Game, spr: &VisSprite) {
        if spr.x2 < spr.x1 { return; }
        let n = (spr.x2 - spr.x1 + 1) as usize;
        let mut clipbot = vec![-2i16; n];
        let mut cliptop = vec![-2i16; n];
        for d in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[d];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) { continue; }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let seg = &g.level.segs[ds.curline];
            let behind = scale < spr.scale || (lowscale < spr.scale && {
                let node = Node { x: seg.v1.x, y: seg.v1.y, dx: seg.v2.x.wrapping_sub(seg.v1.x), dy: seg.v2.y.wrapping_sub(seg.v1.y), ..Default::default() };
                point_on_node_side(spr.gx, spr.gy, &node) == 0
            });
            if behind {
                if ds.maskedtexturecol.is_some() { self.render_masked_seg_range(g, d, r1, r2); }
                continue;
            }
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight { sil &= !SIL_BOTTOM; }
            if spr.gzt <= ds.tsilheight { sil &= !SIL_TOP; }
            for x in r1..=r2 {
                let i = (x - spr.x1) as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[i] == -2 { clipbot[i] = self.clip_value(ds.sprbottomclip, x); }
                if sil & SIL_TOP != 0 && cliptop[i] == -2 { cliptop[i] = self.clip_value(ds.sprtopclip, x); }
            }
        }
        for i in 0..n {
            if clipbot[i] == -2 { clipbot[i] = self.viewheight as i16; }
            if cliptop[i] == -2 { cliptop[i] = -1; }
        }
        self.draw_vis_sprite(g, spr, &clipbot, &cliptop);
    }

    fn render_masked_seg_range(&mut self, g: &Game, d: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[d];
        let Some(mcol) = ds.maskedtexturecol else { return };
        let seg = &g.level.segs[ds.curline];
        let front = &g.level.sectors[seg.frontsector];
        let Some(bs) = seg.backsector else { return };
        let back = &g.level.sectors[bs];
        let side = &g.level.sides[seg.sidedef];
        let tt = &g.texturetranslation;
        let texnum = if side.midtexture >= 0 && (side.midtexture as usize) < tt.len() { tt[side.midtexture as usize] } else { side.midtexture };
        let adj = if seg.v1.y == seg.v2.y { -1 } else if seg.v1.x == seg.v2.x { 1 } else { 0 };
        let light = self.light_index(front.lightlevel, adj);
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        let texheight = self.data.textures.get(texnum as usize).map(|t| t.height).unwrap_or(0);
        let mut texturemid = if g.level.lines[seg.linedef].flags & ML_DONTPEGBOTTOM != 0 {
            front.floorheight.max(back.floorheight).wrapping_add(texheight).wrapping_sub(self.viewz)
        } else {
            front.ceilingheight.min(back.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        for x in x1..=x2 {
            let oi = (mcol + x) as usize;
            let col = self.openings[oi];
            if col != i16::MAX {
                let cm = match self.fixedcolormap {
                    Some(f) => f,
                    None => {
                        let index = (spryscale >> 12).clamp(0, 47) as usize;
                        let index = if spryscale < 0 { 47 } else { index };
                        self.scalelight[light][index] as usize
                    }
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                let fc = self.clip_value(ds.sprbottomclip, x);
                let cc = self.clip_value(ds.sprtopclip, x);
                // The strips are read from 3 bytes before the first pixel (§10).
                let composite = self.data.column_is_composite(texnum, col as i32);
                let rdata = std::mem::take(&mut self.data);
                {
                    let src = rdata.get_column(&g.wad, texnum, col as i32);
                    let stop = if composite {
                        rdata.textures.get(texnum as usize).map(|t| t.compositesize).unwrap_or(0)
                    } else { usize::MAX };
                    let colpos = src.base - 3;
                    // A put-together column at the very start has nothing before it: nothing is drawn.
                    if !(composite && colpos < 0) {
                        // Use a temporary RenderState-free call: draw with the data moved out.
                        self.data_tmp_draw(&rdata, x, src.data, colpos, stop, sprtopscreen, spryscale, texturemid, iscale, cm, fc, cc);
                    }
                }
                self.data = rdata;
                self.openings[oi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn data_tmp_draw(&mut self, rdata: &RData, x: i32, data: &[u8], colpos: isize, stop_at: usize, sprtopscreen: i32, spryscale: i32,
        texturemid: i32, iscale: i32, cm: usize, floorclip: i16, ceilingclip: i16) {
        let geom = self.geom();
        let cmap = &rdata.colormaps[cm * 256..cm * 256 + 256];
        let mut pos = colpos;
        loop {
            if pos < 0 || pos as usize >= stop_at || pos as usize >= data.len() { break; }
            let top = data[pos as usize];
            if top == 0xff { break; }
            let len = *data.get(pos as usize + 1).unwrap_or(&0) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(top as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(len));
            let mut yl = topscreen.wrapping_add(FRACUNIT - 1) >> 16;
            let mut yh = bottomscreen.wrapping_sub(1) >> 16;
            if yh >= floorclip as i32 { yh = floorclip as i32 - 1; }
            if yl <= ceilingclip as i32 { yl = ceilingclip as i32 + 1; }
            if yl <= yh {
                let src = ColSrc { data, base: pos + 3 };
                let tm = texturemid.wrapping_sub((top as i32) << 16);
                draw_column(&mut self.screen, &geom, x, yl, yh, tm, iscale, src, cmap);
            }
            pos += len as isize + 4;
        }
    }

    // ------------------------------------------------------------------ weapon (§11)

    fn draw_player_sprites(&mut self, g: &Game, player: usize) {
        let p = &g.players[player];
        let Some(mo) = p.mo else { return };
        let sec = g.level.subsectors[g.mobjs[mo].subsector].sector;
        let light = self.light_index(g.level.sectors[sec].lightlevel, 0);
        for psp in p.psprites.iter() {
            let Some(st) = psp.state else { continue };
            let Some(state) = g.states.get(st as usize) else { continue };
            let sf = self.sprite_frame(g, state.sprite, state.frame);
            let lump = sf.lump[0];
            let flip = sf.flip[0];
            let lp = &g.wad.lumps[lump].data;
            let width = (rd16(lp, 0) as i32) << 16;
            let leftoff = (rd16(lp, 4) as i32) << 16;
            let topoff = (rd16(lp, 6) as i32) << 16;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(leftoff);
            let x1 = self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale)) >> 16;
            if x1 > self.viewwidth { continue; }
            tx = tx.wrapping_add(width);
            let x2 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale)) >> 16) - 1;
            if x2 < 0 { continue; }
            let mut vis = VisSprite { mobjflags: 0, ..Default::default() };
            vis.texturemid = (100 << 16) + FRACUNIT / 2 - psp.sy.wrapping_sub(topoff);
            vis.x1 = x1.max(0);
            vis.x2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
            vis.scale = self.pspritescale << self.detailshift;
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = width - 1;
            } else {
                vis.xiscale = self.pspriteiscale;
                vis.startfrac = 0;
            }
            if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
            vis.patch = lump;
            let inv = p.powers[crate::defs::PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(f) = self.fixedcolormap {
                Some(f)
            } else if state.frame & 0x8000 != 0 {
                Some(0)
            } else {
                Some(self.scalelight[light][47] as usize)
            };
            if vis.x2 < vis.x1 { continue; }
            let n = (vis.x2 - vis.x1 + 1) as usize;
            let clipbot = vec![self.viewheight as i16; n];
            let cliptop = vec![-1i16; n];
            self.draw_vis_sprite(g, &vis, &clipbot, &cliptop);
        }
    }
}

const SIL_BOTH: i32 = 3;
