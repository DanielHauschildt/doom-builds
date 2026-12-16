//! Doors, floors, stairs, ceilings, lifts, lights, switches, teleports (spec chapter 08).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind { Door = 1, Floor, Ceiling, Lift, Broken, Strobe, Glow, Flicker }

/// One mover. The meaning of some fields depends on the kind.
#[derive(Clone, Debug)]
pub struct Mover {
    pub removed: bool,
    pub kind: Kind,
    pub typ: i32,
    pub sector: usize,
    /// direction; for lifts the phase
    pub dir: i32,
    pub olddir: i32,
    pub speed: i32,
    /// top height, high, ceiling top
    pub top: i32,
    /// goal of a floor, low, ceiling bottom
    pub bottom: i32,
    pub wait: i32,
    pub count: i32,
    pub crush: i32,
    pub tag: i32,
    pub newspecial: i32,
    pub newflat: i32,
    pub bright: i32,
    pub dark: i32,
    pub brighttime: i32,
    pub darktime: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Res { Moved, Blocked, Arrived }

const UP: i32 = 0;
const DOWN: i32 = 1;
const WAITING: i32 = 2;
const PAUSED: i32 = 3;
const HALF: i32 = FRACUNIT / 2;

impl Game {
    pub fn new_mover(&mut self, kind: Kind, typ: i32, sector: usize) -> usize {
        self.movers.push(Mover {
            removed: false, kind, typ, sector, dir: 0, olddir: 0, speed: 0, top: 0, bottom: 0, wait: 0, count: 0, crush: 0,
            tag: 0, newspecial: 0, newflat: 0, bright: 0, dark: 0, brighttime: 0, darktime: 0,
        });
        let i = self.movers.len() - 1;
        self.order.push(Thinker::Mover(i));
        if matches!(kind, Kind::Door | Kind::Floor | Kind::Ceiling | Kind::Lift) {
            self.sectors[sector].mover = Some(i);
        }
        i
    }
    fn end_mover(&mut self, i: usize) {
        self.sectors[self.movers[i].sector].mover = None;
        self.movers[i].removed = true;
    }

    // ---- neighbors ----
    fn neighbor(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.lines[li];
        if l.flags & 4 == 0 {
            return None;
        }
        if l.front == sec { l.back } else { Some(l.front) }
    }
    fn neighbors(&self, sec: usize) -> impl Iterator<Item = &Sector> + '_ {
        self.sectors[sec].lines.iter().filter_map(move |&l| self.neighbor(l, sec)).map(|n| &self.sectors[n])
    }
    pub fn lowest_floor(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.floor).fold(self.sectors[s].floor, i32::min)
    }
    fn highest_floor(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.floor).fold(-500 * FRACUNIT, i32::max)
    }
    fn next_floor(&self, s: usize) -> i32 {
        let mut limit = self.sectors[s].floor;
        let mut v: Vec<i32> = Vec::new();
        for n in self.neighbors(s) {
            if n.floor > limit {
                if v.len() == 21 {
                    limit = n.floor;
                } else if v.len() == 22 {
                    crate::fatal("Sector with more than 22 adjoining sectors");
                }
                v.push(n.floor);
            }
        }
        v.into_iter().min().unwrap_or(self.sectors[s].floor)
    }
    fn lowest_ceiling(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.ceil).fold(i32::MAX, i32::min)
    }
    fn highest_ceiling(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.ceil).fold(0, i32::max)
    }
    fn darkest(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.light).fold(self.sectors[s].light, i16::min) as i32
    }
    fn next_tagged(&self, tag: i16, start: i64) -> Option<usize> {
        ((start + 1) as usize..self.nsec).find(|&i| self.sectors[i].tag == tag)
    }
    fn tagged(&self, tag: i16) -> Vec<usize> {
        (0..self.nsec).filter(|&i| self.sectors[i].tag == tag).collect()
    }
    fn busy(&self, s: usize) -> bool {
        self.sectors[s].mover.is_some()
    }

    // ---- moving a floor or ceiling ----
    fn plane(&mut self, sec: usize, ceiling: bool) -> &mut i32 {
        let s = &mut self.sectors[sec];
        if ceiling { &mut s.ceil } else { &mut s.floor }
    }
    fn move_plane(&mut self, sec: usize, speed: i32, goal: i32, crush: i32, ceiling: bool, dir: i32) -> Res {
        let last = *self.plane(sec, ceiling);
        let c = crush != 0;
        let new = if dir < 0 { last.wrapping_sub(speed) } else { last.wrapping_add(speed) };
        if (dir < 0 && new < goal) || (dir > 0 && new > goal) {
            *self.plane(sec, ceiling) = goal;
            if self.change_sector(sec, c) {
                *self.plane(sec, ceiling) = last;
                self.change_sector(sec, c);
            }
            return Res::Arrived;
        }
        *self.plane(sec, ceiling) = new;
        if !self.change_sector(sec, c) || (ceiling && dir > 0) {
            return Res::Moved;
        }
        if !(ceiling || dir > 0) || crush != 1 {
            *self.plane(sec, ceiling) = last;
            self.change_sector(sec, c);
        }
        Res::Blocked
    }

    // ---- turns ----
    pub fn mover_think(&mut self, i: usize) {
        let m = self.movers[i].clone();
        let sec = m.sector;
        match m.kind {
            Kind::Door => self.door_think(i, m),
            Kind::Floor => {
                let r = self.move_plane(sec, m.speed, m.bottom, m.crush, false, m.dir);
                if self.leveltime & 7 == 0 {
                    self.sound_sector(sec, SFX_STNMOV);
                }
                if r == Res::Arrived {
                    let m = self.movers[i].clone();
                    self.end_mover(i);
                    if (m.typ == 11 && m.dir == 1) || (m.typ == 6 && m.dir == -1) {
                        self.sectors[sec].special = m.newspecial as i16;
                        self.sectors[sec].floorpic = m.newflat;
                    }
                    self.sound_sector(sec, SFX_PSTOP);
                }
            }
            Kind::Ceiling => self.ceiling_think(i, m),
            Kind::Lift => {
                match m.dir {
                    UP => {
                        let r = self.move_plane(sec, m.speed, m.top, m.crush, false, 1);
                        if (m.typ == 2 || m.typ == 3) && self.leveltime & 7 == 0 {
                            self.sound_sector(sec, SFX_STNMOV);
                        }
                        let l = &mut self.movers[i];
                        if r == Res::Blocked && l.crush == 0 {
                            l.count = l.wait;
                            l.dir = DOWN;
                            self.sound_sector(sec, SFX_PSTART);
                        } else if r == Res::Arrived {
                            l.count = l.wait;
                            l.dir = WAITING;
                            self.sound_sector(sec, SFX_PSTOP);
                            if m.typ != 0 {
                                match self.activeplats.iter_mut().find(|p| **p == Some(i)) {
                                    Some(p) => *p = None,
                                    None => crate::fatal("P_RemoveActivePlat: can't find plat!"),
                                }
                                self.end_mover(i);
                            }
                        }
                    }
                    DOWN => {
                        if self.move_plane(sec, m.speed, m.bottom, 0, false, -1) == Res::Arrived {
                            let l = &mut self.movers[i];
                            l.count = l.wait;
                            l.dir = WAITING;
                            self.sound_sector(sec, SFX_PSTOP);
                        }
                    }
                    WAITING => {
                        let f = self.sectors[sec].floor;
                        let l = &mut self.movers[i];
                        l.count = l.count.wrapping_sub(1);
                        if l.count == 0 {
                            l.dir = if f == l.bottom { UP } else { DOWN };
                            self.sound_sector(sec, SFX_PSTART);
                        }
                    }
                    _ => {}
                }
            }
            Kind::Glow => {
                let s = &mut self.sectors[sec];
                let l = &mut self.movers[i];
                if l.dir == -1 {
                    s.light -= 8;
                    if s.light as i32 <= l.dark {
                        s.light += 8;
                        l.dir = 1;
                    }
                } else {
                    s.light += 8;
                    if s.light as i32 >= l.bright {
                        s.light -= 8;
                        l.dir = -1;
                    }
                }
            }
            Kind::Broken | Kind::Strobe | Kind::Flicker => {
                let l = &mut self.movers[i];
                l.count = l.count.wrapping_sub(1);
                if l.count != 0 {
                    return;
                }
                let cur = self.sectors[sec].light as i32;
                let (light, count) = match m.kind {
                    Kind::Broken => {
                        if cur == m.bright { (m.dark, (self.rnd() & 7) + 1) } else { (m.bright, (self.rnd() & 64) + 1) }
                    }
                    Kind::Strobe => {
                        if cur == m.dark { (m.bright, m.brighttime) } else { (m.dark, m.darktime) }
                    }
                    _ => {
                        let drop = (self.rnd() & 3) * 16;
                        (if cur - drop < m.dark { m.dark } else { m.bright - drop }, 4)
                    }
                };
                self.sectors[sec].light = light as i16;
                self.movers[i].count = count;
            }
        }
    }

    fn door_think(&mut self, i: usize, m: Mover) {
        let sec = m.sector;
        match m.dir {
            0 | 2 => {
                let d = &mut self.movers[i];
                d.count = d.count.wrapping_sub(1);
                if d.count != 0 {
                    return;
                }
                let (dir, snd) = match (m.dir, m.typ) {
                    (0, 0) => (-1, SFX_DORCLS),
                    (0, 5) => (-1, SFX_BDCLS),
                    (0, 1) => (1, SFX_DOROPN),
                    (2, 4) => {
                        d.typ = 0;
                        (1, SFX_DOROPN)
                    }
                    _ => return,
                };
                d.dir = dir;
                self.sound_sector(sec, snd);
            }
            -1 => {
                let f = self.sectors[sec].floor;
                match self.move_plane(sec, m.speed, f, 0, true, -1) {
                    Res::Arrived => match m.typ {
                        5 | 7 => {
                            self.end_mover(i);
                            self.sound_sector(sec, SFX_BDCLS);
                        }
                        0 | 2 => self.end_mover(i),
                        1 => {
                            self.movers[i].dir = 0;
                            self.movers[i].count = 1050;
                        }
                        _ => {}
                    },
                    Res::Blocked if m.typ != 2 && m.typ != 7 => {
                        self.movers[i].dir = 1;
                        self.sound_sector(sec, SFX_DOROPN);
                    }
                    _ => {}
                }
            }
            1 => {
                if self.move_plane(sec, m.speed, m.top, 0, true, 1) == Res::Arrived {
                    match m.typ {
                        0 | 5 => {
                            self.movers[i].dir = 0;
                            self.movers[i].count = m.wait;
                        }
                        1 | 3 | 6 => self.end_mover(i),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn ceiling_think(&mut self, i: usize, m: Mover) {
        let sec = m.sector;
        if m.dir == 0 {
            return;
        }
        let r = if m.dir > 0 {
            self.move_plane(sec, m.speed, m.top, 0, true, 1)
        } else {
            self.move_plane(sec, m.speed, m.bottom, m.crush, true, -1)
        };
        if self.leveltime & 7 == 0 && m.typ != 5 {
            self.sound_sector(sec, SFX_STNMOV);
        }
        if r == Res::Arrived {
            if m.typ == 5 {
                self.sound_sector(sec, SFX_PSTOP);
            }
            let c = &mut self.movers[i];
            if m.dir > 0 {
                match m.typ {
                    1 => self.end_ceiling(i),
                    3..=5 => c.dir = -1,
                    _ => {}
                }
            } else {
                match m.typ {
                    0 | 2 => self.end_ceiling(i),
                    3 | 5 => {
                        c.speed = FRACUNIT;
                        c.dir = 1;
                    }
                    4 => c.dir = 1,
                    _ => {}
                }
            }
        } else if r == Res::Blocked && m.dir < 0 && matches!(m.typ, 2 | 3 | 5) {
            self.movers[i].speed = FRACUNIT / 8;
        }
    }
    fn end_ceiling(&mut self, i: usize) {
        if let Some(c) = self.activeceilings.iter_mut().find(|c| **c == Some(i)) {
            *c = None;
            self.end_mover(i);
        }
    }

    // ---- starting movers ----
    pub fn do_door(&mut self, tag: i16, typ: i32) -> bool {
        let mut started = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            started = true;
            let cur = self.sectors[s].ceil;
            let top = if typ == 1 { cur } else { self.lowest_ceiling(s).wrapping_sub(4 * FRACUNIT) };
            let i = self.new_mover(Kind::Door, typ, s);
            let d = &mut self.movers[i];
            d.top = top;
            d.wait = 150;
            d.speed = if typ >= 5 { 8 * FRACUNIT } else { 2 * FRACUNIT };
            d.dir = if matches!(typ, 1 | 2 | 7) { -1 } else { 1 };
            match typ {
                1 | 2 => self.sound_sector(s, SFX_DORCLS),
                7 => self.sound_sector(s, SFX_BDCLS),
                0 | 3 if top != cur => self.sound_sector(s, SFX_DOROPN),
                5 | 6 if top != cur => self.sound_sector(s, SFX_BDOPN),
                _ => {}
            }
        }
        started
    }

    fn has_key(&mut self, m: Id, color: usize, door: bool) -> bool {
        let p = match self.m(m).player {
            Some(p) => p,
            None => return false,
        };
        let c = &self.players[p].cards;
        if c[color] || c[color + 3] {
            return true;
        }
        let t = match (color, door) {
            (0, false) => "need blue key for switch",
            (0, true) => "need blue key for door",
            (1, false) => "need yellow key for switch",
            (1, true) => "need yellow key for door",
            (_, false) => "need red key for switch",
            (_, true) => "need red key for door",
        };
        self.msg(p, t);
        self.sound_none(SFX_OOF);
        false
    }

    fn direct_door(&mut self, li: usize, m: Id) {
        let sp = self.lines[li].special;
        let color = match sp {
            26 | 32 => Some(0),
            27 | 34 => Some(1),
            28 | 33 => Some(2),
            _ => None,
        };
        if let Some(c) = color {
            if !self.has_key(m, c, true) {
                return;
            }
        }
        let s = match self.lines[li].back {
            Some(s) => s,
            None => crate::fatal("EV_VerticalDoor: DR special type on 1-sided linedef"),
        };
        if let Some(i) = self.sectors[s].mover {
            if matches!(sp, 1 | 26 | 27 | 28 | 117) {
                let player = self.m(m).player.is_some();
                let d = &mut self.movers[i];
                let v = match d.kind {
                    Kind::Lift => &mut d.wait,
                    Kind::Ceiling => &mut d.speed,
                    Kind::Floor => &mut d.newspecial,
                    _ => &mut d.dir,
                };
                if *v == -1 {
                    *v = 1;
                } else if player {
                    *v = -1;
                }
                return;
            }
        }
        self.sound_sector(s, if sp == 117 || sp == 118 { SFX_BDOPN } else { SFX_DOROPN });
        let top = self.lowest_ceiling(s).wrapping_sub(4 * FRACUNIT);
        let typ = match sp {
            31..=34 => 3,
            117 => 5,
            118 => 6,
            _ => 0,
        };
        if matches!(sp, 31..=34 | 118) {
            self.lines[li].special = 0;
        }
        let i = self.new_mover(Kind::Door, typ, s);
        let d = &mut self.movers[i];
        d.dir = 1;
        d.speed = if typ >= 5 { 8 * FRACUNIT } else { 2 * FRACUNIT };
        d.wait = 150;
        d.top = top;
    }

    /// `front` is the sector in front of the line, needed by type 8.
    pub fn do_floor(&mut self, tag: i16, typ: i32, front: usize) -> bool {
        let mut started = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            started = true;
            let own = self.sectors[s].floor;
            let i = self.new_mover(Kind::Floor, typ, s);
            let (mut dir, mut speed, mut crush) = (1, FRACUNIT, 0);
            let (mut newspecial, mut newflat) = (0, 0);
            let goal = match typ {
                0 => {
                    dir = -1;
                    self.highest_floor(s)
                }
                1 => {
                    dir = -1;
                    self.lowest_floor(s)
                }
                2 => {
                    dir = -1;
                    speed = 4 * FRACUNIT;
                    let h = self.highest_floor(s);
                    if h != own { h.wrapping_add(8 * FRACUNIT) } else { h }
                }
                3 | 9 => {
                    let h = self.lowest_ceiling(s).min(self.sectors[s].ceil);
                    if typ == 9 {
                        crush = 1;
                        h.wrapping_sub(8 * FRACUNIT)
                    } else {
                        h
                    }
                }
                4 => self.next_floor(s),
                10 => {
                    speed = 4 * FRACUNIT;
                    self.next_floor(s)
                }
                5 => {
                    let mut h = i32::MAX;
                    for &li in &self.sectors[s].lines {
                        let l = &self.lines[li];
                        if l.flags & 4 == 0 {
                            continue;
                        }
                        for sd in l.side {
                            if sd >= 0 {
                                h = h.min(self.tex.heights[self.sides[sd as usize].bottom as usize]);
                            }
                        }
                    }
                    own.wrapping_add(h)
                }
                6 => {
                    dir = -1;
                    let goal = self.lowest_floor(s);
                    newflat = self.sectors[s].floorpic;
                    let start = self.sectors[s].lstart;
                    let mut n = self.sectors[s].lines.len();
                    let mut k = 0;
                    while k < n {
                        let li = match self.longlines.get(start + k) {
                            Some(&l) => l,
                            None => break,
                        };
                        k += 1;
                        let l = &self.lines[li];
                        if l.flags & 4 == 0 {
                            continue;
                        }
                        let o = match if l.front == s { l.back } else { Some(l.front) } {
                            Some(o) => o,
                            None => continue,
                        };
                        let o = &self.sectors[o];
                        if o.floor == goal {
                            newflat = o.floorpic;
                            newspecial = o.special as i32;
                            break;
                        }
                        n = o.lines.len();
                    }
                    goal
                }
                7 => own.wrapping_add(24 * FRACUNIT),
                8 => {
                    self.sectors[s].floorpic = self.sectors[front].floorpic;
                    self.sectors[s].special = self.sectors[front].special;
                    own.wrapping_add(24 * FRACUNIT)
                }
                _ => own.wrapping_add(512 * FRACUNIT),
            };
            let f = &mut self.movers[i];
            f.dir = dir;
            f.speed = speed;
            f.crush = crush;
            f.bottom = goal;
            f.newspecial = newspecial;
            f.newflat = newflat;
        }
        started
    }

    fn do_stairs(&mut self, tag: i16, speed: i32, step: i32) -> bool {
        let mut started = false;
        let mut at = -1i64;
        while let Some(s) = self.next_tagged(tag, at) {
            at = s as i64;
            if self.busy(s) {
                continue;
            }
            started = true;
            let mut height = self.sectors[s].floor.wrapping_add(step);
            let flat = self.sectors[s].floorpic;
            let mut cur = s;
            loop {
                let i = self.new_mover(Kind::Floor, 0, cur);
                let f = &mut self.movers[i];
                f.dir = 1;
                f.speed = speed;
                f.crush = 10;
                f.bottom = height;
                at = cur as i64;
                let mut next = None;
                for &li in &self.sectors[cur].lines {
                    let l = &self.lines[li];
                    if l.flags & 4 == 0 || l.front != cur {
                        continue;
                    }
                    let b = match l.back {
                        Some(b) => b,
                        None => continue,
                    };
                    if self.sectors[b].floorpic != flat {
                        continue;
                    }
                    height = height.wrapping_add(step);
                    if self.busy(b) {
                        continue;
                    }
                    next = Some(b);
                    break;
                }
                match next {
                    Some(b) => cur = b,
                    None => break,
                }
            }
        }
        started
    }

    fn do_donut(&mut self, tag: i16) -> bool {
        let mut started = false;
        for hole in self.tagged(tag) {
            if self.busy(hole) {
                continue;
            }
            started = true;
            let ring = match self.sectors[hole].lines.first().and_then(|&l| self.neighbor(l, hole)) {
                Some(r) => r,
                None => break,
            };
            let model = self.sectors[ring].lines.iter().map(|&l| self.lines[l].back).find(|&b| b != Some(hole));
            let (goal, flat) = match model {
                None => continue,
                Some(Some(m)) => (self.sectors[m].floor, self.sectors[m].floorpic),
                Some(None) => (0, 22),
            };
            let i = self.new_mover(Kind::Floor, 11, ring);
            let f = &mut self.movers[i];
            f.dir = 1;
            f.speed = HALF;
            f.bottom = goal;
            f.newflat = flat;
            let i = self.new_mover(Kind::Floor, 0, hole);
            let f = &mut self.movers[i];
            f.dir = -1;
            f.speed = HALF;
            f.bottom = goal;
        }
        started
    }

    fn do_ceiling(&mut self, tag: i16, typ: i32) -> bool {
        if typ >= 3 {
            for i in self.activeceilings.into_iter().flatten() {
                let c = &mut self.movers[i];
                if c.tag == tag as i32 && c.dir == 0 {
                    c.dir = c.olddir;
                }
            }
        }
        let mut started = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            started = true;
            let (floor, ceil) = (self.sectors[s].floor, self.sectors[s].ceil);
            let high = if typ == 1 { self.highest_ceiling(s) } else { 0 };
            let i = self.new_mover(Kind::Ceiling, typ, s);
            let c = &mut self.movers[i];
            c.tag = tag as i32;
            c.dir = -1;
            c.speed = FRACUNIT;
            match typ {
                0 => c.bottom = floor,
                1 => {
                    c.dir = 1;
                    c.top = high;
                }
                2 => c.bottom = floor.wrapping_add(8 * FRACUNIT),
                _ => {
                    c.bottom = floor.wrapping_add(8 * FRACUNIT);
                    c.top = ceil;
                    c.crush = 1;
                    if typ == 4 {
                        c.speed = 2 * FRACUNIT;
                    }
                }
            }
            if let Some(a) = self.activeceilings.iter_mut().find(|a| a.is_none()) {
                *a = Some(i);
            }
        }
        started
    }
    fn pause_ceilings(&mut self, tag: i16) {
        for i in self.activeceilings.into_iter().flatten() {
            let c = &mut self.movers[i];
            if c.tag == tag as i32 && c.dir != 0 {
                c.olddir = c.dir;
                c.dir = 0;
            }
        }
    }

    fn do_lift(&mut self, li: usize, typ: i32, amount: i32) -> bool {
        let (tag, front) = (self.lines[li].tag, self.lines[li].front);
        if typ == 0 {
            for i in self.activeplats.into_iter().flatten() {
                let l = &mut self.movers[i];
                if l.tag == tag as i32 && l.dir == PAUSED {
                    l.dir = l.olddir;
                }
            }
        }
        let mut started = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            started = true;
            let own = self.sectors[s].floor;
            let i = self.new_mover(Kind::Lift, typ, s);
            let (speed, low, high, wait, phase, snd) = match typ {
                0 => {
                    let (lo, hi) = (self.lowest_floor(s), self.highest_floor(s).max(own));
                    (FRACUNIT, lo, hi, 105, self.rnd() & 1, SFX_PSTART)
                }
                1 => (4 * FRACUNIT, self.lowest_floor(s), own, 105, DOWN, SFX_PSTART),
                4 => (8 * FRACUNIT, self.lowest_floor(s), own, 105, DOWN, SFX_PSTART),
                _ => {
                    self.sectors[s].floorpic = self.sectors[front].floorpic;
                    let hi = if typ == 2 { own.wrapping_add(amount * FRACUNIT) } else { self.next_floor(s) };
                    if typ == 3 {
                        self.sectors[s].special = 0;
                    }
                    (HALF, 0, hi, 0, UP, SFX_STNMOV)
                }
            };
            let l = &mut self.movers[i];
            l.tag = tag as i32;
            l.speed = speed;
            l.bottom = low;
            l.top = high;
            l.wait = wait;
            l.dir = phase;
            self.sound_sector(s, snd);
            match self.activeplats.iter_mut().find(|a| a.is_none()) {
                Some(a) => *a = Some(i),
                None => crate::fatal("P_AddActivePlat: no more plats!"),
            }
        }
        started
    }
    fn pause_lifts(&mut self, tag: i16) {
        for i in self.activeplats.into_iter().flatten() {
            let l = &mut self.movers[i];
            if l.tag == tag as i32 && l.dir != PAUSED {
                l.olddir = l.dir;
                l.dir = PAUSED;
            }
        }
    }

    // ---- lights ----
    fn fixed_light(&mut self, tag: i16, light: i16) {
        for s in self.tagged(tag) {
            self.sectors[s].light = light;
        }
    }
    fn brightest_light(&mut self, tag: i16) {
        let mut v = 0i16;
        for s in self.tagged(tag) {
            if v == 0 {
                v = self.neighbors(s).map(|n| n.light).fold(0, i16::max);
            }
            self.sectors[s].light = v;
        }
    }
    fn darkest_light(&mut self, tag: i16) {
        for s in self.tagged(tag) {
            self.sectors[s].light = self.darkest(s) as i16;
        }
    }
    fn strobe(&mut self, s: usize, darktime: i32, instep: bool) {
        let bright = self.sectors[s].light as i32;
        let mut dark = self.darkest(s);
        if dark == bright {
            dark = 0;
        }
        self.sectors[s].special = 0;
        let count = if instep { 1 } else { (self.rnd() & 7) + 1 };
        let i = self.new_mover(Kind::Strobe, 0, s);
        let l = &mut self.movers[i];
        l.bright = bright;
        l.dark = dark;
        l.darktime = darktime;
        l.brighttime = 5;
        l.count = count;
    }
    fn slow_strobe(&mut self, tag: i16) {
        for s in self.tagged(tag) {
            if !self.busy(s) {
                self.strobe(s, 35, false);
            }
        }
    }

    // ---- start of a level ----
    pub fn spawn_specials(&mut self) {
        self.leveltimer = if self.deathmatch != 0 && self.params.timer > 0 { self.params.timer * 2100 } else { 0 };
        for s in 0..self.nsec {
            let bright = self.sectors[s].light as i32;
            match self.sectors[s].special {
                1 => {
                    let dark = self.darkest(s);
                    self.sectors[s].special = 0;
                    let count = (self.rnd() & 64) + 1;
                    let i = self.new_mover(Kind::Broken, 0, s);
                    let l = &mut self.movers[i];
                    l.bright = bright;
                    l.dark = dark;
                    l.brighttime = 64;
                    l.darktime = 7;
                    l.count = count;
                }
                2 => self.strobe(s, 15, false),
                3 => self.strobe(s, 35, false),
                4 => {
                    self.strobe(s, 15, false);
                    self.sectors[s].special = 4;
                }
                8 => {
                    let dark = self.darkest(s);
                    let i = self.new_mover(Kind::Glow, 0, s);
                    let l = &mut self.movers[i];
                    l.bright = bright;
                    l.dark = dark;
                    l.dir = -1;
                    self.sectors[s].special = 0;
                }
                9 => self.totalsecret += 1,
                10 => {
                    let i = self.new_mover(Kind::Door, 0, s);
                    self.movers[i].speed = 2 * FRACUNIT;
                    self.movers[i].count = 1050;
                    self.sectors[s].special = 0;
                }
                12 => self.strobe(s, 35, true),
                13 => self.strobe(s, 15, true),
                14 => {
                    let top = self.lowest_ceiling(s).wrapping_sub(4 * FRACUNIT);
                    let i = self.new_mover(Kind::Door, 4, s);
                    let d = &mut self.movers[i];
                    d.speed = 2 * FRACUNIT;
                    d.dir = 2;
                    d.count = 10500;
                    d.wait = 150;
                    d.top = top;
                    self.sectors[s].special = 0;
                }
                17 => {
                    let dark = self.darkest(s) + 16;
                    let i = self.new_mover(Kind::Flicker, 0, s);
                    let l = &mut self.movers[i];
                    l.bright = bright;
                    l.dark = dark;
                    l.count = 4;
                    self.sectors[s].special = 0;
                }
                _ => {}
            }
        }
        self.scrollers = (0..self.lines.len()).filter(|&i| self.lines[i].special == 48).collect();
        if self.scrollers.len() > 64 {
            crate::fatal("Too many scrolling wall linedefs! (Vanilla limit is 64)");
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttons = Default::default();
    }

    // ---- end of a tic ----
    pub fn update_specials(&mut self) {
        if self.leveltimer > 0 {
            self.leveltimer -= 1;
            if self.leveltimer == 0 {
                self.exit_level();
            }
        }
        self.tex.animate(self.leveltime);
        for k in 0..self.scrollers.len() {
            let l = &self.lines[self.scrollers[k]];
            if l.special == 48 {
                let s = &mut self.sides[l.side[0] as usize];
                s.xoff = s.xoff.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.buttons[i].timer == 0 {
                continue;
            }
            self.buttons[i].timer -= 1;
            if self.buttons[i].timer == 0 {
                let b = self.buttons[i].clone();
                let s = &mut self.sides[self.lines[b.line].side[0] as usize];
                match b.place {
                    0 => s.top = b.tex,
                    1 => s.mid = b.tex,
                    _ => s.bottom = b.tex,
                }
                self.sound_button(i, SFX_SWTCHN);
                self.buttons[i] = Button::default();
            }
        }
    }

    fn change_switch(&mut self, li: usize, again: bool) {
        if !again {
            self.lines[li].special = 0;
        }
        let sd = self.lines[li].side[0] as usize;
        for k in 0..self.tex.switches.len() {
            let t = self.tex.switches[k];
            let s = &mut self.sides[sd];
            let (part, place) = if s.top == t {
                (&mut s.top, 0)
            } else if s.mid == t {
                (&mut s.mid, 1)
            } else if s.bottom == t {
                (&mut s.bottom, 2)
            } else {
                continue;
            };
            *part = self.tex.switches[k ^ 1];
            match self.buttons[0].sector {
                Some(s) => self.sound_sector(s, SFX_SWTCHN),
                None => self.sound_none(SFX_SWTCHN),
            }
            if again && !self.buttons.iter().any(|b| b.timer != 0 && b.line == li) {
                let front = self.lines[li].front;
                match self.buttons.iter_mut().find(|b| b.timer == 0) {
                    Some(b) => *b = Button { line: li, place, tex: t, timer: 35, sector: Some(front) },
                    None => crate::fatal("P_StartButton: no button slots left!"),
                }
            }
            return;
        }
    }

    // ---- triggers ----
    pub fn cross_special_line(&mut self, li: usize, side: usize, m: Id) {
        let (sp, tag, front) = { let l = &self.lines[li]; (l.special, l.tag, l.front) };
        let player = self.m(m).player.is_some();
        if !player {
            if matches!(self.m(m).typ, MT_ROCKET | MT_PLASMA_SHOT | MT_BFG_SHOT | MT_IMP_SHOT | MT_CACODEMON_SHOT | MT_BARON_SHOT) {
                return;
            }
            if !matches!(sp, 4 | 10 | 88 | 39 | 97 | 125 | 126) {
                return;
            }
        }
        let mut once = true;
        match sp {
            2 => { self.do_door(tag, 3); }
            3 => { self.do_door(tag, 2); }
            4 => { self.do_door(tag, 0); }
            5 => { self.do_floor(tag, 3, front); }
            6 => { self.do_ceiling(tag, 4); }
            8 => { self.do_stairs(tag, FRACUNIT / 4, 8 * FRACUNIT); }
            10 => { self.do_lift(li, 1, 0); }
            12 => self.brightest_light(tag),
            13 => self.fixed_light(tag, 255),
            16 => { self.do_door(tag, 1); }
            17 => self.slow_strobe(tag),
            19 => { self.do_floor(tag, 0, front); }
            22 => { self.do_lift(li, 3, 0); }
            25 => { self.do_ceiling(tag, 3); }
            30 => { self.do_floor(tag, 5, front); }
            35 => self.fixed_light(tag, 35),
            36 => { self.do_floor(tag, 2, front); }
            37 => { self.do_floor(tag, 6, front); }
            38 => { self.do_floor(tag, 1, front); }
            39 => self.teleport(tag, side, m),
            40 => {
                self.do_ceiling(tag, 1);
                self.do_floor(tag, 1, front);
            }
            44 => { self.do_ceiling(tag, 2); }
            53 => { self.do_lift(li, 0, 0); }
            54 => self.pause_lifts(tag),
            56 => { self.do_floor(tag, 9, front); }
            57 => self.pause_ceilings(tag),
            58 => { self.do_floor(tag, 7, front); }
            59 => { self.do_floor(tag, 8, front); }
            100 => { self.do_stairs(tag, 4 * FRACUNIT, 16 * FRACUNIT); }
            104 => self.darkest_light(tag),
            108 => { self.do_door(tag, 5); }
            109 => { self.do_door(tag, 6); }
            110 => { self.do_door(tag, 7); }
            119 => { self.do_floor(tag, 4, front); }
            121 => { self.do_lift(li, 4, 0); }
            125 => {
                if player {
                    return;
                }
                self.teleport(tag, side, m)
            }
            130 => { self.do_floor(tag, 10, front); }
            141 => { self.do_ceiling(tag, 5); }
            _ => {
                once = false;
                match sp {
                    52 => self.exit_level(),
                    72 => { self.do_ceiling(tag, 2); }
                    73 => { self.do_ceiling(tag, 3); }
                    74 => self.pause_ceilings(tag),
                    75 => { self.do_door(tag, 2); }
                    76 => { self.do_door(tag, 1); }
                    77 => { self.do_ceiling(tag, 4); }
                    79 => self.fixed_light(tag, 35),
                    80 => self.brightest_light(tag),
                    81 => self.fixed_light(tag, 255),
                    82 => { self.do_floor(tag, 1, front); }
                    83 => { self.do_floor(tag, 0, front); }
                    84 => { self.do_floor(tag, 6, front); }
                    86 => { self.do_door(tag, 3); }
                    87 => { self.do_lift(li, 0, 0); }
                    88 => { self.do_lift(li, 1, 0); }
                    89 => self.pause_lifts(tag),
                    90 => { self.do_door(tag, 0); }
                    91 => { self.do_floor(tag, 3, front); }
                    92 => { self.do_floor(tag, 7, front); }
                    93 => { self.do_floor(tag, 8, front); }
                    94 => { self.do_floor(tag, 9, front); }
                    95 => { self.do_lift(li, 3, 0); }
                    96 => { self.do_floor(tag, 5, front); }
                    97 => self.teleport(tag, side, m),
                    98 => { self.do_floor(tag, 2, front); }
                    105 => { self.do_door(tag, 5); }
                    106 => { self.do_door(tag, 6); }
                    107 => { self.do_door(tag, 7); }
                    120 => { self.do_lift(li, 4, 0); }
                    124 => self.secret_exit_level(),
                    126 if !player => self.teleport(tag, side, m),
                    128 => { self.do_floor(tag, 4, front); }
                    129 => { self.do_floor(tag, 10, front); }
                    _ => {}
                }
            }
        }
        if once {
            self.lines[li].special = 0;
        }
    }

    pub fn use_special_line(&mut self, m: Id, li: usize, side: usize) -> bool {
        let (sp, tag, front, flags) = { let l = &self.lines[li]; (l.special, l.tag, l.front, l.flags) };
        if side == 1 {
            return sp == 124;
        }
        if self.m(m).player.is_none() && (flags & 32 != 0 || !matches!(sp, 1 | 32 | 33 | 34)) {
            return false;
        }
        // (does the special stay, did it start)
        let (again, started) = match sp {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
                self.direct_door(li, m);
                return true;
            }
            7 => (false, self.do_stairs(tag, FRACUNIT / 4, 8 * FRACUNIT)),
            9 => (false, self.do_donut(tag)),
            11 => {
                self.change_switch(li, false);
                self.exit_level();
                return true;
            }
            51 => {
                self.change_switch(li, false);
                self.secret_exit_level();
                return true;
            }
            14 => (false, self.do_lift(li, 2, 32)),
            15 => (false, self.do_lift(li, 2, 24)),
            18 => (false, self.do_floor(tag, 4, front)),
            20 => (false, self.do_lift(li, 3, 0)),
            21 => (false, self.do_lift(li, 1, 0)),
            23 => (false, self.do_floor(tag, 1, front)),
            29 => (false, self.do_door(tag, 0)),
            41 => (false, self.do_ceiling(tag, 0)),
            71 => (false, self.do_floor(tag, 2, front)),
            49 => (false, self.do_ceiling(tag, 3)),
            50 => (false, self.do_door(tag, 2)),
            55 => (false, self.do_floor(tag, 9, front)),
            101 => (false, self.do_floor(tag, 3, front)),
            102 => (false, self.do_floor(tag, 0, front)),
            103 => (false, self.do_door(tag, 3)),
            111 => (false, self.do_door(tag, 5)),
            112 => (false, self.do_door(tag, 6)),
            113 => (false, self.do_door(tag, 7)),
            122 => (false, self.do_lift(li, 4, 0)),
            127 => (false, self.do_stairs(tag, 4 * FRACUNIT, 16 * FRACUNIT)),
            131 => (false, self.do_floor(tag, 10, front)),
            133 => (false, self.has_key(m, 0, false) && self.do_door(tag, 6)),
            135 => (false, self.has_key(m, 2, false) && self.do_door(tag, 6)),
            137 => (false, self.has_key(m, 1, false) && self.do_door(tag, 6)),
            140 => (false, self.do_floor(tag, 12, front)),
            42 => (true, self.do_door(tag, 2)),
            43 => (true, self.do_ceiling(tag, 0)),
            45 => (true, self.do_floor(tag, 0, front)),
            60 => (true, self.do_floor(tag, 1, front)),
            61 => (true, self.do_door(tag, 3)),
            62 => (true, self.do_lift(li, 1, 0)),
            63 => (true, self.do_door(tag, 0)),
            64 => (true, self.do_floor(tag, 3, front)),
            66 => (true, self.do_lift(li, 2, 24)),
            67 => (true, self.do_lift(li, 2, 32)),
            65 => (true, self.do_floor(tag, 9, front)),
            68 => (true, self.do_lift(li, 3, 0)),
            69 => (true, self.do_floor(tag, 4, front)),
            70 => (true, self.do_floor(tag, 2, front)),
            114 => (true, self.do_door(tag, 5)),
            115 => (true, self.do_door(tag, 6)),
            116 => (true, self.do_door(tag, 7)),
            123 => (true, self.do_lift(li, 4, 0)),
            132 => (true, self.do_floor(tag, 10, front)),
            99 => (true, self.has_key(m, 0, false) && self.do_door(tag, 6)),
            134 => (true, self.has_key(m, 2, false) && self.do_door(tag, 6)),
            136 => (true, self.has_key(m, 1, false) && self.do_door(tag, 6)),
            138 => {
                self.fixed_light(tag, 255);
                (true, true)
            }
            139 => {
                self.fixed_light(tag, 35);
                (true, true)
            }
            _ => return true,
        };
        if started {
            self.change_switch(li, again);
        }
        true
    }

    pub fn shoot_special_line(&mut self, m: Id, li: usize) {
        let (sp, tag, front) = { let l = &self.lines[li]; (l.special, l.tag, l.front) };
        if self.m(m).player.is_none() && sp != 46 {
            return;
        }
        match sp {
            24 => {
                self.do_floor(tag, 3, front);
                self.change_switch(li, false);
            }
            46 => {
                self.do_door(tag, 3);
                self.change_switch(li, true);
            }
            47 => {
                self.do_lift(li, 3, 0);
                self.change_switch(li, false);
            }
            _ => {}
        }
    }

    pub fn player_in_special_sector(&mut self, p: usize) {
        let m = self.players[p].mo.unwrap();
        let sec = self.m(m).sector;
        if self.m(m).z != self.sectors[sec].floor {
            return;
        }
        let beat = self.leveltime & 31 == 0;
        let suit = self.players[p].powers[PW_IRONFEET] != 0;
        match self.sectors[sec].special {
            5 | 7 => {
                if !suit && beat {
                    let d = if self.sectors[sec].special == 5 { 10 } else { 5 };
                    self.damage_mobj(m, None, None, d);
                }
            }
            4 | 16 => {
                if (!suit || self.rnd() < 5) && beat {
                    self.damage_mobj(m, None, None, 20);
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.sectors[sec].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if beat {
                    self.damage_mobj(m, None, None, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            n => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", n)),
        }
    }

    fn teleport(&mut self, tag: i16, side: usize, m: Id) {
        if self.m(m).flags & MF_MISSILE != 0 || side == 1 {
            return;
        }
        for s in self.tagged(tag) {
            let d = self.order.iter().find_map(|t| match *t {
                Thinker::Mobj(o) => {
                    let mo = &self.mobjs[o as usize];
                    (!mo.removed && mo.typ == MT_TELEPORT_DESTINATION && mo.sector == s).then_some(o)
                }
                _ => None,
            });
            let d = match d {
                Some(d) => d,
                None => continue,
            };
            let (dx, dy, da) = { let d = self.m(d); (d.x, d.y, d.angle) };
            let (ox, oy, oz) = { let o = self.m(m); (o.x, o.y, o.z) };
            if !self.teleport_move(m, dx, dy) {
                return;
            }
            let keepz = self.version == VFINAL;
            let mo = self.mm(m);
            if !keepz {
                mo.z = mo.floorz;
            }
            let (z, player) = (mo.z, mo.player);
            if let Some(p) = player {
                let pl = &mut self.players[p];
                pl.viewz = z.wrapping_add(pl.viewheight);
            }
            let f = self.spawn_mobj(ox, oy, oz, MT_TELEPORT_FOG);
            self.sound_mobj(f, SFX_TELEPT);
            let f = self.spawn_mobj(
                dx.wrapping_add(20 * cos_a(da)),
                dy.wrapping_add(20 * sin_a(da)),
                z,
                MT_TELEPORT_FOG,
            );
            self.sound_mobj(f, SFX_TELEPT);
            let mo = self.mm(m);
            if player.is_some() {
                mo.reactiontime = 18;
            }
            mo.angle = da;
            mo.momx = 0;
            mo.momy = 0;
            mo.momz = 0;
            return;
        }
    }
}
