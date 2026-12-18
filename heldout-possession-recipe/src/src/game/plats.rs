//! Lifts (chapter 08 §8).
use super::*;
use super::spec::MoveResult;
use crate::data::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlatType { PerpetualRaise = 0, DownWaitUpStay = 1, RaiseAndChange = 2, RaiseToNearestAndChange = 3, BlazeDwus = 4 }
impl PlatType {
    pub fn from_i32(v: i32) -> PlatType {
        use PlatType::*;
        [PerpetualRaise, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDwus].get(v as usize).copied().unwrap_or(PerpetualRaise)
    }
}

#[derive(Clone, Debug)]
pub struct Plat { pub sector: usize, pub speed: Fixed, pub low: Fixed, pub high: Fixed, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub kind: PlatType }

const PLATSPEED: Fixed = FRACUNIT;

impl Game {
    fn plat(&mut self, idx: usize) -> &mut Plat {
        match self.level.movers[idx].as_mut() { Some(Mover::Plat(p)) => p, _ => unreachable!() }
    }

    pub fn t_plat_raise(&mut self, idx: usize) {
        let p = self.plat(idx).clone();
        match p.status {
            0 => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, false, 1);
                if matches!(p.kind, PlatType::RaiseAndChange | PlatType::RaiseToNearestAndChange) && self.leveltime & 7 == 0 {
                    self.sector_sound(p.sector, SFX_STNMOV);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    let pp = self.plat(idx);
                    pp.count = pp.wait;
                    pp.status = 1;
                    self.sector_sound(p.sector, SFX_PSTART);
                } else if res == MoveResult::PastDest {
                    let pp = self.plat(idx);
                    pp.count = pp.wait;
                    pp.status = 2;
                    self.sector_sound(p.sector, SFX_PSTOP);
                    if p.kind != PlatType::PerpetualRaise { self.remove_active_plat(idx); }
                }
            }
            1 => {
                let res = self.move_plane(p.sector, p.speed, p.low, 0, false, -1);
                if res == MoveResult::PastDest {
                    let pp = self.plat(idx);
                    pp.count = pp.wait;
                    pp.status = 2;
                    self.sector_sound(p.sector, SFX_PSTOP);
                }
            }
            2 => {
                self.plat(idx).count -= 1;
                if self.plat(idx).count == 0 {
                    let fh = self.level.m.sectors[p.sector].floorheight;
                    self.plat(idx).status = if fh == p.low { 0 } else { 1 };
                    self.sector_sound(p.sector, SFX_PSTART);
                }
            }
            _ => {}
        }
    }

    pub fn ev_do_plat(&mut self, li: usize, kind: PlatType, amount: i32) -> bool {
        let tag = self.level.m.lines[li].tag;
        if kind == PlatType::PerpetualRaise { self.activate_in_stasis(tag); }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let s = secnum as usize;
            if self.level.m.sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let fh = self.level.m.sectors[s].floorheight;
            let mut p = Plat { sector: s, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag, kind };
            let snd;
            match kind {
                PlatType::RaiseToNearestAndChange => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.level.m.sides[self.level.m.lines[li].sidenum[0] as usize].sector;
                    self.level.m.sectors[s].floorpic = self.level.m.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(s, fh);
                    p.status = 0;
                    self.level.m.sectors[s].special = 0;
                    snd = SFX_STNMOV;
                }
                PlatType::RaiseAndChange => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.level.m.sides[self.level.m.lines[li].sidenum[0] as usize].sector;
                    self.level.m.sectors[s].floorpic = self.level.m.sectors[fs].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.status = 0;
                    snd = SFX_STNMOV;
                }
                PlatType::DownWaitUpStay | PlatType::BlazeDwus => {
                    p.speed = if kind == PlatType::BlazeDwus { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > fh { p.low = fh; }
                    p.high = fh;
                    p.wait = 35 * 3;
                    p.status = 1;
                    snd = SFX_PSTART;
                }
                PlatType::PerpetualRaise => {
                    p.low = self.find_lowest_floor_surrounding(s);
                    if p.low > fh { p.low = fh; }
                    p.high = self.find_highest_floor_surrounding(s);
                    if p.high < fh { p.high = fh; }
                    p.wait = 35 * 3;
                    p.status = self.rng.p() & 1;
                    snd = SFX_PSTART;
                }
            }
            let idx = self.add_mover(Mover::Plat(p));
            self.level.m.sectors[s].specialdata = Some(idx);
            self.sector_sound(s, snd);
            match self.level.activeplats.iter().position(|x| x.is_none()) {
                Some(slot) => self.level.activeplats[slot] = Some(idx),
                None => crate::fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    fn activate_in_stasis(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(idx) = self.level.activeplats[i] {
                let p = self.plat(idx);
                if p.tag == tag && p.status == 3 { p.status = p.oldstatus; }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, li: usize) {
        let tag = self.level.m.lines[li].tag;
        for i in 0..30 {
            if let Some(idx) = self.level.activeplats[i] {
                let p = self.plat(idx);
                if p.status != 3 && p.tag == tag { p.oldstatus = p.status; p.status = 3; }
            }
        }
    }

    fn remove_active_plat(&mut self, idx: usize) {
        for i in 0..30 {
            if self.level.activeplats[i] == Some(idx) {
                let s = self.plat(idx).sector;
                self.level.m.sectors[s].specialdata = None;
                self.remove_mover(idx);
                self.level.activeplats[i] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }
}
