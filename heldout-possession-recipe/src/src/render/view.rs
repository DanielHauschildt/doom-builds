//! Walls, the way through the level, floors, ceilings and sky (chapter 09 §5, §6, §15).
use super::*;
use crate::game::level::{Seg, BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP, ML_DONTPEGBOTTOM, ML_DONTPEGTOP};
use crate::game::maputl::node_point_side;

const CHECKCOORD: [[usize; 4]; 11] = [
    [3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0, 0, 0, 0], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1],
    [2, 1, 3, 1], [2, 1, 3, 0],
];

/// Distance for drawing walls (chapter 02 §7).
pub(crate) fn point_to_dist(r: &Renderer, x: i32, y: i32) -> i32 {
    let mut dx = x.wrapping_sub(r.viewx).wrapping_abs();
    let mut dy = y.wrapping_sub(r.viewy).wrapping_abs();
    if dx == 0 && dy == 0 { return 0; }
    if dy > dx { std::mem::swap(&mut dx, &mut dy); }
    let idx = (fdiv(dy, dx) >> 5) as usize;
    let ang = crate::data::tables::ARCTAN[idx.min(crate::data::tables::ARCTAN.len() - 1)].wrapping_add(ANG90);
    fdiv(dx, finesine(fine(ang)))
}

/// Side of a wall piece a point is on; 0 front (chapter 09 §5.6).
pub(crate) fn point_on_seg_side(x: i32, y: i32, g: &Game, seg: &Seg) -> i32 {
    let v1 = g.level.m.vertexes[seg.v1];
    let v2 = g.level.m.vertexes[seg.v2];
    let node = crate::game::level::Node { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y), ..Default::default() };
    node_point_side(x, y, &node)
}

/// What a wall piece keeps while its stretches are drawn.
struct SegCtx {
    curline: usize,
    frontsector: usize,
    backsector: Option<usize>,
    rw_angle1: u32,
}

/// Surfaces of the subsector being visited.
struct SubCtx { floorplane: Option<usize>, ceilingplane: Option<usize> }

impl Renderer {
    #[inline]
    fn point_to_angle(&self, x: i32, y: i32) -> u32 { point_to_angle2(self.viewx, self.viewy, x, y) }

    pub(crate) fn render_bsp_node(&mut self, g: &Game, scr: &mut [u8], bspnum: usize) {
        let mut stack: Vec<(usize, u8)> = Vec::new();
        // recursion written out: (node, stage)
        let mut cur = bspnum as u32;
        loop {
            if cur & 0x8000 != 0 {
                self.subsector(g, scr, (cur & 0x7fff) as usize);
                // pop
                loop {
                    let Some((n, stage)) = stack.pop() else { return };
                    if stage == 0 {
                        let node = &g.level.m.nodes[n];
                        let side = node_point_side(self.viewx, self.viewy, node) as usize;
                        stack.push((n, 1));
                        if self.check_bbox(&node.bbox[side ^ 1]) {
                            cur = node.children[side ^ 1] as u32;
                            break;
                        }
                    }
                }
                continue;
            }
            let node = &g.level.m.nodes[cur as usize];
            let side = node_point_side(self.viewx, self.viewy, node) as usize;
            stack.push((cur as usize, 0));
            cur = node.children[side] as u32;
        }
    }

    fn check_bbox(&self, bspcoord: &[i32; 4]) -> bool {
        let boxx = if self.viewx <= bspcoord[BOXLEFT] { 0 } else if self.viewx < bspcoord[BOXRIGHT] { 1 } else { 2 };
        let boxy = if self.viewy >= bspcoord[BOXTOP] { 0 } else if self.viewy > bspcoord[BOXBOTTOM] { 1 } else { 2 };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 { return true; }
        let c = CHECKCOORD[boxpos];
        let (x1, y1, x2, y2) = (bspcoord[c[0]], bspcoord[c[1]], bspcoord[c[2]], bspcoord[c[3]]);
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return true; }
        let clip = self.clipangle;
        let mut tspan = angle1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return false; }
            angle1 = clip;
        }
        let mut tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return false; }
            angle2 = clip.wrapping_neg();
        }
        let sx1 = self.viewangletox[fine(angle1.wrapping_add(ANG90))];
        let mut sx2 = self.viewangletox[fine(angle2.wrapping_add(ANG90))];
        if sx1 == sx2 { return false; }
        sx2 -= 1;
        let mut i = 0;
        while self.solidsegs[i].1 < sx2 { i += 1; }
        !(sx1 >= self.solidsegs[i].0 && sx2 <= self.solidsegs[i].1)
    }

    pub(crate) fn subsector(&mut self, g: &Game, scr: &mut [u8], num: usize) {
        let m = &g.level.m;
        let sub = &m.subsectors[num];
        let fs = sub.sector;
        let front = &m.sectors[fs];
        let floorplane = if front.floorheight < self.viewz {
            Some(self.find_plane(g, front.floorheight, front.floorpic, front.lightlevel))
        } else { None };
        let ceilingplane = if front.ceilingheight > self.viewz || front.ceilingpic == g.level.sky_flat {
            Some(self.find_plane(g, front.ceilingheight, front.ceilingpic, front.lightlevel))
        } else { None };
        let mut sc = SubCtx { floorplane, ceilingplane };
        self.add_sprites(g, fs);
        for i in 0..sub.numlines {
            self.add_line(g, scr, sub.firstline + i, fs, &mut sc);
        }
        if self.newend > 32 {
            crate::fatal(&format!("R_Subsector: solidsegs overflow ({})", self.newend));
        }
    }

    fn add_line(&mut self, g: &Game, scr: &mut [u8], segi: usize, fs: usize, sc: &mut SubCtx) {
        let m = &g.level.m;
        let line = &m.segs[segi];
        let v1 = m.vertexes[line.v1];
        let v2 = m.vertexes[line.v2];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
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
        let mut tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return; }
            angle2 = clip.wrapping_neg();
        }
        let x1 = self.viewangletox[fine(angle1.wrapping_add(ANG90))];
        let x2 = self.viewangletox[fine(angle2.wrapping_add(ANG90))];
        if x1 == x2 { return; }
        let ctx = SegCtx { curline: segi, frontsector: fs, backsector: line.backsector, rw_angle1 };
        let front = &m.sectors[fs];
        let Some(bs) = line.backsector else {
            self.clip_solid(g, scr, &ctx, sc, x1, x2 - 1);
            return;
        };
        let back = &m.sectors[bs];
        if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
            self.clip_solid(g, scr, &ctx, sc, x1, x2 - 1);
            return;
        }
        if back.ceilingheight == front.ceilingheight && back.floorheight == front.floorheight
            && back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic && back.lightlevel == front.lightlevel
            && m.sides[line.sidedef].midtexture == 0 {
            return;
        }
        self.clip_pass(g, scr, &ctx, sc, x1, x2 - 1);
    }

    fn ensure_solidsegs(&mut self) {
        if self.solidsegs.len() < self.newend + 4 { let n = self.newend + 64; self.solidsegs.resize(n, (0, 0)); }
    }

    fn clip_solid(&mut self, g: &Game, scr: &mut [u8], ctx: &SegCtx, sc: &mut SubCtx, first: i32, last: i32) {
        self.ensure_solidsegs();
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, ctx, sc, first, last);
                let mut next = self.newend;
                self.newend += 1;
                while next != start { self.solidsegs[next] = self.solidsegs[next - 1]; next -= 1; }
                self.solidsegs[next] = (first, last);
                return;
            }
            let s0 = self.solidsegs[start].0;
            self.store_wall_range(g, scr, ctx, sc, first, s0 - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 { return; }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let (a, b) = (self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            self.store_wall_range(g, scr, ctx, sc, a, b);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].1 + 1;
            self.store_wall_range(g, scr, ctx, sc, a, last);
            self.solidsegs[start].1 = last;
        }
        if next == start { return; }
        // the original copies one entry too many
        loop {
            let done = next == self.newend;
            next += 1;
            if done { break; }
            start += 1;
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass(&mut self, g: &Game, scr: &mut [u8], ctx: &SegCtx, sc: &mut SubCtx, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, ctx, sc, first, last);
                return;
            }
            let s0 = self.solidsegs[start].0;
            self.store_wall_range(g, scr, ctx, sc, first, s0 - 1);
        }
        if last <= self.solidsegs[start].1 { return; }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let (a, b) = (self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            self.store_wall_range(g, scr, ctx, sc, a, b);
            start += 1;
            if last <= self.solidsegs[start].1 { return; }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, scr, ctx, sc, a, last);
    }

    fn scale_from_global_angle(&self, visangle: u32, normalangle: u32, distance: i32) -> i32 {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fmul(self.centerxfrac, sineb).wrapping_shl(self.detailshift as u32);
        let den = fmul(distance, sinea);
        if den > num >> 16 {
            let s = fdiv(num, den);
            if s > 64 * FRACUNIT { 64 * FRACUNIT } else if s < 256 { 256 } else { s }
        } else { 64 * FRACUNIT }
    }

    fn ensure_openings(&mut self, n: usize) {
        if self.openings.len() < self.lastopening + n + 2 { let l = self.lastopening + n + 1024; self.openings.resize(l, 0); }
    }

    fn store_wall_range(&mut self, g: &Game, scr: &mut [u8], ctx: &SegCtx, sc: &mut SubCtx, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS { return; }
        let m = &g.level.m;
        let curline = &m.segs[ctx.curline];
        let sidedef = &m.sides[curline.sidedef];
        let linedef = &m.lines[curline.linedef];
        self.mapped.push(curline.linedef);
        let front = &m.sectors[ctx.frontsector];
        let sky = g.level.sky_flat;
        let tt = |t: i32| -> usize { g.texturetranslation.get(t as usize).copied().unwrap_or(t) as usize };
        let theight = |t: i32| -> i32 { self.data.textures.get(t as usize).map(|x| x.height).unwrap_or(0) << FRACBITS };

        let rw_normalangle = curline.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(ctx.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 { offsetangle = ANG90; }
        let distangle = ANG90.wrapping_sub(offsetangle);
        let v1 = m.vertexes[curline.v1];
        let v2 = m.vertexes[curline.v2];
        let hyp = point_to_dist(self, v1.x, v1.y);
        let rw_distance = fmul(hyp, finesine(fine(distangle)));

        let mut ds = DrawSeg {
            curline: ctx.curline, x1: start, x2: stop, scale1: 0, scale2: 0, scalestep: 0,
            silhouette: 0, bsilheight: 0, tsilheight: 0, sprtopclip: Clip::None, sprbottomclip: Clip::None, masked: None,
        };
        let rw_stopx = stop + 1;
        let mut rw_scale = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]), rw_normalangle, rw_distance);
        ds.scale1 = rw_scale;
        let mut rw_scalestep = 0;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]), rw_normalangle, rw_distance);
            rw_scalestep = ds.scale2.wrapping_sub(rw_scale) / (stop - start);
            ds.scalestep = rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }

        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let (mut midtexture, mut toptexture, mut bottomtexture) = (0usize, 0usize, 0usize);
        let mut maskedtexture = false;
        let mut maskedcol: isize = 0;
        let (mut markfloor, mut markceiling);
        let (mut rw_midtexturemid, mut rw_toptexturemid, mut rw_bottomtexturemid) = (0, 0, 0);
        let (mut worldhigh, mut worldlow) = (0, 0);
        match ctx.backsector {
            None => {
                midtexture = tt(sidedef.midtexture);
                markfloor = true;
                markceiling = true;
                if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(theight(sidedef.midtexture));
                    rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid = rw_midtexturemid.wrapping_add(sidedef.rowoffset);
                ds.silhouette = SIL_BOTTOM | SIL_TOP;
                ds.sprtopclip = Clip::Height;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(bs) => {
                let back = &m.sectors[bs];
                if front.floorheight > back.floorheight {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = front.floorheight;
                } else if back.floorheight > self.viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = i32::MAX;
                }
                if front.ceilingheight < back.ceilingheight {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = front.ceilingheight;
                } else if back.ceilingheight < self.viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = i32::MIN;
                }
                if back.ceilingheight <= front.floorheight {
                    ds.sprbottomclip = Clip::NegOne;
                    ds.bsilheight = i32::MAX;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floorheight >= front.ceilingheight {
                    ds.sprtopclip = Clip::Height;
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == sky && back.ceilingpic == sky { worldtop = worldhigh; }
                markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    markceiling = true;
                    markfloor = true;
                }
                if worldhigh < worldtop {
                    toptexture = tt(sidedef.toptexture);
                    if linedef.flags & ML_DONTPEGTOP != 0 {
                        rw_toptexturemid = worldtop;
                    } else {
                        let vtop = back.ceilingheight.wrapping_add(theight(sidedef.toptexture));
                        rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if worldlow > worldbottom {
                    bottomtexture = tt(sidedef.bottomtexture);
                    rw_bottomtexturemid = if linedef.flags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(sidedef.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(sidedef.rowoffset);
                if sidedef.midtexture != 0 {
                    maskedtexture = true;
                    let n = (rw_stopx - start) as usize;
                    self.ensure_openings(n);
                    maskedcol = self.lastopening as isize - start as isize;
                    ds.masked = Some(maskedcol);
                    self.lastopening += n;
                }
            }
        }
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0u32;
        let mut walllights = [0u8; 48];
        if segtextured {
            let mut offsetangle = rw_normalangle.wrapping_sub(ctx.rw_angle1);
            if offsetangle > ANG180 { offsetangle = offsetangle.wrapping_neg(); }
            if offsetangle > ANG90 { offsetangle = ANG90; }
            rw_offset = fmul(hyp, finesine(fine(offsetangle)));
            if rw_normalangle.wrapping_sub(ctx.rw_angle1) < ANG180 { rw_offset = rw_offset.wrapping_neg(); }
            rw_offset = rw_offset.wrapping_add(sidedef.textureoffset).wrapping_add(curline.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            let mut lightnum = (front.lightlevel >> 4) + self.extralight;
            if v1.y == v2.y { lightnum -= 1; } else if v1.x == v2.x { lightnum += 1; }
            walllights = self.scalelight[lightnum.clamp(0, 15) as usize];
        }
        if front.floorheight >= self.viewz { markfloor = false; }
        if front.ceilingheight <= self.viewz && front.ceilingpic != sky { markceiling = false; }

        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fmul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = (self.centeryfrac >> 4).wrapping_sub(fmul(worldtop, rw_scale));
        let bottomstep = fmul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fmul(worldbottom, rw_scale));
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if ctx.backsector.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = (self.centeryfrac >> 4).wrapping_sub(fmul(worldhigh, rw_scale));
                pixhighstep = fmul(rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = (self.centeryfrac >> 4).wrapping_sub(fmul(worldlow, rw_scale));
                pixlowstep = fmul(rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if markceiling { if let Some(p) = sc.ceilingplane { sc.ceilingplane = Some(self.check_plane(p, start, rw_stopx - 1)); } }
        if markfloor { if let Some(p) = sc.floorplane { sc.floorplane = Some(self.check_plane(p, start, rw_stopx - 1)); } }
        // a plane may be missing when the subsector didn't create one; then nothing is marked
        let cp = if markceiling { sc.ceilingplane } else { None };
        let fp = if markfloor { sc.floorplane } else { None };
        let markceiling = cp.is_some();
        let markfloor = fp.is_some();

        // the seg loop
        let fixed = self.fixedcolormap;
        for x in start..rw_stopx {
            let xi = x as usize;
            let mut yl = (topfrac.wrapping_add(4095)) >> 12;
            if yl < self.ceilingclip[xi] as i32 + 1 { yl = self.ceilingclip[xi] as i32 + 1; }
            if markceiling {
                let top = self.ceilingclip[xi] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[xi] as i32 { bottom = self.floorclip[xi] as i32 - 1; }
                if top <= bottom {
                    let pl = &mut self.visplanes[cp.unwrap()];
                    pl.top[xi + 1] = top as u8;
                    pl.bottom[xi + 1] = bottom as u8;
                }
            }
            let mut yh = bottomfrac >> 12;
            if yh >= self.floorclip[xi] as i32 { yh = self.floorclip[xi] as i32 - 1; }
            if markfloor {
                let mut top = yh + 1;
                let bottom = self.floorclip[xi] as i32 - 1;
                if top <= self.ceilingclip[xi] as i32 { top = self.ceilingclip[xi] as i32 + 1; }
                if top <= bottom {
                    let pl = &mut self.visplanes[fp.unwrap()];
                    pl.top[xi + 1] = top as u8;
                    pl.bottom[xi + 1] = bottom as u8;
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0usize;
            let mut iscale = 0;
            if segtextured {
                let angle = fine(rw_centerangle.wrapping_add(self.xtoviewangle[xi]));
                texturecolumn = rw_offset.wrapping_sub(fmul(finetangent(angle as i32), rw_distance)) >> FRACBITS;
                let index = ((rw_scale as u32) >> 12).min(47) as usize;
                cmap = match fixed { Some(f) => f, None => walllights[index] as usize * 256 };
                iscale = (0xffff_ffffu32 / rw_scale as u32) as i32;
            }
            if midtexture != 0 {
                let src = self.data.column(midtexture, texturecolumn);
                self.draw_column(scr, x, yl, yh, iscale, rw_midtexturemid, src, cmap);
                self.ceilingclip[xi] = self.viewheight as i16;
                self.floorclip[xi] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> 12;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= self.floorclip[xi] as i32 { mid = self.floorclip[xi] as i32 - 1; }
                    if mid >= yl {
                        let src = self.data.column(toptexture, texturecolumn);
                        self.draw_column(scr, x, yl, mid, iscale, rw_toptexturemid, src, cmap);
                        self.ceilingclip[xi] = mid as i16;
                    } else {
                        self.ceilingclip[xi] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xi] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = (pixlow.wrapping_add(4095)) >> 12;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    if mid <= self.ceilingclip[xi] as i32 { mid = self.ceilingclip[xi] as i32 + 1; }
                    if mid <= yh {
                        let src = self.data.column(bottomtexture, texturecolumn);
                        self.draw_column(scr, x, mid, yh, iscale, rw_bottomtexturemid, src, cmap);
                        self.floorclip[xi] = mid as i16;
                    } else {
                        self.floorclip[xi] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xi] = (yh + 1) as i16;
                }
                if maskedtexture {
                    self.openings[(maskedcol + x as isize) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }

        // save sprite clipping info
        let n = (rw_stopx - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || maskedtexture) && ds.sprtopclip == Clip::None {
            self.ensure_openings(n);
            let lo = self.lastopening;
            self.openings[lo..lo + n].copy_from_slice(&self.ceilingclip[start as usize..rw_stopx as usize]);
            ds.sprtopclip = Clip::Open(lo as isize - start as isize);
            self.lastopening += n;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture) && ds.sprbottomclip == Clip::None {
            self.ensure_openings(n);
            let lo = self.lastopening;
            self.openings[lo..lo + n].copy_from_slice(&self.floorclip[start as usize..rw_stopx as usize]);
            ds.sprbottomclip = Clip::Open(lo as isize - start as isize);
            self.lastopening += n;
        }
        if maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
    }

    // ---------------------------------------------------------------- surfaces

    fn new_plane(&mut self, height: i32, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.numvisplanes == MAXVISPLANES { crate::fatal("R_FindPlane: no more visplanes"); }
        let w = self.viewwidth as usize + 2;
        if self.visplanes.len() <= self.numvisplanes {
            self.visplanes.push(Visplane { height: 0, picnum: 0, lightlevel: 0, minx: 0, maxx: 0, top: vec![0xff; w], bottom: vec![0; w] });
        }
        let pl = &mut self.visplanes[self.numvisplanes];
        pl.height = height;
        pl.picnum = picnum;
        pl.lightlevel = lightlevel;
        pl.minx = minx;
        pl.maxx = maxx;
        pl.top.iter_mut().for_each(|v| *v = 0xff);
        self.numvisplanes += 1;
        self.numvisplanes - 1
    }

    fn find_plane(&mut self, g: &Game, mut height: i32, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == g.level.sky_flat { height = 0; lightlevel = 0; }
        for i in 0..self.numvisplanes {
            let p = &self.visplanes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel { return i; }
        }
        self.new_plane(height, picnum, lightlevel, 320, -1)
    }

    fn check_plane(&mut self, pi: usize, start: i32, stop: i32) -> usize {
        let pl = &self.visplanes[pi];
        let (intrl, unionl) = if start < pl.minx { (pl.minx, start) } else { (start, pl.minx) };
        let (intrh, unionh) = if stop > pl.maxx { (pl.maxx, stop) } else { (stop, pl.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if pl.top[(x + 1) as usize] != 0xff { break; }
            x += 1;
        }
        if x > intrh {
            let pl = &mut self.visplanes[pi];
            pl.minx = unionl;
            pl.maxx = unionh;
            return pi;
        }
        let (h, p, l) = (pl.height, pl.picnum, pl.lightlevel);
        self.new_plane(h, p, l, start, stop)
    }

    pub(crate) fn draw_planes(&mut self, g: &Game, scr: &mut [u8]) {
        let sky = g.level.sky_flat;
        let mut spanstart = std::mem::take(&mut self.spanstart);
        for i in 0..self.numvisplanes {
            let (minx, maxx, picnum, height, lightlevel) = {
                let p = &self.visplanes[i];
                (p.minx, p.maxx, p.picnum, p.height, p.lightlevel)
            };
            if minx > maxx { continue; }
            if picnum == sky {
                let iscale = self.pspriteiscale >> self.detailshift;
                let skytex = g.skytexture.max(0) as usize;
                for x in minx..=maxx {
                    let yl = self.visplanes[i].top[(x + 1) as usize] as i32;
                    let yh = self.visplanes[i].bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let src = self.data.column(skytex, angle as i32);
                        self.draw_column(scr, x, yl, yh, iscale, 100 * FRACUNIT, src, 0);
                    }
                }
                continue;
            }
            let tr = g.flattranslation.get(picnum as usize).copied().unwrap_or(picnum);
            let fi = tr as i64;
            let tmp;
            let flat: &[u8] = if fi >= 0 && (fi as usize) < self.data.flats.len() { &self.data.flats[fi as usize] } else {
                let lump = self.data.firstflat as i64 + fi;
                let mut v = if lump >= 0 && (lump as usize) < g.wad.lumps.len() { g.wad.data(lump as usize).to_vec() } else { vec![] };
                v.resize(4096, 0);
                tmp = v;
                &tmp
            };
            let planeheight = height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
            {
                let pl = &mut self.visplanes[i];
                pl.top[(maxx + 2) as usize] = 0xff;
                pl.top[minx as usize] = 0xff;
            }
            let p = &self.visplanes[i];
            for x in minx..=maxx + 1 {
                let xi = x as usize;
                let (t1, t2) = (p.top[xi] as i32, p.top[xi + 1] as i32);
                let b1 = if t1 == 0xff { 0 } else { p.bottom[xi] as i32 };
                let b2 = if t2 == 0xff { 0 } else { p.bottom[xi + 1] as i32 };
                self.make_spans(scr, &mut spanstart, x, t1, b1, t2, b2, planeheight, light, flat);
            }
        }
        self.spanstart = spanstart;
    }

    #[allow(clippy::too_many_arguments)]
    fn make_spans(&self, scr: &mut [u8], spanstart: &mut [i32], x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, ph: i32, light: usize, flat: &[u8]) {
        while t1 < t2 && t1 <= b1 {
            self.map_plane(scr, t1, spanstart[t1 as usize], x - 1, ph, light, flat);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            self.map_plane(scr, b1, spanstart[b1 as usize], x - 1, ph, light, flat);
            b1 -= 1;
        }
        while t2 < t1 && t2 <= b2 {
            spanstart[t2 as usize] = x;
            t2 += 1;
        }
        while b2 > b1 && b2 >= t2 {
            spanstart[b2 as usize] = x;
            b2 -= 1;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn map_plane(&self, scr: &mut [u8], y: i32, x1: i32, x2: i32, planeheight: i32, light: usize, flat: &[u8]) {
        let distance = fmul(planeheight, self.yslope[y as usize]);
        let basexscale = fdiv(finecosine(fine(self.viewangle.wrapping_sub(ANG90))), self.centerxfrac);
        let baseyscale = fdiv(finesine(fine(self.viewangle.wrapping_sub(ANG90))), self.centerxfrac).wrapping_neg();
        let xstep = fmul(distance, basexscale);
        let ystep = fmul(distance, baseyscale);
        let length = fmul(distance, self.distscale[x1 as usize]);
        let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fmul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fmul(finesine(angle), length));
        let cmap = match self.fixedcolormap {
            Some(f) => f,
            None => self.zlight[light][((distance as u32) >> 20).min(127) as usize] as usize * 256,
        };
        let cm = &self.data.colormaps[cmap..cmap + 256];
        let mut pos = (((xfrac as u32) << 10) & 0xffff_0000) | (((yfrac as u32) >> 6) & 0xffff);
        let step = (((xstep as u32) << 10) & 0xffff_0000) | (((ystep as u32) >> 6) & 0xffff);
        if x2 < x1 { return; }
        if y < 0 || y >= self.viewheight || x1 < 0 || x2 >= self.viewwidth {
            crate::fatal(&format!("R_DrawSpan: {} to {} at {}", x1, x2, y));
        }
        let row = (self.viewwindowy + y) as usize * 320 + self.viewwindowx as usize;
        for x in x1..=x2 {
            let spot = ((pos >> 26) | ((pos >> 4) & 0x0fc0)) as usize;
            let c = cm[flat[spot] as usize];
            if self.detailshift == 0 {
                scr[row + x as usize] = c;
            } else {
                let p = row + 2 * x as usize;
                scr[p] = c;
                scr[p + 1] = c;
            }
            pos = pos.wrapping_add(step);
        }
    }
}

