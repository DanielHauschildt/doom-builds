//! Doors (chapter 08 §5).
use super::fixed::*;
use super::level::*;
use super::*;
use super::floors::PlaneResult;

pub const VDOORSPEED: Fixed = 2 * FRACUNIT;
pub const VDOORWAIT: i32 = 150;

impl Game {
    pub(crate) fn sec_sound(&mut self, sec: usize, name: &str) {
        let s = self.info.sfx_num(name) as i32;
        self.s_start_sound(SndOrigin::Sector(sec), s);
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, type_: i32) -> bool {
        self.ev_do_door(tag, type_)
    }

    /// §5.2 tagged door
    pub fn ev_do_door(&mut self, tag: i32, type_: i32) -> bool {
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
            let mut d = Door { type_, sector: s, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
            let ceil = self.lvl.sectors[s].ceilingheight;
            match type_ {
                7 => {
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.sec_sound(s, "bdcls");
                }
                2 => {
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.sec_sound(s, "dorcls");
                }
                1 => {
                    d.topheight = ceil;
                    d.direction = -1;
                    self.sec_sound(s, "dorcls");
                }
                5 | 6 => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ceil {
                        self.sec_sound(s, "bdopn");
                    }
                }
                _ => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ceil {
                        self.sec_sound(s, "doropn");
                    }
                }
            }
            let id = self.add_mover(Mover::Door(d));
            self.lvl.sectors[s].specialdata = Some(id);
        }
        rtn
    }

    fn has_key(&self, pn: usize, color: usize) -> bool {
        // color: 0 blue, 1 yellow, 2 red
        let p = &self.players[pn];
        p.cards[color] || p.cards[color + 3]
    }

    pub fn ev_do_locked_door(&mut self, li: usize, type_: i32, thing: usize) -> bool {
        let Some(pn) = self.lvl.mobjs[thing].player else { return false };
        let special = self.lvl.lines[li].special;
        let (color, key) = match special {
            99 | 133 => (0, "need blue key for switch"),
            134 | 135 => (2, "need red key for switch"),
            136 | 137 => (1, "need yellow key for switch"),
            _ => (9, ""),
        };
        if color != 9 && !self.has_key(pn, color) {
            self.players[pn].message = Some(self.text(key));
            let s = self.info.sfx_num("oof") as i32;
            self.s_start_sound(SndOrigin::None, s);
            return false;
        }
        let tag = self.lvl.lines[li].tag;
        self.ev_do_door(tag, type_)
    }

    /// §5.4
    pub fn ev_vertical_door(&mut self, li: usize, thing: usize) {
        let special = self.lvl.lines[li].special;
        let player = self.lvl.mobjs[thing].player;
        let need = match special {
            26 | 32 => Some((0, "need blue key for door")),
            27 | 34 => Some((1, "need yellow key for door")),
            28 | 33 => Some((2, "need red key for door")),
            _ => None,
        };
        if let Some((color, key)) = need {
            let Some(pn) = player else { return };
            if !self.has_key(pn, color) {
                self.players[pn].message = Some(self.text(key));
                let s = self.info.sfx_num("oof") as i32;
                self.s_start_sound(SndOrigin::None, s);
                return;
            }
        }
        let sn = self.lvl.lines[li].sidenum[1];
        if sn < 0 {
            self.fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.lvl.sides[sn as usize].sector;
        if let Some(id) = self.lvl.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                let is_player = player.is_some();
                if let Some(m) = self.lvl.movers[id].as_mut() {
                    let v: &mut i32 = match m {
                        Mover::Door(d) => &mut d.direction,
                        Mover::Plat(p) => &mut p.wait,
                        Mover::Ceiling(c) => &mut c.speed,
                        Mover::Floor(f) => &mut f.newspecial,
                        Mover::Flash(_) | Mover::Strobe(_) | Mover::Glow(_) | Mover::Fire(_) => return,
                    };
                    if *v == -1 {
                        *v = 1;
                    } else if is_player {
                        *v = -1;
                    }
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sec_sound(sec, "bdopn"),
            _ => self.sec_sound(sec, "doropn"),
        }
        let mut d = Door { sector: sec, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.type_ = 0,
            31 | 32 | 33 | 34 => {
                d.type_ = 3;
                self.lvl.lines[li].special = 0;
            }
            117 => {
                d.type_ = 5;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.type_ = 6;
                self.lvl.lines[li].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let id = self.add_mover(Mover::Door(d));
        self.lvl.sectors[sec].specialdata = Some(id);
    }

    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { sector: sec, direction: 0, type_: 0, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() };
        let id = self.add_mover(Mover::Door(d));
        self.lvl.sectors[sec].specialdata = Some(id);
        self.lvl.sectors[sec].special = 0;
    }

    pub fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let d = Door { sector: sec, direction: 2, type_: 4, speed: VDOORSPEED, topheight: top, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        let id = self.add_mover(Mover::Door(d));
        self.lvl.sectors[sec].specialdata = Some(id);
        self.lvl.sectors[sec].special = 0;
    }

    /// §5.3
    pub fn t_vertical_door(&mut self, id: usize) {
        let Some(Mover::Door(mut d)) = self.lvl.movers[id].clone() else { return };
        let s = d.sector;
        let mut removed = false;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        5 => {
                            d.direction = -1;
                            self.sec_sound(s, "bdcls");
                        }
                        0 => {
                            d.direction = -1;
                            self.sec_sound(s, "dorcls");
                        }
                        1 => {
                            d.direction = 1;
                            self.sec_sound(s, "doropn");
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == 4 {
                    d.direction = 1;
                    d.type_ = 0;
                    self.sec_sound(s, "doropn");
                }
            }
            -1 => {
                let floor = self.lvl.sectors[s].floorheight;
                let res = self.move_plane(s, d.speed, floor, 0, 1, d.direction);
                if res == PlaneResult::PastDest {
                    match d.type_ {
                        5 | 7 => {
                            self.lvl.sectors[s].specialdata = None;
                            removed = true;
                            self.sec_sound(s, "bdcls");
                        }
                        0 | 2 => {
                            self.lvl.sectors[s].specialdata = None;
                            removed = true;
                        }
                        1 => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == PlaneResult::Crushed {
                    match d.type_ {
                        7 | 2 => {}
                        _ => {
                            d.direction = 1;
                            self.sec_sound(s, "doropn");
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(s, d.speed, d.topheight, 0, 1, d.direction);
                if res == PlaneResult::PastDest {
                    match d.type_ {
                        5 | 0 => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        1 | 6 | 3 => {
                            self.lvl.sectors[s].specialdata = None;
                            removed = true;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if removed {
            self.remove_mover(id);
        } else if let Some(Mover::Door(slot)) = self.lvl.movers[id].as_mut() {
            *slot = d;
        }
    }
}
