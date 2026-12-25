//! Chapter 08 §1 to §3, §9 to §12: specials of lines and sectors, switches, teleports, animations.
use super::level::*;
use super::movers::*;
use super::*;

#[derive(Clone, Debug)]
pub struct Button {
    pub line: usize,
    pub where_: i32, // 0 top, 1 middle, 2 bottom
    pub texture: i32,
    pub timer: i32,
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
    /// §1.1
    pub fn cross_special_line(&mut self, li: usize, side: i32, thing: MobjId) {
        let special = self.level.lines[li].special;
        let is_player = self.mobjs[thing as usize].player.is_some();
        if !is_player {
            match self.mobjs[thing as usize].type_ {
                mt::ROCKET | mt::PLASMA_SHOT | mt::BFG_SHOT | mt::IMP_SHOT | mt::CACODEMON_SHOT | mt::BARON_SHOT => return,
                _ => {}
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        // racers never use 125 and 126
        if self.mobjs[thing as usize].racer.is_some() && (special == 125 || special == 126) {
            return;
        }
        let clear = |g: &mut Game| g.level.lines[li].special = 0;
        match special {
            2 => {
                self.ev_do_door(li, DOOR_OPEN);
                clear(self);
            }
            3 => {
                self.ev_do_door(li, DOOR_CLOSE);
                clear(self);
            }
            4 => {
                self.ev_do_door(li, DOOR_NORMAL);
                clear(self);
            }
            5 => {
                self.ev_do_floor(li, RAISE_FLOOR);
                clear(self);
            }
            6 => {
                self.ev_do_ceiling(li, FAST_CRUSH_AND_RAISE);
                clear(self);
            }
            8 => {
                self.ev_build_stairs(li, false);
                clear(self);
            }
            10 => {
                self.ev_do_plat(li, DOWN_WAIT_UP_STAY, 0);
                clear(self);
            }
            12 => {
                self.ev_light_turn_on(li, 0);
                clear(self);
            }
            13 => {
                self.ev_light_turn_on(li, 255);
                clear(self);
            }
            16 => {
                self.ev_do_door(li, DOOR_CLOSE30OPEN);
                clear(self);
            }
            17 => {
                self.ev_start_light_strobing(li);
                clear(self);
            }
            19 => {
                self.ev_do_floor(li, LOWER_FLOOR);
                clear(self);
            }
            22 => {
                self.ev_do_plat(li, RAISE_TO_NEAREST_AND_CHANGE, 0);
                clear(self);
            }
            25 => {
                self.ev_do_ceiling(li, CRUSH_AND_RAISE);
                clear(self);
            }
            30 => {
                self.ev_do_floor(li, RAISE_TO_TEXTURE);
                clear(self);
            }
            35 => {
                self.ev_light_turn_on(li, 35);
                clear(self);
            }
            36 => {
                self.ev_do_floor(li, TURBO_LOWER);
                clear(self);
            }
            37 => {
                self.ev_do_floor(li, LOWER_AND_CHANGE);
                clear(self);
            }
            38 => {
                self.ev_do_floor(li, LOWER_FLOOR_TO_LOWEST);
                clear(self);
            }
            39 => {
                self.ev_teleport(li, side, thing);
                clear(self);
            }
            40 => {
                self.ev_do_ceiling(li, RAISE_TO_HIGHEST);
                self.ev_do_floor(li, LOWER_FLOOR_TO_LOWEST);
                clear(self);
            }
            44 => {
                self.ev_do_ceiling(li, LOWER_AND_CRUSH);
                clear(self);
            }
            52 => self.exit_level(),
            53 => {
                self.ev_do_plat(li, PERPETUAL_RAISE, 0);
                clear(self);
            }
            54 => {
                self.ev_stop_plat(li);
                clear(self);
            }
            56 => {
                self.ev_do_floor(li, RAISE_FLOOR_CRUSH);
                clear(self);
            }
            57 => {
                self.ev_ceiling_crush_stop(li);
                clear(self);
            }
            58 => {
                self.ev_do_floor(li, RAISE_FLOOR_24);
                clear(self);
            }
            59 => {
                self.ev_do_floor(li, RAISE_FLOOR_24_AND_CHANGE);
                clear(self);
            }
            104 => {
                self.ev_turn_tag_lights_off(li);
                clear(self);
            }
            108 => {
                self.ev_do_door(li, DOOR_BLAZERAISE);
                clear(self);
            }
            109 => {
                self.ev_do_door(li, DOOR_BLAZEOPEN);
                clear(self);
            }
            100 => {
                self.ev_build_stairs(li, true);
                clear(self);
            }
            110 => {
                self.ev_do_door(li, DOOR_BLAZECLOSE);
                clear(self);
            }
            119 => {
                self.ev_do_floor(li, RAISE_FLOOR_TO_NEAREST);
                clear(self);
            }
            121 => {
                self.ev_do_plat(li, BLAZE_DWUS, 0);
                clear(self);
            }
            124 => self.secret_exit_level(),
            125 => {
                if !is_player {
                    self.ev_teleport(li, side, thing);
                    clear(self);
                }
            }
            130 => {
                self.ev_do_floor(li, RAISE_FLOOR_TURBO);
                clear(self);
            }
            141 => {
                self.ev_do_ceiling(li, SILENT_CRUSH_AND_RAISE);
                clear(self);
            }
            // repeatable
            72 => {
                self.ev_do_ceiling(li, LOWER_AND_CRUSH);
            }
            73 => {
                self.ev_do_ceiling(li, CRUSH_AND_RAISE);
            }
            74 => {
                self.ev_ceiling_crush_stop(li);
            }
            75 => {
                self.ev_do_door(li, DOOR_CLOSE);
            }
            76 => {
                self.ev_do_door(li, DOOR_CLOSE30OPEN);
            }
            77 => {
                self.ev_do_ceiling(li, FAST_CRUSH_AND_RAISE);
            }
            79 => self.ev_light_turn_on(li, 35),
            80 => self.ev_light_turn_on(li, 0),
            81 => self.ev_light_turn_on(li, 255),
            82 => {
                self.ev_do_floor(li, LOWER_FLOOR_TO_LOWEST);
            }
            83 => {
                self.ev_do_floor(li, LOWER_FLOOR);
            }
            84 => {
                self.ev_do_floor(li, LOWER_AND_CHANGE);
            }
            86 => {
                self.ev_do_door(li, DOOR_OPEN);
            }
            87 => {
                self.ev_do_plat(li, PERPETUAL_RAISE, 0);
            }
            88 => {
                self.ev_do_plat(li, DOWN_WAIT_UP_STAY, 0);
            }
            89 => self.ev_stop_plat(li),
            90 => {
                self.ev_do_door(li, DOOR_NORMAL);
            }
            91 => {
                self.ev_do_floor(li, RAISE_FLOOR);
            }
            92 => {
                self.ev_do_floor(li, RAISE_FLOOR_24);
            }
            93 => {
                self.ev_do_floor(li, RAISE_FLOOR_24_AND_CHANGE);
            }
            94 => {
                self.ev_do_floor(li, RAISE_FLOOR_CRUSH);
            }
            95 => {
                self.ev_do_plat(li, RAISE_TO_NEAREST_AND_CHANGE, 0);
            }
            96 => {
                self.ev_do_floor(li, RAISE_TO_TEXTURE);
            }
            97 => {
                self.ev_teleport(li, side, thing);
            }
            98 => {
                self.ev_do_floor(li, TURBO_LOWER);
            }
            105 => {
                self.ev_do_door(li, DOOR_BLAZERAISE);
            }
            106 => {
                self.ev_do_door(li, DOOR_BLAZEOPEN);
            }
            107 => {
                self.ev_do_door(li, DOOR_BLAZECLOSE);
            }
            120 => {
                self.ev_do_plat(li, BLAZE_DWUS, 0);
            }
            126 => {
                if !is_player {
                    self.ev_teleport(li, side, thing);
                }
            }
            128 => {
                self.ev_do_floor(li, RAISE_FLOOR_TO_NEAREST);
            }
            129 => {
                self.ev_do_floor(li, RAISE_FLOOR_TURBO);
            }
            _ => {}
        }
    }

    /// §1.2
    pub fn use_special_line(&mut self, thing: MobjId, li: usize, side: i32) -> bool {
        let special = self.level.lines[li].special;
        if side != 0 {
            return special == 124;
        }
        let is_player = self.mobjs[thing as usize].player.is_some();
        if !is_player {
            if self.level.lines[li].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(li, thing),
            7 => {
                if self.ev_build_stairs(li, false) {
                    self.change_switch_texture(li, false);
                }
            }
            9 => {
                if self.ev_do_donut(li) {
                    self.change_switch_texture(li, false);
                }
            }
            11 => {
                self.change_switch_texture(li, false);
                self.exit_level();
            }
            14 => {
                if self.ev_do_plat(li, RAISE_AND_CHANGE, 32) {
                    self.change_switch_texture(li, false);
                }
            }
            15 => {
                if self.ev_do_plat(li, RAISE_AND_CHANGE, 24) {
                    self.change_switch_texture(li, false);
                }
            }
            18 => {
                if self.ev_do_floor(li, RAISE_FLOOR_TO_NEAREST) {
                    self.change_switch_texture(li, false);
                }
            }
            20 => {
                if self.ev_do_plat(li, RAISE_TO_NEAREST_AND_CHANGE, 0) {
                    self.change_switch_texture(li, false);
                }
            }
            21 => {
                if self.ev_do_plat(li, DOWN_WAIT_UP_STAY, 0) {
                    self.change_switch_texture(li, false);
                }
            }
            23 => {
                if self.ev_do_floor(li, LOWER_FLOOR_TO_LOWEST) {
                    self.change_switch_texture(li, false);
                }
            }
            29 => {
                if self.ev_do_door(li, DOOR_NORMAL) {
                    self.change_switch_texture(li, false);
                }
            }
            41 => {
                if self.ev_do_ceiling(li, LOWER_TO_FLOOR) {
                    self.change_switch_texture(li, false);
                }
            }
            71 => {
                if self.ev_do_floor(li, TURBO_LOWER) {
                    self.change_switch_texture(li, false);
                }
            }
            49 => {
                if self.ev_do_ceiling(li, CRUSH_AND_RAISE) {
                    self.change_switch_texture(li, false);
                }
            }
            50 => {
                if self.ev_do_door(li, DOOR_CLOSE) {
                    self.change_switch_texture(li, false);
                }
            }
            51 => {
                self.change_switch_texture(li, false);
                self.secret_exit_level();
            }
            55 => {
                if self.ev_do_floor(li, RAISE_FLOOR_CRUSH) {
                    self.change_switch_texture(li, false);
                }
            }
            101 => {
                if self.ev_do_floor(li, RAISE_FLOOR) {
                    self.change_switch_texture(li, false);
                }
            }
            102 => {
                if self.ev_do_floor(li, LOWER_FLOOR) {
                    self.change_switch_texture(li, false);
                }
            }
            103 => {
                if self.ev_do_door(li, DOOR_OPEN) {
                    self.change_switch_texture(li, false);
                }
            }
            111 => {
                if self.ev_do_door(li, DOOR_BLAZERAISE) {
                    self.change_switch_texture(li, false);
                }
            }
            112 => {
                if self.ev_do_door(li, DOOR_BLAZEOPEN) {
                    self.change_switch_texture(li, false);
                }
            }
            113 => {
                if self.ev_do_door(li, DOOR_BLAZECLOSE) {
                    self.change_switch_texture(li, false);
                }
            }
            122 => {
                if self.ev_do_plat(li, BLAZE_DWUS, 0) {
                    self.change_switch_texture(li, false);
                }
            }
            127 => {
                if self.ev_build_stairs(li, true) {
                    self.change_switch_texture(li, false);
                }
            }
            131 => {
                if self.ev_do_floor(li, RAISE_FLOOR_TURBO) {
                    self.change_switch_texture(li, false);
                }
            }
            133 | 135 | 137 => {
                if self.ev_do_locked_door(li, DOOR_BLAZEOPEN, thing) {
                    self.change_switch_texture(li, false);
                }
            }
            140 => {
                if self.ev_do_floor(li, RAISE_FLOOR_512) {
                    self.change_switch_texture(li, false);
                }
            }
            // repeatable switches
            42 => {
                if self.ev_do_door(li, DOOR_CLOSE) {
                    self.change_switch_texture(li, true);
                }
            }
            43 => {
                if self.ev_do_ceiling(li, LOWER_TO_FLOOR) {
                    self.change_switch_texture(li, true);
                }
            }
            45 => {
                if self.ev_do_floor(li, LOWER_FLOOR) {
                    self.change_switch_texture(li, true);
                }
            }
            60 => {
                if self.ev_do_floor(li, LOWER_FLOOR_TO_LOWEST) {
                    self.change_switch_texture(li, true);
                }
            }
            61 => {
                if self.ev_do_door(li, DOOR_OPEN) {
                    self.change_switch_texture(li, true);
                }
            }
            62 => {
                if self.ev_do_plat(li, DOWN_WAIT_UP_STAY, 1) {
                    self.change_switch_texture(li, true);
                }
            }
            63 => {
                if self.ev_do_door(li, DOOR_NORMAL) {
                    self.change_switch_texture(li, true);
                }
            }
            64 => {
                if self.ev_do_floor(li, RAISE_FLOOR) {
                    self.change_switch_texture(li, true);
                }
            }
            66 => {
                if self.ev_do_plat(li, RAISE_AND_CHANGE, 24) {
                    self.change_switch_texture(li, true);
                }
            }
            67 => {
                if self.ev_do_plat(li, RAISE_AND_CHANGE, 32) {
                    self.change_switch_texture(li, true);
                }
            }
            65 => {
                if self.ev_do_floor(li, RAISE_FLOOR_CRUSH) {
                    self.change_switch_texture(li, true);
                }
            }
            68 => {
                if self.ev_do_plat(li, RAISE_TO_NEAREST_AND_CHANGE, 0) {
                    self.change_switch_texture(li, true);
                }
            }
            69 => {
                if self.ev_do_floor(li, RAISE_FLOOR_TO_NEAREST) {
                    self.change_switch_texture(li, true);
                }
            }
            70 => {
                if self.ev_do_floor(li, TURBO_LOWER) {
                    self.change_switch_texture(li, true);
                }
            }
            114 => {
                if self.ev_do_door(li, DOOR_BLAZERAISE) {
                    self.change_switch_texture(li, true);
                }
            }
            115 => {
                if self.ev_do_door(li, DOOR_BLAZEOPEN) {
                    self.change_switch_texture(li, true);
                }
            }
            116 => {
                if self.ev_do_door(li, DOOR_BLAZECLOSE) {
                    self.change_switch_texture(li, true);
                }
            }
            123 => {
                if self.ev_do_plat(li, BLAZE_DWUS, 0) {
                    self.change_switch_texture(li, true);
                }
            }
            132 => {
                if self.ev_do_floor(li, RAISE_FLOOR_TURBO) {
                    self.change_switch_texture(li, true);
                }
            }
            99 | 134 | 136 => {
                if self.ev_do_locked_door(li, DOOR_BLAZEOPEN, thing) {
                    self.change_switch_texture(li, true);
                }
            }
            138 => {
                self.ev_light_turn_on(li, 255);
                self.change_switch_texture(li, true);
            }
            139 => {
                self.ev_light_turn_on(li, 35);
                self.change_switch_texture(li, true);
            }
            _ => {}
        }
        true
    }

    /// §10 switches
    pub fn change_switch_texture(&mut self, li: usize, use_again: bool) {
        if !use_again {
            self.level.lines[li].special = 0;
        }
        let sn = self.level.lines[li].sidenum[0];
        if sn < 0 {
            return;
        }
        let side = sn as u16 as usize;
        let (top, mid, bot) = {
            let s = &self.level.sides[side];
            (s.toptexture, s.midtexture, s.bottomtexture)
        };
        // the sound comes from the sector stored in the first place
        let snd_origin = self.buttons.first().and_then(|b| if b.timer > 0 { b.sector } else { None });
        for i in 0..self.switchlist.len() {
            let t = self.switchlist[i];
            let other = self.switchlist[i ^ 1];
            for (where_, cur) in [(0, top), (1, mid), (2, bot)] {
                if cur == t {
                    match snd_origin {
                        Some(sec) => self.start_sector_sound(sec, sfx::SWTCHN),
                        None => self.start_sound(None, sfx::SWTCHN),
                    }
                    let s = &mut self.level.sides[side];
                    match where_ {
                        0 => s.toptexture = other,
                        1 => s.midtexture = other,
                        _ => s.bottomtexture = other,
                    }
                    if use_again {
                        self.start_button(li, where_, t, 35);
                    }
                    return;
                }
            }
        }
    }

    fn start_button(&mut self, li: usize, where_: i32, texture: i32, time: i32) {
        for b in &self.buttons {
            if b.timer > 0 && b.line == li {
                return;
            }
        }
        let sector = Some(self.level.lines[li].frontsector);
        for b in self.buttons.iter_mut() {
            if b.timer == 0 {
                *b = Button { line: li, where_, texture, timer: time, sector };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    /// §9 teleport
    pub fn ev_teleport(&mut self, li: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing as usize].flags & mf::MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.level.lines[li].tag;
        for i in 0..self.level.numsectors {
            if self.level.sectors[i].tag != tag {
                continue;
            }
            // first teleport destination in order of creation in this sector
            let mut dest = None;
            for t in &self.thinkers {
                if let ThinkerKind::Mobj(id) = t.kind {
                    let m = &self.mobjs[id as usize];
                    if m.removed || m.type_ != mt::TELEPORT_DESTINATION {
                        continue;
                    }
                    if self.level.subsectors[m.subsector].sector == i {
                        dest = Some(id);
                        break;
                    }
                }
            }
            let dest = match dest {
                Some(d) => d,
                None => continue,
            };
            let (oldx, oldy, oldz) = {
                let m = &self.mobjs[thing as usize];
                (m.x, m.y, m.z)
            };
            let (dx, dy, dangle) = {
                let d = &self.mobjs[dest as usize];
                (d.x, d.y, d.angle)
            };
            // f before the teleport, for racers
            let racer_f = if self.mobjs[thing as usize].racer.is_some() { Some(self.racer_f(thing)) } else { None };
            if !self.teleport_move(thing, dx, dy) {
                return false;
            }
            {
                let m = &mut self.mobjs[thing as usize];
                m.z = m.floorz;
            }
            if let Some(p) = self.mobjs[thing as usize].player {
                let z = self.mobjs[thing as usize].z;
                self.players[p].viewz = z.wrapping_add(self.players[p].viewheight);
            }
            let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TELEPORT_FOG);
            self.start_sound(Some(fog), sfx::TELEPT);
            let an = (dangle >> ANGLETOFINESHIFT) as usize;
            let z = self.mobjs[thing as usize].z;
            let fog = self.spawn_mobj(dx.wrapping_add(20 * finecosine(an)), dy.wrapping_add(20 * finesine(an)), z, mt::TELEPORT_FOG);
            self.start_sound(Some(fog), sfx::TELEPT);
            if self.mobjs[thing as usize].player.is_some() && racer_f.is_none() {
                self.mobjs[thing as usize].reactiontime = 18;
            }
            {
                let m = &mut self.mobjs[thing as usize];
                m.angle = dangle;
                m.momx = 0;
                m.momy = 0;
                m.momz = 0;
            }
            if let Some(f) = racer_f {
                self.set_racer_fg(thing, f, 0);
                if let Some(r) = self.mobjs[thing as usize].racer {
                    self.kart.racers[r].camera_snap += 1;
                    self.note("racer teleported");
                }
            }
            return true;
        }
        false
    }

    /// §3.2 standing in a special sector. In a race only secrets count.
    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = match self.players[p].mo {
            Some(m) => m,
            None => return,
        };
        let (z, ss) = {
            let m = &self.mobjs[mo as usize];
            (m.z, m.subsector)
        };
        let sec = self.level.subsectors[ss].sector;
        if z != self.level.sectors[sec].floorheight {
            return;
        }
        if self.level.sectors[sec].special == 9 {
            self.players[p].secretcount += 1;
            self.level.sectors[sec].special = 0;
        }
    }

    /// §12 start of a level
    pub fn spawn_specials(&mut self) {
        self.leveltimer = if self.deathmatch != 0 && self.timelimit > 0 { Some(self.timelimit * 60 * 35) } else { None };
        for s in 0..self.level.numsectors {
            let sp = self.level.sectors[s].special;
            if sp == 0 {
                continue;
            }
            match sp {
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, 15, false),
                3 => self.spawn_strobe_flash(s, 35, false),
                4 => {
                    self.spawn_strobe_flash(s, 15, false);
                    self.level.sectors[s].special = 4;
                }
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
        self.linespeciallist.clear();
        for (i, l) in self.level.lines.iter().enumerate() {
            if l.special == 48 {
                self.linespeciallist.push(i);
            }
        }
        if self.linespeciallist.len() > 64 {
            crate::fatal("Too many scrolling wall linedefs");
        }
        self.activeceilings = vec![None; 30];
        self.activeplats = vec![None; 30];
        self.buttons = vec![Button { line: 0, where_: 0, texture: 0, timer: 0, sector: None }; 16];
    }

    /// §11 and §10 at the end of each tic
    pub fn update_specials(&mut self) {
        if let Some(t) = self.leveltimer.as_mut() {
            *t -= 1;
            if *t == 0 {
                self.exit_level();
            }
        }
        // animations: shown pictures
        let lt = self.leveltime;
        let mut tt = std::mem::take(&mut self.tex_trans);
        let mut ft = std::mem::take(&mut self.flat_trans);
        for a in &self.animations {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                if a.istexture {
                    if let Some(x) = tt.get_mut(i as usize) {
                        *x = pic;
                    }
                } else if let Some(x) = ft.get_mut(i as usize) {
                    *x = pic;
                }
            }
        }
        self.tex_trans = tt;
        self.flat_trans = ft;
        // scrolling walls
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k];
            if self.level.lines[li].special != 48 {
                continue;
            }
            let sn = self.level.lines[li].sidenum[0];
            if sn >= 0 {
                let s = &mut self.level.sides[sn as u16 as usize];
                s.textureoffset = s.textureoffset.wrapping_add(FRACUNIT);
            }
        }
        // switches that return
        let n = self.buttons.len();
        for i in 0..n {
            if self.buttons[i].timer > 0 {
                self.buttons[i].timer -= 1;
                if self.buttons[i].timer == 0 {
                    let b = self.buttons[i].clone();
                    let sn = self.level.lines[b.line].sidenum[0];
                    if sn >= 0 {
                        let s = &mut self.level.sides[sn as u16 as usize];
                        match b.where_ {
                            0 => s.toptexture = b.texture,
                            1 => s.midtexture = b.texture,
                            _ => s.bottomtexture = b.texture,
                        }
                    }
                    let x = if i + 1 < n { self.buttons[i + 1].timer } else { 0 };
                    self.sounds.push(SoundEvent::Start { origin: SoundOrigin::Switch(i), sfx: sfx::SWTCHN, x, y: 0 });
                    self.buttons[i] = Button { line: 0, where_: 0, texture: 0, timer: 0, sector: None };
                }
            }
        }
    }

    /// Set up animation cycles and the switch list, once at program start.
    pub fn init_picture_animations(&mut self) {
        self.animations.clear();
        for &(istex, first, last, speed) in ANIMATIONS.iter() {
            if istex {
                let f = match self.assets.texture_num_str(first) {
                    Some(n) => n,
                    None => continue,
                };
                let l = match self.assets.texture_num_str(last) {
                    Some(n) => n,
                    None => crate::fatal(&format!("animation {} has no last picture", first)),
                };
                let numpics = l - f + 1;
                if numpics < 2 {
                    crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
                }
                self.animations.push(Anim { istexture: true, picnum: l, basepic: f, numpics, speed });
            } else {
                let f = match self.wad.check_num(first) {
                    Some(_) => self.assets.flat_num(&self.wad, first),
                    None => continue,
                };
                let l = self.assets.flat_num(&self.wad, last);
                let numpics = l - f + 1;
                if numpics < 2 {
                    crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
                }
                self.animations.push(Anim { istexture: false, picnum: l, basepic: f, numpics, speed });
            }
        }
        let episode = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
        };
        self.switchlist.clear();
        for &(off, on, game) in SWITCHES.iter() {
            if game <= episode {
                let a = match self.assets.texture_num_str(off) {
                    Some(n) => n,
                    None => crate::fatal(&format!("R_TextureNumForName: {} not found", off)),
                };
                let b = match self.assets.texture_num_str(on) {
                    Some(n) => n,
                    None => crate::fatal(&format!("R_TextureNumForName: {} not found", on)),
                };
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
    }
}
