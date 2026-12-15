//! Sectors and specials (chapter 08)
use crate::data::*;
use crate::fatal;
use crate::game::*;
use crate::mobj::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Res {
    Moved,
    Blocked,
    Arrived,
}

impl Game {
    // ------------------------------------------------------------ neighbors (§0)
    fn sec_lines(&self, s: usize) -> std::ops::Range<usize> {
        let x = &self.l.sectors[s];
        x.first..x.first + x.count
    }
    fn neighbor(&self, li: usize, s: usize) -> Option<usize> {
        let l = &self.l.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        let o = if l.front == s as i32 { l.back } else { l.front };
        (o >= 0).then_some(o as usize)
    }
    fn neighbors(&self, s: usize) -> impl Iterator<Item = &Sector> + '_ {
        self.sec_lines(s).filter_map(move |k| self.neighbor(self.l.seclines[k], s)).map(|n| &self.l.sectors[n])
    }
    fn lowest_floor(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.floor).fold(self.l.sectors[s].floor, i32::min)
    }
    fn highest_floor(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.floor).fold(-500 * FU, i32::max)
    }
    fn next_floor(&self, s: usize) -> i32 {
        let own = self.l.sectors[s].floor;
        let (mut limit, mut n, mut min) = (own, 0, None);
        for f in self.neighbors(s).map(|n| n.floor) {
            if f > limit {
                n += 1;
                if n == 22 {
                    limit = f;
                } else if n > 22 {
                    fatal("Sector with more than 22 adjoining sectors");
                }
                min = Some(min.map_or(f, |m: i32| m.min(f)));
            }
        }
        min.unwrap_or(own)
    }
    fn lowest_ceiling(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.ceil).fold(i32::MAX, i32::min)
    }
    fn highest_ceiling(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.ceil).fold(0, i32::max)
    }
    fn darkest(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.light).fold(self.l.sectors[s].light, i32::min)
    }
    fn tagged(&self, tag: i32) -> Vec<usize> {
        (0..self.l.numsectors).filter(|&s| self.l.sectors[s].tag == tag).collect()
    }
    fn new_mover(&mut self, m: Mover, attach: bool) -> usize {
        let i = self.movers.len();
        self.movers.push(Mover { alive: true, ..m });
        self.thinkers.push(Thinker::Mov(i));
        if attach {
            self.l.sectors[m.sector].mover = i as i32;
        }
        i
    }
    fn busy(&self, s: usize) -> bool {
        self.l.sectors[s].mover != NONE
    }

    // ------------------------------------------------------------ moving a plane (§5.1)
    fn move_plane(&mut self, s: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, dir: i32) -> Res {
        macro_rules! h {
            () => {
                if ceiling {
                    &mut self.l.sectors[s].ceil
                } else {
                    &mut self.l.sectors[s].floor
                }
            };
        }
        let last = *h!();
        let next = if dir < 0 { last.wrapping_sub(speed) } else { last.wrapping_add(speed) };
        if (dir < 0 && next < dest) || (dir > 0 && next > dest) {
            *h!() = dest;
            if self.change_sector(s, crush != 0) {
                *h!() = last;
                self.change_sector(s, crush != 0);
            }
            return Res::Arrived;
        }
        *h!() = next;
        if !self.change_sector(s, crush != 0) {
            return Res::Moved;
        }
        if ceiling && dir > 0 {
            return Res::Moved;
        }
        let floor_down = !ceiling && dir < 0;
        if !floor_down && crush == 1 {
            return Res::Blocked;
        }
        *h!() = last;
        self.change_sector(s, crush != 0);
        Res::Blocked
    }

    pub fn mover_think(&mut self, m: usize) {
        match self.movers[m].kind {
            MK::Door => self.door_think(m),
            MK::Floor => self.floor_think(m),
            MK::Ceiling => self.ceiling_think(m),
            MK::Plat => self.plat_think(m),
            MK::None => {}
            _ => self.light_think(m),
        }
    }
    fn end_mover(&mut self, m: usize) {
        self.l.sectors[self.movers[m].sector].mover = NONE;
        self.movers[m].alive = false;
    }

    // ------------------------------------------------------------ doors (§5)
    fn door_think(&mut self, m: usize) {
        let d = self.movers[m];
        let o = Org::Sector(d.sector);
        match d.dir {
            0 | 2 => {
                self.movers[m].count -= 1;
                if self.movers[m].count != 0 {
                    return;
                }
                if d.dir == 2 {
                    if d.typ == 4 {
                        self.movers[m].dir = 1;
                        self.movers[m].typ = 0;
                        self.sound(o, "doropn");
                    }
                    return;
                }
                match d.typ {
                    5 => {
                        self.movers[m].dir = -1;
                        self.sound(o, "bdcls");
                    }
                    0 => {
                        self.movers[m].dir = -1;
                        self.sound(o, "dorcls");
                    }
                    1 => {
                        self.movers[m].dir = 1;
                        self.sound(o, "doropn");
                    }
                    _ => {}
                }
            }
            -1 => {
                let f = self.l.sectors[d.sector].floor;
                match self.move_plane(d.sector, d.speed, f, 0, true, -1) {
                    Res::Arrived => match d.typ {
                        5 | 7 => {
                            self.end_mover(m);
                            self.sound(o, "bdcls");
                        }
                        0 | 2 => self.end_mover(m),
                        1 => {
                            self.movers[m].dir = 0;
                            self.movers[m].count = 1050;
                        }
                        _ => {}
                    },
                    Res::Blocked => {
                        if !matches!(d.typ, 2 | 7) {
                            self.movers[m].dir = 1;
                            self.sound(o, "doropn");
                        }
                    }
                    Res::Moved => {}
                }
            }
            1 => {
                if self.move_plane(d.sector, d.speed, d.high, 0, true, 1) == Res::Arrived {
                    match d.typ {
                        0 | 5 => {
                            self.movers[m].dir = 0;
                            self.movers[m].count = d.wait;
                        }
                        1 | 3 | 6 => self.end_mover(m),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    fn door_top(&self, s: usize) -> i32 {
        self.lowest_ceiling(s).wrapping_sub(4 * FU)
    }
    pub fn do_door(&mut self, tag: i32, typ: i32) -> bool {
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let own = self.l.sectors[s].ceil;
            let high = if typ == 1 { own } else { self.door_top(s) };
            self.new_mover(
                Mover {
                    kind: MK::Door,
                    typ,
                    sector: s,
                    high,
                    speed: if typ >= 5 { 8 * FU } else { DOOR_SPEED },
                    dir: if matches!(typ, 1 | 2 | 7) { -1 } else { 1 },
                    wait: DOOR_WAIT,
                    ..Default::default()
                },
                true,
            );
            let snd = match typ {
                1 | 2 => "dorcls",
                7 => "bdcls",
                0 | 3 if high != own => "doropn",
                5 | 6 if high != own => "bdopn",
                _ => continue,
            };
            self.sound(Org::Sector(s), snd);
        }
        rtn
    }
    fn has_key(&self, p: usize, c: usize) -> bool {
        self.players[p].cards[c] || self.players[p].cards[c + 3]
    }
    fn do_locked_door(&mut self, tag: i32, typ: i32, thing: usize, special: i32) -> bool {
        let p = self.mobjs[thing].player;
        if p < 0 {
            return false;
        }
        let (c, n) = match special {
            99 | 133 => (0, "blue"),
            134 | 135 => (2, "red"),
            _ => (1, "yellow"),
        };
        if !self.has_key(p as usize, c) {
            self.players[p as usize].message = Some(self.d.text(&format!("need {n} key for switch")));
            self.sound(Org::Nowhere, "oof");
            return false;
        }
        self.do_door(tag, typ)
    }
    fn vertical_door(&mut self, li: usize, thing: usize) {
        let l = self.l.lines[li];
        let p = self.mobjs[thing].player;
        let key = match l.special {
            26 | 32 => Some((0, "blue")),
            27 | 34 => Some((1, "yellow")),
            28 | 33 => Some((2, "red")),
            _ => None,
        };
        if let Some((c, n)) = key {
            if p < 0 {
                return;
            }
            if !self.has_key(p as usize, c) {
                self.players[p as usize].message = Some(self.d.text(&format!("need {n} key for door")));
                self.sound(Org::Nowhere, "oof");
                return;
            }
        }
        if l.back == NONE {
            fatal("EV_VerticalDoor: door special type on 1-sided linedef");
        }
        let s = l.back as usize;
        let at = self.l.sectors[s].mover;
        if at != NONE && matches!(l.special, 1 | 26 | 27 | 28 | 117) {
            let m = &mut self.movers[at as usize];
            let v = match m.kind {
                MK::Plat => &mut m.wait,
                MK::Ceiling => &mut m.speed,
                MK::Floor => &mut m.newspecial,
                _ => &mut m.dir,
            };
            if *v == -1 {
                *v = 1;
            } else if p >= 0 {
                *v = -1;
            }
            return;
        }
        self.sound(Org::Sector(s), if matches!(l.special, 117 | 118) { "bdopn" } else { "doropn" });
        let typ = match l.special {
            31..=34 => 3,
            117 => 5,
            118 => 6,
            _ => 0,
        };
        if matches!(l.special, 31..=34 | 118) {
            self.l.lines[li].special = 0;
        }
        let high = self.door_top(s);
        self.new_mover(
            Mover {
                kind: MK::Door,
                typ,
                sector: s,
                high,
                dir: 1,
                speed: if typ >= 5 { 8 * FU } else { DOOR_SPEED },
                wait: DOOR_WAIT,
                ..Default::default()
            },
            true,
        );
    }

    // ------------------------------------------------------------ floors (§6)
    fn floor_think(&mut self, m: usize) {
        let f = self.movers[m];
        let r = self.move_plane(f.sector, f.speed, f.dest, f.crush, false, f.dir);
        let o = Org::Sector(f.sector);
        if self.leveltime & 7 == 0 {
            self.sound(o, "stnmov");
        }
        if r == Res::Arrived {
            let f = self.movers[m];
            if (f.dir == 1 && f.typ == 11) || (f.dir == -1 && f.typ == 6) {
                self.l.sectors[f.sector].special = f.newspecial;
                self.l.sectors[f.sector].floorpic = f.texture;
            }
            self.end_mover(m);
            self.sound(o, "pstop");
        }
    }
    pub fn do_floor(&mut self, tag: i32, line: Option<usize>, typ: i32) -> bool {
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let (own, ownc) = (self.l.sectors[s].floor, self.l.sectors[s].ceil);
            let mut f = Mover { kind: MK::Floor, typ, sector: s, dir: 1, speed: FU, ..Default::default() };
            match typ {
                0 => {
                    f.dir = -1;
                    f.dest = self.highest_floor(s);
                }
                1 => {
                    f.dir = -1;
                    f.dest = self.lowest_floor(s);
                }
                2 => {
                    f.dir = -1;
                    f.speed = 4 * FU;
                    f.dest = self.highest_floor(s);
                    if f.dest != own {
                        f.dest = f.dest.wrapping_add(8 * FU);
                    }
                }
                3 | 9 => {
                    f.dest = self.lowest_ceiling(s).min(ownc);
                    if typ == 9 {
                        f.crush = 1;
                        f.dest = f.dest.wrapping_sub(8 * FU);
                    }
                }
                4 => f.dest = self.next_floor(s),
                10 => {
                    f.speed = 4 * FU;
                    f.dest = self.next_floor(s);
                }
                5 => {
                    let mut min = i32::MAX;
                    for k in self.sec_lines(s) {
                        let l = &self.l.lines[self.l.seclines[k]];
                        if l.flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        for sd in l.sides {
                            if sd != -1 {
                                min = min.min(self.texheight[self.l.sides[sd as u16 as usize].bottom as usize]);
                            }
                        }
                    }
                    f.dest = own.wrapping_add(min);
                }
                6 => {
                    f.dir = -1;
                    f.dest = self.lowest_floor(s);
                    f.texture = self.l.sectors[s].floorpic;
                    let first = self.l.sectors[s].first;
                    let mut count = self.l.sectors[s].count;
                    let mut i = 0;
                    while i < count && first + i < self.l.seclines.len() {
                        let l = &self.l.lines[self.l.seclines[first + i]];
                        i += 1;
                        if l.flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        let o = if l.front == s as i32 { l.back } else { l.front };
                        if o < 0 {
                            continue;
                        }
                        let o = &self.l.sectors[o as usize];
                        count = o.count;
                        if o.floor == f.dest {
                            f.texture = o.floorpic;
                            f.newspecial = o.special;
                            break;
                        }
                    }
                }
                7 | 8 => {
                    f.dest = own.wrapping_add(24 * FU);
                    if typ == 8 {
                        if let Some(li) = line {
                            let fr = self.l.lines[li].front as usize;
                            let (pic, sp) = (self.l.sectors[fr].floorpic, self.l.sectors[fr].special);
                            self.l.sectors[s].floorpic = pic;
                            self.l.sectors[s].special = sp;
                        }
                    }
                }
                12 => f.dest = own.wrapping_add(512 * FU),
                _ => {}
            }
            self.new_mover(f, true);
        }
        rtn
    }
    fn build_stairs(&mut self, tag: i32, speed: i32, step: i32) -> bool {
        let mut rtn = false;
        let mut s = 0;
        while s < self.l.numsectors {
            if self.l.sectors[s].tag != tag || self.busy(s) {
                s += 1;
                continue;
            }
            rtn = true;
            let mut goal = self.l.sectors[s].floor.wrapping_add(step);
            let pic = self.l.sectors[s].floorpic;
            let mk = |s: usize, dest: i32| Mover { kind: MK::Floor, typ: 0, sector: s, dir: 1, speed, dest, crush: 10, ..Default::default() };
            self.new_mover(mk(s, goal), true);
            loop {
                let mut next = None;
                for k in self.sec_lines(s) {
                    let l = &self.l.lines[self.l.seclines[k]];
                    if l.flags & ML_TWOSIDED == 0 || l.front != s as i32 || l.back < 0 {
                        continue;
                    }
                    let o = l.back as usize;
                    if self.l.sectors[o].floorpic != pic {
                        continue;
                    }
                    goal = goal.wrapping_add(step);
                    if self.busy(o) {
                        continue;
                    }
                    next = Some(o);
                    break;
                }
                let Some(o) = next else { break };
                s = o;
                self.new_mover(mk(s, goal), true);
            }
            s += 1;
        }
        rtn
    }
    fn do_donut(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let sec = &self.l.sectors[s];
            let ring = if sec.count > 0 { self.neighbor(self.l.seclines[sec.first], s) } else { None };
            let Some(ring) = ring else { return rtn };
            let mut model = None;
            for k in self.sec_lines(ring) {
                let l = &self.l.lines[self.l.seclines[k]];
                if l.back != s as i32 {
                    model = Some(l.back);
                    break;
                }
            }
            let Some(md) = model else { continue };
            let (h, pic) = if md < 0 { (0, 22) } else { (self.l.sectors[md as usize].floor, self.l.sectors[md as usize].floorpic) };
            let base = Mover { kind: MK::Floor, speed: FU / 2, dest: h, ..Default::default() };
            self.new_mover(Mover { typ: 11, sector: ring, dir: 1, texture: pic, ..base }, true);
            self.new_mover(Mover { typ: 0, sector: s, dir: -1, ..base }, true);
        }
        rtn
    }

    // ------------------------------------------------------------ ceilings (§7)
    fn ceiling_think(&mut self, m: usize) {
        let c = self.movers[m];
        let o = Org::Sector(c.sector);
        if c.dir == 0 {
            return;
        }
        let r = if c.dir == 1 {
            self.move_plane(c.sector, c.speed, c.high, 0, true, 1)
        } else {
            self.move_plane(c.sector, c.speed, c.low, c.crush, true, -1)
        };
        if self.leveltime & 7 == 0 && c.typ != 5 {
            self.sound(o, "stnmov");
        }
        match (c.dir, r) {
            (1, Res::Arrived) => match c.typ {
                1 => self.end_ceiling(m),
                3..=5 => {
                    if c.typ == 5 {
                        self.sound(o, "pstop");
                    }
                    self.movers[m].dir = -1;
                }
                _ => {}
            },
            (-1, Res::Arrived) => match c.typ {
                0 | 2 => self.end_ceiling(m),
                3..=5 => {
                    if c.typ == 5 {
                        self.sound(o, "pstop");
                    }
                    if c.typ != 4 {
                        self.movers[m].speed = FU;
                    }
                    self.movers[m].dir = 1;
                }
                _ => {}
            },
            (-1, Res::Blocked) => {
                if matches!(c.typ, 2 | 3 | 5) {
                    self.movers[m].speed = FU / 8;
                }
            }
            _ => {}
        }
    }
    fn end_ceiling(&mut self, m: usize) {
        if let Some(i) = self.activeceilings.iter().position(|&c| c == m as i32) {
            self.activeceilings[i] = NONE;
            self.end_mover(m);
        }
    }
    fn do_ceiling(&mut self, tag: i32, typ: i32) -> bool {
        if typ >= 3 {
            for i in 0..30 {
                let c = self.activeceilings[i];
                if c >= 0 && self.movers[c as usize].tag == tag && self.movers[c as usize].dir == 0 {
                    let c = &mut self.movers[c as usize];
                    c.dir = c.olddir;
                    c.paused = false;
                }
            }
        }
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let sec = &self.l.sectors[s];
            let (f, ce, t) = (sec.floor, sec.ceil, sec.tag);
            let mut c = Mover { kind: MK::Ceiling, typ, sector: s, tag: t, dir: -1, speed: FU, ..Default::default() };
            match typ {
                0 => c.low = f,
                1 => {
                    c.dir = 1;
                    c.high = self.highest_ceiling(s);
                }
                2 => c.low = f.wrapping_add(8 * FU),
                _ => {
                    c.low = f.wrapping_add(8 * FU);
                    c.high = ce;
                    c.crush = 1;
                    if typ == 4 {
                        c.speed = 2 * FU;
                    }
                }
            }
            let m = self.new_mover(c, true);
            if let Some(i) = self.activeceilings.iter().position(|&c| c == NONE) {
                self.activeceilings[i] = m as i32;
            }
        }
        rtn
    }
    fn stop_ceilings(&mut self, tag: i32) {
        for i in 0..30 {
            let c = self.activeceilings[i];
            if c >= 0 {
                let c = &mut self.movers[c as usize];
                if c.tag == tag && c.dir != 0 {
                    c.olddir = c.dir;
                    c.dir = 0;
                    c.paused = true;
                }
            }
        }
    }

    // ------------------------------------------------------------ lifts (§8)
    fn plat_think(&mut self, m: usize) {
        let p = self.movers[m];
        let o = Org::Sector(p.sector);
        match p.status {
            0 => {
                let r = self.move_plane(p.sector, p.speed, p.high, p.crush, false, 1);
                if matches!(p.typ, 2 | 3) && self.leveltime & 7 == 0 {
                    self.sound(o, "stnmov");
                }
                let wait = self.movers[m].wait;
                if r == Res::Blocked && p.crush == 0 {
                    self.movers[m].count = wait;
                    self.movers[m].status = 1;
                    self.sound(o, "pstart");
                } else if r == Res::Arrived {
                    self.movers[m].count = wait;
                    self.movers[m].status = 2;
                    self.sound(o, "pstop");
                    if p.typ != 0 {
                        self.end_plat(m);
                    }
                }
            }
            1 => {
                if self.move_plane(p.sector, p.speed, p.low, 0, false, -1) == Res::Arrived {
                    self.movers[m].count = self.movers[m].wait;
                    self.movers[m].status = 2;
                    self.sound(o, "pstop");
                }
            }
            2 => {
                self.movers[m].count -= 1;
                if self.movers[m].count == 0 {
                    self.movers[m].status = if self.l.sectors[p.sector].floor == p.low { 0 } else { 1 };
                    self.sound(o, "pstart");
                }
            }
            _ => {}
        }
    }
    fn end_plat(&mut self, m: usize) {
        if let Some(i) = self.activeplats.iter().position(|&c| c == m as i32) {
            self.activeplats[i] = NONE;
            self.end_mover(m);
        }
    }
    fn do_plat(&mut self, li: usize, typ: i32, amount: i32) -> bool {
        let l = self.l.lines[li];
        if typ == 0 {
            for i in 0..30 {
                let c = self.activeplats[i];
                if c >= 0 {
                    let c = &mut self.movers[c as usize];
                    if c.tag == l.tag && c.status == 3 {
                        c.status = c.oldstatus;
                        c.paused = false;
                    }
                }
            }
        }
        let mut rtn = false;
        for s in self.tagged(l.tag) {
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let own = self.l.sectors[s].floor;
            let fp = self.l.sectors[l.front as usize].floorpic;
            let mut p = Mover { kind: MK::Plat, typ, sector: s, tag: l.tag, ..Default::default() };
            let o = Org::Sector(s);
            match typ {
                2 | 3 => {
                    p.speed = FU / 2;
                    self.l.sectors[s].floorpic = fp;
                    p.high = if typ == 2 { own.wrapping_add(amount * FU) } else { self.next_floor(s) };
                    if typ == 3 {
                        self.l.sectors[s].special = 0;
                    }
                    self.sound(o, "stnmov");
                }
                1 | 4 => {
                    p.speed = if typ == 1 { 4 * FU } else { 8 * FU };
                    p.low = self.lowest_floor(s);
                    p.high = own;
                    p.wait = 105;
                    p.status = 1;
                    self.sound(o, "pstart");
                }
                _ => {
                    p.speed = FU;
                    p.low = self.lowest_floor(s);
                    p.high = self.highest_floor(s).max(own);
                    p.wait = 105;
                    p.status = self.rnd() & 1;
                    self.sound(o, "pstart");
                }
            }
            let m = self.new_mover(p, true);
            match self.activeplats.iter().position(|&c| c == NONE) {
                Some(i) => self.activeplats[i] = m as i32,
                None => fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }
    fn stop_plats(&mut self, tag: i32) {
        for i in 0..30 {
            let c = self.activeplats[i];
            if c >= 0 {
                let c = &mut self.movers[c as usize];
                if c.tag == tag && c.status != 3 {
                    c.oldstatus = c.status;
                    c.status = 3;
                    c.paused = true;
                }
            }
        }
    }

    // ------------------------------------------------------------ lights (§4)
    fn light_think(&mut self, m: usize) {
        let s = self.movers[m].sector;
        let mut light = self.l.sectors[s].light;
        let l = self.movers[m];
        if l.kind == MK::Glow {
            light += GLOW_SPEED * l.dir;
            if (l.dir < 0 && light <= l.dark) || (l.dir > 0 && light >= l.bright) {
                light -= GLOW_SPEED * l.dir;
                self.movers[m].dir = -l.dir;
            }
        } else {
            self.movers[m].count -= 1;
            if self.movers[m].count != 0 {
                return;
            }
            let count;
            match l.kind {
                MK::Flash => {
                    if light == l.bright {
                        light = l.dark;
                        count = (self.rnd() & l.mintime) + 1;
                    } else {
                        light = l.bright;
                        count = (self.rnd() & l.maxtime) + 1;
                    }
                }
                MK::Strobe => {
                    if light == l.dark {
                        light = l.bright;
                        count = l.maxtime;
                    } else {
                        light = l.dark;
                        count = l.mintime;
                    }
                }
                _ => {
                    let a = (self.rnd() & 3) * 16;
                    light = if light - a < l.dark { l.dark } else { l.bright - a };
                    count = 4;
                }
            }
            self.movers[m].count = count;
        }
        self.l.sectors[s].light = light as i16 as i32;
    }
    /// bright time in maxtime, dark time in mintime
    fn spawn_strobe(&mut self, s: usize, dark: i32, sync: bool) {
        let bright = self.l.sectors[s].light;
        let mut d = self.darkest(s);
        if d == bright {
            d = 0;
        }
        self.l.sectors[s].special = 0;
        let count = if sync { 1 } else { (self.rnd() & 7) + 1 };
        self.new_mover(Mover { kind: MK::Strobe, sector: s, bright, dark: d, maxtime: 5, mintime: dark, count, ..Default::default() }, false);
    }
    fn light_on(&mut self, tag: i32, bright: i32) {
        let mut b = bright;
        for s in self.tagged(tag) {
            if b == 0 {
                b = self.neighbors(s).map(|n| n.light).fold(0, i32::max);
            }
            self.l.sectors[s].light = b;
        }
    }
    fn light_off(&mut self, tag: i32) {
        for s in self.tagged(tag) {
            self.l.sectors[s].light = self.darkest(s);
        }
    }
    fn start_strobes(&mut self, tag: i32) {
        for s in self.tagged(tag) {
            if !self.busy(s) {
                self.spawn_strobe(s, 35, false);
            }
        }
    }

    // ------------------------------------------------------------ teleport (§9)
    fn teleport(&mut self, li: usize, side: i32, m: usize) {
        if self.mobjs[m].flags & MF_MISSILE != 0 || side == 1 {
            return;
        }
        for s in self.tagged(self.l.lines[li].tag) {
            let dest = self.objects().find(|&i| self.mobjs[i].typ == T_TELEPORTMAN && self.mobjs[i].sector == s);
            let Some(d) = dest else { continue };
            let (dx, dy, da) = (self.mobjs[d].x, self.mobjs[d].y, self.mobjs[d].angle);
            let (ox, oy, oz) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].z);
            if !self.teleport_move(m, dx, dy) {
                return;
            }
            let mo = &mut self.mobjs[m];
            mo.z = mo.floorz;
            let (z, p) = (mo.z, mo.player);
            if p >= 0 {
                let pl = &mut self.players[p as usize];
                pl.viewz = z.wrapping_add(pl.viewheight);
            }
            let f = self.spawn_mobj(ox, oy, oz, T_TFOG);
            self.sound(Org::Mobj(f as i32), "telept");
            let f = self.spawn_mobj(dx.wrapping_add(20 * cosa(da)), dy.wrapping_add(20 * sina(da)), z, T_TFOG);
            self.sound(Org::Mobj(f as i32), "telept");
            let mo = &mut self.mobjs[m];
            if p >= 0 {
                mo.reaction = 18;
            }
            mo.angle = da;
            mo.momx = 0;
            mo.momy = 0;
            mo.momz = 0;
            return;
        }
    }

    // ------------------------------------------------------------ crossing (§1.1)
    pub fn cross_special(&mut self, li: usize, side: i32, m: usize) {
        let l = self.l.lines[li];
        let isp = self.mobjs[m].player >= 0;
        if !isp {
            if matches!(self.mobjs[m].typ, 33 | 34 | 35 | 31 | 32 | 16) {
                return;
            }
            if !matches!(l.special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let t = l.tag;
        let once = match l.special {
            2 => (self.do_door(t, 3), true).1,
            3 => (self.do_door(t, 2), true).1,
            4 => (self.do_door(t, 0), true).1,
            5 => (self.do_floor(t, Some(li), 3), true).1,
            6 => (self.do_ceiling(t, 4), true).1,
            8 => (self.build_stairs(t, FU / 4, 8 * FU), true).1,
            10 => (self.do_plat(li, 1, 0), true).1,
            12 => (self.light_on(t, 0), true).1,
            13 => (self.light_on(t, 255), true).1,
            16 => (self.do_door(t, 1), true).1,
            17 => (self.start_strobes(t), true).1,
            19 => (self.do_floor(t, Some(li), 0), true).1,
            22 => (self.do_plat(li, 3, 0), true).1,
            25 => (self.do_ceiling(t, 3), true).1,
            30 => (self.do_floor(t, Some(li), 5), true).1,
            35 => (self.light_on(t, 35), true).1,
            36 => (self.do_floor(t, Some(li), 2), true).1,
            37 => (self.do_floor(t, Some(li), 6), true).1,
            38 => (self.do_floor(t, Some(li), 1), true).1,
            39 => (self.teleport(li, side, m), true).1,
            40 => {
                self.do_ceiling(t, 1);
                self.do_floor(t, Some(li), 1);
                true
            }
            44 => (self.do_ceiling(t, 2), true).1,
            52 => (self.exit_level(), false).1,
            53 => (self.do_plat(li, 0, 0), true).1,
            54 => (self.stop_plats(t), true).1,
            56 => (self.do_floor(t, Some(li), 9), true).1,
            57 => (self.stop_ceilings(t), true).1,
            58 => (self.do_floor(t, Some(li), 7), true).1,
            59 => (self.do_floor(t, Some(li), 8), true).1,
            100 => (self.build_stairs(t, 4 * FU, 16 * FU), true).1,
            104 => (self.light_off(t), true).1,
            108 => (self.do_door(t, 5), true).1,
            109 => (self.do_door(t, 6), true).1,
            110 => (self.do_door(t, 7), true).1,
            119 => (self.do_floor(t, Some(li), 4), true).1,
            121 => (self.do_plat(li, 4, 0), true).1,
            124 => (self.secret_exit_level(), false).1,
            125 => {
                if !isp {
                    self.teleport(li, side, m);
                }
                !isp
            }
            130 => (self.do_floor(t, Some(li), 10), true).1,
            141 => (self.do_ceiling(t, 5), true).1,
            72 => (self.do_ceiling(t, 2), false).1,
            73 => (self.do_ceiling(t, 3), false).1,
            74 => (self.stop_ceilings(t), false).1,
            75 => (self.do_door(t, 2), false).1,
            76 => (self.do_door(t, 1), false).1,
            77 => (self.do_ceiling(t, 4), false).1,
            79 => (self.light_on(t, 35), false).1,
            80 => (self.light_on(t, 0), false).1,
            81 => (self.light_on(t, 255), false).1,
            82 => (self.do_floor(t, Some(li), 1), false).1,
            83 => (self.do_floor(t, Some(li), 0), false).1,
            84 => (self.do_floor(t, Some(li), 6), false).1,
            86 => (self.do_door(t, 3), false).1,
            87 => (self.do_plat(li, 0, 0), false).1,
            88 => (self.do_plat(li, 1, 0), false).1,
            89 => (self.stop_plats(t), false).1,
            90 => (self.do_door(t, 0), false).1,
            91 => (self.do_floor(t, Some(li), 3), false).1,
            92 => (self.do_floor(t, Some(li), 7), false).1,
            93 => (self.do_floor(t, Some(li), 8), false).1,
            94 => (self.do_floor(t, Some(li), 9), false).1,
            95 => (self.do_plat(li, 3, 0), false).1,
            96 => (self.do_floor(t, Some(li), 5), false).1,
            97 => (self.teleport(li, side, m), false).1,
            98 => (self.do_floor(t, Some(li), 2), false).1,
            105 => (self.do_door(t, 5), false).1,
            106 => (self.do_door(t, 6), false).1,
            107 => (self.do_door(t, 7), false).1,
            120 => (self.do_plat(li, 4, 0), false).1,
            126 => {
                if !isp {
                    self.teleport(li, side, m);
                }
                false
            }
            128 => (self.do_floor(t, Some(li), 4), false).1,
            129 => (self.do_floor(t, Some(li), 10), false).1,
            _ => false,
        };
        if once {
            self.l.lines[li].special = 0;
        }
    }

    // ------------------------------------------------------------ using (§1.2)
    pub fn use_special(&mut self, m: usize, li: usize, side: i32) -> bool {
        let l = self.l.lines[li];
        if side != 0 {
            return l.special == 124;
        }
        if self.mobjs[m].player < 0 && (l.flags & ML_SECRET != 0 || !matches!(l.special, 1 | 32 | 33 | 34)) {
            return false;
        }
        let t = l.tag;
        let f = Some(li);
        let (started, again) = match l.special {
            1 | 26 | 27 | 28 | 31..=34 | 117 | 118 => {
                self.vertical_door(li, m);
                return true;
            }
            11 | 51 => {
                self.change_switch(li, false);
                if l.special == 11 {
                    self.exit_level()
                } else {
                    self.secret_exit_level()
                }
                return true;
            }
            138 | 139 => {
                self.light_on(t, if l.special == 138 { 255 } else { 35 });
                (true, true)
            }
            7 => (self.build_stairs(t, FU / 4, 8 * FU), false),
            9 => (self.do_donut(t), false),
            14 => (self.do_plat(li, 2, 32), false),
            15 => (self.do_plat(li, 2, 24), false),
            18 => (self.do_floor(t, f, 4), false),
            20 => (self.do_plat(li, 3, 0), false),
            21 => (self.do_plat(li, 1, 0), false),
            23 => (self.do_floor(t, f, 1), false),
            29 => (self.do_door(t, 0), false),
            41 => (self.do_ceiling(t, 0), false),
            71 => (self.do_floor(t, f, 2), false),
            49 => (self.do_ceiling(t, 3), false),
            50 => (self.do_door(t, 2), false),
            55 => (self.do_floor(t, f, 9), false),
            101 => (self.do_floor(t, f, 3), false),
            102 => (self.do_floor(t, f, 0), false),
            103 => (self.do_door(t, 3), false),
            111 => (self.do_door(t, 5), false),
            112 => (self.do_door(t, 6), false),
            113 => (self.do_door(t, 7), false),
            122 => (self.do_plat(li, 4, 0), false),
            127 => (self.build_stairs(t, 4 * FU, 16 * FU), false),
            131 => (self.do_floor(t, f, 10), false),
            133 | 135 | 137 => (self.do_locked_door(t, 6, m, l.special), false),
            140 => (self.do_floor(t, f, 12), false),
            42 => (self.do_door(t, 2), true),
            43 => (self.do_ceiling(t, 0), true),
            45 => (self.do_floor(t, f, 0), true),
            60 => (self.do_floor(t, f, 1), true),
            61 => (self.do_door(t, 3), true),
            62 => (self.do_plat(li, 1, 1), true),
            63 => (self.do_door(t, 0), true),
            64 => (self.do_floor(t, f, 3), true),
            65 => (self.do_floor(t, f, 9), true),
            66 => (self.do_plat(li, 2, 24), true),
            67 => (self.do_plat(li, 2, 32), true),
            68 => (self.do_plat(li, 3, 0), true),
            69 => (self.do_floor(t, f, 4), true),
            70 => (self.do_floor(t, f, 2), true),
            114 => (self.do_door(t, 5), true),
            115 => (self.do_door(t, 6), true),
            116 => (self.do_door(t, 7), true),
            123 => (self.do_plat(li, 4, 0), true),
            132 => (self.do_floor(t, f, 10), true),
            99 | 134 | 136 => (self.do_locked_door(t, 6, m, l.special), true),
            _ => return true,
        };
        if started {
            self.change_switch(li, again);
        }
        true
    }
    // ------------------------------------------------------------ shooting (§1.3)
    pub fn shoot_special(&mut self, m: usize, li: usize) {
        let l = self.l.lines[li];
        if self.mobjs[m].player < 0 && l.special != 46 {
            return;
        }
        match l.special {
            24 => {
                self.do_floor(l.tag, Some(li), 3);
                self.change_switch(li, false);
            }
            46 => {
                self.do_door(l.tag, 3);
                self.change_switch(li, true);
            }
            47 => {
                self.do_plat(li, 3, 0);
                self.change_switch(li, false);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ switches (§10)
    fn side_part(&mut self, sd: usize, part: usize) -> &mut i32 {
        let s = &mut self.l.sides[sd];
        match part {
            0 => &mut s.top,
            1 => &mut s.mid,
            _ => &mut s.bottom,
        }
    }
    fn change_switch(&mut self, li: usize, again: bool) {
        if !again {
            self.l.lines[li].special = 0;
        }
        let sd = self.l.lines[li].sides[0] as u16 as usize;
        let tex = [self.l.sides[sd].top, self.l.sides[sd].mid, self.l.sides[sd].bottom];
        for i in 0..self.switchlist.len() {
            let Some(part) = (0..3).find(|&k| tex[k] == self.switchlist[i]) else { continue };
            let o = if self.buttons[0].timer != 0 { Org::Sector(self.buttons[0].org as usize) } else { Org::Nowhere };
            self.sound(o, "swtchn");
            *self.side_part(sd, part) = self.switchlist[i ^ 1];
            if again {
                if self.buttons.iter().any(|b| b.timer != 0 && b.line == li as i32) {
                    return;
                }
                let Some(b) = self.buttons.iter().position(|b| b.timer == 0) else { fatal("P_StartButton: no button slots left!") };
                self.buttons[b] = Button { line: li as i32, part, tex: self.switchlist[i], timer: 35, org: self.l.lines[li].front };
            }
            return;
        }
    }

    // ------------------------------------------------------------ end of a tic (§1, §10, §11)
    pub fn update_specials(&mut self) {
        if let Some(t) = &mut self.leveltimer {
            *t -= 1;
            if *t == 0 {
                self.exit_level();
            }
        }
        for &(flat, base, n) in &self.animlist {
            let tr = if flat { &mut self.flattrans } else { &mut self.textrans };
            for i in base..base + n {
                let v = base + (self.leveltime / 8 + i) % n;
                if i >= 0 && (i as usize) < tr.len() {
                    tr[i as usize] = v;
                }
            }
        }
        for i in 0..self.l.linespecials.len() {
            let l = self.l.lines[self.l.linespecials[i]];
            if l.special == 48 {
                let s = &mut self.l.sides[l.sides[0] as u16 as usize];
                s.xoff = s.xoff.wrapping_add(FU);
            }
        }
        for i in 0..16 {
            if self.buttons[i].timer != 0 {
                self.buttons[i].timer -= 1;
                if self.buttons[i].timer == 0 {
                    let b = self.buttons[i];
                    let sd = self.l.lines[b.line as usize].sides[0] as u16 as usize;
                    *self.side_part(sd, b.part) = b.tex;
                    self.sound(Org::Button(i), "swtchn");
                    self.buttons[i] = Button::default();
                }
            }
        }
    }

    // ------------------------------------------------------------ start of a level (§12)
    pub fn spawn_specials(&mut self) {
        self.leveltimer = (self.deathmatch != 0 && self.opt.timelimit > 0).then(|| self.opt.timelimit.wrapping_mul(2100));
        for s in 0..self.l.numsectors {
            let light = self.l.sectors[s].light;
            match self.l.sectors[s].special {
                1 => {
                    let dark = self.darkest(s);
                    self.l.sectors[s].special = 0;
                    let count = (self.rnd() & 64) + 1;
                    self.new_mover(
                        Mover { kind: MK::Flash, sector: s, bright: light, dark, maxtime: 64, mintime: 7, count, ..Default::default() },
                        false,
                    );
                }
                2 => self.spawn_strobe(s, FAST_DARK, false),
                3 => self.spawn_strobe(s, 35, false),
                4 => {
                    self.spawn_strobe(s, FAST_DARK, false);
                    self.l.sectors[s].special = 4;
                }
                8 => {
                    let dark = self.darkest(s);
                    self.l.sectors[s].special = 0;
                    self.new_mover(Mover { kind: MK::Glow, sector: s, bright: light, dark, dir: -1, ..Default::default() }, false);
                }
                9 => self.totalsecret += 1,
                10 => {
                    self.l.sectors[s].special = 0;
                    self.new_mover(
                        Mover { kind: MK::Door, typ: 0, sector: s, speed: DOOR_SPEED, dir: 0, count: 1050, ..Default::default() },
                        true,
                    );
                }
                12 => self.spawn_strobe(s, 35, true),
                13 => self.spawn_strobe(s, FAST_DARK, true),
                14 => {
                    self.l.sectors[s].special = 0;
                    let high = self.door_top(s);
                    self.new_mover(
                        Mover {
                            kind: MK::Door,
                            typ: 4,
                            sector: s,
                            speed: DOOR_SPEED,
                            dir: 2,
                            count: 10500,
                            wait: DOOR_WAIT,
                            high,
                            ..Default::default()
                        },
                        true,
                    );
                }
                17 => {
                    let dark = self.darkest(s) + 16;
                    self.l.sectors[s].special = 0;
                    self.new_mover(Mover { kind: MK::Fire, sector: s, bright: light, dark, count: 4, ..Default::default() }, false);
                }
                _ => {}
            }
        }
        self.l.linespecials = (0..self.l.lines.len()).filter(|&i| self.l.lines[i].special == 48).collect();
        if self.l.linespecials.len() > 64 {
            fatal("Too many scrolling wall linedefs!");
        }
        self.activeceilings = [NONE; 30];
        self.activeplats = [NONE; 30];
        self.buttons = [Button::default(); 16];
    }
}
