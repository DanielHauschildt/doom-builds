// Objects, walls with holes and the weapon (chapter 09 §8 to §12).
use super::draw::*;
use super::*;
use crate::defs::*;
use crate::wad::{rd16, rd32};

const FF_FRAMEMASK: i32 = 0x7fff;
const FF_FULLBRIGHT: i32 = 0x8000;

/// width, left offset and top offset of a sprite lump (fixed point)
fn sprite_metrics(g: &Game, lump: i32) -> (i32, i32, i32) {
    let l = lump as usize;
    if lump >= 0 && l < g.gfx.spritewidth.len() {
        (g.gfx.spritewidth[l], g.gfx.spriteoffset[l], g.gfx.spritetopoffset[l])
    } else {
        let d = g.wad.data(g.gfx.firstspritelump.wrapping_add(l));
        if d.len() >= 8 {
            ((rd16(d, 0) as i32) << 16, (rd16(d, 4) as i32) << 16, (rd16(d, 6) as i32) << 16)
        } else {
            (0, 0, 0)
        }
    }
}

fn sprite_frame(g: &Game, sprite: i32, frame: i32) -> &crate::rdata::SpriteFrame {
    if sprite < 0 || sprite as usize >= g.gfx.sprites.len() {
        crate::fatal(&format!("R_ProjectSprite: invalid sprite number {}", sprite));
    }
    let def = &g.gfx.sprites[sprite as usize];
    let f = frame & FF_FRAMEMASK;
    if f as usize >= def.frames.len() {
        crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, frame));
    }
    &def.frames[f as usize]
}

impl RenderState {
    /// The objects of a sector, when its first subsector is visited (§8.1).
    pub(super) fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_frame[sec] == self.framecount {
            return;
        }
        self.sector_frame[sec] = self.framecount;
        // VARIANT §2
        let lightnum = light_step(g.level.sectors[sec].lightlevel, self.extralight).clamp(0, LIGHTLEVELS as i32 - 1);
        let mut t = g.level.sectors[sec].thinglist;
        let mut guard = 0usize;
        while t >= 0 && (t as usize) < g.mobjs.len() {
            let m = &g.mobjs[t as usize];
            if !m.removed {
                self.project_sprite(g, m, lightnum as usize);
            }
            t = m.snext;
            guard += 1;
            if guard > g.mobjs.len() {
                break;
            }
        }
    }

    fn project_sprite(&mut self, g: &Game, thing: &Mobj, lightnum: usize) {
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let sprframe = sprite_frame(g, thing.sprite, thing.frame);
        let (lump, flip) = if sprframe.rotate != 0 {
            let ang = point_to_angle2(self.viewx, self.viewy, thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add(0x1000_0000u32.wrapping_mul(9)) >> 29) as usize;
            (sprframe.lump[rot], sprframe.flip[rot])
        } else {
            (sprframe.lump[0], sprframe.flip[0])
        };
        let (width, offset, topoffset) = sprite_metrics(g, lump);
        tx = tx.wrapping_sub(offset);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(width);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() >= MAXVISSPRITES {
            return;
        }
        let iscale = fixed_div(FRACUNIT, xscale);
        let mut vis = VisSprite {
            x1: x1.max(0),
            x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt: thing.z.wrapping_add(topoffset),
            startfrac: 0,
            scale: xscale << self.detailshift,
            xiscale: iscale,
            texturemid: thing.z.wrapping_add(topoffset).wrapping_sub(self.viewz),
            patch: lump,
            colormap: None,
            translation: (thing.flags & MF_TRANSLATION) >> MF_TRANSSHIFT,
        };
        if flip {
            vis.startfrac = width - 1;
            vis.xiscale = iscale.wrapping_neg();
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        vis.colormap = if thing.flags & MF_SHADOW != 0 {
            None
        } else if let Some(f) = self.fixedcolormap {
            Some(f)
        } else if thing.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            let index = ((xscale >> (12 - self.detailshift)) as usize).min(MAXLIGHTSCALE - 1);
            Some(self.scalelight[lightnum][index])
        };
        self.vissprites.push(vis);
    }

    /// Objects from far to near, the walls with holes, then the weapon (§13 steps 4 to 6).
    pub(super) fn draw_masked(&mut self, g: &Game, pn: usize, screen: &mut [u8]) {
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for i in order {
            let spr = self.vissprites[i];
            self.draw_sprite(g, &spr, screen);
        }
        for i in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[i].maskedtexturecol.is_some() {
                let (x1, x2) = (self.drawsegs[i].x1, self.drawsegs[i].x2);
                self.render_masked_seg_range(g, i, x1, x2, screen);
            }
        }
        if self.viewangleoffset == 0 {
            self.draw_player_sprites(g, pn, screen);
        }
    }

    #[inline]
    fn clip_value(&self, c: Clip, x: i32) -> i32 {
        match c {
            Clip::None => -1,
            Clip::Height => self.viewheight,
            Clip::NegOne => -1,
            Clip::Open(base) => self.openings[(base + x as isize) as usize] as i32,
        }
    }

    /// Hiding and drawing one object (§9.2).
    fn draw_sprite(&mut self, g: &Game, spr: &VisSprite, screen: &mut [u8]) {
        let mut clipbot = [0i16; SCREENWIDTH as usize];
        let mut cliptop = [0i16; SCREENWIDTH as usize];
        if spr.x1 > spr.x2 {
            return;
        }
        for x in spr.x1..=spr.x2 {
            clipbot[x as usize] = -2;
            cliptop[x as usize] = -2;
        }
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && point_on_seg_side(g, spr.gx, spr.gy, ds.curline) == 0) {
                if ds.maskedtexturecol.is_some() {
                    self.render_masked_seg_range(g, i, r1, r2, screen);
                }
                continue;
            }
            let mut silhouette = ds.silhouette;
            if spr.gz >= ds.bsilheight {
                silhouette &= !SIL_BOTTOM;
            }
            if spr.gzt <= ds.tsilheight {
                silhouette &= !SIL_TOP;
            }
            for x in r1..=r2 {
                let xi = x as usize;
                if silhouette & SIL_BOTTOM != 0 && clipbot[xi] == -2 {
                    clipbot[xi] = self.clip_value(ds.sprbottomclip, x) as i16;
                }
                if silhouette & SIL_TOP != 0 && cliptop[xi] == -2 {
                    cliptop[xi] = self.clip_value(ds.sprtopclip, x) as i16;
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xi = x as usize;
            if clipbot[xi] == -2 {
                clipbot[xi] = self.viewheight as i16;
            }
            if cliptop[xi] == -2 {
                cliptop[xi] = -1;
            }
        }
        self.draw_vis_sprite(g, spr, &cliptop, &clipbot, screen);
    }

    fn draw_vis_sprite(&mut self, g: &Game, vis: &VisSprite, cliptop: &[i16], clipbot: &[i16], screen: &mut [u8]) {
        let lumpnum = g.gfx.firstspritelump.wrapping_add(vis.patch as usize);
        let d: &[u8] = g.wad.data(lumpnum);
        let width = if d.len() >= 2 { rd16(d, 0) as i32 } else { 0 };
        let mode = match vis.colormap {
            None => ColMode::Fuzz,
            Some(c) if vis.translation != 0 => ColMode::Translated(vis.translation as u8, c),
            Some(c) => ColMode::Normal(c),
        };
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let dc = dc!(self);
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= width {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let ofs = 8 + 4 * texturecolumn as usize;
            let colofs = if ofs + 4 <= d.len() { rd32(d, ofs) as u32 as usize } else { usize::MAX };
            draw_masked_column(
                &dc, &mut self.fuzzpos, screen, x, d, colofs, d.len(), mode, sprtopscreen, spryscale, vis.texturemid,
                iscale, cliptop[x as usize] as i32, clipbot[x as usize] as i32,
            );
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    /// The middle texture with holes of a stretch, in columns x1..=x2 that weren't drawn yet (§10).
    fn render_masked_seg_range(&mut self, g: &Game, dsi: usize, x1: i32, x2: i32, screen: &mut [u8]) {
        let ds = self.drawsegs[dsi];
        let base = match ds.maskedtexturecol {
            Some(b) => b,
            None => return,
        };
        let seg = &g.level.segs[ds.curline];
        let side = &g.level.sides[seg.sidedef];
        let line = &g.level.lines[seg.linedef];
        let front = &g.level.sectors[seg.frontsector];
        let back = match seg.backsector {
            Some(b) => &g.level.sectors[b],
            None => return,
        };
        let texnum = g.texturetranslation.get(side.midtexture as usize).copied().unwrap_or(side.midtexture);
        if texnum < 0 || texnum as usize >= self.data.cols.len() {
            return;
        }
        let texnum = texnum as usize;
        let v1 = g.level.vertexes[seg.v1];
        let v2 = g.level.vertexes[seg.v2];
        // VARIANT §2 (front sector of the wall piece itself)
        let mut lightnum = light_step(front.lightlevel, self.extralight);
        if v1.y == v2.y {
            lightnum -= 1;
        } else if v1.x == v2.x {
            lightnum += 1;
        }
        let walllights = self.scalelight[lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize];
        let rw_scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(rw_scalestep));
        let mut texturemid = if line.flags & ML_DONTPEGBOTTOM != 0 {
            front.floorheight.max(back.floorheight).wrapping_add(self.data.height[texnum]).wrapping_sub(self.viewz)
        } else {
            front.ceilingheight.min(back.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let dc = dc!(self);
        for x in x1..=x2 {
            let oi = (base + x as isize) as usize;
            let col = self.openings[oi];
            if col != i16::MAX {
                let cm = match self.fixedcolormap {
                    Some(f) => f,
                    None => walllights[((spryscale as u32) >> 12).min(MAXLIGHTSCALE as u32 - 1) as usize],
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let s = spryscale as u32;
                let iscale = if s == 0 { -1 } else { (0xffff_ffffu32 / s) as i32 };
                let c = self.data.column(texnum, col as i32);
                if !c.nodraw {
                    let top = match ds.sprtopclip {
                        Clip::Open(b) => self.openings[(b + x as isize) as usize] as i32,
                        Clip::Height => self.viewheight,
                        _ => -1,
                    };
                    let bot = match ds.sprbottomclip {
                        Clip::Open(b) => self.openings[(b + x as isize) as usize] as i32,
                        Clip::Height => self.viewheight,
                        _ => -1,
                    };
                    draw_masked_column(
                        &dc, &mut self.fuzzpos, screen, x, &self.data.pool, (c.start as usize).saturating_sub(3), c.limit as usize,
                        ColMode::Normal(cm), sprtopscreen, spryscale, texturemid, iscale, top, bot,
                    );
                }
                self.openings[oi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(rw_scalestep);
        }
    }

    /// The weapon and flash pictures (§11).
    fn draw_player_sprites(&mut self, g: &Game, pn: usize, screen: &mut [u8]) {
        let player = &g.players[pn];
        let mo = match player.mo {
            Some(m) => &g.mobjs[m as usize],
            None => return,
        };
        let sec = g.level.subsectors.get(mo.subsector).map(|s| s.sector).unwrap_or(mo.sector);
        // VARIANT §2
        let lightnum = light_step(g.level.sectors[sec].lightlevel, self.extralight).clamp(0, LIGHTLEVELS as i32 - 1);
        let cliptop = [-1i16; SCREENWIDTH as usize];
        let clipbot = [self.viewheight as i16; SCREENWIDTH as usize];
        for i in 0..2 {
            let psp = player.psprites[i];
            if psp.state == 0 {
                continue;
            }
            let st = &g.states[psp.state as usize];
            let sprframe = sprite_frame(g, st.sprite, st.frame);
            let lump = sprframe.lump[0];
            let flip = sprframe.flip[0];
            let (width, offset, topoffset) = sprite_metrics(g, lump);
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(offset);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(width);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vis = VisSprite {
                x1: x1.max(0),
                x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
                texturemid: (100 << FRACBITS) + FRACUNIT / 2 - psp.sy.wrapping_sub(topoffset),
                scale: self.pspritescale << self.detailshift,
                xiscale: self.pspriteiscale,
                startfrac: 0,
                patch: lump,
                ..Default::default()
            };
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = width - 1;
            }
            if vis.x1 > x1 {
                vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
            }
            let invis = player.powers[PW_INVISIBILITY];
            vis.colormap = if invis > 4 * 32 || invis & 8 != 0 {
                None
            } else if let Some(f) = self.fixedcolormap {
                Some(f)
            } else if st.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(self.scalelight[lightnum as usize][MAXLIGHTSCALE - 1])
            };
            self.draw_vis_sprite(g, &vis, &cliptop, &clipbot, screen);
        }
    }
}

/// On which side of a wall piece a point lies (§5.6): 0 front, 1 back.
fn point_on_seg_side(g: &Game, x: i32, y: i32, segi: usize) -> usize {
    let seg = &g.level.segs[segi];
    let v1 = g.level.vertexes[seg.v1];
    let v2 = g.level.vertexes[seg.v2];
    let node = Node {
        x: v1.x,
        y: v1.y,
        dx: v2.x.wrapping_sub(v1.x),
        dy: v2.y.wrapping_sub(v1.y),
        bbox: [[0; 4]; 2],
        children: [0; 2],
    };
    crate::maputl::point_on_node_side(x, y, &node)
}
