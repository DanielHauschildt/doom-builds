//! Line and sector specials, plane movement, teleports, animations (chapter 08).
use super::*;
use super::mobj::*;
use super::doors::DoorType as D;
use super::floors::FloorType as F;
use super::ceilings::CeilingType as C;
use super::plats::PlatType as P;
use crate::data::tables::*;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum MoveResult { Ok, Crushed, PastDest }

impl Game {
    // ---- mover bookkeeping ----
    pub fn add_mover(&mut self, m: Mover) -> usize {
        let idx = self.level.movers.len();
        self.level.movers.push(Some(m));
        self.level.mover_thinker.push(self.level.thinkers.len());
        self.level.thinkers.push(Thinker::Mover(idx));
        idx
    }
    pub fn remove_mover(&mut self, idx: usize) {
        let t = self.level.mover_thinker[idx];
        self.level.thinkers[t] = Thinker::Removed;
        self.level.movers[idx] = None;
    }

    // ---- neighbors (§0.2) ----
    pub fn next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.level.m.lines[line];
        if l.flags & ML_TWOSIDED == 0 { return None; }
        if l.frontsector == sec { return l.backsector; }
        Some(l.frontsector)
    }
    fn neighbors(&self, sec: usize) -> Vec<usize> {
        self.level.m.sector_lines(sec).iter().filter_map(|&l| self.next_sector(l, sec)).collect()
    }
    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.level.m.sectors[sec].floorheight;
        for o in self.neighbors(sec) { let f = self.level.m.sectors[o].floorheight; if f < floor { floor = f; } }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for o in self.neighbors(sec) { let f = self.level.m.sectors[o].floorheight; if f > floor { floor = f; } }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut height = current;
        let mut list: Vec<Fixed> = Vec::new();
        for o in self.neighbors(sec) {
            let f = self.level.m.sectors[o].floorheight;
            if f > height {
                if list.len() == 21 { height = f; }
                else if list.len() == 22 { crate::fatal("Sector with more than 22 adjoining sectors"); }
                list.push(f);
            }
        }
        list.iter().copied().min().unwrap_or(current)
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = i32::MAX;
        for o in self.neighbors(sec) { let c = self.level.m.sectors[o].ceilingheight; if c < h { h = c; } }
        h
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for o in self.neighbors(sec) { let c = self.level.m.sectors[o].ceilingheight; if c > h { h = c; } }
        h
    }
    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for o in self.neighbors(sec) { let l = self.level.m.sectors[o].lightlevel; if l < min { min = l; } }
        min
    }
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        for i in (start + 1) as usize..self.level.m.numsectors {
            if self.level.m.sectors[i].tag == tag { return i as i32; }
        }
        -1
    }

    /// §5.1 moving a floor (0) or ceiling (1).
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, ceiling: bool, direction: i32) -> MoveResult {
        let crunch = crush != 0;
        macro_rules! h { () => { if ceiling { &mut self.level.m.sectors[sec].ceilingheight } else { &mut self.level.m.sectors[sec].floorheight } } }
        let lastpos = *h!();
        if direction == -1 {
            if lastpos.wrapping_sub(speed) < dest {
                *h!() = dest;
                if self.change_sector(sec, crunch) { *h!() = lastpos; self.change_sector(sec, crunch); }
                return MoveResult::PastDest;
            }
            *h!() = lastpos.wrapping_sub(speed);
            if self.change_sector(sec, crunch) {
                if !ceiling || crush != 1 {
                    *h!() = lastpos;
                    self.change_sector(sec, crunch);
                }
                return MoveResult::Crushed;
            }
        } else if direction == 1 {
            if lastpos.wrapping_add(speed) > dest {
                *h!() = dest;
                if self.change_sector(sec, crunch) { *h!() = lastpos; self.change_sector(sec, crunch); }
                return MoveResult::PastDest;
            }
            *h!() = lastpos.wrapping_add(speed);
            let flag = self.change_sector(sec, crunch);
            if !ceiling && flag {
                if crush == 1 { return MoveResult::Crushed; }
                *h!() = lastpos;
                self.change_sector(sec, crunch);
                return MoveResult::Crushed;
            }
        }
        MoveResult::Ok
    }

    pub fn sector_sound(&mut self, sec: usize, sfx: i32) {
        crate::sound::start_sound_at(self, crate::sound::Origin::Sector(sec), sfx);
    }

    /// §1.1 crossing a line.
    pub fn cross_special_line(&mut self, li: usize, side: i32, thing: Id) {
        let is_player = self.mo(thing).player.is_some();
        if !is_player {
            match self.mo(thing).kind {
                MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT => return,
                _ => {}
            }
            if !matches!(self.level.m.lines[li].special, 39 | 97 | 125 | 126 | 4 | 10 | 88) { return; }
        }
        let once = |g: &mut Game| g.level.m.lines[li].special = 0;
        match self.level.m.lines[li].special {
            2 => { self.ev_do_door(li, D::Open); once(self); }
            3 => { self.ev_do_door(li, D::Close); once(self); }
            4 => { self.ev_do_door(li, D::Normal); once(self); }
            5 => { self.ev_do_floor(li, F::RaiseFloor); once(self); }
            6 => { self.ev_do_ceiling(li, C::FastCrushAndRaise); once(self); }
            8 => { self.ev_build_stairs(li, false); once(self); }
            10 => { self.ev_do_plat(li, P::DownWaitUpStay, 0); once(self); }
            12 => { self.ev_light_turn_on(li, 0); once(self); }
            13 => { self.ev_light_turn_on(li, 255); once(self); }
            16 => { self.ev_do_door(li, D::Close30ThenOpen); once(self); }
            17 => { self.ev_start_light_strobing(li); once(self); }
            19 => { self.ev_do_floor(li, F::LowerFloor); once(self); }
            22 => { self.ev_do_plat(li, P::RaiseToNearestAndChange, 0); once(self); }
            25 => { self.ev_do_ceiling(li, C::CrushAndRaise); once(self); }
            30 => { self.ev_do_floor(li, F::RaiseToTexture); once(self); }
            35 => { self.ev_light_turn_on(li, 35); once(self); }
            36 => { self.ev_do_floor(li, F::TurboLower); once(self); }
            37 => { self.ev_do_floor(li, F::LowerAndChange); once(self); }
            38 => { self.ev_do_floor(li, F::LowerFloorToLowest); once(self); }
            39 => { self.ev_teleport(li, side, thing); once(self); }
            40 => { self.ev_do_ceiling(li, C::RaiseToHighest); self.ev_do_floor(li, F::LowerFloorToLowest); once(self); }
            44 => { self.ev_do_ceiling(li, C::LowerAndCrush); once(self); }
            52 => self.exit_level(),
            53 => { self.ev_do_plat(li, P::PerpetualRaise, 0); once(self); }
            54 => { self.ev_stop_plat(li); once(self); }
            56 => { self.ev_do_floor(li, F::RaiseFloorCrush); once(self); }
            57 => { self.ev_ceiling_crush_stop(li); once(self); }
            58 => { self.ev_do_floor(li, F::RaiseFloor24); once(self); }
            59 => { self.ev_do_floor(li, F::RaiseFloor24AndChange); once(self); }
            104 => { self.ev_turn_tag_lights_off(li); once(self); }
            108 => { self.ev_do_door(li, D::BlazeRaise); once(self); }
            109 => { self.ev_do_door(li, D::BlazeOpen); once(self); }
            100 => { self.ev_build_stairs(li, true); once(self); }
            110 => { self.ev_do_door(li, D::BlazeClose); once(self); }
            119 => { self.ev_do_floor(li, F::RaiseFloorToNearest); once(self); }
            121 => { self.ev_do_plat(li, P::BlazeDwus, 0); once(self); }
            124 => self.secret_exit_level(),
            125 => if !is_player { self.ev_teleport(li, side, thing); once(self); },
            130 => { self.ev_do_floor(li, F::RaiseFloorTurbo); once(self); }
            141 => { self.ev_do_ceiling(li, C::SilentCrushAndRaise); once(self); }
            72 => { self.ev_do_ceiling(li, C::LowerAndCrush); }
            73 => { self.ev_do_ceiling(li, C::CrushAndRaise); }
            74 => { self.ev_ceiling_crush_stop(li); }
            75 => { self.ev_do_door(li, D::Close); }
            76 => { self.ev_do_door(li, D::Close30ThenOpen); }
            77 => { self.ev_do_ceiling(li, C::FastCrushAndRaise); }
            79 => { self.ev_light_turn_on(li, 35); }
            80 => { self.ev_light_turn_on(li, 0); }
            81 => { self.ev_light_turn_on(li, 255); }
            82 => { self.ev_do_floor(li, F::LowerFloorToLowest); }
            83 => { self.ev_do_floor(li, F::LowerFloor); }
            84 => { self.ev_do_floor(li, F::LowerAndChange); }
            86 => { self.ev_do_door(li, D::Open); }
            87 => { self.ev_do_plat(li, P::PerpetualRaise, 0); }
            88 => { self.ev_do_plat(li, P::DownWaitUpStay, 0); }
            89 => { self.ev_stop_plat(li); }
            90 => { self.ev_do_door(li, D::Normal); }
            91 => { self.ev_do_floor(li, F::RaiseFloor); }
            92 => { self.ev_do_floor(li, F::RaiseFloor24); }
            93 => { self.ev_do_floor(li, F::RaiseFloor24AndChange); }
            94 => { self.ev_do_floor(li, F::RaiseFloorCrush); }
            95 => { self.ev_do_plat(li, P::RaiseToNearestAndChange, 0); }
            96 => { self.ev_do_floor(li, F::RaiseToTexture); }
            97 => { self.ev_teleport(li, side, thing); }
            98 => { self.ev_do_floor(li, F::TurboLower); }
            105 => { self.ev_do_door(li, D::BlazeRaise); }
            106 => { self.ev_do_door(li, D::BlazeOpen); }
            107 => { self.ev_do_door(li, D::BlazeClose); }
            120 => { self.ev_do_plat(li, P::BlazeDwus, 0); }
            126 => if !is_player { self.ev_teleport(li, side, thing); },
            128 => { self.ev_do_floor(li, F::RaiseFloorToNearest); }
            129 => { self.ev_do_floor(li, F::RaiseFloorTurbo); }
            _ => {}
        }
    }

    /// §1.2 using a line.
    pub fn use_special_line(&mut self, thing: Id, li: usize, side: i32) -> bool {
        let special = self.level.m.lines[li].special;
        if side != 0 && special != 124 { return false; }
        if self.mo(thing).player.is_none() {
            if self.level.m.lines[li].flags & ML_SECRET != 0 { return false; }
            if !matches!(special, 1 | 32 | 33 | 34) { return false; }
        }
        macro_rules! sw { ($e:expr, $again:expr) => { if $e { self.change_switch_texture(li, $again); } } }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(li, thing),
            7 => sw!(self.ev_build_stairs(li, false), false),
            9 => sw!(self.ev_do_donut(li), false),
            11 => { self.change_switch_texture(li, false); self.exit_level(); }
            14 => sw!(self.ev_do_plat(li, P::RaiseAndChange, 32), false),
            15 => sw!(self.ev_do_plat(li, P::RaiseAndChange, 24), false),
            18 => sw!(self.ev_do_floor(li, F::RaiseFloorToNearest), false),
            20 => sw!(self.ev_do_plat(li, P::RaiseToNearestAndChange, 0), false),
            21 => sw!(self.ev_do_plat(li, P::DownWaitUpStay, 0), false),
            23 => sw!(self.ev_do_floor(li, F::LowerFloorToLowest), false),
            29 => sw!(self.ev_do_door(li, D::Normal), false),
            41 => sw!(self.ev_do_ceiling(li, C::LowerToFloor), false),
            71 => sw!(self.ev_do_floor(li, F::TurboLower), false),
            49 => sw!(self.ev_do_ceiling(li, C::CrushAndRaise), false),
            50 => sw!(self.ev_do_door(li, D::Close), false),
            51 => { self.change_switch_texture(li, false); self.secret_exit_level(); }
            55 => sw!(self.ev_do_floor(li, F::RaiseFloorCrush), false),
            101 => sw!(self.ev_do_floor(li, F::RaiseFloor), false),
            102 => sw!(self.ev_do_floor(li, F::LowerFloor), false),
            103 => sw!(self.ev_do_door(li, D::Open), false),
            111 => sw!(self.ev_do_door(li, D::BlazeRaise), false),
            112 => sw!(self.ev_do_door(li, D::BlazeOpen), false),
            113 => sw!(self.ev_do_door(li, D::BlazeClose), false),
            122 => sw!(self.ev_do_plat(li, P::BlazeDwus, 0), false),
            127 => sw!(self.ev_build_stairs(li, true), false),
            131 => sw!(self.ev_do_floor(li, F::RaiseFloorTurbo), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(li, D::BlazeOpen, thing), false),
            140 => sw!(self.ev_do_floor(li, F::RaiseFloor512), false),
            42 => sw!(self.ev_do_door(li, D::Close), true),
            43 => sw!(self.ev_do_ceiling(li, C::LowerToFloor), true),
            45 => sw!(self.ev_do_floor(li, F::LowerFloor), true),
            60 => sw!(self.ev_do_floor(li, F::LowerFloorToLowest), true),
            61 => sw!(self.ev_do_door(li, D::Open), true),
            62 => sw!(self.ev_do_plat(li, P::DownWaitUpStay, 1), true),
            63 => sw!(self.ev_do_door(li, D::Normal), true),
            64 => sw!(self.ev_do_floor(li, F::RaiseFloor), true),
            66 => sw!(self.ev_do_plat(li, P::RaiseAndChange, 24), true),
            67 => sw!(self.ev_do_plat(li, P::RaiseAndChange, 32), true),
            65 => sw!(self.ev_do_floor(li, F::RaiseFloorCrush), true),
            68 => sw!(self.ev_do_plat(li, P::RaiseToNearestAndChange, 0), true),
            69 => sw!(self.ev_do_floor(li, F::RaiseFloorToNearest), true),
            70 => sw!(self.ev_do_floor(li, F::TurboLower), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(li, D::BlazeOpen, thing), true),
            114 => sw!(self.ev_do_door(li, D::BlazeRaise), true),
            115 => sw!(self.ev_do_door(li, D::BlazeOpen), true),
            116 => sw!(self.ev_do_door(li, D::BlazeClose), true),
            123 => sw!(self.ev_do_plat(li, P::BlazeDwus, 0), true),
            132 => sw!(self.ev_do_floor(li, F::RaiseFloorTurbo), true),
            138 => { self.ev_light_turn_on(li, 255); self.change_switch_texture(li, true); }
            139 => { self.ev_light_turn_on(li, 35); self.change_switch_texture(li, true); }
            _ => {}
        }
        true
    }

    /// §1.3 shooting a line.
    pub fn shoot_special_line(&mut self, thing: Id, li: usize) {
        let special = self.level.m.lines[li].special;
        if self.mo(thing).player.is_none() && special != 46 { return; }
        match special {
            24 => { self.ev_do_floor(li, F::RaiseFloor); self.change_switch_texture(li, false); }
            46 => { self.ev_do_door(li, D::Open); self.change_switch_texture(li, true); }
            47 => { self.ev_do_plat(li, P::RaiseToNearestAndChange, 0); self.change_switch_texture(li, false); }
            _ => {}
        }
    }

    /// §9 teleport.
    pub fn ev_teleport(&mut self, li: usize, side: i32, thing: Id) -> bool {
        if self.mo(thing).flags & MF_MISSILE != 0 { return false; }
        if side == 1 { return false; }
        let tag = self.level.m.lines[li].tag;
        for i in 0..self.level.m.numsectors {
            if self.level.m.sectors[i].tag != tag { continue; }
            let mut dest = None;
            for t in self.level.thinkers.iter() {
                if let Thinker::Mobj(m) = *t {
                    let mm = &self.level.mobjs[m];
                    if mm.kind == MT_TELEPORTMAN && self.level.m.subsectors[mm.subsector].sector == i { dest = Some(m); break; }
                }
            }
            let Some(m) = dest else { continue };
            let (oldx, oldy, oldz) = (self.mo(thing).x, self.mo(thing).y, self.mo(thing).z);
            let (mx, my, ma) = (self.mo(m).x, self.mo(m).y, self.mo(m).angle);
            if !self.teleport_move(thing, mx, my) { return false; }
            { let t = self.mo_mut(thing); t.z = t.floorz; }
            if let Some(p) = self.mo(thing).player {
                self.players[p].viewz = self.mo(thing).z.wrapping_add(self.players[p].viewheight);
            }
            let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TFOG);
            self.start_sound(Some(fog), SFX_TELEPT);
            let an = fine(ma);
            let z = self.mo(thing).z;
            let fog = self.spawn_mobj(mx.wrapping_add(20i32.wrapping_mul(finecosine(an))), my.wrapping_add(20i32.wrapping_mul(finesine(an))), z, MT_TFOG);
            self.start_sound(Some(fog), SFX_TELEPT);
            if let Some(p) = self.mo(thing).player {
                if let Some(pm) = self.players[p].mo { self.mo_mut(pm).reactiontime = 18; }
            }
            let t = self.mo_mut(thing);
            t.angle = ma;
            t.momx = 0; t.momy = 0; t.momz = 0;
            return true;
        }
        false
    }

    /// §12 start of a level.
    pub fn spawn_specials(&mut self) {
        self.levels_timer = false;
        if self.timelimit != 0 && self.deathmatch != 0 {
            self.levels_timer = true;
            self.levels_timecount = self.timelimit * 60 * 35;
        }
        for s in 0..self.level.m.numsectors {
            match self.level.m.sectors[s].special {
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, 15, false),
                3 => self.spawn_strobe_flash(s, 35, false),
                4 => { self.spawn_strobe_flash(s, 15, false); self.level.m.sectors[s].special = 4; }
                8 => self.spawn_glowing_light(s),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe_flash(s, 35, true),
                13 => self.spawn_strobe_flash(s, 15, true),
                14 => self.spawn_door_raise_in_5_mins(s),
                17 => self.spawn_fire_flicker(s),
                _ => {}
            }
        }
        self.level.scrollers.clear();
        for i in 0..self.level.m.lines.len() {
            if self.level.m.lines[i].special == 48 {
                if self.level.scrollers.len() >= 64 { crate::fatal("Too many scrolling wall linedefs"); }
                self.level.scrollers.push(i);
            }
        }
        self.level.activeceilings = [None; 30];
        self.level.activeplats = [None; 30];
        self.level.buttons = [Button::default(); 16];
    }

    /// End of tic (§10, §11).
    pub fn update_specials(&mut self) {
        if self.levels_timer {
            self.levels_timecount -= 1;
            if self.levels_timecount == 0 { self.exit_level(); }
        }
        for a in self.anims.clone() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((self.leveltime / a.speed + i) % a.numpics);
                if a.istexture { self.texturetranslation[i as usize] = pic; } else if i >= 0 && (i as usize) < self.flattranslation.len() { self.flattranslation[i as usize] = pic; }
            }
        }
        for k in 0..self.level.scrollers.len() {
            let li = self.level.scrollers[k];
            if self.level.m.lines[li].special == 48 {
                let s = self.level.m.lines[li].sidenum[0] as usize;
                self.level.m.sides[s].textureoffset = self.level.m.sides[s].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.level.buttons[i].btimer != 0 {
                self.level.buttons[i].btimer -= 1;
                if self.level.buttons[i].btimer == 0 {
                    let b = self.level.buttons[i];
                    let s = self.level.m.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.level.m.sides[s].toptexture = b.btexture,
                        1 => self.level.m.sides[s].midtexture = b.btexture,
                        _ => self.level.m.sides[s].bottomtexture = b.btexture,
                    }
                    crate::sound::start_sound_at(self, crate::sound::Origin::Button(i), SFX_SWTCHN);
                    self.level.buttons[i] = Button::default();
                }
            }
        }
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.gamemode == GameMode::Commercial && self.wad.check("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    /// Run a mover's turn.
    pub fn run_mover(&mut self, idx: usize) {
        let Some(m) = self.level.movers[idx].clone() else { return };
        match m {
            Mover::Door(_) => self.t_vertical_door(idx),
            Mover::Floor(_) => self.t_move_floor(idx),
            Mover::Ceiling(_) => self.t_move_ceiling(idx),
            Mover::Plat(_) => self.t_plat_raise(idx),
            Mover::Flash(_) | Mover::Strobe(_) | Mover::Glow(_) | Mover::Fire(_) => self.t_light(idx),
        }
    }
}
