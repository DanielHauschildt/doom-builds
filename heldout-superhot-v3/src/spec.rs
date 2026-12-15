//! Line and sector specials, movers, lights, switches, teleports (spec/08).
use crate::game::Game;
use crate::math::*;
use crate::tables::*;
use crate::types::*;

const VDOORSPEED: i32 = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;
const OK: i32 = 0;
const CRUSHED: i32 = 1;
const PASTDEST: i32 = 2;

impl Game {
    // ---- utilities ---------------------------------------------------------

    fn next_sector(&self, l: usize, s: usize) -> usize {
        let l = &self.lines[l];
        if l.flags & ML_TWOSIDED == 0 {
            NIL
        } else if l.front == s {
            l.back
        } else {
            l.front
        }
    }

    fn neighbours(&self, s: usize) -> impl Iterator<Item = &Sector> + '_ {
        let sec = &self.sectors[s];
        self.linebuf[sec.firstline..sec.firstline + sec.linecount]
            .iter()
            .map(move |&l| self.next_sector(l, s))
            .filter(|&o| o != NIL)
            .map(move |o| &self.sectors[o])
    }

    fn lowest_floor(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.floorheight).fold(self.sectors[s].floorheight, i32::min)
    }
    fn highest_floor(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.floorheight).fold(-500 * FRACUNIT, i32::max)
    }
    fn lowest_ceiling(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.ceilingheight).fold(i32::MAX, i32::min)
    }
    fn highest_ceiling(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.ceilingheight).fold(0, i32::max)
    }
    fn min_light(&self, s: usize, max: i32) -> i32 {
        self.neighbours(s).map(|o| o.lightlevel).fold(max, i32::min)
    }
    fn next_highest_floor(&self, s: usize, current: i32) -> i32 {
        let mut height = current;
        let mut list: Vec<i32> = Vec::new();
        for o in self.neighbours(s) {
            if o.floorheight > height {
                if list.len() == 21 {
                    height = o.floorheight;
                } else if list.len() == 22 {
                    panic!("Sector with more than 22 adjoining sectors");
                }
                list.push(o.floorheight);
            }
        }
        match list.iter().min() {
            Some(&m) => m,
            None if self.ver < Ver::V15 => 0,
            None => current,
        }
    }
    fn sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        for i in (start + 1)..self.sectors.len() as i32 {
            if self.sectors[i as usize].tag == tag {
                return i;
            }
        }
        -1
    }

    fn add_special(&mut self, sp: Sp) -> usize {
        let i = self.sp.len();
        self.sp.push(Special { removed: false, stasis: false, sp });
        self.thinkers.push(Th::S(i));
        i
    }
    fn end_mover(&mut self, i: usize, sector: usize) {
        self.sectors[sector].specialdata = NIL;
        self.sp[i].removed = true;
    }
    fn sec_sound(&mut self, s: usize, sfx: usize) {
        self.s_start(Origin::Sector(s), sfx);
    }

    // ---- planes --------------------------------------------------------------

    fn move_plane(&mut self, s: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, dir: i32) -> i32 {
        macro_rules! h {
            () => {
                if ceiling {
                    self.sectors[s].ceilingheight
                } else {
                    self.sectors[s].floorheight
                }
            };
        }
        macro_rules! set {
            ($v:expr) => {
                if ceiling {
                    self.sectors[s].ceilingheight = $v
                } else {
                    self.sectors[s].floorheight = $v
                }
            };
        }
        let last = h!();
        let past = if dir == -1 { last - speed < dest } else if dir == 1 { last + speed > dest } else { return OK };
        if past {
            set!(dest);
            if self.p_change_sector(s, crush) {
                set!(last);
                self.p_change_sector(s, crush);
            }
            return PASTDEST;
        }
        set!(last + speed * dir);
        if self.p_change_sector(s, crush) {
            if ceiling && dir == 1 {
                return OK; // a rising ceiling is never "crushed"
            }
            if crush == 1 && (ceiling || dir == 1) {
                return CRUSHED; // keeps the new height
            }
            set!(last);
            self.p_change_sector(s, crush);
            return CRUSHED;
        }
        OK
    }

    pub fn run_special(&mut self, i: usize) {
        match self.sp[i].sp {
            Sp::Door(d) => self.t_vertical_door(i, d),
            Sp::Floor(f) => self.t_move_floor(i, f),
            Sp::Ceiling(c) => self.t_move_ceiling(i, c),
            Sp::Plat(p) => self.t_plat_raise(i, p),
            Sp::Flash(mut l) => {
                l.count -= 1;
                if l.count == 0 {
                    let r = self.p_random();
                    let ll = &mut self.sectors[l.sector].lightlevel;
                    if *ll == l.maxlight {
                        *ll = l.minlight;
                        l.count = (r & l.b) + 1;
                    } else {
                        *ll = l.maxlight;
                        l.count = (r & l.a) + 1;
                    }
                }
                self.sp[i].sp = Sp::Flash(l);
            }
            Sp::Strobe(mut l) => {
                l.count -= 1;
                if l.count == 0 {
                    let ll = &mut self.sectors[l.sector].lightlevel;
                    if *ll == l.minlight {
                        *ll = l.maxlight;
                        l.count = l.b;
                    } else {
                        *ll = l.minlight;
                        l.count = l.a;
                    }
                }
                self.sp[i].sp = Sp::Strobe(l);
            }
            Sp::Glow(mut l) => {
                let ll = &mut self.sectors[l.sector].lightlevel;
                if l.b == -1 {
                    *ll -= 8;
                    if *ll <= l.minlight {
                        *ll += 8;
                        l.b = 1;
                    }
                } else if l.b == 1 {
                    *ll += 8;
                    if *ll >= l.maxlight {
                        *ll -= 8;
                        l.b = -1;
                    }
                }
                self.sp[i].sp = Sp::Glow(l);
            }
            Sp::Flicker(mut l) => {
                l.count -= 1;
                if l.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let ll = &mut self.sectors[l.sector].lightlevel;
                    *ll = if *ll - amount < l.minlight { l.minlight } else { l.maxlight - amount };
                    l.count = 4;
                }
                self.sp[i].sp = Sp::Flicker(l);
            }
        }
    }

    // ---- doors -----------------------------------------------------------------

    fn t_vertical_door(&mut self, i: usize, mut d: Door) {
        let s = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.typ {
                        D_BLAZERAISE => {
                            d.direction = -1;
                            self.sec_sound(s, sfx_bdcls);
                        }
                        D_NORMAL => {
                            d.direction = -1;
                            self.sec_sound(s, sfx_dorcls);
                        }
                        D_CLOSE30 => {
                            d.direction = 1;
                            self.sec_sound(s, sfx_doropn);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.typ == D_RAISEIN5 {
                    d.direction = 1;
                    d.typ = D_NORMAL;
                    self.sec_sound(s, sfx_doropn);
                }
            }
            -1 => {
                let fh = self.sectors[s].floorheight;
                let res = self.move_plane(s, d.speed, fh, 0, true, -1);
                if res == PASTDEST {
                    match d.typ {
                        D_BLAZERAISE | D_BLAZECLOSE => {
                            self.end_mover(i, s);
                            self.sec_sound(s, sfx_bdcls);
                        }
                        D_NORMAL | D_CLOSE => self.end_mover(i, s),
                        D_CLOSE30 => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == CRUSHED && d.typ != D_BLAZECLOSE && d.typ != D_CLOSE {
                    d.direction = 1;
                    self.sec_sound(s, sfx_doropn);
                }
            }
            1 => {
                let res = self.move_plane(s, d.speed, d.topheight, 0, true, 1);
                if res == PASTDEST {
                    match d.typ {
                        D_BLAZERAISE | D_NORMAL => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        D_CLOSE30 | D_BLAZEOPEN | D_OPEN => self.end_mover(i, s),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.sp[i].sp = Sp::Door(d);
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, typ: i32) {
        self.ev_do_door(tag, typ);
    }

    fn ev_do_door(&mut self, tag: i32, typ: i32) -> bool {
        let mut rtn = false;
        let mut n = -1;
        loop {
            n = self.sector_from_tag(tag, n);
            if n < 0 {
                return rtn;
            }
            let s = n as usize;
            if self.sectors[s].specialdata != NIL {
                continue;
            }
            rtn = true;
            let mut d = Door { typ, sector: s, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
            let ch = self.sectors[s].ceilingheight;
            d.topheight = if typ == D_CLOSE30 { ch } else { self.lowest_ceiling(s) - 4 * FRACUNIT };
            let blaze = matches!(typ, D_BLAZECLOSE | D_BLAZERAISE | D_BLAZEOPEN);
            if blaze {
                d.speed = VDOORSPEED * 4;
            }
            let i = self.add_special(Sp::Door(d));
            self.sectors[s].specialdata = i;
            if matches!(typ, D_BLAZECLOSE | D_CLOSE | D_CLOSE30) {
                d.direction = -1;
                self.sec_sound(s, if blaze { sfx_bdcls } else { sfx_dorcls });
            } else if typ != D_RAISEIN5 {
                d.direction = 1;
                if d.topheight != ch {
                    self.sec_sound(s, if blaze { sfx_bdopn } else { sfx_doropn });
                }
            }
            self.sp[i].sp = Sp::Door(d);
        }
    }

    fn key_check(&mut self, pn: usize, card: usize, msg: &str) -> bool {
        let c = &self.players[pn].cards;
        if c[card] || c[card + 3] {
            return true;
        }
        self.msg(pn, msg);
        self.s_start(Origin::None, sfx_oof);
        false
    }

    fn ev_do_locked_door(&mut self, l: usize, typ: i32, m: usize) -> bool {
        let pn = self.mo[m].player;
        if pn == NIL {
            return false;
        }
        let ok = match self.lines[l].special {
            99 | 133 => self.key_check(pn, 0, "PD_BLUEO"),
            134 | 135 => self.key_check(pn, 2, "PD_REDO"),
            136 | 137 => self.key_check(pn, 1, "PD_YELLOWO"),
            _ => true,
        };
        ok && self.ev_do_door(self.lines[l].tag, typ)
    }

    fn ev_vertical_door(&mut self, l: usize, m: usize) {
        let pn = self.mo[m].player;
        let special = self.lines[l].special;
        let lock = match special {
            26 | 32 => Some((0, "PD_BLUEK")),
            27 | 34 => Some((1, "PD_YELLOWK")),
            28 | 33 => Some((2, "PD_REDK")),
            _ => None,
        };
        if let Some((card, msg)) = lock {
            if pn == NIL || !self.key_check(pn, card, msg) {
                return;
            }
        }
        let s = self.sides[self.lines[l].sidenum[1] as usize].sector;
        let sd = self.sectors[s].specialdata;
        if sd != NIL && matches!(special, 1 | 26 | 27 | 28 | 117) {
            // the field aliasing of the 32-bit layout is spec/08 quirk 14
            let dir = match &mut self.sp[sd].sp {
                Sp::Door(d) => &mut d.direction,
                Sp::Ceiling(c) => &mut c.speed,
                Sp::Floor(f) => &mut f.newspecial,
                Sp::Plat(p) => &mut p.wait,
                _ => return,
            };
            if *dir == -1 {
                *dir = 1;
            } else if pn != NIL {
                *dir = -1;
            }
            return;
        }
        self.sec_sound(s, if special == 117 || special == 118 { sfx_bdopn } else { sfx_doropn });
        let mut d = Door { sector: s, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            31..=34 => {
                d.typ = D_OPEN;
                self.lines[l].special = 0;
            }
            117 => {
                d.typ = D_BLAZERAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.typ = D_BLAZEOPEN;
                d.speed = VDOORSPEED * 4;
                self.lines[l].special = 0;
            }
            _ => d.typ = D_NORMAL,
        }
        d.topheight = self.lowest_ceiling(s) - 4 * FRACUNIT;
        self.sectors[s].specialdata = self.add_special(Sp::Door(d));
    }

    // ---- floors -------------------------------------------------------------------

    fn t_move_floor(&mut self, i: usize, f: Floor) {
        let s = f.sector;
        let res = self.move_plane(s, f.speed, f.dest, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.sec_sound(s, sfx_stnmov);
        }
        if res == PASTDEST {
            if (f.direction == 1 && f.typ == F_DONUTRAISE) || (f.direction == -1 && f.typ == F_LOWERANDCHANGE) {
                self.sectors[s].special = f.newspecial;
                self.sectors[s].floorpic = f.texture;
            }
            self.end_mover(i, s);
            if self.ver > Ver::V12 {
                self.sec_sound(s, sfx_pstop);
            }
        }
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, typ: i32) {
        self.ev_do_floor(tag, NIL, typ);
    }

    fn ev_do_floor(&mut self, tag: i32, line: usize, typ: i32) -> bool {
        let mut rtn = false;
        let mut n = -1;
        loop {
            n = self.sector_from_tag(tag, n);
            if n < 0 {
                return rtn;
            }
            let s = n as usize;
            if self.sectors[s].specialdata != NIL {
                continue;
            }
            rtn = true;
            let fh = self.sectors[s].floorheight;
            let mut f = Floor { typ, sector: s, direction: 1, speed: FRACUNIT, ..Default::default() };
            match typ {
                F_LOWER => {
                    f.direction = -1;
                    f.dest = self.highest_floor(s);
                }
                F_LOWERTOLOWEST => {
                    f.direction = -1;
                    f.dest = self.lowest_floor(s);
                }
                F_TURBOLOWER => {
                    f.direction = -1;
                    f.speed = FRACUNIT * 4;
                    f.dest = self.highest_floor(s);
                    if self.ver <= Ver::V12 || f.dest != fh {
                        f.dest += 8 * FRACUNIT;
                    }
                }
                F_RAISE | F_RAISECRUSH => {
                    f.dest = self.lowest_ceiling(s).min(self.sectors[s].ceilingheight);
                    if typ == F_RAISECRUSH {
                        f.crush = 1;
                        f.dest -= 8 * FRACUNIT;
                    }
                }
                F_RAISETURBO | F_RAISETONEAREST => {
                    if typ == F_RAISETURBO {
                        f.speed = FRACUNIT * 4;
                    }
                    f.dest = self.next_highest_floor(s, fh);
                }
                F_RAISE24 => f.dest = fh + 24 * FRACUNIT,
                F_RAISE512 => f.dest = fh + 512 * FRACUNIT,
                F_RAISE24CHANGE => {
                    f.dest = fh + 24 * FRACUNIT;
                    let fs = self.lines[line].front;
                    self.sectors[s].floorpic = self.sectors[fs].floorpic;
                    self.sectors[s].special = self.sectors[fs].special;
                }
                F_RAISETOTEXTURE => {
                    let mut min = i32::MAX;
                    let sec = &self.sectors[s];
                    for &l in &self.linebuf[sec.firstline..sec.firstline + sec.linecount] {
                        let l = &self.lines[l];
                        if l.flags & ML_TWOSIDED != 0 {
                            for sd in l.sidenum {
                                let bt = self.sides[sd as usize].bottomtexture;
                                if bt >= 0 {
                                    min = min.min(self.gfx.textures[bt as usize].height << 16);
                                }
                            }
                        }
                    }
                    f.dest = fh + min;
                }
                F_LOWERANDCHANGE => {
                    f.direction = -1;
                    f.dest = self.lowest_floor(s);
                    f.texture = self.sectors[s].floorpic;
                    let first = self.sectors[s].firstline;
                    let mut sec = s; // reassigned inside the loop, like the original
                    let mut i = 0;
                    while i < self.sectors[sec].linecount {
                        let Some(&l) = self.linebuf.get(first + i) else { break };
                        let l = &self.lines[l];
                        if l.flags & ML_TWOSIDED != 0 {
                            let s0 = self.sides[l.sidenum[0] as usize].sector;
                            sec = if s0 == s { self.sides[l.sidenum[1] as usize].sector } else { s0 };
                            if self.ver < Ver::V15 || self.sectors[sec].floorheight == f.dest {
                                f.texture = self.sectors[sec].floorpic;
                                f.newspecial = self.sectors[sec].special;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            self.sectors[s].specialdata = self.add_special(Sp::Floor(f));
        }
    }

    fn ev_build_stairs(&mut self, l: usize, turbo: bool) -> bool {
        let (speed, size) = if turbo { (FRACUNIT * 4, 16 * FRACUNIT) } else { (FRACUNIT / 4, 8 * FRACUNIT) };
        let tag = self.lines[l].tag;
        let mut rtn = false;
        let mut n = -1;
        loop {
            n = self.sector_from_tag(tag, n);
            if n < 0 {
                return rtn;
            }
            let mut s = n as usize;
            if self.sectors[s].specialdata != NIL {
                continue;
            }
            rtn = true;
            let mut height = self.sectors[s].floorheight + size;
            let step = |s, dest| {
                Sp::Floor(Floor { typ: F_LOWER, crush: 10, sector: s, direction: 1, speed, dest, ..Default::default() })
            };
            self.sectors[s].specialdata = self.add_special(step(s, height));
            let texture = self.sectors[s].floorpic;
            'steps: loop {
                let (first, cnt) = (self.sectors[s].firstline, self.sectors[s].linecount);
                for i in first..first + cnt {
                    let ld = &self.lines[self.linebuf[i]];
                    if ld.flags & ML_TWOSIDED == 0 || ld.front != s {
                        continue;
                    }
                    let t = ld.back;
                    if self.sectors[t].floorpic != texture {
                        continue;
                    }
                    height += size;
                    if self.sectors[t].specialdata != NIL {
                        continue;
                    }
                    s = t;
                    n = t as i32;
                    self.sectors[s].specialdata = self.add_special(step(s, height));
                    continue 'steps;
                }
                break;
            }
        }
    }

    fn ev_do_donut(&mut self, l: usize) -> bool {
        let tag = self.lines[l].tag;
        let mut rtn = false;
        let mut n = -1;
        loop {
            n = self.sector_from_tag(tag, n);
            if n < 0 {
                return rtn;
            }
            let s1 = n as usize;
            if self.sectors[s1].specialdata != NIL {
                continue;
            }
            rtn = true;
            if self.sectors[s1].linecount == 0 {
                continue;
            }
            let s2 = self.next_sector(self.linebuf[self.sectors[s1].firstline], s1);
            if s2 == NIL {
                continue;
            }
            let (first, cnt) = (self.sectors[s2].firstline, self.sectors[s2].linecount);
            for i in first..first + cnt {
                let s3 = self.lines[self.linebuf[i]].back;
                if s3 == s1 {
                    continue;
                }
                if s3 == NIL {
                    break; // spec/13 #23: no donut
                }
                let dest = self.sectors[s3].floorheight;
                let a = Floor {
                    typ: F_DONUTRAISE,
                    sector: s2,
                    direction: 1,
                    speed: FRACUNIT / 2,
                    texture: self.sectors[s3].floorpic,
                    dest,
                    ..Default::default()
                };
                self.sectors[s2].specialdata = self.add_special(Sp::Floor(a));
                let b = Floor {
                    typ: F_LOWER,
                    sector: s1,
                    direction: -1,
                    speed: FRACUNIT / 2,
                    dest,
                    ..Default::default()
                };
                self.sectors[s1].specialdata = self.add_special(Sp::Floor(b));
                break;
            }
        }
    }

    // ---- ceilings ----------------------------------------------------------------------

    fn t_move_ceiling(&mut self, i: usize, mut c: Ceiling) {
        let s = c.sector;
        let mut gone = false;
        match c.direction {
            1 => {
                let res = self.move_plane(s, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.typ != C_SILENTCRUSH {
                    self.sec_sound(s, sfx_stnmov);
                }
                if res == PASTDEST {
                    match c.typ {
                        C_RAISETOHIGHEST => gone = true,
                        C_SILENTCRUSH => {
                            self.sec_sound(s, sfx_pstop);
                            c.direction = -1;
                        }
                        C_FASTCRUSH | C_CRUSHANDRAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(s, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.typ != C_SILENTCRUSH {
                    self.sec_sound(s, sfx_stnmov);
                }
                if res == PASTDEST {
                    match c.typ {
                        C_SILENTCRUSH => {
                            self.sec_sound(s, sfx_pstop);
                            c.speed = FRACUNIT;
                            c.direction = 1;
                        }
                        C_CRUSHANDRAISE => {
                            c.speed = FRACUNIT;
                            c.direction = 1;
                        }
                        C_FASTCRUSH => c.direction = 1,
                        C_LOWERANDCRUSH | C_LOWERTOFLOOR => gone = true,
                        _ => {}
                    }
                } else if res == CRUSHED && matches!(c.typ, C_SILENTCRUSH | C_CRUSHANDRAISE | C_LOWERANDCRUSH) {
                    c.speed = FRACUNIT / 8;
                }
            }
            _ => {}
        }
        self.sp[i].sp = Sp::Ceiling(c);
        if gone {
            if let Some(k) = self.activeceilings.iter().position(|&a| a == i) {
                self.end_mover(i, s);
                self.activeceilings[k] = NIL;
            }
        }
    }

    fn ev_do_ceiling(&mut self, l: usize, typ: i32) -> bool {
        let tag = self.lines[l].tag;
        let crusher = matches!(typ, C_FASTCRUSH | C_SILENTCRUSH | C_CRUSHANDRAISE);
        if crusher {
            for k in 0..30 {
                let a = self.activeceilings[k];
                if a != NIL {
                    if let Sp::Ceiling(c) = &mut self.sp[a].sp {
                        if c.tag == tag && c.direction == 0 {
                            c.direction = c.olddirection;
                            self.sp[a].stasis = false;
                        }
                    }
                }
            }
        }
        let mut rtn = false;
        let mut n = -1;
        loop {
            n = self.sector_from_tag(tag, n);
            if n < 0 {
                return rtn;
            }
            let s = n as usize;
            if self.sectors[s].specialdata != NIL {
                continue;
            }
            rtn = true;
            let sec = &self.sectors[s];
            let mut c =
                Ceiling { typ, sector: s, direction: -1, speed: FRACUNIT, tag: sec.tag, ..Default::default() };
            if crusher {
                c.crush = 1;
                c.topheight = sec.ceilingheight;
            }
            match typ {
                C_RAISETOHIGHEST => {
                    c.topheight = self.highest_ceiling(s);
                    c.direction = 1;
                }
                C_LOWERTOFLOOR => c.bottomheight = sec.floorheight,
                _ => c.bottomheight = sec.floorheight + 8 * FRACUNIT,
            }
            if typ == C_FASTCRUSH {
                c.speed = FRACUNIT * 2;
            }
            let i = self.add_special(Sp::Ceiling(c));
            self.sectors[s].specialdata = i;
            if let Some(k) = self.activeceilings.iter().position(|&a| a == NIL) {
                self.activeceilings[k] = i;
            }
        }
    }

    fn ev_ceiling_crush_stop(&mut self, l: usize) {
        let tag = self.lines[l].tag;
        for k in 0..30 {
            let a = self.activeceilings[k];
            if a != NIL {
                if let Sp::Ceiling(c) = &mut self.sp[a].sp {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction;
                        c.direction = 0;
                        self.sp[a].stasis = true;
                    }
                }
            }
        }
    }

    // ---- platforms --------------------------------------------------------------------------

    fn t_plat_raise(&mut self, i: usize, mut p: Plat) {
        let s = p.sector;
        let mut gone = false;
        match p.status {
            PS_UP => {
                let res = self.move_plane(s, p.speed, p.high, p.crush, false, 1);
                if (p.typ == P_RAISECHANGE || p.typ == P_RAISENEARESTCHANGE) && self.leveltime & 7 == 0 {
                    self.sec_sound(s, sfx_stnmov);
                }
                if res == CRUSHED && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PS_DOWN;
                    self.sec_sound(s, sfx_pstart);
                } else if res == PASTDEST {
                    p.count = p.wait;
                    p.status = PS_WAITING;
                    self.sec_sound(s, sfx_pstop);
                    gone = match p.typ {
                        P_BLAZEDWUS | P_DWUS | P_RAISECHANGE => true,
                        P_RAISENEARESTCHANGE => self.ver > Ver::V12,
                        _ => false,
                    };
                }
            }
            PS_DOWN => {
                let res = self.move_plane(s, p.speed, p.low, 0, false, -1);
                if res == PASTDEST {
                    p.count = p.wait;
                    p.status = PS_WAITING;
                    self.sec_sound(s, sfx_pstop);
                }
            }
            PS_WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.sectors[s].floorheight == p.low { PS_UP } else { PS_DOWN };
                    self.sec_sound(s, sfx_pstart);
                }
            }
            _ => {}
        }
        self.sp[i].sp = Sp::Plat(p);
        if gone {
            let Some(k) = self.activeplats.iter().position(|&a| a == i) else { panic!("P_RemoveActivePlat: can't find plat!") };
            self.end_mover(i, s);
            self.activeplats[k] = NIL;
        }
    }

    fn ev_do_plat(&mut self, l: usize, typ: i32, amount: i32) -> bool {
        let tag = self.lines[l].tag;
        if typ == P_PERPETUAL {
            for k in 0..30 {
                let a = self.activeplats[k];
                if a != NIL {
                    if let Sp::Plat(p) = &mut self.sp[a].sp {
                        if p.tag == tag && p.status == PS_STASIS {
                            p.status = p.oldstatus;
                            self.sp[a].stasis = false;
                        }
                    }
                }
            }
        }
        let mut rtn = false;
        let mut n = -1;
        loop {
            n = self.sector_from_tag(tag, n);
            if n < 0 {
                return rtn;
            }
            let s = n as usize;
            if self.sectors[s].specialdata != NIL {
                continue;
            }
            rtn = true;
            let fh = self.sectors[s].floorheight;
            let mut p = Plat { sector: s, typ, tag, ..Default::default() };
            let i = self.add_special(Sp::Plat(p));
            self.sectors[s].specialdata = i;
            match typ {
                P_RAISENEARESTCHANGE | P_RAISECHANGE => {
                    p.speed = FRACUNIT / 2;
                    let fs = self.sides[self.lines[l].sidenum[0] as usize].sector;
                    self.sectors[s].floorpic = self.sectors[fs].floorpic;
                    if typ == P_RAISECHANGE {
                        p.high = fh + amount * FRACUNIT;
                    } else {
                        p.high = self.next_highest_floor(s, fh);
                        self.sectors[s].special = 0;
                    }
                    self.sec_sound(s, sfx_stnmov);
                }
                _ => {
                    p.speed = match typ {
                        P_DWUS => FRACUNIT * 4,
                        P_BLAZEDWUS => FRACUNIT * 8,
                        _ => FRACUNIT,
                    };
                    p.low = self.lowest_floor(s).min(fh);
                    p.high = fh;
                    p.wait = 35 * 3;
                    p.status = PS_DOWN;
                    if typ == P_PERPETUAL {
                        p.high = self.highest_floor(s).max(fh);
                        p.status = self.p_random() & 1;
                    }
                    self.sec_sound(s, sfx_pstart);
                }
            }
            self.sp[i].sp = Sp::Plat(p);
            let Some(k) = self.activeplats.iter().position(|&a| a == NIL) else { panic!("P_AddActivePlat: no more plats!") };
            self.activeplats[k] = i;
        }
    }

    fn ev_stop_plat(&mut self, l: usize) {
        let tag = self.lines[l].tag;
        for k in 0..30 {
            let a = self.activeplats[k];
            if a != NIL {
                if let Sp::Plat(p) = &mut self.sp[a].sp {
                    if p.status != PS_STASIS && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PS_STASIS;
                        self.sp[a].stasis = true;
                    }
                }
            }
        }
    }

    // ---- lights --------------------------------------------------------------------------------

    fn spawn_strobe(&mut self, s: usize, dark: i32, sync: bool) {
        let max = self.sectors[s].lightlevel;
        let mut min = self.min_light(s, max);
        if min == max {
            min = 0;
        }
        self.sectors[s].special = 0;
        let count = if sync { 1 } else { (self.p_random() & 7) + 1 };
        self.add_special(Sp::Strobe(Light { sector: s, count, maxlight: max, minlight: min, a: dark, b: 5 }));
    }

    fn ev_start_light_strobing(&mut self, l: usize) {
        let tag = self.lines[l].tag;
        let mut n = -1;
        loop {
            n = self.sector_from_tag(tag, n);
            if n < 0 {
                return;
            }
            if self.sectors[n as usize].specialdata == NIL {
                self.spawn_strobe(n as usize, 35, false);
            }
        }
    }

    fn ev_light_turn_on(&mut self, l: usize, bright: i32) {
        let tag = self.lines[l].tag;
        let mut bright = bright;
        for s in 0..self.sectors.len() {
            if self.sectors[s].tag == tag {
                if bright == 0 {
                    bright = self.neighbours(s).map(|o| o.lightlevel).fold(bright, i32::max);
                }
                self.sectors[s].lightlevel = bright;
            }
        }
    }

    fn ev_turn_tag_lights_off(&mut self, l: usize) {
        let tag = self.lines[l].tag;
        for s in 0..self.sectors.len() {
            if self.sectors[s].tag == tag {
                self.sectors[s].lightlevel = self.min_light(s, self.sectors[s].lightlevel);
            }
        }
    }

    // ---- switches --------------------------------------------------------------------------------

    fn p_change_switch_texture(&mut self, l: usize, again: bool) {
        if !again {
            self.lines[l].special = 0;
        }
        let sd = self.lines[l].sidenum[0] as usize;
        for i in 0..self.switchlist.len() {
            let tex = self.switchlist[i];
            let s = &mut self.sides[sd];
            let other = self.switchlist[i ^ 1];
            let wher;
            if tex == s.toptexture {
                s.toptexture = other;
                wher = 0;
            } else if tex == s.midtexture {
                s.midtexture = other;
                wher = 1;
            } else if tex == s.bottomtexture {
                s.bottomtexture = other;
                wher = 2;
            } else {
                continue;
            }
            let b0 = self.buttons[0].soundorg;
            self.s_start(if b0 == NIL { Origin::None } else { Origin::Sector(b0) }, sfx_swtchn);
            if again {
                self.p_start_button(l, wher, tex, 35);
            }
            return;
        }
    }

    fn p_start_button(&mut self, l: usize, wher: i32, btexture: i32, time: i32) {
        if self.buttons.iter().any(|b| b.btimer != 0 && b.line == l) {
            return;
        }
        let soundorg = self.lines[l].front;
        for b in &mut self.buttons {
            if b.btimer == 0 {
                *b = Button { line: l, wher, btexture, btimer: time, soundorg };
                return;
            }
        }
        panic!("P_StartButton: no button slots left!");
    }

    // ---- per-tic updates ---------------------------------------------------------------------------

    pub fn p_update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.g_exit_level();
            }
        }
        for a in &self.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + (self.leveltime / a.speed + i) % a.numpics;
                if a.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for i in 0..self.linespecials.len() {
            let l = &self.lines[self.linespecials[i]];
            if l.special == 48 {
                self.sides[l.sidenum[0] as usize].textureoffset += FRACUNIT;
            }
        }
        for i in 0..self.buttons.len() {
            let b = &mut self.buttons[i];
            if b.btimer != 0 {
                b.btimer -= 1;
                if b.btimer == 0 {
                    let b = *b;
                    let s = &mut self.sides[self.lines[b.line].sidenum[0] as usize];
                    match b.wher {
                        0 => s.toptexture = b.btexture,
                        1 => s.midtexture = b.btexture,
                        _ => s.bottomtexture = b.btexture,
                    }
                    self.s_start(Origin::Zero(i), sfx_swtchn);
                    self.buttons[i] = NO_BUTTON;
                }
            }
        }
    }

    // ---- line triggers --------------------------------------------------------------------------------

    pub fn p_cross_special_line(&mut self, l: usize, side: i32, m: usize) {
        let sp = self.lines[l].special;
        let typ = self.mo[m].typ;
        let player = self.mo[m].player != NIL;
        if self.ver <= Ver::V12 {
            if sp > 98 && sp != 104 {
                return;
            }
        } else if !player
            && matches!(typ, MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT)
        {
            return;
        }
        if !player && !matches!(sp, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
            return;
        }
        let tag = self.lines[l].tag;
        let mut once = true;
        match sp {
            2 => drop(self.ev_do_door(tag, D_OPEN)),
            3 => drop(self.ev_do_door(tag, D_CLOSE)),
            4 => drop(self.ev_do_door(tag, D_NORMAL)),
            5 => drop(self.ev_do_floor(tag, l, F_RAISE)),
            6 => drop(self.ev_do_ceiling(l, C_FASTCRUSH)),
            8 => drop(self.ev_build_stairs(l, false)),
            10 => drop(self.ev_do_plat(l, P_DWUS, 0)),
            12 => self.ev_light_turn_on(l, 0),
            13 => self.ev_light_turn_on(l, 255),
            16 => drop(self.ev_do_door(tag, D_CLOSE30)),
            17 => self.ev_start_light_strobing(l),
            19 => drop(self.ev_do_floor(tag, l, F_LOWER)),
            22 => drop(self.ev_do_plat(l, P_RAISENEARESTCHANGE, 0)),
            25 => drop(self.ev_do_ceiling(l, C_CRUSHANDRAISE)),
            30 => drop(self.ev_do_floor(tag, l, F_RAISETOTEXTURE)),
            35 => self.ev_light_turn_on(l, 35),
            36 => drop(self.ev_do_floor(tag, l, F_TURBOLOWER)),
            37 => drop(self.ev_do_floor(tag, l, F_LOWERANDCHANGE)),
            38 => drop(self.ev_do_floor(tag, l, F_LOWERTOLOWEST)),
            39 => drop(self.ev_teleport(l, side, m)),
            40 => {
                self.ev_do_ceiling(l, C_RAISETOHIGHEST);
                self.ev_do_floor(tag, l, F_LOWERTOLOWEST);
            }
            44 => drop(self.ev_do_ceiling(l, C_LOWERANDCRUSH)),
            53 => drop(self.ev_do_plat(l, P_PERPETUAL, 0)),
            54 => self.ev_stop_plat(l),
            56 => drop(self.ev_do_floor(tag, l, F_RAISECRUSH)),
            57 => self.ev_ceiling_crush_stop(l),
            58 => drop(self.ev_do_floor(tag, l, F_RAISE24)),
            59 => drop(self.ev_do_floor(tag, l, F_RAISE24CHANGE)),
            100 => drop(self.ev_build_stairs(l, true)),
            104 => self.ev_turn_tag_lights_off(l),
            108 => drop(self.ev_do_door(tag, D_BLAZERAISE)),
            109 => drop(self.ev_do_door(tag, D_BLAZEOPEN)),
            110 => drop(self.ev_do_door(tag, D_BLAZECLOSE)),
            119 => drop(self.ev_do_floor(tag, l, F_RAISETONEAREST)),
            121 => drop(self.ev_do_plat(l, P_BLAZEDWUS, 0)),
            125 => {
                if player {
                    return;
                }
                self.ev_teleport(l, side, m);
            }
            130 => drop(self.ev_do_floor(tag, l, F_RAISETURBO)),
            141 => drop(self.ev_do_ceiling(l, C_SILENTCRUSH)),
            _ => once = false,
        }
        if once {
            self.lines[l].special = 0;
            return;
        }
        match sp {
            52 => self.g_exit_level(),
            124 => self.g_secret_exit_level(),
            72 => drop(self.ev_do_ceiling(l, C_LOWERANDCRUSH)),
            73 => drop(self.ev_do_ceiling(l, C_CRUSHANDRAISE)),
            74 => self.ev_ceiling_crush_stop(l),
            75 => drop(self.ev_do_door(tag, D_CLOSE)),
            76 => drop(self.ev_do_door(tag, D_CLOSE30)),
            77 => drop(self.ev_do_ceiling(l, C_FASTCRUSH)),
            79 => self.ev_light_turn_on(l, 35),
            80 => self.ev_light_turn_on(l, 0),
            81 => self.ev_light_turn_on(l, 255),
            82 => drop(self.ev_do_floor(tag, l, F_LOWERTOLOWEST)),
            83 => drop(self.ev_do_floor(tag, l, F_LOWER)),
            84 => drop(self.ev_do_floor(tag, l, F_LOWERANDCHANGE)),
            86 => drop(self.ev_do_door(tag, D_OPEN)),
            87 => drop(self.ev_do_plat(l, P_PERPETUAL, 0)),
            88 => drop(self.ev_do_plat(l, P_DWUS, 0)),
            89 => self.ev_stop_plat(l),
            90 => drop(self.ev_do_door(tag, D_NORMAL)),
            91 => drop(self.ev_do_floor(tag, l, F_RAISE)),
            92 => drop(self.ev_do_floor(tag, l, F_RAISE24)),
            93 => drop(self.ev_do_floor(tag, l, F_RAISE24CHANGE)),
            94 => drop(self.ev_do_floor(tag, l, F_RAISECRUSH)),
            95 => drop(self.ev_do_plat(l, P_RAISENEARESTCHANGE, 0)),
            96 => drop(self.ev_do_floor(tag, l, F_RAISETOTEXTURE)),
            97 => drop(self.ev_teleport(l, side, m)),
            98 => drop(self.ev_do_floor(tag, l, F_TURBOLOWER)),
            105 => drop(self.ev_do_door(tag, D_BLAZERAISE)),
            106 => drop(self.ev_do_door(tag, D_BLAZEOPEN)),
            107 => drop(self.ev_do_door(tag, D_BLAZECLOSE)),
            120 => drop(self.ev_do_plat(l, P_BLAZEDWUS, 0)),
            126 => {
                if !player {
                    self.ev_teleport(l, side, m);
                }
            }
            128 => drop(self.ev_do_floor(tag, l, F_RAISETONEAREST)),
            129 => drop(self.ev_do_floor(tag, l, F_RAISETURBO)),
            _ => {}
        }
    }

    pub fn p_shoot_special_line(&mut self, m: usize, l: usize) {
        let sp = self.lines[l].special;
        let tag = self.lines[l].tag;
        if self.mo[m].player == NIL && sp != 46 {
            return;
        }
        match sp {
            24 => {
                self.ev_do_floor(tag, l, F_RAISE);
                self.p_change_switch_texture(l, false);
            }
            46 => {
                self.ev_do_door(tag, D_OPEN);
                self.p_change_switch_texture(l, true);
            }
            47 => {
                self.ev_do_plat(l, P_RAISENEARESTCHANGE, 0);
                self.p_change_switch_texture(l, false);
            }
            _ => {}
        }
    }

    pub fn p_use_special_line(&mut self, m: usize, l: usize, side: i32) -> bool {
        let sp = self.lines[l].special;
        let tag = self.lines[l].tag;
        if side != 0 && sp != 124 {
            return false;
        }
        if self.mo[m].player == NIL
            && (self.lines[l].flags & ML_SECRET != 0 || !matches!(sp, 1 | 32 | 33 | 34))
        {
            return false;
        }
        let mut again = false;
        let done = match sp {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
                self.ev_vertical_door(l, m);
                false
            }
            // S1
            7 => self.ev_build_stairs(l, false),
            9 => self.ev_do_donut(l),
            11 => {
                self.p_change_switch_texture(l, false);
                self.g_exit_level();
                false
            }
            51 => {
                self.p_change_switch_texture(l, false);
                self.g_secret_exit_level();
                false
            }
            14 => self.ev_do_plat(l, P_RAISECHANGE, 32),
            15 => self.ev_do_plat(l, P_RAISECHANGE, 24),
            18 => self.ev_do_floor(tag, l, F_RAISETONEAREST),
            20 => self.ev_do_plat(l, P_RAISENEARESTCHANGE, 0),
            21 => self.ev_do_plat(l, P_DWUS, 0),
            23 => self.ev_do_floor(tag, l, F_LOWERTOLOWEST),
            29 => self.ev_do_door(tag, D_NORMAL),
            41 => self.ev_do_ceiling(l, C_LOWERTOFLOOR),
            49 => self.ev_do_ceiling(l, C_CRUSHANDRAISE),
            50 => self.ev_do_door(tag, D_CLOSE),
            55 => self.ev_do_floor(tag, l, F_RAISECRUSH),
            71 => self.ev_do_floor(tag, l, F_TURBOLOWER),
            101 => self.ev_do_floor(tag, l, F_RAISE),
            102 => self.ev_do_floor(tag, l, F_LOWER),
            103 => self.ev_do_door(tag, D_OPEN),
            111 => self.ev_do_door(tag, D_BLAZERAISE),
            112 => self.ev_do_door(tag, D_BLAZEOPEN),
            113 => self.ev_do_door(tag, D_BLAZECLOSE),
            122 => self.ev_do_plat(l, P_BLAZEDWUS, 0),
            127 => self.ev_build_stairs(l, true),
            131 => self.ev_do_floor(tag, l, F_RAISETURBO),
            133 | 135 | 137 => self.ev_do_locked_door(l, D_BLAZEOPEN, m),
            140 => self.ev_do_floor(tag, l, F_RAISE512),
            // SR
            _ => {
                again = true;
                match sp {
                    42 => self.ev_do_door(tag, D_CLOSE),
                    43 => self.ev_do_ceiling(l, C_LOWERTOFLOOR),
                    45 => self.ev_do_floor(tag, l, F_LOWER),
                    60 => self.ev_do_floor(tag, l, F_LOWERTOLOWEST),
                    61 => self.ev_do_door(tag, D_OPEN),
                    62 => self.ev_do_plat(l, P_DWUS, 1),
                    63 => self.ev_do_door(tag, D_NORMAL),
                    64 => self.ev_do_floor(tag, l, F_RAISE),
                    65 => self.ev_do_floor(tag, l, F_RAISECRUSH),
                    66 => self.ev_do_plat(l, P_RAISECHANGE, 24),
                    67 => self.ev_do_plat(l, P_RAISECHANGE, 32),
                    68 => self.ev_do_plat(l, P_RAISENEARESTCHANGE, 0),
                    69 => self.ev_do_floor(tag, l, F_RAISETONEAREST),
                    70 => self.ev_do_floor(tag, l, F_TURBOLOWER),
                    114 => self.ev_do_door(tag, D_BLAZERAISE),
                    115 => self.ev_do_door(tag, D_BLAZEOPEN),
                    116 => self.ev_do_door(tag, D_BLAZECLOSE),
                    123 => self.ev_do_plat(l, P_BLAZEDWUS, 0),
                    132 => self.ev_do_floor(tag, l, F_RAISETURBO),
                    99 | 134 | 136 => self.ev_do_locked_door(l, D_BLAZEOPEN, m),
                    138 => {
                        self.ev_light_turn_on(l, 255);
                        true
                    }
                    139 => {
                        self.ev_light_turn_on(l, 35);
                        true
                    }
                    _ => false,
                }
            }
        };
        if done {
            self.p_change_switch_texture(l, again);
        }
        true
    }

    pub fn p_player_in_special_sector(&mut self, pn: usize) {
        let m = self.players[pn].mo;
        let s = self.mo_sector(m);
        if self.mo[m].z != self.sectors[s].floorheight {
            return;
        }
        let pulse = self.leveltime & 0x1f == 0;
        let suit = self.players[pn].powers[PW_IRONFEET] != 0;
        match self.sectors[s].special {
            5 => {
                if !suit && pulse {
                    self.p_damage_mobj(m, NIL, NIL, 10);
                }
            }
            7 => {
                if !suit && pulse {
                    self.p_damage_mobj(m, NIL, NIL, 5);
                }
            }
            16 | 4 => {
                if (!suit || self.p_random() < 5) && pulse {
                    self.p_damage_mobj(m, NIL, NIL, 20);
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.sectors[s].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if pulse {
                    self.p_damage_mobj(m, NIL, NIL, 20);
                }
                if self.players[pn].health <= 10 {
                    self.g_exit_level();
                }
            }
            n => panic!("P_PlayerInSpecialSector: unknown special {n}"),
        }
    }

    // ---- teleport ----------------------------------------------------------------------------------------

    fn ev_teleport(&mut self, l: usize, side: i32, m: usize) -> bool {
        if self.mo[m].flags & MF_MISSILE != 0 || side == 1 {
            return false;
        }
        let tag = self.lines[l].tag;
        for s in 0..self.sectors.len() {
            if self.sectors[s].tag != tag {
                continue;
            }
            let dest = self.thinkers.iter().find_map(|t| match *t {
                Th::M(d) if !self.mo[d].removed && self.mo[d].typ == MT_TELEPORTMAN && self.mo_sector(d) == s => Some(d),
                _ => None,
            });
            let Some(d) = dest else { continue };
            let (ox, oy, oz) = (self.mo[m].x, self.mo[m].y, self.mo[m].z);
            let (dx, dy, da) = (self.mo[d].x, self.mo[d].y, self.mo[d].angle);
            if !self.p_teleport_move(m, dx, dy) {
                return false;
            }
            if self.ver != Ver::Final {
                self.mo[m].z = self.mo[m].floorz;
            }
            let pn = self.mo[m].player;
            let z = self.mo[m].z;
            if pn != NIL {
                self.players[pn].viewz = z + self.players[pn].viewheight;
            }
            let f = self.p_spawn_mobj(ox, oy, oz, MT_TFOG);
            self.s_start(Origin::Mobj(f), sfx_telept);
            let an = (da >> 19) as usize;
            let f = self.p_spawn_mobj(dx + 20 * finecosine(an), dy + 20 * finesine(an), z, MT_TFOG);
            self.s_start(Origin::Mobj(f), sfx_telept);
            let mo = &mut self.mo[m];
            if pn != NIL {
                mo.reactiontime = 18;
            }
            mo.angle = da;
            mo.momx = 0;
            mo.momy = 0;
            mo.momz = 0;
            return true;
        }
        false
    }

    // ---- level start ----------------------------------------------------------------------------------------

    pub fn p_spawn_specials(&mut self) {
        self.level_timer = false;
        if self.deathmatch != 0 {
            if self.opts.avg {
                self.level_timer = true;
                self.level_time_count = 20 * 60 * 35;
            }
            if let Some(n) = self.opts.timer {
                self.level_timer = true;
                self.level_time_count = n * 60 * 35;
            }
        }
        for s in 0..self.sectors.len() {
            let light = self.sectors[s].lightlevel;
            match self.sectors[s].special {
                1 => {
                    self.sectors[s].special = 0;
                    let min = self.min_light(s, light);
                    let count = (self.p_random() & 64) + 1;
                    self.add_special(Sp::Flash(Light { sector: s, count, maxlight: light, minlight: min, a: 64, b: 7 }));
                }
                2 => self.spawn_strobe(s, 15, false),
                3 => self.spawn_strobe(s, 35, false),
                4 => {
                    self.spawn_strobe(s, 15, false);
                    self.sectors[s].special = 4;
                }
                8 => {
                    self.sectors[s].special = 0;
                    let min = self.min_light(s, light);
                    self.add_special(Sp::Glow(Light { sector: s, count: 0, maxlight: light, minlight: min, a: 0, b: -1 }));
                }
                9 => self.totalsecret += 1,
                10 => {
                    self.sectors[s].special = 0;
                    let d = Door { typ: D_NORMAL, sector: s, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() };
                    self.sectors[s].specialdata = self.add_special(Sp::Door(d));
                }
                12 => self.spawn_strobe(s, 35, true),
                13 => self.spawn_strobe(s, 15, true),
                14 => {
                    self.sectors[s].special = 0;
                    let d = Door {
                        typ: D_RAISEIN5,
                        sector: s,
                        direction: 2,
                        speed: VDOORSPEED,
                        topheight: self.lowest_ceiling(s) - 4 * FRACUNIT,
                        topwait: VDOORWAIT,
                        topcountdown: 5 * 60 * 35,
                    };
                    self.sectors[s].specialdata = self.add_special(Sp::Door(d));
                }
                17 if self.ver > Ver::V12 => {
                    self.sectors[s].special = 0;
                    let min = self.min_light(s, light) + 16;
                    self.add_special(Sp::Flicker(Light { sector: s, count: 4, maxlight: light, minlight: min, a: 0, b: 0 }));
                }
                _ => {}
            }
        }
        self.linespecials = (0..self.lines.len()).filter(|&l| self.lines[l].special == 48).collect();
        if self.linespecials.len() > 64 {
            panic!("Too many scrolling wall linedefs! (Vanilla limit is 64)");
        }
        self.activeceilings = [NIL; 30];
        self.activeplats = [NIL; 30];
        self.buttons = [NO_BUTTON; 16];
    }
}

pub const NO_BUTTON: Button = Button { line: NIL, wher: 0, btexture: 0, btimer: 0, soundorg: NIL };
