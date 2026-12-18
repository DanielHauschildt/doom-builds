//! Menus (chapter 10 §4): state, keys and effects. Drawing is in `crate::screen`.
use super::input::*;
use super::*;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MenuId {
    #[default]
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

pub const NUM_MENUS: usize = 9;

#[derive(Clone, Copy, Debug)]
pub struct MenuItem {
    /// -1 empty, 0 can't be chosen, 1 normal, 2 slider
    pub status: i32,
    pub name: &'static str,
    pub alpha: u8,
}

#[derive(Clone, Debug)]
pub struct MenuDef {
    pub x: i32,
    pub y: i32,
    pub prev: Option<MenuId>,
    pub items: Vec<MenuItem>,
}

/// A note or question (§4.5).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MsgRoutine {
    None,
    Nightmare,
    EndGame,
    Quit,
    QuickSave,
    QuickLoad,
}

#[derive(Clone)]
pub struct Menu {
    pub current: MenuId,
    pub item_on: i32,
    pub last_on: [i32; NUM_MENUS],
    pub skull_anim_counter: i32,
    pub which_skull: i32,
    /// time steps since the start (for mouse waits and quitting)
    pub clock: i32,
    pub mousewait: i32,
    pub mousex: i32,
    pub mousey: i32,
    pub message_to_print: bool,
    pub message_string: String,
    pub message_routine: MsgRoutine,
    pub message_needs_input: bool,
    pub message_last_menu_active: bool,
    pub save_string_enter: bool,
    pub save_slot: i32,
    pub save_old_string: String,
    pub savegamestrings: [String; 6],
    pub load_status: [i32; 6],
    pub quick_save_slot: i32,
    pub epi: i32,
    /// a view size or detail change was asked for (§4.3); the screen applies it
    pub setsize_needed: bool,
    /// F11: show palette 0 without changing the palette number (§1.5)
    pub gamma_reset: bool,
    /// the help page was entered from F1 (for Final Doom)
    pub help_by_f1: bool,
}

impl Default for Menu {
    fn default() -> Self {
        let mut last_on = [0; NUM_MENUS];
        last_on[MenuId::Skill as usize] = 2;
        Menu {
            current: MenuId::Main,
            item_on: 0,
            last_on,
            skull_anim_counter: 10,
            which_skull: 0,
            clock: 0,
            mousewait: 0,
            mousex: 0,
            mousey: 0,
            message_to_print: false,
            message_string: String::new(),
            message_routine: MsgRoutine::None,
            message_needs_input: false,
            message_last_menu_active: false,
            save_string_enter: false,
            save_slot: 0,
            save_old_string: String::new(),
            savegamestrings: Default::default(),
            load_status: [1; 6],
            quick_save_slot: -1,
            epi: 0,
            setsize_needed: false,
            gamma_reset: false,
            help_by_f1: false,
        }
    }
}

const fn it(status: i32, name: &'static str, alpha: u8) -> MenuItem {
    MenuItem { status, name, alpha }
}

impl Game {
    /// Ultimate Doom or later (help pages, episode 4).
    pub fn m_ultimate(&self) -> bool {
        matches!(self.version, Version::Ultimate | Version::Final | Version::Final2 | Version::Chex)
    }

    pub fn m_menu_def(&self, id: MenuId) -> MenuDef {
        let commercial = self.mode == Mode::Commercial;
        match id {
            MenuId::Main => {
                let mut items = vec![
                    it(1, "M_NGAME", b'n'),
                    it(1, "M_OPTION", b'o'),
                    it(1, "M_LOADG", b'l'),
                    it(1, "M_SAVEG", b's'),
                    it(1, "M_RDTHIS", b'r'),
                    it(1, "M_QUITG", b'q'),
                ];
                if commercial {
                    items.remove(4);
                }
                MenuDef { x: 97, y: if commercial { 72 } else { 64 }, prev: None, items }
            }
            MenuId::Episode => {
                let mut items = vec![it(1, "M_EPI1", b'k'), it(1, "M_EPI2", b't'), it(1, "M_EPI3", b'i')];
                if self.m_ultimate() {
                    items.push(it(1, "M_EPI4", b't'));
                }
                MenuDef { x: 48, y: 63, prev: Some(MenuId::Main), items }
            }
            MenuId::Skill => MenuDef {
                x: 48,
                y: 63,
                prev: Some(if commercial { MenuId::Main } else { MenuId::Episode }),
                items: vec![
                    it(1, "M_JKILL", b'i'),
                    it(1, "M_ROUGH", b'h'),
                    it(1, "M_HURT", b'h'),
                    it(1, "M_ULTRA", b'u'),
                    it(1, "M_NMARE", b'n'),
                ],
            },
            MenuId::Options => MenuDef {
                x: 60,
                y: 37,
                prev: Some(MenuId::Main),
                items: vec![
                    it(1, "M_ENDGAM", b'e'),
                    it(1, "M_MESSG", b'm'),
                    it(1, "M_DETAIL", b'g'),
                    it(2, "M_SCRNSZ", b's'),
                    it(-1, "", 0),
                    it(2, "M_MSENS", b'm'),
                    it(-1, "", 0),
                    it(1, "M_SVOL", b's'),
                ],
            },
            MenuId::Sound => MenuDef {
                x: 80,
                y: 64,
                prev: Some(MenuId::Options),
                items: vec![it(2, "M_SFXVOL", b's'), it(-1, "", 0), it(2, "M_MUSVOL", b'm'), it(-1, "", 0)],
            },
            MenuId::Load | MenuId::Save => {
                let mut items = Vec::new();
                for i in 0..6 {
                    let st = if id == MenuId::Load { self.menu.load_status[i] } else { 1 };
                    items.push(it(st, "", b'1' + i as u8));
                }
                MenuDef { x: 80, y: 54, prev: Some(MenuId::Main), items }
            }
            MenuId::Read1 => {
                if commercial {
                    MenuDef { x: 330, y: 165, prev: Some(MenuId::Main), items: vec![it(1, "", 0)] }
                } else {
                    MenuDef { x: 280, y: 185, prev: Some(MenuId::Main), items: vec![it(1, "", 0)] }
                }
            }
            MenuId::Read2 => MenuDef {
                x: 330,
                y: 175,
                prev: if self.m_ultimate() { None } else { Some(MenuId::Read1) },
                items: vec![it(1, "", 0)],
            },
        }
    }

    /// The graphic of a help page.
    pub fn m_help_page(&self, id: MenuId) -> &'static str {
        match id {
            MenuId::Read1 => {
                if self.mode == Mode::Commercial {
                    "HELP"
                } else {
                    "HELP2"
                }
            }
            _ => {
                if matches!(self.version, Version::Final | Version::Final2) || self.mode == Mode::Commercial {
                    "HELP"
                } else {
                    "HELP1"
                }
            }
        }
    }

    fn m_setup_next_menu(&mut self, id: MenuId) {
        self.menu.current = id;
        self.menu.item_on = self.menu.last_on[id as usize];
    }

    fn m_clear_menus(&mut self) {
        self.menuactive = false;
    }

    fn m_start_message(&mut self, s: String, routine: MsgRoutine, input: bool) {
        self.menu.message_last_menu_active = self.menuactive;
        self.menu.message_to_print = true;
        self.menu.message_string = s;
        self.menu.message_routine = routine;
        self.menu.message_needs_input = input;
        self.menuactive = true;
    }

    fn snd(&mut self, sfx: i32) {
        self.start_sound(sound::Origin::None, sfx);
    }

    fn m_read_save_strings(&mut self) {
        for i in 0..6 {
            let name = self.save_game_name(i as i32);
            match std::fs::read(&name) {
                Ok(d) => {
                    let n = d.len().min(24);
                    let s: String = d[..n].iter().take_while(|&&b| b != 0).map(|&b| b as char).collect();
                    self.menu.savegamestrings[i] = s;
                    self.menu.load_status[i] = if d.len() >= 24 { 1 } else { 0 };
                }
                Err(_) => {
                    self.menu.savegamestrings[i] = "empty slot".to_string();
                    self.menu.load_status[i] = 0;
                }
            }
        }
    }

    // ---- item effects ----
    fn m_new_game(&mut self) {
        if self.netgame && !self.demoplayback {
            let t = self.info.text("note new game in network game").to_string();
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        if self.mode == Mode::Commercial {
            self.m_setup_next_menu(MenuId::Skill);
        } else {
            self.m_setup_next_menu(MenuId::Episode);
        }
    }

    fn m_episode(&mut self, choice: i32) {
        if self.mode == Mode::Shareware && choice != 0 {
            let t = self.info.text("note shareware").to_string();
            self.m_start_message(t, MsgRoutine::None, false);
            self.m_setup_next_menu(MenuId::Read1);
            return;
        }
        self.menu.epi = choice;
        self.m_setup_next_menu(MenuId::Skill);
    }

    fn m_choose_skill(&mut self, choice: i32) {
        if choice == 4 {
            let t = self.info.text("ask nightmare").to_string();
            self.m_start_message(t, MsgRoutine::Nightmare, true);
            return;
        }
        self.defered_init_new(choice, self.menu.epi + 1, 1);
        self.m_clear_menus();
    }

    fn m_end_game(&mut self) {
        if !self.usergame {
            self.snd(SFX_OOF);
            return;
        }
        if self.netgame {
            let t = self.info.text("note end network game").to_string();
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        let t = self.info.text("ask end game").to_string();
        self.m_start_message(t, MsgRoutine::EndGame, true);
    }

    fn m_change_messages(&mut self) {
        self.settings.show_messages = !self.settings.show_messages;
        let t = if self.settings.show_messages { "messages on" } else { "messages off" };
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.info.text(t).to_string());
        self.hu.dontfuckwithme = true;
    }

    fn m_change_detail(&mut self) {
        self.settings.detaillevel = 1 - self.settings.detaillevel;
        self.menu.setsize_needed = true;
        let t = if self.settings.detaillevel == 0 { "high detail" } else { "low detail" };
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.info.text(t).to_string());
    }

    fn m_size_display(&mut self, choice: i32) {
        let size = self.settings.screenblocks - 3;
        if choice == 0 {
            if size > 0 {
                self.settings.screenblocks -= 1;
            }
        } else if size < 8 {
            self.settings.screenblocks += 1;
        }
        self.menu.setsize_needed = true;
    }

    fn m_load_game(&mut self) {
        if self.netgame {
            let t = self.info.text("note load in network game").to_string();
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        self.m_setup_next_menu(MenuId::Load);
        self.m_read_save_strings();
    }

    fn m_save_game(&mut self) {
        if !self.usergame {
            let t = self.info.text("note save without game").to_string();
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        if self.gamestate != GameState::Level {
            return;
        }
        self.m_setup_next_menu(MenuId::Save);
        self.m_read_save_strings();
    }

    fn m_load_select(&mut self, slot: i32) {
        self.loadgame_name = self.save_game_name(slot);
        self.gameaction = GameAction::LoadGame;
        self.m_clear_menus();
    }

    fn m_save_select(&mut self, slot: i32) {
        self.menu.save_string_enter = true;
        self.menu.save_slot = slot;
        let s = slot as usize;
        self.menu.save_old_string = self.menu.savegamestrings[s].clone();
        if self.menu.savegamestrings[s] == "empty slot" {
            self.menu.savegamestrings[s].clear();
        }
    }

    fn m_do_save(&mut self, slot: i32) {
        self.savegameslot = slot;
        self.savedescription = self.menu.savegamestrings[slot as usize].clone();
        self.sendsave = true;
        self.m_clear_menus();
        if self.menu.quick_save_slot == -2 {
            self.menu.quick_save_slot = slot;
        }
    }

    fn m_quick_save(&mut self) {
        if !self.usergame {
            self.snd(SFX_OOF);
            return;
        }
        if self.gamestate != GameState::Level {
            return;
        }
        if self.menu.quick_save_slot < 0 {
            self.m_start_control_panel();
            self.m_read_save_strings();
            self.m_setup_next_menu(MenuId::Save);
            self.menu.quick_save_slot = -2;
            return;
        }
        let t = self.info.text("ask quicksave").replace("%s", &self.menu.savegamestrings[self.menu.quick_save_slot as usize]);
        self.m_start_message(t, MsgRoutine::QuickSave, true);
    }

    fn m_quick_load(&mut self) {
        if self.netgame {
            let t = self.info.text("note quickload in network game").to_string();
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        if self.menu.quick_save_slot < 0 {
            let t = self.info.text("note no quicksave slot").to_string();
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        let t = self.info.text("ask quickload").replace("%s", &self.menu.savegamestrings[self.menu.quick_save_slot as usize]);
        self.m_start_message(t, MsgRoutine::QuickLoad, true);
    }

    fn m_quit_doom(&mut self) {
        let n = self.gametic.rem_euclid(8);
        let key = if self.mode == Mode::Commercial { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
        let t = format!("{}\n\n{}", self.info.text(&key), self.info.text("quit ending"));
        self.m_start_message(t, MsgRoutine::Quit, true);
    }

    /// The program's window is closed (§4.5).
    pub fn m_window_close(&mut self) {
        if self.menu.message_to_print && self.menu.message_routine == MsgRoutine::Quit {
            self.m_responder(Event::KeyDown('y' as i32));
        } else {
            self.m_start_control_panel();
            self.m_quit_doom();
        }
    }

    fn m_message_routine(&mut self, r: MsgRoutine, ch: i32) {
        if ch != 'y' as i32 {
            return;
        }
        match r {
            MsgRoutine::None => {}
            MsgRoutine::Nightmare => {
                self.defered_init_new(4, self.menu.epi + 1, 1);
                self.m_clear_menus();
            }
            MsgRoutine::EndGame => {
                self.menu.last_on[self.menu.current as usize] = self.menu.item_on;
                self.m_clear_menus();
                self.start_title();
            }
            MsgRoutine::Quit => {
                if !self.netgame {
                    const Q1: [i32; 8] = [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK];
                    const Q2: [i32; 8] = [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK];
                    let i = ((self.gametic >> 2) & 7) as usize;
                    self.snd(if self.mode == Mode::Commercial { Q2[i] } else { Q1[i] });
                    self.quit_at = Some(self.menu.clock + 53);
                } else {
                    self.quit_requested = true;
                }
            }
            MsgRoutine::QuickSave => {
                self.m_do_save(self.menu.quick_save_slot);
                self.snd(SFX_SWTCHX);
            }
            MsgRoutine::QuickLoad => {
                self.m_load_select(self.menu.quick_save_slot);
                self.snd(SFX_SWTCHX);
            }
        }
    }

    /// Effect of an item (Enter or arrows; `choice` is the item number or 0/1 for sliders).
    fn m_item_effect(&mut self, menu: MenuId, item: i32, choice: i32) {
        match menu {
            MenuId::Main => {
                let mut i = item;
                if self.mode == Mode::Commercial && i >= 4 {
                    i += 1;
                }
                match i {
                    0 => self.m_new_game(),
                    1 => self.m_setup_next_menu(MenuId::Options),
                    2 => self.m_load_game(),
                    3 => self.m_save_game(),
                    4 => {
                        self.menu.help_by_f1 = false;
                        if self.m_ultimate() {
                            self.m_setup_next_menu(MenuId::Read2);
                        } else {
                            self.m_setup_next_menu(MenuId::Read1);
                        }
                    }
                    _ => self.m_quit_doom(),
                }
            }
            MenuId::Episode => self.m_episode(choice),
            MenuId::Skill => self.m_choose_skill(choice),
            MenuId::Options => match item {
                0 => self.m_end_game(),
                1 => self.m_change_messages(),
                2 => self.m_change_detail(),
                3 => self.m_size_display(choice),
                5 => {
                    if choice == 0 {
                        if self.settings.mouse_sensitivity > 0 {
                            self.settings.mouse_sensitivity -= 1;
                        }
                    } else if self.settings.mouse_sensitivity < 9 {
                        self.settings.mouse_sensitivity += 1;
                    }
                }
                7 => self.m_setup_next_menu(MenuId::Sound),
                _ => {}
            },
            MenuId::Sound => {
                let v = if item == 0 { &mut self.snd.sfx_volume } else { &mut self.snd.music_volume };
                if choice == 0 {
                    if *v > 0 {
                        *v -= 1;
                    }
                } else if *v < 15 {
                    *v += 1;
                }
            }
            MenuId::Load => self.m_load_select(choice),
            MenuId::Save => self.m_save_select(choice),
            MenuId::Read1 => {
                if self.mode == Mode::Commercial {
                    self.m_setup_next_menu(MenuId::Main);
                } else {
                    self.m_setup_next_menu(MenuId::Read2);
                }
            }
            MenuId::Read2 => self.m_setup_next_menu(MenuId::Main),
        }
    }

    /// Menu responder (chapter 10 §4). Returns true if the report was used.
    pub fn m_responder(&mut self, ev: Event) -> bool {
        let mut ch: i32 = -1;
        match ev {
            Event::Joystick { buttons, x, y } => {
                if !self.menuactive {
                    return false;
                }
                if y == -1 {
                    ch = KEY_UPARROW;
                } else if y == 1 {
                    ch = KEY_DOWNARROW;
                }
                if x == -1 {
                    ch = KEY_LEFTARROW;
                } else if x == 1 {
                    ch = KEY_RIGHTARROW;
                }
                let jb = |b: i32| b >= 0 && buttons & (1 << b) != 0;
                if jb(self.settings.joyb_fire) {
                    ch = KEY_ENTER;
                }
                if jb(self.settings.joyb_use) {
                    ch = KEY_BACKSPACE;
                }
                if self.menu.message_to_print && self.menu.message_needs_input {
                    if ch == KEY_ENTER {
                        ch = 'y' as i32;
                    } else if ch == KEY_BACKSPACE {
                        ch = 'n' as i32;
                    }
                }
                if self.menu.save_string_enter && ch == KEY_BACKSPACE {
                    ch = KEY_ESCAPE;
                }
            }
            Event::Mouse { buttons, dx, dy } => {
                if !self.menuactive || self.menu.mousewait >= self.menu.clock {
                    return false;
                }
                self.menu.mousey += dy;
                if self.menu.mousey < -30 {
                    ch = KEY_DOWNARROW;
                    self.menu.mousewait = self.menu.clock + 5;
                    self.menu.mousey = 0;
                } else if self.menu.mousey > 30 {
                    ch = KEY_UPARROW;
                    self.menu.mousewait = self.menu.clock + 5;
                    self.menu.mousey = 0;
                }
                self.menu.mousex += dx;
                if self.menu.mousex < -30 {
                    ch = KEY_LEFTARROW;
                    self.menu.mousewait = self.menu.clock + 5;
                    self.menu.mousex = 0;
                } else if self.menu.mousex > 30 {
                    ch = KEY_RIGHTARROW;
                    self.menu.mousewait = self.menu.clock + 5;
                    self.menu.mousex = 0;
                }
                if buttons & 1 != 0 {
                    ch = KEY_ENTER;
                    self.menu.mousewait = self.menu.clock + 15;
                }
                if buttons & 2 != 0 {
                    ch = KEY_BACKSPACE;
                    self.menu.mousewait = self.menu.clock + 15;
                }
            }
            Event::KeyDown(k) => ch = k,
            Event::KeyUp(_) => {}
        }
        if ch == -1 {
            return false;
        }

        // typing a description
        if self.menu.save_string_enter {
            let slot = self.menu.save_slot as usize;
            match ch {
                KEY_BACKSPACE => {
                    self.menu.savegamestrings[slot].pop();
                }
                KEY_ESCAPE => {
                    self.menu.save_string_enter = false;
                    self.menu.savegamestrings[slot] = self.menu.save_old_string.clone();
                }
                KEY_ENTER => {
                    self.menu.save_string_enter = false;
                    if !self.menu.savegamestrings[slot].is_empty() {
                        self.m_do_save(slot as i32);
                    }
                }
                _ => {
                    let c = if (b'a' as i32..=b'z' as i32).contains(&ch) { ch - 32 } else { ch };
                    if (32..=95).contains(&c) {
                        let w = crate::screen::font_string_width(&self.wad, &self.menu.savegamestrings[slot]);
                        if self.menu.savegamestrings[slot].len() < 23 && w < 176 {
                            self.menu.savegamestrings[slot].push(c as u8 as char);
                        }
                    }
                }
            }
            return true;
        }

        // notes and questions
        if self.menu.message_to_print {
            if self.menu.message_needs_input
                && !(ch == ' ' as i32 || ch == 'n' as i32 || ch == 'y' as i32 || ch == KEY_ESCAPE)
            {
                return false;
            }
            self.menuactive = self.menu.message_last_menu_active;
            self.menu.message_to_print = false;
            let r = self.menu.message_routine;
            self.m_message_routine(r, ch);
            self.menuactive = false;
            if !(r == MsgRoutine::Quit && ch == 'y' as i32) {
                self.snd(SFX_SWTCHX);
            }
            return true;
        }

        if self.devparm && ch == KEY_F1 {
            self.gameaction = GameAction::Screenshot;
            return true;
        }

        if !self.menuactive {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if self.automapactive || self.hu.chat_on {
                        return false;
                    }
                    self.m_size_display(if ch == KEY_MINUS { 0 } else { 1 });
                    self.snd(SFX_STNMOV);
                    return true;
                }
                KEY_F1 => {
                    self.m_start_control_panel();
                    self.menu.help_by_f1 = true;
                    self.menu.current = if self.m_ultimate() { MenuId::Read2 } else { MenuId::Read1 };
                    self.menu.item_on = 0;
                    self.snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F2 => {
                    self.m_start_control_panel();
                    self.snd(SFX_SWTCHN);
                    self.m_save_game();
                    return true;
                }
                KEY_F3 => {
                    self.m_start_control_panel();
                    self.snd(SFX_SWTCHN);
                    self.m_load_game();
                    return true;
                }
                KEY_F4 => {
                    self.m_start_control_panel();
                    self.menu.current = MenuId::Sound;
                    self.menu.item_on = 0;
                    self.snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F5 => {
                    self.m_change_detail();
                    self.snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F6 => {
                    self.snd(SFX_SWTCHN);
                    self.m_quick_save();
                    return true;
                }
                KEY_F7 => {
                    self.snd(SFX_SWTCHN);
                    self.m_end_game();
                    return true;
                }
                KEY_F8 => {
                    self.m_change_messages();
                    self.snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F9 => {
                    self.snd(SFX_SWTCHN);
                    self.m_quick_load();
                    return true;
                }
                KEY_F10 => {
                    self.snd(SFX_SWTCHN);
                    self.m_start_control_panel();
                    self.m_quit_doom();
                    return true;
                }
                KEY_F11 => {
                    self.settings.usegamma += 1;
                    if self.settings.usegamma > 4 {
                        self.settings.usegamma = 0;
                    }
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(self.info.text(&format!("gamma {}", self.settings.usegamma)).to_string());
                    self.menu.gamma_reset = true;
                    return true;
                }
                KEY_ESCAPE => {
                    self.m_start_control_panel();
                    self.snd(SFX_SWTCHN);
                    return true;
                }
                _ => return false,
            }
        }

        let def = self.m_menu_def(self.menu.current);
        let n = def.items.len() as i32;
        let cur = self.menu.current;
        let on = self.menu.item_on;
        match ch {
            KEY_DOWNARROW => {
                loop {
                    if self.menu.item_on + 1 > n - 1 {
                        self.menu.item_on = 0;
                    } else {
                        self.menu.item_on += 1;
                    }
                    self.snd(SFX_PSTOP);
                    if def.items[self.menu.item_on as usize].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    if self.menu.item_on == 0 {
                        self.menu.item_on = n - 1;
                    } else {
                        self.menu.item_on -= 1;
                    }
                    self.snd(SFX_PSTOP);
                    if def.items[self.menu.item_on as usize].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if def.items[on as usize].status == 2 {
                    self.snd(SFX_STNMOV);
                    self.m_item_effect(cur, on, if ch == KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let st = def.items[on as usize].status;
                if st > 0 {
                    self.menu.last_on[cur as usize] = on;
                    if st == 2 {
                        self.m_item_effect(cur, on, 1);
                        self.snd(SFX_STNMOV);
                    } else {
                        self.m_item_effect(cur, on, on);
                        self.snd(SFX_PISTOL);
                    }
                }
                true
            }
            KEY_ESCAPE => {
                self.menu.last_on[cur as usize] = on;
                self.m_clear_menus();
                self.snd(SFX_SWTCHX);
                true
            }
            KEY_BACKSPACE => {
                self.menu.last_on[cur as usize] = on;
                if let Some(p) = def.prev {
                    self.menu.current = p;
                    self.menu.item_on = self.menu.last_on[p as usize];
                    self.snd(SFX_SWTCHN);
                }
                true
            }
            _ => {
                for i in (on + 1)..n {
                    if def.items[i as usize].alpha as i32 == ch {
                        self.menu.item_on = i;
                        self.snd(SFX_PSTOP);
                        return true;
                    }
                }
                for i in 0..=on {
                    if def.items[i as usize].alpha as i32 == ch {
                        self.menu.item_on = i;
                        self.snd(SFX_PSTOP);
                        return true;
                    }
                }
                false
            }
        }
    }

    /// Open the main menu.
    pub fn m_start_control_panel(&mut self) {
        if self.menuactive {
            return;
        }
        self.menuactive = true;
        self.menu.current = MenuId::Main;
        self.menu.item_on = self.menu.last_on[MenuId::Main as usize];
    }

    /// Once per time step (chapter 01 §3.5): the skull, and a pending quit.
    pub fn m_ticker(&mut self) {
        self.menu.clock += 1;
        self.menu.skull_anim_counter -= 1;
        if self.menu.skull_anim_counter <= 0 {
            self.menu.which_skull ^= 1;
            self.menu.skull_anim_counter = 8;
        }
        if let Some(t) = self.quit_at {
            if self.menu.clock >= t {
                self.quit_requested = true;
            }
        }
    }
}
