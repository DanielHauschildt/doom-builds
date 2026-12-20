//! Moving floors, ceilings, doors, platforms and lights (p_floor, p_ceilng, p_doors, p_plats, p_lights).

use super::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MoveResult {
    Ok,
    Crushed,
    PastDest,
}

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const PLATWAIT: i32 = 3;
pub const PLATSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const FLOORSPEED: Fixed = FRACUNIT;
const GLOWSPEED: i32 = 8;
const STROBEBRIGHT: i32 = 5;

impl Game {
    /// T_MovePlane
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: bool, ceiling: bool, direction: i32) -> MoveResult {
        let get = |g: &Game| if ceiling { g.level.sectors[sec].ceilingheight } else { g.level.sectors[sec].floorheight };
        let set = |g: &mut Game, v: Fixed| {
            if ceiling {
                g.level.sectors[sec].ceilingheight = v
            } else {
                g.level.sectors[sec].floorheight = v
            }
        };
        let lastpos = get(self);
        if direction == -1 {
            if lastpos.wrapping_sub(speed) < dest {
                set(self, dest);
                if self.change_sector(sec, crush) {
                    set(self, lastpos);
                    self.change_sector(sec, crush);
                }
                return MoveResult::PastDest;
            }
            set(self, lastpos - speed);
            if self.change_sector(sec, crush) {
                if ceiling && crush {
                    return MoveResult::Crushed;
                }
                set(self, lastpos);
                self.change_sector(sec, crush);
                return MoveResult::Crushed;
            }
        } else if direction == 1 {
            if lastpos.wrapping_add(speed) > dest {
                set(self, dest);
                if self.change_sector(sec, crush) {
                    set(self, lastpos);
                    self.change_sector(sec, crush);
                }
                return MoveResult::PastDest;
            }
            set(self, lastpos + speed);
            let flag = self.change_sector(sec, crush);
            if flag && !ceiling {
                if crush {
                    return MoveResult::Crushed;
                }
                set(self, lastpos);
                self.change_sector(sec, crush);
                return MoveResult::Crushed;
            }
        }
        MoveResult::Ok
    }

    pub fn run_special_thinker(&mut self, id: ThinkerId) {
        let t = std::mem::replace(&mut self.thinkers[id], Thinker::Removed);
        self.cur_removed = false;
        let t = match t {
            Thinker::Ceiling(mut c) => {
                if !c.stasis {
                    self.t_move_ceiling(id, &mut c);
                }
                Thinker::Ceiling(c)
            }
            Thinker::Door(mut d) => {
                self.t_vertical_door(id, &mut d);
                Thinker::Door(d)
            }
            Thinker::Floor(mut f) => {
                self.t_move_floor(id, &mut f);
                Thinker::Floor(f)
            }
            Thinker::Plat(mut p) => {
                if !p.stasis {
                    self.t_plat_raise(id, &mut p);
                }
                Thinker::Plat(p)
            }
            Thinker::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let s = &self.level.sectors[f.sector];
                    if s.lightlevel == f.maxlight {
                        self.level.sectors[f.sector].lightlevel = f.minlight;
                        f.count = (self.p_random() & f.mintime) + 1;
                    } else {
                        self.level.sectors[f.sector].lightlevel = f.maxlight;
                        f.count = (self.p_random() & f.maxtime) + 1;
                    }
                }
                Thinker::Flash(f)
            }
            Thinker::Strobe(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.level.sectors[f.sector].lightlevel == f.minlight {
                        self.level.sectors[f.sector].lightlevel = f.maxlight;
                        f.count = f.brighttime;
                    } else {
                        self.level.sectors[f.sector].lightlevel = f.minlight;
                        f.count = f.darktime;
                    }
                }
                Thinker::Strobe(f)
            }
            Thinker::Glow(mut g) => {
                let s = &mut self.level.sectors[g.sector];
                if g.direction == -1 {
                    s.lightlevel -= GLOWSPEED;
                    if s.lightlevel <= g.minlight {
                        s.lightlevel += GLOWSPEED;
                        g.direction = 1;
                    }
                } else if g.direction == 1 {
                    s.lightlevel += GLOWSPEED;
                    if s.lightlevel >= g.maxlight {
                        s.lightlevel -= GLOWSPEED;
                        g.direction = -1;
                    }
                }
                Thinker::Glow(g)
            }
            Thinker::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let s = &mut self.level.sectors[f.sector];
                    if s.lightlevel - amount < f.minlight {
                        s.lightlevel = f.minlight;
                    } else {
                        s.lightlevel = f.maxlight - amount;
                    }
                    f.count = 4;
                }
                Thinker::Fire(f)
            }
            other => other,
        };
        if !self.cur_removed {
            self.thinkers[id] = t;
        }
        self.cur_removed = false;
    }

    fn end_special(&mut self, _id: ThinkerId, sec: usize) {
        self.level.sectors[sec].specialdata = None;
        self.cur_removed = true;
    }

    // ---------- ceilings ----------

    fn t_move_ceiling(&mut self, id: ThinkerId, c: &mut Ceiling) {
        use CeilingType::*;
        match c.direction {
            1 => {
                let res = self.move_plane(c.sector, c.speed, c.topheight, false, true, 1);
                if self.leveltime & 7 == 0 && c.kind != SilentCrushAndRaise {
                    self.sector_sound(c.sector, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.kind {
                        RaiseToHighest => self.remove_active_ceiling(id, c.sector),
                        SilentCrushAndRaise => {
                            self.sector_sound(c.sector, SFX_PSTOP);
                            c.direction = -1;
                        }
                        FastCrushAndRaise | CrushAndRaise => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.kind != SilentCrushAndRaise {
                    self.sector_sound(c.sector, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.kind {
                        SilentCrushAndRaise => {
                            self.sector_sound(c.sector, SFX_PSTOP);
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        CrushAndRaise => {
                            c.speed = CEILSPEED;
                            c.direction = 1;
                        }
                        FastCrushAndRaise => c.direction = 1,
                        LowerAndCrush | LowerToFloor => self.remove_active_ceiling(id, c.sector),
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    if matches!(c.kind, SilentCrushAndRaise | CrushAndRaise | LowerAndCrush) {
                        c.speed = CEILSPEED / 8;
                    }
                }
            }
            _ => {}
        }
    }

    fn remove_active_ceiling(&mut self, id: ThinkerId, sec: usize) {
        for a in self.activeceilings.iter_mut() {
            if *a == Some(id) {
                *a = None;
                break;
            }
        }
        self.end_special(id, sec);
    }

    fn add_active_ceiling(&mut self, id: ThinkerId) {
        if let Some(a) = self.activeceilings.iter_mut().find(|a| a.is_none()) {
            *a = Some(id);
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for a in self.activeceilings {
            if let Some(id) = a {
                if let Thinker::Ceiling(c) = &mut self.thinkers[id] {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                        c.stasis = false;
                    }
                }
            }
        }
    }

    /// EV_CeilingCrushStop
    pub fn ev_ceiling_crush_stop(&mut self, line: usize) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        for a in self.activeceilings {
            if let Some(id) = a {
                if let Thinker::Ceiling(c) = &mut self.thinkers[id] {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction;
                        c.stasis = true;
                        c.direction = 0;
                        rtn = true;
                    }
                }
            }
        }
        rtn
    }

    /// EV_DoCeiling
    pub fn ev_do_ceiling(&mut self, line: usize, kind: CeilingType) -> bool {
        use CeilingType::*;
        let tag = self.level.lines[line].tag;
        if matches!(kind, FastCrushAndRaise | SilentCrushAndRaise | CrushAndRaise) {
            self.activate_in_stasis_ceiling(tag);
        }
        let mut rtn = false;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let sec = &self.level.sectors[s];
            let mut c = Ceiling {
                kind,
                sector: s,
                bottomheight: 0,
                topheight: 0,
                speed: CEILSPEED,
                crush: false,
                direction: 0,
                tag: sec.tag,
                olddirection: 0,
                stasis: false,
            };
            match kind {
                FastCrushAndRaise => {
                    c.crush = true;
                    c.topheight = sec.ceilingheight;
                    c.bottomheight = sec.floorheight + 8 * FRACUNIT;
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                SilentCrushAndRaise | CrushAndRaise | LowerAndCrush | LowerToFloor => {
                    if matches!(kind, SilentCrushAndRaise | CrushAndRaise) {
                        c.crush = true;
                        c.topheight = sec.ceilingheight;
                    }
                    c.bottomheight = sec.floorheight;
                    if kind != LowerToFloor {
                        c.bottomheight += 8 * FRACUNIT;
                    }
                    c.direction = -1;
                }
                RaiseToHighest => {
                    c.topheight = self.find_highest_ceiling_surrounding(s);
                    c.direction = 1;
                }
            }
            let id = self.add_thinker(Thinker::Ceiling(c));
            self.level.sectors[s].specialdata = Some(id);
            self.add_active_ceiling(id);
        }
        rtn
    }

    // ---------- doors ----------

    fn t_vertical_door(&mut self, id: ThinkerId, d: &mut Door) {
        use DoorType::*;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.kind {
                        BlazeRaise => {
                            d.direction = -1;
                            self.sector_sound(d.sector, SFX_BDCLS);
                        }
                        Normal => {
                            d.direction = -1;
                            self.sector_sound(d.sector, SFX_DORCLS);
                        }
                        Close30ThenOpen => {
                            d.direction = 1;
                            self.sector_sound(d.sector, SFX_DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.kind == RaiseIn5Mins {
                    d.direction = 1;
                    d.kind = Normal;
                    self.sector_sound(d.sector, SFX_DOROPN);
                }
            }
            -1 => {
                let fh = self.level.sectors[d.sector].floorheight;
                let res = self.move_plane(d.sector, d.speed, fh, false, true, -1);
                if res == MoveResult::PastDest {
                    match d.kind {
                        BlazeRaise | BlazeClose => {
                            self.end_special(id, d.sector);
                            self.sector_sound(d.sector, SFX_BDCLS);
                        }
                        Normal | Close => self.end_special(id, d.sector),
                        Close30ThenOpen => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.kind {
                        BlazeClose | Close => {}
                        _ => {
                            d.direction = 1;
                            self.sector_sound(d.sector, SFX_DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.move_plane(d.sector, d.speed, d.topheight, false, true, 1);
                if res == MoveResult::PastDest {
                    match d.kind {
                        BlazeRaise | Normal => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        Close30ThenOpen | BlazeOpen | Open => self.end_special(id, d.sector),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// EV_DoLockedDoor
    pub fn ev_do_locked_door(&mut self, line: usize, kind: DoorType, thing: MobjId) -> bool {
        let Some(p) = self.mo(thing).player else { return false };
        let pl = &self.players[p];
        let (ok, key) = match self.level.lines[line].special {
            99 | 133 => (pl.cards[IT_BLUECARD] || pl.cards[IT_BLUESKULL], "PD_BLUEO"),
            134 | 135 => (pl.cards[IT_REDCARD] || pl.cards[IT_REDSKULL], "PD_REDO"),
            136 | 137 => (pl.cards[IT_YELLOWCARD] || pl.cards[IT_YELLOWSKULL], "PD_YELLOWO"),
            _ => (true, ""),
        };
        if !ok {
            self.players[p].message = Some(self.info.s(key).to_string());
            self.start_sound(SoundOrigin::None, SFX_OOF);
            return false;
        }
        self.ev_do_door(line, kind)
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, kind: DoorType) -> bool {
        self.do_door(tag, kind)
    }

    /// EV_DoDoor
    pub fn ev_do_door(&mut self, line: usize, kind: DoorType) -> bool {
        let tag = self.level.lines[line].tag;
        self.do_door(tag, kind)
    }

    fn do_door(&mut self, tag: i32, kind: DoorType) -> bool {
        use DoorType::*;
        let mut rtn = false;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut d = Door { kind, sector: s, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let ch = self.level.sectors[s].ceilingheight;
            match kind {
                BlazeClose => {
                    d.topheight = self.find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.sector_sound(s, SFX_BDCLS);
                }
                Close => {
                    d.topheight = self.find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
                    d.direction = -1;
                    self.sector_sound(s, SFX_DORCLS);
                }
                Close30ThenOpen => {
                    d.topheight = ch;
                    d.direction = -1;
                    self.sector_sound(s, SFX_DORCLS);
                }
                BlazeRaise | BlazeOpen => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ch {
                        self.sector_sound(s, SFX_BDOPN);
                    }
                }
                Normal | Open => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(s) - 4 * FRACUNIT;
                    if d.topheight != ch {
                        self.sector_sound(s, SFX_DOROPN);
                    }
                }
                _ => {}
            }
            let id = self.add_thinker(Thinker::Door(d));
            self.level.sectors[s].specialdata = Some(id);
        }
        rtn
    }

    /// EV_VerticalDoor
    pub fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let special = self.level.lines[line].special;
        let player = self.mo(thing).player;
        let need = match special {
            26 | 32 => Some(([IT_BLUECARD, IT_BLUESKULL], "PD_BLUEK")),
            27 | 34 => Some(([IT_YELLOWCARD, IT_YELLOWSKULL], "PD_YELLOWK")),
            28 | 33 => Some(([IT_REDCARD, IT_REDSKULL], "PD_REDK")),
            _ => None,
        };
        if let Some((cards, key)) = need {
            let Some(p) = player else { return };
            if !self.players[p].cards[cards[0]] && !self.players[p].cards[cards[1]] {
                self.players[p].message = Some(self.info.s(key).to_string());
                self.start_sound(SoundOrigin::None, SFX_OOF);
                return;
            }
        }
        let s1 = self.level.lines[line].sidenum[1];
        if s1 < 0 {
            return;
        }
        let sec = self.level.sides[s1 as usize].sector;
        if let Some(sd) = self.level.sectors[sec].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                if let Thinker::Door(d) = &mut self.thinkers[sd] {
                    if d.direction == -1 {
                        d.direction = 1;
                    } else {
                        if player.is_none() {
                            return;
                        }
                        d.direction = -1;
                    }
                }
                return;
            }
        }
        match special {
            117 | 118 => self.sector_sound(sec, SFX_BDOPN),
            _ => self.sector_sound(sec, SFX_DOROPN),
        }
        let mut d = Door { kind: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.kind = DoorType::Normal,
            31 | 32 | 33 | 34 => {
                d.kind = DoorType::Open;
                self.level.lines[line].special = 0;
            }
            117 => {
                d.kind = DoorType::BlazeRaise;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.kind = DoorType::BlazeOpen;
                self.level.lines[line].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec) - 4 * FRACUNIT;
        let id = self.add_thinker(Thinker::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
    }

    pub fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { kind: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: 0, topcountdown: 30 * 35 };
        let id = self.add_thinker(Thinker::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
        self.level.sectors[sec].special = 0;
    }

    pub fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let th = self.find_lowest_ceiling_surrounding(sec) - 4 * FRACUNIT;
        let d = Door { kind: DoorType::RaiseIn5Mins, sector: sec, topheight: th, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        let id = self.add_thinker(Thinker::Door(d));
        self.level.sectors[sec].specialdata = Some(id);
        self.level.sectors[sec].special = 0;
    }

    // ---------- platforms ----------

    fn t_plat_raise(&mut self, id: ThinkerId, p: &mut Plat) {
        use PlatType::*;
        match p.status {
            PlatStatus::Up => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, false, 1);
                if (p.kind == RaiseAndChange || p.kind == RaiseToNearestAndChange) && self.leveltime & 7 == 0 {
                    self.sector_sound(p.sector, SFX_STNMOV);
                }
                if res == MoveResult::Crushed && !p.crush {
                    p.count = p.wait;
                    p.status = PlatStatus::Down;
                    self.sector_sound(p.sector, SFX_PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PlatStatus::Waiting;
                    self.sector_sound(p.sector, SFX_PSTOP);
                    if matches!(p.kind, BlazeDWUS | DownWaitUpStay | RaiseAndChange | RaiseToNearestAndChange) {
                        self.remove_active_plat(id, p.sector);
                    }
                }
            }
            PlatStatus::Down => {
                let res = self.move_plane(p.sector, p.speed, p.low, false, false, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PlatStatus::Waiting;
                    self.sector_sound(p.sector, SFX_PSTOP);
                }
            }
            PlatStatus::Waiting => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.level.sectors[p.sector].floorheight == p.low { PlatStatus::Up } else { PlatStatus::Down };
                    self.sector_sound(p.sector, SFX_PSTART);
                }
            }
            PlatStatus::InStasis => {}
        }
    }

    fn remove_active_plat(&mut self, id: ThinkerId, sec: usize) {
        for a in self.activeplats.iter_mut() {
            if *a == Some(id) {
                *a = None;
                break;
            }
        }
        self.end_special(id, sec);
    }

    pub fn add_active_plat(&mut self, id: ThinkerId) {
        if let Some(a) = self.activeplats.iter_mut().find(|a| a.is_none()) {
            *a = Some(id);
        }
    }

    fn activate_in_stasis(&mut self, tag: i32) {
        for a in self.activeplats {
            if let Some(id) = a {
                if let Thinker::Plat(p) = &mut self.thinkers[id] {
                    if p.tag == tag && p.status == PlatStatus::InStasis {
                        p.status = p.oldstatus;
                        p.stasis = false;
                    }
                }
            }
        }
    }

    /// EV_StopPlat
    pub fn ev_stop_plat(&mut self, line: usize) {
        let tag = self.level.lines[line].tag;
        for a in self.activeplats {
            if let Some(id) = a {
                if let Thinker::Plat(p) = &mut self.thinkers[id] {
                    if p.status != PlatStatus::InStasis && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PlatStatus::InStasis;
                        p.stasis = true;
                    }
                }
            }
        }
    }

    /// EV_DoPlat
    pub fn ev_do_plat(&mut self, line: usize, kind: PlatType, amount: i32) -> bool {
        use PlatType::*;
        let tag = self.level.lines[line].tag;
        if kind == PerpetualRaise {
            self.activate_in_stasis(tag);
        }
        let mut rtn = false;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let fh = self.level.sectors[s].floorheight;
            let mut p = Plat {
                sector: s,
                speed: PLATSPEED,
                low: 0,
                high: 0,
                wait: 0,
                count: 0,
                status: PlatStatus::Up,
                oldstatus: PlatStatus::Up,
                crush: false,
                tag,
                kind,
                stasis: false,
            };
            let front_floorpic = {
                let s0 = self.level.lines[line].sidenum[0].max(0) as usize;
                self.level.sectors[self.level.sides[s0].sector].floorpic
            };
            match kind {
                RaiseToNearestAndChange => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[s].floorpic = front_floorpic;
                    p.high = self.find_next_highest_floor(s, fh);
                    p.wait = 0;
                    p.status = PlatStatus::Up;
                    self.level.sectors[s].special = 0;
                    self.sector_sound(s, SFX_STNMOV);
                }
                RaiseAndChange => {
                    p.speed = PLATSPEED / 2;
                    self.level.sectors[s].floorpic = front_floorpic;
                    p.high = fh + amount * FRACUNIT;
                    p.wait = 0;
                    p.status = PlatStatus::Up;
                    self.sector_sound(s, SFX_STNMOV);
                }
                DownWaitUpStay | BlazeDWUS => {
                    p.speed = PLATSPEED * if kind == BlazeDWUS { 8 } else { 4 };
                    p.low = self.find_lowest_floor_surrounding(s).min(fh);
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PlatStatus::Down;
                    self.sector_sound(s, SFX_PSTART);
                }
                PerpetualRaise => {
                    p.low = self.find_lowest_floor_surrounding(s).min(fh);
                    p.high = self.find_highest_floor_surrounding(s).max(fh);
                    p.wait = 35 * PLATWAIT;
                    p.status = if self.p_random() & 1 != 0 { PlatStatus::Down } else { PlatStatus::Up };
                    self.sector_sound(s, SFX_PSTART);
                }
            }
            let id = self.add_thinker(Thinker::Plat(p));
            self.level.sectors[s].specialdata = Some(id);
            self.add_active_plat(id);
        }
        rtn
    }

    // ---------- floors ----------

    fn t_move_floor(&mut self, id: ThinkerId, f: &mut FloorMove) {
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.sector_sound(f.sector, SFX_STNMOV);
        }
        if res == MoveResult::PastDest {
            self.level.sectors[f.sector].specialdata = None;
            if (f.direction == 1 && f.kind == FloorType::DonutRaise) || (f.direction == -1 && f.kind == FloorType::LowerAndChange) {
                self.level.sectors[f.sector].special = f.newspecial;
                self.level.sectors[f.sector].floorpic = f.texture;
            }
            self.end_special(id, f.sector);
            self.sector_sound(f.sector, SFX_PSTOP);
        }
    }

    pub fn ev_do_floor_tag(&mut self, tag: i32, kind: FloorType) -> bool {
        self.do_floor(tag, None, kind)
    }

    /// EV_DoFloor
    pub fn ev_do_floor(&mut self, line: usize, kind: FloorType) -> bool {
        let tag = self.level.lines[line].tag;
        self.do_floor(tag, Some(line), kind)
    }

    fn do_floor(&mut self, tag: i32, line: Option<usize>, kind: FloorType) -> bool {
        use FloorType::*;
        let mut rtn = false;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let sec = self.level.sectors[s].clone();
            let mut f = FloorMove { kind, crush: false, sector: s, direction: 1, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            match kind {
                LowerFloor => {
                    f.direction = -1;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                }
                LowerFloorToLowest => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                }
                TurboLower => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(s);
                    if f.floordestheight != sec.floorheight {
                        f.floordestheight += 8 * FRACUNIT;
                    }
                }
                RaiseFloorCrush | RaiseFloor => {
                    f.crush = kind == RaiseFloorCrush;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(s).min(sec.ceilingheight);
                    if kind == RaiseFloorCrush {
                        f.floordestheight -= 8 * FRACUNIT;
                    }
                }
                RaiseFloorTurbo => {
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(s, sec.floorheight);
                }
                RaiseFloorToNearest => f.floordestheight = self.find_next_highest_floor(s, sec.floorheight),
                RaiseFloor24 => f.floordestheight = sec.floorheight + 24 * FRACUNIT,
                RaiseFloor512 => f.floordestheight = sec.floorheight + 512 * FRACUNIT,
                RaiseFloor24AndChange => {
                    f.floordestheight = sec.floorheight + 24 * FRACUNIT;
                    if let Some(fs) = line.and_then(|l| self.level.lines[l].frontsector) {
                        let (fp, sp) = (self.level.sectors[fs].floorpic, self.level.sectors[fs].special);
                        self.level.sectors[s].floorpic = fp;
                        self.level.sectors[s].special = sp;
                    }
                }
                RaiseToTexture => {
                    let mut minsize = i32::MAX;
                    for &li in &sec.lines {
                        let l = &self.level.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            for side in 0..2 {
                                let sd = l.sidenum[side];
                                if sd < 0 {
                                    continue;
                                }
                                let bt = self.level.sides[sd as usize].bottomtexture;
                                if bt >= 0 {
                                    let h = self.texnames.texture_heights.get(bt as usize).copied().unwrap_or(0) << FRACBITS;
                                    if h < minsize {
                                        minsize = h;
                                    }
                                }
                            }
                        }
                    }
                    f.floordestheight = sec.floorheight.wrapping_add(minsize);
                }
                LowerAndChange => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(s);
                    f.texture = sec.floorpic;
                    for &li in &sec.lines {
                        let l = &self.level.lines[li];
                        if l.flags & ML_TWOSIDED == 0 || l.sidenum[1] < 0 {
                            continue;
                        }
                        let s0 = self.level.sides[l.sidenum[0] as usize].sector;
                        let other = if s0 == s { self.level.sides[l.sidenum[1] as usize].sector } else { s0 };
                        let o = &self.level.sectors[other];
                        if o.floorheight == f.floordestheight {
                            f.texture = o.floorpic;
                            f.newspecial = o.special;
                            break;
                        }
                    }
                }
                DonutRaise => {}
            }
            let id = self.add_thinker(Thinker::Floor(f));
            self.level.sectors[s].specialdata = Some(id);
        }
        rtn
    }

    /// EV_BuildStairs
    pub fn ev_build_stairs(&mut self, line: usize, turbo: bool) -> bool {
        let tag = self.level.lines[line].tag;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut rtn = false;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let mut s = secnum as usize;
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let mut height = self.level.sectors[s].floorheight + stairsize;
            let f = FloorMove { kind: FloorType::LowerFloor, crush: false, sector: s, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let id = self.add_thinker(Thinker::Floor(f));
            self.level.sectors[s].specialdata = Some(id);
            let texture = self.level.sectors[s].floorpic;
            loop {
                let mut ok = false;
                let lines = self.level.sectors[s].lines.clone();
                for li in lines {
                    let l = &self.level.lines[li];
                    if l.flags & ML_TWOSIDED == 0 {
                        continue;
                    }
                    if l.frontsector != Some(s) {
                        continue;
                    }
                    let Some(tsec) = l.backsector else { continue };
                    if self.level.sectors[tsec].floorpic != texture {
                        continue;
                    }
                    height += stairsize;
                    if self.level.sectors[tsec].specialdata.is_some() {
                        continue;
                    }
                    s = tsec;
                    secnum = tsec as i32;
                    let f = FloorMove { kind: FloorType::LowerFloor, crush: false, sector: s, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let id = self.add_thinker(Thinker::Floor(f));
                    self.level.sectors[s].specialdata = Some(id);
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

    /// EV_DoDonut
    pub fn ev_do_donut(&mut self, line: usize) -> bool {
        let tag = self.level.lines[line].tag;
        let mut rtn = false;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            let s1 = secnum as usize;
            if self.level.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let Some(&l0) = self.level.sectors[s1].lines.first() else { continue };
            let Some(s2) = self.next_sector(l0, s1) else { continue };
            let lines = self.level.sectors[s2].lines.clone();
            for li in lines {
                let l = &self.level.lines[li];
                // the original's test of the two-sided flag is always false; only the back sector counts
                if l.backsector == Some(s1) {
                    continue;
                }
                let Some(s3) = l.backsector else { continue };
                let (pic, h) = (self.level.sectors[s3].floorpic, self.level.sectors[s3].floorheight);
                let f = FloorMove { kind: FloorType::DonutRaise, crush: false, sector: s2, direction: 1, newspecial: 0, texture: pic, floordestheight: h, speed: FLOORSPEED / 2 };
                let id = self.add_thinker(Thinker::Floor(f));
                self.level.sectors[s2].specialdata = Some(id);
                let f = FloorMove { kind: FloorType::LowerFloor, crush: false, sector: s1, direction: -1, newspecial: 0, texture: 0, floordestheight: h, speed: FLOORSPEED / 2 };
                let id = self.add_thinker(Thinker::Floor(f));
                self.level.sectors[s1].specialdata = Some(id);
                break;
            }
        }
        rtn
    }

    // ---------- lights ----------

    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let ll = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, ll) + 16;
        self.add_thinker(Thinker::Fire(FireFlicker { sector: sec, count: 4, maxlight: ll, minlight }));
    }

    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let ll = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, ll);
        let count = (self.p_random() & 64) + 1;
        self.add_thinker(Thinker::Flash(LightFlash { sector: sec, count, maxlight: ll, minlight, maxtime: 64, mintime: 7 }));
    }

    pub fn spawn_strobe_flash(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let ll = self.level.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, ll);
        if minlight == ll {
            minlight = 0;
        }
        self.level.sectors[sec].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.add_thinker(Thinker::Strobe(Strobe { sector: sec, count, minlight, maxlight: ll, darktime: fast_or_slow, brighttime: STROBEBRIGHT }));
    }

    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let ll = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, ll);
        self.add_thinker(Thinker::Glow(Glow { sector: sec, minlight, maxlight: ll, direction: -1 }));
        self.level.sectors[sec].special = 0;
    }

    /// EV_StartLightStrobing
    pub fn ev_start_light_strobing(&mut self, line: usize) {
        let tag = self.level.lines[line].tag;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 {
                break;
            }
            if self.level.sectors[secnum as usize].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(secnum as usize, 35, false);
        }
    }

    /// EV_TurnTagLightsOff
    pub fn ev_turn_tag_lights_off(&mut self, line: usize) {
        let tag = self.level.lines[line].tag;
        for s in 0..self.level.sectors.len() {
            if self.level.sectors[s].tag == tag {
                let mut min = self.level.sectors[s].lightlevel;
                for &l in &self.level.sectors[s].lines {
                    if let Some(o) = self.next_sector(l, s) {
                        min = min.min(self.level.sectors[o].lightlevel);
                    }
                }
                self.level.sectors[s].lightlevel = min;
            }
        }
    }

    /// EV_LightTurnOn
    pub fn ev_light_turn_on(&mut self, line: usize, mut bright: i32) {
        let tag = self.level.lines[line].tag;
        for s in 0..self.level.sectors.len() {
            if self.level.sectors[s].tag == tag {
                if bright == 0 {
                    for &l in &self.level.sectors[s].lines {
                        if let Some(o) = self.next_sector(l, s) {
                            bright = bright.max(self.level.sectors[o].lightlevel);
                        }
                    }
                }
                self.level.sectors[s].lightlevel = bright;
            }
        }
    }
}
