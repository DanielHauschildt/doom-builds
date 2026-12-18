//! Game flow: tics, pending changes, new games, levels, exits, recordings, title loop (chapter 01, 12).

use super::fixed::*;
use super::level::*;
use super::mobj::*;
use super::*;

pub const DEMOMARKER: u8 = 0x80;

#[derive(Clone, Debug, Default)]
pub struct LoopState {
    // pending new game
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    // recordings
    pub demoplayback: bool,
    pub demorecording: bool,
    pub netdemo: bool,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub defdemoname: String,
    pub demobuffer: Vec<u8>,
    pub demo_p: usize,
    pub demo_maxsize: usize,
    pub demoname: String,
    pub demo_quit_held: bool,
    pub start_instant: Option<std::time::Instant>,
    pub timedemo_result: Option<String>,
    // title loop
    pub advancedemo: bool,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    // saving and loading
    pub savegameslot: i32,
    pub savedescription: String,
    pub loadname: String,
    pub savedir: String,
    // other
    pub turbodetected: [bool; MAXPLAYERS],
    pub quit: bool,
    pub screenshot_request: bool,
    pub input_reset_request: bool,
    pub sky_chosen_texture: Option<i32>,
    pub level_starts: u64,
    pub trace_path: Option<String>,
}

pub const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];

pub const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180,
    120, 30,
];

const PLAYER_COLORS: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];

impl Game {
    // ---------------- requests ----------------

    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.gl.d_skill = skill;
        self.gl.d_episode = episode;
        self.gl.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    pub fn defered_play_demo(&mut self, name: &str) {
        self.gl.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GameAction::Completed;
    }

    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.gamemode == GameMode::Commercial && self.wad.check_num("map31").is_none());
        self.gameaction = GameAction::Completed;
    }

    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            self.players[self.consoleplayer].didsecret = true;
        }
        if self.gamemode == GameMode::Commercial {
            match self.gamemap {
                15 | 31 => {
                    if self.secretexit {
                        self.f_start_finale();
                    }
                }
                6 | 11 | 20 | 30 => self.f_start_finale(),
                _ => {}
            }
        }
    }

    // ---------------- one tic (chapter 01 §3.1) ----------------

    /// Runs one tic with the local player's command.
    pub fn ticker(&mut self, local: TicCmd) {
        if self.gl.advancedemo {
            self.do_advance_demo();
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Reborn {
                self.do_reborn(i);
            }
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
                    self.gl.screenshot_request = true;
                    let t = self.text("screen shot");
                    let c = self.consoleplayer;
                    self.player_message(c, &t);
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
            if self.gl.quit {
                return;
            }
        }
        // commands
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let mut cmd = if i == self.consoleplayer { local } else { self.players[i].cmd };
            if self.gl.demoplayback {
                if !self.read_demo_ticcmd(&mut cmd) {
                    if self.gl.quit {
                        return;
                    }
                    if i == 0 {
                        // the marker came in place of player 0's command: it acts on the local input
                        self.players[i].cmd = local;
                    }
                    continue;
                }
            }
            if self.gl.demorecording {
                self.write_demo_ticcmd(&mut cmd);
                if self.gl.quit {
                    return;
                }
            }
            self.players[i].cmd = cmd;
            if cmd.forwardmove as i32 > 0x32 {
                self.gl.turbodetected[i] = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) & 3) as usize == i && self.gl.turbodetected[i] {
                let msg = self.text("turbo").replacen("%s", &format!("{}: ", PLAYER_COLORS[i]), 1);
                let c = self.consoleplayer;
                self.player_message(c, &msg);
                self.gl.turbodetected[i] = false;
            }
        }
        // pause and save buttons
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            if b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => {
                        self.paused = !self.paused;
                        let p = self.paused;
                        self.pause_music(p);
                    }
                    2 => {
                        if self.gl.savedescription.is_empty() {
                            self.gl.savedescription = "NET GAME".to_string();
                        }
                        self.gl.savegameslot = ((b & BTS_SAVEMASK) >> BTS_SAVESHIFT) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.tb.last_halted = !self.level_would_run();
                if !self.tb.last_halted {
                    if self.turnbased_begin_tic() {
                        self.p_ticker();
                        self.turnbased_end_tic();
                    }
                }
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.f_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic += 1;
    }

    // ---------------- new games and levels ----------------

    fn do_new_game(&mut self) {
        self.gl.demoplayback = false;
        self.gl.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..MAXPLAYERS {
            self.playeringame[i] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        let (s, e, m) = (self.gl.d_skill, self.gl.d_episode, self.gl.d_map);
        self.init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    /// Chapter 01 §4.1.
    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.pause_music(false);
        }
        if skill > SK_NIGHTMARE {
            skill = SK_NIGHTMARE;
        }
        if self.gameversion >= GameVersion::Ultimate {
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
        if episode > 1 && self.gamemode == GameMode::Shareware {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && self.gamemode != GameMode::Commercial {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == SK_NIGHTMARE || self.respawnparm;
        // fast monsters (§4.4)
        if self.fastparm || (skill == SK_NIGHTMARE && self.gameskill != SK_NIGHTMARE) {
            for i in 477..=489 {
                self.info.states[i].tics >>= 1;
            }
            self.info.mobjinfo[mt::BARON_SHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[mt::CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[mt::IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != SK_NIGHTMARE && self.gameskill == SK_NIGHTMARE {
            for i in 477..=489 {
                self.info.states[i].tics <<= 1;
            }
            self.info.mobjinfo[mt::BARON_SHOT].speed = 15 * FRACUNIT;
            self.info.mobjinfo[mt::CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.info.mobjinfo[mt::IMP_SHOT].speed = 10 * FRACUNIT;
        }
        for i in 0..MAXPLAYERS {
            self.players[i].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.gl.demoplayback = false;
        self.automap_close_request = true;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        self.choose_sky();
        self.do_load_level();
    }

    fn choose_sky(&mut self) {
        let name = if self.gamemode == GameMode::Commercial {
            if self.gamemap < 12 {
                "SKY1"
            } else if self.gamemap < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match self.gameepisode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.skytexture = self.tex.texture_num(&super::wad::name8(name));
    }

    pub fn map_name(&self) -> String {
        if self.gamemode == GameMode::Commercial {
            format!("MAP{:02}", self.gamemap)
        } else {
            format!("E{}M{}", self.gameepisode, self.gamemap)
        }
    }

    /// Chapter 01 §4.2.
    pub fn do_load_level(&mut self) {
        self.wipe_request = true;
        if (self.gameversion == GameVersion::Final2 || self.gameversion == GameVersion::Chex) && self.gamemode == GameMode::Commercial {
            self.choose_sky();
        }
        self.gamestate = GameState::Level;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; MAXPLAYERS];
        }
        self.setup_level();
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.gl.input_reset_request = true;
        self.paused = false;
        self.gl.turbodetected = [false; MAXPLAYERS];
        self.gl.level_starts += 1;
        self.turnbased_level_start();
    }

    /// Chapter 03 §3.
    pub fn setup_level(&mut self) {
        self.totalkills = 0;
        self.totalitems = 0;
        self.totalsecret = 0;
        self.wminfo.maxfrags = 0;
        self.wminfo.partime = 180;
        for i in 0..MAXPLAYERS {
            self.players[i].killcount = 0;
            self.players[i].secretcount = 0;
            self.players[i].itemcount = 0;
        }
        let c = self.consoleplayer;
        self.players[c].viewz = 1;
        self.stop_all_sounds();
        self.start_level_music();
        // everything of the previous level is gone
        self.mobjs.clear();
        self.free_mobjs.clear();
        self.thinkers.clear();
        self.movers.clear();
        self.free_movers.clear();
        for i in 0..MAXPLAYERS {
            self.players[i].mo = None;
            self.players[i].attacker = None;
        }
        let name = self.map_name();
        let lump = match self.wad.check_num(&name) {
            Some(l) => l,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        };
        self.levellump = lump;
        self.leveltime = 0;
        self.level = Level::load(&self.wad, lump, &self.tex);
        self.bodyqueslot = 0;
        self.bodyque = [None; BODYQUESIZE];
        self.deathmatchstarts.clear();
        self.braintargets.clear();
        self.braintargeton = 0;
        let things = self.level.things.clone();
        for mt in things {
            if self.gamemode != GameMode::Commercial && matches!(mt.type_, 64..=69 | 71 | 84 | 88 | 89) {
                break;
            }
            self.spawn_map_thing(mt);
        }
        if self.deathmatch != 0 {
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    self.players[i].mo = None;
                    self.deathmatch_spawn_player(i, true);
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].mo.is_none() {
                fatal(&format!("P_SetupLevel: missing player {} start", i + 1));
            }
        }
        self.iquehead = 0;
        self.iquetail = 0;
        self.spawn_specials();
    }

    /// Starting values (chapter 04 §7.4).
    pub fn player_reborn(&mut self, p: usize) {
        let old = &self.players[p];
        let frags = old.frags;
        let (k, it, s) = (old.killcount, old.itemcount, old.secretcount);
        let mut n = Player::default();
        n.frags = frags;
        n.killcount = k;
        n.itemcount = it;
        n.secretcount = s;
        n.usedown = true;
        n.attackdown = true;
        n.playerstate = PlayerState::Live;
        n.health = self.info.initial_health;
        n.readyweapon = WP_PISTOL;
        n.pendingweapon = WP_PISTOL;
        n.weaponowned[WP_FIST as usize] = true;
        n.weaponowned[WP_PISTOL as usize] = true;
        n.ammo[AM_CLIP] = self.info.initial_bullets;
        n.maxammo = [200, 50, 300, 50];
        self.players[p] = n;
    }

    /// Testing a start (chapter 04 §7.2, §7.3).
    fn check_spot(&mut self, p: usize, mthing: MapThing, loading: bool) -> bool {
        let x = (mthing.x as i32) << FRACBITS;
        let y = (mthing.y as i32) << FRACBITS;
        if loading || self.players[p].mo.is_none() {
            for i in 0..p {
                if !self.playeringame[i] {
                    continue;
                }
                if let Some(m) = self.players[i].mo {
                    if self.mobjs[m].x == x && self.mobjs[m].y == y {
                        return false;
                    }
                }
            }
            return true;
        }
        let body = self.players[p].mo.unwrap();
        if !self.check_position(body, x, y) {
            return false;
        }
        if self.bodyqueslot >= BODYQUESIZE {
            if let Some(old) = self.bodyque[self.bodyqueslot % BODYQUESIZE] {
                self.remove_mobj(old);
            }
        }
        self.bodyque[self.bodyqueslot % BODYQUESIZE] = Some(body);
        self.bodyqueslot += 1;
        let ss = self.point_in_subsector(x, y);
        let fz = self.level.sectors[self.level.subsectors[ss].sector].floorheight;
        const SHIFTS: [(i32, i32); 8] = [
            (1310700, 500),
            (926460, 927160),
            (-500, 1310700),
            (-927160, 926460),
            (500, 876761216),
            (1311720, -1309700),
            (500, 500),
            (927160, 1311720),
        ];
        let dir = ((mthing.angle as i32) / 45).rem_euclid(8) as usize;
        let (dx, dy) = SHIFTS[dir];
        let mo = self.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fz, mt::TELEPORT_FOG);
        if self.players[self.consoleplayer].viewz != 1 {
            self.start_sound(SoundOrigin::Mobj(mo), sfx::TELEPT);
        }
        true
    }

    fn deathmatch_spawn_player(&mut self, p: usize, loading: bool) {
        let selections = self.deathmatchstarts.len();
        if selections < 4 {
            fatal(&format!("Only {} deathmatch spots, 4 required", selections));
        }
        for _ in 0..20 {
            let i = self.rng.p_random() as usize % selections;
            let spot = self.deathmatchstarts[i];
            if self.check_spot(p, spot, loading) {
                self.deathmatchstarts[i].type_ = p as i16 + 1;
                let s = self.deathmatchstarts[i];
                self.spawn_player(s);
                return;
            }
        }
        let s = self.playerstarts[p];
        self.spawn_player(s);
    }

    fn do_reborn(&mut self, p: usize) {
        if !self.netgame {
            self.gameaction = GameAction::LoadLevel;
            return;
        }
        if let Some(m) = self.players[p].mo {
            self.mobjs[m].player = None;
        }
        if self.deathmatch != 0 {
            self.deathmatch_spawn_player(p, false);
            return;
        }
        let own = self.playerstarts[p];
        if self.check_spot(p, own, false) {
            self.spawn_player(own);
            return;
        }
        for i in 0..MAXPLAYERS {
            let mut s = self.playerstarts[i];
            if self.check_spot(p, s, false) {
                s.type_ = p as i16 + 1;
                self.spawn_player(s);
                return;
            }
        }
        self.spawn_player(own);
    }

    // ---------------- finishing a level (§6) ----------------

    fn player_finish_level(&mut self, p: usize) {
        let pl = &mut self.players[p];
        pl.powers = [0; NUMPOWERS];
        pl.cards = [false; NUMCARDS];
        pl.extralight = 0;
        pl.fixedcolormap = 0;
        pl.damagecount = 0;
        pl.bonuscount = 0;
        if let Some(m) = pl.mo {
            self.mobjs[m].flags &= !MF_SHADOW;
        }
    }

    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                self.player_finish_level(i);
            }
        }
        self.automap_close_request = true;
        if self.gamemode != GameMode::Commercial {
            let last = if self.gamemission == GameMission::Chex { 5 } else { 8 };
            if self.gamemap == last {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for i in 0..MAXPLAYERS {
                    self.players[i].didsecret = true;
                }
            }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if self.gamemode == GameMode::Commercial {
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
        self.wminfo.partime = if self.gamemode == GameMode::Commercial {
            if self.gamemap >= 1 && self.gamemap <= 32 {
                35 * CPARS[(self.gamemap - 1) as usize]
            } else if self.gamemap == 33 {
                -168538955
            } else {
                0
            }
        } else if self.gameepisode >= 1 && self.gameepisode <= 3 && self.gamemap >= 1 && self.gamemap <= 9 {
            35 * PARS[self.gameepisode as usize][self.gamemap as usize]
        } else if self.gameepisode == 4 && self.gamemap >= 1 && self.gamemap <= 9 {
            35 * CPARS[self.gamemap as usize]
        } else {
            0
        };
        if self.gamemission == GameMission::Chex && self.gameepisode == 1 && (1..=5).contains(&self.gamemap) {
            self.wminfo.partime = 35 * [120, 360, 480, 200, 360][(self.gamemap - 1) as usize];
        }
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i].in_game = self.playeringame[i];
            self.wminfo.plyr[i].skills = p.killcount;
            self.wminfo.plyr[i].sitems = p.itemcount;
            self.wminfo.plyr[i].ssecret = p.secretcount;
            self.wminfo.plyr[i].stime = self.leveltime;
            self.wminfo.plyr[i].frags = p.frags;
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automap_close_request = true;
        self.wi_start();
    }

    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
        self.viewactive = true;
    }

    // ---------------- title loop (§7) ----------------

    pub fn start_title(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gl.demosequence = -1;
        self.gl.advancedemo = true;
    }

    fn page_ticker(&mut self) {
        self.gl.pagetic -= 1;
        if self.gl.pagetic < 0 {
            self.gl.advancedemo = true;
        }
    }

    fn do_advance_demo(&mut self) {
        let c = self.consoleplayer;
        self.players[c].playerstate = PlayerState::Live;
        self.gl.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let steps = if self.gameversion == GameVersion::Ultimate || self.gameversion == GameVersion::Final { 7 } else { 6 };
        self.gl.demosequence = (self.gl.demosequence + 1) % steps;
        let commercial = self.gamemode == GameMode::Commercial;
        match self.gl.demosequence {
            0 => {
                self.gl.pagetic = if commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.gl.pagename = "TITLEPIC".into();
                if commercial {
                    self.music_by_name("dm2ttl", false);
                } else {
                    self.music_by_name("intro", false);
                }
            }
            1 => self.defered_play_demo("demo1"),
            2 => {
                self.gl.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.gl.pagename = "CREDIT".into();
            }
            3 => self.defered_play_demo("demo2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if commercial {
                    self.gl.pagetic = 35 * 11;
                    self.gl.pagename = "TITLEPIC".into();
                    self.music_by_name("dm2ttl", false);
                } else {
                    self.gl.pagetic = 200;
                    self.gl.pagename = if self.gameversion >= GameVersion::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defered_play_demo("demo3"),
            _ => self.defered_play_demo("demo4"),
        }
    }

    // ---------------- recordings (chapter 12) ----------------

    pub fn demo_version_byte(&self) -> u8 {
        match self.gameversion {
            GameVersion::V1_666 => 106,
            GameVersion::V1_7 => 107,
            GameVersion::V1_8 => 108,
            _ => 109,
        }
    }

    fn do_play_demo(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.gl.defdemoname.clone();
        let buf = match self.wad.check_num(&name) {
            Some(l) => self.wad.lump(l).to_vec(),
            None => fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())),
        };
        if buf.is_empty() {
            fatal("Demo is empty");
        }
        let mut p = 0usize;
        let b = |p: usize| -> u8 { *buf.get(p).unwrap_or(&0) };
        let first = b(0);
        let (skill, episode, map);
        if first <= 4 {
            if self.gameversion != GameVersion::V1_2 {
                fatal(&format!(
                    "Demo is from a different game version!\n(read short header, expected {})",
                    self.demo_version_byte()
                ));
            }
            skill = b(0) as i32;
            episode = b(1) as i32;
            map = b(2) as i32;
            self.deathmatch = 0;
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            p = 3;
        } else {
            let expected = self.demo_version_byte();
            if first != expected && !(self.gameversion == GameVersion::V1_2 && first == 109) {
                fatal(&format!("Demo is from a different game version!\n(read {}, expected {})", first, expected));
            }
            skill = b(1) as i32;
            episode = b(2) as i32;
            map = b(3) as i32;
            self.deathmatch = b(4) as i32;
            self.respawnparm = b(5) != 0;
            self.fastparm = b(6) != 0;
            self.nomonsters = b(7) != 0;
            self.consoleplayer = (b(8) & 3) as usize;
            p = 9;
        }
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = b(p + i) != 0;
        }
        p += 4;
        if self.gameversion == GameVersion::V1_2 && self.deathmatch == 2 {
            self.deathmatch = 1;
        }
        if self.playeringame[1] || self.solo_net {
            self.netgame = true;
            self.gl.netdemo = true;
        }
        self.gl.demobuffer = buf;
        self.gl.demo_p = p;
        self.init_new(skill, episode, map);
        self.gl.start_instant = Some(std::time::Instant::now());
        self.usergame = false;
        self.gl.demoplayback = true;
    }

    /// Returns false if the recording ended here.
    fn read_demo_ticcmd(&mut self, cmd: &mut TicCmd) -> bool {
        let p = self.gl.demo_p;
        let buf = &self.gl.demobuffer;
        if p >= buf.len() || buf[p] == DEMOMARKER {
            self.check_demo_status();
            return false;
        }
        let get = |i: usize| -> u8 { *buf.get(i).unwrap_or(&0) };
        cmd.forwardmove = get(p) as i8;
        cmd.sidemove = get(p + 1) as i8;
        cmd.angleturn = ((get(p + 2) as u16) << 8) as i16;
        cmd.buttons = get(p + 3);
        self.gl.demo_p = p + 4;
        true
    }

    pub fn record_demo(&mut self, name: &str, maxdemo_kb: Option<usize>) {
        self.usergame = false;
        let mut n = name.to_string();
        if !n.to_lowercase().ends_with(".lmp") {
            n.push_str(".lmp");
        }
        self.gl.demoname = n;
        self.gl.demo_maxsize = maxdemo_kb.map(|k| k * 1024).unwrap_or(0x20000);
        self.gl.demorecording = true;
    }

    pub fn begin_recording(&mut self) {
        let mut h = Vec::new();
        if self.gameversion == GameVersion::V1_2 {
            h.push(self.gameskill as u8);
            h.push(self.gameepisode as u8);
            h.push(self.gamemap as u8);
        } else {
            h.push(self.demo_version_byte());
            h.push(self.gameskill as u8);
            h.push(self.gameepisode as u8);
            h.push(self.gamemap as u8);
            h.push(self.deathmatch as u8);
            h.push(self.respawnparm as u8);
            h.push(self.fastparm as u8);
            h.push(self.nomonsters as u8);
            h.push(self.consoleplayer as u8);
        }
        for i in 0..MAXPLAYERS {
            h.push(self.playeringame[i] as u8);
        }
        *DEMO_RECORDING.lock().unwrap() = Some((self.gl.demoname.clone(), h));
    }

    fn write_demo_ticcmd(&mut self, cmd: &mut TicCmd) {
        if self.gl.demo_quit_held || cmd.forwardmove == -128 {
            self.check_demo_status();
            return;
        }
        let mut g = DEMO_RECORDING.lock().unwrap();
        if let Some((_, buf)) = g.as_mut() {
            if buf.len() + 16 > self.gl.demo_maxsize {
                drop(g);
                self.check_demo_status();
                return;
            }
            let turn = ((cmd.angleturn as i32 + 128) >> 8) as u8;
            buf.push(cmd.forwardmove as u8);
            buf.push(cmd.sidemove as u8);
            buf.push(turn);
            buf.push(cmd.buttons);
            cmd.angleturn = ((turn as u16) << 8) as i16;
        }
    }

    /// End of a recording (chapter 12 §3.3) or of recording.
    pub fn check_demo_status(&mut self) {
        if self.gl.timingdemo {
            let real = self.gl.start_instant.map(|s| (s.elapsed().as_secs_f64() * 35.0) as i64).unwrap_or(0);
            let msg = format!("timed {} gametics in {} realtics", self.gametic, real);
            println!("{}", msg);
            self.gl.timedemo_result = Some(msg);
            self.gl.quit = true;
            return;
        }
        if self.gl.demoplayback {
            if self.gl.singledemo {
                self.gl.quit = true;
                return;
            }
            self.gl.demoplayback = false;
            self.gl.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            for i in 1..MAXPLAYERS {
                self.playeringame[i] = false;
            }
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.gl.advancedemo = true;
            return;
        }
        if self.gl.demorecording {
            finish_demo_recording();
            self.gl.demorecording = false;
            self.gl.quit = true;
        }
    }
}
