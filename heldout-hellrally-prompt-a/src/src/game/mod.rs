//! Game logic: no window system dependencies.

pub mod ai;
pub mod kart;
pub mod level;
pub mod nav;
pub mod specials;
pub mod world;

use crate::assets::Assets;
use crate::info::Info;
use crate::wad::Wad;
use kart::{Phase, Race, POINTS};
use std::sync::Arc;
use world::World;

pub const BT_FIRE: u8 = 1;
pub const BT_DRIFT: u8 = 2;
pub const BT_USE: u8 = 4;
pub const BT_LOOKBACK: u8 = 8;

/// One tic of player input. throttle: -100..100, steer: -127..127 (positive = left).
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct TicCmd {
    pub throttle: i8,
    pub steer: i8,
    pub buttons: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GameState {
    Level,
    Results { tics: i32 },
    Text { text: String, flat: String, tics: i32, next: Option<(i32, i32)> },
    Done,
}

pub struct Game {
    pub wad: Arc<Wad>,
    pub info: Arc<Info>,
    pub assets: Arc<Assets>,
    pub state: GameState,
    pub world: Option<World>,
    pub race: Option<Race>,
    pub episode: i32,
    pub map: i32,
    pub skill: i32,
    pub points: [i32; 8],
    pub gametic: i32,
    pub level_cmds: Vec<TicCmd>,
    pub level_start_points: [i32; 8],
    pub prev_buttons: u8,
    pub log: Vec<String>,
    pub results: Vec<usize>,
    pub qualified: bool,
    pub awarded: [i32; 8],
    pub last_cmd: TicCmd,
}

impl Game {
    pub fn new(wad: Arc<Wad>, info: Arc<Info>, assets: Arc<Assets>) -> Game {
        Game {
            wad,
            info,
            assets,
            state: GameState::Done,
            world: None,
            race: None,
            episode: 1,
            map: 1,
            skill: 2,
            points: [0; 8],
            gametic: 0,
            level_cmds: Vec::new(),
            level_start_points: [0; 8],
            prev_buttons: 0,
            log: Vec::new(),
            results: Vec::new(),
            qualified: false,
            awarded: [0; 8],
            last_cmd: TicCmd::default(),
        }
    }

    pub fn doom2(&self) -> bool {
        self.wad.is_doom2
    }

    pub fn map_name(&self, ep: i32, map: i32) -> String {
        if self.doom2() {
            format!("MAP{:02}", map)
        } else {
            format!("E{}M{}", ep, map)
        }
    }

    pub fn level_title(&self) -> String {
        let key = if self.doom2() { format!("HUSTR_{}", self.map) } else { format!("HUSTR_E{}M{}", self.episode, self.map) };
        let s = self.info.string(&key);
        if s.is_empty() {
            self.map_name(self.episode, self.map)
        } else {
            s
        }
    }

    pub fn sky_name(&self) -> String {
        if self.doom2() {
            if self.map < 12 {
                "SKY1".into()
            } else if self.map < 21 {
                "SKY2".into()
            } else {
                "SKY3".into()
            }
        } else {
            format!("SKY{}", self.episode.clamp(1, 4))
        }
    }

    pub fn par_time(&self) -> Option<i32> {
        if self.doom2() {
            self.info.pars.get(&(0, self.map)).copied()
        } else {
            self.info.pars.get(&(self.episode, self.map)).copied()
        }
    }

    pub fn map_exists(&self, ep: i32, map: i32) -> bool {
        self.wad.find(&self.map_name(ep, map)).is_some()
    }

    pub fn new_game(&mut self, ep: i32, map: i32, skill: i32) -> Result<(), String> {
        self.points = [0; 8];
        self.skill = skill.clamp(0, 4);
        self.load_level(ep, map)
    }

    pub fn load_level(&mut self, ep: i32, map: i32) -> Result<(), String> {
        let name = self.map_name(ep, map);
        let level = level::Level::load(&self.wad, &self.assets, &name)?;
        let mut w = World::new(self.info.clone(), level, self.assets.sky_flat);
        w.init_specials(&self.assets);
        let race = Race::new(&mut w, self.skill, &self.assets.flat_names);
        self.episode = ep;
        self.map = map;
        self.world = Some(w);
        self.race = Some(race);
        self.state = GameState::Level;
        self.level_cmds.clear();
        self.level_start_points = self.points;
        self.awarded = [0; 8];
        Ok(())
    }

    /// Run one game tic with the player's command.
    pub fn tick(&mut self, cmd: TicCmd) {
        self.gametic += 1;
        self.last_cmd = cmd;
        let pressed = cmd.buttons & !self.prev_buttons;
        self.prev_buttons = cmd.buttons;
        match self.state.clone() {
            GameState::Level => {
                let (w, race) = match (self.world.as_mut(), self.race.as_mut()) {
                    (Some(w), Some(r)) => (w, r),
                    _ => return,
                };
                ai::rubber_band(race);
                let mut cmds = [TicCmd::default(); 8];
                for k in 0..race.karts.len() {
                    cmds[k] = if race.karts[k].autopilot { ai::ai_cmd(race, w, k) } else { cmd };
                }
                // the player's effective command (the autopilot's, when driving for them)
                self.last_cmd = cmds[0];
                self.level_cmds.push(cmds[0]);
                race.tick(w, &cmds);
                if race.phase == Phase::Over && race.over_timer >= 70 {
                    self.finish_race();
                }
            }
            GameState::Results { tics } => {
                // the world keeps animating behind the results
                if let (Some(w), Some(race)) = (self.world.as_mut(), self.race.as_mut()) {
                    let mut cmds = [TicCmd::default(); 8];
                    for k in 0..race.karts.len() {
                        cmds[k] = ai::ai_cmd(race, w, k);
                    }
                    race.tick(w, &cmds);
                }
                if tics > 35 && pressed & (BT_FIRE | BT_USE) != 0 {
                    self.advance();
                } else {
                    self.state = GameState::Results { tics: tics + 1 };
                }
            }
            GameState::Text { text, flat, tics, next } => {
                if tics > 35 && pressed & (BT_FIRE | BT_USE) != 0 {
                    match next {
                        Some((e, m)) => {
                            if self.load_level(e, m).is_err() {
                                self.state = GameState::Done;
                            }
                        }
                        None => self.state = GameState::Done,
                    }
                } else {
                    self.state = GameState::Text { text, flat, tics: tics + 1, next };
                }
            }
            GameState::Done => {}
        }
    }

    fn finish_race(&mut self) {
        let race = self.race.as_ref().unwrap();
        self.results = race.finish_order.clone();
        for (place, &k) in self.results.iter().enumerate() {
            self.awarded[k] = POINTS[place.min(7)];
            self.points[k] += POINTS[place.min(7)];
        }
        self.qualified = race.qualified();
        if let Some(r) = self.race.as_mut() {
            r.karts[0].autopilot = true;
        }
        self.state = GameState::Results { tics: 0 };
    }

    fn advance(&mut self) {
        if !self.qualified {
            // try again
            self.points = self.level_start_points;
            let (e, m) = (self.episode, self.map);
            if self.load_level(e, m).is_err() {
                self.state = GameState::Done;
            }
            return;
        }
        let (e, m) = (self.episode, self.map);
        let (text_key, next): (Option<&str>, Option<(i32, i32)>) = if self.doom2() {
            match m {
                6 => (Some("C1TEXT"), Some((1, 7))),
                11 => (Some("C2TEXT"), Some((1, 12))),
                20 => (Some("C3TEXT"), Some((1, 21))),
                30 => (Some("C4TEXT"), None),
                _ => (None, Some((1, m + 1))),
            }
        } else if m >= 8 {
            (Some(["E1TEXT", "E2TEXT", "E3TEXT", "E4TEXT"][(e - 1).clamp(0, 3) as usize]), None)
        } else {
            (None, Some((e, m + 1)))
        };
        let next = next.filter(|&(ne, nm)| self.map_exists(ne, nm));
        if let Some(key) = text_key {
            let flat = if self.doom2() {
                match m {
                    6 => "SLIME16",
                    11 => "RROCK14",
                    20 => "RROCK07",
                    _ => "RROCK17",
                }
            } else {
                ["FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3"][(e - 1).clamp(0, 3) as usize]
            };
            self.state = GameState::Text { text: self.info.string(key), flat: flat.into(), tics: 0, next };
            return;
        }
        match next {
            Some((ne, nm)) => {
                if self.load_level(ne, nm).is_err() {
                    self.state = GameState::Done;
                }
            }
            None => self.state = GameState::Done,
        }
    }

    pub fn take_sounds(&mut self) -> Vec<world::SoundEvent> {
        match self.world.as_mut() {
            Some(w) => std::mem::take(&mut w.sounds),
            None => Vec::new(),
        }
    }

    // ---------------------------------------------------------------- saved games

    /// A saved game is the level start plus every command since; loading
    /// replays them (the simulation is deterministic).
    pub fn save(&self, desc: &str) -> Vec<u8> {
        let mut out = b"KARTSAV1".to_vec();
        let mut d = desc.as_bytes().to_vec();
        d.resize(24, 0);
        out.extend_from_slice(&d);
        for v in [self.episode, self.map, self.skill] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for v in self.level_start_points {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out.extend_from_slice(&(self.level_cmds.len() as u32).to_le_bytes());
        for c in &self.level_cmds {
            out.push(c.throttle as u8);
            out.push(c.steer as u8);
            out.push(c.buttons);
        }
        out
    }

    pub fn save_description(data: &[u8]) -> Option<String> {
        if data.len() < 32 || &data[0..8] != b"KARTSAV1" {
            return None;
        }
        Some(String::from_utf8_lossy(&data[8..32]).trim_end_matches('\0').to_string())
    }

    pub fn load(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() < 32 + 12 + 32 + 4 || &data[0..8] != b"KARTSAV1" {
            return Err("not a saved game".into());
        }
        let rd = |p: usize| i32::from_le_bytes([data[p], data[p + 1], data[p + 2], data[p + 3]]);
        let (e, m, sk) = (rd(32), rd(36), rd(40));
        let mut pts = [0; 8];
        for (i, p) in pts.iter_mut().enumerate() {
            *p = rd(44 + i * 4);
        }
        let n = rd(76) as usize;
        if data.len() < 80 + n * 3 {
            return Err("truncated saved game".into());
        }
        self.skill = sk;
        self.points = pts;
        self.load_level(e, m)?;
        self.prev_buttons = 0;
        for i in 0..n {
            let p = 80 + i * 3;
            let c = TicCmd { throttle: data[p] as i8, steer: data[p + 1] as i8, buttons: data[p + 2] };
            self.tick(c);
            self.take_sounds();
            if self.state != GameState::Level {
                break;
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------- demos

pub struct Demo {
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub cmds: Vec<TicCmd>,
}

pub const DEMO_VERSION: u8 = 1;

impl Demo {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = b"KRT".to_vec();
        out.push(DEMO_VERSION);
        out.push(self.skill as u8);
        out.push(self.episode as u8);
        out.push(self.map as u8);
        for c in &self.cmds {
            let t = if c.throttle == -128 { -127 } else { c.throttle };
            out.push(t as u8);
            out.push(c.steer as u8);
            out.push(c.buttons);
        }
        out.push(0x80);
        out
    }
    pub fn from_bytes(d: &[u8]) -> Result<Demo, String> {
        if d.len() < 7 || &d[0..3] != b"KRT" {
            return Err("not a kart demo".into());
        }
        if d[3] != DEMO_VERSION {
            return Err(format!("demo version {} not supported", d[3]));
        }
        let mut cmds = Vec::new();
        let mut p = 7;
        while p < d.len() && d[p] != 0x80 && p + 2 < d.len() {
            cmds.push(TicCmd { throttle: d[p] as i8, steer: d[p + 1] as i8, buttons: d[p + 2] });
            p += 3;
        }
        Ok(Demo { skill: d[4] as i32, episode: d[5] as i32, map: d[6] as i32, cmds })
    }
}
