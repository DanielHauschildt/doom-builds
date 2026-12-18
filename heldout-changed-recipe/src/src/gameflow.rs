// Game flow (chapter 01): tics, pending changes, new games, levels, intermission, title loop.
use crate::fixed::*;
use crate::game::*;
use crate::info::Info;
use crate::tables::{mt, mus};
use crate::wad::{name8, Wad};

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
    pub fn new(wad: Wad, info: Info, gamemode: GameMode, mission: Mission, version: Version, iwad_file: String) -> Game {
        let mut g = Game {
            wad,
            info,
            rng: Rng::new(),
            gamemode,
            mission,
            version,
            iwad_file,
            modifiedgame: false,
            gameskill: 0,
            gameepisode: 1,
            gamemap: 1,
            respawnmonsters: false,
            respawnparm: false,
            fastparm: false,
            nomonsters: false,
            deathmatch: 0,
            netgame: false,
            solonet: false,
            playeringame: [true, false, false, false],
            consoleplayer: 0,
            displayplayer: 0,
            players: [Player::new(), Player::new(), Player::new(), Player::new()],
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            paused: false,
            usergame: false,
            viewactive: true,
            menuactive: false,
            automapactive: false,
            demoplayback: false,
            demorecording: false,
            netdemo: false,
            singledemo: false,
            timingdemo: false,
            nodraw: false,
            leveltime: 0,
            gametic: 0,
            levelstarttic: 0,
            totalkills: 0,
            totalitems: 0,
            totalsecret: 0,
            wminfo: WbStart::default(),
            secretexit: false,
            wipegamestate: Some(GameState::DemoScreen),
            skytexture: 0,
            skyflatnum: 0,
            prev_skill: 0,
            levelTimer: false,
            levelTimeCount: 0,
            timelimit: 0,
            turbodetected: [false; 4],
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            savegameslot: 0,
            savedescription: String::new(),
            loadgame_slot: -1,
            savedir: String::new(),
            lvl: Level::empty(),
            mobjs: Vec::new(),
            thinkers: Vec::new(),
            movers: Vec::new(),
            removed_thinkers: 0,
            tmthing: None,
            tmflags: 0,
            tmx: 0,
            tmy: 0,
            tmbbox: [0; 4],
            tmfloorz: 0,
            tmceilingz: 0,
            tmdropoffz: 0,
            ceilingline: None,
            spechit: Vec::new(),
            numspechit: 0,
            floatok: false,
            opentop: 0,
            openbottom: 0,
            openrange: 0,
            lowfloor: 0,
            validcount: 1,
            attackrange: 0,
            linetarget: None,
            shootthing: None,
            shootz: 0,
            aimslope: 0,
            topslope: 0,
            bottomslope: 0,
            la_damage: 0,
            bulletslope: 0,
            onground: false,
            crushchange: false,
            nofit: false,
            intercepts: Vec::new(),
            trace: (0, 0, 0, 0),
            earlyout: false,
            usething: None,
            bombsource: None,
            bombspot: 0,
            bombdamage: 0,
            sightzstart: 0,
            st_topslope: 0,
            st_bottomslope: 0,
            strace: (0, 0, 0, 0),
            t2x: 0,
            t2y: 0,
            soundtarget: None,
            corpsehit: None,
            vileobj: None,
            viletryx: 0,
            viletryy: 0,
            bestslidefrac: 0,
            secondslidefrac: 0,
            bestslideline: None,
            secondslideline: None,
            slidemo: None,
            tmxmove: 0,
            tmymove: 0,
            dmatch_starts: Vec::new(),
            playerstarts: [MapThing::default(); 4],
            playerstart_set: [false; 4],
            bodyque: Vec::new(),
            bodyqueslot: 0,
            itemrespawnque: Vec::new(),
            activeceilings: [None; MAXCEILINGS],
            activeplats: [None; MAXPLATS],
            buttonlist: [Button::default(); MAXBUTTONS],
            linespeciallist: Vec::new(),
            anims: Vec::new(),
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
            switchlist: Vec::new(),
            numswitches: 0,
            braintargets: Vec::new(),
            braintargeton: 0,
            brain_easy: false,
            nextmap_unchanged: 0,
            texture_names: Vec::new(),
            texture_heights: Vec::new(),
            firstflat: 0,
            numflats: 0,
            snd: crate::sound::SoundState::new(),
            demo: crate::demo::DemoState::new(),
            messages_for_console: Vec::new(),
            level_exit_requested: false,
            statusbar_reset: false,
            st: crate::hud::StState::new(),
            consoleplayer_at_start: 0,
            hu: crate::hud::HuState::new(),
            am: crate::automap::AmState::new(),
            am_request_st_refresh: false,
            am_closed_by_key: false,
            wi: crate::wi::WiState::new(),
            fin: crate::finale::FinState::new(),
            force_wipe: false,
            title: TitleState::default(),
            local_cmd: TicCmd::default(),
            quit: None,
            textures: Vec::new(),
            pending_load_slot: -1,
            pending_save_slot: -1,
            nodrawmode: false,
            ultimate_title: false,
            sky_texture_name: String::new(),
            sendpause: false,
            sendsave: false,
            dmatch_fallback_fail: false,
            input_reset: false,
            netdemo_option: false,
            debug_tics: false,
            debug_every: 500,
            screenshot_requested: false,
        };
        g.init_data();
        g
    }

    /// Textures, flats, animations, switches (chapter 03, 08 §10, §11).
    fn init_data(&mut self) {
        self.textures = crate::textures::load_texture_defs(&self.wad);
        self.texture_names = self.textures.iter().map(|t| t.name).collect();
        self.texture_heights = self.textures.iter().map(|t| (t.height as i32) << FRACBITS).collect();
        self.texturetranslation = (0..self.textures.len() as i32 + 1).collect();
        let fs = self.wad.get_num("F_START");
        let fe = self.wad.get_num("F_END");
        self.firstflat = fs + 1;
        self.numflats = fe.saturating_sub(fs + 1);
        self.flattranslation = (0..self.numflats as i32 + 1).collect();
        // animations
        for &(istex, last, first, speed) in crate::tables::ANIMDEFS.iter().map(|(a, b, c, d)| (a, c, b, d)).collect::<Vec<_>>().iter() {
            let (basepic, picnum);
            if *istex {
                let Some(f) = self.check_texture_num_for_name(first) else { continue };
                if first.starts_with('-') {
                    continue;
                }
                let Some(l) = self.check_texture_num_for_name(last) else {
                    crate::fatal(&format!("R_TextureNumForName: {} not found", last));
                };
                basepic = f;
                picnum = l;
            } else {
                if self.wad.check_num(first).is_none() {
                    continue;
                }
                basepic = self.flat_num_for_name(&name8(first));
                picnum = self.flat_num_for_name(&name8(last));
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(AnimDef { istexture: *istex, picnum, basepic, numpics, speed: *speed });
        }
        // switches
        let episode = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
        };
        for &(off, on, ep) in crate::tables::SWITCHES.iter() {
            if ep <= episode {
                let a = self.texture_num_for_name(off.as_bytes());
                let b = self.texture_num_for_name(on.as_bytes());
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        self.numswitches = self.switchlist.len() / 2;
    }

    pub fn map_present(&self, episode: i32, map: i32) -> bool { self.wad.check_num(&self.map_lump_name(episode, map)).is_some() }

    // ---------- §4.1 ----------
    pub fn init_new(&mut self, mut skill: i32, mut episode: i32, mut map: i32) {
        if self.paused {
            self.paused = false;
            self.pause_music(false);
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
        if episode > 1 && self.gamemode == GameMode::Shareware {
            episode = 1;
        }
        if map < 1 {
            map = 1;
        }
        if map > 9 && !self.is_commercial() {
            map = 9;
        }
        self.rng.clear();
        self.respawnmonsters = skill == 4 || self.respawnparm;
        // fast monsters (§4.4), compared with the skill of the game before
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for i in 477..=489 {
                self.info.states[i].tics >>= 1;
            }
            self.info.mobjinfo[mt::BARON_SHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[mt::CACODEMON_SHOT].speed = 20 * FRACUNIT;
            self.info.mobjinfo[mt::IMP_SHOT].speed = 20 * FRACUNIT;
        } else if skill != 4 && self.gameskill == 4 {
            for i in 477..=489 {
                self.info.states[i].tics <<= 1;
            }
            self.info.mobjinfo[mt::BARON_SHOT].speed = 15 * FRACUNIT;
            self.info.mobjinfo[mt::CACODEMON_SHOT].speed = 10 * FRACUNIT;
            self.info.mobjinfo[mt::IMP_SHOT].speed = 10 * FRACUNIT;
        }
        for p in self.players.iter_mut() {
            p.playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        if self.automapactive {
            self.am.feed_cheat_on_open = true;
        }
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = episode;
        self.gamemap = map;
        self.gameskill = skill;
        // sky
        let sky = if self.is_commercial() {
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
        self.sky_texture_name = sky.to_string();
        self.skytexture = self.texture_num_for_name(sky.as_bytes());
        self.do_load_level();
    }

    // ---------- §4.2 ----------
    pub fn do_load_level(&mut self) {
        if self.version == Version::Final2 && self.is_commercial() {
            let sky = if self.gamemap < 12 {
                "SKY1"
            } else if self.gamemap < 21 {
                "SKY2"
            } else {
                "SKY3"
            };
            self.sky_texture_name = sky.to_string();
            self.skytexture = self.texture_num_for_name(sky.as_bytes());
        }
        self.levelstarttic = self.gametic;
        self.gamestate = GameState::Level;
        self.wipegamestate = None;
        self.force_wipe = true;
        for i in 0..MAXPLAYERS {
            self.turbodetected[i] = false;
            if self.playeringame[i] && self.players[i].playerstate == PlayerState::Dead {
                self.players[i].playerstate = PlayerState::Reborn;
            }
            self.players[i].frags = [0; 4];
        }
        self.skyflatnum = self.flat_num_for_name(&name8("F_SKY1"));
        let (e, m) = (self.gameepisode, self.gamemap);
        self.setup_level(e, m);
        self.displayplayer = self.consoleplayer;
        self.gameaction = GameAction::Nothing;
        self.sendpause = false;
        self.sendsave = false;
        self.paused = false;
        self.local_cmd = TicCmd::default();
        self.input_reset = true;
    }

    // ---------- §6.2 ----------
    pub fn do_completed(&mut self) {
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
                    self.mobjs[mo].flags &= !MF_SHADOW;
                }
            }
        }
        if self.automapactive {
            self.am_stop();
        }
        let commercial = self.is_commercial();
        if !commercial {
            let ends = self.gamemap == 8 || (self.mission == Mission::Chex && self.gamemap == 5);
            if ends {
                self.gameaction = GameAction::Victory;
                return;
            }
            if self.gamemap == 9 {
                for p in self.players.iter_mut() {
                    p.didsecret = true;
                }
            }
        }
        self.wminfo.didsecret = self.players[self.consoleplayer].didsecret;
        self.wminfo.epsd = self.gameepisode - 1;
        self.wminfo.last = self.gamemap - 1;
        if commercial {
            if self.secretexit {
                match self.gamemap {
                    15 => self.wminfo.next = 30,
                    31 => self.wminfo.next = 31,
                    _ => {}
                }
            } else {
                match self.gamemap {
                    31 | 32 => self.wminfo.next = 15,
                    _ => self.wminfo.next = self.gamemap,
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
        self.wminfo.partime = if self.mission == Mission::Chex && !commercial {
            const CHEX: [i32; 5] = [120, 360, 480, 200, 360];
            CHEX.get((self.gamemap - 1) as usize).copied().unwrap_or(0) * 35
        } else if commercial {
            if self.gamemap == 33 {
                -168538955
            } else if (1..=32).contains(&self.gamemap) {
                CPARS[(self.gamemap - 1) as usize] * 35
            } else {
                0
            }
        } else if self.gameepisode == 4 {
            CPARS.get(self.gamemap as usize).copied().unwrap_or(0) * 35
        } else if (1..=3).contains(&self.gameepisode) && (1..=9).contains(&self.gamemap) {
            PARS[self.gameepisode as usize][self.gamemap as usize] * 35
        } else {
            0
        };
        self.wminfo.pnum = self.consoleplayer;
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            self.wminfo.plyr[i] = WbPlayer { in_: self.playeringame[i], skills: p.killcount, sitems: p.itemcount, ssecret: p.secretcount, stime: self.leveltime, frags: p.frags, score: 0 };
        }
        self.gamestate = GameState::Intermission;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }

    // ---------- §6.4 ----------
    pub fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        if self.secretexit {
            let cp = self.consoleplayer;
            self.players[cp].didsecret = true;
        }
        if self.is_commercial() {
            match self.gamemap {
                15 | 31 => {
                    if self.secretexit {
                        self.start_finale();
                    }
                }
                6 | 11 | 20 | 30 => self.start_finale(),
                _ => {}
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

    /// §4.3 new game from menu or cheat
    pub fn defer_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    fn do_new_game(&mut self) {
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
        self.init_new(s, e, m);
        self.gameaction = GameAction::Nothing;
    }

    // ---------- title loop §7 ----------
    pub fn start_title(&mut self) {
        self.title.demosequence = -1;
        self.title.advancedemo = true;
    }

    fn do_advance_demo(&mut self) {
        let cp = self.consoleplayer;
        self.players[cp].playerstate = PlayerState::Live;
        self.title.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let steps = if self.version == Version::Ultimate || self.version == Version::Final { 7 } else { 6 };
        self.title.demosequence = (self.title.demosequence + 1) % steps;
        let commercial = self.is_commercial();
        match self.title.demosequence {
            0 => {
                self.title.pagetic = if commercial { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.title.pagename = "TITLEPIC".into();
                if commercial {
                    self.change_music(mus::DM2TTL, false);
                } else {
                    self.change_music(mus::INTRO, false);
                }
            }
            1 => self.defer_play_demo("demo1"),
            2 => {
                self.title.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.title.pagename = "CREDIT".into();
            }
            3 => self.defer_play_demo("demo2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if commercial {
                    self.title.pagetic = 35 * 11;
                    self.title.pagename = "TITLEPIC".into();
                    self.change_music(mus::DM2TTL, false);
                } else {
                    self.title.pagetic = 200;
                    self.title.pagename = if self.version >= Version::Ultimate { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.defer_play_demo("demo3"),
            _ => self.defer_play_demo("demo4"),
        }
    }

    fn page_ticker(&mut self) {
        self.title.pagetic -= 1;
        if self.title.pagetic < 0 {
            self.title.advancedemo = true;
        }
    }

    // ---------- one tic §3 ----------
    pub fn ticker(&mut self) {
        if self.debug_tics && self.gameaction != GameAction::Nothing {
            eprintln!("tic {} action {:?} state {:?} E{}M{}", self.gametic, self.gameaction, self.gamestate, self.gameepisode, self.gamemap);
        }
        if self.title.advancedemo {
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
                GameAction::Victory => self.start_finale(),
                GameAction::WorldDone => self.do_world_done(),
                GameAction::Screenshot => {
                    self.screenshot_requested = true;
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some("screen shot".into());
                    self.gameaction = GameAction::Nothing;
                }
                GameAction::Nothing => {}
            }
            if self.quit.is_some() {
                return;
            }
        }
        // commands
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let mut cmd = if i == self.consoleplayer { self.local_cmd } else { TicCmd::default() };
            if self.demoplayback {
                if !self.read_demo_ticcmd(&mut cmd) {
                    // end of recording at this point of the tic
                    if self.quit.is_some() {
                        return;
                    }
                    if i == 0 {
                        self.players[0].cmd = self.local_cmd;
                    }
                    break;
                }
            }
            if self.demorecording {
                self.write_demo_ticcmd(&mut cmd);
                if self.quit.is_some() {
                    return;
                }
            }
            self.players[i].cmd = cmd;
            if cmd.forwardmove as i32 > 50 {
                self.turbodetected[i] = true;
            }
            if self.gametic & 31 == 0 && ((self.gametic >> 5) % 4) as usize == i && self.turbodetected[i] {
                const NAMES: [&str; 4] = ["Green", "Indigo", "Brown", "Red"];
                let cp = self.consoleplayer;
                self.players[cp].message = Some(format!("{}:  is turbo!", NAMES[i]));
                self.turbodetected[i] = false;
            }
        }
        // pause and save buttons
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].cmd.buttons & BT_SPECIAL != 0 {
                match self.players[i].cmd.buttons & 3 {
                    1 => {
                        self.paused = !self.paused;
                        let p = self.paused;
                        self.pause_music(p);
                    }
                    2 => {
                        if self.savedescription.is_empty() {
                            self.savedescription = "NET GAME".into();
                        }
                        self.savegameslot = ((self.players[i].cmd.buttons & 0x1c) >> 2) as i32;
                        self.gameaction = GameAction::SaveGame;
                    }
                    _ => {}
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                self.level_ticker();
                self.hud_ticker();
            }
            GameState::Intermission => self.wi_ticker(),
            GameState::Finale => self.finale_ticker(),
            GameState::DemoScreen => self.page_ticker(),
        }
        self.gametic += 1;
    }

    /// P_Ticker
    fn level_ticker(&mut self) {
        if self.paused {
            return;
        }
        if !self.netgame && self.menuactive && !self.demoplayback && self.players[self.consoleplayer].viewz != 1 {
            return;
        }
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && self.players[i].mo.is_some() {
                self.player_think(i);
            }
        }
        // thinkers in order of creation
        let mut i = 0;
        while i < self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(id) => self.mobj_thinker(id),
                Thinker::Mover(id) => self.run_mover(id),
                Thinker::Removed => {}
            }
            i += 1;
        }
        self.update_specials();
        if self.deathmatch == 2 {
            self.respawn_specials();
        }
        self.leveltime += 1;
    }
}
