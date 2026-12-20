//! Ceilings and crushers (chapter 08 §7).
use super::defs::*;
use super::fixed::*;
use super::sound::sfx;
use super::spec::*;
use super::Game;

pub const CEILSPEED: Fixed = FRACUNIT;

impl Game {
    pub(crate) fn t_move_ceiling(&mut self, ti: usize, mut c: Ceiling) {
        let sec = c.sector;
        match c.direction {
            0 => {}
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, 1, c.direction);
                if self.leveltime & 7 == 0 && c.ty != ceiling::SILENT_CRUSH_AND_RAISE {
                    self.start_sector_sound(sec, sfx("stnmov"));
                }
                if res == RES_PASTDEST {
                    match c.ty {
                        ceiling::RAISE_TO_HIGHEST => self.remove_active_ceiling(ti),
                        ceiling::SILENT_CRUSH_AND_RAISE => {
                            self.start_sector_sound(sec, sfx("pstop"));
                            c.direction = -1;
                        }
                        ceiling::FAST_CRUSH_AND_RAISE | ceiling::CRUSH_AND_RAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, 1, c.direction);
                if self.leveltime & 7 == 0 && c.ty != ceiling::SILENT_CRUSH_AND_RAISE {
                    self.start_sector_sound(sec, sfx("stnmov"));
                }
                if res == RES_PASTDEST {
                    match c.ty {
                        ceiling::SILENT_CRUSH_AND_RAISE => {
                            self.start_sector_sound(sec, sfx("pstop"));
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        ceiling::CRUSH_AND_RAISE => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        ceiling::FAST_CRUSH_AND_RAISE => c.direction = 1,
                        ceiling::LOWER_AND_CRUSH | ceiling::LOWER_TO_FLOOR => self.remove_active_ceiling(ti),
                        _ => {}
                    }
                } else if res == RES_CRUSHED {
                    match c.ty {
                        ceiling::SILENT_CRUSH_AND_RAISE | ceiling::CRUSH_AND_RAISE | ceiling::LOWER_AND_CRUSH => {
                            c.speed = CEILSPEED / 8;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.put_thinker(ti, Thinker::Ceiling(c));
    }

    /// EV_DoCeiling
    pub fn ev_do_ceiling(&mut self, line: usize, ty: i32) -> bool {
        let tag = self.lvl.lines[line].tag;
        match ty {
            ceiling::FAST_CRUSH_AND_RAISE | ceiling::SILENT_CRUSH_AND_RAISE | ceiling::CRUSH_AND_RAISE => {
                self.activate_in_stasis_ceiling(tag);
            }
            _ => {}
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
            let fl = self.lvl.sectors[s].floorheight;
            let cl = self.lvl.sectors[s].ceilingheight;
            let mut c = Ceiling { ty, sector: s, crush: 0, ..Default::default() };
            match ty {
                ceiling::FAST_CRUSH_AND_RAISE => {
                    c.crush = 1;
                    c.topheight = cl;
                    c.bottomheight = fl.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                ceiling::SILENT_CRUSH_AND_RAISE | ceiling::CRUSH_AND_RAISE | ceiling::LOWER_AND_CRUSH | ceiling::LOWER_TO_FLOOR => {
                    if ty == ceiling::SILENT_CRUSH_AND_RAISE || ty == ceiling::CRUSH_AND_RAISE {
                        c.crush = 1;
                        c.topheight = cl;
                    }
                    c.bottomheight = fl;
                    if ty != ceiling::LOWER_TO_FLOOR {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                    c.speed = CEILSPEED;
                }
                ceiling::RAISE_TO_HIGHEST => {
                    c.topheight = self.find_highest_ceiling_surrounding(s);
                    c.direction = 1;
                    c.speed = CEILSPEED;
                }
                _ => {}
            }
            c.tag = self.lvl.sectors[s].tag;
            let ti = self.add_thinker(Thinker::Ceiling(c));
            self.lvl.sectors[s].specialdata = Some(ti);
            self.add_active_ceiling(ti);
        }
        rtn
    }

    pub fn add_active_ceiling(&mut self, ti: usize) {
        for slot in self.activeceilings.iter_mut() {
            if slot.is_none() {
                *slot = Some(ti);
                return;
            }
        }
    }

    /// Ends a listed ceiling; an unlisted one goes on.
    fn remove_active_ceiling(&mut self, ti: usize) {
        for i in 0..self.activeceilings.len() {
            if self.activeceilings[i] == Some(ti) {
                if let Thinker::Ceiling(c) = &self.thinkers[ti] {
                    let s = c.sector;
                    self.lvl.sectors[s].specialdata = None;
                }
                self.remove_thinker(ti);
                self.activeceilings[i] = None;
                return;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..self.activeceilings.len() {
            if let Some(ti) = self.activeceilings[i] {
                if let Thinker::Ceiling(c) = &mut self.thinkers[ti] {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
    }

    /// EV_CeilingCrushStop (57, 74).
    pub fn ev_ceiling_crush_stop(&mut self, line: usize) -> bool {
        let tag = self.lvl.lines[line].tag;
        let mut rtn = false;
        for i in 0..self.activeceilings.len() {
            if let Some(ti) = self.activeceilings[i] {
                if let Thinker::Ceiling(c) = &mut self.thinkers[ti] {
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
}
