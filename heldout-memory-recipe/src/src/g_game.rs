// g_game.c and the d_main.c demo loop
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

pub const DEMOMARKER: u8 = 0x80;
pub const VERSION: u8 = 109;
const TURBOTHRESHOLD: i8 = 0x32;
pub const BODYQUESIZE: usize = 32;

impl Game {
    pub fn g_init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.s_resume_sound();
        }
        if skill > 4 { skill = 4; }
        if episode < 1 { episode = 1; }
        match self.gamemode {
            GameMode::Retail => { if episode > 4 { episode = 4; } }
            GameMode::Shareware => { if episode > 1 { episode = 1; } }
            _ => { if episode > 3 { episode = 3; } }
        }
        if map < 1 { map = 1; }
        if map > 9 && !self.commercial() { map = 9; }
        self.m_clear_random();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in S_SARG_RUN1..=S_SARG_PAIN2 { self.states[i].tics >>= 1; }
            self.mobjinfo[MT_BRUISERSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in S_SARG_RUN1..=S_SARG_PAIN2 { self.states[i].tics <<= 1; }
            self.mobjinfo[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        for p in self.players.iter_mut() { p.playerstate = PlayerState::Reborn; }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let sky = if self.commercial() {
            if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" }
        } else {
            match episode { 1 => "SKY1", 2 => "SKY2", 3 => "SKY3", _ => "SKY4" }
        };
        self.r.skytexture = self.rd.texture_num(sky);
        self.g_do_load_level();
    }

    pub fn g_do_load_level(&mut self) {
        self.r.skyflatnum = self.rd.flat_num(&self.wad, "F_SKY1");
        if self.r.wipegamestate == Some(GameState::Level) {
            self.r.wipegamestate = None;
        }
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; MAXPLAYERS];
        }
        let (e, m, s) = (self.gameepisode, self.gamemap, self.gameskill);
        self.p_setup_level(e, m, s);
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.input.clear_keys();
        self.paused = false;
        self.input.sendpause = false;
    }

    pub fn g_player_reborn(&mut self, pn: usize) {
        let old = &self.players[pn];
        let (frags, kc, ic, sc) = (old.frags, old.killcount, old.itemcount, old.secretcount);
        let mut p = Player::default();
        p.frags = frags;
        p.killcount = kc;
        p.itemcount = ic;
        p.secretcount = sc;
        p.usedown = true;
        p.attackdown = true;
        p.playerstate = PlayerState::Live;
        p.health = self.deh.initial_health;
        p.readyweapon = WP_PISTOL;
        p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST] = true;
        p.weaponowned[WP_PISTOL] = true;
        p.ammo[AM_CLIP] = self.deh.initial_bullets;
        p.maxammo = self.maxammo;
        self.players[pn] = p;
    }

    fn g_check_spot(&mut self, pn: usize, mt: &MapThing) -> bool {
        let x = (mt.x as i32) << FRACBITS;
        let y = (mt.y as i32) << FRACBITS;
        let Some(pmo) = self.players[pn].mo else {
            for i in 0..pn {
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m].x == x && self.mobjs[m].y == y { return false; }
                }
            }
            return true;
        };
        if !self.p_check_position(pmo, x, y) {
            return false;
        }
        if self.bodyqueslot >= BODYQUESIZE {
            if let Some(b) = self.bodyque[self.bodyqueslot % BODYQUESIZE] {
                self.p_remove_mobj(b);
            }
        }
        self.bodyque[self.bodyqueslot % BODYQUESIZE] = Some(pmo);
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let an = (ANG45.wrapping_mul((mt.angle as i32 / 45) as u32) >> ANGLETOFINESHIFT) as usize;
        let fh = self.lv.sectors[self.lv.subsectors[ss].sector].floorheight;
        let mo = self.p_spawn_mobj(x + 20 * finecosine(an), y + 20 * finesine(an), fh, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.s_start_sound(Some(mo), SFX_TELEPT);
        }
        true
    }

    pub fn g_deathmatch_spawn_player(&mut self, pn: usize) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            panic!("Only {} deathmatch spots, 4 required", selections);
        }
        for _ in 0..20 {
            let i = (self.p_random() as usize) % selections;
            let mt = self.deathmatchstarts[i];
            if self.g_check_spot(pn, &mt) {
                self.deathmatchstarts[i].type_ = (pn + 1) as i16;
                let mt = self.deathmatchstarts[i];
                self.p_spawn_player(&mt);
                return;
            }
        }
        let mt = self.playerstarts[pn];
        self.p_spawn_player(&mt);
    }

    fn g_do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[pn].mo {
            self.mobjs[mo].player = None;
        }
        if self.deathmatch != 0 {
            self.g_deathmatch_spawn_player(pn);
            return;
        }
        let mt = self.playerstarts[pn];
        if self.g_check_spot(pn, &mt) {
            self.p_spawn_player(&mt);
            return;
        }
        for i in 0..MAXPLAYERS {
            let mt = self.playerstarts[i];
            if self.g_check_spot(pn, &mt) {
                self.playerstarts[i].type_ = (pn + 1) as i16;
                let m2 = self.playerstarts[i];
                self.p_spawn_player(&m2);
                self.playerstarts[i].type_ = (i + 1) as i16;
                return;
            }
        }
        let mt = self.playerstarts[pn];
        self.p_spawn_player(&mt);
    }

    pub fn g_exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn g_secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial() && self.wad.check_num("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    fn g_player_finish_level(&mut self, pn: usize) {
        let p = &mut self.players[pn];
        p.powers = [0; NUMPOWERS];
        p.cards = [false; NUMCARDS];
        if let Some(mo) = p.mo {
            self.mobjs[mo].flags &= !MF_SHADOW;
        }
        let p = &mut self.players[pn];
        p.extralight = 0;
        p.fixedcolormap = 0;
        p.damagecount = 0;
        p.bonuscount = 0;
    }

    fn g_do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] { self.g_player_finish_level(i); }
        }
        if self.automapactive { self.am_stop(); }
        if !self.commercial() {
            match self.gamemap {
                8 => { self.gameaction = GameAction::Victory; return; }
                9 => { for p in self.players.iter_mut() { p.didsecret = true; } }
                _ => {}
            }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.commercial() {
            if self.secretexit {
                match self.gamemap { 15 => self.wminfo.next = 30, 31 => self.wminfo.next = 31, _ => {} }
            } else {
                match self.gamemap { 31 | 32 => self.wminfo.next = 15, m => self.wminfo.next = m }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            self.wminfo.next = match self.gameepisode { 1 => 3, 2 => 5, 3 => 6, _ => 2 };
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = if self.commercial() {
            35 * self.cpars[((self.gamemap - 1) as usize).min(31)]
        } else {
            35 * self.pars[(self.gameepisode as usize).min(3)][(self.gamemap as usize).min(9)]
        };
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer {
                in_: self.playeringame[i], skills: p.killcount, sitems: p.itemcount, ssecret: p.secretcount,
                stime: self.leveltime, frags: p.frags, score: 0,
            };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        let wm = self.wminfo;
        self.wi_start(wm);
    }

    pub fn g_world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.commercial() {
            match self.gamemap {
                15 | 31 => { if self.secretexit { self.f_start_finale(); } }
                6 | 11 | 20 | 30 => self.f_start_finale(),
                _ => {}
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

    // ------------- demos -------------
    pub fn g_defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    fn load_demo_data(&self, name: &str) -> Option<Vec<u8>> {
        let candidates = [name.to_string(), format!("{}.lmp", name)];
        for c in candidates.iter() {
            if std::path::Path::new(c).is_file() {
                if let Ok(d) = std::fs::read(c) { return Some(d); }
            }
        }
        let base = std::path::Path::new(name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        self.wad.try_lump(&base).map(|d| d.to_vec())
    }

    fn g_do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.defdemoname.clone();
        let Some(data) = self.load_demo_data(&name) else {
            eprintln!("Demo {} not found", name);
            return;
        };
        if data.is_empty() || data[0] != VERSION {
            eprintln!("Demo is from a different game version!");
            return;
        }
        let skill = data[1] as i32;
        if crate::args::check_parm("-debugdemo").is_some() { eprintln!("demo header {:?}", &data[..13]); }
        let episode = data[2] as i32;
        let map = data[3] as i32;
        self.deathmatch = data[4] as i32;
        self.respawnparm = data[5] != 0;
        self.fastparm = data[6] != 0;
        self.nomonsters = data[7] != 0;
        self.consoleplayer = data[8] as usize;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = data[9 + i] != 0;
        }
        if self.playeringame[1] {
            self.netgame = true;
            self.netdemo = true;
        }
        self.demobuffer = data;
        self.demo_p = 13;
        self.precache = false;
        self.g_init_new(skill, episode, map);
        self.precache = true;
        self.usergame = false;
        self.demoplayback = true;
    }

    fn g_read_demo_ticcmd(&mut self, pn: usize) {
        if self.demo_p >= self.demobuffer.len() || self.demobuffer[self.demo_p] == DEMOMARKER {
            self.g_check_demo_status();
            return;
        }
        let d = &self.demobuffer[self.demo_p..];
        if d.len() < 4 {
            self.g_check_demo_status();
            return;
        }
        let cmd = &mut self.players[pn].cmd;
        cmd.forwardmove = d[0] as i8;
        cmd.sidemove = d[1] as i8;
        cmd.angleturn = ((d[2] as u16) << 8) as i16;
        cmd.buttons = d[3];
        self.demo_p += 4;
    }

    fn g_write_demo_ticcmd(&mut self, pn: usize) {
        if self.input.quit_recording {
            self.g_check_demo_status();
            return;
        }
        let cmd = self.players[pn].cmd;
        let p = self.demo_p;
        if self.demobuffer.len() < p + 4 { self.demobuffer.resize(p + 4, 0); }
        self.demobuffer[p] = cmd.forwardmove as u8;
        self.demobuffer[p + 1] = cmd.sidemove as u8;
        self.demobuffer[p + 2] = ((cmd.angleturn as i32 + 128) >> 8) as u8;
        self.demobuffer[p + 3] = cmd.buttons;
        if p + 4 > self.record_maxsize.saturating_sub(16) {
            self.g_check_demo_status();
            return;
        }
        // read back to guarantee identical behaviour
        let d = &self.demobuffer[p..p + 4];
        let c = &mut self.players[pn].cmd;
        c.forwardmove = d[0] as i8;
        c.sidemove = d[1] as i8;
        c.angleturn = ((d[2] as u16) << 8) as i16;
        c.buttons = d[3];
        self.demo_p += 4;
    }

    pub fn g_record_demo(&mut self, name: &str) {
        self.usergame = false;
        self.demoname = if name.to_ascii_lowercase().ends_with(".lmp") { name.to_string() } else { format!("{}.lmp", name) };
        self.record_maxsize = 0x20000;
        if let Some(v) = crate::args::parm_value("-maxdemo") {
            self.record_maxsize = v.parse::<usize>().unwrap_or(128) * 1024;
        }
        self.demobuffer = Vec::with_capacity(self.record_maxsize);
        self.demorecording = true;
    }

    pub fn g_begin_recording(&mut self) {
        self.demobuffer.clear();
        self.demobuffer.push(VERSION);
        self.demobuffer.push(self.gameskill as u8);
        self.demobuffer.push(self.gameepisode as u8);
        self.demobuffer.push(self.gamemap as u8);
        self.demobuffer.push(self.deathmatch as u8);
        self.demobuffer.push(self.respawnparm as u8);
        self.demobuffer.push(self.fastparm as u8);
        self.demobuffer.push(self.nomonsters as u8);
        self.demobuffer.push(self.consoleplayer as u8);
        for i in 0..MAXPLAYERS {
            self.demobuffer.push(self.playeringame[i] as u8);
        }
        self.demo_p = self.demobuffer.len();
    }

    pub fn g_time_demo(&mut self, name: &str) {
        self.nodrawers = crate::args::check_parm("-nodraw").is_some();
        self.noblit = crate::args::check_parm("-noblit").is_some();
        self.timingdemo = true;
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    pub fn g_check_demo_status(&mut self) -> bool {
        if self.timingdemo {
            let realtics = (self.starttime.elapsed().as_secs_f64() * 35.0) as i64;
            self.report_end_state();
            println!("timed {} gametics in {} realtics", self.gametic, realtics);
            crate::quit(0);
        }
        if self.demoplayback {
            if self.singledemo {
                self.report_end_state();
                crate::quit(0);
            }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame[1] = false;
            self.playeringame[2] = false;
            self.playeringame[3] = false;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.d_advance_demo();
            return true;
        }
        if self.demorecording {
            let end = self.demo_p.min(self.demobuffer.len());
            self.demobuffer.truncate(end);
            self.demobuffer.push(DEMOMARKER);
            if let Err(e) = std::fs::write(&self.demoname, &self.demobuffer) {
                eprintln!("could not write {}: {}", self.demoname, e);
            }
            self.demorecording = false;
            println!("Demo {} recorded", self.demoname);
            crate::quit(0);
        }
        false
    }

    /// prints a summary of the game state (used to check demo playback)
    pub fn report_end_state(&self) {
        if crate::args::check_parm("-quiet").is_some() { return; }
        eprintln!(
            "end: gametic={} gamestate={:?} map=E{}M{}/MAP{:02} leveltime={} totalkills={} totalitems={} totalsecret={} prnd={}",
            self.gametic, self.gamestate, self.gameepisode, self.gamemap, self.gamemap, self.leveltime,
            self.totalkills, self.totalitems, self.totalsecret, self.prndindex
        );
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let p = &self.players[i];
            let (x, y, z, a) = match p.mo { Some(m) => { let m = &self.mobjs[m]; (m.x, m.y, m.z, m.angle) } None => (0, 0, 0, 0) };
            eprintln!(
                "  player{}{}: health={} armor={} state={:?} pos=({:.2},{:.2},{:.2}) angle={:.2} kills={} items={} secrets={} weapon={}",
                i + 1, if i == self.consoleplayer { "*" } else { "" }, p.health, p.armorpoints, p.playerstate,
                x as f64 / 65536.0, y as f64 / 65536.0, z as f64 / 65536.0, (a as f64) * 360.0 / 4294967296.0,
                p.killcount, p.itemcount, p.secretcount, p.readyweapon
            );
        }
    }

    // ------------- ticker -------------
    pub fn g_ticker(&mut self) {
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.g_do_reborn(i);
            }
        }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.g_do_load_level(),
                GameAction::NewGame => self.g_do_new_game(),
                GameAction::LoadGame => { self.gameaction = GameAction::Nothing; }
                GameAction::SaveGame => { self.gameaction = GameAction::Nothing; }
                GameAction::PlayDemo => self.g_do_play_demo(),
                GameAction::Completed => self.g_do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.g_do_world_done(),
                GameAction::Screenshot => { self.video.want_screenshot = true; self.gameaction = GameAction::Nothing; }
                GameAction::Nothing => {}
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.players[i].cmd = self.input.netcmds[i];
                if self.demoplayback {
                    self.g_read_demo_ticcmd(i);
                }
                if self.demorecording {
                    self.g_write_demo_ticcmd(i);
                }
                let cmd = self.players[i].cmd;
                if cmd.forwardmove > TURBOTHRESHOLD && (self.gametic & 31) == 0 && ((self.gametic >> 5) & 3) as usize == i {
                    let msg = format!("{} is turbo!", ["Green", "Indigo", "Brown", "Red"][i]);
                    self.players[self.consoleplayer].message = Some(msg);
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                if self.players[i].cmd.buttons & BT_SPECIALMASK == BTS_PAUSE {
                    self.paused = !self.paused;
                    if self.paused { self.s_pause_sound(); } else { self.s_resume_sound(); }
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

    pub fn g_defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    fn g_do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame[1] = false;
        self.playeringame[2] = false;
        self.playeringame[3] = false;
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.d_skill, self.d_episode, self.d_map);
        self.g_init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    // ------------- title loop -------------
    pub fn d_page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.d_advance_demo();
        }
    }
    pub fn d_advance_demo(&mut self) { self.advancedemo = true; }

    pub fn d_do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        self.demosequence = if self.gamemode == GameMode::Retail { (self.demosequence + 1) % 7 } else { (self.demosequence + 1) % 6 };
        match self.demosequence {
            0 => {
                self.pagetic = if self.commercial() { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                if self.commercial() { self.s_start_music("dm2ttl"); } else { self.s_start_music("intro"); }
            }
            1 => self.g_defered_play_demo("demo1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.g_defered_play_demo("demo2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if self.commercial() {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.s_start_music("dm2ttl");
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.gamemode == GameMode::Retail { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.g_defered_play_demo("demo3"),
            6 => self.g_defered_play_demo("demo4"),
            _ => {}
        }
    }

    pub fn d_start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.d_advance_demo();
    }
}
