//! Game flow: tics, pending changes, new games, levels, intermission, title loop (chapter 01).
use super::*;
use crate::data::tables::*;
use super::mobj::*;

const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30,
];

impl Game {
    pub fn new(info: Info, wad: Wad, tex: crate::gfx::TextureNames, gamemode: GameMode, version: Version) -> Game {
        let mut g = Game {
            info, wad, tex, rng: Rng::default(), g: Globals::default(),
            players: Default::default(), playeringame: [true, false, false, false], consoleplayer: 0, displayplayer: 0,
            gamestate: GameState::DemoScreen, gameaction: GameAction::Nothing, gamemode, version,
            skill: 2, episode: 1, map: 1, prev_skill: 0, d_skill: 2, d_episode: 1, d_map: 1,
            respawnparm: false, fastparm: false, nomonsters: false, respawnmonsters: false, deathmatch: 0, netgame: false,
            timelimit: 0, levels_timer: false, levels_timecount: 0, paused: false, menuactive: false, usergame: false,
            viewactive: true, automapactive: false, gametic: 0, leveltime: 0, totalkills: 0, totalitems: 0, totalsecret: 0,
            secretexit: false, wminfo: WbStart::default(), skytexture: 0, level: Level::default(),
            sound: crate::sound::SoundState::default(),
            demoplayback: false, demorecording: false, netdemo: false, singledemo: false, timingdemo: false,
            demobuffer: Vec::new(), demo_p: 0, demoname: String::new(), defdemoname: String::new(), demo_maxsize: 0x20000,
            nodrawers: false, solonet: false,
            savegameslot: 0, savedescription: String::new(), loadgameslot: -1, savedir: ".".into(), turbo_scale: 100,
            demosequence: -1, pagetic: 0, pagename: String::new(), advancedemo: false,
            st_reset: false, wipe_request: false, quit_request: None, mus_request: None,
            texturetranslation: Vec::new(), flattranslation: Vec::new(), anims: Vec::new(), switchlist: Vec::new(),
            cheat_state: Default::default(), ticdup: 1, mapbuffer_last: 0, lastmap_next: 0, statcopy: false,
            finale: Default::default(), inter: Default::default(), automap: Default::default(), hud: Default::default(),
            stbar: Default::default(), menu: Default::default(), player_starts: [None; 4], nodeh: false,
            netcmds: [TicCmd::default(); 4], sendpause: false, sendsave: false, rebind_level: false, timedemo_start: None,
            screenshot_request: false, demo_quit_key: false,
        };
        g.texturetranslation = (0..=g.tex.textures.len() as i32).collect();
        g.flattranslation = (0..=g.tex.numflats as i32).collect();
        g.init_pic_anims();
        g.init_switch_list();
        g
    }

    pub fn is_doom2(&self) -> bool { self.gamemode == GameMode::Commercial }

    /// Display messages for the local player (chapter 10 §2).
    pub fn set_message(&mut self, p: usize, msg: &str) { self.players[p].message = Some(msg.to_string()); }

    // ---------------------------------------------------------------- one tic (§3.1)

    pub fn ticker(&mut self) {
        // §3.1 step 2
        if self.advancedemo { self.do_advance_demo(); }
        // step 3
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn { self.do_reborn(i); }
        }
        // step 4
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => self.do_load_game(),
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => { self.gameaction = GameAction::Nothing; crate::ui::finale::start_finale(self); }
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => { self.screenshot_request = true; let p = self.consoleplayer; let t = self.info.text("screenshot").to_string(); self.set_message(p, &t); self.gameaction = GameAction::Nothing; }
                GameAction::Nothing => {}
            }
        }
        // step 5
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let mut cmd = self.netcmds[i];
            if self.demoplayback {
                if !self.read_demo_cmd(&mut cmd) {
                    // the recording ended in this tic
                    if self.demo_ended_stop_tic() { return; }
                    // title cycle: player 0 acts on local input
                    if !self.playeringame[i] { continue; }
                    cmd = self.netcmds[i];
                }
            }
            if self.demorecording { self.write_demo_cmd(&mut cmd, i); }
            self.players[i].cmd = cmd;
            if cmd.forwardmove as i32 > 50 { self.players[i].turbo_mark = true; }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.players[i].turbo_mark {
                const NAMES: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let msg = self.info.text("turbo").replace("%s", &format!("{}: ", NAMES[i]));
                let cp = self.consoleplayer;
                self.set_message(cp, &msg);
                self.players[i].turbo_mark = false;
            }
        }
        // step 6
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        self.sound.music_paused = self.paused;
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() { self.savedescription = "NET GAME".into(); }
                        self.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        // step 7
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                crate::ui::stbar::ticker(self);
                crate::ui::automap::ticker(self);
                crate::ui::hud::ticker(self);
            }
            GameState::Intermission => crate::ui::intermission::ticker(self),
            GameState::Finale => crate::ui::finale::ticker(self),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic += 1;
    }

    /// The level's part of a tic (chapter 04 §1.1).
    pub fn p_ticker(&mut self) {
        if self.paused { return; }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 { return; }
        for i in 0..4 {
            if self.playeringame[i] { self.player_think(i); }
        }
        // thinkers in creation order; new ones appended during the loop also run
        let mut i = 0;
        while i < self.level.thinkers.len() {
            match self.level.thinkers[i] {
                Thinker::Mobj(id) => { if !self.level.mobjs[id].removed { self.mobj_thinker(id); } }
                Thinker::Mover(m) => { if self.level.movers[m].is_some() { self.run_mover(m); } }
                Thinker::Removed => {}
            }
            i += 1;
        }
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    // ---------------------------------------------------------------- starting games (§4)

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
        self.playeringame = [true, false, false, false];
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    /// §4.1
    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused { self.paused = false; self.sound.music_paused = false; }
        if skill > 4 { skill = 4; }
        if self.version >= Version::Ultimate {
            if episode == 0 { episode = 4; }
        } else {
            if episode < 1 { episode = 1; }
            if episode > 3 { episode = 3; }
        }
        if self.gamemode == GameMode::Shareware && episode > 1 { episode = 1; }
        if map < 1 { map = 1; }
        if self.gamemode != GameMode::Commercial && map > 9 { map = 9; }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        self.set_fast(skill);
        for i in 0..4 { self.players[i].playerstate = PlayerState::Reborn; }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.episode = episode;
        self.map = map;
        self.skill = skill;
        self.skytexture = if self.gamemode == GameMode::Commercial {
            let n = if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" };
            self.tex.texture_num(n.as_bytes())
        } else {
            let n = match episode { 2 => "SKY2", 3 => "SKY3", 4 => "SKY4", _ => "SKY1" };
            self.tex.texture_num(n.as_bytes())
        };
        self.do_load_level();
    }

    /// §4.4
    fn set_fast(&mut self, skill: i32) {
        let to_nm = skill == 4 && self.prev_skill != 4;
        let from_nm = skill != 4 && self.prev_skill == 4;
        if self.fastparm || to_nm {
            for s in 477..=489 { self.info.states[s].tics >>= 1; }
            self.info.things[MT_BRUISERSHOT].speed = 20 * FRACUNIT;
            self.info.things[MT_HEADSHOT].speed = 20 * FRACUNIT;
            self.info.things[MT_TROOPSHOT].speed = 20 * FRACUNIT;
        } else if from_nm {
            for s in 477..=489 { self.info.states[s].tics <<= 1; }
            self.info.things[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.info.things[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.info.things[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        self.prev_skill = skill;
    }

    /// §4.2
    pub fn do_load_level(&mut self) {
        self.wipe_request = true;
        self.gamestate = GameState::Level;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead { self.players[i].playerstate = PlayerState::Reborn; }
            self.players[i].frags = [0; 4];
            self.players[i].turbo_mark = false;
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.rebind_level = true; // front end: clear held keys, mouse, joystick
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
        crate::ui::automap::level_start(self);
        crate::ui::stbar::start(self);
        crate::ui::hud::start(self);
    }

    // ---------------------------------------------------------------- finishing (§6)

    fn player_finish_level(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.powers = [0; 6];
        pl.cards = [false; 6];
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        if let Some(mo) = pl.mo { self.level.mobjs[mo].flags &= !MF_SHADOWED; }
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.clear_possessions();
        for i in 0..4 { if self.playeringame[i] { self.player_finish_level(i); } }
        if self.automapactive { crate::ui::automap::stop(self); }
        if self.gamemode != GameMode::Commercial {
            if self.map == 8 { self.gameaction = GameAction::Victory; return; }
            if self.map == 9 { for i in 0..4 { self.players[i].didsecret = true; } }
        }
        let w = &mut self.wminfo;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = self.episode - 1;
        w.last = self.map - 1;
        if self.gamemode == GameMode::Commercial {
            if self.secretexit {
                match self.map { 15 => w.next = 30, 31 => w.next = 31, _ => {} }
            } else {
                match self.map { 31 | 32 => w.next = 15, _ => w.next = self.map }
            }
        } else if self.secretexit {
            w.next = 8;
        } else if self.map == 9 {
            match self.episode { 1 => w.next = 3, 2 => w.next = 5, 3 => w.next = 6, 4 => w.next = 2, _ => {} }
        } else {
            w.next = self.map;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.maxfrags = 0;
        w.partime = if self.gamemode == GameMode::Commercial {
            if self.map == 33 { -168538955 } else if self.map >= 1 && self.map <= 32 { 35 * CPARS[self.map as usize - 1] } else { 0 }
        } else if self.episode == 4 {
            if self.map >= 0 && self.map < 32 { 35 * CPARS[self.map as usize] } else { 0 }
        } else if self.episode >= 1 && self.episode <= 3 && self.map >= 0 && self.map <= 9 {
            35 * PARS[self.episode as usize][self.map as usize]
        } else { 0 };
        w.pnum = self.consoleplayer;
        for i in 0..4 {
            w.plyr[i].in_game = self.playeringame[i];
            w.plyr[i].skills = self.players[i].killcount;
            w.plyr[i].sitems = self.players[i].itemcount;
            w.plyr[i].ssecret = self.players[i].secretcount;
            w.plyr[i].stime = self.leveltime;
            w.plyr[i].frags = self.players[i].frags;
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        crate::ui::intermission::start(self);
    }

    /// Called by the intermission when it is over (§6.4).
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit { self.players[self.consoleplayer].didsecret = true; }
        if self.gamemode == GameMode::Commercial {
            let text = match self.map {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if text {
                self.gameaction = GameAction::Nothing;
                crate::ui::finale::start_finale(self);
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.map = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---------------------------------------------------------------- title loop (§7)

    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }

    fn page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 { self.advancedemo = true; }
    }

    fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let doom2 = self.gamemode == GameMode::Commercial;
        let steps = if self.version >= Version::Ultimate && !doom2 { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % steps;
        match self.demosequence {
            0 => {
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                if doom2 { self.pagetic = 35 * 11; crate::sound::change_music(self, crate::sound::music_num("dm2ttl"), false); }
                else { self.pagetic = 170; crate::sound::change_music(self, crate::sound::music_num("intro"), false); }
            }
            1 => self.defer_play_demo("DEMO1"),
            2 => { self.gamestate = GameState::DemoScreen; self.pagetic = 200; self.pagename = "CREDIT".into(); }
            3 => self.defer_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if doom2 {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    crate::sound::change_music(self, crate::sound::music_num("dm2ttl"), false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version >= Version::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defer_play_demo("DEMO3"),
            _ => self.defer_play_demo("DEMO4"),
        }
    }
}
