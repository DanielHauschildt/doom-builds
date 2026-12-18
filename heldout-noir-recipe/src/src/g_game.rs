// Game flow: tics, new games, levels, completion, title loop, recordings (chapters 01, 12).
use crate::defs::*;
use crate::math::*;
use crate::game::BACKUPTICS;
use crate::game::Game;
use crate::input::*;
use crate::tables::st;

pub const DEMOMARKER: u8 = 0x80;

const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180,
    120, 30,
];

impl Game {
    pub fn version_number(&self) -> u8 {
        match self.version {
            GameVersion::V1_666 => 106,
            GameVersion::V1_7 => 107,
            GameVersion::V1_8 => 108,
            _ => 109,
        }
    }

    // ------------------------------------------------------------------
    // One tic (§3.1)
    // ------------------------------------------------------------------
    pub fn run_tic(&mut self, local_cmd: TicCmd) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        // rebirth
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        // pending changes
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => self.do_load_game(),
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.screenshot_requested = true;
                    self.players[self.consoleplayer].message = Some(self.text("screenshot"));
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
            if self.quit_now {
                return;
            }
        }
        // commands
        let buf = (self.gametic as usize / self.ticdup as usize) % BACKUPTICS;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            if i == self.consoleplayer {
                self.netcmds[i][buf] = local_cmd;
            }
            let mut cmd = self.netcmds[i][buf];
            if self.ticdup > 1 && self.gametic % self.ticdup != 0 {
                cmd.chatchar = 0;
                if cmd.buttons & BT_SPECIAL != 0 {
                    cmd.buttons = 0;
                }
            }
            self.players[i].cmd = cmd;
            if self.demoplayback {
                self.read_demo_ticcmd(i);
            }
            if self.demorecording {
                self.write_demo_ticcmd(i);
            }
            if self.quit_now {
                return;
            }
            // turbo warning
            if self.players[i].cmd.forwardmove as i32 > TURBOTHRESHOLD {
                self.turbodetected[i] = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) % 4) as usize == i && self.turbodetected[i] {
                const NAMES: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let msg = format!("{}:  is turbo!", NAMES[i]);
                self.players[self.consoleplayer].message = Some(msg);
                self.turbodetected[i] = false;
            }
            if self.netgame && !self.netdemo && self.gametic % self.ticdup == 0 {
                let slot = (self.gametic / self.ticdup) as usize % BACKUPTICS;
                if self.gametic > BACKUPTICS as i32 && self.consistancy[i][slot] != self.players[i].cmd.consistancy {
                    crate::fatal(&format!(
                        "consistency failure ({} should be {})",
                        self.players[i].cmd.consistancy, self.consistancy[i][slot]
                    ));
                }
                self.consistancy[i][slot] = match self.players[i].mo {
                    Some(m) => self.mobjs[m as usize].x as i16 & 0xff,
                    None => self.rng.rndindex() as i16,
                };
            }
        }
        // pause and save buttons
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                let b = self.players[i].cmd.buttons;
                match b & BT_SPECIALMASK {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        if self.paused {
                            self.s_pause_sound();
                        } else {
                            self.s_resume_sound();
                        }
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".to_string();
                        }
                        self.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        // phase
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic += 1;
    }

    /// the level (§3.1 "The level")
    pub fn p_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        if let Ok(v) = std::env::var("DOOM_TRACE") {
            let n: i32 = v.parse().unwrap_or(0);
            if n > 0 && self.leveltime % n == 0 {
                self.trace("tic");
            }
        }
        self.leveltime += 1;
    }

    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(id) => {
                    if !self.mobjs[id as usize].removed {
                        self.mobj_thinker(id);
                    }
                }
                Thinker::Mover(id) => self.run_mover(id),
                Thinker::Removed => {}
            }
            i += 1;
        }
        if self.thinkers_dirty && self.thinkers.len() > 4096 {
            // compact; order is preserved
            let mobjs = &self.mobjs;
            let movers = &self.movers;
            self.thinkers.retain(|t| match t {
                Thinker::Mobj(id) => !mobjs[*id as usize].removed,
                Thinker::Mover(id) => !matches!(movers[*id as usize], Mover::Removed),
                Thinker::Removed => false,
            });
            self.thinkers_dirty = false;
        }
    }

    // ------------------------------------------------------------------
    // Events (§2.2)
    // ------------------------------------------------------------------
    pub fn responder(&mut self, ev: &Event) -> bool {
        if self.m_responder(ev) {
            return true;
        }
        // view change
        if self.gamestate == GameState::Level && ev.kind == EvType::KeyDown && ev.data1 == self.input.b.key_spy
            && (self.singledemo || self.deathmatch == 0)
        {
            loop {
                self.displayplayer = (self.displayplayer + 1) % MAXPLAYERS;
                if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                    break;
                }
            }
            self.st_view_changed();
            return true;
        }
        // title loop
        if self.gameaction == GameAction::Nothing
            && !self.singledemo
            && (self.demoplayback || self.gamestate == GameState::DemoScreen)
        {
            let open = match ev.kind {
                EvType::KeyDown => true,
                EvType::Mouse | EvType::Joystick => ev.data1 != 0,
                _ => false,
            };
            if open {
                self.m_start_control_panel();
                return true;
            }
            return false;
        }
        if self.demoplayback && self.gamestate == GameState::DemoScreen {
            return false;
        }
        if self.gamestate == GameState::Level {
            if self.hu_responder(ev) {
                return true;
            }
            if ev.kind == EvType::KeyDown {
                self.cheat_responder(ev.data1);
            }
            if self.am_responder(ev) {
                return true;
            }
        }
        if self.gamestate == GameState::Finale && self.f_responder(ev) {
            return true;
        }
        let mut sp = self.sendpause;
        let r = self.input.responder(ev, &mut sp);
        self.sendpause = sp;
        r
    }

    pub fn build_local_cmd(&mut self, chatchar: u8) -> TicCmd {
        let slot = ((self.maketic / self.ticdup) as usize) % BACKUPTICS;
        let consistancy = self.consistancy[self.consoleplayer][slot];
        let pn = self.consoleplayer;
        let level_shown = self.gamestate == GameState::Level;
        let commercial = self.is_commercial();
        let shareware = self.mode == GameMode::Shareware;
        let lowres = self.demorecording || self.shorttics;
        let mut sendpause = self.sendpause;
        let mut sendsave = self.sendsave;
        let slot_save = self.savegameslot;
        let player = self.players[pn].clone();
        let cmd = self.input.build_ticcmd(CmdContext {
            level_shown,
            player: Some(&player),
            commercial,
            shareware,
            lowres_turn: lowres,
            chatchar,
            sendpause: &mut sendpause,
            sendsave: &mut sendsave,
            savegameslot: slot_save,
            consistancy,
        });
        self.sendpause = sendpause;
        self.sendsave = sendsave;
        self.maketic += 1;
        cmd
    }

    // ------------------------------------------------------------------
    // Starting games and levels (§4)
    // ------------------------------------------------------------------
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
        for i in 1..MAXPLAYERS {
            self.playeringame[i] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        let mut skill = skill;
        let mut episode = episode;
        let mut map = map;
        if self.paused {
            self.paused = false;
            self.s_resume_sound();
        }
        if skill > 4 {
            skill = 4;
        }
        if self.version >= GameVersion::Ultimate {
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
        if episode > 1 && self.mode == GameMode::Shareware {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && !self.is_commercial() {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        // fast monsters (§4.4), compared with the previous game's skill
        let first = st::S_DEMON_CHASE_1 as usize;
        let last = st::S_DEMON_PAIN_2 as usize;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in first..=last {
                self.states[i].tics >>= 1;
            }
            self.mobjinfo[crate::tables::mt::MT_BARON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[crate::tables::mt::MT_CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[crate::tables::mt::MT_IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in first..=last {
                self.states[i].tics <<= 1;
            }
            self.mobjinfo[crate::tables::mt::MT_BARON_SHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[crate::tables::mt::MT_CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[crate::tables::mt::MT_IMP_SHOT].speed = 10 * FRACUNIT;
        }
        for i in 0..MAXPLAYERS {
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
        self.select_sky();
        self.do_load_level();
    }

    pub fn select_sky(&mut self) {
        let name = if self.is_commercial() {
            if self.gamemap < 12 {
                "SKY1"
            } else if self.gamemap < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match self.gameepisode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.gfx.texture_num(name.as_bytes());
    }

    pub fn do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        self.wipe_pending = true;
        self.gamestate = GameState::Level;
        if self.version == GameVersion::Final2 || self.version == GameVersion::Chex {
            self.select_sky();
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
            self.players[i].mo = None;
        }
        self.turbodetected = [false; 4];
        let (e, m) = (self.gameepisode, self.gamemap);
        self.setup_level(e, m);
        self.displayplayer = self.consoleplayer;
        self.st_view_changed();
        self.starttime_tics = self.i_get_time();
        self.gameaction = GameAction::Nothing;
        self.input.clear();
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
    }

    fn do_reborn(&mut self, pn: usize) {
        self.trace("reborn");
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
        } else {
            self.net_player_reborn(pn);
        }
    }

    // ------------------------------------------------------------------
    // Finishing a level (§6)
    // ------------------------------------------------------------------
    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.is_commercial() && self.wad.check("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    fn player_finish_level(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.powers = [0; NUMPOWERS];
        p.cards = [false; 6];
        if let Some(m) = p.mo {
            self.mobjs[m as usize].flags &= !MF_SHADOW;
        }
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
    }

    fn do_completed(&mut self) {
        self.trace("level completed");
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        if self.automapactive {
            self.am_stop();
        }
        if !self.is_commercial() {
            let lastmap = if self.version == GameVersion::Chex { 5 } else { 8 };
            if self.gamemap == lastmap {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for i in 0..MAXPLAYERS {
                    self.players[i].didsecret = true;
                }
            }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.is_commercial() {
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
        self.wminfo.partime = if self.is_commercial() {
            let m = self.gamemap as usize;
            if (1..=32).contains(&m) {
                35 * CPARS[m - 1]
            } else if m == 33 {
                -168538955
            } else {
                0
            }
        } else if self.version == GameVersion::Chex && self.gameepisode == 1 && (1..=5).contains(&self.gamemap) {
            35 * [120, 360, 480, 200, 360][self.gamemap as usize - 1]
        } else {
            let e = self.gameepisode as usize;
            let m = self.gamemap as usize;
            if e < 4 && m < 10 {
                35 * PARS[e][m]
            } else if e == 4 && m < 10 {
                35 * CPARS[m]
            } else {
                0
            }
        };
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            let w = &mut self.wminfo.plyr[i];
            w.in_ = self.playeringame[i];
            w.skills = p.killcount;
            w.sitems = p.itemcount;
            w.ssecret = p.secretcount;
            w.stime = self.leveltime;
            w.frags = p.frags;
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        let wm = self.wminfo.clone();
        self.wi_start(&wm);
    }

    /// called when the intermission ends
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.is_commercial() {
            let m = self.gamemap;
            let text = match m {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if text {
                self.f_start_finale();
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

    // ------------------------------------------------------------------
    // Title loop (§7)
    // ------------------------------------------------------------------
    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advance_demo();
    }

    pub fn advance_demo(&mut self) {
        self.advancedemo = true;
    }

    fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let steps = if self.version == GameVersion::Ultimate || self.version == GameVersion::Final { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % steps;
        match self.demosequence {
            0 => {
                self.pagetic = if self.is_commercial() { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                if self.is_commercial() {
                    self.s_start_music_name("dm2ttl");
                } else {
                    self.s_start_music_name("intro");
                }
            }
            1 => self.defered_play_demo("demo1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.defered_play_demo("demo2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if self.is_commercial() {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.s_start_music_name("dm2ttl");
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version >= GameVersion::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defered_play_demo("demo3"),
            6 => self.defered_play_demo("demo4"),
            _ => {}
        }
    }

    fn page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.advance_demo();
        }
    }

    // ------------------------------------------------------------------
    // Recordings (chapter 12)
    // ------------------------------------------------------------------
    pub fn defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let lump = match self.wad.check(&self.defdemoname) {
            Some(l) => l,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", self.defdemoname.to_uppercase())),
        };
        self.demobuffer = self.wad.data(lump).to_vec();
        let d = &self.demobuffer;
        if d.is_empty() {
            crate::fatal("Demo is empty");
        }
        let first = d[0];
        let mut p = 0usize;
        let (skill, episode, map);
        let get = |i: usize| -> u8 { if i < d.len() { d[i] } else { 0 } };
        if first <= 4 {
            if self.version != GameVersion::V1_2 {
                crate::fatal(&format!(
                    "Demo is from a different game version!\n(read 1.2, expected {})",
                    self.version_number()
                ));
            }
            skill = get(0) as i32;
            episode = get(1) as i32;
            map = get(2) as i32;
            self.deathmatch = 0;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            for i in 0..4 {
                self.playeringame[i] = get(3 + i) != 0;
            }
            p = 7;
        } else {
            let expected = self.version_number();
            if first != expected {
                crate::fatal(&format!(
                    "Demo is from a different game version!\n(read {}, expected {})",
                    first, expected
                ));
            }
            skill = get(1) as i32;
            episode = get(2) as i32;
            map = get(3) as i32;
            self.deathmatch = get(4) as i32;
            self.respawnparm = get(5) != 0;
            self.fastparm = get(6) != 0;
            self.nomonsters = get(7) != 0;
            self.consoleplayer = get(8) as usize & 3;
            for i in 0..4 {
                self.playeringame[i] = get(9 + i) != 0;
            }
            p += 13;
        }
        if self.playeringame[1] || self.solonet || self.netdemo_parm {
            self.netgame = true;
            self.netdemo = true;
        }
        self.demo_p = p;
        self.precache = false;
        self.init_new(skill, episode, map);
        self.precache = true;
        self.starttime_tics = self.i_get_time();
        self.usergame = false;
        self.demoplayback = true;
    }

    fn read_demo_ticcmd(&mut self, pn: usize) {
        let p = self.demo_p;
        if p >= self.demobuffer.len() || self.demobuffer[p] == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        let get = |i: usize, b: &Vec<u8>| -> u8 { if i < b.len() { b[i] } else { 0 } };
        let cmd = &mut self.players[pn].cmd;
        cmd.forwardmove = get(p, &self.demobuffer) as i8;
        cmd.sidemove = get(p + 1, &self.demobuffer) as i8;
        cmd.angleturn = ((get(p + 2, &self.demobuffer) as u16) << 8) as i16;
        cmd.buttons = get(p + 3, &self.demobuffer);
        self.demo_p += 4;
    }

    fn write_demo_ticcmd(&mut self, pn: usize) {
        let demo_quit = self.input.b.key_demo_quit;
        if (0..256).contains(&demo_quit) && self.input.gamekeydown[demo_quit as usize] {
            self.check_demo_status();
            return;
        }
        let cmd = self.players[pn].cmd;
        if cmd.forwardmove as u8 == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        if self.demobuffer.len() + 16 > self.demo_max {
            self.check_demo_status();
            return;
        }
        self.demobuffer.push(cmd.forwardmove as u8);
        self.demobuffer.push(cmd.sidemove as u8);
        self.demobuffer.push((cmd.angleturn as u16 >> 8) as u8);
        self.demobuffer.push(cmd.buttons);
        // the player acts on what a playback would read
        let c = &mut self.players[pn].cmd;
        c.angleturn = ((cmd.angleturn as u16) & 0xff00) as i16;
    }

    pub fn record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.demoname = format!("{}.lmp", name);
        self.demorecording = true;
        self.demobuffer.clear();
    }

    pub fn begin_recording(&mut self) {
        self.demobuffer.clear();
        if self.version == GameVersion::V1_2 {
            self.demobuffer.push(self.gameskill as u8);
            self.demobuffer.push(self.gameepisode as u8);
            self.demobuffer.push(self.gamemap as u8);
        } else {
            self.demobuffer.push(self.version_number());
            self.demobuffer.push(self.gameskill as u8);
            self.demobuffer.push(self.gameepisode as u8);
            self.demobuffer.push(self.gamemap as u8);
            self.demobuffer.push(self.deathmatch as u8);
            self.demobuffer.push(self.respawnparm as u8);
            self.demobuffer.push(self.fastparm as u8);
            self.demobuffer.push(self.nomonsters as u8);
            self.demobuffer.push(self.consoleplayer as u8);
        }
        for i in 0..4 {
            self.demobuffer.push(self.playeringame[i] as u8);
        }
    }

    pub fn finish_recording(&mut self) {
        if !self.demorecording {
            return;
        }
        self.demorecording = false;
        self.demobuffer.push(DEMOMARKER);
        if let Err(e) = std::fs::write(&self.demoname, &self.demobuffer) {
            eprintln!("can't write {}: {}", self.demoname, e);
        }
    }

    /// returns true if a playback ended
    pub fn check_demo_status(&mut self) -> bool {
        self.trace("demo end");
        if self.timingdemo {
            let endtime = self.i_get_time();
            let realtics = endtime - self.starttime_tics;
            let msg = format!("timed {} gametics in {} realtics", self.gametic, realtics);
            self.quit_with(msg, 0);
            return true;
        }
        if self.demoplayback {
            if self.singledemo {
                self.quit_with(String::new(), 0);
                return true;
            }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..MAXPLAYERS {
                self.playeringame[i] = false;
            }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.advance_demo();
            return true;
        }
        if self.demorecording {
            self.finish_recording();
            let msg = format!("Demo {} recorded", self.demoname);
            self.quit_with(msg, 0);
        }
        false
    }

    pub fn quit_with(&mut self, msg: String, code: i32) {
        self.quit_message = Some(msg);
        self.quit_code = code;
        self.quit_now = true;
    }

    pub fn trace(&self, what: &str) {
        if std::env::var("DOOM_TRACE").is_err() {
            return;
        }
        let p = &self.players[self.consoleplayer];
        let (x, y, z) = match p.mo {
            Some(m) => (self.mobjs[m as usize].x >> 16, self.mobjs[m as usize].y >> 16, self.mobjs[m as usize].z >> 16),
            None => (0, 0, 0),
        };
        eprintln!(
            "[{}] gametic {} E{}M{} leveltime {} state {:?} health {} armor {} kills {}/{} items {}/{} secrets {}/{} pos ({},{},{}) weapon {} prnd {}",
            what, self.gametic, self.gameepisode, self.gamemap, self.leveltime, p.playerstate, p.health, p.armorpoints,
            p.killcount, self.totalkills, p.itemcount, self.totalitems, p.secretcount, self.totalsecret, x, y, z, p.readyweapon, self.rng.prnd
        );
    }

    pub fn i_get_time(&self) -> i32 {
        let ms = self.starttime.elapsed().as_millis() as i64;
        (ms * 35 / 1000) as i32
    }
}
