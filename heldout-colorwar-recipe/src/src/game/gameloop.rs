//! The game loop (chapter 01 §3-§7) and level start (chapter 03 §3).
use super::fixed::*;
use super::info::*;
use super::level::*;
use super::mobj::*;
use super::*;

pub const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
pub const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30,
];

/// Fog shifts of chapter 04 §7.2 (raw) for directions 0°, 45°, ... 315°.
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

impl Game {
    /// Creates the game for a set of game files (after DEHACKED).
    pub fn new(wad: wad::Wad, file_added: bool) -> Game {
        let assets = Assets::load(&wad, file_added);
        let mut g = Game::default();
        g.wad = Arc::new(wad);
        g.assets = Arc::new(assets);
        g.states = STATES.to_vec();
        g.mobjinfo = MOBJINFO.to_vec();
        g.weaponinfo = WEAPONINFO.to_vec();
        for (k, t, _) in TEXTS.iter() {
            g.texts.insert(*k, t.to_string());
        }
        g.init_cheat_codes();
        g.identify();
        g.variant_on = true;
        g.viewactive = true;
        g.demo.record_max = 0x20000;
        g.playeringame[0] = true;
        g.wi_demosequence = -1;
        g
    }

    pub fn identify(&mut self) {
        let w = &self.wad;
        let has = |n: &str| w.check_num(n).is_some();
        if has("MAP01") {
            self.gamemode = GameMode::Commercial;
        } else if has("E4M1") {
            self.gamemode = GameMode::Retail;
        } else if has("E3M1") {
            self.gamemode = GameMode::Registered;
        } else {
            self.gamemode = GameMode::Shareware;
        }
        self.commercial = self.gamemode == GameMode::Commercial;
        self.ultimate = self.gamemode == GameMode::Retail;
        self.has_map31 = has("MAP31");
    }

    // ------------------------------------------------------------------ §4

    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.sound.music_paused = false;
        }
        if skill > 4 {
            skill = 4;
        }
        if self.ultimate {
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
        if self.gamemode == GameMode::Shareware && episode > 1 {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && !self.commercial {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in 477..=489 {
                self.states[i].tics >>= 1;
            }
            self.mobjinfo[mt::BARON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.mobjinfo[mt::IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in 477..=489 {
                self.states[i].tics <<= 1;
            }
            self.mobjinfo[mt::BARON_SHOT].speed = 15 * FRACUNIT;
            self.mobjinfo[mt::CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.mobjinfo[mt::IMP_SHOT].speed = 10 * FRACUNIT;
        }
        for p in self.players.iter_mut() {
            p.playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demo.playback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        let sky = if self.commercial {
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
        self.skytexture = self.assets.texture_num_str(sky).unwrap_or(0);
        self.do_load_level();
    }

    pub fn do_load_level(&mut self) {
        self.gamestate = GameState::Level;
        self.wipe_pending = true;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
        self.events.push(GameEvent::LevelLoaded);
    }

    /// Chapter 03 §3.
    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for p in self.players.iter_mut() {
            p.killcount = 0;
            p.secretcount = 0;
            p.itemcount = 0;
        }
        self.players[self.consoleplayer].viewz = 1;
        self.stop_all_sounds();
        let m = self.level_music();
        self.change_music(m, true);
        self.mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        self.braintargets.clear();
        self.braintargeton = 0;
        self.turbo_marks = [false; 4];
        let name = if self.commercial { format!("MAP{:02}", self.gamemap) } else { format!("E{}M{}", self.gameepisode, self.gamemap) };
        let Some(lump) = self.wad.check_num(&name) else { fatal(&format!("W_GetNumForName: {} not found!", name)) };
        self.leveltime = 0;
        self.level = Level::load(&self.wad, &self.assets, lump);
        self.g = MapGlobals::default();
        self.bodyque.clear();
        self.bodyqueslot = 0;
        self.deathmatchstarts.clear();
        for i in 0..MAXPLAYERS {
            self.players[i].mo = None;
        }
        let things = self.level.things.clone();
        for t in things {
            if !self.commercial && matches!(t.ty, 64 | 65 | 66 | 67 | 68 | 69 | 71 | 84 | 88 | 89) {
                break;
            }
            self.spawn_map_thing(t);
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i);
                }
            }
        } else {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] && self.players[i].mo.is_none() {
                    fatal(&format!("P_SpawnMapThing: missing start for player {}", i + 1));
                }
            }
        }
        self.itemrespawnque.clear();
        self.spawn_specials();
        if self.variant_on {
            self.paint_level_start();
        }
    }

    // ------------------------------------------------------------------ §3

    /// One tic (§3.1 steps 2-8). `cmds` are the commands made for this tic.
    pub fn ticker(&mut self, cmds: &[TicCmd; 4]) {
        // 2. title loop
        if self.advancedemo {
            self.do_advance_demo();
        }
        // 3. rebirth
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
        }
        // 4. pending changes
        self.do_pending();
        if self.game_exit_requested {
            return;
        }
        // 5. commands
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            self.players[i].cmd = cmds[i];
            if self.demo.playback {
                if !self.read_demo_cmd(i) {
                    if self.game_exit_requested {
                        return;
                    }
                    // the marker: the rest of this tic runs with the local command
                    if !self.playeringame[i] {
                        continue;
                    }
                }
            }
            if self.demo.recording {
                self.write_demo_cmd(i);
                if self.game_exit_requested {
                    return;
                }
            }
            let cmd = self.players[i].cmd;
            if cmd.forwardmove as i32 > 50 {
                self.turbo_marks[i] = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.turbo_marks[i] {
                self.turbo_marks[i] = false;
                const NAMES: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let cp = self.consoleplayer;
                self.players[cp].message = Some(format!("{}:  is turbo!", NAMES[i]));
            }
        }
        // 6. pause and save
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    BTS_PAUSE => {
                        self.paused = !self.paused;
                        self.sound.music_paused = self.paused;
                    }
                    BTS_SAVEGAME => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".to_string();
                        }
                        self.savegame_slot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        // 7. the phase
        match self.gamestate {
            GameState::Level => {
                self.level_ticker();
                self.level_ui_tick = true;
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.finale_ticker(),
            GameState::DemoScreen => {
                self.pagetic -= 1;
                if self.pagetic < 0 {
                    self.advancedemo = true;
                }
            }
        }
        // 8.
        self.gametic += 1;
    }

    pub fn level_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menu_active && !self.demo.playback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_think(i);
            }
        }
        self.run_thinkers();
        self.update_specials();
        self.respawn_specials();
        self.leveltime += 1;
        if self.variant_on {
            self.paint_win_check();
        }
    }

    pub fn run_thinkers(&mut self) {
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(id) => {
                    if !self.mobjs[id as usize].removed {
                        self.mobj_thinker(id);
                    }
                }
                Thinker::Mover(m) => {
                    self.run_mover(m);
                }
            }
            i += 1;
        }
        // compact
        let mobjs = &self.mobjs;
        let movers = &self.movers;
        self.thinkers.retain(|t| match *t {
            Thinker::Mobj(id) => !mobjs[id as usize].removed,
            Thinker::Mover(m) => !matches!(movers[m], spec::Mover::Removed),
        });
    }

    fn do_pending(&mut self) {
        loop {
            match self.gameaction {
                GameAction::Nothing => break,
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => self.do_new_game(),
                GameAction::LoadGame => self.do_load_game(),
                GameAction::SaveGame => self.do_save_game(),
                GameAction::PlayDemo => self.do_play_demo(),
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => self.start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.events.push(GameEvent::Screenshot);
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some("screen shot".to_string());
                    self.gameaction = GameAction::Nothing;
                }
            }
            if self.game_exit_requested {
                break;
            }
        }
    }

    pub fn defer_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    fn do_new_game(&mut self) {
        self.demo.playback = false;
        self.demo.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..4 {
            self.playeringame[i] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GameAction::Nothing;
    }

    // ------------------------------------------------------------------ rebirth

    fn do_reborn(&mut self, pn: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(mo) = self.players[pn].mo {
            self.mobjs[mo as usize].player = None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(pn);
            return;
        }
        let own = self.playerstarts[pn];
        if self.check_spot(pn, &own) {
            self.spawn_player(&own);
            return;
        }
        for i in 0..MAXPLAYERS {
            let mut s = self.playerstarts[i];
            if self.check_spot(pn, &s) {
                s.ty = pn as i16 + 1;
                self.spawn_player(&s);
                return;
            }
        }
        self.spawn_player(&own);
    }

    fn check_spot(&mut self, pn: usize, mthing: &MapThing) -> bool {
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        let Some(mo) = self.players[pn].mo else {
            for i in 0..pn {
                if !self.playeringame[i] {
                    continue;
                }
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m as usize].x == x && self.mobjs[m as usize].y == y {
                        return false;
                    }
                }
            }
            return true;
        };
        if !self.check_position(mo, x, y) {
            return false;
        }
        if self.bodyqueslot >= 32 {
            let old = self.bodyque[self.bodyqueslot % 32];
            self.remove_mobj(old);
        }
        if self.bodyque.len() < 32 {
            self.bodyque.push(mo);
        } else {
            self.bodyque[self.bodyqueslot % 32] = mo;
        }
        self.bodyqueslot += 1;
        let ss = self.level.point_in_subsector(x, y);
        let sec = self.level.subsectors[ss].sector;
        let fz = self.level.sectors[sec].floorheight;
        let dir = ((mthing.angle as i32 / 45).rem_euclid(8)) as usize;
        let (sx, sy) = FOG_SHIFT[dir];
        let fog = self.spawn_mobj(x.wrapping_add(sx), y.wrapping_add(sy), fz, mt::TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound(sound::Origin::Mobj(fog), sfx::TELEPT);
        }
        true
    }

    fn deathmatch_spawn_player(&mut self, pn: usize) {
        let n = self.deathmatchstarts.len();
        if n < 4 {
            fatal(&format!("Only {} deathmatch spots, 4 required", n));
        }
        for _ in 0..20 {
            let i = (self.p_random() % n as i32) as usize;
            let mut s = self.deathmatchstarts[i];
            if self.check_spot(pn, &s) {
                s.ty = pn as i16 + 1;
                self.deathmatchstarts[i].ty = pn as i16 + 1;
                self.spawn_player(&s);
                return;
            }
        }
        if self.playerstart_known[pn] {
            let s = self.playerstarts[pn];
            self.spawn_player(&s);
        } else if self.players[pn].mo.is_none() {
            fatal("no start for player");
        }
    }

    // ------------------------------------------------------------------ §6

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.commercial && !self.has_map31);
        self.gameaction = GameAction::Completed;
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let p = &mut self.players[i];
                p.powers = [0; 6];
                p.cards = [false; 6];
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
                if let Some(mo) = p.mo {
                    self.mobjs[mo as usize].flags &= !mf::SHADOWED;
                }
            }
        }
        if self.automapactive {
            self.automapactive = false;
            self.events.push(GameEvent::AutomapClose);
        }
        if !self.commercial {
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
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.commercial {
            if self.secretexit {
                match self.gamemap {
                    15 => self.wminfo.next = 30,
                    31 => self.wminfo.next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => self.wminfo.next = 15,
                    m => self.wminfo.next = m,
                }
            }
        } else if self.secretexit {
            self.wminfo.next = 8;
        } else if self.gamemap == 9 {
            match self.gameepisode {
                1 => self.wminfo.next = 3,
                2 => self.wminfo.next = 5,
                3 => self.wminfo.next = 6,
                4 => self.wminfo.next = 2,
                _ => {}
            }
        } else {
            self.wminfo.next = self.gamemap;
        }
        self.wminfo.maxkills = self.totalkills;
        self.wminfo.maxitems = self.totalitems;
        self.wminfo.maxsecret = self.totalsecret;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = if self.commercial {
            if self.gamemap == 33 {
                -168538955
            } else {
                35 * CPARS.get(self.gamemap as usize - 1).copied().unwrap_or(0)
            }
        } else if self.gameepisode == 4 {
            35 * CPARS.get(self.gamemap as usize).copied().unwrap_or(0)
        } else {
            35 * PARS[self.gameepisode.clamp(0, 3) as usize][self.gamemap.clamp(0, 9) as usize]
        };
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer { in_game: self.playeringame[i], skills: p.killcount, sitems: p.itemcount, ssecret: p.secretcount, stime: self.leveltime, frags: p.frags, score: 0 };
        }
        self.wminfo.painted = self.paint.share();
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
        self.events.push(GameEvent::IntermissionStart);
    }

    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            let cp = self.consoleplayer;
            self.players[cp].didsecret = true;
        }
        if self.commercial {
            let m = self.gamemap;
            let text = matches!(m, 6 | 11 | 20 | 30) || (self.secretexit && matches!(m, 15 | 31));
            if text {
                self.start_finale();
            }
        }
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ------------------------------------------------------------------ §7

    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.wi_demosequence = -1;
        self.advance_demo();
    }

    pub fn advance_demo(&mut self) {
        self.advancedemo = true;
    }

    fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let n = if self.ultimate { 7 } else { 6 };
        self.wi_demosequence = (self.wi_demosequence + 1) % n;
        let title_music = |g: &mut Game| {
            let m = if g.commercial { "dm2ttl" } else { "intro" };
            let i = MUSIC.iter().position(|x| *x == m).unwrap();
            g.change_music(i, false);
        };
        match self.wi_demosequence {
            0 => {
                self.pagetic = if self.commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                title_music(self);
            }
            1 => self.defer_play_demo("DEMO1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.defer_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if self.commercial {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    title_music(self);
                } else {
                    self.pagetic = 200;
                    self.pagename = if self.ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defer_play_demo("DEMO3"),
            _ => self.defer_play_demo("DEMO4"),
        }
    }
}
