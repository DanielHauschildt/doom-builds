// Floors, ceilings and sky (chapter 09 §6).
use super::draw::*;
use super::*;

impl RenderState {
    fn new_plane(&mut self, height: i32, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.lastvisplane == MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        if self.planes.len() <= i {
            self.planes.push(Visplane {
                height: 0,
                picnum: 0,
                lightlevel: 0,
                minx: 0,
                maxx: 0,
                top: [0xff; 322],
                bottom: [0; 322],
            });
        }
        let p = &mut self.planes[i];
        p.height = height;
        p.picnum = picnum;
        p.lightlevel = lightlevel;
        p.minx = minx;
        p.maxx = maxx;
        p.top = [0xff; 322];
        i
    }

    /// The first surface of this picture with the same height, flat and light, or a new one (§6.1).
    pub(super) fn find_plane(&mut self, g: &Game, mut height: i32, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == g.skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        for i in 0..self.lastvisplane {
            let p = &self.planes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i;
            }
        }
        self.new_plane(height, picnum, lightlevel, SCREENWIDTH, -1)
    }

    /// A stretch ends the surface in columns start..=stop: if it already has rows there, a new one is made (§6.1).
    pub(super) fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.planes[pl];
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
            let p = &mut self.planes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let (h, pic, l) = (p.height, p.picnum, p.lightlevel);
        self.new_plane(h, pic, l, start, stop)
    }

    /// Draws all surfaces in the order of creation (§6.2, §6.3).
    pub(super) fn draw_planes(&mut self, g: &Game, screen: &mut [u8]) {
        let geo = self.geo();
        for pi in 0..self.lastvisplane {
            let (minx, maxx, picnum, height, lightlevel) = {
                let p = &self.planes[pi];
                (p.minx, p.maxx, p.picnum, p.height, p.lightlevel)
            };
            if minx > maxx {
                continue;
            }
            if picnum == g.skyflatnum {
                // sky: light table 0 always
                let dc = dc!(self);
                let iscale = self.pspriteiscale >> self.detailshift;
                let tex = g.skytexture.max(0) as usize;
                for x in minx..=maxx {
                    let p = &self.planes[pi];
                    let yl = p.top[(x + 1) as usize] as i32;
                    let yh = p.bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22) as i32;
                        let c = self.data.column(tex, angle);
                        draw_column(
                            &dc, &mut self.fuzzpos, screen, x, yl, yh, &self.data.pool, c.start as isize, ColMode::Normal(0),
                            100 * FRACUNIT, iscale,
                        );
                    }
                }
                continue;
            }
            let flat = g.flattranslation.get(picnum as usize).copied().unwrap_or(picnum).max(0) as usize;
            let flat = if (flat + 1) * 4096 <= self.data.flats.len() { flat } else { 0 };
            let planeheight = height.wrapping_sub(self.viewz).wrapping_abs();
            // VARIANT §2
            let light = light_step(lightlevel, self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize;
            {
                let p = &mut self.planes[pi];
                p.top[(maxx + 2) as usize] = 0xff;
                p.top[minx as usize] = 0xff;
            }
            let flatdata = &self.data.flats[flat * 4096..flat * 4096 + 4096];
            let p = &self.planes[pi];
            let zl = &self.zlight[light];
            let fixed = self.fixedcolormap;
            let cms = &self.data.colormaps;
            let mut map_plane = |y: i32, x1: i32, x2: i32| {
                if y < 0 || y >= geo.viewheight || x1 < 0 || x2 >= geo.viewwidth || x2 < x1 {
                    return;
                }
                let distance = fixed_mul(planeheight, self.yslope[y as usize]);
                let length = fixed_mul(distance, self.distscale[x1 as usize]);
                let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
                let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
                let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
                let xstep = fixed_mul(distance, self.basexscale);
                let ystep = fixed_mul(distance, self.baseyscale);
                let cm = match fixed {
                    Some(f) => f,
                    None => zl[((distance as u32) >> 20).min(MAXLIGHTZ as u32 - 1) as usize],
                } as usize;
                draw_span(&geo, screen, y, x1, x2, flatdata, &cms[cm * 256..cm * 256 + 256], xfrac, yfrac, xstep, ystep);
            };
            let spanstart = &mut self.spanstart;
            for x in minx..=maxx + 1 {
                let mut t1 = p.top[x as usize] as i32;
                let mut b1 = p.bottom[x as usize] as i32;
                let mut t2 = p.top[(x + 1) as usize] as i32;
                let mut b2 = p.bottom[(x + 1) as usize] as i32;
                // R_MakeSpans
                while t1 < t2 && t1 <= b1 {
                    map_plane(t1, spanstart[t1 as usize], x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    map_plane(b1, spanstart[b1 as usize], x - 1);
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
        }
    }
}
