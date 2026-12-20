//! The flow of the game (g_game): new games, levels, intermission, finale, saving and loading.

use super::*;

impl Game {
    /// G_DeferedInitNew
    pub fn deferred_init_new(&mut self, skill: Skill, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    /// G_LoadGame: load the saved game of this slot at the next tic
    pub fn deferred_load_game(&mut self, slot: i32) {
        self.loadgame_path = Some(self.savegame_path(slot));
        self.gameaction = GameAction::LoadGame;
    }

    /// G_SaveGame: the console player's next command asks to save
    pub fn save_game(&mut self, slot: i32, description: &str) {
        self.savegameslot = slot;
        self.savedescription = description.to_string();
        self.sendsave = true;
    }

    pub fn savegame_path(&self, slot: i32) -> String {
        format!("{}/doomsav{}.dsg", self.savedir, slot)
    }

    /// G_ExitLevel
    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    /// G_SecretExitLevel
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.is_commercial() && self.wad.num("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    /// G_WorldDone (called by the intermission and the finale when they are done)
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            let cp = self.consoleplayer;
            self.players[cp].didsecret = true;
        }
        if self.is_commercial() {
            let fin = match self.gamemap {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if fin {
                self.start_finale();
            }
        }
    }

    /// F_StartFinale (the user interface starts its part when it sees finale_pending)
    pub fn start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.finale_pending = true;
    }

    /// G_InitNew
    pub fn init_new(&mut self, skill: Skill, mut episode: i32, mut map: i32) -> Result<(), String> {
        if self.paused {
            self.paused = false;
        }
        if episode < 1 {
            episode = 1;
        }
        match self.gamemode {
            GameMode::Retail => episode = episode.min(4),
            GameMode::Shareware => episode = 1,
            _ => episode = episode.min(3),
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && !self.is_commercial() {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == Skill::Nightmare || self.respawnparm;
        let fast_now = self.fastparm || skill == Skill::Nightmare;
        if fast_now != self.fast_applied {
            for i in S_SARG_RUN1..=S_SARG_PAIN2 {
                if fast_now {
                    self.info.states[i].tics >>= 1;
                } else {
                    self.info.states[i].tics <<= 1;
                }
            }
            let sp = if fast_now { 20 * FRACUNIT } else { 10 * FRACUNIT };
            self.info.mobjinfo[MT_BRUISERSHOT].speed = sp;
            self.info.mobjinfo[MT_HEADSHOT].speed = sp;
            self.info.mobjinfo[MT_TROOPSHOT].speed = sp;
            self.fast_applied = fast_now;
        }
        for p in self.players.iter_mut() {
            p.playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.do_load_level()
    }

    /// G_DoLoadLevel
    pub fn do_load_level(&mut self) -> Result<(), String> {
        self.levelstarttic = self.gametic;
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level()?;
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
        self.sendpause = false;
        self.sendsave = false;
        self.level_loaded = true;
        Ok(())
    }

    /// G_DoNewGame
    pub fn do_new_game(&mut self) -> Result<(), String> {
        self.demoplayback = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [true, false, false, false];
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.init_new(s, e, m)?;
        self.gameaction = GameAction::Nothing;
        Ok(())
    }

    /// G_PlayerFinishLevel
    fn player_finish_level(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.powers = [0; NUMPOWERS];
        p.cards = [false; 6];
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
        if let Some(mo) = p.mo {
            self.mobjs[mo as usize].flags &= !MF_SHADOW;
        }
    }

    /// G_DoCompleted
    pub fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        self.am_stop = true;
        if !self.is_commercial() {
            match self.gamemap {
                8 => {
                    self.gameaction = GameAction::Victory;
                    return;
                }
                9 => {
                    for p in self.players.iter_mut() {
                        p.didsecret = true;
                    }
                }
                _ => {}
            }
        }
        let cp = self.consoleplayer;
        self.wminfo.didsecret = self.players[cp].didsecret;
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
                self.wminfo.next = match self.gamemap {
                    31 | 32 => 15,
                    m => m,
                };
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            self.wminfo.next = match self.gameepisode {
                1 => 3,
                2 => 5,
                3 => 6,
                _ => 2,
            };
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        let key = if self.is_commercial() { (0, self.gamemap) } else { (self.gameepisode, self.gamemap) };
        self.wminfo.partime = 35 * self.info.pars.get(&key).copied().unwrap_or(0);
        self.wminfo.pnum = cp;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer {
                in_game: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
                score: 0,
            };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.wi_pending = true;
    }

    /// G_DoWorldDone
    pub fn do_world_done(&mut self) -> Result<(), String> {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level()?;
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
        Ok(())
    }

    /// The part of G_Ticker before the commands: rebirths and the actions of the game.
    /// Returns an error for a fatal problem (like a missing map).
    pub fn run_game_actions(&mut self) -> Result<(), String> {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        loop {
            match self.gameaction {
                GameAction::Nothing => break,
                GameAction::LoadLevel => self.do_load_level()?,
                GameAction::NewGame => self.do_new_game()?,
                GameAction::LoadGame => {
                    self.gameaction = GameAction::Nothing;
                    if let Some(p) = self.loadgame_path.take() {
                        if let Err(e) = self.load_game_file(&p) {
                            eprintln!("can't load {}: {}", p, e);
                        }
                    }
                }
                GameAction::SaveGame => {
                    self.gameaction = GameAction::Nothing;
                    let path = self.savegame_path(self.savegameslot);
                    match self.save_game_file(&path) {
                        Ok(()) => {
                            let cp = self.consoleplayer;
                            self.players[cp].message = Some(self.info.s("GGSAVED").to_string());
                        }
                        Err(e) => eprintln!("can't save {}: {}", path, e),
                    }
                    self.savedescription.clear();
                }
                GameAction::PlayDemo => {
                    // handled by the program around the game
                    break;
                }
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.start_finale(),
                GameAction::WorldDone => self.do_world_done()?,
                GameAction::Screenshot => {
                    self.gameaction = GameAction::Nothing;
                    self.screenshot_request = true;
                }
            }
        }
        Ok(())
    }

    /// The part of G_Ticker after the commands are in place: pause and save requests, then the level's tic.
    pub fn process_specials_and_tick(&mut self) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & BT_SPECIALMASK {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        self.pause_changed = true;
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
            // the turbo warning of the original, with north/east in place of forward
            let c = self.players[i].cmd;
            if (c.north as i32 > 50 || c.east as i32 > 50) && self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i {
                let names = ["HUSTR_PLRGREEN", "HUSTR_PLRINDIGO", "HUSTR_PLRBROWN", "HUSTR_PLRRED"];
                let cp = self.consoleplayer;
                self.players[cp].message = Some(format!("{} is turbo!", self.info.s(names[i])));
            }
        }
        if self.gamestate == GameState::Level {
            self.p_ticker();
        }
    }
}
