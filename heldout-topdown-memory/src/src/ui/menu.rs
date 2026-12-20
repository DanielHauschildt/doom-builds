//! The menus and their questions (m_menu).

use super::hud::{draw_text, font_height, text_width, FORCED_MESSAGE};
use super::keys::*;
use super::{Event, Request, Settings, UiShared};
use crate::game::*;
use crate::render::screen::{Gfx, Screen};

const LINEHEIGHT: i32 = 16;
const SKULLXOFF: i32 = -32;
const SAVESTRINGSIZE: usize = 24;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MenuId {
    Main,
    Episode,
    NewGame,
    Options,
    ReadThis1,
    ReadThis2,
    Sound,
    Load,
    Save,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    None,
    NewGame,
    Options,
    LoadGame,
    SaveGame,
    ReadThis,
    ReadThis2,
    FinishReadThis,
    QuitDoom,
    Episode,
    ChooseSkill,
    EndGame,
    Messages,
    Detail,
    SizeDisplay,
    MouseSens,
    Sound,
    SfxVol,
    MusicVol,
    LoadSelect,
    SaveSelect,
}

#[derive(Clone, Debug)]
struct Item {
    /// 0 = no cursor, 1 = ok, 2 = slider, -1 = skipped
    status: i32,
    name: &'static str,
    act: Act,
    alpha: u8,
}

#[derive(Clone, Debug)]
struct MenuDef {
    items: Vec<Item>,
    prev: Option<MenuId>,
    x: i32,
    y: i32,
    last_on: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MsgRoutine {
    None,
    QuickSave,
    QuickLoad,
    EndGame,
    Quit,
    Nightmare,
}

fn it(status: i32, name: &'static str, act: Act, alpha: u8) -> Item {
    Item { status, name, act, alpha }
}

pub struct Menu {
    defs: Vec<MenuDef>,
    current: MenuId,
    item_on: usize,
    which_skull: usize,
    skull_anim_counter: i32,
    message: Option<String>,
    message_needs_input: bool,
    message_routine: MsgRoutine,
    message_last_menu_active: bool,
    save_string_enter: bool,
    save_slot: usize,
    save_char_index: usize,
    save_old_string: String,
    savegamestrings: [String; 6],
    quick_save_slot: i32,
    epi: i32,
    mousewait: i32,
    mousey: i32,
    lasty: i32,
    mousex: i32,
    lastx: i32,
    commercial: bool,
    retail: bool,
}

impl Menu {
    pub fn new(game: &Game) -> Menu {
        let commercial = game.is_commercial();
        let retail = game.gamemode == GameMode::Retail;
        let mut main = MenuDef {
            items: vec![
                it(1, "M_NGAME", Act::NewGame, b'n'),
                it(1, "M_OPTION", Act::Options, b'o'),
                it(1, "M_LOADG", Act::LoadGame, b'l'),
                it(1, "M_SAVEG", Act::SaveGame, b's'),
                it(1, "M_RDTHIS", Act::ReadThis, b'r'),
                it(1, "M_QUITG", Act::QuitDoom, b'q'),
            ],
            prev: None,
            x: 97,
            y: 64,
            last_on: 0,
        };
        let mut episode = MenuDef {
            items: vec![
                it(1, "M_EPI1", Act::Episode, b'k'),
                it(1, "M_EPI2", Act::Episode, b't'),
                it(1, "M_EPI3", Act::Episode, b'i'),
                it(1, "M_EPI4", Act::Episode, b't'),
            ],
            prev: Some(MenuId::Main),
            x: 48,
            y: 63,
            last_on: 0,
        };
        let mut newgame = MenuDef {
            items: vec![
                it(1, "M_JKILL", Act::ChooseSkill, b'i'),
                it(1, "M_ROUGH", Act::ChooseSkill, b'h'),
                it(1, "M_HURT", Act::ChooseSkill, b'h'),
                it(1, "M_ULTRA", Act::ChooseSkill, b'u'),
                it(1, "M_NMARE", Act::ChooseSkill, b'n'),
            ],
            prev: Some(MenuId::Episode),
            x: 48,
            y: 63,
            last_on: 2,
        };
        let options = MenuDef {
            items: vec![
                it(1, "M_ENDGAM", Act::EndGame, b'e'),
                it(1, "M_MESSG", Act::Messages, b'm'),
                it(1, "M_DETAIL", Act::Detail, b'g'),
                it(2, "M_SCRNSZ", Act::SizeDisplay, b's'),
                it(-1, "", Act::None, 0),
                it(2, "M_MSENS", Act::MouseSens, b'm'),
                it(-1, "", Act::None, 0),
                it(1, "M_SVOL", Act::Sound, b's'),
            ],
            prev: Some(MenuId::Main),
            x: 60,
            y: 37,
            last_on: 0,
        };
        let mut read1 = MenuDef { items: vec![it(1, "", Act::ReadThis2, 0)], prev: Some(MenuId::Main), x: 280, y: 185, last_on: 0 };
        let read2 = MenuDef { items: vec![it(1, "", Act::FinishReadThis, 0)], prev: Some(MenuId::ReadThis1), x: 330, y: 175, last_on: 0 };
        let sound = MenuDef {
            items: vec![
                it(2, "M_SFXVOL", Act::SfxVol, b's'),
                it(-1, "", Act::None, 0),
                it(2, "M_MUSVOL", Act::MusicVol, b'm'),
                it(-1, "", Act::None, 0),
            ],
            prev: Some(MenuId::Options),
            x: 80,
            y: 64,
            last_on: 0,
        };
        let load = MenuDef {
            items: (0..6).map(|i| it(1, "", Act::LoadSelect, b'1' + i)).collect(),
            prev: Some(MenuId::Main),
            x: 80,
            y: 54,
            last_on: 0,
        };
        let save = MenuDef {
            items: (0..6).map(|i| it(1, "", Act::SaveSelect, b'1' + i)).collect(),
            prev: Some(MenuId::Main),
            x: 80,
            y: 54,
            last_on: 0,
        };
        match game.gamemode {
            GameMode::Commercial => {
                // DOOM II has one help page: "read this" is replaced by "quit"
                main.items.remove(4);
                main.y += 8;
                newgame.prev = Some(MenuId::Main);
                read1.items[0].act = Act::FinishReadThis;
                read1.x = 330;
                read1.y = 165;
            }
            GameMode::Shareware | GameMode::Registered => {
                episode.items.pop();
            }
            GameMode::Retail => {}
        }
        Menu {
            defs: vec![main, episode, newgame, options, read1, read2, sound, load, save],
            current: MenuId::Main,
            item_on: 0,
            which_skull: 0,
            skull_anim_counter: 10,
            message: None,
            message_needs_input: false,
            message_routine: MsgRoutine::None,
            message_last_menu_active: false,
            save_string_enter: false,
            save_slot: 0,
            save_char_index: 0,
            save_old_string: String::new(),
            savegamestrings: Default::default(),
            quick_save_slot: -1,
            epi: 0,
            mousewait: 0,
            mousey: 0,
            lasty: 0,
            mousex: 0,
            lastx: 0,
            commercial,
            retail,
        }
    }

    fn def(&self, id: MenuId) -> &MenuDef {
        &self.defs[id as usize]
    }
    fn def_mut(&mut self, id: MenuId) -> &mut MenuDef {
        &mut self.defs[id as usize]
    }
    fn cur(&self) -> &MenuDef {
        self.def(self.current)
    }

    fn setup_next_menu(&mut self, id: MenuId) {
        self.current = id;
        self.item_on = self.def(id).last_on;
    }

    /// M_StartControlPanel
    pub fn start_control_panel(&mut self, sh: &mut UiShared) {
        if sh.menuactive {
            return;
        }
        sh.menuactive = true;
        self.current = MenuId::Main;
        self.item_on = self.def(MenuId::Main).last_on;
    }

    fn clear_menus(&mut self, sh: &mut UiShared) {
        sh.menuactive = false;
    }

    fn start_message(&mut self, sh: &mut UiShared, text: String, routine: MsgRoutine, input: bool) {
        self.message_last_menu_active = sh.menuactive;
        self.message = Some(text);
        self.message_routine = routine;
        self.message_needs_input = input;
        sh.menuactive = true;
        sh.message_box = true;
    }

    fn snd(game: &mut Game, s: usize) {
        game.start_sound(SoundOrigin::None, s);
    }

    fn read_save_strings(&mut self, game: &Game) {
        let empty = game.info.s("EMPTYSTRING").to_string();
        for i in 0..6 {
            let path = game.savegame_path(i as i32);
            match std::fs::read(&path) {
                Ok(d) => {
                    let n = d.iter().take(SAVESTRINGSIZE).position(|&b| b == 0).unwrap_or(SAVESTRINGSIZE.min(d.len()));
                    self.savegamestrings[i] = String::from_utf8_lossy(&d[..n]).to_string();
                    self.def_mut(MenuId::Load).items[i].status = 1;
                }
                Err(_) => {
                    self.savegamestrings[i] = empty.clone();
                    self.def_mut(MenuId::Load).items[i].status = 0;
                }
            }
        }
    }

    fn do_save(&mut self, game: &mut Game, sh: &mut UiShared, slot: usize) {
        let desc = self.savegamestrings[slot].clone();
        game.save_game(slot as i32, &desc);
        self.clear_menus(sh);
        if self.quick_save_slot == -2 {
            self.quick_save_slot = slot as i32;
        }
    }

    fn load_select(&mut self, game: &mut Game, sh: &mut UiShared, slot: usize) {
        game.deferred_load_game(slot as i32);
        self.clear_menus(sh);
    }

    fn m_save_game(&mut self, game: &mut Game, sh: &mut UiShared) {
        if !game.usergame {
            let t = game.info.s("SAVEDEAD").to_string();
            self.start_message(sh, t, MsgRoutine::None, false);
            return;
        }
        if game.gamestate != GameState::Level {
            return;
        }
        self.setup_next_menu(MenuId::Save);
        self.read_save_strings(game);
    }

    fn m_load_game(&mut self, game: &mut Game, sh: &mut UiShared) {
        if game.netgame {
            let t = game.info.s("LOADNET").to_string();
            self.start_message(sh, t, MsgRoutine::None, false);
            return;
        }
        self.setup_next_menu(MenuId::Load);
        self.read_save_strings(game);
    }

    fn quick_save(&mut self, game: &mut Game, sh: &mut UiShared) {
        if !game.usergame {
            Self::snd(game, SFX_OOF);
            return;
        }
        if game.gamestate != GameState::Level {
            return;
        }
        if self.quick_save_slot < 0 {
            self.start_control_panel(sh);
            self.read_save_strings(game);
            self.setup_next_menu(MenuId::Save);
            self.quick_save_slot = -2;
            return;
        }
        let t = game.info.s("QSPROMPT").replace("%s", &self.savegamestrings[self.quick_save_slot as usize]);
        self.start_message(sh, t, MsgRoutine::QuickSave, true);
    }

    fn quick_load(&mut self, game: &mut Game, sh: &mut UiShared) {
        if game.netgame {
            let t = game.info.s("QLOADNET").to_string();
            self.start_message(sh, t, MsgRoutine::None, false);
            return;
        }
        if self.quick_save_slot < 0 {
            let t = game.info.s("QSAVESPOT").to_string();
            self.start_message(sh, t, MsgRoutine::None, false);
            return;
        }
        let t = game.info.s("QLPROMPT").replace("%s", &self.savegamestrings[self.quick_save_slot as usize]);
        self.start_message(sh, t, MsgRoutine::QuickLoad, true);
    }

    fn end_game(&mut self, game: &mut Game, sh: &mut UiShared) {
        if !game.usergame {
            Self::snd(game, SFX_OOF);
            return;
        }
        if game.netgame {
            let t = game.info.s("NETEND").to_string();
            self.start_message(sh, t, MsgRoutine::None, false);
            return;
        }
        let t = game.info.s("ENDGAME").to_string();
        self.start_message(sh, t, MsgRoutine::EndGame, true);
    }

    fn quit_doom(&mut self, game: &mut Game, sh: &mut UiShared) {
        // as the original: the message depends on the time
        let n = (game.gametic.max(0) % 15) as usize;
        let key = if n == 0 { "QUITMSG".to_string() } else { format!("QUITMSG{}", n) };
        let mut msg = game.info.s(&key).to_string();
        if msg.is_empty() {
            msg = game.info.s("QUITMSG").to_string();
        }
        let t = format!("{}\n\n{}", msg, game.info.s("DOSY"));
        self.start_message(sh, t, MsgRoutine::Quit, true);
    }

    fn change_messages(&mut self, game: &mut Game, settings: &mut Settings) {
        settings.show_messages = !settings.show_messages;
        let k = if settings.show_messages { "MSGON" } else { "MSGOFF" };
        let cp = game.consoleplayer;
        game.players[cp].message = Some(format!("{}{}", FORCED_MESSAGE, game.info.s(k)));
    }

    fn change_detail(&mut self, game: &mut Game, settings: &mut Settings) {
        settings.detail_low = !settings.detail_low;
        let k = if settings.detail_low { "DETAILLO" } else { "DETAILHI" };
        let cp = game.consoleplayer;
        game.players[cp].message = Some(game.info.s(k).to_string());
    }

    fn size_display(settings: &mut Settings, choice: i32) {
        if choice == 0 {
            if settings.screenblocks > 3 {
                settings.screenblocks -= 1;
            }
        } else if settings.screenblocks < 11 {
            settings.screenblocks += 1;
        }
    }

    fn message_response(&mut self, game: &mut Game, sh: &mut UiShared, ch: i32) {
        match self.message_routine {
            MsgRoutine::None => {}
            MsgRoutine::QuickSave => {
                if ch == b'y' as i32 {
                    let s = self.quick_save_slot.max(0) as usize;
                    self.do_save(game, sh, s);
                    Self::snd(game, SFX_SWTCHX);
                }
            }
            MsgRoutine::QuickLoad => {
                if ch == b'y' as i32 {
                    let s = self.quick_save_slot.max(0) as usize;
                    self.load_select(game, sh, s);
                    Self::snd(game, SFX_SWTCHX);
                }
            }
            MsgRoutine::EndGame => {
                if ch == b'y' as i32 {
                    let cur = self.current;
                    let io = self.item_on;
                    self.def_mut(cur).last_on = io;
                    self.clear_menus(sh);
                    sh.requests.push(Request::StartTitle);
                }
            }
            MsgRoutine::Quit => {
                if ch == b'y' as i32 {
                    if !game.netgame {
                        let idx = ((game.gametic >> 2) & 7) as usize;
                        let s = if self.commercial {
                            [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK][idx]
                        } else {
                            [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK][idx]
                        };
                        Self::snd(game, s);
                    }
                    sh.requests.push(Request::Quit);
                }
            }
            MsgRoutine::Nightmare => {
                if ch == b'y' as i32 {
                    game.deferred_init_new(Skill::Nightmare, self.epi + 1, 1);
                    self.clear_menus(sh);
                }
            }
        }
    }

    fn activate(&mut self, game: &mut Game, sh: &mut UiShared, settings: &mut Settings, act: Act, choice: i32) {
        match act {
            Act::None => {}
            Act::NewGame => {
                if game.netgame && !game_demoplayback(game) {
                    let t = game.info.s("NEWGAME").to_string();
                    self.start_message(sh, t, MsgRoutine::None, false);
                    return;
                }
                if self.commercial {
                    self.setup_next_menu(MenuId::NewGame);
                } else {
                    self.setup_next_menu(MenuId::Episode);
                }
            }
            Act::Options => self.setup_next_menu(MenuId::Options),
            Act::LoadGame => self.m_load_game(game, sh),
            Act::SaveGame => self.m_save_game(game, sh),
            Act::ReadThis => self.setup_next_menu(MenuId::ReadThis1),
            Act::ReadThis2 => self.setup_next_menu(MenuId::ReadThis2),
            Act::FinishReadThis => self.setup_next_menu(MenuId::Main),
            Act::QuitDoom => self.quit_doom(game, sh),
            Act::Episode => {
                let mut choice = choice;
                if game.gamemode == GameMode::Shareware && choice != 0 {
                    let t = game.info.s("SWSTRING").to_string();
                    self.start_message(sh, t, MsgRoutine::None, false);
                    self.setup_next_menu(MenuId::ReadThis1);
                    return;
                }
                if game.gamemode == GameMode::Registered && choice > 2 {
                    choice = 0;
                }
                self.epi = choice;
                self.setup_next_menu(MenuId::NewGame);
            }
            Act::ChooseSkill => {
                if choice == 4 {
                    let t = game.info.s("NIGHTMARE").to_string();
                    self.start_message(sh, t, MsgRoutine::Nightmare, true);
                    return;
                }
                game.deferred_init_new(Skill::from_i32(choice), self.epi + 1, 1);
                self.clear_menus(sh);
            }
            Act::EndGame => self.end_game(game, sh),
            Act::Messages => self.change_messages(game, settings),
            Act::Detail => self.change_detail(game, settings),
            Act::SizeDisplay => Self::size_display(settings, choice),
            Act::MouseSens => {
                if choice == 0 {
                    if settings.mouse_sensitivity > 0 {
                        settings.mouse_sensitivity -= 1;
                    }
                } else if settings.mouse_sensitivity < 9 {
                    settings.mouse_sensitivity += 1;
                }
            }
            Act::Sound => self.setup_next_menu(MenuId::Sound),
            Act::SfxVol => {
                if choice == 0 {
                    if settings.sfx_volume > 0 {
                        settings.sfx_volume -= 1;
                    }
                } else if settings.sfx_volume < 15 {
                    settings.sfx_volume += 1;
                }
            }
            Act::MusicVol => {
                if choice == 0 {
                    if settings.music_volume > 0 {
                        settings.music_volume -= 1;
                    }
                } else if settings.music_volume < 15 {
                    settings.music_volume += 1;
                }
            }
            Act::LoadSelect => self.load_select(game, sh, choice as usize),
            Act::SaveSelect => {
                self.save_string_enter = true;
                let c = choice as usize;
                self.save_slot = c;
                self.save_old_string = self.savegamestrings[c].clone();
                if self.savegamestrings[c] == game.info.s("EMPTYSTRING") {
                    self.savegamestrings[c].clear();
                }
                self.save_char_index = self.savegamestrings[c].len();
            }
        }
    }

    /// M_Responder
    pub fn responder(&mut self, game: &mut Game, sh: &mut UiShared, settings: &mut Settings, ev: &Event) -> bool {
        let mut ch: i32 = -1;
        match *ev {
            Event::KeyDown(k) => ch = k,
            Event::Mouse { buttons, dx, dy } => {
                // mouse navigation inside the menus only (as the original's mouse handling)
                if !sh.menuactive || game.gametic < self.mousewait {
                    return false;
                }
                self.mousey += dy;
                if self.mousey < self.lasty - 30 {
                    ch = KEY_DOWNARROW;
                    self.mousewait = game.gametic + 5;
                    self.lasty -= 30;
                    self.mousey = self.lasty;
                } else if self.mousey > self.lasty + 30 {
                    ch = KEY_UPARROW;
                    self.mousewait = game.gametic + 5;
                    self.lasty += 30;
                    self.mousey = self.lasty;
                }
                self.mousex += dx;
                if self.mousex < self.lastx - 30 {
                    ch = KEY_LEFTARROW;
                    self.mousewait = game.gametic + 5;
                    self.lastx -= 30;
                    self.mousex = self.lastx;
                } else if self.mousex > self.lastx + 30 {
                    ch = KEY_RIGHTARROW;
                    self.mousewait = game.gametic + 5;
                    self.lastx += 30;
                    self.mousex = self.lastx;
                }
                if buttons & 1 != 0 {
                    ch = KEY_ENTER;
                    self.mousewait = game.gametic + 15;
                }
                if buttons & 2 != 0 {
                    ch = KEY_BACKSPACE;
                    self.mousewait = game.gametic + 15;
                }
            }
            _ => {}
        }
        if ch == -1 {
            return false;
        }

        // typing the description of a saved game
        if self.save_string_enter {
            let slot = self.save_slot;
            match ch {
                KEY_BACKSPACE => {
                    if self.save_char_index > 0 {
                        self.save_char_index -= 1;
                        self.savegamestrings[slot].truncate(self.save_char_index);
                    }
                }
                KEY_ESCAPE => {
                    self.save_string_enter = false;
                    self.savegamestrings[slot] = self.save_old_string.clone();
                }
                KEY_ENTER => {
                    self.save_string_enter = false;
                    if !self.savegamestrings[slot].is_empty() {
                        self.do_save(game, sh, slot);
                    }
                }
                _ => {
                    if (0..128).contains(&ch) {
                        let c = (ch as u8).to_ascii_uppercase();
                        let ok_font = c == b' ' || (b'!'..=b'_').contains(&c);
                        if ok_font
                            && self.save_char_index < SAVESTRINGSIZE - 1
                            && approx_width(&self.savegamestrings[slot]) < (SAVESTRINGSIZE as i32 - 2) * 8
                        {
                            self.savegamestrings[slot].push(c as char);
                            self.save_char_index += 1;
                        }
                    }
                }
            }
            return true;
        }

        // a question or message on the screen
        if self.message.is_some() {
            if self.message_needs_input && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE) {
                return false;
            }
            sh.menuactive = self.message_last_menu_active;
            self.message = None;
            sh.message_box = false;
            self.message_response(game, sh, ch);
            sh.menuactive = false;
            Self::snd(game, SFX_SWTCHX);
            return true;
        }

        if !sh.menuactive {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if sh.automapactive || sh.chat_on {
                        return false;
                    }
                    // this variant: the keys zoom the level, without a sound
                    if ch == KEY_MINUS {
                        if settings.zoom > 0 {
                            settings.zoom -= 1;
                        }
                    } else if settings.zoom < 2 {
                        settings.zoom += 1;
                    }
                    return true;
                }
                KEY_F1 => {
                    self.start_control_panel(sh);
                    self.current = if self.retail { MenuId::ReadThis2 } else { MenuId::ReadThis1 };
                    self.item_on = 0;
                    Self::snd(game, SFX_SWTCHN);
                    return true;
                }
                KEY_F2 => {
                    self.start_control_panel(sh);
                    Self::snd(game, SFX_SWTCHN);
                    self.m_save_game(game, sh);
                    return true;
                }
                KEY_F3 => {
                    self.start_control_panel(sh);
                    Self::snd(game, SFX_SWTCHN);
                    self.m_load_game(game, sh);
                    return true;
                }
                KEY_F4 => {
                    self.start_control_panel(sh);
                    self.current = MenuId::Sound;
                    self.item_on = 0;
                    Self::snd(game, SFX_SWTCHN);
                    return true;
                }
                KEY_F5 => {
                    self.change_detail(game, settings);
                    Self::snd(game, SFX_SWTCHN);
                    return true;
                }
                KEY_F6 => {
                    Self::snd(game, SFX_SWTCHN);
                    self.quick_save(game, sh);
                    return true;
                }
                KEY_F7 => {
                    Self::snd(game, SFX_SWTCHN);
                    self.end_game(game, sh);
                    return true;
                }
                KEY_F8 => {
                    self.change_messages(game, settings);
                    Self::snd(game, SFX_SWTCHN);
                    return true;
                }
                KEY_F9 => {
                    Self::snd(game, SFX_SWTCHN);
                    self.quick_load(game, sh);
                    return true;
                }
                KEY_F10 => {
                    Self::snd(game, SFX_SWTCHN);
                    self.quit_doom(game, sh);
                    return true;
                }
                KEY_F11 => {
                    settings.usegamma += 1;
                    if settings.usegamma > 4 {
                        settings.usegamma = 0;
                    }
                    let cp = game.consoleplayer;
                    game.players[cp].message = Some(game.info.s(&format!("GAMMALVL{}", settings.usegamma)).to_string());
                    sh.requests.push(Request::GammaChanged);
                    return true;
                }
                _ => {}
            }
        }

        if !sh.menuactive {
            if ch == KEY_ESCAPE {
                self.start_control_panel(sh);
                Self::snd(game, SFX_SWTCHN);
                return true;
            }
            return false;
        }

        let n = self.cur().items.len();
        match ch {
            KEY_DOWNARROW => {
                loop {
                    if self.item_on + 1 > n - 1 {
                        self.item_on = 0;
                    } else {
                        self.item_on += 1;
                    }
                    Self::snd(game, SFX_PSTOP);
                    if self.cur().items[self.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    if self.item_on == 0 {
                        self.item_on = n - 1;
                    } else {
                        self.item_on -= 1;
                    }
                    Self::snd(game, SFX_PSTOP);
                    if self.cur().items[self.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                let item = self.cur().items[self.item_on].clone();
                if item.act != Act::None && item.status == 2 {
                    Self::snd(game, SFX_STNMOV);
                    self.activate(game, sh, settings, item.act, if ch == KEY_RIGHTARROW { 1 } else { 0 });
                }
                true
            }
            KEY_ENTER => {
                let item = self.cur().items[self.item_on].clone();
                if item.act != Act::None && item.status != 0 {
                    let cur = self.current;
                    let io = self.item_on;
                    self.def_mut(cur).last_on = io;
                    if item.status == 2 {
                        self.activate(game, sh, settings, item.act, 1);
                        Self::snd(game, SFX_STNMOV);
                    } else {
                        self.activate(game, sh, settings, item.act, io as i32);
                        Self::snd(game, SFX_PISTOL);
                    }
                }
                true
            }
            KEY_ESCAPE => {
                let cur = self.current;
                let io = self.item_on;
                self.def_mut(cur).last_on = io;
                self.clear_menus(sh);
                Self::snd(game, SFX_SWTCHX);
                true
            }
            KEY_BACKSPACE => {
                let cur = self.current;
                let io = self.item_on;
                self.def_mut(cur).last_on = io;
                if let Some(p) = self.cur().prev {
                    self.current = p;
                    self.item_on = self.def(p).last_on;
                    Self::snd(game, SFX_SWTCHN);
                }
                true
            }
            _ => {
                if (0..256).contains(&ch) {
                    let c = ch as u8;
                    for i in (self.item_on + 1..n).chain(0..=self.item_on) {
                        if self.cur().items[i].alpha == c {
                            self.item_on = i;
                            Self::snd(game, SFX_PSTOP);
                            return true;
                        }
                    }
                }
                false
            }
        }
    }

    /// M_Ticker
    pub fn ticker(&mut self) {
        self.skull_anim_counter -= 1;
        if self.skull_anim_counter <= 0 {
            self.which_skull ^= 1;
            self.skull_anim_counter = 8;
        }
    }

    fn patch(gfx: &Gfx, scr: &mut Screen, x: i32, y: i32, name: &str) {
        if let Some(p) = gfx.patch(name) {
            scr.draw_patch_lo(x, y, &p);
        }
    }

    fn draw_thermo(gfx: &Gfx, scr: &mut Screen, x: i32, y: i32, width: i32, dot: i32) {
        let mut xx = x;
        Self::patch(gfx, scr, xx, y, "M_THERML");
        xx += 8;
        for _ in 0..width {
            Self::patch(gfx, scr, xx, y, "M_THERMM");
            xx += 8;
        }
        Self::patch(gfx, scr, xx, y, "M_THERMR");
        Self::patch(gfx, scr, (x + 8) + dot * 8, y, "M_THERMO");
    }

    fn draw_save_load_border(gfx: &Gfx, scr: &mut Screen, x: i32, y: i32) {
        Self::patch(gfx, scr, x - 8, y + 7, "M_LSLEFT");
        let mut x = x;
        for _ in 0..24 {
            Self::patch(gfx, scr, x, y + 7, "M_LSCNTR");
            x += 8;
        }
        Self::patch(gfx, scr, x, y + 7, "M_LSRGHT");
    }

    /// M_Drawer
    pub fn drawer(&mut self, game: &Game, gfx: &Gfx, scr: &mut Screen, sh: &mut UiShared, settings: &Settings) {
        sh.inhelpscreens = false;
        if let Some(msg) = &self.message {
            let h = font_height(gfx);
            let lines: Vec<&str> = msg.split('\n').collect();
            let total = h * lines.len() as i32;
            let mut y = 100 - total / 2;
            for l in lines {
                let x = 160 - text_width(gfx, l) / 2;
                draw_text(gfx, scr, x, y, l);
                y += h;
            }
            return;
        }
        if !sh.menuactive {
            return;
        }
        let d = self.cur().clone();
        match self.current {
            MenuId::Main => Self::patch(gfx, scr, 94, 2, "M_DOOM"),
            MenuId::Episode => Self::patch(gfx, scr, 54, 38, "M_EPISOD"),
            MenuId::NewGame => {
                Self::patch(gfx, scr, 96, 14, "M_NEWG");
                Self::patch(gfx, scr, 54, 38, "M_SKILL");
            }
            MenuId::Options => {
                Self::patch(gfx, scr, 108, 15, "M_OPTTTL");
                Self::patch(gfx, scr, d.x + 175, d.y + LINEHEIGHT * 2, if settings.detail_low { "M_GDLOW" } else { "M_GDHIGH" });
                Self::patch(gfx, scr, d.x + 120, d.y + LINEHEIGHT, if settings.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                Self::draw_thermo(gfx, scr, d.x, d.y + LINEHEIGHT * 4, 9, settings.screenblocks - 3);
                Self::draw_thermo(gfx, scr, d.x, d.y + LINEHEIGHT * 6, 10, settings.mouse_sensitivity);
            }
            MenuId::ReadThis1 => {
                sh.inhelpscreens = true;
                let name = if self.commercial { "HELP" } else { "HELP1" };
                Self::patch(gfx, scr, 0, 0, name);
            }
            MenuId::ReadThis2 => {
                sh.inhelpscreens = true;
                let name = if self.commercial || self.retail { "CREDIT" } else { "HELP2" };
                Self::patch(gfx, scr, 0, 0, name);
            }
            MenuId::Sound => {
                Self::patch(gfx, scr, 60, 38, "M_SVOL");
                Self::draw_thermo(gfx, scr, d.x, d.y + LINEHEIGHT, 16, settings.sfx_volume);
                Self::draw_thermo(gfx, scr, d.x, d.y + LINEHEIGHT * 3, 16, settings.music_volume);
            }
            MenuId::Load | MenuId::Save => {
                Self::patch(gfx, scr, 72, 28, if self.current == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = d.y + LINEHEIGHT * i as i32;
                    Self::draw_save_load_border(gfx, scr, d.x, y);
                    draw_text(gfx, scr, d.x, y, &self.savegamestrings[i]);
                }
                if self.current == MenuId::Save && self.save_string_enter {
                    let i = text_width(gfx, &self.savegamestrings[self.save_slot]);
                    draw_text(gfx, scr, d.x + i, d.y + LINEHEIGHT * self.save_slot as i32, "_");
                }
            }
        }
        let mut y = d.y;
        for item in &d.items {
            if !item.name.is_empty() {
                Self::patch(gfx, scr, d.x, y, item.name);
            }
            y += LINEHEIGHT;
        }
        let skull = if self.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        Self::patch(gfx, scr, d.x + SKULLXOFF, d.y - 5 + self.item_on as i32 * LINEHEIGHT, skull);
        let _ = game;
    }
}

/// The width check of the save description, as the original (M_StringWidth) but without the font at
/// hand: 8 per character is the limit's own measure, real glyphs are narrower.
fn approx_width(s: &str) -> i32 {
    s.len() as i32 * 7
}

fn game_demoplayback(_game: &Game) -> bool {
    false
}
