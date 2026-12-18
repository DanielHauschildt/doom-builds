//! Menus (chapter 10 §4). OWNER: UI-A agent.
use super::keys;
use super::Event;
use crate::game::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MenuId {
    #[default]
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Load,
    Save,
    /// first help page (Doom 1 before Ultimate Doom: `help2`)
    Read1,
    /// last help page
    Read2,
}

const NUM_MENUS: usize = 9;

/// What an item does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    NewGame,
    Options,
    LoadGame,
    SaveGame,
    ReadThis,
    Quit,
    Episode(i32),
    Skill(i32),
    EndGame,
    Messages,
    Detail,
    ScreenSize,
    MouseSens,
    SoundMenu,
    SfxVol,
    MusicVol,
    LoadSlot(i32),
    SaveSlot(i32),
    Read1Next,
    Read2Next,
}

/// Status of an item: -1 empty, 0 can't be chosen, 1 normal, 2 slider.
#[derive(Clone, Debug)]
pub struct Item {
    pub status: i32,
    /// graphic name without `m_` (empty: none)
    pub name: &'static str,
    pub act: Option<Act>,
    pub letter: u8,
}

#[derive(Clone, Debug)]
pub struct MenuDef {
    pub items: Vec<Item>,
    pub prev: Option<MenuId>,
    pub x: i32,
    pub y: i32,
}

/// What a question does with its answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsgRoutine {
    Nightmare,
    EndGame,
    Quit,
    QuickSave,
    QuickLoad,
}

#[derive(Clone, Debug)]
pub struct MenuMessage {
    pub text: String,
    pub needs_input: bool,
    pub routine: Option<MsgRoutine>,
}

#[derive(Debug, Clone)]
pub struct MenuState {
    pub active: bool,
    pub current: MenuId,
    pub item_on: i32,
    pub last_on: [i32; NUM_MENUS],
    /// note or question on the screen
    pub message: Option<MenuMessage>,
    pub skull_counter: i32,
    pub which_skull: i32,
    /// descriptions of the six slots, and whether each can be loaded
    pub savegamestrings: [String; 6],
    pub load_ok: [bool; 6],
    pub save_string_enter: bool,
    pub save_slot: i32,
    pub save_old: String,
    /// -1 none, -2 the next save from the menu is remembered
    pub quick_save_slot: i32,
    pub epi: i32,
    /// help page was opened by F1 (Backspace on the last page then does nothing in Ultimate / Final Doom)
    pub help_by_f1: bool,
    /// time steps counted by `menu_ticker`
    pub clock: i32,
    pub mousewait: i32,
    pub mouse_ax: i32,
    pub mouse_ay: i32,
    /// after "yes" to quit: time steps left before the program ends
    pub quit_countdown: i32,
    /// a step of the view size or detail was taken (for the view border, chapter 10 §0.5); the drawing side clears it
    pub setsizeneeded: bool,
}

impl Default for MenuState {
    fn default() -> Self {
        let mut last_on = [0; NUM_MENUS];
        last_on[MenuId::Skill as usize] = 2;
        MenuState {
            active: false,
            current: MenuId::Main,
            item_on: 0,
            last_on,
            message: None,
            skull_counter: 10,
            which_skull: 0,
            savegamestrings: Default::default(),
            load_ok: [false; 6],
            save_string_enter: false,
            save_slot: 0,
            save_old: String::new(),
            quick_save_slot: -1,
            epi: 0,
            help_by_f1: false,
            clock: 0,
            mousewait: 0,
            mouse_ax: 0,
            mouse_ay: 0,
            quit_countdown: 0,
            setsizeneeded: false,
        }
    }
}

const EMPTYSTRING: &str = "empty slot";
const SAVESTRINGSIZE: usize = 24;

fn it(status: i32, name: &'static str, act: Act, letter: u8) -> Item {
    Item { status, name, act: Some(act), letter }
}
fn empty() -> Item {
    Item { status: -1, name: "", act: None, letter: 0 }
}

/// Which help pages exist (chapter 10 §4.6).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HelpKind {
    /// Doom 1 before Ultimate Doom: help2, then help1
    TwoPages,
    /// Ultimate Doom (and Chex): help1
    Ultimate,
    Doom2,
    Final,
}

impl Game {
    pub fn help_kind(&self) -> HelpKind {
        if self.is_doom2() {
            if matches!(self.version, Version::Final | Version::Final2) {
                HelpKind::Final
            } else {
                HelpKind::Doom2
            }
        } else if self.version >= Version::Ultimate {
            HelpKind::Ultimate
        } else {
            HelpKind::TwoPages
        }
    }

    /// Graphic and skull position of a help page.
    pub fn help_page(&self, id: MenuId) -> (&'static str, i32, i32) {
        match (self.help_kind(), id) {
            (HelpKind::TwoPages, MenuId::Read1) => ("help2", 248, 180),
            (HelpKind::Doom2, _) => ("help", 298, 160),
            (HelpKind::Final, _) => ("help", 298, 170),
            _ => ("help1", 298, 170),
        }
    }

    /// The menu `id` with its items (chapter 10 §4.1).
    pub fn menu_def(&self, id: MenuId) -> MenuDef {
        let d2 = self.is_doom2();
        let m = &self.ui.menu;
        match id {
            MenuId::Main => {
                let mut items = vec![
                    it(1, "ngame", Act::NewGame, b'n'),
                    it(1, "option", Act::Options, b'o'),
                    it(1, "loadg", Act::LoadGame, b'l'),
                    it(1, "saveg", Act::SaveGame, b's'),
                ];
                if !d2 {
                    items.push(it(1, "rdthis", Act::ReadThis, b'r'));
                }
                items.push(it(1, "quitg", Act::Quit, b'q'));
                MenuDef { items, prev: None, x: 97, y: if d2 { 72 } else { 64 } }
            }
            MenuId::Episode => {
                let mut items = vec![
                    it(1, "epi1", Act::Episode(0), b'k'),
                    it(1, "epi2", Act::Episode(1), b't'),
                    it(1, "epi3", Act::Episode(2), b'i'),
                ];
                if self.version >= Version::Ultimate {
                    items.push(it(1, "epi4", Act::Episode(3), b't'));
                }
                MenuDef { items, prev: Some(MenuId::Main), x: 48, y: 63 }
            }
            MenuId::Skill => MenuDef {
                items: vec![
                    it(1, "jkill", Act::Skill(0), b'i'),
                    it(1, "rough", Act::Skill(1), b'h'),
                    it(1, "hurt", Act::Skill(2), b'h'),
                    it(1, "ultra", Act::Skill(3), b'u'),
                    it(1, "nmare", Act::Skill(4), b'n'),
                ],
                prev: Some(if self.skips_episodes() { MenuId::Main } else { MenuId::Episode }),
                x: 48,
                y: 63,
            },
            MenuId::Options => MenuDef {
                items: vec![
                    it(1, "endgam", Act::EndGame, b'e'),
                    it(1, "messg", Act::Messages, b'm'),
                    it(1, "detail", Act::Detail, b'g'),
                    it(2, "scrnsz", Act::ScreenSize, b's'),
                    empty(),
                    it(2, "msens", Act::MouseSens, b'm'),
                    empty(),
                    it(1, "svol", Act::SoundMenu, b's'),
                ],
                prev: Some(MenuId::Main),
                x: 60,
                y: 37,
            },
            MenuId::Sound => MenuDef {
                items: vec![it(2, "sfxvol", Act::SfxVol, b's'), empty(), it(2, "musvol", Act::MusicVol, b'm'), empty()],
                prev: Some(MenuId::Options),
                x: 80,
                y: 64,
            },
            MenuId::Load => MenuDef {
                items: (0..6)
                    .map(|i| Item {
                        status: m.load_ok[i] as i32,
                        name: "",
                        act: Some(Act::LoadSlot(i as i32)),
                        letter: b'1' + i as u8,
                    })
                    .collect(),
                prev: Some(MenuId::Main),
                x: 80,
                y: 54,
            },
            MenuId::Save => MenuDef {
                items: (0..6).map(|i| Item { status: 1, name: "", act: Some(Act::SaveSlot(i)), letter: b'1' + i as u8 }).collect(),
                prev: Some(MenuId::Main),
                x: 80,
                y: 54,
            },
            MenuId::Read1 | MenuId::Read2 => {
                let (_, sx, sy) = self.help_page(id);
                let two = self.help_kind() == HelpKind::TwoPages;
                let prev = match id {
                    MenuId::Read2 if two => Some(MenuId::Read1),
                    MenuId::Read2 if m.help_by_f1 && matches!(self.help_kind(), HelpKind::Ultimate | HelpKind::Final) => None,
                    _ => Some(MenuId::Main),
                };
                let act = if id == MenuId::Read1 && two { Act::Read1Next } else { Act::Read2Next };
                MenuDef { items: vec![it(1, "", act, 0)], prev, x: sx + 32, y: sy + 5 }
            }
        }
    }

    fn skips_episodes(&self) -> bool {
        self.is_doom2() || self.version == Version::Chex
    }

    pub fn ui_menu_active(&self) -> bool {
        self.ui.menu.active
    }
    pub fn ui_after_save(&mut self) {}
    pub fn ui_after_load(&mut self) {}

    /// The program is about to end after "yes" to quitting; no more input should be taken.
    pub fn ui_quitting(&self) -> bool {
        self.ui.menu.quit_countdown > 0
    }

    fn menu_sound(&mut self, name: &str) {
        let n = self.info.sfx_num(name) as i32;
        self.s_start_sound(SndOrigin::None, n);
    }

    /// Opens the main menu with its stored item; nothing if a menu is open.
    pub fn m_start_control_panel(&mut self) {
        if self.ui.menu.active {
            return;
        }
        self.ui.menu.active = true;
        self.ui.menu.current = MenuId::Main;
        self.ui.menu.item_on = self.ui.menu.last_on[MenuId::Main as usize];
    }

    pub fn m_clear_menus(&mut self) {
        self.ui.menu.active = false;
    }

    fn m_setup_next_menu(&mut self, id: MenuId) {
        self.ui.menu.current = id;
        self.ui.menu.item_on = self.ui.menu.last_on[id as usize];
    }

    /// Shows a note (`routine` None, no input) or a question (chapter 10 §4.5).
    pub fn m_start_message(&mut self, text: String, routine: Option<MsgRoutine>, needs_input: bool) {
        self.ui.menu.message = Some(MenuMessage { text, needs_input, routine });
        self.ui.menu.active = true;
    }

    fn note(&mut self, key: &str) {
        let t = self.text(key);
        self.m_start_message(t, None, false);
    }

    /// Reads the descriptions of the saved games (chapter 10 §4.3).
    pub fn m_read_save_strings(&mut self) {
        for i in 0..6 {
            let name = self.save_file_name(i as i32);
            match std::fs::read(&name) {
                Ok(d) => {
                    let n = d.len().min(SAVESTRINGSIZE);
                    let s: Vec<u8> = d[..n].iter().cloned().take_while(|&b| b != 0).collect();
                    self.ui.menu.savegamestrings[i] = String::from_utf8_lossy(&s).to_string();
                    self.ui.menu.load_ok[i] = d.len() >= SAVESTRINGSIZE;
                }
                Err(_) => {
                    self.ui.menu.savegamestrings[i] = EMPTYSTRING.to_string();
                    self.ui.menu.load_ok[i] = false;
                }
            }
        }
    }

    /// Text width by the font of chapter 10 §0.3.
    pub fn menu_text_width(&self, s: &str) -> i32 {
        s.bytes()
            .map(|b| {
                let c = b.to_ascii_uppercase();
                if (33..=95).contains(&c) {
                    if let Some(d) = self.wad.get(&format!("STCFN{:03}", c)) {
                        if d.len() >= 2 {
                            return wad::i16le(d, 0) as i32;
                        }
                    }
                }
                4
            })
            .sum()
    }

    fn do_act(&mut self, act: Act, choice: i32) {
        match act {
            Act::NewGame => {
                if self.netgame && !self.demo.playback {
                    self.note("note new game in network game");
                    return;
                }
                if self.skips_episodes() {
                    self.m_setup_next_menu(MenuId::Skill);
                } else {
                    self.m_setup_next_menu(MenuId::Episode);
                }
            }
            Act::Options => self.m_setup_next_menu(MenuId::Options),
            Act::LoadGame => self.m_load_game(),
            Act::SaveGame => self.m_save_game(),
            Act::ReadThis => {
                self.ui.menu.help_by_f1 = false;
                if self.help_kind() == HelpKind::TwoPages {
                    self.m_setup_next_menu(MenuId::Read1);
                } else {
                    self.m_setup_next_menu(MenuId::Read2);
                }
            }
            Act::Quit => self.m_quit(),
            Act::Episode(e) => {
                if self.edition == Edition::Shareware && e > 0 {
                    self.note("note shareware");
                    self.m_setup_next_menu(MenuId::Read1);
                    return;
                }
                self.ui.menu.epi = e;
                self.m_setup_next_menu(MenuId::Skill);
            }
            Act::Skill(s) => {
                if s == 4 {
                    let t = self.text("ask nightmare");
                    self.m_start_message(t, Some(MsgRoutine::Nightmare), true);
                    return;
                }
                let ep = if self.skips_episodes() { 1 } else { self.ui.menu.epi + 1 };
                self.g_defered_init_new(s, ep, 1);
                self.m_clear_menus();
            }
            Act::EndGame => self.m_end_game(),
            Act::Messages => self.m_change_messages(),
            Act::Detail => self.m_change_detail(),
            Act::ScreenSize => self.m_size_display(choice),
            Act::MouseSens => {
                let v = &mut self.ui.cfg.mouse_sensitivity;
                if choice == 0 && *v > 0 {
                    *v -= 1;
                } else if choice == 1 && *v < 9 {
                    *v += 1;
                }
            }
            Act::SoundMenu => self.m_setup_next_menu(MenuId::Sound),
            Act::SfxVol => {
                let v = &mut self.ui.cfg.sfx_volume;
                if choice == 0 && *v > 0 {
                    *v -= 1;
                } else if choice == 1 && *v < 15 {
                    *v += 1;
                }
                let v = *v;
                self.s_set_sfx_volume(v);
            }
            Act::MusicVol => {
                let v = &mut self.ui.cfg.music_volume;
                if choice == 0 && *v > 0 {
                    *v -= 1;
                } else if choice == 1 && *v < 15 {
                    *v += 1;
                }
                let v = *v;
                self.s_set_music_volume(v);
            }
            Act::LoadSlot(i) => {
                self.g_load_game(i);
                self.m_clear_menus();
            }
            Act::SaveSlot(i) => {
                let m = &mut self.ui.menu;
                m.save_string_enter = true;
                m.save_slot = i;
                m.save_old = m.savegamestrings[i as usize].clone();
                if m.savegamestrings[i as usize] == EMPTYSTRING {
                    m.savegamestrings[i as usize].clear();
                }
            }
            Act::Read1Next => self.m_setup_next_menu(MenuId::Read2),
            Act::Read2Next => self.m_setup_next_menu(MenuId::Main),
        }
    }

    fn m_load_game(&mut self) {
        if self.netgame {
            self.note("note load in network game");
            return;
        }
        self.m_setup_next_menu(MenuId::Load);
        self.m_read_save_strings();
    }

    fn m_save_game(&mut self) {
        if !self.usergame {
            self.note("note save without game");
            return;
        }
        if self.gamestate != GameState::Level {
            return;
        }
        self.m_setup_next_menu(MenuId::Save);
        self.m_read_save_strings();
    }

    fn m_do_save(&mut self, slot: i32) {
        self.sendsave = true;
        self.savegameslot = slot;
        self.savedescription = self.ui.menu.savegamestrings[slot as usize].clone();
        self.m_clear_menus();
        if self.ui.menu.quick_save_slot == -2 {
            self.ui.menu.quick_save_slot = slot;
        }
    }

    fn m_end_game(&mut self) {
        if !self.usergame {
            self.menu_sound("oof");
            return;
        }
        if self.netgame {
            self.note("note end network game");
            return;
        }
        let t = self.text("ask end game");
        self.m_start_message(t, Some(MsgRoutine::EndGame), true);
    }

    fn m_change_messages(&mut self) {
        self.ui.cfg.show_messages = !self.ui.cfg.show_messages;
        let t = self.text(if self.ui.cfg.show_messages { "messages on" } else { "messages off" });
        self.hu_post(t, true);
    }

    fn m_change_detail(&mut self) {
        self.ui.cfg.detaillevel ^= 1;
        self.ui.menu.setsizeneeded = true;
        let t = self.text(if self.ui.cfg.detaillevel == 0 { "high detail" } else { "low detail" });
        self.hu_post(t, false);
    }

    fn m_size_display(&mut self, choice: i32) {
        let b = &mut self.ui.cfg.screenblocks;
        if choice == 0 && *b > 3 {
            *b -= 1;
        } else if choice == 1 && *b < 11 {
            *b += 1;
        }
        self.ui.menu.setsizeneeded = true;
    }

    fn m_quit(&mut self) {
        let n = self.gametic.rem_euclid(8);
        let key = if self.is_doom2() { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
        let t = format!("{}\n\n{}", self.text(&key), self.text("quit ending"));
        self.m_start_message(t, Some(MsgRoutine::Quit), true);
    }

    fn m_quick_save(&mut self) {
        if !self.usergame {
            self.menu_sound("oof");
            return;
        }
        if self.gamestate != GameState::Level {
            return;
        }
        if self.ui.menu.quick_save_slot < 0 {
            self.m_start_control_panel();
            self.m_read_save_strings();
            self.m_setup_next_menu(MenuId::Save);
            self.ui.menu.quick_save_slot = -2;
            return;
        }
        let name = self.ui.menu.savegamestrings[self.ui.menu.quick_save_slot as usize].clone();
        let t = self.text("ask quicksave").replacen("%s", &name, 1);
        self.m_start_message(t, Some(MsgRoutine::QuickSave), true);
    }

    fn m_quick_load(&mut self) {
        if self.netgame {
            self.note("note quickload in network game");
            return;
        }
        if self.ui.menu.quick_save_slot < 0 {
            self.note("note no quicksave slot");
            return;
        }
        let name = self.ui.menu.savegamestrings[self.ui.menu.quick_save_slot as usize].clone();
        let t = self.text("ask quickload").replacen("%s", &name, 1);
        self.m_start_message(t, Some(MsgRoutine::QuickLoad), true);
    }

    fn message_answer(&mut self, routine: MsgRoutine, yes: bool) {
        if !yes {
            return;
        }
        match routine {
            MsgRoutine::Nightmare => {
                let ep = if self.skips_episodes() { 1 } else { self.ui.menu.epi + 1 };
                self.g_defered_init_new(4, ep, 1);
                self.m_clear_menus();
            }
            MsgRoutine::EndGame => {
                let cur = self.ui.menu.current as usize;
                self.ui.menu.last_on[cur] = self.ui.menu.item_on;
                self.m_clear_menus();
                self.d_start_title();
            }
            MsgRoutine::Quit => {
                if self.netgame {
                    self.exit_code = Some(0);
                } else {
                    const D1: [&str; 8] = ["pldeth", "dmpain", "popain", "slop", "telept", "posit1", "posit3", "sgtatk"];
                    const D2: [&str; 8] = ["vilact", "getpow", "boscub", "slop", "skeswg", "kntdth", "bspact", "sgtatk"];
                    let i = ((self.gametic >> 2) & 7) as usize;
                    self.menu_sound(if self.is_doom2() { D2[i] } else { D1[i] });
                    // 1.5 seconds
                    self.ui.menu.quit_countdown = 53;
                }
            }
            MsgRoutine::QuickSave => {
                let s = self.ui.menu.quick_save_slot;
                self.m_do_save(s);
                self.menu_sound("swtchx");
            }
            MsgRoutine::QuickLoad => {
                let s = self.ui.menu.quick_save_slot;
                self.do_act(Act::LoadSlot(s), 0);
                self.menu_sound("swtchx");
            }
        }
    }

    /// Closing the program's window acts like quit; with the quit question open it counts as yes.
    pub fn ui_window_close(&mut self) {
        if let Some(m) = &self.ui.menu.message {
            if m.routine == Some(MsgRoutine::Quit) {
                self.ui.menu.message = None;
                self.message_answer(MsgRoutine::Quit, true);
                self.m_clear_menus();
                return;
            }
        }
        self.m_start_control_panel();
        self.ui.menu.message = None;
        self.ui.menu.save_string_enter = false;
        self.menu_sound("swtchn");
        self.m_quit();
    }
}

/// Moves the menu's animation on; called once per time step before a command is made (chapter 01 §3.5).
pub fn menu_ticker(g: &mut Game) {
    let m = &mut g.ui.menu;
    m.clock += 1;
    m.skull_counter -= 1;
    if m.skull_counter <= 0 {
        m.which_skull ^= 1;
        m.skull_counter = 8;
    }
    if m.quit_countdown > 0 {
        m.quit_countdown -= 1;
        if m.quit_countdown == 0 {
            g.exit_code = Some(0);
        }
    }
}

/// The menu's look at a report (chapter 10 §4). True if it used it.
pub fn menu_responder(g: &mut Game, ev: &Event) -> bool {
    if g.ui.menu.quit_countdown > 0 {
        return true;
    }
    // the key as a code (keyboard number) and an unshifted character
    let mut code: Option<i32> = None;
    match *ev {
        Event::KeyDown { code: c, .. } => code = Some(c),
        Event::KeyUp { .. } => return false,
        Event::Mouse { buttons, dx, dy } => {
            if !g.ui.menu.active {
                return false;
            }
            let m = &mut g.ui.menu;
            if m.mousewait >= m.clock {
                return false;
            }
            m.mouse_ay += dy;
            if m.mouse_ay < -30 {
                code = Some(keys::DOWN);
                m.mousewait = m.clock + 5;
                m.mouse_ay = 0;
            } else if m.mouse_ay > 30 {
                code = Some(keys::UP);
                m.mousewait = m.clock + 5;
                m.mouse_ay = 0;
            }
            m.mouse_ax += dx;
            if m.mouse_ax < -30 {
                code = Some(keys::LEFT);
                m.mousewait = m.clock + 5;
                m.mouse_ax = 0;
            } else if m.mouse_ax > 30 {
                code = Some(keys::RIGHT);
                m.mousewait = m.clock + 5;
                m.mouse_ax = 0;
            }
            if buttons & 1 != 0 {
                code = Some(keys::ENTER);
                m.mousewait = m.clock + 15;
            }
            if buttons & 2 != 0 {
                code = Some(keys::BACKSPACE);
                m.mousewait = m.clock + 15;
            }
        }
        Event::Joystick { buttons, x, y } => {
            if !g.ui.menu.active {
                return false;
            }
            if y < 0 {
                code = Some(keys::UP);
            } else if y > 0 {
                code = Some(keys::DOWN);
            }
            if x < 0 {
                code = Some(keys::LEFT);
            } else if x > 0 {
                code = Some(keys::RIGHT);
            }
            let fire = g.ui.cfg.joyb_fire;
            let usb = g.ui.cfg.joyb_use;
            let yn = g.ui.menu.message.as_ref().map(|m| m.needs_input).unwrap_or(false);
            if (0..16).contains(&fire) && buttons & (1 << fire) != 0 {
                code = Some(if yn { keys::from_ascii(b'y').unwrap() } else { keys::ENTER });
            }
            if (0..16).contains(&usb) && buttons & (1 << usb) != 0 {
                code = Some(if yn {
                    keys::from_ascii(b'n').unwrap()
                } else if g.ui.menu.save_string_enter {
                    keys::ESCAPE
                } else {
                    keys::BACKSPACE
                });
            }
        }
    }
    let Some(code) = code else { return false };
    let ch = keys::ascii(code);

    // typing a description
    if g.ui.menu.save_string_enter {
        let slot = g.ui.menu.save_slot as usize;
        match code {
            keys::BACKSPACE => {
                g.ui.menu.savegamestrings[slot].pop();
            }
            keys::ESCAPE => {
                g.ui.menu.save_string_enter = false;
                g.ui.menu.savegamestrings[slot] = g.ui.menu.save_old.clone();
            }
            keys::ENTER => {
                g.ui.menu.save_string_enter = false;
                if !g.ui.menu.savegamestrings[slot].is_empty() {
                    g.m_do_save(slot as i32);
                }
            }
            _ => {
                let c = ch.to_ascii_uppercase();
                let s = &g.ui.menu.savegamestrings[slot];
                if (b' '..=b'_').contains(&c) && s.len() < SAVESTRINGSIZE - 1 && g.menu_text_width(s) < (SAVESTRINGSIZE as i32 - 2) * 8 {
                    g.ui.menu.savegamestrings[slot].push(c as char);
                }
            }
        }
        return true;
    }

    // note or question
    if let Some(msg) = g.ui.menu.message.clone() {
        if msg.needs_input && !(ch == b' ' || ch == b'n' || ch == b'y' || code == keys::ESCAPE) {
            return false;
        }
        g.ui.menu.message = None;
        if let Some(r) = msg.routine {
            g.message_answer(r, ch == b'y');
        }
        g.m_clear_menus();
        if g.ui.menu.quit_countdown == 0 && g.exit_code.is_none() {
            g.menu_sound("swtchx");
        }
        return true;
    }

    if g.devparm && code == keys::F1 {
        g.gameaction = GameAction::Screenshot;
        return true;
    }

    // function keys
    if !g.ui.menu.active {
        match code {
            keys::MINUS | keys::EQUALS => {
                if g.ui_automap_active() || g.ui.hud.chat_on {
                    return false;
                }
                g.m_size_display(if code == keys::MINUS { 0 } else { 1 });
                g.menu_sound("stnmov");
                return true;
            }
            keys::F1 => {
                g.m_start_control_panel();
                g.ui.menu.help_by_f1 = true;
                let id = if g.help_kind() == HelpKind::TwoPages { MenuId::Read1 } else { MenuId::Read2 };
                g.ui.menu.current = id;
                g.ui.menu.item_on = 0;
                g.menu_sound("swtchn");
                return true;
            }
            k if k == keys::F1 + 1 => {
                g.m_start_control_panel();
                g.menu_sound("swtchn");
                g.m_save_game();
                return true;
            }
            k if k == keys::F1 + 2 => {
                g.m_start_control_panel();
                g.menu_sound("swtchn");
                g.m_load_game();
                return true;
            }
            k if k == keys::F1 + 3 => {
                g.m_start_control_panel();
                g.ui.menu.current = MenuId::Sound;
                g.ui.menu.item_on = 0;
                g.menu_sound("swtchn");
                return true;
            }
            k if k == keys::F1 + 4 => {
                g.m_change_detail();
                g.menu_sound("swtchn");
                return true;
            }
            k if k == keys::F1 + 5 => {
                g.menu_sound("swtchn");
                g.m_quick_save();
                return true;
            }
            k if k == keys::F1 + 6 => {
                g.menu_sound("swtchn");
                g.m_end_game();
                return true;
            }
            k if k == keys::F1 + 7 => {
                g.m_change_messages();
                g.menu_sound("swtchn");
                return true;
            }
            k if k == keys::F1 + 8 => {
                g.menu_sound("swtchn");
                g.m_quick_load();
                return true;
            }
            k if k == keys::F1 + 9 => {
                g.menu_sound("swtchn");
                g.m_quit();
                return true;
            }
            keys::F11 => {
                g.ui.cfg.usegamma = (g.ui.cfg.usegamma + 1) % 5;
                g.ui.st.hw_palette = 0;
                let t = g.text(&format!("gamma {}", g.ui.cfg.usegamma));
                g.hu_post(t, false);
                return true;
            }
            keys::ESCAPE => {
                g.m_start_control_panel();
                g.menu_sound("swtchn");
                return true;
            }
            _ => return false,
        }
    }

    // keys in an open menu
    let cur = g.ui.menu.current;
    let def = g.menu_def(cur);
    let n = def.items.len() as i32;
    let on = g.ui.menu.item_on.clamp(0, n - 1);
    let item = def.items[on as usize].clone();
    match code {
        keys::DOWN => {
            let mut i = on;
            loop {
                i = if i + 1 > n - 1 { 0 } else { i + 1 };
                g.menu_sound("pstop");
                if def.items[i as usize].status != -1 {
                    break;
                }
            }
            g.ui.menu.item_on = i;
            true
        }
        keys::UP => {
            let mut i = on;
            loop {
                i = if i == 0 { n - 1 } else { i - 1 };
                g.menu_sound("pstop");
                if def.items[i as usize].status != -1 {
                    break;
                }
            }
            g.ui.menu.item_on = i;
            true
        }
        keys::LEFT | keys::RIGHT => {
            if let (Some(a), 2) = (item.act, item.status) {
                g.menu_sound("stnmov");
                g.do_act(a, (code == keys::RIGHT) as i32);
            }
            true
        }
        keys::ENTER => {
            if let Some(a) = item.act {
                if item.status > 0 {
                    g.ui.menu.last_on[cur as usize] = on;
                    if item.status == 2 {
                        g.do_act(a, 1);
                        g.menu_sound("stnmov");
                    } else {
                        g.do_act(a, on);
                        g.menu_sound("pistol");
                    }
                }
            }
            true
        }
        keys::ESCAPE => {
            g.ui.menu.last_on[cur as usize] = on;
            g.m_clear_menus();
            g.menu_sound("swtchx");
            true
        }
        keys::BACKSPACE => {
            g.ui.menu.last_on[cur as usize] = on;
            if let Some(p) = def.prev {
                g.m_setup_next_menu(p);
                g.menu_sound("swtchn");
            }
            true
        }
        _ => {
            if ch == 0 {
                return false;
            }
            let order = ((on + 1)..n).chain(0..=on);
            for i in order {
                if def.items[i as usize].letter == ch {
                    g.ui.menu.item_on = i;
                    g.menu_sound("pstop");
                    return true;
                }
            }
            false
        }
    }
}
