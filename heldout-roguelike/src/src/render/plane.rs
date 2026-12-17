//! Floors, ceilings and sky (ch09 §6).
use super::*;

impl Renderer {
    /// R_ClearPlanes.
    pub(super) fn clear_planes(&mut self) {
        let vw = self.g.viewwidth as usize;
        for i in 0..vw {
            self.floorclip[i] = self.g.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.lastvisplane = 0;
        self.lastopening = 0;
        let angle = fine(self.viewangle.wrapping_sub(ANG90));
        self.basexscale = fixed_div(finecosine(angle), self.g.centerxfrac);
        self.baseyscale = fixed_div(finesine(angle), self.g.centerxfrac).wrapping_neg();
    }

    fn new_plane(&mut self) -> usize {
        if self.lastvisplane == MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        i
    }

    /// R_FindPlane.
    pub(super) fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == self.skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        for i in 0..self.lastvisplane {
            let p = &self.visplanes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i;
            }
        }
        let i = self.new_plane();
        let p = &mut self.visplanes[i];
        p.height = height;
        p.picnum = picnum;
        p.lightlevel = lightlevel;
        p.minx = SCREENWIDTH as i32;
        p.maxx = -1;
        p.top.fill(0xff);
        i
    }

    /// R_CheckPlane.
    pub(super) fn check_plane(&mut self, pli: usize, start: i32, stop: i32) -> usize {
        let pl = &mut self.visplanes[pli];
        let (intrl, unionl) = if start < pl.minx { (pl.minx, start) } else { (start, pl.minx) };
        let (intrh, unionh) = if stop > pl.maxx { (pl.maxx, stop) } else { (stop, pl.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if pl.top[(x + 1) as usize] != 0xff {
                break;
            }
            x += 1;
        }
        if x > intrh {
            pl.minx = unionl;
            pl.maxx = unionh;
            return pli;
        }
        let (h, pic, light) = (pl.height, pl.picnum, pl.lightlevel);
        let ni = self.new_plane();
        let np = &mut self.visplanes[ni];
        np.height = h;
        np.picnum = pic;
        np.lightlevel = light;
        np.minx = start;
        np.maxx = stop;
        np.top.fill(0xff);
        ni
    }

    /// R_DrawPlanes.
    pub(super) fn draw_planes(&mut self, w: &World, screen: &mut [u8]) {
        for pi in 0..self.lastvisplane {
            let (minx, maxx, picnum) = {
                let p = &self.visplanes[pi];
                (p.minx, p.maxx, p.picnum)
            };
            if minx > maxx {
                continue;
            }
            if picnum == self.skyflatnum {
                let iscale = self.pspriteiscale >> self.g.detailshift;
                let cmap = &self.gfx.colormaps[0..256];
                for x in minx..=maxx {
                    let p = &self.visplanes[pi];
                    let yl = p.top[(x + 1) as usize] as i32;
                    let yh = p.bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let c = self.gfx.tex_column(self.skytexture, angle as i32);
                        self.g.draw_column(screen, &self.gfx.pool, c.ofs as usize, cmap, x, yl, yh, iscale, 100 * FRACUNIT);
                    }
                }
                continue;
            }
            let (height, lightlevel) = {
                let p = &self.visplanes[pi];
                (p.height, p.lightlevel)
            };
            let flatnum = flat_trans(w, picnum);
            let planeheight = height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize;
            {
                let p = &mut self.visplanes[pi];
                p.top[(maxx + 2) as usize] = 0xff;
                p.top[minx as usize] = 0xff;
            }
            let stop = maxx + 1;
            let mut x = minx;
            while x <= stop {
                let p = &self.visplanes[pi];
                let t1 = p.top[x as usize] as i32;
                let b1 = p.bottom[x as usize] as i32;
                let t2 = p.top[(x + 1) as usize] as i32;
                let b2 = p.bottom[(x + 1) as usize] as i32;
                self.make_spans(screen, x, t1, b1, t2, b2, flatnum, planeheight, light);
                x += 1;
            }
        }
    }

    /// R_MakeSpans.
    #[inline]
    fn make_spans(&mut self, screen: &mut [u8], x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, flat: i32, planeheight: Fixed, light: usize) {
        while t1 < t2 && t1 <= b1 {
            self.map_plane(screen, t1, self.spanstart[t1 as usize], x - 1, flat, planeheight, light);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            self.map_plane(screen, b1, self.spanstart[b1 as usize], x - 1, flat, planeheight, light);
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

    /// R_MapPlane.
    fn map_plane(&mut self, screen: &mut [u8], y: i32, x1: i32, x2: i32, flat: i32, planeheight: Fixed, light: usize) {
        let distance = fixed_mul(planeheight, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cm = match self.fixedcolormap {
            Some(c) => c,
            None => self.zlight[light][((distance as u32) >> LIGHTZSHIFT).min(MAXLIGHTZ as u32 - 1) as usize],
        };
        let cmap = &self.gfx.colormaps[cm * 256..cm * 256 + 256];
        self.g.draw_span(screen, self.gfx.flat(flat), cmap, y, x1, x2, xfrac, yfrac, xstep, ystep);
    }
}
