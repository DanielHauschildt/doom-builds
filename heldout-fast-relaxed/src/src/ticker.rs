// One tic of the game (chapter 01 §3) and demo playback (chapter 12).
use crate::game::*;
use crate::wad::fatal;

impl Game {
    pub fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let d = &self.demo;
        if d.is_empty() {
            fatal("Demo is empty");
        }
        if d[0] != 109 {
            fatal(&format!("Demo is from a different game version!\n(read {}, should be 109)", d[0]));
        }
        if d.len() < 13 {
            fatal("Demo header too short");
        }
        let skill = d[1] as i32;
        let episode = d[2] as i32;
        let map = d[3] as i32;
        self.deathmatch = d[4] as i32;
        self.respawnparm = d[5] != 0;
        self.fastparm = d[6] != 0;
        self.nomonsters = d[7] != 0;
        self.consoleplayer = d[8] as usize & 3;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = d[9 + i] != 0;
        }
        self.demo_p = 13;
        if self.playeringame[1] {
            self.netgame = true;
        }
        self.init_new(skill, episode, map);
        self.demoplayback = true;
    }

    fn read_demo_cmd(&mut self, pn: usize) -> bool {
        let p = self.demo_p;
        if p >= self.demo.len() || self.demo[p] == 0x80 {
            self.demo_ended = true;
            return false;
        }
        if p + 4 > self.demo.len() {
            self.demo_ended = true;
            return false;
        }
        let c = &mut self.players[pn].cmd;
        c.forwardmove = self.demo[p] as i8;
        c.sidemove = self.demo[p + 1] as i8;
        c.angleturn = ((self.demo[p + 2] as u16) << 8) as i16;
        c.buttons = self.demo[p + 3];
        self.demo_p += 4;
        true
    }

    /// Runs one tic. Returns false if the recording ended in this tic.
    pub fn g_ticker(&mut self) -> bool {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN {
                self.do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.gameaction = GameAction::Nothing,
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Nothing => {}
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                if self.demoplayback && !self.read_demo_cmd(i) {
                    return false;
                }
                let fm = self.players[i].cmd.forwardmove as i32;
                if fm > 50 {
                    self.players[i].turbo_marked = true;
                }
                if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.players[i].turbo_marked {
                    self.players[i].turbo_marked = false;
                    let colors = ["chat player 0", "chat player 1", "chat player 2", "chat player 3"];
                    let msg = format!("{}:  is turbo!", self.text(colors[i]));
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(msg);
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let b = self.players[i].cmd.buttons;
                if b & BT_SPECIAL != 0 {
                    match b & 3 {
                        1 => self.paused = !self.paused,
                        2 => {} // saving: not supported in playback output
                        _ => {}
                    }
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                self.st_ticker();
                self.hu_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => {}
        }
        self.gametic += 1;
        true
    }
}
