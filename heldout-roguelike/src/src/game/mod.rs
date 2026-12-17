//! The game layer (chapter 01 + VARIANT): tics, pending changes, levels, demos, runs.
//! Nothing here depends on SDL2.
pub mod cmd;
pub mod config;
pub mod display;
pub mod hash;

use crate::fixed::*;
use crate::info::{GameMode, Info, Version};
use crate::input::Event;
use crate::level::{Level, MapThing, MobjId};
use crate::play::world::*;
use crate::sound::SoundSystem;
use crate::textures::Textures;
use crate::ui::{self, GameId, Mission, UiHost};
use crate::wad::Wad;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Level,
    Intermission,
    Finale,
    Title,
    Summary,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Pending {
    Reload,
    NewGame { skill: i32, episode: i32, map: i32, seed: u32, keep_mark: bool },
    PlayDemo(String),
    Completed,
    Victory,
    WorldDone,
    NextEpisode,
    RunEnd { complete: bool },
    NextRun,
}

#[derive(Default, Clone)]
pub struct Opts {
    pub nodraw: bool,
    pub statehash: Option<String>,
    pub statedump: Option<i32>,
    pub maxtics: Option<i32>,
    pub framedump: Option<(i32, String)>,
    pub videoout: Option<String>,
    pub audioout: Option<String>,
    pub screenblocks: Option<i32>,
    pub detail: Option<i32>,
    pub playdemo: Option<String>,
    pub timedemo: bool,
    pub record: Option<String>,
    pub maxdemo: Option<usize>,
    pub seed: Option<u32>,
    pub skill: Option<i32>,
    pub episode: Option<i32>,
    pub warp: Option<(i32, i32)>,
    pub nomonsters: bool,
    pub respawn: bool,
    pub fast: bool,
    pub deathmatch: i32,
    pub timer: i32,
    pub turbo: Option<i32>,
    pub solo_net: bool,
    pub headless: bool,
}

#[derive(Default, Clone, Copy)]
pub struct RunNums {
    pub maps_cleared: i32,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    pub tk: i32,
    pub ti: i32,
    pub ts: i32,
    pub time: i64,
    pub reached: (i32, i32),
    pub cheats: bool,
}

pub struct DemoPlay {
    pub data: Vec<u8>,
    pub pos: usize,
    pub version: u8,
}

pub struct DemoRec {
    pub name: String,
    pub buf: Vec<u8>,
    pub limit: usize,
}

/// Owns the display random sequence and the sound system for the UI components.
pub struct Host<'a> {
    pub rng: &'a mut Rng,
    pub snd: Option<&'a mut SoundSystem>,
}
impl<'a> UiHost for Host<'a> {
    fn m_random(&mut self) -> i32 {
        self.rng.m_random()
    }
    fn start_sound(&mut self, sfx: i32) {
        if let Some(s) = self.snd.as_mut() {
            s.start_ui_sound(sfx, self.rng);
        }
    }
    fn change_music(&mut self, name: &str, looping: bool) {
        if let Some(s) = self.snd.as_mut() {
            s.play_music(name, looping);
        }
    }
}

pub struct Game {
    pub wad: Wad,
    pub tex: Textures,
    pub w: Box<World>,
    pub gid: GameId,
    pub opts: Opts,
    pub phase: Phase,
    pub pending: Option<Pending>,
    pub paused: bool,
    pub usergame: bool,
    pub quit: bool,
    pub snd: Option<SoundSystem>,

    // level flow
    pub secretexit: bool,
    pub wminfo: ui::intermission::WbStart,
    pub next_map: i32,
    pub didsecret: [bool; 4],
    pub prev_skill: i32,
    pub timelimit: i32,
    pub respawnparm: bool,
    pub fastparm: bool,
    pub nomonsters: bool,

    // title loop
    pub demosequence: i32,
    pub advancedemo: bool,
    pub pagetic: i32,
    pub pagename: &'static str,

    // demos
    pub demoplay: Option<DemoPlay>,
    pub singledemo: bool,
    pub demorec: Option<DemoRec>,
    pub turn_carry: i16,
    pub classic_demo: bool,

    // run (VARIANT)
    pub roguelike: bool,
    pub seed: u32,
    pub suggested_seed: u32,
    pub run_start_episode: i32,
    pub run: RunNums,
    pub run_complete: bool,
    pub summary_clock: i32,
    pub summary_accel: bool,
    pub summary_seed: u32,

    // UI
    pub menu: ui::menu::Menu,
    pub settings: ui::menu::MenuSettings,
    pub stbar: ui::stbar::StatusBar,
    pub hud: ui::hud::Hud,
    pub automap: ui::automap::Automap,
    pub inter: ui::intermission::Intermission,
    pub finale: ui::finale::Finale,
    pub input: cmd::InputState,
    pub disp: display::Display,
    pub hash: Option<hash::StateHash>,
    pub turbo_scale: i32,
}

pub fn identify(wad: &Wad, iwad: &str) -> (GameMode, Version, Mission) {
    let lower = iwad.to_lowercase();
    if wad.check_num("MAP01").is_some() {
        let mission = if lower.contains("plutonia") {
            Mission::Plutonia
        } else if lower.contains("tnt") {
            Mission::Tnt
        } else {
            Mission::Doom2
        };
        let v = if mission == Mission::Doom2 { Version::V19 } else { Version::Final };
        (GameMode::Commercial, v, mission)
    } else if wad.check_num("E4M1").is_some() {
        (GameMode::Retail, Version::Ultimate, Mission::Doom)
    } else if wad.check_num("E3M1").is_some() {
        (GameMode::Registered, Version::V19, Mission::Doom)
    } else {
        (GameMode::Shareware, Version::V19, Mission::Doom)
    }
}

fn time_seed() -> u32 {
    (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) % 1_000_000_000) as u32
}

pub fn next_seed(s: u32) -> u32 {
    if s >= 999_999_999 {
        0
    } else {
        s + 1
    }
}

impl Game {
    pub fn new(wad: Wad, iwad: &str, opts: Opts, nodeh: bool) -> Game {
        let (mode, version, mission) = identify(&wad, iwad);
        let mut info = Info::new();
        if !nodeh && wad.check_num("FREEDOOM").is_some() {
            if let Some(n) = wad.check_num("DEHACKED") {
                let d = wad.lump(n).to_vec();
                info.apply_dehacked(&d, false);
            }
        }
        let tex = Textures::load(&wad);
        let mut w = Box::new(World::new(info, mode, version));
        w.init_picanims(&wad, &tex);
        w.init_switch_list(&tex);
        w.skyflatnum = tex.flat_num(&wad, "F_SKY1");
        let gid = GameId { mode, version, mission };
        let snd = if opts.nodraw { None } else {
            let mut s = SoundSystem::new(&wad, 8);
            s.set_draws_at_start(true);
            Some(s)
        };
        let disp = display::Display::new(&wad, &tex, &w.info, &opts);
        let mut settings = ui::menu::MenuSettings::default();
        if let Some(s) = opts.screenblocks {
            settings.screenblocks = s;
        }
        if let Some(d) = opts.detail {
            settings.detail = d;
        }
        let hash = opts.statehash.as_ref().map(|p| hash::StateHash {
            out: Some(std::io::BufWriter::new(std::fs::File::create(p).unwrap_or_else(|_| crate::fatal("can't write statehash")))),
            path: p.clone(),
            dump_tic: opts.statedump,
        });
        let hash = match (hash, opts.statedump) {
            (None, Some(t)) => Some(hash::StateHash { out: None, path: "statedump".into(), dump_tic: Some(t) }),
            (h, _) => h,
        };
        let turbo_scale = opts.turbo.unwrap_or(100);
        let mut g = Game {
            wad,
            tex,
            w,
            gid,
            phase: Phase::Title,
            pending: None,
            paused: false,
            usergame: false,
            quit: false,
            snd,
            secretexit: false,
            wminfo: Default::default(),
            next_map: 0,
            didsecret: [false; 4],
            prev_skill: 0,
            timelimit: 0,
            respawnparm: opts.respawn,
            fastparm: opts.fast,
            nomonsters: opts.nomonsters,
            demosequence: -1,
            advancedemo: false,
            pagetic: 0,
            pagename: "TITLEPIC",
            demoplay: None,
            singledemo: false,
            demorec: None,
            turn_carry: 0,
            classic_demo: false,
            roguelike: true,
            seed: 0,
            suggested_seed: 0,
            run_start_episode: 1,
            run: RunNums::default(),
            run_complete: false,
            summary_clock: 0,
            summary_accel: false,
            summary_seed: 0,
            menu: ui::menu::Menu::new(),
            settings,
            stbar: ui::stbar::StatusBar::new(),
            hud: ui::hud::Hud::new(),
            automap: ui::automap::Automap::new(),
            inter: ui::intermission::Intermission::new(),
            finale: ui::finale::Finale::new(),
            input: cmd::InputState::default(),
            disp,
            hash,
            turbo_scale,
            opts,
        };
        g.disp.renderer.set_view_size(g.settings.screenblocks, g.settings.detail);
        g.timelimit = if g.opts.timer > 0 { g.opts.timer } else { 0 };
        g
    }

    /// Chapter 01 §1.1 step 5.
    pub fn start(&mut self) {
        let o = self.opts.clone();
        self.w.deathmatch = o.deathmatch;
        if o.solo_net {
            self.w.netgame = true;
        }
        self.w.playeringame[0] = true;
        let first_seed = match o.seed {
            Some(s) => s,
            None => {
                if self.w.netgame || o.record.is_some() {
                    0
                } else {
                    time_seed()
                }
            }
        };
        self.suggested_seed = first_seed;
        if let Some(d) = o.playdemo.clone() {
            self.singledemo = true;
            self.pending = Some(Pending::PlayDemo(d));
            return;
        }
        let mut skill = 2;
        let mut episode = 1;
        let mut map = 1;
        let mut autostart = false;
        if let Some(s) = o.skill {
            skill = s;
            autostart = true;
        }
        if let Some(e) = o.episode {
            episode = e;
            map = 1;
            autostart = true;
        }
        if let Some((e, m)) = o.warp {
            if self.w.commercial {
                map = m;
            } else {
                episode = e;
                map = m;
            }
            autostart = true;
        }
        if o.record.is_some() || self.w.netgame {
            autostart = true;
        }
        if autostart {
            self.seed = first_seed;
            self.suggested_seed = next_seed(first_seed);
            self.run = RunNums::default();
            self.init_new(skill, episode, map);
            if let Some(r) = o.record.clone() {
                self.begin_recording(&r);
            }
        } else {
            self.advancedemo = true;
        }
    }

    fn host(&mut self) -> Host<'_> {
        Host { rng: &mut self.w.rng, snd: self.snd.as_mut() }
    }

    pub fn map_exists(&self, ep: i32, map: i32) -> bool {
        self.wad.check_num(&ui::map_name(self.w.commercial, ep, map)).is_some()
    }

    // ----------------------------------------------------------------- one tic (§3.1)
    pub fn run_tic(&mut self, local: TicCmd) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        for p in 0..MAXPLAYERS {
            if self.w.playeringame[p] && self.w.players[p].playerstate == PST_REBORN {
                self.do_reborn(p);
            }
        }
        while let Some(p) = self.pending.take() {
            self.do_pending(p);
            if self.quit {
                return;
            }
        }
        // commands
        for p in 0..MAXPLAYERS {
            if !self.w.playeringame[p] {
                continue;
            }
            let mut c = if p == self.w.consoleplayer { local } else { TicCmd::default() };
            if self.demoplay.is_some() {
                if !self.read_demo_cmd(&mut c) {
                    // end of the recording: the rest of this tic is not part of it
                    if self.quit {
                        return;
                    }
                    if !self.w.playeringame[p] {
                        continue;
                    }
                    c = if p == self.w.consoleplayer { local } else { TicCmd::default() };
                }
            }
            if self.demorec.is_some() {
                self.write_demo_cmd(&mut c);
                if self.quit {
                    return;
                }
            }
            self.w.players[p].cmd = c;
            if c.forwardmove as i32 > 50 {
                self.w.players[p].turbo_mark = true;
            }
            let gt = self.w.gametic;
            if gt & 31 == 0 && ((gt >> 5) & 3) as usize == p && self.w.players[p].turbo_mark {
                let col = ["Green", "Indigo", "Brown", "Red"][p];
                let cp = self.w.consoleplayer;
                self.w.players[cp].message = Some(format!("{}:  is turbo!", col));
                self.w.players[p].turbo_mark = false;
            }
        }
        // pause and save buttons
        for p in 0..MAXPLAYERS {
            if !self.w.playeringame[p] {
                continue;
            }
            let b = self.w.players[p].cmd.buttons;
            if b & BT_SPECIAL != 0 && b & 3 == 1 {
                self.paused = !self.paused;
                if let Some(s) = self.snd.as_mut() {
                    s.pause_music(self.paused);
                }
            }
            // saving is switched off (VARIANT §7); outside the variant it isn't implemented
        }
        let gametic_before = self.w.gametic;
        match self.phase {
            Phase::Level => self.level_tic(),
            Phase::Intermission => {
                let ingame = self.w.playeringame;
                let mut host = Host { rng: &mut self.w.rng, snd: self.snd.as_mut() };
                if self.inter.ticker(&mut self.w.players, &ingame, &mut host) {
                    self.intermission_done();
                }
            }
            Phase::Finale => {
                let mut buttons = [0u8; 4];
                for p in 0..4 {
                    if self.w.playeringame[p] {
                        buttons[p] = self.w.players[p].cmd.buttons;
                    }
                }
                let mut host = Host { rng: &mut self.w.rng, snd: self.snd.as_mut() };
                match self.finale.ticker(buttons, &self.w.info, &mut host) {
                    ui::finale::FinaleResult::Continue => {}
                    ui::finale::FinaleResult::NextLevel => self.pending = Some(Pending::WorldDone),
                    ui::finale::FinaleResult::RunComplete => self.pending = Some(Pending::RunEnd { complete: true }),
                    ui::finale::FinaleResult::EpisodeTextDone => {
                        let last = match self.w.gamemode {
                            GameMode::Shareware => 1,
                            GameMode::Registered => 3,
                            _ => 4,
                        };
                        if self.w.gameepisode < last {
                            self.pending = Some(Pending::NextEpisode);
                        } else {
                            self.pending = Some(Pending::RunEnd { complete: true });
                        }
                    }
                }
            }
            Phase::Title => {
                self.pagetic -= 1;
                if self.pagetic < 0 {
                    self.advancedemo = true;
                }
            }
            Phase::Summary => {
                self.summary_clock += 1;
                let mut accel = false;
                for p in 0..MAXPLAYERS {
                    if !self.w.playeringame[p] {
                        continue;
                    }
                    let pl = &mut self.w.players[p];
                    if pl.cmd.buttons & BT_ATTACK != 0 {
                        if !pl.attackdown {
                            accel = true;
                        }
                        pl.attackdown = true;
                    } else {
                        pl.attackdown = false;
                    }
                    if pl.cmd.buttons & BT_USE != 0 {
                        if !pl.usedown {
                            accel = true;
                        }
                        pl.usedown = true;
                    } else {
                        pl.usedown = false;
                    }
                }
                if accel && self.summary_clock > 70 {
                    self.pending = Some(Pending::NextRun);
                }
            }
        }
        if let Some(s) = self.snd.as_mut() {
            s.process_world_events(&mut self.w);
        } else {
            self.w.sounds.clear();
        }
        self.w.gametic += 1;
        if self.phase == Phase::Level {
            if let Some(h) = self.hash.as_mut() {
                h.write(&self.w, gametic_before);
            }
        }
    }

    fn level_tic(&mut self) {
        let cp = self.w.consoleplayer;
        let stand = self.paused
            || (self.menu.is_active() && !self.w.netgame && self.demoplay.is_none() && self.w.players[cp].viewz != 1);
        if !stand {
            self.w.ticker();
            if self.w.exit != ExitKind::None {
                self.secretexit = self.w.exit == ExitKind::Secret && !(self.w.commercial && self.wad.check_num("MAP31").is_none());
                self.w.exit = ExitKind::None;
                self.pending = Some(Pending::Completed);
            }
            if self.w.run_end_request {
                self.w.run_end_request = false;
                if self.roguelike {
                    self.pending = Some(Pending::RunEnd { complete: false });
                }
            }
            if self.roguelike && self.w.netgame && self.pending.is_none() {
                let alive = (0..MAXPLAYERS).any(|p| self.w.playeringame[p] && self.w.players[p].playerstate == PST_LIVE);
                if !alive {
                    self.pending = Some(Pending::RunEnd { complete: false });
                }
            }
        }
        // status bar, automap, messages
        {
            let mut rng = self.w.rng.clone();
            let mut host = Host { rng: &mut rng, snd: self.snd.as_mut() };
            self.stbar.ticker(&self.w, &mut host);
            self.w.rng = rng;
        }
        self.automap.ticker(&self.w);
        let sm = self.settings.show_messages;
        self.hud.ticker(&mut self.w.players[cp], sm);
        if self.w.autmap_close_request {
            self.w.autmap_close_request = false;
            if self.automap.close() {
                self.input.feed_cheat_zero = true;
            }
        }
    }

    // ----------------------------------------------------------------- pending changes (§3.2)
    fn do_pending(&mut self, p: Pending) {
        match p {
            Pending::Reload => self.load_level(),
            Pending::NewGame { skill, episode, map, seed, keep_mark } => {
                self.demoplay = None;
                self.classic_demo = false;
                self.w.netgame = false;
                self.w.deathmatch = 0;
                for i in 1..4 {
                    self.w.playeringame[i] = false;
                }
                self.w.playeringame[0] = true;
                self.respawnparm = false;
                self.fastparm = false;
                self.nomonsters = false;
                self.w.consoleplayer = 0;
                let mark = keep_mark && (self.run.cheats || self.w.cheat_used);
                self.w.cheat_used = false;
                self.seed = seed;
                self.suggested_seed = next_seed(seed);
                self.run = RunNums::default();
                self.run.cheats = mark;
                self.init_new(skill, episode, map);
            }
            Pending::PlayDemo(name) => self.do_play_demo(&name),
            Pending::Completed => self.do_completed(),
            Pending::Victory => self.start_finale(),
            Pending::WorldDone => {
                self.w.gamemap = self.next_map;
                self.load_level();
            }
            Pending::NextEpisode => {
                self.w.gameepisode += 1;
                self.w.gamemap = 1;
                self.load_level();
            }
            Pending::RunEnd { complete } => self.do_run_end(complete),
            Pending::NextRun => {
                let s = next_seed(self.seed);
                self.w.cheat_used = false;
                self.seed = s;
                self.suggested_seed = next_seed(s);
                self.run = RunNums::default();
                let skill = self.w.gameskill;
                let ep = if self.w.commercial { 1 } else { self.run_start_episode };
                self.init_new(skill, ep, 1);
            }
        }
    }

    /// G_InitNew (§4.1).
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        if self.paused {
            self.paused = false;
            if let Some(s) = self.snd.as_mut() {
                s.pause_music(false);
            }
        }
        let skill = skill.min(4);
        let mut episode = episode;
        if self.w.version >= Version::Ultimate {
            if episode == 0 {
                episode = 4;
            }
        } else {
            episode = episode.clamp(1, 3);
        }
        if self.w.gamemode == GameMode::Shareware && episode > 1 {
            episode = 1;
        }
        let mut map = map.max(1);
        if !self.w.commercial && map > 9 {
            map = 9;
        }
        self.w.rng.clear();
        self.w.respawnmonsters = skill == 4 || self.respawnparm;
        self.w.fastparm = self.fastparm;
        self.w.nomonsters = self.nomonsters;
        // fast monsters (§4.4)
        let speeds = [(mt::BRUISERSHOT, 15, 20), (mt::HEADSHOT, 10, 20), (mt::TROOPSHOT, 10, 20)];
        if self.fastparm || (skill == 4 && self.prev_skill != 4) {
            for s in 477..=489 {
                self.w.info.states[s].tics >>= 1;
            }
            for (t, _, f) in speeds {
                self.w.info.mobjinfo[t].speed = f * FRACUNIT;
            }
        } else if skill != 4 && self.prev_skill == 4 {
            for s in 477..=489 {
                self.w.info.states[s].tics <<= 1;
            }
            for (t, n, _) in speeds {
                self.w.info.mobjinfo[t].speed = n * FRACUNIT;
            }
        }
        self.prev_skill = skill;
        for p in 0..MAXPLAYERS {
            self.w.players[p].playerstate = PST_REBORN;
        }
        self.usergame = true;
        self.w.demoplayback = false;
        self.automap.close_by_new_game();
        self.w.gameepisode = episode;
        self.w.gamemap = map;
        self.w.gameskill = skill;
        self.roguelike = self.w.deathmatch == 0 && !self.classic_demo;
        self.w.roguelike = self.roguelike;
        self.run_start_episode = if self.w.commercial { 1 } else { episode };
        self.choose_sky();
        self.load_level();
    }

    fn choose_sky(&mut self) {
        let name = if self.w.commercial {
            let m = self.w.gamemap;
            if m < 12 {
                "SKY1"
            } else if m < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            match self.w.gameepisode {
                2 => "SKY2",
                3 => "SKY3",
                4 => "SKY4",
                _ => "SKY1",
            }
        };
        self.w.skytexture = self.tex.texture_num(&crate::wad::name8(name));
    }

    /// G_DoLoadLevel + P_SetupLevel (§4.2, chapter 03 §3).
    pub fn load_level(&mut self) {
        if self.roguelike {
            self.choose_sky();
        }
        self.phase = Phase::Level;
        self.disp.wipe_request = true;
        for p in 0..MAXPLAYERS {
            if self.w.playeringame[p] && self.w.players[p].playerstate == PST_DEAD {
                self.w.players[p].playerstate = PST_REBORN;
            }
            self.w.players[p].frags = [0; 4];
        }
        let w = &mut *self.w;
        w.totalkills = 0;
        w.totalitems = 0;
        w.totalsecret = 0;
        for p in 0..MAXPLAYERS {
            w.players[p].killcount = 0;
            w.players[p].itemcount = 0;
            w.players[p].secretcount = 0;
        }
        let cp = w.consoleplayer;
        w.players[cp].viewz = 1;
        if let Some(s) = self.snd.as_mut() {
            s.stop_all();
            let m = crate::sound::music_for_level(w.gamemode, w.gameepisode, w.gamemap);
            s.play_music(m, true);
        }
        w.mobjs.clear();
        w.movers.clear();
        w.thinkers.clear();
        w.sounds.clear();
        for p in 0..MAXPLAYERS {
            w.players[p].mo = None;
            w.players[p].attacker = None;
        }
        let name = ui::map_name(w.commercial, w.gameepisode, w.gamemap);
        if self.wad.check_num(&name).is_none() {
            crate::fatal(&format!("W_GetNumForName: {} not found!", name));
        }
        w.level = Level::load(&self.wad, &self.tex, &name);
        w.leveltime = 0;
        w.bodyque.clear();
        w.bodyqueslot = 0;
        w.deathmatchstarts.clear();
        w.braintargets.clear();
        w.braintargeton = 0;
        w.exit = ExitKind::None;
        w.run_end_request = false;
        w.validcount = 0;
        w.numspechit = 0;
        w.spechit.clear();
        let l = if w.commercial { w.gamemap } else { 10 * w.gameepisode + w.gamemap };
        w.run_seq = self.seed.wrapping_add(7919u32.wrapping_mul(l as u32));
        w.roguelike = self.roguelike;
        let things = load_things(&self.wad, &name);
        for t in &things {
            if !w.commercial && matches!(t.ty, 64 | 65 | 66 | 67 | 68 | 69 | 71 | 84 | 88 | 89) {
                break;
            }
            w.spawn_map_thing(t);
        }
        if w.deathmatch == 0 {
            for p in 0..MAXPLAYERS {
                if w.playeringame[p] && w.players[p].mo.is_none() {
                    crate::fatal(&format!("P_SetupLevel: missing player {} start", p + 1));
                }
            }
        }
        if w.deathmatch != 0 {
            for p in 0..MAXPLAYERS {
                if w.playeringame[p] {
                    w.players[p].mo = None;
                    deathmatch_spawn_player(w, p, true);
                }
            }
        }
        w.itemrespawnque.clear();
        w.spawn_specials(self.timelimit);
        w.displayplayer = cp;
        for p in 0..MAXPLAYERS {
            w.players[p].turbo_mark = false;
        }
        if self.roguelike {
            self.run.reached = (w.gameepisode, w.gamemap);
        }
        self.pending = None;
        self.input.clear();
        self.paused = false;
        if w.statusbar_reset {
            w.statusbar_reset = false;
        }
        self.stbar.on_body_created(&self.w);
        let gid = self.gid;
        self.hud.on_body_created(&mut self.w, &gid);
    }

    /// Rebirth at the start of a tic (§5.1, chapter 04 §7.2).
    fn do_reborn(&mut self, p: usize) {
        if !self.w.netgame {
            self.pending = Some(Pending::Reload);
            return;
        }
        let w = &mut *self.w;
        if let Some(mo) = w.players[p].mo {
            w.mom(mo).player = None;
        }
        if w.deathmatch != 0 {
            deathmatch_spawn_player(w, p, false);
            return;
        }
        let own = w.playerstarts[p];
        if check_spot(w, p, &own) {
            w.spawn_player(&own);
            return;
        }
        for i in 0..MAXPLAYERS {
            let mut s = w.playerstarts[i];
            if check_spot(w, p, &s) {
                s.ty = p as i16 + 1;
                w.spawn_player(&s);
                return;
            }
        }
        w.spawn_player(&own);
    }

    /// G_DoCompleted (§6.2).
    fn do_completed(&mut self) {
        let cp = self.w.consoleplayer;
        if self.roguelike {
            self.run.maps_cleared += 1;
            self.add_level_numbers();
        }
        for p in 0..MAXPLAYERS {
            if self.w.playeringame[p] {
                let pl = &mut self.w.players[p];
                pl.powers = [0; 6];
                pl.cards = [false; 6];
                pl.extralight = 0;
                pl.fixedcolormap = 0;
                pl.damagecount = 0;
                pl.bonuscount = 0;
                if let Some(mo) = pl.mo {
                    self.w.mom(mo).flags &= !MF_SHADOW;
                }
            }
        }
        if self.automap.close() {
            self.input.feed_cheat_zero = true;
        }
        let map = self.w.gamemap;
        let ep = self.w.gameepisode;
        if !self.w.commercial && map == 8 {
            self.pending = Some(Pending::Victory);
            return;
        }
        if !self.w.commercial && map == 9 {
            self.didsecret = [true; 4];
        }
        // next map (§6.3); next_map keeps its old value where the table says "unchanged"
        if self.w.commercial {
            if self.secretexit {
                match map {
                    15 => self.next_map = 31,
                    31 => self.next_map = 32,
                    _ => {}
                }
            } else {
                match map {
                    31 | 32 => self.next_map = 16,
                    _ => self.next_map = map + 1,
                }
            }
        } else if self.secretexit {
            self.next_map = 9;
        } else if map == 9 {
            match ep {
                1 => self.next_map = 4,
                2 => self.next_map = 6,
                3 => self.next_map = 7,
                4 => self.next_map = 3,
                _ => {}
            }
        } else {
            self.next_map = map + 1;
        }
        let partime = par_time(self.w.commercial, ep, map);
        let mut wb = ui::intermission::WbStart {
            episode: ep,
            last: map,
            next: self.next_map,
            didsecret: self.didsecret[cp],
            maxkills: self.w.totalkills,
            maxitems: self.w.totalitems,
            maxsecret: self.w.totalsecret,
            partime,
            pnum: cp,
            netgame: self.w.netgame,
            deathmatch: self.w.deathmatch != 0,
            ..Default::default()
        };
        for p in 0..4 {
            let pl = &self.w.players[p];
            wb.plyr[p] = ui::intermission::WbPlayer {
                in_game: self.w.playeringame[p],
                kills: pl.killcount,
                items: pl.itemcount,
                secrets: pl.secretcount,
                time: self.w.leveltime,
                frags: pl.frags,
            };
        }
        self.wminfo = wb;
        self.phase = Phase::Intermission;
        self.stbar.forget_palette();
        let gid = self.gid;
        let mut host = Host { rng: &mut self.w.rng, snd: self.snd.as_mut() };
        self.inter.start(&wb, &gid, &mut host);
    }

    fn add_level_numbers(&mut self) {
        let cp = self.w.consoleplayer;
        let pl = &self.w.players[cp];
        self.run.kills += pl.killcount;
        self.run.items += pl.itemcount;
        self.run.secrets += pl.secretcount;
        self.run.tk += self.w.totalkills;
        self.run.ti += self.w.totalitems;
        self.run.ts += self.w.totalsecret;
        self.run.time += self.w.leveltime as i64;
    }

    fn intermission_done(&mut self) {
        let cp = self.w.consoleplayer;
        if self.secretexit {
            self.didsecret[cp] = true;
        }
        if self.w.commercial {
            let m = self.w.gamemap;
            if matches!(m, 6 | 11 | 20 | 30) || (self.secretexit && matches!(m, 15 | 31)) {
                self.start_finale();
                return;
            }
        }
        self.pending = Some(Pending::WorldDone);
    }

    fn start_finale(&mut self) {
        self.phase = Phase::Finale;
        if self.automap.close() {
            self.input.feed_cheat_zero = true;
        }
        let gid = self.gid;
        let (ep, map, rl) = (self.w.gameepisode, self.w.gamemap, self.roguelike);
        let mut host = Host { rng: &mut self.w.rng, snd: self.snd.as_mut() };
        self.finale.start(&gid, ep, map, rl, &self.w.info, &mut host);
    }

    /// VARIANT §6.1.
    fn do_run_end(&mut self, complete: bool) {
        if !complete && self.phase == Phase::Level {
            self.add_level_numbers();
        }
        if self.automap.close() {
            self.input.feed_cheat_zero = true;
        }
        self.run.cheats |= self.w.cheat_used;
        self.run_complete = complete;
        self.phase = Phase::Summary;
        self.disp.wipe_request = true;
        if let Some(s) = self.snd.as_mut() {
            s.play_music(crate::sound::music_intermission(self.w.gamemode), true);
        }
        self.summary_clock = 0;
        self.summary_seed = self.seed;
        self.pending = None;
    }

    pub fn summary(&self) -> ui::summary::RunSummary {
        ui::summary::RunSummary {
            complete: self.run_complete,
            seed: self.summary_seed,
            episode: self.run.reached.0,
            map: self.run.reached.1,
            commercial: self.w.commercial,
            maps_cleared: self.run.maps_cleared,
            kills: self.run.kills,
            total_kills: self.run.tk,
            items: self.run.items,
            total_items: self.run.ti,
            secrets: self.run.secrets,
            total_secrets: self.run.ts,
            time_tics: self.run.time,
            cheats_used: self.run.cheats || self.w.cheat_used,
            clock: self.summary_clock,
            next_seed: next_seed(self.summary_seed),
        }
    }

    // ----------------------------------------------------------------- title loop (§7)
    fn do_advance_demo(&mut self) {
        let cp = self.w.consoleplayer;
        self.w.players[cp].playerstate = PST_LIVE;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.pending = None;
        let ult = self.w.version >= Version::Ultimate && self.w.version != Version::Hacx && !self.w.commercial;
        self.demosequence = (self.demosequence + 1) % if ult { 7 } else { 6 };
        let com = self.w.commercial;
        let mut page = |g: &mut Game, name: &'static str, tics: i32, music: Option<&str>| {
            g.phase = Phase::Title;
            g.pagename = name;
            g.pagetic = tics;
            if let (Some(m), Some(s)) = (music, g.snd.as_mut()) {
                s.play_music(m, false);
            }
        };
        match self.demosequence {
            0 => page(self, "TITLEPIC", if com { 35 * 11 } else { 170 }, Some(if com { "dm2ttl" } else { "intro" })),
            1 => self.pending = Some(Pending::PlayDemo("DEMO1".into())),
            2 => page(self, "CREDIT", 200, None),
            3 => self.pending = Some(Pending::PlayDemo("DEMO2".into())),
            4 => {
                if com {
                    page(self, "TITLEPIC", 35 * 11, Some("dm2ttl"))
                } else {
                    page(self, if ult { "CREDIT" } else { "HELP2" }, 200, None)
                }
            }
            5 => self.pending = Some(Pending::PlayDemo("DEMO3".into())),
            _ => self.pending = Some(Pending::PlayDemo("DEMO4".into())),
        }
    }

    // ----------------------------------------------------------------- recordings (chapter 12)
    fn do_play_demo(&mut self, name: &str) {
        let data = if let Some(n) = self.wad.check_num(name) {
            self.wad.lump(n).to_vec()
        } else {
            crate::fatal(&format!("W_GetNumForName: {} not found!", name))
        };
        if data.is_empty() {
            crate::fatal("demo is empty");
        }
        let version = data[0];
        let hdr = match version {
            109 => 13,
            150 => 17,
            v => crate::fatal(&format!("Demo is from a different game version!\n(read {}, should be 109 or 150)", v)),
        };
        if data.len() < hdr {
            crate::fatal("demo header too short");
        }
        let skill = data[1] as i32;
        let episode = data[2] as i32;
        let map = data[3] as i32;
        self.w.deathmatch = data[4] as i32;
        self.respawnparm = data[5] != 0;
        self.fastparm = data[6] != 0;
        self.nomonsters = data[7] != 0;
        self.w.consoleplayer = (data[8] & 3) as usize;
        for i in 0..4 {
            self.w.playeringame[i] = data[9 + i] != 0;
        }
        self.w.netgame = self.w.playeringame[1] || self.opts.solo_net;
        if version == 150 {
            self.seed = u32::from_le_bytes([data[13], data[14], data[15], data[16]]);
        }
        self.run = RunNums::default();
        self.classic_demo = version == 109;
        self.init_new(skill, episode, map);
        self.w.demoplayback = true;
        self.usergame = false;
        self.demoplay = Some(DemoPlay { data, pos: hdr, version });
    }


    /// Returns false at the end marker (and handles the end).
    fn read_demo_cmd(&mut self, c: &mut TicCmd) -> bool {
        let d = self.demoplay.as_mut().unwrap();
        if d.pos >= d.data.len() || d.data[d.pos] == 0x80 {
            self.end_playback();
            return false;
        }
        let b = |i: usize| d.data.get(d.pos + i).copied().unwrap_or(0);
        c.forwardmove = b(0) as i8;
        c.sidemove = b(1) as i8;
        c.angleturn = ((b(2) as u16) << 8) as i16;
        c.buttons = b(3);
        d.pos += 4;
        true
    }

    fn end_playback(&mut self) {
        self.demoplay = None;
        self.classic_demo = false;
        if self.singledemo {
            self.quit = true;
            return;
        }
        self.w.demoplayback = false;
        self.w.netgame = false;
        self.w.deathmatch = 0;
        for i in 1..4 {
            self.w.playeringame[i] = false;
        }
        self.respawnparm = false;
        self.fastparm = false;
        self.nomonsters = false;
        self.w.consoleplayer = 0;
        self.advancedemo = true;
    }

    pub fn begin_recording(&mut self, name: &str) {
        let mut buf = Vec::new();
        let w = &self.w;
        buf.push(150u8);
        buf.push(w.gameskill as u8);
        buf.push(w.gameepisode as u8);
        buf.push(w.gamemap as u8);
        buf.push(w.deathmatch as u8);
        buf.push(self.respawnparm as u8);
        buf.push(self.fastparm as u8);
        buf.push(self.nomonsters as u8);
        buf.push(w.consoleplayer as u8);
        for i in 0..4 {
            buf.push(w.playeringame[i] as u8);
        }
        buf.extend_from_slice(&self.seed.to_le_bytes());
        let fname = if name.to_lowercase().ends_with(".lmp") { name.to_string() } else { format!("{}.lmp", name) };
        let limit = self.opts.maxdemo.map(|k| k * 1024).unwrap_or(131072);
        self.demorec = Some(DemoRec { name: fname, buf, limit });
    }

    fn write_demo_cmd(&mut self, c: &mut TicCmd) {
        let q = self.input.gamekeydown[b'q' as usize];
        let r = self.demorec.as_mut().unwrap();
        if q || r.buf.len() + 16 > r.limit || c.forwardmove == -128 {
            self.finish_recording();
            self.quit = true;
            return;
        }
        r.buf.push(c.forwardmove as u8);
        r.buf.push(c.sidemove as u8);
        r.buf.push(((c.angleturn as u16) >> 8) as u8);
        r.buf.push(c.buttons);
        c.angleturn = (((c.angleturn as u16) >> 8) << 8) as i16;
    }

    pub fn finish_recording(&mut self) {
        if let Some(mut r) = self.demorec.take() {
            r.buf.push(0x80);
            if std::fs::write(&r.name, &r.buf).is_err() {
                eprintln!("can't write {}", r.name);
            }
            println!("Demo {} recorded", r.name);
        }
    }

    // ----------------------------------------------------------------- menu actions
    pub fn menu_ctx_roguelike(&self) -> bool {
        !(self.w.deathmatch != 0 || self.demoplay.as_ref().map(|d| d.version == 109).unwrap_or(false))
    }

    pub fn apply_menu_actions(&mut self) {
        for a in self.menu.take_actions() {
            use ui::menu::MenuAction as A;
            match a {
                A::NewGame { skill, episode, seed } => {
                    self.pending = Some(Pending::NewGame { skill, episode, map: 1, seed, keep_mark: false })
                }
                A::EndGame => {
                    self.demoplay = None;
                    self.w.demoplayback = false;
                    self.demosequence = -1;
                    self.advancedemo = true;
                    self.phase = Phase::Title;
                }
                A::Quit { .. } => self.quit = true,
                A::Message { text, priority } => {
                    let cp = self.w.consoleplayer;
                    if priority {
                        self.hud.post_priority(&mut self.w.players[cp], text);
                    } else {
                        self.w.players[cp].message = Some(text);
                    }
                }
                A::SetViewSize => {
                    self.disp.renderer.set_view_size(self.settings.screenblocks, self.settings.detail);
                }
                A::SfxVolume(v) => {
                    if let Some(s) = self.snd.as_mut() {
                        s.set_sfx_volume(v)
                    }
                }
                A::MusicVolume(v) => {
                    if let Some(s) = self.snd.as_mut() {
                        s.set_music_volume(v)
                    }
                }
                A::Gamma(_) => self.disp.gamma_changed = true,
                A::LoadGame(_) | A::SaveGame { .. } => {}
            }
        }
    }

    /// Feeds one input report through menu, cheats, automap, finale and player controls (§2.2).
    pub fn responder(&mut self, ev: Event, realtime: i32) {
        // menu
        let read_slots = || -> [ui::menu::SaveSlot; 6] { Default::default() };
        let ctx = ui::menu::MenuCtx {
            game: self.gid,
            wad: &self.wad,
            info: &self.w.info,
            gametic: self.w.gametic,
            time: realtime,
            in_level: self.phase == Phase::Level,
            usergame: self.usergame,
            netgame: self.w.netgame,
            demoplayback: self.demoplay.is_some(),
            automap_open: self.automap.is_open(),
            chat_open: false,
            roguelike: self.menu_ctx_roguelike(),
            suggested_seed: self.suggested_seed,
            joyb_fire: self.input.cfg.joyb_fire,
            joyb_use: self.input.cfg.joyb_use,
            read_slots: &read_slots,
        };
        let mut host = Host { rng: &mut self.w.rng, snd: self.snd.as_mut() };
        let eaten = self.menu.responder(&ev, &ctx, &mut self.settings, &mut host);
        self.apply_menu_actions();
        if eaten {
            return;
        }
        if self.phase == Phase::Level {
            if let Event::KeyDown(k) = ev {
                if k == self.input.cfg.key_spy && (self.w.deathmatch == 0 || self.singledemo) {
                    let mut d = self.w.displayplayer;
                    loop {
                        d = (d + 1) % 4;
                        if self.w.playeringame[d] || d == self.w.consoleplayer {
                            break;
                        }
                    }
                    self.w.displayplayer = d;
                    return;
                }
            }
        }
        if (self.phase == Phase::Title || (self.demoplay.is_some() && !self.singledemo)) && self.pending.is_none() && !self.singledemo {
            let open = match ev {
                Event::KeyDown(_) => true,
                Event::Mouse { buttons, .. } | Event::Joystick { buttons, .. } => buttons != 0,
                _ => false,
            };
            if open {
                self.menu.open();
            }
            return;
        }
        if self.phase == Phase::Level {
            if self.hud.responder(&ev) {
                return;
            }
            if let Event::KeyDown(k) = ev {
                self.cheat_key(k);
            }
            match self.automap.responder(&ev, &mut self.w) {
                ui::automap::AmResponse::NotEaten => {}
                ui::automap::AmResponse::Opened { feed_cheat_zero } => {
                    self.disp.force_stbar = true;
                    if feed_cheat_zero {
                        self.cheat_key(0);
                    }
                    return;
                }
                ui::automap::AmResponse::Closed => {
                    self.cheat_key(0);
                    self.disp.border_refresh = 3;
                    return;
                }
                ui::automap::AmResponse::Eaten => return,
            }
        }
        if self.phase == Phase::Finale {
            let mut host = Host { rng: &mut self.w.rng, snd: self.snd.as_mut() };
            if self.finale.responder(&ev, &self.w.info, &mut host) {
                return;
            }
        }
        self.input.control_event(&ev, self.settings.mouse_sensitivity);
    }
}

pub fn load_things(wad: &Wad, mapname: &str) -> Vec<MapThing> {
    let base = wad.get_num(mapname);
    let d = wad.lump(base + 1);
    d.chunks_exact(10)
        .map(|c| MapThing {
            x: i16::from_le_bytes([c[0], c[1]]),
            y: i16::from_le_bytes([c[2], c[3]]),
            angle: i16::from_le_bytes([c[4], c[5]]),
            ty: i16::from_le_bytes([c[6], c[7]]),
            options: i16::from_le_bytes([c[8], c[9]]),
        })
        .collect()
}

pub fn par_time(commercial: bool, ep: i32, map: i32) -> i32 {
    const D1: [[i32; 9]; 3] = [[30, 75, 120, 90, 165, 180, 180, 30, 165], [90, 90, 90, 120, 90, 360, 240, 30, 170], [90, 45, 90, 150, 90, 90, 165, 30, 135]];
    const D2: [i32; 32] = [
        30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30,
    ];
    if commercial {
        if map == 33 {
            return -168538955;
        }
        return D2.get((map - 1).max(0) as usize).copied().unwrap_or(0) * 35;
    }
    if ep == 4 {
        return D2.get(map as usize).copied().unwrap_or(0) * 35;
    }
    if (1..=3).contains(&ep) && (1..=9).contains(&map) {
        return D1[ep as usize - 1][map as usize - 1] * 35;
    }
    0
}

/// G_CheckSpot (chapter 04 §7.2 / §7.3).
pub fn check_spot(w: &mut World, p: usize, mt_: &MapThing) -> bool {
    let x = (mt_.x as i32) << FRACBITS;
    let y = (mt_.y as i32) << FRACBITS;
    let Some(old) = w.players[p].mo else {
        for i in 0..p {
            if !w.playeringame[i] {
                continue;
            }
            if let Some(m) = w.players[i].mo {
                if w.mo(m).x == x && w.mo(m).y == y {
                    return false;
                }
            }
        }
        return true;
    };
    if !w.check_position(old, x, y) {
        return false;
    }
    if w.bodyqueslot >= 32 {
        let b = w.bodyque[w.bodyqueslot % 32];
        w.remove_mobj(b);
    }
    if w.bodyque.len() < 32 {
        w.bodyque.push(old);
    } else {
        let i = w.bodyqueslot % 32;
        w.bodyque[i] = old;
    }
    w.bodyqueslot += 1;
    const SHIFT: [(i32, i32); 8] = [(1310700, 500), (926460, 927160), (-500, 1310700), (-927160, 926460), (500, 876761216), (1311720, -1309700), (500, 500), (927160, 1311720)];
    let (dx, dy) = SHIFT[((mt_.angle as i32 / 45) & 7) as usize];
    let sec = w.sector_at(x, y);
    let fz = w.level.sectors[sec].floorheight;
    let fog = w.spawn_mobj(x.wrapping_add(dx), y.wrapping_add(dy), fz, mt::TFOG);
    let cp = w.consoleplayer;
    if w.players[cp].viewz != 1 {
        w.start_sound(SoundOrigin::Mobj(fog), crate::play::map::sfx::TELEPT);
    }
    true
}

pub fn deathmatch_spawn_player(w: &mut World, p: usize, loading: bool) {
    let n = w.deathmatchstarts.len();
    if n < 4 {
        crate::fatal(&format!("Only {} deathmatch spots, 4 required", n));
    }
    for _ in 0..20 {
        let i = (w.p_random() as usize) % n;
        let s = w.deathmatchstarts[i];
        if check_spot(w, p, &s) {
            let mut s2 = s;
            s2.ty = p as i16 + 1;
            w.deathmatchstarts[i].ty = p as i16 + 1;
            w.spawn_player(&s2);
            return;
        }
    }
    if w.playerstart_seen[p] {
        let s = w.playerstarts[p];
        w.spawn_player(&s);
    } else if loading {
        crate::fatal("no player start");
    }
}
