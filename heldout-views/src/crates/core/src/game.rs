//! Chapter 01: start, tics, commands, game flow. Chapter 17 §17.1 and the controls of §17.4.
use crate::math::*;
use crate::settings::*;
use crate::sound::SndCmd;
use crate::tables::*;
use crate::wad::Wad;
use crate::*;

/// Where files are read and written; the game itself knows no folders.
pub trait Storage {
    fn read(&mut self, name: &str) -> Option<Vec<u8>>;
    fn write(&mut self, name: &str, data: &[u8]);
}
pub struct NoStorage;
impl Storage for NoStorage {
    fn read(&mut self, _: &str) -> Option<Vec<u8>> { None }
    fn write(&mut self, _: &str, _: &[u8]) {}
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Down(i32),
    Up(i32),
    /// buttons down, movement to the right, movement forward
    Mouse { buttons: u32, dx: i32, dy: i32 },
    /// the window is to be closed
    Close,
}
#[derive(Default, Clone, Copy)]
struct Click { pos: bool, time: i32, count: i32 }

/// What the pointer of views 2 and 3 is on, worked out by the renderer for each picture.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Aim { Nothing, Object(Id), /// relative to the body's center
 Point(i32, i32) }

pub struct Input {
    pub keys: [bool; 256],
    pub mouse: u32,
    pub mousex: i32,
    pub mousey: i32,
    turnheld: i32,
    clicks: [Click; 2],
    pub send_pause: bool,
    pub send_save: bool,
    next_weapon: i32,
    carry: i16,
    /// local commands that are still waiting
    pub cmds: std::collections::VecDeque<Cmd>,
    /// aiming with the mouse (§17.4): pointer on the screen of 640 × 400, time since the last movement
    pub mouse_aim: bool,
    pub pointer: (i32, i32),
    pub aim: Aim,
    idle: i32,
}
impl Default for Input {
    fn default() -> Self {
        Input { keys: [false; 256], mouse: 0, mousex: 0, mousey: 0, turnheld: 0, clicks: [Click::default(); 2], send_pause: false, send_save: false, next_weapon: 0,
            carry: 0, cmds: Default::default(), mouse_aim: false, pointer: (320, 100), aim: Aim::Nothing, idle: 0 }
    }
}
#[derive(Default)]
pub struct Title { pub step: i32, pub tics: i32, pub page: &'static str, pub advance: bool, pub running: bool }

impl Temp {
    fn new() -> Temp {
        Temp { thing: NIL, flags: 0, x: 0, y: 0, bbox: [0; 4], floorz: 0, ceilingz: 0, dropoffz: 0, ceilingline: -1, spechit: Vec::new(), numspec: 0, floatok: false,
            opentop: 0, openbottom: 0, openrange: 0, lowfloor: 0, attackrange: 0, linetarget: NIL, bulletslope: 0, squeezing: false, crush: false, nofit: false,
            shooter: NIL, shootz: 0, aimslope: 0, topslope: 0, bottomslope: 0, damage: 0, bestfrac: 0, bestline: -1, slidemo: NIL, trace: [0; 4], onground: false, sight12: false, blocked: false }
    }
}

impl Game {
    /// Chapter 01 §1.3 and chapter 16: `file` is the name of the game file. The patch is applied; added files come after this, then `load_resources`.
    pub fn new(file: &str, wad: Wad, opt: Options, set: Settings, store: Box<dyn Storage>) -> Game {
        let base = file.rsplit(['/', '\\']).next().unwrap_or(file).to_ascii_lowercase();
        let mut kind = match base.as_str() {
            "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => Kind::Doom2,
            "plutonia.wad" => Kind::Plutonia,
            "tnt.wad" => Kind::Tnt,
            "doom.wad" | "doom1.wad" | "freedoom1.wad" => Kind::Doom,
            "chex.wad" => Kind::Chex,
            "hacx.wad" => Kind::Hacx,
            _ => match wad.lumps.iter().find_map(|l| match &l.name { b"MAP01\0\0\0" => Some(Kind::Doom2), b"E1M1\0\0\0\0" => Some(Kind::Doom), _ => None }) {
                Some(k) => k,
                None => fatal("Unknown or invalid IWAD file."),
            },
        };
        let has = |n: &str| wad.find(n).is_some_and(|i| i > 0);
        let mut edition = match kind {
            Kind::Doom | Kind::Chex => if has("E4M1") { Edition::Retail } else if has("E3M1") { Edition::Registered } else { Edition::Shareware },
            _ => {
                if let Some(p) = &opt.pack {
                    kind = match p.to_ascii_lowercase().as_str() { "doom2" => Kind::Doom2, "tnt" => Kind::Tnt, "plutonia" => Kind::Plutonia, _ => fatal(format!("Unknown mission pack {p}")) };
                }
                Edition::Commercial
            }
        };
        let version = if let Some(v) = &opt.gameversion {
            match Version::NAMES.iter().find(|n| n.0 == v) {
                Some(n) => n.1,
                None => fatal(format!("Unknown game version '{v}'. Known: {}", Version::NAMES.map(|n| n.0).join(", "))),
            }
        } else {
            match kind {
                Kind::Chex => Version::Chex,
                Kind::Hacx => Version::Hacx,
                Kind::Tnt | Kind::Plutonia => Version::Final,
                Kind::Doom if edition == Edition::Retail => Version::Ultimate,
                _ => ["DEMO1", "DEMO2", "DEMO3"].iter().filter_map(|d| wad.find(d).filter(|&i| i > 0)).find_map(|i| match wad.data(i).first() {
                    Some(0..=4) => Some(Version::V12),
                    Some(106) => Some(Version::V1666),
                    Some(107) => Some(Version::V17),
                    Some(108) => Some(Version::V18),
                    Some(109) => Some(Version::V19),
                    _ => None,
                }).unwrap_or(Version::V19),
            }
        };
        let mut opt = opt;
        if version < Version::V15 && opt.deathmatch == 2 {
            opt.deathmatch = 1;
        }
        if version < Version::Ultimate && edition == Edition::Retail {
            edition = Edition::Registered;
        }
        if version < Version::Final && matches!(kind, Kind::Tnt | Kind::Plutonia) {
            kind = Kind::Doom2;
        }
        let view = opt.view.clamp(0, 3);
        let mut g = Game {
            wad, res: Default::default(), states: STATES.to_vec(), info: THINGS.to_vec(), weapons: WEAPONS.to_vec(),
            texts: TEXTS.iter().map(|t| (t.0, t.1.to_string())).collect(),
            cheatcodes: std::array::from_fn(|i| crate::cheat::CODES[i].1.as_bytes().to_vec()),
            backgrounds: Default::default(),
            version, edition, kind, dehacked_fist_ammo: None, rnd: 0, mrnd: 0,
            skill: 0, episode: 1, map: 1, respawnmonsters: false, netgame: opt.solonet, deathmatch: opt.deathmatch,
            players: Default::default(), ingame: [true, false, false, false], localplayer: 0, viewplayer: 0, gametic: 0, leveltime: 0,
            phase: Phase::Title, pending: Pending::None, paused: false, usergame: false, totalkills: 0, totalitems: 0, totalsecret: 0,
            new_game: (2, 1, 1), secretexit: false, next_map: 1, sky: 0, turbodetected: [false; 4], save_slot: 0, save_desc: String::new(),
            screenshot_wanted: false, quit: false, quit_msg: String::new(), brain_easy: 0, level_starts: 0, teleports: [0; 4], wipe: false, hides_view: false,
            full_bar: 0, pal_shown: 0, pal_number: -1, player_at_start: 0, store,
            demo: Default::default(), input: Default::default(), set, view, zoom: 1, title: Default::default(),
            verts: vec![], segs: vec![], ssecs: vec![], nodes: vec![], lines: vec![], sides: vec![], sectors: vec![], seclines: vec![], reject: vec![],
            blockmap: vec![], bmorgx: 0, bmorgy: 0, bmw: 0, bmh: 0, blocklinks: vec![], obj: Default::default(), movers: vec![], turns: vec![], valid: 0,
            tm: Temp::new(), icept: vec![], playerstarts: [MapThing::default(); 4], startseen: [false; 4], dmstarts: vec![], bodyque: vec![], bodyqueslot: 0,
            respawnque: Default::default(), buttons: Default::default(), ceilings: [None; 30], lifts: [None; 30], scrollers: vec![], leveltimer: None,
            braintargets: vec![], braintarget: 0, textrans: vec![], flattrans: vec![], snd: Default::default(), st: Default::default(), hu: Default::default(),
            am: Default::default(), menu: Default::default(), wi: Default::default(), fin: Default::default(), cheat: Default::default(), opt,
        };
        if !g.opt.nodeh {
            let d = g.wad.find("DEHACKED").map(|i| g.wad.data(i).to_vec());
            if g.wad.find("FREEDOOM").is_some() {
                if let Some(d) = &d {
                    g.apply_patch(d);
                }
            }
            if g.kind == Kind::Hacx {
                match &d { Some(d) => g.apply_patch(d), None => fatal("Hacx needs its DEHACKED lump") }
            }
            if matches!(version, Version::Chex | Version::V12) {
                let n = if version == Version::Chex { "chex.deh" } else { "doom12.deh" };
                match g.store.read(n) { Some(d) => g.apply_patch(&d), None => fatal(format!("this version needs the patch file {n}")) }
            }
        }
        g
    }
    pub fn load_resources(&mut self) {
        let n = match self.edition { Edition::Shareware => 1, Edition::Commercial => 3, _ => 2 };
        self.res = crate::res::Res::load(&self.wad, n);
        self.textrans = (0..self.res.textures.len() as i32).collect();
        self.flattrans = (0..self.res.num_flats).collect();
        self.set_channels();
    }
    /// Checks of chapter 01 §1.4 for added files.
    pub fn check_added(&self) {
        if self.wad.find("FREEDOOM").is_some() {
            return;
        }
        if self.edition == Edition::Shareware {
            fatal("You cannot -file with the shareware version. Register!");
        }
        if self.edition == Edition::Registered {
            let maps = (1..=9).flat_map(|m| [format!("E2M{m}"), format!("E3M{m}")]).filter(|m| m != "E3M2");
            let rest = ["DPHOOF", "BFGGA0", "HEADA1", "CYBRA1", "SPIDA1D1"].map(String::from);
            if maps.chain(rest).any(|n| self.wad.find(&n).is_none()) {
                fatal("This is not the registered version.");
            }
        }
    }

    // ---- §7 ----
    pub fn start_title(&mut self) {
        self.title.step = -1;
        self.title.running = true;
        self.title.advance = true;
    }
    fn title_step(&mut self) {
        self.players[self.localplayer].life = 0;
        self.title.advance = false;
        self.usergame = false;
        self.paused = false;
        self.pending = Pending::None;
        let steps = if matches!(self.version, Version::Ultimate | Version::Final) { 7 } else { 6 };
        self.title.step = (self.title.step + 1) % steps;
        let d2 = self.doom2();
        let mut page = |p: &'static str, t: i32| {
            self.phase = Phase::Title;
            self.title.page = p;
            self.title.tics = t;
        };
        match self.title.step {
            0 => {
                page("TITLEPIC", if d2 { 385 } else { 170 });
                self.music(if d2 { MUS_DM2TTL } else { MUS_INTRO }, false);
            }
            2 => page("CREDIT", 200),
            4 => {
                if d2 {
                    page("TITLEPIC", 385);
                    self.music(MUS_DM2TTL, false);
                } else {
                    page(if self.version >= Version::Ultimate { "CREDIT" } else { "HELP2" }, 200);
                }
            }
            n => {
                self.demo.name = ["DEMO1", "DEMO2", "DEMO3", "DEMO4"][(n / 2) as usize].into();
                self.pending = Pending::PlayDemo;
            }
        }
    }

    // ---- §3.1 ----
    /// Runs one tic. False if it doesn't count: a recording ended the program in it.
    pub fn tic(&mut self) -> bool {
        if self.title.advance {
            self.title_step();
        }
        for i in 0..4 {
            if self.ingame[i] && self.players[i].life == 2 {
                if self.netgame { self.net_reborn(i) } else { self.pending = Pending::Reload }
            }
        }
        while self.pending != Pending::None {
            match self.pending.clone() {
                Pending::None => {}
                Pending::Reload => self.start_level(),
                Pending::NewGame => self.do_new_game(),
                Pending::Load(slot) => self.do_load(slot),
                Pending::Save => self.do_save(),
                Pending::PlayDemo => self.do_play_demo(),
                Pending::Completed => self.level_completed(),
                Pending::Victory => self.start_finale(),
                Pending::WorldDone => {
                    self.map = self.next_map;
                    self.start_level();
                    self.hides_view = false;
                }
                Pending::Screenshot => {
                    self.screenshot_wanted = true;
                    self.pending = Pending::None;
                    self.say(self.localplayer, "screenshot");
                }
            }
        }
        let local = self.input.cmds.pop_front().unwrap_or_default();
        for i in 0..4 {
            if !self.ingame[i] {
                continue;
            }
            if i == self.localplayer || !self.demo.playing {
                self.players[i].cmd = local;
            }
            if self.demo.playing && !self.read_demo_cmd(i) {
                return false;
            }
            if self.demo.recording && !self.write_demo_cmd(i) {
                return false;
            }
            if self.players[i].cmd.forward > 50 {
                self.turbodetected[i] = true;
            }
            if self.gametic & 31 == 0 && (self.gametic >> 5) & 3 == i as i32 && self.turbodetected[i] {
                let t = self.text("turbo").replacen("%s", ["Green: ", "Indigo: ", "Brown: ", "Red: "][i], 1);
                self.players[self.localplayer].message = Some(t);
                self.turbodetected[i] = false;
            }
        }
        for i in 0..4 {
            let b = self.players[i].cmd.buttons;
            if self.ingame[i] && b & BT_SPECIAL != 0 {
                match b & 3 {
                    1 => {
                        self.paused = !self.paused;
                        let p = self.paused;
                        self.pause_music(p);
                    }
                    2 => {
                        if self.save_desc.is_empty() {
                            self.save_desc = self.text("save name in network game");
                        }
                        self.save_slot = (b as i32 & 28) >> 2;
                        self.pending = Pending::Save;
                    }
                    _ => {}
                }
            }
        }
        match self.phase {
            Phase::Level => {
                self.level_tic();
                self.st_tick();
                self.am_tick();
                self.hu_tick();
            }
            Phase::Intermission => self.wi_tick(),
            Phase::Finale => self.finale_tick(),
            Phase::Title => {
                self.title.tics -= 1;
                if self.title.tics < 0 {
                    self.title.advance = true;
                }
            }
        }
        self.gametic = self.gametic.wrapping_add(1);
        true
    }
    fn pause_music(&mut self, p: bool) {
        if self.snd.wanted {
            self.snd.cmds.push(SndCmd::Pause(p));
        }
    }
    fn level_tic(&mut self) {
        if self.paused || (!self.netgame && self.menu.active && !self.demo.playing && self.players[self.localplayer].viewz != 1) {
            return;
        }
        for i in 0..4 {
            if self.ingame[i] {
                self.player_tic(i);
            }
        }
        // Objects and movers in order of creation; new ones are added at the end and still get their turn.
        let mut k = 0;
        while k < self.turns.len() {
            match self.turns[k] {
                Turn::Obj(o) => {
                    if !self.obj[o].removed {
                        self.object_turn(o);
                    }
                }
                Turn::Mover(m) => {
                    if !self.movers[m as usize].removed {
                        self.mover_turn(m);
                    }
                }
            }
            k += 1;
        }
        if self.turns.len() > 256 && self.leveltime & 63 == 0 {
            let (obj, mov) = (&self.obj, &self.movers);
            self.turns.retain(|t| match *t { Turn::Obj(o) => !obj[o].removed, Turn::Mover(m) => !mov[m as usize].removed });
        }
        self.update_specials();
        self.respawn_items();
        self.leveltime = self.leveltime.wrapping_add(1);
    }

    // ---- §4 ----
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        if self.paused {
            self.paused = false;
            self.pause_music(false);
        }
        let skill = skill.min(4);
        let mut e = episode;
        if self.version >= Version::Ultimate {
            if e == 0 {
                e = 4;
            }
        } else {
            e = e.clamp(1, 3);
        }
        if self.edition == Edition::Shareware {
            e = e.min(1);
        }
        let mut m = map.max(1);
        if !self.doom2() {
            m = m.min(9);
        }
        self.rnd = 0;
        self.mrnd = 0;
        self.respawnmonsters = skill == 4 || self.opt.respawn;
        let missiles = [MT_BARON_SHOT, MT_CACODEMON_SHOT, MT_IMP_SHOT];
        if self.opt.fast || (skill == 4 && self.skill != 4) {
            for s in 477..=489 {
                self.states[s].tics >>= 1;
            }
            for t in missiles {
                self.info[t as usize].speed = 20 * U;
            }
        } else if skill != 4 && self.skill == 4 {
            for s in 477..=489 {
                self.states[s].tics <<= 1;
            }
            for (t, v) in missiles.into_iter().zip([15, 10, 10]) {
                self.info[t as usize].speed = v * U;
            }
        }
        for p in self.players.iter_mut() {
            p.life = 2;
        }
        self.usergame = true;
        self.demo.playing = false;
        self.title.running = false;
        self.am.active = false;
        self.hides_view = false;
        self.skill = skill;
        self.episode = e;
        self.map = m;
        let name = if self.doom2() { if m < 12 { "SKY1" } else if m < 21 { "SKY2" } else { "SKY3" } } else { ["SKY1", "SKY2", "SKY3", "SKY4"].get((e - 1) as usize).copied().unwrap_or("SKY1") };
        self.sky = self.res.texture(name.as_bytes());
        self.start_level();
    }
    pub fn start_level(&mut self) {
        if self.doom2() && matches!(self.version, Version::Final2 | Version::Chex) {
            self.sky = self.res.texture(if self.map < 12 { b"SKY1" } else if self.map < 21 { b"SKY2" } else { b"SKY3" });
        }
        self.phase = Phase::Level;
        self.wipe = true;
        self.turbodetected = [false; 4];
        for i in 0..4 {
            if self.ingame[i] && self.players[i].life == 1 {
                self.players[i].life = 2;
            }
            self.players[i].frags = [0; 4];
        }
        self.setup_level();
        self.viewplayer = self.localplayer;
        self.pending = Pending::None;
        let inp = &mut self.input;
        inp.keys = [false; 256];
        inp.mouse = 0;
        inp.mousex = 0;
        inp.mousey = 0;
        inp.send_pause = false;
        inp.send_save = false;
        self.paused = false;
    }
    fn do_new_game(&mut self) {
        self.demo.playing = false;
        self.netgame = false;
        self.deathmatch = 0;
        for i in 1..4 {
            self.ingame[i] = false;
        }
        self.opt.respawn = false;
        self.opt.fast = false;
        self.opt.nomonsters = false;
        self.localplayer = 0;
        let (s, e, m) = self.new_game;
        self.init_new(s, e, m);
        self.pending = Pending::None;
    }
    // ---- §6 ----
    fn level_completed(&mut self) {
        self.pending = Pending::None;
        for i in 0..4 {
            if self.ingame[i] {
                let p = &mut self.players[i];
                p.powers = [0; 6];
                p.keys = [false; 6];
                p.extralight = 0;
                p.fixedcolormap = 0;
                p.damagecount = 0;
                p.bonuscount = 0;
                let m = p.mo;
                if self.obj.valid(m) {
                    self.obj[m].flags &= !MF_SHADOWED;
                }
            }
        }
        if self.am.active {
            self.am_stop();
        }
        let d2 = self.doom2();
        if !d2 {
            if self.map == 8 || self.version == Version::Chex && self.map == 5 {
                self.pending = Pending::Victory;
                return;
            }
            if self.map == 9 {
                for p in self.players.iter_mut() {
                    p.didsecret = true;
                }
            }
        }
        let last = self.map;
        if d2 {
            match (self.secretexit, last) {
                (true, 15) => self.next_map = 31,
                (true, 31) => self.next_map = 32,
                (true, _) => {}
                (false, 31 | 32) => self.next_map = 16,
                (false, _) => self.next_map = last + 1,
            }
        } else if self.secretexit {
            self.next_map = 9;
        } else if last == 9 {
            match self.episode { 1 => self.next_map = 4, 2 => self.next_map = 6, 3 => self.next_map = 7, 4 => self.next_map = 3, _ => {} }
        } else {
            self.next_map = last + 1;
        }
        const PARS: [[i32; 9]; 3] = [[30, 75, 120, 90, 165, 180, 180, 30, 165], [90, 90, 90, 120, 90, 360, 240, 30, 170], [90, 45, 90, 150, 90, 90, 165, 30, 135]];
        const CPARS: [i32; 32] = [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30];
        let par = if d2 {
            CPARS.get(last as usize - 1).map_or(-168538955, |p| p * 35)
        } else if self.version == Version::Chex && (1..=5).contains(&last) {
            [120, 360, 480, 200, 360][last as usize - 1] * 35
        } else if (1..=3).contains(&self.episode) {
            PARS[self.episode as usize - 1][last as usize - 1] * 35
        } else {
            CPARS[last as usize] * 35
        };
        self.phase = Phase::Intermission;
        self.hides_view = true;
        self.wi_start(last, par);
    }
    /// §6.4: the intermission has ended.
    pub(crate) fn world_done(&mut self) {
        self.pending = Pending::WorldDone;
        if self.secretexit {
            self.players[self.localplayer].didsecret = true;
        }
        if self.doom2() && (matches!(self.map, 6 | 11 | 20 | 30) || matches!(self.map, 15 | 31) && self.secretexit) {
            self.start_finale();
        }
    }
    /// §5.1 of chapter 10 without a game: back to the title loop.
    pub(crate) fn end_game(&mut self) {
        self.demo.playing = false;
        self.start_title();
    }

    // ---- §2.2 ----
    pub fn event(&mut self, ev: Event) {
        if self.doom2() && self.wad.find("MAP01").is_none() {
            return;
        }
        if self.view_key(&ev) || self.menu_responder(&ev) {
            return;
        }
        let spy = self.set.key_spy;
        if self.phase == Phase::Level && matches!(ev, Event::Down(k) if k == spy) && (self.demo.single || self.deathmatch == 0) {
            loop {
                self.viewplayer = (self.viewplayer + 1) & 3;
                if self.ingame[self.viewplayer] || self.viewplayer == self.localplayer {
                    break;
                }
            }
            return;
        }
        if self.pending == Pending::None && (!self.demo.single || self.demo.timed) && (self.demo.playing || self.phase == Phase::Title) {
            if matches!(ev, Event::Down(_)) || matches!(ev, Event::Mouse { buttons, .. } if buttons != 0) {
                self.open_menu();
            }
            return;
        }
        if self.phase == Phase::Level {
            if self.hu_responder(&ev) {
                return;
            }
            if let Event::Down(k) = ev {
                self.cheat_responder(k);
            }
            if self.am_responder(&ev) {
                return;
            }
        }
        if self.phase == Phase::Finale && self.finale_responder(&ev) {
            return;
        }
        match ev {
            Event::Down(k) => {
                if k == self.set.key_pause {
                    self.input.send_pause = true;
                } else if k != 0 && k == self.set.key_prevweapon {
                    self.input.next_weapon = -1;
                } else if k != 0 && k == self.set.key_nextweapon {
                    self.input.next_weapon = 1;
                } else {
                    self.input.keys[(k & 255) as usize] = true;
                }
                if k == self.set.key_fire && self.input.idle >= 70 {
                    self.input.mouse_aim = false;
                }
            }
            Event::Up(k) => self.input.keys[(k & 255) as usize] = false,
            Event::Mouse { buttons, dx, dy } => {
                let s = self.set.mouse_sensitivity + 5;
                let new = buttons & !self.input.mouse;
                self.input.mouse = buttons;
                self.input.mousex = dx * s / 10;
                self.input.mousey = dy * s / 10;
                if new & btn(self.set.mouseb_prevweapon) != 0 {
                    self.input.next_weapon = -1;
                } else if new & btn(self.set.mouseb_nextweapon) != 0 {
                    self.input.next_weapon = 1;
                }
                if self.screen_controls() && (dx != 0 || dy != 0 || buttons != 0) {
                    let p = &mut self.input.pointer;
                    p.0 = (p.0 + dx * s / 10).clamp(0, 639);
                    p.1 = (p.1 - dy * s / 10).clamp(0, 335);
                    self.input.mouse_aim = true;
                    self.input.idle = 0;
                }
            }
            Event::Close => {}
        }
    }
    /// The keys of chapter 17: Backspace, and the zoom.
    fn view_key(&mut self, ev: &Event) -> bool {
        let Event::Down(k) = *ev else { return false };
        if self.phase != Phase::Level || self.menu.active || self.hu.chat {
            return false;
        }
        if k == KEY_BACKSPACE {
            self.view = (self.view + 1) & 3;
            return true;
        }
        if self.view >= 2 && !self.am.active && (k == '-' as i32 || k == '=' as i32) {
            self.zoom = (self.zoom + if k == '=' as i32 { 1 } else { -1 }).clamp(0, 2);
            return true;
        }
        false
    }
    /// Whether movement keys mean directions on the screen (§17.4).
    pub fn screen_controls(&self) -> bool { self.view >= 2 && self.viewplayer == self.localplayer && self.phase == Phase::Level }

    // ---- §2.5 ----
    pub fn build_cmd(&mut self) {
        let mut c = Cmd::default();
        let dup = self.opt.dup.max(1);
        let turbo = |v: i32| v * self.opt.turbo / 100;
        let fwd = [turbo(25), turbo(50)];
        let side = [turbo(24), turbo(40)];
        let s = &self.set;
        let key = |k: i32| k != 0 && self.input.keys[(k & 255) as usize];
        let mouse = self.input.mouse;
        let mb = |b: i32| mouse & btn(b) != 0;
        let strafe = key(s.key_strafe) || mb(s.mouseb_strafe);
        let run = (key(s.key_speed) || mb(s.mouseb_speed) || s.joyb_speed >= 20) as usize;
        let screen = self.screen_controls();
        let (mut forward, mut sideways, mut turn) = (0i32, 0i32, 0i32);
        let mut turnheld = self.input.turnheld;
        let mut move_dir = None;
        if screen {
            turnheld = 0;
            let k = |a: i32, b: char| (key(a) || key(b as i32)) as i32;
            let up = k(s.key_up, 'w') - k(s.key_down, 's');
            let right = ((key(s.key_right) || key('d' as i32) || key(s.key_straferight)) as i32) - ((key(s.key_left) || key('a' as i32) || key(s.key_strafeleft)) as i32);
            if up != 0 || right != 0 {
                let base: u32 = if self.view == 2 && !self.am.active { ANG45 } else { ANG90 };
                let d = match (up, right) { (1, 0) => 0, (1, 1) => 7, (0, 1) => 6, (-1, 1) => 5, (-1, 0) => 4, (-1, -1) => 3, (0, -1) => 2, _ => 1 };
                move_dir = Some(base.wrapping_add(ANG45.wrapping_mul(d)));
            }
        } else {
            let right = key(s.key_right) || mb(s.mouseb_turnright);
            let left = key(s.key_left) || mb(s.mouseb_turnleft);
            turnheld = if right || left { turnheld + dup } else { 0 };
            let tv = if turnheld < 6 { 320 } else if run == 1 { 1280 } else { 640 };
            let lr = right as i32 - left as i32;
            if strafe { sideways += lr * side[run] } else { turn -= lr * tv }
            forward += (key(s.key_up) as i32 - key(s.key_down) as i32) * fwd[run];
            sideways += ((key(s.key_straferight) || mb(s.mouseb_straferight)) as i32 - (key(s.key_strafeleft) || mb(s.mouseb_strafeleft)) as i32) * side[run];
        }
        if key(s.key_fire) || mb(s.mouseb_fire) {
            c.buttons |= BT_ATTACK;
        }
        let mut clicks = self.input.clicks;
        if key(s.key_use) || mb(s.mouseb_use) {
            c.buttons |= BT_USE;
            clicks[0].count = 0;
        }
        if self.phase == Phase::Level && self.input.next_weapon != 0 {
            c.buttons |= BT_CHANGE | (self.other_weapon(self.input.next_weapon) as u8) << 3;
        } else {
            let w = [s.key_weapon1, s.key_weapon2, s.key_weapon3, s.key_weapon4, s.key_weapon5, s.key_weapon6, s.key_weapon7, s.key_weapon8];
            if let Some(i) = w.iter().position(|&k| key(k)) {
                c.buttons |= BT_CHANGE | (i as u8) << 3;
            }
        }
        if !screen {
            forward += (mb(s.mouseb_forward) as i32 - mb(s.mouseb_backward) as i32) * fwd[run];
            if s.dclick_use != 0 {
                for (k, b) in [(0, mb(s.mouseb_forward)), (1, mb(s.mouseb_strafe))] {
                    let q = &mut clicks[k];
                    if b != q.pos && q.time > 1 {
                        q.pos = b;
                        if b {
                            q.count += 1;
                        }
                        if q.count == 2 {
                            c.buttons |= BT_USE;
                            q.count = 0;
                        } else {
                            q.time = 0;
                        }
                    } else {
                        q.time += dup;
                        if q.time > 20 {
                            q.count = 0;
                            q.pos = false;
                        }
                    }
                }
            }
            forward += self.input.mousey;
            if strafe { sideways += self.input.mousex * 2 } else { turn -= self.input.mousex * 8 }
        }
        let max = fwd[1];
        let rounds = self.opt.shorttics || self.demo.recording;
        if screen {
            let (look, aiming) = self.wanted_look(move_dir, strafe);
            let body = self.local_body().map_or(0, |o| o.angle);
            let wait = self.input.cmds.iter().fold(0i32, |n, c| n.wrapping_add((c.turn as i32).wrapping_mul(dup)));
            let after = body.wrapping_add((wait as u32) << 16);
            let mut t = 0i32;
            if let Some(a) = look {
                // below 1/65536 of a turn per command nothing changes
                t = ((a.wrapping_sub(after) as i32) >> 16) / dup;
                let _ = aiming;
            }
            if rounds {
                t = (t + 128) & !255;
            }
            turn = t;
            if let Some(d) = move_dir {
                let a = after.wrapping_add((turn.wrapping_mul(dup) as u32) << 16);
                let r = d.wrapping_sub(a) as f64 * (std::f64::consts::TAU / 4294967296.0);
                let size = fwd[run] as f64;
                forward = (r.cos() * size).round() as i32;
                sideways = ((-r.sin() * size).round() as i32).clamp(-side[1], side[1]);
            }
            self.input.idle = self.input.idle.saturating_add(dup);
        }
        c.forward = forward.clamp(-max, max) as i8;
        c.side = sideways.clamp(-max, max) as i8;
        c.turn = turn as i16;
        c.chat = self.hu.dequeue();
        let inp = &mut self.input;
        inp.turnheld = turnheld;
        inp.clicks = clicks;
        inp.next_weapon = 0;
        inp.mousex = 0;
        inp.mousey = 0;
        if inp.send_pause {
            inp.send_pause = false;
            c.buttons = BT_SPECIAL | 1;
        }
        if inp.send_save {
            inp.send_save = false;
            c.buttons = BT_SPECIAL | 2 | (self.save_slot << 2) as u8;
        }
        if rounds {
            if screen {
                inp.carry = 0;
            } else {
                let want = c.turn.wrapping_add(inp.carry);
                c.turn = (want.wrapping_add(128) as u16 & 0xff00) as i16;
                inp.carry = want.wrapping_sub(c.turn);
            }
        }
        for k in 0..dup {
            let mut d = c;
            if k > 0 {
                d.chat = 0;
                if d.buttons & BT_SPECIAL != 0 {
                    d.buttons = 0;
                }
            }
            inp.cmds.push_back(d);
        }
    }
    /// The direction the player is to look in (§17.4), and whether it comes from the mouse.
    fn wanted_look(&self, move_dir: Option<u32>, strafe: bool) -> (Option<u32>, bool) {
        if self.input.mouse_aim {
            let Some(b) = self.local_body() else { return (None, true) };
            let (x, y) = match self.input.aim {
                Aim::Nothing => return (None, true),
                Aim::Object(o) if self.obj.alive(o) => (self.obj[o].x, self.obj[o].y),
                Aim::Object(_) => return (None, true),
                Aim::Point(x, y) => (b.x.wrapping_add(x), b.y.wrapping_add(y)),
            };
            let (dx, dy) = ((x as f64 - b.x as f64) / 65536.0, (y as f64 - b.y as f64) / 65536.0);
            if dx.hypot(dy) < 16.0 {
                return (None, true);
            }
            return (Some(point_to_angle(b.x, b.y, x, y)), true);
        }
        (if strafe { None } else { move_dir }, false)
    }
    // ---- §2.6 ----
    fn other_weapon(&self, dir: i32) -> i32 {
        const ORDER: [i32; 9] = [0, 7, 1, 2, 8, 3, 4, 5, 6];
        let p = &self.players[self.localplayer];
        let now = if p.pending == NO_WEAPON { p.weapon } else { p.pending };
        let start = ORDER.iter().position(|&w| w == now).unwrap_or(0) as i32;
        let can = |w: i32| {
            p.owned[w as usize]
                && !(w == 8 && !self.doom2())
                && !((w == 5 || w == 6) && self.edition == Edition::Shareware)
                && !(w == 0 && p.owned[7] && p.powers[PW_STRENGTH] == 0)
        };
        let mut i = start;
        loop {
            i = (i + dir).rem_euclid(9);
            if i == start || can(ORDER[i as usize]) {
                break;
            }
        }
        match ORDER[i as usize] { 7 => 0, 8 => 2, w => w }
    }
}
fn btn(b: i32) -> u32 { if (0..32).contains(&b) { 1 << b } else { 0 } }
