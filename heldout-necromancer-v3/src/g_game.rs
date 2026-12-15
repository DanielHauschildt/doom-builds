//! Game flow: G_Ticker, new game, level transitions, demo playback, title loop (spec 01, 12, 16).
use crate::game::*;
use crate::math::*;
use crate::tables::*;
use crate::wad::Wad;

const CPARS: [i32; 32] = [
    30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420,
    300, 180, 120, 30,
];
const PARS: [[i32; 9]; 3] = [[30, 75, 120, 90, 165, 180, 180, 30, 165], [90, 90, 90, 120, 90, 360, 240, 30, 170], [90, 45, 90, 150, 90, 90, 165, 30, 135]];

const VERSIONS: [(&str, i32); 11] = [
    ("1.2", EXE_DOOM_1_2), ("1.5", EXE_DOOM_1_5), ("1.666", EXE_DOOM_1_666), ("1.7", EXE_DOOM_1_7), ("1.8", EXE_DOOM_1_8), ("1.9", EXE_DOOM_1_9),
    ("hacx", EXE_HACX), ("ultimate", EXE_ULTIMATE), ("final", EXE_FINAL), ("final2", EXE_FINAL2), ("chex", EXE_CHEX),
];

/// IdentifyIWADByName, D_IdentifyVersion, InitGameVersion (spec 16.2): (gamemode, mission, version).
/// Missions: 0 doom, 1 doom2, 2 tnt, 3 plutonia.
fn identify(wad: &Wad, path: &str, forced: Option<&str>) -> (i32, i32, i32) {
    let base = path.rsplit(['/', '\\']).next().unwrap_or("").to_ascii_lowercase();
    let mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => 1,
        "plutonia.wad" => 3,
        "tnt.wad" => 2,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => 0,
        _ => match wad.lumps.iter().find(|l| &l.name == b"MAP01\0\0\0" || &l.name == b"E1M1\0\0\0\0") {
            Some(l) => (l.name[0] == b'M') as i32,
            None => panic!("Unknown or invalid IWAD file."),
        },
    };
    let has = |n: &str| wad.check_num(n).map_or(false, |i| i > 0);
    let mut mode = if mission != 0 { COMMERCIAL } else if has("E4M1") { RETAIL } else if has("E3M1") { REGISTERED } else { SHAREWARE };
    let version = match forced {
        Some(a) => VERSIONS.iter().find(|v| v.0 == a).unwrap_or_else(|| panic!("Unknown game version '{}'", a)).1,
        None if mode == RETAIL => EXE_ULTIMATE,
        None if mission > 1 => EXE_FINAL,
        None => {
            let mut v = EXE_DOOM_1_9;
            for i in 1..=3 {
                let n = format!("DEMO{}", i);
                if !has(&n) { continue; }
                match wad.lump(&n).first().copied().unwrap_or(255) {
                    0..=4 => { v = EXE_DOOM_1_2; break }
                    106 => { v = EXE_DOOM_1_666; break }
                    107 => { v = EXE_DOOM_1_7; break }
                    108 => { v = EXE_DOOM_1_8; break }
                    109 => break,
                    _ => {}
                }
            }
            v
        }
    };
    if version < EXE_ULTIMATE && mode == RETAIL { mode = REGISTERED; }
    (mode, mission, version)
}

impl Game {
    pub fn new(wad: Wad, iwad: &str, forced_version: Option<&str>, nodeh: bool) -> Game {
        let (gamemode, gamemission, gameversion) = identify(&wad, iwad, forced_version);
        let gfx = crate::gfx::Gfx::new(&wad);
        let snd = crate::sound::Sound::new(&wad);
        let mut g = Game {
            wad, gfx, snd,
            states: STATES.to_vec(), info: MOBJINFO.to_vec(),
            strings: crate::strings::STRINGS.iter().map(|&(k, v)| (k.to_string(), v.to_string())).collect(),
            pars: vec![], gamemode, gamemission, gameversion, rndindex: 0, prndindex: 0,
            gameaction: GA::Nothing, gamestate: GS_DEMOSCREEN, gameskill: 0, gameepisode: 1, gamemap: 1,
            respawnmonsters: false, respawnparm: false, fastparm: false, nomonsters: false, deathmatch: 0, netgame: false, netdemo: false,
            usergame: false, paused: false, menuactive: false, demoplayback: false, singledemo: false, viewactive: false,
            secretexit: false, advancedemo: false, demo_ended: false, quit: false,
            demoname: String::new(), demo: vec![], demo_p: 0, demosequence: -1, pagetic: 0, pagename: "TITLEPIC".into(),
            d_skill: 2, d_episode: 1, d_map: 1, gametic: 0, leveltime: 0, levelstarttic: 0, netcmd: TicCmd::default(),
            consoleplayer: 0, displayplayer: 0, playeringame: [true, false, false, false], players: vec![Player::zero(); 4],
            totalkills: 0, totalitems: 0, totalsecret: 0, wminfo: WbStart::default(), leveltimer: false, leveltimecount: 0, timerparm: None,
            avgparm: false, savename: String::new(), savegameslot: 0, savedescription: String::new(),
            vertexes: vec![], sectors: vec![], sides: vec![], lines: vec![], segs: vec![], subsectors: vec![], nodes: vec![], reject: vec![],
            linebuffer: vec![], blockmaplump: vec![], bmapwidth: 0, bmapheight: 0, bmaporgx: 0, bmaporgy: 0, blocklinks: vec![],
            playerstarts: [MapThing::default(); 4], dmstarts: vec![], bodyque: [NIL; 32], bodyqueslot: 0,
            mobjs: vec![], specs: vec![], thinkers: vec![], itemque: [(MapThing::default(), 0); 128], iquehead: 0, iquetail: 0,
            activeceilings: [NIL; 30], activeplats: [NIL; 30], buttons: [Button::default(); 16], scrollers: vec![], switchlist: vec![], anims: vec![],
            validcount: 1, tmthing: NIL, tmflags: 0, tmx: 0, tmy: 0, tmbbox: [0; 4], tmfloorz: 0, tmceilingz: 0, tmdropoffz: 0, ceilingline: NIL,
            floatok: false, spechit: vec![], numspechit: 0, opentop: 0, openbottom: 0, openrange: 0, lowfloor: 0, linetarget: NIL, shootthing: NIL,
            shootz: 0, la_damage: 0, attackrange: 0, aimslope: 0, topslope: 0, bottomslope: 0, trace: DivLine::default(), intercepts: vec![],
            earlyout: false, sightzstart: 0, strace: DivLine::default(), t2x: 0, t2y: 0, slidemo: NIL, bestslidefrac: 0, bestslideline: NIL,
            tmxmove: 0, tmymove: 0, usething: NIL, bombspot: NIL, bombsource: NIL, bombdamage: 0, nofit: false, crushchange: false, bulletslope: 0,
            onground: false, soundtarget: NIL, corpsehit: NIL, viletryx: 0, viletryy: 0, braintargets: vec![], braintargeton: 0, brainspit_easy: 0,
            skytexture: 0, automapactive: false, st: crate::stbar::StBar::new(), hu: crate::hud::Hud::new(), wi: crate::wi::Wi::new(),
            fin: crate::finale::Finale::new(), am: crate::automap::AutoMap::new(), menu: crate::menu::Menu::new(gamemode), disp: crate::display::Display::new(),
            input: crate::input::Input::default(),
        };
        if !nodeh { g.load_dehacked(); }
        g.init_switches_anims();
        g
    }

    // ---- G_Ticker
    pub fn g_ticker(&mut self) {
        for i in 0..4 { if self.playeringame[i] && self.players[i].playerstate == PST_REBORN { self.do_reborn(i); } }
        loop {
            match self.gameaction {
                GA::Nothing => break,
                GA::LoadLevel => self.do_load_level(),
                GA::NewGame => self.do_new_game(),
                GA::LoadGame => self.do_load_game(),
                GA::SaveGame => self.do_save_game(),
                GA::PlayDemo => self.do_play_demo(),
                GA::Completed => self.do_completed(),
                GA::Victory => self.f_start(),
                GA::WorldDone => self.do_world_done(),
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            self.players[i].cmd = if i == self.consoleplayer { self.netcmd } else { TicCmd::default() };
            if self.demoplayback {
                self.read_demo_ticcmd(i);
                if self.demo_ended { return; }
            }
            if self.players[i].cmd.forward > 0x32 && self.gametic & 31 == 0 && (self.gametic >> 5) & 3 == i as i32 {
                let name = self.s(["HUSTR_PLRGREEN", "HUSTR_PLRINDIGO", "HUSTR_PLRBROWN", "HUSTR_PLRRED"][i]);
                self.players[self.consoleplayer].message = Some(format!("{}is turbo!", name));
            }
        }
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons as i32;
            if b & BT_SPECIAL == 0 { continue; }
            match b & 3 {
                1 => { self.paused = !self.paused; self.snd.mus_paused = self.paused; }
                2 => {
                    if self.savedescription.is_empty() { self.savedescription = "NET GAME".into(); }
                    self.savegameslot = (b & 0x1c) >> 2;
                    self.gameaction = GA::SaveGame;
                }
                _ => {}
            }
        }
        match self.gamestate {
            GS_LEVEL => {
                self.p_ticker();
                self.st_ticker();
                self.am_ticker();
                self.hu_ticker();
            }
            GS_INTERMISSION => self.wi_ticker(),
            GS_FINALE => self.f_ticker(),
            _ => {
                self.pagetic -= 1;
                if self.pagetic < 0 { self.advancedemo = true; }
            }
        }
    }
    /// One main-loop tic (without the gametic increment, so that the caller can hash first).
    pub fn run_tic(&mut self) {
        if self.advancedemo { self.do_advance_demo(); }
        self.m_ticker();
        self.g_ticker();
    }

    // ---- new game / level load
    pub fn defered_init_new(&mut self, skill: i32, ep: i32, map: i32) {
        (self.d_skill, self.d_episode, self.d_map) = (skill, ep, map);
        self.gameaction = GA::NewGame;
    }
    fn do_new_game(&mut self) {
        self.demoplayback = false;
        self.netdemo = false;
        self.netgame = false;
        self.deathmatch = 0;
        self.playeringame = [true, false, false, false];
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.consoleplayer = 0;
        self.init_new(self.d_skill, self.d_episode, self.d_map);
        self.gameaction = GA::Nothing;
    }
    pub fn init_new(&mut self, skill: i32, mut ep: i32, mut map: i32) {
        self.paused = false;
        self.snd.mus_paused = false;
        let skill = skill.min(4);
        if self.gameversion >= EXE_ULTIMATE { if ep == 0 { ep = 4; } } else { ep = ep.clamp(1, 3); }
        if ep > 1 && self.gamemode == SHAREWARE { ep = 1; }
        if map < 1 { map = 1; }
        if map > 9 && self.gamemode != COMMERCIAL { map = 9; }
        self.rndindex = 0;
        self.prndindex = 0;
        self.respawnmonsters = skill == 4 || self.respawnparm;
        let sarg = S_SARG_RUN1 as usize..=S_SARG_PAIN2 as usize;
        if self.fastparm || (skill == 4 && self.gameskill != 4) {
            for s in &mut self.states[sarg] { s.tics >>= 1; }
            for m in [MT_BRUISERSHOT, MT_HEADSHOT, MT_TROOPSHOT] { self.info[m as usize].speed = 20 * FRACUNIT; }
        } else if skill != 4 && self.gameskill == 4 {
            for s in &mut self.states[sarg] { s.tics <<= 1; }
            self.info[MT_BRUISERSHOT as usize].speed = 15 * FRACUNIT;
            self.info[MT_HEADSHOT as usize].speed = 10 * FRACUNIT;
            self.info[MT_TROOPSHOT as usize].speed = 10 * FRACUNIT;
        }
        for p in self.players.iter_mut() { p.playerstate = PST_REBORN; }
        self.usergame = true;
        self.paused = false;
        self.demoplayback = false;
        self.automapactive = false;
        self.viewactive = true;
        self.gameepisode = ep;
        self.gamemap = map;
        self.gameskill = skill;
        // DOS v1.9: the sky is chosen only here, never on a level change.
        let sky = if self.gamemode == COMMERCIAL { if map < 12 { 1 } else if map < 21 { 2 } else { 3 } } else { ep.clamp(1, 4) };
        self.skytexture = self.gfx.tex_num(format!("SKY{}", sky).as_bytes());
        self.do_load_level();
    }
    fn do_load_level(&mut self) {
        self.levelstarttic = self.gametic;
        self.disp.forcewipe = true;
        self.gamestate = GS_LEVEL;
        for i in 0..4 {
            if self.playeringame[i] && self.players[i].playerstate == PST_DEAD { self.players[i].playerstate = PST_REBORN; }
            self.players[i].frags = [0; 4];
        }
        self.setup_level(self.gameepisode, self.gamemap);
        self.displayplayer = self.consoleplayer;
        self.gameaction = GA::Nothing;
        self.input.clear();
        self.paused = false;
    }

    // ---- completion
    fn do_completed(&mut self) {
        self.gameaction = GA::Nothing;
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let p = &mut self.players[i];
            p.powers = [0; 6];
            p.cards = [false; 6];
            p.extralight = 0;
            p.fixedcolormap = 0;
            p.damagecount = 0;
            p.bonuscount = 0;
            let mo = p.mo;
            self.mobjs[mo].flags &= !MF_SHADOW;
        }
        if self.automapactive { self.am_stop(); }
        let com = self.gamemode == COMMERCIAL;
        if !com {
            if self.gamemap == 8 || (self.gameversion == EXE_CHEX && self.gamemap == 5) { self.gameaction = GA::Victory; return; }
            if self.gamemap == 9 { for p in self.players.iter_mut() { p.didsecret = true; } }
        }
        let (map, ep) = (self.gamemap, self.gameepisode);
        let par = if com {
            self.pars.iter().rev().find(|p| p.0 == 0 && p.1 == map).map(|p| p.2).unwrap_or_else(|| CPARS.get(map as usize - 1).copied().unwrap_or(0))
        } else {
            self.pars.iter().rev().find(|p| p.0 == ep && p.1 == map).map(|p| p.2).unwrap_or_else(|| if (1..=3).contains(&ep) { PARS[ep as usize - 1][map as usize - 1] } else { 0 })
        };
        let secret = self.secretexit;
        let w = &mut self.wminfo;
        w.didsecret = self.players[self.consoleplayer].didsecret;
        w.epsd = ep - 1;
        w.last = map - 1;
        if com {
            if secret {
                if map == 15 { w.next = 30 } else if map == 31 { w.next = 31 }
            } else {
                w.next = if map == 31 || map == 32 { 15 } else { map };
            }
        } else if secret {
            w.next = 8;
        } else if map == 9 {
            w.next = match ep { 1 => 3, 2 => 5, 3 => 6, 4 => 2, _ => w.next };
        } else {
            w.next = map;
        }
        w.maxkills = self.totalkills;
        w.maxitems = self.totalitems;
        w.maxsecret = self.totalsecret;
        w.maxfrags = 0;
        w.partime = 35 * par;
        w.pnum = self.consoleplayer;
        for i in 0..4 {
            let p = &self.players[i];
            w.plyr[i] = WbPlayer { present: self.playeringame[i], skills: p.killcount, sitems: p.itemcount, ssecret: p.secretcount, stime: self.leveltime, frags: p.frags };
        }
        self.gamestate = GS_INTERMISSION;
        self.viewactive = false;
        self.automapactive = false;
        self.wi_start();
    }
    pub fn world_done(&mut self) {
        self.gameaction = GA::WorldDone;
        if self.secretexit { self.players[self.consoleplayer].didsecret = true; }
        if self.gamemode == COMMERCIAL {
            let m = self.gamemap;
            if (matches!(m, 15 | 31) && self.secretexit) || matches!(m, 6 | 11 | 20 | 30) { self.f_start(); }
        }
    }
    fn do_world_done(&mut self) {
        self.gamestate = GS_LEVEL;
        self.gamemap = self.wminfo.next + 1;
        self.do_load_level();
        self.gameaction = GA::Nothing;
        self.viewactive = true;
    }

    // ---- demos
    pub fn defered_play_demo(&mut self, name: &str) {
        self.demoname = name.to_string();
        self.gameaction = GA::PlayDemo;
    }
    fn do_play_demo(&mut self) {
        self.gameaction = GA::Nothing;
        self.demo = self.wad.lump(&self.demoname).to_vec();
        let d = self.demo.clone();
        let b = |i: usize| *d.get(i).unwrap_or_else(|| panic!("Demo {} is truncated", self.demoname)) as i32;
        let v = b(0);
        let code = match self.gameversion { EXE_DOOM_1_666 => 106, EXE_DOOM_1_7 => 107, EXE_DOOM_1_8 => 108, _ => 109 };
        let old = (0..=4).contains(&v) && self.gameversion <= EXE_DOOM_1_2;
        if v != code && !old { panic!("Demo is from a different game version! (read {}, should be {})", v, code); }
        let o = if old { 0 } else { 1 };
        let (skill, ep, map) = (b(o), b(o + 1), b(o + 2));
        let mut p = o + 3;
        (self.deathmatch, self.respawnparm, self.fastparm, self.nomonsters, self.consoleplayer) = (0, false, false, false, 0);
        if !old {
            self.deathmatch = b(p);
            self.respawnparm = b(p + 1) != 0;
            self.fastparm = b(p + 2) != 0;
            self.nomonsters = b(p + 3) != 0;
            self.consoleplayer = b(p + 4) as usize & 3;
            p += 5;
        }
        for i in 0..4 { self.playeringame[i] = b(p + i) != 0; }
        self.demo_p = p + 4;
        if self.playeringame[1] { self.netgame = true; self.netdemo = true; }
        self.init_new(skill, ep, map);
        self.usergame = false;
        self.demoplayback = true;
    }
    fn read_demo_ticcmd(&mut self, i: usize) {
        let p = self.demo_p;
        if p >= self.demo.len() || self.demo[p] == 0x80 || p + 4 > self.demo.len() {
            // G_CheckDemoStatus
            if self.singledemo { self.demo_ended = true; return; }
            self.demoplayback = false;
            self.netdemo = false;
            self.netgame = false;
            self.deathmatch = 0;
            self.playeringame = [self.playeringame[0], false, false, false];
            self.respawnparm = false;
            self.fastparm = false;
            self.nomonsters = false;
            self.consoleplayer = 0;
            self.advancedemo = true;
            return;
        }
        let c = &mut self.players[i].cmd;
        c.forward = self.demo[p] as i8;
        c.side = self.demo[p + 1] as i8;
        c.angleturn = ((self.demo[p + 2] as u16) << 8) as i16;
        c.buttons = self.demo[p + 3];
        self.demo_p += 4;
    }

    // ---- title loop
    pub fn start_title(&mut self) {
        self.gameaction = GA::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }
    fn do_advance_demo(&mut self) {
        self.players[self.consoleplayer].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GA::Nothing;
        let n = if self.gameversion == EXE_ULTIMATE || self.gameversion == EXE_FINAL { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let com = self.gamemode == COMMERCIAL;
        let page = |g: &mut Game, tics, name: &str| { g.pagetic = tics; g.gamestate = GS_DEMOSCREEN; g.pagename = name.into(); };
        match self.demosequence {
            0 => { page(self, if com { 385 } else { 170 }, "TITLEPIC"); self.change_music(if com { mus_dm2ttl } else { mus_intro }); }
            2 => page(self, 200, "CREDIT"),
            4 if com => { page(self, 385, "TITLEPIC"); self.change_music(mus_dm2ttl); }
            4 => page(self, 200, if self.gameversion >= EXE_ULTIMATE { "CREDIT" } else { "HELP2" }),
            n => self.defered_play_demo(["DEMO1", "DEMO2", "DEMO3", "DEMO4"][match n { 1 => 0, 3 => 1, 5 => 2, _ => 3 }]),
        }
    }
}
