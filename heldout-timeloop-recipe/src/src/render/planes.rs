//! Floors, ceilings and sky (§6).
use super::draw::*;
use super::*;

impl Renderer {
    /// R_FindPlane (§6.1).
    pub(crate) fn find_plane(&mut self, height: i32, picnum: i32, lightlevel: i32, game: &Game) -> usize {
        let (height, lightlevel) = if picnum == game.skyflatnum { (0, 0) } else { (height, lightlevel) };
        for (i, p) in self.visplanes.iter().enumerate() {
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i;
            }
        }
        self.new_plane(height, picnum, lightlevel, SCREENWIDTH, -1)
    }

    fn new_plane(&mut self, height: i32, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.visplanes.len() == MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        let w = self.vs.viewwidth as usize + 2;
        self.visplanes.push(Visplane { height, picnum, lightlevel, minx, maxx, top: vec![0xff; w], bottom: vec![0; w] });
        self.visplanes.len() - 1
    }

    /// R_CheckPlane (§6.1).
    pub(crate) fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != 0xff {
                break;
            }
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

    /// R_DrawPlanes (§6.2, §6.3).
    pub(crate) fn draw_planes(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = &*game.wad;
        let h = self.vs.viewheight as usize;
        let _ = h;
        if self.spanstart.len() != 256 {
            self.spanstart = vec![0; 256];
        }
        let planes = std::mem::take(&mut self.visplanes);
        for pl in &planes {
            if pl.minx > pl.maxx {
                continue;
            }
            if pl.picnum == game.skyflatnum {
                let iscale = self.vs.pspriteiscale >> self.vs.detailshift;
                let cmap = &self.colormaps[0..256];
                let sky = self.textures.get(game.skytexture.max(0) as usize);
                for x in pl.minx..=pl.maxx {
                    let yl = pl.top[(x + 1) as usize] as i32;
                    let yh = pl.bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.vs.xtoviewangle[x as usize]) >> 22;
                        if let Some(t) = sky {
                            let (src, _) = t.column(wad, angle as i32);
                            draw_column(fb, &self.vs, x, yl, yh, src, cmap, 100 * FRACUNIT, iscale, &ColMode::Normal);
                        }
                    }
                }
                continue;
            }
            // the flat
            let mut flat = [0u8; 4096];
            let tr = *game.flattranslation.get(pl.picnum as usize).unwrap_or(&pl.picnum);
            let lump = game.res.firstflat as i64 + tr as i64;
            if lump >= 0 && (lump as usize) < wad.lumps.len() {
                let d = wad.lump(lump as usize);
                let n = d.len().min(4096);
                flat[..n].copy_from_slice(&d[..n]);
            }
            let planeheight = pl.height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((pl.lightlevel >> 4) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize;
            let mut top = pl.top.clone();
            // top[minx-1] and top[maxx+1] are set to empty
            top[pl.minx as usize] = 0xff;
            top[(pl.maxx + 2) as usize] = 0xff;
            let stop = pl.maxx + 1;
            for x in pl.minx..=stop {
                let mut t1 = top[x as usize] as i32;
                let mut b1 = pl.bottom[x as usize] as i32;
                let mut t2 = top[(x + 1) as usize] as i32;
                let mut b2 = pl.bottom[(x + 1) as usize] as i32;
                // R_MakeSpans
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(fb, t1, self.spanstart[t1 as usize], x - 1, planeheight, light, &flat);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(fb, b1, self.spanstart[b1 as usize], x - 1, planeheight, light, &flat);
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
        self.visplanes = planes;
    }

    /// R_MapPlane: one run (§6.2).
    #[allow(clippy::too_many_arguments)]
    fn map_plane(&self, fb: &mut [u8], y: i32, x1: i32, x2: i32, planeheight: i32, light: usize, flat: &[u8; 4096]) {
        let vs = &self.vs;
        if y < 0 || y >= vs.viewheight || x1 > x2 || x1 < 0 || x2 >= vs.viewwidth {
            // the original draws outside the view here; nothing to keep
            return;
        }
        let distance = fixed_mul(planeheight, vs.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, vs.distscale[x1 as usize]);
        let angle = self.viewangle.wrapping_add(vs.xtoviewangle[x1 as usize]);
        let xfrac = self.viewx.wrapping_add(fixed_mul(cos_a(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(sin_a(angle), length));
        let cm = match self.fixedcolormap {
            Some(f) => f,
            None => {
                let index = ((distance as u32) >> 20).min(MAXLIGHTZ as u32 - 1) as usize;
                vs.zlight[light][index]
            }
        };
        draw_span(fb, vs, y, x1, x2, flat, self.cmap(cm), xfrac, yfrac, xstep, ystep);
    }
}
