//! Game flow (chapter 01 §3-§7), level setup (03 §3), rebirth (04 §7).
use crate::fixed::*;
use crate::game::level::{Map, MapThing};
use crate::game::mobj::*;
use crate::game::types::*;
use crate::game::*;
use crate::tables::*;

pub const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
pub const CPARS: [i32; 32] = [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
    240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30];

/// 04 §7.2 fog shift by direction / 45.
const FOG_SHIFT: [(i32, i32); 8] = [(1310700, 500), (926460, 927160), (-500, 1310700), (-927160, 926460),
    (500, 876761216), (1311720, -1309700), (500, 500), (927160, 1311720)];

/// Title loop state (01 §7).
#[derive(Clone, Debug, Default)]
pub struct TitleLoop { pub demosequence: i32, pub pagetic: i32, pub pagename: String, pub advancedemo: bool }

impl Game {
    pub fn map_name(&self, ep: i32, map: i32) -> String {
        if self.commercial() { format!("MAP{:02}", map) } else { format!("E{}M{}", ep, map) }
    }

    /// P_SetupLevel (03 §3).
    pub fn setup_level(&mut self) {
        let lt_mark = self.consoleplayer;
        for p in self.players.iter_mut() { p.killcount = 0; p.itemcount = 0; p.secretcount = 0; }
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        self.players[lt_mark].viewz = 1;
        self.sound.stop_all();
        self.sound.set_gamemap(self.gamemap);
        let mus = crate::sound::level_music(self.commercial(), self.gameepisode, self.gamemap);
        self.sound.change_music(mus, true);
        self.level = None;
        let name = self.map_name(self.gameepisode, self.gamemap);
        let res = crate::assets::Resolver { assets: &self.assets, wad: &self.wad };
        let map = Map::load(&self.wad, &name, &res);
        self.level = Some(Level::new(map));
        self.lvl_mut().bodyqueslot = 0;
        // things
        let things = self.map().things.clone();
        let doom2 = self.commercial();
        for t in things {
            if !doom2 && matches!(t.typ, 64..=69 | 71 | 84 | 88 | 89) { break; }
            self.spawn_map_thing(t);
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] { self.players[i].mo = None; self.deathmatch_spawn_player(i, true); }
            }
        } else {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] && self.players[i].mo.is_none() { crate::fatal(&format!("P_SetupLevel: missing player {} start", i + 1)); }
            }
        }
        self.lvl_mut().itemrespawnque.clear();
        self.spawn_specials();
    }

    /// A player's body was gone: is a start free? (04 §7.2 testing a start)
    fn check_spot(&mut self, pn: usize, mt: MapThing, loading: bool) -> bool {
        let x = (mt.x as i32) << FRACBITS; let y = (mt.y as i32) << FRACBITS;
        if loading {
            for i in 0..pn {
                if !self.playeringame[i] { continue; }
                if let Some(m) = self.players[i].mo { if self.mo(m).x == x && self.mo(m).y == y { return false; } }
            }
            return true;
        }
        let Some(old) = self.players[pn].mo else { return true };
        if !self.check_position(old, x, y) { return false; }
        let l = self.lvl_mut();
        if l.bodyqueslot >= 32 { let b = l.bodyque[l.bodyqueslot % 32]; self.remove_mobj(b); }
        let l = self.lvl_mut();
        let slot = l.bodyqueslot % 32;
        if l.bodyque.len() <= slot { l.bodyque.push(old); } else { l.bodyque[slot] = old; }
        l.bodyqueslot += 1;
        let sec = self.map().sector_at(x, y);
        let fh = self.map().sectors[sec].floorheight;
        let (dx, dy) = FOG_SHIFT[((mt.angle as i32 / 45).rem_euclid(8)) as usize];
        let fog = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fh, MT_TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 { self.start_sound(Some(fog), SFX_TELEPT); }
        true
    }

    /// 04 §7.3. Returns false if no body could be made.
    fn deathmatch_spawn_player(&mut self, pn: usize, loading: bool) -> bool {
        let n = self.lvl().deathmatchstarts.len();
        if n < 4 { crate::fatal("Only {} deathmatch spots, 4 required"); }
        for _ in 0..20 {
            let i = (self.rng.p() as usize) % n;
            let mut mt = self.lvl().deathmatchstarts[i];
            if self.check_spot(pn, mt, loading) {
                mt.typ = pn as i16 + 1;
                self.spawn_player(mt);
                return true;
            }
        }
        if !self.playerstart_known[pn] {
            if loading { crate::fatal("no player start for deathmatch"); }
            return false;
        }
        let mt = self.playerstarts[pn];
        self.spawn_player(mt);
        true
    }

    /// G_DoReborn (01 §5.1, 04 §7.2).
    pub fn do_reborn(&mut self, pn: usize) {
        if !self.netgame { self.gameaction = GameAction::LoadLevel; return; }
        if let Some(m) = self.players[pn].mo { self.mo_mut(m).player = None; }
        if self.deathmatch != 0 {
            if !self.deathmatch_spawn_player(pn, false) {
                if let Some(m) = self.players[pn].mo { self.mo_mut(m).player = Some(pn); }
            }
            return;
        }
        let own = self.playerstarts[pn];
        if self.check_spot(pn, own, false) { self.spawn_player(own); return; }
        for i in 0..MAXPLAYERS {
            let mut mt = self.playerstarts[i];
            if self.check_spot(pn, mt, false) {
                mt.typ = pn as i16 + 1;
                self.spawn_player(mt);
                return;
            }
        }
        self.spawn_player(own);
    }

    /// G_InitNew (01 §4.1).
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        if self.paused { self.paused = false; self.sound.resume_music(); }
        let skill = skill.min(4);
        let mut episode = episode;
        if self.version == GameVersion::Ultimate { if episode == 0 { episode = 4; } }
        else { episode = episode.clamp(1, 3); }
        if self.edition == Edition::Shareware && episode > 1 { episode = 1; }
        let mut map = map.max(1);
        if !self.commercial() && map > 9 { map = 9; }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.opts.respawnparm;
        // fast monsters (01 §4.4)
        if self.opts.fastparm || (skill == 4 && self.prev_skill_for_fast != 4) {
            for s in 477..=489 { self.info.states[s].tics >>= 1; }
            self.info.mobjinfo[MT_BARON_SHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[MT_CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[MT_IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.prev_skill_for_fast == 4 {
            for s in 477..=489 { self.info.states[s].tics <<= 1; }
            self.info.mobjinfo[MT_BARON_SHOT].speed = 15 * FRACUNIT;
            self.info.mobjinfo[MT_CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.info.mobjinfo[MT_IMP_SHOT].speed = 10 * FRACUNIT;
        }
        self.prev_skill_for_fast = skill;
        for p in self.players.iter_mut() { p.playerstate = PST_REBORN; }
        self.usergame = true;
        self.paused = false;
        self.demo.playback = false;
        self.ui_events.push(UiEvent::AutomapStop);
        self.viewactive = true;
        self.gameepisode = episode; self.gamemap = map; self.gameskill = skill;
        self.skytexture = {
            let name = if self.commercial() { if map < 12 { "SKY1" } else if map < 21 { "SKY2" } else { "SKY3" } }
                else { match episode { 2 => "SKY2", 3 => "SKY3", 4 => "SKY4", _ => "SKY1" } };
            self.assets.check_texture(name.as_bytes()).unwrap_or(0)
        };
        self.do_load_level();
    }

    /// G_DoLoadLevel (01 §4.2).
    pub fn do_load_level(&mut self) {
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD { self.players[i].playerstate = PST_REBORN; }
            self.players[i].frags = [0; 4];
            self.players[i].turbo_mark = false;
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.paused = false;
        self.ui_events.push(UiEvent::LevelStart);
    }

    /// G_DeferedInitNew / new game from menu or cheat (01 §4.3).
    pub fn do_new_game(&mut self) {
        self.demo.playback = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [true, false, false, false];
        self.consoleplayer = 0;
        self.opts.respawnparm = false; self.opts.fastparm = false; self.opts.nomonsters = false;
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill; self.d_episode = episode; self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    pub fn exit_level(&mut self) { self.secretexit = false; self.gameaction = GameAction::Completed; }
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial() && self.wad.check("MAP31").is_none());
        self.gameaction = GameAction::Completed;
    }

    /// G_DoCompleted (01 §6.2).
    pub fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let p = &mut self.players[i];
            p.powers = [0; 6]; p.cards = [false; 6];
            p.extralight = 0; p.fixedcolormap = 0; p.damagecount = 0; p.bonuscount = 0;
            if let Some(m) = p.mo { self.mo_mut(m).flags &= !MF_SHADOWED; }
        }
        self.ui_events.push(UiEvent::AutomapStop);
        if !self.commercial() && self.gamemap == 8 {
            self.gameaction = GameAction::Victory;
            return;
        }
        if !self.commercial() && self.gamemap == 9 { for p in self.players.iter_mut() { p.didsecret = true; } }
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
            match self.gameepisode { 1 => self.wminfo.next = 3, 2 => self.wminfo.next = 5, 3 => self.wminfo.next = 6, 4 => self.wminfo.next = 2, _ => {} }
        } else {
            self.wminfo.next = self.gamemap;
        }
        let (tk, ti, ts) = { let l = self.lvl(); (l.totalkills, l.totalitems, l.totalsecret) };
        self.wminfo.maxkills = tk; self.wminfo.maxitems = ti; self.wminfo.maxsecret = ts;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = if self.commercial() {
            if self.gamemap >= 1 && self.gamemap <= 32 { 35 * CPARS[self.gamemap as usize - 1] } else { -168538955 }
        } else if self.gameepisode >= 1 && self.gameepisode <= 3 {
            35 * PARS[self.gameepisode as usize][self.gamemap as usize]
        } else if self.gamemap >= 0 && (self.gamemap as usize) < 32 {
            35 * CPARS[self.gamemap as usize]
        } else { -168538955 };
        self.wminfo.pnum = self.consoleplayer;
        let lt = self.lvl().leveltime;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer { in_game: self.playeringame[i], skills: p.killcount, sitems: p.itemcount, ssecret: p.secretcount,
                stime: lt, frags: p.frags, score: 0 };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.ui_events.push(UiEvent::StartIntermission);
    }

    /// G_DoWorldDone (01 §6.4).
    pub fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    /// Title loop step (01 §7).
    pub fn do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PST_LIVE;
        self.title.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if self.version == GameVersion::Ultimate && !self.commercial() { 7 } else { 6 };
        self.title.demosequence = (self.title.demosequence + 1) % n;
        let doom2 = self.commercial();
        let page = |g: &mut Game, name: &str, tics: i32, music: Option<&str>| {
            g.title.pagetic = tics; g.title.pagename = name.to_string(); g.gamestate = GameState::DemoScreen;
            if let Some(m) = music { g.sound.change_music(crate::sound::music_number(m), false); }
        };
        match self.title.demosequence {
            0 => if doom2 { page(self, "TITLEPIC", 35 * 11, Some("dm2ttl")) } else { page(self, "TITLEPIC", 170, Some("intro")) },
            1 => self.defer_play_demo("DEMO1"),
            2 => page(self, "CREDIT", 200, None),
            3 => self.defer_play_demo("DEMO2"),
            4 => if doom2 { page(self, "TITLEPIC", 35 * 11, Some("dm2ttl")) }
                 else if self.version == GameVersion::Ultimate { page(self, "CREDIT", 200, None) } else { page(self, "HELP2", 200, None) },
            5 => self.defer_play_demo("DEMO3"),
            _ => self.defer_play_demo("DEMO4"),
        }
    }

    pub fn start_title(&mut self) { self.title.demosequence = -1; self.title.advancedemo = true; }

    /// G_Ticker steps 1-7 for the game side (01 §3.1). The engine runs the UI tickers of step 7 after this
    /// and then increments gametic. `netcmds` are the commands made for this tic.
    pub fn ticker(&mut self, netcmds: &[TicCmd; MAXPLAYERS]) {
        if self.title.advancedemo { self.do_advance_demo(); }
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
                GameAction::Victory => {
                    self.gameaction = GameAction::Nothing;
                    self.gamestate = GameState::Finale;
                    self.viewactive = false;
                    self.ui_events.push(UiEvent::AutomapStop);
                    self.ui_events.push(UiEvent::StartFinale);
                }
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.ui_events.push(UiEvent::Screenshot);
                    self.players[self.consoleplayer].message = Some("screen shot".into());
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
        }
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let keep = (self.players[i].cmd.consistancy, self.players[i].cmd.chatchar);
            self.players[i].cmd = netcmds[i];
            if self.demo.playback {
                if !self.read_demo_ticcmd(i) { return; }
                let c = &mut self.players[i].cmd; let _ = keep; let _ = c;
            }
            if self.demo.recording {
                if !self.write_demo_ticcmd(i) { return; }
            }
            if self.players[i].cmd.forwardmove as i32 > 50 { self.players[i].turbo_mark = true; }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.players[i].turbo_mark {
                let names = ["Green", "Indigo", "Brown", "Red"];
                let cp = self.consoleplayer;
                self.players[cp].message = Some(format!("{}:  is turbo!", names[i]));
                self.players[i].turbo_mark = false;
            }
        }
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => { self.paused = !self.paused; if self.paused { self.sound.pause_music(); } else { self.sound.resume_music(); } }
                    2 => {
                        if self.savedescription.is_empty() { self.savedescription = "NET GAME".into(); }
                        self.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => self.level_ticker(),
            GameState::DemoScreen => {
                // pages count down; recordings are levels
                self.title.pagetic -= 1;
                if self.title.pagetic < 0 { self.title.advancedemo = true; }
            }
            _ => {}
        }
    }

    /// P_Ticker (04 §1.1).
    pub fn level_ticker(&mut self) {
        if self.paused { return; }
        if !self.netgame && self.menuactive && !self.demo.playback && self.players[self.consoleplayer].viewz != 1 { return; }
        for i in 0..MAXPLAYERS { if self.playeringame[i] { self.player_think(i); } }
        let mut i = 0;
        while i < self.lvl().thinkers.len() {
            match self.lvl().thinkers[i] {
                Thinker::Mobj(id) => { if !self.mo(id).removed { self.mobj_thinker(id); } }
                Thinker::Mover(idx) => self.run_mover(idx),
                Thinker::Removed => {}
            }
            i += 1;
        }
        self.update_specials();
        self.respawn_specials();
        self.lvl_mut().leveltime += 1;
    }
}
