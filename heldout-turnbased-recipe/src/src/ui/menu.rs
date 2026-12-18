//! Menus, notes, questions, function keys (chapter 10 §4).

use super::gfx;
use super::Ui;
use crate::draw::render::Renderer;
use crate::game::input::*;
use crate::game::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId {
    Main,
    Episode,
    NewGame,
    Options,
    Sound,
    Load,
    Save,
    Read1,
    Read2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MsgRoutine {
    Nightmare,
    EndGame,
    Quit,
    QuickSave,
    QuickLoad,
}

#[derive(Clone)]
pub struct Item {
    /// -1 empty, 0 can't be chosen, 1 normal, 2 slider
    pub status: i32,
    pub name: String,
    pub alpha: u8,
}

#[derive(Clone)]
pub struct MenuDef {
    pub items: Vec<Item>,
    pub prev: Option<MenuId>,
    pub x: i32,
    pub y: i32,
    pub last_on: usize,
}

fn item(status: i32, name: &str, alpha: u8) -> Item {
    Item { status, name: name.to_string(), alpha }
}

pub struct Menu {
    pub active: bool,
    pub current: MenuId,
    pub item_on: usize,
    pub defs: Vec<MenuDef>,
    pub which_skull: usize,
    skull_counter: i32,
    pub message_to_print: bool,
    pub message_string: String,
    message_routine: Option<MsgRoutine>,
    message_needs_input: bool,
    message_last_menu_active: bool,
    pub save_string_enter: bool,
    pub save_slot: usize,
    save_old: String,
    pub savegamestrings: [String; 6],
    pub quick_save_slot: i32,
    epi: i32,
    pub inhelpscreens: bool,
    /// Pages of the help screens: (lump name of Read1, lump of Read2).
    read1_page: String,
    read2_page: String,
    f1_menu: MenuId,
    rdthis_menu: MenuId,
    read1_next: Option<MenuId>,
    // mouse in the menu
    clock: i32,
    mousewait: i32,
    mousex: i32,
    mousey: i32,
    lastx: i32,
    lasty: i32,
}

impl Menu {
    pub fn new(game: &Game) -> Menu {
        let commercial = game.gamemode == GameMode::Commercial;
        let mut main = MenuDef {
            items: vec![item(1, "M_NGAME", b'n'), item(1, "M_OPTION", b'o'), item(1, "M_LOADG", b'l'), item(1, "M_SAVEG", b's'), item(1, "M_RDTHIS", b'r'), item(1, "M_QUITG", b'q')],
            prev: None,
            x: 97,
            y: 64,
            last_on: 0,
        };
        if commercial {
            main.items.remove(4);
            main.y += 8;
        }
        let mut epi_items = vec![item(1, "M_EPI1", b'k'), item(1, "M_EPI2", b't'), item(1, "M_EPI3", b'i')];
        if game.gamemode == GameMode::Retail || game.gameversion >= GameVersion::Ultimate && !commercial {
            epi_items.push(item(1, "M_EPI4", b't'));
        }
        let episode = MenuDef { items: epi_items, prev: Some(MenuId::Main), x: 48, y: 63, last_on: 0 };
        let newgame = MenuDef {
            items: vec![item(1, "M_JKILL", b'i'), item(1, "M_ROUGH", b'h'), item(1, "M_HURT", b'h'), item(1, "M_ULTRA", b'u'), item(1, "M_NMARE", b'n')],
            prev: Some(if commercial { MenuId::Main } else { MenuId::Episode }),
            x: 48,
            y: 63,
            last_on: 2,
        };
        let options = MenuDef {
            items: vec![
                item(1, "M_ENDGAM", b'e'),
                item(1, "M_MESSG", b'm'),
                item(1, "M_DETAIL", b'g'),
                item(2, "M_SCRNSZ", b's'),
                item(-1, "", 0),
                item(2, "M_MSENS", b'm'),
                item(-1, "", 0),
                item(1, "M_SVOL", b's'),
            ],
            prev: Some(MenuId::Main),
            x: 60,
            y: 37,
            last_on: 0,
        };
        let sound = MenuDef {
            items: vec![item(2, "M_SFXVOL", b's'), item(-1, "", 0), item(2, "M_MUSVOL", b'm'), item(-1, "", 0)],
            prev: Some(MenuId::Options),
            x: 80,
            y: 64,
            last_on: 0,
        };
        let slots = |_: ()| (0..6).map(|i| item(1, "", b'1' + i as u8)).collect::<Vec<_>>();
        let load = MenuDef { items: slots(()), prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 };
        let save = MenuDef { items: slots(()), prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 };
        // help pages (§4.6)
        let final_doom = commercial && matches!(game.gameversion, GameVersion::Final | GameVersion::Final2);
        let ultimate = !commercial && (game.gamemode == GameMode::Retail || game.gameversion >= GameVersion::Ultimate);
        let (read1, read2, read1_page, read2_page, f1_menu, read1_next);
        if commercial && !final_doom {
            read1 = MenuDef { items: vec![item(1, "", 0)], prev: Some(MenuId::Main), x: 330, y: 165, last_on: 0 };
            read2 = MenuDef { items: vec![item(1, "", 0)], prev: Some(MenuId::Read1), x: 330, y: 175, last_on: 0 };
            read1_page = "HELP";
            read2_page = "HELP";
            f1_menu = MenuId::Read1;
            read1_next = None;
        } else if final_doom || ultimate {
            read1 = MenuDef { items: vec![item(1, "", 0)], prev: Some(MenuId::Main), x: 280, y: 185, last_on: 0 };
            read2 = MenuDef { items: vec![item(1, "", 0)], prev: None, x: 330, y: 175, last_on: 0 };
            read1_page = if final_doom { "HELP" } else { "HELP2" };
            read2_page = if final_doom { "HELP" } else { "HELP1" };
            f1_menu = MenuId::Read2;
            read1_next = Some(MenuId::Read2);
        } else {
            read1 = MenuDef { items: vec![item(1, "", 0)], prev: Some(MenuId::Main), x: 280, y: 185, last_on: 0 };
            read2 = MenuDef { items: vec![item(1, "", 0)], prev: Some(MenuId::Read1), x: 330, y: 175, last_on: 0 };
            read1_page = "HELP2";
            read2_page = "HELP1";
            f1_menu = MenuId::Read1;
            read1_next = Some(MenuId::Read2);
        }
        Menu {
            active: false,
            current: MenuId::Main,
            item_on: 0,
            defs: vec![main, episode, newgame, options, sound, load, save, read1, read2],
            which_skull: 0,
            skull_counter: 10,
            message_to_print: false,
            message_string: String::new(),
            message_routine: None,
            message_needs_input: false,
            message_last_menu_active: false,
            save_string_enter: false,
            save_slot: 0,
            save_old: String::new(),
            savegamestrings: Default::default(),
            quick_save_slot: -1,
            epi: 0,
            inhelpscreens: false,
            read1_page: read1_page.into(),
            read2_page: read2_page.into(),
            f1_menu,
            rdthis_menu: f1_menu,
            read1_next,
            clock: 0,
            mousewait: 0,
            mousex: 0,
            mousey: 0,
            lastx: 0,
            lasty: 0,
        }
    }

    pub fn def(&self, id: MenuId) -> &MenuDef {
        &self.defs[id as usize]
    }
    pub fn def_mut(&mut self, id: MenuId) -> &mut MenuDef {
        &mut self.defs[id as usize]
    }

    /// M_Ticker.
    pub fn ticker(&mut self) {
        self.clock += 1;
        self.skull_counter -= 1;
        if self.skull_counter <= 0 {
            self.which_skull ^= 1;
            self.skull_counter = 8;
        }
    }

    fn setup_next_menu(&mut self, id: MenuId) {
        self.current = id;
        self.item_on = self.def(id).last_on;
    }

    pub fn start_message(&mut self, s: String, routine: Option<MsgRoutine>, input: bool) {
        self.message_last_menu_active = self.active;
        self.message_to_print = true;
        self.message_string = s;
        self.message_routine = routine;
        self.message_needs_input = input;
        self.active = true;
    }

    /// M_StartControlPanel.
    pub fn start_control_panel(&mut self) {
        if self.active {
            return;
        }
        self.active = true;
        self.current = MenuId::Main;
        self.item_on = self.def(MenuId::Main).last_on;
    }

    fn read_save_strings(&mut self, game: &Game) {
        for i in 0..6 {
            match game.read_save_description(i as i32) {
                Some(d) => {
                    self.savegamestrings[i] = d;
                    self.def_mut(MenuId::Load).items[i].status = 1;
                }
                None => {
                    self.savegamestrings[i] = "empty slot".to_string();
                    self.def_mut(MenuId::Load).items[i].status = 0;
                }
            }
        }
    }
}

fn sound(game: &mut Game, s: i32) {
    game.start_sound(SoundOrigin::None, s);
}

impl Ui {
    fn msg(&self, game: &mut Game, key: &str) {
        let t = game.text(key);
        let c = game.consoleplayer;
        game.player_message(c, &t);
    }

    // ---------------- item effects (§4.3) ----------------

    fn m_new_game(&mut self, game: &mut Game) {
        if game.netgame && !game.gl.demoplayback {
            let t = game.text("note new game in network game");
            self.menu.start_message(t, None, false);
            return;
        }
        if game.gamemode == GameMode::Commercial {
            self.menu.setup_next_menu(MenuId::NewGame);
        } else {
            self.menu.setup_next_menu(MenuId::Episode);
        }
    }

    fn m_episode(&mut self, game: &mut Game, mut choice: usize) {
        if game.gamemode == GameMode::Shareware && choice != 0 {
            let t = game.text("note shareware");
            self.menu.start_message(t, None, false);
            self.menu.setup_next_menu(MenuId::Read1);
            return;
        }
        if game.gamemode == GameMode::Registered && choice > 2 {
            choice = 0;
        }
        self.menu.epi = choice as i32;
        self.menu.setup_next_menu(MenuId::NewGame);
    }

    fn m_choose_skill(&mut self, game: &mut Game, choice: usize) {
        if choice == 4 {
            let t = game.text("ask nightmare");
            self.menu.start_message(t, Some(MsgRoutine::Nightmare), true);
            return;
        }
        game.defered_init_new(choice as i32, self.menu.epi + 1, 1);
        self.menu.active = false;
    }

    pub fn m_end_game(&mut self, game: &mut Game) {
        if !game.usergame {
            sound(game, sfx::OOF);
            return;
        }
        if game.netgame {
            let t = game.text("note end network game");
            self.menu.start_message(t, None, false);
            return;
        }
        let t = game.text("ask end game");
        self.menu.start_message(t, Some(MsgRoutine::EndGame), true);
    }

    pub fn m_change_messages(&mut self, game: &mut Game) {
        self.show_messages = !self.show_messages;
        self.config.set("show_messages", self.show_messages as i32);
        self.msg(game, if self.show_messages { "messages on" } else { "messages off" });
        self.hud.message_dontfuckwithme = true;
    }

    pub fn m_change_detail(&mut self, game: &mut Game, renderer: &mut Renderer) {
        self.detail = 1 - self.detail;
        self.config.set("detaillevel", self.detail);
        renderer.set_view_size(self.screenblocks, self.detail);
        self.msg(game, if self.detail == 0 { "high detail" } else { "low detail" });
    }

    pub fn m_size_display(&mut self, renderer: &mut Renderer, choice: i32) {
        if choice == 0 {
            if self.screenblocks > 3 {
                self.screenblocks -= 1;
            }
        } else if self.screenblocks < 11 {
            self.screenblocks += 1;
        }
        self.config.set("screenblocks", self.screenblocks);
        renderer.set_view_size(self.screenblocks, self.detail);
    }

    fn m_load_game(&mut self, game: &mut Game) {
        if game.netgame {
            let t = game.text("note load in network game");
            self.menu.start_message(t, None, false);
            return;
        }
        self.menu.setup_next_menu(MenuId::Load);
        self.menu.read_save_strings(game);
    }

    fn m_load_select(&mut self, game: &mut Game, slot: usize) {
        let path = game.save_game_path(slot as i32);
        game.load_game(&path);
        self.menu.active = false;
    }

    fn m_save_game(&mut self, game: &mut Game) {
        if !game.usergame {
            let t = game.text("note save without game");
            self.menu.start_message(t, None, false);
            return;
        }
        if game.gamestate != GameState::Level {
            return;
        }
        self.menu.setup_next_menu(MenuId::Save);
        self.menu.read_save_strings(game);
    }

    fn m_save_select(&mut self, slot: usize) {
        self.menu.save_string_enter = true;
        self.menu.save_slot = slot;
        self.menu.save_old = self.menu.savegamestrings[slot].clone();
        if self.menu.savegamestrings[slot] == "empty slot" {
            self.menu.savegamestrings[slot].clear();
        }
    }

    fn m_do_save(&mut self, game: &mut Game, slot: usize) {
        let d = self.menu.savegamestrings[slot].clone();
        game.save_game(slot as i32, &d);
        self.menu.active = false;
        if self.menu.quick_save_slot == -2 {
            self.menu.quick_save_slot = slot as i32;
        }
    }

    fn m_quick_save(&mut self, game: &mut Game) {
        if !game.usergame {
            sound(game, sfx::OOF);
            return;
        }
        if game.gamestate != GameState::Level {
            return;
        }
        if self.menu.quick_save_slot < 0 {
            self.menu.start_control_panel();
            self.menu.read_save_strings(game);
            self.menu.setup_next_menu(MenuId::Save);
            self.menu.quick_save_slot = -2;
            return;
        }
        let t = game.text("ask quicksave").replacen("%s", &self.menu.savegamestrings[self.menu.quick_save_slot as usize], 1);
        self.menu.start_message(t, Some(MsgRoutine::QuickSave), true);
    }

    fn m_quick_load(&mut self, game: &mut Game) {
        if game.netgame {
            let t = game.text("note quickload in network game");
            self.menu.start_message(t, None, false);
            return;
        }
        if self.menu.quick_save_slot < 0 {
            let t = game.text("note no quicksave slot");
            self.menu.start_message(t, None, false);
            return;
        }
        let t = game.text("ask quickload").replacen("%s", &self.menu.savegamestrings[self.menu.quick_save_slot as usize], 1);
        self.menu.start_message(t, Some(MsgRoutine::QuickLoad), true);
    }

    pub fn m_quit(&mut self, game: &mut Game) {
        let doom2 = game.gamemode == GameMode::Commercial;
        let n = game.gametic.rem_euclid(8);
        let key = if doom2 { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
        let t = format!("{}\n\n{}", game.text(&key), game.text("quit ending"));
        self.menu.start_message(t, Some(MsgRoutine::Quit), true);
    }

    fn message_response(&mut self, game: &mut Game, routine: MsgRoutine, ch: i32) {
        if ch != b'y' as i32 {
            return;
        }
        match routine {
            MsgRoutine::Nightmare => {
                game.defered_init_new(SK_NIGHTMARE, self.menu.epi + 1, 1);
                self.menu.active = false;
            }
            MsgRoutine::EndGame => {
                let cur = self.menu.current;
                let on = self.menu.item_on;
                self.menu.def_mut(cur).last_on = on;
                self.menu.active = false;
                game.start_title();
            }
            MsgRoutine::Quit => {
                if !game.netgame {
                    let n = ((game.gametic >> 2) & 7) as usize;
                    let s = if game.gamemode == GameMode::Commercial {
                        [sfx::VILACT, sfx::GETPOW, sfx::BOSCUB, sfx::SLOP, sfx::SKESWG, sfx::KNTDTH, sfx::BSPACT, sfx::SGTATK][n]
                    } else {
                        [sfx::PLDETH, sfx::DMPAIN, sfx::POPAIN, sfx::SLOP, sfx::TELEPT, sfx::POSIT1, sfx::POSIT3, sfx::SGTATK][n]
                    };
                    sound(game, s);
                    self.quit_delay_ms = 1500;
                } else {
                    self.quit_delay_ms = 0;
                }
                self.quit_requested = true;
            }
            MsgRoutine::QuickSave => {
                let s = self.menu.quick_save_slot as usize;
                self.m_do_save(game, s);
                sound(game, sfx::SWTCHX);
            }
            MsgRoutine::QuickLoad => {
                let s = self.menu.quick_save_slot as usize;
                self.m_load_select(game, s);
                sound(game, sfx::SWTCHX);
            }
        }
    }

    /// Closing the program window (§4.5).
    pub fn window_close(&mut self, game: &mut Game) {
        if self.menu.message_to_print && self.menu.message_routine == Some(MsgRoutine::Quit) {
            self.menu.message_to_print = false;
            self.message_response(game, MsgRoutine::Quit, b'y' as i32);
            self.menu.active = false;
        } else {
            self.menu.active = false;
            self.menu.message_to_print = false;
            self.m_quit(game);
        }
        self.sync(game);
    }

    /// The effect of an item; `choice` is the item number, or 0/1 for a slider step.
    fn item_routine(&mut self, game: &mut Game, renderer: &mut Renderer, menu: MenuId, item: usize, choice: usize) {
        match menu {
            MenuId::Main => {
                let name = self.menu.def(MenuId::Main).items[item].name.clone();
                match name.as_str() {
                    "M_NGAME" => self.m_new_game(game),
                    "M_OPTION" => self.menu.setup_next_menu(MenuId::Options),
                    "M_LOADG" => self.m_load_game(game),
                    "M_SAVEG" => self.m_save_game(game),
                    "M_RDTHIS" => {
                        let r = self.menu.rdthis_menu;
                        self.menu.setup_next_menu(r);
                    }
                    _ => self.m_quit(game),
                }
            }
            MenuId::Episode => self.m_episode(game, choice),
            MenuId::NewGame => self.m_choose_skill(game, choice),
            MenuId::Options => match item {
                0 => self.m_end_game(game),
                1 => self.m_change_messages(game),
                2 => self.m_change_detail(game, renderer),
                3 => self.m_size_display(renderer, choice as i32),
                5 => {
                    if choice == 0 {
                        if self.mouse_sensitivity > 0 {
                            self.mouse_sensitivity -= 1;
                        }
                    } else if self.mouse_sensitivity < 9 {
                        self.mouse_sensitivity += 1;
                    }
                    self.config.set("mouse_sensitivity", self.mouse_sensitivity);
                    game.input.mouse_sensitivity = self.mouse_sensitivity;
                }
                7 => self.menu.setup_next_menu(MenuId::Sound),
                _ => {}
            },
            MenuId::Sound => {
                let (name, v) = if item == 0 { ("sfx_volume", &mut game.sound.sfx_volume) } else { ("music_volume", &mut game.sound.music_volume) };
                if choice == 0 {
                    if *v > 0 {
                        *v -= 1;
                    }
                } else if *v < 15 {
                    *v += 1;
                }
                let val = *v;
                self.config.set(name, val);
                if item != 0 {
                    game.sound.cmds.push(crate::game::sound::SoundCmd::MusicVolume(val));
                }
            }
            MenuId::Load => self.m_load_select(game, choice),
            MenuId::Save => self.m_save_select(choice),
            MenuId::Read1 => match self.menu.read1_next {
                Some(n) => self.menu.setup_next_menu(n),
                None => self.menu.setup_next_menu(MenuId::Main),
            },
            MenuId::Read2 => self.menu.setup_next_menu(MenuId::Main),
        }
    }

    // ---------------- input (§4.2, §4.4) ----------------

    /// M_Responder.
    pub fn menu_responder(&mut self, game: &mut Game, renderer: &mut Renderer, ev: &InputEvent) -> bool {
        let mut ch: i32 = -1;
        let m = &mut self.menu;
        match *ev {
            InputEvent::Joystick { buttons, x, y, .. } => {
                if m.active {
                    let fire = game.input.joyb_fire;
                    let usebtn = game.input.joyb_use;
                    let bit = |b: i32| b >= 0 && b < 8 && buttons & (1 << b) != 0;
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
                    let question = m.message_to_print && m.message_needs_input;
                    if bit(fire) {
                        ch = if question { b'y' as i32 } else { KEY_ENTER };
                    }
                    if bit(usebtn) {
                        ch = if question {
                            b'n' as i32
                        } else if m.save_string_enter {
                            KEY_ESCAPE
                        } else {
                            KEY_BACKSPACE
                        };
                    }
                }
            }
            InputEvent::Mouse { buttons, dx, dy } => {
                if m.active && m.mousewait < m.clock {
                    m.mousey += dy;
                    if m.mousey < m.lasty - 30 {
                        ch = KEY_DOWNARROW;
                        m.mousewait = m.clock + 5;
                        m.lasty -= 30;
                        m.mousey = m.lasty;
                    } else if m.mousey > m.lasty + 30 {
                        ch = KEY_UPARROW;
                        m.mousewait = m.clock + 5;
                        m.lasty += 30;
                        m.mousey = m.lasty;
                    }
                    m.mousex += dx;
                    if m.mousex < m.lastx - 30 {
                        ch = KEY_LEFTARROW;
                        m.mousewait = m.clock + 5;
                        m.lastx -= 30;
                        m.mousex = m.lastx;
                    } else if m.mousex > m.lastx + 30 {
                        ch = KEY_RIGHTARROW;
                        m.mousewait = m.clock + 5;
                        m.lastx += 30;
                        m.mousex = m.lastx;
                    }
                    if buttons & 1 != 0 {
                        ch = KEY_ENTER;
                        m.mousewait = m.clock + 15;
                    }
                    if buttons & 2 != 0 {
                        ch = KEY_BACKSPACE;
                        m.mousewait = m.clock + 15;
                    }
                }
            }
            InputEvent::KeyDown(k) => ch = k,
            InputEvent::KeyUp(_) => {}
        }
        if ch == -1 {
            return false;
        }

        // typing a description
        if self.menu.save_string_enter {
            let slot = self.menu.save_slot;
            match ch {
                KEY_BACKSPACE => {
                    self.menu.savegamestrings[slot].pop();
                }
                KEY_ESCAPE => {
                    self.menu.save_string_enter = false;
                    self.menu.savegamestrings[slot] = self.menu.save_old.clone();
                }
                KEY_ENTER => {
                    self.menu.save_string_enter = false;
                    if !self.menu.savegamestrings[slot].is_empty() {
                        self.m_do_save(game, slot);
                    }
                }
                _ => {
                    let c = if (0..256).contains(&ch) { (ch as u8).to_ascii_uppercase() as i32 } else { ch };
                    if (32..=95).contains(&c) {
                        let s = &self.menu.savegamestrings[slot];
                        if s.len() < 23 && self.font.width(game, s) < 176 {
                            self.menu.savegamestrings[slot].push(c as u8 as char);
                        }
                    }
                }
            }
            return true;
        }

        // notes and questions
        if self.menu.message_to_print {
            if self.menu.message_needs_input && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE) {
                return false;
            }
            self.menu.active = self.menu.message_last_menu_active;
            self.menu.message_to_print = false;
            if let Some(r) = self.menu.message_routine {
                self.message_response(game, r, ch);
            }
            self.menu.active = false;
            if !self.quit_requested {
                sound(game, sfx::SWTCHX);
            }
            return true;
        }

        // function keys
        if !self.menu.active {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if self.am.active || self.hud.chat_on {
                        return false;
                    }
                    self.m_size_display(renderer, if ch == KEY_MINUS { 0 } else { 1 });
                    sound(game, sfx::STNMOV);
                    return true;
                }
                KEY_F1 => {
                    self.menu.start_control_panel();
                    self.menu.current = self.menu.f1_menu;
                    self.menu.item_on = 0;
                    sound(game, sfx::SWTCHN);
                    return true;
                }
                KEY_F2 => {
                    self.menu.start_control_panel();
                    sound(game, sfx::SWTCHN);
                    self.m_save_game(game);
                    return true;
                }
                KEY_F3 => {
                    self.menu.start_control_panel();
                    sound(game, sfx::SWTCHN);
                    self.m_load_game(game);
                    return true;
                }
                KEY_F4 => {
                    self.menu.start_control_panel();
                    self.menu.current = MenuId::Sound;
                    self.menu.item_on = 0;
                    sound(game, sfx::SWTCHN);
                    return true;
                }
                KEY_F5 => {
                    self.m_change_detail(game, renderer);
                    sound(game, sfx::SWTCHN);
                    return true;
                }
                KEY_F6 => {
                    sound(game, sfx::SWTCHN);
                    self.m_quick_save(game);
                    return true;
                }
                KEY_F7 => {
                    sound(game, sfx::SWTCHN);
                    self.m_end_game(game);
                    return true;
                }
                KEY_F8 => {
                    self.m_change_messages(game);
                    sound(game, sfx::SWTCHN);
                    return true;
                }
                KEY_F9 => {
                    sound(game, sfx::SWTCHN);
                    self.m_quick_load(game);
                    return true;
                }
                KEY_F10 => {
                    sound(game, sfx::SWTCHN);
                    self.m_quit(game);
                    return true;
                }
                KEY_F11 => {
                    self.usegamma += 1;
                    if self.usegamma > 4 {
                        self.usegamma = 0;
                    }
                    self.config.set("usegamma", self.usegamma as i32);
                    self.msg(game, &format!("gamma {}", self.usegamma));
                    self.palette = 0;
                    return true;
                }
                _ => {}
            }
            if ch == KEY_ESCAPE {
                self.menu.start_control_panel();
                sound(game, sfx::SWTCHN);
                return true;
            }
            return false;
        }

        // keys in a menu
        let cur = self.menu.current;
        let n = self.menu.def(cur).items.len();
        match ch {
            KEY_DOWNARROW => {
                loop {
                    self.menu.item_on = if self.menu.item_on + 1 > n - 1 { 0 } else { self.menu.item_on + 1 };
                    sound(game, sfx::PSTOP);
                    if self.menu.def(cur).items[self.menu.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    self.menu.item_on = if self.menu.item_on == 0 { n - 1 } else { self.menu.item_on - 1 };
                    sound(game, sfx::PSTOP);
                    if self.menu.def(cur).items[self.menu.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                let on = self.menu.item_on;
                if self.menu.def(cur).items[on].status == 2 {
                    sound(game, sfx::STNMOV);
                    self.item_routine(game, renderer, cur, on, if ch == KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let on = self.menu.item_on;
                let st = self.menu.def(cur).items[on].status;
                if st != 0 && st != -1 {
                    self.menu.def_mut(cur).last_on = on;
                    if st == 2 {
                        self.item_routine(game, renderer, cur, on, 1);
                        sound(game, sfx::STNMOV);
                    } else {
                        self.item_routine(game, renderer, cur, on, on);
                        sound(game, sfx::PISTOL);
                    }
                }
                true
            }
            KEY_ESCAPE => {
                let on = self.menu.item_on;
                self.menu.def_mut(cur).last_on = on;
                self.menu.active = false;
                sound(game, sfx::SWTCHX);
                true
            }
            KEY_BACKSPACE => {
                let on = self.menu.item_on;
                self.menu.def_mut(cur).last_on = on;
                if let Some(p) = self.menu.def(cur).prev {
                    self.menu.current = p;
                    self.menu.item_on = self.menu.def(p).last_on;
                    sound(game, sfx::SWTCHN);
                }
                true
            }
            _ => {
                let items = &self.menu.def(cur).items;
                let on = self.menu.item_on;
                let k = if (0..256).contains(&ch) { (ch as u8).to_ascii_lowercase() } else { 0 };
                let found = (on + 1..n).find(|&i| items[i].alpha == k && k != 0).or_else(|| (0..=on).find(|&i| items[i].alpha == k && k != 0));
                if let Some(i) = found {
                    self.menu.item_on = i;
                    sound(game, sfx::PSTOP);
                    return true;
                }
                false
            }
        }
    }

    // ---------------- drawing ----------------

    fn draw_thermo(&self, game: &Game, screen: &mut [u8], x: i32, y: i32, width: i32, dot: i32) {
        let mut xx = x;
        gfx::draw(screen, game, xx, y, "M_THERML");
        xx += 8;
        for _ in 0..width {
            gfx::draw(screen, game, xx, y, "M_THERMM");
            xx += 8;
        }
        gfx::draw(screen, game, xx, y, "M_THERMR");
        gfx::draw(screen, game, x + 8 + dot * 8, y, "M_THERMO");
    }

    fn draw_save_load(&self, game: &Game, screen: &mut [u8], save: bool) {
        let d = self.menu.def(if save { MenuId::Save } else { MenuId::Load });
        gfx::draw(screen, game, 72, 28, if save { "M_SAVEG" } else { "M_LOADG" });
        for i in 0..6 {
            let y = d.y + 16 * i as i32;
            let mut x = d.x;
            gfx::draw(screen, game, x - 8, y + 7, "M_LSLEFT");
            for _ in 0..24 {
                gfx::draw(screen, game, x, y + 7, "M_LSCNTR");
                x += 8;
            }
            gfx::draw(screen, game, x, y + 7, "M_LSRGHT");
            self.font.write_menu_text(screen, game, d.x, y, &self.menu.savegamestrings[i], 12, None);
        }
        if save && self.menu.save_string_enter {
            let s = &self.menu.savegamestrings[self.menu.save_slot];
            let w = self.font.width(game, s);
            self.font.write_menu_text(screen, game, d.x + w, d.y + 16 * self.menu.save_slot as i32, "_", 12, None);
        }
    }

    /// M_Drawer.
    pub fn menu_drawer(&mut self, game: &Game, screen: &mut [u8]) {
        self.menu.inhelpscreens = false;
        if self.menu.message_to_print {
            let s = self.menu.message_string.clone();
            let lines: Vec<&str> = s.split('\n').collect();
            let fh = self.font.height;
            let mut y = 100 - (lines.len() as i32 * fh) / 2;
            for l in lines {
                let x = 160 - self.font.width(game, l) / 2;
                self.font.write_menu_text(screen, game, x, y, l, 12, None);
                y += fh;
            }
            return;
        }
        if !self.menu.active {
            return;
        }
        let cur = self.menu.current;
        match cur {
            MenuId::Main => gfx::draw(screen, game, 94, 2, "M_DOOM"),
            MenuId::Episode => gfx::draw(screen, game, 54, 38, "M_EPISOD"),
            MenuId::NewGame => {
                gfx::draw(screen, game, 96, 14, "M_NEWG");
                gfx::draw(screen, game, 54, 38, "M_SKILL");
            }
            MenuId::Options => {
                gfx::draw(screen, game, 108, 15, "M_OPTTTL");
                gfx::draw(screen, game, 60 + 175, 37 + 16 * 2, if self.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                gfx::draw(screen, game, 60 + 120, 37 + 16, if self.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                self.draw_thermo(game, screen, 60, 37 + 16 * 6, 10, self.mouse_sensitivity);
                self.draw_thermo(game, screen, 60, 37 + 16 * 4, 9, self.screenblocks - 3);
            }
            MenuId::Sound => {
                gfx::draw(screen, game, 60, 38, "M_SVOL");
                self.draw_thermo(game, screen, 80, 64 + 16, 16, game.sound.sfx_volume);
                self.draw_thermo(game, screen, 80, 64 + 16 * 3, 16, game.sound.music_volume);
            }
            MenuId::Load => self.draw_save_load(game, screen, false),
            MenuId::Save => self.draw_save_load(game, screen, true),
            MenuId::Read1 => {
                self.menu.inhelpscreens = true;
                let p = self.menu.read1_page.clone();
                gfx::draw(screen, game, 0, 0, &p);
            }
            MenuId::Read2 => {
                self.menu.inhelpscreens = true;
                let p = self.menu.read2_page.clone();
                gfx::draw(screen, game, 0, 0, &p);
            }
        }
        let d = self.menu.def(cur);
        let mut y = d.y;
        for it in &d.items {
            if !it.name.is_empty() {
                gfx::draw_opt(screen, game, d.x, y, &it.name);
            }
            y += 16;
        }
        let skull = if self.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        gfx::draw(screen, game, d.x - 32, d.y - 5 + self.menu.item_on as i32 * 16, skull);
    }
}
