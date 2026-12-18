//! Floors, stairs, donuts (chapter 08 §6).
use super::*;
use super::spec::MoveResult;
use crate::data::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloorType {
    LowerFloor = 0, LowerFloorToLowest = 1, TurboLower = 2, RaiseFloor = 3, RaiseFloorToNearest = 4, RaiseToTexture = 5,
    LowerAndChange = 6, RaiseFloor24 = 7, RaiseFloor24AndChange = 8, RaiseFloorCrush = 9, RaiseFloorTurbo = 10, DonutRaise = 11, RaiseFloor512 = 12,
}
impl FloorType {
    pub fn from_i32(v: i32) -> FloorType {
        use FloorType::*;
        [LowerFloor, LowerFloorToLowest, TurboLower, RaiseFloor, RaiseFloorToNearest, RaiseToTexture, LowerAndChange, RaiseFloor24,
         RaiseFloor24AndChange, RaiseFloorCrush, RaiseFloorTurbo, DonutRaise, RaiseFloor512].get(v as usize).copied().unwrap_or(LowerFloor)
    }
}

#[derive(Clone, Debug)]
pub struct Floor { pub kind: FloorType, pub crush: i32, pub sector: usize, pub direction: i32, pub newspecial: i32, pub texture: i32, pub floordestheight: Fixed, pub speed: Fixed }

const FLOORSPEED: Fixed = FRACUNIT;

impl Game {
    fn floor(&mut self, idx: usize) -> &mut Floor {
        match self.level.movers[idx].as_mut() { Some(Mover::Floor(f)) => f, _ => unreachable!() }
    }

    pub fn t_move_floor(&mut self, idx: usize) {
        let f = self.floor(idx).clone();
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 { self.sector_sound(f.sector, SFX_STNMOV); }
        if res == MoveResult::PastDest {
            self.level.m.sectors[f.sector].specialdata = None;
            let f = self.floor(idx).clone();
            if (f.direction == 1 && f.kind == FloorType::DonutRaise) || (f.direction == -1 && f.kind == FloorType::LowerAndChange) {
                let s = &mut self.level.m.sectors[f.sector];
                s.special = f.newspecial;
                s.floorpic = f.texture;
            }
            self.remove_mover(idx);
            self.sector_sound(f.sector, SFX_PSTOP);
        }
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, kind: FloorType) -> bool { self.do_floor(tag, None, kind) }
    pub fn ev_do_floor(&mut self, li: usize, kind: FloorType) -> bool {
        let tag = self.level.m.lines[li].tag;
        self.do_floor(tag, Some(li), kind)
    }

    fn do_floor(&mut self, tag: i32, line: Option<usize>, kind: FloorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let s = secnum as usize;
            if self.level.m.sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let fh = self.level.m.sectors[s].floorheight;
            let mut f = Floor { kind, crush: 0, sector: s, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match kind {
                FloorType::LowerFloor => { f.direction = -1; f.floordestheight = self.find_highest_floor_surrounding(s); }
                FloorType::LowerFloorToLowest => { f.direction = -1; f.floordestheight = self.find_lowest_floor_surrounding(s); }
                FloorType::TurboLower => {
                    f.direction = -1; f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                    if f.floordestheight != fh { f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT); }
                }
                FloorType::RaiseFloorCrush | FloorType::RaiseFloor => {
                    if kind == FloorType::RaiseFloorCrush { f.crush = 1; }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(s);
                    let ch = self.level.m.sectors[s].ceilingheight;
                    if f.floordestheight > ch { f.floordestheight = ch; }
                    if kind == FloorType::RaiseFloorCrush { f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT); }
                }
                FloorType::RaiseFloorTurbo => { f.direction = 1; f.speed = FLOORSPEED * 4; f.floordestheight = self.find_next_highest_floor(s, fh); }
                FloorType::RaiseFloorToNearest => { f.direction = 1; f.floordestheight = self.find_next_highest_floor(s, fh); }
                FloorType::RaiseFloor24 => { f.direction = 1; f.floordestheight = fh.wrapping_add(24 * FRACUNIT); }
                FloorType::RaiseFloor512 => { f.direction = 1; f.floordestheight = fh.wrapping_add(512 * FRACUNIT); }
                FloorType::RaiseFloor24AndChange => {
                    f.direction = 1;
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if let Some(li) = line {
                        let fs = self.level.m.lines[li].frontsector;
                        let (fp, sp) = (self.level.m.sectors[fs].floorpic, self.level.m.sectors[fs].special);
                        self.level.m.sectors[s].floorpic = fp;
                        self.level.m.sectors[s].special = sp;
                    }
                }
                FloorType::RaiseToTexture => {
                    f.direction = 1;
                    let mut minsize = i32::MAX;
                    for &l in self.level.m.sector_lines(s).to_vec().iter() {
                        let line = &self.level.m.lines[l];
                        if line.flags & ML_TWOSIDED == 0 { continue; }
                        for side in 0..2 {
                            let sn = line.sidenum[side];
                            if sn < 0 { continue; }
                            let bt = self.level.m.sides[sn as usize].bottomtexture;
                            let h = self.texture_height(bt);
                            if h < minsize { minsize = h; }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FloorType::LowerAndChange => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                    f.texture = self.level.m.sectors[s].floorpic;
                    let m = &self.level.m;
                    let mut cur = s;
                    let mut i = 0usize;
                    let base = m.sectors[s].lines_start;
                    while i < m.sectors[cur].linecount {
                        let Some(&l) = m.linebuffer.get(base + i) else { break };
                        let line = &m.lines[l];
                        if line.flags & ML_TWOSIDED != 0 {
                            let s0 = line.sidenum[0];
                            let s1 = line.sidenum[1];
                            let front_sec = m.sides[s0 as usize].sector;
                            let other = if front_sec == s { if s1 >= 0 { Some(m.sides[s1 as usize].sector) } else { None } } else { Some(front_sec) };
                            if let Some(o) = other {
                                cur = o;
                                if m.sectors[o].floorheight == f.floordestheight {
                                    f.texture = m.sectors[o].floorpic;
                                    f.newspecial = m.sectors[o].special;
                                    break;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                FloorType::DonutRaise => {}
            }
            let idx = self.add_mover(Mover::Floor(f));
            self.level.m.sectors[s].specialdata = Some(idx);
        }
        rtn
    }

    pub fn texture_height(&self, t: i32) -> Fixed {
        self.tex.textures.get(t.max(0) as usize).map(|t| t.height << FRACBITS).unwrap_or(0)
    }

    /// §6.3 stairs.
    pub fn ev_build_stairs(&mut self, li: usize, turbo: bool) -> bool {
        let tag = self.level.m.lines[li].tag;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let mut s = secnum as usize;
            if self.level.m.sectors[s].specialdata.is_some() { continue; }
            rtn = true;
            let mut height = self.level.m.sectors[s].floorheight.wrapping_add(stairsize);
            let f = Floor { kind: FloorType::LowerFloor, crush: 10, sector: s, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let idx = self.add_mover(Mover::Floor(f));
            self.level.m.sectors[s].specialdata = Some(idx);
            let texture = self.level.m.sectors[s].floorpic;
            loop {
                let mut ok = false;
                for &l in self.level.m.sector_lines(s).to_vec().iter() {
                    let line = &self.level.m.lines[l];
                    if line.flags & ML_TWOSIDED == 0 { continue; }
                    if line.frontsector != s { continue; }
                    let Some(t) = line.backsector else { continue };
                    if self.level.m.sectors[t].floorpic != texture { continue; }
                    height = height.wrapping_add(stairsize);
                    if self.level.m.sectors[t].specialdata.is_some() { continue; }
                    s = t;
                    secnum = t as i32;
                    let f = Floor { kind: FloorType::LowerFloor, crush: 10, sector: s, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let idx = self.add_mover(Mover::Floor(f));
                    self.level.m.sectors[s].specialdata = Some(idx);
                    ok = true;
                    break;
                }
                if !ok { break; }
            }
        }
        rtn
    }

    /// §6.4 donut.
    pub fn ev_do_donut(&mut self, li: usize) -> bool {
        let tag = self.level.m.lines[li].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let s1 = secnum as usize;
            if self.level.m.sectors[s1].specialdata.is_some() { continue; }
            rtn = true;
            let first = match self.level.m.sector_lines(s1).first() { Some(&l) => l, None => break };
            let Some(s2) = self.next_sector(first, s1) else { break };
            for &l in self.level.m.sector_lines(s2).to_vec().iter() {
                let line = &self.level.m.lines[l];
                if line.backsector == Some(s1) { continue; }
                let (dest, pic) = match line.backsector {
                    Some(s3) => (self.level.m.sectors[s3].floorheight, self.level.m.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let f = Floor { kind: FloorType::DonutRaise, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: dest, speed: FLOORSPEED / 2 };
                let idx = self.add_mover(Mover::Floor(f));
                self.level.m.sectors[s2].specialdata = Some(idx);
                let f = Floor { kind: FloorType::LowerFloor, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: dest, speed: FLOORSPEED / 2 };
                let idx = self.add_mover(Mover::Floor(f));
                self.level.m.sectors[s1].specialdata = Some(idx);
                break;
            }
        }
        rtn
    }
}
