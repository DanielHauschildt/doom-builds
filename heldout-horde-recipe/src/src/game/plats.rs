//! Lifts (chapter 08 §8).
use super::fixed::*;
use super::floors::PlaneResult;
use super::level::*;
use super::*;

pub const PLATSPEED: Fixed = FRACUNIT;

impl Game {
    pub fn ev_do_plat(&mut self, li: usize, type_: i32, amount: i32) -> bool {
        let tag = self.lvl.lines[li].tag;
        if type_ == 0 {
            self.activate_in_stasis_plat(tag);
        }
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
            let mut p = Plat { type_, sector: s, crush: 0, tag, ..Default::default() };
            let floor = self.lvl.sectors[s].floorheight;
            match type_ {
                3 => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.lvl.sides[self.lvl.lines[li].sidenum[0] as usize].sector;
                    self.lvl.sectors[s].floorpic = self.lvl.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(s, floor);
                    p.wait = 0;
                    p.status = 0;
                    self.lvl.sectors[s].special = 0;
                    self.sec_sound(s, "stnmov");
                }
                2 => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.lvl.sides[self.lvl.lines[li].sidenum[0] as usize].sector;
                    self.lvl.sectors[s].floorpic = self.lvl.sectors[fs].floorpic;
                    p.high = floor.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = 0;
                    self.sec_sound(s, "stnmov");
                }
                1 | 4 => {
                    p.speed = if type_ == 1 { PLATSPEED * 4 } else { PLATSPEED * 8 };
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > floor {
                        p.low = floor;
                    }
                    p.high = floor;
                    p.wait = 35 * 3;
                    p.status = 1;
                    self.sec_sound(s, "pstart");
                }
                0 => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > floor {
                        p.low = floor;
                    }
                    p.high = self.find_highest_floor_surrounding(s);
                    if p.high < floor {
                        p.high = floor;
                    }
                    p.wait = 35 * 3;
                    p.status = self.p_random() & 1;
                    self.sec_sound(s, "pstart");
                }
                _ => {}
            }
            let id = self.add_mover(Mover::Plat(p));
            self.lvl.sectors[s].specialdata = Some(id);
            match self.lvl.activeplats.iter().position(|x| x.is_none()) {
                Some(slot) => self.lvl.activeplats[slot] = Some(id),
                None => self.fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.lvl.activeplats[i] {
                if let Some(Mover::Plat(p)) = self.lvl.movers[id].as_mut() {
                    if p.tag == tag && p.status == 3 {
                        p.status = p.oldstatus;
                    }
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.lvl.activeplats[i] {
                if let Some(Mover::Plat(p)) = self.lvl.movers[id].as_mut() {
                    if p.status != 3 && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = 3;
                    }
                }
            }
        }
    }

    fn remove_active_plat(&mut self, id: usize) {
        for i in 0..30 {
            if self.lvl.activeplats[i] == Some(id) {
                if let Some(Mover::Plat(p)) = &self.lvl.movers[id] {
                    let s = p.sector;
                    self.lvl.sectors[s].specialdata = None;
                }
                self.remove_mover(id);
                self.lvl.activeplats[i] = None;
                return;
            }
        }
        self.fatal("P_RemoveActivePlat: can't find plat!");
    }

    pub fn t_plat_raise(&mut self, id: usize) {
        let Some(Mover::Plat(mut p)) = self.lvl.movers[id].clone() else { return };
        let s = p.sector;
        let mut remove = false;
        match p.status {
            0 => {
                let res = self.move_plane(s, p.speed, p.high, p.crush, 0, 1);
                if (p.type_ == 2 || p.type_ == 3) && self.leveltime & 7 == 0 {
                    self.sec_sound(s, "stnmov");
                }
                if res == PlaneResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = 1;
                    self.sec_sound(s, "pstart");
                } else if res == PlaneResult::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.sec_sound(s, "pstop");
                    match p.type_ {
                        4 | 1 => remove = true,
                        2 | 3 => {
                            if self.version != Version::V12 {
                                remove = true
                            }
                        }
                        _ => {}
                    }
                }
            }
            1 => {
                let res = self.move_plane(s, p.speed, p.low, 0, 0, -1);
                if res == PlaneResult::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.sec_sound(s, "pstop");
                }
            }
            2 => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.lvl.sectors[s].floorheight == p.low { 0 } else { 1 };
                    self.sec_sound(s, "pstart");
                }
            }
            _ => {}
        }
        if let Some(Mover::Plat(slot)) = self.lvl.movers[id].as_mut() {
            *slot = p;
        }
        if remove {
            self.remove_active_plat(id);
        }
    }
}
