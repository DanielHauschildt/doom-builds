//! Sectors and specials (chapter 08).
use super::types::*;
use super::Game;
use crate::data::*;
use crate::fixed::*;
use crate::level::*;

const FLOORSPEED: Fixed = FRACUNIT;
const CEILSPEED: Fixed = FRACUNIT;
const VDOORSPEED: Fixed = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;
const PLATSPEED: Fixed = FRACUNIT;
const PLATWAIT: i32 = 3;
pub const MAXCEILINGS: usize = 30;
pub const MAXPLATS: usize = 30;
pub const MAXBUTTONS: usize = 16;
const BUTTONTIME: i32 = 35;

#[derive(Clone)]
pub struct Anim {
    pub istexture: bool,
    pub basepic: i32,
    pub numpics: i32,
}

fn light16(v: i32) -> i32 {
    v as i16 as i32
}

impl Game {
    // ---------- neighbors ----------

    pub fn next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.level.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == Some(sec) {
            return l.backsector;
        }
        l.frontsector
    }

    fn sec_lines(&self, sec: usize) -> Vec<usize> {
        let s = &self.level.sectors[sec];
        (0..s.line_count).map(|k| self.level.sector_line(sec, k)).collect()
    }

    fn neighbors(&self, sec: usize) -> Vec<usize> {
        self.sec_lines(sec).into_iter().filter_map(|l| self.next_sector(l, sec)).collect()
    }

    fn lowest_floor(&self, sec: usize) -> Fixed {
        let mut f = self.level.sectors[sec].floorheight;
        for o in self.neighbors(sec) {
            f = f.min(self.level.sectors[o].floorheight);
        }
        f
    }

    fn highest_floor(&self, sec: usize) -> Fixed {
        let mut f = -500 * FRACUNIT;
        for o in self.neighbors(sec) {
            f = f.max(self.level.sectors[o].floorheight);
        }
        f
    }

    fn next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut limit = current;
        let mut collected: Vec<Fixed> = Vec::new();
        for o in self.neighbors(sec) {
            let f = self.level.sectors[o].floorheight;
            if f > limit {
                collected.push(f);
                if collected.len() == 23 {
                    crate::fatal("Sector with more than 22 adjoining sectors");
                }
                if collected.len() == 22 {
                    limit = f;
                }
            }
        }
        match collected.iter().min() {
            Some(&m) => m,
            None => {
                if self.version == 1 {
                    0
                } else {
                    current
                }
            }
        }
    }

    fn lowest_ceiling(&self, sec: usize) -> Fixed {
        let mut h = MAXINT;
        for o in self.neighbors(sec) {
            h = h.min(self.level.sectors[o].ceilingheight);
        }
        h
    }

    fn highest_ceiling(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for o in self.neighbors(sec) {
            h = h.max(self.level.sectors[o].ceilingheight);
        }
        h
    }

    fn min_light(&self, sec: usize, max: i32) -> i32 {
        let mut m = max;
        for o in self.neighbors(sec) {
            m = m.min(self.level.sectors[o].lightlevel);
        }
        m
    }

    fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        for i in (start + 1) as usize..self.level.numsectors {
            if self.level.sectors[i].tag == tag {
                return i as i32;
            }
        }
        -1
    }

    fn tagged(&self, tag: i32) -> Vec<usize> {
        (0..self.level.numsectors).filter(|&i| self.level.sectors[i].tag == tag).collect()
    }

    pub fn add_thinker(&mut self, t: Thinker) -> usize {
        self.thinkers.push(t);
        self.thinkers.len() - 1
    }

    fn end_mover(&mut self, idx: usize, sector: usize) {
        self.level.sectors[sector].specialdata = None;
        self.thinkers[idx] = Thinker::Removed;
    }

    fn sec_sound(&mut self, sec: usize, sfx: i32) {
        self.start_sound(SoundOrigin::Sector(sec), sfx);
    }

    // ---------- moving a plane ----------

    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        macro_rules! h {
            () => {
                if ceiling {
                    &mut self.level.sectors[sec].ceilingheight
                } else {
                    &mut self.level.sectors[sec].floorheight
                }
            };
        }
        let last = *h!();
        let beyond = if direction == -1 { last.wrapping_sub(speed) < dest } else { last.wrapping_add(speed) > dest };
        if beyond {
            *h!() = dest;
            if self.change_sector(sec, crunch) {
                *h!() = last;
                self.change_sector(sec, crunch);
            }
            return MoveResult::PastDest;
        }
        *h!() = if direction == -1 { last.wrapping_sub(speed) } else { last.wrapping_add(speed) };
        let flag = self.change_sector(sec, crunch);
        if !flag {
            return MoveResult::Ok;
        }
        if ceiling && direction == 1 {
            return MoveResult::Ok;
        }
        let keeps = direction == 1 && !ceiling || ceiling && direction == -1;
        if keeps && crush == 1 {
            return MoveResult::Crushed;
        }
        *h!() = last;
        self.change_sector(sec, crunch);
        MoveResult::Crushed
    }

    // ---------- thinkers of movers ----------

    pub fn run_mover(&mut self, idx: usize) {
        match self.thinkers[idx].clone() {
            Thinker::Door(mut d) => {
                if self.door_think(idx, &mut d) {
                    self.thinkers[idx] = Thinker::Door(d);
                }
            }
            Thinker::Floor(mut f) => {
                if self.floor_think(idx, &mut f) {
                    self.thinkers[idx] = Thinker::Floor(f);
                }
            }
            Thinker::Ceiling(mut c) => {
                if self.ceiling_think(idx, &mut c) {
                    self.thinkers[idx] = Thinker::Ceiling(c);
                }
            }
            Thinker::Plat(mut p) => {
                if self.plat_think(idx, &mut p) {
                    self.thinkers[idx] = Thinker::Plat(p);
                }
            }
            Thinker::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = f.sector;
                    if self.level.sectors[s].lightlevel == f.maxlight {
                        self.level.sectors[s].lightlevel = f.minlight;
                        f.count = (self.p_random() & f.mintime) + 1;
                    } else {
                        self.level.sectors[s].lightlevel = f.maxlight;
                        f.count = (self.p_random() & f.maxtime) + 1;
                    }
                }
                self.thinkers[idx] = Thinker::Flash(f);
            }
            Thinker::Strobe(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = f.sector;
                    if self.level.sectors[s].lightlevel == f.minlight {
                        self.level.sectors[s].lightlevel = f.maxlight;
                        f.count = f.brighttime;
                    } else {
                        self.level.sectors[s].lightlevel = f.minlight;
                        f.count = f.darktime;
                    }
                }
                self.thinkers[idx] = Thinker::Strobe(f);
            }
            Thinker::Flicker(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let s = f.sector;
                    let l = self.level.sectors[s].lightlevel;
                    self.level.sectors[s].lightlevel = if l - amount < f.minlight { f.minlight } else { light16(f.maxlight - amount) };
                    f.count = 4;
                }
                self.thinkers[idx] = Thinker::Flicker(f);
            }
            Thinker::Glow(mut g) => {
                let s = g.sector;
                let l = &mut self.level.sectors[s].lightlevel;
                if g.direction == -1 {
                    *l = light16(*l - 8);
                    if *l <= g.minlight {
                        *l = light16(*l + 8);
                        g.direction = 1;
                    }
                } else if g.direction == 1 {
                    *l = light16(*l + 8);
                    if *l >= g.maxlight {
                        *l = light16(*l - 8);
                        g.direction = -1;
                    }
                }
                self.thinkers[idx] = Thinker::Glow(g);
            }
            _ => {}
        }
    }

    /// Returns false if the mover has ended.
    fn door_think(&mut self, idx: usize, d: &mut Door) -> bool {
        let s = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        DOOR_BLAZERAISE => {
                            d.direction = -1;
                            self.sec_sound(s, SFX_BDCLS);
                        }
                        DOOR_NORMAL => {
                            d.direction = -1;
                            self.sec_sound(s, SFX_DORCLS);
                        }
                        DOOR_CLOSE30THENOPEN => {
                            d.direction = 1;
                            self.sec_sound(s, SFX_DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == DOOR_RAISEIN5MINS {
                    d.direction = 1;
                    d.type_ = DOOR_NORMAL;
                    self.sec_sound(s, SFX_DOROPN);
                }
            }
            -1 => {
                let floor = self.level.sectors[s].floorheight;
                let res = self.move_plane(s, d.speed, floor, 0, true, -1);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZERAISE | DOOR_BLAZECLOSE => {
                            self.end_mover(idx, s);
                            self.sec_sound(s, SFX_BDCLS);
                            return false;
                        }
                        DOOR_NORMAL | DOOR_CLOSE => {
                            self.end_mover(idx, s);
                            return false;
                        }
                        DOOR_CLOSE30THENOPEN => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.type_ {
                        DOOR_BLAZECLOSE | DOOR_CLOSE => {}
                        _ => {
                            d.direction = 1;
                            self.sec_sound(s, SFX_DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(s, d.speed, d.topheight, 0, true, 1);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZERAISE | DOOR_NORMAL => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        DOOR_CLOSE30THENOPEN | DOOR_BLAZEOPEN | DOOR_OPEN => {
                            self.end_mover(idx, s);
                            return false;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        true
    }

    fn floor_think(&mut self, idx: usize, f: &mut FloorMove) -> bool {
        let s = f.sector;
        let res = self.move_plane(s, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.sec_sound(s, SFX_STNMOV);
        }
        if res == MoveResult::PastDest {
            if (f.direction == 1 && f.type_ == FLOOR_DONUTRAISE) || (f.direction == -1 && f.type_ == FLOOR_LOWERANDCHANGE) {
                self.level.sectors[s].special = f.newspecial;
                self.level.sectors[s].floorpic = f.texture;
            }
            self.end_mover(idx, s);
            if self.version != 1 {
                self.sec_sound(s, SFX_PSTOP);
            }
            return false;
        }
        true
    }

    fn ceiling_think(&mut self, idx: usize, c: &mut Ceiling) -> bool {
        let s = c.sector;
        match c.direction {
            1 => {
                let res = self.move_plane(s, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENTCRUSHANDRAISE {
                    self.sec_sound(s, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CEIL_RAISETOHIGHEST => {
                            if self.remove_active_ceiling(idx, c) {
                                return false;
                            }
                        }
                        CEIL_SILENTCRUSHANDRAISE => {
                            self.sec_sound(s, SFX_PSTOP);
                            c.direction = -1;
                        }
                        CEIL_FASTCRUSHANDRAISE | CEIL_CRUSHANDRAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(s, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENTCRUSHANDRAISE {
                    self.sec_sound(s, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CEIL_SILENTCRUSHANDRAISE => {
                            self.sec_sound(s, SFX_PSTOP);
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CEIL_CRUSHANDRAISE => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CEIL_FASTCRUSHANDRAISE => c.direction = 1,
                        CEIL_LOWERANDCRUSH | CEIL_LOWERTOFLOOR => {
                            if self.remove_active_ceiling(idx, c) {
                                return false;
                            }
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.type_ {
                        CEIL_SILENTCRUSHANDRAISE | CEIL_CRUSHANDRAISE | CEIL_LOWERANDCRUSH => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        true
    }

    /// Ends a listed ceiling. Returns false if it isn't listed (it then stays).
    fn remove_active_ceiling(&mut self, idx: usize, c: &Ceiling) -> bool {
        for k in 0..MAXCEILINGS {
            if self.activeceilings[k] == Some(idx) {
                self.end_mover(idx, c.sector);
                self.activeceilings[k] = None;
                return true;
            }
        }
        false
    }

    fn plat_think(&mut self, idx: usize, p: &mut Plat) -> bool {
        let s = p.sector;
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(s, p.speed, p.high, p.crush, false, 1);
                if (p.type_ == PLAT_RAISEANDCHANGE || p.type_ == PLAT_RAISETONEARESTANDCHANGE) && self.leveltime & 7 == 0 {
                    self.sec_sound(s, SFX_STNMOV);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PLAT_DOWN;
                    self.sec_sound(s, SFX_PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sec_sound(s, SFX_PSTOP);
                    let ends = match p.type_ {
                        PLAT_BLAZEDWUS | PLAT_DOWNWAITUPSTAY => true,
                        PLAT_RAISEANDCHANGE | PLAT_RAISETONEARESTANDCHANGE => self.version != 1,
                        _ => false,
                    };
                    if ends {
                        self.remove_active_plat(idx, s);
                        return false;
                    }
                }
            }
            PLAT_DOWN => {
                let res = self.move_plane(s, p.speed, p.low, 0, false, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sec_sound(s, SFX_PSTOP);
                }
            }
            PLAT_WAITING => {
                p.count = p.count.wrapping_sub(1);
                if p.count == 0 {
                    p.status = if self.level.sectors[s].floorheight == p.low { PLAT_UP } else { PLAT_DOWN };
                    self.sec_sound(s, SFX_PSTART);
                }
            }
            _ => {}
        }
        true
    }

    fn remove_active_plat(&mut self, idx: usize, sector: usize) {
        for k in 0..MAXPLATS {
            if self.activeplats[k] == Some(idx) {
                self.end_mover(idx, sector);
                self.activeplats[k] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    // ---------- doors ----------

    pub fn ev_do_door(&mut self, tag: i32, _line: Option<usize>, type_: i32) -> bool {
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut d = Door { type_, sector: s, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let ceil = self.level.sectors[s].ceilingheight;
            match type_ {
                DOOR_BLAZECLOSE => {
                    d.topheight = self.lowest_ceiling(s).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.sec_sound(s, SFX_BDCLS);
                }
                DOOR_CLOSE => {
                    d.topheight = self.lowest_ceiling(s).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.sec_sound(s, SFX_DORCLS);
                }
                DOOR_CLOSE30THENOPEN => {
                    d.topheight = ceil;
                    d.direction = -1;
                    self.sec_sound(s, SFX_DORCLS);
                }
                DOOR_BLAZERAISE | DOOR_BLAZEOPEN => {
                    d.direction = 1;
                    d.topheight = self.lowest_ceiling(s).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ceil {
                        self.sec_sound(s, SFX_BDOPN);
                    }
                }
                _ => {
                    d.direction = 1;
                    d.topheight = self.lowest_ceiling(s).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ceil {
                        self.sec_sound(s, SFX_DOROPN);
                    }
                }
            }
            let idx = self.add_thinker(Thinker::Door(d));
            self.level.sectors[s].specialdata = Some(idx);
        }
        rtn
    }

    fn has_key(&self, p: usize, card: usize, skull: usize) -> bool {
        self.players[p].cards[card] || self.players[p].cards[skull]
    }

    fn key_check(&mut self, thing: MobjId, special: i32, door: bool) -> bool {
        let Some(p) = self.mobjs[thing as usize].player else { return false };
        let (ok, key) = match special {
            99 | 133 | 26 | 32 => (self.has_key(p, 0, 3), if door { "need blue key for door" } else { "need blue key for switch" }),
            134 | 135 | 28 | 33 => (self.has_key(p, 2, 5), if door { "need red key for door" } else { "need red key for switch" }),
            136 | 137 | 27 | 34 => (self.has_key(p, 1, 4), if door { "need yellow key for door" } else { "need yellow key for switch" }),
            _ => (true, ""),
        };
        if !ok {
            self.set_message(p, key);
            self.start_sound(SoundOrigin::None, SFX_OOF);
        }
        ok
    }

    fn ev_do_locked_door(&mut self, line: usize, type_: i32, thing: MobjId) -> bool {
        let special = self.level.lines[line].special;
        if !self.key_check(thing, special, false) {
            return false;
        }
        let tag = self.level.lines[line].tag;
        self.ev_do_door(tag, Some(line), type_)
    }

    fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let special = self.level.lines[line].special;
        if matches!(special, 26 | 27 | 28 | 32 | 33 | 34) && !self.key_check(thing, special, true) {
            return;
        }
        let back = self.level.lines[line].sidenum[1];
        if back == -1 {
            crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let s = self.level.sides[back as usize].sector;
        let isplayer = self.mobjs[thing as usize].player.is_some();
        if let Some(sd) = self.level.sectors[s].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                // the field at the place of the door's direction
                let get = |t: &Thinker| -> i32 {
                    match t {
                        Thinker::Door(d) => d.direction,
                        Thinker::Plat(p) => p.wait,
                        Thinker::Ceiling(c) => c.speed,
                        Thinker::Floor(f) => f.newspecial,
                        _ => 0,
                    }
                };
                let v = get(&self.thinkers[sd]);
                let nv = if v == -1 {
                    1
                } else if isplayer {
                    -1
                } else {
                    return;
                };
                match &mut self.thinkers[sd] {
                    Thinker::Door(d) => d.direction = nv,
                    Thinker::Plat(p) => p.wait = nv,
                    Thinker::Ceiling(c) => c.speed = nv,
                    Thinker::Floor(f) => f.newspecial = nv,
                    _ => {}
                }
                return;
            }
        }
        if special == 117 || special == 118 {
            self.sec_sound(s, SFX_BDOPN);
        } else {
            self.sec_sound(s, SFX_DOROPN);
        }
        let mut d = Door { type_: DOOR_NORMAL, sector: s, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DOOR_NORMAL,
            31..=34 => {
                d.type_ = DOOR_OPEN;
                self.level.lines[line].special = 0;
            }
            117 => {
                d.type_ = DOOR_BLAZERAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.type_ = DOOR_BLAZEOPEN;
                d.speed = VDOORSPEED * 4;
                self.level.lines[line].special = 0;
            }
            _ => {}
        }
        d.topheight = self.lowest_ceiling(s).wrapping_sub(4 * FRACUNIT);
        let idx = self.add_thinker(Thinker::Door(d));
        self.level.sectors[s].specialdata = Some(idx);
    }

    // ---------- floors ----------

    pub fn ev_do_floor(&mut self, tag: i32, line: Option<usize>, type_: i32) -> bool {
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let fh = self.level.sectors[s].floorheight;
            let mut f = FloorMove { type_, crush: 0, sector: s, direction: 1, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match type_ {
                FLOOR_LOWER => {
                    f.direction = -1;
                    f.floordestheight = self.highest_floor(s);
                }
                FLOOR_LOWERTOLOWEST => {
                    f.direction = -1;
                    f.floordestheight = self.lowest_floor(s);
                }
                FLOOR_TURBOLOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.highest_floor(s);
                    if self.version == 1 || f.floordestheight != fh {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FLOOR_RAISECRUSH | FLOOR_RAISE => {
                    if type_ == FLOOR_RAISECRUSH {
                        f.crush = 1;
                    }
                    f.floordestheight = self.lowest_ceiling(s);
                    if f.floordestheight > self.level.sectors[s].ceilingheight {
                        f.floordestheight = self.level.sectors[s].ceilingheight;
                    }
                    if type_ == FLOOR_RAISECRUSH {
                        f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT);
                    }
                }
                FLOOR_RAISETURBO => {
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.next_highest_floor(s, fh);
                }
                FLOOR_RAISETONEAREST => {
                    f.floordestheight = self.next_highest_floor(s, fh);
                }
                FLOOR_RAISE24 => f.floordestheight = fh.wrapping_add(24 * FRACUNIT),
                FLOOR_RAISE512 => f.floordestheight = fh.wrapping_add(512 * FRACUNIT),
                FLOOR_RAISE24ANDCHANGE => {
                    f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        let fs = self.level.lines[l].frontsector.unwrap_or(0);
                        self.level.sectors[s].floorpic = self.level.sectors[fs].floorpic;
                        self.level.sectors[s].special = self.level.sectors[fs].special;
                    }
                }
                FLOOR_RAISETOTEXTURE => {
                    let mut minsize = MAXINT;
                    for l in self.sec_lines(s) {
                        let ld = self.level.lines[l];
                        if ld.flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        for side in 0..2 {
                            let sn = ld.sidenum[side];
                            if sn < 0 {
                                continue;
                            }
                            let t = self.level.sides[sn as usize].bottomtexture;
                            let h = self.gfx.textures[t as usize].height << FRACBITS;
                            if h < minsize {
                                minsize = h;
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FLOOR_LOWERANDCHANGE => {
                    f.direction = -1;
                    f.floordestheight = self.lowest_floor(s);
                    f.texture = self.level.sectors[s].floorpic;
                    self.lower_and_change_search(s, &mut f);
                }
                _ => {}
            }
            let idx = self.add_thinker(Thinker::Floor(f));
            self.level.sectors[s].specialdata = Some(idx);
        }
        rtn
    }

    fn lower_and_change_search(&mut self, secnum: usize, f: &mut FloorMove) {
        let start = self.level.sectors[secnum].line_start;
        let mut count = self.level.sectors[secnum].line_count;
        let mut i = 0;
        while i < count && start + i < self.level.linebuffer.len() {
            let l = self.level.linebuffer[start + i];
            let ld = self.level.lines[l];
            i += 1;
            if ld.flags & ML_TWOSIDED == 0 {
                continue;
            }
            let front = self.level.sides[ld.sidenum[0] as usize].sector;
            let other = if front == secnum {
                if ld.sidenum[1] < 0 {
                    continue;
                }
                self.level.sides[ld.sidenum[1] as usize].sector
            } else {
                front
            };
            if self.version == 1 || self.level.sectors[other].floorheight == f.floordestheight {
                f.texture = self.level.sectors[other].floorpic;
                f.newspecial = self.level.sectors[other].special;
                return;
            }
            count = self.level.sectors[other].line_count;
        }
    }

    fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut rtn = false;
        let mut secnum = -1i32;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut sec = secnum as usize;
            if self.level.sectors[sec].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.level.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = FloorMove { type_: FLOOR_LOWER, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let idx = self.add_thinker(Thinker::Floor(f));
            self.level.sectors[sec].specialdata = Some(idx);
            let texture = self.level.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for l in self.sec_lines(sec) {
                    let ld = self.level.lines[l];
                    if ld.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if ld.frontsector != Some(sec) {
                        continue;
                    }
                    let Some(tsec) = ld.backsector else { continue };
                    if self.level.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height = height.wrapping_add(stairsize);
                    if self.level.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = FloorMove { type_: FLOOR_LOWER, crush: 10, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let idx = self.add_thinker(Thinker::Floor(f));
                    self.level.sectors[sec].specialdata = Some(idx);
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

    fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for s1 in self.tagged(tag) {
            if self.level.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            if self.level.sectors[s1].line_count == 0 {
                continue;
            }
            let l0 = self.level.sector_line(s1, 0);
            let Some(s2) = self.next_sector(l0, s1) else { break };
            for l in self.sec_lines(s2) {
                let ld = self.level.lines[l];
                if ld.backsector == Some(s1) {
                    continue;
                }
                let (dest, pic) = match ld.backsector {
                    Some(s3) => (self.level.sectors[s3].floorheight, self.level.sectors[s3].floorpic),
                    None => (0, 22),
                };
                let f = FloorMove { type_: FLOOR_DONUTRAISE, crush: 0, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: dest, speed: FLOORSPEED / 2 };
                let idx = self.add_thinker(Thinker::Floor(f));
                self.level.sectors[s2].specialdata = Some(idx);
                let f = FloorMove { type_: FLOOR_LOWER, crush: 0, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: dest, speed: FLOORSPEED / 2 };
                let idx = self.add_thinker(Thinker::Floor(f));
                self.level.sectors[s1].specialdata = Some(idx);
                break;
            }
        }
        rtn
    }

    // ---------- ceilings ----------

    pub fn ev_do_ceiling(&mut self, tag: i32, type_: i32) -> bool {
        if matches!(type_, CEIL_FASTCRUSHANDRAISE | CEIL_SILENTCRUSHANDRAISE | CEIL_CRUSHANDRAISE) {
            self.activate_in_stasis_ceiling(tag);
        }
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let sec = &self.level.sectors[s];
            let (fh, ch, stag) = (sec.floorheight, sec.ceilingheight, sec.tag);
            let mut c = Ceiling { type_, sector: s, bottomheight: 0, topheight: 0, speed: CEILSPEED, crush: 0, direction: -1, tag: stag, olddirection: 0, listed: false };
            match type_ {
                CEIL_FASTCRUSHANDRAISE => {
                    c.crush = 1;
                    c.topheight = ch;
                    c.bottomheight = fh.wrapping_add(8 * FRACUNIT);
                    c.speed = CEILSPEED * 2;
                }
                CEIL_SILENTCRUSHANDRAISE | CEIL_CRUSHANDRAISE => {
                    c.crush = 1;
                    c.topheight = ch;
                    c.bottomheight = fh.wrapping_add(8 * FRACUNIT);
                }
                CEIL_LOWERANDCRUSH => c.bottomheight = fh.wrapping_add(8 * FRACUNIT),
                CEIL_LOWERTOFLOOR => c.bottomheight = fh,
                CEIL_RAISETOHIGHEST => {
                    c.topheight = self.highest_ceiling(s);
                    c.direction = 1;
                }
                _ => {}
            }
            let idx = self.add_thinker(Thinker::Ceiling(c));
            self.level.sectors[s].specialdata = Some(idx);
            if let Some(k) = (0..MAXCEILINGS).find(|&k| self.activeceilings[k].is_none()) {
                self.activeceilings[k] = Some(idx);
            }
        }
        rtn
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for k in 0..MAXCEILINGS {
            if let Some(i) = self.activeceilings[k] {
                if let Thinker::Ceiling(c) = &mut self.thinkers[i] {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
    }

    fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for k in 0..MAXCEILINGS {
            if let Some(i) = self.activeceilings[k] {
                if let Thinker::Ceiling(c) = &mut self.thinkers[i] {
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

    // ---------- lifts ----------

    fn ev_do_plat(&mut self, line: usize, type_: i32, amount: i32) -> bool {
        let tag = self.level.lines[line].tag;
        if type_ == PLAT_PERPETUAL {
            self.activate_in_stasis_plat(tag);
        }
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let fh = self.level.sectors[s].floorheight;
            let mut p = Plat { sector: s, speed: PLATSPEED, low: 0, high: 0, wait: 0, count: 0, status: PLAT_UP, oldstatus: 0, crush: 0, tag, type_ };
            let front = self.level.sides[self.level.lines[line].sidenum[0] as usize].sector;
            match type_ {
                PLAT_RAISETONEARESTANDCHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[s].floorpic = self.level.sectors[front].floorpic;
                    p.high = self.next_highest_floor(s, fh);
                    p.status = PLAT_UP;
                    self.level.sectors[s].special = 0;
                    self.sec_sound(s, SFX_STNMOV);
                }
                PLAT_RAISEANDCHANGE => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[s].floorpic = self.level.sectors[front].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.status = PLAT_UP;
                    self.sec_sound(s, SFX_STNMOV);
                }
                PLAT_DOWNWAITUPSTAY | PLAT_BLAZEDWUS => {
                    p.speed = PLATSPEED * if type_ == PLAT_BLAZEDWUS { 8 } else { 4 };
                    p.low = self.lowest_floor(s);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PLAT_DOWN;
                    self.sec_sound(s, SFX_PSTART);
                }
                PLAT_PERPETUAL => {
                    p.low = self.lowest_floor(s);
                    if p.low > fh {
                        p.low = fh;
                    }
                    p.high = self.highest_floor(s);
                    if p.high < fh {
                        p.high = fh;
                    }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.p_random() & 1;
                    self.sec_sound(s, SFX_PSTART);
                }
                _ => {}
            }
            let idx = self.add_thinker(Thinker::Plat(p));
            self.level.sectors[s].specialdata = Some(idx);
            match (0..MAXPLATS).find(|&k| self.activeplats[k].is_none()) {
                Some(k) => self.activeplats[k] = Some(idx),
                None => crate::fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    fn activate_in_stasis_plat(&mut self, tag: i32) {
        for k in 0..MAXPLATS {
            if let Some(i) = self.activeplats[k] {
                if let Thinker::Plat(p) = &mut self.thinkers[i] {
                    if p.tag == tag && p.status == PLAT_INSTASIS {
                        p.status = p.oldstatus;
                    }
                }
            }
        }
    }

    fn ev_stop_plat(&mut self, tag: i32) {
        for k in 0..MAXPLATS {
            if let Some(i) = self.activeplats[k] {
                if let Thinker::Plat(p) = &mut self.thinkers[i] {
                    if p.status != PLAT_INSTASIS && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PLAT_INSTASIS;
                    }
                }
            }
        }
    }

    // ---------- lights ----------

    fn spawn_light_flash(&mut self, s: usize) {
        self.level.sectors[s].special = 0;
        let maxlight = self.level.sectors[s].lightlevel;
        let minlight = self.min_light(s, maxlight);
        let count = (self.p_random() & 64) + 1;
        self.add_thinker(Thinker::Flash(LightFlash { sector: s, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }

    fn spawn_strobe(&mut self, s: usize, darktime: i32, insync: bool) {
        let maxlight = self.level.sectors[s].lightlevel;
        let mut minlight = self.min_light(s, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.level.sectors[s].special = 0;
        let count = if insync { 1 } else { (self.p_random() & 7) + 1 };
        self.add_thinker(Thinker::Strobe(Strobe { sector: s, count, minlight, maxlight, darktime, brighttime: 5 }));
    }

    fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for s in self.tagged(tag) {
            if bright == 0 {
                for o in self.neighbors(s) {
                    if self.level.sectors[o].lightlevel > bright {
                        bright = self.level.sectors[o].lightlevel;
                    }
                }
            }
            self.level.sectors[s].lightlevel = bright;
        }
    }

    fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for s in self.tagged(tag) {
            let own = self.level.sectors[s].lightlevel;
            self.level.sectors[s].lightlevel = self.min_light(s, own);
        }
    }

    fn ev_start_light_strobing(&mut self, tag: i32) {
        for s in self.tagged(tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe(s, 35, false);
        }
    }

    // ---------- teleport ----------

    fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing as usize].flags & MF_MISSILE != 0 || side == 1 {
            return false;
        }
        let tag = self.level.lines[line].tag;
        for i in 0..self.level.numsectors {
            if self.level.sectors[i].tag != tag {
                continue;
            }
            for t in 0..self.thinkers.len() {
                let Thinker::Mobj(m) = self.thinkers[t] else { continue };
                let mm = &self.mobjs[m as usize];
                if mm.type_ != MT_TELEPORT_DESTINATION {
                    continue;
                }
                if self.level.subsectors[mm.subsector].sector != i {
                    continue;
                }
                let (mx, my, mangle) = (mm.x, mm.y, mm.angle);
                let (oldx, oldy, oldz) = {
                    let t = &self.mobjs[thing as usize];
                    (t.x, t.y, t.z)
                };
                if !self.teleport_move(thing, mx, my) {
                    return false;
                }
                if self.version != 9 {
                    let fz = self.mobjs[thing as usize].floorz;
                    self.mobjs[thing as usize].z = fz;
                }
                let tz = self.mobjs[thing as usize].z;
                if let Some(p) = self.mobjs[thing as usize].player {
                    self.players[p].viewz = tz.wrapping_add(self.players[p].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TELEPORT_FOG);
                self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
                let an = mangle;
                let fog = self.spawn_mobj(mx.wrapping_add(20 * cos_ang(an)), my.wrapping_add(20 * sin_ang(an)), tz, MT_TELEPORT_FOG);
                self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
                let t = &mut self.mobjs[thing as usize];
                if t.player.is_some() {
                    t.reactiontime = 18;
                }
                t.angle = mangle;
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
                return true;
            }
        }
        false
    }

    // ---------- line specials ----------

    pub fn cross_special_line(&mut self, ld: usize, side: i32, thing: MobjId) {
        let special = self.level.lines[ld].special;
        let tag = self.level.lines[ld].tag;
        if self.version == 1 && special > 98 && special != 104 {
            return;
        }
        if self.mobjs[thing as usize].player.is_none() {
            if self.version != 1 {
                match self.mobjs[thing as usize].type_ {
                    MT_ROCKET | MT_PLASMA_SHOT | MT_BFG_SHOT | MT_IMP_SHOT | MT_CACODEMON_SHOT | MT_BARON_SHOT => return,
                    _ => {}
                }
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let once = |g: &mut Game| g.level.lines[ld].special = 0;
        match special {
            2 => { self.ev_do_door(tag, Some(ld), DOOR_OPEN); once(self); }
            3 => { self.ev_do_door(tag, Some(ld), DOOR_CLOSE); once(self); }
            4 => { self.ev_do_door(tag, Some(ld), DOOR_NORMAL); once(self); }
            5 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISE); once(self); }
            6 => { self.ev_do_ceiling(tag, CEIL_FASTCRUSHANDRAISE); once(self); }
            8 => { self.ev_build_stairs(tag, false); once(self); }
            10 => { self.ev_do_plat(ld, PLAT_DOWNWAITUPSTAY, 0); once(self); }
            12 => { self.ev_light_turn_on(tag, 0); once(self); }
            13 => { self.ev_light_turn_on(tag, 255); once(self); }
            16 => { self.ev_do_door(tag, Some(ld), DOOR_CLOSE30THENOPEN); once(self); }
            17 => { self.ev_start_light_strobing(tag); once(self); }
            19 => { self.ev_do_floor(tag, Some(ld), FLOOR_LOWER); once(self); }
            22 => { self.ev_do_plat(ld, PLAT_RAISETONEARESTANDCHANGE, 0); once(self); }
            25 => { self.ev_do_ceiling(tag, CEIL_CRUSHANDRAISE); once(self); }
            30 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISETOTEXTURE); once(self); }
            35 => { self.ev_light_turn_on(tag, 35); once(self); }
            36 => { self.ev_do_floor(tag, Some(ld), FLOOR_TURBOLOWER); once(self); }
            37 => { self.ev_do_floor(tag, Some(ld), FLOOR_LOWERANDCHANGE); once(self); }
            38 => { self.ev_do_floor(tag, Some(ld), FLOOR_LOWERTOLOWEST); once(self); }
            39 => { self.ev_teleport(ld, side, thing); once(self); }
            40 => {
                self.ev_do_ceiling(tag, CEIL_RAISETOHIGHEST);
                self.ev_do_floor(tag, Some(ld), FLOOR_LOWERTOLOWEST);
                once(self);
            }
            44 => { self.ev_do_ceiling(tag, CEIL_LOWERANDCRUSH); once(self); }
            52 => self.exit_level(),
            53 => { self.ev_do_plat(ld, PLAT_PERPETUAL, 0); once(self); }
            54 => { self.ev_stop_plat(tag); once(self); }
            56 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISECRUSH); once(self); }
            57 => { self.ev_ceiling_crush_stop(tag); once(self); }
            58 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISE24); once(self); }
            59 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISE24ANDCHANGE); once(self); }
            104 => { self.ev_turn_tag_lights_off(tag); once(self); }
            108 => { self.ev_do_door(tag, Some(ld), DOOR_BLAZERAISE); once(self); }
            109 => { self.ev_do_door(tag, Some(ld), DOOR_BLAZEOPEN); once(self); }
            100 => { self.ev_build_stairs(tag, true); once(self); }
            110 => { self.ev_do_door(tag, Some(ld), DOOR_BLAZECLOSE); once(self); }
            119 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISETONEAREST); once(self); }
            121 => { self.ev_do_plat(ld, PLAT_BLAZEDWUS, 0); once(self); }
            124 => self.secret_exit_level(),
            125 => {
                if self.mobjs[thing as usize].player.is_none() {
                    self.ev_teleport(ld, side, thing);
                    once(self);
                }
            }
            130 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISETURBO); once(self); }
            141 => { self.ev_do_ceiling(tag, CEIL_SILENTCRUSHANDRAISE); once(self); }
            // again
            72 => { self.ev_do_ceiling(tag, CEIL_LOWERANDCRUSH); }
            73 => { self.ev_do_ceiling(tag, CEIL_CRUSHANDRAISE); }
            74 => { self.ev_ceiling_crush_stop(tag); }
            75 => { self.ev_do_door(tag, Some(ld), DOOR_CLOSE); }
            76 => { self.ev_do_door(tag, Some(ld), DOOR_CLOSE30THENOPEN); }
            77 => { self.ev_do_ceiling(tag, CEIL_FASTCRUSHANDRAISE); }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => { self.ev_do_floor(tag, Some(ld), FLOOR_LOWERTOLOWEST); }
            83 => { self.ev_do_floor(tag, Some(ld), FLOOR_LOWER); }
            84 => { self.ev_do_floor(tag, Some(ld), FLOOR_LOWERANDCHANGE); }
            86 => { self.ev_do_door(tag, Some(ld), DOOR_OPEN); }
            87 => { self.ev_do_plat(ld, PLAT_PERPETUAL, 0); }
            88 => { self.ev_do_plat(ld, PLAT_DOWNWAITUPSTAY, 0); }
            89 => self.ev_stop_plat(tag),
            90 => { self.ev_do_door(tag, Some(ld), DOOR_NORMAL); }
            91 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISE); }
            92 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISE24); }
            93 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISE24ANDCHANGE); }
            94 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISECRUSH); }
            95 => { self.ev_do_plat(ld, PLAT_RAISETONEARESTANDCHANGE, 0); }
            96 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISETOTEXTURE); }
            97 => { self.ev_teleport(ld, side, thing); }
            98 => { self.ev_do_floor(tag, Some(ld), FLOOR_TURBOLOWER); }
            105 => { self.ev_do_door(tag, Some(ld), DOOR_BLAZERAISE); }
            106 => { self.ev_do_door(tag, Some(ld), DOOR_BLAZEOPEN); }
            107 => { self.ev_do_door(tag, Some(ld), DOOR_BLAZECLOSE); }
            120 => { self.ev_do_plat(ld, PLAT_BLAZEDWUS, 0); }
            126 => {
                if self.mobjs[thing as usize].player.is_none() {
                    self.ev_teleport(ld, side, thing);
                }
            }
            128 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISETONEAREST); }
            129 => { self.ev_do_floor(tag, Some(ld), FLOOR_RAISETURBO); }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: MobjId, ld: usize, side: i32) -> bool {
        let special = self.level.lines[ld].special;
        let tag = self.level.lines[ld].tag;
        if side != 0 {
            return special == 124;
        }
        if self.mobjs[thing as usize].player.is_none() {
            if self.level.lines[ld].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        macro_rules! sw {
            ($e:expr) => {
                if $e {
                    self.change_switch_texture(ld, false);
                }
            };
        }
        macro_rules! bt {
            ($e:expr) => {
                if $e {
                    self.change_switch_texture(ld, true);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(ld, thing),
            7 => sw!(self.ev_build_stairs(tag, false)),
            9 => sw!(self.ev_do_donut(tag)),
            11 => {
                self.change_switch_texture(ld, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(ld, PLAT_RAISEANDCHANGE, 32)),
            15 => sw!(self.ev_do_plat(ld, PLAT_RAISEANDCHANGE, 24)),
            18 => sw!(self.ev_do_floor(tag, Some(ld), FLOOR_RAISETONEAREST)),
            20 => sw!(self.ev_do_plat(ld, PLAT_RAISETONEARESTANDCHANGE, 0)),
            21 => sw!(self.ev_do_plat(ld, PLAT_DOWNWAITUPSTAY, 0)),
            23 => sw!(self.ev_do_floor(tag, Some(ld), FLOOR_LOWERTOLOWEST)),
            29 => sw!(self.ev_do_door(tag, Some(ld), DOOR_NORMAL)),
            41 => sw!(self.ev_do_ceiling(tag, CEIL_LOWERTOFLOOR)),
            71 => sw!(self.ev_do_floor(tag, Some(ld), FLOOR_TURBOLOWER)),
            49 => sw!(self.ev_do_ceiling(tag, CEIL_CRUSHANDRAISE)),
            50 => sw!(self.ev_do_door(tag, Some(ld), DOOR_CLOSE)),
            51 => {
                self.change_switch_texture(ld, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(tag, Some(ld), FLOOR_RAISECRUSH)),
            101 => sw!(self.ev_do_floor(tag, Some(ld), FLOOR_RAISE)),
            102 => sw!(self.ev_do_floor(tag, Some(ld), FLOOR_LOWER)),
            103 => sw!(self.ev_do_door(tag, Some(ld), DOOR_OPEN)),
            111 => sw!(self.ev_do_door(tag, Some(ld), DOOR_BLAZERAISE)),
            112 => sw!(self.ev_do_door(tag, Some(ld), DOOR_BLAZEOPEN)),
            113 => sw!(self.ev_do_door(tag, Some(ld), DOOR_BLAZECLOSE)),
            122 => sw!(self.ev_do_plat(ld, PLAT_BLAZEDWUS, 0)),
            127 => sw!(self.ev_build_stairs(tag, true)),
            131 => sw!(self.ev_do_floor(tag, Some(ld), FLOOR_RAISETURBO)),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(ld, DOOR_BLAZEOPEN, thing)),
            140 => sw!(self.ev_do_floor(tag, Some(ld), FLOOR_RAISE512)),
            42 => bt!(self.ev_do_door(tag, Some(ld), DOOR_CLOSE)),
            43 => bt!(self.ev_do_ceiling(tag, CEIL_LOWERTOFLOOR)),
            45 => bt!(self.ev_do_floor(tag, Some(ld), FLOOR_LOWER)),
            60 => bt!(self.ev_do_floor(tag, Some(ld), FLOOR_LOWERTOLOWEST)),
            61 => bt!(self.ev_do_door(tag, Some(ld), DOOR_OPEN)),
            62 => bt!(self.ev_do_plat(ld, PLAT_DOWNWAITUPSTAY, 1)),
            63 => bt!(self.ev_do_door(tag, Some(ld), DOOR_NORMAL)),
            64 => bt!(self.ev_do_floor(tag, Some(ld), FLOOR_RAISE)),
            66 => bt!(self.ev_do_plat(ld, PLAT_RAISEANDCHANGE, 24)),
            67 => bt!(self.ev_do_plat(ld, PLAT_RAISEANDCHANGE, 32)),
            65 => bt!(self.ev_do_floor(tag, Some(ld), FLOOR_RAISECRUSH)),
            68 => bt!(self.ev_do_plat(ld, PLAT_RAISETONEARESTANDCHANGE, 0)),
            69 => bt!(self.ev_do_floor(tag, Some(ld), FLOOR_RAISETONEAREST)),
            70 => bt!(self.ev_do_floor(tag, Some(ld), FLOOR_TURBOLOWER)),
            114 => bt!(self.ev_do_door(tag, Some(ld), DOOR_BLAZERAISE)),
            115 => bt!(self.ev_do_door(tag, Some(ld), DOOR_BLAZEOPEN)),
            116 => bt!(self.ev_do_door(tag, Some(ld), DOOR_BLAZECLOSE)),
            123 => bt!(self.ev_do_plat(ld, PLAT_BLAZEDWUS, 0)),
            132 => bt!(self.ev_do_floor(tag, Some(ld), FLOOR_RAISETURBO)),
            99 | 134 | 136 => bt!(self.ev_do_locked_door(ld, DOOR_BLAZEOPEN, thing)),
            138 => {
                self.ev_light_turn_on(tag, 255);
                self.change_switch_texture(ld, true);
            }
            139 => {
                self.ev_light_turn_on(tag, 35);
                self.change_switch_texture(ld, true);
            }
            _ => {}
        }
        true
    }

    pub fn shoot_special_line(&mut self, thing: MobjId, ld: usize) {
        let special = self.level.lines[ld].special;
        let tag = self.level.lines[ld].tag;
        if self.mobjs[thing as usize].player.is_none() && special != 46 {
            return;
        }
        match special {
            24 => {
                self.ev_do_floor(tag, Some(ld), FLOOR_RAISE);
                self.change_switch_texture(ld, false);
            }
            46 => {
                self.ev_do_door(tag, Some(ld), DOOR_OPEN);
                self.change_switch_texture(ld, true);
            }
            47 => {
                self.ev_do_plat(ld, PLAT_RAISETONEARESTANDCHANGE, 0);
                self.change_switch_texture(ld, false);
            }
            _ => {}
        }
    }

    // ---------- switches ----------

    pub fn init_switch_list(&mut self) {
        let maxgame = match self.edition {
            super::Edition::Shareware => 1,
            super::Edition::Registered | super::Edition::Retail => 2,
            super::Edition::Commercial => 3,
        };
        self.switchlist.clear();
        for &(off, on, game) in SWITCHES.iter() {
            if game <= maxgame {
                let a = self.gfx.texture_num(&crate::wad::name8(off));
                let b = self.gfx.texture_num(&crate::wad::name8(on));
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
    }

    pub fn change_switch_texture(&mut self, ld: usize, use_again: bool) {
        if !use_again {
            self.level.lines[ld].special = 0;
        }
        let sn = self.level.lines[ld].sidenum[0] as usize;
        let side = self.level.sides[sn];
        let origin = match self.buttons[0] {
            Some(b) => SoundOrigin::Sector(b.sector),
            None => SoundOrigin::None,
        };
        for i in 0..self.switchlist.len() {
            let tex = self.switchlist[i];
            let other = self.switchlist[i ^ 1];
            let where_ = if side.toptexture == tex {
                0
            } else if side.midtexture == tex {
                1
            } else if side.bottomtexture == tex {
                2
            } else {
                continue;
            };
            self.start_sound(origin, SFX_SWTCHN);
            let sd = &mut self.level.sides[sn];
            match where_ {
                0 => sd.toptexture = other,
                1 => sd.midtexture = other,
                _ => sd.bottomtexture = other,
            }
            if use_again {
                self.start_button(ld, where_, tex);
            }
            return;
        }
    }

    fn start_button(&mut self, ld: usize, where_: i32, texture: i32) {
        for b in self.buttons.iter().flatten() {
            if b.line == ld {
                return;
            }
        }
        let sector = self.level.lines[ld].frontsector.unwrap_or(0);
        for k in 0..MAXBUTTONS {
            if self.buttons[k].is_none() {
                self.buttons[k] = Some(SwitchButton { line: ld, where_, btexture: texture, btimer: BUTTONTIME, sector });
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---------- animations ----------

    pub fn init_picanims(&mut self) {
        self.anims.clear();
        for &(istexture, first, last, _tics) in ANIMS.iter() {
            let (basepic, picnum);
            if istexture {
                let Some(f) = self.gfx.check_texture(&crate::wad::name8(first)) else { continue };
                basepic = f;
                picnum = self.gfx.texture_num(&crate::wad::name8(last));
            } else {
                if self.wad.check_num(first).is_none() {
                    continue;
                }
                basepic = self.gfx.flat_num(&self.wad, first);
                picnum = self.gfx.flat_num(&self.wad, last);
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(Anim { istexture, basepic, numpics });
        }
    }

    // ---------- start of a level and end of each tic ----------

    pub fn spawn_specials(&mut self) {
        self.level_timer = None;
        if self.deathmatch != 0 && self.timelimit > 0 {
            self.level_timer = Some(self.timelimit * 60 * 35);
        }
        for s in 0..self.level.numsectors {
            match self.level.sectors[s].special {
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe(s, 15, false),
                3 => self.spawn_strobe(s, 35, false),
                4 => {
                    self.spawn_strobe(s, 15, false);
                    self.level.sectors[s].special = 4;
                }
                8 => {
                    let maxlight = self.level.sectors[s].lightlevel;
                    let minlight = self.min_light(s, maxlight);
                    self.level.sectors[s].special = 0;
                    self.add_thinker(Thinker::Glow(Glow { sector: s, minlight, maxlight, direction: -1 }));
                }
                9 => self.totalsecret += 1,
                10 => {
                    let d = Door { type_: DOOR_NORMAL, sector: s, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
                    let idx = self.add_thinker(Thinker::Door(d));
                    self.level.sectors[s].specialdata = Some(idx);
                    self.level.sectors[s].special = 0;
                }
                12 => self.spawn_strobe(s, 35, true),
                13 => self.spawn_strobe(s, 15, true),
                14 => {
                    let top = self.lowest_ceiling(s).wrapping_sub(4 * FRACUNIT);
                    let d = Door { type_: DOOR_RAISEIN5MINS, sector: s, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
                    let idx = self.add_thinker(Thinker::Door(d));
                    self.level.sectors[s].specialdata = Some(idx);
                    self.level.sectors[s].special = 0;
                }
                17 => {
                    if self.version != 1 {
                        let maxlight = self.level.sectors[s].lightlevel;
                        let minlight = self.min_light(s, maxlight) + 16;
                        self.level.sectors[s].special = 0;
                        self.add_thinker(Thinker::Flicker(FireFlicker { sector: s, count: 4, maxlight, minlight }));
                    }
                }
                _ => {}
            }
        }
        self.scrollers.clear();
        let limit = if self.version == 1 { 66 } else { 64 };
        for l in 0..self.level.lines.len() {
            if self.level.lines[l].special == 48 {
                if self.scrollers.len() >= limit {
                    crate::fatal("Too many scrolling wall linedefs!");
                }
                self.scrollers.push(l);
            }
        }
        self.activeceilings = [None; MAXCEILINGS];
        self.activeplats = [None; MAXPLATS];
        self.buttons = [None; MAXBUTTONS];
    }

    pub fn update_specials(&mut self) {
        if let Some(t) = self.level_timer.as_mut() {
            *t -= 1;
            if *t == 0 {
                self.exit_level();
            }
        }
        let lt = self.leveltime;
        for a in &self.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / 8 + i) % a.numpics);
                if a.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.scrollers.len() {
            let l = self.scrollers[k];
            if self.level.lines[l].special == 48 {
                let sn = self.level.lines[l].sidenum[0] as usize;
                self.level.sides[sn].textureoffset = self.level.sides[sn].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for k in 0..MAXBUTTONS {
            let Some(mut b) = self.buttons[k] else { continue };
            b.btimer -= 1;
            if b.btimer == 0 {
                let sn = self.level.lines[b.line].sidenum[0] as usize;
                let sd = &mut self.level.sides[sn];
                match b.where_ {
                    0 => sd.toptexture = b.btexture,
                    1 => sd.midtexture = b.btexture,
                    _ => sd.bottomtexture = b.btexture,
                }
                self.start_sound(SoundOrigin::Switch(k), SFX_SWTCHN);
                self.buttons[k] = None;
            } else {
                self.buttons[k] = Some(b);
            }
        }
    }

    /// Position of the sound of a returning switch (§10).
    pub fn switch_sound_pos(&self, k: usize) -> (Fixed, Fixed) {
        let x = if k + 1 < MAXBUTTONS { self.buttons[k + 1].map(|b| b.btimer).unwrap_or(0) } else { 0 };
        (x, 0)
    }
}
