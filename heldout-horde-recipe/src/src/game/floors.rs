//! Moving planes, floors, stairs, donut (chapter 08 §5.1, §6).
use super::fixed::*;
use super::level::*;
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlaneResult {
    Ok,
    Crushed,
    PastDest,
}

pub const FLOORSPEED: Fixed = FRACUNIT;

impl Game {
    /// §5.1. `which` 0 floor, 1 ceiling.
    pub fn move_plane(&mut self, s: usize, speed: Fixed, dest: Fixed, crush: i32, which: i32, direction: i32) -> PlaneResult {
        let crunch = crush != 0;
        let get = |g: &Game| if which == 0 { g.lvl.sectors[s].floorheight } else { g.lvl.sectors[s].ceilingheight };
        let set = |g: &mut Game, v: Fixed| {
            if which == 0 {
                g.lvl.sectors[s].floorheight = v
            } else {
                g.lvl.sectors[s].ceilingheight = v
            }
        };
        let cur = get(self);
        if direction == -1 {
            if cur.wrapping_sub(speed) < dest {
                set(self, dest);
                if self.change_sector(s, crunch) {
                    set(self, cur);
                    self.change_sector(s, crunch);
                }
                return PlaneResult::PastDest;
            }
            set(self, cur.wrapping_sub(speed));
            if self.change_sector(s, crunch) {
                if which == 1 && crush == 1 {
                    return PlaneResult::Crushed;
                }
                set(self, cur);
                self.change_sector(s, crunch);
                return PlaneResult::Crushed;
            }
        } else if direction == 1 {
            if cur.wrapping_add(speed) > dest {
                set(self, dest);
                if self.change_sector(s, crunch) {
                    set(self, cur);
                    self.change_sector(s, crunch);
                }
                return PlaneResult::PastDest;
            }
            set(self, cur.wrapping_add(speed));
            if self.change_sector(s, crunch) {
                if which == 1 {
                    return PlaneResult::Ok;
                }
                if crush == 1 {
                    return PlaneResult::Crushed;
                }
                set(self, cur);
                self.change_sector(s, crunch);
                return PlaneResult::Crushed;
            }
        }
        PlaneResult::Ok
    }

    pub fn t_move_floor(&mut self, id: usize) {
        let Some(Mover::Floor(f)) = self.lvl.movers[id].clone() else { return };
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 {
            self.sec_sound(f.sector, "stnmov");
        }
        if res == PlaneResult::PastDest {
            // re-read: values may have been changed by a direct door use in between (they can't within this call)
            let f = match self.lvl.movers[id].clone() {
                Some(Mover::Floor(f)) => f,
                _ => f,
            };
            self.lvl.sectors[f.sector].specialdata = None;
            if f.direction == 1 && f.type_ == 11 || f.direction == -1 && f.type_ == 6 {
                self.lvl.sectors[f.sector].special = f.newspecial;
                self.lvl.sectors[f.sector].floorpic = f.texture;
            }
            self.remove_mover(id);
            if self.version != Version::V12 {
                self.sec_sound(f.sector, "pstop");
            }
        }
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, type_: i32) -> bool {
        self.ev_do_floor_impl(tag, None, type_)
    }

    pub fn ev_do_floor(&mut self, li: usize, type_: i32) -> bool {
        let tag = self.lvl.lines[li].tag;
        self.ev_do_floor_impl(tag, Some(li), type_)
    }

    fn line_at(&self, s: usize, i: usize) -> Option<usize> {
        let idx = self.lvl.sectors[s].lines_start + i;
        self.lvl.sector_lines.get(idx).copied()
    }

    fn ev_do_floor_impl(&mut self, tag: i32, li: Option<usize>, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.lvl.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut f = Floor { type_, sector: s, crush: 0, speed: FLOORSPEED, ..Default::default() };
            let sec = self.lvl.sectors[s].clone();
            match type_ {
                0 => {
                    f.direction = -1;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                }
                1 => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                }
                2 => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                    if self.version == Version::V12 || f.floordestheight != sec.floorheight {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                3 | 9 => {
                    if type_ == 9 {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(s);
                    if f.floordestheight > sec.ceilingheight {
                        f.floordestheight = sec.ceilingheight;
                    }
                    if type_ == 9 {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                10 => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(s, sec.floorheight);
                }
                4 => {
                    f.direction = 1;
                    f.floordestheight = self.find_next_highest_floor(s, sec.floorheight);
                }
                7 => {
                    f.direction = 1;
                    f.floordestheight = sec.floorheight.wrapping_add(24 * FRACUNIT);
                }
                12 => {
                    f.direction = 1;
                    f.floordestheight = sec.floorheight.wrapping_add(512 * FRACUNIT);
                }
                8 => {
                    f.direction = 1;
                    f.floordestheight = sec.floorheight.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = li {
                        let fs = self.lvl.lines[l].frontsector;
                        self.lvl.sectors[s].floorpic = self.lvl.sectors[fs].floorpic;
                        self.lvl.sectors[s].special = self.lvl.sectors[fs].special;
                    }
                }
                5 => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    for &l in self.lvl.sector_lines(s) {
                        let line = &self.lvl.lines[l];
                        if line.flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        for side in 0..2 {
                            let sn = line.sidenum[side];
                            if sn < 0 {
                                continue;
                            }
                            let bt = self.lvl.sides[sn as usize].bottomtexture;
                            if bt >= 0 {
                                let h = self.textures.get(bt as usize).map(|t| t.height << FRACBITS).unwrap_or(0);
                                if h < minsize {
                                    minsize = h;
                                }
                            }
                        }
                    }
                    f.floordestheight = sec.floorheight.wrapping_add(minsize);
                }
                6 => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                    f.texture = sec.floorpic;
                    let mut cur = s;
                    let mut i = 0usize;
                    if self.version == Version::V12 {
                        for &l in self.lvl.sector_lines(s) {
                            let line = &self.lvl.lines[l];
                            if line.flags & ML_TWOSIDED == 0 {
                                continue;
                            }
                            let other = if line.frontsector == s { line.backsector } else { Some(line.frontsector) };
                            if let Some(o) = other {
                                f.texture = self.lvl.sectors[o].floorpic;
                                f.newspecial = self.lvl.sectors[o].special;
                            }
                            break;
                        }
                    } else {
                        while i < self.lvl.sectors[cur].linecount {
                            let Some(l) = self.line_at(s, i) else { break };
                            i += 1;
                            let line = self.lvl.lines[l].clone();
                            if line.flags & ML_TWOSIDED == 0 {
                                continue;
                            }
                            let s0 = self.lvl.sides[line.sidenum[0] as usize].sector;
                            let other = if s0 == s {
                                if line.sidenum[1] < 0 {
                                    continue;
                                }
                                self.lvl.sides[line.sidenum[1] as usize].sector
                            } else {
                                s0
                            };
                            cur = other;
                            if self.lvl.sectors[other].floorheight == f.floordestheight {
                                f.texture = self.lvl.sectors[other].floorpic;
                                f.newspecial = self.lvl.sectors[other].special;
                                break;
                            }
                        }
                    }
                }
                _ => {}
            }
            let id = self.add_mover(Mover::Floor(f));
            self.lvl.sectors[s].specialdata = Some(id);
        }
        rtn
    }

    /// §6.3
    pub fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut s = secnum as usize;
            if self.lvl.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.lvl.sectors[s].floorheight.wrapping_add(stairsize);
            let f = Floor { type_: 0, crush: 10, sector: s, direction: 1, speed, floordestheight: height, ..Default::default() };
            let id = self.add_mover(Mover::Floor(f));
            self.lvl.sectors[s].specialdata = Some(id);
            let texture = self.lvl.sectors[s].floorpic;
            loop {
                let mut ok = false;
                let lines: Vec<usize> = self.lvl.sector_lines(s).to_vec();
                for l in lines {
                    let line = &self.lvl.lines[l];
                    if line.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if line.frontsector != s {
                        continue;
                    }
                    let Some(tsec) = line.backsector else { continue };
                    if self.lvl.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.lvl.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    s = tsec;
                    secnum = tsec as i32;
                    let f = Floor { type_: 0, crush: 10, sector: s, direction: 1, speed, floordestheight: height, ..Default::default() };
                    let id = self.add_mover(Mover::Floor(f));
                    self.lvl.sectors[s].specialdata = Some(id);
                    ok = true;
                    break;
                }
                if !ok {
                    break;
                }
            }
        }
        rtn
    }

    /// §6.4
    pub fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.lvl.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let Some(first) = self.lvl.sector_lines(s1).first().copied() else { break };
            let Some(s2) = self.get_next_sector(first, s1) else { break };
            let lines: Vec<usize> = self.lvl.sector_lines(s2).to_vec();
            for l in lines {
                let back = self.lvl.lines[l].backsector;
                if back == Some(s1) {
                    continue;
                }
                let (dest, pic) = match back {
                    Some(s3) => (self.lvl.sectors[s3].floorheight, self.lvl.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let ring = Floor { type_: 11, crush: 0, direction: 1, sector: s2, speed: FLOORSPEED / 2, texture: pic, newspecial: 0, floordestheight: dest };
                let id = self.add_mover(Mover::Floor(ring));
                self.lvl.sectors[s2].specialdata = Some(id);
                let hole = Floor { type_: 0, crush: 0, direction: -1, sector: s1, speed: FLOORSPEED / 2, floordestheight: dest, ..Default::default() };
                let id = self.add_mover(Mover::Floor(hole));
                self.lvl.sectors[s1].specialdata = Some(id);
                break;
            }
        }
        rtn
    }
}
