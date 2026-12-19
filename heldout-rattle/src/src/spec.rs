// Line and sector specials, switches, animations, teleports (chapter 08).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::movers::*;
use crate::tables::*;

pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;

#[derive(Clone, Copy)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

impl Game {
    pub fn init_pic_anims(&mut self) {
        self.anims.clear();
        for &(istex, last, first, speed) in ANIMS.iter() {
            let (picnum, basepic);
            if istex {
                if self.texture_lookup(&crate::wad::upper_name(first.as_bytes())).is_none() {
                    continue;
                }
                picnum = self.texture_num_for_name(last.as_bytes());
                basepic = self.texture_num_for_name(first.as_bytes());
            } else {
                if self.wad.check_num_for_name(first) < 0 {
                    continue;
                }
                picnum = self.flat_num_for_name(last.as_bytes());
                basepic = self.flat_num_for_name(first.as_bytes());
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(Anim { istexture: istex, picnum, basepic, numpics, speed });
        }
    }

    pub fn init_switch_list(&mut self) {
        let episode = if self.gamemode == SHAREWARE {
            1
        } else if self.gamemode == COMMERCIAL {
            3
        } else {
            2
        };
        self.switchlist.clear();
        for &(a, b, ep) in SWITCHES.iter() {
            if ep <= episode {
                let x = self.texture_num_for_name(a.as_bytes());
                let y = self.texture_num_for_name(b.as_bytes());
                self.switchlist.push(x);
                self.switchlist.push(y);
            }
        }
    }

    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.lines[line].special = 0;
        }
        let s0 = self.lines[line].sidenum[0] as usize;
        let tex_top = self.sides[s0].toptexture;
        let tex_mid = self.sides[s0].midtexture;
        let tex_bot = self.sides[s0].bottomtexture;
        let sound = SFX_SWTCHN;
        let origin = self.buttons[0].sector;
        for i in 0..self.switchlist.len() {
            let sw = self.switchlist[i];
            let other = self.switchlist[i ^ 1];
            let where_ = if sw == tex_top {
                0
            } else if sw == tex_mid {
                1
            } else if sw == tex_bot {
                2
            } else {
                continue;
            };
            if origin >= 0 {
                self.start_sound_sector(origin as usize, sound);
            } else {
                self.start_sound_mobj(-1, sound);
            }
            match where_ {
                0 => self.sides[s0].toptexture = other,
                1 => self.sides[s0].midtexture = other,
                _ => self.sides[s0].bottomtexture = other,
            }
            if use_again {
                self.start_button(line, where_, sw, BUTTONTIME);
            }
            return;
        }
    }

    fn start_button(&mut self, line: usize, where_: i32, texture: i32, time: i32) {
        for i in 0..MAXBUTTONS {
            if self.buttons[i].btimer != 0 && self.buttons[i].line == line as i32 {
                return;
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttons[i].btimer == 0 {
                self.buttons[i].line = line as i32;
                self.buttons[i].where_ = where_;
                self.buttons[i].btexture = texture;
                self.buttons[i].btimer = time;
                self.buttons[i].sector = self.lines[line].frontsector;
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.exit_level();
            }
        }
        for a in 0..self.anims.len() {
            let an = self.anims[a];
            for i in an.basepic..an.basepic + an.numpics {
                let pic = an.basepic + ((self.leveltime / an.speed + i) % an.numpics);
                if an.istexture {
                    if (i as usize) < self.texturetranslation.len() {
                        self.texturetranslation[i as usize] = pic;
                    }
                } else if (i as usize) < self.flattranslation.len() {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for i in 0..self.linespeciallist.len() {
            let l = self.linespeciallist[i];
            if self.lines[l].special == 48 {
                let s0 = self.lines[l].sidenum[0] as usize;
                self.sides[s0].textureoffset = self.sides[s0].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttons[i].btimer != 0 {
                self.buttons[i].btimer -= 1;
                if self.buttons[i].btimer == 0 {
                    let b = self.buttons[i];
                    let s0 = self.lines[b.line as usize].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.sides[s0].toptexture = b.btexture,
                        1 => self.sides[s0].midtexture = b.btexture,
                        _ => self.sides[s0].bottomtexture = b.btexture,
                    }
                    self.start_sound_button(i, SFX_SWTCHN);
                    self.buttons[i] = Button { line: -1, where_: 0, btexture: 0, btimer: 0, sector: -1 };
                }
            }
        }
    }

    pub fn spawn_specials(&mut self) {
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        } else {
            self.level_timer = false;
        }
        for s in 0..self.numsectors {
            match self.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, 15, false),
                3 => self.spawn_strobe_flash(s, 35, false),
                4 => {
                    self.spawn_strobe_flash(s, 15, false);
                    self.sectors[s].special = 4;
                }
                8 => self.spawn_glowing_light(s),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe_flash(s, 35, true),
                13 => self.spawn_strobe_flash(s, 15, true),
                14 => self.spawn_door_raise_in_5_mins(s),
                17 => {
                    if self.gameversion > EXE_1_2 {
                        self.spawn_fire_flicker(s);
                    }
                }
                _ => {}
            }
        }
        self.linespeciallist.clear();
        let limit = if self.gameversion <= EXE_1_2 { 66 } else { 64 };
        for i in 0..self.lines.len() {
            if self.lines[i].special == 48 {
                if self.linespeciallist.len() >= limit {
                    crate::fatal("Too many scrolling wall linedefs!");
                }
                self.linespeciallist.push(i);
            }
        }
        for i in 0..MAXCEILINGS {
            self.activeceilings[i] = -1;
        }
        for i in 0..MAXPLATS {
            self.activeplats[i] = -1;
        }
        for i in 0..MAXBUTTONS {
            self.buttons[i] = Button { line: -1, where_: 0, btexture: 0, btimer: 0, sector: -1 };
        }
    }

    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo;
        let sec = self.mobjs[mo as usize].sector as usize;
        if self.mobjs[mo as usize].z != self.sectors[sec].floorheight {
            return;
        }
        match self.sectors[sec].special {
            5 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, -1, -1, 10);
                }
            }
            7 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, -1, -1, 5);
                }
            }
            16 | 4 => {
                let hurt = self.players[p].powers[PW_IRONFEET] == 0 || self.rng.p() < 5;
                if hurt && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, -1, -1, 20);
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.sectors[sec].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, -1, -1, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    pub fn cross_special_line(&mut self, ld: usize, side: i32, thing: i32) {
        let t = self.mobjs[thing as usize];
        let special = self.lines[ld].special;
        let is_player = t.player >= 0;
        if self.gameversion <= EXE_1_2 {
            if special > 98 && special != 104 {
                return;
            }
        } else if !is_player {
            match t.type_ {
                MT_ROCKET | MT_PLASMA_SHOT | MT_BFG_SHOT | MT_IMP_SHOT | MT_CACODEMON_SHOT | MT_BARON_SHOT => return,
                _ => {}
            }
        }
        if !is_player {
            match special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let tag = self.lines[ld].tag;
        let mut once = true;
        match special {
            2 => {
                self.ev_do_door_tag(tag, DR_OPEN);
            }
            3 => {
                self.ev_do_door_tag(tag, DR_CLOSE);
            }
            4 => {
                self.ev_do_door_tag(tag, DR_NORMAL);
            }
            5 => {
                self.ev_do_floor(tag, FL_RAISE_FLOOR, ld as i32);
            }
            6 => {
                self.ev_do_ceiling(tag, CL_FAST_CRUSH_AND_RAISE);
            }
            8 => {
                self.ev_build_stairs(tag, false);
            }
            10 => {
                self.ev_do_plat(ld, PL_DOWN_WAIT_UP_STAY, 0);
            }
            12 => self.ev_light_turn_on(tag, 0),
            13 => self.ev_light_turn_on(tag, 255),
            16 => {
                self.ev_do_door_tag(tag, DR_CLOSE30_THEN_OPEN);
            }
            17 => self.ev_start_light_strobing(tag),
            19 => {
                self.ev_do_floor(tag, FL_LOWER_FLOOR, ld as i32);
            }
            22 => {
                self.ev_do_plat(ld, PL_RAISE_TO_NEAREST_AND_CHANGE, 0);
            }
            25 => {
                self.ev_do_ceiling(tag, CL_CRUSH_AND_RAISE);
            }
            30 => {
                self.ev_do_floor(tag, FL_RAISE_TO_TEXTURE, ld as i32);
            }
            35 => self.ev_light_turn_on(tag, 35),
            36 => {
                self.ev_do_floor(tag, FL_TURBO_LOWER, ld as i32);
            }
            37 => {
                self.ev_do_floor(tag, FL_LOWER_AND_CHANGE, ld as i32);
            }
            38 => {
                self.ev_do_floor(tag, FL_LOWER_FLOOR_TO_LOWEST, ld as i32);
            }
            39 => {
                self.ev_teleport(ld, side, thing);
            }
            40 => {
                self.ev_do_ceiling(tag, CL_RAISE_TO_HIGHEST);
                self.ev_do_floor(tag, FL_LOWER_FLOOR_TO_LOWEST, ld as i32);
            }
            44 => {
                self.ev_do_ceiling(tag, CL_LOWER_AND_CRUSH);
            }
            52 => {
                self.exit_level();
                once = false;
            }
            53 => {
                self.ev_do_plat(ld, PL_PERPETUAL_RAISE, 0);
            }
            54 => self.ev_stop_plat(tag),
            56 => {
                self.ev_do_floor(tag, FL_RAISE_FLOOR_CRUSH, ld as i32);
            }
            57 => {
                self.ev_ceiling_crush_stop(tag);
            }
            58 => {
                self.ev_do_floor(tag, FL_RAISE_FLOOR_24, ld as i32);
            }
            59 => {
                self.ev_do_floor(tag, FL_RAISE_FLOOR_24_AND_CHANGE, ld as i32);
            }
            104 => self.ev_turn_tag_lights_off(tag),
            108 => {
                self.ev_do_door_tag(tag, DR_BLAZE_RAISE);
            }
            109 => {
                self.ev_do_door_tag(tag, DR_BLAZE_OPEN);
            }
            100 => {
                self.ev_build_stairs(tag, true);
            }
            110 => {
                self.ev_do_door_tag(tag, DR_BLAZE_CLOSE);
            }
            119 => {
                self.ev_do_floor(tag, FL_RAISE_FLOOR_TO_NEAREST, ld as i32);
            }
            121 => {
                self.ev_do_plat(ld, PL_BLAZE_DWUS, 0);
            }
            124 => {
                self.secret_exit_level();
                once = false;
            }
            125 => {
                once = false;
                if !is_player {
                    self.ev_teleport(ld, side, thing);
                    self.lines[ld].special = 0;
                }
            }
            130 => {
                self.ev_do_floor(tag, FL_RAISE_FLOOR_TURBO, ld as i32);
            }
            141 => {
                self.ev_do_ceiling(tag, CL_SILENT_CRUSH_AND_RAISE);
            }
            // repeatable
            _ => {
                once = false;
                match special {
                    72 => {
                        self.ev_do_ceiling(tag, CL_LOWER_AND_CRUSH);
                    }
                    73 => {
                        self.ev_do_ceiling(tag, CL_CRUSH_AND_RAISE);
                    }
                    74 => {
                        self.ev_ceiling_crush_stop(tag);
                    }
                    75 => {
                        self.ev_do_door_tag(tag, DR_CLOSE);
                    }
                    76 => {
                        self.ev_do_door_tag(tag, DR_CLOSE30_THEN_OPEN);
                    }
                    77 => {
                        self.ev_do_ceiling(tag, CL_FAST_CRUSH_AND_RAISE);
                    }
                    79 => self.ev_light_turn_on(tag, 35),
                    80 => self.ev_light_turn_on(tag, 0),
                    81 => self.ev_light_turn_on(tag, 255),
                    82 => {
                        self.ev_do_floor(tag, FL_LOWER_FLOOR_TO_LOWEST, ld as i32);
                    }
                    83 => {
                        self.ev_do_floor(tag, FL_LOWER_FLOOR, ld as i32);
                    }
                    84 => {
                        self.ev_do_floor(tag, FL_LOWER_AND_CHANGE, ld as i32);
                    }
                    86 => {
                        self.ev_do_door_tag(tag, DR_OPEN);
                    }
                    87 => {
                        self.ev_do_plat(ld, PL_PERPETUAL_RAISE, 0);
                    }
                    88 => {
                        self.ev_do_plat(ld, PL_DOWN_WAIT_UP_STAY, 0);
                    }
                    89 => self.ev_stop_plat(tag),
                    90 => {
                        self.ev_do_door_tag(tag, DR_NORMAL);
                    }
                    91 => {
                        self.ev_do_floor(tag, FL_RAISE_FLOOR, ld as i32);
                    }
                    92 => {
                        self.ev_do_floor(tag, FL_RAISE_FLOOR_24, ld as i32);
                    }
                    93 => {
                        self.ev_do_floor(tag, FL_RAISE_FLOOR_24_AND_CHANGE, ld as i32);
                    }
                    94 => {
                        self.ev_do_floor(tag, FL_RAISE_FLOOR_CRUSH, ld as i32);
                    }
                    95 => {
                        self.ev_do_plat(ld, PL_RAISE_TO_NEAREST_AND_CHANGE, 0);
                    }
                    96 => {
                        self.ev_do_floor(tag, FL_RAISE_TO_TEXTURE, ld as i32);
                    }
                    97 => {
                        self.ev_teleport(ld, side, thing);
                    }
                    98 => {
                        self.ev_do_floor(tag, FL_TURBO_LOWER, ld as i32);
                    }
                    105 => {
                        self.ev_do_door_tag(tag, DR_BLAZE_RAISE);
                    }
                    106 => {
                        self.ev_do_door_tag(tag, DR_BLAZE_OPEN);
                    }
                    107 => {
                        self.ev_do_door_tag(tag, DR_BLAZE_CLOSE);
                    }
                    120 => {
                        self.ev_do_plat(ld, PL_BLAZE_DWUS, 0);
                    }
                    126 => {
                        if !is_player {
                            self.ev_teleport(ld, side, thing);
                        }
                    }
                    128 => {
                        self.ev_do_floor(tag, FL_RAISE_FLOOR_TO_NEAREST, ld as i32);
                    }
                    129 => {
                        self.ev_do_floor(tag, FL_RAISE_FLOOR_TURBO, ld as i32);
                    }
                    _ => {}
                }
            }
        }
        if once {
            self.lines[ld].special = 0;
        }
    }

    pub fn shoot_special_line(&mut self, thing: i32, ld: usize) {
        let is_player = thing >= 0 && self.mobjs[thing as usize].player >= 0;
        let special = self.lines[ld].special;
        if !is_player && special != 46 {
            return;
        }
        let tag = self.lines[ld].tag;
        match special {
            24 => {
                self.ev_do_floor(tag, FL_RAISE_FLOOR, ld as i32);
                self.change_switch_texture(ld, false);
            }
            46 => {
                self.ev_do_door_tag(tag, DR_OPEN);
                self.change_switch_texture(ld, true);
            }
            47 => {
                self.ev_do_plat(ld, PL_RAISE_TO_NEAREST_AND_CHANGE, 0);
                self.change_switch_texture(ld, false);
            }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: i32, ld: usize, side: i32) -> bool {
        let special = self.lines[ld].special;
        if side != 0 {
            return special == 124;
        }
        let is_player = self.mobjs[thing as usize].player >= 0;
        if !is_player {
            if self.lines[ld].flags & ML_SECRET != 0 {
                return false;
            }
            match special {
                1 | 32 | 33 | 34 => {}
                _ => return false,
            }
        }
        let tag = self.lines[ld].tag;
        let l = ld as i32;
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(ld, thing),
            7 => {
                if self.ev_build_stairs(tag, false) {
                    self.change_switch_texture(ld, false);
                }
            }
            9 => {
                if self.ev_do_donut(tag) {
                    self.change_switch_texture(ld, false);
                }
            }
            11 => {
                self.change_switch_texture(ld, false);
                self.exit_level();
            }
            14 => {
                if self.ev_do_plat(ld, PL_RAISE_AND_CHANGE, 32) {
                    self.change_switch_texture(ld, false);
                }
            }
            15 => {
                if self.ev_do_plat(ld, PL_RAISE_AND_CHANGE, 24) {
                    self.change_switch_texture(ld, false);
                }
            }
            18 => {
                if self.ev_do_floor(tag, FL_RAISE_FLOOR_TO_NEAREST, l) {
                    self.change_switch_texture(ld, false);
                }
            }
            20 => {
                if self.ev_do_plat(ld, PL_RAISE_TO_NEAREST_AND_CHANGE, 0) {
                    self.change_switch_texture(ld, false);
                }
            }
            21 => {
                if self.ev_do_plat(ld, PL_DOWN_WAIT_UP_STAY, 0) {
                    self.change_switch_texture(ld, false);
                }
            }
            23 => {
                if self.ev_do_floor(tag, FL_LOWER_FLOOR_TO_LOWEST, l) {
                    self.change_switch_texture(ld, false);
                }
            }
            29 => {
                if self.ev_do_door_tag(tag, DR_NORMAL) {
                    self.change_switch_texture(ld, false);
                }
            }
            41 => {
                if self.ev_do_ceiling(tag, CL_LOWER_TO_FLOOR) {
                    self.change_switch_texture(ld, false);
                }
            }
            71 => {
                if self.ev_do_floor(tag, FL_TURBO_LOWER, l) {
                    self.change_switch_texture(ld, false);
                }
            }
            49 => {
                if self.ev_do_ceiling(tag, CL_CRUSH_AND_RAISE) {
                    self.change_switch_texture(ld, false);
                }
            }
            50 => {
                if self.ev_do_door_tag(tag, DR_CLOSE) {
                    self.change_switch_texture(ld, false);
                }
            }
            51 => {
                self.change_switch_texture(ld, false);
                self.secret_exit_level();
            }
            55 => {
                if self.ev_do_floor(tag, FL_RAISE_FLOOR_CRUSH, l) {
                    self.change_switch_texture(ld, false);
                }
            }
            101 => {
                if self.ev_do_floor(tag, FL_RAISE_FLOOR, l) {
                    self.change_switch_texture(ld, false);
                }
            }
            102 => {
                if self.ev_do_floor(tag, FL_LOWER_FLOOR, l) {
                    self.change_switch_texture(ld, false);
                }
            }
            103 => {
                if self.ev_do_door_tag(tag, DR_OPEN) {
                    self.change_switch_texture(ld, false);
                }
            }
            111 => {
                if self.ev_do_door_tag(tag, DR_BLAZE_RAISE) {
                    self.change_switch_texture(ld, false);
                }
            }
            112 => {
                if self.ev_do_door_tag(tag, DR_BLAZE_OPEN) {
                    self.change_switch_texture(ld, false);
                }
            }
            113 => {
                if self.ev_do_door_tag(tag, DR_BLAZE_CLOSE) {
                    self.change_switch_texture(ld, false);
                }
            }
            122 => {
                if self.ev_do_plat(ld, PL_BLAZE_DWUS, 0) {
                    self.change_switch_texture(ld, false);
                }
            }
            127 => {
                if self.ev_build_stairs(tag, true) {
                    self.change_switch_texture(ld, false);
                }
            }
            131 => {
                if self.ev_do_floor(tag, FL_RAISE_FLOOR_TURBO, l) {
                    self.change_switch_texture(ld, false);
                }
            }
            133 | 135 | 137 => {
                if self.ev_do_locked_door(ld, DR_BLAZE_OPEN, thing) {
                    self.change_switch_texture(ld, false);
                }
            }
            140 => {
                if self.ev_do_floor(tag, FL_RAISE_FLOOR_512, l) {
                    self.change_switch_texture(ld, false);
                }
            }
            42 => {
                if self.ev_do_door_tag(tag, DR_CLOSE) {
                    self.change_switch_texture(ld, true);
                }
            }
            43 => {
                if self.ev_do_ceiling(tag, CL_LOWER_TO_FLOOR) {
                    self.change_switch_texture(ld, true);
                }
            }
            45 => {
                if self.ev_do_floor(tag, FL_LOWER_FLOOR, l) {
                    self.change_switch_texture(ld, true);
                }
            }
            60 => {
                if self.ev_do_floor(tag, FL_LOWER_FLOOR_TO_LOWEST, l) {
                    self.change_switch_texture(ld, true);
                }
            }
            61 => {
                if self.ev_do_door_tag(tag, DR_OPEN) {
                    self.change_switch_texture(ld, true);
                }
            }
            62 => {
                if self.ev_do_plat(ld, PL_DOWN_WAIT_UP_STAY, 1) {
                    self.change_switch_texture(ld, true);
                }
            }
            63 => {
                if self.ev_do_door_tag(tag, DR_NORMAL) {
                    self.change_switch_texture(ld, true);
                }
            }
            64 => {
                if self.ev_do_floor(tag, FL_RAISE_FLOOR, l) {
                    self.change_switch_texture(ld, true);
                }
            }
            66 => {
                if self.ev_do_plat(ld, PL_RAISE_AND_CHANGE, 24) {
                    self.change_switch_texture(ld, true);
                }
            }
            67 => {
                if self.ev_do_plat(ld, PL_RAISE_AND_CHANGE, 32) {
                    self.change_switch_texture(ld, true);
                }
            }
            65 => {
                if self.ev_do_floor(tag, FL_RAISE_FLOOR_CRUSH, l) {
                    self.change_switch_texture(ld, true);
                }
            }
            68 => {
                if self.ev_do_plat(ld, PL_RAISE_TO_NEAREST_AND_CHANGE, 0) {
                    self.change_switch_texture(ld, true);
                }
            }
            69 => {
                if self.ev_do_floor(tag, FL_RAISE_FLOOR_TO_NEAREST, l) {
                    self.change_switch_texture(ld, true);
                }
            }
            70 => {
                if self.ev_do_floor(tag, FL_TURBO_LOWER, l) {
                    self.change_switch_texture(ld, true);
                }
            }
            114 => {
                if self.ev_do_door_tag(tag, DR_BLAZE_RAISE) {
                    self.change_switch_texture(ld, true);
                }
            }
            115 => {
                if self.ev_do_door_tag(tag, DR_BLAZE_OPEN) {
                    self.change_switch_texture(ld, true);
                }
            }
            116 => {
                if self.ev_do_door_tag(tag, DR_BLAZE_CLOSE) {
                    self.change_switch_texture(ld, true);
                }
            }
            123 => {
                if self.ev_do_plat(ld, PL_BLAZE_DWUS, 0) {
                    self.change_switch_texture(ld, true);
                }
            }
            132 => {
                if self.ev_do_floor(tag, FL_RAISE_FLOOR_TURBO, l) {
                    self.change_switch_texture(ld, true);
                }
            }
            99 | 134 | 136 => {
                if self.ev_do_locked_door(ld, DR_BLAZE_OPEN, thing) {
                    self.change_switch_texture(ld, true);
                }
            }
            138 => {
                self.ev_light_turn_on(tag, 255);
                self.change_switch_texture(ld, true);
            }
            139 => {
                self.ev_light_turn_on(tag, 35);
                self.change_switch_texture(ld, true);
            }
            _ => {}
        }
        true
    }

    pub fn ev_teleport(&mut self, ld: usize, side: i32, thing: i32) -> bool {
        let t = thing as usize;
        if self.mobjs[t].flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lines[ld].tag;
        for i in 0..self.numsectors {
            if self.sectors[i].tag != tag {
                continue;
            }
            for mi in 0..self.mobjs.len() {
                let m = self.mobjs[mi];
                if m.removed || m.type_ != MT_TELEPORT_DESTINATION {
                    continue;
                }
                if m.sector != i as i32 {
                    continue;
                }
                let oldx = self.mobjs[t].x;
                let oldy = self.mobjs[t].y;
                let oldz = self.mobjs[t].z;
                if !self.teleport_move(thing, m.x, m.y) {
                    return false;
                }
                if self.gameversion != EXE_FINAL {
                    self.mobjs[t].z = self.mobjs[t].floorz;
                }
                let pl = self.mobjs[t].player;
                if pl >= 0 {
                    let p = pl as usize;
                    self.players[p].viewz = self.mobjs[t].z.wrapping_add(self.players[p].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TELEPORT_FOG);
                self.start_sound_mobj(fog, SFX_TELEPT);
                let an = fine_of(m.angle);
                let fx = m.x.wrapping_add(20i32.wrapping_mul(finecosine(an)));
                let fy = m.y.wrapping_add(20i32.wrapping_mul(finesine(an)));
                let z = self.mobjs[t].z;
                let fog = self.spawn_mobj(fx, fy, z, MT_TELEPORT_FOG);
                self.start_sound_mobj(fog, SFX_TELEPT);
                if pl >= 0 {
                    self.mobjs[t].reactiontime = 18;
                }
                self.mobjs[t].angle = m.angle;
                self.mobjs[t].momx = 0;
                self.mobjs[t].momy = 0;
                self.mobjs[t].momz = 0;
                return true;
            }
        }
        false
    }
}
