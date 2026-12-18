//! Game flow (chapter 01 §3-§7), recordings (chapter 12 §1-§3).
use super::mobj::*;
use super::*;
use crate::tables::*;

pub const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
pub const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150,
    300, 330, 420, 300, 180, 120, 30,
];
const DEMOMARKER: u8 = 0x80;
const TURBOTHRESHOLD: i8 = 0x32;

impl Game {
    /// Par time in seconds for (episode, map), None if there is none (chapter 01 §6.5).
    /// MAP33 returns the raw value of the original.
    pub fn par_time_raw(&self, episode: i32, map: i32) -> Option<i64> {
        if self.mode == Mode::Commercial {
            if (1..=32).contains(&map) {
                return Some(CPARS[(map - 1) as usize] as i64 * 35);
            }
            if map == 33 {
                return Some(-168538955);
            }
            return None;
        }
        if (1..=3).contains(&episode) && (1..=9).contains(&map) {
            return Some(PARS[episode as usize][map as usize] as i64 * 35);
        }
        if episode == 4 && (1..=9).contains(&map) {
            return Some(CPARS[map as usize] as i64 * 35);
        }
        None
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.mode == Mode::Commercial && self.wad.check_num("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    /// G_InitNew (chapter 01 §4.1)
    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.s_resume();
        }
        if skill > 4 {
            skill = 4;
        }
        if self.version >= Version::Ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            if episode < 1 {
                episode = 1;
            }
            if episode > 3 {
                episode = 3;
            }
        }
        if self.mode == Mode::Shareware && episode > 1 {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && self.mode != Mode::Commercial {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in 477..=489 {
                self.info.states[i as usize].tics >>= 1;
            }
            self.info.mobjinfo[MT_BARONSHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[MT_CACODEMONSHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[MT_IMPSHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in 477..=489 {
                self.info.states[i as usize].tics <<= 1;
            }
            self.info.mobjinfo[MT_BARONSHOT].speed = 15 * FRACUNIT;
            self.info.mobjinfo[MT_CACODEMONSHOT].speed = 10 * FRACUNIT;
            self.info.mobjinfo[MT_IMPSHOT].speed = 10 * FRACUNIT;
        }
        for i in 0..4 {
            self.players[i].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let skyname = if self.mode == Mode::Commercial {
            if map < 12 {
                "SKY1"
            } else if map < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match episode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.res.texture_num_for_name(skyname.as_bytes());
        self.do_load_level();
    }

    /// G_DoLoadLevel (chapter 01 §4.2)
    pub fn do_load_level(&mut self) {
        self.wipe_requested = true;
        self.gamestate = GameState::Level;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
            self.players[i].turbo_mark = false;
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.input.clear_held();
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
        self.timeloop_after_level_start();
    }

    /// P_SetupLevel (chapter 03 §3)
    pub fn setup_level(&mut self) {
        self.timeloop_before_level_start();
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for i in 0..4 {
            self.players[i].killcount = 0;
            self.players[i].secretcount = 0;
            self.players[i].itemcount = 0;
            self.players[i].mo = None;
            self.players[i].attacker = None;
        }
        let cp = self.consoleplayer;
        self.players[cp].viewz = 1;
        self.s_start();
        self.mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        self.tmthing = None;
        self.linetarget = None;
        self.soundtarget = None;
        self.braintargets.clear();
        self.braintargeton = 0;
        let name = self.map_lump_name(self.gameepisode, self.gamemap);
        let Some(lumpnum) = self.wad.check_num(&name) else {
            crate::fatal(&format!("W_GetNumForName: {} not found!", name));
        };
        self.leveltime = 0;
        self.load_map(lumpnum);
        self.bodyque.clear();
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        let things = self.lev.things.clone();
        for t in things {
            self.spawn_map_thing(t);
        }
        self.timeloop_spawn_ghost_bodies();
        if self.deathmatch != 0 {
            for i in 0..4 {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i);
                }
            }
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
    }

    /// Spawn-spot test (chapter 04 §7.2, §7.3).
    pub fn check_spot(&mut self, pn: usize, mthing: MapThing) -> bool {
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let Some(mo) = self.players[pn].mo else {
            for i in 0..pn {
                if !self.playeringame[i] {
                    continue;
                }
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m].x == x && self.mobjs[m].y == y {
                        return false;
                    }
                }
            }
            return true;
        };
        if !self.check_position(mo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[self.bodyqueslot % 32];
            self.remove_mobj(old);
        }
        if self.bodyque.len() < 32 {
            self.bodyque.push(mo);
        } else {
            self.bodyque[self.bodyqueslot % 32] = mo;
        }
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let fz = self.lev.sectors[self.lev.subsectors[ss].sector].floorheight;
        const SHIFT: [(i32, i32); 8] = [
            (1310700, 500),
            (926460, 927160),
            (-500, 1310700),
            (-927160, 926460),
            (500, 876761216),
            (1311720, -1309700),
            (500, 500),
            (927160, 1311720),
        ];
        let idx = ((mthing.angle as i32 / 45) & 7) as usize;
        let (dx, dy) = SHIFT[idx];
        let fog = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fz, MT_TELEPORTFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound(sound::Origin::Mobj(fog), SFX_TELEPT);
        }
        true
    }

    pub fn deathmatch_spawn_player(&mut self, pn: usize) {
        let sel = self.deathmatchstarts.len();
        if sel < 4 {
            crate::fatal(&format!("Only {} deathmatch spots, 4 required", sel));
        }
        for _ in 0..20 {
            let i = (self.rng.p_random() as usize) % sel;
            let mut spot = self.deathmatchstarts[i];
            if self.check_spot(pn, spot) {
                spot.type_ = pn as i16 + 1;
                self.spawn_player(spot);
                return;
            }
        }
        let s = self.playerstarts[pn];
        self.spawn_player(s);
    }

    /// G_DoReborn (chapter 01 §5.1)
    fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = if self.timeloop.active { GameAction::NewLoop(false) } else { GameAction::LoadLevel };
            return;
        }
        if let Some(mo) = self.players[pn].mo {
            self.mobjs[mo].player = None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(pn);
            return;
        }
        let own = self.playerstarts[pn];
        if self.check_spot(pn, own) {
            self.spawn_player(own);
            return;
        }
        for i in 0..4 {
            let mut s = self.playerstarts[i];
            if self.check_spot(pn, s) {
                s.type_ = pn as i16 + 1;
                self.spawn_player(s);
                return;
            }
        }
        self.spawn_player(own);
    }

    fn player_finish_level(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.powers = [0; 6];
        pl.cards = [false; 6];
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        if let Some(mo) = pl.mo {
            self.mobjs[mo].flags &= !MF_SHADOWED;
        }
    }

    /// G_DoCompleted (chapter 01 §6.2)
    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        let total = self.timeloop_on_completed();
        for i in 0..4 {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        if self.automapactive {
            self.am_stop();
        }
        if self.mode != Mode::Commercial {
            if self.gamemap == 8 {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for i in 0..4 {
                    self.players[i].didsecret = true;
                }
            }
        }
        let cp = self.consoleplayer;
        self.wminfo.didsecret = self.players[cp].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.mode == Mode::Commercial {
            if self.secretexit {
                match self.gamemap {
                    15 => self.wminfo.next = 30,
                    31 => self.wminfo.next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => self.wminfo.next = 15,
                    _ => self.wminfo.next = self.gamemap,
                }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode {
                1 => self.wminfo.next = 3,
                2 => self.wminfo.next = 5,
                3 => self.wminfo.next = 6,
                4 => self.wminfo.next = 2,
                _ => {}
            }
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        if let Some(p) = self.par_time_raw(self.gameepisode, self.gamemap) {
            self.wminfo.partime = p as i32;
        }
        self.wminfo.pnum = cp as i32;
        for i in 0..4 {
            let pl = &self.players[i];
            let w = &mut self.wminfo.plyr[i];
            w.in_ = self.playeringame[i];
            w.skills = pl.killcount;
            w.sitems = pl.itemcount;
            w.ssecret = pl.secretcount;
            w.stime = self.leveltime;
            w.frags = pl.frags;
        }
        if let Some(t) = total {
            self.wminfo.plyr[0].stime = t;
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }

    /// G_WorldDone (chapter 01 §6.4), called when the intermission ends.
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            let cp = self.consoleplayer;
            self.players[cp].didsecret = true;
        }
        if self.mode == Mode::Commercial {
            match self.gamemap {
                15 | 31 => {
                    if self.secretexit {
                        self.f_start_finale();
                    }
                }
                6 | 11 | 20 | 30 => self.f_start_finale(),
                _ => {}
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    /// G_DeferedInitNew
    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..4 {
            self.playeringame[i] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    // ---- recordings ----
    pub fn defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let Some(l) = self.wad.check_num(&self.defdemoname) else {
            crate::fatal(&format!("W_GetNumForName: {} not found!", self.defdemoname));
        };
        self.demobuffer = self.wad.lump(l).to_vec();
        let b = self.demobuffer.clone();
        if b.is_empty() || b[0] != 109 {
            crate::fatal(&format!(
                "Demo is from a different game version! (read {}, should be 109)",
                b.first().copied().unwrap_or(0)
            ));
        }
        let g = |i: usize| b.get(i).copied().unwrap_or(0);
        let skill = g(1) as i32;
        let episode = g(2) as i32;
        let map = g(3) as i32;
        self.deathmatch = g(4) as i32;
        self.respawnparm = g(5) != 0;
        self.fastparm = g(6) != 0;
        self.nomonsters = g(7) != 0;
        self.consoleplayer = (g(8) & 3) as usize;
        for i in 0..4 {
            self.playeringame[i] = g(9 + i) != 0;
        }
        self.demo_p = 13;
        if self.playeringame[1] || self.solonet {
            self.netgame = true;
            self.netdemo = true;
        }
        self.init_new(skill, episode, map);
        self.starttime_tics = self.realtics_now;
        self.timedemo_start_gametic = self.gametic;
        self.usergame = false;
        self.demoplayback = true;
    }

    fn read_demo_ticcmd(&mut self, p: usize) {
        if self.demobuffer.get(self.demo_p).copied().unwrap_or(DEMOMARKER) == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        let b = &self.demobuffer;
        let d = self.demo_p;
        let get = |i: usize| b.get(i).copied().unwrap_or(0);
        let cmd = &mut self.players[p].cmd;
        cmd.forwardmove = get(d) as i8;
        cmd.sidemove = get(d + 1) as i8;
        cmd.angleturn = ((get(d + 2) as u16) << 8) as i16;
        cmd.buttons = get(d + 3);
        self.demo_p += 4;
    }

    fn write_demo_ticcmd(&mut self, p: usize) {
        if self.input.demo_quit_held() {
            self.check_demo_status();
            return;
        }
        let cmd = self.players[p].cmd;
        if self.demorec_buf.len() + 16 > self.maxdemo || cmd.forwardmove as u8 == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        self.demorec_buf.push(cmd.forwardmove as u8);
        self.demorec_buf.push(cmd.sidemove as u8);
        self.demorec_buf.push((cmd.angleturn as u16 >> 8) as u8);
        self.demorec_buf.push(cmd.buttons);
        // make sure it is exactly the same
        self.players[p].cmd.angleturn = ((cmd.angleturn as u16) & 0xff00) as i16;
    }

    pub fn begin_recording(&mut self) {
        let mut h = vec![
            109u8,
            self.gameskill as u8,
            self.gameepisode as u8,
            self.gamemap as u8,
            self.deathmatch as u8,
            self.respawnparm as u8,
            self.fastparm as u8,
            self.nomonsters as u8,
            self.consoleplayer as u8,
        ];
        for i in 0..4 {
            h.push((self.playeringame[i] && !self.is_ghost(i)) as u8);
        }
        self.demorec_buf = h;
    }

    /// G_CheckDemoStatus; returns true if a playback ended.
    pub fn check_demo_status(&mut self) -> bool {
        if self.timingdemo {
            let realtics = self.realtics_now - self.starttime_tics;
            let msg = format!("timed {} gametics in {} realtics", self.gametic - self.timedemo_start_gametic, realtics);
            self.log.push(msg.clone());
            self.quit_message = Some(msg);
            self.quit_requested = true;
            self.demoplayback = false;
            self.timingdemo = false;
            return true;
        }
        if self.demoplayback {
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..4 {
                self.playeringame[i] = false;
            }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            if self.singledemo {
                self.quit_requested = true;
                self.quit_message = None;
            } else {
                self.advancedemo = true;
            }
            return true;
        }
        if self.demorecording {
            self.finish_recording();
            self.quit_requested = true;
            self.quit_message = Some(format!("Demo {} recorded", self.demorec_name));
        }
        false
    }

    pub fn finish_recording(&mut self) {
        if !self.demorecording {
            return;
        }
        self.demorec_buf.push(DEMOMARKER);
        if let Err(e) = std::fs::write(&self.demorec_name, &self.demorec_buf) {
            self.log.push(format!("could not write {}: {}", self.demorec_name, e));
        }
        self.demorecording = false;
    }

    // ---- title loop ----
    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }

    pub fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let steps = if self.version == Version::Ultimate || self.version == Version::Final { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % steps;
        let commercial = self.mode == Mode::Commercial;
        match self.demosequence {
            0 => {
                self.pagetic = if commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                self.s_start_music(if commercial { "dm2ttl" } else { "intro" }, false);
            }
            1 => self.defered_play_demo("DEMO1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.defered_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if commercial {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.s_start_music("dm2ttl", false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version >= Version::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defered_play_demo("DEMO3"),
            _ => self.defered_play_demo("DEMO4"),
        }
    }

    // ---- one tic (chapter 01 §3.1 steps 2-7) ----
    pub fn g_ticker(&mut self) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        loop {
            match self.gameaction {
                GameAction::Nothing => break,
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => self.do_load_game(),
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => {
                    self.f_start_finale();
                    if self.gameaction == GameAction::Victory {
                        self.gameaction = GameAction::Nothing;
                    }
                }
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.screenshot_requested = true;
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some("screen shot".into());
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::NewLoop(kept) => self.do_new_loop(kept),
            }
        }
        // commands
        for i in 0..4 {
            if !self.playeringame[i] || self.is_ghost(i) {
                continue;
            }
            self.players[i].cmd = self.netcmds[i];
            if self.demoplayback {
                self.read_demo_ticcmd(i);
            }
            if self.demorecording {
                self.write_demo_ticcmd(i);
            }
            if self.players[i].cmd.forwardmove > TURBOTHRESHOLD {
                self.players[i].turbo_mark = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.players[i].turbo_mark {
                const NAMES: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let cp = self.consoleplayer;
                self.players[cp].message = Some(format!("{}:  is turbo!", NAMES[i]));
                self.players[i].turbo_mark = false;
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] || self.is_ghost(i) {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => {
                        self.paused = !self.paused;
                        if self.paused {
                            self.s_pause();
                        } else {
                            self.s_resume();
                        }
                    }
                    2 => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => {
                self.pagetic -= 1;
                if self.pagetic < 0 {
                    self.advancedemo = true;
                }
            }
        }
    }
}

impl Game {
    pub fn new(wad: std::rc::Rc<Wad>, info: Info, mode: Mode, version: Version, mission: Mission) -> Game {
        let res = resources::Resources::load(&wad);
        let mut g = Game { wad, info, res, mode, version, mission, ..Default::default() };
        g.texturetranslation = (0..=g.res.textures.len() as i32).collect();
        g.flattranslation = (0..=g.res.numflats as i32).collect();
        g.skyflatnum = g.res.flat_num_for_name(&g.wad, b"F_SKY1");
        g.init_anims_and_switches();
        g.consistancy = vec![vec![0; 128]; 4];
        g.maxdemo = 0x20000;
        g.forwardmove = [25, 50];
        g.sidemove = [24, 40];
        g.ticdup = 1;
        g.savedir = ".".into();
        g.viewactive = true;
        g.wminfo.next = 0;
        g.gamestate = GameState::DemoScreen;
        g.demosequence = -1;
        g
    }

    pub fn save_game_name(&self, slot: i32) -> String {
        format!("{}/doomsav{}.dsg", self.savedir, slot)
    }
}
