//! Objects, walls with holes and the weapon (ch09 §8 - §12).
use super::draw::ColMode;
use super::*;
use crate::level::*;
use crate::play::world::{point_on_node_side, MF_SHADOW, MF_TRANSLATION, MF_TRANSSHIFT, PW_INVISIBILITY};

const FF_FRAMEMASK: i32 = 0x7fff;
const FF_FULLBRIGHT: i32 = 0x8000;
const MINZ: Fixed = FRACUNIT * 4;

/// Clip values of one column for masked drawing.
#[derive(Clone, Copy)]
struct ColClip {
    floor: i32,
    ceil: i32,
}

impl Renderer {
    /// R_AddSprites.
    pub(super) fn add_sprites(&mut self, w: &World, sec: usize) {
        if self.sector_frame[sec] == self.framecount {
            return;
        }
        self.sector_frame[sec] = self.framecount;
        let lightnum = ((w.level.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1);
        self.spritelights = lightnum as usize;
        let mut t = w.level.sectors[sec].thinglist;
        let mut guard = 0usize;
        while let Some(id) = t {
            self.project_sprite(w, id as usize);
            t = w.mobjs[id as usize].snext;
            guard += 1;
            if guard > w.mobjs.len() + 1 {
                break;
            }
        }
    }

    /// R_ProjectSprite.
    fn project_sprite(&mut self, w: &World, id: usize) {
        let thing = &w.mobjs[id];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < MINZ {
            return;
        }
        let xscale = fixed_div(self.g.centerxfrac, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        if thing.sprite < 0 || thing.sprite as usize >= self.gfx.sprites.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite number {} ", thing.sprite));
        }
        let sprdef = &self.gfx.sprites[thing.sprite as usize];
        let fr = thing.frame & FF_FRAMEMASK;
        if fr as usize >= sprdef.frames.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {} ", thing.sprite, thing.frame));
        }
        let sprframe = &sprdef.frames[fr as usize];
        let (lump, flip) = if sprframe.rotate {
            let ang = point_to_angle2(self.viewx, self.viewy, thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sprframe.lump[rot], sprframe.flip[rot])
        } else {
            (sprframe.lump[0], sprframe.flip[0])
        };
        let sl = self.gfx.spritelumps[lump as usize];
        tx = tx.wrapping_sub(sl.offset);
        let x1 = (self.g.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > self.g.viewwidth {
            return;
        }
        tx = tx.wrapping_add(sl.width);
        let x2 = ((self.g.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if self.num_vissprites == MAXVISSPRITES {
            return;
        }
        let mut vis = VisSprite::default();
        vis.mobjflags = thing.flags;
        vis.scale = xscale << self.g.detailshift;
        vis.gx = thing.x;
        vis.gy = thing.y;
        vis.gz = thing.z;
        vis.gzt = thing.z.wrapping_add(sl.topoffset);
        vis.texturemid = vis.gzt.wrapping_sub(self.viewz);
        vis.x1 = x1.max(0);
        vis.x2 = if x2 >= self.g.viewwidth { self.g.viewwidth - 1 } else { x2 };
        let iscale = fixed_div(FRACUNIT, xscale);
        if flip {
            vis.startfrac = sl.width - 1;
            vis.xiscale = iscale.wrapping_neg();
        } else {
            vis.startfrac = 0;
            vis.xiscale = iscale;
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        vis.patch = lump;
        vis.colormap = if thing.flags & MF_SHADOW != 0 {
            None
        } else if let Some(c) = self.fixedcolormap {
            Some(c)
        } else if thing.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            let index = ((xscale >> (LIGHTSCALESHIFT as i32 - self.g.detailshift)) as i32).clamp(i32::MIN, MAXLIGHTSCALE as i32 - 1);
            Some(self.scalelight[self.spritelights][index.max(0) as usize])
        };
        self.vissprites[self.num_vissprites] = vis;
        self.num_vissprites += 1;
    }

    /// R_DrawMasked.
    pub(super) fn draw_masked(&mut self, w: &World, screen: &mut [u8], draw_weapon: bool, player: usize) {
        // sort by scale, smallest first; equal scales keep the order of looking
        self.sorted.clear();
        for i in 0..self.num_vissprites {
            self.sorted.push((self.vissprites[i].scale, i as u16));
        }
        self.sorted.sort_unstable();
        for k in 0..self.sorted.len() {
            let i = self.sorted[k].1 as usize;
            self.draw_sprite(w, screen, i);
        }
        for d in (0..self.ds_count).rev() {
            if self.drawsegs[d].maskedtexturecol.is_some() {
                let (x1, x2) = (self.drawsegs[d].x1, self.drawsegs[d].x2);
                self.render_masked_seg_range(w, screen, d, x1, x2);
            }
        }
        if draw_weapon {
            self.draw_player_sprites(w, screen, player);
        }
    }

    #[inline]
    fn clip_value(&self, c: Clip, x: i32) -> i32 {
        match c {
            Clip::None => -2,
            Clip::ScreenHeight => self.g.viewheight,
            Clip::NegOne => -1,
            Clip::Open(base) => self.openings[(base + x) as usize] as i32,
        }
    }

    /// R_DrawSprite.
    fn draw_sprite(&mut self, w: &World, screen: &mut [u8], si: usize) {
        let spr = self.vissprites[si];
        for x in spr.x1..=spr.x2 {
            self.clipbot[x as usize] = -2;
            self.cliptop[x as usize] = -2;
        }
        for d in (0..self.ds_count).rev() {
            let ds = self.drawsegs[d];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && self.point_on_seg_side(w, spr.gx, spr.gy, ds.curline) == 0) {
                if ds.maskedtexturecol.is_some() {
                    self.render_masked_seg_range(w, screen, d, r1, r2);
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
            if silhouette & SIL_BOTTOM != 0 {
                for x in r1..=r2 {
                    if self.clipbot[x as usize] == -2 {
                        self.clipbot[x as usize] = self.clip_value(ds.sprbottomclip, x) as i16;
                    }
                }
            }
            if silhouette & SIL_TOP != 0 {
                for x in r1..=r2 {
                    if self.cliptop[x as usize] == -2 {
                        self.cliptop[x as usize] = self.clip_value(ds.sprtopclip, x) as i16;
                    }
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            if self.clipbot[x as usize] == -2 {
                self.clipbot[x as usize] = self.g.viewheight as i16;
            }
            if self.cliptop[x as usize] == -2 {
                self.cliptop[x as usize] = -1;
            }
        }
        self.draw_vis_sprite(screen, &spr, true);
    }

    /// R_PointOnSegSide: 0 = front.
    fn point_on_seg_side(&self, w: &World, x: Fixed, y: Fixed, seg: usize) -> usize {
        let s = &w.level.segs[seg];
        let node = Node {
            x: s.v1.x,
            y: s.v1.y,
            dx: s.v2.x.wrapping_sub(s.v1.x),
            dy: s.v2.y.wrapping_sub(s.v1.y),
            bbox: [[0; 4]; 2],
            children: [0; 2],
        };
        point_on_node_side(x, y, &node)
    }

    /// R_DrawVisSprite. `use_clip`: object (clipbot/cliptop) or weapon (whole view).
    fn draw_vis_sprite(&mut self, screen: &mut [u8], vis: &VisSprite, use_clip: bool) {
        let sl = self.gfx.spritelumps[vis.patch as usize];
        let mode = match vis.colormap {
            None => ColMode::Fuzz,
            Some(c) => {
                if vis.mobjflags & MF_TRANSLATION != 0 {
                    let t = (((vis.mobjflags & MF_TRANSLATION) >> MF_TRANSSHIFT) as usize - 1) * 256;
                    ColMode::Trans(c, t)
                } else {
                    ColMode::Normal(c)
                }
            }
        };
        let iscale = vis.xiscale.wrapping_abs() >> self.g.detailshift;
        let texturemid = vis.texturemid;
        let spryscale = vis.scale;
        let sprtopscreen = self.g.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
        let mut frac = vis.startfrac;
        let lump_start = sl.ofs as usize;
        let lump_end = lump_start + sl.len as usize;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= sl.pwidth {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let co = lump_start + 8 + texturecolumn as usize * 4;
            let p = &self.gfx.pool;
            let colofs = u32::from_le_bytes([p[co], p[co + 1], p[co + 2], p[co + 3]]) as usize;
            let clip = if use_clip {
                ColClip { floor: self.clipbot[x as usize] as i32, ceil: self.cliptop[x as usize] as i32 }
            } else {
                ColClip { floor: self.g.viewheight, ceil: -1 }
            };
            self.draw_masked_column(screen, lump_start + colofs, lump_end, false, x, sprtopscreen, spryscale, iscale, texturemid, clip, mode);
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    /// R_DrawMaskedColumn: walks the strips of a column starting at `col` (its first strip head).
    #[inline]
    fn draw_masked_column(
        &mut self,
        screen: &mut [u8],
        mut col: usize,
        end: usize,
        composite: bool,
        x: i32,
        sprtopscreen: Fixed,
        spryscale: Fixed,
        iscale: Fixed,
        basetexturemid: Fixed,
        clip: ColClip,
        mode: ColMode,
    ) {
        let pool_len = self.gfx.pool.len();
        loop {
            if col >= end || col + 3 >= pool_len {
                break;
            }
            let topdelta = self.gfx.pool[col] as i32;
            if topdelta == 0xff {
                break;
            }
            let length = self.gfx.pool[col + 1] as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= clip.floor {
                yh = clip.floor - 1;
            }
            if yl <= clip.ceil {
                yl = clip.ceil + 1;
            }
            if yl <= yh {
                let texturemid = basetexturemid.wrapping_sub(topdelta << FRACBITS);
                let src = col + 3;
                match mode {
                    ColMode::Normal(c) => {
                        let cmap = &self.gfx.colormaps[c * 256..c * 256 + 256];
                        self.g.draw_column(screen, &self.gfx.pool, src, cmap, x, yl, yh, iscale, texturemid);
                    }
                    ColMode::Trans(c, t) => {
                        let cmap = &self.gfx.colormaps[c * 256..c * 256 + 256];
                        let trans = &self.gfx.translations[t..t + 256];
                        self.g.draw_trans_column(screen, &self.gfx.pool, src, cmap, trans, x, yl, yh, iscale, texturemid);
                    }
                    ColMode::Fuzz => {
                        let cmap6 = &self.gfx.colormaps[6 * 256..7 * 256];
                        self.g.draw_fuzz_column(screen, cmap6, &mut self.fuzzpos, x, yl, yh);
                    }
                }
            }
            col += length as usize + 4;
            let _ = composite;
        }
    }

    /// R_RenderMaskedSegRange (ch09 §10).
    fn render_masked_seg_range(&mut self, w: &World, screen: &mut [u8], d: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[d];
        let Some(mbase) = ds.maskedtexturecol else { return };
        let seg = &w.level.segs[ds.curline];
        let front = &w.level.sectors[seg.frontsector];
        let Some(bs) = seg.backsector else { return };
        let back = &w.level.sectors[bs];
        let side = &w.level.sides[seg.sidedef];
        let texnum = tex_trans(w, side.midtexture);
        let mut lightnum = (front.lightlevel >> LIGHTSEGSHIFT) + self.extralight;
        if seg.v1.y == seg.v2.y {
            lightnum -= 1;
        } else if seg.v1.x == seg.v2.x {
            lightnum += 1;
        }
        let lightrow = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
        let rw_scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(rw_scalestep));
        let mut texturemid = if w.level.lines[seg.linedef].flags & ML_DONTPEGBOTTOM != 0 {
            let t = front.floorheight.max(back.floorheight);
            t.wrapping_add(self.texheight(texnum)).wrapping_sub(self.viewz)
        } else {
            let t = front.ceilingheight.min(back.ceilingheight);
            t.wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        for x in x1..=x2 {
            let oi = (mbase + x) as usize;
            let tcol = self.openings[oi];
            if tcol != i16::MAX {
                let cm = match self.fixedcolormap {
                    Some(c) => c,
                    None => self.scalelight[lightrow][((spryscale as u32) >> LIGHTSCALESHIFT).min(MAXLIGHTSCALE as u32 - 1) as usize],
                };
                let sprtopscreen = self.g.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                let c = self.gfx.tex_column(texnum, tcol as i32);
                let clip = ColClip { floor: self.clip_value(ds.sprbottomclip, x), ceil: self.clip_value(ds.sprtopclip, x) };
                if c.composite {
                    // a put-together column has no strips: its pixels are read as strip heads
                    if c.ofs != c.start {
                        self.draw_masked_column(screen, c.ofs as usize - 3, c.end as usize, true, x, sprtopscreen, spryscale, iscale, texturemid, clip, ColMode::Normal(cm));
                    }
                } else {
                    self.draw_masked_column(screen, (c.ofs as usize).saturating_sub(3), c.end as usize, false, x, sprtopscreen, spryscale, iscale, texturemid, clip, ColMode::Normal(cm));
                }
                self.openings[oi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(rw_scalestep);
        }
    }

    /// R_DrawPlayerSprites (ch09 §11).
    fn draw_player_sprites(&mut self, w: &World, screen: &mut [u8], player: usize) {
        let p = &w.players[player];
        let Some(moid) = p.mo else { return };
        let mo = w.mo(moid);
        let sec = w.level.subsectors[mo.subsector].sector;
        let lightnum = ((w.level.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1);
        let lightrow = lightnum as usize;
        for i in 0..2 {
            let psp = p.psprites[i];
            let Some(st) = psp.state else { continue };
            let state = &w.info.states[st as usize];
            if state.sprite < 0 || state.sprite as usize >= self.gfx.sprites.len() {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite number {} ", state.sprite));
            }
            let sprdef = &self.gfx.sprites[state.sprite as usize];
            let fr = state.frame & FF_FRAMEMASK;
            if fr as usize >= sprdef.frames.len() {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {} ", state.sprite, state.frame));
            }
            let sprframe = sprdef.frames[fr as usize];
            let lump = sprframe.lump[0];
            let flip = sprframe.flip[0];
            let sl = self.gfx.spritelumps[lump as usize];
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(sl.offset);
            let x1 = (self.g.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS;
            if x1 > self.g.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(sl.width);
            let x2 = ((self.g.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vis = VisSprite::default();
            vis.mobjflags = 0;
            vis.texturemid = (100 << FRACBITS) + FRACUNIT / 2 - psp.sy.wrapping_sub(sl.topoffset);
            vis.x1 = x1.max(0);
            vis.x2 = if x2 >= self.g.viewwidth { self.g.viewwidth - 1 } else { x2 };
            vis.scale = self.pspritescale << self.g.detailshift;
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = sl.width - 1;
            } else {
                vis.xiscale = self.pspriteiscale;
                vis.startfrac = 0;
            }
            if vis.x1 > x1 {
                vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
            }
            vis.patch = lump;
            let inv = p.powers[PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(c) = self.fixedcolormap {
                Some(c)
            } else if state.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(self.scalelight[lightrow][MAXLIGHTSCALE - 1])
            };
            self.draw_vis_sprite(screen, &vis, false);
        }
    }
}
