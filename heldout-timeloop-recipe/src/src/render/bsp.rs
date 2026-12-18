//! Walking the tree of splits and drawing walls (§5).
use super::draw::*;
use super::*;
use crate::game::maputl::point_on_node_side;
use crate::game::{Node, NF_SUBSECTOR, ML_DONTPEGBOTTOM, ML_DONTPEGTOP};

/// Corners of a box seen from the eye (§5.1): indices into the box (top, bottom, left, right).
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

impl Renderer {
    #[inline]
    pub(crate) fn point_to_angle(&self, x: i32, y: i32) -> u32 {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    /// Distance for drawing walls (chapter 02 §7).
    pub(crate) fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        if dx == 0 && dy == 0 {
            return 0;
        }
        let idx = ((fixed_div(dy, dx) >> 5) as u32 as usize).min(2048);
        let angle = crate::tables::TANTOANGLE[idx].wrapping_add(ANG90) >> ANGLETOFINESHIFT;
        fixed_div(dx, crate::tables::FINESINE[angle as usize])
    }

    pub(crate) fn render_bsp_node(&mut self, game: &Game, fb: &mut [u8], node: Option<usize>) {
        let Some(n) = node else {
            self.subsector(game, fb, 0);
            return;
        };
        let nd = &game.lev.nodes[n];
        let side = point_on_node_side(self.viewx, self.viewy, nd) as usize;
        let children = nd.children;
        let bbox_other = nd.bbox[side ^ 1];
        self.visit_child(game, fb, children[side]);
        if self.check_bbox(&bbox_other) {
            self.visit_child(game, fb, children[side ^ 1]);
        }
    }

    fn visit_child(&mut self, game: &Game, fb: &mut [u8], child: u16) {
        if child & NF_SUBSECTOR != 0 {
            self.subsector(game, fb, (child & !NF_SUBSECTOR) as usize);
        } else {
            self.render_bsp_node(game, fb, Some(child as usize));
        }
    }

    fn check_bbox(&self, bspcoord: &[i32; 4]) -> bool {
        let boxx = if self.viewx <= bspcoord[2] {
            0
        } else if self.viewx < bspcoord[3] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bspcoord[0] {
            0
        } else if self.viewy > bspcoord[1] {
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
        let clipangle = self.vs.clipangle;
        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle1 = clipangle;
        }
        tspan = clipangle.wrapping_sub(angle2);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle2 = clipangle.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let sx1 = self.vs.viewangletox[a1];
        let mut sx2 = self.vs.viewangletox[a2];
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

    fn subsector(&mut self, game: &Game, fb: &mut [u8], num: usize) {
        if num >= game.lev.subsectors.len() {
            crate::fatal(&format!("R_Subsector: ss {} with numss = {}", num, game.lev.subsectors.len()));
        }
        let sub = game.lev.subsectors[num];
        self.frontsector = sub.sector;
        let fs = &game.lev.sectors[sub.sector];
        self.floorplane = if fs.floorheight < self.viewz {
            Some(self.find_plane(fs.floorheight, fs.floorpic as i32, fs.lightlevel as i32, game))
        } else {
            None
        };
        self.ceilingplane = if fs.ceilingheight > self.viewz || fs.ceilingpic as i32 == game.skyflatnum {
            Some(self.find_plane(fs.ceilingheight, fs.ceilingpic as i32, fs.lightlevel as i32, game))
        } else {
            None
        };
        self.add_sprites(game, sub.sector);
        for i in 0..sub.numlines {
            self.add_line(game, fb, sub.firstline + i);
        }
        if self.newend > MAXSEGS {
            crate::fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, game: &Game, fb: &mut [u8], segi: usize) {
        let seg = &game.lev.segs[segi];
        let angle1 = self.point_to_angle(seg.v1x, seg.v1y);
        let angle2 = self.point_to_angle(seg.v2x, seg.v2y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        let rw_angle1 = angle1;
        let mut angle1 = angle1.wrapping_sub(self.viewangle);
        let mut angle2 = angle2.wrapping_sub(self.viewangle);
        let clipangle = self.vs.clipangle;
        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle1 = clipangle;
        }
        tspan = clipangle.wrapping_sub(angle2);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle2 = clipangle.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let x1 = self.vs.viewangletox[a1];
        let x2 = self.vs.viewangletox[a2];
        if x1 == x2 {
            return;
        }
        let fs = &game.lev.sectors[self.frontsector];
        let Some(b) = seg.backsector else {
            self.clip_solid(game, fb, segi, rw_angle1, x1, x2 - 1);
            return;
        };
        let bs = &game.lev.sectors[b];
        if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
            self.clip_solid(game, fb, segi, rw_angle1, x1, x2 - 1);
            return;
        }
        if bs.ceilingheight != fs.ceilingheight || bs.floorheight != fs.floorheight {
            self.clip_pass(game, fb, segi, rw_angle1, x1, x2 - 1);
            return;
        }
        if bs.ceilingpic == fs.ceilingpic
            && bs.floorpic == fs.floorpic
            && bs.lightlevel == fs.lightlevel
            && game.lev.sides[seg.sidedef].midtexture == 0
        {
            return;
        }
        self.clip_pass(game, fb, segi, rw_angle1, x1, x2 - 1);
    }

    #[inline]
    fn ss(&mut self, i: usize) -> &mut (i32, i32) {
        if i >= self.solidsegs.len() {
            self.solidsegs.resize(i + 1, (0, 0));
        }
        &mut self.solidsegs[i]
    }

    /// R_ClipSolidWallSegment, with the original crunch that keeps one entry too many (§15).
    fn clip_solid(&mut self, game: &Game, fb: &mut [u8], segi: usize, a1: u32, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(game, fb, segi, a1, first, last);
                let mut next = self.newend;
                self.newend += 1;
                self.ss(self.newend);
                while next != start {
                    let v = *self.ss(next - 1);
                    *self.ss(next) = v;
                    next -= 1;
                }
                *self.ss(next) = (first, last);
                return;
            }
            let sf = self.solidsegs[start].0;
            self.store_wall_range(game, fb, segi, a1, first, sf - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let (l, f) = (self.solidsegs[next].1, self.solidsegs[next + 1].0);
            self.store_wall_range(game, fb, segi, a1, l + 1, f - 1);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let l = self.solidsegs[next].1;
            self.store_wall_range(game, fb, segi, a1, l + 1, last);
            self.solidsegs[start].1 = last;
        }
        // crunch
        if next == start {
            return;
        }
        loop {
            let cont = next != self.newend;
            next += 1;
            if !cont {
                break;
            }
            start += 1;
            let v = *self.ss(next);
            *self.ss(start) = v;
        }
        self.newend = start + 1;
    }

    fn clip_pass(&mut self, game: &Game, fb: &mut [u8], segi: usize, a1: u32, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(game, fb, segi, a1, first, last);
                return;
            }
            let sf = self.solidsegs[start].0;
            self.store_wall_range(game, fb, segi, a1, first, sf - 1);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let (l, f) = (self.solidsegs[start].1, self.solidsegs[start + 1].0);
            self.store_wall_range(game, fb, segi, a1, l + 1, f - 1);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        let l = self.solidsegs[start].1;
        self.store_wall_range(game, fb, segi, a1, l + 1, last);
    }

    fn scale_from_global_angle(&self, visangle: u32, normalangle: u32, distance: i32) -> i32 {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = sin_a(anglea);
        let sineb = sin_a(angleb);
        let num = fixed_mul(self.vs.projection, sineb).wrapping_shl(self.vs.detailshift as u32);
        let den = fixed_mul(distance, sinea);
        if den > num >> 16 {
            let s = fixed_div(num, den);
            if s > 64 * FRACUNIT {
                64 * FRACUNIT
            } else if s < 256 {
                256
            } else {
                s
            }
        } else {
            64 * FRACUNIT
        }
    }

    /// R_StoreWallRange: one stretch (§5.2 to §5.5, §9.1).
    fn store_wall_range(&mut self, game: &Game, fb: &mut [u8], segi: usize, rw_angle1: u32, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let seg = game.lev.segs[segi];
        let side = game.lev.sides[seg.sidedef];
        let line = &game.lev.lines[seg.linedef];
        self.seen_lines.push(seg.linedef);
        let fs = &game.lev.sectors[self.frontsector];
        let bs = seg.backsector.map(|b| &game.lev.sectors[b]);
        let sky = game.skyflatnum;
        let viewz = self.viewz;
        let tt = |t: i16| -> i32 { *game.texturetranslation.get(t as usize).unwrap_or(&(t as i32)) };
        let theight = |t: i16| -> i32 { self.textures.get(t as usize).map(|x| x.height).unwrap_or(0) };

        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(seg.v1x, seg.v1y);
        let sineval = sin_a(distangle);
        let rw_distance = fixed_mul(hyp, sineval);

        let mut ds = DrawSeg {
            curline: segi,
            x1: start,
            x2: stop,
            scale1: 0,
            scale2: 0,
            scalestep: 0,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: Clip::None,
            sprbottomclip: Clip::None,
            maskedtexturecol: None,
        };
        let rw_stopx = stop + 1;
        let mut rw_scale = self.scale_from_global_angle(
            self.viewangle.wrapping_add(self.vs.xtoviewangle[start as usize]),
            rw_normalangle,
            rw_distance,
        );
        ds.scale1 = rw_scale;
        let mut rw_scalestep = 0;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(
                self.viewangle.wrapping_add(self.vs.xtoviewangle[stop as usize]),
                rw_normalangle,
                rw_distance,
            );
            rw_scalestep = ds.scale2.wrapping_sub(rw_scale) / (stop - start);
            ds.scalestep = rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }

        let mut worldtop = fs.ceilingheight.wrapping_sub(viewz);
        let mut worldbottom = fs.floorheight.wrapping_sub(viewz);
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let mut midtexture = 0;
        let mut toptexture = 0;
        let mut bottomtexture = 0;
        let mut maskedtexture = false;
        let mut rw_midtexturemid = 0;
        let mut rw_toptexturemid = 0;
        let mut rw_bottomtexturemid = 0;
        let mut markfloor;
        let mut markceiling;
        let mut maskedcol: Option<isize> = None;

        match bs {
            None => {
                midtexture = tt(side.midtexture);
                markfloor = true;
                markceiling = true;
                if line.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = fs.floorheight.wrapping_add(theight(side.midtexture));
                    rw_midtexturemid = vtop.wrapping_sub(viewz);
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid = rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_TOP | SIL_BOTTOM;
                ds.sprtopclip = Clip::ScreenHeight;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(bs) => {
                if fs.floorheight > bs.floorheight {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = fs.floorheight;
                } else if bs.floorheight > viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = i32::MAX;
                }
                if fs.ceilingheight < bs.ceilingheight {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = fs.ceilingheight;
                } else if bs.ceilingheight < viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = i32::MIN;
                }
                if bs.ceilingheight <= fs.floorheight {
                    ds.sprbottomclip = Clip::NegOne;
                    ds.bsilheight = i32::MAX;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if bs.floorheight >= fs.ceilingheight {
                    ds.sprtopclip = Clip::ScreenHeight;
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = bs.ceilingheight.wrapping_sub(viewz);
                worldlow = bs.floorheight.wrapping_sub(viewz);
                if fs.ceilingpic as i32 == sky && bs.ceilingpic as i32 == sky {
                    worldtop = worldhigh;
                }
                markfloor = worldlow != worldbottom || bs.floorpic != fs.floorpic || bs.lightlevel != fs.lightlevel;
                markceiling = worldhigh != worldtop || bs.ceilingpic != fs.ceilingpic || bs.lightlevel != fs.lightlevel;
                if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
                    markceiling = true;
                    markfloor = true;
                }
                if worldhigh < worldtop {
                    toptexture = tt(side.toptexture);
                    if line.flags & ML_DONTPEGTOP != 0 {
                        rw_toptexturemid = worldtop;
                    } else {
                        let vtop = bs.ceilingheight.wrapping_add(theight(side.toptexture));
                        rw_toptexturemid = vtop.wrapping_sub(viewz);
                    }
                }
                if worldlow > worldbottom {
                    bottomtexture = tt(side.bottomtexture);
                    if line.flags & ML_DONTPEGBOTTOM != 0 {
                        rw_bottomtexturemid = worldtop;
                    } else {
                        rw_bottomtexturemid = worldlow;
                    }
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(side.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    maskedtexture = true;
                    let base = self.openings.len() as isize - start as isize;
                    self.openings.resize(self.openings.len() + (rw_stopx - start) as usize, 0);
                    maskedcol = Some(base);
                    ds.maskedtexturecol = Some(base);
                }
            }
        }

        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0u32;
        let mut walllights = 0usize;
        if segtextured {
            let mut offsetangle = rw_normalangle.wrapping_sub(rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = sin_a(offsetangle);
            rw_offset = fixed_mul(hyp, sineval);
            if rw_normalangle.wrapping_sub(rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            walllights = self.wall_light(fs.lightlevel, (seg.v1x, seg.v1y), (seg.v2x, seg.v2y));
        }

        if fs.floorheight >= viewz {
            markfloor = false;
        }
        if fs.ceilingheight <= viewz && fs.ceilingpic as i32 != sky {
            markceiling = false;
        }

        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fixed_mul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = (self.vs.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, rw_scale));
        let bottomstep = fixed_mul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = (self.vs.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, rw_scale));
        let mut pixhigh = 0;
        let mut pixhighstep = 0;
        let mut pixlow = 0;
        let mut pixlowstep = 0;
        if bs.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = (self.vs.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, rw_scale));
                pixhighstep = fixed_mul(rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = (self.vs.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, rw_scale));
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

        // R_RenderSegLoop
        let wad = &*game.wad;
        let vs = &self.vs;
        let fixed = self.fixedcolormap;
        for rw_x in start..rw_stopx {
            let xi = rw_x as usize;
            let mut yl = (topfrac.wrapping_add((1 << 12) - 1)) >> 12;
            if yl < self.ceilingclip[xi] as i32 + 1 {
                yl = self.ceilingclip[xi] as i32 + 1;
            }
            if markceiling {
                let top = self.ceilingclip[xi] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[xi] as i32 {
                    bottom = self.floorclip[xi] as i32 - 1;
                }
                if top <= bottom {
                    if let Some(cp) = self.ceilingplane {
                        self.visplanes[cp].top[xi + 1] = top as u8;
                        self.visplanes[cp].bottom[xi + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = bottomfrac >> 12;
            if yh >= self.floorclip[xi] as i32 {
                yh = self.floorclip[xi] as i32 - 1;
            }
            if markfloor {
                let mut top = yh + 1;
                let bottom = self.floorclip[xi] as i32 - 1;
                if top <= self.ceilingclip[xi] as i32 {
                    top = self.ceilingclip[xi] as i32 + 1;
                }
                if top <= bottom {
                    if let Some(fp) = self.floorplane {
                        self.visplanes[fp].top[xi + 1] = top as u8;
                        self.visplanes[fp].bottom[xi + 1] = bottom as u8;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut cm = 0u8;
            let mut iscale = 0i32;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(vs.xtoviewangle[xi]) >> ANGLETOFINESHIFT) as i64;
                texturecolumn = rw_offset.wrapping_sub(fixed_mul(finetangent(angle), rw_distance)) >> 16;
                cm = match fixed {
                    Some(f) => f,
                    None => {
                        let index = ((rw_scale as u32) >> 12).min(MAXLIGHTSCALE as u32 - 1) as usize;
                        vs.scalelight[walllights][index]
                    }
                };
                iscale = (0xffff_ffffu32 / (rw_scale as u32)) as i32;
            }
            let cmap = &self.colormaps[cm as usize * 256..cm as usize * 256 + 256];
            if midtexture != 0 {
                if let Some(t) = self.textures.get(midtexture as usize) {
                    let (src, _) = t.column(wad, texturecolumn);
                    draw_column(fb, vs, rw_x, yl, yh, src, cmap, rw_midtexturemid, iscale, &ColMode::Normal);
                }
                self.ceilingclip[xi] = vs.viewheight as i16;
                self.floorclip[xi] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> 12;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= self.floorclip[xi] as i32 {
                        mid = self.floorclip[xi] as i32 - 1;
                    }
                    if mid >= yl {
                        if let Some(t) = self.textures.get(toptexture as usize) {
                            let (src, _) = t.column(wad, texturecolumn);
                            draw_column(fb, vs, rw_x, yl, mid, src, cmap, rw_toptexturemid, iscale, &ColMode::Normal);
                        }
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
                    if mid <= self.ceilingclip[xi] as i32 {
                        mid = self.ceilingclip[xi] as i32 + 1;
                    }
                    if mid <= yh {
                        if let Some(t) = self.textures.get(bottomtexture as usize) {
                            let (src, _) = t.column(wad, texturecolumn);
                            draw_column(fb, vs, rw_x, mid, yh, src, cmap, rw_bottomtexturemid, iscale, &ColMode::Normal);
                        }
                        self.floorclip[xi] = mid as i16;
                    } else {
                        self.floorclip[xi] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xi] = (yh + 1) as i16;
                }
                if let Some(base) = maskedcol {
                    self.openings[(base + rw_x as isize) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }

        if (ds.silhouette & SIL_TOP != 0 || maskedtexture) && ds.sprtopclip == Clip::None {
            let base = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.ceilingclip[start as usize..rw_stopx as usize]);
            ds.sprtopclip = Clip::Open(base);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture) && ds.sprbottomclip == Clip::None {
            let base = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.floorclip[start as usize..rw_stopx as usize]);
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

/// Which side of a wall piece a point is on (§5.6): 0 front, 1 back.
pub(crate) fn point_on_seg_side(x: i32, y: i32, seg: &crate::game::Seg) -> i32 {
    let n = Node {
        x: seg.v1x,
        y: seg.v1y,
        dx: seg.v2x.wrapping_sub(seg.v1x),
        dy: seg.v2y.wrapping_sub(seg.v1y),
        ..Default::default()
    };
    point_on_node_side(x, y, &n)
}
