//! Line and sector specials, teleports, switches, animations (chapter 08 §1-3, §9-12).

use super::data::{ANIMATIONS, SWITCHES};
use super::fixed::*;
use super::level::*;
use super::mobj::*;
use super::movers::*;
use super::*;


impl Game {
    // ---------------- startup tables ----------------

    /// Animated textures and flats (§11.1), built once when the program starts.
    pub fn init_picanims(&mut self) {
        self.anims.clear();
        for &(istex, first, last, speed) in ANIMATIONS.iter() {
            let (picnum, basepic): (i32, i32);
            if istex {
                let b = match self.tex.check_texture_str(first) {
                    Some(t) => t,
                    None => continue,
                };
                basepic = b as i32;
                picnum = match self.tex.check_texture_str(last) {
                    Some(t) => t as i32,
                    None => fatal(&format!("R_TextureNumForName: {} not found", last)),
                };
            } else {
                if self.wad.check_num(first).is_none() {
                    continue;
                }
                basepic = self.tex.flat_num(&self.wad, &super::wad::name8(first));
                picnum = self.tex.flat_num(&self.wad, &super::wad::name8(last));
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(Anim { istexture: istex, picnum, basepic, numpics, speed });
        }
    }

    /// Switch texture pairs (§10).
    pub fn init_switch_list(&mut self) {
        let episode = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
            _ => 2,
        };
        self.switchlist.clear();
        for &(off, on, game) in SWITCHES.iter() {
            if game as i32 <= episode {
                let a = match self.tex.check_texture_str(off) {
                    Some(t) => t,
                    None => fatal(&format!("R_TextureNumForName: {} not found", off)),
                };
                let b = match self.tex.check_texture_str(on) {
                    Some(t) => t,
                    None => fatal(&format!("R_TextureNumForName: {} not found", on)),
                };
                self.switchlist.push(a as i32);
                self.switchlist.push(b as i32);
            }
        }
    }

    // ---------------- crossing (§1.1) ----------------

    pub fn cross_special_line(&mut self, linenum: usize, side: i32, thing: MobjId) {
        let special = self.level.lines[linenum].special;
        let isplayer = self.mobjs[thing].player.is_some();
        if self.gameversion == GameVersion::V1_2 {
            if special > 98 && special != 104 {
                return;
            }
        } else if !isplayer {
            match self.mobjs[thing].type_ {
                mt::ROCKET | mt::PLASMA_SHOT | mt::BFG_SHOT | mt::IMP_SHOT | mt::CACODEMON_SHOT | mt::BARON_SHOT => return,
                _ => {}
            }
        }
        if !isplayer {
            match special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let tag = self.level.lines[linenum].tag;
        let once = |g: &mut Game| g.level.lines[linenum].special = 0;
        match special {
            // once
            2 => {
                self.ev_do_door(tag, Some(linenum), DoorType::Open);
                once(self);
            }
            3 => {
                self.ev_do_door(tag, Some(linenum), DoorType::Close);
                once(self);
            }
            4 => {
                self.ev_do_door(tag, Some(linenum), DoorType::Normal);
                once(self);
            }
            5 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor);
                once(self);
            }
            6 => {
                self.ev_do_ceiling(tag, CEIL_FAST_CRUSH_AND_RAISE);
                once(self);
            }
            8 => {
                self.ev_build_stairs(tag, false);
                once(self);
            }
            10 => {
                self.ev_do_plat(linenum, PLAT_DOWN_WAIT_UP_STAY, 0);
                once(self);
            }
            12 => {
                self.ev_light_turn_on(tag, 0);
                once(self);
            }
            13 => {
                self.ev_light_turn_on(tag, 255);
                once(self);
            }
            16 => {
                self.ev_do_door(tag, Some(linenum), DoorType::Close30ThenOpen);
                once(self);
            }
            17 => {
                self.ev_start_light_strobing(tag);
                once(self);
            }
            19 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::LowerFloor);
                once(self);
            }
            22 => {
                self.ev_do_plat(linenum, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
                once(self);
            }
            25 => {
                self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE);
                once(self);
            }
            30 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseToTexture);
                once(self);
            }
            35 => {
                self.ev_light_turn_on(tag, 35);
                once(self);
            }
            36 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::TurboLower);
                once(self);
            }
            37 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::LowerAndChange);
                once(self);
            }
            38 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::LowerFloorToLowest);
                once(self);
            }
            39 => {
                self.ev_teleport(linenum, side, thing);
                once(self);
            }
            40 => {
                self.ev_do_ceiling(tag, CEIL_RAISE_TO_HIGHEST);
                self.ev_do_floor(tag, Some(linenum), FloorType::LowerFloorToLowest);
                once(self);
            }
            44 => {
                self.ev_do_ceiling(tag, CEIL_LOWER_AND_CRUSH);
                once(self);
            }
            52 => self.exit_level(),
            53 => {
                self.ev_do_plat(linenum, PLAT_PERPETUAL_RAISE, 0);
                once(self);
            }
            54 => {
                self.ev_stop_plat(tag);
                once(self);
            }
            56 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorCrush);
                once(self);
            }
            57 => {
                self.ev_ceiling_crush_stop(tag);
                once(self);
            }
            58 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor24);
                once(self);
            }
            59 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor24AndChange);
                once(self);
            }
            104 => {
                self.ev_turn_tag_lights_off(tag);
                once(self);
            }
            108 => {
                self.ev_do_door(tag, Some(linenum), DoorType::BlazeRaise);
                once(self);
            }
            109 => {
                self.ev_do_door(tag, Some(linenum), DoorType::BlazeOpen);
                once(self);
            }
            100 => {
                self.ev_build_stairs(tag, true);
                once(self);
            }
            110 => {
                self.ev_do_door(tag, Some(linenum), DoorType::BlazeClose);
                once(self);
            }
            119 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorToNearest);
                once(self);
            }
            121 => {
                self.ev_do_plat(linenum, PLAT_BLAZE_DWUS, 0);
                once(self);
            }
            124 => self.secret_exit_level(),
            125 => {
                if !isplayer {
                    self.ev_teleport(linenum, side, thing);
                    once(self);
                }
            }
            130 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorTurbo);
                once(self);
            }
            141 => {
                self.ev_do_ceiling(tag, CEIL_SILENT_CRUSH_AND_RAISE);
                once(self);
            }
            // repeatable
            72 => {
                self.ev_do_ceiling(tag, CEIL_LOWER_AND_CRUSH);
            }
            73 => {
                self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE);
            }
            74 => {
                self.ev_ceiling_crush_stop(tag);
            }
            75 => {
                self.ev_do_door(tag, Some(linenum), DoorType::Close);
            }
            76 => {
                self.ev_do_door(tag, Some(linenum), DoorType::Close30ThenOpen);
            }
            77 => {
                self.ev_do_ceiling(tag, CEIL_FAST_CRUSH_AND_RAISE);
            }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::LowerFloorToLowest);
            }
            83 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::LowerFloor);
            }
            84 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::LowerAndChange);
            }
            86 => {
                self.ev_do_door(tag, Some(linenum), DoorType::Open);
            }
            87 => {
                self.ev_do_plat(linenum, PLAT_PERPETUAL_RAISE, 0);
            }
            88 => {
                self.ev_do_plat(linenum, PLAT_DOWN_WAIT_UP_STAY, 0);
            }
            89 => self.ev_stop_plat(tag),
            90 => {
                self.ev_do_door(tag, Some(linenum), DoorType::Normal);
            }
            91 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor);
            }
            92 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor24);
            }
            93 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor24AndChange);
            }
            94 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorCrush);
            }
            95 => {
                self.ev_do_plat(linenum, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
            }
            96 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseToTexture);
            }
            97 => {
                self.ev_teleport(linenum, side, thing);
            }
            98 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::TurboLower);
            }
            105 => {
                self.ev_do_door(tag, Some(linenum), DoorType::BlazeRaise);
            }
            106 => {
                self.ev_do_door(tag, Some(linenum), DoorType::BlazeOpen);
            }
            107 => {
                self.ev_do_door(tag, Some(linenum), DoorType::BlazeClose);
            }
            120 => {
                self.ev_do_plat(linenum, PLAT_BLAZE_DWUS, 0);
            }
            126 => {
                if !isplayer {
                    self.ev_teleport(linenum, side, thing);
                }
            }
            128 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorToNearest);
            }
            129 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorTurbo);
            }
            _ => {}
        }
    }

    // ---------------- shooting (§1.3) ----------------

    pub fn shoot_special_line(&mut self, thing: MobjId, linenum: usize) {
        let special = self.level.lines[linenum].special;
        if self.mobjs[thing].player.is_none() && special != 46 {
            return;
        }
        let tag = self.level.lines[linenum].tag;
        match special {
            24 => {
                self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor);
                self.change_switch_texture(linenum, false);
            }
            46 => {
                self.ev_do_door(tag, Some(linenum), DoorType::Open);
                self.change_switch_texture(linenum, true);
            }
            47 => {
                self.ev_do_plat(linenum, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0);
                self.change_switch_texture(linenum, false);
            }
            _ => {}
        }
    }

    // ---------------- using (§1.2) ----------------

    pub fn use_special_line(&mut self, thing: MobjId, linenum: usize, side: i32) -> bool {
        let special = self.level.lines[linenum].special;
        if side != 0 {
            return special == 124 && false || special == 124;
        }
        if self.mobjs[thing].player.is_none() {
            if self.level.lines[linenum].flags & ML_SECRET != 0 {
                return false;
            }
            match special {
                1 | 32 | 33 | 34 => {}
                _ => return false,
            }
        }
        let tag = self.level.lines[linenum].tag;
        // switch helpers
        macro_rules! sw_once {
            ($e:expr) => {
                if $e {
                    self.change_switch_texture(linenum, false);
                }
            };
        }
        macro_rules! sw_again {
            ($e:expr) => {
                if $e {
                    self.change_switch_texture(linenum, true);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(linenum, thing),
            7 => sw_once!(self.ev_build_stairs(tag, false)),
            9 => sw_once!(self.ev_do_donut(tag)),
            11 => {
                self.change_switch_texture(linenum, false);
                self.exit_level();
            }
            14 => sw_once!(self.ev_do_plat(linenum, PLAT_RAISE_AND_CHANGE, 32)),
            15 => sw_once!(self.ev_do_plat(linenum, PLAT_RAISE_AND_CHANGE, 24)),
            18 => sw_once!(self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorToNearest)),
            20 => sw_once!(self.ev_do_plat(linenum, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0)),
            21 => sw_once!(self.ev_do_plat(linenum, PLAT_DOWN_WAIT_UP_STAY, 0)),
            23 => sw_once!(self.ev_do_floor(tag, Some(linenum), FloorType::LowerFloorToLowest)),
            29 => sw_once!(self.ev_do_door(tag, Some(linenum), DoorType::Normal)),
            41 => sw_once!(self.ev_do_ceiling(tag, CEIL_LOWER_TO_FLOOR)),
            71 => sw_once!(self.ev_do_floor(tag, Some(linenum), FloorType::TurboLower)),
            49 => sw_once!(self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE)),
            50 => sw_once!(self.ev_do_door(tag, Some(linenum), DoorType::Close)),
            51 => {
                self.change_switch_texture(linenum, false);
                self.secret_exit_level();
            }
            55 => sw_once!(self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorCrush)),
            101 => sw_once!(self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor)),
            102 => sw_once!(self.ev_do_floor(tag, Some(linenum), FloorType::LowerFloor)),
            103 => sw_once!(self.ev_do_door(tag, Some(linenum), DoorType::Open)),
            111 => sw_once!(self.ev_do_door(tag, Some(linenum), DoorType::BlazeRaise)),
            112 => sw_once!(self.ev_do_door(tag, Some(linenum), DoorType::BlazeOpen)),
            113 => sw_once!(self.ev_do_door(tag, Some(linenum), DoorType::BlazeClose)),
            122 => sw_once!(self.ev_do_plat(linenum, PLAT_BLAZE_DWUS, 0)),
            127 => sw_once!(self.ev_build_stairs(tag, true)),
            131 => sw_once!(self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorTurbo)),
            133 | 135 | 137 => sw_once!(self.ev_do_locked_door(linenum, DoorType::BlazeOpen, thing)),
            140 => sw_once!(self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor512)),
            // repeatable switches
            42 => sw_again!(self.ev_do_door(tag, Some(linenum), DoorType::Close)),
            43 => sw_again!(self.ev_do_ceiling(tag, CEIL_LOWER_TO_FLOOR)),
            45 => sw_again!(self.ev_do_floor(tag, Some(linenum), FloorType::LowerFloor)),
            60 => sw_again!(self.ev_do_floor(tag, Some(linenum), FloorType::LowerFloorToLowest)),
            61 => sw_again!(self.ev_do_door(tag, Some(linenum), DoorType::Open)),
            62 => sw_again!(self.ev_do_plat(linenum, PLAT_DOWN_WAIT_UP_STAY, 1)),
            63 => sw_again!(self.ev_do_door(tag, Some(linenum), DoorType::Normal)),
            64 => sw_again!(self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloor)),
            66 => sw_again!(self.ev_do_plat(linenum, PLAT_RAISE_AND_CHANGE, 24)),
            67 => sw_again!(self.ev_do_plat(linenum, PLAT_RAISE_AND_CHANGE, 32)),
            65 => sw_again!(self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorCrush)),
            68 => sw_again!(self.ev_do_plat(linenum, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0)),
            69 => sw_again!(self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorToNearest)),
            70 => sw_again!(self.ev_do_floor(tag, Some(linenum), FloorType::TurboLower)),
            114 => sw_again!(self.ev_do_door(tag, Some(linenum), DoorType::BlazeRaise)),
            115 => sw_again!(self.ev_do_door(tag, Some(linenum), DoorType::BlazeOpen)),
            116 => sw_again!(self.ev_do_door(tag, Some(linenum), DoorType::BlazeClose)),
            123 => sw_again!(self.ev_do_plat(linenum, PLAT_BLAZE_DWUS, 0)),
            132 => sw_again!(self.ev_do_floor(tag, Some(linenum), FloorType::RaiseFloorTurbo)),
            99 | 134 | 136 => sw_again!(self.ev_do_locked_door(linenum, DoorType::BlazeOpen, thing)),
            138 => {
                self.ev_light_turn_on(tag, 255);
                self.change_switch_texture(linenum, true);
            }
            139 => {
                self.ev_light_turn_on(tag, 35);
                self.change_switch_texture(linenum, true);
            }
            _ => {}
        }
        true
    }

    // ---------------- switches (§10) ----------------

    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.level.lines[line].special = 0;
        }
        let sd = self.level.lines[line].sidenum[0] as u16 as usize;
        let (top, mid, bot) = {
            let s = &self.level.sides[sd];
            (s.toptexture, s.midtexture, s.bottomtexture)
        };
        let origin = if self.buttonlist[0].used {
            match self.buttonlist[0].soundorg_sector {
                Some(s) => SoundOrigin::Sector(s),
                None => SoundOrigin::None,
            }
        } else {
            SoundOrigin::None
        };
        for i in 0..self.switchlist.len() {
            let t = self.switchlist[i];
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
            let newt = self.switchlist[i ^ 1];
            match where_ {
                0 => self.level.sides[sd].toptexture = newt,
                1 => self.level.sides[sd].midtexture = newt,
                _ => self.level.sides[sd].bottomtexture = newt,
            }
            if use_again {
                self.start_button(line, where_, t, BUTTONTIME);
            }
            return;
        }
    }

    fn start_button(&mut self, line: usize, where_: i32, texture: i32, time: i32) {
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].used && self.buttonlist[i].line == line {
                return;
            }
        }
        for i in 0..MAXBUTTONS {
            if !self.buttonlist[i].used {
                let fs = self.level.lines[line].frontsector;
                self.buttonlist[i] = Button { line, where_, btexture: texture, btimer: time, soundorg_sector: Some(fs), used: true };
                return;
            }
        }
        fatal("P_StartButton: no button slots left!");
    }

    // ---------------- teleport (§9) ----------------

    pub fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.level.lines[line].tag;
        for i in 0..self.level.numsectors {
            if self.level.sectors[i].tag != tag {
                continue;
            }
            // first teleport destination in creation order whose center is in the sector
            let mut dest = None;
            for t in self.thinkers.iter() {
                if let Thinker::Mobj(m) = *t {
                    let mo = &self.mobjs[m];
                    if mo.type_ != mt::TELEPORT_DESTINATION {
                        continue;
                    }
                    if self.level.subsectors[mo.subsector].sector != i {
                        continue;
                    }
                    dest = Some(m);
                    break;
                }
            }
            let m = match dest {
                Some(m) => m,
                None => continue,
            };
            let oldx = self.mobjs[thing].x;
            let oldy = self.mobjs[thing].y;
            let oldz = self.mobjs[thing].z;
            let (mx, my, mangle) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
            if !self.teleport_move(thing, mx, my) {
                return false;
            }
            if self.gameversion != GameVersion::Final {
                self.mobjs[thing].z = self.mobjs[thing].floorz;
            }
            if let Some(p) = self.mobjs[thing].player {
                self.players[p].viewz = self.mobjs[thing].z.wrapping_add(self.players[p].viewheight);
            }
            let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TELEPORT_FOG);
            self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
            let an = (mangle >> ANGLETOFINESHIFT) as usize;
            let fx = mx.wrapping_add(20i32.wrapping_mul(finecosine(an)));
            let fy = my.wrapping_add(20i32.wrapping_mul(finesine(an)));
            let tz = self.mobjs[thing].z;
            let fog = self.spawn_mobj(fx, fy, tz, mt::TELEPORT_FOG);
            self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
            if self.mobjs[thing].player.is_some() {
                self.mobjs[thing].reactiontime = 18;
            }
            let t = &mut self.mobjs[thing];
            t.angle = mangle;
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
            return true;
        }
        false
    }

    // ---------------- standing in a special sector (§3.2) ----------------

    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = match self.players[p].mo {
            Some(m) => m,
            None => return,
        };
        let sec = self.mo_sector(mo);
        let special = self.level.sectors[sec].special;
        if special == 0 {
            return;
        }
        if self.mobjs[mo].z != self.level.sectors[sec].floorheight {
            return;
        }
        let tick = self.leveltime & 0x1f == 0;
        match special {
            5 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && tick {
                    self.damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && tick {
                    self.damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if self.players[p].powers[PW_IRONFEET] == 0 || self.rng.p_random() < 5 {
                    if tick {
                        self.damage_mobj(mo, None, None, 20);
                    }
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.level.sectors[sec].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if tick {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            _ => fatal(&format!("P_PlayerInSpecialSector: unknown special {}", special)),
        }
    }

    // ---------------- end of the tic (§1, §10, §11) ----------------

    pub fn update_specials(&mut self) {
        if self.levelTimer {
            self.levelTimeCount -= 1;
            if self.levelTimeCount == 0 {
                self.exit_level();
            }
        }
        for a in 0..self.anims.len() {
            let an = self.anims[a];
            for i in an.basepic..an.basepic + an.numpics {
                let pic = an.basepic + ((self.leveltime / an.speed + i) % an.numpics);
                if an.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for i in 0..self.scrolllines.len() {
            let l = self.scrolllines[i];
            if self.level.lines[l].special == 48 {
                let sd = self.level.lines[l].sidenum[0] as u16 as usize;
                self.level.sides[sd].textureoffset = self.level.sides[sd].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].used && self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sd = self.level.lines[b.line].sidenum[0] as u16 as usize;
                    match b.where_ {
                        0 => self.level.sides[sd].toptexture = b.btexture,
                        1 => self.level.sides[sd].midtexture = b.btexture,
                        _ => self.level.sides[sd].bottomtexture = b.btexture,
                    }
                    self.start_sound(SoundOrigin::Button(i), sfx::SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    /// Position of a button's return sound (§10): y 0, x the raw remaining time of the next place.
    pub fn button_sound_pos(&self, i: usize) -> (Fixed, Fixed) {
        if i + 1 < MAXBUTTONS {
            (self.buttonlist[i + 1].btimer, 0)
        } else {
            (0, 0)
        }
    }

    // ---------------- start of a level (§12) ----------------

    pub fn spawn_specials(&mut self) {
        self.levelTimer = false;
        if self.deathmatch != 0 && self.timelimit > 0 {
            self.levelTimer = true;
            self.levelTimeCount = 60 * 35 * self.timelimit;
        }
        for i in 0..self.level.numsectors {
            match self.level.sectors[i].special {
                1 => self.spawn_light_flash(i),
                2 => self.spawn_strobe_flash(i, 15, false),
                3 => self.spawn_strobe_flash(i, 35, false),
                4 => {
                    self.spawn_strobe_flash(i, 15, false);
                    self.level.sectors[i].special = 4;
                }
                8 => self.spawn_glowing_light(i),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(i),
                12 => self.spawn_strobe_flash(i, 35, true),
                13 => self.spawn_strobe_flash(i, 15, true),
                14 => self.spawn_door_raise_in_5_mins(i),
                17 => {
                    if self.gameversion != GameVersion::V1_2 {
                        self.spawn_fire_flicker(i)
                    }
                }
                _ => {}
            }
        }
        self.scrolllines.clear();
        for i in 0..self.level.lines.len() {
            if self.level.lines[i].special == 48 {
                if self.scrolllines.len() >= 64 {
                    fatal("Too many scrolling wall linedefs! (Vanilla limit is 64)");
                }
                self.scrolllines.push(i);
            }
        }
        self.activeceilings = [None; MAXCEILINGS];
        self.activeplats = [None; MAXPLATS];
        self.buttonlist = [Button::default(); MAXBUTTONS];
    }
}
