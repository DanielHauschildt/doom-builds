//! Ceilings (chapter 08 §7).
use super::fixed::*;
use super::floors::PlaneResult;
use super::level::*;
use super::*;

pub const CEILSPEED: Fixed = FRACUNIT;

impl Game {
    pub fn ev_do_ceiling(&mut self, tag: i32, type_: i32) -> bool {
        if matches!(type_, 3 | 4 | 5) {
            self.activate_in_stasis_ceiling(tag);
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
            let sec = self.lvl.sectors[s].clone();
            let mut c = Ceiling { sector: s, type_, tag: sec.tag, ..Default::default() };
            match type_ {
                4 => {
                    c.crush = 1;
                    c.topheight = sec.ceilingheight;
                    c.bottomheight = sec.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                5 | 3 | 2 | 0 => {
                    if type_ == 5 || type_ == 3 {
                        c.crush = 1;
                        c.topheight = sec.ceilingheight;
                    }
                    c.bottomheight = sec.floorheight;
                    if type_ != 0 {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                    c.speed = CEILSPEED;
                }
                1 => {
                    c.topheight = self.find_highest_ceiling_surrounding(s);
                    c.direction = 1;
                    c.speed = CEILSPEED;
                }
                _ => {}
            }
            let id = self.add_mover(Mover::Ceiling(c));
            self.lvl.sectors[s].specialdata = Some(id);
            // add to the list of 30
            if let Some(slot) = self.lvl.activeceilings.iter().position(|x| x.is_none()) {
                self.lvl.activeceilings[slot] = Some(id);
                if let Some(Mover::Ceiling(c)) = self.lvl.movers[id].as_mut() {
                    c.listed = true;
                }
            }
        }
        rtn
    }

    fn remove_active_ceiling(&mut self, id: usize) {
        for i in 0..30 {
            if self.lvl.activeceilings[i] == Some(id) {
                if let Some(Mover::Ceiling(c)) = &self.lvl.movers[id] {
                    let s = c.sector;
                    self.lvl.sectors[s].specialdata = None;
                }
                self.remove_mover(id);
                self.lvl.activeceilings[i] = None;
                break;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.lvl.activeceilings[i] {
                if let Some(Mover::Ceiling(c)) = self.lvl.movers[id].as_mut() {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..30 {
            if let Some(id) = self.lvl.activeceilings[i] {
                if let Some(Mover::Ceiling(c)) = self.lvl.movers[id].as_mut() {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction;
                        c.direction = 0;
                        rtn = true;
                    }
                }
            }
        }
        rtn
    }

    pub fn t_move_ceiling(&mut self, id: usize) {
        let Some(Mover::Ceiling(mut c)) = self.lvl.movers[id].clone() else { return };
        let s = c.sector;
        let mut remove = false;
        match c.direction {
            1 => {
                let res = self.move_plane(s, c.speed, c.topheight, 0, 1, 1);
                if self.leveltime & 7 == 0 && c.type_ != 5 {
                    self.sec_sound(s, "stnmov");
                }
                if res == PlaneResult::PastDest {
                    match c.type_ {
                        1 => remove = true,
                        5 => {
                            self.sec_sound(s, "pstop");
                            c.direction = -1;
                        }
                        4 | 3 => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(s, c.speed, c.bottomheight, c.crush, 1, -1);
                if self.leveltime & 7 == 0 && c.type_ != 5 {
                    self.sec_sound(s, "stnmov");
                }
                if res == PlaneResult::PastDest {
                    match c.type_ {
                        5 => {
                            self.sec_sound(s, "pstop");
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        3 => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        4 => c.direction = 1,
                        2 | 0 => remove = true,
                        _ => {}
                    }
                } else if res == PlaneResult::Crushed {
                    if matches!(c.type_, 5 | 3 | 2) {
                        c.speed = CEILSPEED / 8;
                    }
                }
            }
            _ => {}
        }
        if let Some(Mover::Ceiling(slot)) = self.lvl.movers[id].as_mut() {
            *slot = c;
        }
        if remove {
            self.remove_active_ceiling(id);
        }
    }
}
