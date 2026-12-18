// Menus, notes and questions, help pages (chapter 10 §4).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::input::*;
use crate::tables::sfx;

const LINEHEIGHT: i32 = 16;
const SKULLXOFF: i32 = -32;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MenuId {
    #[default]
    Main = 0,
    Episode,
    Skill,
    Options,
    Sound,
    Load,
    Save,
    Read1,
    Read2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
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
    MouseSens,
    Sound,
    SfxVol,
    MusicVol,
    LoadSlot,
    SaveSlot,
    ReadNext,
}

#[derive(Clone)]
struct Item {
    /// -1 empty, 0 can't be chosen, 1 normal, 2 slider
    status: i32,
    name: &'static str,
    key: u8,
    act: Act,
}

#[derive(Clone)]
struct MenuDef {
    items: Vec<Item>,
    prev: Option<MenuId>,
    x: i32,
    y: i32,
    last_on: i32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum MsgRoutine {
    #[default]
    None,
    Nightmare,
    EndGame,
    QuickSave,
    QuickLoad,
    Quit,
}

#[derive(Default)]
pub struct MenuState {
    menus: Vec<MenuDef>,
    current: MenuId,
    item_on: i32,
    which_skull: usize,
    skull_counter: i32,
    msg: Option<String>,
    msg_routine: MsgRoutine,
    msg_input: bool,
    msg_last_active: bool,
    save_enter: bool,
    save_slot: usize,
    save_old: String,
    savestrings: [String; 6],
    quick_save_slot: i32,
    epi: i32,
    mousewait: i32,
    mouse_acc_x: i32,
    mouse_acc_y: i32,
    read1_page: &'static str,
    read2_page: &'static str,
    /// the menu of the help key (and of "read this")
    help_menu: MenuId,
}

fn item(status: i32, name: &'static str, key: u8, act: Act) -> Item {
    Item { status, name, key, act }
}

impl Game {
    pub(crate) fn m_init(&mut self) {
        let commercial = self.is_commercial();
        let ultimate = self.version >= GameVersion::Ultimate;
        let chex = self.version == GameVersion::Chex;
        let mut m = MenuState::default();
        m.skull_counter = 10;
        m.quick_save_slot = -1;
        // main
        let mut main = vec![
            item(1, "M_NGAME", b'n', Act::NewGame),
            item(1, "M_OPTION", b'o', Act::Options),
            item(1, "M_LOADG", b'l', Act::LoadGame),
            item(1, "M_SAVEG", b's', Act::SaveGame),
            item(1, "M_RDTHIS", b'r', Act::ReadThis),
            item(1, "M_QUITG", b'q', Act::Quit),
        ];
        if commercial {
            main.remove(4);
        }
        let main_y = if commercial { 72 } else { 64 };
        let mut epis = vec![
            item(1, "M_EPI1", b'k', Act::Episode),
            item(1, "M_EPI2", b't', Act::Episode),
            item(1, "M_EPI3", b'i', Act::Episode),
        ];
        if ultimate {
            epis.push(item(1, "M_EPI4", b't', Act::Episode));
        }
        let skill = vec![
            item(1, "M_JKILL", b'i', Act::Skill),
            item(1, "M_ROUGH", b'h', Act::Skill),
            item(1, "M_HURT", b'h', Act::Skill),
            item(1, "M_ULTRA", b'u', Act::Skill),
            item(1, "M_NMARE", b'n', Act::Skill),
        ];
        let options = vec![
            item(1, "M_ENDGAM", b'e', Act::EndGame),
            item(1, "M_MESSG", b'm', Act::Messages),
            item(1, "M_DETAIL", b'g', Act::Detail),
            item(2, "M_SCRNSZ", b's', Act::ScreenSize),
            item(-1, "", 0, Act::None),
            item(2, "M_MSENS", b'm', Act::MouseSens),
            item(-1, "", 0, Act::None),
            item(1, "M_SVOL", b's', Act::Sound),
        ];
        let sound = vec![
            item(2, "M_SFXVOL", b's', Act::SfxVol),
            item(-1, "", 0, Act::None),
            item(2, "M_MUSVOL", b'm', Act::MusicVol),
            item(-1, "", 0, Act::None),
        ];
        let load: Vec<Item> = (0..6).map(|i| item(1, "", b'1' + i, Act::LoadSlot)).collect();
        let save: Vec<Item> = (0..6).map(|i| item(1, "", b'1' + i, Act::SaveSlot)).collect();
        let read = vec![item(1, "", 0, Act::ReadNext)];
        let skill_prev = if commercial || chex { MenuId::Main } else { MenuId::Episode };
        // help pages (§4.6, chapter 16 §16.6)
        let (r1x, r1y, r2x, r2y, r1prev, r2prev);
        if ultimate {
            m.read2_page = if commercial { "HELP" } else { "HELP1" };
            m.read1_page = m.read2_page;
            m.help_menu = MenuId::Read2;
            (r1x, r1y, r2x, r2y) = (330, 175, 330, 175);
            r1prev = None;
            r2prev = None;
        } else if commercial {
            m.read1_page = "HELP";
            m.read2_page = "HELP";
            m.help_menu = MenuId::Read1;
            (r1x, r1y, r2x, r2y) = (330, 165, 330, 165);
            r1prev = Some(MenuId::Main);
            r2prev = Some(MenuId::Main);
        } else {
            m.read1_page = "HELP2";
            m.read2_page = "HELP1";
            m.help_menu = MenuId::Read1;
            (r1x, r1y, r2x, r2y) = (280, 185, 330, 175);
            r1prev = Some(MenuId::Main);
            r2prev = Some(MenuId::Read1);
        }
        m.menus = vec![
            MenuDef { items: main, prev: None, x: 97, y: main_y, last_on: 0 },
            MenuDef { items: epis, prev: Some(MenuId::Main), x: 48, y: 63, last_on: 0 },
            MenuDef { items: skill, prev: Some(skill_prev), x: 48, y: 63, last_on: 2 },
            MenuDef { items: options, prev: Some(MenuId::Main), x: 60, y: 37, last_on: 0 },
            MenuDef { items: sound, prev: Some(MenuId::Options), x: 80, y: 64, last_on: 0 },
            MenuDef { items: load, prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 },
            MenuDef { items: save, prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 },
            MenuDef { items: read.clone(), prev: r1prev, x: r1x, y: r1y, last_on: 0 },
            MenuDef { items: read, prev: r2prev, x: r2x, y: r2y, last_on: 0 },
        ];
        self.ui.menu = m;
    }

    pub(crate) fn snd(&mut self, s: i32) {
        self.start_sound(SoundOrigin::None, s);
    }

    fn menu_def(&self, id: MenuId) -> &MenuDef {
        &self.ui.menu.menus[id as usize]
    }

    fn m_setup_next_menu(&mut self, id: MenuId) {
        self.ui.menu.current = id;
        self.ui.menu.item_on = self.menu_def(id).last_on;
    }

    fn m_clear_menus(&mut self) {
        self.menuactive = false;
    }

    pub fn m_start_control_panel(&mut self) {
        if self.menuactive {
            return;
        }
        self.menuactive = true;
        self.m_setup_next_menu(MenuId::Main);
    }

    fn m_start_message(&mut self, s: String, routine: MsgRoutine, input: bool) {
        let m = &mut self.ui.menu;
        m.msg_last_active = self.menuactive;
        m.msg = Some(s);
        m.msg_routine = routine;
        m.msg_input = input;
        self.menuactive = true;
    }

    fn m_read_save_strings(&mut self) {
        for i in 0..6 {
            let name = self.save_file_name(i as i32);
            let mut status = 0;
            let desc = match std::fs::read(&name) {
                Err(_) => self.text("empty slot"),
                Ok(d) => {
                    if d.len() >= 24 {
                        status = 1;
                    }
                    let b: Vec<u8> = d.iter().take(24).take_while(|&&c| c != 0).copied().collect();
                    b.iter().map(|&c| c as char).collect()
                }
            };
            self.ui.menu.savestrings[i] = desc;
            self.ui.menu.menus[MenuId::Load as usize].items[i].status = status;
        }
    }

    // ---------------- item effects (§4.3) ----------------

    fn m_new_game(&mut self) {
        if self.netgame && !self.demoplayback {
            let t = self.text("note new game in network game");
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        if self.is_commercial() || self.version == GameVersion::Chex {
            self.m_setup_next_menu(MenuId::Skill);
        } else {
            self.m_setup_next_menu(MenuId::Episode);
        }
    }

    fn m_episode(&mut self, choice: i32) {
        if self.mode == GameMode::Shareware && choice != 0 {
            let t = self.text("note shareware");
            self.m_start_message(t, MsgRoutine::None, false);
            let h = self.ui.menu.help_menu;
            self.m_setup_next_menu(h);
            return;
        }
        self.ui.menu.epi = choice;
        self.m_setup_next_menu(MenuId::Skill);
    }

    fn m_choose_skill(&mut self, choice: i32) {
        if choice == 4 {
            let t = self.text("ask nightmare");
            self.m_start_message(t, MsgRoutine::Nightmare, true);
            return;
        }
        let e = self.ui.menu.epi + 1;
        self.defered_init_new(choice, e, 1);
        self.m_clear_menus();
    }

    fn m_end_game(&mut self) {
        if !self.usergame {
            self.snd(sfx::OOF);
            return;
        }
        if self.netgame {
            let t = self.text("note end network game");
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        let t = self.text("ask end game");
        self.m_start_message(t, MsgRoutine::EndGame, true);
    }

    fn m_change_messages(&mut self) {
        self.ui.show_messages = !self.ui.show_messages;
        let cp = self.consoleplayer;
        let t = if self.ui.show_messages { "messages on" } else { "messages off" };
        self.players[cp].message = Some(self.text(t));
        self.ui.hu.priority = true;
    }

    fn m_change_detail(&mut self) {
        self.ui.detaillevel = 1 - self.ui.detaillevel;
        self.ui_set_view_size();
        let cp = self.consoleplayer;
        let t = if self.ui.detaillevel == 0 { "high detail" } else { "low detail" };
        self.players[cp].message = Some(self.text(t));
    }

    fn m_size_display(&mut self, choice: i32) {
        let size = self.ui.screenblocks - 3;
        if choice == 0 {
            if size > 0 {
                self.ui.screenblocks -= 1;
            }
        } else if size < 8 {
            self.ui.screenblocks += 1;
        }
        self.ui_set_view_size();
    }

    fn m_load_game(&mut self) {
        if self.netgame {
            let t = self.text("note load in network game");
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        self.m_setup_next_menu(MenuId::Load);
        self.m_read_save_strings();
    }

    fn m_save_game(&mut self) {
        if !self.usergame {
            let t = self.text("note save without game");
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
        let name = self.save_file_name(slot);
        self.load_game(&name);
        self.m_clear_menus();
    }

    fn m_save_select(&mut self, slot: i32) {
        let m = &mut self.ui.menu;
        m.save_enter = true;
        m.save_slot = slot as usize;
        m.save_old = m.savestrings[slot as usize].clone();
        if m.savestrings[slot as usize] == self.texts.get("empty slot").cloned().unwrap_or_default() {
            m.savestrings[slot as usize].clear();
        }
    }

    fn m_do_save(&mut self, slot: usize) {
        let d = self.ui.menu.savestrings[slot].clone();
        self.save_game(slot as i32, &d);
        self.m_clear_menus();
        if self.ui.menu.quick_save_slot == -2 {
            self.ui.menu.quick_save_slot = slot as i32;
        }
    }

    fn m_quick_save(&mut self) {
        if !self.usergame {
            self.snd(sfx::OOF);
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
        let d = self.ui.menu.savestrings[self.ui.menu.quick_save_slot as usize].clone();
        let t = self.text("ask quicksave").replacen("%s", &d, 1);
        self.m_start_message(t, MsgRoutine::QuickSave, true);
    }

    fn m_quick_load(&mut self) {
        if self.netgame {
            let t = self.text("note quickload in network game");
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        if self.ui.menu.quick_save_slot < 0 {
            let t = self.text("note no quicksave slot");
            self.m_start_message(t, MsgRoutine::None, false);
            return;
        }
        let d = self.ui.menu.savestrings[self.ui.menu.quick_save_slot as usize].clone();
        let t = self.text("ask quickload").replacen("%s", &d, 1);
        self.m_start_message(t, MsgRoutine::QuickLoad, true);
    }

    fn m_quit_doom(&mut self) {
        let n = self.gametic.rem_euclid(8);
        let q = if self.is_commercial() { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
        let t = format!("{}\n\n{}", self.text(&q), self.text("quit ending"));
        self.m_start_message(t, MsgRoutine::Quit, true);
    }

    /// closing the program's window acts like quit; with the question already there it counts as yes (§4.5)
    pub fn m_quit_request(&mut self) {
        if self.ui.menu.msg.is_some() && self.ui.menu.msg_routine == MsgRoutine::Quit {
            self.m_answer(b'y' as i32);
            return;
        }
        self.m_start_control_panel();
        self.m_quit_doom();
    }

    fn m_quit_response(&mut self) {
        if !self.netgame {
            const D1: [i32; 8] = [sfx::PLDETH, sfx::DMPAIN, sfx::POPAIN, sfx::SLOP, sfx::TELEPT, sfx::POSIT1, sfx::POSIT3, sfx::SGTATK];
            const D2: [i32; 8] = [sfx::VILACT, sfx::GETPOW, sfx::BOSCUB, sfx::SLOP, sfx::SKESWG, sfx::KNTDTH, sfx::BSPACT, sfx::SGTATK];
            let i = ((self.gametic >> 2) & 7) as usize;
            let s = if self.is_commercial() { D2[i] } else { D1[i] };
            self.snd(s);
        }
        self.quit_with(String::new(), 0);
    }

    fn m_act(&mut self, act: Act, choice: i32) {
        match act {
            Act::None => {}
            Act::NewGame => self.m_new_game(),
            Act::Options => self.m_setup_next_menu(MenuId::Options),
            Act::LoadGame => self.m_load_game(),
            Act::SaveGame => self.m_save_game(),
            Act::ReadThis => {
                let h = self.ui.menu.help_menu;
                self.m_setup_next_menu(h);
            }
            Act::Quit => self.m_quit_doom(),
            Act::Episode => self.m_episode(choice),
            Act::Skill => self.m_choose_skill(choice),
            Act::EndGame => self.m_end_game(),
            Act::Messages => self.m_change_messages(),
            Act::Detail => self.m_change_detail(),
            Act::ScreenSize => self.m_size_display(choice),
            Act::MouseSens => {
                let s = &mut self.input.b.mouse_sensitivity;
                if choice == 0 {
                    if *s > 0 {
                        *s -= 1;
                    }
                } else if *s < 9 {
                    *s += 1;
                }
            }
            Act::Sound => self.m_setup_next_menu(MenuId::Sound),
            Act::SfxVol | Act::MusicVol => {
                let mut v = if act == Act::SfxVol { self.snd.sfx_volume } else { self.snd.music_volume };
                if choice == 0 {
                    if v > 0 {
                        v -= 1;
                    }
                } else if v < 15 {
                    v += 1;
                }
                if act == Act::SfxVol {
                    self.s_set_sfx_volume(v);
                } else {
                    self.s_set_music_volume(v);
                }
            }
            Act::LoadSlot => self.m_load_select(choice),
            Act::SaveSlot => self.m_save_select(choice),
            Act::ReadNext => {
                let next = if self.ui.menu.current == MenuId::Read1 && !self.is_commercial() && self.version < GameVersion::Ultimate {
                    MenuId::Read2
                } else {
                    MenuId::Main
                };
                self.m_setup_next_menu(next);
            }
        }
    }

    /// a note or question gets its answer (§4.5)
    fn m_answer(&mut self, ch: i32) {
        self.menuactive = self.ui.menu.msg_last_active;
        self.ui.menu.msg = None;
        let yes = ch == b'y' as i32;
        match self.ui.menu.msg_routine {
            MsgRoutine::None => {}
            MsgRoutine::Nightmare => {
                if yes {
                    let e = self.ui.menu.epi + 1;
                    self.defered_init_new(4, e, 1);
                    self.m_clear_menus();
                }
            }
            MsgRoutine::EndGame => {
                if yes {
                    let cur = self.ui.menu.current;
                    self.ui.menu.menus[cur as usize].last_on = self.ui.menu.item_on;
                    self.m_clear_menus();
                    self.start_title();
                }
            }
            MsgRoutine::QuickSave => {
                if yes {
                    let s = self.ui.menu.quick_save_slot as usize;
                    self.m_do_save(s);
                    self.snd(sfx::SWTCHX);
                }
            }
            MsgRoutine::QuickLoad => {
                if yes {
                    let s = self.ui.menu.quick_save_slot;
                    self.m_load_select(s);
                    self.snd(sfx::SWTCHX);
                }
            }
            MsgRoutine::Quit => {
                if yes {
                    self.m_quit_response();
                }
            }
        }
        self.menuactive = false;
        if !self.quit_now {
            self.snd(sfx::SWTCHX);
        }
    }

    // ---------------- input (§4.2, §4.4) ----------------

    pub fn m_responder(&mut self, ev: &Event) -> bool {
        let mut ch: i32 = -1;
        match ev.kind {
            EvType::Joystick => {
                if self.menuactive {
                    if ev.data3 < 0 {
                        ch = KEY_UPARROW;
                    } else if ev.data3 > 0 {
                        ch = KEY_DOWNARROW;
                    }
                    if ev.data2 < 0 {
                        ch = KEY_LEFTARROW;
                    } else if ev.data2 > 0 {
                        ch = KEY_RIGHTARROW;
                    }
                    let bit = |b: i32| (0..31).contains(&b) && ev.data1 & (1 << b) != 0;
                    let question = self.ui.menu.msg.is_some() && self.ui.menu.msg_input;
                    if bit(self.input.b.joyb_fire) {
                        ch = if question { b'y' as i32 } else { KEY_ENTER };
                    }
                    if bit(self.input.b.joyb_use) {
                        ch = if question {
                            b'n' as i32
                        } else if self.ui.menu.save_enter {
                            KEY_ESCAPE
                        } else {
                            KEY_BACKSPACE
                        };
                    }
                }
            }
            EvType::Mouse => {
                let now = self.i_get_time();
                if self.menuactive && self.ui.menu.mousewait < now {
                    let m = &mut self.ui.menu;
                    m.mouse_acc_y += ev.data3;
                    if m.mouse_acc_y > 30 {
                        ch = KEY_UPARROW;
                        m.mousewait = now + 5;
                        m.mouse_acc_y = 0;
                    } else if m.mouse_acc_y < -30 {
                        ch = KEY_DOWNARROW;
                        m.mousewait = now + 5;
                        m.mouse_acc_y = 0;
                    }
                    m.mouse_acc_x += ev.data2;
                    if m.mouse_acc_x > 30 {
                        ch = KEY_RIGHTARROW;
                        m.mousewait = now + 5;
                        m.mouse_acc_x = 0;
                    } else if m.mouse_acc_x < -30 {
                        ch = KEY_LEFTARROW;
                        m.mousewait = now + 5;
                        m.mouse_acc_x = 0;
                    }
                    if ev.data1 & 1 != 0 {
                        ch = KEY_ENTER;
                        m.mousewait = now + 15;
                    }
                    if ev.data1 & 2 != 0 {
                        ch = KEY_BACKSPACE;
                        m.mousewait = now + 15;
                    }
                }
            }
            EvType::KeyDown => ch = ev.data1,
            EvType::KeyUp => {}
        }
        if ch == -1 {
            return false;
        }

        // typing a description
        if self.ui.menu.save_enter {
            let slot = self.ui.menu.save_slot;
            match ch {
                KEY_BACKSPACE => {
                    self.ui.menu.savestrings[slot].pop();
                }
                KEY_ESCAPE => {
                    self.ui.menu.save_enter = false;
                    self.ui.menu.savestrings[slot] = self.ui.menu.save_old.clone();
                }
                KEY_ENTER => {
                    self.ui.menu.save_enter = false;
                    if !self.ui.menu.savestrings[slot].is_empty() {
                        self.m_do_save(slot);
                    }
                }
                _ => {
                    let c = if (b'a' as i32..=b'z' as i32).contains(&ch) { ch - 32 } else { ch };
                    let ok = c == 32 || (33..=95).contains(&c);
                    if ok {
                        let w = self.string_width(self.ui.menu.savestrings[slot].as_bytes());
                        if self.ui.menu.savestrings[slot].len() < 23 && w < 176 {
                            self.ui.menu.savestrings[slot].push(c as u8 as char);
                        }
                    }
                }
            }
            return true;
        }

        // notes and questions
        if self.ui.menu.msg.is_some() {
            if self.ui.menu.msg_input && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE) {
                return false;
            }
            self.m_answer(ch);
            return true;
        }

        if self.devparm && ch == KEY_F1 {
            self.gameaction = GameAction::Screenshot;
            return true;
        }

        // function keys
        if !self.menuactive {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if self.automapactive || self.ui.hu.chat_on {
                        return false;
                    }
                    self.m_size_display(if ch == KEY_MINUS { 0 } else { 1 });
                    self.snd(sfx::STNMOV);
                    return true;
                }
                KEY_F1 => {
                    self.m_start_control_panel();
                    let h = self.ui.menu.help_menu;
                    self.ui.menu.current = h;
                    self.ui.menu.item_on = 0;
                    self.snd(sfx::SWTCHN);
                    return true;
                }
                KEY_F2 => {
                    self.m_start_control_panel();
                    self.snd(sfx::SWTCHN);
                    self.m_save_game();
                    return true;
                }
                KEY_F3 => {
                    self.m_start_control_panel();
                    self.snd(sfx::SWTCHN);
                    self.m_load_game();
                    return true;
                }
                KEY_F4 => {
                    self.m_start_control_panel();
                    self.ui.menu.current = MenuId::Sound;
                    self.ui.menu.item_on = 0;
                    self.snd(sfx::SWTCHN);
                    return true;
                }
                KEY_F5 => {
                    self.m_change_detail();
                    self.snd(sfx::SWTCHN);
                    return true;
                }
                KEY_F6 => {
                    self.snd(sfx::SWTCHN);
                    self.m_quick_save();
                    return true;
                }
                KEY_F7 => {
                    self.snd(sfx::SWTCHN);
                    self.m_end_game();
                    return true;
                }
                KEY_F8 => {
                    self.m_change_messages();
                    self.snd(sfx::SWTCHN);
                    return true;
                }
                KEY_F9 => {
                    self.snd(sfx::SWTCHN);
                    self.m_quick_load();
                    return true;
                }
                KEY_F10 => {
                    self.snd(sfx::SWTCHN);
                    self.m_quit_doom();
                    return true;
                }
                KEY_F11 => {
                    self.usegamma += 1;
                    if self.usegamma > 4 {
                        self.usegamma = 0;
                    }
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(self.text(&format!("gamma {}", self.usegamma)));
                    // palette 0 is shown without changing the remembered number (§1.5)
                    self.palette_index = 0;
                    return true;
                }
                _ => {}
            }
        }

        if !self.menuactive {
            if ch == KEY_ESCAPE {
                self.m_start_control_panel();
                self.snd(sfx::SWTCHN);
                return true;
            }
            return false;
        }

        // keys in a menu
        let cur = self.ui.menu.current;
        let n = self.menu_def(cur).items.len() as i32;
        let on = self.ui.menu.item_on;
        match ch {
            KEY_DOWNARROW => {
                loop {
                    let i = &mut self.ui.menu.item_on;
                    if *i + 1 > n - 1 {
                        *i = 0;
                    } else {
                        *i += 1;
                    }
                    self.snd(sfx::PSTOP);
                    if self.menu_def(cur).items[self.ui.menu.item_on as usize].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    let i = &mut self.ui.menu.item_on;
                    if *i == 0 {
                        *i = n - 1;
                    } else {
                        *i -= 1;
                    }
                    self.snd(sfx::PSTOP);
                    if self.menu_def(cur).items[self.ui.menu.item_on as usize].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                let it = self.menu_def(cur).items[on as usize].clone();
                if it.act != Act::None && it.status == 2 {
                    self.snd(sfx::STNMOV);
                    self.m_act(it.act, if ch == KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let it = self.menu_def(cur).items[on as usize].clone();
                if it.act != Act::None && it.status != 0 && it.status != -1 {
                    self.ui.menu.menus[cur as usize].last_on = on;
                    if it.status == 2 {
                        self.m_act(it.act, 1);
                        self.snd(sfx::STNMOV);
                    } else {
                        self.m_act(it.act, on);
                        self.snd(sfx::PISTOL);
                    }
                }
                true
            }
            KEY_ESCAPE => {
                self.ui.menu.menus[cur as usize].last_on = on;
                self.m_clear_menus();
                self.snd(sfx::SWTCHX);
                true
            }
            KEY_BACKSPACE => {
                self.ui.menu.menus[cur as usize].last_on = on;
                if let Some(p) = self.menu_def(cur).prev {
                    self.ui.menu.current = p;
                    self.ui.menu.item_on = self.menu_def(p).last_on;
                    self.snd(sfx::SWTCHN);
                }
                true
            }
            _ => {
                let items = &self.menu_def(cur).items;
                let found = ((on + 1)..n).chain(0..=on).find(|&i| i >= 0 && i < n && ch >= 0 && ch < 256 && items[i as usize].key == ch as u8 && items[i as usize].key != 0);
                if let Some(i) = found {
                    self.ui.menu.item_on = i;
                    self.snd(sfx::PSTOP);
                    return true;
                }
                false
            }
        }
    }

    pub fn m_ticker(&mut self) {
        self.ui.menu.skull_counter -= 1;
        if self.ui.menu.skull_counter <= 0 {
            self.ui.menu.which_skull ^= 1;
            self.ui.menu.skull_counter = 8;
        }
        self.ui_debug_tic();
    }

    // ---------------- drawing ----------------

    fn m_draw_thermo(&mut self, x: i32, y: i32, width: i32, dot: i32) {
        self.draw_patch_name(x, y, "M_THERML");
        let mut xx = x + 8;
        for _ in 0..width {
            self.draw_patch_name(xx, y, "M_THERMM");
            xx += 8;
        }
        self.draw_patch_name(xx, y, "M_THERMR");
        self.draw_patch_name(x + 8 + dot * 8, y, "M_THERMO");
    }

    fn m_draw_save_load(&mut self, title: &str, cursor: bool) {
        self.draw_patch_name(72, 28, title);
        let (x, y0) = (80, 54);
        for i in 0..6 {
            let y = y0 + LINEHEIGHT * i;
            self.draw_patch_name(x - 8, y + 7, "M_LSLEFT");
            for k in 0..24 {
                self.draw_patch_name(x + 8 * k, y + 7, "M_LSCNTR");
            }
            self.draw_patch_name(x + 8 * 24, y + 7, "M_LSRGHT");
            let s = self.ui.menu.savestrings[i as usize].clone();
            self.write_text(x, y, s.as_bytes(), 12, usize::MAX);
        }
        if cursor && self.ui.menu.save_enter {
            let slot = self.ui.menu.save_slot;
            let w = self.string_width(self.ui.menu.savestrings[slot].as_bytes());
            self.write_text(x + w, y0 + LINEHEIGHT * slot as i32, b"_", 12, usize::MAX);
        }
    }

    pub fn m_drawer(&mut self) {
        if !self.ui.initialized {
            self.ui_init();
        }
        self.ui.inhelpscreens = false;
        if let Some(msg) = self.ui.menu.msg.clone() {
            let lines: Vec<&[u8]> = msg.as_bytes().split(|&c| c == b'\n').collect();
            let fh = self.ui.font_height;
            let mut y = 100 - (lines.len() as i32 * fh) / 2;
            for l in lines {
                let x = 160 - self.string_width(l) / 2;
                self.write_text(x, y, l, 12, usize::MAX);
                y += fh;
            }
            return;
        }
        if !self.menuactive {
            return;
        }
        let cur = self.ui.menu.current;
        match cur {
            MenuId::Main => self.draw_patch_name(94, 2, "M_DOOM"),
            MenuId::Episode => self.draw_patch_name(54, 38, "M_EPISOD"),
            MenuId::Skill => {
                self.draw_patch_name(96, 14, "M_NEWG");
                self.draw_patch_name(54, 38, "M_SKILL");
            }
            MenuId::Options => {
                self.draw_patch_name(108, 15, "M_OPTTTL");
                let (x, y) = (60, 37);
                let d = if self.ui.detaillevel == 0 { "M_GDHIGH" } else { "M_GDLOW" };
                self.draw_patch_name(x + 175, y + LINEHEIGHT * 2, d);
                let m = if self.ui.show_messages { "M_MSGON" } else { "M_MSGOFF" };
                self.draw_patch_name(x + 120, y + LINEHEIGHT, m);
                let sens = self.input.b.mouse_sensitivity;
                self.m_draw_thermo(x, y + LINEHEIGHT * 6, 10, sens);
                let size = self.ui.screenblocks - 3;
                self.m_draw_thermo(x, y + LINEHEIGHT * 4, 9, size);
            }
            MenuId::Sound => {
                self.draw_patch_name(60, 38, "M_SVOL");
                let (s, m) = (self.snd.sfx_volume, self.snd.music_volume);
                self.m_draw_thermo(80, 64 + LINEHEIGHT, 16, s);
                self.m_draw_thermo(80, 64 + LINEHEIGHT * 3, 16, m);
            }
            MenuId::Load => self.m_draw_save_load("M_LOADG", false),
            MenuId::Save => self.m_draw_save_load("M_SAVEG", true),
            MenuId::Read1 | MenuId::Read2 => {
                let page = if cur == MenuId::Read1 { self.ui.menu.read1_page } else { self.ui.menu.read2_page };
                self.ui.inhelpscreens = true;
                self.draw_patch_name(0, 0, page);
            }
        }
        let def = self.menu_def(cur).clone();
        let mut y = def.y;
        for it in &def.items {
            if !it.name.is_empty() {
                if let Some(l) = self.wad.check(it.name) {
                    self.draw_patch(def.x, y, l);
                }
            }
            y += LINEHEIGHT;
        }
        let skull = if self.ui.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        self.draw_patch_name(def.x + SKULLXOFF, def.y - 5 + self.ui.menu.item_on * LINEHEIGHT, skull);
    }
}
