//! Geometry helpers, blockmap iteration, path traversal (spec chapter 05).
use crate::fixed::*;
use crate::game::*;
use crate::level::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LineFn {
    CheckLine,
    AddLineIntercepts,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThingFn {
    CheckThing,
    StompThing,
    AddThingIntercepts,
    RadiusAttack,
    ChangeSector,
    VileCheck,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TravFn {
    Slide,
    Aim,
    Shoot,
    Use,
}

pub const PT_ADDLINES: i32 = 1;
pub const PT_ADDTHINGS: i32 = 2;
pub const PT_EARLYOUT: i32 = 4;

impl Game {
    pub fn p_point_on_line_side(&self, x: i32, y: i32, li: usize) -> i32 {
        let line = &self.lv.lines[li];
        let v1 = self.lv.vertexes[line.v1];
        if line.dx == 0 {
            if x <= v1.x {
                return (line.dy > 0) as i32;
            }
            return (line.dy < 0) as i32;
        }
        if line.dy == 0 {
            if y <= v1.y {
                return (line.dx < 0) as i32;
            }
            return (line.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(v1.x);
        let dy = y.wrapping_sub(v1.y);
        let left = fixed_mul(line.dy >> FRACBITS, dx);
        let right = fixed_mul(dy, line.dx >> FRACBITS);
        if right < left {
            0
        } else {
            1
        }
    }

    pub fn p_box_on_line_side(&self, tmbox: &[i32; 4], li: usize) -> i32 {
        let ld = &self.lv.lines[li];
        let v1 = self.lv.vertexes[ld.v1];
        let (mut p1, mut p2);
        match ld.slopetype {
            ST_HORIZONTAL => {
                p1 = (tmbox[BOXTOP] > v1.y) as i32;
                p2 = (tmbox[BOXBOTTOM] > v1.y) as i32;
                if ld.dx < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            ST_VERTICAL => {
                p1 = (tmbox[BOXRIGHT] < v1.x) as i32;
                p2 = (tmbox[BOXLEFT] < v1.x) as i32;
                if ld.dy < 0 {
                    p1 ^= 1;
                    p2 ^= 1;
                }
            }
            ST_POSITIVE => {
                p1 = self.p_point_on_line_side(tmbox[BOXLEFT], tmbox[BOXTOP], li);
                p2 = self.p_point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], li);
            }
            _ => {
                p1 = self.p_point_on_line_side(tmbox[BOXRIGHT], tmbox[BOXTOP], li);
                p2 = self.p_point_on_line_side(tmbox[BOXLEFT], tmbox[BOXBOTTOM], li);
            }
        }
        if p1 == p2 {
            p1
        } else {
            -1
        }
    }

    pub fn p_line_opening(&mut self, li: usize) {
        let line = &self.lv.lines[li];
        if line.sidenum[1] == -1 {
            self.openrange = 0;
            return;
        }
        let front = &self.lv.sectors[line.frontsector.unwrap()];
        let back = &self.lv.sectors[line.backsector.unwrap()];
        self.opentop = front.ceilingheight.min(back.ceilingheight);
        if front.floorheight > back.floorheight {
            self.openbottom = front.floorheight;
            self.lowfloor = back.floorheight;
        } else {
            self.openbottom = back.floorheight;
            self.lowfloor = front.floorheight;
        }
        self.openrange = self.opentop.wrapping_sub(self.openbottom);
    }

    // ---------------- links ----------------
    pub fn p_unset_thing_position(&mut self, t: usize) {
        let m = self.mobjs[t].clone();
        if m.flags & MF_NOSECTOR == 0 {
            if let Some(n) = m.snext {
                self.mobjs[n].sprev = m.sprev;
            }
            if let Some(p) = m.sprev {
                self.mobjs[p].snext = m.snext;
            } else {
                let sec = self.lv.subsectors[m.subsector].sector;
                self.lv.sectors[sec].thinglist = m.snext;
            }
        }
        if m.flags & MF_NOBLOCKMAP == 0 {
            if let Some(n) = m.bnext {
                self.mobjs[n].bprev = m.bprev;
            }
            if let Some(p) = m.bprev {
                self.mobjs[p].bnext = m.bnext;
            } else {
                let bx = m.x.wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
                let by = m.y.wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
                if bx >= 0 && by >= 0 && bx < self.lv.bmapwidth && by < self.lv.bmapheight {
                    self.lv.blocklinks[(by * self.lv.bmapwidth + bx) as usize] = m.bnext;
                }
            }
        }
    }

    pub fn p_set_thing_position(&mut self, t: usize) {
        let (x, y, flags) = (self.mobjs[t].x, self.mobjs[t].y, self.mobjs[t].flags);
        let ss = self.lv.point_in_subsector(x, y);
        self.mobjs[t].subsector = ss;
        if flags & MF_NOSECTOR == 0 {
            let sec = self.lv.subsectors[ss].sector;
            let head = self.lv.sectors[sec].thinglist;
            self.mobjs[t].sprev = None;
            self.mobjs[t].snext = head;
            if let Some(h) = head {
                self.mobjs[h].sprev = Some(t);
            }
            self.lv.sectors[sec].thinglist = Some(t);
        }
        if flags & MF_NOBLOCKMAP == 0 {
            let bx = x.wrapping_sub(self.lv.bmaporgx) >> MAPBLOCKSHIFT;
            let by = y.wrapping_sub(self.lv.bmaporgy) >> MAPBLOCKSHIFT;
            if bx >= 0 && by >= 0 && bx < self.lv.bmapwidth && by < self.lv.bmapheight {
                let idx = (by * self.lv.bmapwidth + bx) as usize;
                let head = self.lv.blocklinks[idx];
                self.mobjs[t].bprev = None;
                self.mobjs[t].bnext = head;
                if let Some(h) = head {
                    self.mobjs[h].bprev = Some(t);
                }
                self.lv.blocklinks[idx] = Some(t);
            } else {
                self.mobjs[t].bnext = None;
                self.mobjs[t].bprev = None;
            }
        }
    }

    // ---------------- iterators ----------------
    pub fn p_block_lines_iterator(&mut self, x: i32, y: i32, f: LineFn) -> bool {
        if x < 0 || y < 0 || x >= self.lv.bmapwidth || y >= self.lv.bmapheight {
            return true;
        }
        let offset = self.lv.blockmaplump[4 + (y * self.lv.bmapwidth + x) as usize] as i32;
        let mut list = offset as usize;
        loop {
            let ln = self.lv.blockmaplump[list];
            if ln == -1 {
                break;
            }
            list += 1;
            let ld = ln as i32 as usize;
            if self.lv.lines[ld].validcount == self.validcount {
                continue;
            }
            self.lv.lines[ld].validcount = self.validcount;
            let r = match f {
                LineFn::CheckLine => self.pit_check_line(ld),
                LineFn::AddLineIntercepts => self.pit_add_line_intercepts(ld),
            };
            if !r {
                return false;
            }
        }
        true
    }

    pub fn p_block_things_iterator(&mut self, x: i32, y: i32, f: ThingFn) -> bool {
        if x < 0 || y < 0 || x >= self.lv.bmapwidth || y >= self.lv.bmapheight {
            return true;
        }
        let mut mo = self.lv.blocklinks[(y * self.lv.bmapwidth + x) as usize];
        while let Some(m) = mo {
            let r = match f {
                ThingFn::CheckThing => self.pit_check_thing(m),
                ThingFn::StompThing => self.pit_stomp_thing(m),
                ThingFn::AddThingIntercepts => self.pit_add_thing_intercepts(m),
                ThingFn::RadiusAttack => self.pit_radius_attack(m),
                ThingFn::ChangeSector => self.pit_change_sector(m),
                ThingFn::VileCheck => self.pit_vile_check(m),
            };
            if !r {
                return false;
            }
            mo = self.mobjs[m].bnext;
        }
        true
    }

    // ---------------- divlines & intercepts ----------------
    pub fn p_point_on_divline_side(x: i32, y: i32, line: &DivLine) -> i32 {
        if line.dx == 0 {
            if x <= line.x {
                return (line.dy > 0) as i32;
            }
            return (line.dy < 0) as i32;
        }
        if line.dy == 0 {
            if y <= line.y {
                return (line.dx < 0) as i32;
            }
            return (line.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(line.x);
        let dy = y.wrapping_sub(line.y);
        if ((line.dy ^ line.dx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
            if ((line.dy ^ dx) as u32) & 0x8000_0000 != 0 {
                return 1;
            }
            return 0;
        }
        let left = fixed_mul(line.dy >> 8, dx >> 8);
        let right = fixed_mul(dy >> 8, line.dx >> 8);
        if right < left {
            0
        } else {
            1
        }
    }

    pub fn p_intercept_vector(v2: &DivLine, v1: &DivLine) -> i32 {
        let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
        if den == 0 {
            return 0;
        }
        let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy).wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
        fixed_div(num, den)
    }

    fn store_intercept(&mut self, ic: Intercept) {
        let n = self.intercepts.len();
        self.intercepts.push(ic);
        if n > 128 {
            let loc = (n - 129) * 12;
            self.intercepts_overrun_write(loc, ic.frac);
            self.intercepts_overrun_write(loc + 4, ic.isaline as i32);
        }
    }

    fn intercepts_overrun_write(&mut self, loc: usize, value: i32) {
        // region table (chapter 05 quirk 7)
        const REG: [(usize, u8); 22] = [
            (4, 0), (4, 0), (4, 0), (4, 1), (4, 2), (4, 3), (4, 4), (4, 0), (120, 0), (8, 0), (4, 5),
            (4, 0), (4, 0), (4, 0), (40, 6), (4, 0), (4, 7), (4, 0), (4, 8), (4, 9), (4, 0), (4, 10),
        ];
        let mut offset = 0;
        for &(len, tgt) in REG.iter() {
            if offset + len > loc {
                match tgt {
                    1 => self.lowfloor = value,
                    2 => self.openbottom = value,
                    3 => self.opentop = value,
                    4 => self.openrange = value,
                    5 => self.bulletslope = value,
                    6 => {
                        let i = (loc - offset) / 2;
                        let set = |g: &mut Game, k: usize, v: i16| {
                            if k < 20 {
                                let t = &mut g.playerstarts[k / 5];
                                match k % 5 {
                                    0 => t.x = v,
                                    1 => t.y = v,
                                    2 => t.angle = v,
                                    3 => t.type_ = v,
                                    _ => t.options = v,
                                }
                            }
                        };
                        set(self, i, (value & 0xffff) as i16);
                        set(self, i + 1, ((value >> 16) & 0xffff) as i16);
                    }
                    7 => self.lv.bmapwidth = value,
                    8 => self.lv.bmaporgx = value,
                    9 => self.lv.bmaporgy = value,
                    10 => self.lv.bmapheight = value,
                    _ => {}
                }
                return;
            }
            offset += len;
        }
    }

    pub fn pit_add_line_intercepts(&mut self, ld: usize) -> bool {
        let tr = self.trace;
        let line = self.lv.lines[ld];
        let v1 = self.lv.vertexes[line.v1];
        let v2 = self.lv.vertexes[line.v2];
        let (s1, s2);
        if tr.dx > 16 * FRACUNIT || tr.dy > 16 * FRACUNIT || tr.dx < -16 * FRACUNIT || tr.dy < -16 * FRACUNIT {
            s1 = Self::p_point_on_divline_side(v1.x, v1.y, &tr);
            s2 = Self::p_point_on_divline_side(v2.x, v2.y, &tr);
        } else {
            s1 = self.p_point_on_line_side(tr.x, tr.y, ld);
            s2 = self.p_point_on_line_side(tr.x.wrapping_add(tr.dx), tr.y.wrapping_add(tr.dy), ld);
        }
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: v1.x, y: v1.y, dx: line.dx, dy: line.dy };
        let frac = Self::p_intercept_vector(&tr, &dl);
        if frac < 0 {
            return true;
        }
        if self.earlyout && frac < FRACUNIT && line.backsector.is_none() {
            return false;
        }
        self.store_intercept(Intercept { frac, isaline: true, line: ld, thing: 0 });
        true
    }

    pub fn pit_add_thing_intercepts(&mut self, t: usize) -> bool {
        let tr = self.trace;
        let m = &self.mobjs[t];
        let r = m.radius;
        let tracepositive = (tr.dx ^ tr.dy) > 0;
        let (x1, y1, x2, y2);
        if tracepositive {
            x1 = m.x.wrapping_sub(r);
            y1 = m.y.wrapping_add(r);
            x2 = m.x.wrapping_add(r);
            y2 = m.y.wrapping_sub(r);
        } else {
            x1 = m.x.wrapping_sub(r);
            y1 = m.y.wrapping_sub(r);
            x2 = m.x.wrapping_add(r);
            y2 = m.y.wrapping_add(r);
        }
        let s1 = Self::p_point_on_divline_side(x1, y1, &tr);
        let s2 = Self::p_point_on_divline_side(x2, y2, &tr);
        if s1 == s2 {
            return true;
        }
        let dl = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        let frac = Self::p_intercept_vector(&tr, &dl);
        if frac < 0 {
            return true;
        }
        self.store_intercept(Intercept { frac, isaline: false, line: 0, thing: t });
        true
    }

    pub fn p_traverse_intercepts(&mut self, f: TravFn, maxfrac: i32) -> bool {
        let count = self.intercepts.len();
        for _ in 0..count {
            let mut dist = MAXINT;
            let mut sel = 0;
            for (i, sc) in self.intercepts.iter().enumerate() {
                if sc.frac < dist {
                    dist = sc.frac;
                    sel = i;
                }
            }
            if dist > maxfrac {
                return true;
            }
            let ic = self.intercepts[sel];
            let r = match f {
                TravFn::Slide => self.ptr_slide_traverse(&ic),
                TravFn::Aim => self.ptr_aim_traverse(&ic),
                TravFn::Shoot => self.ptr_shoot_traverse(&ic),
                TravFn::Use => self.ptr_use_traverse(&ic),
            };
            if !r {
                return false;
            }
            self.intercepts[sel].frac = MAXINT;
        }
        true
    }

    pub fn p_path_traverse(&mut self, x1: i32, y1: i32, x2: i32, y2: i32, flags: i32, trav: TravFn) -> bool {
        let (mut x1, mut y1, mut x2, mut y2) = (x1, y1, x2, y2);
        self.earlyout = flags & PT_EARLYOUT != 0;
        self.validcount += 1;
        self.intercepts.clear();
        let (ox, oy) = (self.lv.bmaporgx, self.lv.bmaporgy);
        if (x1.wrapping_sub(ox) & (128 * FRACUNIT - 1)) == 0 {
            x1 = x1.wrapping_add(FRACUNIT);
        }
        if (y1.wrapping_sub(oy) & (128 * FRACUNIT - 1)) == 0 {
            y1 = y1.wrapping_add(FRACUNIT);
        }
        self.trace = DivLine { x: x1, y: y1, dx: x2.wrapping_sub(x1), dy: y2.wrapping_sub(y1) };
        x1 = x1.wrapping_sub(ox);
        y1 = y1.wrapping_sub(oy);
        let xt1 = x1 >> MAPBLOCKSHIFT;
        let yt1 = y1 >> MAPBLOCKSHIFT;
        x2 = x2.wrapping_sub(ox);
        y2 = y2.wrapping_sub(oy);
        let xt2 = x2 >> MAPBLOCKSHIFT;
        let yt2 = y2 >> MAPBLOCKSHIFT;
        let (mapxstep, mapystep);
        let mut partial;
        let ystep;
        let xstep;
        if xt2 > xt1 {
            mapxstep = 1;
            partial = FRACUNIT - ((x1 >> 7) & (FRACUNIT - 1));
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else if xt2 < xt1 {
            mapxstep = -1;
            partial = (x1 >> 7) & (FRACUNIT - 1);
            ystep = fixed_div(y2.wrapping_sub(y1), x2.wrapping_sub(x1).wrapping_abs());
        } else {
            mapxstep = 0;
            partial = FRACUNIT;
            ystep = 256 * FRACUNIT;
        }
        let mut yintercept = (y1 >> 7).wrapping_add(fixed_mul(partial, ystep));
        if yt2 > yt1 {
            mapystep = 1;
            partial = FRACUNIT - ((y1 >> 7) & (FRACUNIT - 1));
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else if yt2 < yt1 {
            mapystep = -1;
            partial = (y1 >> 7) & (FRACUNIT - 1);
            xstep = fixed_div(x2.wrapping_sub(x1), y2.wrapping_sub(y1).wrapping_abs());
        } else {
            mapystep = 0;
            partial = FRACUNIT;
            xstep = 256 * FRACUNIT;
        }
        let mut xintercept = (x1 >> 7).wrapping_add(fixed_mul(partial, xstep));
        let mut mapx = xt1;
        let mut mapy = yt1;
        for _ in 0..64 {
            if flags & PT_ADDLINES != 0 && !self.p_block_lines_iterator(mapx, mapy, LineFn::AddLineIntercepts) {
                return false;
            }
            if flags & PT_ADDTHINGS != 0 && !self.p_block_things_iterator(mapx, mapy, ThingFn::AddThingIntercepts) {
                return false;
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
        self.p_traverse_intercepts(trav, FRACUNIT)
    }
}
