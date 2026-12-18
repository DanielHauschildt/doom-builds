//! Game flow (chapter 01 §3–§7): the tic, new games, levels, exits, rebirth, title loop.
use super::fixed::*;
use super::info::{mf, mt};
use super::level::*;
use super::*;

const DOOM1_PARS: [[i32; 9]; 3] = [
    [30, 75, 120, 90, 165, 180, 180, 30, 165],
    [90, 90, 90, 120, 90, 360, 240, 30, 170],
    [90, 45, 90, 150, 90, 90, 165, 30, 135],
];
const DOOM2_PARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150,
    300, 330, 420, 300, 180, 120, 30,
];

/// Fog shifts of chapter 04 §7.2, by direction 0°, 45°, …
const FOG_SHIFT: [(i32, i32); 8] = [
    (1310700, 500),
    (926460, 927160),
    (-500, 1310700),
    (-927160, 926460),
    (500, 876761216),
    (1311720, -1309700),
    (500, 500),
    (927160, 1311720),
];

pub const BTS_PAUSE: u8 = 1;
pub const BTS_SAVEGAME: u8 = 2;
pub const BTS_SAVEMASK: u8 = 4 + 8 + 16;
pub const BTS_SAVESHIFT: u8 = 2;

impl Game {
    /// One tic of the whole program (01 §3.1). `self.netcmds` holds the commands made for this tic.
    pub fn g_ticker(&mut self) {
        // 2
        if self.advancedemo {
            self.d_do_advance_demo();
        }
        // 3
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.g_do_reborn(i);
            }
        }
        // 4
        loop {
            let ga = std::mem::replace(&mut self.gameaction, GameAction::Nothing);
            match ga {
                GameAction::Nothing => break,
                GameAction::LoadLevel => self.g_do_load_level(),
                GameAction::NewGame => self.g_do_new_game(),
                GameAction::LoadGame => self.g_do_load_game(),
                GameAction::SaveGame => self.g_do_save_game(),
                GameAction::PlayDemo => self.g_do_play_demo(),
                GameAction::Completed => self.g_do_completed(),
                GameAction::Victory => self.f_start_finale(),
                GameAction::WorldDone => self.g_do_world_done(),
                GameAction::Screenshot => {
                    self.screenshot_pending = true;
                    let c = self.consoleplayer;
                    self.players[c].message = Some("screen shot".into());
                }
            }
            if self.exit_code.is_some() {
                return;
            }
        }
        // 5
        let buf = (self.gametic / self.ticdup) as usize % 128;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            self.players[i].cmd = self.netcmds[i];
            if self.demo.playback {
                self.demo_read_cmd(i);
                if self.exit_code.is_some() {
                    return;
                }
            }
            if self.demo.recording {
                self.demo_write_cmd(i);
                if self.exit_code.is_some() {
                    return;
                }
            }
            if !self.playeringame[i] {
                continue;
            }
            let cmd = self.players[i].cmd;
            if cmd.forwardmove as i32 > 50 {
                self.players[i].turbo_mark = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.players[i].turbo_mark {
                const NAMES: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let c = self.consoleplayer;
                self.players[c].message = Some(format!("{}:  is turbo!", NAMES[i]));
                self.players[i].turbo_mark = false;
            }
            if self.netgame && !self.demo.playback && self.gametic % self.ticdup == 0 {
                let v = match self.players[i].mo {
                    Some(m) => self.lvl.mobjs[m].x & 255,
                    None => self.rng.rnd as i32,
                };
                self.consistancy[i][buf] = v as i16;
            }
        }
        // 6
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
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
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        // 7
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
        if self.gamestate == GameState::Level && std::env::var_os("HORDE_TRACE").is_some() && self.gametic % 35 == 0 {
            let p = &self.players[self.consoleplayer];
            if let Some(m) = p.mo {
                let m = &self.lvl.mobjs[m];
                eprintln!("[t{}] lt {} hp {} ar {} x {} y {} z {} ang {} kills {} wpn {} ammo {:?} rnd {}", self.gametic, self.leveltime, p.health, p.armorpoints, m.x >> 16, m.y >> 16, m.z >> 16, m.angle >> 24, p.killcount, p.readyweapon, p.ammo, self.rng.prnd);
            }
        }
        // 8
        self.gametic += 1;
    }

    /// 01 §4.1
    pub fn g_init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.s_resume_sound();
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
        if self.edition == Edition::Shareware && episode > 1 {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if !self.is_doom2() && map > 9 {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        // fast monsters (01 §4.4)
        let speeds_fast = [(mt::BRUISERSHOT, 20), (mt::HEADSHOT, 20), (mt::TROOPSHOT, 20)];
        let speeds_slow = [(mt::BRUISERSHOT, 15), (mt::HEADSHOT, 10), (mt::TROOPSHOT, 10)];
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for s in 477..=489 {
                self.info.states[s].tics >>= 1;
            }
            for (t, v) in speeds_fast {
                self.info.mobjinfo[t].speed = v * FRACUNIT;
            }
        } else if skill != 4 && self.gameskill == 4 {
            for s in 477..=489 {
                self.info.states[s].tics <<= 1;
            }
            for (t, v) in speeds_slow {
                self.info.mobjinfo[t].speed = v * FRACUNIT;
            }
        }
        for i in 0..4 {
            self.players[i].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demo.playback = false;
        self.am_close_quiet();
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let sky = if self.is_doom2() {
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
        self.skytexture = self.texture_num_check(sky.as_bytes()).unwrap_or(0);
        self.g_do_load_level();
    }

    /// 01 §4.2
    pub fn g_do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        self.gamestate = GameState::Level;
        self.wipe_pending = true;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
            self.players[i].turbo_mark = false;
        }
        self.p_setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.ui_clear_input();
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
    }

    /// 01 §4.3: request from menu or cheat
    pub fn g_defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    pub fn g_do_new_game(&mut self) {
        self.demo.playback = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [true, false, false, false];
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.g_init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    /// 01 §5.1
    pub fn g_do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[pn].mo {
            self.lvl.mobjs[mo].player = None;
        }
        if self.deathmatch != 0 {
            self.g_deathmatch_spawn_player(pn);
            return;
        }
        let own = self.levelstarts[pn];
        if self.g_check_spot(pn, own) {
            self.spawn_player_as(pn, own);
            return;
        }
        for i in 0..4 {
            let s = self.levelstarts[i];
            if self.g_check_spot(pn, s) {
                self.spawn_player_as(pn, s);
                return;
            }
        }
        self.spawn_player_as(pn, own);
    }

    fn spawn_player_as(&mut self, pn: usize, mut s: MapThing) {
        s.type_ = pn as i16 + 1;
        self.spawn_player(s);
    }

    /// 04 §7.2 testing a start
    pub fn g_check_spot(&mut self, pn: usize, s: MapThing) -> bool {
        let x = (s.x as i32) << FRACBITS;
        let y = (s.y as i32) << FRACBITS;
        let Some(body) = self.players[pn].mo else {
            for i in 0..pn {
                if self.playeringame[i] {
                    if let Some(m) = self.players[i].mo {
                        if self.lvl.mobjs[m].x == x && self.lvl.mobjs[m].y == y {
                            return false;
                        }
                    }
                }
            }
            return true;
        };
        if !self.check_position(body, x, y) {
            return false;
        }
        if self.lvl.bodyque.len() < 32 {
            self.lvl.bodyque.resize(32, usize::MAX);
        }
        if self.lvl.bodyqueslot >= 32 {
            let old = self.lvl.bodyque[self.lvl.bodyqueslot % 32];
            if old != usize::MAX {
                self.remove_mobj(old);
            }
        }
        let slot = self.lvl.bodyqueslot % 32;
        self.lvl.bodyque[slot] = body;
        self.lvl.bodyqueslot += 1;
        let ss = self.lvl.point_in_subsector(x, y);
        let fz = self.lvl.sectors[self.lvl.subsectors[ss].sector].floorheight;
        let dir = (ANG45.wrapping_mul((s.angle as i32 / 45) as u32) >> 29) as usize;
        let (dx, dy) = FOG_SHIFT[dir];
        let fog = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fz, mt::TFOG);
        if self.players[self.consoleplayer].viewz != 1 {
            let snd = self.info.sfx_num("telept") as i32;
            self.s_start_sound(SndOrigin::Mobj(fog), snd);
        }
        true
    }

    /// 04 §7.3
    pub fn g_deathmatch_spawn_player(&mut self, pn: usize) {
        let n = self.lvl.deathmatchstarts.len();
        if n < 4 {
            self.fatal(&format!("Only {} deathmatch spots, 4 required", n));
        }
        for _ in 0..20 {
            let i = self.p_random() as usize % n;
            let s = self.lvl.deathmatchstarts[i];
            if self.g_check_spot(pn, s) {
                self.spawn_player_as(pn, s);
                return;
            }
        }
        if self.levelstart_seen[pn] {
            let s = self.levelstarts[pn];
            self.spawn_player_as(pn, s);
        } else if self.players[pn].mo.is_none() {
            self.fatal("no player start for deathmatch");
        }
    }

    /// 01 §6.1
    pub fn g_exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn g_secret_exit_level(&mut self) {
        self.secretexit = !(self.is_doom2() && self.wad.find("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    /// 01 §6.2
    pub fn g_do_completed(&mut self) {
        if std::env::var_os("HORDE_DEBUG").is_some() {
            eprintln!("[flow] level completed gametic {} map {}/{} secret {} leveltime {}", self.gametic, self.gameepisode, self.gamemap, self.secretexit, self.leveltime);
        }
        self.gameaction = GameAction::Nothing;
        for i in 0..4 {
            if self.playeringame[i] {
                let p = &mut self.players[i];
                p.powers = [0; 6];
                p.cards = [false; 6];
                if let Some(m) = p.mo {
                    self.lvl.mobjs[m].flags &= !mf::SHADOW;
                }
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
            }
        }
        self.am_stop();
        if !self.is_doom2() {
            if self.gamemap == 8 {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for p in self.players.iter_mut() {
                    p.didsecret = true;
                }
            }
        }
        let d2 = self.is_doom2();
        let mut w = std::mem::take(&mut self.wminfo);
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = self.gameepisode - 1;
        w.last = self.gamemap - 1;
        if d2 {
            if self.secretexit {
                match self.gamemap {
                    15 => w.next = 30,
                    31 => w.next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => w.next = 15,
                    m => w.next = m,
                }
            }
        } else if self.secretexit {
            w.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode {
                1 => w.next = 3,
                2 => w.next = 5,
                3 => w.next = 6,
                4 => w.next = 2,
                _ => {}
            }
        } else {
            w.next = self.gamemap;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.maxfrags = 0;
        let m = self.gamemap;
        w.partime = if d2 || self.gameepisode == 4 {
            let idx = if d2 { m - 1 } else { m };
            if (0..32).contains(&idx) {
                35 * DOOM2_PARS[idx as usize]
            } else if idx == 32 {
                -168538955
            } else {
                0
            }
        } else if (1..=3).contains(&self.gameepisode) && (1..=9).contains(&m) {
            35 * DOOM1_PARS[(self.gameepisode - 1) as usize][(m - 1) as usize]
        } else {
            0
        };
        w.pnum = self.consoleplayer;
        for i in 0..4 {
            let p = &self.players[i];
            w.plyr[i].in_ = self.playeringame[i];
            w.plyr[i].skills = p.killcount;
            w.plyr[i].sitems = p.itemcount;
            w.plyr[i].ssecret = p.secretcount;
            w.plyr[i].stime = self.leveltime;
            w.plyr[i].frags = p.frags;
        }
        self.wminfo = w;
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.wi_start();
    }

    /// 01 §6.4: the intermission (or a text screen) is finished
    pub fn g_world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            let c = self.consoleplayer;
            self.players[c].didsecret = true;
        }
        if self.is_doom2() {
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

    pub fn g_do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.g_do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---------------------------------------------------------------- title loop (01 §7)

    pub fn d_advance_demo(&mut self) {
        self.advancedemo = true;
    }

    pub fn d_start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.d_advance_demo();
    }

    pub fn d_page_ticker(&mut self) {
        self.pagetic -= 1;
        if self.pagetic < 0 {
            self.d_advance_demo();
        }
    }

    pub fn d_do_advance_demo(&mut self) {
        let c = self.consoleplayer;
        self.players[c].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if self.version == Version::Ultimate || self.version == Version::Final { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let d2 = self.is_doom2();
        match self.demosequence {
            0 => {
                self.pagetic = if d2 { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                self.s_change_music(if d2 { "dm2ttl" } else { "intro" }, false);
            }
            1 => self.g_defer_play_demo("demo1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.g_defer_play_demo("demo2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if d2 {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.s_change_music("dm2ttl", false);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.version >= Version::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.g_defer_play_demo("demo3"),
            _ => self.g_defer_play_demo("demo4"),
        }
    }
}
