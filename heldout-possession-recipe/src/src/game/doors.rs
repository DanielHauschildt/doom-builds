//! Doors (chapter 08 §5).
use super::*;
use super::spec::MoveResult;
use crate::data::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoorType { Normal = 0, Close30ThenOpen = 1, Close = 2, Open = 3, RaiseIn5Mins = 4, BlazeRaise = 5, BlazeOpen = 6, BlazeClose = 7 }
impl DoorType {
    pub fn from_i32(v: i32) -> DoorType {
        match v { 1 => DoorType::Close30ThenOpen, 2 => DoorType::Close, 3 => DoorType::Open, 4 => DoorType::RaiseIn5Mins, 5 => DoorType::BlazeRaise, 6 => DoorType::BlazeOpen, 7 => DoorType::BlazeClose, _ => DoorType::Normal }
    }
}

#[derive(Clone, Debug)]
pub struct Door { pub kind: DoorType, pub sector: usize, pub topheight: Fixed, pub speed: Fixed, pub direction: i32, pub topwait: i32, pub topcountdown: i32 }

const VDOORSPEED: Fixed = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;

impl Game {
    fn door(&mut self, idx: usize) -> &mut Door {
        match self.level.movers[idx].as_mut() { Some(Mover::Door(d)) => d, _ => unreachable!() }
    }

    pub fn t_vertical_door(&mut self, idx: usize) {
        let d = self.door(idx).clone();
        match d.direction {
            0 => {
                self.door(idx).topcountdown -= 1;
                if self.door(idx).topcountdown == 0 {
                    match d.kind {
                        DoorType::BlazeRaise => { self.door(idx).direction = -1; self.sector_sound(d.sector, SFX_BDCLS); }
                        DoorType::Normal => { self.door(idx).direction = -1; self.sector_sound(d.sector, SFX_DORCLS); }
                        DoorType::Close30ThenOpen => { self.door(idx).direction = 1; self.sector_sound(d.sector, SFX_DOROPN); }
                        _ => {}
                    }
                }
            }
            2 => {
                self.door(idx).topcountdown -= 1;
                if self.door(idx).topcountdown == 0 && d.kind == DoorType::RaiseIn5Mins {
                    let dd = self.door(idx);
                    dd.direction = 1;
                    dd.kind = DoorType::Normal;
                    self.sector_sound(d.sector, SFX_DOROPN);
                }
            }
            -1 => {
                let fh = self.level.m.sectors[d.sector].floorheight;
                let res = self.move_plane(d.sector, d.speed, fh, 0, true, -1);
                if res == MoveResult::PastDest {
                    match d.kind {
                        DoorType::BlazeRaise | DoorType::BlazeClose => {
                            self.level.m.sectors[d.sector].specialdata = None;
                            self.remove_mover(idx);
                            self.sector_sound(d.sector, SFX_BDCLS);
                        }
                        DoorType::Normal | DoorType::Close => {
                            self.level.m.sectors[d.sector].specialdata = None;
                            self.remove_mover(idx);
                        }
                        DoorType::Close30ThenOpen => { let dd = self.door(idx); dd.direction = 0; dd.topcountdown = 35 * 30; }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.kind {
                        DoorType::BlazeClose | DoorType::Close => {}
                        _ => { self.door(idx).direction = 1; self.sector_sound(d.sector, SFX_DOROPN); }
                    }
                }
            }
            1 => {
                let res = self.move_plane(d.sector, d.speed, d.topheight, 0, true, 1);
                if res == MoveResult::PastDest {
                    match d.kind {
                        DoorType::BlazeRaise | DoorType::Normal => { let dd = self.door(idx); dd.direction = 0; dd.topcountdown = dd.topwait; }
                        DoorType::Close30ThenOpen | DoorType::BlazeOpen | DoorType::Open => {
                            self.level.m.sectors[d.sector].specialdata = None;
                            self.remove_mover(idx);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, kind: DoorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let s = secnum as usize;
            if self.level.m.sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let mut d = Door { kind, sector: s, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let ch = self.level.m.sectors[s].ceilingheight;
            let mut snd = 0;
            match kind {
                DoorType::BlazeClose => { d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT); d.direction = -1; d.speed = VDOORSPEED * 4; snd = SFX_BDCLS; }
                DoorType::Close => { d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT); d.direction = -1; snd = SFX_DORCLS; }
                DoorType::Close30ThenOpen => { d.topheight = ch; d.direction = -1; snd = SFX_DORCLS; }
                DoorType::BlazeRaise | DoorType::BlazeOpen => {
                    d.direction = 1; d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT); d.speed = VDOORSPEED * 4;
                    if d.topheight != ch { snd = SFX_BDOPN; }
                }
                DoorType::Normal | DoorType::Open => {
                    d.direction = 1; d.topheight = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ch { snd = SFX_DOROPN; }
                }
                _ => {}
            }
            let idx = self.add_mover(Mover::Door(d));
            self.level.m.sectors[s].specialdata = Some(idx);
            if snd != 0 { self.sector_sound(s, snd); }
        }
        rtn
    }

    pub fn ev_do_door(&mut self, li: usize, kind: DoorType) -> bool {
        let tag = self.level.m.lines[li].tag;
        self.ev_do_door_tag(tag, kind)
    }

    fn has_key(&self, p: usize, a: usize, b: usize) -> bool { self.players[p].cards[a] || self.players[p].cards[b] }

    pub fn ev_do_locked_door(&mut self, li: usize, kind: DoorType, thing: Id) -> bool {
        let Some(p) = self.mo(thing).player else { return false };
        let (ok, msg) = match self.level.m.lines[li].special {
            99 | 133 => (self.has_key(p, 0, 3), "need blue key for switch"),
            134 | 135 => (self.has_key(p, 2, 5), "need red key for switch"),
            136 | 137 => (self.has_key(p, 1, 4), "need yellow key for switch"),
            _ => (true, ""),
        };
        if !ok {
            self.players[p].message = Some(self.info.text(msg).to_string());
            self.start_sound(None, SFX_OOF);
            return false;
        }
        self.ev_do_door(li, kind)
    }

    /// §5.4 direct doors.
    pub fn ev_vertical_door(&mut self, li: usize, thing: Id) {
        let player = self.mo(thing).player;
        let special = self.level.m.lines[li].special;
        let need = match special {
            26 | 32 => Some((0, 3, "need blue key for door")),
            27 | 34 => Some((1, 4, "need yellow key for door")),
            28 | 33 => Some((2, 5, "need red key for door")),
            _ => None,
        };
        if let Some((a, b, msg)) = need {
            let Some(p) = player else { return };
            if !self.has_key(p, a, b) {
                self.players[p].message = Some(self.info.text(msg).to_string());
                self.start_sound(None, SFX_OOF);
                return;
            }
        }
        let sn = self.level.m.lines[li].sidenum[1];
        if sn < 0 { crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef"); }
        let sec = self.level.m.sides[sn as usize].sector;
        if let Some(md) = self.level.m.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                let is_player = player.is_some();
                // the attached mover's "direction" slot
                if let Some(m) = self.level.movers[md].as_mut() {
                    let slot: &mut i32 = match m {
                        Mover::Door(d) => &mut d.direction,
                        Mover::Plat(p) => &mut p.wait,
                        Mover::Ceiling(c) => &mut c.speed,
                        Mover::Floor(f) => &mut f.newspecial,
                        Mover::Flash(_) | Mover::Strobe(_) | Mover::Glow(_) | Mover::Fire(_) => return,
                    };
                    if *slot == -1 { *slot = 1; } else if is_player { *slot = -1; }
                }
                return;
            }
        }
        let snd = if special == 117 || special == 118 { SFX_BDOPN } else { SFX_DOROPN };
        self.sector_sound(sec, snd);
        let mut d = Door { kind: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.kind = DoorType::Normal,
            31 | 32 | 33 | 34 => { d.kind = DoorType::Open; self.level.m.lines[li].special = 0; }
            117 => { d.kind = DoorType::BlazeRaise; d.speed = VDOORSPEED * 4; }
            118 => { d.kind = DoorType::BlazeOpen; d.speed = VDOORSPEED * 4; self.level.m.lines[li].special = 0; }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let idx = self.add_mover(Mover::Door(d));
        self.level.m.sectors[sec].specialdata = Some(idx);
    }

    pub fn spawn_door_close_in_30(&mut self, s: usize) {
        let d = Door { kind: DoorType::Normal, sector: s, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
        let idx = self.add_mover(Mover::Door(d));
        self.level.m.sectors[s].specialdata = Some(idx);
        self.level.m.sectors[s].special = 0;
    }

    pub fn spawn_door_raise_in_5_mins(&mut self, s: usize) {
        let top = self.find_lowest_ceiling_surrounding(s).wrapping_sub(4 * FRACUNIT);
        let d = Door { kind: DoorType::RaiseIn5Mins, sector: s, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        let idx = self.add_mover(Mover::Door(d));
        self.level.m.sectors[s].specialdata = Some(idx);
        self.level.m.sectors[s].special = 0;
    }
}
