//! Doors, floors, stairs, donut, ceilings, lifts (chapter 08 §5-8).
use super::map::sfx;
use super::world::*;
use crate::fixed::*;
use crate::level::*;

#[derive(PartialEq, Clone, Copy)]
pub enum Res {
    Ok,
    Crushed,
    PastDest,
}

// door types
pub const DT_NORMAL: i32 = 0;
pub const DT_CLOSE30OPEN: i32 = 1;
pub const DT_CLOSE: i32 = 2;
pub const DT_OPEN: i32 = 3;
pub const DT_RAISEIN5: i32 = 4;
pub const DT_BLAZERAISE: i32 = 5;
pub const DT_BLAZEOPEN: i32 = 6;
pub const DT_BLAZECLOSE: i32 = 7;

impl World {
    /// T_MovePlane (§5.1). floor_or_ceiling: 0 floor, 1 ceiling.
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, floor_or_ceiling: i32, direction: i32) -> Res {
        if floor_or_ceiling == 0 {
            let fh = self.level.sectors[sec].floorheight;
            match direction {
                -1 => {
                    if fh.wrapping_sub(speed) < dest {
                        let last = fh;
                        self.level.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crush) {
                            self.level.sectors[sec].floorheight = last;
                            self.change_sector(sec, crush);
                        }
                        return Res::PastDest;
                    } else {
                        let last = fh;
                        self.level.sectors[sec].floorheight = fh.wrapping_sub(speed);
                        if self.change_sector(sec, crush) {
                            self.level.sectors[sec].floorheight = last;
                            self.change_sector(sec, crush);
                            return Res::Crushed;
                        }
                    }
                }
                1 => {
                    if fh.wrapping_add(speed) > dest {
                        let last = fh;
                        self.level.sectors[sec].floorheight = dest;
                        if self.change_sector(sec, crush) {
                            self.level.sectors[sec].floorheight = last;
                            self.change_sector(sec, crush);
                        }
                        return Res::PastDest;
                    } else {
                        let last = fh;
                        self.level.sectors[sec].floorheight = fh.wrapping_add(speed);
                        if self.change_sector(sec, crush) {
                            if crush == 1 {
                                return Res::Crushed;
                            }
                            self.level.sectors[sec].floorheight = last;
                            self.change_sector(sec, crush);
                            return Res::Crushed;
                        }
                    }
                }
                _ => {}
            }
        } else {
            let ch = self.level.sectors[sec].ceilingheight;
            match direction {
                -1 => {
                    if ch.wrapping_sub(speed) < dest {
                        let last = ch;
                        self.level.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crush) {
                            self.level.sectors[sec].ceilingheight = last;
                            self.change_sector(sec, crush);
                        }
                        return Res::PastDest;
                    } else {
                        let last = ch;
                        self.level.sectors[sec].ceilingheight = ch.wrapping_sub(speed);
                        if self.change_sector(sec, crush) {
                            if crush == 1 {
                                return Res::Crushed;
                            }
                            self.level.sectors[sec].ceilingheight = last;
                            self.change_sector(sec, crush);
                            return Res::Crushed;
                        }
                    }
                }
                1 => {
                    if ch.wrapping_add(speed) > dest {
                        let last = ch;
                        self.level.sectors[sec].ceilingheight = dest;
                        if self.change_sector(sec, crush) {
                            self.level.sectors[sec].ceilingheight = last;
                            self.change_sector(sec, crush);
                        }
                        return Res::PastDest;
                    } else {
                        self.level.sectors[sec].ceilingheight = ch.wrapping_add(speed);
                        self.change_sector(sec, crush);
                    }
                }
                _ => {}
            }
        }
        Res::Ok
    }

    fn sec_sound(&mut self, sec: usize, s: i32) {
        self.start_sound(SoundOrigin::Sector(sec), s);
    }

    // ---------------------------------------------------------------- doors

    pub fn t_vertical_door(&mut self, id: MoverId) {
        let MoverKind::Door(mut d) = *self.mover(id) else { return };
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.ty {
                        DT_BLAZERAISE => {
                            d.direction = -1;
                            self.sec_sound(d.sector, sfx::BDCLS);
                        }
                        DT_NORMAL => {
                            d.direction = -1;
                            self.sec_sound(d.sector, sfx::DORCLS);
                        }
                        DT_CLOSE30OPEN => {
                            d.direction = 1;
                            self.sec_sound(d.sector, sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.ty == DT_RAISEIN5 {
                    d.direction = 1;
                    d.ty = DT_NORMAL;
                    self.sec_sound(d.sector, sfx::DOROPN);
                }
            }
            -1 => {
                let fh = self.level.sectors[d.sector].floorheight;
                let res = self.move_plane(d.sector, d.speed, fh, 0, 1, d.direction);
                // re-read: the move can't change this mover, but keep d current
                if res == Res::PastDest {
                    match d.ty {
                        DT_BLAZERAISE | DT_BLAZECLOSE => {
                            self.level.sectors[d.sector].specialdata = None;
                            self.remove_mover(id);
                            self.sec_sound(d.sector, sfx::BDCLS);
                        }
                        DT_NORMAL | DT_CLOSE => {
                            self.level.sectors[d.sector].specialdata = None;
                            self.remove_mover(id);
                        }
                        DT_CLOSE30OPEN => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == Res::Crushed {
                    match d.ty {
                        DT_BLAZECLOSE | DT_CLOSE => {}
                        _ => {
                            d.direction = 1;
                            self.sec_sound(d.sector, sfx::DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(d.sector, d.speed, d.topheight, 0, 1, d.direction);
                if res == Res::PastDest {
                    match d.ty {
                        DT_BLAZERAISE | DT_NORMAL => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        DT_CLOSE30OPEN | DT_BLAZEOPEN | DT_OPEN => {
                            self.level.sectors[d.sector].specialdata = None;
                            self.remove_mover(id);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if let MoverKind::Door(dd) = self.mover_mut(id) {
            *dd = d;
        }
    }

    pub fn ev_do_locked_door(&mut self, line: usize, ty: i32, thing: MobjId) -> bool {
        let Some(p) = self.mo(thing).player else { return false };
        let special = self.level.lines[line].special;
        let (ok, msg) = match special {
            99 | 133 => (self.players[p].cards[0] || self.players[p].cards[3], "need blue key for switch"),
            134 | 135 => (self.players[p].cards[2] || self.players[p].cards[5], "need red key for switch"),
            136 | 137 => (self.players[p].cards[1] || self.players[p].cards[4], "need yellow key for switch"),
            _ => (true, ""),
        };
        if !ok {
            self.players[p].message = Some(self.info.text(msg).to_string());
            self.start_sound(SoundOrigin::None, sfx::OOF);
            return false;
        }
        self.ev_do_door(line, ty)
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, ty: i32) -> bool {
        self.ev_do_door_impl(tag, ty)
    }
    pub fn ev_do_door(&mut self, line: usize, ty: i32) -> bool {
        let tag = self.level.lines[line].tag;
        self.ev_do_door_impl(tag, ty)
    }

    fn ev_do_door_impl(&mut self, tag: i32, ty: i32) -> bool {
        let mut rtn = false;
        for secnum in 0..self.level.numrealsectors {
            if self.level.sectors[secnum].tag != tag {
                continue;
            }
            if self.level.sectors[secnum].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut d = Door { ty, sector: secnum, speed: 2 * FRACUNIT, topwait: 150, ..Default::default() };
            match ty {
                DT_BLAZECLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(secnum).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = 8 * FRACUNIT;
                }
                DT_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(secnum).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                }
                DT_CLOSE30OPEN => {
                    d.topheight = self.level.sectors[secnum].ceilingheight;
                    d.direction = -1;
                }
                DT_BLAZERAISE | DT_BLAZEOPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(secnum).wrapping_sub(4 * FRACUNIT);
                    d.speed = 8 * FRACUNIT;
                }
                DT_NORMAL | DT_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(secnum).wrapping_sub(4 * FRACUNIT);
                }
                _ => {}
            }
            let id = self.add_thinker_mover(MoverKind::Door(d));
            self.level.sectors[secnum].specialdata = Some(id);
            let ch = self.level.sectors[secnum].ceilingheight;
            match ty {
                DT_BLAZECLOSE => self.sec_sound(secnum, sfx::BDCLS),
                DT_CLOSE | DT_CLOSE30OPEN => self.sec_sound(secnum, sfx::DORCLS),
                DT_BLAZERAISE | DT_BLAZEOPEN => {
                    if d.topheight != ch {
                        self.sec_sound(secnum, sfx::BDOPN)
                    }
                }
                DT_NORMAL | DT_OPEN => {
                    if d.topheight != ch {
                        self.sec_sound(secnum, sfx::DOROPN)
                    }
                }
                _ => {}
            }
        }
        rtn
    }

    /// EV_VerticalDoor: direct doors (§5.4).
    pub fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let special = self.level.lines[line].special;
        let player = self.mo(thing).player;
        let need = match special {
            26 | 32 => Some((0usize, 3usize, "need blue key for door")),
            27 | 34 => Some((1, 4, "need yellow key for door")),
            28 | 33 => Some((2, 5, "need red key for door")),
            _ => None,
        };
        if let Some((c, s, msg)) = need {
            let Some(p) = player else { return };
            if !self.players[p].cards[c] && !self.players[p].cards[s] {
                self.players[p].message = Some(self.info.text(msg).to_string());
                self.start_sound(SoundOrigin::None, sfx::OOF);
                return;
            }
        }
        let side1 = self.level.lines[line].sidenum[1];
        if side1 < 0 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.level.sides[side1 as usize].sector;
        if let Some(sd) = self.level.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                let m = &mut self.movers[sd as usize].kind;
                let get = |m: &MoverKind| -> i32 {
                    match m {
                        MoverKind::Door(d) => d.direction,
                        MoverKind::Plat(p) => p.wait,
                        MoverKind::Ceiling(c) => c.speed,
                        MoverKind::Floor(f) => f.newspecial,
                        MoverKind::Flash(l) => l.count,
                        MoverKind::Strobe(l) => l.count,
                        MoverKind::Glow(l) => l.minlight,
                        MoverKind::Fire(l) => l.count,
                    }
                };
                let cur = get(m);
                let newv = if cur == -1 {
                    Some(1)
                } else if player.is_some() {
                    Some(-1)
                } else {
                    None
                };
                if let Some(v) = newv {
                    match m {
                        MoverKind::Door(d) => d.direction = v,
                        MoverKind::Plat(p) => p.wait = v,
                        MoverKind::Ceiling(c) => c.speed = v,
                        MoverKind::Floor(f) => f.newspecial = v,
                        MoverKind::Flash(l) => l.count = v,
                        MoverKind::Strobe(l) => l.count = v,
                        MoverKind::Glow(l) => l.minlight = v,
                        MoverKind::Fire(l) => l.count = v,
                    }
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sec_sound(sec, sfx::BDOPN),
            _ => self.sec_sound(sec, sfx::DOROPN),
        }
        let mut d = Door { sector: sec, direction: 1, speed: 2 * FRACUNIT, topwait: 150, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.ty = DT_NORMAL,
            31 | 32 | 33 | 34 => {
                d.ty = DT_OPEN;
                self.level.lines[line].special = 0;
            }
            117 => {
                d.ty = DT_BLAZERAISE;
                d.speed = 8 * FRACUNIT;
            }
            118 => {
                d.ty = DT_BLAZEOPEN;
                self.level.lines[line].special = 0;
                d.speed = 8 * FRACUNIT;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let id = self.add_thinker_mover(MoverKind::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
    }

    pub fn spawn_door_close_in30(&mut self, sec: usize) {
        let d = Door { sector: sec, direction: 0, ty: DT_NORMAL, speed: 2 * FRACUNIT, topcountdown: 30 * 35, ..Default::default() };
        let id = self.add_thinker_mover(MoverKind::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
        self.level.sectors[sec].special = 0;
    }

    pub fn spawn_door_raise_in5(&mut self, sec: usize) {
        let mut d = Door { sector: sec, direction: 2, ty: DT_RAISEIN5, speed: 2 * FRACUNIT, topwait: 150, topcountdown: 5 * 60 * 35, ..Default::default() };
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let id = self.add_thinker_mover(MoverKind::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
        self.level.sectors[sec].special = 0;
    }

    // ---------------------------------------------------------------- floors

    pub fn t_move_floor(&mut self, id: MoverId) {
        let MoverKind::Floor(f) = *self.mover(id) else { return };
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 {
            self.sec_sound(f.sector, sfx::STNMOV);
        }
        // re-read in case a direct door changed newspecial meanwhile (it can't during move_plane)
        let MoverKind::Floor(f) = *self.mover(id) else { return };
        if res == Res::PastDest {
            self.level.sectors[f.sector].specialdata = None;
            if f.direction == 1 && f.ty == 11 {
                self.level.sectors[f.sector].special = f.newspecial;
                self.level.sectors[f.sector].floorpic = f.texture;
            } else if f.direction == -1 && f.ty == 6 {
                self.level.sectors[f.sector].special = f.newspecial;
                self.level.sectors[f.sector].floorpic = f.texture;
            }
            self.remove_mover(id);
            self.sec_sound(f.sector, sfx::PSTOP);
        }
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, ty: i32) -> bool {
        self.ev_do_floor_impl(None, tag, ty)
    }
    pub fn ev_do_floor(&mut self, line: usize, ty: i32) -> bool {
        let tag = self.level.lines[line].tag;
        self.ev_do_floor_impl(Some(line), tag, ty)
    }

    fn ev_do_floor_impl(&mut self, line: Option<usize>, tag: i32, ty: i32) -> bool {
        let mut rtn = false;
        for secnum in 0..self.level.numrealsectors {
            if self.level.sectors[secnum].tag != tag {
                continue;
            }
            if self.level.sectors[secnum].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = self.level.sectors[secnum].clone();
            let mut f = FloorMove { ty, crush: 0, sector: secnum, ..Default::default() };
            match ty {
                0 => {
                    f.direction = -1;
                    f.speed = FRACUNIT;
                    f.floordestheight = self.find_highest_floor_surrounding(secnum);
                }
                1 => {
                    f.direction = -1;
                    f.speed = FRACUNIT;
                    f.floordestheight = self.find_lowest_floor_surrounding(secnum);
                }
                2 => {
                    f.direction = -1;
                    f.speed = FRACUNIT * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(secnum);
                    if f.floordestheight != s.floorheight {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                9 | 3 => {
                    f.crush = (ty == 9) as i32;
                    f.direction = 1;
                    f.speed = FRACUNIT;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(secnum);
                    if f.floordestheight > s.ceilingheight {
                        f.floordestheight = s.ceilingheight;
                    }
                    if ty == 9 {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                10 => {
                    f.direction = 1;
                    f.speed = FRACUNIT * 4;
                    f.floordestheight = self.find_next_highest_floor(secnum, s.floorheight);
                }
                4 => {
                    f.direction = 1;
                    f.speed = FRACUNIT;
                    f.floordestheight = self.find_next_highest_floor(secnum, s.floorheight);
                }
                7 => {
                    f.direction = 1;
                    f.speed = FRACUNIT;
                    f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                }
                12 => {
                    f.direction = 1;
                    f.speed = FRACUNIT;
                    f.floordestheight = s.floorheight.wrapping_add(512 * FRACUNIT);
                }
                8 => {
                    f.direction = 1;
                    f.speed = FRACUNIT;
                    f.floordestheight = s.floorheight.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.level.lines[l].frontsector;
                        self.level.sectors[secnum].floorpic = self.level.sectors[fs].floorpic;
                        self.level.sectors[secnum].special = self.level.sectors[fs].special;
                    }
                }
                5 => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    f.speed = FRACUNIT;
                    for i in 0..s.linecount {
                        let li = self.level.sector_line(secnum, i);
                        let l = self.level.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            for side in 0..2 {
                                let sn = l.sidenum[side];
                                if sn < 0 {
                                    continue;
                                }
                                let bt = self.level.sides[sn as usize].bottomtexture;
                                if bt >= 0 {
                                    let h = self.textureheights.get(bt as usize).copied().unwrap_or(0);
                                    if h < minsize {
                                        minsize = h;
                                    }
                                }
                            }
                        }
                    }
                    f.floordestheight = s.floorheight.wrapping_add(minsize);
                }
                6 => {
                    f.direction = -1;
                    f.speed = FRACUNIT;
                    f.floordestheight = self.find_lowest_floor_surrounding(secnum);
                    f.texture = s.floorpic;
                    // walk lines, possibly past the end (decision 32)
                    let mut i: usize = 0;
                    let mut count = s.linecount;
                    let base = s.lines_start;
                    while i < count {
                        let gi = base + i;
                        if gi >= self.level.sector_lines.len() {
                            break;
                        }
                        let li = self.level.sector_lines[gi];
                        let l = self.level.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            let other = if l.frontsector == secnum {
                                l.sidenum[1]
                            } else {
                                l.sidenum[0]
                            };
                            if other >= 0 {
                                let osec = self.level.sides[other as usize].sector;
                                if self.level.sectors[osec].floorheight == f.floordestheight {
                                    f.texture = self.level.sectors[osec].floorpic;
                                    f.newspecial = self.level.sectors[osec].special;
                                    break;
                                }
                                count = self.level.sectors[osec].linecount;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            let id = self.add_thinker_mover(MoverKind::Floor(f));
            self.level.sectors[secnum].specialdata = Some(id);
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, line: usize, fast: bool) -> bool {
        let tag = self.level.lines[line].tag;
        let (speed, stairsize) = if fast { (FRACUNIT * 4, 16 * FRACUNIT) } else { (FRACUNIT / 4, 8 * FRACUNIT) };
        let mut rtn = false;
        let mut secnum: i32 = -1;
        loop {
            // P_FindSectorFromLineTag from secnum
            let mut next = None;
            for s in (secnum + 1) as usize..self.level.numrealsectors {
                if self.level.sectors[s].tag == tag {
                    next = Some(s);
                    break;
                }
            }
            let Some(s0) = next else { break };
            secnum = s0 as i32;
            if self.level.sectors[s0].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.level.sectors[s0].floorheight.wrapping_add(stairsize);
            let f = FloorMove { ty: 0, crush: 10, sector: s0, direction: 1, speed, floordestheight: height, ..Default::default() };
            let id = self.add_thinker_mover(MoverKind::Floor(f));
            self.level.sectors[s0].specialdata = Some(id);
            let texture = self.level.sectors[s0].floorpic;
            let mut sec = s0;
            loop {
                let mut ok = false;
                let lc = self.level.sectors[sec].linecount;
                for i in 0..lc {
                    let li = self.level.sector_line(sec, i);
                    let l = self.level.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    let tsec = self.level.sides[l.sidenum[0] as usize].sector;
                    if sec != tsec {
                        continue;
                    }
                    if l.sidenum[1] < 0 {
                        continue;
                    }
                    let tsec = self.level.sides[l.sidenum[1] as usize].sector;
                    if self.level.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.level.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = FloorMove { ty: 0, crush: 10, sector: tsec, direction: 1, speed, floordestheight: height, ..Default::default() };
                    let id = self.add_thinker_mover(MoverKind::Floor(f));
                    self.level.sectors[tsec].specialdata = Some(id);
                    ok = true;
                    break;
                }
                if !ok {
                    break;
                }
            }
        }
        rtn
    }

    pub fn ev_do_donut(&mut self, line: usize) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        for secnum in 0..self.level.numrealsectors {
            if self.level.sectors[secnum].tag != tag {
                continue;
            }
            if self.level.sectors[secnum].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let l0 = self.level.sector_line(secnum, 0);
            let Some(s2) = self.level.get_next_sector(l0, secnum) else { break };
            let lc = self.level.sectors[s2].linecount;
            for i in 0..lc {
                let li = self.level.sector_line(s2, i);
                let l = self.level.lines[li];
                let back = l.backsector;
                if back == Some(secnum) {
                    continue;
                }
                let (dest, pic) = match back {
                    Some(s3) => (self.level.sectors[s3].floorheight, self.level.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let f = FloorMove { ty: 11, crush: 0, sector: s2, direction: 1, speed: FRACUNIT / 2, texture: pic, newspecial: 0, floordestheight: dest };
                let id = self.add_thinker_mover(MoverKind::Floor(f));
                self.level.sectors[s2].specialdata = Some(id);
                let f = FloorMove { ty: 0, crush: 0, sector: secnum, direction: -1, speed: FRACUNIT / 2, floordestheight: dest, ..Default::default() };
                let id = self.add_thinker_mover(MoverKind::Floor(f));
                self.level.sectors[secnum].specialdata = Some(id);
                break;
            }
        }
        rtn
    }

    // ---------------------------------------------------------------- ceilings

    pub fn t_move_ceiling(&mut self, id: MoverId) {
        let MoverKind::Ceiling(mut c) = *self.mover(id) else { return };
        match c.direction {
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, 0, 1, c.direction);
                if self.leveltime & 7 == 0 && c.ty != 5 {
                    self.sec_sound(c.sector, sfx::STNMOV);
                }
                if res == Res::PastDest {
                    match c.ty {
                        1 => {
                            self.remove_active_ceiling(id, &c);
                            return;
                        }
                        5 => {
                            self.sec_sound(c.sector, sfx::PSTOP);
                            c.direction = -1;
                        }
                        4 | 3 => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, 1, c.direction);
                if self.leveltime & 7 == 0 && c.ty != 5 {
                    self.sec_sound(c.sector, sfx::STNMOV);
                }
                if res == Res::PastDest {
                    match c.ty {
                        5 => {
                            self.sec_sound(c.sector, sfx::PSTOP);
                            c.speed = FRACUNIT;
                            c.direction = 1;
                        }
                        3 => {
                            c.speed = FRACUNIT;
                            c.direction = 1;
                        }
                        4 => c.direction = 1,
                        2 | 0 => {
                            self.remove_active_ceiling(id, &c);
                            return;
                        }
                        _ => {}
                    }
                } else if res == Res::Crushed {
                    match c.ty {
                        5 | 3 | 2 => c.speed = FRACUNIT / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if let MoverKind::Ceiling(cc) = self.mover_mut(id) {
            *cc = c;
        }
    }

    fn remove_active_ceiling(&mut self, id: MoverId, c: &Ceiling) {
        if let MoverKind::Ceiling(cc) = self.mover_mut(id) {
            *cc = *c;
        }
        for i in 0..30 {
            if self.activeceilings[i] == Some(id) {
                self.level.sectors[c.sector].specialdata = None;
                self.remove_mover(id);
                self.activeceilings[i] = None;
                return;
            }
        }
        // not listed: stays, arrives again every tic
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let MoverKind::Ceiling(c) = self.mover_mut(id) {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, line: usize) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let MoverKind::Ceiling(c) = self.mover_mut(id) {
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

    pub fn ev_do_ceiling(&mut self, line: usize, ty: i32) -> bool {
        let tag = self.level.lines[line].tag;
        if matches!(ty, 3 | 4 | 5) {
            self.activate_in_stasis_ceiling(tag);
        }
        let mut rtn = false;
        for secnum in 0..self.level.numrealsectors {
            if self.level.sectors[secnum].tag != tag {
                continue;
            }
            if self.level.sectors[secnum].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = self.level.sectors[secnum].clone();
            let mut c = Ceiling { ty, sector: secnum, crush: 0, tag, ..Default::default() };
            match ty {
                4 => {
                    c.crush = 1;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight.wrapping_add(8 * FRACUNIT);
                    c.direction = -1;
                    c.speed = FRACUNIT * 2;
                }
                5 | 3 | 0 | 2 => {
                    if ty == 5 || ty == 3 {
                        c.crush = 1;
                        c.topheight = s.ceilingheight;
                    }
                    c.bottomheight = s.floorheight;
                    if ty != 0 {
                        c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT);
                    }
                    c.direction = -1;
                    c.speed = FRACUNIT;
                }
                1 => {
                    c.topheight = self.find_highest_ceiling_surrounding(secnum);
                    c.direction = 1;
                    c.speed = FRACUNIT;
                }
                _ => {}
            }
            let id = self.add_thinker_mover(MoverKind::Ceiling(c));
            self.level.sectors[secnum].specialdata = Some(id);
            for i in 0..30 {
                if self.activeceilings[i].is_none() {
                    self.activeceilings[i] = Some(id);
                    if let MoverKind::Ceiling(cc) = self.mover_mut(id) {
                        cc.listed = true;
                    }
                    break;
                }
            }
        }
        rtn
    }

    // ---------------------------------------------------------------- lifts

    pub fn t_plat_raise(&mut self, id: MoverId) {
        let MoverKind::Plat(mut p) = *self.mover(id) else { return };
        if p.in_stasis {
            return;
        }
        match p.status {
            0 => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, 0, 1);
                if p.ty == 2 || p.ty == 3 {
                    if self.leveltime & 7 == 0 {
                        self.sec_sound(p.sector, sfx::STNMOV);
                    }
                }
                if res == Res::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = 1;
                    self.sec_sound(p.sector, sfx::PSTART);
                } else if res == Res::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.sec_sound(p.sector, sfx::PSTOP);
                    match p.ty {
                        1 | 4 | 3 | 2 => {
                            self.remove_active_plat(id);
                            return;
                        }
                        _ => {}
                    }
                }
            }
            1 => {
                let res = self.move_plane(p.sector, p.speed, p.low, 0, 0, -1);
                if res == Res::PastDest {
                    p.count = p.wait;
                    p.status = 2;
                    self.sec_sound(p.sector, sfx::PSTOP);
                }
            }
            2 => {
                p.count -= 1;
                if p.count == 0 {
                    if self.level.sectors[p.sector].floorheight == p.low {
                        p.status = 0;
                    } else {
                        p.status = 1;
                    }
                    self.sec_sound(p.sector, sfx::PSTART);
                }
            }
            _ => {}
        }
        if let MoverKind::Plat(pp) = self.mover_mut(id) {
            *pp = p;
        }
    }

    fn remove_active_plat(&mut self, id: MoverId) {
        for i in 0..30 {
            if self.activeplats[i] == Some(id) {
                if let MoverKind::Plat(p) = *self.mover(id) {
                    self.level.sectors[p.sector].specialdata = None;
                }
                self.remove_mover(id);
                self.activeplats[i] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    fn activate_in_stasis_plats(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let MoverKind::Plat(p) = self.mover_mut(id) {
                    if p.tag == tag && p.status == 3 {
                        p.status = p.oldstatus;
                        p.in_stasis = false;
                    }
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, line: usize) {
        let tag = self.level.lines[line].tag;
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let MoverKind::Plat(p) = self.mover_mut(id) {
                    if p.status != 3 && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = 3;
                        p.in_stasis = true;
                    }
                }
            }
        }
    }

    pub fn ev_do_plat(&mut self, line: usize, ty: i32, amount: i32) -> bool {
        let tag = self.level.lines[line].tag;
        if ty == 0 {
            self.activate_in_stasis_plats(tag);
        }
        let mut rtn = false;
        for secnum in 0..self.level.numrealsectors {
            if self.level.sectors[secnum].tag != tag {
                continue;
            }
            if self.level.sectors[secnum].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let s = self.level.sectors[secnum].clone();
            let mut p = Plat { ty, sector: secnum, crush: 0, tag, ..Default::default() };
            let fs = self.level.lines[line].frontsector;
            match ty {
                3 => {
                    p.speed = FRACUNIT / 2;
                    self.level.sectors[secnum].floorpic = self.level.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(secnum, s.floorheight);
                    p.wait = 0;
                    p.status = 0;
                    self.level.sectors[secnum].special = 0;
                    self.sec_sound(secnum, sfx::STNMOV);
                }
                2 => {
                    p.speed = FRACUNIT / 2;
                    self.level.sectors[secnum].floorpic = self.level.sectors[fs].floorpic;
                    p.high = s.floorheight.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = 0;
                    self.sec_sound(secnum, sfx::STNMOV);
                }
                1 | 4 => {
                    p.speed = if ty == 1 { FRACUNIT * 4 } else { FRACUNIT * 8 };
                    p.low = self.find_lowest_floor_surrounding(secnum);
                    if p.low > s.floorheight {
                        p.low = s.floorheight;
                    }
                    p.high = s.floorheight;
                    p.wait = 35 * 3;
                    p.status = 1;
                    self.sec_sound(secnum, sfx::PSTART);
                }
                0 => {
                    p.speed = FRACUNIT;
                    p.low = self.find_lowest_floor_surrounding(secnum);
                    if p.low > s.floorheight {
                        p.low = s.floorheight;
                    }
                    p.high = self.find_highest_floor_surrounding(secnum);
                    if p.high < s.floorheight {
                        p.high = s.floorheight;
                    }
                    p.wait = 35 * 3;
                    p.status = self.p_random() & 1;
                    self.sec_sound(secnum, sfx::PSTART);
                }
                _ => {}
            }
            let id = self.add_thinker_mover(MoverKind::Plat(p));
            self.level.sectors[secnum].specialdata = Some(id);
            let mut added = false;
            for i in 0..30 {
                if self.activeplats[i].is_none() {
                    self.activeplats[i] = Some(id);
                    added = true;
                    break;
                }
            }
            if !added {
                crate::fatal("P_AddActivePlat: no more plats!");
            }
        }
        rtn
    }

    // ---------------------------------------------------------------- neighbor heights (§0.2)

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.level.sectors[sec].floorheight;
        for i in 0..self.level.sectors[sec].linecount {
            let li = self.level.sector_line(sec, i);
            if let Some(o) = self.level.get_next_sector(li, sec) {
                if self.level.sectors[o].floorheight < floor {
                    floor = self.level.sectors[o].floorheight;
                }
            }
        }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for i in 0..self.level.sectors[sec].linecount {
            let li = self.level.sector_line(sec, i);
            if let Some(o) = self.level.get_next_sector(li, sec) {
                if self.level.sectors[o].floorheight > floor {
                    floor = self.level.sectors[o].floorheight;
                }
            }
        }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut height = currentheight;
        let mut heightlist: Vec<Fixed> = Vec::new();
        for i in 0..self.level.sectors[sec].linecount {
            let li = self.level.sector_line(sec, i);
            if let Some(o) = self.level.get_next_sector(li, sec) {
                if self.level.sectors[o].floorheight > height {
                    if heightlist.len() == 22 {
                        crate::fatal("Sector with more than 22 adjoining sectors");
                    }
                    heightlist.push(self.level.sectors[o].floorheight);
                    if heightlist.len() == 22 {
                        height = self.level.sectors[o].floorheight;
                    }
                }
            }
        }
        if heightlist.is_empty() {
            return currentheight;
        }
        *heightlist.iter().min().unwrap()
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = i32::MAX;
        for i in 0..self.level.sectors[sec].linecount {
            let li = self.level.sector_line(sec, i);
            if let Some(o) = self.level.get_next_sector(li, sec) {
                if self.level.sectors[o].ceilingheight < height {
                    height = self.level.sectors[o].ceilingheight;
                }
            }
        }
        height
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for i in 0..self.level.sectors[sec].linecount {
            let li = self.level.sector_line(sec, i);
            if let Some(o) = self.level.get_next_sector(li, sec) {
                if self.level.sectors[o].ceilingheight > height {
                    height = self.level.sectors[o].ceilingheight;
                }
            }
        }
        height
    }
    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for i in 0..self.level.sectors[sec].linecount {
            let li = self.level.sector_line(sec, i);
            if let Some(o) = self.level.get_next_sector(li, sec) {
                if self.level.sectors[o].lightlevel < min {
                    min = self.level.sectors[o].lightlevel;
                }
            }
        }
        min
    }
}
