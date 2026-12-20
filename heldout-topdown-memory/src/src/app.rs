//! The program around the game (d_main, the command and demo parts of g_game): the title loop,
//! events, making commands (VARIANT §3), recordings, and putting the picture together. No SDL2.

use crate::audio::SoundSystem;
use crate::game::*;
use crate::render::screen::{Gfx, Screen};
use crate::render::topdown::TopDown;
use crate::ui::keys::*;
use crate::ui::*;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

pub const DEMO_VERSION: u8 = 110;
pub const DEMOMARKER: u8 = 0x80;

/// A scripted input event for tests: at app tic `tic`, do `ev`.
#[derive(Clone, Debug)]
pub enum ScriptAction {
    Event(Event),
    Shot(String),
    Quit,
    /// test only: leave the level as an exit line would ("exit" or "secret")
    Exit(bool),
}

pub struct App {
    pub game: Game,
    pub gfx: Gfx,
    pub settings: Settings,
    pub sh: UiShared,
    pub menu: menu::Menu,
    pub hud: hud::Hud,
    pub st: stbar::StatusBar,
    pub wi: wi::Intermission,
    pub finale: finale::Finale,
    pub automap: automap::Automap,
    pub wipe: wipe::Wipe,
    pub topdown: TopDown,
    pub sound: Option<Arc<Mutex<SoundSystem>>>,
    pub screen: Screen,
    last_screen: Screen,
    wipe_end: Screen,
    wipegamestate: Option<GameState>,
    force_wipe: bool,

    // input
    gamekeydown: Vec<bool>,
    mousebuttons: [bool; 3],
    joybuttons: [bool; 4],
    joyxmove: i32,
    joyymove: i32,
    pub mouse_aims: bool,
    pub pointer: (f64, f64),
    wanted_facing: u16,
    pub turbo: i32,
    typed: String,

    // demos
    demobuffer: Vec<u8>,
    demo_p: usize,
    pub demoname: String,
    pub singledemo: bool,
    pub timingdemo: bool,
    pub nodrawers: bool,
    defdemoname: String,
    demo_from_file: bool,
    pub timedemo_start: Option<std::time::Instant>,
    timedemo_starttic: i32,

    // title loop
    demosequence: i32,
    pagetic: i32,
    pagename: String,
    advancedemo: bool,

    pub apptic: i64,
    pub quit: bool,
    quit_wait: i32,
    pub exit_message: Option<String>,
    pub exit_code: i32,
    pub script: Vec<(i64, ScriptAction)>,
    script_pos: usize,
    pub gamma_changed: bool,
    /// a line per game tic with the state of the game, for comparing runs
    pub trace: Option<std::io::BufWriter<std::fs::File>>,
    trace_msg: Option<String>,
}

/// The facing for the directions of VARIANT §3.3 (a north/south, b east/west).
fn facing_for(a: i32, b: i32) -> Option<u16> {
    Some(match (b, a) {
        (1, 1) => 8192,
        (1, 0) => 0,
        (1, -1) => 57344,
        (0, 1) => 16384,
        (0, -1) => 49152,
        (-1, 1) => 24576,
        (-1, 0) => 32768,
        (-1, -1) => 40960,
        _ => return None,
    })
}

impl App {
    pub fn new(wad: Rc<crate::wad::Wad>) -> App {
        let gamemode = if wad.num("MAP01").is_some() {
            GameMode::Commercial
        } else if wad.num("E4M1").is_some() {
            GameMode::Retail
        } else if wad.num("E2M1").is_some() {
            GameMode::Registered
        } else {
            GameMode::Shareware
        };
        let game = Game::new(wad.clone(), gamemode);
        let gfx = Gfx::new(wad.clone(), &game.texnames.flat_lumps);
        let topdown = TopDown::new(&gfx);
        let menu = menu::Menu::new(&game);
        App {
            game,
            gfx,
            settings: Settings::default(),
            sh: UiShared::default(),
            menu,
            hud: hud::Hud::new(),
            st: stbar::StatusBar::new(),
            wi: wi::Intermission::new(),
            finale: finale::Finale::new(),
            automap: automap::Automap::new(),
            wipe: wipe::Wipe::new(),
            topdown,
            sound: None,
            screen: Screen::default(),
            last_screen: Screen::default(),
            wipe_end: Screen::default(),
            wipegamestate: Some(GameState::DemoScreen),
            force_wipe: false,
            gamekeydown: vec![false; 256],
            mousebuttons: [false; 3],
            joybuttons: [false; 4],
            joyxmove: 0,
            joyymove: 0,
            mouse_aims: false,
            pointer: (320.0, 100.0),
            wanted_facing: 0,
            turbo: 100,
            typed: String::new(),
            demobuffer: Vec::new(),
            demo_p: 0,
            demoname: String::new(),
            singledemo: false,
            timingdemo: false,
            nodrawers: false,
            defdemoname: String::new(),
            demo_from_file: false,
            timedemo_start: None,
            timedemo_starttic: 0,
            demosequence: -1,
            pagetic: 0,
            pagename: "TITLEPIC".into(),
            advancedemo: false,
            apptic: 0,
            quit: false,
            quit_wait: 0,
            exit_message: None,
            exit_code: 0,
            script: Vec::new(),
            script_pos: 0,
            gamma_changed: false,
            trace: None,
            trace_msg: None,
        }
    }

    fn zoom_scale(&self) -> f64 {
        TopDown::scale(self.settings.zoom)
    }

    // ---------------- title loop ----------------

    /// D_StartTitle
    pub fn start_title(&mut self) {
        self.game.gameaction = GameAction::Nothing;
        self.demosequence = -1;
        self.advancedemo = true;
    }

    /// D_DoAdvanceDemo
    fn do_advance_demo(&mut self) {
        let g = &mut self.game;
        let cp = g.consoleplayer;
        g.players[cp].playerstate = PlayerState::Live;
        self.advancedemo = false;
        g.usergame = false;
        g.paused = false;
        g.gameaction = GameAction::Nothing;
        let n = if g.gamemode == GameMode::Retail { 7 } else { 6 };
        self.demosequence = (self.demosequence + 1) % n;
        let commercial = g.is_commercial();
        match self.demosequence {
            0 => {
                self.pagetic = if commercial { 35 * 11 } else { 170 };
                g.gamestate = GameState::DemoScreen;
                self.pagename = "TITLEPIC".into();
            }
            1 => self.deferred_play_demo("DEMO1", false),
            2 => {
                self.pagetic = 200;
                g.gamestate = GameState::DemoScreen;
                self.pagename = "CREDIT".into();
            }
            3 => self.deferred_play_demo("DEMO2", false),
            4 => {
                g.gamestate = GameState::DemoScreen;
                if commercial {
                    self.pagetic = 35 * 11;
                    self.pagename = "TITLEPIC".into();
                } else {
                    self.pagetic = 200;
                    self.pagename = if g.gamemode == GameMode::Retail { "CREDIT".into() } else { "HELP2".into() };
                }
            }
            5 => self.deferred_play_demo("DEMO3", false),
            _ => self.deferred_play_demo("DEMO4", false),
        }
    }

    // ---------------- demos ----------------

    pub fn deferred_play_demo(&mut self, name: &str, from_file: bool) {
        self.defdemoname = name.to_string();
        self.demo_from_file = from_file;
        self.game.gameaction = GameAction::PlayDemo;
    }

    /// G_DoPlayDemo
    fn do_play_demo(&mut self) -> Result<(), String> {
        self.game.gameaction = GameAction::Nothing;
        let data = if self.demo_from_file {
            let mut name = self.defdemoname.clone();
            if !std::path::Path::new(&name).exists() && !name.ends_with(".lmp") {
                name.push_str(".lmp");
            }
            match std::fs::read(&name) {
                Ok(d) => d,
                Err(_) => match self.game.wad.get(&self.defdemoname) {
                    Some(d) => d.to_vec(),
                    None => return Err(format!("can't read the recording {}", self.defdemoname)),
                },
            }
        } else {
            self.game.wad.get(&self.defdemoname).map(|d| d.to_vec()).unwrap_or_default()
        };
        if data.first().copied() != Some(DEMO_VERSION) {
            if self.singledemo || self.demo_from_file {
                return Err(format!(
                    "Demo is from a different game version! (version {}, expected {})",
                    data.first().copied().unwrap_or(0),
                    DEMO_VERSION
                ));
            }
            // in the title loop such a recording is skipped
            self.advancedemo = true;
            return Ok(());
        }
        if data.len() < 13 {
            return Err("recording too short".into());
        }
        let g = &mut self.game;
        let skill = Skill::from_i32(data[1] as i32);
        let episode = data[2] as i32;
        let map = data[3] as i32;
        g.deathmatch = data[4] as i32;
        g.respawnparm = data[5] != 0;
        g.fastparm = data[6] != 0;
        g.nomonsters = data[7] != 0;
        g.consoleplayer = (data[8] as usize).min(3);
        for i in 0..MAXPLAYERS {
            g.playeringame[i] = data[9 + i] != 0;
        }
        g.netgame = g.playeringame[1..].iter().any(|&b| b);
        self.demobuffer = data;
        self.demo_p = 13;
        self.game.init_new(skill, episode, map)?;
        self.game.usergame = false;
        self.game.demoplayback = true;
        if self.timingdemo {
            self.timedemo_start = Some(std::time::Instant::now());
            self.timedemo_starttic = self.game.gametic;
        }
        Ok(())
    }

    /// G_RecordDemo + G_BeginRecording (after the game has started)
    pub fn begin_recording(&mut self, name: &str) {
        let mut n = name.to_string();
        if !n.ends_with(".lmp") {
            n.push_str(".lmp");
        }
        self.demoname = n;
        let g = &mut self.game;
        g.usergame = false;
        g.demorecording = true;
        let mut b = vec![
            DEMO_VERSION,
            g.gameskill as u8,
            g.gameepisode as u8,
            g.gamemap as u8,
            g.deathmatch as u8,
            g.respawnparm as u8,
            g.fastparm as u8,
            g.nomonsters as u8,
            g.consoleplayer as u8,
        ];
        for i in 0..MAXPLAYERS {
            b.push(g.playeringame[i] as u8);
        }
        self.demobuffer = b;
    }

    fn read_demo_ticcmd(&mut self, p: usize) -> bool {
        if self.demobuffer.get(self.demo_p).copied().unwrap_or(DEMOMARKER) == DEMOMARKER || self.demo_p + 5 > self.demobuffer.len() {
            self.check_demo_status();
            return false;
        }
        let d = &self.demobuffer[self.demo_p..self.demo_p + 5];
        let cmd = &mut self.game.players[p].cmd;
        cmd.north = d[0] as i8;
        cmd.east = d[1] as i8;
        cmd.facing = u16::from_le_bytes([d[2], d[3]]);
        cmd.buttons = d[4];
        self.demo_p += 5;
        true
    }

    fn write_demo_ticcmd(&mut self, p: usize) {
        if self.gamekeydown['q' as usize] {
            self.check_demo_status();
            return;
        }
        let cmd = &mut self.game.players[p].cmd;
        // 0x80 in the first byte is the end mark
        if cmd.north == -128 {
            cmd.north = -127;
        }
        let f = cmd.facing.to_le_bytes();
        self.demobuffer.extend_from_slice(&[cmd.north as u8, cmd.east as u8, f[0], f[1], cmd.buttons]);
    }

    /// G_CheckDemoStatus
    pub fn check_demo_status(&mut self) -> bool {
        if self.timingdemo && self.game.demoplayback {
            let realtics = self.timedemo_start.map(|t| (t.elapsed().as_secs_f64() * 35.0) as i64).unwrap_or(0);
            let gametics = self.game.gametic - self.timedemo_starttic;
            let secs = self.timedemo_start.map(|t| t.elapsed().as_secs_f64()).unwrap_or(0.0);
            let msg = format!("timed {} gametics in {} realtics ({:.1} frames per second)", gametics, realtics, gametics as f64 / secs.max(1e-9));
            self.exit_message = Some(msg);
            self.quit = true;
            return true;
        }
        if self.game.demoplayback {
            self.game.demoplayback = false;
            self.game.netgame = false;
            self.game.playeringame = [true, false, false, false];
            self.game.respawnparm = false;
            self.game.fastparm = false;
            self.game.nomonsters = false;
            self.game.consoleplayer = 0;
            if self.singledemo {
                self.quit = true;
            } else {
                self.advancedemo = true;
            }
            return true;
        }
        if self.game.demorecording {
            self.demobuffer.push(DEMOMARKER);
            let r = std::fs::write(&self.demoname, &self.demobuffer);
            self.game.demorecording = false;
            self.exit_message = Some(match r {
                Ok(()) => format!("Demo {} recorded", self.demoname),
                Err(e) => format!("can't write {}: {}", self.demoname, e),
            });
            self.quit = true;
            return true;
        }
        false
    }

    // ---------------- events ----------------

    /// D_PostEvent + D_ProcessEvents for one event.
    pub fn post_event(&mut self, ev: Event) {
        // the mouse aims when it moves or a button is pressed; an aiming key stops it
        match ev {
            Event::Mouse { buttons, dx, dy } => {
                if (dx != 0 || dy != 0 || buttons != 0) && !self.sh.menuactive {
                    self.mouse_aims = true;
                }
                let f = (self.settings.mouse_sensitivity + 5) as f64 / 10.0;
                self.pointer.0 = (self.pointer.0 + dx as f64 * f).clamp(0.0, 639.0);
                self.pointer.1 = (self.pointer.1 - dy as f64 * f).clamp(0.0, 335.0);
            }
            _ => {}
        }
        if self.wipe.active() {
            // the menu still works during a melt, as in the original
        }
        self.game.menuactive = self.sh.menuactive;
        if self.menu.responder(&mut self.game, &mut self.sh, &mut self.settings, &ev) {
            self.game.menuactive = self.sh.menuactive;
            self.handle_requests();
            return;
        }
        self.game.menuactive = self.sh.menuactive;
        // an aiming key stops the mouse aiming (not when the menu or the chat takes the key)
        if let Event::KeyDown(k) = ev {
            let s = &self.settings;
            if !self.sh.chat_on && (k == s.key_aimup || k == s.key_aimdown || k == s.key_aimleft || k == s.key_aimright) {
                self.mouse_aims = false;
            }
        }
        self.g_responder(ev);
        self.handle_requests();
    }

    fn handle_requests(&mut self) {
        for r in std::mem::take(&mut self.sh.requests) {
            match r {
                Request::Quit => {
                    if self.game.demorecording {
                        self.check_demo_status();
                    }
                    self.quit_wait = 35 * 2;
                }
                Request::StartTitle => {
                    if self.game.demorecording {
                        self.check_demo_status();
                    }
                    self.start_title();
                }
                Request::GammaChanged => self.gamma_changed = true,
                Request::Screenshot => {}
            }
        }
    }

    /// G_Responder
    fn g_responder(&mut self, ev: Event) {
        let g = &mut self.game;
        // spy mode, also during recordings
        if g.gamestate == GameState::Level && ev == Event::KeyDown(KEY_F12) && (self.singledemo || g.deathmatch == 0) {
            loop {
                g.displayplayer = (g.displayplayer + 1) % MAXPLAYERS;
                if g.playeringame[g.displayplayer] || g.displayplayer == g.consoleplayer {
                    break;
                }
            }
            return;
        }
        // any other key pops up the menu in the title loop and during recordings
        if g.gameaction == GameAction::Nothing && !self.singledemo && (g.demoplayback || g.gamestate == GameState::DemoScreen) {
            let open = match ev {
                Event::KeyDown(_) => true,
                Event::Mouse { buttons, .. } => buttons != 0,
                Event::Joystick { buttons, .. } => buttons != 0,
                _ => false,
            };
            if open {
                self.menu.start_control_panel(&mut self.sh);
                self.game.menuactive = true;
            }
            return;
        }
        if self.game.gamestate == GameState::Level {
            if self.hud.responder(&mut self.game, &mut self.sh, &self.settings, &ev) {
                return;
            }
            if self.st.responder(&mut self.game, &ev) {
                return;
            }
            // the automap's iddt cheat
            if let Event::KeyDown(k) = ev {
                if (0..128).contains(&k) {
                    self.typed.push(k as u8 as char);
                    if self.typed.len() > 8 {
                        self.typed.remove(0);
                    }
                    if self.typed.ends_with("iddt") && self.sh.automapactive && self.game.deathmatch == 0 {
                        self.automap.cheat_iddt();
                        self.typed.clear();
                    }
                }
            }
            if self.automap.responder(&mut self.game, &mut self.sh, &ev) {
                return;
            }
        }
        if self.game.gamestate == GameState::Finale && self.finale.responder(&mut self.game, &ev) {
            return;
        }
        match ev {
            Event::KeyDown(k) => {
                if k == KEY_PAUSE {
                    self.game.sendpause = true;
                    return;
                }
                if (0..256).contains(&k) {
                    self.gamekeydown[k as usize] = true;
                }
            }
            Event::KeyUp(k) => {
                if (0..256).contains(&k) {
                    self.gamekeydown[k as usize] = false;
                }
            }
            Event::Mouse { buttons, .. } => {
                for i in 0..3 {
                    self.mousebuttons[i] = buttons & (1 << i) != 0;
                }
            }
            Event::Joystick { buttons, x, y } => {
                for i in 0..4 {
                    self.joybuttons[i] = buttons & (1 << i) != 0;
                }
                self.joyxmove = x;
                self.joyymove = y;
            }
        }
    }

    fn key(&self, k: i32) -> bool {
        (0..256).contains(&k) && self.gamekeydown[k as usize]
    }

    /// G_BuildTiccmd with the rules of VARIANT §3.
    fn build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let s = self.settings.clone();
        let strafe = self.key(s.key_strafe) || self.mousebuttons.get(s.mouseb_strafe as usize).copied().unwrap_or(false) || self.joybuttons.get(s.joyb_strafe as usize).copied().unwrap_or(false);
        let speed = self.key(s.key_speed) || self.joybuttons.get(s.joyb_speed as usize).copied().unwrap_or(false);
        let north = self.key(s.key_up) || self.joyymove < 0;
        let south = self.key(s.key_down) || self.joyymove > 0;
        let west = self.key(s.key_left) || self.key(s.key_strafeleft) || self.joyxmove < 0;
        let east = self.key(s.key_right) || self.key(s.key_straferight) || self.joyxmove > 0;
        let v = if north && !south { 1 } else if south && !north { -1 } else { 0 };
        let h = if east && !west { 1 } else if west && !east { -1 } else { 0 };
        let t = self.turbo;
        let one = [25 * t / 100, 50 * t / 100];
        let two = [18 * t / 100, 35 * t / 100];
        let sp = speed as usize;
        let amount = if v != 0 && h != 0 { two[sp] } else { one[sp] };
        let maxplmove = 50 * t / 100;
        let nn = (v * amount).clamp(-maxplmove, maxplmove);
        let ee = (h * amount).clamp(-maxplmove, maxplmove);
        cmd.north = nn.clamp(-128, 127) as i8;
        cmd.east = ee.clamp(-128, 127) as i8;

        // facing
        let aim_n = self.key(s.key_aimup);
        let aim_s = self.key(s.key_aimdown);
        let aim_w = self.key(s.key_aimleft);
        let aim_e = self.key(s.key_aimright);
        let aim_held = aim_n || aim_s || aim_w || aim_e;
        let g = &self.game;
        if aim_held {
            let a = if aim_n && !aim_s { 1 } else if aim_s && !aim_n { -1 } else { 0 };
            let b = if aim_e && !aim_w { 1 } else if aim_w && !aim_e { -1 } else { 0 };
            if let Some(f) = facing_for(a, b) {
                self.wanted_facing = f;
            }
        } else if self.mouse_aims && g.displayplayer == g.consoleplayer {
            if let Some(mo) = g.players[g.consoleplayer].mo {
                let m = g.mo(mo);
                let (px, py) = (self.pointer.0.round() as i32, self.pointer.1.round() as i32);
                let target = match self.topdown.object_at(px, py) {
                    Some(t) if !g.mo(t).removed => Some((g.mo(t).x, g.mo(t).y)),
                    _ => None,
                };
                let (tx, ty) = target.unwrap_or_else(|| {
                    let k = self.zoom_scale();
                    let e = (self.pointer.0 - 320.0) / k;
                    let n = (168.0 - self.pointer.1) / k;
                    (m.x.wrapping_add((e * 65536.0) as i32), m.y.wrapping_add((n * 65536.0) as i32))
                });
                let dx = (tx.wrapping_sub(m.x)) as f64 / 65536.0;
                let dy = (ty.wrapping_sub(m.y)) as f64 / 65536.0;
                if (dx * dx + dy * dy).sqrt() >= 16.0 {
                    self.wanted_facing = (point_to_angle2(m.x, m.y, tx, ty) >> 16) as u16;
                }
            }
        } else if !aim_held && !self.mouse_aims && !strafe && (v != 0 || h != 0) {
            if let Some(f) = facing_for(v, h) {
                self.wanted_facing = f;
            }
        }
        cmd.facing = self.wanted_facing;

        cmd.chatchar = self.hud.dequeue_chat_char();
        if self.key(s.key_fire) || self.mousebuttons.get(s.mouseb_fire as usize).copied().unwrap_or(false) || self.joybuttons.get(s.joyb_fire as usize).copied().unwrap_or(false) {
            cmd.buttons |= BT_ATTACK;
        }
        if self.key(s.key_use) || self.joybuttons.get(s.joyb_use as usize).copied().unwrap_or(false) {
            cmd.buttons |= BT_USE;
        }
        for i in 0..7u8 {
            if self.key(('1' as u8 + i) as i32) {
                cmd.buttons |= BT_CHANGE | (i << BT_WEAPONSHIFT);
                break;
            }
        }
        let g = &mut self.game;
        if g.sendpause {
            g.sendpause = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        if g.sendsave {
            g.sendsave = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((g.savegameslot as u8) << BTS_SAVESHIFT);
        }
        cmd
    }

    // ---------------- tics ----------------

    /// One tic of the program: scripted input, the command, M_Ticker and G_Ticker.
    pub fn tic(&mut self) {
        while self.script_pos < self.script.len() && self.script[self.script_pos].0 <= self.apptic {
            let a = self.script[self.script_pos].1.clone();
            self.script_pos += 1;
            match a {
                ScriptAction::Event(ev) => self.post_event(ev),
                ScriptAction::Shot(path) => {
                    self.display();
                    let pal = self.palette();
                    let _ = crate::render::shot::write_ppm(&self.screen, &self.gfx, pal, &path);
                }
                ScriptAction::Exit(secret) => {
                    if self.game.gamestate == GameState::Level {
                        if secret {
                            self.game.secret_exit_level();
                        } else {
                            self.game.exit_level();
                        }
                    }
                }
                ScriptAction::Quit => {
                    if self.game.demorecording {
                        self.check_demo_status();
                    }
                    self.quit = true;
                }
            }
        }
        self.apptic += 1;
        if self.quit_wait > 0 {
            self.quit_wait -= 1;
            if self.quit_wait == 0 {
                self.quit = true;
            }
        }
        if self.quit {
            return;
        }
        if self.wipe.active() && !self.timingdemo {
            // the original runs no tics during a melt
            self.menu.ticker();
            return;
        }
        // the command of the console player (made before the tic, as NetUpdate does)
        // a body given outside G_Ticker (e.g. the level started from the command line) sets the wanted facing first
        self.after_game_actions();
        let cmd = if self.game.demoplayback { TicCmd::default() } else { self.build_ticcmd() };
        if self.advancedemo {
            self.do_advance_demo();
        }
        self.menu.ticker();
        if let Err(e) = self.g_ticker(cmd) {
            self.exit_message = Some(e);
            self.exit_code = 1;
            self.quit = true;
            return;
        }
        if self.quit {
            return;
        }
        self.game.gametic += 1;
        if self.trace.is_some() && self.game.gamestate != GameState::Level {
            use std::io::Write;
            let line = format!("{} state={:?} seq={} page={} msg={:?}", self.game.gametic, self.game.gamestate, self.demosequence, self.pagename, self.game.players[self.game.consoleplayer].message);
            let _ = writeln!(self.trace.as_mut().unwrap(), "{}", line);
        }
        if self.trace.is_some() && self.game.gamestate == GameState::Level {
            use std::io::Write;
            let g = &self.game;
            let mut line = format!("{} {}:{} lt={} rnd={} mobjs={}", g.gametic, g.gameepisode, g.gamemap, g.leveltime, g.rng.prndindex, g.mobjs.iter().filter(|m| !m.removed).count());
            for i in 0..MAXPLAYERS {
                if let (true, Some(mo)) = (g.playeringame[i], g.players[i].mo) {
                    let m = g.mo(mo);
                    line += &format!(" p{} {} {} {} {:08x} h{} a{} k{} i{} s{} w{}", i, m.x, m.y, m.z, m.angle, g.players[i].health, g.players[i].ammo[0], g.players[i].killcount, g.players[i].itemcount, g.players[i].secretcount, g.players[i].readyweapon);
                    let c = g.players[i].cmd;
                    line += &format!(" c{},{},{},{} st{} mom{},{} ps{:?}", c.north, c.east, c.facing, c.buttons, m.state, m.momx, m.momy, g.players[i].playerstate);
                }
            }
            let mut h: u64 = 0;
            for m in g.mobjs.iter().filter(|m| !m.removed) {
                h = h.wrapping_mul(31).wrapping_add((m.x as u32 as u64) ^ ((m.y as u32 as u64) << 7) ^ (m.health as u32 as u64) ^ ((m.state as u64) << 20));
            }
            line += &format!(" hash={:016x}", h);
            if let Some(msg) = &self.trace_msg {
                line += &format!(" msg={:?}", msg);
            }
            line += &format!(" wf={} ma={}", self.wanted_facing, self.mouse_aims);
            let _ = writeln!(self.trace.as_mut().unwrap(), "{}", line);
        }
        self.topdown.after_tic(&self.game);
        if let Some(s) = &self.sound {
            let vol = self.settings.sfx_volume;
            s.lock().unwrap().update(&mut self.game, vol);
        } else {
            self.game.sounds.clear();
        }
    }

    fn after_game_actions(&mut self) {
        if self.game.level_loaded {
            self.game.level_loaded = false;
            self.hud.start(&self.game);
            self.st.start(&self.game);
            self.automap.level_changed(&self.game);
            if self.sh.automapactive {
                self.automap.stop();
                self.sh.automapactive = false;
            }
            self.topdown.level_started(&self.game);
            if let Some(s) = &self.sound {
                s.lock().unwrap().stop_all();
            }
            if self.wipegamestate == Some(GameState::Level) {
                self.force_wipe = true;
            }
            for k in self.gamekeydown.iter_mut() {
                *k = false;
            }
            self.mousebuttons = [false; 3];
            self.joybuttons = [false; 4];
        }
        if self.game.game_loaded {
            self.game.game_loaded = false;
            self.topdown.reset_all_knowledge();
        }
        if self.game.new_body {
            self.game.new_body = false;
            let cp = self.game.consoleplayer;
            if let Some(mo) = self.game.players[cp].mo {
                self.wanted_facing = (self.game.mo(mo).angle >> 16) as u16;
            }
        }
        if self.game.ui_restart {
            self.game.ui_restart = false;
            self.st.start(&self.game);
            self.hud.start(&self.game);
        }
        if self.game.am_stop {
            self.game.am_stop = false;
            if self.sh.automapactive {
                self.automap.stop();
                self.sh.automapactive = false;
                self.game.viewactive = true;
            }
        }
        if self.game.wi_pending {
            self.game.wi_pending = false;
            self.wi.start(&self.game);
        }
        if self.game.finale_pending {
            self.game.finale_pending = false;
            self.finale.start(&mut self.game);
        }
        if self.game.pause_changed {
            self.game.pause_changed = false;
        }
    }

    /// G_Ticker
    fn g_ticker(&mut self, cmd: TicCmd) -> Result<(), String> {
        loop {
            self.game.run_game_actions()?;
            self.after_game_actions();
            if self.game.gameaction == GameAction::PlayDemo {
                self.do_play_demo()?;
                self.after_game_actions();
                continue;
            }
            if self.game.gameaction == GameAction::Nothing {
                break;
            }
        }
        // the commands of this tic
        let cp = self.game.consoleplayer;
        for i in 0..MAXPLAYERS {
            if !self.game.playeringame[i] {
                continue;
            }
            if i == cp && !self.game.demoplayback {
                self.game.players[i].cmd = cmd;
            } else if !self.game.demoplayback {
                self.game.players[i].cmd = TicCmd { facing: self.game.players[i].cmd.facing, ..TicCmd::default() };
            }
            if self.game.demoplayback && !self.read_demo_ticcmd(i) {
                return Ok(());
            }
            if self.game.demorecording {
                self.write_demo_ticcmd(i);
                if !self.game.demorecording {
                    return Ok(());
                }
            }
        }
        self.game.process_specials_and_tick();
        if self.trace.is_some() {
            self.trace_msg = self.game.players[self.game.consoleplayer].message.clone();
        }
        self.after_game_actions();
        match self.game.gamestate {
            GameState::Level => {
                self.st.ticker(&mut self.game);
                self.automap.ticker(&self.game);
                self.hud.ticker(&mut self.game, &self.settings, &self.sh);
            }
            GameState::Intermission => self.wi.ticker(&mut self.game),
            GameState::Finale => self.finale.ticker(&mut self.game),
            GameState::DemoScreen => {
                self.pagetic -= 1;
                if self.pagetic < 0 {
                    self.advancedemo = true;
                }
            }
        }
        self.after_game_actions();
        Ok(())
    }

    // ---------------- the picture ----------------

    pub fn palette(&self) -> usize {
        if self.game.gamestate == GameState::Level {
            self.st.palette(&self.game)
        } else {
            0
        }
    }

    /// D_Display: draws the picture into self.screen (a running melt advances by one tic).
    pub fn display(&mut self) {
        if self.nodrawers {
            return;
        }
        if self.wipe.active() {
            let mut out = Screen::default();
            let done = self.wipe.tick(&self.wipe_end, &mut out, 1);
            self.screen = if done { Screen { pixels: self.wipe_end.pixels.clone() } } else { out };
            self.menu.drawer(&self.game, &self.gfx, &mut self.screen, &mut self.sh, &self.settings);
            self.last_screen.pixels.copy_from_slice(&self.screen.pixels);
            return;
        }
        let gs = self.game.gamestate;
        let wipe = (Some(gs) != self.wipegamestate || self.force_wipe || self.finale.wipe_request) && !self.timingdemo;
        self.force_wipe = false;
        self.finale.wipe_request = false;
        self.wipegamestate = Some(gs);
        self.render_frame();
        if wipe {
            self.wipe.start(&self.last_screen, &mut self.game.rng);
            self.wipe_end.pixels.copy_from_slice(&self.screen.pixels);
            let mut out = Screen::default();
            self.wipe.tick(&self.wipe_end, &mut out, 0);
            self.screen = out;
        }
        self.last_screen.pixels.copy_from_slice(&self.screen.pixels);
    }

    fn render_frame(&mut self) {
        self.screen.clear(0);
        let g = &mut self.game;
        match g.gamestate {
            GameState::Level => {
                if g.gametic > 0 {
                    if self.sh.automapactive {
                        self.automap.drawer(g, &self.gfx, &mut self.screen);
                    } else {
                        let ptr = if self.mouse_aims { Some((self.pointer.0.round() as i32, self.pointer.1.round() as i32)) } else { None };
                        self.topdown.draw(g, &self.gfx, &mut self.screen, self.settings.zoom, ptr, self.settings.screenblocks, self.settings.detail_low);
                    }
                    self.st.drawer(g, &self.gfx, &mut self.screen);
                    self.hud.drawer(g, &self.gfx, &mut self.screen, &self.sh);
                }
            }
            GameState::Intermission => self.wi.drawer(g, &self.gfx, &mut self.screen),
            GameState::Finale => self.finale.drawer(g, &self.gfx, &mut self.screen),
            GameState::DemoScreen => {
                if let Some(p) = self.gfx.patch(&self.pagename) {
                    self.screen.draw_patch_lo(0, 0, &p);
                }
            }
        }
        if self.game.paused {
            if let Some(p) = self.gfx.patch("M_PAUSE") {
                self.screen.draw_patch_lo(126, 4, &p);
            }
        }
        self.menu.drawer(&self.game, &self.gfx, &mut self.screen, &mut self.sh, &self.settings);
        self.game.menuactive = self.sh.menuactive;
    }

    pub fn wipe_active(&self) -> bool {
        self.wipe.active()
    }
}

/// Parses a script of test input: lines "tic down|up <key>", "tic mouse dx dy buttons", "tic shot file", "tic quit".
pub fn parse_script(text: &str) -> Vec<(i64, ScriptAction)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 2 || w[0].starts_with('#') {
            continue;
        }
        let Ok(t) = w[0].parse::<i64>() else { continue };
        let a = match w[1] {
            "down" | "up" if w.len() >= 3 => {
                let k = key_by_name(w[2]);
                if w[1] == "down" {
                    ScriptAction::Event(Event::KeyDown(k))
                } else {
                    ScriptAction::Event(Event::KeyUp(k))
                }
            }
            "mouse" if w.len() >= 5 => ScriptAction::Event(Event::Mouse { dx: w[2].parse().unwrap_or(0), dy: w[3].parse().unwrap_or(0), buttons: w[4].parse().unwrap_or(0) }),
            "shot" if w.len() >= 3 => ScriptAction::Shot(w[2].to_string()),
            "exit" => ScriptAction::Exit(false),
            "secret" => ScriptAction::Exit(true),
            "quit" => ScriptAction::Quit,
            _ => continue,
        };
        out.push((t, a));
    }
    out.sort_by_key(|a| a.0);
    out
}

pub fn key_by_name(n: &str) -> i32 {
    match n {
        "up" => KEY_UPARROW,
        "down" => KEY_DOWNARROW,
        "left" => KEY_LEFTARROW,
        "right" => KEY_RIGHTARROW,
        "ctrl" => KEY_RCTRL,
        "alt" => KEY_RALT,
        "shift" => KEY_RSHIFT,
        "space" => ' ' as i32,
        "enter" => KEY_ENTER,
        "esc" => KEY_ESCAPE,
        "tab" => KEY_TAB,
        "minus" => KEY_MINUS,
        "equals" => KEY_EQUALS,
        "backspace" => KEY_BACKSPACE,
        "pause" => KEY_PAUSE,
        "comma" => ',' as i32,
        "period" => '.' as i32,
        _ if n.len() >= 2 && n.starts_with('f') && n[1..].parse::<i32>().is_ok() => {
            let f: i32 = n[1..].parse().unwrap();
            match f {
                1..=10 => KEY_F1 + f - 1,
                11 => KEY_F11,
                _ => KEY_F12,
            }
        }
        _ => n.chars().next().map(|c| c as i32).unwrap_or(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(map: i32) -> Option<App> {
        app_in("freedoom2.wad", 1, map)
    }

    fn app_in(iwad: &str, episode: i32, map: i32) -> Option<App> {
        let dir = std::env::var("DOOM_IWAD_DIR").unwrap_or_else(|_| format!("{}/spec/iwads", std::env::var("HOME").unwrap_or_default()));
        let wad = crate::wad::Wad::load(&format!("{}/{}", dir, iwad)).ok()?;
        let mut a = App::new(Rc::new(wad));
        a.game.nomonsters = true;
        a.game.init_new(Skill::Medium, episode, map).unwrap();
        Some(a)
    }

    /// The end of an episode of freedoom1: intermission, then the text, which stays.
    #[test]
    fn episode_end() {
        let Some(mut a) = app_in("freedoom1.wad", 1, 8) else { return };
        let mut seen = vec![];
        states(&mut a, 50, &mut seen);
        a.game.exit_level();
        for _ in 0..12 {
            let k = a.settings.key_use;
            press(&mut a, k);
            states(&mut a, 40, &mut seen);
        }
        states(&mut a, 2000, &mut seen);
        // after E?M8 the original goes to the victory text without an intermission
        assert_eq!(seen, vec![GameState::Level, GameState::Finale]);
    }

    fn run(a: &mut App, n: usize) {
        for _ in 0..n {
            a.tic();
            a.display();
        }
    }

    /// VARIANT §3.3: the wanted facing becomes the body's angle at the start of a level and after being reborn.
    #[test]
    fn wanted_facing_follows_new_bodies() {
        let Some(mut a) = app(2) else { return };
        run(&mut a, 60);
        let cp = a.game.consoleplayer;
        assert_eq!(a.wanted_facing, 16384, "MAP02 starts facing north");
        assert_eq!(a.game.players[cp].cmd.facing, 16384);
        // aim east, then die
        a.post_event(Event::KeyDown(a.settings.key_aimright));
        run(&mut a, 2);
        a.post_event(Event::KeyUp(a.settings.key_aimright));
        assert_eq!(a.wanted_facing, 0);
        let mo = a.game.players[cp].mo.unwrap();
        a.game.damage_mobj(mo, None, None, 1000);
        run(&mut a, 40);
        assert_eq!(a.game.players[cp].playerstate, PlayerState::Dead);
        a.post_event(Event::KeyDown(a.settings.key_use));
        run(&mut a, 2);
        a.post_event(Event::KeyUp(a.settings.key_use));
        run(&mut a, 60);
        assert_eq!(a.game.players[cp].playerstate, PlayerState::Live);
        assert_eq!(a.game.players[cp].health, 100);
        assert_eq!(a.wanted_facing, 16384, "reborn body faces the start's angle");
        assert_eq!(a.game.mo(a.game.players[cp].mo.unwrap()).angle, 16384 << 16);
    }

    fn states(a: &mut App, n: usize, out: &mut Vec<GameState>) {
        for _ in 0..n {
            a.tic();
            a.display();
            if out.last() != Some(&a.game.gamestate) {
                out.push(a.game.gamestate);
            }
        }
    }

    fn press(a: &mut App, k: i32) {
        a.post_event(Event::KeyDown(k));
        run(a, 2);
        a.post_event(Event::KeyUp(k));
    }

    /// Level exit, intermission, the text after MAP06 and the next level, recorded and played back.
    #[test]
    fn exit_intermission_finale_recorded() {
        let dir = std::env::temp_dir().join(format!("doomrs-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let demo = dir.join("exit.lmp");
        let (ta, tb) = (dir.join("a.trace"), dir.join("b.trace"));
        let Some(mut a) = app(6) else { return };
        a.game.nomonsters = false;
        a.game.init_new(Skill::Medium, 1, 6).unwrap();
        a.trace = Some(std::io::BufWriter::new(std::fs::File::create(&ta).unwrap()));
        a.begin_recording(demo.to_str().unwrap());
        let mut seen = vec![];
        a.post_event(Event::KeyDown(a.settings.key_up));
        states(&mut a, 70, &mut seen);
        a.post_event(Event::KeyUp(a.settings.key_up));
        // the exit is forced at a known game tic, and at the same tic of the playback below
        let exit_tic = a.game.gametic;
        a.game.exit_level();
        states(&mut a, 40, &mut seen);
        for _ in 0..12 {
            let k = a.settings.key_use;
            press(&mut a, k);
            states(&mut a, 40, &mut seen);
        }
        states(&mut a, 100, &mut seen);
        eprintln!("seen {:?} map {}", seen, a.game.gamemap);
        assert_eq!(a.game.gamemap, 7);
        assert_eq!(seen, vec![GameState::Level, GameState::Intermission, GameState::Finale, GameState::Level]);
        a.post_event(Event::KeyDown(a.settings.key_right));
        states(&mut a, 30, &mut seen);
        a.check_demo_status();
        drop(a.trace.take());
        let Some(mut b) = app(1) else { return };
        b.singledemo = true;
        b.deferred_play_demo(demo.to_str().unwrap(), true);
        b.trace = Some(std::io::BufWriter::new(std::fs::File::create(&tb).unwrap()));
        while !b.quit {
            if b.game.gametic == exit_tic && b.game.gamestate == GameState::Level && b.game.gamemap == 6 {
                b.game.exit_level();
            }
            b.tic();
            b.display();
        }
        drop(b.trace.take());
        let strip = |t: String| t.lines().filter(|l| l.contains(" lt=")).map(|l| l.split(" wf=").next().unwrap().to_string()).collect::<Vec<_>>();
        let la = strip(std::fs::read_to_string(&ta).unwrap());
        let lb = strip(std::fs::read_to_string(&tb).unwrap());
        assert!(la.len() > 200);
        assert_eq!(la, lb);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
