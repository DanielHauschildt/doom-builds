//! Game flow: tics, games, levels, title loop, recordings (chapters 01 and 12).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

const DEMOMARKER: u8 = 0x80;

const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330,
    420, 300, 180, 120, 30,
];

impl Game {
    pub fn version_code(&self) -> i32 {
        match self.version {
            GameVersion::V1_2 => 0,
            GameVersion::V1_666 => 106,
            GameVersion::V1_7 => 107,
            GameVersion::V1_8 => 108,
            _ => 109,
        }
    }

    /// One tic of the whole game (01 §3.1).
    pub fn ticker(&mut self) {
        if self.advancedemo { self.do_advance_demo(); }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_REBORN { self.do_reborn(i); }
        }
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
                    self.ui.screenshot_wanted = true;
                    self.players[self.consoleplayer].message = Some("screen shot".to_string());
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
        }
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            if i == self.consoleplayer || !self.opts.netgame {
                if i == self.consoleplayer { self.players[i].cmd = self.local_cmd; }
            }
            if self.demoplayback { self.read_demo_ticcmd(i); }
            if self.demorecording { self.write_demo_ticcmd(i); }
            if !self.playeringame[i] { continue; }
            let cmd = self.players[i].cmd;
            if cmd.forwardmove as i32 > 50 { self.turbodetected[i] = true; }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) % 4) as usize == i && self.turbodetected[i] {
                let names = ["Green", "Indigo", "Brown", "Red"];
                self.players[self.consoleplayer].message = Some(format!("{}:  is turbo!", names[i]));
                self.turbodetected[i] = false;
            }
        }
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & BT_SPECIALMASK {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        if self.paused { self.pause_sound(); } else { self.resume_sound(); }
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() { self.savedescription = "NET GAME".to_string(); }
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
                if self.pagetic < 0 { self.advancedemo = true; }
            }
        }
        self.compact_thinkers();
    }

    /// The level's tic (01 §3.1, 04 §1.1).
    fn p_ticker(&mut self) {
        if self.paused { return; }
        if !self.opts.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 { return; }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] { self.player_think(i); }
        }
        let mut t = 0;
        while t < self.thinkers.len() {
            match self.thinkers[t] {
                Thinker::Mobj(m) => self.mobj_thinker(m),
                Thinker::Mover(m) => self.run_mover(m),
                Thinker::Removed => {}
            }
            t += 1;
        }
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }

    // ------------------------------------------------------------ games and levels
    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.opts.netgame = false;
        self.opts.deathmatch = 0;
        for i in 1..MAXPLAYERS { self.playeringame[i] = false; }
        self.opts.respawnparm = false;
        self.opts.fastparm = false;
        self.opts.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.resume_sound();
        }
        if skill > 4 { skill = 4; }
        if self.version >= GameVersion::Ultimate {
            if episode == 0 { episode = 4; }
        } else {
            if episode < 1 { episode = 1; }
            if episode > 3 { episode = 3; }
        }
        if episode > 1 && self.mode == GameMode::Shareware { episode = 1; }
        if map < 1 { map = 1; }
        if map > 9 && self.mode != GameMode::Commercial { map = 9; }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.opts.respawnparm;
        let r = 477usize..=489usize;
        if self.opts.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in r { self.states[i].tics >>= 1; }
            self.mobjinfo[MT_BARON_SHOT as usize].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_CACODEMON_SHOT as usize].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_IMP_SHOT as usize].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in r { self.states[i].tics <<= 1; }
            self.mobjinfo[MT_BARON_SHOT as usize].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_CACODEMON_SHOT as usize].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_IMP_SHOT as usize].speed = 10 * FRACUNIT;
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
        let sky = if self.mode == GameMode::Commercial {
            if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" }
        } else {
            match episode { 2 => "SKY2", 3 => "SKY3", 4 => "SKY4", _ => "SKY1" }
        };
        self.skytexture = self.texture_num_str(sky);
        self.do_load_level();
    }

    pub fn do_load_level(&mut self) {
        let t0 = std::time::Instant::now();
        self.do_load_level_inner();
        self.platform.level_loads += 1;
        self.platform.last_load = t0.elapsed();
    }

    fn do_load_level_inner(&mut self) {
        if self.version == GameVersion::Final2 || self.version == GameVersion::Chex {
            if self.mode == GameMode::Commercial {
                let sky = if self.gamemap < 12 { "SKY1" } else if self.gamemap < 21 { "SKY2" } else { "SKY3" };
                self.skytexture = self.texture_num_str(sky);
            }
        }
        self.ui.force_wipe = true;
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            self.turbodetected[i] = false;
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD {
                self.players[i].playerstate = PST_REBORN;
            }
            self.players[i].frags = [0; 4];
        }
        let (e, m) = (self.gameepisode, self.gamemap);
        if crate::trace_on() { eprintln!("[tic {}] load level E{}M{} skill {}", self.gametic, e, m, self.gameskill); }
        self.setup_level(e, m);
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.input_clear();
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
        self.ui.level_start();
    }

    fn do_reborn(&mut self, pn: usize) {
        if !self.opts.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(m) = self.players[pn].mo { self.mobjs[m].player = None; }
        if self.opts.deathmatch != 0 {
            self.deathmatch_spawn_player(pn, false);
            return;
        }
        let own = self.playerstarts[pn];
        if self.check_spot(pn, own, false) {
            self.spawn_player(own);
            return;
        }
        for i in 0..MAXPLAYERS {
            let mut st = self.playerstarts[i];
            if self.check_spot(pn, st, false) {
                st.type_ = pn as i16 + 1;
                self.spawn_player(st);
                return;
            }
        }
        self.spawn_player(own);
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.mode == GameMode::Commercial && self.wad.check_num("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    fn player_finish_level(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.powers = [0; 6];
        p.cards = [false; 6];
        if let Some(m) = p.mo { self.mobjs[m].flags &= !MF_SHADOWED; }
        let p = &mut self.players[pn];
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] { self.player_finish_level(i); }
        }
        if self.automapactive { self.am_stop(); }
        if self.mode != GameMode::Commercial {
            let lastmap = if self.version == GameVersion::Chex { 5 } else { 8 };
            if self.gamemap == lastmap {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for i in 0..MAXPLAYERS { self.players[i].didsecret = true; }
            }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.mode == GameMode::Commercial {
            if self.secretexit {
                match self.gamemap { 15 => self.wminfo.next = 30, 31 => self.wminfo.next = 31, _ => {} }
            } else {
                match self.gamemap { 31 | 32 => self.wminfo.next = 15, _ => self.wminfo.next = self.gamemap }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode { 1 => self.wminfo.next = 3, 2 => self.wminfo.next = 5, 3 => self.wminfo.next = 6, 4 => self.wminfo.next = 2, _ => {} }
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = if self.mode == GameMode::Commercial {
            if self.gamemap >= 1 && self.gamemap <= 32 { 35 * CPARS[(self.gamemap - 1) as usize] }
            else if self.gamemap == 33 { -168538955 } else { 0 }
        } else if self.version == GameVersion::Chex && self.gameepisode == 1 && self.gamemap >= 1 && self.gamemap <= 5 {
            35 * [120, 360, 480, 200, 360][(self.gamemap - 1) as usize]
        } else if self.gameepisode >= 1 && self.gameepisode <= 3 && self.gamemap >= 1 && self.gamemap <= 9 {
            35 * PARS[self.gameepisode as usize][self.gamemap as usize]
        } else if self.gamemap >= 0 && (self.gamemap as usize) < 32 {
            35 * CPARS[self.gamemap as usize]
        } else { 0 };
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer {
                in_: self.playeringame[i],
                skills: p.killcount,
                sitems: p.itemcount,
                ssecret: p.secretcount,
                stime: self.leveltime,
                frags: p.frags,
                score: 0,
            };
        }
        if crate::trace_on() {
            let p = &self.players[self.consoleplayer];
            eprintln!("[tic {}] completed E{}M{} secret={} time={} kills {}/{} items {}/{} secrets {}/{} health {}", self.gametic, self.gameepisode, self.gamemap, self.secretexit, self.leveltime, p.killcount, self.totalkills, p.itemcount, self.totalitems, p.secretcount, self.totalsecret, p.health);
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }

    /// Called when the intermission ends (01 §6.4).
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit { self.players[self.consoleplayer].didsecret = true; }
        if self.mode == GameMode::Commercial {
            let finale = match self.gamemap {
                15 | 31 => self.secretexit,
                6 | 11 | 20 | 30 => true,
                _ => false,
            };
            if finale { self.f_start_finale(); }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ------------------------------------------------------------ title loop
    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }

    fn do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if self.version == GameVersion::Ultimate || self.version == GameVersion::Final { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let doom2 = self.mode == GameMode::Commercial;
        match self.demosequence {
            0 => {
                self.pagetic = if doom2 { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                if doom2 { self.change_music(MUS_DM2TTL, false); } else { self.change_music(MUS_INTRO, false); }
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
                if doom2 {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.change_music(MUS_DM2TTL, false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version >= GameVersion::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defered_play_demo("DEMO3"),
            6 => self.defered_play_demo("DEMO4"),
            _ => {}
        }
    }

    // ------------------------------------------------------------ recordings
    pub fn defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let lump = match self.wad.check_num(&self.defdemoname) {
            Some(l) => l,
            None => fatal(&format!("W_GetNumForName: {} not found!", self.defdemoname)),
        };
        let buf = self.wad.lump(lump).to_vec();
        let mut p = 0usize;
        let rd = |p: &mut usize| -> u8 { let v = buf.get(*p).copied().unwrap_or(0); *p += 1; v };
        let first = rd(&mut p);
        let (skill, episode, map);
        if first <= 4 {
            if self.version != GameVersion::V1_2 {
                fatal(&format!("Demo is from a different game version!\n(read {}, should be {})", first, self.version_code()));
            }
            skill = first as i32;
            episode = rd(&mut p) as i32;
            map = rd(&mut p) as i32;
            self.opts.deathmatch = 0;
            self.opts.respawnparm = false;
            self.opts.fastparm = false;
            self.opts.nomonsters = false;
            self.consoleplayer = 0;
        } else {
            let ok = first as i32 == self.version_code() || (self.version == GameVersion::V1_2 && first == 109);
            if !ok {
                fatal(&format!("Demo is from a different game version!\n(read {}, should be {})", first, self.version_code()));
            }
            skill = rd(&mut p) as i32;
            episode = rd(&mut p) as i32;
            map = rd(&mut p) as i32;
            self.opts.deathmatch = rd(&mut p) as i32;
            self.opts.respawnparm = rd(&mut p) != 0;
            self.opts.fastparm = rd(&mut p) != 0;
            self.opts.nomonsters = rd(&mut p) != 0;
            self.consoleplayer = rd(&mut p) as usize & 3;
        }
        for i in 0..MAXPLAYERS { self.playeringame[i] = rd(&mut p) != 0; }
        if self.playeringame[1] || self.opts.solonet {
            self.opts.netgame = true;
            self.netdemo = true;
        }
        self.demobuffer = buf;
        self.demo_p = p;
        self.init_new(skill, episode, map);
        self.demo_starttic = crate::now_tics();
        self.usergame = false;
        self.demoplayback = true;
    }

    fn read_demo_ticcmd(&mut self, pn: usize) {
        let p = self.demo_p;
        if p >= self.demobuffer.len() || self.demobuffer[p] == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        let b = |i: usize| -> u8 { self.demobuffer.get(p + i).copied().unwrap_or(0) };
        let cmd = &mut self.players[pn].cmd;
        cmd.forwardmove = b(0) as i8;
        cmd.sidemove = b(1) as i8;
        cmd.angleturn = ((b(2) as u16) << 8) as i16;
        cmd.buttons = b(3);
        self.demo_p += 4;
    }

    fn write_demo_ticcmd(&mut self, pn: usize) {
        if self.input_demo_quit_held() {
            self.check_demo_status();
            return;
        }
        let cmd = self.players[pn].cmd;
        if self.demobuffer.len() + 16 > self.demo_maxsize {
            self.check_demo_status();
            return;
        }
        if cmd.forwardmove as u8 == DEMOMARKER {
            self.check_demo_status();
            return;
        }
        self.demobuffer.push(cmd.forwardmove as u8);
        self.demobuffer.push(cmd.sidemove as u8);
        self.demobuffer.push(((cmd.angleturn as i32 + 128) >> 8) as u8);
        self.demobuffer.push(cmd.buttons);
        // the game uses what a playback would read
        let n = self.demobuffer.len();
        let c = &mut self.players[pn].cmd;
        c.forwardmove = self.demobuffer[n - 4] as i8;
        c.sidemove = self.demobuffer[n - 3] as i8;
        c.angleturn = ((self.demobuffer[n - 2] as u16) << 8) as i16;
        c.buttons = self.demobuffer[n - 1];
    }

    pub fn record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.demoname = format!("{}.lmp", name);
        self.demobuffer.clear();
        self.demorecording = true;
    }

    pub fn begin_recording(&mut self) {
        let mut b = Vec::new();
        // with -loadgame the game isn't loaded yet: skill, episode and map are 0 (12 §2)
        let (sk, ep, mp) = if self.gameaction == GameAction::LoadGame { (0, 0, 0) } else { (self.gameskill, self.gameepisode, self.gamemap) };
        if self.version == GameVersion::V1_2 {
            b.push(sk as u8);
            b.push(ep as u8);
            b.push(mp as u8);
        } else {
            b.push(self.version_code() as u8);
            b.push(sk as u8);
            b.push(ep as u8);
            b.push(mp as u8);
            b.push(self.opts.deathmatch as u8);
            b.push(self.opts.respawnparm as u8);
            b.push(self.opts.fastparm as u8);
            b.push(self.opts.nomonsters as u8);
            b.push(self.consoleplayer as u8);
        }
        for i in 0..MAXPLAYERS { b.push(self.playeringame[i] as u8); }
        self.demobuffer = b;
    }

    /// Ends playback or recording (12 §2, §3.3). Returns true if a playback ended.
    pub fn check_demo_status(&mut self) -> bool {
        if crate::trace_on() && self.demoplayback {
            let p = &self.players[self.consoleplayer];
            let pos = p.mo.map(|m| (self.mobjs[m].x >> 16, self.mobjs[m].y >> 16)).unwrap_or((0, 0));
            eprintln!("[tic {}] demo end: state {:?} leveltime {} health {} armor {} kills {} items {} secrets {} pos {:?} weapon {} ammo {:?}", self.gametic, self.gamestate, self.leveltime, p.health, p.armorpoints, p.killcount, p.itemcount, p.secretcount, pos, p.readyweapon, p.ammo);
        }
        if self.opts.timedemo && self.demoplayback {
            let realtics = crate::now_tics() - self.demo_starttic;
            crate::finish(&format!("timed {} gametics in {} realtics", self.gametic, realtics), 0);
        }
        if self.demoplayback {
            if self.opts.singledemo { crate::finish("", 0); }
            self.demoplayback = false;
            self.netdemo = false;
            self.opts.netgame = false;
            self.opts.deathmatch = 0;
            for i in 1..MAXPLAYERS { self.playeringame[i] = false; }
            self.opts.respawnparm = false;
            self.opts.fastparm = false;
            self.opts.nomonsters = false;
            self.consoleplayer = 0;
            self.advancedemo = true;
            return true;
        }
        if self.demorecording {
            self.finish_recording();
            crate::finish(&format!("Demo {} recorded", self.demoname), 0);
        }
        false
    }

    pub fn finish_recording(&mut self) {
        if !self.demorecording { return; }
        self.demobuffer.push(DEMOMARKER);
        if let Err(e) = std::fs::write(&self.demoname, &self.demobuffer) {
            eprintln!("could not write {}: {}", self.demoname, e);
        }
        self.demorecording = false;
    }
}
