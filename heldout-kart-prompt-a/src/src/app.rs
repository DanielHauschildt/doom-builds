//! The program shell: title, menus, input -> tic commands, demos, saved
//! games, automap, sound triggering. Independent of the window system: the
//! platform layer feeds `Event`s in, calls `tick()` 35 times a second, and
//! shows the paletted frame produced by `render()`.

use crate::assets::Assets;
use crate::game::kart::{Item, Phase, RaceEvent};
use crate::game::{Demo, Game, GameState, TicCmd, BT_DRIFT, BT_FIRE, BT_LOOKBACK, BT_USE};
use crate::info::Info;
use crate::menu::{MKey, Menu, MenuAction, Page};
use crate::render::draw::*;
use crate::render::scene::{self, Automap, ChaseCam, Remaps};
use crate::render::view::ViewRenderer;
use crate::render::Frame;
use crate::sound::{Mixer, SfxCache};
use crate::wad::Wad;
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Escape,
    Backspace,
    Tab,
    Shift,
    Ctrl,
    Alt,
    Space,
    Pause,
    F1,
    F2,
    F3,
    F6,
    F9,
    F12,
    Minus,
    Equals,
    Char(char),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    KeyDown(Key),
    KeyUp(Key),
    MouseMove(i32, i32),
    MouseDown(u8),
    MouseUp(u8),
    Quit,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Title,
    Attract,
    Playing,
    Demo,
}

pub struct App {
    pub wad: Arc<Wad>,
    pub info: Arc<Info>,
    pub assets: Arc<Assets>,
    pub game: Game,
    pub mode: Mode,
    pub menu: Menu,
    pub mixer: Arc<Mutex<Mixer>>,
    sfx: SfxCache,
    gfx: Gfx,
    vr: ViewRenderer,
    pub cam: ChaseCam,
    pub automap: Automap,
    pub automap_on: bool,
    rm: Remaps,
    keys: std::collections::HashSet<Key>,
    mouse_buttons: u8,
    mouse_dx: i32,
    steer_held: i32,
    pub paused: bool,
    pub quit: bool,
    pub title_tics: i32,
    pub recording: Option<(String, Demo)>,
    pub playback: Option<(Demo, usize)>,
    pub save_dir: String,
    pub message: Option<(String, i32)>,
    flash_red: i32,
    flash_bonus: i32,
    pub demo_ended: bool,
    pub frame_w: usize,
    pub frame_h: usize,
    attract_map: i32,
    pub log_events: bool,
    /// the computer drives the player's kart (for recordings and tests)
    pub autopilot: bool,
    pub monitor: Option<crate::rulecheck::Monitor>,
}

impl App {
    pub fn new(wad: Arc<Wad>, info: Arc<Info>, assets: Arc<Assets>, w: usize, h: usize) -> App {
        let game = Game::new(wad.clone(), info.clone(), assets.clone());
        let doom2 = wad.is_doom2;
        let episodes = if doom2 { 1 } else { (1..=4).filter(|&e| wad.find(&format!("E{}M1", e)).is_some()).count() as i32 };
        let mut menu = Menu::new(doom2, episodes.max(1));
        let save_dir = ".".to_string();
        let rm = Remaps::new(&assets.palettes[0]);
        let mut app = App {
            vr: ViewRenderer::new(w, h, &assets.palettes[0]),
            gfx: Gfx::new(wad.clone()),
            sfx: SfxCache::new(wad.clone()),
            wad,
            info,
            assets,
            game,
            mode: Mode::Title,
            menu: Menu::new(doom2, 1),
            mixer: Arc::new(Mutex::new(Mixer::new())),
            cam: ChaseCam::new(),
            automap: Automap::new(),
            automap_on: false,
            rm,
            keys: Default::default(),
            mouse_buttons: 0,
            mouse_dx: 0,
            steer_held: 0,
            paused: false,
            quit: false,
            title_tics: 0,
            recording: None,
            playback: None,
            save_dir,
            message: None,
            flash_red: 0,
            flash_bonus: 0,
            demo_ended: false,
            frame_w: w,
            frame_h: h,
            attract_map: 0,
            log_events: false,
            autopilot: false,
            monitor: None,
        };
        menu.slots = app.read_slots();
        app.menu = menu;
        app
    }

    pub fn set_save_dir(&mut self, dir: &str) {
        self.save_dir = dir.to_string();
        self.menu.slots = self.read_slots();
    }

    fn slot_path(&self, i: usize) -> String {
        format!("{}/kartsav{}.dsg", self.save_dir, i)
    }

    fn read_slots(&self) -> Vec<String> {
        (0..6)
            .map(|i| std::fs::read(self.slot_path(i)).ok().and_then(|d| Game::save_description(&d)).unwrap_or_default())
            .collect()
    }

    // ------------------------------------------------------------ control

    pub fn start_game(&mut self, ep: i32, map: i32, skill: i32) -> Result<(), String> {
        self.stop_sounds();
        self.game.new_game(ep, map, skill)?;
        self.mode = Mode::Playing;
        self.cam = ChaseCam::new();
        self.automap_on = false;
        self.paused = false;
        if let Some((_, d)) = self.recording.as_mut() {
            d.episode = ep;
            d.map = map;
            d.skill = skill;
            d.cmds.clear();
        }
        Ok(())
    }

    pub fn start_recording(&mut self, path: &str) {
        self.recording = Some((path.to_string(), Demo { skill: 2, episode: 1, map: 1, cmds: Vec::new() }));
    }

    pub fn finish_recording(&mut self) {
        if let Some((path, d)) = self.recording.take() {
            match std::fs::write(&path, d.to_bytes()) {
                Ok(_) => eprintln!("Demo recorded: {} ({} tics)", path, d.cmds.len()),
                Err(e) => eprintln!("Could not write demo {}: {}", path, e),
            }
        }
    }

    pub fn play_demo(&mut self, demo: Demo) -> Result<(), String> {
        self.stop_sounds();
        self.game.new_game(demo.episode, demo.map, demo.skill)?;
        self.mode = Mode::Demo;
        self.cam = ChaseCam::new();
        self.playback = Some((demo, 0));
        self.demo_ended = false;
        Ok(())
    }

    fn start_attract(&mut self) {
        // an all-computer race on one of the first levels
        let maps: Vec<(i32, i32)> = if self.wad.is_doom2 { vec![(1, 1), (1, 2), (1, 3)] } else { vec![(1, 1), (1, 3), (1, 2)] };
        let (e, m) = maps[self.attract_map as usize % maps.len()];
        self.attract_map += 1;
        if self.game.new_game(e, m, 2).is_ok() {
            if let Some(r) = self.game.race.as_mut() {
                r.karts[0].autopilot = true;
            }
            self.cam = ChaseCam::new();
            self.mode = Mode::Attract;
            self.title_tics = 0;
        }
    }

    fn stop_sounds(&mut self) {
        if let Ok(mut m) = self.mixer.lock() {
            m.stop_all();
        }
    }

    pub fn start_sound(&mut self, name: &str) {
        if let Some(s) = self.sfx.get(name) {
            if let Ok(mut m) = self.mixer.lock() {
                m.start(s, 1.0, 0.0, None);
            }
        }
    }

    fn do_save(&mut self, slot: usize, desc: &str) {
        let data = self.game.save(desc);
        let path = self.slot_path(slot);
        match std::fs::write(&path, data) {
            Ok(_) => self.message = Some(("GAME SAVED.".into(), 70)),
            Err(_) => self.message = Some(("COULD NOT SAVE GAME!".into(), 70)),
        }
        self.menu.slots = self.read_slots();
    }

    pub fn do_load(&mut self, slot: usize) -> Result<(), String> {
        let data = std::fs::read(self.slot_path(slot)).map_err(|e| e.to_string())?;
        self.stop_sounds();
        self.game.load(&data)?;
        self.mode = Mode::Playing;
        self.cam = ChaseCam::new();
        self.paused = false;
        // a recording continues from a loaded game only as a new recording
        if let Some((_, d)) = self.recording.as_mut() {
            d.cmds.clear();
            d.episode = self.game.episode;
            d.map = self.game.map;
            d.skill = self.game.skill;
        }
        self.message = Some(("GAME LOADED.".into(), 70));
        Ok(())
    }

    // ------------------------------------------------------------ input

    pub fn event(&mut self, ev: Event) {
        match ev {
            Event::Quit => self.quit = true,
            Event::KeyDown(k) => {
                let fresh = self.keys.insert(k);
                // the menu also takes key repeats
                if fresh || self.menu.active {
                    self.key_pressed(k);
                }
            }
            Event::KeyUp(k) => {
                self.keys.remove(&k);
            }
            Event::MouseMove(dx, _) => {
                if self.mode == Mode::Playing && !self.menu.active {
                    self.mouse_dx += dx;
                }
            }
            Event::MouseDown(b) => {
                self.mouse_buttons |= 1 << b;
                if self.menu.active && b == 0 {
                    self.menu_key(MKey::Enter);
                } else if self.menu.active && b == 2 {
                    self.menu_key(MKey::Back);
                }
            }
            Event::MouseUp(b) => self.mouse_buttons &= !(1 << b),
        }
    }

    fn menu_key(&mut self, k: MKey) {
        let act = self.menu.key(k);
        self.menu_action(act);
    }

    fn menu_action(&mut self, act: MenuAction) {
        match act {
            MenuAction::None | MenuAction::Close => {}
            MenuAction::Sound(s) => self.start_sound(s),
            MenuAction::Quit => self.quit = true,
            MenuAction::NewGame { episode, skill } => {
                if self.mode == Mode::Demo || self.mode == Mode::Attract {
                    self.playback = None;
                }
                let map = 1;
                if let Err(e) = self.start_game(episode, map, skill) {
                    self.message = Some((format!("CANNOT START: {}", e).to_ascii_uppercase(), 105));
                }
            }
            MenuAction::Load(slot) => {
                self.playback = None;
                if self.do_load(slot).is_err() {
                    self.message = Some(("CANNOT LOAD THAT GAME.".into(), 70));
                }
            }
            MenuAction::Save(slot, desc) => self.do_save(slot, &desc),
        }
        if let Ok(mut m) = self.mixer.lock() {
            m.volume = self.menu.sfx_volume as f32 / 15.0;
        }
        self.cam.dist = if self.menu.camera_far { 150.0 } else { 112.0 };
        self.cam.height = if self.menu.camera_far { 72.0 } else { 58.0 };
    }

    fn key_pressed(&mut self, k: Key) {
        if self.menu.active {
            let mk = match k {
                Key::Up => MKey::Up,
                Key::Down => MKey::Down,
                Key::Left => MKey::Left,
                Key::Right => MKey::Right,
                Key::Enter => MKey::Enter,
                Key::Escape => MKey::Back,
                Key::Backspace => MKey::Backspace,
                Key::Space => {
                    if self.menu.editing.is_some() {
                        MKey::Char(' ')
                    } else {
                        MKey::Enter
                    }
                }
                Key::Char(c) => {
                    if self.menu.editing.is_some() {
                        MKey::Char(c)
                    } else if c == 'y' {
                        MKey::Yes
                    } else if c == 'n' {
                        MKey::No
                    } else if self.menu.prompt.is_some() {
                        MKey::No
                    } else {
                        return;
                    }
                }
                _ => {
                    if self.menu.prompt.is_some() {
                        MKey::No
                    } else {
                        return;
                    }
                }
            };
            self.menu_key(mk);
            return;
        }
        let racing = self.mode == Mode::Playing;
        match k {
            Key::Escape => {
                self.menu.can_save = racing && self.game.state == GameState::Level;
                self.menu.open();
                self.start_sound("swtchn");
                return;
            }
            Key::F1 => {
                self.menu.can_save = racing && self.game.state == GameState::Level;
                self.menu.open();
                self.menu.page = Page::Help;
                return;
            }
            Key::F2 => {
                self.menu.can_save = racing && self.game.state == GameState::Level;
                self.menu.open();
                if self.menu.can_save {
                    self.menu.page = Page::Save;
                } else {
                    self.menu.key(MKey::Down);
                    self.menu.key(MKey::Down);
                    self.menu.key(MKey::Down);
                    let a = self.menu.key(MKey::Enter);
                    self.menu_action(a);
                }
                self.start_sound("swtchn");
                return;
            }
            Key::F3 => {
                self.menu.open();
                self.menu.page = Page::Load;
                self.start_sound("swtchn");
                return;
            }
            Key::F6 => {
                // quicksave into slot 6
                if racing && self.game.state == GameState::Level {
                    self.do_save(5, "QUICKSAVE");
                }
                return;
            }
            Key::F9 => {
                if self.do_load(5).is_err() {
                    self.message = Some(("NO QUICKSAVE.".into(), 70));
                }
                return;
            }
            _ => {}
        }
        match self.mode {
            Mode::Title | Mode::Attract | Mode::Demo => {
                // any key opens the menu (Doom behaviour)
                if self.mode == Mode::Demo && self.recording.is_none() && self.playback.is_some() {
                    // keep playing behind the menu
                }
                self.menu.can_save = false;
                self.menu.open();
                self.start_sound("swtchn");
            }
            Mode::Playing => match k {
                Key::Pause | Key::Char('p') => self.paused = !self.paused,
                Key::Tab => self.automap_on = !self.automap_on,
                Key::Minus if self.automap_on => self.automap.scale = (self.automap.scale / 1.25).max(0.03),
                Key::Equals if self.automap_on => self.automap.scale = (self.automap.scale * 1.25).min(1.0),
                Key::Char('g') if self.automap_on => self.automap.grid = !self.automap.grid,
                Key::Char('c') => {
                    self.menu.camera_far = !self.menu.camera_far;
                    self.menu_action(MenuAction::None);
                }
                _ => {}
            },
        }
    }

    fn down(&self, k: Key) -> bool {
        self.keys.contains(&k)
    }

    /// Build the player's command from the held keys and mouse.
    pub fn build_cmd(&mut self) -> TicCmd {
        let mut c = TicCmd::default();
        let fwd = self.down(Key::Up) || self.down(Key::Char('w'));
        let back = self.down(Key::Down) || self.down(Key::Char('s'));
        if fwd && !back {
            c.throttle = 100;
        } else if back && !fwd {
            c.throttle = -100;
        }
        let left = self.down(Key::Left) || self.down(Key::Char('a'));
        let right = self.down(Key::Right) || self.down(Key::Char('d'));
        let dir = left as i32 - right as i32;
        // keyboard steering eases in over 6 tics (like Doom's slow turn)
        if dir != 0 {
            self.steer_held += 1;
        } else {
            self.steer_held = 0;
        }
        let mut steer = if self.steer_held < 6 { dir * 80 } else { dir * 127 };
        // mouse steering
        let sens = self.menu.mouse_sens + 5;
        steer -= self.mouse_dx * sens / 2;
        self.mouse_dx = 0;
        c.steer = steer.clamp(-127, 127) as i8;
        if self.down(Key::Ctrl) || self.mouse_buttons & 1 != 0 {
            c.buttons |= BT_FIRE;
        }
        if self.down(Key::Shift) || self.down(Key::Space) || self.mouse_buttons & 4 != 0 {
            c.buttons |= BT_DRIFT;
        }
        if self.down(Key::Char('e')) || self.down(Key::Enter) || self.mouse_buttons & 2 != 0 {
            c.buttons |= BT_USE;
        }
        if self.down(Key::Char('q')) {
            c.buttons |= BT_LOOKBACK;
        }
        c
    }

    // ------------------------------------------------------------ tic

    pub fn tick(&mut self) {
        self.menu.tick();
        if let Some((_, t)) = self.message.as_mut() {
            *t -= 1;
            if *t <= 0 {
                self.message = None;
            }
        }
        match self.mode {
            Mode::Title => {
                self.title_tics += 1;
                if self.title_tics > 35 * 6 && !self.menu.active {
                    self.start_attract();
                }
                self.set_engine(0.0, 0.0, 0.0);
                return;
            }
            Mode::Attract => {
                self.title_tics += 1;
                if self.title_tics > 35 * 40 || self.game.state != GameState::Level {
                    self.mode = Mode::Title;
                    self.title_tics = 0;
                    self.stop_sounds();
                    return;
                }
                self.game.tick(TicCmd::default());
                self.after_tick(false);
                return;
            }
            Mode::Demo => {
                let cmd = match self.playback.as_mut() {
                    Some((d, i)) => {
                        if *i >= d.cmds.len() {
                            None
                        } else {
                            *i += 1;
                            Some(d.cmds[*i - 1])
                        }
                    }
                    None => None,
                };
                match cmd {
                    Some(c) => {
                        self.cam.look_back = c.buttons & BT_LOOKBACK != 0;
                        self.game.tick(c);
                        self.after_tick(true);
                    }
                    None => {
                        self.demo_ended = true;
                        self.playback = None;
                        self.mode = Mode::Title;
                        self.title_tics = 0;
                        self.stop_sounds();
                    }
                }
                return;
            }
            Mode::Playing => {}
        }
        if self.menu.active || self.paused {
            // single player: the game pauses behind the menu
            self.mouse_dx = 0;
            self.set_engine(0.0, 0.0, 0.0);
            return;
        }
        let cmd = self.build_cmd();
        if self.autopilot && self.game.state == GameState::Level {
            if let Some(r) = self.game.race.as_mut() {
                r.karts[0].autopilot = true;
            }
        }
        self.cam.look_back = cmd.buttons & BT_LOOKBACK != 0;
        self.game.tick(cmd);
        if let Some((_, d)) = self.recording.as_mut() {
            d.cmds.push(self.game.last_cmd);
        }
        self.after_tick(true);
        if self.game.state == GameState::Done {
            self.mode = Mode::Title;
            self.title_tics = 0;
            self.menu.open();
        }
    }

    fn set_engine(&mut self, freq: f32, vol: f32, screech: f32) {
        if let Ok(mut m) = self.mixer.lock() {
            m.engine.freq = freq.max(20.0);
            m.engine.vol = vol;
            m.engine.screech = screech;
        }
    }

    fn after_tick(&mut self, player_view: bool) {
        if let Some(m) = self.monitor.as_mut() {
            m.observe(&self.game);
        }
        // camera
        if let (Some(w), Some(r)) = (self.game.world.as_mut(), self.game.race.as_ref()) {
            let follow = if self.mode == Mode::Attract { r.order.first().copied().unwrap_or(0) } else { 0 };
            if follow != self.cam.follow {
                self.cam.init = false;
            }
            self.cam.follow = follow;
            self.cam.update(w, r, follow);
        }
        // palette flashes from race events
        if let Some(r) = self.game.race.as_ref() {
            for e in &r.events {
                match e {
                    RaceEvent::Hit(0, _, _) => self.flash_red = 12,
                    RaceEvent::Pack(0) | RaceEvent::Item(0, _) => self.flash_bonus = 6,
                    _ => {}
                }
            }
        }
        if self.log_events {
            if let Some(r) = self.game.race.as_ref() {
                for e in &r.events {
                    println!("tic {} {:?}", r.tic, e);
                }
            }
        }
        let _ = player_view;
        self.flash_red = (self.flash_red - 1).max(0);
        self.flash_bonus = (self.flash_bonus - 1).max(0);
        self.play_sounds();
    }

    fn play_sounds(&mut self) {
        let evs = self.game.take_sounds();
        let (lx, ly, la) = match (self.game.world.as_ref(), self.game.race.as_ref()) {
            (Some(w), Some(r)) => {
                let m = w.m(r.karts[self.cam.follow].mobj);
                let _ = m;
                (self.cam.x, self.cam.y, self.cam.angle)
            }
            _ => (0.0, 0.0, 0.0),
        };
        let mut starts = Vec::new();
        for e in evs {
            let (vol, sep) = if e.positional {
                let dx = e.x as f64 / 65536.0 - lx;
                let dy = e.y as f64 / 65536.0 - ly;
                let d = (dx * dx + dy * dy).sqrt();
                // Doom: full volume within 160 units, silent beyond 1200
                if d > 1200.0 {
                    continue;
                }
                let v = if d < 160.0 { 1.0 } else { (1200.0 - d) / (1200.0 - 160.0) };
                let ang = dy.atan2(dx) - la;
                let sep = -(ang.sin()) * if d < 64.0 { d / 64.0 } else { 1.0 };
                (v as f32, sep as f32)
            } else {
                (1.0, 0.0)
            };
            if let Some(s) = self.sfx.get(&e.sfx) {
                starts.push((s, vol, sep, e.mobj));
            }
        }
        // engine of the followed kart
        let mut engine = (0.0f32, 0.0f32, 0.0f32);
        if self.game.state == GameState::Level || matches!(self.game.state, GameState::Results { .. }) {
            if let (Some(w), Some(r)) = (self.game.world.as_ref(), self.game.race.as_ref()) {
                let k = &r.karts[self.cam.follow];
                let m = w.m(k.mobj);
                let sp = ((m.momx as f64).hypot(m.momy as f64) / 65536.0) as f32;
                let boost = if k.boost > 0 { 12.0 } else { 0.0 };
                let freq = 38.0 + sp * 5.5 + boost;
                let vol = if r.phase == Phase::Countdown { 0.10 } else { 0.10 + (sp / 30.0).min(0.08) };
                let screech = if k.drift != 0 && sp > 6.0 { 0.10 } else if k.spin > 0 { 0.08 } else { 0.0 };
                engine = (freq, vol, screech);
            }
        }
        if let Ok(mut m) = self.mixer.lock() {
            for (s, v, sep, o) in starts {
                m.start(s, v, sep, o);
            }
            m.engine.freq = engine.0;
            m.engine.vol = engine.1;
            m.engine.screech = engine.2;
        }
    }

    // ------------------------------------------------------------ drawing

    pub fn render(&mut self, fb: &mut Frame) {
        fb.palette = 0;
        match self.mode {
            Mode::Title => {
                let name = if self.gfx.has("TITLEPIC") { "TITLEPIC" } else { "INTERPIC" };
                if let Some(p) = self.gfx.get(name) {
                    let p = p.clone();
                    draw_fullscreen(fb, &p);
                }
                if !self.menu.active && (self.title_tics / 20) % 2 == 0 {
                    shade_rect(fb, &self.assets, 70.0, 176.0, 180.0, 14.0, 16);
                    draw_text_centered(fb, &mut self.gfx, 179.0, "PRESS ANY KEY TO RACE", 1.0, Some(&self.rm.gold));
                }
            }
            _ => {
                if self.automap_on && self.mode == Mode::Playing && self.game.state == GameState::Level {
                    scene::draw_automap(fb, &mut self.gfx, &self.game, &self.automap, &self.rm);
                } else {
                    scene::draw_game(fb, &mut self.vr, &mut self.gfx, &self.assets, &self.game, &self.cam, &self.rm);
                }
                if self.mode == Mode::Attract {
                    shade_rect(fb, &self.assets, 0.0, 186.0, 320.0, 14.0, 16);
                    let t = format!("DEMO RACE - {}", self.game.level_title().to_ascii_uppercase());
                    draw_text_centered(fb, &mut self.gfx, 189.0, &t, 1.0, Some(&self.rm.gold));
                }
                if self.flash_red > 0 {
                    fb.palette = 1 + (self.flash_red as usize / 3).min(7);
                } else if self.flash_bonus > 0 {
                    fb.palette = 9 + (self.flash_bonus as usize / 3).min(3);
                }
                if self.paused && !self.menu.active {
                    if let Some(p) = self.gfx.get("M_PAUSE") {
                        let p = p.clone();
                        draw_pic(fb, &p, 126.0, 60.0);
                    }
                }
            }
        }
        if self.menu.active {
            if self.menu.page != Page::Help {
                shade_all(fb, &self.assets, 16);
            }
            self.menu.draw(fb, &mut self.gfx, &self.assets);
        }
        if let Some((m, _)) = &self.message {
            draw_text(fb, &mut self.gfx, 4.0, 190.0, m);
        }
    }

    /// For the item HUD and tests.
    pub fn player_item(&self) -> Option<Item> {
        self.game.race.as_ref().map(|r| r.karts[0].item)
    }
}
