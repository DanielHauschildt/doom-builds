//! Objects, walls with holes and the weapon (chapter 09 §8 to §12).
use super::*;
use crate::data::tables::MF_SHADOWED;
use crate::game::level::{ML_DONTPEGBOTTOM, NONE};

const FF_FRAMEMASK: i32 = 0x7fff;
const FF_FULLBRIGHT: i32 = 0x8000;
const MF_TRANSLATION: u32 = 0x0c00_0000;
const MF_TRANSSHIFT: u32 = 26;

impl Renderer {
    pub(crate) fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_frame[sec] == self.frame { return; }
        self.sector_frame[sec] = self.frame;
        let lightnum = ((g.level.m.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        let mut t = g.level.m.sectors[sec].thinglist;
        while t != NONE {
            self.project_sprite(g, t, lightnum);
            t = g.level.mobjs[t].snext;
        }
    }

    fn project_sprite(&mut self, g: &Game, t: usize, lightnum: usize) {
        let thing = &g.level.mobjs[t];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fmul(tr_x, self.viewcos);
        let gyt = fmul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < FRACUNIT * 4 { return; }
        let xscale = fdiv(self.centerxfrac, tz);
        let gxt = fmul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fmul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) { return; }
        if thing.sprite < 0 || thing.sprite as usize >= self.data.sprites.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite number {}", thing.sprite));
        }
        let sprdef = &self.data.sprites[thing.sprite as usize];
        let fr = thing.frame & FF_FRAMEMASK;
        if fr as usize >= sprdef.frames.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", thing.sprite, thing.frame));
        }
        let sprframe = &sprdef.frames[fr as usize];
        let (lump, flip) = if sprframe.rotate {
            let ang = point_to_angle2(self.viewx, self.viewy, thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add(0x9000_0000) >> 29) as usize;
            (sprframe.lump[rot], sprframe.flip[rot])
        } else {
            (sprframe.lump[0], sprframe.flip[0])
        };
        let info = self.data.sprite_info[&lump];
        tx = tx.wrapping_sub(info.offset);
        let x1 = (self.centerxfrac.wrapping_add(fmul(tx, xscale))) >> FRACBITS;
        if x1 > self.viewwidth { return; }
        tx = tx.wrapping_add(info.width);
        let x2 = ((self.centerxfrac.wrapping_add(fmul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 { return; }
        if self.numvissprites >= MAXVISSPRITES { self.numvissprites += 1; return; }
        self.numvissprites += 1;
        let gzt = thing.z.wrapping_add(info.topoffset);
        let mut vis = VisSprite {
            x1: x1.max(0), x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
            gx: thing.x, gy: thing.y, gz: thing.z, gzt,
            scale: xscale.wrapping_shl(self.detailshift as u32),
            texturemid: gzt.wrapping_sub(self.viewz),
            lump, ..Default::default()
        };
        let iscale = fdiv(FRACUNIT, xscale);
        if flip {
            vis.startfrac = info.width - 1;
            vis.xiscale = iscale.wrapping_neg();
        } else {
            vis.startfrac = 0;
            vis.xiscale = iscale;
        }
        if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
        vis.colormap = if thing.flags & MF_SHADOWED != 0 { None }
            else if let Some(f) = self.fixedcolormap { Some(f) }
            else if thing.frame & FF_FULLBRIGHT != 0 { Some(0) }
            else {
                let index = ((xscale >> (12 - self.detailshift)) as u32).min(47) as usize;
                Some(self.scalelight[lightnum][index] as usize * 256)
            };
        vis.trans = ((thing.flags & MF_TRANSLATION) >> MF_TRANSSHIFT) as usize;
        self.vissprites.push(vis);
    }

    pub(crate) fn draw_masked(&mut self, g: &Game, scr: &mut [u8], weapon: bool) {
        let mut sorted = std::mem::take(&mut self.vissprites);
        sorted.sort_by_key(|v| v.scale);
        for spr in &sorted { self.draw_sprite(g, scr, spr); }
        self.vissprites = sorted;
        for i in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[i].masked.is_some() {
                let (a, b) = (self.drawsegs[i].x1, self.drawsegs[i].x2);
                self.render_masked_seg_range(g, scr, i, a, b);
            }
        }
        if weapon { self.draw_player_sprites(g, scr); }
    }

    fn render_masked_seg_range(&mut self, g: &Game, scr: &mut [u8], dsi: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[dsi];
        let m = &g.level.m;
        let curline = &m.segs[ds.curline];
        let front = &m.sectors[curline.frontsector];
        let Some(bs) = curline.backsector else { return };
        let back = &m.sectors[bs];
        let side = &m.sides[curline.sidedef];
        let texnum = g.texturetranslation.get(side.midtexture as usize).copied().unwrap_or(side.midtexture) as usize;
        let v1 = m.vertexes[curline.v1];
        let v2 = m.vertexes[curline.v2];
        let mut lightnum = (front.lightlevel >> 4) + self.extralight;
        if v1.y == v2.y { lightnum -= 1; } else if v1.x == v2.x { lightnum += 1; }
        let walllights = self.scalelight[lightnum.clamp(0, 15) as usize];
        let Some(mcol) = ds.masked else { return };
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        let theight = self.data.textures.get(texnum).map(|t| t.height).unwrap_or(0) << FRACBITS;
        let mut texturemid = if m.lines[curline.linedef].flags & ML_DONTPEGBOTTOM != 0 {
            front.floorheight.max(back.floorheight).wrapping_add(theight).wrapping_sub(self.viewz)
        } else {
            front.ceilingheight.min(back.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        for x in x1..=x2 {
            let oi = (mcol + x as isize) as usize;
            let col = self.openings[oi];
            if col != MAXSHORT {
                let cmap = match self.fixedcolormap {
                    Some(f) => f,
                    None => walllights[((spryscale >> 12) as u32).min(47) as usize] as usize * 256,
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fmul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / spryscale as u32) as i32;
                if texnum < self.data.textures.len() {
                    let (buf, ofs, composite) = self.data.masked_column(texnum, col as i32);
                    let data = &self.data.bufs[buf as usize];
                    let end = if composite { self.data.textures[texnum].composite_size as usize } else { data.len() };
                    if !(composite && ofs == 0) && ofs >= 3 {
                        let fc = self.clip_val(ds.sprbottomclip, x);
                        let cc = self.clip_val(ds.sprtopclip, x);
                        self.draw_masked_column(scr, x, data, ofs - 3, end, sprtopscreen, spryscale, texturemid, iscale, fc, cc, Some(cmap), 0);
                    }
                }
                self.openings[oi] = MAXSHORT;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
    }

    fn draw_vis_sprite(&self, g: &Game, scr: &mut [u8], vis: &VisSprite, floorclip: &[i16], ceilingclip: &[i16], weapon: bool) {
        let data = g.wad.data(vis.lump);
        let width = self.data.sprite_info[&vis.lump].pwidth;
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fmul(vis.texturemid, spryscale));
        let trans = if vis.colormap.is_some() && !weapon { vis.trans } else { 0 };
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= width {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let pos = rd32s(data, 8 + 4 * texturecolumn as usize);
            let (fc, cc) = if weapon { (self.viewheight, -1) } else { (floorclip[x as usize] as i32, ceilingclip[x as usize] as i32) };
            if pos >= 0 {
                self.draw_masked_column(scr, x, data, pos as usize, usize::MAX, sprtopscreen, spryscale, vis.texturemid, iscale, fc, cc, vis.colormap, trans);
            }
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    fn draw_sprite(&mut self, g: &Game, scr: &mut [u8], spr: &VisSprite) {
        let mut clipbot = std::mem::take(&mut self.clipbot);
        let mut cliptop = std::mem::take(&mut self.cliptop);
        for x in spr.x1..=spr.x2 { clipbot[x as usize] = -2; cliptop[x as usize] = -2; }
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.masked.is_none()) { continue; }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale
                || (lowscale < spr.scale && view::point_on_seg_side(spr.gx, spr.gy, g, &g.level.m.segs[ds.curline]) == 0) {
                if ds.masked.is_some() { self.render_masked_seg_range(g, scr, i, r1, r2); }
                continue;
            }
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight { sil &= !SIL_BOTTOM; }
            if spr.gzt <= ds.tsilheight { sil &= !SIL_TOP; }
            for x in r1..=r2 {
                let xi = x as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[xi] == -2 { clipbot[xi] = self.clip_val(ds.sprbottomclip, x) as i16; }
                if sil & SIL_TOP != 0 && cliptop[xi] == -2 { cliptop[xi] = self.clip_val(ds.sprtopclip, x) as i16; }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xi = x as usize;
            if clipbot[xi] == -2 { clipbot[xi] = self.viewheight as i16; }
            if cliptop[xi] == -2 { cliptop[xi] = -1; }
        }
        self.draw_vis_sprite(g, scr, spr, &clipbot, &cliptop, false);
        self.clipbot = clipbot;
        self.cliptop = cliptop;
    }

    fn draw_player_sprites(&mut self, g: &Game, scr: &mut [u8]) {
        let p = g.displayplayer;
        let pl = &g.players[p];
        let Some(mo) = pl.mo else { return };
        let sec = g.level.m.subsectors[g.level.mobjs[mo].subsector].sector;
        let lightnum = ((g.level.m.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        for psp in pl.psprites.iter() {
            let Some(st) = psp.state else { continue };
            let state = &g.info.states[st];
            if state.sprite < 0 || state.sprite as usize >= self.data.sprites.len() {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite number {}", state.sprite));
            }
            let sprdef = &self.data.sprites[state.sprite as usize];
            let fr = state.frame & FF_FRAMEMASK;
            if fr as usize >= sprdef.frames.len() {
                crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", state.sprite, state.frame));
            }
            let lump = sprdef.frames[fr as usize].lump[0];
            let flip = sprdef.frames[fr as usize].flip[0];
            let info = self.data.sprite_info[&lump];
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(info.offset);
            let x1 = (self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale))) >> FRACBITS;
            if x1 > self.viewwidth { continue; }
            tx = tx.wrapping_add(info.width);
            let x2 = ((self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 { continue; }
            let mut vis = VisSprite {
                x1: x1.max(0), x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
                texturemid: (100 * FRACUNIT + FRACUNIT / 2).wrapping_sub(psp.sy.wrapping_sub(info.topoffset)),
                scale: self.pspritescale << self.detailshift,
                lump, ..Default::default()
            };
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = info.width - 1;
            } else {
                vis.xiscale = self.pspriteiscale;
                vis.startfrac = 0;
            }
            if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
            let inv = pl.powers[crate::game::PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 { None }
                else if let Some(f) = self.fixedcolormap { Some(f) }
                else if state.frame & FF_FULLBRIGHT != 0 { Some(0) }
                else { Some(self.scalelight[lightnum][47] as usize * 256) };
            self.draw_vis_sprite(g, scr, &vis, &[], &[], true);
        }
    }
}

fn rd32s(d: &[u8], o: usize) -> i64 {
    if o + 4 <= d.len() { i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as i64 } else { -1 }
}
