//! Ceilings (chapter 08 §7).
use super::*;
use super::spec::MoveResult;
use crate::data::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CeilingType { LowerToFloor = 0, RaiseToHighest = 1, LowerAndCrush = 2, CrushAndRaise = 3, FastCrushAndRaise = 4, SilentCrushAndRaise = 5 }
impl CeilingType {
    pub fn from_i32(v: i32) -> CeilingType {
        use CeilingType::*;
        [LowerToFloor, RaiseToHighest, LowerAndCrush, CrushAndRaise, FastCrushAndRaise, SilentCrushAndRaise].get(v as usize).copied().unwrap_or(LowerToFloor)
    }
}

#[derive(Clone, Debug)]
pub struct Ceiling { pub kind: CeilingType, pub sector: usize, pub bottomheight: Fixed, pub topheight: Fixed, pub speed: Fixed, pub crush: i32, pub direction: i32, pub tag: i32, pub olddirection: i32 }

const CEILSPEED: Fixed = FRACUNIT;

impl Game {
    fn ceiling(&mut self, idx: usize) -> &mut Ceiling {
        match self.level.movers[idx].as_mut() { Some(Mover::Ceiling(c)) => c, _ => unreachable!() }
    }

    pub fn t_move_ceiling(&mut self, idx: usize) {
        let c = self.ceiling(idx).clone();
        match c.direction {
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.kind != CeilingType::SilentCrushAndRaise { self.sector_sound(c.sector, SFX_STNMOV); }
                if res == MoveResult::PastDest {
                    match c.kind {
                        CeilingType::RaiseToHighest => self.remove_active_ceiling(idx),
                        CeilingType::SilentCrushAndRaise => { self.sector_sound(c.sector, SFX_PSTOP); self.ceiling(idx).direction = -1; }
                        CeilingType::FastCrushAndRaise | CeilingType::CrushAndRaise => self.ceiling(idx).direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.kind != CeilingType::SilentCrushAndRaise { self.sector_sound(c.sector, SFX_STNMOV); }
                if res == MoveResult::PastDest {
                    match c.kind {
                        CeilingType::SilentCrushAndRaise => { self.sector_sound(c.sector, SFX_PSTOP); let cc = self.ceiling(idx); cc.speed = CEILSPEED; cc.direction = 1; }
                        CeilingType::CrushAndRaise => { let cc = self.ceiling(idx); cc.speed = CEILSPEED; cc.direction = 1; }
                        CeilingType::FastCrushAndRaise => self.ceiling(idx).direction = 1,
                        CeilingType::LowerAndCrush | CeilingType::LowerToFloor => self.remove_active_ceiling(idx),
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.kind {
                        CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise | CeilingType::LowerAndCrush => self.ceiling(idx).speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    pub fn ev_do_ceiling(&mut self, li: usize, kind: CeilingType) -> bool {
        let tag = self.level.m.lines[li].tag;
        if matches!(kind, CeilingType::FastCrushAndRaise | CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise) {
            self.activate_in_stasis_ceiling(tag);
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let s = secnum as usize;
            if self.level.m.sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let (fh, ch) = (self.level.m.sectors[s].floorheight, self.level.m.sectors[s].ceilingheight);
            let mut c = Ceiling { kind, sector: s, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: 0, tag: self.level.m.sectors[s].tag, olddirection: 0 };
            match kind {
                CeilingType::FastCrushAndRaise => { c.crush = 1; c.topheight = ch; c.bottomheight = fh.wrapping_add(8 * FRACUNIT); c.direction = -1; c.speed = CEILSPEED * 2; }
                CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise => { c.crush = 1; c.topheight = ch; c.bottomheight = fh.wrapping_add(8 * FRACUNIT); c.direction = -1; }
                CeilingType::LowerAndCrush => { c.bottomheight = fh.wrapping_add(8 * FRACUNIT); c.direction = -1; }
                CeilingType::LowerToFloor => { c.bottomheight = fh; c.direction = -1; }
                CeilingType::RaiseToHighest => { c.topheight = self.find_highest_ceiling_surrounding(s); c.direction = 1; }
            }
            let idx = self.add_mover(Mover::Ceiling(c));
            self.level.m.sectors[s].specialdata = Some(idx);
            if let Some(slot) = self.level.activeceilings.iter().position(|x| x.is_none()) {
                self.level.activeceilings[slot] = Some(idx);
            }
        }
        rtn
    }

    fn remove_active_ceiling(&mut self, idx: usize) {
        for i in 0..30 {
            if self.level.activeceilings[i] == Some(idx) {
                let s = self.ceiling(idx).sector;
                self.level.m.sectors[s].specialdata = None;
                self.remove_mover(idx);
                self.level.activeceilings[i] = None;
                break;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(idx) = self.level.activeceilings[i] {
                let c = self.ceiling(idx);
                if c.tag == tag && c.direction == 0 { c.direction = c.olddirection; }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, li: usize) -> bool {
        let tag = self.level.m.lines[li].tag;
        let mut rtn = false;
        for i in 0..30 {
            if let Some(idx) = self.level.activeceilings[i] {
                let c = self.ceiling(idx);
                if c.tag == tag && c.direction != 0 {
                    c.olddirection = c.direction;
                    c.direction = 0;
                    rtn = true;
                }
            }
        }
        rtn
    }
}
