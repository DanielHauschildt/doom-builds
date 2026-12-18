//! Line and sector specials, switches, teleports, animations (chapter 08 §1-§3, §9-§12).
#![allow(dead_code)]
use super::*;
use super::movers::*;
use super::maputl::point_on_line_side;

/// Specials that have an effect when used (VARIANT §3).
pub fn is_use_special(s: i32) -> bool {
    matches!(s, 1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 | 7 | 9 | 11 | 14 | 15 | 18 | 20 | 21 | 23 | 29 | 41 | 71 | 49 | 50
        | 51 | 55 | 101 | 102 | 103 | 111 | 112 | 113 | 122 | 127 | 131 | 133 | 135 | 137 | 140 | 42 | 43 | 45 | 60 | 61 | 62 | 63
        | 64 | 66 | 67 | 65 | 68 | 69 | 70 | 114 | 115 | 116 | 123 | 132 | 99 | 134 | 136 | 138 | 139)
}

impl Game {
    // ---------- §1.1 crossing ----------
    pub fn cross_special_line(&mut self, li: usize, side: i32, thing: Mid) {
        let is_player = self.mobjs[thing].player.is_some();
        let special = self.lv.lines[li].special;
        if !is_player {
            if matches!(self.mobjs[thing].typ, MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT) { return; }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) { return; }
        }
        let tag = self.lv.lines[li].tag;
        let once = |g: &mut Game| g.lv.lines[li].special = 0;
        match special {
            2 => { self.ev_do_door(Some(li), tag, DOOR_OPEN); once(self); }
            3 => { self.ev_do_door(Some(li), tag, DOOR_CLOSE); once(self); }
            4 => { self.ev_do_door(Some(li), tag, DOOR_NORMAL); once(self); }
            5 => { self.ev_do_floor(Some(li), tag, FL_RAISE); once(self); }
            6 => { self.ev_do_ceiling(tag, CL_FASTCRUSHRAISE); once(self); }
            8 => { self.ev_build_stairs(tag, false); once(self); }
            10 => { self.ev_do_plat(li, PL_DWUS, 0); once(self); }
            12 => { self.ev_light_turn_on(tag, 0); once(self); }
            13 => { self.ev_light_turn_on(tag, 255); once(self); }
            16 => { self.ev_do_door(Some(li), tag, DOOR_CLOSE30OPEN); once(self); }
            17 => { self.ev_start_light_strobing(tag); once(self); }
            19 => { self.ev_do_floor(Some(li), tag, FL_LOWER); once(self); }
            22 => { self.ev_do_plat(li, PL_RAISENEARESTCHANGE, 0); once(self); }
            25 => { self.ev_do_ceiling(tag, CL_CRUSHRAISE); once(self); }
            30 => { self.ev_do_floor(Some(li), tag, FL_RAISETEXTURE); once(self); }
            35 => { self.ev_light_turn_on(tag, 35); once(self); }
            36 => { self.ev_do_floor(Some(li), tag, FL_TURBOLOWER); once(self); }
            37 => { self.ev_do_floor(Some(li), tag, FL_LOWERCHANGE); once(self); }
            38 => { self.ev_do_floor(Some(li), tag, FL_LOWEST); once(self); }
            39 => { self.ev_teleport(li, side, thing); once(self); }
            40 => { self.ev_do_ceiling(tag, CL_RAISETOHIGHEST); self.ev_do_floor(Some(li), tag, FL_LOWEST); once(self); }
            44 => { self.ev_do_ceiling(tag, CL_LOWERANDCRUSH); once(self); }
            52 => self.exit_level(),
            53 => { self.ev_do_plat(li, PL_PERPETUAL, 0); once(self); }
            54 => { self.ev_stop_plat(tag); once(self); }
            56 => { self.ev_do_floor(Some(li), tag, FL_RAISECRUSH); once(self); }
            57 => { self.ev_ceiling_crush_stop(tag); once(self); }
            58 => { self.ev_do_floor(Some(li), tag, FL_RAISE24); once(self); }
            59 => { self.ev_do_floor(Some(li), tag, FL_RAISE24CHANGE); once(self); }
            104 => { self.ev_turn_tag_lights_off(tag); once(self); }
            108 => { self.ev_do_door(Some(li), tag, DOOR_BLAZERAISE); once(self); }
            109 => { self.ev_do_door(Some(li), tag, DOOR_BLAZEOPEN); once(self); }
            100 => { self.ev_build_stairs(tag, true); once(self); }
            110 => { self.ev_do_door(Some(li), tag, DOOR_BLAZECLOSE); once(self); }
            119 => { self.ev_do_floor(Some(li), tag, FL_RAISENEAREST); once(self); }
            121 => { self.ev_do_plat(li, PL_BLAZEDWUS, 0); once(self); }
            124 => self.secret_exit_level(),
            125 => if !is_player { self.ev_teleport(li, side, thing); once(self); },
            130 => { self.ev_do_floor(Some(li), tag, FL_RAISETURBO); once(self); }
            141 => { self.ev_do_ceiling(tag, CL_SILENTCRUSHRAISE); once(self); }
            72 => { self.ev_do_ceiling(tag, CL_LOWERANDCRUSH); }
            73 => { self.ev_do_ceiling(tag, CL_CRUSHRAISE); }
            74 => { self.ev_ceiling_crush_stop(tag); }
            75 => { self.ev_do_door(Some(li), tag, DOOR_CLOSE); }
            76 => { self.ev_do_door(Some(li), tag, DOOR_CLOSE30OPEN); }
            77 => { self.ev_do_ceiling(tag, CL_FASTCRUSHRAISE); }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => { self.ev_do_floor(Some(li), tag, FL_LOWEST); }
            83 => { self.ev_do_floor(Some(li), tag, FL_LOWER); }
            84 => { self.ev_do_floor(Some(li), tag, FL_LOWERCHANGE); }
            86 => { self.ev_do_door(Some(li), tag, DOOR_OPEN); }
            87 => { self.ev_do_plat(li, PL_PERPETUAL, 0); }
            88 => { self.ev_do_plat(li, PL_DWUS, 0); }
            89 => self.ev_stop_plat(tag),
            90 => { self.ev_do_door(Some(li), tag, DOOR_NORMAL); }
            91 => { self.ev_do_floor(Some(li), tag, FL_RAISE); }
            92 => { self.ev_do_floor(Some(li), tag, FL_RAISE24); }
            93 => { self.ev_do_floor(Some(li), tag, FL_RAISE24CHANGE); }
            94 => { self.ev_do_floor(Some(li), tag, FL_RAISECRUSH); }
            95 => { self.ev_do_plat(li, PL_RAISENEARESTCHANGE, 0); }
            96 => { self.ev_do_floor(Some(li), tag, FL_RAISETEXTURE); }
            97 => { self.ev_teleport(li, side, thing); }
            98 => { self.ev_do_floor(Some(li), tag, FL_TURBOLOWER); }
            105 => { self.ev_do_door(Some(li), tag, DOOR_BLAZERAISE); }
            106 => { self.ev_do_door(Some(li), tag, DOOR_BLAZEOPEN); }
            107 => { self.ev_do_door(Some(li), tag, DOOR_BLAZECLOSE); }
            120 => { self.ev_do_plat(li, PL_BLAZEDWUS, 0); }
            126 => if !is_player { self.ev_teleport(li, side, thing); },
            128 => { self.ev_do_floor(Some(li), tag, FL_RAISENEAREST); }
            129 => { self.ev_do_floor(Some(li), tag, FL_RAISETURBO); }
            _ => {}
        }
    }

    // ---------- §1.2 using ----------
    pub fn use_special_line(&mut self, thing: Mid, li: usize, side: i32) -> bool {
        let special = self.lv.lines[li].special;
        if side != 0 {
            return special == 124;
        }
        if self.mobjs[thing].player.is_none() {
            if self.lv.lines[li].flags & level::ML_SECRET != 0 { return false; }
            if !matches!(special, 1 | 32 | 33 | 34) { return false; }
        }
        let tag = self.lv.lines[li].tag;
        macro_rules! sw { ($e:expr, $again:expr) => { if $e { self.change_switch_texture(li, $again); } } }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(li, thing),
            7 => sw!(self.ev_build_stairs(tag, false), false),
            9 => sw!(self.ev_do_donut(tag), false),
            11 => { self.change_switch_texture(li, false); self.exit_level(); }
            14 => sw!(self.ev_do_plat(li, PL_RAISECHANGE, 32), false),
            15 => sw!(self.ev_do_plat(li, PL_RAISECHANGE, 24), false),
            18 => sw!(self.ev_do_floor(Some(li), tag, FL_RAISENEAREST), false),
            20 => sw!(self.ev_do_plat(li, PL_RAISENEARESTCHANGE, 0), false),
            21 => sw!(self.ev_do_plat(li, PL_DWUS, 0), false),
            23 => sw!(self.ev_do_floor(Some(li), tag, FL_LOWEST), false),
            29 => sw!(self.ev_do_door(Some(li), tag, DOOR_NORMAL), false),
            41 => sw!(self.ev_do_ceiling(tag, CL_LOWERTOFLOOR), false),
            71 => sw!(self.ev_do_floor(Some(li), tag, FL_TURBOLOWER), false),
            49 => sw!(self.ev_do_ceiling(tag, CL_CRUSHRAISE), false),
            50 => sw!(self.ev_do_door(Some(li), tag, DOOR_CLOSE), false),
            51 => { self.change_switch_texture(li, false); self.secret_exit_level(); }
            55 => sw!(self.ev_do_floor(Some(li), tag, FL_RAISECRUSH), false),
            101 => sw!(self.ev_do_floor(Some(li), tag, FL_RAISE), false),
            102 => sw!(self.ev_do_floor(Some(li), tag, FL_LOWER), false),
            103 => sw!(self.ev_do_door(Some(li), tag, DOOR_OPEN), false),
            111 => sw!(self.ev_do_door(Some(li), tag, DOOR_BLAZERAISE), false),
            112 => sw!(self.ev_do_door(Some(li), tag, DOOR_BLAZEOPEN), false),
            113 => sw!(self.ev_do_door(Some(li), tag, DOOR_BLAZECLOSE), false),
            122 => sw!(self.ev_do_plat(li, PL_BLAZEDWUS, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor(Some(li), tag, FL_RAISETURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(li, DOOR_BLAZEOPEN, thing), false),
            140 => sw!(self.ev_do_floor(Some(li), tag, FL_RAISE512), false),
            42 => sw!(self.ev_do_door(Some(li), tag, DOOR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(tag, CL_LOWERTOFLOOR), true),
            45 => sw!(self.ev_do_floor(Some(li), tag, FL_LOWER), true),
            60 => sw!(self.ev_do_floor(Some(li), tag, FL_LOWEST), true),
            61 => sw!(self.ev_do_door(Some(li), tag, DOOR_OPEN), true),
            62 => sw!(self.ev_do_plat(li, PL_DWUS, 1), true),
            63 => sw!(self.ev_do_door(Some(li), tag, DOOR_NORMAL), true),
            64 => sw!(self.ev_do_floor(Some(li), tag, FL_RAISE), true),
            66 => sw!(self.ev_do_plat(li, PL_RAISECHANGE, 24), true),
            67 => sw!(self.ev_do_plat(li, PL_RAISECHANGE, 32), true),
            65 => sw!(self.ev_do_floor(Some(li), tag, FL_RAISECRUSH), true),
            68 => sw!(self.ev_do_plat(li, PL_RAISENEARESTCHANGE, 0), true),
            69 => sw!(self.ev_do_floor(Some(li), tag, FL_RAISENEAREST), true),
            70 => sw!(self.ev_do_floor(Some(li), tag, FL_TURBOLOWER), true),
            114 => sw!(self.ev_do_door(Some(li), tag, DOOR_BLAZERAISE), true),
            115 => sw!(self.ev_do_door(Some(li), tag, DOOR_BLAZEOPEN), true),
            116 => sw!(self.ev_do_door(Some(li), tag, DOOR_BLAZECLOSE), true),
            123 => sw!(self.ev_do_plat(li, PL_BLAZEDWUS, 0), true),
            132 => sw!(self.ev_do_floor(Some(li), tag, FL_RAISETURBO), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(li, DOOR_BLAZEOPEN, thing), true),
            138 => { self.ev_light_turn_on(tag, 255); self.change_switch_texture(li, true); }
            139 => { self.ev_light_turn_on(tag, 35); self.change_switch_texture(li, true); }
            _ => {}
        }
        true
    }

    // ---------- §1.3 shooting ----------
    pub fn shoot_special_line(&mut self, thing: Mid, li: usize) {
        let special = self.lv.lines[li].special;
        if self.mobjs[thing].player.is_none() && special != 46 { return; }
        let tag = self.lv.lines[li].tag;
        match special {
            24 => { self.ev_do_floor(Some(li), tag, FL_RAISE); self.change_switch_texture(li, false); }
            46 => { self.ev_do_door(Some(li), tag, DOOR_OPEN); self.change_switch_texture(li, true); }
            47 => { self.ev_do_plat(li, PL_RAISENEARESTCHANGE, 0); self.change_switch_texture(li, false); }
            _ => {}
        }
    }

    // ---------- §9 teleport ----------
    /// The destination of a teleport line now (step 1), if any.
    pub fn teleport_dest(&self, li: usize) -> Option<Mid> {
        let tag = self.lv.lines[li].tag;
        for s in 0..self.lv.sectors.len() {
            if self.lv.sectors[s].tag != tag { continue; }
            for (i, m) in self.mobjs.iter().enumerate() {
                if m.removed || m.typ != MT_TELEPORTMAN { continue; }
                if self.lv.subsectors[m.subsector].sector != s { continue; }
                return Some(i);
            }
        }
        None
    }

    pub fn ev_teleport(&mut self, li: usize, side: i32, thing: Mid) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 { return false; }
        if side == 1 { return false; }
        let dest = match self.teleport_dest(li) { Some(d) => d, None => return false };
        let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
        let (dx, dy, dangle) = (self.mobjs[dest].x, self.mobjs[dest].y, self.mobjs[dest].angle);
        if !self.teleport_move(thing, dx, dy) { return false; }
        let fz = self.mobjs[thing].floorz;
        self.mobjs[thing].z = fz;
        if let Some(p) = self.mobjs[thing].player {
            self.players[p].viewz = fz.wrapping_add(self.players[p].viewheight);
        }
        let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TFOG);
        self.start_sound(Some(fog), sound_num("telept"));
        let an = (dangle >> 19) as usize;
        let fog = self.spawn_mobj(dx.wrapping_add(20 * finecosine(an)), dy.wrapping_add(20 * finesine(an)), fz, MT_TFOG);
        self.start_sound(Some(fog), sound_num("telept"));
        if self.mobjs[thing].player.is_some() { self.mobjs[thing].reactiontime = 18; }
        let m = &mut self.mobjs[thing];
        m.angle = dangle;
        m.momx = 0; m.momy = 0; m.momz = 0;
        // VARIANT §2.5: a new route from the new place
        if let Some(p) = self.mobjs[thing].player {
            if self.players[p].mo == Some(thing) {
                self.players[p].teleports = self.players[p].teleports.wrapping_add(1);
                self.make_route(p);
            }
        }
        true
    }

    // ---------- §10 switches ----------
    pub fn change_switch_texture(&mut self, li: usize, use_again: bool) {
        if !use_again { self.lv.lines[li].special = 0; }
        let sn = self.lv.lines[li].sidenum[0] as usize;
        let (top, mid, bot) = { let s = &self.lv.sides[sn]; (s.toptexture, s.midtexture, s.bottomtexture) };
        let origin = if self.buttonlist[0].btimer != 0 { match self.buttonlist[0].soundorg { Some(s) => sound::Origin::Sector(s), None => sound::Origin::None } } else { sound::Origin::None };
        let n = self.res.switchlist.len();
        for i in 0..n {
            let t = self.res.switchlist[i];
            let other = self.res.switchlist[i ^ 1];
            let which = if t == top { 0 } else if t == mid { 1 } else if t == bot { 2 } else { continue };
            self.start_sound_at(origin, sound_num("swtchn"));
            let s = &mut self.lv.sides[sn];
            match which { 0 => s.toptexture = other, 1 => s.midtexture = other, _ => s.bottomtexture = other }
            if use_again { self.start_button(li, which, t, 35); }
            return;
        }
    }

    fn start_button(&mut self, li: usize, w: i32, texture: i32, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == li { return; }
        }
        let fs = self.lv.lines[li].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                *b = Button { line: li, wherewhich: w, btexture: texture, btimer: time, soundorg: Some(fs), used: true };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---------- §11, §1 step 3: end of tic ----------
    pub fn update_specials(&mut self) {
        if self.levels_timer {
            self.levels_timecount -= 1;
            if self.levels_timecount == 0 { self.exit_level(); }
        }
        let lt = self.leveltime;
        for k in 0..self.res.anims.len() {
            let (istex, base, num, speed) = self.res.anims[k];
            for i in base..base + num {
                let pic = base + ((lt / speed + i) % num);
                if istex { self.res.texturetranslation[i as usize] = pic; } else { self.res.flattranslation[i as usize] = pic; }
            }
        }
        for k in 0..self.scrollers.len() {
            let li = self.scrollers[k];
            if self.lv.lines[li].special == 48 {
                let sn = self.lv.lines[li].sidenum[0] as usize;
                self.lv.sides[sn].textureoffset = self.lv.sides[sn].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sn = self.lv.lines[b.line].sidenum[0] as usize;
                    let s = &mut self.lv.sides[sn];
                    match b.wherewhich { 0 => s.toptexture = b.btexture, 1 => s.midtexture = b.btexture, _ => s.bottomtexture = b.btexture }
                    self.start_sound_at(sound::Origin::Button(i), sound_num("swtchn"));
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    /// Where the sound of a returning switch comes from (chapter 08 §10).
    pub fn button_sound_pos(&self, i: usize) -> (Fixed, Fixed) {
        if i + 1 < 16 { (self.buttonlist[i + 1].btimer, 0) } else { (0, 0) }
    }

    // ---------- §12 start of a level ----------
    pub fn spawn_specials(&mut self) {
        self.levels_timer = false;
        if self.deathmatch != 0 && self.timelimit > 0 {
            self.levels_timer = true;
            self.levels_timecount = 2100 * self.timelimit;
        }
        for s in 0..self.lv.sectors.len() {
            match self.lv.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe(s, 15, false),
                3 => self.spawn_strobe(s, 35, false),
                4 => { self.spawn_strobe(s, 15, false); self.lv.sectors[s].special = 4; }
                8 => self.spawn_glow(s),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe(s, 35, true),
                13 => self.spawn_strobe(s, 15, true),
                14 => self.spawn_door_raise_in_5(s),
                17 => self.spawn_fire(s),
                _ => {}
            }
        }
        self.scrollers.clear();
        for li in 0..self.lv.lines.len() {
            if self.lv.lines[li].special == 48 {
                if self.scrollers.len() >= 64 { crate::fatal("Too many scrolling wall linedefs"); }
                self.scrollers.push(li);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }

    pub fn line_side_of(&self, x: Fixed, y: Fixed, li: usize) -> i32 { point_on_line_side(x, y, &self.lv.lines[li]) }
}
