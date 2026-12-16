//! Sectors and specials (chapter 08).
use super::sound::Org;
use super::*;

#[derive(Clone, Debug)]
pub struct Door { pub ty: i32, pub sector: usize, pub top: i32, pub speed: i32, pub direction: i32, pub wait: i32, pub count: i32 }
#[derive(Clone, Debug, Default)]
pub struct Floor { pub ty: i32, pub crush: i32, pub sector: usize, pub direction: i32, pub newspecial: i32, pub newflat: i32, pub dest: i32, pub speed: i32 }
#[derive(Clone, Debug)]
pub struct Ceiling { pub ty: i32, pub sector: usize, pub bottom: i32, pub top: i32, pub speed: i32, pub crush: i32, pub direction: i32, pub tag: i32, pub olddirection: i32 }
#[derive(Clone, Debug)]
pub struct Plat { pub sector: usize, pub speed: i32, pub low: i32, pub high: i32, pub wait: i32, pub count: i32, pub status: i32, pub oldstatus: i32, pub crush: i32, pub tag: i32, pub ty: i32 }
#[derive(Clone, Debug)]
pub struct Flash { pub sector: usize, pub count: i32, pub max: i32, pub min: i32, pub maxtime: i32, pub mintime: i32 }
#[derive(Clone, Debug)]
pub struct Strobe { pub sector: usize, pub count: i32, pub min: i32, pub max: i32, pub darktime: i32, pub brighttime: i32 }
#[derive(Clone, Debug)]
pub struct Glow { pub sector: usize, pub min: i32, pub max: i32, pub direction: i32 }
#[derive(Clone, Debug)]
pub struct Fire { pub sector: usize, pub count: i32, pub max: i32, pub min: i32 }

#[derive(Clone, Debug)]
pub enum Mover {
    Door(Door),
    Floor(Floor),
    Ceiling(Ceiling),
    Plat(Plat),
    Flash(Flash),
    Strobe(Strobe),
    Glow(Glow),
    Fire(Fire),
}
#[derive(Clone, Debug)]
pub struct MoverSlot {
    pub m: Mover,
    pub removed: bool,
}

pub const D_NORMAL: i32 = 0;
pub const D_CLOSE30_OPEN: i32 = 1;
pub const D_CLOSE: i32 = 2;
pub const D_OPEN: i32 = 3;
pub const D_RAISE_5_MIN: i32 = 4;
pub const D_BLAZE_RAISE: i32 = 5;
pub const D_BLAZE_OPEN: i32 = 6;
pub const D_BLAZE_CLOSE: i32 = 7;

pub const F_LOWER_HIGHEST: i32 = 0;
pub const F_LOWER_LOWEST: i32 = 1;
pub const F_TURBO_LOWER: i32 = 2;
pub const F_RAISE_CEILING: i32 = 3;
pub const F_RAISE_NEXT: i32 = 4;
pub const F_RAISE_TEXTURE: i32 = 5;
pub const F_LOWER_CHANGE: i32 = 6;
pub const F_RAISE_24: i32 = 7;
pub const F_RAISE_24_CHANGE: i32 = 8;
pub const F_RAISE_CRUSH: i32 = 9;
pub const F_RAISE_TURBO: i32 = 10;
pub const F_DONUT: i32 = 11;
pub const F_RAISE_512: i32 = 12;

pub const C_LOWER_FLOOR: i32 = 0;
pub const C_RAISE_HIGHEST: i32 = 1;
pub const C_LOWER_CRUSH: i32 = 2;
pub const C_CRUSHER: i32 = 3;
pub const C_FAST_CRUSHER: i32 = 4;
pub const C_SILENT: i32 = 5;

pub const P_PERPETUAL: i32 = 0;
pub const P_DOWN_UP: i32 = 1;
pub const P_RAISE_CHANGE: i32 = 2;
pub const P_RAISE_NEXT: i32 = 3;
pub const P_BLAZE: i32 = 4;

#[derive(PartialEq, Clone, Copy)]
enum Res {
    Moved,
    Blocked,
    Arrived,
}

impl Game {
    // ---- neighbors (§0.2) ----

    pub fn neighbor(&self, l: usize, sec: usize) -> Option<usize> {
        let l = &self.lines[l];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        let o = if l.front == sec { l.back } else { l.front };
        (o != NONE).then_some(o)
    }
    fn neighbors(&self, sec: usize) -> impl Iterator<Item = &Sector> + '_ {
        self.sectors[sec].lines.iter().filter_map(move |&l| self.neighbor(l, sec)).map(|s| &self.sectors[s])
    }
    fn lowest_floor(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.floor).fold(self.sectors[s].floor, i32::min)
    }
    fn highest_floor(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.floor).fold(-500 * FU, i32::max)
    }
    fn next_floor(&self, s: usize) -> i32 {
        let own = self.sectors[s].floor;
        let mut limit = own;
        let mut v: Vec<i32> = vec![];
        for n in self.neighbors(s) {
            if n.floor > limit {
                if v.len() == 22 {
                    fatal("Sector with more than 22 adjoining sectors. Vanilla will crash here");
                }
                if v.len() == 21 {
                    limit = n.floor;
                }
                v.push(n.floor);
            }
        }
        v.into_iter().min().unwrap_or(if self.version == Version::V1_2 { 0 } else { own })
    }
    fn lowest_ceiling(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.ceil).fold(i32::MAX, i32::min)
    }
    fn highest_ceiling(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.ceil).fold(0, i32::max)
    }
    fn darkest(&self, s: usize) -> i32 {
        self.neighbors(s).map(|n| n.light as i32).fold(self.sectors[s].light as i32, i32::min)
    }
    fn tagged(&self, tag: i16, after: i64) -> Option<usize> {
        ((after + 1) as usize..self.numsectors).find(|&s| self.sectors[s].tag == tag)
    }

    // ---- moving a plane (§5.1) ----

    fn move_plane(&mut self, s: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, dir: i32) -> Res {
        let get = |g: &Game| if ceiling { g.sectors[s].ceil } else { g.sectors[s].floor };
        fn set(g: &mut Game, s: usize, ceiling: bool, v: i32) {
            if ceiling {
                g.sectors[s].ceil = v
            } else {
                g.sectors[s].floor = v
            }
        }
        let last = get(self);
        let next = if dir > 0 { last.wrapping_add(speed) } else { last.wrapping_sub(speed) };
        if (dir > 0 && next > dest) || (dir < 0 && next < dest) {
            set(self, s, ceiling, dest);
            if self.change_sector(s, crush != 0) {
                set(self, s, ceiling, last);
                self.change_sector(s, crush != 0);
            }
            return Res::Arrived;
        }
        set(self, s, ceiling, next);
        if !self.change_sector(s, crush != 0) {
            return Res::Moved;
        }
        if ceiling && dir > 0 {
            return Res::Moved;
        }
        let closing = ceiling != (dir > 0);
        if closing && crush == 1 {
            return Res::Blocked;
        }
        set(self, s, ceiling, last);
        self.change_sector(s, crush != 0);
        Res::Blocked
    }

    fn add_mover(&mut self, m: Mover) -> usize {
        self.movers.push(MoverSlot { m, removed: false });
        self.thinkers.push(Thinker::Mover(self.movers.len() - 1));
        self.movers.len() - 1
    }
    /// A mover with the sector it is attached to.
    fn attach(&mut self, s: usize, m: Mover) -> usize {
        let i = self.add_mover(m);
        self.sectors[s].mover = i;
        i
    }
    fn end_mover(&mut self, i: usize, s: usize) {
        self.movers[i].removed = true;
        self.sectors[s].mover = NONE;
    }

    pub fn mover_turn(&mut self, i: usize) {
        let mut m = self.movers[i].m.clone();
        match &mut m {
            Mover::Door(d) => self.door_turn(i, d),
            Mover::Floor(f) => self.floor_turn(i, f),
            Mover::Ceiling(c) => self.ceiling_turn(i, c),
            Mover::Plat(p) => self.plat_turn(i, p),
            Mover::Flash(f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.sectors[f.sector].light as i32 == f.max {
                        self.sectors[f.sector].light = f.min as i16;
                        f.count = (self.rnd() & f.mintime) + 1;
                    } else {
                        self.sectors[f.sector].light = f.max as i16;
                        f.count = (self.rnd() & f.maxtime) + 1;
                    }
                }
            }
            Mover::Strobe(f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.sectors[f.sector].light as i32 == f.min {
                        self.sectors[f.sector].light = f.max as i16;
                        f.count = f.brighttime;
                    } else {
                        self.sectors[f.sector].light = f.min as i16;
                        f.count = f.darktime;
                    }
                }
            }
            Mover::Glow(g) => {
                let l = &mut self.sectors[g.sector].light;
                if g.direction < 0 {
                    *l -= 8;
                    if *l as i32 <= g.min {
                        *l += 8;
                        g.direction = 1;
                    }
                } else {
                    *l += 8;
                    if *l as i32 >= g.max {
                        *l -= 8;
                        g.direction = -1;
                    }
                }
            }
            Mover::Fire(f) => {
                f.count -= 1;
                if f.count == 0 {
                    let drop = (self.rnd() & 3) * 16;
                    let now = self.sectors[f.sector].light as i32;
                    self.sectors[f.sector].light = if now - drop < f.min { f.min } else { f.max - drop } as i16;
                    f.count = 4;
                }
            }
        }
        self.movers[i].m = m;
    }

    // ---- doors (§5) ----

    fn door_turn(&mut self, i: usize, d: &mut Door) {
        let o = Org::Sector(d.sector);
        match d.direction {
            0 => {
                d.count -= 1;
                if d.count == 0 {
                    match d.ty {
                        D_BLAZE_RAISE => {
                            d.direction = -1;
                            self.sound(o, sfx::BDCLS);
                        }
                        D_NORMAL => {
                            d.direction = -1;
                            self.sound(o, sfx::DORCLS);
                        }
                        D_CLOSE30_OPEN => {
                            d.direction = 1;
                            self.sound(o, sfx::DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.count -= 1;
                if d.count == 0 && d.ty == D_RAISE_5_MIN {
                    d.direction = 1;
                    d.ty = D_NORMAL;
                    self.sound(o, sfx::DOROPN);
                }
            }
            -1 => {
                let fl = self.sectors[d.sector].floor;
                match self.move_plane(d.sector, d.speed, fl, 0, true, -1) {
                    Res::Arrived => match d.ty {
                        D_BLAZE_RAISE | D_BLAZE_CLOSE => {
                            self.end_mover(i, d.sector);
                            self.sound(o, sfx::BDCLS);
                        }
                        D_NORMAL | D_CLOSE => self.end_mover(i, d.sector),
                        D_CLOSE30_OPEN => {
                            d.direction = 0;
                            d.count = 35 * 30;
                        }
                        _ => {}
                    },
                    Res::Blocked if d.ty != D_BLAZE_CLOSE && d.ty != D_CLOSE => {
                        d.direction = 1;
                        self.sound(o, sfx::DOROPN);
                    }
                    _ => {}
                }
            }
            1 => {
                if self.move_plane(d.sector, d.speed, d.top, 0, true, 1) == Res::Arrived {
                    match d.ty {
                        D_BLAZE_RAISE | D_NORMAL => {
                            d.direction = 0;
                            d.count = d.wait;
                        }
                        D_CLOSE30_OPEN | D_BLAZE_OPEN | D_OPEN => self.end_mover(i, d.sector),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    pub fn do_door(&mut self, tag: i16, ty: i32) -> bool {
        let mut started = false;
        let mut s = -1i64;
        while let Some(n) = self.tagged(tag, s) {
            s = n as i64;
            if self.sectors[n].mover != NONE {
                continue;
            }
            started = true;
            let o = Org::Sector(n);
            let ceil = self.sectors[n].ceil;
            let mut d = Door { ty, sector: n, top: 0, speed: 2 * FU, direction: 1, wait: 150, count: 0 };
            match ty {
                D_BLAZE_CLOSE => {
                    d.top = self.lowest_ceiling(n) - 4 * FU;
                    d.direction = -1;
                    d.speed = 8 * FU;
                    self.sound(o, sfx::BDCLS);
                }
                D_CLOSE => {
                    d.top = self.lowest_ceiling(n) - 4 * FU;
                    d.direction = -1;
                    self.sound(o, sfx::DORCLS);
                }
                D_CLOSE30_OPEN => {
                    d.top = ceil;
                    d.direction = -1;
                    self.sound(o, sfx::DORCLS);
                }
                D_BLAZE_RAISE | D_BLAZE_OPEN => {
                    d.top = self.lowest_ceiling(n) - 4 * FU;
                    d.speed = 8 * FU;
                    if d.top != ceil {
                        self.sound(o, sfx::BDOPN);
                    }
                }
                _ => {
                    d.top = self.lowest_ceiling(n) - 4 * FU;
                    if d.top != ceil {
                        self.sound(o, sfx::DOROPN);
                    }
                }
            }
            self.attach(n, Mover::Door(d));
        }
        started
    }

    /// Does the player have a key of this color (0 blue, 1 yellow, 2 red)? If not, says so.
    fn check_key(&mut self, m: usize, color: usize, what: &str) -> bool {
        let n = self.mo[m].player;
        if n < 0 {
            return false;
        }
        let p = &self.players[n as usize];
        if p.cards[color] || p.cards[color + 3] {
            return true;
        }
        let t = self.text(&format!("need {} key for {what}", ["blue", "yellow", "red"][color]));
        self.players[n as usize].message = Some(t);
        self.sound(Org::None, sfx::OOF);
        false
    }

    fn do_locked_door(&mut self, l: usize, m: usize, ty: i32) -> bool {
        let color = match self.lines[l].special {
            99 | 133 => 0,
            134 | 135 => 2,
            _ => 1,
        };
        self.check_key(m, color, "switch") && self.do_door(self.lines[l].tag, ty)
    }

    fn direct_door(&mut self, l: usize, m: usize) {
        let sp = self.lines[l].special;
        let color = match sp {
            26 | 32 => Some(0),
            27 | 34 => Some(1),
            28 | 33 => Some(2),
            _ => None,
        };
        if let Some(c) = color {
            if !self.check_key(m, c, "door") {
                return;
            }
        }
        let s = self.lines[l].back;
        if self.lines[l].side[1] == NONE || s == NONE {
            fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let a = self.sectors[s].mover;
        if a != NONE && matches!(sp, 1 | 26 | 27 | 28 | 117) {
            let player = self.mo[m].player >= 0;
            let v = match &mut self.movers[a].m {
                Mover::Door(d) => &mut d.direction,
                Mover::Plat(p) => &mut p.wait,
                Mover::Ceiling(c) => &mut c.speed,
                Mover::Floor(f) => &mut f.newspecial,
                _ => return,
            };
            if *v == -1 {
                *v = 1;
            } else if player {
                *v = -1;
            }
            return;
        }
        let fast = sp == 117 || sp == 118;
        self.sound(Org::Sector(s), if fast { sfx::BDOPN } else { sfx::DOROPN });
        let ty = match sp {
            31..=34 => D_OPEN,
            117 => D_BLAZE_RAISE,
            118 => D_BLAZE_OPEN,
            _ => D_NORMAL,
        };
        if matches!(sp, 31..=34 | 118) {
            self.lines[l].special = 0;
        }
        let top = self.lowest_ceiling(s) - 4 * FU;
        self.attach(s, Mover::Door(Door { ty, sector: s, top, speed: if fast { 8 * FU } else { 2 * FU }, direction: 1, wait: 150, count: 0 }));
    }

    // ---- floors (§6) ----

    fn floor_turn(&mut self, i: usize, f: &mut Floor) {
        let r = self.move_plane(f.sector, f.speed, f.dest, f.crush, false, f.direction);
        let o = Org::Sector(f.sector);
        if self.leveltime & 7 == 0 {
            self.sound(o, sfx::STNMOV);
        }
        if r == Res::Arrived {
            self.end_mover(i, f.sector);
            if (f.direction == 1 && f.ty == F_DONUT) || (f.direction == -1 && f.ty == F_LOWER_CHANGE) {
                self.sectors[f.sector].special = f.newspecial as i16;
                self.sectors[f.sector].floorpic = f.newflat;
            }
            self.sound(o, sfx::PSTOP);
        }
    }

    fn shortest_texture(&self, s: usize) -> i32 {
        let mut min = i32::MAX;
        for &l in &self.sectors[s].lines {
            if self.lines[l].flags & ML_TWOSIDED == 0 {
                continue;
            }
            for sd in self.lines[l].side {
                if sd != NONE && self.sides[sd].bottom >= 0 {
                    min = min.min(self.res.tex_height(self.sides[sd].bottom));
                }
            }
        }
        min
    }

    /// The search of "lower to lowest and change" with its wandering bounds (§6.2).
    fn change_from(&self, s: usize, dest: i32) -> Option<usize> {
        let all = (s..self.numsectors).flat_map(|x| self.sectors[x].lines.iter().copied());
        let mut count = self.sectors[s].lines.len();
        for (i, l) in all.enumerate() {
            if i >= count {
                break;
            }
            let ln = &self.lines[l];
            if ln.flags & ML_TWOSIDED == 0 {
                continue;
            }
            let o = if ln.front == s { ln.back } else { ln.front };
            if o == NONE {
                continue;
            }
            count = self.sectors[o].lines.len();
            if self.sectors[o].floor == dest || self.version == Version::V1_2 {
                return Some(o);
            }
        }
        None
    }

    pub fn do_floor(&mut self, tag: i16, line: usize, ty: i32) -> bool {
        let mut started = false;
        let mut k = -1i64;
        while let Some(s) = self.tagged(tag, k) {
            k = s as i64;
            if self.sectors[s].mover != NONE {
                continue;
            }
            started = true;
            let own = self.sectors[s].floor;
            let mut f = Floor { ty, sector: s, direction: 1, speed: FU, ..Default::default() };
            match ty {
                F_LOWER_HIGHEST => {
                    f.direction = -1;
                    f.dest = self.highest_floor(s);
                }
                F_LOWER_LOWEST => {
                    f.direction = -1;
                    f.dest = self.lowest_floor(s);
                }
                F_TURBO_LOWER => {
                    f.direction = -1;
                    f.speed = 4 * FU;
                    f.dest = self.highest_floor(s);
                    if f.dest != own || self.version == Version::V1_2 {
                        f.dest += 8 * FU;
                    }
                }
                F_RAISE_CEILING | F_RAISE_CRUSH => {
                    f.crush = (ty == F_RAISE_CRUSH) as i32;
                    f.dest = self.lowest_ceiling(s).min(self.sectors[s].ceil);
                    if ty == F_RAISE_CRUSH {
                        f.dest -= 8 * FU;
                    }
                }
                F_RAISE_TURBO => {
                    f.speed = 4 * FU;
                    f.dest = self.next_floor(s);
                }
                F_RAISE_NEXT => f.dest = self.next_floor(s),
                F_RAISE_24 => f.dest = own + 24 * FU,
                F_RAISE_512 => f.dest = own + 512 * FU,
                F_RAISE_24_CHANGE => {
                    f.dest = own + 24 * FU;
                    let m = self.lines[line].front;
                    self.sectors[s].floorpic = self.sectors[m].floorpic;
                    self.sectors[s].special = self.sectors[m].special;
                }
                F_RAISE_TEXTURE => f.dest = own.wrapping_add(self.shortest_texture(s)),
                F_LOWER_CHANGE => {
                    f.direction = -1;
                    f.dest = self.lowest_floor(s);
                    f.newflat = self.sectors[s].floorpic;
                    if let Some(o) = self.change_from(s, f.dest) {
                        f.newflat = self.sectors[o].floorpic;
                        f.newspecial = self.sectors[o].special as i32;
                    }
                }
                _ => {}
            }
            self.attach(s, Mover::Floor(f));
        }
        started
    }

    fn do_stairs(&mut self, tag: i16, fast: bool) -> bool {
        let (speed, size) = if fast { (4 * FU, 16 * FU) } else { (FU / 4, 8 * FU) };
        let mut started = false;
        let mut k = -1i64;
        while let Some(first) = self.tagged(tag, k) {
            k = first as i64;
            if self.sectors[first].mover != NONE {
                continue;
            }
            started = true;
            let mut s = first;
            let mut height = self.sectors[s].floor + size;
            let flat = self.sectors[s].floorpic;
            let step = |s, dest| Mover::Floor(Floor { ty: 0, crush: 10, sector: s, direction: 1, speed, dest, ..Default::default() });
            self.attach(s, step(s, height));
            'next: loop {
                for j in 0..self.sectors[s].lines.len() {
                    let l = &self.lines[self.sectors[s].lines[j]];
                    if l.flags & ML_TWOSIDED == 0 || l.front != s || l.back == NONE {
                        continue;
                    }
                    let b = l.back;
                    if self.sectors[b].floorpic != flat {
                        continue;
                    }
                    height += size;
                    if self.sectors[b].mover != NONE {
                        continue;
                    }
                    s = b;
                    self.attach(s, step(s, height));
                    continue 'next;
                }
                break;
            }
            k = s as i64;
        }
        started
    }

    fn do_donut(&mut self, tag: i16) -> bool {
        let mut started = false;
        let mut k = -1i64;
        while let Some(hole) = self.tagged(tag, k) {
            k = hole as i64;
            if self.sectors[hole].mover != NONE {
                continue;
            }
            started = true;
            let Some(ring) = self.sectors[hole].lines.first().and_then(|&l| self.neighbor(l, hole)) else { break };
            let Some(&l) = self.sectors[ring].lines.iter().find(|&&l| self.lines[l].back != hole) else { continue };
            let model = self.lines[l].back;
            let (dest, flat) = if model == NONE { (0, 22) } else { (self.sectors[model].floor, self.sectors[model].floorpic) };
            self.attach(ring, Mover::Floor(Floor { ty: F_DONUT, sector: ring, direction: 1, speed: FU / 2, dest, newflat: flat, ..Default::default() }));
            self.attach(hole, Mover::Floor(Floor { ty: 0, sector: hole, direction: -1, speed: FU / 2, dest, ..Default::default() }));
        }
        started
    }

    // ---- ceilings (§7) ----

    fn ceiling_turn(&mut self, i: usize, c: &mut Ceiling) {
        if c.direction == 0 {
            return;
        }
        let o = Org::Sector(c.sector);
        let up = c.direction > 0;
        let r = if up {
            self.move_plane(c.sector, c.speed, c.top, 0, true, 1)
        } else {
            self.move_plane(c.sector, c.speed, c.bottom, c.crush, true, -1)
        };
        if self.leveltime & 7 == 0 && c.ty != C_SILENT {
            self.sound(o, sfx::STNMOV);
        }
        if r == Res::Arrived {
            match (up, c.ty) {
                (true, C_RAISE_HIGHEST) | (false, C_LOWER_FLOOR | C_LOWER_CRUSH) => {
                    if let Some(p) = self.activeceilings.iter().position(|&x| x == i) {
                        self.activeceilings[p] = NONE;
                        self.end_mover(i, c.sector);
                    }
                }
                (true, C_CRUSHER | C_FAST_CRUSHER | C_SILENT) => {
                    if c.ty == C_SILENT {
                        self.sound(o, sfx::PSTOP);
                    }
                    c.direction = -1;
                }
                (false, C_CRUSHER | C_FAST_CRUSHER | C_SILENT) => {
                    if c.ty == C_SILENT {
                        self.sound(o, sfx::PSTOP);
                    }
                    if c.ty != C_FAST_CRUSHER {
                        c.speed = FU;
                    }
                    c.direction = 1;
                }
                _ => {}
            }
        } else if r == Res::Blocked && !up && matches!(c.ty, C_CRUSHER | C_SILENT | C_LOWER_CRUSH) {
            c.speed = FU / 8;
        }
    }

    fn do_ceiling(&mut self, tag: i16, ty: i32) -> bool {
        if ty >= C_CRUSHER {
            for i in self.activeceilings {
                if i == NONE {
                    continue;
                }
                if let Mover::Ceiling(c) = &mut self.movers[i].m {
                    if c.tag == tag as i32 && c.direction == 0 {
                        c.direction = c.olddirection;
                    }
                }
            }
        }
        let mut started = false;
        let mut k = -1i64;
        while let Some(s) = self.tagged(tag, k) {
            k = s as i64;
            if self.sectors[s].mover != NONE {
                continue;
            }
            started = true;
            let (fl, ceil) = (self.sectors[s].floor, self.sectors[s].ceil);
            let mut c = Ceiling { ty, sector: s, bottom: 0, top: 0, speed: FU, crush: 0, direction: -1, tag: tag as i32, olddirection: 0 };
            match ty {
                C_LOWER_FLOOR => c.bottom = fl,
                C_RAISE_HIGHEST => {
                    c.top = self.highest_ceiling(s);
                    c.direction = 1;
                }
                C_LOWER_CRUSH => c.bottom = fl + 8 * FU,
                _ => {
                    c.crush = 1;
                    c.top = ceil;
                    c.bottom = fl + 8 * FU;
                    if ty == C_FAST_CRUSHER {
                        c.speed = 2 * FU;
                    }
                }
            }
            let i = self.attach(s, Mover::Ceiling(c));
            self.list_ceiling(i);
        }
        started
    }
    pub fn list_ceiling(&mut self, i: usize) {
        if let Some(p) = self.activeceilings.iter().position(|&x| x == NONE) {
            self.activeceilings[p] = i;
        }
    }
    fn pause_ceilings(&mut self, tag: i16) {
        for i in self.activeceilings {
            if i == NONE {
                continue;
            }
            if let Mover::Ceiling(c) = &mut self.movers[i].m {
                if c.tag == tag as i32 && c.direction != 0 {
                    c.olddirection = c.direction;
                    c.direction = 0;
                }
            }
        }
    }

    // ---- lifts (§8) ----

    fn plat_turn(&mut self, i: usize, p: &mut Plat) {
        let o = Org::Sector(p.sector);
        match p.status {
            0 => {
                let r = self.move_plane(p.sector, p.speed, p.high, p.crush, false, 1);
                if (p.ty == P_RAISE_CHANGE || p.ty == P_RAISE_NEXT) && self.leveltime & 7 == 0 {
                    self.sound(o, sfx::STNMOV);
                }
                if r == Res::Blocked && p.crush == 0 {
                    p.count = p.wait;
                    p.status = 1;
                    self.sound(o, sfx::PSTART);
                } else if r == Res::Arrived {
                    p.count = p.wait;
                    p.status = 2;
                    self.sound(o, sfx::PSTOP);
                    if p.ty != P_PERPETUAL && !(p.ty == P_RAISE_NEXT && self.version == Version::V1_2) {
                        self.end_mover(i, p.sector);
                        if let Some(q) = self.activeplats.iter().position(|&x| x == i) {
                            self.activeplats[q] = NONE;
                        }
                    }
                }
            }
            1 => {
                if self.move_plane(p.sector, p.speed, p.low, 0, false, -1) == Res::Arrived {
                    p.count = p.wait;
                    p.status = 2;
                    self.sound(o, sfx::PSTOP);
                }
            }
            2 => {
                p.count = p.count.wrapping_sub(1);
                if p.count == 0 {
                    p.status = if self.sectors[p.sector].floor == p.low { 0 } else { 1 };
                    self.sound(o, sfx::PSTART);
                }
            }
            _ => {}
        }
    }

    fn do_plat(&mut self, line: usize, ty: i32, amount: i32) -> bool {
        let tag = self.lines[line].tag;
        if ty == P_PERPETUAL {
            for i in self.activeplats {
                if i == NONE {
                    continue;
                }
                if let Mover::Plat(p) = &mut self.movers[i].m {
                    if p.tag == tag as i32 && p.status == 3 {
                        p.status = p.oldstatus;
                    }
                }
            }
        }
        let front = self.lines[line].front;
        let mut started = false;
        let mut k = -1i64;
        while let Some(s) = self.tagged(tag, k) {
            k = s as i64;
            if self.sectors[s].mover != NONE {
                continue;
            }
            started = true;
            let o = Org::Sector(s);
            let own = self.sectors[s].floor;
            let mut p = Plat { sector: s, speed: FU, low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, crush: 0, tag: tag as i32, ty };
            match ty {
                P_RAISE_NEXT | P_RAISE_CHANGE => {
                    p.speed = FU / 2;
                    self.sectors[s].floorpic = self.sectors[front].floorpic;
                    if ty == P_RAISE_NEXT {
                        p.high = self.next_floor(s);
                        self.sectors[s].special = 0;
                    } else {
                        p.high = own + amount * FU;
                    }
                    self.sound(o, sfx::STNMOV);
                }
                P_DOWN_UP | P_BLAZE => {
                    p.speed = if ty == P_BLAZE { 8 * FU } else { 4 * FU };
                    p.low = self.lowest_floor(s);
                    p.high = own;
                    p.wait = 105;
                    p.status = 1;
                    self.sound(o, sfx::PSTART);
                }
                _ => {
                    p.low = self.lowest_floor(s);
                    p.high = self.highest_floor(s).max(own);
                    p.wait = 105;
                    p.status = self.rnd() & 1;
                    self.sound(o, sfx::PSTART);
                }
            }
            let i = self.attach(s, Mover::Plat(p));
            self.list_plat(i);
        }
        started
    }
    pub fn list_plat(&mut self, i: usize) {
        match self.activeplats.iter().position(|&x| x == NONE) {
            Some(q) => self.activeplats[q] = i,
            None => fatal("P_AddActivePlat: no more plats!"),
        }
    }
    fn pause_plats(&mut self, tag: i16) {
        for i in self.activeplats {
            if i == NONE {
                continue;
            }
            if let Mover::Plat(p) = &mut self.movers[i].m {
                if p.tag == tag as i32 && p.status != 3 {
                    p.oldstatus = p.status;
                    p.status = 3;
                }
            }
        }
    }

    // ---- lights of lines (§4.5) ----

    fn light_to(&mut self, tag: i16, mut value: i32) {
        for s in 0..self.numsectors {
            if self.sectors[s].tag == tag {
                if value == 0 {
                    value = self.neighbors(s).map(|n| n.light as i32).fold(0, i32::max);
                }
                self.sectors[s].light = value as i16;
            }
        }
    }
    fn light_darkest(&mut self, tag: i16) {
        for s in 0..self.numsectors {
            if self.sectors[s].tag == tag {
                self.sectors[s].light = self.darkest(s) as i16;
            }
        }
    }
    fn spawn_strobe(&mut self, s: usize, darktime: i32, in_step: bool) {
        let max = self.sectors[s].light as i32;
        let mut min = self.darkest(s);
        if min == max {
            min = 0;
        }
        self.sectors[s].special = 0;
        let count = if in_step { 1 } else { (self.rnd() & 7) + 1 };
        self.add_mover(Mover::Strobe(Strobe { sector: s, count, min, max, darktime, brighttime: 5 }));
    }
    fn start_strobes(&mut self, tag: i16) {
        for s in 0..self.numsectors {
            if self.sectors[s].tag == tag && self.sectors[s].mover == NONE {
                self.spawn_strobe(s, 35, false);
            }
        }
    }

    // ---- teleport (§9) ----

    fn do_teleport(&mut self, line: usize, side: usize, m: usize) {
        if self.mo[m].flags & MF_MISSILE != 0 || side == 1 {
            return;
        }
        let tag = self.lines[line].tag;
        for s in 0..self.numsectors {
            if self.sectors[s].tag != tag {
                continue;
            }
            let d = self.thinkers.iter().find_map(|t| match t {
                Thinker::Mobj(i) if !self.mo[*i].removed && self.mo[*i].ty == mt::TELEPORT_DESTINATION && self.mo[*i].sector == s => Some(*i),
                _ => None,
            });
            if let Some(d) = d {
                let (x, y, a) = (self.mo[d].x, self.mo[d].y, self.mo[d].angle);
                self.arrive(m, x, y, a);
                return;
            }
        }
    }

    /// Steps 2 to 7 of §9.
    pub fn arrive(&mut self, m: usize, x: i32, y: i32, angle: u32) -> bool {
        let (ox, oy, oz) = (self.mo[m].x, self.mo[m].y, self.mo[m].z);
        if !self.teleport_move(m, x, y) {
            return false;
        }
        if self.version != Version::Final {
            self.mo[m].z = self.mo[m].floorz;
        }
        let z = self.mo[m].z;
        let n = self.mo[m].player;
        if n >= 0 {
            let p = &mut self.players[n as usize];
            p.viewz = z + p.viewheight;
            self.ev.teleported[n as usize] += 1;
        }
        let f = self.spawn_mobj(ox, oy, oz, mt::TELEPORT_FOG);
        self.sound(Org::Mobj(f), sfx::TELEPT);
        let f = self.spawn_mobj(x + 20 * cos(angle), y + 20 * sin(angle), z, mt::TELEPORT_FOG);
        self.sound(Org::Mobj(f), sfx::TELEPT);
        let o = &mut self.mo[m];
        if n >= 0 {
            o.reactiontime = 18;
        }
        o.angle = angle;
        o.momx = 0;
        o.momy = 0;
        o.momz = 0;
        true
    }

    // ---- exits ----

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.pending = Pending::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.doom2() && self.wad.find("MAP31").is_none());
        self.pending = Pending::Completed;
    }

    // ---- switches (§10) ----

    fn change_switch(&mut self, line: usize, again: bool) {
        if !again {
            self.lines[line].special = 0;
        }
        let sd = self.lines[line].side[0];
        let (top, mid, bottom) = (self.sides[sd].top, self.sides[sd].mid, self.sides[sd].bottom);
        for i in 0..self.res.switches.len() {
            let t = self.res.switches[i];
            let wher = if t == top {
                0
            } else if t == mid {
                1
            } else if t == bottom {
                2
            } else {
                continue;
            };
            let o = if self.buttons[0].timer != 0 { Org::Sector(self.buttons[0].sector) } else { Org::None };
            self.sound(o, sfx::SWTCHN);
            let other = self.res.switches[i ^ 1];
            self.set_wall(sd, wher, other);
            if again {
                self.start_button(line, wher, t);
            }
            return;
        }
    }
    fn set_wall(&mut self, sd: usize, wher: u8, tex: i32) {
        let s = &mut self.sides[sd];
        match wher {
            0 => s.top = tex,
            1 => s.mid = tex,
            _ => s.bottom = tex,
        }
    }
    fn start_button(&mut self, line: usize, wher: u8, tex: i32) {
        if self.buttons.iter().any(|b| b.timer != 0 && b.line == line) {
            return;
        }
        let sector = self.lines[line].front;
        match self.buttons.iter_mut().find(|b| b.timer == 0) {
            Some(b) => *b = Button { line, wher, tex, timer: 35, sector },
            None => fatal("P_StartButton: no button slots left!"),
        }
    }

    // ---- crossing, using, shooting ----

    pub fn cross_special_line(&mut self, l: usize, oldside: usize, m: usize) {
        let sp = self.lines[l].special;
        let tag = self.lines[l].tag;
        if self.version == Version::V1_2 {
            if sp > 98 && sp != 104 {
                return;
            }
        } else if self.mo[m].player < 0 && matches!(self.mo[m].ty, mt::ROCKET | mt::PLASMA_SHOT | mt::BFG_SHOT | mt::IMP_SHOT | mt::CACODEMON_SHOT | mt::BARON_SHOT) {
            return;
        }
        if self.mo[m].player < 0 && !matches!(sp, 4 | 10 | 88 | 39 | 97 | 125 | 126) {
            return;
        }
        let mut once = true;
        match sp {
            2 => { self.do_door(tag, D_OPEN); }
            3 => { self.do_door(tag, D_CLOSE); }
            4 => { self.do_door(tag, D_NORMAL); }
            5 => { self.do_floor(tag, l, F_RAISE_CEILING); }
            6 => { self.do_ceiling(tag, C_FAST_CRUSHER); }
            8 => { self.do_stairs(tag, false); }
            10 => { self.do_plat(l, P_DOWN_UP, 0); }
            12 => self.light_to(tag, 0),
            13 => self.light_to(tag, 255),
            16 => { self.do_door(tag, D_CLOSE30_OPEN); }
            17 => self.start_strobes(tag),
            19 => { self.do_floor(tag, l, F_LOWER_HIGHEST); }
            22 => { self.do_plat(l, P_RAISE_NEXT, 0); }
            25 => { self.do_ceiling(tag, C_CRUSHER); }
            30 => { self.do_floor(tag, l, F_RAISE_TEXTURE); }
            35 => self.light_to(tag, 35),
            36 => { self.do_floor(tag, l, F_TURBO_LOWER); }
            37 => { self.do_floor(tag, l, F_LOWER_CHANGE); }
            38 => { self.do_floor(tag, l, F_LOWER_LOWEST); }
            39 => self.do_teleport(l, oldside, m),
            40 => { self.do_ceiling(tag, C_RAISE_HIGHEST); }
            44 => { self.do_ceiling(tag, C_LOWER_CRUSH); }
            53 => { self.do_plat(l, P_PERPETUAL, 0); }
            54 => self.pause_plats(tag),
            56 => { self.do_floor(tag, l, F_RAISE_CRUSH); }
            57 => self.pause_ceilings(tag),
            58 => { self.do_floor(tag, l, F_RAISE_24); }
            59 => { self.do_floor(tag, l, F_RAISE_24_CHANGE); }
            100 => { self.do_stairs(tag, true); }
            104 => self.light_darkest(tag),
            108 => { self.do_door(tag, D_BLAZE_RAISE); }
            109 => { self.do_door(tag, D_BLAZE_OPEN); }
            110 => { self.do_door(tag, D_BLAZE_CLOSE); }
            119 => { self.do_floor(tag, l, F_RAISE_NEXT); }
            121 => { self.do_plat(l, P_BLAZE, 0); }
            125 => {
                if self.mo[m].player >= 0 {
                    return;
                }
                self.do_teleport(l, oldside, m);
            }
            130 => { self.do_floor(tag, l, F_RAISE_TURBO); }
            141 => { self.do_ceiling(tag, C_SILENT); }
            _ => once = false,
        }
        if once {
            self.lines[l].special = 0;
            return;
        }
        match sp {
            52 => self.exit_level(),
            72 => { self.do_ceiling(tag, C_LOWER_CRUSH); }
            73 => { self.do_ceiling(tag, C_CRUSHER); }
            74 => self.pause_ceilings(tag),
            75 => { self.do_door(tag, D_CLOSE); }
            76 => { self.do_door(tag, D_CLOSE30_OPEN); }
            77 => { self.do_ceiling(tag, C_FAST_CRUSHER); }
            79 => self.light_to(tag, 35),
            80 => self.light_to(tag, 0),
            81 => self.light_to(tag, 255),
            82 => { self.do_floor(tag, l, F_LOWER_LOWEST); }
            83 => { self.do_floor(tag, l, F_LOWER_HIGHEST); }
            84 => { self.do_floor(tag, l, F_LOWER_CHANGE); }
            86 => { self.do_door(tag, D_OPEN); }
            87 => { self.do_plat(l, P_PERPETUAL, 0); }
            88 => { self.do_plat(l, P_DOWN_UP, 0); }
            89 => self.pause_plats(tag),
            90 => { self.do_door(tag, D_NORMAL); }
            91 => { self.do_floor(tag, l, F_RAISE_CEILING); }
            92 => { self.do_floor(tag, l, F_RAISE_24); }
            93 => { self.do_floor(tag, l, F_RAISE_24_CHANGE); }
            94 => { self.do_floor(tag, l, F_RAISE_CRUSH); }
            95 => { self.do_plat(l, P_RAISE_NEXT, 0); }
            96 => { self.do_floor(tag, l, F_RAISE_TEXTURE); }
            97 => self.do_teleport(l, oldside, m),
            98 => { self.do_floor(tag, l, F_TURBO_LOWER); }
            105 => { self.do_door(tag, D_BLAZE_RAISE); }
            106 => { self.do_door(tag, D_BLAZE_OPEN); }
            107 => { self.do_door(tag, D_BLAZE_CLOSE); }
            120 => { self.do_plat(l, P_BLAZE, 0); }
            124 => self.secret_exit_level(),
            126 if self.mo[m].player < 0 => self.do_teleport(l, oldside, m),
            128 => { self.do_floor(tag, l, F_RAISE_NEXT); }
            129 => { self.do_floor(tag, l, F_RAISE_TURBO); }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, m: usize, l: usize, side: usize) -> bool {
        let sp = self.lines[l].special;
        let tag = self.lines[l].tag;
        if side != 0 {
            return sp == 124;
        }
        if self.mo[m].player < 0 && (self.lines[l].flags & ML_SECRET != 0 || !matches!(sp, 1 | 32 | 33 | 34)) {
            return false;
        }
        match sp {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
                self.direct_door(l, m);
                return true;
            }
            11 => {
                self.change_switch(l, false);
                self.exit_level();
                return true;
            }
            51 => {
                self.change_switch(l, false);
                self.secret_exit_level();
                return true;
            }
            138 | 139 => {
                self.light_to(tag, if sp == 138 { 255 } else { 35 });
                self.change_switch(l, true);
                return true;
            }
            _ => {}
        }
        // (started, can be repeated)
        let (started, again) = match sp {
            7 => (self.do_stairs(tag, false), false),
            9 => (self.do_donut(tag), false),
            14 => (self.do_plat(l, P_RAISE_CHANGE, 32), false),
            15 => (self.do_plat(l, P_RAISE_CHANGE, 24), false),
            18 => (self.do_floor(tag, l, F_RAISE_NEXT), false),
            20 => (self.do_plat(l, P_RAISE_NEXT, 0), false),
            21 => (self.do_plat(l, P_DOWN_UP, 0), false),
            23 => (self.do_floor(tag, l, F_LOWER_LOWEST), false),
            29 => (self.do_door(tag, D_NORMAL), false),
            41 => (self.do_ceiling(tag, C_LOWER_FLOOR), false),
            49 => (self.do_ceiling(tag, C_CRUSHER), false),
            50 => (self.do_door(tag, D_CLOSE), false),
            55 => (self.do_floor(tag, l, F_RAISE_CRUSH), false),
            71 => (self.do_floor(tag, l, F_TURBO_LOWER), false),
            101 => (self.do_floor(tag, l, F_RAISE_CEILING), false),
            102 => (self.do_floor(tag, l, F_LOWER_HIGHEST), false),
            103 => (self.do_door(tag, D_OPEN), false),
            111 => (self.do_door(tag, D_BLAZE_RAISE), false),
            112 => (self.do_door(tag, D_BLAZE_OPEN), false),
            113 => (self.do_door(tag, D_BLAZE_CLOSE), false),
            122 => (self.do_plat(l, P_BLAZE, 0), false),
            127 => (self.do_stairs(tag, true), false),
            131 => (self.do_floor(tag, l, F_RAISE_TURBO), false),
            133 | 135 | 137 => (self.do_locked_door(l, m, D_BLAZE_OPEN), false),
            140 => (self.do_floor(tag, l, F_RAISE_512), false),
            42 => (self.do_door(tag, D_CLOSE), true),
            43 => (self.do_ceiling(tag, C_LOWER_FLOOR), true),
            45 => (self.do_floor(tag, l, F_LOWER_HIGHEST), true),
            60 => (self.do_floor(tag, l, F_LOWER_LOWEST), true),
            61 => (self.do_door(tag, D_OPEN), true),
            62 => (self.do_plat(l, P_DOWN_UP, 1), true),
            63 => (self.do_door(tag, D_NORMAL), true),
            64 => (self.do_floor(tag, l, F_RAISE_CEILING), true),
            65 => (self.do_floor(tag, l, F_RAISE_CRUSH), true),
            66 => (self.do_plat(l, P_RAISE_CHANGE, 24), true),
            67 => (self.do_plat(l, P_RAISE_CHANGE, 32), true),
            68 => (self.do_plat(l, P_RAISE_NEXT, 0), true),
            69 => (self.do_floor(tag, l, F_RAISE_NEXT), true),
            70 => (self.do_floor(tag, l, F_TURBO_LOWER), true),
            99 | 134 | 136 => (self.do_locked_door(l, m, D_BLAZE_OPEN), true),
            114 => (self.do_door(tag, D_BLAZE_RAISE), true),
            115 => (self.do_door(tag, D_BLAZE_OPEN), true),
            116 => (self.do_door(tag, D_BLAZE_CLOSE), true),
            123 => (self.do_plat(l, P_BLAZE, 0), true),
            132 => (self.do_floor(tag, l, F_RAISE_TURBO), true),
            _ => (false, false),
        };
        if started {
            self.change_switch(l, again);
        }
        true
    }

    pub fn shoot_special_line(&mut self, m: usize, l: usize) {
        let sp = self.lines[l].special;
        let tag = self.lines[l].tag;
        if self.mo[m].player < 0 && sp != 46 {
            return;
        }
        match sp {
            24 => {
                self.do_floor(tag, l, F_RAISE_CEILING);
                self.change_switch(l, false);
            }
            46 => {
                self.do_door(tag, D_OPEN);
                self.change_switch(l, true);
            }
            47 => {
                self.do_plat(l, P_RAISE_NEXT, 0);
                self.change_switch(l, false);
            }
            _ => {}
        }
    }

    // ---- sector specials (§3.2) ----

    pub fn player_in_special_sector(&mut self, n: usize) {
        let m = self.players[n].mo;
        let s = self.mo[m].sector;
        if self.mo[m].z != self.sectors[s].floor {
            return;
        }
        let suit = self.players[n].powers[PW_SUIT] != 0;
        let due = self.leveltime & 31 == 0;
        match self.sectors[s].special {
            5 if !suit && due => self.damage_mobj(m, NONE, NONE, 10),
            7 if !suit && due => self.damage_mobj(m, NONE, NONE, 5),
            5 | 7 => {}
            4 | 16 => {
                if (!suit || self.rnd() < 5) && due {
                    self.damage_mobj(m, NONE, NONE, 20);
                }
            }
            9 => {
                self.players[n].secrets += 1;
                self.sectors[s].special = 0;
            }
            11 => {
                self.players[n].cheats &= !CF_GODMODE;
                if due {
                    self.damage_mobj(m, NONE, NONE, 20);
                }
                if self.players[n].health <= 10 {
                    self.exit_level();
                }
            }
            x => fatal(&format!("P_PlayerInSpecialSector: unknown special {x}")),
        }
    }

    // ---- start of a level (§12) and end of a tic ----

    pub fn spawn_specials(&mut self) {
        self.timer = if self.deathmatch != 0 && self.timelimit > 0 { self.timelimit * 60 * 35 } else { 0 };
        self.activeceilings = [NONE; 30];
        self.activeplats = [NONE; 30];
        self.buttons = [Button::default(); 16];
        for s in 0..self.numsectors {
            let light = self.sectors[s].light as i32;
            match self.sectors[s].special {
                1 => {
                    self.sectors[s].special = 0;
                    let min = self.darkest(s);
                    let count = (self.rnd() & 64) + 1;
                    self.add_mover(Mover::Flash(Flash { sector: s, count, max: light, min, maxtime: 64, mintime: 7 }));
                }
                2 => self.spawn_strobe(s, 15, false),
                3 => self.spawn_strobe(s, 35, false),
                4 => {
                    self.spawn_strobe(s, 15, false);
                    self.sectors[s].special = 4;
                }
                8 => {
                    let min = self.darkest(s);
                    self.add_mover(Mover::Glow(Glow { sector: s, min, max: light, direction: -1 }));
                    self.sectors[s].special = 0;
                }
                9 => self.totalsecrets += 1,
                10 => {
                    self.attach(s, Mover::Door(Door { ty: D_NORMAL, sector: s, top: 0, speed: 2 * FU, direction: 0, wait: 0, count: 30 * 35 }));
                    self.sectors[s].special = 0;
                }
                12 => self.spawn_strobe(s, 35, true),
                13 => self.spawn_strobe(s, 15, true),
                14 => {
                    let top = self.lowest_ceiling(s) - 4 * FU;
                    self.attach(s, Mover::Door(Door { ty: D_RAISE_5_MIN, sector: s, top, speed: 2 * FU, direction: 2, wait: 150, count: 5 * 60 * 35 }));
                    self.sectors[s].special = 0;
                }
                17 if self.version != Version::V1_2 => {
                    let min = self.darkest(s) + 16;
                    self.sectors[s].special = 0;
                    self.add_mover(Mover::Fire(Fire { sector: s, count: 4, max: light, min }));
                }
                _ => {}
            }
        }
        self.scrollers = (0..self.lines.len()).filter(|&l| self.lines[l].special == 48).collect();
        if self.scrollers.len() > 64 {
            fatal("Too many scrolling wall linedefs (Vanilla limit is 64)");
        }
    }

    pub fn update_specials(&mut self) {
        if self.timer > 0 {
            self.timer -= 1;
            if self.timer == 0 {
                self.exit_level();
            }
        }
        for &(flat, first, _, n) in &self.res.anims {
            for p in first..first + n {
                let shown = first + (self.leveltime / 8 + p) % n;
                let t = if flat { &mut self.res.flattrans } else { &mut self.res.textrans };
                t[p as usize] = shown;
            }
        }
        for i in 0..self.scrollers.len() {
            let l = &self.lines[self.scrollers[i]];
            if l.special == 48 {
                let s = l.side[0];
                self.sides[s].xoff = self.sides[s].xoff.wrapping_add(FU);
            }
        }
        for i in 0..self.buttons.len() {
            if self.buttons[i].timer == 0 {
                continue;
            }
            self.buttons[i].timer -= 1;
            if self.buttons[i].timer == 0 {
                let b = self.buttons[i];
                self.set_wall(self.lines[b.line].side[0], b.wher, b.tex);
                self.sound(Org::Button(i), sfx::SWTCHN);
                self.buttons[i] = Button::default();
            }
        }
    }
}
