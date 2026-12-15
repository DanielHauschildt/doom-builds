// Game flow (g_game.c, d_main.c, p_tick.c)
use crate::defs::*;
use crate::game::*;
use crate::info::*;

pub const DEMOMARKER: u8 = 0x80;

impl Game {
    pub fn p_ticker(&mut self) {
        if self.paused { return; }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 { return; }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] { self.player_think(i); }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    /// One full game tic (G_Ticker). Returns false if the program should quit.
    pub fn g_ticker(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN { self.g_do_reborn(i); }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.g_do_load_level(),
                GameAction::NewGame => self.g_do_new_game(),
                GameAction::PlayDemo => self.g_do_play_demo(),
                GameAction::Completed => self.g_do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.g_do_world_done(),
                GameAction::LoadGame | GameAction::SaveGame | GameAction::Screenshot => self.gameaction = GameAction::Nothing,
                GameAction::Nothing => {}
            }
            if self.quit { return; }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.players[i].cmd = self.netcmds[i];
                if self.demoplayback {
                    self.g_read_demo_ticcmd(i);
                    if self.quit { return; }
                }
                if self.demorecording { self.g_write_demo_ticcmd(i); }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                match self.players[i].cmd.buttons & BT_SPECIALMASK {
                    BTS_PAUSE => { self.paused = !self.paused; }
                    BTS_SAVEGAME => { /* savegames not supported: ignore */ }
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
            GameState::DemoScreen => self.d_page_ticker(),
        }
    }

    pub fn g_read_demo_ticcmd(&mut self, pn: usize) {
        if self.demo_p >= self.demobuffer.len() || self.demobuffer[self.demo_p] == DEMOMARKER {
            self.g_check_demo_status();
            return;
        }
        let b = &self.demobuffer;
        let p = self.demo_p;
        let get = |i: usize| -> u8 { if p + i < b.len() { b[p + i] } else { 0 } };
        let cmd = &mut self.players[pn].cmd;
        cmd.forwardmove = get(0) as i8;
        cmd.sidemove = get(1) as i8;
        cmd.angleturn = ((get(2) as u16) << 8) as i16;
        cmd.buttons = get(3);
        self.demo_p += 4;
    }

    pub fn g_write_demo_ticcmd(&mut self, pn: usize) {
        let cmd = self.players[pn].cmd;
        self.demobuffer.push(cmd.forwardmove as u8);
        self.demobuffer.push(cmd.sidemove as u8);
        self.demobuffer.push(((cmd.angleturn as i32 + 128) >> 8) as u8);
        self.demobuffer.push(cmd.buttons);
        let c = &mut self.players[pn].cmd;
        c.angleturn = ((((cmd.angleturn as i32 + 128) >> 8) as u8 as u16) << 8) as i16;
    }

    pub fn g_check_demo_status(&mut self) -> bool {
        if self.demoplayback {
            if self.singledemo { self.quit = true; return true; }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..MAXPLAYERS { self.playeringame[i] = false; }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.d_advance_demo();
            return true;
        }
        if self.demorecording {
            self.demobuffer.push(DEMOMARKER);
            if let Err(e) = std::fs::write(&self.demorecord_name, &self.demobuffer) {
                eprintln!("could not write demo: {}", e);
            } else {
                eprintln!("Demo {} recorded", self.demorecord_name);
            }
            self.demorecording = false;
            self.quit = true;
        }
        false
    }

    pub fn g_defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    fn g_do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let num = self.wad.check_num(&self.defdemoname);
        if num < 0 { crate::fatal(&format!("demo {} not found", self.defdemoname)); }
        self.demobuffer = self.wad.lump(num as usize).to_vec();
        self.demo_p = 0;
        let d = self.demobuffer.clone();
        let get = |i: usize| -> u8 { if i < d.len() { d[i] } else { 0 } };
        let ver = get(0) as i32;
        // G_VanillaVersionCode (ch16 §16.5.18)
        let want = match self.gameversion { EXE_DOOM_1_666 => 106, EXE_DOOM_1_7 => 107, EXE_DOOM_1_8 => 108, _ => 109 };
        let mut p;
        let (skill, episode, map);
        if self.gameversion == EXE_DOOM_1_2 && ver <= 4 {
            skill = get(0) as i32; episode = get(1) as i32; map = get(2) as i32;
            self.deathmatch = 0; self.respawnparm = false; self.fastparm = false; self.nomonsters = false;
            self.consoleplayer = 0;
            p = 3;
        } else {
            if ver != want {
                crate::fatal(&format!("Demo is from a different game version! (read {}, should be {})", ver, want));
            }
            skill = get(1) as i32; episode = get(2) as i32; map = get(3) as i32;
            self.deathmatch = get(4) as i32;
            self.respawnparm = get(5) != 0;
            self.fastparm = get(6) != 0;
            self.nomonsters = get(7) != 0;
            self.consoleplayer = get(8) as usize;
            p = 9;
        }
        for i in 0..MAXPLAYERS { self.playeringame[i] = get(p) != 0; p += 1; }
        self.demo_p = p;
        if self.playeringame[1] { self.netgame = true; self.netdemo = true; }
        self.precache = false;
        self.g_init_new(skill, episode, map);
        self.precache = true;
        self.usergame = false;
        self.demoplayback = true;
    }

    pub fn g_init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused { self.paused = false; }
        if skill > SK_NIGHTMARE { skill = SK_NIGHTMARE; }
        if self.gameversion >= EXE_ULTIMATE {
            if episode == 0 { episode = 4; }
        } else {
            if episode < 1 { episode = 1; }
            if episode > 3 { episode = 3; }
        }
        if episode > 1 && self.gamemode == GameMode::Shareware { episode = 1; }
        if map < 1 { map = 1; }
        if map > 9 && self.gamemode != GameMode::Commercial { map = 9; }
        self.m_clear_random();
        self.respawnmonsters = skill == SK_NIGHTMARE || self.respawnparm;
        if self.fastparm || (skill == SK_NIGHTMARE && self.gameskill != SK_NIGHTMARE) {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 { self.states[s as usize].tics >>= 1; }
            self.mobjinfo[MT_BRUISERSHOT as usize].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT as usize].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT as usize].speed = 20 * FRACUNIT;
        } else if skill != SK_NIGHTMARE && self.gameskill == SK_NIGHTMARE {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 { self.states[s as usize].tics <<= 1; }
            self.mobjinfo[MT_BRUISERSHOT as usize].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT as usize].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT as usize].speed = 10 * FRACUNIT;
        }
        for i in 0..MAXPLAYERS { self.players[i].playerstate = PST_REBORN; }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let sky = if self.gamemode == GameMode::Commercial {
            if self.gamemap < 12 { "SKY1" } else if self.gamemap < 21 { "SKY2" } else { "SKY3" }
        } else {
            match episode { 1 => "SKY1", 2 => "SKY2", 3 => "SKY3", 4 => "SKY4", _ => "SKY1" }
        };
        self.skytexture = self.gfx.texture_num(sky);
        self.g_do_load_level();
    }

    pub fn g_do_load_level(&mut self) {
        self.skyflatnum = self.gfx.flat_num(&self.wad, "F_SKY1");
        if self.gamemode == GameMode::Commercial && (self.gameversion == EXE_FINAL2 || self.gameversion == EXE_CHEX) {
            let sky = if self.gamemap < 12 { "SKY1" } else if self.gamemap < 21 { "SKY2" } else { "SKY3" };
            self.skytexture = self.gfx.texture_num(sky);
        }
        self.levelstarttic = self.gametic;
        if self.wipegamestate == GameState::Level as i32 { self.wipegamestate = -1; }
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD { self.players[i].playerstate = PST_REBORN; }
            self.players[i].frags = [0; MAXPLAYERS];
        }
        let (e, m) = (self.gameepisode, self.gamemap);
        self.setup_level(e, m);
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
    }

    fn g_do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..MAXPLAYERS { self.playeringame[i] = false; }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.g_init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    pub fn g_defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    fn g_do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(m) = self.players[pn].mo { self.mobjs[m].player = None; }
        if self.deathmatch != 0 { self.deathmatch_spawn_player(pn); return; }
        let ps = self.playerstarts[pn];
        if self.check_spot(pn, ps) { self.spawn_player(ps); return; }
        for i in 0..MAXPLAYERS {
            let ps = self.playerstarts[i];
            if self.check_spot(pn, ps) {
                self.playerstarts[i].type_ = (pn + 1) as i16;
                let ps2 = self.playerstarts[i];
                self.spawn_player(ps2);
                self.playerstarts[i].type_ = (i + 1) as i16;
                return;
            }
        }
        let ps = self.playerstarts[pn];
        self.spawn_player(ps);
    }

    pub fn g_exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn g_secret_exit_level(&mut self) {
        self.secretexit = !(self.gamemode == GameMode::Commercial && self.wad.check_num("MAP31") < 0);
        self.gameaction = GameAction::Completed;
    }

    fn g_player_finish_level(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.powers = [0; NUMPOWERS];
        p.cards = [false; NUMCARDS];
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
        if let Some(m) = p.mo { self.mobjs[m].flags &= !MF_SHADOW; }
    }

    fn g_do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] { self.g_player_finish_level(i); }
        }
        if self.automapactive { self.am_stop(); }
        if self.gamemode != GameMode::Commercial {
            if self.gamemap == 8 { self.gameaction = GameAction::Victory; return; }
            if self.gamemap == 9 { for i in 0..MAXPLAYERS { self.players[i].didsecret = true; } }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.gamemode == GameMode::Commercial {
            if self.secretexit {
                match self.gamemap { 15 => self.wminfo.next = 30, 31 => self.wminfo.next = 31, _ => {} }
            } else {
                match self.gamemap { 31 | 32 => self.wminfo.next = 15, _ => self.wminfo.next = self.gamemap }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            self.wminfo.next = match self.gameepisode { 1 => 3, 2 => 5, 3 => 6, 4 => 2, _ => self.wminfo.next };
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = if self.gamemode == GameMode::Commercial {
            35 * self.cpars[(self.gamemap - 1) as usize]
        } else {
            let ep = self.gameepisode as usize;
            let m = self.gamemap as usize;
            if ep < 4 && m < 10 { 35 * self.pars[ep][m] } else { 0 }
        };
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            self.wminfo.plyr[i].in_ = self.playeringame[i];
            self.wminfo.plyr[i].skills = self.players[i].killcount;
            self.wminfo.plyr[i].sitems = self.players[i].itemcount;
            self.wminfo.plyr[i].ssecret = self.players[i].secretcount;
            self.wminfo.plyr[i].stime = self.leveltime;
            self.wminfo.plyr[i].frags = self.players[i].frags;
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }

    pub fn g_world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit { self.players[self.consoleplayer].didsecret = true; }
        if self.gamemode == GameMode::Commercial {
            let m = self.gamemap;
            if ((m == 15 || m == 31) && self.secretexit) || m == 6 || m == 11 || m == 20 || m == 30 {
                self.f_start_finale();
            }
        }
    }

    fn g_do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.g_do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---------------- attract loop ----------------
    pub fn d_start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.d_advance_demo();
    }

    pub fn d_advance_demo(&mut self) { self.advancedemo = true; }

    fn d_page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 { self.d_advance_demo(); }
    }

    pub fn d_do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if self.gameversion == EXE_ULTIMATE || self.gameversion == EXE_FINAL { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let commercial = self.gamemode == GameMode::Commercial;
        match self.demosequence {
            0 => {
                self.pagetic = if commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                self.s_start_music(if commercial { mus_dm2ttl } else { mus_intro });
            }
            1 => self.g_defered_play_demo("DEMO1"),
            2 => { self.pagetic = 200; self.gamestate = GameState::DemoScreen; self.pagename = "CREDIT".into(); }
            3 => self.g_defered_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if commercial {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.s_start_music(mus_dm2ttl);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.gameversion >= EXE_ULTIMATE { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.g_defered_play_demo("DEMO3"),
            6 => self.g_defered_play_demo("DEMO4"),
            _ => {}
        }
    }
}
