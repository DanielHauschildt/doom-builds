//! BSP walk, clipping of wall pieces and wall drawing (ch09 §5).
use super::*;
use crate::level::*;
use crate::play::world::point_on_node_side;

const CHECKCOORD: [[usize; 4]; 12] = [
    [3, 0, 2, 1],
    [3, 0, 2, 0],
    [3, 1, 2, 0],
    [0, 0, 0, 0],
    [2, 0, 2, 1],
    [0, 0, 0, 0],
    [3, 1, 3, 0],
    [0, 0, 0, 0],
    [2, 0, 3, 1],
    [2, 1, 3, 1],
    [2, 1, 3, 0],
    [0, 0, 0, 0],
];

const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;

/// State of the wall piece being drawn (the rw_* globals of the original).
struct SegCtx {
    curline: usize,
    frontsector: usize,
    backsector: Option<usize>,
    rw_angle1: Angle,
}

impl Renderer {
    #[inline]
    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    /// R_PointToDist.
    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let angle = (crate::data::ARCTANGENT[((fixed_div(dy, dx) >> 5) as u32 as usize).min(2048)].wrapping_add(ANG90)) >> ANGLETOFINESHIFT;
        fixed_div(dx, finesine(angle as usize))
    }

    pub(super) fn render_bsp_node(&mut self, w: &World, screen: &mut [u8], bspnum: usize) {
        if bspnum as u16 & NF_SUBSECTOR != 0 || bspnum >= 0x8000 {
            let n = (bspnum as u16 & !NF_SUBSECTOR) as usize;
            self.subsector(w, screen, n);
            return;
        }
        let node = &w.level.nodes[bspnum];
        let side = point_on_node_side(self.viewx, self.viewy, node);
        self.render_bsp_node(w, screen, node.children[side] as usize);
        let node = &w.level.nodes[bspnum];
        if self.check_bbox(&node.bbox[side ^ 1]) {
            self.render_bsp_node(w, screen, node.children[side ^ 1] as usize);
        }
    }

    /// R_CheckBBox.
    fn check_bbox(&self, bspcoord: &[Fixed; 4]) -> bool {
        let boxx = if self.viewx <= bspcoord[BOXLEFT] {
            0
        } else if self.viewx < bspcoord[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bspcoord[BOXTOP] {
            0
        } else if self.viewy > bspcoord[BOXBOTTOM] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let cc = CHECKCOORD[boxpos];
        let (x1, y1, x2, y2) = (bspcoord[cc[0]], bspcoord[cc[1]], bspcoord[cc[2]], bspcoord[cc[3]]);
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let clipangle = self.clipangle;
        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle1 = clipangle;
        }
        let mut tspan = clipangle.wrapping_sub(angle2);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle2 = clipangle.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let sx1 = self.viewangletox[a1];
        let mut sx2 = self.viewangletox[a2];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut start = 0;
        while self.solidsegs[start].1 < sx2 {
            start += 1;
        }
        if sx1 >= self.solidsegs[start].0 && sx2 <= self.solidsegs[start].1 {
            return false;
        }
        true
    }

    /// R_Subsector.
    pub(super) fn subsector(&mut self, w: &World, screen: &mut [u8], num: usize) {
        let Some(sub) = w.level.subsectors.get(num) else {
            crate::fatal(&format!("R_Subsector: ss {} with numss = {}", num, w.level.subsectors.len()));
        };
        let sub = *sub;
        let fs = sub.sector;
        self.frontsector = fs;
        let sec = &w.level.sectors[fs];
        self.floorplane = if sec.floorheight < self.viewz { Some(self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel)) } else { None };
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == self.skyflatnum {
            Some(self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel))
        } else {
            None
        };
        self.add_sprites(w, fs);
        for i in 0..sub.numlines {
            self.add_line(w, screen, sub.firstline + i);
        }
        if self.newend > MAXSEGS {
            crate::fatal("R_Subsector: solidsegs overflow");
        }
    }

    /// R_AddLine.
    fn add_line(&mut self, w: &World, screen: &mut [u8], segnum: usize) {
        let seg = &w.level.segs[segnum];
        let mut angle1 = self.point_to_angle(seg.v1.x, seg.v1.y);
        let mut angle2 = self.point_to_angle(seg.v2.x, seg.v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        let rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clipangle = self.clipangle;
        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle1 = clipangle;
        }
        let mut tspan = clipangle.wrapping_sub(angle2);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle2 = clipangle.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let x1 = self.viewangletox[a1];
        let x2 = self.viewangletox[a2];
        if x1 == x2 {
            return;
        }
        let ctx = SegCtx { curline: segnum, frontsector: self.frontsector, backsector: seg.backsector, rw_angle1 };
        let front = &w.level.sectors[self.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = &w.level.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else if back.ceilingpic == front.ceilingpic
                    && back.floorpic == front.floorpic
                    && back.lightlevel == front.lightlevel
                    && w.level.sides[seg.sidedef].midtexture == 0
                {
                    return;
                } else {
                    false
                }
            }
        };
        if solid {
            self.clip_solid_wall_segment(w, screen, &ctx, x1, x2 - 1);
        } else {
            self.clip_pass_wall_segment(w, screen, &ctx, x1, x2 - 1);
        }
    }

    /// R_ClipSolidWallSegment.
    fn clip_solid_wall_segment(&mut self, w: &World, screen: &mut [u8], ctx: &SegCtx, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                // entirely visible: insert a new clip post
                self.store_wall_range(w, screen, ctx, first, last);
                if self.newend + 2 >= self.solidsegs.len() {
                    crate::fatal("R_ClipSolidWallSegment: solidsegs overflow");
                }
                let mut next = self.newend;
                self.newend += 1;
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = (first, last);
                return;
            }
            let sf = self.solidsegs[start].0;
            self.store_wall_range(w, screen, ctx, first, sf - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let (a, b) = (self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            self.store_wall_range(w, screen, ctx, a, b);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].1 + 1;
            self.store_wall_range(w, screen, ctx, a, last);
            self.solidsegs[start].1 = last;
        }
        // crunch
        if next == start {
            return;
        }
        // the original copies one entry more than needed (ch09 §15)
        let mut s = start;
        loop {
            let old = next;
            next += 1;
            if old == self.newend {
                break;
            }
            s += 1;
            self.solidsegs[s] = self.solidsegs[next];
        }
        self.newend = s + 1;
    }

    /// R_ClipPassWallSegment.
    fn clip_pass_wall_segment(&mut self, w: &World, screen: &mut [u8], ctx: &SegCtx, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(w, screen, ctx, first, last);
                return;
            }
            let sf = self.solidsegs[start].0;
            self.store_wall_range(w, screen, ctx, first, sf - 1);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let (a, b) = (self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            self.store_wall_range(w, screen, ctx, a, b);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(w, screen, ctx, a, last);
    }

    /// R_ScaleFromGlobalAngle.
    fn scale_from_global_angle(&self, visangle: Angle, normalangle: Angle, distance: Fixed) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fixed_mul(self.g.centerxfrac, sineb) << self.g.detailshift;
        let den = fixed_mul(distance, sinea);
        if den > num >> 16 {
            let scale = fixed_div(num, den);
            scale.clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    #[inline]
    fn wall_cmap(&self, lightrow: usize, scale: Fixed) -> usize {
        match self.fixedcolormap {
            Some(c) => c,
            None => self.scalelight[lightrow][((scale as u32) >> LIGHTSCALESHIFT).min(MAXLIGHTSCALE as u32 - 1) as usize],
        }
    }

    /// R_StoreWallRange + R_RenderSegLoop.
    fn store_wall_range(&mut self, w: &World, screen: &mut [u8], ctx: &SegCtx, start: i32, stop: i32) {
        if self.ds_count == MAXDRAWSEGS {
            return;
        }
        if start >= self.g.viewwidth || start > stop {
            crate::fatal(&format!("Bad R_RenderWallRange: {} to {}", start, stop));
        }
        let seg = &w.level.segs[ctx.curline];
        let sidedef = &w.level.sides[seg.sidedef];
        let linedef = &w.level.lines[seg.linedef];
        if self.seen_mark[seg.linedef] != self.framecount {
            self.seen_mark[seg.linedef] = self.framecount;
            self.seen_lines.push(seg.linedef);
        }
        let front = &w.level.sectors[ctx.frontsector];
        let back = ctx.backsector.map(|b| &w.level.sectors[b]);
        let viewz = self.viewz;

        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(ctx.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(seg.v1.x, seg.v1.y);
        let sineval = finesine(fine(distangle));
        let rw_distance = fixed_mul(hyp, sineval);

        let mut ds = DrawSeg::default();
        ds.x1 = start;
        ds.x2 = stop;
        ds.curline = ctx.curline;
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

        let mut worldtop = front.ceilingheight.wrapping_sub(viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(viewz);
        let mut midtexture = 0;
        let mut toptexture = 0;
        let mut bottomtexture = 0;
        let mut maskedtexture = false;
        let mut rw_midtexturemid = 0;
        let mut rw_toptexturemid = 0;
        let mut rw_bottomtexturemid = 0;
        let mut markfloor;
        let mut markceiling;
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let mut maskedcol_base: i32 = 0;

        match back {
            None => {
                midtexture = tex_trans(w, sidedef.midtexture);
                markfloor = true;
                markceiling = true;
                if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(self.texheight(sidedef.midtexture));
                    rw_midtexturemid = vtop.wrapping_sub(viewz);
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid = rw_midtexturemid.wrapping_add(sidedef.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::ScreenHeight;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(back) => {
                ds.sprtopclip = Clip::None;
                ds.sprbottomclip = Clip::None;
                ds.silhouette = 0;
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
                // no wall between two skies
                if front.ceilingpic == self.skyflatnum && back.ceilingpic == self.skyflatnum {
                    worldtop = worldhigh;
                }
                markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    markceiling = true;
                    markfloor = true;
                }
                if worldhigh < worldtop {
                    toptexture = tex_trans(w, sidedef.toptexture);
                    if linedef.flags & ML_DONTPEGTOP != 0 {
                        rw_toptexturemid = worldtop;
                    } else {
                        let vtop = back.ceilingheight.wrapping_add(self.texheight(sidedef.toptexture));
                        rw_toptexturemid = vtop.wrapping_sub(viewz);
                    }
                }
                if worldlow > worldbottom {
                    bottomtexture = tex_trans(w, sidedef.bottomtexture);
                    if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                        rw_bottomtexturemid = worldtop;
                    } else {
                        rw_bottomtexturemid = worldlow;
                    }
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(sidedef.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(sidedef.rowoffset);
                if sidedef.midtexture != 0 {
                    maskedtexture = true;
                    maskedcol_base = self.lastopening as i32 - start;
                    ds.maskedtexturecol = Some(maskedcol_base);
                    self.lastopening += (rw_stopx - start) as usize;
                }
            }
        }

        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0;
        let mut lightrow = 0usize;
        if segtextured {
            let mut offsetangle = rw_normalangle.wrapping_sub(ctx.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine(fine(offsetangle));
            rw_offset = fixed_mul(hyp, sineval);
            if rw_normalangle.wrapping_sub(ctx.rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(sidedef.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            let mut lightnum = (front.lightlevel >> LIGHTSEGSHIFT) + self.extralight;
            if seg.v1.y == seg.v2.y {
                lightnum -= 1;
            } else if seg.v1.x == seg.v2.x {
                lightnum += 1;
            }
            lightrow = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
        }

        if front.floorheight >= viewz {
            markfloor = false;
        }
        if front.ceilingheight <= viewz && front.ceilingpic != self.skyflatnum {
            markceiling = false;
        }

        worldtop >>= 4;
        worldbottom >>= 4;
        let centeryfrac4 = self.g.centeryfrac >> 4;
        let topstep = fixed_mul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = centeryfrac4.wrapping_sub(fixed_mul(worldtop, rw_scale));
        let bottomstep = fixed_mul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = centeryfrac4.wrapping_sub(fixed_mul(worldbottom, rw_scale));
        let mut pixhigh = 0;
        let mut pixhighstep = 0;
        let mut pixlow = 0;
        let mut pixlowstep = 0;
        if back.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = centeryfrac4.wrapping_sub(fixed_mul(worldhigh, rw_scale));
                pixhighstep = fixed_mul(rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = centeryfrac4.wrapping_sub(fixed_mul(worldlow, rw_scale));
                pixlowstep = fixed_mul(rw_scalestep, worldlow).wrapping_neg();
            }
        }

        if markceiling {
            if let Some(cp) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(cp, start, rw_stopx - 1));
            }
        }
        if markfloor {
            if let Some(fp) = self.floorplane {
                self.floorplane = Some(self.check_plane(fp, start, rw_stopx - 1));
            }
        }

        // ---- R_RenderSegLoop
        let viewheight = self.g.viewheight;
        let mid_tex_cols = midtexture;
        for rw_x in start..rw_stopx {
            let xi = rw_x as usize;
            let cclip = self.ceilingclip[xi] as i32;
            let fclip = self.floorclip[xi] as i32;
            let mut yl = (topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < cclip + 1 {
                yl = cclip + 1;
            }
            if markceiling {
                let top = cclip + 1;
                let mut bottom = yl - 1;
                if bottom >= fclip {
                    bottom = fclip - 1;
                }
                if top <= bottom {
                    if let Some(cp) = self.ceilingplane {
                        let pl = &mut self.visplanes[cp];
                        pl.top[xi + 1] = top as u8;
                        pl.bottom[xi + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = bottomfrac >> HEIGHTBITS;
            if yh >= fclip {
                yh = fclip - 1;
            }
            if markfloor {
                let mut top = yh + 1;
                let bottom = fclip - 1;
                if top <= cclip {
                    top = cclip + 1;
                }
                if top <= bottom {
                    if let Some(fp) = self.floorplane {
                        let pl = &mut self.visplanes[fp];
                        pl.top[xi + 1] = top as u8;
                        pl.bottom[xi + 1] = bottom as u8;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut cmapn = 0;
            let mut iscale = 0;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(self.xtoviewangle[xi]) >> ANGLETOFINESHIFT) as i32;
                texturecolumn = rw_offset.wrapping_sub(fixed_mul(finetangent(angle), rw_distance)) >> FRACBITS;
                cmapn = self.wall_cmap(lightrow, rw_scale);
                iscale = (0xffff_ffffu32 / (rw_scale as u32).max(1)) as i32;
            }
            if mid_tex_cols != 0 {
                let c = self.gfx.tex_column(midtexture, texturecolumn);
                self.g.draw_column(screen, &self.gfx.pool, c.ofs as usize, self.cmap(cmapn), rw_x, yl, yh, iscale, rw_midtexturemid);
                self.ceilingclip[xi] = viewheight as i16;
                self.floorclip[xi] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> HEIGHTBITS;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    let fclip = self.floorclip[xi] as i32;
                    if mid >= fclip {
                        mid = fclip - 1;
                    }
                    if mid >= yl {
                        let c = self.gfx.tex_column(toptexture, texturecolumn);
                        self.g.draw_column(screen, &self.gfx.pool, c.ofs as usize, self.cmap(cmapn), rw_x, yl, mid, iscale, rw_toptexturemid);
                        self.ceilingclip[xi] = mid as i16;
                    } else {
                        self.ceilingclip[xi] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xi] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = (pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    let cclip = self.ceilingclip[xi] as i32;
                    if mid <= cclip {
                        mid = cclip + 1;
                    }
                    if mid <= yh {
                        let c = self.gfx.tex_column(bottomtexture, texturecolumn);
                        self.g.draw_column(screen, &self.gfx.pool, c.ofs as usize, self.cmap(cmapn), rw_x, mid, yh, iscale, rw_bottomtexturemid);
                        self.floorclip[xi] = mid as i16;
                    } else {
                        self.floorclip[xi] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xi] = (yh + 1) as i16;
                }
                if maskedtexture {
                    self.openings[(maskedcol_base + rw_x) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }

        // save sprite clipping info
        let n = (rw_stopx - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || maskedtexture) && ds.sprtopclip == Clip::None {
            let lo = self.lastopening;
            self.openings[lo..lo + n].copy_from_slice(&self.ceilingclip[start as usize..start as usize + n]);
            ds.sprtopclip = Clip::Open(lo as i32 - start);
            self.lastopening += n;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture) && ds.sprbottomclip == Clip::None {
            let lo = self.lastopening;
            self.openings[lo..lo + n].copy_from_slice(&self.floorclip[start as usize..start as usize + n]);
            ds.sprbottomclip = Clip::Open(lo as i32 - start);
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
        if self.lastopening + 3 * SCREENWIDTH > self.openings.len() {
            crate::fatal("R_StoreWallRange: opening overflow");
        }
        self.drawsegs[self.ds_count] = ds;
        self.ds_count += 1;
    }

    /// Height of a texture as named by the map (fixed point).
    #[inline]
    pub(super) fn texheight(&self, t: i32) -> Fixed {
        self.gfx.textureheight.get(t as usize).copied().unwrap_or(0)
    }
}
