//! Game flow: tics, new games, levels, exits, the title loop and recordings (chapters 01 and 12).
#![allow(dead_code)]
use super::*;

pub const DEMO_VERSION: u8 = 111;
pub const DEMOMARKER: u8 = 0x80;

#[derive(Clone, Debug, Default)]
pub struct DemoPlay {
    pub data: Vec<u8>,
    pub pos: usize,
}

#[derive(Clone, Debug, Default)]
pub struct DemoRec {
    pub name: String,
    pub buf: Vec<u8>,
    pub maxsize: usize,
}

#[derive(Clone, Debug, Default)]
pub struct FlowState {
    pub demoplayback: bool,
    pub play: Option<DemoPlay>,
    pub rec: Option<DemoRec>,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub netdemo: bool,
    pub defdemoname: String,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub loadgame_slot: i32,
    pub savegame_slot: i32,
    pub savedescription: String,
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    /// set when the program should end: (message, to stderr?, exit code)
    pub quit: Option<(String, i32)>,
    /// the q key is held (ends a recording)
    pub key_q_held: bool,
    pub starttime_ms: u128,
    pub realtime_ms: u128,
    pub savedir: String,
    /// level start happened in this tic (camera snap etc.)
    pub level_started: bool,
    pub level_serial: u64,
    pub fixlog: Vec<String>,
    pub resave: bool,
}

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
    // ---------- exits ----------
    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.mode == Mode::Commercial && self.res.wad.find("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    // ---------- §4.1 ----------
    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused { self.paused = false; self.snd.music_paused = false; }
        if skill > 4 { skill = 4; }
        if self.version >= Version::Ultimate {
            if episode == 0 { episode = 4; }
        } else {
            if episode < 1 { episode = 1; }
            if episode > 3 { episode = 3; }
        }
        if self.mode == Mode::Shareware && episode > 1 { episode = 1; }
        if map < 1 { map = 1; }
        if map > 9 && self.mode != Mode::Commercial { map = 9; }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        // §4.4 fast monsters
        let prev = self.prev_skill_fast;
        if self.fastparm || (skill == 4 && prev != 4) {
            for i in 477..=489 { self.states[i].tics >>= 1; }
            self.mobjinfo[MT_BRUISERSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && prev == 4 {
            for i in 477..=489 { self.states[i].tics <<= 1; }
            self.mobjinfo[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        self.prev_skill_fast = skill;
        for p in 0..4 { self.players[p].playerstate = PST_REBORN; }
        self.usergame = true;
        self.paused = false;
        self.flow.demoplayback = false;
        self.automap_close_new_game();
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let sky = if self.mode == Mode::Commercial {
            if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" }
        } else {
            match episode { 2 => "SKY2", 3 => "SKY3", 4 => "SKY4", _ => "SKY1" }
        };
        self.skytexture = self.res.texture_num(sky);
        self.do_load_level();
    }

    pub fn map_name(&self, episode: i32, map: i32) -> String {
        if self.mode == Mode::Commercial { format!("MAP{:02}", map) } else { format!("E{}M{}", episode, map) }
    }

    // ---------- §4.2 ----------
    pub fn do_load_level(&mut self) {
        self.ui.wipe_pending = true;
        self.gamestate = GameState::Level;
        for p in 0..4 {
            if self.playeringame[p] && self.players[p].playerstate == PST_DEAD { self.players[p].playerstate = PST_REBORN; }
            self.players[p].frags = [0; 4];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.ui.clear_input = true;
        self.paused = false;
        self.flow.level_started = true;
        for p in 0..4 { self.players[p].turbo_mark = false; }
    }

    fn level_music(&self) -> usize {
        if self.mode == Mode::Commercial {
            Game::music_num("runnin") + (self.gamemap - 1).max(0) as usize
        } else if self.gameepisode < 4 {
            Game::music_num("e1m1") + ((self.gameepisode - 1) * 9 + self.gamemap - 1).max(0) as usize
        } else {
            let t = ["e3m4", "e3m2", "e3m3", "e1m5", "e2m7", "e2m4", "e2m6", "e2m5", "e1m9"];
            Game::music_num(t[((self.gamemap - 1).clamp(0, 8)) as usize])
        }
    }

    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in 0..4 {
            self.players[p].killcount = 0;
            self.players[p].secretcount = 0;
            self.players[p].itemcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        // S_Start
        self.stop_all_sounds();
        let mus = self.level_music();
        if mus > 67 { crate::fatal("Bad music number"); }
        self.change_music(mus, true);
        // fresh level
        self.mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        self.leveltime = 0;
        let name = self.map_name(self.gameepisode, self.gamemap);
        self.lv = level::Level::load(&self.res, &name);
        self.flow.level_serial += 1;
        if !self.nofix { self.fix_map(); }
        self.bodyqueslot = 0;
        self.bodyque.clear();
        self.deathmatchstarts.clear();
        self.playerstarts = [None; 4];
        self.braintargets.clear();
        self.braintargeton = 0;
        for p in 0..4 { self.players[p].mo = None; }
        let things = self.lv.things.clone();
        for mt in things {
            if self.mode != Mode::Commercial && matches!(mt.typ, 68 | 64 | 88 | 89 | 69 | 67 | 71 | 65 | 66 | 84) { break; }
            self.spawn_map_thing(mt);
        }
        if self.deathmatch != 0 {
            for p in 0..4 {
                if self.playeringame[p] {
                    self.players[p].mo = None;
                    self.deathmatch_spawn_player(p, true);
                }
            }
        } else {
            for p in 0..4 {
                if self.playeringame[p] && self.playerstarts[p].is_none() {
                    crate::fatal(&format!("P_SetupLevel: missing player {} start", p + 1));
                }
            }
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
        // VARIANT §1: routes are made after the things are placed
        for p in 0..4 {
            if self.playeringame[p] && self.players[p].mo.is_some() { self.make_route(p); }
        }
        self.ui.level_start = true;
    }

    // ---------- chapter 04 §7.4 ----------
    pub fn player_reborn(&mut self, p: usize) {
        let pl = &mut self.players[p];
        let frags = pl.frags;
        let killcount = pl.killcount;
        let itemcount = pl.itemcount;
        let secretcount = pl.secretcount;
        *pl = Player::default();
        pl.frags = frags;
        pl.killcount = killcount;
        pl.itemcount = itemcount;
        pl.secretcount = secretcount;
        pl.usedown = true;
        pl.attackdown = true;
        pl.playerstate = PST_LIVE;
        pl.health = self.initial_health;
        pl.readyweapon = WP_PISTOL;
        pl.pendingweapon = WP_PISTOL;
        pl.weaponowned[WP_FIST as usize] = true;
        pl.weaponowned[WP_PISTOL as usize] = true;
        pl.ammo[0] = self.initial_bullets;
        pl.maxammo = [200, 50, 300, 50];
    }

    fn check_spot(&mut self, p: usize, mt: MapThing) -> bool {
        let old = match self.players[p].mo { Some(m) => m, None => {
            // while loading: free unless a lower player's body stands exactly there
            for i in 0..p {
                if !self.playeringame[i] { continue; }
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m].x == (mt.x as i32) << 16 && self.mobjs[m].y == (mt.y as i32) << 16 { return false; }
                }
            }
            return true;
        } };
        let x = (mt.x as i32) << 16;
        let y = (mt.y as i32) << 16;
        if !self.check_position(old, x, y) { return false; }
        if self.bodyque.len() >= 32 {
            let slot = self.bodyqueslot % 32;
            let b = self.bodyque[slot];
            self.remove_mobj(b);
            self.bodyque[slot] = old;
        } else {
            self.bodyque.push(old);
        }
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let fz = self.lv.sectors[self.lv.subsectors[ss].sector].floorheight;
        const XS: [i32; 8] = [1310700, 926460, -500, -927160, 500, 1311720, 500, 927160];
        const YS: [i32; 8] = [500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720];
        let an = ((ANG45.wrapping_mul((mt.angle as i32 / 45) as u32)) >> 29) as usize;
        let fog = self.spawn_mobj(x.wrapping_add(XS[an]), y.wrapping_add(YS[an]), fz, MT_TFOG);
        if self.players[self.consoleplayer].viewz != 1 { self.start_sound(Some(fog), sound_num("telept")); }
        true
    }

    fn deathmatch_spawn_player(&mut self, p: usize, loading: bool) -> bool {
        let n = self.deathmatchstarts.len();
        if n < 4 { crate::fatal("Only 4 deathmatch spots, 4 required"); }
        for _ in 0..20 {
            let i = (self.rng.p() as usize) % n;
            let mut mt = self.deathmatchstarts[i];
            if self.check_spot(p, mt) {
                mt.typ = p as i16 + 1;
                self.spawn_player(mt);
                return true;
            }
        }
        match self.playerstarts[p] {
            Some(mt) => { self.spawn_player(mt); true }
            None => {
                if self.players[p].mo.is_none() && loading { crate::fatal("no player start for deathmatch"); }
                false
            }
        }
    }

    fn do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(m) = self.players[p].mo { self.mobjs[m].player = None; }
        if self.deathmatch != 0 {
            if !self.deathmatch_spawn_player(p, false) { return; }
        } else {
            let own = self.playerstarts[p].unwrap_or(self.playerstarts_ever[p]);
            if self.check_spot(p, own) {
                self.spawn_player(own);
            } else {
                let mut done = false;
                for i in 0..4 {
                    let mut mt = self.playerstarts[i].unwrap_or(self.playerstarts_ever[i]);
                    if self.check_spot(p, mt) {
                        mt.typ = p as i16 + 1;
                        self.spawn_player(mt);
                        done = true;
                        break;
                    }
                }
                if !done { self.spawn_player(own); }
            }
        }
        if self.players[p].mo.is_some() { self.make_route(p); }
    }

    // ---------- §6 ----------
    fn player_finish_level(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.powers = [0; 6];
        pl.cards = [false; 6];
        if let Some(m) = pl.mo { self.mobjs[m].flags &= !MF_SHADOW; }
        let pl = &mut self.players[p];
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.damagecount = 0;
        pl.bonuscount = 0;
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for p in 0..4 { if self.playeringame[p] { self.player_finish_level(p); } }
        if self.ui.automap.active { self.automap_stop(); }
        if self.mode != Mode::Commercial {
            if self.gamemap == 8 { self.gameaction = GameAction::Victory; return; }
            if self.gamemap == 9 { for p in 0..4 { self.players[p].didsecret = true; } }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.mode == Mode::Commercial {
            if self.secretexit {
                match self.gamemap { 15 => self.wminfo.next = 30, 31 => self.wminfo.next = 31, _ => {} }
            } else {
                match self.gamemap { 31 | 32 => self.wminfo.next = 15, m => self.wminfo.next = m }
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
        self.wminfo.partime = if self.mode == Mode::Commercial {
            if self.gamemap == 33 { -168538955 } else if (1..=32).contains(&self.gamemap) { 35 * CPARS[(self.gamemap - 1) as usize] } else { 0 }
        } else if self.gameepisode == 4 {
            let m = self.gamemap as usize;
            if m < 32 { 35 * CPARS[m] } else { 0 }
        } else if (1..=3).contains(&self.gameepisode) && (0..10).contains(&self.gamemap) {
            35 * PARS[self.gameepisode as usize][self.gamemap as usize]
        } else { 0 };
        self.wminfo.pnum = self.consoleplayer as i32;
        for i in 0..4 {
            let pl = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer { ingame: self.playeringame[i], skills: pl.killcount, sitems: pl.itemcount, ssecret: pl.secretcount, stime: self.leveltime, frags: pl.frags, score: 0 };
        }
        self.gamestate = GameState::Intermission;
        self.ui.automap.active = false;
        self.ui.palette_forget = true;
        self.wi_start();
    }

    /// Called by the intermission when it ends (chapter 01 §6.4).
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit { self.players[self.consoleplayer].didsecret = true; }
        if self.mode == Mode::Commercial {
            let m = self.gamemap;
            if ((m == 15 || m == 31) && self.secretexit) || matches!(m, 6 | 11 | 20 | 30) {
                self.f_start_finale();
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
    }

    // ---------- new game ----------
    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.flow.d_skill = skill;
        self.flow.d_episode = episode;
        self.flow.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    fn do_new_game(&mut self) {
        self.flow.demoplayback = false;
        self.flow.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [true, false, false, false];
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.flow.d_skill, self.flow.d_episode, self.flow.d_map);
        self.init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    // ---------- title loop (§7) ----------
    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.flow.demosequence = -1;
        self.flow.advancedemo = true;
    }

    fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PST_LIVE;
        self.flow.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let steps = if self.version == Version::Ultimate { 7 } else { 6 };
        self.flow.demosequence = (self.flow.demosequence + 1) % steps;
        let commercial = self.mode == Mode::Commercial;
        match self.flow.demosequence {
            0 => {
                self.flow.pagetic = if commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.flow.pagename = "TITLEPIC".into();
                let m = if commercial { "dm2ttl" } else { "intro" };
                self.change_music(Game::music_num(m), false);
            }
            1 => self.defered_play_demo("DEMO1"),
            2 => { self.flow.pagetic = 200; self.gamestate = GameState::DemoScreen; self.flow.pagename = "CREDIT".into(); }
            3 => self.defered_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if commercial {
                    self.flow.pagetic = 35 * 11;
                    self.flow.pagename = "TITLEPIC".into();
                    self.change_music(Game::music_num("dm2ttl"), false);
                } else {
                    self.flow.pagetic = 200;
                    self.flow.pagename = if self.version == Version::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defered_play_demo("DEMO3"),
            _ => self.defered_play_demo("DEMO4"),
        }
    }

    fn page_ticker(&mut self) {
        self.flow.pagetic -= 1;
        if self.flow.pagetic < 0 { self.flow.advancedemo = true; }
    }

    // ---------- recordings (chapter 12) ----------
    pub fn defered_play_demo(&mut self, name: &str) {
        self.flow.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let data = match self.res.wad.get(&self.flow.defdemoname) {
            Some(d) => d.to_vec(),
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", self.flow.defdemoname)),
        };
        let ver = data.first().copied().unwrap_or(0);
        if ver != DEMO_VERSION {
            if self.flow.singledemo {
                crate::fatal(&format!("Demo is from a different game version! (read {}, expected {})", ver, DEMO_VERSION));
            }
            // VARIANT §8: skipped in the title loop
            self.flow.advancedemo = true;
            return;
        }
        let b = |i: usize| data.get(i).copied().unwrap_or(0);
        let skill = b(1) as i32;
        let episode = b(2) as i32;
        let map = b(3) as i32;
        self.deathmatch = b(4) as i32;
        self.respawnparm = b(5) != 0;
        self.fastparm = b(6) != 0;
        self.nomonsters = b(7) != 0;
        self.consoleplayer = (b(8) & 3) as usize;
        for i in 0..4 { self.playeringame[i] = b(9 + i) != 0; }
        if self.playeringame[1] || self.solonet { self.netgame = true; self.flow.netdemo = true; }
        self.init_new(skill, episode, map);
        self.usergame = false;
        self.flow.demoplayback = true;
        self.flow.play = Some(DemoPlay { data, pos: 13 });
    }

    pub fn record_demo(&mut self, name: &str, maxdemo_kb: Option<usize>) {
        self.usergame = false;
        let name = format!("{}.lmp", name);
        let maxsize = maxdemo_kb.map(|k| k * 1024).unwrap_or(0x20000);
        self.flow.rec = Some(DemoRec { name, buf: Vec::new(), maxsize });
    }

    pub fn begin_recording(&mut self) {
        let mut h = vec![DEMO_VERSION, self.gameskill as u8, self.gameepisode as u8, self.gamemap as u8, self.deathmatch as u8,
            self.respawnparm as u8, self.fastparm as u8, self.nomonsters as u8, self.consoleplayer as u8];
        for i in 0..4 { h.push(self.playeringame[i] as u8); }
        if let Some(r) = self.flow.rec.as_mut() { r.buf = h; }
    }

    /// Returns false if the playback ended here.
    fn read_demo_cmd(&mut self, p: usize) -> bool {
        let play = self.flow.play.as_mut().unwrap();
        let d = &play.data;
        if play.pos >= d.len() || d[play.pos] == DEMOMARKER {
            self.check_demo_status();
            return false;
        }
        let g = |i: usize| d.get(i).copied().unwrap_or(0);
        let c = &mut self.players[p].cmd;
        c.forwardmove = g(play.pos) as i8;
        c.sidemove = g(play.pos + 1) as i8;
        c.angleturn = ((g(play.pos + 2) as u16) << 8) as i16;
        c.buttons = g(play.pos + 3);
        play.pos += 4;
        true
    }

    fn write_demo_cmd(&mut self, p: usize) {
        if self.flow.key_q_held { self.end_recording(); return; }
        let c = self.players[p].cmd;
        if c.forwardmove == -128 { self.end_recording(); return; }
        let r = self.flow.rec.as_mut().unwrap();
        if r.buf.len() + 16 > r.maxsize { self.end_recording(); return; }
        // variant §8: forward and turn are recorded as 0
        let _ = c.angleturn;
        r.buf.extend_from_slice(&[0, c.sidemove as u8, 0, c.buttons]);
        let c = &mut self.players[p].cmd;
        c.forwardmove = 0;
        c.angleturn = 0;
    }

    pub fn end_recording(&mut self) {
        if let Some(mut r) = self.flow.rec.take() {
            r.buf.push(DEMOMARKER);
            if let Err(e) = std::fs::write(&r.name, &r.buf) { eprintln!("can't write {}: {}", r.name, e); }
            self.flow.quit = Some((format!("Demo {} recorded", r.name), 0));
        }
    }

    /// Writes a recording being made (used on fatal errors and quitting).
    pub fn flush_recording(&mut self) {
        if let Some(mut r) = self.flow.rec.take() {
            r.buf.push(DEMOMARKER);
            let _ = std::fs::write(&r.name, &r.buf);
        }
    }

    fn check_demo_status(&mut self) {
        if self.flow.timingdemo {
            let real = (self.flow.realtime_ms.saturating_sub(self.flow.starttime_ms) * 35 / 1000) as i64;
            self.flow.quit = Some((format!("timed {} gametics in {} realtics", self.gametic, real), 0));
            self.flow.demoplayback = false;
            self.flow.play = None;
            return;
        }
        if self.flow.demoplayback {
            if self.flow.singledemo {
                self.flow.quit = Some((String::new(), 0));
                self.flow.demoplayback = false;
                self.flow.play = None;
                return;
            }
            self.flow.demoplayback = false;
            self.flow.play = None;
            self.flow.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame[1] = false;
            self.playeringame[2] = false;
            self.playeringame[3] = false;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.flow.advancedemo = true;
        }
    }

    // ---------- one tic (§3.1) ----------
    /// `cmds[p]` is the command made for player p in this tic.
    pub fn tick(&mut self, cmds: &[TicCmd; 4]) {
        self.flow.level_started = false;
        if self.flow.advancedemo { self.do_advance_demo(); }
        for p in 0..4 {
            if self.playeringame[p] && self.players[p].playerstate == PST_REBORN { self.do_reborn(p); }
        }
        let mut guard = 0;
        while self.gameaction != GameAction::Nothing {
            guard += 1;
            if guard > 16 { break; }
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => {
                    self.do_load_game();
                    if self.flow.resave { self.flow.resave = false; self.flow.savegame_slot = 0; self.flow.savedescription = "TEST".into(); self.gameaction = GameAction::SaveGame; }
                }
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => { self.gameaction = GameAction::Nothing; self.f_start_finale(); }
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => { self.ui.screenshot_request = true; let cp = self.consoleplayer; self.players[cp].message = Some(self.text("screen shot")); self.gameaction = GameAction::Nothing; }
                GameAction::Nothing => {}
            }
            if self.flow.quit.is_some() { return; }
        }
        for p in 0..4 {
            if !self.playeringame[p] { continue; }
            self.players[p].cmd = cmds[p];
            if self.flow.demoplayback {
                if !self.read_demo_cmd(p) {
                    if self.flow.quit.is_some() { return; }
                }
            }
            if self.flow.rec.is_some() {
                self.write_demo_cmd(p);
                if self.flow.quit.is_some() { return; }
            }
            // turbo warning
            if self.players[p].cmd.forwardmove as i32 > 50 { self.players[p].turbo_mark = true; }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == p && self.players[p].turbo_mark {
                let color = ["Green", "Indigo", "Brown", "Red"][p];
                let cp = self.consoleplayer;
                self.players[cp].message = Some(format!("{}:  is turbo!", color));
                self.players[p].turbo_mark = false;
            }
        }
        for p in 0..4 {
            if !self.playeringame[p] { continue; }
            let b = self.players[p].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => { self.paused = !self.paused; self.snd.music_paused = self.paused; }
                    2 => {
                        if self.flow.savedescription.is_empty() { self.flow.savedescription = "NET GAME".into(); }
                        self.flow.savegame_slot = ((b & 0x1c) >> 2) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.p_ticker();
                self.level_ui_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic += 1;
    }

    /// The level itself (§3.1 "The level").
    fn p_ticker(&mut self) {
        if self.paused { return; }
        if self.ui.menu_active && !self.netgame && !self.flow.demoplayback && self.players[self.consoleplayer].viewz != 1 { return; }
        for p in 0..4 {
            if self.playeringame[p] { self.player_think(p); }
        }
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Th::Mobj(m) => { if !self.mobjs[m].removed { self.mobj_thinker(m); } }
                Th::Mover(id) => { if !self.movers[id].removed { self.run_mover(id); } }
            }
            i += 1;
        }
        // drop removed entries
        let mobjs = &self.mobjs;
        let movers = &self.movers;
        self.thinkers.retain(|t| match *t { Th::Mobj(m) => !mobjs[m].removed, Th::Mover(id) => !movers[id].removed });
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
    }
}
