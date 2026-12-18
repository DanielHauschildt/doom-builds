//! Line and sector specials, switches, animations, teleports (chapter 08 §1–3, §9–12).
use super::data::{mt, sfx};
use super::defs::*;
use super::fixed::*;
use super::level::*;
use super::movers::{CeilingType as C, DoorType as D, FloorType as F, PlatType as P, FASTDARK, SLOWDARK};
use super::sound::Origin;
use super::Game;

#[derive(Clone, Copy, Debug, Default)]
pub struct Button {
    pub line: usize,
    /// 0 top, 1 middle, 2 bottom
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
    /// sector whose middle the use sound comes from
    pub sector: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

impl Game {
    fn tag_of(&self, line: usize) -> i32 {
        self.map.lines[line].tag as i32
    }

    /// Chapter 08 §1.1.
    pub fn cross_special_line(&mut self, line: usize, side: i32, thing: MobjId) {
        let special = self.map.lines[line].special as i32;
        let is_player = self.mobjs[thing].player.is_some();
        if self.gameversion == GameVersion::V1_2 {
            if special > 98 && special != 104 {
                return;
            }
        } else if !is_player {
            match self.mobjs[thing].kind {
                mt::ROCKET | mt::PLASMA_SHOT | mt::BFG_SHOT | mt::IMP_SHOT | mt::CACODEMON_SHOT | mt::BARON_SHOT => return,
                _ => {}
            }
        }
        if !is_player {
            match special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let tag = self.tag_of(line);
        let mut once = true;
        match special {
            2 => {
                self.ev_do_door_tag(tag, D::Open);
            }
            3 => {
                self.ev_do_door_tag(tag, D::Close);
            }
            4 => {
                self.ev_do_door_tag(tag, D::Normal);
            }
            5 => {
                self.ev_do_floor_tag(tag, F::RaiseFloor, Some(line));
            }
            6 => {
                self.ev_do_ceiling(tag, C::FastCrushAndRaise);
            }
            8 => {
                self.ev_build_stairs(tag, false);
            }
            10 => {
                self.ev_do_plat(line, P::DownWaitUpStay, 0);
            }
            12 => self.ev_light_turn_on(tag, 0),
            13 => self.ev_light_turn_on(tag, 255),
            16 => {
                self.ev_do_door_tag(tag, D::Close30ThenOpen);
            }
            17 => self.ev_start_light_strobing(tag),
            19 => {
                self.ev_do_floor_tag(tag, F::LowerFloor, Some(line));
            }
            22 => {
                self.ev_do_plat(line, P::RaiseToNearestAndChange, 0);
            }
            25 => {
                self.ev_do_ceiling(tag, C::CrushAndRaise);
            }
            30 => {
                self.ev_do_floor_tag(tag, F::RaiseToTexture, Some(line));
            }
            35 => self.ev_light_turn_on(tag, 35),
            36 => {
                self.ev_do_floor_tag(tag, F::TurboLower, Some(line));
            }
            37 => {
                self.ev_do_floor_tag(tag, F::LowerAndChange, Some(line));
            }
            38 => {
                self.ev_do_floor_tag(tag, F::LowerFloorToLowest, Some(line));
            }
            39 => {
                self.ev_teleport(line, side, thing);
            }
            40 => {
                self.ev_do_ceiling(tag, C::RaiseToHighest);
                self.ev_do_floor_tag(tag, F::LowerFloorToLowest, Some(line));
            }
            44 => {
                self.ev_do_ceiling(tag, C::LowerAndCrush);
            }
            52 => {
                self.exit_level();
                return;
            }
            53 => {
                self.ev_do_plat(line, P::PerpetualRaise, 0);
            }
            54 => self.ev_stop_plat(tag),
            56 => {
                self.ev_do_floor_tag(tag, F::RaiseFloorCrush, Some(line));
            }
            57 => {
                self.ev_ceiling_crush_stop(tag);
            }
            58 => {
                self.ev_do_floor_tag(tag, F::RaiseFloor24, Some(line));
            }
            59 => {
                self.ev_do_floor_tag(tag, F::RaiseFloor24AndChange, Some(line));
            }
            104 => self.ev_turn_tag_lights_off(tag),
            108 => {
                self.ev_do_door_tag(tag, D::BlazeRaise);
            }
            109 => {
                self.ev_do_door_tag(tag, D::BlazeOpen);
            }
            100 => {
                self.ev_build_stairs(tag, true);
            }
            110 => {
                self.ev_do_door_tag(tag, D::BlazeClose);
            }
            119 => {
                self.ev_do_floor_tag(tag, F::RaiseFloorToNearest, Some(line));
            }
            121 => {
                self.ev_do_plat(line, P::BlazeDwus, 0);
            }
            124 => {
                self.secret_exit_level();
                return;
            }
            125 => {
                if !is_player {
                    self.ev_teleport(line, side, thing);
                    self.map.lines[line].special = 0;
                }
                return;
            }
            130 => {
                self.ev_do_floor_tag(tag, F::RaiseFloorTurbo, Some(line));
            }
            141 => {
                self.ev_do_ceiling(tag, C::SilentCrushAndRaise);
            }
            _ => once = false,
        }
        if once {
            self.map.lines[line].special = 0;
            return;
        }
        match special {
            72 => {
                self.ev_do_ceiling(tag, C::LowerAndCrush);
            }
            73 => {
                self.ev_do_ceiling(tag, C::CrushAndRaise);
            }
            74 => {
                self.ev_ceiling_crush_stop(tag);
            }
            75 => {
                self.ev_do_door_tag(tag, D::Close);
            }
            76 => {
                self.ev_do_door_tag(tag, D::Close30ThenOpen);
            }
            77 => {
                self.ev_do_ceiling(tag, C::FastCrushAndRaise);
            }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => {
                self.ev_do_floor_tag(tag, F::LowerFloorToLowest, Some(line));
            }
            83 => {
                self.ev_do_floor_tag(tag, F::LowerFloor, Some(line));
            }
            84 => {
                self.ev_do_floor_tag(tag, F::LowerAndChange, Some(line));
            }
            86 => {
                self.ev_do_door_tag(tag, D::Open);
            }
            87 => {
                self.ev_do_plat(line, P::PerpetualRaise, 0);
            }
            88 => {
                self.ev_do_plat(line, P::DownWaitUpStay, 0);
            }
            89 => self.ev_stop_plat(tag),
            90 => {
                self.ev_do_door_tag(tag, D::Normal);
            }
            91 => {
                self.ev_do_floor_tag(tag, F::RaiseFloor, Some(line));
            }
            92 => {
                self.ev_do_floor_tag(tag, F::RaiseFloor24, Some(line));
            }
            93 => {
                self.ev_do_floor_tag(tag, F::RaiseFloor24AndChange, Some(line));
            }
            94 => {
                self.ev_do_floor_tag(tag, F::RaiseFloorCrush, Some(line));
            }
            95 => {
                self.ev_do_plat(line, P::RaiseToNearestAndChange, 0);
            }
            96 => {
                self.ev_do_floor_tag(tag, F::RaiseToTexture, Some(line));
            }
            97 => {
                self.ev_teleport(line, side, thing);
            }
            98 => {
                self.ev_do_floor_tag(tag, F::TurboLower, Some(line));
            }
            105 => {
                self.ev_do_door_tag(tag, D::BlazeRaise);
            }
            106 => {
                self.ev_do_door_tag(tag, D::BlazeOpen);
            }
            107 => {
                self.ev_do_door_tag(tag, D::BlazeClose);
            }
            120 => {
                self.ev_do_plat(line, P::BlazeDwus, 0);
            }
            126 => {
                if !is_player {
                    self.ev_teleport(line, side, thing);
                }
            }
            128 => {
                self.ev_do_floor_tag(tag, F::RaiseFloorToNearest, Some(line));
            }
            129 => {
                self.ev_do_floor_tag(tag, F::RaiseFloorTurbo, Some(line));
            }
            _ => {}
        }
    }

    /// Chapter 08 §1.3.
    pub fn shoot_special_line(&mut self, thing: Option<MobjId>, line: usize) {
        let special = self.map.lines[line].special as i32;
        let is_player = thing.map(|t| self.mobjs[t].player.is_some()).unwrap_or(false);
        if !is_player && special != 46 {
            return;
        }
        let tag = self.tag_of(line);
        match special {
            24 => {
                self.ev_do_floor_tag(tag, F::RaiseFloor, Some(line));
                self.change_switch_texture(line, false);
            }
            46 => {
                self.ev_do_door_tag(tag, D::Open);
                self.change_switch_texture(line, true);
            }
            47 => {
                self.ev_do_plat(line, P::RaiseToNearestAndChange, 0);
                self.change_switch_texture(line, false);
            }
            _ => {}
        }
    }

    /// Chapter 08 §1.2. Returns whether the use succeeded.
    pub fn use_special_line(&mut self, thing: MobjId, line: usize, side: i32) -> bool {
        let special = self.map.lines[line].special as i32;
        if side != 0 {
            return special == 124;
        }
        if self.mobjs[thing].player.is_none() {
            if self.map.lines[line].flags as i32 & ML_SECRET != 0 {
                return false;
            }
            match special {
                1 | 32 | 33 | 34 => {}
                _ => return false,
            }
        }
        let tag = self.tag_of(line);
        macro_rules! sw {
            ($e:expr, $again:expr) => {
                if $e {
                    self.change_switch_texture(line, $again);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(line, thing),
            7 => sw!(self.ev_build_stairs(tag, false), false),
            9 => sw!(self.ev_do_donut(tag), false),
            11 => {
                self.change_switch_texture(line, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(line, P::RaiseAndChange, 32), false),
            15 => sw!(self.ev_do_plat(line, P::RaiseAndChange, 24), false),
            18 => sw!(self.ev_do_floor_tag(tag, F::RaiseFloorToNearest, Some(line)), false),
            20 => sw!(self.ev_do_plat(line, P::RaiseToNearestAndChange, 0), false),
            21 => sw!(self.ev_do_plat(line, P::DownWaitUpStay, 0), false),
            23 => sw!(self.ev_do_floor_tag(tag, F::LowerFloorToLowest, Some(line)), false),
            29 => sw!(self.ev_do_door_tag(tag, D::Normal), false),
            41 => sw!(self.ev_do_ceiling(tag, C::LowerToFloor), false),
            71 => sw!(self.ev_do_floor_tag(tag, F::TurboLower, Some(line)), false),
            49 => sw!(self.ev_do_ceiling(tag, C::CrushAndRaise), false),
            50 => sw!(self.ev_do_door_tag(tag, D::Close), false),
            51 => {
                self.change_switch_texture(line, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor_tag(tag, F::RaiseFloorCrush, Some(line)), false),
            101 => sw!(self.ev_do_floor_tag(tag, F::RaiseFloor, Some(line)), false),
            102 => sw!(self.ev_do_floor_tag(tag, F::LowerFloor, Some(line)), false),
            103 => sw!(self.ev_do_door_tag(tag, D::Open), false),
            111 => sw!(self.ev_do_door_tag(tag, D::BlazeRaise), false),
            112 => sw!(self.ev_do_door_tag(tag, D::BlazeOpen), false),
            113 => sw!(self.ev_do_door_tag(tag, D::BlazeClose), false),
            122 => sw!(self.ev_do_plat(line, P::BlazeDwus, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor_tag(tag, F::RaiseFloorTurbo, Some(line)), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, D::BlazeOpen, thing), false),
            140 => sw!(self.ev_do_floor_tag(tag, F::RaiseFloor512, Some(line)), false),
            42 => sw!(self.ev_do_door_tag(tag, D::Close), true),
            43 => sw!(self.ev_do_ceiling(tag, C::LowerToFloor), true),
            45 => sw!(self.ev_do_floor_tag(tag, F::LowerFloor, Some(line)), true),
            60 => sw!(self.ev_do_floor_tag(tag, F::LowerFloorToLowest, Some(line)), true),
            61 => sw!(self.ev_do_door_tag(tag, D::Open), true),
            62 => sw!(self.ev_do_plat(line, P::DownWaitUpStay, 1), true),
            63 => sw!(self.ev_do_door_tag(tag, D::Normal), true),
            64 => sw!(self.ev_do_floor_tag(tag, F::RaiseFloor, Some(line)), true),
            66 => sw!(self.ev_do_plat(line, P::RaiseAndChange, 24), true),
            67 => sw!(self.ev_do_plat(line, P::RaiseAndChange, 32), true),
            65 => sw!(self.ev_do_floor_tag(tag, F::RaiseFloorCrush, Some(line)), true),
            68 => sw!(self.ev_do_plat(line, P::RaiseToNearestAndChange, 0), true),
            69 => sw!(self.ev_do_floor_tag(tag, F::RaiseFloorToNearest, Some(line)), true),
            70 => sw!(self.ev_do_floor_tag(tag, F::TurboLower, Some(line)), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, D::BlazeOpen, thing), true),
            114 => sw!(self.ev_do_door_tag(tag, D::BlazeRaise), true),
            115 => sw!(self.ev_do_door_tag(tag, D::BlazeOpen), true),
            116 => sw!(self.ev_do_door_tag(tag, D::BlazeClose), true),
            123 => sw!(self.ev_do_plat(line, P::BlazeDwus, 0), true),
            132 => sw!(self.ev_do_floor_tag(tag, F::RaiseFloorTurbo, Some(line)), true),
            138 => {
                self.ev_light_turn_on(tag, 255);
                self.change_switch_texture(line, true);
            }
            139 => {
                self.ev_light_turn_on(tag, 35);
                self.change_switch_texture(line, true);
            }
            _ => {}
        }
        true
    }

    /// Chapter 08 §10.
    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.map.lines[line].special = 0;
        }
        let sn = self.map.lines[line].sidenum[0] as usize;
        let (top, mid, bot) = {
            let s = &self.map.sides[sn];
            (s.toptexture, s.midtexture, s.bottomtexture)
        };
        let origin = match self.buttonlist[0].btimer {
            0 => Origin::None,
            _ => match self.buttonlist[0].sector {
                Some(s) => Origin::Sector(s),
                None => Origin::None,
            },
        };
        for i in 0..self.switchlist.len() {
            let t = self.switchlist[i];
            let other = self.switchlist[i ^ 1];
            let where_ = if t == top {
                0
            } else if t == mid {
                1
            } else if t == bot {
                2
            } else {
                continue;
            };
            self.start_sound(origin, sfx::SWTCHN);
            let s = &mut self.map.sides[sn];
            match where_ {
                0 => s.toptexture = other,
                1 => s.midtexture = other,
                _ => s.bottomtexture = other,
            }
            if use_again {
                self.start_button(line, where_, t, 35);
            }
            return;
        }
    }

    fn start_button(&mut self, line: usize, where_: i32, texture: i32, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == line {
                return;
            }
        }
        let front = self.map.lines[line].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                *b = Button { line, where_, btexture: texture, btimer: time, sector: Some(front) };
                return;
            }
        }
        super::mobj::fatal_error("P_StartButton: no button slots left!".into());
    }

    /// Chapter 08 §9.
    pub fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.tag_of(line);
        for i in 0..self.map.sectors.len() {
            if self.map.sectors[i].tag as i32 != tag {
                continue;
            }
            let mut dest = None;
            for t in self.thinkers.iter() {
                if let super::Thinker::Mobj(id) = *t {
                    let m = &self.mobjs[id];
                    if m.removed || m.kind != mt::TELEPORT_DESTINATION {
                        continue;
                    }
                    if self.map.subsectors[m.subsector].sector != i {
                        continue;
                    }
                    dest = Some(id);
                    break;
                }
            }
            let Some(m) = dest else { continue };
            let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
            let (mx, my, mangle) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
            if !self.teleport_move(thing, mx, my) {
                return false;
            }
            if self.gameversion != GameVersion::Final {
                self.mobjs[thing].z = self.mobjs[thing].floorz;
            }
            if let Some(pn) = self.mobjs[thing].player {
                self.players[pn].viewz = self.mobjs[thing].z.wrapping_add(self.players[pn].viewheight);
            }
            let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TELEPORT_FOG);
            self.start_sound_mobj(fog, sfx::TELEPT);
            let an = fine(mangle);
            let z = self.mobjs[thing].z;
            let fog = self.spawn_mobj(
                mx.wrapping_add(20i32.wrapping_mul(finecosine(an))),
                my.wrapping_add(20i32.wrapping_mul(finesine(an))),
                z,
                mt::TELEPORT_FOG,
            );
            self.start_sound_mobj(fog, sfx::TELEPT);
            let t = &mut self.mobjs[thing];
            if t.player.is_some() {
                t.reactiontime = 18;
            }
            t.angle = mangle;
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
            return true;
        }
        false
    }

    /// Chapter 08 §3.2.
    pub fn player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let sec = self.mo_sector(mo);
        if self.mobjs[mo].z != self.map.sectors[sec].floorheight {
            return;
        }
        let special = self.map.sectors[sec].special;
        match special {
            5 | 7 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, if special == 5 { 10 } else { 5 });
                }
            }
            16 | 4 => {
                if (self.players[pn].powers[PW_IRONFEET] == 0 || self.rng.p_random() < 5) && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.map.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[pn].health <= 10 {
                    self.exit_level();
                }
            }
            _ => super::mobj::fatal_error(format!("P_PlayerInSpecialSector: unknown special {}", special)),
        }
    }

    /// Chapter 08 §12.
    pub fn spawn_specials(&mut self) {
        self.level_timer = false;
        if self.timelimit != 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        }
        for sec in 0..self.map.sectors.len() {
            match self.map.sectors[sec].special {
                1 => self.spawn_light_flash(sec),
                2 => self.spawn_strobe_flash(sec, FASTDARK, false),
                3 => self.spawn_strobe_flash(sec, SLOWDARK, false),
                4 => {
                    self.spawn_strobe_flash(sec, FASTDARK, false);
                    self.map.sectors[sec].special = 4;
                }
                8 => self.spawn_glowing_light(sec),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(sec),
                12 => self.spawn_strobe_flash(sec, SLOWDARK, true),
                13 => self.spawn_strobe_flash(sec, FASTDARK, true),
                14 => self.spawn_door_raise_in_5_mins(sec),
                17 => self.spawn_fire_flicker(sec),
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.map.lines.len() {
            if self.map.lines[i].special == 48 {
                if self.linespeciallist.len() >= 64 {
                    super::mobj::fatal_error("Too many scrolling wall linedefs! (Vanilla limit is 64)".into());
                }
                self.linespeciallist.push(i);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }

    /// End of each tic (chapter 08 §1 step 3).
    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.exit_level();
            }
        }
        for a in 0..self.anims.len() {
            let anim = self.anims[a].clone();
            for i in anim.basepic..anim.basepic + anim.numpics {
                let pic = anim.basepic + ((self.leveltime / anim.speed + i) % anim.numpics);
                if anim.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k];
            if self.map.lines[li].special == 48 {
                let sn = self.map.lines[li].sidenum[0] as usize;
                self.map.sides[sn].textureoffset = self.map.sides[sn].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..self.buttonlist.len() {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sn = self.map.lines[b.line].sidenum[0] as usize;
                    let s = &mut self.map.sides[sn];
                    match b.where_ {
                        0 => s.toptexture = b.btexture,
                        1 => s.midtexture = b.btexture,
                        _ => s.bottomtexture = b.btexture,
                    }
                    self.start_sound(Origin::Button(i), sfx::SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    /// Chapter 08 §10, §11.1: at program start.
    pub fn init_switches_and_anims(&mut self) {
        let episode = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Commercial => 3,
            _ => 2,
        };
        self.switchlist.clear();
        for (off, on, game) in super::data::SWITCHES.iter() {
            if *game <= episode {
                let a = self.texture_num_for_name(off);
                let b = self.texture_num_for_name(on);
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        self.anims.clear();
        for (istexture, first, last, tics) in super::data::ANIMATIONS.iter() {
            let (basepic, picnum);
            if *istexture {
                if self.check_texture_num_for_name(first) < 0 {
                    continue;
                }
                picnum = self.texture_num_for_name(last);
                basepic = self.texture_num_for_name(first);
            } else {
                if self.wad.check(first).is_none() {
                    continue;
                }
                picnum = self.flat_num_for_name(last);
                basepic = self.flat_num_for_name(first);
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                super::mobj::fatal_error(format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(Anim { istexture: *istexture, picnum, basepic, numpics, speed: *tics });
        }
    }
}
