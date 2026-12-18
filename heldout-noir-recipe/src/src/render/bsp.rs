// Visiting the level near to far and drawing walls (chapter 09 §5).
use super::draw::*;
use super::*;
use crate::defs::*;
use crate::maputl::point_on_node_side;
use crate::tables::TANTOANGLE;

/// corners of a box as seen from the eye (§5.1): indices into the box (top, bottom, left, right)
const CHECKCOORD: [[usize; 4]; 11] = [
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
];

impl RenderState {
    /// angle from the eye to a point
    #[inline]
    fn point_to_angle(&self, x: i32, y: i32) -> u32 {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    /// distance for drawing walls (chapter 02 §7)
    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        if dx == 0 {
            return 0;
        }
        let idx = (fixed_div(dy, dx) >> 5) as usize;
        let angle = TANTOANGLE[idx.min(2048)].wrapping_add(ANG90) >> ANGLETOFINESHIFT;
        fixed_div(dx, finesine(angle as usize))
    }

    pub(super) fn render_bsp_node(&mut self, g: &Game, bspnum: u16, screen: &mut [u8]) {
        if bspnum & NF_SUBSECTOR != 0 {
            self.subsector(g, (bspnum & !NF_SUBSECTOR) as usize, screen);
            return;
        }
        let node = &g.level.nodes[bspnum as usize];
        let side = point_on_node_side(self.viewx, self.viewy, node);
        self.render_bsp_node(g, node.children[side], screen);
        if self.check_bbox(&node.bbox[side ^ 1]) {
            self.render_bsp_node(g, node.children[side ^ 1], screen);
        }
    }

    /// Is a box possibly visible? (§5.1)
    fn check_bbox(&self, bspcoord: &[i32; 4]) -> bool {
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
        let c = CHECKCOORD[boxpos];
        let (x1, y1, x2, y2) = (bspcoord[c[0]], bspcoord[c[1]], bspcoord[c[2]], bspcoord[c[3]]);
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let clip2 = self.clipangle.wrapping_mul(2);
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return false;
            }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return false;
            }
            angle2 = self.clipangle.wrapping_neg();
        }
        let sx1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let mut sx2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut start = 0;
        while self.solidsegs[start].1 < sx2 {
            start += 1;
        }
        !(sx1 >= self.solidsegs[start].0 && sx2 <= self.solidsegs[start].1)
    }

    pub(super) fn subsector(&mut self, g: &Game, num: usize, screen: &mut [u8]) {
        if num >= g.level.subsectors.len() {
            crate::fatal(&format!("R_Subsector: ss {} with numss = {}", num, g.level.subsectors.len()));
        }
        let ss = &g.level.subsectors[num];
        self.frontsector = ss.sector;
        let sec = &g.level.sectors[ss.sector];
        self.floorplane = if sec.floorheight < self.viewz {
            Some(self.find_plane(g, sec.floorheight, sec.floorpic, sec.lightlevel))
        } else {
            None
        };
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == g.skyflatnum {
            Some(self.find_plane(g, sec.ceilingheight, sec.ceilingpic, sec.lightlevel))
        } else {
            None
        };
        self.add_sprites(g, ss.sector);
        for i in 0..ss.numlines {
            self.add_line(g, ss.firstline + i, screen);
        }
        if self.newend > MAXSEGS {
            crate::fatal(&format!("R_Subsector: solidsegs overflow ({})", self.newend));
        }
    }

    /// The columns of a wall piece (§5.1) and its kind.
    fn add_line(&mut self, g: &Game, segi: usize, screen: &mut [u8]) {
        self.curline = segi;
        let seg = &g.level.segs[segi];
        let v1 = g.level.vertexes[seg.v1];
        let v2 = g.level.vertexes[seg.v2];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clip2 = self.clipangle.wrapping_mul(2);
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return;
            }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return;
            }
            angle2 = self.clipangle.wrapping_neg();
        }
        let x1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let x2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if x1 == x2 {
            return;
        }
        let front = &g.level.sectors[self.frontsector];
        let back = match seg.backsector {
            None => {
                self.clip_solid_wall_segment(g, x1, x2 - 1, screen);
                return;
            }
            Some(b) => &g.level.sectors[b],
        };
        if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
            self.clip_solid_wall_segment(g, x1, x2 - 1, screen);
            return;
        }
        if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
            self.clip_pass_wall_segment(g, x1, x2 - 1, screen);
            return;
        }
        if back.ceilingpic == front.ceilingpic
            && back.floorpic == front.floorpic
            && back.lightlevel == front.lightlevel
            && g.level.sides[seg.sidedef].midtexture == 0
        {
            return;
        }
        self.clip_pass_wall_segment(g, x1, x2 - 1, screen);
    }

    #[inline]
    fn ss_ensure(&mut self, idx: usize) {
        if self.solidsegs.len() <= idx {
            self.solidsegs.resize(idx + 1, (0, 0));
        }
    }

    /// A solid or shut piece: draws its stretches and closes its columns (§5.1, closed areas of §15).
    fn clip_solid_wall_segment(&mut self, g: &Game, first: i32, last: i32, screen: &mut [u8]) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                // entirely visible: insert a new closed area
                self.store_wall_range(g, first, last, screen);
                let mut next = self.newend;
                self.newend += 1;
                self.ss_ensure(self.newend + 1);
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = (first, last);
                return;
            }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, first, f - 1, screen);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut crunched = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let (a, b) = (self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            self.store_wall_range(g, a, b, screen);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunched = true;
                break;
            }
        }
        if !crunched {
            let a = self.solidsegs[next].1 + 1;
            self.store_wall_range(g, a, last, screen);
            self.solidsegs[start].1 = last;
        }
        // crunch: remove the areas that were merged, as the original does (one entry too many stays)
        if next == start {
            return;
        }
        self.ss_ensure(self.newend + 2);
        loop {
            let cont = next != self.newend;
            next += 1;
            if !cont {
                break;
            }
            start += 1;
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    /// An open or plain piece: draws its stretches, closes nothing.
    fn clip_pass_wall_segment(&mut self, g: &Game, first: i32, last: i32, screen: &mut [u8]) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, first, last, screen);
                return;
            }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, first, f - 1, screen);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let (a, b) = (self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            self.store_wall_range(g, a, b, screen);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, a, last, screen);
    }

    /// true scale in a column (§5.2)
    fn scale_from_global_angle(&self, visangle: u32, normalangle: u32, distance: i32) -> i32 {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fixed_mul(self.projection, sineb) << self.detailshift;
        let den = fixed_mul(distance, sinea);
        if den > num >> 16 {
            let scale = fixed_div(num, den);
            if scale > 64 * FRACUNIT {
                64 * FRACUNIT
            } else if scale < 256 {
                256
            } else {
                scale
            }
        } else {
            64 * FRACUNIT
        }
    }

    /// One stretch of a wall piece, columns start..=stop (§5.2 to §5.5, §9.1).
    fn store_wall_range(&mut self, g: &Game, start: i32, stop: i32, screen: &mut [u8]) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let seg = &g.level.segs[self.curline];
        let side = &g.level.sides[seg.sidedef];
        let line = &g.level.lines[seg.linedef];
        self.mapped.push(seg.linedef);
        let v1 = g.level.vertexes[seg.v1];
        let v2 = g.level.vertexes[seg.v2];

        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(self.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sineval = finesine(fine(distangle));
        let rw_distance = fixed_mul(hyp, sineval);

        let rw_stopx = stop + 1;
        let scale1 = self.scale_from_global_angle(
            self.viewangle.wrapping_add(self.xtoviewangle[start as usize]),
            rw_normalangle,
            rw_distance,
        );
        let (scale2, rw_scalestep) = if stop > start {
            let s2 = self.scale_from_global_angle(
                self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]),
                rw_normalangle,
                rw_distance,
            );
            (s2, s2.wrapping_sub(scale1) / (stop - start))
        } else {
            (scale1, 0)
        };
        let mut ds = DrawSeg {
            curline: self.curline,
            x1: start,
            x2: stop,
            scale1,
            scale2,
            scalestep: rw_scalestep,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: Clip::None,
            sprbottomclip: Clip::None,
            maskedtexturecol: None,
        };

        let front = &g.level.sectors[self.frontsector];
        let viewz = self.viewz;
        let mut worldtop = front.ceilingheight.wrapping_sub(viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(viewz);
        let mut midtexture = 0i32;
        let mut toptexture = 0i32;
        let mut bottomtexture = 0i32;
        let mut maskedtexture = false;
        let mut rw_midtexturemid = 0;
        let mut rw_toptexturemid = 0;
        let mut rw_bottomtexturemid = 0;
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let markfloor;
        let markceiling;
        let texh = |t: i32| -> i32 { self.data.height.get(t as usize).copied().unwrap_or(0) };
        let trans = |t: i32| -> i32 { g.texturetranslation.get(t as usize).copied().unwrap_or(t) };
        let mut masked_base: isize = 0;

        let backsec = seg.backsector;
        match backsec {
            None => {
                midtexture = trans(side.midtexture);
                markfloor = true;
                markceiling = true;
                rw_midtexturemid = if line.flags & ML_DONTPEGBOTTOM != 0 {
                    front.floorheight.wrapping_add(texh(side.midtexture)).wrapping_sub(viewz)
                } else {
                    worldtop
                };
                rw_midtexturemid = rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTTOM | SIL_TOP;
                ds.sprtopclip = Clip::Height;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(b) => {
                let back = &g.level.sectors[b];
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
                    ds.sprtopclip = Clip::Height;
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(viewz);
                worldlow = back.floorheight.wrapping_sub(viewz);
                // between two skies (§5.3)
                if front.ceilingpic == g.skyflatnum && back.ceilingpic == g.skyflatnum {
                    worldtop = worldhigh;
                }
                let mut mf = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                let mut mc = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    mf = true;
                    mc = true;
                }
                markfloor = mf;
                markceiling = mc;
                if worldhigh < worldtop {
                    toptexture = trans(side.toptexture);
                    rw_toptexturemid = if line.flags & ML_DONTPEGTOP != 0 {
                        worldtop
                    } else {
                        back.ceilingheight.wrapping_add(texh(side.toptexture)).wrapping_sub(viewz)
                    };
                }
                if worldlow > worldbottom {
                    bottomtexture = trans(side.bottomtexture);
                    rw_bottomtexturemid = if line.flags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(side.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    maskedtexture = true;
                    masked_base = self.openings.len() as isize - start as isize;
                    ds.maskedtexturecol = Some(masked_base);
                    let n = self.openings.len() + (rw_stopx - start) as usize;
                    self.openings.resize(n, 0);
                }
            }
        }
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0u32;
        let mut walllights = [0u8; MAXLIGHTSCALE];
        if segtextured {
            let mut offsetangle = rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine(fine(offsetangle));
            rw_offset = fixed_mul(hyp, sineval);
            if rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            match self.fixedcolormap {
                Some(f) => walllights = [f; MAXLIGHTSCALE],
                None => {
                    // VARIANT §2 (light step of the front sector, before the axis correction and the limit)
                    let mut lightnum = light_step(front.lightlevel, self.extralight);
                    if v1.y == v2.y {
                        lightnum -= 1;
                    } else if v1.x == v2.x {
                        lightnum += 1;
                    }
                    walllights = self.scalelight[lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize];
                }
            }
        }
        // the ceiling and floor never end where the eye can't see them
        let markfloor = markfloor && front.floorheight < viewz;
        let markceiling = markceiling && !(front.ceilingheight <= viewz && front.ceilingpic != g.skyflatnum);

        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fixed_mul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, scale1));
        let bottomstep = fixed_mul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, scale1));
        let mut pixhigh = 0;
        let mut pixhighstep = 0;
        let mut pixlow = 0;
        let mut pixlowstep = 0;
        if backsec.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, scale1));
                pixhighstep = fixed_mul(rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, scale1));
                pixlowstep = fixed_mul(rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if markceiling {
            if let Some(p) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(p, start, rw_stopx - 1));
            }
        }
        if markfloor {
            if let Some(p) = self.floorplane {
                self.floorplane = Some(self.check_plane(p, start, rw_stopx - 1));
            }
        }
        let markceiling = markceiling && self.ceilingplane.is_some();
        let markfloor = markfloor && self.floorplane.is_some();

        // R_RenderSegLoop
        let dc = dc!(self);
        let pool = &self.data.pool;
        let viewheight = self.viewheight;
        let mut rw_scale = scale1;
        for rw_x in start..rw_stopx {
            let xi = rw_x as usize;
            let cclip = self.ceilingclip[xi] as i32;
            let fclip = self.floorclip[xi] as i32;
            let mut yl = (topfrac.wrapping_add((1 << 12) - 1)) >> 12;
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
                    let p = &mut self.planes[self.ceilingplane.unwrap()];
                    p.top[xi + 1] = top as u8;
                    p.bottom[xi + 1] = bottom as u8;
                }
            }
            let mut yh = bottomfrac >> 12;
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
                    let p = &mut self.planes[self.floorplane.unwrap()];
                    p.top[xi + 1] = top as u8;
                    p.bottom[xi + 1] = bottom as u8;
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0u8;
            let mut iscale = 0;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(self.xtoviewangle[xi]) >> ANGLETOFINESHIFT) as i64;
                texturecolumn = rw_offset.wrapping_sub(fixed_mul(tangent_ext(angle), rw_distance)) >> FRACBITS;
                let index = ((rw_scale as u32) >> 12).min(MAXLIGHTSCALE as u32 - 1) as usize;
                cmap = walllights[index];
                let s = rw_scale as u32;
                iscale = if s == 0 { -1 } else { (0xffff_ffffu32 / s) as i32 };
            }
            if midtexture != 0 {
                let c = self.data.column(midtexture as usize, texturecolumn);
                draw_column(
                    &dc, &mut self.fuzzpos, screen, rw_x, yl, yh, pool, c.start as isize, ColMode::Normal(cmap),
                    rw_midtexturemid, iscale,
                );
                self.ceilingclip[xi] = viewheight as i16;
                self.floorclip[xi] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> 12;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= fclip {
                        mid = fclip - 1;
                    }
                    if mid >= yl {
                        let c = self.data.column(toptexture as usize, texturecolumn);
                        draw_column(
                            &dc, &mut self.fuzzpos, screen, rw_x, yl, mid, pool, c.start as isize, ColMode::Normal(cmap),
                            rw_toptexturemid, iscale,
                        );
                        self.ceilingclip[xi] = mid as i16;
                    } else {
                        self.ceilingclip[xi] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xi] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = (pixlow.wrapping_add((1 << 12) - 1)) >> 12;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    let cc = self.ceilingclip[xi] as i32;
                    if mid <= cc {
                        mid = cc + 1;
                    }
                    if mid <= yh {
                        let c = self.data.column(bottomtexture as usize, texturecolumn);
                        draw_column(
                            &dc, &mut self.fuzzpos, screen, rw_x, mid, yh, pool, c.start as isize, ColMode::Normal(cmap),
                            rw_bottomtexturemid, iscale,
                        );
                        self.floorclip[xi] = mid as i16;
                    } else {
                        self.floorclip[xi] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xi] = (yh + 1) as i16;
                }
                if maskedtexture {
                    self.openings[(masked_base + rw_x as isize) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }

        // remember the limits for objects and walls with holes (§9.1)
        if (ds.silhouette & SIL_TOP != 0 || maskedtexture) && ds.sprtopclip == Clip::None {
            let base = self.openings.len() as isize - start as isize;
            let (a, b) = (start as usize, rw_stopx as usize);
            self.openings.extend_from_slice(&self.ceilingclip[a..b]);
            ds.sprtopclip = Clip::Open(base);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture) && ds.sprbottomclip == Clip::None {
            let base = self.openings.len() as isize - start as isize;
            let (a, b) = (start as usize, rw_stopx as usize);
            self.openings.extend_from_slice(&self.floorclip[a..b]);
            ds.sprbottomclip = Clip::Open(base);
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
}
