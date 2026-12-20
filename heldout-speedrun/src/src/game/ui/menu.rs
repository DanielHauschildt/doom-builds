//! Menus, notes and questions (chapter 10 §4). Drawing is in `crate::draw::ui::menu`.
use crate::game::event::*;
use crate::game::sound::{sfx, SoundCmd};
use crate::game::{Game, GameMode, GameState, GameVersion};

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
    Help1,
    Help2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Routine {
    None,
    NewGame,
    Options,
    LoadGame,
    SaveGame,
    ReadThis,
    Quit,
    Episode,
    Skill,
    EndGame,
    Messages,
    Detail,
    ScreenSize,
    Sensitivity,
    SoundMenu,
    SfxVol,
    MusicVol,
    LoadSelect,
    SaveSelect,
    ReadThis2,
    FinishReadThis,
}

#[derive(Clone, Copy, Debug)]
pub struct MenuItem {
    /// -1 empty, 0 can't be chosen, 1 normal, 2 slider
    pub status: i32,
    pub name: &'static str,
    pub routine: Routine,
    pub key: u8,
}

const fn it(status: i32, name: &'static str, routine: Routine, key: u8) -> MenuItem {
    MenuItem { status, name, routine, key }
}

#[derive(Clone, Debug)]
pub struct MenuDef {
    pub items: Vec<MenuItem>,
    pub prev: Option<MenuId>,
    pub x: i32,
    pub y: i32,
    pub last_on: usize,
}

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
    pub active: bool,
    pub current: MenuId,
    pub item_on: usize,
    pub defs: Vec<MenuDef>,
    pub which_skull: usize,
    pub skull_anim_counter: i32,
    pub message_to_print: bool,
    pub message_string: String,
    pub message_needs_input: bool,
    pub message_routine: MsgRoutine,
    pub message_last_menu_active: bool,
    pub save_string_enter: bool,
    pub save_slot: usize,
    pub save_old_string: String,
    pub savegamestrings: [String; 6],
    pub epi: i32,
    pub quick_save_slot: i32,
    pub mousewait: i64,
    pub mousex: i32,
    pub mousey: i32,
    pub lastx: i32,
    pub lasty: i32,
    /// sound clock at which the program ends after "yes" to quit
    pub quit_at_ms: Option<u64>,
    pub initialized: bool,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            active: false,
            current: MenuId::Main,
            item_on: 0,
            defs: Vec::new(),
            which_skull: 0,
            skull_anim_counter: 10,
            message_to_print: false,
            message_string: String::new(),
            message_needs_input: false,
            message_routine: MsgRoutine::None,
            message_last_menu_active: false,
            save_string_enter: false,
            save_slot: 0,
            save_old_string: String::new(),
            savegamestrings: Default::default(),
            epi: 0,
            quick_save_slot: -1,
            mousewait: 0,
            mousex: 0,
            mousey: 0,
            lastx: 0,
            lasty: 0,
            quit_at_ms: None,
            initialized: false,
        }
    }
}

impl Menu {
    pub fn def(&self, id: MenuId) -> &MenuDef {
        &self.defs[id as usize]
    }
    pub fn def_mut(&mut self, id: MenuId) -> &mut MenuDef {
        &mut self.defs[id as usize]
    }
    pub fn cur(&self) -> &MenuDef {
        self.def(self.current)
    }
}

/// Builds the menus for the game file (M_Init).
fn build_defs(mode: GameMode, version: GameVersion) -> Vec<MenuDef> {
    use Routine::*;
    let doom2 = mode == GameMode::Commercial;
    let mut main = vec![
        it(1, "M_NGAME", NewGame, b'n'),
        it(1, "M_OPTION", Options, b'o'),
        it(1, "M_LOADG", LoadGame, b'l'),
        it(1, "M_SAVEG", SaveGame, b's'),
        it(1, "M_RDTHIS", ReadThis, b'r'),
        it(1, "M_QUITG", Quit, b'q'),
    ];
    let mut main_y = 64;
    if doom2 {
        main.remove(4);
        main_y += 8;
    }
    let mut epi = vec![
        it(1, "M_EPI1", Episode, b'k'),
        it(1, "M_EPI2", Episode, b't'),
        it(1, "M_EPI3", Episode, b'i'),
        it(1, "M_EPI4", Episode, b't'),
    ];
    if version < GameVersion::Ultimate {
        epi.pop();
    }
    let skill = vec![
        it(1, "M_JKILL", Skill, b'i'),
        it(1, "M_ROUGH", Skill, b'h'),
        it(1, "M_HURT", Skill, b'h'),
        it(1, "M_ULTRA", Skill, b'u'),
        it(1, "M_NMARE", Skill, b'n'),
    ];
    let options = vec![
        it(1, "M_ENDGAM", EndGame, b'e'),
        it(1, "M_MESSG", Messages, b'm'),
        it(1, "M_DETAIL", Detail, b'g'),
        it(2, "M_SCRNSZ", ScreenSize, b's'),
        it(-1, "", Routine::None, 0),
        it(2, "M_MSENS", Sensitivity, b'm'),
        it(-1, "", Routine::None, 0),
        it(1, "M_SVOL", SoundMenu, b's'),
    ];
    let sound = vec![
        it(2, "M_SFXVOL", SfxVol, b's'),
        it(-1, "", Routine::None, 0),
        it(2, "M_MUSVOL", MusicVol, b'm'),
        it(-1, "", Routine::None, 0),
    ];
    let load: Vec<MenuItem> = (0..6).map(|i| it(1, "", LoadSelect, b'1' + i as u8)).collect();
    let save: Vec<MenuItem> = (0..6).map(|i| it(1, "", SaveSelect, b'1' + i as u8)).collect();
    // help pages: Help1 is the first page (help2, or help in Doom II),
    // Help2 the second one (help1, or help in Final Doom by F1)
    let h1 = if doom2 {
        MenuDef { items: vec![it(1, "", FinishReadThis, 0)], prev: Some(MenuId::Main), x: 330, y: 165, last_on: 0 }
    } else {
        MenuDef { items: vec![it(1, "", ReadThis2, 0)], prev: Some(MenuId::Main), x: 280, y: 185, last_on: 0 }
    };
    let h2_prev = if version >= GameVersion::Ultimate { Option::None } else { Some(MenuId::Help1) };
    let h2 = MenuDef { items: vec![it(1, "", FinishReadThis, 0)], prev: h2_prev, x: 330, y: 175, last_on: 0 };
    vec![
        MenuDef { items: main, prev: Option::None, x: 97, y: main_y, last_on: 0 },
        MenuDef { items: epi, prev: Some(MenuId::Main), x: 48, y: 63, last_on: 0 },
        MenuDef { items: skill, prev: Some(if doom2 { MenuId::Main } else { MenuId::Episode }), x: 48, y: 63, last_on: 2 },
        MenuDef { items: options, prev: Some(MenuId::Main), x: 60, y: 37, last_on: 0 },
        MenuDef { items: sound, prev: Some(MenuId::Options), x: 80, y: 64, last_on: 0 },
        MenuDef { items: load, prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 },
        MenuDef { items: save, prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 },
        h1,
        h2,
    ]
}

/// Width of a text in the font (chapter 10 §0.3); `widths[c-33]` for `!`..`_`.
pub fn string_width(widths: &[i32; 63], s: &str) -> i32 {
    let mut w = 0;
    for c in s.bytes() {
        let c = c.to_ascii_uppercase() as i32 - 33;
        if (0..63).contains(&c) {
            w += widths[c as usize];
        } else {
            w += 4;
        }
    }
    w
}

impl Game {
    fn menu_init(&mut self) {
        if !self.ui.menu.initialized {
            self.ui.menu.defs = build_defs(self.mode, self.version);
            self.ui.menu.initialized = true;
        }
    }

    pub fn menu_active(&self) -> bool {
        self.ui.menu.active
    }

    /// The font widths, read from the game file.
    pub fn font_widths(&self) -> [i32; 63] {
        let mut w = [4; 63];
        for i in 0..63 {
            if let Some(d) = self.wad.opt(&format!("STCFN{:03}", i + 33)) {
                w[i] = i16::from_le_bytes([d[0], d[1]]) as i32;
            }
        }
        w
    }

    pub fn menu_start_control_panel(&mut self) {
        self.menu_init();
        let m = &mut self.ui.menu;
        if m.active {
            return;
        }
        m.active = true;
        m.current = MenuId::Main;
        m.item_on = m.def(MenuId::Main).last_on;
    }

    fn menu_setup_next(&mut self, id: MenuId) {
        let m = &mut self.ui.menu;
        m.current = id;
        m.item_on = m.def(id).last_on;
    }

    fn menu_clear(&mut self) {
        self.ui.menu.active = false;
    }

    fn menu_start_message(&mut self, s: String, routine: MsgRoutine, input: bool) {
        let m = &mut self.ui.menu;
        m.message_last_menu_active = m.active;
        m.message_to_print = true;
        m.message_string = s;
        m.message_routine = routine;
        m.message_needs_input = input;
        m.active = true;
    }

    fn menu_read_save_strings(&mut self) {
        let empty = self.text("empty slot");
        for i in 0..6 {
            let path = self.savegame_path(i as i32);
            let (s, status) = match std::fs::read(&path) {
                Ok(d) if d.len() >= 24 => {
                    let n = d[..24].iter().position(|&b| b == 0).unwrap_or(24);
                    (String::from_utf8_lossy(&d[..n]).to_string(), 1)
                }
                Ok(d) => {
                    let n = d.iter().position(|&b| b == 0).unwrap_or(d.len());
                    (String::from_utf8_lossy(&d[..n]).to_string(), 0)
                }
                Err(_) => (empty.clone(), 0),
            };
            self.ui.menu.savegamestrings[i] = s;
            self.ui.menu.def_mut(MenuId::Load).items[i].status = status;
        }
    }

    fn usergame_level(&self) -> bool {
        self.gamestate == GameState::Level
    }

    fn m_new_game(&mut self) {
        if self.netgame && !self.demo.playback {
            let t = self.text("note new game in network game");
            self.menu_start_message(t, MsgRoutine::None, false);
            return;
        }
        if self.mode == GameMode::Commercial {
            self.menu_setup_next(MenuId::Skill);
        } else {
            self.menu_setup_next(MenuId::Episode);
        }
    }

    fn m_episode(&mut self, choice: usize) {
        if self.mode == GameMode::Shareware && choice != 0 {
            let t = self.text("note shareware");
            self.menu_start_message(t, MsgRoutine::None, false);
            self.menu_setup_next(MenuId::Help1);
            return;
        }
        self.ui.menu.epi = choice as i32;
        self.menu_setup_next(MenuId::Skill);
    }

    fn m_choose_skill(&mut self, choice: usize) {
        if choice == 4 {
            let t = self.text("ask nightmare");
            self.menu_start_message(t, MsgRoutine::Nightmare, true);
            return;
        }
        let e = self.ui.menu.epi + 1;
        self.defer_new_game(choice as i32, e, 1);
        self.menu_clear();
    }

    fn m_end_game(&mut self) {
        if !self.usergame {
            self.start_sound(None, sfx("oof"));
            return;
        }
        if self.netgame {
            let t = self.text("note end network game");
            self.menu_start_message(t, MsgRoutine::None, false);
            return;
        }
        let t = self.text("ask end game");
        self.menu_start_message(t, MsgRoutine::EndGame, true);
    }

    fn m_change_messages(&mut self) {
        self.cfg.show_messages = 1 - self.cfg.show_messages;
        let cp = self.consoleplayer;
        let t = if self.cfg.show_messages == 0 { self.text("messages off") } else { self.text("messages on") };
        self.players[cp].message = Some(t);
        self.ui.hu.dontfuckwithme = true;
    }

    fn m_change_detail(&mut self) {
        self.cfg.detaillevel = 1 - self.cfg.detaillevel;
        self.ui.setsizeneeded = true;
        let cp = self.consoleplayer;
        let t = if self.cfg.detaillevel == 0 { self.text("high detail") } else { self.text("low detail") };
        self.players[cp].message = Some(t);
    }

    fn m_size_display(&mut self, choice: i32) {
        let size = self.cfg.screenblocks - 3;
        if choice == 0 {
            if size > 0 {
                self.cfg.screenblocks -= 1;
            }
        } else if size < 8 {
            self.cfg.screenblocks += 1;
        }
        self.ui.setsizeneeded = true;
    }

    fn m_load_game(&mut self) {
        if self.netgame {
            let t = self.text("note load in network game");
            self.menu_start_message(t, MsgRoutine::None, false);
            return;
        }
        self.menu_setup_next(MenuId::Load);
        self.menu_read_save_strings();
    }

    fn m_save_game(&mut self) {
        if !self.usergame {
            let t = self.text("note save without game");
            self.menu_start_message(t, MsgRoutine::None, false);
            return;
        }
        if !self.usergame_level() {
            return;
        }
        self.menu_setup_next(MenuId::Save);
        self.menu_read_save_strings();
    }

    fn m_do_save(&mut self, slot: usize) {
        let desc = self.ui.menu.savegamestrings[slot].clone();
        self.request_save_game(slot as i32, desc);
        self.menu_clear();
        if self.ui.menu.quick_save_slot == -2 {
            self.ui.menu.quick_save_slot = slot as i32;
        }
    }

    fn m_quick_save(&mut self) {
        if !self.usergame {
            self.start_sound(None, sfx("oof"));
            return;
        }
        if !self.usergame_level() {
            return;
        }
        if self.ui.menu.quick_save_slot < 0 {
            self.menu_start_control_panel();
            self.menu_read_save_strings();
            self.menu_setup_next(MenuId::Save);
            self.ui.menu.quick_save_slot = -2;
            return;
        }
        let desc = self.ui.menu.savegamestrings[self.ui.menu.quick_save_slot as usize].clone();
        let t = self.text("ask quicksave").replacen("%s", &desc, 1);
        self.menu_start_message(t, MsgRoutine::QuickSave, true);
    }

    fn m_quick_load(&mut self) {
        if self.netgame {
            let t = self.text("note quickload in network game");
            self.menu_start_message(t, MsgRoutine::None, false);
            return;
        }
        if self.ui.menu.quick_save_slot < 0 {
            let t = self.text("note no quicksave slot");
            self.menu_start_message(t, MsgRoutine::None, false);
            return;
        }
        let desc = self.ui.menu.savegamestrings[self.ui.menu.quick_save_slot as usize].clone();
        let t = self.text("ask quickload").replacen("%s", &desc, 1);
        self.menu_start_message(t, MsgRoutine::QuickLoad, true);
    }

    fn m_quit(&mut self) {
        let n = self.gametic.rem_euclid(8);
        let q = if self.mode == GameMode::Commercial { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
        let t = format!("{}\n\n{}", self.text(&q), self.text("quit ending"));
        self.menu_start_message(t, MsgRoutine::Quit, true);
    }

    fn set_sfx_volume(&mut self) {
        self.sound.sfx_volume = self.cfg.sfx_volume;
    }

    fn set_music_volume(&mut self) {
        self.sound.music_volume = self.cfg.music_volume;
        self.sound.cmds.push(SoundCmd::MusicVolume(self.cfg.music_volume));
    }

    fn menu_call(&mut self, r: Routine, choice: usize) {
        use Routine::*;
        match r {
            None => {}
            NewGame => self.m_new_game(),
            Options => self.menu_setup_next(MenuId::Options),
            LoadGame => self.m_load_game(),
            SaveGame => self.m_save_game(),
            ReadThis => {
                if self.version >= GameVersion::Ultimate && self.mode != GameMode::Commercial {
                    self.menu_setup_next(MenuId::Help2)
                } else {
                    self.menu_setup_next(MenuId::Help1)
                }
            }
            ReadThis2 => self.menu_setup_next(MenuId::Help2),
            FinishReadThis => self.menu_setup_next(MenuId::Main),
            Quit => self.m_quit(),
            Episode => self.m_episode(choice),
            Skill => self.m_choose_skill(choice),
            EndGame => self.m_end_game(),
            Messages => self.m_change_messages(),
            Detail => self.m_change_detail(),
            ScreenSize => self.m_size_display(choice as i32),
            Sensitivity => {
                if choice == 0 {
                    if self.cfg.mouse_sensitivity > 0 {
                        self.cfg.mouse_sensitivity -= 1;
                    }
                } else if self.cfg.mouse_sensitivity < 9 {
                    self.cfg.mouse_sensitivity += 1;
                }
            }
            SoundMenu => self.menu_setup_next(MenuId::Sound),
            SfxVol => {
                if choice == 0 {
                    if self.cfg.sfx_volume > 0 {
                        self.cfg.sfx_volume -= 1;
                    }
                } else if self.cfg.sfx_volume < 15 {
                    self.cfg.sfx_volume += 1;
                }
                self.set_sfx_volume();
            }
            MusicVol => {
                if choice == 0 {
                    if self.cfg.music_volume > 0 {
                        self.cfg.music_volume -= 1;
                    }
                } else if self.cfg.music_volume < 15 {
                    self.cfg.music_volume += 1;
                }
                self.set_music_volume();
            }
            LoadSelect => {
                self.request_load_game(choice as i32);
                self.menu_clear();
            }
            SaveSelect => {
                let m = &mut self.ui.menu;
                m.save_string_enter = true;
                m.save_slot = choice;
                m.save_old_string = m.savegamestrings[choice].clone();
                if m.savegamestrings[choice] == self.info.text("empty slot") {
                    m.savegamestrings[choice].clear();
                }
            }
        }
    }

    /// Effect of the answer to a question; returns false if the program ends
    /// (no closing sound).
    fn menu_message_routine(&mut self, r: MsgRoutine, ch: i32) -> bool {
        let yes = ch == b'y' as i32;
        match r {
            MsgRoutine::None => {}
            MsgRoutine::Nightmare => {
                if yes {
                    let e = self.ui.menu.epi + 1;
                    self.defer_new_game(4, e, 1);
                    self.menu_clear();
                }
            }
            MsgRoutine::EndGame => {
                if yes {
                    let cur = self.ui.menu.current;
                    let on = self.ui.menu.item_on;
                    self.ui.menu.def_mut(cur).last_on = on;
                    self.menu_clear();
                    self.start_title();
                }
            }
            MsgRoutine::Quit => {
                if yes {
                    if self.netgame {
                        self.quit_requested = true;
                    } else {
                        const D1: [&str; 8] = ["pldeth", "dmpain", "popain", "slop", "telept", "posit1", "posit3", "sgtatk"];
                        const D2: [&str; 8] = ["vilact", "getpow", "boscub", "slop", "skeswg", "kntdth", "bspact", "sgtatk"];
                        let i = ((self.gametic >> 2) & 7) as usize;
                        let s = if self.mode == GameMode::Commercial { D2[i] } else { D1[i] };
                        self.start_sound(None, sfx(s));
                        self.ui.menu.quit_at_ms = Some(self.sound.clock_ms + 1500);
                    }
                    return false;
                }
            }
            MsgRoutine::QuickSave => {
                if yes {
                    let s = self.ui.menu.quick_save_slot as usize;
                    self.m_do_save(s);
                    self.start_sound(None, sfx("swtchx"));
                }
            }
            MsgRoutine::QuickLoad => {
                if yes {
                    let s = self.ui.menu.quick_save_slot;
                    self.request_load_game(s);
                    self.menu_clear();
                    self.start_sound(None, sfx("swtchx"));
                }
            }
        }
        true
    }

    pub fn menu_responder(&mut self, ev: &Event) -> bool {
        self.menu_init();
        let mut ch: i32 = -1;
        let now = crate::game::ui::real_tics(self);
        match *ev {
            Event::Joystick { buttons, x, y, .. } => {
                if !self.ui.menu.active {
                    return false;
                }
                if y < 0 {
                    ch = KEY_UPARROW;
                } else if y > 0 {
                    ch = KEY_DOWNARROW;
                }
                if x < 0 {
                    ch = KEY_LEFTARROW;
                } else if x > 0 {
                    ch = KEY_RIGHTARROW;
                }
                let fire = self.cfg.joyb_fire;
                let usej = self.cfg.joyb_use;
                if fire >= 0 && buttons & (1 << fire) != 0 {
                    ch = KEY_ENTER;
                }
                if usej >= 0 && buttons & (1 << usej) != 0 {
                    ch = if self.ui.menu.save_string_enter { KEY_ESCAPE } else { KEY_BACKSPACE };
                }
                if self.ui.menu.message_to_print && self.ui.menu.message_needs_input {
                    if ch == KEY_ENTER {
                        ch = b'y' as i32;
                    } else if ch == KEY_BACKSPACE {
                        ch = b'n' as i32;
                    }
                }
            }
            Event::Mouse { buttons, dx, dy } => {
                if !self.ui.menu.active || self.ui.menu.mousewait >= now {
                    return false;
                }
                let m = &mut self.ui.menu;
                m.mousey += dy;
                if m.mousey < m.lasty - 30 {
                    ch = KEY_DOWNARROW;
                    m.mousewait = now + 5;
                    m.lasty -= 30;
                    m.mousey = m.lasty;
                } else if m.mousey > m.lasty + 30 {
                    ch = KEY_UPARROW;
                    m.mousewait = now + 5;
                    m.lasty += 30;
                    m.mousey = m.lasty;
                }
                m.mousex += dx;
                if m.mousex < m.lastx - 30 {
                    ch = KEY_LEFTARROW;
                    m.mousewait = now + 5;
                    m.lastx -= 30;
                    m.mousex = m.lastx;
                } else if m.mousex > m.lastx + 30 {
                    ch = KEY_RIGHTARROW;
                    m.mousewait = now + 5;
                    m.lastx += 30;
                    m.mousex = m.lastx;
                }
                if buttons & 1 != 0 {
                    ch = KEY_ENTER;
                    m.mousewait = now + 15;
                }
                if buttons & 2 != 0 {
                    ch = KEY_BACKSPACE;
                    m.mousewait = now + 15;
                }
            }
            Event::KeyDown(k) => ch = k,
            Event::Quit => {
                let m = &self.ui.menu;
                if m.active && m.message_to_print && m.message_routine == MsgRoutine::Quit {
                    self.ui.menu.message_to_print = false;
                    self.menu_message_routine(MsgRoutine::Quit, b'y' as i32);
                } else {
                    self.start_sound(None, sfx("swtchn"));
                    self.m_quit();
                }
                return true;
            }
            _ => {}
        }
        if ch == -1 {
            return false;
        }

        // typing a description
        if self.ui.menu.save_string_enter {
            let widths = self.font_widths();
            let m = &mut self.ui.menu;
            let slot = m.save_slot;
            match ch {
                KEY_BACKSPACE => {
                    m.savegamestrings[slot].pop();
                }
                KEY_ESCAPE => {
                    m.save_string_enter = false;
                    m.savegamestrings[slot] = m.save_old_string.clone();
                }
                KEY_ENTER => {
                    m.save_string_enter = false;
                    if !m.savegamestrings[slot].is_empty() {
                        self.m_do_save(slot);
                    }
                }
                _ => {
                    let c = if (0..128).contains(&ch) { (ch as u8).to_ascii_uppercase() as i32 } else { ch };
                    if (32..=95).contains(&c)
                        && m.savegamestrings[slot].len() < 23
                        && string_width(&widths, &m.savegamestrings[slot]) < 176
                    {
                        m.savegamestrings[slot].push(c as u8 as char);
                    }
                }
            }
            return true;
        }

        // notes and questions
        if self.ui.menu.message_to_print {
            if self.ui.menu.message_needs_input
                && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE)
            {
                return false;
            }
            let m = &mut self.ui.menu;
            m.active = m.message_last_menu_active;
            m.message_to_print = false;
            let r = m.message_routine;
            let sound = self.menu_message_routine(r, ch);
            self.ui.menu.active = false;
            if sound {
                self.start_sound(None, sfx("swtchx"));
            }
            return true;
        }

        if self.devparm && ch == KEY_F1 {
            self.gameaction = crate::game::GameAction::Screenshot;
            return true;
        }

        if !self.ui.menu.active {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if self.ui.am.active || self.ui.hu.chat_on {
                        return false;
                    }
                    self.m_size_display(if ch == KEY_MINUS { 0 } else { 1 });
                    self.start_sound(None, sfx("stnmov"));
                    return true;
                }
                KEY_F1 => {
                    self.menu_start_control_panel();
                    let id = if self.version >= GameVersion::Ultimate {
                        MenuId::Help2
                    } else {
                        MenuId::Help1
                    };
                    self.ui.menu.current = id;
                    self.ui.menu.item_on = 0;
                    self.start_sound(None, sfx("swtchn"));
                    return true;
                }
                KEY_F2 => {
                    self.menu_start_control_panel();
                    self.start_sound(None, sfx("swtchn"));
                    self.m_save_game();
                    return true;
                }
                KEY_F3 => {
                    self.menu_start_control_panel();
                    self.start_sound(None, sfx("swtchn"));
                    self.m_load_game();
                    return true;
                }
                KEY_F4 => {
                    self.menu_start_control_panel();
                    self.ui.menu.current = MenuId::Sound;
                    self.ui.menu.item_on = 0;
                    self.start_sound(None, sfx("swtchn"));
                    return true;
                }
                KEY_F5 => {
                    self.m_change_detail();
                    self.start_sound(None, sfx("swtchn"));
                    return true;
                }
                KEY_F6 => {
                    self.start_sound(None, sfx("swtchn"));
                    self.m_quick_save();
                    return true;
                }
                KEY_F7 => {
                    self.start_sound(None, sfx("swtchn"));
                    self.m_end_game();
                    return true;
                }
                KEY_F8 => {
                    self.m_change_messages();
                    self.start_sound(None, sfx("swtchn"));
                    return true;
                }
                KEY_F9 => {
                    self.start_sound(None, sfx("swtchn"));
                    self.m_quick_load();
                    return true;
                }
                KEY_F10 => {
                    self.start_sound(None, sfx("swtchn"));
                    self.m_quit();
                    return true;
                }
                KEY_F11 => {
                    self.cfg.usegamma += 1;
                    if self.cfg.usegamma > 4 {
                        self.cfg.usegamma = 0;
                    }
                    let cp = self.consoleplayer;
                    let t = self.text(&format!("gamma {}", self.cfg.usegamma));
                    self.players[cp].message = Some(t);
                    self.ui.st.shown_palette = 0;
                    return true;
                }
                _ => {}
            }
            if ch == KEY_ESCAPE {
                self.menu_start_control_panel();
                self.start_sound(None, sfx("swtchn"));
                return true;
            }
            return false;
        }

        // keys in a menu
        let cur = self.ui.menu.current;
        let n = self.ui.menu.def(cur).items.len();
        match ch {
            KEY_DOWNARROW => {
                loop {
                    let m = &mut self.ui.menu;
                    m.item_on = if m.item_on + 1 > n - 1 { 0 } else { m.item_on + 1 };
                    self.start_sound(None, sfx("pstop"));
                    if self.ui.menu.def(cur).items[self.ui.menu.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    let m = &mut self.ui.menu;
                    m.item_on = if m.item_on == 0 { n - 1 } else { m.item_on - 1 };
                    self.start_sound(None, sfx("pstop"));
                    if self.ui.menu.def(cur).items[self.ui.menu.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                let item = self.ui.menu.def(cur).items[self.ui.menu.item_on];
                if item.routine != Routine::None && item.status == 2 {
                    self.start_sound(None, sfx("stnmov"));
                    self.menu_call(item.routine, if ch == KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let on = self.ui.menu.item_on;
                let item = self.ui.menu.def(cur).items[on];
                if item.routine != Routine::None && item.status > 0 {
                    self.ui.menu.def_mut(cur).last_on = on;
                    if item.status == 2 {
                        self.menu_call(item.routine, 1);
                        self.start_sound(None, sfx("stnmov"));
                    } else {
                        self.menu_call(item.routine, on);
                        self.start_sound(None, sfx("pistol"));
                    }
                }
                true
            }
            KEY_ESCAPE => {
                let on = self.ui.menu.item_on;
                self.ui.menu.def_mut(cur).last_on = on;
                self.menu_clear();
                self.start_sound(None, sfx("swtchx"));
                true
            }
            KEY_BACKSPACE => {
                let on = self.ui.menu.item_on;
                self.ui.menu.def_mut(cur).last_on = on;
                if let Some(p) = self.ui.menu.def(cur).prev {
                    self.ui.menu.current = p;
                    self.ui.menu.item_on = self.ui.menu.def(p).last_on;
                    self.start_sound(None, sfx("swtchn"));
                }
                true
            }
            _ => {
                let on = self.ui.menu.item_on;
                let items = self.ui.menu.def(cur).items.clone();
                for i in (on + 1..n).chain(0..=on) {
                    if items[i].key != 0 && items[i].key as i32 == ch {
                        self.ui.menu.item_on = i;
                        self.start_sound(None, sfx("pstop"));
                        return true;
                    }
                }
                false
            }
        }
    }

    /// Once per time step, not during a melt (chapter 10 §4.1).
    pub fn menu_ticker(&mut self) {
        let m = &mut self.ui.menu;
        m.skull_anim_counter -= 1;
        if m.skull_anim_counter <= 0 {
            m.which_skull ^= 1;
            m.skull_anim_counter = 8;
        }
        if let Some(t) = m.quit_at_ms {
            if self.sound.clock_ms >= t {
                self.quit_requested = true;
            }
        }
    }
}
