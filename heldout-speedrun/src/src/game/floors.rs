//! Floors, stairs and the donut (chapter 08 §6).
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::sound::sfx;
use super::spec::*;
use super::Game;

pub const FLOORSPEED: Fixed = FRACUNIT;
/// The crushing value a stair step is left with (chapter 13 rule 26).
pub const STAIRS_CRUSH: i32 = 10;

impl Game {
    pub(crate) fn t_move_floor(&mut self, ti: usize, f: Floor) {
        let sec = f.sector;
        let res = self.move_plane(sec, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 {
            self.start_sector_sound(sec, sfx("stnmov"));
        }
        if res == RES_PASTDEST {
            self.lvl.sectors[sec].specialdata = None;
            if f.direction == 1 {
                if f.ty == floor::DONUT_RAISE {
                    self.lvl.sectors[sec].special = f.newspecial;
                    self.lvl.sectors[sec].floorpic = f.texture;
                }
            } else if f.direction == -1 && f.ty == floor::LOWER_AND_CHANGE {
                self.lvl.sectors[sec].special = f.newspecial;
                self.lvl.sectors[sec].floorpic = f.texture;
            }
            self.remove_thinker(ti);
            if self.version != GameVersion::V12 {
                self.start_sector_sound(sec, sfx("pstop"));
            }
            return;
        }
        // The floor may have been changed through another rule (direct doors);
        // keep what is stored there unless it is gone.
        let _ = f;
    }

    /// Line i of sector `sec`'s list, running into the following lists.
    fn line_of(&self, sec: usize, i: usize) -> Option<usize> {
        let k = self.lvl.sectors[sec].lines_start + i;
        self.lvl.sector_lines.get(k).copied()
    }

    /// EV_DoFloor on the sectors with `tag`.
    pub fn ev_do_floor(&mut self, line: Option<usize>, tag: i32, ty: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.sector_busy(s) {
                continue;
            }
            rtn = true;
            let ti = self.add_thinker(Thinker::Removed);
            self.lvl.sectors[s].specialdata = Some(ti);
            let mut f = Floor { ty, sector: s, crush: 0, ..Default::default() };
            let own = self.lvl.sectors[s].floorheight;
            match ty {
                floor::LOWER_FLOOR => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                }
                floor::LOWER_FLOOR_TO_LOWEST => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                }
                floor::TURBO_LOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                    if self.version == GameVersion::V12 || f.floordestheight != own {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                floor::RAISE_FLOOR_CRUSH | floor::RAISE_FLOOR => {
                    if ty == floor::RAISE_FLOOR_CRUSH {
                        f.crush = 1;
                    }
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(s);
                    let c = self.lvl.sectors[s].ceilingheight;
                    if f.floordestheight > c {
                        f.floordestheight = c;
                    }
                    if ty == floor::RAISE_FLOOR_CRUSH {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                floor::RAISE_FLOOR_TURBO => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(s, own);
                }
                floor::RAISE_FLOOR_TO_NEAREST => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_next_highest_floor(s, own);
                }
                floor::RAISE_FLOOR_24 => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = own.wrapping_add(24 * FRACUNIT);
                }
                floor::RAISE_FLOOR_512 => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = own.wrapping_add(512 * FRACUNIT);
                }
                floor::RAISE_FLOOR_24_AND_CHANGE => {
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = own.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.lvl.lines[l].frontsector;
                        self.lvl.sectors[s].floorpic = self.lvl.sectors[fs].floorpic;
                        self.lvl.sectors[s].special = self.lvl.sectors[fs].special;
                    }
                }
                floor::RAISE_TO_TEXTURE => {
                    let mut minsize = MAXINT;
                    f.direction = 1;
                    f.speed = FLOORSPEED;
                    for i in 0..self.lvl.sectors[s].linecount {
                        let l = self.lvl.sector_line(s, i);
                        if self.lvl.lines[l].flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        for side in 0..2 {
                            let sn = self.lvl.lines[l].sidenum[side];
                            if sn < 0 {
                                continue;
                            }
                            let bt = self.lvl.sides[sn as usize].bottomtexture;
                            if bt >= 0 {
                                let h = self.tex.height(bt) << FRACBITS;
                                if h < minsize {
                                    minsize = h;
                                }
                            }
                        }
                    }
                    f.floordestheight = own.wrapping_add(minsize);
                }
                floor::LOWER_AND_CHANGE => {
                    f.direction = -1;
                    f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                    f.texture = self.lvl.sectors[s].floorpic;
                    // The count of lines comes from the sector last looked at.
                    let mut count = self.lvl.sectors[s].linecount;
                    let mut i = 0;
                    while i < count {
                        let l = match self.line_of(s, i) {
                            Some(l) => l,
                            None => break,
                        };
                        if self.lvl.lines[l].flags & ML_TWOSIDED != 0 {
                            let other = if self.lvl.lines[l].frontsector == s {
                                self.lvl.lines[l].backsector
                            } else {
                                Some(self.lvl.lines[l].frontsector)
                            };
                            if let Some(o) = other {
                                count = self.lvl.sectors[o].linecount;
                                if self.version == GameVersion::V12 || self.lvl.sectors[o].floorheight == f.floordestheight {
                                    f.texture = self.lvl.sectors[o].floorpic;
                                    f.newspecial = self.lvl.sectors[o].special;
                                    break;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            self.thinkers[ti] = Thinker::Floor(f);
        }
        rtn
    }

    /// EV_BuildStairs: `turbo` for the fast stairs.
    pub fn ev_build_stairs(&mut self, line: usize, turbo: bool) -> bool {
        let tag = self.lvl.lines[line].tag;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut s = secnum as usize;
            if self.sector_busy(s) {
                continue;
            }
            rtn = true;
            let mut height = self.lvl.sectors[s].floorheight.wrapping_add(stairsize);
            let f = Floor {
                ty: floor::LOWER_FLOOR,
                crush: STAIRS_CRUSH,
                sector: s,
                direction: 1,
                speed,
                floordestheight: height,
                ..Default::default()
            };
            let ti = self.add_thinker(Thinker::Floor(f));
            self.lvl.sectors[s].specialdata = Some(ti);
            let texture = self.lvl.sectors[s].floorpic;
            loop {
                let mut ok = false;
                for i in 0..self.lvl.sectors[s].linecount {
                    let l = self.lvl.sector_line(s, i);
                    let ld = &self.lvl.lines[l];
                    if ld.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if ld.frontsector != s {
                        continue;
                    }
                    let t = match ld.backsector {
                        Some(t) => t,
                        None => continue,
                    };
                    if self.lvl.sectors[t].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.sector_busy(t) {
                        continue;
                    }
                    s = t;
                    secnum = t as i32;
                    let f = Floor {
                        ty: floor::LOWER_FLOOR,
                        crush: STAIRS_CRUSH,
                        sector: s,
                        direction: 1,
                        speed,
                        floordestheight: height,
                        ..Default::default()
                    };
                    let ti = self.add_thinker(Thinker::Floor(f));
                    self.lvl.sectors[s].specialdata = Some(ti);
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

    /// EV_DoDonut (§6.4).
    pub fn ev_do_donut(&mut self, line: usize) -> bool {
        let tag = self.lvl.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.sector_busy(s1) {
                continue;
            }
            rtn = true;
            if self.lvl.sectors[s1].linecount == 0 {
                break;
            }
            let first = self.lvl.sector_line(s1, 0);
            let s2 = match self.get_next_sector(first, s1) {
                Some(s) => s,
                None => break,
            };
            for i in 0..self.lvl.sectors[s2].linecount {
                let l = self.lvl.sector_line(s2, i);
                let s3 = self.lvl.lines[l].backsector;
                if s3 == Some(s1) {
                    continue;
                }
                let (h, pic) = match s3 {
                    Some(m) => (self.lvl.sectors[m].floorheight, self.lvl.sectors[m].floorpic),
                    None => (0, 22),
                };
                let ring = Floor {
                    ty: floor::DONUT_RAISE,
                    crush: 0,
                    direction: 1,
                    sector: s2,
                    speed: FLOORSPEED / 2,
                    texture: pic,
                    newspecial: 0,
                    floordestheight: h,
                };
                let ti = self.add_thinker(Thinker::Floor(ring));
                self.lvl.sectors[s2].specialdata = Some(ti);
                let hole = Floor {
                    ty: floor::LOWER_FLOOR,
                    crush: 0,
                    direction: -1,
                    sector: s1,
                    speed: FLOORSPEED / 2,
                    floordestheight: h,
                    ..Default::default()
                };
                let ti = self.add_thinker(Thinker::Floor(hole));
                self.lvl.sectors[s1].specialdata = Some(ti);
                break;
            }
        }
        rtn
    }
}
