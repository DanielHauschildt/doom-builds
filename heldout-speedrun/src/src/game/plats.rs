//! Lifts (chapter 08 §8).
use super::defs::*;
use super::fixed::*;
use super::sound::sfx;
use super::spec::*;
use super::Game;

pub const PLATSPEED: Fixed = FRACUNIT;
pub const PLATWAIT: i32 = 3;

pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_IN_STASIS: i32 = 3;

impl Game {
    pub(crate) fn t_plat_raise(&mut self, ti: usize, mut p: Plat) {
        let sec = p.sector;
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, 0, 1);
                if (p.ty == plat::RAISE_AND_CHANGE || p.ty == plat::RAISE_TO_NEAREST_AND_CHANGE) && self.leveltime & 7 == 0 {
                    self.start_sector_sound(sec, sfx("stnmov"));
                }
                if res == RES_CRUSHED && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PLAT_DOWN;
                    self.start_sector_sound(sec, sfx("pstart"));
                } else if res == RES_PASTDEST {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.start_sector_sound(sec, sfx("pstop"));
                    match p.ty {
                        plat::BLAZE_DWUS | plat::DOWN_WAIT_UP_STAY | plat::RAISE_AND_CHANGE => self.remove_active_plat(ti),
                        plat::RAISE_TO_NEAREST_AND_CHANGE => {
                            if self.version != GameVersion::V12 {
                                self.remove_active_plat(ti);
                            }
                        }
                        _ => {}
                    }
                }
            }
            PLAT_DOWN => {
                let res = self.move_plane(sec, p.speed, p.low, 0, 0, -1);
                if res == RES_PASTDEST {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.start_sector_sound(sec, sfx("pstop"));
                }
            }
            PLAT_WAITING => {
                p.count = p.count.wrapping_sub(1);
                if p.count == 0 {
                    if self.lvl.sectors[sec].floorheight == p.low {
                        p.status = PLAT_UP;
                    } else {
                        p.status = PLAT_DOWN;
                    }
                    self.start_sector_sound(sec, sfx("pstart"));
                }
            }
            _ => {}
        }
        self.put_thinker(ti, Thinker::Plat(p));
    }

    /// EV_DoPlat; `amount` in units for the "raise and change" lifts.
    pub fn ev_do_plat(&mut self, line: usize, ty: i32, amount: i32) -> bool {
        let tag = self.lvl.lines[line].tag;
        if ty == plat::PERPETUAL_RAISE {
            self.activate_in_stasis(tag);
        }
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
            let mut p = Plat { ty, sector: s, crush: 0, tag, ..Default::default() };
            let own = self.lvl.sectors[s].floorheight;
            let front_pic = {
                let sn = self.lvl.lines[line].sidenum[0];
                let fs = if sn >= 0 { self.lvl.sides[sn as usize].sector } else { self.lvl.lines[line].frontsector };
                self.lvl.sectors[fs].floorpic
            };
            match ty {
                plat::RAISE_TO_NEAREST_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.lvl.sectors[s].floorpic = front_pic;
                    p.high = self.find_next_highest_floor(s, own);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    self.lvl.sectors[s].special = 0;
                    self.start_sector_sound(s, sfx("stnmov"));
                }
                plat::RAISE_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.lvl.sectors[s].floorpic = front_pic;
                    p.high = own.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    self.start_sector_sound(s, sfx("stnmov"));
                }
                plat::DOWN_WAIT_UP_STAY | plat::BLAZE_DWUS => {
                    p.speed = if ty == plat::BLAZE_DWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > own {
                        p.low = own;
                    }
                    p.high = own;
                    p.wait = 35 * PLATWAIT;
                    p.status = PLAT_DOWN;
                    self.start_sector_sound(s, sfx("pstart"));
                }
                plat::PERPETUAL_RAISE => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > own {
                        p.low = own;
                    }
                    p.high = self.find_highest_floor_surrounding(s);
                    if p.high < own {
                        p.high = own;
                    }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.p_random() & 1;
                    self.start_sector_sound(s, sfx("pstart"));
                }
                _ => {}
            }
            self.thinkers[ti] = Thinker::Plat(p);
            self.add_active_plat(ti);
        }
        rtn
    }

    fn activate_in_stasis(&mut self, tag: i32) {
        for i in 0..self.activeplats.len() {
            if let Some(ti) = self.activeplats[i] {
                if let Thinker::Plat(p) = &mut self.thinkers[ti] {
                    if p.tag == tag && p.status == PLAT_IN_STASIS {
                        p.status = p.oldstatus;
                    }
                }
            }
        }
    }

    /// EV_StopPlat (54, 89).
    pub fn ev_stop_plat(&mut self, line: usize) {
        let tag = self.lvl.lines[line].tag;
        for i in 0..self.activeplats.len() {
            if let Some(ti) = self.activeplats[i] {
                if let Thinker::Plat(p) = &mut self.thinkers[ti] {
                    if p.status != PLAT_IN_STASIS && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PLAT_IN_STASIS;
                    }
                }
            }
        }
    }

    pub fn add_active_plat(&mut self, ti: usize) {
        for slot in self.activeplats.iter_mut() {
            if slot.is_none() {
                *slot = Some(ti);
                return;
            }
        }
        crate::fatal("P_AddActivePlat: no more plats!");
    }

    fn remove_active_plat(&mut self, ti: usize) {
        for i in 0..self.activeplats.len() {
            if self.activeplats[i] == Some(ti) {
                if let Thinker::Plat(p) = &self.thinkers[ti] {
                    let s = p.sector;
                    self.lvl.sectors[s].specialdata = None;
                }
                self.remove_thinker(ti);
                self.activeplats[i] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }
}
