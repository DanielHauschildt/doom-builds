//! Doors (chapter 08 §5.2 to §5.5).
use super::defs::*;
use super::level::MobjId;
use super::fixed::*;
use super::sound::sfx;
use super::spec::*;
use super::Game;

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;

impl Game {
    pub(crate) fn t_vertical_door(&mut self, ti: usize, mut d: Door) {
        let sec = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.ty {
                        door::BLAZE_RAISE => {
                            d.direction = -1;
                            self.start_sector_sound(sec, sfx("bdcls"));
                        }
                        door::NORMAL => {
                            d.direction = -1;
                            self.start_sector_sound(sec, sfx("dorcls"));
                        }
                        door::CLOSE30_THEN_OPEN => {
                            d.direction = 1;
                            self.start_sector_sound(sec, sfx("doropn"));
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.ty == door::RAISE_IN_5_MINS {
                    d.direction = 1;
                    d.ty = door::NORMAL;
                    self.start_sector_sound(sec, sfx("doropn"));
                }
            }
            -1 => {
                let floor = self.lvl.sectors[sec].floorheight;
                let res = self.move_plane(sec, d.speed, floor, 0, 1, d.direction);
                if res == RES_PASTDEST {
                    match d.ty {
                        door::BLAZE_RAISE | door::BLAZE_CLOSE => {
                            self.end_mover(ti, sec);
                            self.start_sector_sound(sec, sfx("bdcls"));
                        }
                        door::NORMAL | door::CLOSE => self.end_mover(ti, sec),
                        door::CLOSE30_THEN_OPEN => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == RES_CRUSHED {
                    match d.ty {
                        door::BLAZE_CLOSE | door::CLOSE => {}
                        _ => {
                            d.direction = 1;
                            self.start_sector_sound(sec, sfx("doropn"));
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, 1, d.direction);
                if res == RES_PASTDEST {
                    match d.ty {
                        door::BLAZE_RAISE | door::NORMAL => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        door::CLOSE30_THEN_OPEN | door::BLAZE_OPEN | door::OPEN => self.end_mover(ti, sec),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.put_thinker(ti, Thinker::Door(d));
    }

    /// EV_DoDoor on the sectors with `tag`.
    pub fn ev_do_door(&mut self, _line: Option<usize>, tag: i32, ty: i32) -> bool {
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
            let mut d = Door { ty, sector: s, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
            let ceil = self.lvl.sectors[s].ceilingheight;
            match ty {
                door::BLAZE_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                }
                door::CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                }
                door::CLOSE30_THEN_OPEN => {
                    d.topheight = ceil;
                    d.direction = -1;
                }
                door::BLAZE_RAISE | door::BLAZE_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                }
                door::NORMAL | door::OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                }
                _ => {}
            }
            let ti = self.add_thinker(Thinker::Door(d.clone()));
            self.lvl.sectors[s].specialdata = Some(ti);
            match ty {
                door::BLAZE_CLOSE => self.start_sector_sound(s, sfx("bdcls")),
                door::CLOSE | door::CLOSE30_THEN_OPEN => self.start_sector_sound(s, sfx("dorcls")),
                door::BLAZE_RAISE | door::BLAZE_OPEN => {
                    if d.topheight != ceil {
                        self.start_sector_sound(s, sfx("bdopn"));
                    }
                }
                door::NORMAL | door::OPEN => {
                    if d.topheight != ceil {
                        self.start_sector_sound(s, sfx("doropn"));
                    }
                }
                _ => {}
            }
        }
        rtn
    }

    fn has_key(&self, p: usize, card: usize, skull: usize) -> bool {
        self.players[p].cards[card] || self.players[p].cards[skull]
    }

    /// EV_DoLockedDoor (99, 133 to 137).
    pub fn ev_do_locked_door(&mut self, line: usize, ty: i32, thing: MobjId) -> bool {
        let p = match self.mobjs[thing].player {
            Some(p) => p,
            None => return false,
        };
        let need = match self.lvl.lines[line].special {
            99 | 133 => Some((0, 3, "need blue key for switch")),
            134 | 135 => Some((2, 5, "need red key for switch")),
            136 | 137 => Some((1, 4, "need yellow key for switch")),
            _ => None,
        };
        if let Some((c, s, msg)) = need {
            if !self.has_key(p, c, s) {
                let t = self.text(msg);
                self.message(p, t);
                self.start_sound(None, sfx("oof"));
                return false;
            }
        }
        let tag = self.lvl.lines[line].tag;
        self.ev_do_door(Some(line), tag, ty)
    }

    /// EV_VerticalDoor: direct doors (§5.4).
    pub fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let special = self.lvl.lines[line].special;
        let player = self.mobjs[thing].player;
        let need = match special {
            26 | 32 => Some((0, 3, "need blue key for door")),
            27 | 34 => Some((1, 4, "need yellow key for door")),
            28 | 33 => Some((2, 5, "need red key for door")),
            _ => None,
        };
        if let Some((c, s, msg)) = need {
            let p = match player {
                Some(p) => p,
                None => return,
            };
            if !self.has_key(p, c, s) {
                let t = self.text(msg);
                self.message(p, t);
                self.start_sound(None, sfx("oof"));
                return;
            }
        }
        let back = self.lvl.lines[line].sidenum[1];
        if back == -1 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.lvl.sides[back as usize].sector;
        if let Some(ti) = self.lvl.sectors[sec].specialdata {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    // The value at the place of a door's direction.
                    let cur = match &self.thinkers[ti] {
                        Thinker::Door(d) => Some(d.direction),
                        Thinker::Plat(p) => Some(p.wait),
                        Thinker::Ceiling(c) => Some(c.speed),
                        Thinker::Floor(f) => Some(f.newspecial),
                        _ => None,
                    };
                    if let Some(v) = cur {
                        let nv = if v == -1 {
                            1
                        } else {
                            if player.is_none() {
                                return;
                            }
                            -1
                        };
                        match &mut self.thinkers[ti] {
                            Thinker::Door(d) => d.direction = nv,
                            Thinker::Plat(p) => p.wait = nv,
                            Thinker::Ceiling(c) => c.speed = nv,
                            Thinker::Floor(f) => f.newspecial = nv,
                            _ => {}
                        }
                    }
                    return;
                }
                _ => {}
            }
        }
        match special {
            117 | 118 => self.start_sector_sound(sec, sfx("bdopn")),
            _ => self.start_sector_sound(sec, sfx("doropn")),
        }
        let mut d = Door { sector: sec, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.ty = door::NORMAL,
            31 | 32 | 33 | 34 => {
                d.ty = door::OPEN;
                self.lvl.lines[line].special = 0;
            }
            117 => {
                d.ty = door::BLAZE_RAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.ty = door::BLAZE_OPEN;
                d.speed = VDOORSPEED * 4;
                self.lvl.lines[line].special = 0;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let ti = self.add_thinker(Thinker::Door(d));
        self.lvl.sectors[sec].specialdata = Some(ti);
    }

    /// Sector special 10.
    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { sector: sec, direction: 0, ty: door::NORMAL, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() };
        let ti = self.add_thinker(Thinker::Door(d));
        self.lvl.sectors[sec].specialdata = Some(ti);
        self.lvl.sectors[sec].special = 0;
    }

    /// Sector special 14.
    pub fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let d = Door {
            sector: sec,
            direction: 2,
            ty: door::RAISE_IN_5_MINS,
            speed: VDOORSPEED,
            topheight: top,
            topwait: VDOORWAIT,
            topcountdown: 5 * 60 * 35,
        };
        let ti = self.add_thinker(Thinker::Door(d));
        self.lvl.sectors[sec].specialdata = Some(ti);
        self.lvl.sectors[sec].special = 0;
    }
}
