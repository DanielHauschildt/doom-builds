//! Menus, in the style of the original (graphics from the IWAD).

use crate::render::draw::*;
use crate::render::Frame;
use crate::assets::Assets;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Main,
    Episode,
    Skill,
    Options,
    Load,
    Save,
    Help,
}

#[derive(Clone, Debug, PartialEq)]
pub enum MenuAction {
    None,
    NewGame { episode: i32, skill: i32 },
    Load(usize),
    Save(usize, String),
    Quit,
    Close,
    Sound(&'static str),
}

pub struct Menu {
    pub active: bool,
    pub page: Page,
    pub cursor: usize,
    pub episode: i32,
    pub skull_tic: i32,
    pub prompt: Option<(String, PromptKind)>,
    pub editing: Option<(usize, String)>,
    pub slots: Vec<String>,
    pub sfx_volume: i32,
    pub mouse_sens: i32,
    pub camera_far: bool,
    pub doom2: bool,
    pub episodes: i32,
    pub can_save: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PromptKind {
    Quit,
    Nightmare,
    Info,
}

pub enum MKey {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Back,
    Backspace,
    Char(char),
    Yes,
    No,
}

impl Menu {
    pub fn new(doom2: bool, episodes: i32) -> Menu {
        Menu {
            active: false,
            page: Page::Main,
            cursor: 0,
            episode: 1,
            skull_tic: 0,
            prompt: None,
            editing: None,
            slots: vec![String::new(); 6],
            sfx_volume: 8,
            mouse_sens: 5,
            camera_far: false,
            doom2,
            episodes,
            can_save: false,
        }
    }

    pub fn open(&mut self) {
        self.active = true;
        self.page = Page::Main;
        self.cursor = 0;
    }

    fn items(&self) -> usize {
        match self.page {
            Page::Main => 5,
            Page::Episode => self.episodes as usize,
            Page::Skill => 5,
            Page::Options => 3,
            Page::Load | Page::Save => 6,
            Page::Help => 1,
        }
    }

    pub fn tick(&mut self) {
        self.skull_tic += 1;
    }

    pub fn key(&mut self, k: MKey) -> MenuAction {
        if let Some((_, kind)) = self.prompt.clone() {
            match k {
                MKey::Yes | MKey::Enter if kind != PromptKind::Info => {
                    self.prompt = None;
                    return match kind {
                        PromptKind::Quit => MenuAction::Quit,
                        PromptKind::Nightmare => {
                            self.active = false;
                            MenuAction::NewGame { episode: self.episode, skill: 4 }
                        }
                        PromptKind::Info => MenuAction::None,
                    };
                }
                _ => {
                    self.prompt = None;
                    return MenuAction::Sound("swtchx");
                }
            }
        }
        if let Some((slot, mut text)) = self.editing.take() {
            match k {
                MKey::Enter => {
                    self.active = false;
                    self.slots[slot] = text.clone();
                    return MenuAction::Save(slot, text);
                }
                MKey::Back => return MenuAction::Sound("swtchx"),
                MKey::Backspace => {
                    text.pop();
                }
                MKey::Char(c) => {
                    if text.len() < 23 && (c.is_ascii_alphanumeric() || " .-!?".contains(c)) {
                        text.push(c.to_ascii_uppercase());
                    }
                }
                _ => {}
            }
            self.editing = Some((slot, text));
            return MenuAction::None;
        }
        let n = self.items();
        match k {
            MKey::Up => {
                self.cursor = (self.cursor + n - 1) % n;
                MenuAction::Sound("pstop")
            }
            MKey::Down => {
                self.cursor = (self.cursor + 1) % n;
                MenuAction::Sound("pstop")
            }
            MKey::Left | MKey::Right => {
                let d = if matches!(k, MKey::Left) { -1 } else { 1 };
                if self.page == Page::Options {
                    match self.cursor {
                        0 => self.sfx_volume = (self.sfx_volume + d).clamp(0, 15),
                        1 => self.mouse_sens = (self.mouse_sens + d).clamp(0, 9),
                        _ => self.camera_far = !self.camera_far,
                    }
                    return MenuAction::Sound("stnmov");
                }
                MenuAction::None
            }
            MKey::Back => {
                match self.page {
                    Page::Main | Page::Help => self.active = false,
                    Page::Skill if !self.doom2 => {
                        self.page = Page::Episode;
                        self.cursor = (self.episode - 1) as usize;
                    }
                    _ => {
                        self.page = Page::Main;
                        self.cursor = 0;
                    }
                }
                MenuAction::Sound("swtchx")
            }
            MKey::Enter => self.select(),
            _ => MenuAction::None,
        }
    }

    fn select(&mut self) -> MenuAction {
        match self.page {
            Page::Main => match self.cursor {
                0 => {
                    if self.doom2 {
                        self.page = Page::Skill;
                        self.cursor = 2;
                    } else {
                        self.page = Page::Episode;
                        self.cursor = 0;
                    }
                    MenuAction::Sound("pistol")
                }
                1 => {
                    self.page = Page::Options;
                    self.cursor = 0;
                    MenuAction::Sound("pistol")
                }
                2 => {
                    self.page = Page::Load;
                    self.cursor = 0;
                    MenuAction::Sound("pistol")
                }
                3 => {
                    if !self.can_save {
                        self.prompt = Some(("you can't save if you aren't racing!\n\npress a key.".into(), PromptKind::Info));
                        return MenuAction::Sound("oof");
                    }
                    self.page = Page::Save;
                    self.cursor = 0;
                    MenuAction::Sound("pistol")
                }
                _ => {
                    self.prompt = Some(("are you sure you want to\nquit this great race?\n\n(press y to quit)".into(), PromptKind::Quit));
                    MenuAction::Sound("pistol")
                }
            },
            Page::Episode => {
                self.episode = self.cursor as i32 + 1;
                self.page = Page::Skill;
                self.cursor = 2;
                MenuAction::Sound("pistol")
            }
            Page::Skill => {
                if self.cursor == 4 {
                    self.prompt = Some(("are you sure? the monsters\ndrive way too fast.\n\npress y or n.".into(), PromptKind::Nightmare));
                    return MenuAction::Sound("pistol");
                }
                self.active = false;
                MenuAction::NewGame { episode: if self.doom2 { 1 } else { self.episode }, skill: self.cursor as i32 }
            }
            Page::Options => MenuAction::None,
            Page::Load => {
                if self.slots[self.cursor].is_empty() {
                    return MenuAction::Sound("oof");
                }
                self.active = false;
                MenuAction::Load(self.cursor)
            }
            Page::Save => {
                let cur = self.slots[self.cursor].clone();
                self.editing = Some((self.cursor, cur));
                MenuAction::Sound("pistol")
            }
            Page::Help => {
                self.active = false;
                MenuAction::Close
            }
        }
    }

    pub fn draw(&self, fb: &mut Frame, gfx: &mut Gfx, assets: &Assets) {
        if self.page == Page::Help {
            draw_help(fb, gfx, assets);
            return;
        }
        let pic = |gfx: &mut Gfx, fb: &mut Frame, name: &str, x: f32, y: f32| {
            if let Some(p) = gfx.get(name) {
                let p = p.clone();
                draw_pic(fb, &p, x, y);
            }
        };
        let (x, y0, title): (f32, f32, Option<&str>) = match self.page {
            Page::Main => (97.0, 64.0, Some("M_DOOM")),
            Page::Episode => (48.0, 63.0, Some("M_EPISOD")),
            Page::Skill => (48.0, 63.0, Some("M_NEWG")),
            Page::Options => (60.0, 37.0, Some("M_OPTTTL")),
            Page::Load => (80.0, 54.0, Some("M_LOADG")),
            Page::Save => (80.0, 54.0, Some("M_SAVEG")),
            Page::Help => (0.0, 0.0, None),
        };
        match self.page {
            Page::Main => pic(gfx, fb, "M_DOOM", 94.0, 2.0),
            Page::Episode => pic(gfx, fb, "M_EPISOD", 54.0, 38.0),
            Page::Skill => {
                pic(gfx, fb, "M_NEWG", 96.0, 14.0);
                pic(gfx, fb, "M_SKILL", 54.0, 38.0);
            }
            Page::Options => pic(gfx, fb, "M_OPTTTL", 108.0, 15.0),
            Page::Load => pic(gfx, fb, "M_LOADG", 72.0, 28.0),
            Page::Save => pic(gfx, fb, "M_SAVEG", 72.0, 28.0),
            Page::Help => {}
        }
        let _ = title;
        let step = 16.0;
        match self.page {
            Page::Main => {
                for (i, n) in ["M_NGAME", "M_OPTION", "M_LOADG", "M_SAVEG", "M_QUITG"].iter().enumerate() {
                    pic(gfx, fb, n, x, y0 + i as f32 * step);
                }
            }
            Page::Episode => {
                for i in 0..self.episodes {
                    pic(gfx, fb, &format!("M_EPI{}", i + 1), x, y0 + i as f32 * step);
                }
            }
            Page::Skill => {
                for (i, n) in ["M_JKILL", "M_ROUGH", "M_HURT", "M_ULTRA", "M_NMARE"].iter().enumerate() {
                    pic(gfx, fb, n, x, y0 + i as f32 * step);
                }
            }
            Page::Options => {
                pic(gfx, fb, "M_SFXVOL", x, y0);
                thermo(fb, gfx, x, y0 + step, 16, self.sfx_volume);
                pic(gfx, fb, "M_MSENS", x, y0 + step * 2.0);
                thermo(fb, gfx, x, y0 + step * 3.0, 10, self.mouse_sens);
                draw_text(fb, gfx, x, y0 + step * 4.0 + 4.0, if self.camera_far { "CAMERA: FAR" } else { "CAMERA: NEAR" });
            }
            Page::Load | Page::Save => {
                for i in 0..6 {
                    let yy = y0 + i as f32 * step;
                    pic(gfx, fb, "M_LSLEFT", x - 8.0, yy + 7.0);
                    for j in 0..24 {
                        pic(gfx, fb, "M_LSCNTR", x + j as f32 * 8.0, yy + 7.0);
                    }
                    pic(gfx, fb, "M_LSRGHT", x + 24.0 * 8.0, yy + 7.0);
                    let txt = match &self.editing {
                        Some((s, t)) if *s == i => format!("{}_", t),
                        _ => {
                            if self.slots[i].is_empty() {
                                "EMPTY SLOT".to_string()
                            } else {
                                self.slots[i].clone()
                            }
                        }
                    };
                    draw_text(fb, gfx, x, yy, &txt);
                }
            }
            Page::Help => {}
        }
        // skull cursor (options rows map to the thermometer labels)
        let row = match self.page {
            Page::Options => [0.0, 2.0, 4.0][self.cursor.min(2)],
            _ => self.cursor as f32,
        };
        let skull = if (self.skull_tic / 8) % 2 == 0 { "M_SKULL1" } else { "M_SKULL2" };
        pic(gfx, fb, skull, x - 32.0, y0 - 5.0 + row * step);
        if let Some((text, _)) = &self.prompt {
            let lines: Vec<&str> = text.lines().collect();
            let mut y = 100.0 - lines.len() as f32 * 5.0;
            for l in lines {
                draw_text_centered(fb, gfx, y, &l.to_ascii_uppercase(), 1.0, None);
                y += 10.0;
            }
        }
    }
}

fn thermo(fb: &mut Frame, gfx: &mut Gfx, x: f32, y: f32, width: i32, dot: i32) {
    let mut xx = x;
    if let Some(p) = gfx.get("M_THERML") {
        let p = p.clone();
        draw_pic(fb, &p, xx, y);
    }
    xx += 8.0;
    for _ in 0..width {
        if let Some(p) = gfx.get("M_THERMM") {
            let p = p.clone();
            draw_pic(fb, &p, xx, y);
        }
        xx += 8.0;
    }
    if let Some(p) = gfx.get("M_THERMR") {
        let p = p.clone();
        draw_pic(fb, &p, xx, y);
    }
    if let Some(p) = gfx.get("M_THERMO") {
        let p = p.clone();
        draw_pic(fb, &p, x + 8.0 + dot as f32 * 8.0, y);
    }
}

pub fn draw_help(fb: &mut Frame, gfx: &mut Gfx, assets: &Assets) {
    fill_flat(fb, assets, if assets.flat_index.contains_key("FLOOR4_8") { "FLOOR4_8" } else { "FLAT1" });
    shade_rect(fb, assets, 0.0, 0.0, 320.0, 200.0, 12);
    let text = "HOW TO RACE\n\n\
UP / W ............ THROTTLE\n\
DOWN / S .......... BRAKE, REVERSE\n\
LEFT RIGHT / A D .. STEER (OR THE MOUSE)\n\
SHIFT / SPACE ..... DRIFT (HOLD IN A TURN)\n\
CTRL / LEFT MOUSE . FIRE YOUR ITEM\n\
E ................. USE (SWITCHES, DOORS)\n\
Q ................. LOOK BACK\n\
TAB ............... MAP    - = ZOOM\n\
F2 SAVE  F3 LOAD  ESC MENU  PAUSE\n\n\
DRIFT LONG FOR A BLUE, THEN ORANGE\n\
MINI-TURBO. DRIVE THROUGH POWER PACKS\n\
FOR SEEKER ROCKETS, PLASMA, GORE\n\
SLICKS AND TURBOS. THREE LAPS FROM\n\
START TO EXIT. TOP 3 GO ON!";
    draw_text(fb, gfx, 20.0, 14.0, text);
}
