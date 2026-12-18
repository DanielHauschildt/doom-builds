//! Objects, walls with holes and the weapon (§8 to §12).
use super::bsp::point_on_seg_side;
use super::data::*;
use super::draw::*;
use super::*;
use crate::tables::{MF_COLOR, MF_SHADOWED};

const FF_FRAMEMASK: i32 = 0x7fff;
const FF_FULLBRIGHT: i32 = 0x8000;

pub(crate) enum Kind<'a> {
    Normal(u8),
    Translated(u8, &'a [u8; 256]),
    Fuzz,
}

/// R_DrawMaskedColumn (§8.3): the strips of one column, from the head at `head`.
/// Heads at or beyond `limit` end the column.
#[allow(clippy::too_many_arguments)]
fn draw_masked_column(
    fb: &mut [u8],
    vs: &ViewSize,
    colormaps: &[u8],
    fuzzpos: &mut usize,
    x: i32,
    head: ColSrc,
    limit: usize,
    sprtopscreen: i32,
    spryscale: i32,
    basetexturemid: i32,
    iscale: i32,
    floorclip: i32,
    ceilingclip: i32,
    kind: &Kind,
) {
    let mut col = head;
    loop {
        if col.base < 0 || col.base as usize >= limit {
            break;
        }
        let topdelta = col.get(0) as i32;
        if topdelta == 0xff {
            break;
        }
        let length = col.get(1) as i32;
        let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta));
        let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
        let mut yl = topscreen.wrapping_add(FRACUNIT - 1) >> 16;
        let mut yh = bottomscreen.wrapping_sub(1) >> 16;
        if yh >= floorclip {
            yh = floorclip - 1;
        }
        if yl <= ceilingclip {
            yl = ceilingclip + 1;
        }
        if yl <= yh {
            let src = col.offset(3);
            let texturemid = basetexturemid.wrapping_sub(topdelta << 16);
            match kind {
                Kind::Normal(cm) => {
                    let c = *cm as usize * 256;
                    draw_column(fb, vs, x, yl, yh, src, &colormaps[c..c + 256], texturemid, iscale, &ColMode::Normal)
                }
                Kind::Translated(cm, t) => {
                    let c = *cm as usize * 256;
                    draw_column(fb, vs, x, yl, yh, src, &colormaps[c..c + 256], texturemid, iscale, &ColMode::Translated(t))
                }
                Kind::Fuzz => draw_fuzz_column(fb, vs, fuzzpos, x, yl, yh, colormaps),
            }
        }
        col = col.offset(length as isize + 4);
    }
}

impl Renderer {
    /// R_AddSprites (§8.1).
    pub(crate) fn add_sprites(&mut self, game: &Game, sec: usize) {
        if self.sector_valid[sec] == self.validcount {
            return;
        }
        self.sector_valid[sec] = self.validcount;
        let s = &game.lev.sectors[sec];
        self.spritelights = (((s.lightlevel as i32) >> 4) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize;
        let mut t = s.thinglist;
        while let Some(i) = t {
            self.project_sprite(game, i);
            t = game.mobjs[i].snext;
        }
    }

    /// R_ProjectSprite (§8.1, §8.2).
    fn project_sprite(&mut self, game: &Game, ti: usize) {
        let thing = &game.mobjs[ti];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fixed_div(self.vs.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let Some(sprdef) = game.res.sprites.get(thing.sprite as usize) else {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite number {} ", thing.sprite));
        };
        let Some(sprframe) = sprdef.frames.get((thing.frame & FF_FRAMEMASK) as usize) else {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {} ", thing.sprite, thing.frame));
        };
        let (lump, flip) = if sprframe.rotate {
            let ang = self.point_to_angle(thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sprframe.lump[rot], sprframe.flip[rot])
        } else {
            (sprframe.lump[0], sprframe.flip[0])
        };
        let (width, _h, leftoff, topoff) = patch_header(game.wad.lump(lump));
        let spritewidth = width.wrapping_shl(16);
        tx = tx.wrapping_sub(leftoff.wrapping_shl(16));
        let x1 = self.vs.centerxfrac.wrapping_add(fixed_mul(tx, xscale)) >> 16;
        if x1 > self.vs.viewwidth {
            return;
        }
        tx = tx.wrapping_add(spritewidth);
        let x2 = (self.vs.centerxfrac.wrapping_add(fixed_mul(tx, xscale)) >> 16) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let scale = xscale.wrapping_shl(self.vs.detailshift as u32);
        let gzt = thing.z.wrapping_add(topoff.wrapping_shl(16));
        let iscale = fixed_div(FRACUNIT, xscale);
        let vx1 = x1.max(0);
        let vx2 = x2.min(self.vs.viewwidth - 1);
        let (mut startfrac, xiscale) = if flip { (spritewidth.wrapping_sub(1), iscale.wrapping_neg()) } else { (0, iscale) };
        if vx1 > x1 {
            startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
        }
        let colormap = if thing.flags & MF_SHADOWED != 0 {
            None
        } else if let Some(f) = self.fixedcolormap {
            Some(f)
        } else if thing.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            let index = ((scale as u32) >> 12).min(MAXLIGHTSCALE as u32 - 1) as usize;
            Some(self.vs.scalelight[self.spritelights][index])
        };
        self.vissprites.push(VisSprite {
            x1: vx1,
            x2: vx2,
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt,
            startfrac,
            scale,
            xiscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            patch: lump,
            colormap,
            mobjflags: thing.flags,
        });
    }

    /// R_DrawVisSprite.
    fn draw_vis_sprite(&mut self, game: &Game, fb: &mut [u8], vis: &VisSprite, clipbot: &[i16], cliptop: &[i16]) {
        let wad = &*game.wad;
        let (width, _, _, _) = patch_header(wad.lump(vis.patch));
        let lumpdata = wad.lump(vis.patch);
        let tail = wad.lump_tail(vis.patch);
        let color = (vis.mobjflags & MF_COLOR) >> 26 & 3;
        let kind = match vis.colormap {
            None => Kind::Fuzz,
            Some(cm) if color != 0 => Kind::Translated(cm, &self.translations[color as usize - 1]),
            Some(cm) => Kind::Normal(cm),
        };
        let iscale = vis.xiscale.wrapping_abs() >> self.vs.detailshift;
        let spryscale = vis.scale;
        let sprtopscreen = self.vs.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> 16;
            if texturecolumn < 0 || texturecolumn >= width {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let ofs = patch_colofs(lumpdata, texturecolumn);
            let head = ColSrc { buf: tail, base: ofs as isize };
            draw_masked_column(
                fb,
                &self.vs,
                &self.colormaps,
                &mut self.fuzzpos,
                x,
                head,
                tail.len(),
                sprtopscreen,
                spryscale,
                vis.texturemid,
                iscale,
                clipbot[x as usize] as i32,
                cliptop[x as usize] as i32,
                &kind,
            );
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    fn clip_value(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::ScreenHeight => self.vs.viewheight as i16,
            Clip::NegOne | Clip::None => -1,
            Clip::Open(b) => *self.openings.get((b + x as isize) as usize).unwrap_or(&-1),
        }
    }

    /// R_RenderMaskedSegRange (§10).
    fn render_masked_seg_range(&mut self, game: &Game, fb: &mut [u8], dsi: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[dsi];
        let Some(mbase) = ds.maskedtexturecol else { return };
        let seg = &game.lev.segs[ds.curline];
        let fs = &game.lev.sectors[seg.frontsector];
        let bs = &game.lev.sectors[seg.backsector.unwrap_or(seg.frontsector)];
        let side = &game.lev.sides[seg.sidedef];
        let line = &game.lev.lines[seg.linedef];
        let texnum = *game.texturetranslation.get(side.midtexture as usize).unwrap_or(&(side.midtexture as i32));
        let walllights = self.wall_light(fs.lightlevel, (seg.v1x, seg.v1y), (seg.v2x, seg.v2y));
        let rw_scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(rw_scalestep));
        let Some(tex) = self.textures.get(texnum.max(0) as usize) else { return };
        let mut texturemid = if line.flags & crate::game::ML_DONTPEGBOTTOM != 0 {
            fs.floorheight.max(bs.floorheight).wrapping_add(tex.height).wrapping_sub(self.viewz)
        } else {
            fs.ceilingheight.min(bs.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let wad = &*game.wad;
        for x in x1..=x2 {
            let oi = (mbase + x as isize) as usize;
            let col = self.openings[oi];
            if col != i16::MAX {
                let cm = match self.fixedcolormap {
                    Some(f) => f,
                    None => {
                        let index = ((spryscale as u32) >> 12).min(MAXLIGHTSCALE as u32 - 1) as usize;
                        self.vs.scalelight[walllights][index]
                    }
                };
                let sprtopscreen = self.vs.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32)) as i32;
                let tex = &self.textures[texnum as usize];
                let (src, composite) = tex.column(wad, col as i32);
                let limit = if composite { tex.composite_size } else { src.buf.len() };
                // the head of the strips is read 3 bytes before the first pixel
                let head = src.offset(-3);
                let fc = self.clip_value(ds.sprbottomclip, x) as i32;
                let cc = self.clip_value(ds.sprtopclip, x) as i32;
                draw_masked_column(
                    fb,
                    &self.vs,
                    &self.colormaps,
                    &mut self.fuzzpos,
                    x,
                    head,
                    limit,
                    sprtopscreen,
                    spryscale,
                    texturemid,
                    iscale,
                    fc,
                    cc,
                    &Kind::Normal(cm),
                );
                self.openings[oi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(rw_scalestep);
        }
    }

    /// R_DrawSprite (§9.2).
    fn draw_sprite(&mut self, game: &Game, fb: &mut [u8], spr: &VisSprite) {
        let w = self.vs.viewwidth as usize;
        let mut clipbot = vec![-2i16; w];
        let mut cliptop = vec![-2i16; w];
        for dsi in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[dsi];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale
                || (lowscale < spr.scale && point_on_seg_side(spr.gx, spr.gy, &game.lev.segs[ds.curline]) == 0)
            {
                if ds.maskedtexturecol.is_some() {
                    self.render_masked_seg_range(game, fb, dsi, r1, r2);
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
                    clipbot[xi] = self.clip_value(ds.sprbottomclip, x);
                }
                if silhouette & SIL_TOP != 0 && cliptop[xi] == -2 {
                    cliptop[xi] = self.clip_value(ds.sprtopclip, x);
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xi = x as usize;
            if clipbot[xi] == -2 {
                clipbot[xi] = self.vs.viewheight as i16;
            }
            if cliptop[xi] == -2 {
                cliptop[xi] = -1;
            }
        }
        self.draw_vis_sprite(game, fb, spr, &clipbot, &cliptop);
    }

    /// R_DrawMasked: objects, walls with holes, weapon (§13 steps 4 to 6).
    pub(crate) fn draw_masked(&mut self, game: &Game, fb: &mut [u8]) {
        let mut sprites = std::mem::take(&mut self.vissprites);
        sprites.sort_by_key(|s| s.scale);
        for spr in &sprites {
            self.draw_sprite(game, fb, spr);
        }
        self.vissprites = sprites;
        for dsi in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[dsi].maskedtexturecol.is_some() {
                let (x1, x2) = (self.drawsegs[dsi].x1, self.drawsegs[dsi].x2);
                self.render_masked_seg_range(game, fb, dsi, x1, x2);
            }
        }
        if game.viewangleoffset == 0 {
            self.draw_player_sprites(game, fb);
        }
    }

    /// R_DrawPlayerSprites (§11).
    fn draw_player_sprites(&mut self, game: &Game, fb: &mut [u8]) {
        let player = &game.players[game.displayplayer];
        let Some(mo) = player.mo else { return };
        let sec = game.lev.subsectors[game.mobjs[mo].subsector].sector;
        let lightnum = ((game.lev.sectors[sec].lightlevel as i32) >> 4) + self.extralight;
        let spritelights = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
        let w = self.vs.viewwidth as usize;
        let clipbot = vec![self.vs.viewheight as i16; w];
        let cliptop = vec![-1i16; w];
        for i in 0..2 {
            let psp = player.psprites[i];
            let Some(st) = psp.state else { continue };
            let state = &game.info.states[st as usize];
            let Some(sprdef) = game.res.sprites.get(state.sprite as usize) else {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite number {} ", state.sprite));
            };
            let Some(sprframe) = sprdef.frames.get((state.frame & FF_FRAMEMASK) as usize) else {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {} ", state.sprite, state.frame));
            };
            let lump = sprframe.lump[0];
            let flip = sprframe.flip[0];
            let (width, _, leftoff, topoff) = patch_header(game.wad.lump(lump));
            let spritewidth = width.wrapping_shl(16);
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(leftoff.wrapping_shl(16));
            let x1 = self.vs.centerxfrac.wrapping_add(fixed_mul(tx, self.vs.pspritescale)) >> 16;
            if x1 > self.vs.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(spritewidth);
            let x2 = (self.vs.centerxfrac.wrapping_add(fixed_mul(tx, self.vs.pspritescale)) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let texturemid = (100 << 16) + FRACUNIT / 2 - psp.sy.wrapping_sub(topoff.wrapping_shl(16));
            let vx1 = x1.max(0);
            let vx2 = x2.min(self.vs.viewwidth - 1);
            let (mut startfrac, xiscale) = if flip {
                (spritewidth.wrapping_sub(1), self.vs.pspriteiscale.wrapping_neg())
            } else {
                (0, self.vs.pspriteiscale)
            };
            if vx1 > x1 {
                startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
            }
            let inv = player.powers[crate::game::PW_INVISIBILITY];
            let colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(f) = self.fixedcolormap {
                Some(f)
            } else if state.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(self.vs.scalelight[spritelights][MAXLIGHTSCALE - 1])
            };
            let vis = VisSprite {
                x1: vx1,
                x2: vx2,
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac,
                scale: self.vs.pspritescale.wrapping_shl(self.vs.detailshift as u32),
                xiscale,
                texturemid,
                patch: lump,
                colormap,
                mobjflags: 0,
            };
            self.draw_vis_sprite(game, fb, &vis, &clipbot, &cliptop);
        }
    }
}
