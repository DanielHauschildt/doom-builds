//! Line and sector specials, level-start specials, end-of-tic updates, teleports (chapter 08).
use super::fixed::*;
use super::info::{mf, mt};
use super::level::*;
use super::*;

impl Game {
    /// Next tagged sector after `start` (-1 for the first).
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        let mut i = start + 1;
        while (i as usize) < self.lvl.sectors.len() {
            if self.lvl.sectors[i as usize].tag == tag {
                return i;
            }
            i += 1;
        }
        -1
    }

    /// Neighbor across a line (two-sided flag decides).
    pub fn get_next_sector(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.lvl.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec {
            return l.backsector;
        }
        Some(l.frontsector)
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.lvl.sectors[sec].floorheight;
        for &li in self.lvl.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lvl.sectors[o].floorheight < floor {
                    floor = self.lvl.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for &li in self.lvl.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lvl.sectors[o].floorheight > floor {
                    floor = self.lvl.sectors[o].floorheight;
                }
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, current: Fixed) -> Fixed {
        let mut limit = current;
        let mut list: Vec<Fixed> = Vec::new();
        for &li in self.lvl.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                let f = self.lvl.sectors[o].floorheight;
                if f > limit {
                    list.push(f);
                    if list.len() == 22 {
                        limit = f;
                    } else if list.len() > 22 {
                        self.fatal("Sector with more than 22 adjoining sectors");
                    }
                }
            }
        }
        if list.is_empty() {
            return if self.version == Version::V12 { 0 } else { current };
        }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = i32::MAX;
        for &li in self.lvl.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lvl.sectors[o].ceilingheight < h {
                    h = self.lvl.sectors[o].ceilingheight;
                }
            }
        }
        h
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for &li in self.lvl.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lvl.sectors[o].ceilingheight > h {
                    h = self.lvl.sectors[o].ceilingheight;
                }
            }
        }
        h
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for &li in self.lvl.sector_lines(sec) {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lvl.sectors[o].lightlevel < min {
                    min = self.lvl.sectors[o].lightlevel;
                }
            }
        }
        min
    }

    /// Adds a mover to the thinker list, returns its id.
    pub fn add_mover(&mut self, m: Mover) -> usize {
        let id = self.lvl.movers.len();
        self.lvl.movers.push(Some(m));
        self.lvl.thinkers.push(Thinker::Mover(id));
        id
    }
    pub fn remove_mover(&mut self, id: usize) {
        self.lvl.movers[id] = None;
    }

    /// Exit by an exit line or a boss death: begins the horde (variant §1).
    pub fn exit_level_by_rule(&mut self, secret: bool) {
        if self.horde_applies() {
            if self.horde.state == horde::HordeState::NotBegun {
                self.horde_begin(secret);
            }
            return;
        }
        if secret {
            self.g_secret_exit_level();
        } else {
            self.g_exit_level();
        }
    }

    /// §1.1
    pub fn cross_special_line(&mut self, linenum: usize, side: usize, thing: usize) {
        let special = self.lvl.lines[linenum].special;
        let is_player = self.lvl.mobjs[thing].player.is_some();
        if !is_player {
            let ty = self.lvl.mobjs[thing].type_;
            if self.version == Version::V12 {
                if special > 98 && special != 104 {
                    return;
                }
            } else if matches!(ty, mt::ROCKET | mt::PLASMA | mt::BFG | mt::TROOPSHOT | mt::HEADSHOT | mt::BRUISERSHOT) {
                return;
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let tag = self.lvl.lines[linenum].tag;
        let once = |g: &mut Game| g.lvl.lines[linenum].special = 0;
        match special {
            2 => {
                self.ev_do_door(tag, 3);
                once(self);
            }
            3 => {
                self.ev_do_door(tag, 2);
                once(self);
            }
            4 => {
                self.ev_do_door(tag, 0);
                once(self);
            }
            5 => {
                self.ev_do_floor(linenum, 3);
                once(self);
            }
            6 => {
                self.ev_do_ceiling(tag, 4);
                once(self);
            }
            8 => {
                self.ev_build_stairs(tag, false);
                once(self);
            }
            10 => {
                self.ev_do_plat(linenum, 1, 0);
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
                self.ev_do_door(tag, 1);
                once(self);
            }
            17 => {
                self.ev_start_light_strobing(tag);
                once(self);
            }
            19 => {
                self.ev_do_floor(linenum, 0);
                once(self);
            }
            22 => {
                self.ev_do_plat(linenum, 3, 0);
                once(self);
            }
            25 => {
                self.ev_do_ceiling(tag, 3);
                once(self);
            }
            30 => {
                self.ev_do_floor(linenum, 5);
                once(self);
            }
            35 => {
                self.ev_light_turn_on(tag, 35);
                once(self);
            }
            36 => {
                self.ev_do_floor(linenum, 2);
                once(self);
            }
            37 => {
                self.ev_do_floor(linenum, 6);
                once(self);
            }
            38 => {
                self.ev_do_floor(linenum, 1);
                once(self);
            }
            39 => {
                self.ev_teleport(linenum, side, thing);
                once(self);
            }
            40 => {
                self.ev_do_ceiling(tag, 1);
                self.ev_do_floor(linenum, 1);
                once(self);
            }
            44 => {
                self.ev_do_ceiling(tag, 2);
                once(self);
            }
            52 => self.exit_level_by_rule(false),
            53 => {
                self.ev_do_plat(linenum, 0, 0);
                once(self);
            }
            54 => {
                self.ev_stop_plat(tag);
                once(self);
            }
            56 => {
                self.ev_do_floor(linenum, 9);
                once(self);
            }
            57 => {
                self.ev_ceiling_crush_stop(tag);
                once(self);
            }
            58 => {
                self.ev_do_floor(linenum, 7);
                once(self);
            }
            59 => {
                self.ev_do_floor(linenum, 8);
                once(self);
            }
            104 => {
                self.ev_turn_tag_lights_off(tag);
                once(self);
            }
            108 => {
                self.ev_do_door(tag, 5);
                once(self);
            }
            109 => {
                self.ev_do_door(tag, 6);
                once(self);
            }
            100 => {
                self.ev_build_stairs(tag, true);
                once(self);
            }
            110 => {
                self.ev_do_door(tag, 7);
                once(self);
            }
            119 => {
                self.ev_do_floor(linenum, 4);
                once(self);
            }
            121 => {
                self.ev_do_plat(linenum, 4, 0);
                once(self);
            }
            124 => self.exit_level_by_rule(true),
            125 => {
                if !is_player {
                    self.ev_teleport(linenum, side, thing);
                    once(self);
                }
            }
            130 => {
                self.ev_do_floor(linenum, 10);
                once(self);
            }
            141 => {
                self.ev_do_ceiling(tag, 5);
                once(self);
            }
            // retriggers
            72 => {
                self.ev_do_ceiling(tag, 2);
            }
            73 => {
                self.ev_do_ceiling(tag, 3);
            }
            74 => {
                self.ev_ceiling_crush_stop(tag);
            }
            75 => {
                self.ev_do_door(tag, 2);
            }
            76 => {
                self.ev_do_door(tag, 1);
            }
            77 => {
                self.ev_do_ceiling(tag, 4);
            }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => {
                self.ev_do_floor(linenum, 1);
            }
            83 => {
                self.ev_do_floor(linenum, 0);
            }
            84 => {
                self.ev_do_floor(linenum, 6);
            }
            86 => {
                self.ev_do_door(tag, 3);
            }
            87 => {
                self.ev_do_plat(linenum, 0, 0);
            }
            88 => {
                self.ev_do_plat(linenum, 1, 0);
            }
            89 => self.ev_stop_plat(tag),
            90 => {
                self.ev_do_door(tag, 0);
            }
            91 => {
                self.ev_do_floor(linenum, 3);
            }
            92 => {
                self.ev_do_floor(linenum, 7);
            }
            93 => {
                self.ev_do_floor(linenum, 8);
            }
            94 => {
                self.ev_do_floor(linenum, 9);
            }
            95 => {
                self.ev_do_plat(linenum, 3, 0);
            }
            96 => {
                self.ev_do_floor(linenum, 5);
            }
            97 => {
                self.ev_teleport(linenum, side, thing);
            }
            98 => {
                self.ev_do_floor(linenum, 2);
            }
            105 => {
                self.ev_do_door(tag, 5);
            }
            106 => {
                self.ev_do_door(tag, 6);
            }
            107 => {
                self.ev_do_door(tag, 7);
            }
            120 => {
                self.ev_do_plat(linenum, 4, 0);
            }
            126 => {
                if !is_player {
                    self.ev_teleport(linenum, side, thing);
                }
            }
            128 => {
                self.ev_do_floor(linenum, 4);
            }
            129 => {
                self.ev_do_floor(linenum, 10);
            }
            _ => {}
        }
    }

    /// §1.2: returns success
    pub fn use_special_line(&mut self, thing: usize, li: usize, side: usize) -> bool {
        let special = self.lvl.lines[li].special;
        if side != 0 {
            return special == 124;
        }
        let is_player = self.lvl.mobjs[thing].player.is_some();
        if !is_player {
            if self.lvl.lines[li].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        let tag = self.lvl.lines[li].tag;
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(li, thing),
            7 => {
                if self.ev_build_stairs(tag, false) {
                    self.change_switch_texture(li, false);
                }
            }
            9 => {
                if self.ev_do_donut(tag) {
                    self.change_switch_texture(li, false);
                }
            }
            11 => {
                self.change_switch_texture(li, false);
                self.exit_level_by_rule(false);
            }
            14 => {
                if self.ev_do_plat(li, 2, 32) {
                    self.change_switch_texture(li, false);
                }
            }
            15 => {
                if self.ev_do_plat(li, 2, 24) {
                    self.change_switch_texture(li, false);
                }
            }
            18 => {
                if self.ev_do_floor(li, 4) {
                    self.change_switch_texture(li, false);
                }
            }
            20 => {
                if self.ev_do_plat(li, 3, 0) {
                    self.change_switch_texture(li, false);
                }
            }
            21 => {
                if self.ev_do_plat(li, 1, 0) {
                    self.change_switch_texture(li, false);
                }
            }
            23 => {
                if self.ev_do_floor(li, 1) {
                    self.change_switch_texture(li, false);
                }
            }
            29 => {
                if self.ev_do_door(tag, 0) {
                    self.change_switch_texture(li, false);
                }
            }
            41 => {
                if self.ev_do_ceiling(tag, 0) {
                    self.change_switch_texture(li, false);
                }
            }
            71 => {
                if self.ev_do_floor(li, 2) {
                    self.change_switch_texture(li, false);
                }
            }
            49 => {
                if self.ev_do_ceiling(tag, 3) {
                    self.change_switch_texture(li, false);
                }
            }
            50 => {
                if self.ev_do_door(tag, 2) {
                    self.change_switch_texture(li, false);
                }
            }
            51 => {
                self.change_switch_texture(li, false);
                self.exit_level_by_rule(true);
            }
            55 => {
                if self.ev_do_floor(li, 9) {
                    self.change_switch_texture(li, false);
                }
            }
            101 => {
                if self.ev_do_floor(li, 3) {
                    self.change_switch_texture(li, false);
                }
            }
            102 => {
                if self.ev_do_floor(li, 0) {
                    self.change_switch_texture(li, false);
                }
            }
            103 => {
                if self.ev_do_door(tag, 3) {
                    self.change_switch_texture(li, false);
                }
            }
            111 => {
                if self.ev_do_door(tag, 5) {
                    self.change_switch_texture(li, false);
                }
            }
            112 => {
                if self.ev_do_door(tag, 6) {
                    self.change_switch_texture(li, false);
                }
            }
            113 => {
                if self.ev_do_door(tag, 7) {
                    self.change_switch_texture(li, false);
                }
            }
            122 => {
                if self.ev_do_plat(li, 4, 0) {
                    self.change_switch_texture(li, false);
                }
            }
            127 => {
                if self.ev_build_stairs(tag, true) {
                    self.change_switch_texture(li, false);
                }
            }
            131 => {
                if self.ev_do_floor(li, 10) {
                    self.change_switch_texture(li, false);
                }
            }
            133 | 135 | 137 => {
                if self.ev_do_locked_door(li, 6, thing) {
                    self.change_switch_texture(li, false);
                }
            }
            140 => {
                if self.ev_do_floor(li, 12) {
                    self.change_switch_texture(li, false);
                }
            }
            42 => {
                if self.ev_do_door(tag, 2) {
                    self.change_switch_texture(li, true);
                }
            }
            43 => {
                if self.ev_do_ceiling(tag, 0) {
                    self.change_switch_texture(li, true);
                }
            }
            45 => {
                if self.ev_do_floor(li, 0) {
                    self.change_switch_texture(li, true);
                }
            }
            60 => {
                if self.ev_do_floor(li, 1) {
                    self.change_switch_texture(li, true);
                }
            }
            61 => {
                if self.ev_do_door(tag, 3) {
                    self.change_switch_texture(li, true);
                }
            }
            62 => {
                if self.ev_do_plat(li, 1, 1) {
                    self.change_switch_texture(li, true);
                }
            }
            63 => {
                if self.ev_do_door(tag, 0) {
                    self.change_switch_texture(li, true);
                }
            }
            64 => {
                if self.ev_do_floor(li, 3) {
                    self.change_switch_texture(li, true);
                }
            }
            66 => {
                if self.ev_do_plat(li, 2, 24) {
                    self.change_switch_texture(li, true);
                }
            }
            67 => {
                if self.ev_do_plat(li, 2, 32) {
                    self.change_switch_texture(li, true);
                }
            }
            65 => {
                if self.ev_do_floor(li, 9) {
                    self.change_switch_texture(li, true);
                }
            }
            68 => {
                if self.ev_do_plat(li, 3, 0) {
                    self.change_switch_texture(li, true);
                }
            }
            69 => {
                if self.ev_do_floor(li, 4) {
                    self.change_switch_texture(li, true);
                }
            }
            70 => {
                if self.ev_do_floor(li, 2) {
                    self.change_switch_texture(li, true);
                }
            }
            114 => {
                if self.ev_do_door(tag, 5) {
                    self.change_switch_texture(li, true);
                }
            }
            115 => {
                if self.ev_do_door(tag, 6) {
                    self.change_switch_texture(li, true);
                }
            }
            116 => {
                if self.ev_do_door(tag, 7) {
                    self.change_switch_texture(li, true);
                }
            }
            123 => {
                if self.ev_do_plat(li, 4, 0) {
                    self.change_switch_texture(li, true);
                }
            }
            132 => {
                if self.ev_do_floor(li, 10) {
                    self.change_switch_texture(li, true);
                }
            }
            99 | 134 | 136 => {
                if self.ev_do_locked_door(li, 6, thing) {
                    self.change_switch_texture(li, true);
                }
            }
            138 => {
                self.ev_light_turn_on(tag, 255);
                self.change_switch_texture(li, true);
            }
            139 => {
                self.ev_light_turn_on(tag, 35);
                self.change_switch_texture(li, true);
            }
            _ => {}
        }
        true
    }

    /// §1.3
    pub fn shoot_special_line(&mut self, thing: usize, li: usize) {
        let special = self.lvl.lines[li].special;
        if self.lvl.mobjs[thing].player.is_none() && special != 46 {
            return;
        }
        let tag = self.lvl.lines[li].tag;
        match special {
            24 => {
                self.ev_do_floor(li, 3);
                self.change_switch_texture(li, false);
            }
            46 => {
                self.ev_do_door(tag, 3);
                self.change_switch_texture(li, true);
            }
            47 => {
                self.ev_do_plat(li, 3, 0);
                self.change_switch_texture(li, false);
            }
            _ => {}
        }
    }

    /// §3.2
    pub fn player_in_special_sector(&mut self, pn: usize) {
        let Some(mo) = self.players[pn].mo else { return };
        let sec = self.lvl.subsectors[self.lvl.mobjs[mo].subsector].sector;
        if self.lvl.mobjs[mo].z != self.lvl.sectors[sec].floorheight {
            return;
        }
        let lt = self.leveltime;
        match self.lvl.sectors[sec].special {
            5 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if lt & 0x1f == 0 {
                        self.damage_mobj(mo, None, None, 20);
                    }
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.lvl.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[pn].health <= 10 {
                    self.g_exit_level();
                }
            }
            s => self.fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    /// End of tic (§10, §11)
    pub fn update_specials(&mut self) {
        if self.lvl.leveltimer {
            self.lvl.levelcount -= 1;
            if self.lvl.levelcount == 0 {
                self.g_exit_level();
            }
        }
        let lt = self.leveltime;
        for &(istex, base, n) in &self.anims {
            for i in base..base + n {
                let pic = base + ((lt / 8 + i) % n);
                if istex {
                    if let Some(t) = self.texturetranslation.get_mut(i as usize) {
                        *t = pic;
                    }
                } else if let Some(t) = self.flattranslation.get_mut(i as usize) {
                    *t = pic;
                }
            }
        }
        for k in 0..self.lvl.scrollers.len() {
            let li = self.lvl.scrollers[k];
            if self.lvl.lines[li].special == 48 {
                let sd = self.lvl.lines[li].sidenum[0] as usize;
                self.lvl.sides[sd].textureoffset = self.lvl.sides[sd].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.lvl.buttons[i].btimer != 0 {
                self.lvl.buttons[i].btimer -= 1;
                if self.lvl.buttons[i].btimer == 0 {
                    let b = self.lvl.buttons[i].clone();
                    let sd = self.lvl.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.lvl.sides[sd].toptexture = b.btexture,
                        1 => self.lvl.sides[sd].midtexture = b.btexture,
                        _ => self.lvl.sides[sd].bottomtexture = b.btexture,
                    }
                    let s = self.info.sfx_num("swtchn") as i32;
                    self.s_start_sound(SndOrigin::Button(i), s);
                    self.lvl.buttons[i] = SwitchButton::default();
                }
            }
        }
    }

    /// §12
    pub fn p_spawn_specials(&mut self) {
        if self.deathmatch != 0 && self.timelimit > 0 {
            self.lvl.leveltimer = true;
            self.lvl.levelcount = self.timelimit * 60 * 35;
        }
        for s in 0..self.lvl.sectors.len() {
            match self.lvl.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, 15, false),
                3 => self.spawn_strobe_flash(s, 35, false),
                4 => {
                    self.spawn_strobe_flash(s, 15, false);
                    self.lvl.sectors[s].special = 4;
                }
                8 => self.spawn_glowing_light(s),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe_flash(s, 35, true),
                13 => self.spawn_strobe_flash(s, 15, true),
                14 => self.spawn_door_raise_in_5_mins(s),
                17 => {
                    if self.version != Version::V12 {
                        self.spawn_fire_flicker(s)
                    }
                }
                _ => {}
            }
        }
        self.lvl.scrollers.clear();
        for li in 0..self.lvl.lines.len() {
            if self.lvl.lines[li].special == 48 {
                self.lvl.scrollers.push(li);
                if self.lvl.scrollers.len() > 64 {
                    self.fatal("Too many scrolling wall linedefs!");
                }
            }
        }
        self.lvl.activeceilings = [None; 30];
        self.lvl.activeplats = [None; 30];
        self.lvl.buttons = Default::default();
    }

    /// §9
    pub fn ev_teleport(&mut self, li: usize, side: usize, thing: usize) -> bool {
        if self.lvl.mobjs[thing].flags & mf::MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lvl.lines[li].tag;
        for i in 0..self.lvl.sectors.len() {
            if self.lvl.sectors[i].tag != tag {
                continue;
            }
            let mut dest = None;
            for th in self.lvl.thinkers.iter() {
                if let Thinker::Mobj(m) = *th {
                    let mo = &self.lvl.mobjs[m];
                    if mo.removed || mo.type_ != mt::TELEPORTMAN {
                        continue;
                    }
                    if self.lvl.subsectors[mo.subsector].sector != i {
                        continue;
                    }
                    dest = Some(m);
                    break;
                }
            }
            let Some(m) = dest else { continue };
            let (oldx, oldy, oldz) = {
                let t = &self.lvl.mobjs[thing];
                (t.x, t.y, t.z)
            };
            let (mx, my, mangle) = {
                let d = &self.lvl.mobjs[m];
                (d.x, d.y, d.angle)
            };
            if !self.teleport_move(thing, mx, my) {
                return false;
            }
            if self.version != Version::Final {
                let t = &mut self.lvl.mobjs[thing];
                t.z = t.floorz;
            }
            if let Some(pn) = self.lvl.mobjs[thing].player {
                self.players[pn].viewz = self.lvl.mobjs[thing].z.wrapping_add(self.players[pn].viewheight);
            }
            let snd = self.info.sfx_num("telept") as i32;
            let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TFOG);
            self.s_start_sound(SndOrigin::Mobj(fog), snd);
            let f = fine(mangle);
            let tz = self.lvl.mobjs[thing].z;
            let fog = self.spawn_mobj(mx.wrapping_add(20i32.wrapping_mul(finecosine(f))), my.wrapping_add(20i32.wrapping_mul(finesine(f))), tz, mt::TFOG);
            self.s_start_sound(SndOrigin::Mobj(fog), snd);
            let t = &mut self.lvl.mobjs[thing];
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
}
