//! The game application: title, menus, races, results, saving, demos.
//! Independent of the window system: it consumes abstract input events and produces
//! paletted frames and sound requests.
use crate::game::demo::Demo;
use crate::game::{ordinal, Phase, RaceSetup, TicCmd, World, BT_DRIFT, BT_FIRE, BT_LOOKBACK, BT_RESCUE, TICRATE};
use crate::gfx::Gfx;
use crate::info::Info;
use crate::level::Level;
use crate::render::camera::ChaseCam;
use crate::render::hud::{self, draw_text, draw_text_centered, fmt_time, Tint};
use crate::render::{automap, Frame, Renderer};
use crate::sound::Play;
use crate::wad::Wad;
use std::collections::HashSet;
use std::sync::Arc;

pub const SCREEN_W: usize = 640;
pub const SCREEN_H: usize = 400;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Escape,
    Tab,
    Space,
    Ctrl,
    Shift,
    Alt,
    Backspace,
    Pause,
    Minus,
    Equals,
    F(u8),
    Char(char),
    MouseL,
    MouseR,
    MouseM,
}

#[derive(Clone, Copy, Debug)]
pub enum Ev {
    Down(Key),
    Up(Key),
    MouseMove(i32, i32),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Title,
    Race,
    Results,
    Finale,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Page {
    Main,
    Episode,
    Skill,
    Options,
    Load,
    Save,
    Quit,
    EndRace,
}

struct Menu {
    page: Page,
    cursor: usize,
}

pub struct Settings {
    pub mouse_sens: i32, // 0..9
    pub sfx_volume: i32, // 0..15
    pub engine_sound: bool,
    pub mouse_steer: bool,
}

pub struct App {
    pub wad: Wad,
    pub info: Arc<Info>,
    pub gfx: Gfx,
    pub game: u8,
    pub state: State,
    pub world: Option<World>,
    pub cam: ChaseCam,
    pub rend: Renderer,
    pub frame: Frame,
    pub episode: u8,
    pub map: u8,
    pub skill: u8,
    pub attempt: u32,
    pub seed: u32,
    pub cmds: Vec<TicCmd>,
    pub demo_play: Option<(Demo, usize)>,
    pub demo_record: Option<String>,
    /// computer drives the player's kart (for test recordings)
    pub autoplay: bool,
    /// world checksum and tic when the last race ended
    pub last_checksum: Option<(u64, i32)>,
    pub last_stats: String,
    pub last_player: String,
    pub quit_after_race: bool,
    pub quit_after_demo: bool,
    menu: Option<Menu>,
    pub automap: bool,
    am_scale: f32,
    held: HashSet<Key>,
    mouse_dx: i32,
    steer_tics: i32,
    pub sounds: Vec<Play>,
    pub engine: (usize, f32, f32),
    pub settings: Settings,
    pub paused: bool,
    pub quit: bool,
    pub tic: i32,
    state_tic: i32,
    pub attract: bool,
    pal_red: i32,
    pal_bonus: i32,
    results: Vec<(String, u8, i32, usize)>,
    qualified: bool,
    msg: Option<(i32, String)>,
    pub demo_done: bool,
    pub savedir: String,
    last_item: crate::game::Item,
}

pub fn map_lump(game: u8, ep: u8, map: u8) -> String {
    if game == 2 {
        format!("MAP{:02}", map)
    } else {
        format!("E{}M{}", ep, map)
    }
}

impl App {
    pub fn new(wad: Wad) -> App {
        let mut info = Info::new();
        if let Some(d) = wad.get("DEHACKED") {
            let r = crate::deh::apply(&mut info, &String::from_utf8_lossy(d));
            eprintln!("DEHACKED lump: {} things, {} frames, {} strings, {} pars, {} other changes", r.things, r.frames, r.strings, r.pars, r.other);
        }
        let gfx = Gfx::load(&wad, &info.sprnames);
        let game = if wad.find("MAP01").is_some() && wad.find("E1M1").is_none() { 2 } else { 1 };
        App {
            wad,
            info: Arc::new(info),
            gfx,
            game,
            state: State::Title,
            world: None,
            cam: ChaseCam::default(),
            rend: Renderer::new(SCREEN_W, SCREEN_H),
            frame: Frame::new(SCREEN_W, SCREEN_H),
            episode: 1,
            map: 1,
            skill: 2,
            attempt: 0,
            seed: 0,
            cmds: Vec::new(),
            demo_play: None,
            demo_record: None,
            autoplay: false,
            last_checksum: None,
            last_stats: String::new(),
            last_player: String::new(),
            quit_after_race: false,
            quit_after_demo: false,
            menu: None,
            automap: false,
            am_scale: 0.25,
            held: HashSet::new(),
            mouse_dx: 0,
            steer_tics: 0,
            sounds: Vec::new(),
            engine: (0, 0.0, 1.0),
            settings: Settings { mouse_sens: 5, sfx_volume: 10, engine_sound: true, mouse_steer: true },
            paused: false,
            quit: false,
            tic: 0,
            state_tic: 0,
            attract: false,
            pal_red: 0,
            pal_bonus: 0,
            results: Vec::new(),
            qualified: false,
            msg: None,
            demo_done: false,
            savedir: ".".into(),
            last_item: crate::game::Item::None,
        }
    }

    pub fn map_title(&self) -> String {
        let key = if self.game == 2 { format!("HUSTR_{}", self.map) } else { format!("HUSTR_E{}M{}", self.episode, self.map) };
        let lump = map_lump(self.game, self.episode, self.map);
        let t = self.info.strings.get(&key).cloned().unwrap_or(lump.clone());
        // strip the "E1M1: " prefix
        match t.find(':') {
            Some(p) if p < 8 => format!("{}: {}", lump, t[p + 1..].trim()),
            _ => t,
        }
    }

    pub fn has_map(&self, ep: u8, map: u8) -> bool {
        self.wad.find(&map_lump(self.game, ep, map)).is_some()
    }

    fn sky_for(&self) -> usize {
        let name = if self.game == 2 {
            if self.map < 12 {
                "SKY1"
            } else if self.map < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        } else {
            ["SKY1", "SKY2", "SKY3", "SKY4"][(self.episode.max(1) - 1).min(3) as usize]
        };
        self.gfx.tex(name)
    }

    /// Start a race on the current map.
    pub fn start_race(&mut self, seed: Option<u32>) -> Result<(), String> {
        let lump = map_lump(self.game, self.episode, self.map);
        let lv = Level::load(&self.wad, &self.gfx, &lump)?;
        let seed = seed.unwrap_or_else(|| (self.episode as u32 * 7919 + self.map as u32 * 104729 + self.attempt * 15485863) ^ 0x5eed);
        self.seed = seed;
        let w = World::new(self.info.clone(), lv, &RaceSetup { game: self.game, episode: self.episode, map: self.map, skill: self.skill, seed });
        self.world = Some(w);
        self.cam = ChaseCam::default();
        self.rend.sky_tex = self.sky_for();
        self.cmds.clear();
        self.state = State::Race;
        self.state_tic = 0;
        self.automap = false;
        self.paused = false;
        self.pal_red = 0;
        self.pal_bonus = 0;
        self.last_item = crate::game::Item::None;
        Ok(())
    }

    pub fn new_game(&mut self, ep: u8, skill: u8) {
        self.episode = ep;
        self.map = 1;
        self.skill = skill;
        self.attempt = 0;
        self.attract = false;
        self.demo_play = None;
        if let Err(e) = self.start_race(None) {
            eprintln!("{}", e);
            self.state = State::Title;
        }
    }

    pub fn play_demo(&mut self, d: Demo) -> Result<(), String> {
        if d.game != self.game {
            return Err("demo was recorded with another IWAD".into());
        }
        self.episode = d.episode;
        self.map = d.map;
        self.skill = d.skill;
        let seed = d.seed;
        self.start_race(Some(seed))?;
        self.demo_play = Some((d, 0));
        Ok(())
    }

    fn sfx(&mut self, name: &str) {
        let n = self.info.sfxnames.iter().position(|s| s == name).unwrap_or(0);
        self.sounds.push(Play { sfx: n, volume: 1.0, sep: 0.0, pitch: 1.0, origin: -1 });
    }

    // ------------------------------------------------------------------ input
    pub fn event(&mut self, ev: Ev) {
        match ev {
            Ev::Down(k) => {
                let fresh = !self.held.contains(&k);
                self.held.insert(k);
                if fresh {
                    self.key_pressed(k);
                }
            }
            Ev::Up(k) => {
                self.held.remove(&k);
            }
            Ev::MouseMove(dx, _) => {
                self.mouse_dx += dx;
            }
        }
    }

    fn key_pressed(&mut self, k: Key) {
        if self.menu.is_some() {
            self.menu_key(k);
            return;
        }
        match self.state {
            State::Title => {
                if self.attract {
                    self.attract = false;
                    self.world = None;
                    self.state = State::Title;
                }
                self.open_menu(Page::Main);
            }
            State::Race => match k {
                Key::Escape => self.open_menu(Page::Main),
                Key::Tab => self.automap = !self.automap,
                Key::Pause | Key::Char('p') => self.paused = !self.paused,
                Key::Minus => self.am_scale = (self.am_scale / 1.25).max(0.05),
                Key::Equals => self.am_scale = (self.am_scale * 1.25).min(1.5),
                Key::F(2) => self.open_menu(Page::Save),
                Key::F(3) => self.open_menu(Page::Load),
                Key::F(4) => self.open_menu(Page::Options),
                Key::F(10) => self.open_menu(Page::Quit),
                _ => {
                    if self.demo_play.is_some() && !self.quit_after_demo && matches!(k, Key::Enter | Key::Space) {
                        self.open_menu(Page::Main);
                    }
                }
            },
            State::Results => {
                if matches!(k, Key::Enter | Key::Space | Key::Ctrl | Key::MouseL | Key::Escape) && self.state_tic > 20 {
                    if k == Key::Escape {
                        self.open_menu(Page::Main);
                    } else {
                        self.advance_after_results();
                    }
                }
            }
            State::Finale => {
                if self.state_tic > 35 {
                    self.state = State::Title;
                    self.state_tic = 0;
                    self.world = None;
                }
            }
        }
    }

    fn open_menu(&mut self, p: Page) {
        self.menu = Some(Menu { page: p, cursor: 0 });
        self.sfx("swtchn");
    }

    fn menu_items(&self, p: Page) -> usize {
        match p {
            Page::Main => 5,
            Page::Episode => (1..=4).filter(|&e| self.has_map(e, 1)).count(),
            Page::Skill => 5,
            Page::Options => 5,
            Page::Load | Page::Save => 6,
            Page::Quit | Page::EndRace => 0,
        }
    }

    fn menu_key(&mut self, k: Key) {
        let Some(m) = &mut self.menu else { return };
        let page = m.page;
        let n = self.menu_items(page);
        match (page, k) {
            (Page::Quit, Key::Char('y')) => {
                self.quit = true;
                return;
            }
            (Page::EndRace, Key::Char('y')) => {
                self.menu = None;
                self.world = None;
                self.demo_play = None;
                self.state = State::Title;
                self.state_tic = 0;
                return;
            }
            (Page::Quit | Page::EndRace, _) => {
                self.menu = None;
                self.sfx("swtchx");
                return;
            }
            _ => {}
        }
        let m = self.menu.as_mut().unwrap();
        match k {
            Key::Up => {
                m.cursor = (m.cursor + n - 1) % n.max(1);
                self.sfx("pstop");
            }
            Key::Down => {
                m.cursor = (m.cursor + 1) % n.max(1);
                self.sfx("pstop");
            }
            Key::Escape | Key::Backspace => {
                let back = match page {
                    Page::Episode | Page::Options | Page::Load | Page::Save => Some(Page::Main),
                    Page::Skill => Some(if self.game == 1 { Page::Episode } else { Page::Main }),
                    _ => None,
                };
                match back {
                    Some(p) if k == Key::Backspace => {
                        self.menu = Some(Menu { page: p, cursor: 0 });
                    }
                    _ => {
                        self.menu = None;
                    }
                }
                self.sfx("swtchx");
            }
            Key::Left | Key::Right if page == Page::Options => {
                let d = if k == Key::Left { -1 } else { 1 };
                match m.cursor {
                    0 => self.settings.mouse_sens = (self.settings.mouse_sens + d).clamp(0, 9),
                    1 => self.settings.sfx_volume = (self.settings.sfx_volume + d).clamp(0, 15),
                    2 => self.settings.engine_sound = !self.settings.engine_sound,
                    3 => self.settings.mouse_steer = !self.settings.mouse_steer,
                    _ => {}
                }
                self.sfx("stnmov");
            }
            Key::Enter | Key::Space | Key::MouseL => {
                let c = m.cursor;
                self.sfx("pistol");
                match page {
                    Page::Main => match c {
                        0 => {
                            if self.game == 1 {
                                self.menu = Some(Menu { page: Page::Episode, cursor: 0 })
                            } else {
                                self.menu = Some(Menu { page: Page::Skill, cursor: 2 })
                            }
                        }
                        1 => self.menu = Some(Menu { page: Page::Options, cursor: 0 }),
                        2 => self.menu = Some(Menu { page: Page::Load, cursor: 0 }),
                        3 => {
                            if self.state == State::Race && self.demo_play.is_none() && !self.attract {
                                self.menu = Some(Menu { page: Page::Save, cursor: 0 })
                            } else {
                                self.msg = Some((self.tic, "YOU CAN ONLY SAVE DURING A RACE".into()));
                                self.menu = None;
                            }
                        }
                        _ => self.menu = Some(Menu { page: Page::Quit, cursor: 0 }),
                    },
                    Page::Episode => {
                        self.episode = (c + 1) as u8;
                        self.menu = Some(Menu { page: Page::Skill, cursor: 2 });
                    }
                    Page::Skill => {
                        self.menu = None;
                        let ep = if self.game == 1 { self.episode } else { 1 };
                        self.new_game(ep, c as u8);
                    }
                    Page::Options => {
                        if c == 4 {
                            if self.state == State::Race {
                                self.menu = Some(Menu { page: Page::EndRace, cursor: 0 });
                            }
                        }
                    }
                    Page::Load => {
                        self.menu = None;
                        match self.load_game(c) {
                            Ok(()) => self.msg = Some((self.tic, "GAME LOADED".into())),
                            Err(e) => self.msg = Some((self.tic, e)),
                        }
                    }
                    Page::Save => {
                        self.menu = None;
                        match self.save_game(c) {
                            Ok(()) => self.msg = Some((self.tic, "GAME SAVED".into())),
                            Err(e) => self.msg = Some((self.tic, e)),
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ saving (replay based)
    pub fn save_path(&self, slot: usize) -> String {
        format!("{}/kartsav{}.dsg", self.savedir, slot)
    }

    pub fn slot_desc(&self, slot: usize) -> Option<String> {
        let d = std::fs::read(self.save_path(slot)).ok()?;
        if d.len() < 40 || &d[0..4] != b"KSAV" {
            return None;
        }
        Some(String::from_utf8_lossy(&d[16..40]).trim_end_matches('\0').to_string())
    }

    pub fn save_game(&mut self, slot: usize) -> Result<(), String> {
        let Some(w) = &self.world else { return Err("NOT IN A RACE".into()) };
        let mut v = b"KSAV".to_vec();
        v.extend_from_slice(&[1, self.game, self.episode, self.map, self.skill, 0, 0, 0]);
        v.extend_from_slice(&self.seed.to_le_bytes());
        let lap = w.karts[0].lap.min(crate::game::LAPS);
        let desc = format!("{} LAP {} {}", map_lump(self.game, self.episode, self.map), lap, fmt_time(w.race_tic));
        let mut db = desc.into_bytes();
        db.resize(24, 0);
        v.extend_from_slice(&db);
        v.extend_from_slice(&self.attempt.to_le_bytes());
        for c in &self.cmds {
            v.extend_from_slice(&[c.throttle as u8, c.steer as u8, c.buttons]);
        }
        std::fs::write(self.save_path(slot), v).map_err(|e| e.to_string())
    }

    pub fn load_game(&mut self, slot: usize) -> Result<(), String> {
        let d = std::fs::read(self.save_path(slot)).map_err(|_| "EMPTY SLOT".to_string())?;
        if d.len() < 44 || &d[0..4] != b"KSAV" || d[4] != 1 {
            return Err("BAD SAVE FILE".into());
        }
        if d[5] != self.game {
            return Err("SAVE IS FOR ANOTHER IWAD".into());
        }
        self.episode = d[6];
        self.map = d[7];
        self.skill = d[8];
        let seed = u32::from_le_bytes([d[12], d[13], d[14], d[15]]);
        self.attempt = u32::from_le_bytes([d[40], d[41], d[42], d[43]]);
        self.attract = false;
        self.demo_play = None;
        self.start_race(Some(seed))?;
        let mut o = 44;
        let w = self.world.as_mut().unwrap();
        while o + 3 <= d.len() {
            let c = TicCmd { throttle: d[o] as i8, steer: d[o + 1] as i8, buttons: d[o + 2] };
            w.tick(c);
            self.cmds.push(c);
            o += 3;
        }
        w.sounds.clear();
        self.cam = ChaseCam::default();
        let w = self.world.as_ref().unwrap();
        self.cam.update(w, 0, false);
        Ok(())
    }

    // ------------------------------------------------------------------ ticking
    fn build_cmd(&mut self) -> TicCmd {
        let h = |k: &[Key]| k.iter().any(|x| self.held.contains(x));
        let mut c = TicCmd::default();
        if h(&[Key::Up, Key::Char('w')]) {
            c.throttle = 1;
        }
        if h(&[Key::Down, Key::Char('s')]) {
            c.throttle = if c.throttle == 1 { 0 } else { -1 };
        }
        let mut steer = 0.0f64;
        let l = h(&[Key::Left, Key::Char('a')]);
        let r = h(&[Key::Right, Key::Char('d')]);
        if l != r {
            self.steer_tics += 1;
            let v = if self.steer_tics < 5 { 0.6 } else { 1.0 };
            steer = if l { -v } else { v };
        } else {
            self.steer_tics = 0;
        }
        if self.settings.mouse_steer {
            steer += self.mouse_dx as f64 * (0.004 + 0.003 * self.settings.mouse_sens as f64);
        }
        self.mouse_dx = 0;
        c.steer = (steer.clamp(-1.0, 1.0) * 127.0).round() as i8;
        if h(&[Key::Shift, Key::MouseR, Key::Char('x')]) {
            c.buttons |= BT_DRIFT;
        }
        if h(&[Key::Ctrl, Key::Space, Key::MouseL]) {
            c.buttons |= BT_FIRE;
        }
        if h(&[Key::Char('c'), Key::MouseM, Key::Alt]) {
            c.buttons |= BT_LOOKBACK;
        }
        if h(&[Key::Char('r')]) {
            c.buttons |= BT_RESCUE;
        }
        c
    }

    /// Advance one tic (1/35 s).
    pub fn tick(&mut self) {
        self.tic += 1;
        self.state_tic += 1;
        if self.menu.is_some() && (self.state != State::Race || self.demo_play.is_none() && !self.attract) {
            self.engine.1 = 0.0;
            if self.state == State::Race {
                return; // single player: the menu pauses the race
            }
        }
        match self.state {
            State::Title => {
                if self.state_tic == 35 * 8 && self.menu.is_none() {
                    // attract mode: a race between eight computer drivers
                    self.attract = true;
                    let (e, m) = if self.game == 2 { (1, 1 + (self.tic as u32 / 300 % 3) as u8) } else { (1, 1 + (self.tic as u32 / 300 % 3) as u8) };
                    self.episode = e;
                    self.map = m;
                    if self.start_race(Some(self.tic as u32)).is_ok() {
                        self.world.as_mut().unwrap().autopilot = true;
                    }
                }
            }
            State::Race => self.tick_race(),
            _ => {}
        }
        if self.pal_red > 0 {
            self.pal_red -= 1;
        }
        if self.pal_bonus > 0 {
            self.pal_bonus -= 1;
        }
    }

    fn tick_race(&mut self) {
        if self.paused {
            self.engine.1 = 0.0;
            return;
        }
        let cmd = if let Some((d, i)) = &mut self.demo_play {
            if *i >= d.tics.len() {
                self.demo_done = true;
                self.demo_play = None;
                if self.quit_after_demo {
                    self.quit = true;
                    return;
                }
                self.state = State::Title;
                self.state_tic = 0;
                self.world = None;
                return;
            }
            let c = d.tics[*i];
            *i += 1;
            c
        } else {
            self.build_cmd()
        };
        let Some(w) = self.world.as_mut() else { return };
        let before_spin = w.karts[0].spin;
        let playing = self.demo_play.is_some();
        w.player_ai = self.autoplay && !playing;
        w.tick(cmd);
        let cmd = if w.player_ai { w.last_player_cmd } else { cmd };
        self.cmds.push(cmd);
        let lookback = cmd.buttons & BT_LOOKBACK != 0;
        let w = self.world.as_ref().unwrap();
        self.cam.update(w, 0, lookback);
        if w.karts[0].spin > 0 && before_spin == 0 {
            self.pal_red = 10;
        }
        if w.karts[0].item != crate::game::Item::None && self.last_item == crate::game::Item::None {
            self.pal_bonus = 6;
        }
        self.last_item = w.karts[0].item;
        // sounds
        let evs: Vec<crate::game::SoundEv> = self.world.as_mut().unwrap().sounds.drain(..).collect();
        let w = self.world.as_ref().unwrap();
        for e in evs {
            let (vol, sep) = if e.kart == 0 || e.kart == -2 {
                (1.0, 0.0)
            } else {
                let dx = e.x - self.cam.x;
                let dy = e.y - self.cam.y;
                let dist = dx.hypot(dy);
                if dist > 1200.0 {
                    continue;
                }
                let vol = if dist < 160.0 { 1.0 } else { (1200.0 - dist) / (1200.0 - 160.0) };
                let ang = crate::game::norm_angle(dy.atan2(dx) - self.cam.angle);
                (vol as f32, (-ang.sin() * 0.75) as f32)
            };
            let origin = if e.kart >= 0 { e.kart as i64 } else { -1 };
            self.sounds.push(Play { sfx: e.sfx, volume: vol * self.settings.sfx_volume as f32 / 15.0, sep, pitch: 1.0, origin });
        }
        // engine
        let k = &w.karts[0];
        let rev = if w.phase == Phase::Countdown && cmd.throttle > 0 { 10.0 } else { k.speed() };
        let saw = self.info.sfxnames.iter().position(|s| s == "sawidl").unwrap_or(0);
        let vol = if self.settings.engine_sound && !k.finished { 0.10 + 0.08 * (rev / 20.0).min(1.0) as f32 } else { 0.0 };
        self.engine = (saw, vol * self.settings.sfx_volume as f32 / 15.0, (0.55 + rev / 20.0 * 0.9) as f32);
        // end of race
        if w.phase == Phase::Done {
            self.finish_race();
        }
        if self.attract && self.state_tic > 35 * 45 {
            self.attract = false;
            self.world = None;
            self.state = State::Title;
            self.state_tic = 0;
        }
    }

    /// Writes the demo being recorded (also called when quitting mid-race).
    pub fn flush_demo(&mut self) {
        if self.world.is_none() {
            return;
        }
        if let Some(path) = self.demo_record.take() {
            let d = Demo { game: self.game, episode: self.episode, map: self.map, skill: self.skill, seed: self.seed, tics: self.cmds.clone() };
            match std::fs::write(&path, d.to_bytes()) {
                Ok(()) => eprintln!("demo recorded: {}", path),
                Err(e) => eprintln!("demo not written: {}", e),
            }
        }
    }

    fn finish_race(&mut self) {
        let w = self.world.as_ref().unwrap();
        self.results = w.standings().iter().map(|&(i, t)| (w.karts[i].name.clone(), w.karts[i].color, t, i)).collect();
        self.qualified = w.qualified();
        self.last_checksum = Some((w.checksum(), w.tic as i32));
        self.last_stats = w.stats.iter().map(|(k, v)| format!("{}={}", k, v)).collect::<Vec<_>>().join(" ");
        let p = &w.karts[0];
        self.last_player = format!("player place {} time {} laps {:?} qualified {}", p.place, p.finish_tic, p.lap_tics, w.qualified());
        self.flush_demo();
        if self.quit_after_race {
            self.quit = true;
        }
        if self.demo_play.is_some() || self.attract {
            // demos end with their race
            self.demo_done = true;
            self.demo_play = None;
            if self.quit_after_demo {
                self.quit = true;
            }
            self.attract = false;
            self.world = None;
            self.state = State::Title;
            self.state_tic = 0;
            return;
        }
        self.state = State::Results;
        self.state_tic = 0;
        self.engine.1 = 0.0;
    }

    fn advance_after_results(&mut self) {
        if self.qualified {
            let last = if self.game == 2 { 30 } else { 8 };
            if self.map >= last || !self.has_map(self.episode, self.map + 1) {
                self.state = State::Finale;
                self.state_tic = 0;
                self.world = None;
                return;
            }
            self.map += 1;
            self.attempt = 0;
        } else {
            self.attempt += 1;
        }
        if let Err(e) = self.start_race(None) {
            eprintln!("{}", e);
            self.state = State::Title;
        }
    }

    // ------------------------------------------------------------------ drawing
    pub fn palette(&self) -> &[[u8; 3]; 256] {
        let p = if self.pal_red > 0 {
            1 + (self.pal_red / 4).min(7) as usize
        } else if self.pal_bonus > 0 {
            9 + (self.pal_bonus / 2).min(3) as usize
        } else {
            0
        };
        &self.gfx.palettes[p.min(self.gfx.palettes.len() - 1)]
    }

    pub fn draw(&mut self) {
        let s = (SCREEN_H / 200) as i32;
        match self.state {
            State::Title => {
                if let Some(p) = self.gfx.pic("TITLEPIC").cloned() {
                    hud::draw_pic_scaled(&mut self.frame, &p, 0.0, 0.0, s as f32, Tint::None, false);
                } else {
                    self.frame.pix.iter_mut().for_each(|p| *p = 0);
                }
                if self.menu.is_none() && (self.state_tic / 20) % 2 == 0 {
                    draw_text_centered(&mut self.frame, &self.gfx, "GOREKART - PRESS ANY KEY", SCREEN_W as i32 / 2, SCREEN_H as i32 - 30 * s, s, Tint::Gold);
                }
            }
            State::Race => {
                let Some(w) = self.world.as_ref() else { return };
                self.gfx.animate(w.tic as u32);
                self.rend.tic = w.tic as u32;
                let view = self.cam.view(SCREEN_H);
                self.rend.render(&mut self.frame, &self.gfx, w, view);
                if self.automap {
                    hud::shade(&mut self.frame, &self.gfx, 0, 0, SCREEN_W as i32, SCREEN_H as i32, 26);
                    automap::draw(&mut self.frame, w, 0, self.am_scale, true, w.tic);
                }
                let title = self.map_title();
                hud::draw_race_hud(&mut self.frame, &self.gfx, w, 0, &title);
                if self.demo_play.is_some() || self.attract {
                    draw_text_centered(&mut self.frame, &self.gfx, "DEMO", SCREEN_W as i32 / 2, SCREEN_H as i32 - 30 * s, s, Tint::Gold);
                }
                if self.paused {
                    if let Some(p) = self.gfx.pic("M_PAUSE").cloned() {
                        hud::draw_pic_scaled(&mut self.frame, &p, (SCREEN_W as f32 - p.w as f32 * s as f32) / 2.0, 8.0 * s as f32, s as f32, Tint::None, false);
                    }
                }
            }
            State::Results => self.draw_results(),
            State::Finale => self.draw_finale(),
        }
        self.draw_menu();
        if let Some((t, m)) = &self.msg {
            if self.tic - t < 70 {
                let m = m.clone();
                draw_text_centered(&mut self.frame, &self.gfx, &m, SCREEN_W as i32 / 2, 2 * s, s, Tint::None);
            }
        }
    }

    fn draw_background(&mut self) {
        let s = (SCREEN_H / 200) as f32;
        let name = if self.game == 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", (self.episode.max(1) - 1).min(2)) };
        if let Some(p) = self.gfx.pic(&name).cloned() {
            hud::draw_pic_scaled(&mut self.frame, &p, 0.0, 0.0, s, Tint::None, false);
        } else {
            self.frame.pix.iter_mut().for_each(|p| *p = 0);
        }
    }

    fn draw_results(&mut self) {
        self.draw_background();
        let s = (SCREEN_H / 200) as i32;
        let wdt = SCREEN_W as i32;
        let title = self.map_title();
        let (gfx, f) = (&self.gfx, &mut self.frame);
        hud::shade(f, gfx, 30 * s, 8 * s, wdt - 60 * s, 184 * s, 20);
        draw_text_centered(f, gfx, &title, wdt / 2, 14 * s, s, Tint::Gold);
        if let Some(p) = gfx.pic("WIF") {
            hud::draw_pic_scaled(f, p, (wdt / 2 - p.w * s / 2) as f32, (27 * s) as f32, s as f32, Tint::None, false);
        }
        let y0 = 50 * s;
        for (row, (name, color, t, ki)) in self.results.iter().enumerate() {
            let y = y0 + row as i32 * 13 * s;
            let tint = if *ki == 0 { Tint::Green } else { Tint::None };
            hud::fill(f, 60 * s, y + s, 4 * s, 7 * s, color + 4);
            draw_text(f, gfx, &ordinal(row + 1), 70 * s, y, s, tint);
            draw_text(f, gfx, name, 100 * s, y, s, tint);
            let ts = if *t >= 0 { fmt_time(*t) } else { "--:--.--".to_string() };
            draw_text(f, gfx, &ts, 220 * s, y, s, tint);
        }
        let msg = if self.qualified { "YOU QUALIFY! PRESS ENTER FOR THE NEXT TRACK" } else { "TOP THREE GO ON. PRESS ENTER TO RACE AGAIN" };
        if (self.state_tic / 16) % 2 == 0 || self.state_tic < 35 {
            draw_text_centered(f, gfx, msg, wdt / 2, 160 * s + 8 * s, s, if self.qualified { Tint::Green } else { Tint::None });
        }
        let par = self.info.pars.get(&(if self.game == 2 { 0 } else { self.episode as i32 }, self.map as i32)).copied();
        if let Some(p) = par {
            if p > 0 {
                draw_text_centered(f, gfx, &format!("PAR {}", fmt_time(p * TICRATE as i32 * 3 / 4)), wdt / 2, 152 * s, s, Tint::Gray);
            }
        }
    }

    fn draw_finale(&mut self) {
        let s = (SCREEN_H / 200) as i32;
        let flat = if self.game == 2 { "SLIME16" } else { ["FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3"][(self.episode.max(1) - 1).min(3) as usize] };
        let fi = self.gfx.flat(flat);
        let fl = self.gfx.flats[fi].clone();
        for y in 0..SCREEN_H {
            for x in 0..SCREEN_W {
                self.frame.pix[y * SCREEN_W + x] = fl[((y / s as usize) & 63) * 64 + ((x / s as usize) & 63)];
            }
        }
        let text = if self.game == 2 {
            "YOU HAVE RACED THROUGH EVERY TRACK\nAND LEFT THE MONSTERS IN YOUR DUST.\n\nTHE CUP IS YOURS!"
        } else {
            "EPISODE COMPLETE!\n\nYOU OUTRACED EVERY MONSTER IN\nTHE EPISODE. THE CUP IS YOURS!"
        };
        let shown: String = text.chars().take((self.state_tic / 2) as usize).collect();
        draw_text(&mut self.frame, &self.gfx, &shown, 30 * s, 40 * s, s, Tint::None);
    }

    fn draw_menu(&mut self) {
        let Some(m) = &self.menu else { return };
        let (page, cursor) = (m.page, m.cursor);
        let s = (SCREEN_H / 200) as f32;
        let si = s as i32;
        let gfx = &self.gfx;
        let f = &mut self.frame;
        hud::shade(f, gfx, 0, 0, SCREEN_W as i32, SCREEN_H as i32, if page == Page::Main { 12 } else { 21 });
        let pic = |f: &mut Frame, name: &str, x: i32, y: i32| {
            if let Some(p) = gfx.pic(name) {
                hud::draw_pic_scaled(f, p, x as f32 * s, y as f32 * s, s, Tint::None, true);
            }
        };
        let skull = if (self.tic / 8) % 2 == 0 { "M_SKULL1" } else { "M_SKULL2" };
        match page {
            Page::Main => {
                pic(f, "M_DOOM", 94, 2);
                for (i, n) in ["M_NGAME", "M_OPTION", "M_LOADG", "M_SAVEG", "M_QUITG"].iter().enumerate() {
                    pic(f, n, 97, 64 + i as i32 * 16);
                }
                pic(f, skull, 65, 59 + cursor as i32 * 16);
            }
            Page::Episode => {
                pic(f, "M_EPISOD", 54, 38);
                let n = (1..=4).filter(|&e| self.wad.find(&map_lump(1, e, 1)).is_some()).count();
                for i in 0..n {
                    pic(f, &format!("M_EPI{}", i + 1), 48, 63 + i as i32 * 16);
                }
                pic(f, skull, 16, 58 + cursor as i32 * 16);
            }
            Page::Skill => {
                pic(f, "M_NEWG", 96, 14);
                pic(f, "M_SKILL", 54, 38);
                for (i, n) in ["M_JKILL", "M_ROUGH", "M_HURT", "M_ULTRA", "M_NMARE"].iter().enumerate() {
                    pic(f, n, 48, 63 + i as i32 * 16);
                }
                pic(f, skull, 16, 58 + cursor as i32 * 16);
            }
            Page::Options => {
                pic(f, "M_OPTTTL", 108, 15);
                let st = &self.settings;
                let items = [
                    format!("MOUSE SPEED   {}", st.mouse_sens),
                    format!("SOUND VOLUME  {}", st.sfx_volume),
                    format!("ENGINE SOUND  {}", if st.engine_sound { "ON" } else { "OFF" }),
                    format!("MOUSE STEERS  {}", if st.mouse_steer { "ON" } else { "OFF" }),
                    "END RACE".to_string(),
                ];
                for (i, t) in items.iter().enumerate() {
                    draw_text(f, gfx, t, 80 * si, (60 + i as i32 * 16) * si, si, Tint::None);
                }
                pic(f, skull, 48, 55 + cursor as i32 * 16);
                draw_text_centered(f, gfx, "LEFT/RIGHT TO CHANGE", SCREEN_W as i32 / 2, 150 * si, si, Tint::Gray);
            }
            Page::Load | Page::Save => {
                pic(f, if page == Page::Load { "M_LOADG" } else { "M_SAVEG" }, 72, 28);
                for i in 0..6 {
                    let y = 54 + i as i32 * 16;
                    pic(f, "M_LSLEFT", 72, y + 7);
                    for j in 0..24 {
                        pic(f, "M_LSCNTR", 80 + j * 8, y + 7);
                    }
                    pic(f, "M_LSRGHT", 80 + 24 * 8, y + 7);
                    let d = {
                        let p = format!("{}/kartsav{}.dsg", self.savedir, i);
                        std::fs::read(p).ok().filter(|d| d.len() >= 40 && &d[0..4] == b"KSAV").map(|d| String::from_utf8_lossy(&d[16..40]).trim_end_matches('\0').to_string())
                    };
                    let txt = d.unwrap_or_else(|| "EMPTY SLOT".to_string());
                    draw_text(f, gfx, &txt, 82 * si, (y + 1) * si, si, Tint::None);
                }
                pic(f, skull, 48, 54 + cursor as i32 * 16 - 5);
            }
            Page::Quit => {
                draw_text_centered(f, gfx, "ARE YOU SURE YOU WANT TO QUIT\nTHIS GREAT RACE?\n\n(PRESS Y TO QUIT)", SCREEN_W as i32 / 2, 80 * si, si, Tint::None);
            }
            Page::EndRace => {
                draw_text_centered(f, gfx, "ARE YOU SURE YOU WANT TO\nEND THIS RACE?\n\n(PRESS Y)", SCREEN_W as i32 / 2, 80 * si, si, Tint::None);
            }
        }
    }

    /// Write the current frame as a PNG (4:3 aspect).
    pub fn screenshot(&self, path: &str) -> std::io::Result<()> {
        let rgb = self.frame.to_rgb(self.palette());
        let (w, h) = (SCREEN_W, SCREEN_H * 6 / 5);
        let mut out = vec![0u8; w * h * 3];
        for y in 0..h {
            let sy = y * SCREEN_H / h;
            out[y * w * 3..(y + 1) * w * 3].copy_from_slice(&rgb[sy * w * 3..(sy + 1) * w * 3]);
        }
        std::fs::write(path, crate::png::encode_rgb(w, h, &out))
    }

    pub fn menu_open(&self) -> bool {
        self.menu.is_some()
    }
    pub fn wants_mouse_grab(&self) -> bool {
        self.state == State::Race && self.menu.is_none() && !self.paused && self.demo_play.is_none()
    }
}
