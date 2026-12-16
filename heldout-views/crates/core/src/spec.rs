//! Chapter 08: doors, floors, stairs, ceilings, lifts, lights, switches, teleports.
use crate::math::*;
use crate::sound::Src;
use crate::tables::*;
use crate::*;

#[derive(Clone, Copy, PartialEq)]
pub enum Moved { Moved, Blocked, Arrived }
const BUTTONTIME: i32 = 35;

impl Game {
    fn add_mover(&mut self, m: Mover) -> u32 {
        let id = self.movers.len() as u32;
        self.movers.push(MoverSlot { m, removed: false });
        self.turns.push(Turn::Mover(id));
        id
    }
    fn end_mover(&mut self, id: u32, sector: u32) {
        self.sectors[sector as usize].mover = None;
        self.movers[id as usize].removed = true;
    }
    fn sector_src(&self, s: u32) -> Src { Src::Sector(s) }
    /// Tagged sectors after `from` (−1 at first).
    fn next_tagged(&self, tag: i16, from: i32) -> Option<usize> {
        ((from + 1) as usize..self.sectors.len()).find(|&i| self.sectors[i].tag == tag)
    }
    fn sec_lines(&self, s: usize) -> &[u32] {
        let x = &self.sectors[s];
        &self.seclines[x.first_line as usize..(x.first_line + x.num_lines) as usize]
    }
    pub fn neighbor(&self, li: u32, s: usize) -> Option<usize> {
        let l = &self.lines[li as usize];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        let o = if l.front as usize == s { l.back } else { l.front };
        if o < 0 { None } else { Some(o as usize) }
    }
    fn neighbors(&self, s: usize) -> impl Iterator<Item = &Sector> + '_ {
        self.sec_lines(s).iter().filter_map(move |&l| self.neighbor(l, s)).map(|n| &self.sectors[n])
    }
    // ---- §0.2 ----
    fn lowest_floor(&self, s: usize) -> i32 { self.neighbors(s).map(|n| n.floor).fold(self.sectors[s].floor, i32::min) }
    fn highest_floor(&self, s: usize) -> i32 { self.neighbors(s).map(|n| n.floor).fold(-500 * U, i32::max) }
    fn lowest_ceiling(&self, s: usize) -> i32 { self.neighbors(s).map(|n| n.ceil).fold(i32::MAX, i32::min) }
    fn highest_ceiling(&self, s: usize) -> i32 { self.neighbors(s).map(|n| n.ceil).fold(0, i32::max) }
    fn darkest(&self, s: usize) -> i32 { self.neighbors(s).map(|n| n.light as i32).fold(self.sectors[s].light as i32, i32::min) }
    fn next_floor(&self, s: usize) -> i32 {
        let own = self.sectors[s].floor;
        let mut limit = own;
        let mut v: Vec<i32> = Vec::new();
        for n in self.neighbors(s) {
            if n.floor > limit {
                if v.len() == 22 {
                    fatal("a sector has too many higher neighbors");
                }
                v.push(n.floor);
                if v.len() == 22 {
                    limit = n.floor;
                }
            }
        }
        let none = if self.version < Version::V15 { 0 } else { own };
        v.into_iter().min().unwrap_or(none)
    }

    // ---- §5.1 ----
    fn move_plane(&mut self, s: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, dir: i32) -> Moved {
        let old = if ceiling { self.sectors[s].ceil } else { self.sectors[s].floor };
        let set = |g: &mut Game, v: i32| if ceiling { g.sectors[s].ceil = v } else { g.sectors[s].floor = v };
        let new = if dir < 0 { old.wrapping_sub(speed) } else { old.wrapping_add(speed) };
        if if dir < 0 { new < dest } else { new > dest } {
            set(self, dest);
            if self.squeeze(s, crush != 0) {
                set(self, old);
                self.squeeze(s, crush != 0);
            }
            return Moved::Arrived;
        }
        set(self, new);
        if !self.squeeze(s, crush != 0) || (ceiling && dir > 0) {
            return Moved::Moved;
        }
        if !(crush == 1 && ceiling == (dir < 0)) {
            set(self, old);
            self.squeeze(s, crush != 0);
        }
        Moved::Blocked
    }

    pub fn mover_turn(&mut self, id: u32) {
        match self.movers[id as usize].m {
            Mover::Door(d) => self.door_turn(id, d),
            Mover::Floor(f) => self.floor_turn(id, f),
            Mover::Ceiling(c) => self.ceiling_turn(id, c),
            Mover::Lift(l) => self.lift_turn(id, l),
            Mover::Broken { sector, count, max, min, maxt, mint } => {
                if count - 1 != 0 {
                    if let Mover::Broken { count, .. } = &mut self.movers[id as usize].m { *count -= 1 }
                    return;
                }
                let s = sector as usize;
                let n;
                if self.sectors[s].light as i32 == max {
                    self.sectors[s].light = min as i16;
                    n = (self.draw() & mint) + 1;
                } else {
                    self.sectors[s].light = max as i16;
                    n = (self.draw() & maxt) + 1;
                }
                if let Mover::Broken { count, .. } = &mut self.movers[id as usize].m { *count = n }
            }
            Mover::Strobe { sector, min, max, dark, bright, .. } => {
                let Mover::Strobe { count, .. } = &mut self.movers[id as usize].m else { return };
                *count -= 1;
                if *count != 0 {
                    return;
                }
                let l = &mut self.sectors[sector as usize].light;
                if *l as i32 == min {
                    *l = max as i16;
                    *count = bright;
                } else {
                    *l = min as i16;
                    *count = dark;
                }
            }
            Mover::Glow { sector, min, max, dir } => {
                let Mover::Glow { dir: d, .. } = &mut self.movers[id as usize].m else { return };
                let l = &mut self.sectors[sector as usize].light;
                if dir < 0 {
                    *l = l.wrapping_sub(8);
                    if *l as i32 <= min {
                        *l = l.wrapping_add(8);
                        *d = 1;
                    }
                } else {
                    *l = l.wrapping_add(8);
                    if *l as i32 >= max {
                        *l = l.wrapping_sub(8);
                        *d = -1;
                    }
                }
            }
            Mover::Fire { sector, count, max, min } => {
                let n = if count - 1 != 0 {
                    count - 1
                } else {
                    let a = (self.draw() & 3) * 16;
                    let l = &mut self.sectors[sector as usize].light;
                    *l = if (*l as i32) - a < min { min } else { max - a } as i16;
                    4
                };
                if let Mover::Fire { count, .. } = &mut self.movers[id as usize].m { *count = n }
            }
        }
    }

    // ---- §5 doors ----
    fn door_mut(&mut self, id: u32) -> &mut Door {
        match &mut self.movers[id as usize].m { Mover::Door(d) => d, _ => unreachable!() }
    }
    fn door_turn(&mut self, id: u32, d: Door) {
        let s = d.sector as usize;
        let src = self.sector_src(d.sector);
        match d.dir {
            0 => {
                self.door_mut(id).count -= 1;
                if d.count - 1 == 0 {
                    match d.typ {
                        0 | 5 => {
                            self.door_mut(id).dir = -1;
                            self.sound(src, if d.typ == 5 { SFX_BDCLS } else { SFX_DORCLS });
                        }
                        1 => {
                            self.door_mut(id).dir = 1;
                            self.sound(src, SFX_DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                self.door_mut(id).count -= 1;
                if d.count - 1 == 0 && d.typ == 4 {
                    let q = self.door_mut(id);
                    q.dir = 1;
                    q.typ = 0;
                    self.sound(src, SFX_DOROPN);
                }
            }
            -1 => {
                let dest = self.sectors[s].floor;
                match self.move_plane(s, d.speed, dest, 0, true, -1) {
                    Moved::Arrived => match d.typ {
                        5 | 7 => {
                            self.end_mover(id, d.sector);
                            self.sound(src, SFX_BDCLS);
                        }
                        0 | 2 => self.end_mover(id, d.sector),
                        1 => {
                            let q = self.door_mut(id);
                            q.dir = 0;
                            q.count = 35 * 30;
                        }
                        _ => {}
                    },
                    Moved::Blocked => {
                        if d.typ != 2 && d.typ != 7 {
                            self.door_mut(id).dir = 1;
                            self.sound(src, SFX_DOROPN);
                        }
                    }
                    _ => {}
                }
            }
            1 => {
                if self.move_plane(s, d.speed, d.top, 0, true, 1) == Moved::Arrived {
                    match d.typ {
                        0 | 5 => {
                            let q = self.door_mut(id);
                            q.dir = 0;
                            q.count = q.wait;
                        }
                        1 | 3 | 6 => self.end_mover(id, d.sector),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    pub fn do_door(&mut self, tag: i16, typ: i32) -> bool {
        let mut started = false;
        let mut s = -1;
        while let Some(i) = self.next_tagged(tag, s) {
            s = i as i32;
            if self.sectors[i].mover.is_some() {
                continue;
            }
            started = true;
            let src = self.sector_src(i as u32);
            let low = self.lowest_ceiling(i).wrapping_sub(4 * U);
            let own = self.sectors[i].ceil;
            let mut d = Door { typ, sector: i as u32, top: low, speed: 2 * U, dir: 1, wait: 150, count: 0 };
            match typ {
                1 | 2 => {
                    if typ == 1 {
                        d.top = own;
                    }
                    d.dir = -1;
                    self.sound(src, SFX_DORCLS);
                }
                7 => {
                    d.dir = -1;
                    d.speed = 8 * U;
                    self.sound(src, SFX_BDCLS);
                }
                5 | 6 => {
                    d.speed = 8 * U;
                    if d.top != own {
                        self.sound(src, SFX_BDOPN);
                    }
                }
                _ => {
                    if d.top != own {
                        self.sound(src, SFX_DOROPN);
                    }
                }
            }
            let id = self.add_mover(Mover::Door(d));
            self.sectors[i].mover = Some(id);
        }
        started
    }
    /// Color 0 blue, 1 yellow, 2 red.
    fn needs_key(&mut self, p: i32, color: usize, door: bool) -> bool {
        if p < 0 {
            return false;
        }
        let k = &self.players[p as usize].keys;
        if k[color] || k[color + 3] {
            return true;
        }
        let c = ["blue", "yellow", "red"][color];
        self.say(p as usize, &format!("need {c} key for {}", if door { "door" } else { "switch" }));
        self.sound(Src::None, SFX_OOF);
        false
    }
    fn direct_door(&mut self, li: usize, m: Id) {
        let l = self.lines[li];
        let pl = self.obj[m].player;
        let color = match l.special { 26 | 32 => Some(0), 27 | 34 => Some(1), 28 | 33 => Some(2), _ => None };
        if let Some(c) = color {
            if !self.needs_key(pl, c, true) {
                return;
            }
        }
        if l.back < 0 {
            fatal("a door line without a back side was used");
        }
        let s = l.back as usize;
        if let (Some(id), 1 | 26 | 27 | 28 | 117) = (self.sectors[s].mover, l.special) {
            let (v, down) = match &mut self.movers[id as usize].m {
                Mover::Door(d) => (&mut d.dir, -1),
                Mover::Lift(p) => (&mut p.wait, -1),
                Mover::Ceiling(c) => (&mut c.speed, -1),
                Mover::Floor(f) => (&mut f.special, -1),
                _ => return,
            };
            if *v == down {
                *v = 1;
            } else if pl >= 0 {
                *v = -1;
            }
            return;
        }
        let fast = l.special == 117 || l.special == 118;
        let src = self.sector_src(s as u32);
        self.sound(src, if fast { SFX_BDOPN } else { SFX_DOROPN });
        let typ = match l.special {
            31..=34 => 3,
            117 => 5,
            118 => 6,
            _ => 0,
        };
        if matches!(l.special, 31..=34 | 118) {
            self.lines[li].special = 0;
        }
        let top = self.lowest_ceiling(s).wrapping_sub(4 * U);
        let id = self.add_mover(Mover::Door(Door { typ, sector: s as u32, top, speed: if fast { 8 * U } else { 2 * U }, dir: 1, wait: 150, count: 0 }));
        self.sectors[s].mover = Some(id);
    }

    // ---- §6 floors ----
    fn floor_turn(&mut self, id: u32, f: Floor) {
        let s = f.sector as usize;
        let r = self.move_plane(s, f.speed, f.dest, f.crush, false, f.dir);
        let src = self.sector_src(f.sector);
        if self.leveltime & 7 == 0 {
            self.sound(src, SFX_STNMOV);
        }
        if r == Moved::Arrived {
            let Mover::Floor(f) = self.movers[id as usize].m else { return };
            self.end_mover(id, f.sector);
            if f.dir == 1 && f.typ == 11 || f.dir == -1 && f.typ == 6 {
                self.sectors[s].special = f.special as i16;
                self.sectors[s].floorpic = f.flat;
            }
            if self.version >= Version::V15 {
                self.sound(src, SFX_PSTOP);
            }
        }
    }
    fn attach_floor(&mut self, f: Floor) {
        let id = self.add_mover(Mover::Floor(f));
        self.sectors[f.sector as usize].mover = Some(id);
    }
    pub fn do_floor(&mut self, tag: i16, line: Option<usize>, typ: i32) -> bool {
        let mut started = false;
        let mut s = -1;
        while let Some(i) = self.next_tagged(tag, s) {
            s = i as i32;
            if self.sectors[i].mover.is_some() {
                continue;
            }
            started = true;
            let own = self.sectors[i].floor;
            let mut f = Floor { typ, crush: 0, sector: i as u32, dir: 1, special: 0, flat: 0, dest: own, speed: U };
            match typ {
                0 => {
                    f.dir = -1;
                    f.dest = self.highest_floor(i);
                }
                1 => {
                    f.dir = -1;
                    f.dest = self.lowest_floor(i);
                }
                2 => {
                    f.dir = -1;
                    f.speed = 4 * U;
                    f.dest = self.highest_floor(i);
                    if f.dest != own || self.version < Version::V15 {
                        f.dest += 8 * U;
                    }
                }
                3 | 9 => {
                    f.dest = self.lowest_ceiling(i).min(self.sectors[i].ceil);
                    if typ == 9 {
                        f.crush = 1;
                        f.dest = f.dest.wrapping_sub(8 * U);
                    }
                }
                4 | 10 => {
                    f.dest = self.next_floor(i);
                    if typ == 10 {
                        f.speed = 4 * U;
                    }
                }
                5 => {
                    let mut min = i32::MAX;
                    for &li in self.sec_lines(i) {
                        let l = &self.lines[li as usize];
                        if l.flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        for sd in l.side {
                            if sd >= 0 {
                                min = min.min(self.res.textures[self.sides[sd as usize].bottom as usize].height << 16);
                            }
                        }
                    }
                    f.dest = own.wrapping_add(min);
                }
                6 => {
                    f.dir = -1;
                    f.dest = self.lowest_floor(i);
                    (f.special, f.flat) = self.copy_source(i, f.dest);
                }
                7 => f.dest = own.wrapping_add(24 * U),
                8 => {
                    f.dest = own.wrapping_add(24 * U);
                    if let Some(l) = line {
                        let fs = self.sectors[self.lines[l].front as usize];
                        self.sectors[i].floorpic = fs.floorpic;
                        self.sectors[i].special = fs.special;
                    }
                }
                12 => f.dest = own.wrapping_add(512 * U),
                _ => {}
            }
            self.attach_floor(f);
        }
        started
    }
    /// "Lower to lowest and change" (§6.2): new special and new flat.
    fn copy_source(&self, i: usize, dest: i32) -> (i32, i32) {
        let own = (0, self.sectors[i].floorpic);
        let first = self.sectors[i].first_line as usize;
        let mut count = self.sectors[i].num_lines as usize;
        let mut k = 0;
        while k < count {
            let Some(&li) = self.seclines.get(first + k) else { break };
            let l = &self.lines[li as usize];
            if l.flags & ML_TWOSIDED != 0 {
                let o = if l.front as usize == i { l.back } else { l.front };
                if o >= 0 {
                    let o = &self.sectors[o as usize];
                    count = o.num_lines as usize;
                    if o.floor == dest || self.version < Version::V15 {
                        return (o.special as i32, o.floorpic);
                    }
                }
            }
            k += 1;
        }
        own
    }
    fn stairs(&mut self, tag: i16, fast: bool) -> bool {
        let (speed, step) = if fast { (4 * U, 16 * U) } else { (U / 4, 8 * U) };
        let mut started = false;
        let mut s = -1;
        while let Some(i) = self.next_tagged(tag, s) {
            s = i as i32;
            if self.sectors[i].mover.is_some() {
                continue;
            }
            started = true;
            let flat = self.sectors[i].floorpic;
            let mut h = self.sectors[i].floor.wrapping_add(step);
            let mk = |sec: usize, h: i32| Floor { typ: 0, crush: 10, sector: sec as u32, dir: 1, special: 0, flat: 0, dest: h, speed };
            self.attach_floor(mk(i, h));
            let mut cur = i;
            'next: loop {
                for k in 0..self.sectors[cur].num_lines {
                    let li = self.seclines[(self.sectors[cur].first_line + k) as usize] as usize;
                    let l = self.lines[li];
                    if l.flags & ML_TWOSIDED == 0 || l.front as usize != cur || l.back < 0 {
                        continue;
                    }
                    let b = l.back as usize;
                    if self.sectors[b].floorpic != flat {
                        continue;
                    }
                    h = h.wrapping_add(step);
                    if self.sectors[b].mover.is_some() {
                        continue;
                    }
                    self.attach_floor(mk(b, h));
                    cur = b;
                    continue 'next;
                }
                break;
            }
            s = cur as i32;
        }
        started
    }
    fn donut(&mut self, tag: i16) -> bool {
        let mut started = false;
        let mut s = -1;
        while let Some(i) = self.next_tagged(tag, s) {
            s = i as i32;
            if self.sectors[i].mover.is_some() {
                continue;
            }
            started = true;
            let Some(&l0) = self.sec_lines(i).first() else { break };
            let Some(ring) = self.neighbor(l0, i) else { break };
            let mut model = None;
            for &li in self.sec_lines(ring) {
                let l = &self.lines[li as usize];
                if l.back == i as i32 {
                    continue;
                }
                model = Some(if l.back < 0 { (0, 22) } else { let b = &self.sectors[l.back as usize]; (b.floor, b.floorpic) });
                break;
            }
            let Some((h, flat)) = model else { continue };
            self.attach_floor(Floor { typ: 11, crush: 0, sector: ring as u32, dir: 1, special: 0, flat, dest: h, speed: U / 2 });
            self.attach_floor(Floor { typ: 0, crush: 0, sector: i as u32, dir: -1, special: 0, flat: 0, dest: h, speed: U / 2 });
        }
        started
    }

    // ---- §7 ceilings ----
    fn ceil_mut(&mut self, id: u32) -> &mut Ceiling {
        match &mut self.movers[id as usize].m { Mover::Ceiling(d) => d, _ => unreachable!() }
    }
    fn end_ceiling(&mut self, id: u32, sector: u32) {
        if let Some(p) = self.ceilings.iter().position(|&c| c == Some(id)) {
            self.ceilings[p] = None;
            self.end_mover(id, sector);
        }
    }
    fn ceiling_turn(&mut self, id: u32, c: Ceiling) {
        if c.dir == 0 {
            return;
        }
        let s = c.sector as usize;
        let src = self.sector_src(c.sector);
        let r = if c.dir > 0 { self.move_plane(s, c.speed, c.top, 0, true, 1) } else { self.move_plane(s, c.speed, c.bottom, c.crush, true, -1) };
        if self.leveltime & 7 == 0 && c.typ != 5 {
            self.sound(src, SFX_STNMOV);
        }
        if c.dir > 0 {
            if r == Moved::Arrived {
                match c.typ {
                    1 => self.end_ceiling(id, c.sector),
                    3..=5 => {
                        if c.typ == 5 {
                            self.sound(src, SFX_PSTOP);
                        }
                        self.ceil_mut(id).dir = -1;
                    }
                    _ => {}
                }
            }
        } else if r == Moved::Arrived {
            match c.typ {
                0 | 2 => self.end_ceiling(id, c.sector),
                3..=5 => {
                    if c.typ == 5 {
                        self.sound(src, SFX_PSTOP);
                    }
                    let q = self.ceil_mut(id);
                    if c.typ != 4 {
                        q.speed = U;
                    }
                    q.dir = 1;
                }
                _ => {}
            }
        } else if r == Moved::Blocked && matches!(c.typ, 2 | 3 | 5) {
            self.ceil_mut(id).speed = U / 8;
        }
    }
    fn do_ceiling(&mut self, tag: i16, typ: i32) -> bool {
        if typ >= 3 {
            for k in 0..30 {
                if let Some(id) = self.ceilings[k] {
                    let c = self.ceil_mut(id);
                    if c.tag == tag as i32 && c.dir == 0 {
                        c.dir = c.olddir;
                    }
                }
            }
        }
        let mut started = false;
        let mut s = -1;
        while let Some(i) = self.next_tagged(tag, s) {
            s = i as i32;
            if self.sectors[i].mover.is_some() {
                continue;
            }
            started = true;
            let sec = self.sectors[i];
            let mut c = Ceiling { typ, sector: i as u32, bottom: 0, top: 0, speed: U, crush: 0, dir: -1, tag: sec.tag as i32, olddir: 0 };
            match typ {
                0 => c.bottom = sec.floor,
                1 => {
                    c.top = self.highest_ceiling(i);
                    c.dir = 1;
                }
                _ => {
                    c.bottom = sec.floor.wrapping_add(8 * U);
                    if typ >= 3 {
                        c.crush = 1;
                        c.top = sec.ceil;
                    }
                    if typ == 4 {
                        c.speed = 2 * U;
                    }
                }
            }
            let id = self.add_mover(Mover::Ceiling(c));
            self.sectors[i].mover = Some(id);
            self.list_ceiling(id);
        }
        started
    }
    pub fn list_ceiling(&mut self, id: u32) {
        if let Some(p) = self.ceilings.iter().position(|c| c.is_none()) {
            self.ceilings[p] = Some(id);
        }
    }
    fn pause_ceilings(&mut self, tag: i16) {
        for k in 0..30 {
            if let Some(id) = self.ceilings[k] {
                let c = self.ceil_mut(id);
                if c.tag == tag as i32 && c.dir != 0 {
                    c.olddir = c.dir;
                    c.dir = 0;
                }
            }
        }
    }

    // ---- §8 lifts ----
    fn lift_mut(&mut self, id: u32) -> &mut Lift {
        match &mut self.movers[id as usize].m { Mover::Lift(d) => d, _ => unreachable!() }
    }
    fn lift_turn(&mut self, id: u32, l: Lift) {
        let s = l.sector as usize;
        let src = self.sector_src(l.sector);
        match l.status {
            0 => {
                let r = self.move_plane(s, l.speed, l.high, l.crush, false, 1);
                if matches!(l.typ, 2 | 3) && self.leveltime & 7 == 0 {
                    self.sound(src, SFX_STNMOV);
                }
                let q = self.lift_mut(id);
                if r == Moved::Blocked && l.crush == 0 {
                    q.count = q.wait;
                    q.status = 1;
                    self.sound(src, SFX_PSTART);
                } else if r == Moved::Arrived {
                    q.count = q.wait;
                    q.status = 2;
                    self.sound(src, SFX_PSTOP);
                    let stays = l.typ == 0 || l.typ == 3 && self.version < Version::V15;
                    if !stays {
                        if let Some(p) = self.lifts.iter().position(|&c| c == Some(id)) {
                            self.lifts[p] = None;
                        }
                        self.end_mover(id, l.sector);
                    }
                }
            }
            1 => {
                if self.move_plane(s, l.speed, l.low, 0, false, -1) == Moved::Arrived {
                    let q = self.lift_mut(id);
                    q.count = q.wait;
                    q.status = 2;
                    self.sound(src, SFX_PSTOP);
                }
            }
            2 => {
                let f = self.sectors[s].floor;
                let q = self.lift_mut(id);
                q.count -= 1;
                if q.count == 0 {
                    q.status = if f == q.low { 0 } else { 1 };
                    self.sound(src, SFX_PSTART);
                }
            }
            _ => {}
        }
    }
    fn do_lift(&mut self, li: usize, typ: i32, amount: i32) -> bool {
        let tag = self.lines[li].tag;
        if typ == 0 {
            for k in 0..30 {
                if let Some(id) = self.lifts[k] {
                    let l = self.lift_mut(id);
                    if l.tag == tag as i32 && l.status == 3 {
                        l.status = l.oldstatus;
                    }
                }
            }
        }
        let mut started = false;
        let mut s = -1;
        while let Some(i) = self.next_tagged(tag, s) {
            s = i as i32;
            if self.sectors[i].mover.is_some() {
                continue;
            }
            started = true;
            let own = self.sectors[i].floor;
            let src = self.sector_src(i as u32);
            let mut l = Lift { sector: i as u32, speed: U, low: 0, high: 0, wait: 0, count: 0, status: 1, oldstatus: 0, crush: 0, tag: tag as i32, typ };
            let front = self.sectors[self.lines[li].front as usize].floorpic;
            match typ {
                2 | 3 => {
                    l.speed = U / 2;
                    l.status = 0;
                    self.sectors[i].floorpic = front;
                    if typ == 3 {
                        l.high = self.next_floor(i);
                        self.sectors[i].special = 0;
                    } else {
                        l.high = own.wrapping_add(amount * U);
                    }
                    self.sound(src, SFX_STNMOV);
                }
                0 => {
                    l.low = self.lowest_floor(i).min(own);
                    l.high = self.highest_floor(i).max(own);
                    l.wait = 105;
                    l.status = self.draw() & 1;
                    self.sound(src, SFX_PSTART);
                }
                _ => {
                    l.speed = if typ == 4 { 8 * U } else { 4 * U };
                    l.low = self.lowest_floor(i).min(own);
                    l.high = own;
                    l.wait = 105;
                    self.sound(src, SFX_PSTART);
                }
            }
            let id = self.add_mover(Mover::Lift(l));
            self.sectors[i].mover = Some(id);
            match self.lifts.iter().position(|c| c.is_none()) {
                Some(p) => self.lifts[p] = Some(id),
                None => fatal("too many lifts"),
            }
        }
        started
    }
    fn pause_lifts(&mut self, tag: i16) {
        for k in 0..30 {
            if let Some(id) = self.lifts[k] {
                let l = self.lift_mut(id);
                if l.tag == tag as i32 && l.status != 3 {
                    l.oldstatus = l.status;
                    l.status = 3;
                }
            }
        }
    }

    // ---- §4.5 ----
    fn light_to(&mut self, tag: i16, v: i16) {
        for s in self.sectors.iter_mut().filter(|s| s.tag == tag) {
            s.light = v;
        }
    }
    fn light_brightest(&mut self, tag: i16) {
        let mut v = 0;
        for i in 0..self.sectors.len() {
            if self.sectors[i].tag == tag {
                if v == 0 {
                    v = self.neighbors(i).map(|n| n.light as i32).fold(0, i32::max);
                }
                self.sectors[i].light = v as i16;
            }
        }
    }
    fn light_darkest(&mut self, tag: i16) {
        for i in 0..self.sectors.len() {
            if self.sectors[i].tag == tag {
                self.sectors[i].light = self.darkest(i) as i16;
            }
        }
    }
    fn strobe(&mut self, s: usize, dark: i32, sync: bool) {
        let max = self.sectors[s].light as i32;
        let mut min = self.darkest(s);
        if min == max {
            min = 0;
        }
        let count = if sync { 1 } else { (self.draw() & 7) + 1 };
        self.add_mover(Mover::Strobe { sector: s as u32, count, min, max, dark, bright: 5 });
        self.sectors[s].special = 0;
    }

    // ---- §9 ----
    fn teleport(&mut self, li: usize, side: usize, m: Id) {
        if self.obj[m].flags & MF_MISSILE != 0 || side == 1 {
            return;
        }
        let tag = self.lines[li].tag;
        let mut found = None;
        'a: for i in (0..self.sectors.len()).filter(|&i| self.sectors[i].tag == tag) {
            for t in &self.turns {
                if let Turn::Obj(o) = *t {
                    let q = &self.obj[o];
                    if !q.removed && q.typ == MT_TELEPORT_DESTINATION && q.sector as usize == i {
                        found = Some(o);
                        break 'a;
                    }
                }
            }
        }
        let Some(d) = found else { return };
        let old = self.obj[m];
        let t = self.obj[d];
        if !self.teleport_move(m, t.x, t.y) {
            return;
        }
        let o = &mut self.obj[m];
        if self.version != Version::Final {
            o.z = o.floorz;
        }
        let (z, pl) = (o.z, o.player);
        if pl >= 0 {
            let p = &mut self.players[pl as usize];
            p.viewz = z.wrapping_add(p.viewheight);
            self.teleports[pl as usize] = self.teleports[pl as usize].wrapping_add(1);
        }
        let f = self.spawn(old.x, old.y, old.z, MT_TELEPORT_FOG);
        self.sound(Src::Obj(f), SFX_TELEPT);
        let f = self.spawn(t.x.wrapping_add(20 * cosine(t.angle)), t.y.wrapping_add(20 * sine(t.angle)), z, MT_TELEPORT_FOG);
        self.sound(Src::Obj(f), SFX_TELEPT);
        let o = &mut self.obj[m];
        if pl >= 0 {
            o.reaction = 18;
        }
        o.angle = t.angle;
        o.momx = 0;
        o.momy = 0;
        o.momz = 0;
    }

    // ---- §1.1 ----
    pub fn cross_line(&mut self, li: usize, side: usize, m: Id) {
        let l = self.lines[li];
        let sp = l.special;
        let player = self.obj[m].player >= 0;
        if self.version < Version::V15 {
            if sp > 98 && sp != 104 {
                return;
            }
        } else if !player && matches!(self.obj[m].typ, MT_ROCKET | MT_PLASMA_SHOT | MT_BFG_SHOT | MT_IMP_SHOT | MT_CACODEMON_SHOT | MT_BARON_SHOT) {
            return;
        }
        if !player && !matches!(sp, 4 | 10 | 88 | 39 | 97 | 125 | 126) {
            return;
        }
        let t = l.tag;
        let once = match sp {
            2 => { self.do_door(t, 3); true }
            3 => { self.do_door(t, 2); true }
            4 => { self.do_door(t, 0); true }
            5 => { self.do_floor(t, Some(li), 3); true }
            6 => { self.do_ceiling(t, 4); true }
            8 => { self.stairs(t, false); true }
            10 => { self.do_lift(li, 1, 0); true }
            12 => { self.light_brightest(t); true }
            13 => { self.light_to(t, 255); true }
            16 => { self.do_door(t, 1); true }
            17 => {
                for i in 0..self.sectors.len() {
                    if self.sectors[i].tag == t && self.sectors[i].mover.is_none() {
                        self.strobe(i, 35, false);
                    }
                }
                true
            }
            19 => { self.do_floor(t, Some(li), 0); true }
            22 => { self.do_lift(li, 3, 0); true }
            25 => { self.do_ceiling(t, 3); true }
            30 => { self.do_floor(t, Some(li), 5); true }
            35 => { self.light_to(t, 35); true }
            36 => { self.do_floor(t, Some(li), 2); true }
            37 => { self.do_floor(t, Some(li), 6); true }
            38 => { self.do_floor(t, Some(li), 1); true }
            39 => { self.teleport(li, side, m); true }
            40 => { self.do_ceiling(t, 1); self.do_floor(t, Some(li), 1); true }
            44 => { self.do_ceiling(t, 2); true }
            52 => { self.exit_level(false); false }
            53 => { self.do_lift(li, 0, 0); true }
            54 => { self.pause_lifts(t); true }
            56 => { self.do_floor(t, Some(li), 9); true }
            57 => { self.pause_ceilings(t); true }
            58 => { self.do_floor(t, Some(li), 7); true }
            59 => { self.do_floor(t, Some(li), 8); true }
            72 => { self.do_ceiling(t, 2); false }
            73 => { self.do_ceiling(t, 3); false }
            74 => { self.pause_ceilings(t); false }
            75 => { self.do_door(t, 2); false }
            76 => { self.do_door(t, 1); false }
            77 => { self.do_ceiling(t, 4); false }
            79 => { self.light_to(t, 35); false }
            80 => { self.light_brightest(t); false }
            81 => { self.light_to(t, 255); false }
            82 => { self.do_floor(t, Some(li), 1); false }
            83 => { self.do_floor(t, Some(li), 0); false }
            84 => { self.do_floor(t, Some(li), 6); false }
            86 => { self.do_door(t, 3); false }
            87 => { self.do_lift(li, 0, 0); false }
            88 => { self.do_lift(li, 1, 0); false }
            89 => { self.pause_lifts(t); false }
            90 => { self.do_door(t, 0); false }
            91 => { self.do_floor(t, Some(li), 3); false }
            92 => { self.do_floor(t, Some(li), 7); false }
            93 => { self.do_floor(t, Some(li), 8); false }
            94 => { self.do_floor(t, Some(li), 9); false }
            95 => { self.do_lift(li, 3, 0); false }
            96 => { self.do_floor(t, Some(li), 5); false }
            97 => { self.teleport(li, side, m); false }
            98 => { self.do_floor(t, Some(li), 2); false }
            100 => { self.stairs(t, true); true }
            104 => { self.light_darkest(t); true }
            105 => { self.do_door(t, 5); false }
            106 => { self.do_door(t, 6); false }
            107 => { self.do_door(t, 7); false }
            108 => { self.do_door(t, 5); true }
            109 => { self.do_door(t, 6); true }
            110 => { self.do_door(t, 7); true }
            119 => { self.do_floor(t, Some(li), 4); true }
            120 => { self.do_lift(li, 4, 0); false }
            121 => { self.do_lift(li, 4, 0); true }
            124 => { self.exit_level(true); false }
            125 if !player => { self.teleport(li, side, m); true }
            126 if !player => { self.teleport(li, side, m); false }
            128 => { self.do_floor(t, Some(li), 4); false }
            129 => { self.do_floor(t, Some(li), 10); false }
            130 => { self.do_floor(t, Some(li), 10); true }
            141 => { self.do_ceiling(t, 5); true }
            _ => false,
        };
        if once {
            self.lines[li].special = 0;
        }
    }
    // ---- §1.3 ----
    pub fn shoot_line(&mut self, m: Id, li: usize) {
        let l = self.lines[li];
        if (m == NIL || self.obj[m].player < 0) && l.special != 46 {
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
                self.do_lift(li, 3, 0);
                self.change_switch(li, false);
            }
            _ => {}
        }
    }
    // ---- §1.2 ----
    pub fn use_special_line(&mut self, m: Id, li: usize, side: usize) -> bool {
        let l = self.lines[li];
        if side == 1 {
            return l.special == 124;
        }
        let pl = self.obj[m].player;
        if pl < 0 && (l.flags & ML_SECRET != 0 || !matches!(l.special, 1 | 32 | 33 | 34)) {
            return false;
        }
        let t = l.tag;
        let (ok, again) = match l.special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
                self.direct_door(li, m);
                return true;
            }
            7 => (self.stairs(t, false), false),
            9 => (self.donut(t), false),
            11 | 51 => {
                self.change_switch(li, false);
                self.exit_level(l.special == 51);
                return true;
            }
            14 => (self.do_lift(li, 2, 32), false),
            15 => (self.do_lift(li, 2, 24), false),
            18 => (self.do_floor(t, Some(li), 4), false),
            20 => (self.do_lift(li, 3, 0), false),
            21 => (self.do_lift(li, 1, 0), false),
            23 => (self.do_floor(t, Some(li), 1), false),
            29 => (self.do_door(t, 0), false),
            41 => (self.do_ceiling(t, 0), false),
            49 => (self.do_ceiling(t, 3), false),
            50 => (self.do_door(t, 2), false),
            55 => (self.do_floor(t, Some(li), 9), false),
            71 => (self.do_floor(t, Some(li), 2), false),
            101 => (self.do_floor(t, Some(li), 3), false),
            102 => (self.do_floor(t, Some(li), 0), false),
            103 => (self.do_door(t, 3), false),
            111 => (self.do_door(t, 5), false),
            112 => (self.do_door(t, 6), false),
            113 => (self.do_door(t, 7), false),
            122 => (self.do_lift(li, 4, 0), false),
            127 => (self.stairs(t, true), false),
            131 => (self.do_floor(t, Some(li), 10), false),
            133 | 135 | 137 | 99 | 134 | 136 => {
                let c = match l.special { 133 | 99 => 0, 137 | 136 => 1, _ => 2 };
                let ok = self.needs_key(pl, c, false) && self.do_door(t, 6);
                (ok, matches!(l.special, 99 | 134 | 136))
            }
            140 => (self.do_floor(t, Some(li), 12), false),
            42 => (self.do_door(t, 2), true),
            43 => (self.do_ceiling(t, 0), true),
            45 => (self.do_floor(t, Some(li), 0), true),
            60 => (self.do_floor(t, Some(li), 1), true),
            61 => (self.do_door(t, 3), true),
            62 => (self.do_lift(li, 1, 1), true),
            63 => (self.do_door(t, 0), true),
            64 => (self.do_floor(t, Some(li), 3), true),
            65 => (self.do_floor(t, Some(li), 9), true),
            66 => (self.do_lift(li, 2, 24), true),
            67 => (self.do_lift(li, 2, 32), true),
            68 => (self.do_lift(li, 3, 0), true),
            69 => (self.do_floor(t, Some(li), 4), true),
            70 => (self.do_floor(t, Some(li), 2), true),
            114 => (self.do_door(t, 5), true),
            115 => (self.do_door(t, 6), true),
            116 => (self.do_door(t, 7), true),
            123 => (self.do_lift(li, 4, 0), true),
            132 => (self.do_floor(t, Some(li), 10), true),
            138 => { self.light_to(t, 255); (true, true) }
            139 => { self.light_to(t, 35); (true, true) }
            _ => return true,
        };
        if ok {
            self.change_switch(li, again);
        }
        true
    }

    // ---- §10 ----
    fn change_switch(&mut self, li: usize, again: bool) {
        if !again {
            self.lines[li].special = 0;
        }
        let sd = self.lines[li].side[0] as usize;
        let parts = [self.sides[sd].top, self.sides[sd].mid, self.sides[sd].bottom];
        for i in 0..self.res.switches.len() {
            let t = self.res.switches[i];
            if let Some(p) = parts.iter().position(|&x| x == t) {
                let b = self.buttons[0];
                let src = if b.timer != 0 { Src::Sector(b.sector as u32) } else { Src::None };
                self.sound(src, SFX_SWTCHN);
                self.set_part(sd, p as i32, self.res.switches[i ^ 1]);
                if again {
                    if self.buttons.iter().any(|b| b.timer != 0 && b.line == li as u32) {
                        return;
                    }
                    let sector = self.lines[li].front;
                    match self.buttons.iter().position(|b| b.timer == 0) {
                        Some(k) => self.buttons[k] = Button { line: li as u32, part: p as i32, texture: t, timer: BUTTONTIME, sector },
                        None => fatal("no place for a returning switch"),
                    }
                }
                return;
            }
        }
    }
    fn set_part(&mut self, sd: usize, p: i32, t: i32) {
        let s = &mut self.sides[sd];
        match p { 0 => s.top = t, 1 => s.mid = t, _ => s.bottom = t }
    }

    // ---- §3.2 ----
    pub fn player_in_special_sector(&mut self, i: usize, s: usize) {
        let m = self.players[i].mo;
        if self.obj[m].z != self.sectors[s].floor {
            return;
        }
        let suit = self.players[i].powers[PW_SUIT] != 0;
        let now = self.leveltime & 31 == 0;
        match self.sectors[s].special {
            5 | 7 => {
                if !suit && now {
                    let d = if self.sectors[s].special == 5 { 10 } else { 5 };
                    self.damage(m, NIL, NIL, d);
                }
            }
            4 | 16 => {
                if !suit || self.draw() < 5 {
                    if now {
                        self.damage(m, NIL, NIL, 20);
                    }
                }
            }
            9 => {
                self.players[i].secrets += 1;
                self.sectors[s].special = 0;
            }
            11 => {
                self.players[i].cheats &= !CF_GOD;
                if now {
                    self.damage(m, NIL, NIL, 20);
                }
                if self.players[i].health <= 10 {
                    self.exit_level(false);
                }
            }
            n => fatal(format!("a player stands in a sector with unknown special {n}")),
        }
    }

    // ---- end of each tic ----
    pub fn update_specials(&mut self) {
        if let Some(t) = &mut self.leveltimer {
            *t -= 1;
            if *t == 0 {
                self.exit_level(false);
            }
        }
        for k in 0..self.res.anims.len() {
            let (tex, f, n) = self.res.anims[k];
            for i in f..f + n {
                let p = f + (self.leveltime / 8 + i) % n;
                let v = if tex { &mut self.textrans } else { &mut self.flattrans };
                if let Some(x) = v.get_mut(i as usize) {
                    *x = p;
                }
            }
        }
        for k in 0..self.scrollers.len() {
            let l = &self.lines[self.scrollers[k] as usize];
            if l.special == 48 {
                let s = &mut self.sides[l.side[0] as usize];
                s.xoff = s.xoff.wrapping_add(U);
            }
        }
        for k in 0..16 {
            if self.buttons[k].timer != 0 {
                self.buttons[k].timer -= 1;
                if self.buttons[k].timer == 0 {
                    let b = self.buttons[k];
                    let sd = self.lines[b.line as usize].side[0] as usize;
                    self.set_part(sd, b.part, b.texture);
                    self.sound(Src::Button(k as u32), SFX_SWTCHN);
                    self.buttons[k] = Button::default();
                }
            }
        }
    }

    // ---- §12 ----
    pub fn spawn_specials(&mut self) {
        self.leveltimer = if self.deathmatch != 0 && self.opt.timer > 0 { Some(self.opt.timer.wrapping_mul(2100)) } else { None };
        for i in 0..self.sectors.len() {
            let sp = self.sectors[i].special;
            let light = self.sectors[i].light as i32;
            match sp {
                1 => {
                    let min = self.darkest(i);
                    let count = (self.draw() & 64) + 1;
                    self.add_mover(Mover::Broken { sector: i as u32, count, max: light, min, maxt: 64, mint: 7 });
                    self.sectors[i].special = 0;
                }
                2 => self.strobe(i, 15, false),
                3 => self.strobe(i, 35, false),
                4 => {
                    self.strobe(i, 15, false);
                    self.sectors[i].special = 4;
                }
                8 => {
                    let min = self.darkest(i);
                    self.add_mover(Mover::Glow { sector: i as u32, min, max: light, dir: -1 });
                    self.sectors[i].special = 0;
                }
                9 => self.totalsecret += 1,
                10 => {
                    let id = self.add_mover(Mover::Door(Door { typ: 0, sector: i as u32, top: 0, speed: 2 * U, dir: 0, wait: 0, count: 1050 }));
                    self.sectors[i].mover = Some(id);
                    self.sectors[i].special = 0;
                }
                12 => self.strobe(i, 35, true),
                13 => self.strobe(i, 15, true),
                14 => {
                    let top = self.lowest_ceiling(i).wrapping_sub(4 * U);
                    let id = self.add_mover(Mover::Door(Door { typ: 4, sector: i as u32, top, speed: 2 * U, dir: 2, wait: 150, count: 10500 }));
                    self.sectors[i].mover = Some(id);
                    self.sectors[i].special = 0;
                }
                17 if self.version >= Version::V15 => {
                    let min = self.darkest(i) + 16;
                    self.add_mover(Mover::Fire { sector: i as u32, count: 4, max: light, min });
                    self.sectors[i].special = 0;
                }
                _ => {}
            }
        }
        self.scrollers = (0..self.lines.len() as u32).filter(|&i| self.lines[i as usize].special == 48).collect();
        if self.scrollers.len() > if self.version < Version::V15 { 66 } else { 64 } {
            fatal("too many scrolling walls");
        }
        self.ceilings = [None; 30];
        self.lifts = [None; 30];
        self.buttons = [Button::default(); 16];
    }
    pub fn exit_level(&mut self, secret: bool) {
        self.secretexit = secret && !(self.doom2() && self.wad.find("MAP31").is_none());
        self.pending = Pending::Completed;
    }
}
