//! Sight (chapter 05 §13), and the version 1.2 variant (chapter 16 §16.5.9).
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::maputl::*;
use super::Game;

struct SightCtx {
    sightzstart: Fixed,
    topslope: Fixed,
    bottomslope: Fixed,
    strace: Divline,
    t2x: Fixed,
    t2y: Fixed,
}

fn divline_side(x: Fixed, y: Fixed, nx: Fixed, ny: Fixed, ndx: Fixed, ndy: Fixed) -> i32 {
    if ndx == 0 {
        if x == nx {
            return 2;
        }
        if x <= nx {
            return (ndy > 0) as i32;
        }
        return (ndy < 0) as i32;
    }
    if ndy == 0 {
        if x == ny {
            return 2;
        }
        if y <= ny {
            return (ndx < 0) as i32;
        }
        return (ndx > 0) as i32;
    }
    let dx = x.wrapping_sub(nx);
    let dy = y.wrapping_sub(ny);
    let left = (ndy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(ndx >> FRACBITS);
    if right < left {
        0
    } else if left == right {
        2
    } else {
        1
    }
}

impl Game {
    pub fn check_sight(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let s1 = self.lvl.subsectors[self.mobjs[t1].subsector].sector;
        let s2 = self.lvl.subsectors[self.mobjs[t2].subsector].sector;
        let pnum = s1 * self.lvl.numsectors + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        if self.lvl.rejectmatrix.get(bytenum).copied().unwrap_or(0) & bitnum != 0 {
            return false;
        }
        if self.version == GameVersion::V12 {
            return self.check_sight_12(t1, t2);
        }
        self.validcount += 1;
        let a = &self.mobjs[t1];
        let b = &self.mobjs[t2];
        let sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut ctx = SightCtx {
            sightzstart,
            topslope: b.z.wrapping_add(b.height).wrapping_sub(sightzstart),
            bottomslope: b.z.wrapping_sub(sightzstart),
            strace: Divline { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
        };
        if self.lvl.nodes.is_empty() {
            return self.cross_subsector(0, &mut ctx);
        }
        self.cross_bsp_node((self.lvl.nodes.len() - 1) as u16, &mut ctx)
    }

    fn cross_bsp_node(&mut self, bspnum: u16, ctx: &mut SightCtx) -> bool {
        if bspnum & NF_SUBSECTOR != 0 {
            return self.cross_subsector((bspnum & !NF_SUBSECTOR) as usize, ctx);
        }
        let n = &self.lvl.nodes[bspnum as usize];
        let (nx, ny, ndx, ndy, ch) = (n.x, n.y, n.dx, n.dy, n.children);
        let mut side = divline_side(ctx.strace.x, ctx.strace.y, nx, ny, ndx, ndy);
        if side == 2 {
            side = 0;
        }
        if !self.cross_bsp_node(ch[side as usize], ctx) {
            return false;
        }
        if side == divline_side(ctx.t2x, ctx.t2y, nx, ny, ndx, ndy) {
            return true;
        }
        self.cross_bsp_node(ch[(side ^ 1) as usize], ctx)
    }

    fn cross_subsector(&mut self, num: usize, ctx: &mut SightCtx) -> bool {
        let ss = &self.lvl.subsectors[num];
        let (first, count) = (ss.firstline, ss.numlines);
        for si in first..first + count {
            let seg = &self.lvl.segs[si];
            let li = seg.linedef;
            if self.lvl.lines[li].validcount == self.validcount {
                continue;
            }
            self.lvl.lines[li].validcount = self.validcount;
            let line = &self.lvl.lines[li];
            let v1 = self.lvl.vertexes[line.v1];
            let v2 = self.lvl.vertexes[line.v2];
            let st = ctx.strace;
            let s1 = divline_side(v1.x, v1.y, st.x, st.y, st.dx, st.dy);
            let s2 = divline_side(v2.x, v2.y, st.x, st.y, st.dx, st.dy);
            if s1 == s2 {
                continue;
            }
            let divl = Divline { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(st.x, st.y, divl.x, divl.y, divl.dx, divl.dy);
            let s2 = divline_side(ctx.t2x, ctx.t2y, divl.x, divl.y, divl.dx, divl.dy);
            if s1 == s2 {
                continue;
            }
            if line.backsector.is_none() {
                return false;
            }
            if line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            let front = &self.lvl.sectors[seg.frontsector];
            let back = &self.lvl.sectors[seg.backsector.unwrap()];
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            let opentop = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            let openbottom = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            if openbottom >= opentop {
                return false;
            }
            let frac = intercept_vector(&ctx.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(ctx.sightzstart), frac);
                if slope > ctx.bottomslope {
                    ctx.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(ctx.sightzstart), frac);
                if slope < ctx.topslope {
                    ctx.topslope = slope;
                }
            }
            if ctx.topslope <= ctx.bottomslope {
                return false;
            }
        }
        true
    }

    /// Sight through the blocks, version 1.2 (chapter 16 §16.5.9).
    fn check_sight_12(&mut self, t1: MobjId, t2: MobjId) -> bool {
        let a = self.mobjs[t1].clone();
        let b = self.mobjs[t2].clone();
        let sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut topslope = b.z.wrapping_add(b.height).wrapping_sub(sightzstart);
        let mut bottomslope = b.z.wrapping_sub(sightzstart);
        let mut blocked = false;
        let mut crossings: Vec<(Fixed, usize)> = Vec::new();
        // collect with the trace walk; we reuse path_traverse's walk by collecting lines ourselves
        let (x2, y2) = (b.x, b.y);
        self.path_traverse_collect_lines(a.x, a.y, x2, y2, &mut |g, ld, trace| {
            let line = &g.lvl.lines[ld];
            let v1 = g.lvl.vertexes[line.v1];
            let v2 = g.lvl.vertexes[line.v2];
            let s1 = point_on_divline_side(v1.x, v1.y, trace);
            let s2 = point_on_divline_side(v2.x, v2.y, trace);
            if s1 == s2 {
                return true;
            }
            let dl = g.make_divline(ld);
            let e1 = point_on_divline_side(trace.x, trace.y, &dl);
            let e2 = point_on_divline_side(trace.x.wrapping_add(trace.dx), trace.y.wrapping_add(trace.dy), &dl);
            if e1 == e2 {
                return true;
            }
            if line.backsector.is_none() {
                blocked = true;
                return false;
            }
            let frac = intercept_vector(trace, &dl);
            crossings.push((frac, ld));
            true
        });
        if blocked {
            return false;
        }
        let mut order: Vec<usize> = (0..crossings.len()).filter(|&i| crossings[i].0 <= FRACUNIT).collect();
        order.sort_by_key(|&i| (crossings[i].0, i));
        for i in order {
            let (frac, ld) = crossings[i];
            self.line_opening(ld);
            if self.ms.openrange <= 0 {
                return false;
            }
            let line = &self.lvl.lines[ld];
            let f = &self.lvl.sectors[line.frontsector];
            let bk = &self.lvl.sectors[line.backsector.unwrap()];
            if f.floorheight != bk.floorheight {
                let slope = fixed_div(self.ms.openbottom.wrapping_sub(sightzstart), frac);
                if slope > bottomslope {
                    bottomslope = slope;
                }
            }
            if f.ceilingheight != bk.ceilingheight {
                let slope = fixed_div(self.ms.opentop.wrapping_sub(sightzstart), frac);
                if slope < topslope {
                    topslope = slope;
                }
            }
            if topslope <= bottomslope {
                return false;
            }
        }
        true
    }

    /// Walk of §7.1 that hands each new line of a visited cell to `f`.
    fn path_traverse_collect_lines(&mut self, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed, f: &mut dyn FnMut(&mut Game, usize, &Divline) -> bool) {
        let mut x1 = x1;
        let mut y1 = y1;
        self.validcount += 1;
        if (x1.wrapping_sub(self.lvl.bmaporgx)) & ((MAPBLOCKUNITS << FRACBITS) - 1) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(self.lvl.bmaporgy)) & ((MAPBLOCKUNITS << FRACBITS) - 1) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        let trace = Divline { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let x1 = x1.wrapping_sub(self.lvl.bmaporgx);
        let y1 = y1.wrapping_sub(self.lvl.bmaporgy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        let x2 = x2.wrapping_sub(self.lvl.bmaporgx);
        let y2 = y2.wrapping_sub(self.lvl.bmaporgy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, partial, ystep) = if xt2 > xt1 {
            (1, FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1)), fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs()))
        } else if xt2 < xt1 {
            (-1, (x1 >> 7) & (FRACUNIT - 1), fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs()))
        } else {
            (0, FRACUNIT, 256 * FRACUNIT)
        };
        let mut yintercept = (y1 >> 7).wrapping_add(fixed_mul(partial, ystep));
        let (mapystep, partial, xstep) = if yt2 > yt1 {
            (1, FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1)), fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs()))
        } else if yt2 < yt1 {
            (-1, (y1 >> 7) & (FRACUNIT - 1), fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs()))
        } else {
            (0, FRACUNIT, 256 * FRACUNIT)
        };
        let mut xintercept = (x1 >> 7).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if !self.block_lines_iterator(mapx, mapy, &mut |g, l| f(g, l, &trace)) {
                return;
            }
            if mapx == xt2 && mapy == yt2 {
                break;
            }
            if (yintercept >> FRACBITS) == mapy {
                yintercept = yintercept.wrapping_add(ystep);
                mapx += mapxstep;
            } else if (xintercept >> FRACBITS) == mapx {
                xintercept = xintercept.wrapping_add(xstep);
                mapy += mapystep;
            }
        }
    }
}
