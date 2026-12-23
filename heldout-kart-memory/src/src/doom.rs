//! The program around the game: game states, commands, recordings, title loop (chapter 01, 12).
//! No SDL here: the window feeds events and shows the pictures.
use crate::automap::Automap;
use crate::game::*;
use crate::info::*;
use crate::menu::Menu;
use crate::render::camera::Camera;
use crate::render::scene::Scene;
use crate::tables::*;

pub mod keys {
    pub const RIGHTARROW: i32 = 0xae;
    pub const LEFTARROW: i32 = 0xac;
    pub const UPARROW: i32 = 0xad;
    pub const DOWNARROW: i32 = 0xaf;
    pub const ESCAPE: i32 = 27;
    pub const ENTER: i32 = 13;
    pub const TAB: i32 = 9;
    pub const BACKSPACE: i32 = 127;
    pub const PAUSE: i32 = 0xff;
    pub const EQUALS: i32 = 0x3d;
    pub const MINUS: i32 = 0x2d;
    pub const RSHIFT: i32 = 0x80 + 0x36;
    pub const RCTRL: i32 = 0x80 + 0x1d;
    pub const RALT: i32 = 0x80 + 0x38;
    pub const F1: i32 = 0x80 + 0x3b;
    pub const F2: i32 = 0x80 + 0x3c;
    pub const F3: i32 = 0x80 + 0x3d;
    pub const F4: i32 = 0x80 + 0x3e;
    pub const F5: i32 = 0x80 + 0x3f;
    pub const F6: i32 = 0x80 + 0x40;
    pub const F7: i32 = 0x80 + 0x41;
    pub const F8: i32 = 0x80 + 0x42;
    pub const F9: i32 = 0x80 + 0x43;
    pub const F10: i32 = 0x80 + 0x44;
    pub const F11: i32 = 0x80 + 0x57;
    pub const F12: i32 = 0x80 + 0x58;
}
use keys::*;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    KeyDown(i32),
    KeyUp(i32),
    Mouse { buttons: u8, dx: i32, dy: i32 },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameState {
    Level,
    Intermission,
    Finale,
    DemoScreen,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GameAction {
    Nothing,
    LoadLevel,
    NewGame,
    PlayDemo,
    Completed,
    Victory,
    WorldDone,
}

pub struct Config {
    pub key_right: i32,
    pub key_left: i32,
    pub key_up: i32,
    pub key_down: i32,
    pub key_strafeleft: i32,
    pub key_straferight: i32,
    pub key_fire: i32,
    pub key_use: i32,
    pub key_strafe: i32,
    pub key_speed: i32,
    pub key_view: i32,
    pub mouseb_fire: i32,
    pub mouseb_strafe: i32,
    pub mouseb_forward: i32,
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: bool,
    pub screenblocks: i32,
    pub detail: i32,
    pub usegamma: i32,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            key_right: RIGHTARROW,
            key_left: LEFTARROW,
            key_up: UPARROW,
            key_down: DOWNARROW,
            key_strafeleft: b',' as i32,
            key_straferight: b'.' as i32,
            key_fire: RCTRL,
            key_use: b' ' as i32,
            key_strafe: RALT,
            key_speed: RSHIFT,
            key_view: BACKSPACE,
            mouseb_fire: 0,
            mouseb_strafe: 1,
            mouseb_forward: 2,
            mouse_sensitivity: 5,
            sfx_volume: 8,
            music_volume: 8,
            show_messages: true,
            screenblocks: 10,
            detail: 0,
            usegamma: 0,
        }
    }
}

pub struct Intermission {
    pub tics: i32,
    pub done: bool,
    pub rows: Vec<(usize, String, Option<i32>, Option<i32>, bool)>,
    pub qualified: bool,
    pub lastmap: i32,
    pub episode: i32,
}

pub struct Finale {
    pub stage: i32,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub cast: Option<crate::hud::Cast>,
}

pub struct Doom {
    pub g: Game,
    pub gamestate: GameState,
    pub gameaction: GameAction,
    pub wipegamestate: Option<GameState>,
    pub menu: Menu,
    pub automap: Automap,
    pub cfg: Config,
    pub cam: Camera,
    pub scene: Scene,
    pub paused: bool,
    pub usergame: bool,
    pub gametic: i32,
    pub demoplayback: bool,
    pub demorecording: bool,
    pub demo_data: Vec<u8>,
    pub demo_pos: usize,
    pub demo_name: String,
    pub record_name: Option<String>,
    pub timingdemo: bool,
    pub singledemo: bool,
    pub defdemoname: String,
    pub demosequence: i32,
    pub pagetic: i32,
    pub pagename: String,
    pub advancedemo: bool,
    pub d_skill: i32,
    pub d_episode: i32,
    pub d_map: i32,
    pub inter: Option<Intermission>,
    pub finale: Option<Finale>,
    pub message: Option<(String, i32)>,
    pub quit: bool,
    pub fatal: Option<String>,
    pub out_sounds: Vec<SoundEvent>,
    pub music: Option<String>,
    // input
    pub gamekeydown: [bool; 256],
    pub mousebuttons: [bool; 3],
    pub mousex: i32,
    pub mousey: i32,
    pub turnheld: i32,
    pub sendpause: bool,
    pub start_time: std::time::Instant,
    pub nodrawers: bool,
    pub rival_opt: i32,
    pub fullscreen_wipe_pending: bool,
    pub gametic_start: i32,
    pub pending_next: Option<i32>,
    pub mark_fb: Vec<u8>,
    pub quit_pending: bool,
    pub autopilot: bool,
    pub ap_mem: (bool, i32, i32, i32, i64),
}

impl Doom {
    pub fn new(g: Game) -> Doom {
        Doom {
            g,
            gamestate: GameState::DemoScreen,
            gameaction: GameAction::Nothing,
            wipegamestate: None,
            menu: Menu::default(),
            automap: Automap::default(),
            cfg: Config::default(),
            cam: Camera::default(),
            scene: Scene::new(),
            paused: false,
            usergame: false,
            gametic: 0,
            demoplayback: false,
            demorecording: false,
            demo_data: Vec::new(),
            demo_pos: 0,
            demo_name: String::new(),
            record_name: None,
            timingdemo: false,
            singledemo: false,
            defdemoname: String::new(),
            demosequence: -1,
            pagetic: 0,
            pagename: "TITLEPIC".into(),
            advancedemo: false,
            d_skill: 2,
            d_episode: 1,
            d_map: 1,
            inter: None,
            finale: None,
            message: None,
            quit: false,
            fatal: None,
            out_sounds: Vec::new(),
            music: None,
            gamekeydown: [false; 256],
            mousebuttons: [false; 3],
            mousex: 0,
            mousey: 0,
            turnheld: 0,
            sendpause: false,
            start_time: std::time::Instant::now(),
            nodrawers: false,
            rival_opt: -1,
            fullscreen_wipe_pending: false,
            gametic_start: 0,
            pending_next: None,
            mark_fb: Vec::new(),
            quit_pending: false,
            autopilot: false,
            ap_mem: (false, 0, 0, 0, 0),
        }
    }

    pub fn commercial(&self) -> bool {
        self.g.gamemode == GameMode::Commercial
    }

    pub fn sound(&mut self, sfx: u16) {
        self.out_sounds.push(SoundEvent { sfx, origin: SoundOrigin::None, x: 0, y: 0, full_volume: true });
    }

    pub fn player_message(&mut self, s: &str) {
        self.message = Some((s.to_string(), 4 * TICRATE));
    }

    // ---------------- starting games ----------------
    pub fn num_rivals(&self) -> usize {
        if self.g.nomonsters {
            return 0;
        }
        if self.rival_opt >= 0 {
            return self.rival_opt.min(7) as usize;
        }
        if self.g.netgame {
            let n = self.g.playeringame.iter().filter(|&&b| b).count();
            return 8usize.saturating_sub(n).min(7);
        }
        7
    }

    /// G_InitNew
    pub fn init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.paused = false;
        let mut episode = episode.max(1);
        let mut map = map.max(1);
        if !self.commercial() {
            if episode > 4 {
                episode = 4;
            }
            if map > 9 {
                map = 9;
            }
        }
        if self.commercial() && map > 32 {
            map = 32;
        }
        self.g.rng.clear();
        self.g.respawnparm = self.g.respawnparm || skill == 4;
        if self.g.fastparm || skill == 4 {
            for s in S_SARG_RUN1..=S_SARG_PAIN2 {
                self.g.states[s as usize].tics >>= 1;
            }
        }
        for p in 0..MAXPLAYERS {
            self.g.players[p].playerstate = PlayerState::Reborn;
        }
        self.usergame = true;
        self.paused = false;
        self.g.gameskill = skill;
        self.g.gameepisode = episode;
        self.g.gamemap = map;
        self.g.kart.num_rivals = self.num_rivals();
        self.do_load_level();
    }

    /// G_DoLoadLevel
    pub fn do_load_level(&mut self) {
        self.wipegamestate_force();
        self.gamestate = GameState::Level;
        self.g.kart.num_rivals = self.num_rivals();
        if let Err(e) = self.g.setup_level() {
            self.fatal = Some(e);
            return;
        }
        self.gameaction = GameAction::Nothing;
        self.g.displayplayer = self.g.consoleplayer;
        self.gamekeydown = [false; 256];
        self.mousex = 0;
        self.mousey = 0;
        self.sendpause = false;
        self.paused = false;
        self.mousebuttons = [false; 3];
        self.automap.stop();
        self.automap.level_init(&self.g);
        if let Some(b) = self.g.players[self.g.displayplayer].mo {
            self.cam.update(&self.g, b, true);
        }
        self.g.snapped.clear();
        self.music = Some(self.level_music());
    }

    fn wipegamestate_force(&mut self) {
        // a new level always starts with a melt
        self.fullscreen_wipe_pending = true;
    }

    fn level_music(&self) -> String {
        if self.commercial() {
            MUSIC_NAMES.get(52 + self.g.gamemap as usize).copied().unwrap_or("runnin").to_string()
        } else {
            let idx = 1 + (self.g.gameepisode - 1) * 9 + self.g.gamemap - 1;
            MUSIC_NAMES.get(idx as usize).copied().unwrap_or("e1m1").to_string()
        }
    }

    pub fn defered_init_new(&mut self, skill: i32, episode: i32, map: i32) {
        self.d_skill = skill;
        self.d_episode = episode;
        self.d_map = map;
        self.gameaction = GameAction::NewGame;
    }

    // ---------------- recordings ----------------
    pub fn begin_recording(&mut self) {
        let g = &self.g;
        let mut d = vec![
            120,
            g.gameskill as u8,
            g.gameepisode as u8,
            g.gamemap as u8,
            g.deathmatch as u8,
            g.respawnparm as u8,
            g.fastparm as u8,
            g.nomonsters as u8,
            g.consoleplayer as u8,
        ];
        for p in 0..4 {
            d.push(g.playeringame[p] as u8);
        }
        d.push(self.num_rivals() as u8);
        self.demo_data = d;
        self.demorecording = true;
    }

    pub fn defered_play_demo(&mut self, name: &str) {
        self.defdemoname = name.to_string();
        self.gameaction = GameAction::PlayDemo;
    }

    /// G_DoPlayDemo. Returns false if the recording was skipped.
    fn do_play_demo(&mut self) -> bool {
        self.gameaction = GameAction::Nothing;
        let name = self.defdemoname.clone();
        let data = if let Some(d) = self.g.wad.get(&name) {
            d.to_vec()
        } else {
            let path = if std::path::Path::new(&name).exists() { name.clone() } else { format!("{}.lmp", name) };
            match std::fs::read(&path) {
                Ok(d) => d,
                Err(_) => {
                    if self.singledemo {
                        self.fatal = Some(format!("couldn't read demo {}", name));
                    }
                    return false;
                }
            }
        };
        if data.is_empty() || data[0] != 120 {
            if self.singledemo {
                self.fatal = Some(format!(
                    "Demo is from a different game version!\n(read {}, should be 120)",
                    data.first().copied().unwrap_or(0)
                ));
            }
            return false;
        }
        if data.len() < 14 {
            return false;
        }
        let skill = data[1] as i32;
        let episode = data[2] as i32;
        let map = data[3] as i32;
        self.g.deathmatch = data[4] as i32;
        self.g.respawnparm = data[5] != 0;
        self.g.fastparm = data[6] != 0;
        self.g.nomonsters = data[7] != 0;
        self.g.consoleplayer = data[8] as usize & 3;
        for p in 0..4 {
            self.g.playeringame[p] = data[9 + p] != 0;
        }
        let r = data[13] as i32;
        self.rival_opt = r.min(7);
        self.g.netgame = self.g.playeringame[1..].iter().any(|&b| b);
        self.demo_data = data;
        self.demo_pos = 14;
        self.demoplayback = true;
        let saved_nomonsters = self.g.nomonsters;
        self.init_new(skill, episode, map);
        self.g.nomonsters = saved_nomonsters;
        self.usergame = false;
        self.start_time = std::time::Instant::now();
        self.gametic_start = self.gametic;
        true
    }

    fn read_demo_cmd(&mut self, p: usize) -> Option<TicCmd> {
        if self.demo_pos >= self.demo_data.len() || self.demo_data[self.demo_pos] == 0x80 {
            self.check_demo_status();
            return None;
        }
        let d = &self.demo_data;
        let i = self.demo_pos;
        if i + 4 > d.len() {
            self.check_demo_status();
            return None;
        }
        let cmd = TicCmd {
            forwardmove: d[i] as i8,
            sidemove: d[i + 1] as i8,
            angleturn: ((d[i + 2] as u16) << 8) as i16,
            buttons: d[i + 3],
            ..Default::default()
        };
        self.demo_pos += 4;
        let _ = p;
        Some(cmd)
    }

    fn write_demo_cmd(&mut self, cmd: &mut TicCmd) {
        self.demo_data.push(cmd.forwardmove as u8);
        self.demo_data.push(cmd.sidemove as u8);
        self.demo_data.push(((cmd.angleturn as i32 + 128) >> 8) as u8);
        self.demo_data.push(cmd.buttons);
        // the command is played as it is read back
        let n = self.demo_data.len();
        cmd.angleturn = ((self.demo_data[n - 2] as u16) << 8) as i16;
    }

    /// G_CheckDemoStatus. Returns true if a recording ended.
    pub fn check_demo_status(&mut self) -> bool {
        if self.timingdemo {
            let real = self.start_time.elapsed().as_secs_f64();
            let tics = self.gametic - self.gametic_start;
            let msg = format!("timed {} gametics in {} realtics ({:.1} fps)", tics, (real * 35.0) as i64, tics as f64 / real.max(1e-9));
            println!("{}", msg);
            self.quit = true;
            return true;
        }
        if self.demoplayback {
            if self.singledemo {
                self.quit = true;
                return true;
            }
            self.demoplayback = false;
            self.g.netgame = false;
            self.g.deathmatch = 0;
            self.g.playeringame = [true, false, false, false];
            self.g.respawnparm = false;
            self.g.fastparm = false;
            self.g.nomonsters = false;
            self.g.consoleplayer = 0;
            self.rival_opt = -1;
            self.advance_demo();
            return true;
        }
        if self.demorecording {
            self.demo_data.push(0x80);
            let name = self.record_name.clone().unwrap_or_else(|| "demo".into());
            let path = format!("{}.lmp", name);
            let _ = std::fs::write(&path, &self.demo_data);
            self.demorecording = false;
            println!("Demo {} recorded", path);
            self.quit = true;
            return true;
        }
        false
    }

    // ---------------- title loop ----------------
    pub fn start_title(&mut self) {
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advance_demo();
    }
    pub fn advance_demo(&mut self) {
        self.advancedemo = true;
    }
    fn do_advance_demo(&mut self) {
        self.g.playeringame = [true, false, false, false];
        self.g.consoleplayer = 0;
        self.advancedemo = false;
        self.usergame = false;
        self.paused = false;
        self.gameaction = GameAction::Nothing;
        let retail = !self.commercial();
        self.demosequence = (self.demosequence + 1) % if retail { 7 } else { 6 };
        match self.demosequence {
            0 => {
                self.pagetic = if self.commercial() { 35 * 11 } else { 170 };
                self.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
                self.music = Some(if self.commercial() { "dm2ttl" } else { "intro" }.into());
            }
            1 => self.defered_play_demo("DEMO1"),
            2 => {
                self.pagetic = 200;
                self.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.defered_play_demo("DEMO2"),
            4 => {
                self.gamestate = GameState::DemoScreen;
                if self.commercial() {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                    self.music = Some("dm2ttl".into());
                } else {
                    self.pagetic = 200;
                    self.pagename = "CREDIT".into();
                }
            }
            5 => self.defered_play_demo("DEMO3"),
            _ => self.defered_play_demo("DEMO4"),
        }
    }

    // ---------------- commands ----------------
    /// G_BuildTiccmd
    pub fn build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let c = &self.cfg;
        let k = |key: i32| key >= 0 && key < 256 && self.gamekeydown[key as usize];
        let strafe = k(c.key_strafe) || self.mousebuttons[c.mouseb_strafe as usize];
        let speed = if k(c.key_speed) { 1 } else { 0 };
        let forwardmove = [0x19, 0x32];
        let sidemove = [0x18, 0x28];
        let angleturn = [640, 1280, 320];
        let mut forward = 0i32;
        let mut side = 0i32;
        if k(c.key_right) || k(c.key_left) {
            self.turnheld += 1;
        } else {
            self.turnheld = 0;
        }
        let tspeed = if self.turnheld < 6 { 2 } else { speed };
        if strafe {
            if k(c.key_right) {
                side += sidemove[speed];
            }
            if k(c.key_left) {
                side -= sidemove[speed];
            }
            side += self.mousex * 2;
        } else {
            if k(c.key_right) {
                cmd.angleturn = cmd.angleturn.wrapping_sub(angleturn[tspeed] as i16);
            }
            if k(c.key_left) {
                cmd.angleturn = cmd.angleturn.wrapping_add(angleturn[tspeed] as i16);
            }
            cmd.angleturn = cmd.angleturn.wrapping_sub((self.mousex * 0x8) as i16);
        }
        if k(c.key_up) {
            forward += forwardmove[speed];
        }
        if k(c.key_down) {
            forward -= forwardmove[speed];
        }
        if k(c.key_straferight) {
            side += sidemove[speed];
        }
        if k(c.key_strafeleft) {
            side -= sidemove[speed];
        }
        if k(c.key_fire) || self.mousebuttons[c.mouseb_fire as usize] {
            cmd.buttons |= BT_ATTACK;
        }
        if k(c.key_use) {
            cmd.buttons |= BT_USE;
        }
        if self.mousebuttons[c.mouseb_forward as usize] {
            forward += forwardmove[speed];
        }
        forward += self.mousey;
        self.mousex = 0;
        self.mousey = 0;
        let maxplmove = forwardmove[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        side = side.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        if self.sendpause {
            self.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        cmd
    }

    /// G_Responder
    pub fn responder(&mut self, ev: Event) -> bool {
        // the title loop: any key opens the menu
        if self.gameaction == GameAction::Nothing && !self.singledemo && (self.demoplayback || self.gamestate == GameState::DemoScreen) {
            if let Event::KeyDown(k) = ev {
                if k != PAUSE {
                    self.open_menu();
                    return true;
                }
            }
            if let Event::Mouse { buttons, .. } = ev {
                if buttons != 0 {
                    self.open_menu();
                    return true;
                }
            }
            return false;
        }
        if self.gamestate == GameState::Level {
            if crate::hud::responder(self, ev) {
                return true;
            }
            if self.automap_responder(ev) {
                return true;
            }
        }
        if self.gamestate == GameState::Finale && crate::hud::finale_responder(self, ev) {
            return true;
        }
        match ev {
            Event::KeyDown(k) => {
                if k == PAUSE {
                    self.sendpause = true;
                    return true;
                }
                if (0..256).contains(&k) {
                    self.gamekeydown[k as usize] = true;
                }
                true
            }
            Event::KeyUp(k) => {
                if (0..256).contains(&k) {
                    self.gamekeydown[k as usize] = false;
                }
                false
            }
            Event::Mouse { buttons, dx, dy } => {
                for i in 0..3 {
                    self.mousebuttons[i] = buttons & (1 << i) != 0;
                }
                self.mousex += dx * (self.cfg.mouse_sensitivity + 5) / 10;
                self.mousey += dy * (self.cfg.mouse_sensitivity + 5) / 10;
                true
            }
        }
    }

    fn automap_responder(&mut self, ev: Event) -> bool {
        let mut am = std::mem::take(&mut self.automap);
        let r = am.responder(self, ev);
        self.automap = am;
        r
    }

    // ---------------- the tic ----------------
    /// One tic: events, command, game.
    pub fn run_tic(&mut self, events: &[Event]) {
        if self.advancedemo {
            self.do_advance_demo();
        }
        for &ev in events {
            if self.menu_responder(ev) {
                continue;
            }
            self.responder(ev);
        }
        let mut cmd = self.build_ticcmd();
        if self.autopilot {
            if self.gamestate == GameState::Level && !self.demoplayback {
                let mut mem = self.ap_mem;
                cmd = self.g.autopilot(self.g.consoleplayer, &mut mem);
                self.ap_mem = mem;
            } else if self.gamestate == GameState::Intermission {
                cmd = TicCmd::default();
                if self.inter.as_ref().map(|i| i.tics > 40 && i.tics % 4 == 0).unwrap_or(false) {
                    cmd.buttons = BT_USE;
                }
            }
        }
        self.menu_ticker();
        self.g_ticker(cmd);
        self.gametic += 1;
    }

    pub fn menu_active_responder(&mut self, ev: Event) -> bool {
        self.menu_responder(ev)
    }
    fn menu_responder(&mut self, ev: Event) -> bool {
        let mut m = std::mem::take(&mut self.menu);
        let r = m.responder(self, ev);
        self.menu = m;
        r
    }
    fn menu_ticker(&mut self) {
        self.menu.ticker();
        if self.quit_pending && self.menu.quit_count == 0 {
            if self.demorecording {
                self.check_demo_status();
            }
            self.quit = true;
        }
    }

    /// G_Ticker
    fn g_ticker(&mut self, cmd: TicCmd) {
        loop {
            match self.gameaction {
                GameAction::Nothing => break,
                GameAction::LoadLevel => self.do_load_level(),
                GameAction::NewGame => {
                    self.demoplayback = false;
                    self.g.netgame = false;
                    self.g.deathmatch = 0;
                    self.g.playeringame = [true, false, false, false];
                    self.g.respawnparm = false;
                    self.g.fastparm = false;
                    self.g.nomonsters = false;
                    self.g.consoleplayer = 0;
                    self.gameaction = GameAction::Nothing;
                    self.init_new(self.d_skill, self.d_episode, self.d_map);
                }
                GameAction::PlayDemo => {
                    if !self.do_play_demo() {
                        // skipped: the next step follows at the start of the next tic
                        self.gameaction = GameAction::Nothing;
                        if !self.singledemo {
                            self.advance_demo();
                        }
                        return;
                    }
                }
                GameAction::Completed => self.do_completed(),
                GameAction::Victory => {
                    self.gameaction = GameAction::Nothing;
                    self.start_finale();
                }
                GameAction::WorldDone => self.do_world_done(),
            }
            if self.fatal.is_some() || self.quit {
                return;
            }
        }
        // commands for all players
        for p in 0..MAXPLAYERS {
            if !self.g.playeringame[p] {
                continue;
            }
            let mut c = if p == self.g.consoleplayer { cmd } else { TicCmd::default() };
            if self.demoplayback {
                match self.read_demo_cmd(p) {
                    Some(dc) => c = dc,
                    None => return,
                }
            }
            if self.demorecording {
                self.write_demo_cmd(&mut c);
            }
            self.g.players[p].cmd = c;
        }
        // special buttons
        for p in 0..MAXPLAYERS {
            if self.g.playeringame[p] && self.g.players[p].cmd.buttons & BT_SPECIAL != 0 {
                if self.g.players[p].cmd.buttons & 3 == BTS_PAUSE {
                    self.paused = !self.paused;
                }
            }
        }
        match self.gamestate {
            GameState::Level => {
                let menu_pause = !self.g.netgame && self.menu.active && !self.demoplayback;
                if !self.paused && !menu_pause {
                    self.g.ticker();
                    self.after_game_tic();
                }
                self.automap.ticker(&self.g);
                if let Some((_, t)) = &mut self.message {
                    *t -= 1;
                    if *t <= 0 {
                        self.message = None;
                    }
                }
            }
            GameState::Intermission => self.inter_ticker(),
            GameState::Finale => crate::hud::finale_ticker(self),
            GameState::DemoScreen => {
                self.pagetic -= 1;
                if self.pagetic < 0 {
                    self.advance_demo();
                }
            }
        }
    }

    fn after_game_tic(&mut self) {
        let snd: Vec<SoundEvent> = self.g.sounds.drain(..).collect();
        self.out_sounds.extend(snd);
        let dp = self.g.displayplayer;
        if let Some(b) = self.g.players[dp].mo {
            self.cam.update(&self.g, b, false);
            // lines view 0 would draw are marked as seen
            self.mark_seen(b);
        }
        self.g.snapped.clear();
        if self.g.exit_level {
            self.g.exit_level = false;
            self.gameaction = GameAction::Completed;
        }
    }

    fn mark_seen(&mut self, body: usize) {
        if self.nodrawers {
            return;
        }
        let m = self.g.mo(body);
        let p = self.g.displayplayer;
        let viewz = self.g.players[p].viewz;
        let eye = Camera { x: m.x as f64 / 65536.0, y: m.y as f64 / 65536.0, z: viewz as f64 / 65536.0, angle: m.angle, valid: true, body, ..Default::default() };
        self.scene.mark_only = true;
        self.scene.mapped_lines.clear();
        let mut dummy = std::mem::take(&mut self.mark_fb);
        if dummy.len() != 640 * 400 {
            dummy = vec![0; 640 * 400];
        }
        self.scene.render(&self.g, &eye, &mut dummy, 0);
        self.mark_fb = dummy;
        self.scene.mark_only = false;
        for &l in &self.scene.mapped_lines {
            self.g.level.lines[l].flags |= crate::level::ML_MAPPED;
        }
    }

    // ---------------- level end ----------------
    fn do_completed(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.automap.stop();
        let qualified = self.g.netgame || self.g.qualified();
        let lastmap = self.g.gamemap;
        // the results page
        let mut rows = Vec::new();
        let k = &self.g.kart;
        for (pos, &ri) in k.positions.iter().enumerate() {
            let r = &k.racers[ri];
            let name = match (r.player, r.rival) {
                (Some(p), _) => format!("PLAYER {}", p + 1),
                (_, Some(v)) => crate::game::kart::RIVAL_NAMES[v].to_ascii_uppercase(),
                _ => String::new(),
            };
            let local = r.player == Some(self.g.consoleplayer);
            rows.push((pos + 1, name, r.best_lap, if r.finished { Some(r.finish_time) } else { None }, local));
        }
        self.inter = Some(Intermission { tics: 0, done: false, rows, qualified, lastmap, episode: self.g.gameepisode });
        self.next_map_decision(qualified);
        self.gamestate = GameState::Intermission;
        self.sound(SFX_BAREXP);
        self.music = Some(if self.commercial() { "dm2int" } else { "inter" }.into());
    }

    fn next_map_decision(&mut self, qualified: bool) {
        self.pending_next = if qualified { None } else { Some(self.g.gamemap) };
    }

    fn inter_ticker(&mut self) {
        let mut hurry = false;
        for p in 0..MAXPLAYERS {
            if self.g.playeringame[p] {
                let b = self.g.players[p].cmd.buttons;
                let pl = &mut self.g.players[p];
                if b & BT_ATTACK != 0 {
                    if !pl.attackdown {
                        hurry = true;
                    }
                    pl.attackdown = true;
                } else {
                    pl.attackdown = false;
                }
                if b & BT_USE != 0 {
                    if !pl.usedown {
                        hurry = true;
                    }
                    pl.usedown = true;
                } else {
                    pl.usedown = false;
                }
            }
        }
        let Some(inter) = &mut self.inter else { return };
        inter.tics += 1;
        if inter.tics >= 35 && hurry && !inter.done {
            inter.done = true;
            self.sound(SFX_SGCOCK);
            self.world_done();
        }
    }

    /// G_WorldDone
    fn world_done(&mut self) {
        self.gameaction = GameAction::WorldDone;
        let qualified = self.inter.as_ref().map(|i| i.qualified).unwrap_or(true);
        if !qualified {
            return;
        }
        if self.commercial() {
            match self.g.gamemap {
                6 | 11 | 20 | 30 | 15 | 31 => {
                    self.gameaction = GameAction::Victory;
                }
                _ => {}
            }
        } else if self.g.gamemap == 8 {
            self.gameaction = GameAction::Victory;
        }
    }

    /// G_DoWorldDone
    fn do_world_done(&mut self) {
        self.gamestate = GameState::Level;
        match self.pending_next.take() {
            Some(m) => self.g.gamemap = m,
            None => {
                // chapter 01 §6.3: the next map after a normal exit
                if self.commercial() {
                    if self.g.gamemap == 31 || self.g.gamemap == 32 {
                        self.g.gamemap = 16;
                    } else {
                        self.g.gamemap += 1;
                    }
                } else if self.g.gamemap == 9 {
                    self.g.gamemap = match self.g.gameepisode {
                        1 => 4,
                        2 => 6,
                        3 => 7,
                        _ => 3,
                    };
                } else {
                    self.g.gamemap += 1;
                }
            }
        }
        self.do_load_level();
        self.gameaction = GameAction::Nothing;
    }

    fn start_finale(&mut self) {
        crate::hud::start_finale(self);
    }

    /// After a finale of Doom II that isn't the end: go on.
    pub fn finale_done(&mut self) {
        if self.commercial() && self.g.gamemap != 30 {
            self.gameaction = GameAction::WorldDone;
            self.pending_next = None;
            self.finale = None;
        }
    }
}
