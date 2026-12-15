//! Chapter 01 §5-10 and chapter 12 §3: game flow, level transitions, demo playback.
use crate::data::*;
use crate::game::*;
use crate::math::*;
use crate::p_mobj::map_angle;
use crate::sound::Origin;

pub const MAXAMMO: [i32; 4] = [200, 50, 300, 50];
const PARS: [[i32; 10]; 4] = [[0; 10], [0, 30, 75, 120, 90, 165, 180, 180, 30, 165], [0, 90, 90, 90, 120, 90, 360, 240, 30, 170], [0, 90, 45, 90, 150, 90, 90, 165, 30, 135]];
const CPARS: [i32; 32] = [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30];
const PLAYER_NAMES: [&str; 4] = ["HUSTR_PLRGREEN", "HUSTR_PLRINDIGO", "HUSTR_PLRBROWN", "HUSTR_PLRRED"];

impl Game {
    pub fn g_ticker(&mut self) {
        for i in 0..4 { if self.playeringame[i] && self.players[i].playerstate == PST_REBORN { self.do_reborn(i); } }
        while self.gameaction != GameAction::Nothing {
            match self.gameaction {
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => self.do_load_game(),
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Nothing => {}
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            self.players[i].cmd = if i == self.consoleplayer { self.netcmd } else { TicCmd::default() };
            if self.demoplayback {
                self.read_demo_ticcmd(i);
                if self.quit { return; }
            }
            if self.players[i].cmd.forwardmove > 0x32 && self.gametic & 31 == 0 && (self.gametic >> 5) & 3 == i as i32 {
                let m = format!("{}is turbo!", self.strings.get(PLAYER_NAMES[i]));
                self.players[self.consoleplayer].message = Some(m);
            }
        }
        for i in 0..4 {
            let b = self.players[i].cmd.buttons;
            if !self.playeringame[i] || b & BT_SPECIAL == 0 { continue; }
            match b & 3 {
                1 => { self.paused = !self.paused; self.snd.music_paused = self.paused; }
                2 => {
                    if self.savedescription.is_empty() { self.savedescription = "NET GAME".into(); }
                    self.savegameslot = ((b & 0x1C) >> 2) as i32;
                    self.gameaction = GameAction::SaveGame;
                }
                _ => {}
            }
        }
        match self.gamestate {
            GameState::Level => { self.p_ticker(); self.st_ticker(); self.am_ticker(); self.hu_ticker(); }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => { self.pagetic -= 1; if self.pagetic < 0 { self.advancedemo = true; } }
        }
    }

    // ---- new game and level load (§7)
    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill; self.d_episode = episode; self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }
    fn do_new_game(&mut self) {
        self.clear_net_state();
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }
    fn clear_net_state(&mut self) {
        self.demoplayback = false; self.netdemo = false; self.netgame = false; self.deathmatch = 0;
        for i in 1..4 { self.playeringame[i] = false; }
        self.respawnparm = false; self.fastparm = false; self.nomonsters = false;
        self.consoleplayer = 0;
    }
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.paused = false; self.snd.music_paused = false;
        let skill = skill.min(4);
        let mut ep = episode;
        if self.version >= Version::Ultimate { if ep == 0 { ep = 4; } } else { ep = ep.clamp(1, 3); }
        if ep > 1 && self.mode == GameMode::Shareware { ep = 1; }
        let mut map = map.max(1);
        if map > 9 && !self.commercial() { map = 9; }
        self.rndindex = 0; self.prndindex = 0;
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for s in 477..=489 { self.states[s].tics >>= 1; }
            for t in [MT_BRUISERSHOT, MT_HEADSHOT, MT_TROOPSHOT] { self.mobjinfo[t].speed = 20 * FRACUNIT; }
        } else if skill != 4 && self.gameskill == 4 {
            for s in 477..=489 { self.states[s].tics <<= 1; }
            self.mobjinfo[MT_BRUISERSHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[MT_HEADSHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[MT_TROOPSHOT].speed = 10 * FRACUNIT;
        }
        for p in self.players.iter_mut() { p.playerstate = PST_REBORN; }
        self.usergame = true; self.demoplayback = false; self.automapactive = false; self.viewactive = true;
        self.gameepisode = ep; self.gamemap = map; self.gameskill = skill;
        self.set_sky();
        self.do_load_level();
    }
    pub fn set_sky(&mut self) {
        let n = if self.commercial() { if self.gamemap < 12 { "SKY1".into() } else if self.gamemap < 21 { "SKY2".into() } else { "SKY3".into() } }
            else { format!("SKY{}", self.gameepisode.clamp(1, 4)) };
        self.rend.skytexture = self.r.texture_num(n.as_bytes()) as usize;
    }
    pub fn do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        if self.ui.disp.wipestate == Some(GameState::Level) { self.ui.disp.wipestate = None; }
        self.gamestate = GameState::Level;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD { self.players[i].playerstate = PST_REBORN; }
            self.players[i].frags = [0; 4];
        }
        if self.commercial() && matches!(self.version, Version::Final2 | Version::Chex) { self.set_sky(); }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.input.clear();
        self.sendpause = false; self.sendsave = false; self.paused = false;
    }

    // ---- players (§8)
    pub fn player_reborn(&mut self, pn: usize) {
        let o = &self.players[pn];
        let mut p = Player { frags: o.frags, killcount: o.killcount, itemcount: o.itemcount, secretcount: o.secretcount, ..Player::default() };
        p.usedown = true; p.attackdown = true;
        p.playerstate = PST_LIVE; p.health = 100;
        p.readyweapon = WP_PISTOL; p.pendingweapon = WP_PISTOL;
        p.weaponowned[WP_FIST] = true; p.weaponowned[WP_PISTOL] = true;
        p.ammo[AM_CLIP] = 50; p.maxammo = MAXAMMO;
        self.players[pn] = p;
    }
    fn check_spot(&mut self, pn: usize, mt: MapThing) -> bool {
        let (x, y) = (mt.x << 16, mt.y << 16);
        let mo = self.players[pn].mo;
        if mo == NIL {
            return !(0..pn).any(|i| self.mobjs.get(self.players[i].mo).is_some_and(|m| m.x == x && m.y == y));
        }
        if !self.check_position(mo, x, y) { return false; }
        let slot = self.bodyqueslot % 32;
        if self.bodyqueslot >= 32 { let old = self.bodyque[slot]; self.remove_mobj(old); }
        self.bodyque[slot] = mo;
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let an = map_angle(mt.angle);
        let z = self.sectors[self.subsectors[ss].sector].floorheight;
        let fog = { let _ = an; let (xa, ya) = dos_fog(mt.angle as i32); self.spawn_mobj(x.wrapping_add(xa.wrapping_mul(20)), y.wrapping_add(ya.wrapping_mul(20)), z, MT_TFOG) };
        if self.players[self.consoleplayer].viewz != 1 { self.start_sound(Origin::Mobj(fog), sfx_telept); }
        true
    }
    pub fn deathmatch_spawn_player(&mut self, pn: usize) {
        let n = self.dmstarts.len();
        if n < 4 { fatal(&format!("Only {n} deathmatch spots, 4 required")); }
        for _ in 0..20 {
            let i = self.p_random() as usize % n;
            if self.check_spot(pn, self.dmstarts[i]) {
                self.dmstarts[i].typ = pn as i32 + 1;
                self.spawn_player(self.dmstarts[i]);
                return;
            }
        }
        self.spawn_player(self.playerstarts[pn]);
    }
    fn do_reborn(&mut self, pn: usize) {
        if !self.netgame { self.gameaction = GameAction::LoadLevel; return; }
        let mo = self.players[pn].mo;
        if mo != NIL { self.mobjs[mo].player = NIL; }
        if self.deathmatch != 0 { self.deathmatch_spawn_player(pn); return; }
        if self.check_spot(pn, self.playerstarts[pn]) { self.spawn_player(self.playerstarts[pn]); return; }
        for i in 0..4 {
            if self.check_spot(pn, self.playerstarts[i]) {
                self.playerstarts[i].typ = pn as i32 + 1;
                self.spawn_player(self.playerstarts[i]);
                self.playerstarts[i].typ = i as i32 + 1;
                return;
            }
        }
        self.spawn_player(self.playerstarts[pn]);
    }

    // ---- completion (§9)
    pub fn exit_level(&mut self) { self.secretexit = false; self.gameaction = GameAction::Completed; }
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial() && self.wad.check("MAP31") < 0);
        self.gameaction = GameAction::Completed;
    }
    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let p = &mut self.players[i];
            p.powers = [0; 6]; p.cards = [false; 6];
            p.extralight = 0; p.fixedcolormap = 0; p.damagecount = 0; p.bonuscount = 0;
            if p.mo != NIL { self.mobjs[p.mo].flags &= !MF_SHADOW; }
        }
        if self.automapactive { self.am_stop(); }
        if !self.commercial() {
            if self.gamemap == 8 || (self.version == Version::Chex && self.gamemap == 5) { self.gameaction = GameAction::Victory; return; }
            if self.gamemap == 9 { for p in self.players.iter_mut() { p.didsecret = true; } }
        }
        let (ep, map) = (self.gameepisode, self.gamemap);
        let commercial = self.commercial();
        let w = &mut self.wminfo;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = ep - 1; w.last = map - 1;
        if commercial {
            if self.secretexit { match map { 15 => w.next = 30, 31 => w.next = 31, _ => {} } }
            else { w.next = if map == 31 || map == 32 { 15 } else { map }; }
        } else if self.secretexit { w.next = 8; }
        else if map == 9 { w.next = match ep { 1 => 3, 2 => 5, 3 => 6, 4 => 2, _ => w.next }; }
        else { w.next = map; }
        w.maxkills = self.totalkills; w.maxitems = self.totalitems; w.maxsecret = self.totalsecret; w.maxfrags = 0;
        let par = if commercial { self.strings.pars2.get(&map).copied().or(CPARS.get(map as usize - 1).copied()) }
            else { self.strings.pars1.get(&(ep, map)).copied().or(PARS.get(ep as usize).map(|r| r[map as usize])) };
        w.partime = 35 * par.unwrap_or(0);
        w.pnum = self.consoleplayer;
        for i in 0..4 {
            let p = &self.players[i];
            w.plyr[i] = WbPlayer { ingame: self.playeringame[i], skills: p.killcount, sitems: p.itemcount, ssecret: p.secretcount, stime: self.leveltime, frags: p.frags, score: 0 };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false; self.automapactive = false;
        self.wi_start();
    }
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit { self.players[self.consoleplayer].didsecret = true; }
        if self.commercial() && (matches!(self.gamemap, 6 | 11 | 20 | 30) || (self.secretexit && matches!(self.gamemap, 15 | 31))) { self.start_finale(); }
    }
    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---- demos (chapter 12 §3, chapter 16 §16.5.18)
    pub fn defered_play_demo(&mut self, name: &str) { self.defdemo = name.to_string(); self.gameaction = GameAction::PlayDemo; }
    fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let n = self.wad.get(&self.defdemo);
        self.demo = self.wad.data(n).to_vec();
        let code = match self.version { Version::V1_666 => 106, Version::V1_7 => 107, Version::V1_8 => 108, _ => 109 };
        let v = self.demo.first().copied().unwrap_or(0xFF);
        let old = v <= 4;
        if v != code && !(self.version == Version::V1_2 && old) {
            fatal(&format!("Demo is from a different game version! (read {v}, should be {code})"));
        }
        let hdr = if old { 7 } else { 13 };
        if self.demo.len() < hdr { fatal("demo lump too short"); }
        let h: Vec<i32> = self.demo[..hdr].iter().map(|&b| b as i32).collect();
        let (sk, opt, pl) = if old { (0, [0; 5], 3) } else { (1, [h[4], h[5], h[6], h[7], h[8]], 9) };
        self.deathmatch = opt[0]; self.respawnparm = opt[1] != 0; self.fastparm = opt[2] != 0; self.nomonsters = opt[3] != 0;
        self.consoleplayer = opt[4] as usize & 3;
        for i in 0..4 { self.playeringame[i] = h[pl + i] != 0; }
        self.demo_p = hdr;
        if self.playeringame[1] { self.netgame = true; self.netdemo = true; }
        self.init_new(h[sk], h[sk + 1], h[sk + 2]);
        self.usergame = false; self.demoplayback = true;
    }
    fn read_demo_ticcmd(&mut self, pn: usize) {
        let p = self.demo_p;
        if p + 4 > self.demo.len() || self.demo[p] == 0x80 { self.check_demo_status(); return; }
        let c = &mut self.players[pn].cmd;
        c.forwardmove = self.demo[p] as i8;
        c.sidemove = self.demo[p + 1] as i8;
        c.angleturn = ((self.demo[p + 2] as u16) << 8) as i16;
        c.buttons = self.demo[p + 3];
        self.demo_p += 4;
    }
    fn check_demo_status(&mut self) {
        self.demo_ended = true;
        if self.singledemo { self.quit = true; return; }
        self.clear_net_state();
        self.advancedemo = true;
    }

    // ---- attract loop (§10)
    pub fn start_title(&mut self) { self.gameaction = GameAction::Nothing; self.demosequence = -1; self.advancedemo = true; }
    pub fn do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PST_LIVE;
        self.advancedemo = false; self.usergame = false; self.paused = false; self.gameaction = GameAction::Nothing;
        let n = if matches!(self.version, Version::Ultimate | Version::Final) { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let c = self.commercial();
        let page = |g: &mut Game, tics: i32, name: &'static str| { g.pagetic = tics; g.pagename = name; g.gamestate = GameState::DemoScreen; };
        match self.demosequence {
            0 => { page(self, if c { 35 * 11 } else { 170 }, "TITLEPIC"); self.change_music(if c { mus_dm2ttl } else { mus_intro }, false); }
            2 => page(self, 200, "CREDIT"),
            4 if c => { page(self, 35 * 11, "TITLEPIC"); self.change_music(mus_dm2ttl, false); }
            4 => { let p = if self.version >= Version::Ultimate { "CREDIT" } else { "HELP2" }; page(self, 200, p) }
            1 => self.defered_play_demo("DEMO1"),
            3 => self.defered_play_demo("DEMO2"),
            5 => self.defered_play_demo("DEMO3"),
            _ => self.defered_play_demo("DEMO4"),
        }
    }
}

fn dos_fog(angle: i32) -> (i32, i32) { match (((angle / 45) as u32).wrapping_mul(0x20000000) >> 19) { 0 => (65535, 25), 1024 => (46323, 46358), 2048 => (-25, 65535), 3072 => (-46358, 46323), 4096 => (25, -170910304), 5120 => (65586, -65485), 6144 => (25, 25), 7168 => (46358, 65586), _ => panic!() } }
