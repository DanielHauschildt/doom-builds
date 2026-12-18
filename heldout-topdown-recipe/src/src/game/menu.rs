//! Menus (chapter 10 §4). Drawing is in render/ui.rs.
use super::data::sfx;
use super::defs::*;
use super::input::*;
use super::sound::Origin;
use super::{Event, Game};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuId {
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Load,
    Save,
    Read1,
    Read2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Empty,
    Item,
    Slider,
}

#[derive(Clone, Copy, Debug)]
pub struct MenuItem {
    pub kind: ItemKind,
    pub name: &'static str,
    pub letter: u8,
}

const fn it(name: &'static str, letter: u8) -> MenuItem {
    MenuItem { kind: ItemKind::Item, name, letter }
}
const fn sl(name: &'static str, letter: u8) -> MenuItem {
    MenuItem { kind: ItemKind::Slider, name, letter }
}
const EMPTY: MenuItem = MenuItem { kind: ItemKind::Empty, name: "", letter: 0 };

const MAIN1: [MenuItem; 6] =
    [it("M_NGAME", b'n'), it("M_OPTION", b'o'), it("M_LOADG", b'l'), it("M_SAVEG", b's'), it("M_RDTHIS", b'r'), it("M_QUITG", b'q')];
const MAIN2: [MenuItem; 5] = [it("M_NGAME", b'n'), it("M_OPTION", b'o'), it("M_LOADG", b'l'), it("M_SAVEG", b's'), it("M_QUITG", b'q')];
const EPIS: [MenuItem; 4] = [it("M_EPI1", b'k'), it("M_EPI2", b't'), it("M_EPI3", b'i'), it("M_EPI4", b't')];
const SKILL: [MenuItem; 5] = [it("M_JKILL", b'i'), it("M_ROUGH", b'h'), it("M_HURT", b'h'), it("M_ULTRA", b'u'), it("M_NMARE", b'n')];
const OPTIONS: [MenuItem; 8] = [
    it("M_ENDGAM", b'e'),
    it("M_MESSG", b'm'),
    it("M_DETAIL", b'g'),
    sl("M_SCRNSZ", b's'),
    EMPTY,
    sl("M_MSENS", b'm'),
    EMPTY,
    it("M_SVOL", b's'),
];
const SOUND: [MenuItem; 4] = [sl("M_SFXVOL", b's'), EMPTY, sl("M_MUSVOL", b'm'), EMPTY];
const SLOTS: [MenuItem; 6] = [it("", b'1'), it("", b'2'), it("", b'3'), it("", b'4'), it("", b'5'), it("", b'6')];
const READ: [MenuItem; 1] = [it("", 0)];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsgAction {
    None,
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
    pub action: MsgAction,
}

#[derive(Clone, Debug)]
pub struct Menu {
    pub active: bool,
    pub current: MenuId,
    pub item_on: usize,
    pub last_on: [usize; 9],
    pub which_skull: usize,
    pub skull_counter: i32,
    pub message: Option<MenuMessage>,
    pub save_string_enter: bool,
    pub save_slot: usize,
    pub save_old: String,
    pub savegamestrings: [String; 6],
    pub load_ok: [bool; 6],
    pub quick_save_slot: i32,
    pub epi: i32,
    /// time steps since the program start
    pub time: i32,
    pub mousewait: i32,
    pub mouse_acc_x: i32,
    pub mouse_acc_y: i32,
    pub last_mouse_buttons: i32,
    pub last_joy_buttons: i32,
    pub help_by_f1: bool,
}

impl Default for Menu {
    fn default() -> Self {
        let mut last_on = [0; 9];
        last_on[MenuId::Skill as usize] = 2;
        Menu {
            active: false,
            current: MenuId::Main,
            item_on: 0,
            last_on,
            which_skull: 0,
            skull_counter: 10,
            message: None,
            save_string_enter: false,
            save_slot: 0,
            save_old: String::new(),
            savegamestrings: Default::default(),
            load_ok: [false; 6],
            quick_save_slot: -1,
            epi: 0,
            time: 0,
            mousewait: 0,
            mouse_acc_x: 0,
            mouse_acc_y: 0,
            last_mouse_buttons: 0,
            last_joy_buttons: 0,
            help_by_f1: false,
        }
    }
}

/// Layout of a menu: items, x, y, the menu before it.
pub struct MenuDef {
    pub items: &'static [MenuItem],
    pub x: i32,
    pub y: i32,
    pub prev: Option<MenuId>,
}

impl Game {
    pub fn menu_def(&self, id: MenuId) -> MenuDef {
        let doom2 = self.gamemode == GameMode::Commercial;
        let one_help = self.gameversion >= GameVersion::Ultimate || doom2 || self.gamemode == GameMode::Retail;
        match id {
            MenuId::Main => {
                if doom2 {
                    MenuDef { items: &MAIN2, x: 97, y: 72, prev: None }
                } else {
                    MenuDef { items: &MAIN1, x: 97, y: 64, prev: None }
                }
            }
            MenuId::Episode => {
                let n = if self.gamemode == GameMode::Retail || self.gameversion >= GameVersion::Ultimate { 4 } else { 3 };
                MenuDef { items: &EPIS[..n], x: 48, y: 63, prev: Some(MenuId::Main) }
            }
            MenuId::Skill => {
                MenuDef { items: &SKILL, x: 48, y: 63, prev: Some(if doom2 { MenuId::Main } else { MenuId::Episode }) }
            }
            MenuId::Options => MenuDef { items: &OPTIONS, x: 60, y: 37, prev: Some(MenuId::Main) },
            MenuId::Sound => MenuDef { items: &SOUND, x: 80, y: 64, prev: Some(MenuId::Options) },
            MenuId::Load | MenuId::Save => MenuDef { items: &SLOTS, x: 80, y: 54, prev: Some(MenuId::Main) },
            MenuId::Read1 => {
                if one_help {
                    let y = if doom2 { 165 } else { 175 };
                    let prev = if self.menu.help_by_f1 && !doom2 { None } else { Some(MenuId::Main) };
                    MenuDef { items: &READ, x: 330, y, prev }
                } else {
                    MenuDef { items: &READ, x: 280, y: 185, prev: Some(MenuId::Main) }
                }
            }
            MenuId::Read2 => MenuDef { items: &READ, x: 330, y: 175, prev: Some(MenuId::Read1) },
        }
    }

    /// The help page of a menu, if it is one.
    pub fn menu_help_page(&self, id: MenuId) -> Option<&'static str> {
        let doom2 = self.gamemode == GameMode::Commercial;
        let one_help = self.gameversion >= GameVersion::Ultimate || doom2 || self.gamemode == GameMode::Retail;
        match id {
            MenuId::Read1 => Some(if doom2 {
                "HELP"
            } else if self.gameversion == GameVersion::Final || self.gameversion == GameVersion::Final2 {
                "HELP"
            } else if one_help {
                "HELP1"
            } else {
                "HELP2"
            }),
            MenuId::Read2 => Some("HELP1"),
            _ => None,
        }
    }

    fn menu_sound(&mut self, s: usize) {
        self.start_sound(Origin::None, s);
    }

    fn setup_next_menu(&mut self, id: MenuId) {
        self.menu.current = id;
        self.menu.item_on = self.menu.last_on[id as usize];
    }

    pub fn menu_clear(&mut self) {
        self.menu.active = false;
    }

    pub fn menu_start_control_panel(&mut self) {
        if self.menu.active {
            return;
        }
        self.menu.active = true;
        self.menu.current = MenuId::Main;
        self.menu.item_on = self.menu.last_on[MenuId::Main as usize];
    }

    fn menu_start_message(&mut self, text: String, action: MsgAction, needs_input: bool) {
        self.menu.message = Some(MenuMessage { text, needs_input, action });
        self.menu.active = true;
    }

    /// Reads the descriptions of the saved games (chapter 10 §4.3).
    pub fn menu_read_save_strings(&mut self) {
        for i in 0..6 {
            let path = format!("{}/doomsav{}.dsg", self.savedir, i);
            match std::fs::read(&path) {
                Ok(d) if d.len() >= 24 => {
                    let desc: String = d[..24].iter().take_while(|&&b| b != 0).map(|&b| b as char).collect();
                    self.menu.savegamestrings[i] = desc;
                    self.menu.load_ok[i] = true;
                }
                Ok(d) => {
                    let desc: String = d.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect();
                    self.menu.savegamestrings[i] = desc;
                    self.menu.load_ok[i] = false;
                }
                Err(_) => {
                    self.menu.savegamestrings[i] = "empty slot".into();
                    self.menu.load_ok[i] = false;
                }
            }
        }
    }

    fn item_enabled(&self, id: MenuId, i: usize) -> bool {
        match id {
            MenuId::Load => self.menu.load_ok[i],
            _ => true,
        }
    }

    // ---------------------------------------------------------------- items

    fn menu_activate(&mut self, id: MenuId, choice: usize) {
        match id {
            MenuId::Main => {
                let doom2 = self.gamemode == GameMode::Commercial;
                let name = self.menu_def(MenuId::Main).items[choice].name;
                let _ = doom2;
                match name {
                    "M_NGAME" => self.menu_new_game(),
                    "M_OPTION" => self.setup_next_menu(MenuId::Options),
                    "M_LOADG" => self.menu_load_game(),
                    "M_SAVEG" => self.menu_save_game(),
                    "M_RDTHIS" => {
                        self.menu.help_by_f1 = false;
                        self.setup_next_menu(MenuId::Read1);
                        self.menu.item_on = 0;
                    }
                    _ => self.menu_quit(),
                }
            }
            MenuId::Episode => {
                if self.gamemode == GameMode::Shareware && choice > 0 {
                    let t = self.text("SWSTRING");
                    self.menu_start_message(t, MsgAction::None, false);
                    self.setup_next_menu(MenuId::Read1);
                    return;
                }
                self.menu.epi = choice as i32;
                self.setup_next_menu(MenuId::Skill);
            }
            MenuId::Skill => {
                if choice == 4 {
                    let t = self.text("NIGHTMARE");
                    self.menu_start_message(t, MsgAction::Nightmare, true);
                    return;
                }
                let ep = if self.gamemode == GameMode::Commercial { 1 } else { self.menu.epi + 1 };
                self.defered_init_new(choice as i32, ep, 1);
                self.menu_clear();
            }
            MenuId::Options => match choice {
                0 => self.menu_end_game(),
                1 => self.menu_change_messages(),
                2 => self.menu_change_detail(),
                3 => self.menu_size_display(1),
                5 => {
                    if self.cfg.mouse_sensitivity < 9 {
                        self.cfg.mouse_sensitivity += 1;
                    }
                }
                7 => self.setup_next_menu(MenuId::Sound),
                _ => {}
            },
            MenuId::Sound => match choice {
                0 => {
                    if self.cfg.sfx_volume < 15 {
                        self.cfg.sfx_volume += 1;
                    }
                }
                2 => {
                    if self.cfg.music_volume < 15 {
                        self.cfg.music_volume += 1;
                    }
                }
                _ => {}
            },
            MenuId::Load => {
                self.loadgame_slot = choice as i32;
                self.gameaction = GameAction::LoadGame;
                self.menu_clear();
            }
            MenuId::Save => {
                self.menu.save_string_enter = true;
                self.menu.save_slot = choice;
                self.menu.save_old = self.menu.savegamestrings[choice].clone();
                if self.menu.savegamestrings[choice] == "empty slot" {
                    self.menu.savegamestrings[choice].clear();
                }
            }
            MenuId::Read1 => {
                let doom2 = self.gamemode == GameMode::Commercial;
                let one_help = self.gameversion >= GameVersion::Ultimate || doom2 || self.gamemode == GameMode::Retail;
                if one_help {
                    self.setup_next_menu(MenuId::Main);
                } else {
                    self.setup_next_menu(MenuId::Read2);
                    self.menu.item_on = 0;
                }
            }
            MenuId::Read2 => self.setup_next_menu(MenuId::Main),
        }
    }

    /// Sliders one step down (dir 0) or up (dir 1).
    fn menu_slider(&mut self, id: MenuId, item: usize, dir: i32) {
        let step = |v: &mut i32, max: i32| {
            if dir == 0 {
                if *v > 0 {
                    *v -= 1;
                }
            } else if *v < max {
                *v += 1;
            }
        };
        match (id, item) {
            (MenuId::Options, 3) => self.menu_size_display(dir),
            (MenuId::Options, 5) => step(&mut self.cfg.mouse_sensitivity, 9),
            (MenuId::Sound, 0) => step(&mut self.cfg.sfx_volume, 15),
            (MenuId::Sound, 2) => step(&mut self.cfg.music_volume, 15),
            _ => {}
        }
    }

    fn menu_size_display(&mut self, dir: i32) {
        let size = self.cfg.screenblocks - 3;
        if dir == 0 {
            if size > 0 {
                self.cfg.screenblocks -= 1;
            }
        } else if size < 8 {
            self.cfg.screenblocks += 1;
        }
    }

    fn menu_new_game(&mut self) {
        if self.netgame && !self.demo.playback {
            let t = self.text("NEWGAME");
            self.menu_start_message(t, MsgAction::None, false);
            return;
        }
        if self.gamemode == GameMode::Commercial {
            self.setup_next_menu(MenuId::Skill);
        } else {
            self.setup_next_menu(MenuId::Episode);
        }
    }

    fn menu_load_game(&mut self) {
        if self.netgame {
            let t = self.text("LOADNET");
            self.menu_start_message(t, MsgAction::None, false);
            return;
        }
        self.setup_next_menu(MenuId::Load);
        self.menu_read_save_strings();
    }

    fn menu_save_game(&mut self) {
        if !self.usergame {
            let t = self.text("SAVEDEAD");
            self.menu_start_message(t, MsgAction::None, false);
            return;
        }
        if self.gamestate != GameState::Level || self.demo.playback {
            return;
        }
        self.setup_next_menu(MenuId::Save);
        self.menu_read_save_strings();
    }

    fn menu_do_save(&mut self, slot: usize) {
        self.savedescription = self.menu.savegamestrings[slot].clone();
        self.input.save_req = Some(slot as i32);
        self.menu_clear();
        if self.menu.quick_save_slot == -2 {
            self.menu.quick_save_slot = slot as i32;
        }
    }

    fn menu_end_game(&mut self) {
        if !self.usergame {
            self.menu_sound(sfx::OOF);
            return;
        }
        if self.netgame {
            let t = self.text("NETEND");
            self.menu_start_message(t, MsgAction::None, false);
            return;
        }
        let t = self.text("ENDGAME");
        self.menu_start_message(t, MsgAction::EndGame, true);
    }

    fn menu_change_messages(&mut self) {
        self.cfg.show_messages ^= 1;
        let cp = self.consoleplayer;
        let m = if self.cfg.show_messages == 0 { "MSGOFF" } else { "MSGON" };
        self.players[cp].message = Some(self.text(m));
        self.hud.message_dontfuckwithme = true;
    }

    fn menu_change_detail(&mut self) {
        self.cfg.detaillevel ^= 1;
        let cp = self.consoleplayer;
        let m = if self.cfg.detaillevel == 0 { "DETAILHI" } else { "DETAILLO" };
        self.players[cp].message = Some(self.text(m));
    }

    fn menu_quit(&mut self) {
        let n = self.gametic.rem_euclid(8);
        let base = if self.gamemode == GameMode::Commercial { "quit Doom II" } else { "quit Doom I" };
        let t = format!("{}\n\n{}", self.text(&format!("{} {}", base, n)), self.text("quit ending"));
        self.menu_start_message(t, MsgAction::Quit, true);
    }

    fn menu_quick_save(&mut self) {
        if !self.usergame {
            self.menu_sound(sfx::OOF);
            return;
        }
        if self.gamestate != GameState::Level {
            return;
        }
        if self.menu.quick_save_slot < 0 {
            self.menu_start_control_panel();
            self.menu_read_save_strings();
            self.setup_next_menu(MenuId::Save);
            self.menu.quick_save_slot = -2;
            return;
        }
        let desc = self.menu.savegamestrings[self.menu.quick_save_slot as usize].clone();
        let t = self.text("QSPROMPT").replacen("%s", &desc, 1);
        self.menu_start_message(t, MsgAction::QuickSave, true);
    }

    fn menu_quick_load(&mut self) {
        if self.netgame {
            let t = self.text("QLOADNET");
            self.menu_start_message(t, MsgAction::None, false);
            return;
        }
        if self.menu.quick_save_slot < 0 {
            let t = self.text("QSAVESPOT");
            self.menu_start_message(t, MsgAction::None, false);
            return;
        }
        let desc = self.menu.savegamestrings[self.menu.quick_save_slot as usize].clone();
        let t = self.text("QLPROMPT").replacen("%s", &desc, 1);
        self.menu_start_message(t, MsgAction::QuickLoad, true);
    }

    fn menu_quit_yes(&mut self) {
        if self.netgame {
            self.quit_requested = true;
            return;
        }
        const S1: [usize; 8] =
            [sfx::PLDETH, sfx::DMPAIN, sfx::POPAIN, sfx::SLOP, sfx::TELEPT, sfx::POSIT1, sfx::POSIT3, sfx::SGTATK];
        const S2: [usize; 8] =
            [sfx::VILACT, sfx::GETPOW, sfx::BOSCUB, sfx::SLOP, sfx::SKESWG, sfx::KNTDTH, sfx::BSPACT, sfx::SGTATK];
        let i = ((self.gametic >> 2) & 7) as usize;
        let s = if self.gamemode == GameMode::Commercial { S2[i] } else { S1[i] };
        self.menu_sound(s);
        self.quit_at = Some(self.menu.time + 53);
    }

    /// Answer to a note or question.
    fn menu_message_answer(&mut self, key: u8) {
        let Some(m) = self.menu.message.take() else { return };
        let yes = key == b'y';
        let mut quitting = false;
        match m.action {
            MsgAction::None => {}
            MsgAction::Nightmare => {
                if yes {
                    let ep = if self.gamemode == GameMode::Commercial { 1 } else { self.menu.epi + 1 };
                    self.defered_init_new(4, ep, 1);
                }
            }
            MsgAction::EndGame => {
                if yes {
                    self.menu.last_on[self.menu.current as usize] = self.menu.item_on;
                    self.start_title();
                }
            }
            MsgAction::Quit => {
                if yes {
                    self.menu_quit_yes();
                    quitting = true;
                }
            }
            MsgAction::QuickSave => {
                if yes {
                    let s = self.menu.quick_save_slot as usize;
                    self.menu_do_save(s);
                    self.menu_sound(sfx::SWTCHX);
                }
            }
            MsgAction::QuickLoad => {
                if yes {
                    self.loadgame_slot = self.menu.quick_save_slot;
                    self.gameaction = GameAction::LoadGame;
                    self.menu_sound(sfx::SWTCHX);
                }
            }
        }
        self.menu.active = false;
        if !quitting {
            self.menu_sound(sfx::SWTCHX);
        }
    }

    /// Once per time step: skull animation, quitting.
    pub fn menu_ticker(&mut self) {
        self.menu.time += 1;
        self.menu.skull_counter -= 1;
        if self.menu.skull_counter <= 0 {
            self.menu.which_skull ^= 1;
            self.menu.skull_counter = 8;
        }
        if let Some(t) = self.quit_at {
            if self.menu.time >= t {
                self.quit_requested = true;
            }
        }
    }

    /// Chapter 10 §4.2, §4.4, §4.5. Returns true if the report is used up.
    pub fn menu_responder(&mut self, ev: Event) -> bool {
        // map the report to a key
        let mut key: i32 = -1;
        match ev {
            Event::Quit => {
                if let Some(m) = &self.menu.message {
                    if m.action == MsgAction::Quit {
                        self.menu_message_answer(b'y');
                        return true;
                    }
                }
                self.menu_start_control_panel();
                self.menu.message = None;
                self.menu_quit();
                return true;
            }
            Event::KeyDown(k) => key = k,
            Event::KeyUp(_) => return false,
            Event::Mouse { buttons, dx, dy } => {
                let pressed = buttons & !self.menu.last_mouse_buttons;
                self.menu.last_mouse_buttons = buttons;
                if !self.menu.active {
                    return false;
                }
                if self.menu.time > self.menu.mousewait {
                    let m = &mut self.menu;
                    m.mouse_acc_y += dy;
                    m.mouse_acc_x += dx;
                    if m.mouse_acc_y < -30 {
                        key = SC_DOWN;
                        m.mousewait = m.time + 5;
                        m.mouse_acc_y = (m.mouse_acc_y + 30).max(-30);
                    } else if m.mouse_acc_y > 30 {
                        key = SC_UP;
                        m.mousewait = m.time + 5;
                        m.mouse_acc_y = (m.mouse_acc_y - 30).min(30);
                    }
                    if m.mouse_acc_x < -30 {
                        key = SC_LEFT;
                        m.mousewait = m.time + 5;
                        m.mouse_acc_x = (m.mouse_acc_x + 30).max(-30);
                    } else if m.mouse_acc_x > 30 {
                        key = SC_RIGHT;
                        m.mousewait = m.time + 5;
                        m.mouse_acc_x = (m.mouse_acc_x - 30).min(30);
                    }
                    if pressed & 1 != 0 {
                        key = SC_ENTER;
                        m.mousewait = m.time + 15;
                    }
                    if pressed & 2 != 0 {
                        key = SC_BACKSPACE;
                        m.mousewait = m.time + 15;
                    }
                }
                if key == -1 {
                    return false;
                }
            }
            Event::Joystick { buttons, x, y } => {
                let pressed = buttons & !self.menu.last_joy_buttons;
                self.menu.last_joy_buttons = buttons;
                if !self.menu.active {
                    return false;
                }
                if y < 0 {
                    key = SC_UP;
                } else if y > 0 {
                    key = SC_DOWN;
                }
                if x < 0 {
                    key = SC_LEFT;
                } else if x > 0 {
                    key = SC_RIGHT;
                }
                let fire = self.cfg.joyb_fire;
                let usb = self.cfg.joyb_use;
                let question = self.menu.message.as_ref().map(|m| m.needs_input).unwrap_or(false);
                if fire >= 0 && pressed & (1 << fire) != 0 {
                    key = if question { 21 } else { SC_ENTER };
                }
                if usb >= 0 && pressed & (1 << usb) != 0 {
                    key = if question {
                        49
                    } else if self.menu.save_string_enter {
                        SC_ESCAPE
                    } else {
                        SC_BACKSPACE
                    };
                }
                if key == -1 {
                    return false;
                }
            }
        }

        // typing a description
        if self.menu.save_string_enter {
            let slot = self.menu.save_slot;
            match key {
                SC_BACKSPACE => {
                    self.menu.savegamestrings[slot].pop();
                }
                SC_ESCAPE => {
                    self.menu.save_string_enter = false;
                    self.menu.savegamestrings[slot] = self.menu.save_old.clone();
                }
                SC_ENTER => {
                    self.menu.save_string_enter = false;
                    if !self.menu.savegamestrings[slot].is_empty() {
                        self.menu_do_save(slot);
                    }
                }
                _ => {
                    if let Some(c) = scancode_char(key) {
                        let c = c.to_ascii_uppercase();
                        if (b' '..=b'_').contains(&c)
                            && self.menu.savegamestrings[slot].len() < 23
                            && self.menu_string_width(&self.menu.savegamestrings[slot]) < 176
                        {
                            self.menu.savegamestrings[slot].push(c as char);
                        }
                    }
                }
            }
            return true;
        }

        // notes and questions
        if let Some(m) = &self.menu.message {
            let ch = scancode_char(key);
            if m.needs_input && !(key == SC_ESCAPE || ch == Some(b' ') || ch == Some(b'n') || ch == Some(b'y')) {
                return false;
            }
            let k = if ch == Some(b'y') { b'y' } else { b'n' };
            self.menu_message_answer(k);
            return true;
        }

        if self.devparm && key == SC_F1 {
            self.screenshot_requested = true;
            return true;
        }

        // function keys
        if !self.menu.active {
            match key {
                SC_MINUS | SC_EQUALS => {
                    if self.am.active || self.hud.chat_on {
                        return false;
                    }
                    if self.gamestate == GameState::Level {
                        // variant: zoom, without sound
                        if key == SC_MINUS {
                            if self.view.zoom > 0 {
                                self.view.zoom -= 1;
                            }
                        } else if self.view.zoom < 2 {
                            self.view.zoom += 1;
                        }
                        return true;
                    }
                    self.menu_size_display(if key == SC_MINUS { 0 } else { 1 });
                    self.menu_sound(sfx::STNMOV);
                    return true;
                }
                SC_F1 => {
                    self.menu_start_control_panel();
                    self.menu.help_by_f1 = true;
                    self.menu.current = MenuId::Read1;
                    self.menu.item_on = 0;
                    self.menu_sound(sfx::SWTCHN);
                    return true;
                }
                60 => {
                    // F2
                    self.menu_start_control_panel();
                    self.menu_sound(sfx::SWTCHN);
                    self.menu_save_game();
                    return true;
                }
                61 => {
                    self.menu_start_control_panel();
                    self.menu_sound(sfx::SWTCHN);
                    self.menu_load_game();
                    return true;
                }
                62 => {
                    self.menu_start_control_panel();
                    self.menu.current = MenuId::Sound;
                    self.menu.item_on = 0;
                    self.menu_sound(sfx::SWTCHN);
                    return true;
                }
                63 => {
                    self.menu_change_detail();
                    self.menu_sound(sfx::SWTCHN);
                    return true;
                }
                64 => {
                    self.menu_sound(sfx::SWTCHN);
                    self.menu_quick_save();
                    return true;
                }
                65 => {
                    self.menu_sound(sfx::SWTCHN);
                    self.menu_end_game();
                    return true;
                }
                66 => {
                    self.menu_change_messages();
                    self.menu_sound(sfx::SWTCHN);
                    return true;
                }
                67 => {
                    self.menu_sound(sfx::SWTCHN);
                    self.menu_quick_load();
                    return true;
                }
                SC_F10 => {
                    self.menu_sound(sfx::SWTCHN);
                    self.menu_quit();
                    return true;
                }
                SC_F11 => {
                    self.cfg.usegamma = (self.cfg.usegamma + 1) % 5;
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(self.text(&format!("GAMMALVL{}", self.cfg.usegamma)));
                    self.stbar.shown_palette.set(0);
                    return true;
                }
                SC_ESCAPE => {
                    self.menu_start_control_panel();
                    self.menu_sound(sfx::SWTCHN);
                    return true;
                }
                _ => return false,
            }
        }

        // keys in an open menu
        let id = self.menu.current;
        let def = self.menu_def(id);
        let n = def.items.len();
        match key {
            SC_DOWN => {
                loop {
                    self.menu.item_on = if self.menu.item_on + 1 >= n { 0 } else { self.menu.item_on + 1 };
                    self.menu_sound(sfx::PSTOP);
                    if def.items[self.menu.item_on].kind != ItemKind::Empty {
                        break;
                    }
                }
                true
            }
            SC_UP => {
                loop {
                    self.menu.item_on = if self.menu.item_on == 0 { n - 1 } else { self.menu.item_on - 1 };
                    self.menu_sound(sfx::PSTOP);
                    if def.items[self.menu.item_on].kind != ItemKind::Empty {
                        break;
                    }
                }
                true
            }
            SC_LEFT | SC_RIGHT => {
                let i = self.menu.item_on;
                if def.items[i].kind == ItemKind::Slider {
                    self.menu_sound(sfx::STNMOV);
                    self.menu_slider(id, i, if key == SC_LEFT { 0 } else { 1 });
                }
                true
            }
            SC_ENTER => {
                let i = self.menu.item_on;
                let item = def.items[i];
                if item.kind != ItemKind::Empty && self.item_enabled(id, i) {
                    self.menu.last_on[id as usize] = i;
                    if item.kind == ItemKind::Slider {
                        self.menu_slider(id, i, 1);
                        self.menu_sound(sfx::STNMOV);
                    } else {
                        self.menu_activate(id, i);
                        self.menu_sound(sfx::PISTOL);
                    }
                }
                true
            }
            SC_ESCAPE => {
                self.menu.last_on[id as usize] = self.menu.item_on;
                self.menu_clear();
                self.menu_sound(sfx::SWTCHX);
                true
            }
            SC_BACKSPACE => {
                self.menu.last_on[id as usize] = self.menu.item_on;
                if let Some(p) = def.prev {
                    self.menu.current = p;
                    self.menu.item_on = self.menu.last_on[p as usize];
                    self.menu_sound(sfx::SWTCHN);
                }
                true
            }
            _ => {
                let Some(ch) = scancode_char(key) else { return false };
                let start = self.menu.item_on;
                for i in (start + 1..n).chain(0..=start) {
                    if def.items[i].letter == ch {
                        self.menu.item_on = i;
                        self.menu_sound(sfx::PSTOP);
                        return true;
                    }
                }
                false
            }
        }
    }

    /// Width of a text in the small font (chapter 10 §0.3).
    pub fn menu_string_width(&self, s: &str) -> i32 {
        let mut w = 0;
        for c in s.bytes() {
            let c = c.to_ascii_uppercase();
            if (b'!'..=b'_').contains(&c) {
                if let Some(d) = self.wad.get(&format!("STCFN{:03}", c)) {
                    if d.len() >= 2 {
                        w += i16::from_le_bytes([d[0], d[1]]) as i32;
                        continue;
                    }
                }
            }
            w += 4;
        }
        w
    }
}
