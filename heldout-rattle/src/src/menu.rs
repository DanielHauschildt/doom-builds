// Menus, notes and questions, function keys, help pages (chapter 10 §4).
use crate::game::*;
use crate::input::*;
use crate::sound::Origin;
use crate::tables::*;

pub const M_MAIN: usize = 0;
pub const M_EPISODE: usize = 1;
pub const M_SKILL: usize = 2;
pub const M_OPTIONS: usize = 3;
pub const M_SOUND: usize = 4;
pub const M_LOAD: usize = 5;
pub const M_SAVE: usize = 6;
pub const M_HELP: usize = 7;

// item kinds
const IT_EMPTY: i32 = -1;
const IT_NORMAL: i32 = 1;
const IT_SLIDER: i32 = 2;

#[derive(Clone)]
pub struct Item {
    pub kind: i32,
    pub name: String,
    pub key: u8,
    pub act: i32,
}

// actions
const A_NEWGAME: i32 = 1;
const A_OPTIONS: i32 = 2;
const A_LOADMENU: i32 = 3;
const A_SAVEMENU: i32 = 4;
const A_READTHIS: i32 = 5;
const A_QUIT: i32 = 6;
const A_EPISODE: i32 = 10; // + episode index
const A_SKILL: i32 = 20; // + skill
const A_ENDGAME: i32 = 30;
const A_MESSAGES: i32 = 31;
const A_DETAIL: i32 = 32;
const A_SCREENSIZE: i32 = 33;
const A_MOUSESENS: i32 = 34;
const A_SOUNDMENU: i32 = 35;
const A_SFXVOL: i32 = 36;
const A_MUSVOL: i32 = 37;
const A_LOADSLOT: i32 = 40;
const A_SAVESLOT: i32 = 50;
const A_HELPNEXT: i32 = 60;

#[derive(Clone)]
pub struct Menu {
    pub items: Vec<Item>,
    pub x: i32,
    pub y: i32,
    pub prev: i32,
    pub last_on: usize,
}

#[derive(Clone, Copy, PartialEq)]
pub enum MsgRoutine {
    None,
    Nightmare,
    EndGame,
    Quit,
    QuickSave,
    QuickLoad,
}

pub struct MenuState {
    pub menus: Vec<Menu>,
    pub cur: usize,
    pub item_on: usize,
    pub which_skull: usize,
    pub skull_counter: i32,
    pub msg_active: bool,
    pub msg_text: String,
    pub msg_needs_input: bool,
    pub msg_routine: MsgRoutine,
    pub save_entry: bool,
    pub save_slot: usize,
    pub save_old: String,
    pub save_strings: Vec<String>,
    pub load_ok: [bool; 6],
    pub quicksave_slot: i32,
    pub epi: i32,
    pub help_pages: Vec<(String, i32, i32)>,
    pub help_index: usize,
    pub help_noback: bool,
    pub mouse_wait: i32,
    pub mouse_move_wait: i32,
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub screenblocks: i32,
    pub detail: i32,
}

fn item(kind: i32, name: &str, key: u8, act: i32) -> Item {
    Item { kind, name: name.to_string(), key, act }
}

impl MenuState {
    pub fn new() -> MenuState {
        MenuState {
            menus: Vec::new(),
            cur: M_MAIN,
            item_on: 0,
            which_skull: 0,
            skull_counter: 10,
            msg_active: false,
            msg_text: String::new(),
            msg_needs_input: false,
            msg_routine: MsgRoutine::None,
            save_entry: false,
            save_slot: 0,
            save_old: String::new(),
            save_strings: vec![String::new(); 6],
            load_ok: [false; 6],
            quicksave_slot: -1,
            epi: 0,
            help_pages: Vec::new(),
            help_index: 0,
            help_noback: false,
            mouse_wait: 0,
            mouse_move_wait: 0,
            mouse_x: 0,
            mouse_y: 0,
            screenblocks: 9,
            detail: 0,
        }
    }
}

fn now_tics() -> i32 {
    (crate::sys::now_ms() * 35 / 1000) as i32
}

impl Game {
    pub fn m_init(&mut self) {
        let commercial = self.gamemode == COMMERCIAL;
        let mut main = vec![
            item(IT_NORMAL, "M_NGAME", b'n', A_NEWGAME),
            item(IT_NORMAL, "M_OPTION", b'o', A_OPTIONS),
            item(IT_NORMAL, "M_LOADG", b'l', A_LOADMENU),
            item(IT_NORMAL, "M_SAVEG", b's', A_SAVEMENU),
            item(IT_NORMAL, "M_RDTHIS", b'r', A_READTHIS),
            item(IT_NORMAL, "M_QUITG", b'q', A_QUIT),
        ];
        if commercial {
            main.remove(4);
        }
        let mut epis = vec![
            item(IT_NORMAL, "M_EPI1", b'k', A_EPISODE),
            item(IT_NORMAL, "M_EPI2", b't', A_EPISODE + 1),
            item(IT_NORMAL, "M_EPI3", b'i', A_EPISODE + 2),
        ];
        if self.gameversion >= EXE_ULTIMATE && !commercial {
            epis.push(item(IT_NORMAL, "M_EPI4", b't', A_EPISODE + 3));
        }
        let skill = vec![
            item(IT_NORMAL, "M_JKILL", b'i', A_SKILL),
            item(IT_NORMAL, "M_ROUGH", b'h', A_SKILL + 1),
            item(IT_NORMAL, "M_HURT", b'h', A_SKILL + 2),
            item(IT_NORMAL, "M_ULTRA", b'u', A_SKILL + 3),
            item(IT_NORMAL, "M_NMARE", b'n', A_SKILL + 4),
        ];
        let options = vec![
            item(IT_NORMAL, "M_ENDGAM", b'e', A_ENDGAME),
            item(IT_NORMAL, "M_MESSG", b'm', A_MESSAGES),
            item(IT_NORMAL, "M_DETAIL", b'g', A_DETAIL),
            item(IT_SLIDER, "M_SCRNSZ", b's', A_SCREENSIZE),
            item(IT_EMPTY, "", 0, 0),
            item(IT_SLIDER, "M_MSENS", b'm', A_MOUSESENS),
            item(IT_EMPTY, "", 0, 0),
            item(IT_NORMAL, "M_SVOL", b's', A_SOUNDMENU),
        ];
        let sound = vec![
            item(IT_SLIDER, "M_SFXVOL", b's', A_SFXVOL),
            item(IT_EMPTY, "", 0, 0),
            item(IT_SLIDER, "M_MUSVOL", b'm', A_MUSVOL),
            item(IT_EMPTY, "", 0, 0),
        ];
        let mut load = Vec::new();
        let mut save = Vec::new();
        for i in 0..6 {
            load.push(item(IT_NORMAL, "", b'1' + i as u8, A_LOADSLOT + i));
            save.push(item(IT_NORMAL, "", b'1' + i as u8, A_SAVESLOT + i));
        }
        let help = vec![item(IT_NORMAL, "", 0, A_HELPNEXT)];
        let m = &mut self.menu.menus;
        m.push(Menu { items: main, x: 97, y: if commercial { 72 } else { 64 }, prev: -1, last_on: 0 });
        m.push(Menu { items: epis, x: 48, y: 63, prev: M_MAIN as i32, last_on: 0 });
        m.push(Menu { items: skill, x: 48, y: 63, prev: if commercial { M_MAIN as i32 } else { M_EPISODE as i32 }, last_on: 2 });
        m.push(Menu { items: options, x: 60, y: 37, prev: M_MAIN as i32, last_on: 0 });
        m.push(Menu { items: sound, x: 80, y: 64, prev: M_OPTIONS as i32, last_on: 0 });
        m.push(Menu { items: load, x: 80, y: 54, prev: M_MAIN as i32, last_on: 0 });
        m.push(Menu { items: save, x: 80, y: 54, prev: M_MAIN as i32, last_on: 0 });
        m.push(Menu { items: help, x: 330, y: 175, prev: M_MAIN as i32, last_on: 0 });
        self.menu.cur = M_MAIN;
        self.menu.item_on = 0;
    }

    fn snd(&mut self, sfx: i32) {
        self.start_sound(Origin::Nowhere, sfx);
    }

    pub fn menu_ticker(&mut self) {
        self.menu.skull_counter -= 1;
        if self.menu.skull_counter <= 0 {
            self.menu.which_skull ^= 1;
            self.menu.skull_counter = 8;
        }
    }

    fn setup_next_menu(&mut self, m: usize) {
        self.menu.cur = m;
        self.menu.item_on = self.menu.menus[m].last_on;
    }

    pub fn m_start_control_panel(&mut self) {
        if self.menuactive {
            return;
        }
        self.menuactive = true;
        self.menu.cur = M_MAIN;
        self.menu.item_on = self.menu.menus[M_MAIN].last_on;
    }

    pub fn m_clear_menus(&mut self) {
        self.menuactive = false;
    }

    fn start_message(&mut self, text: String, routine: MsgRoutine, input: bool) {
        self.menu.msg_active = true;
        self.menu.msg_text = text;
        self.menu.msg_routine = routine;
        self.menu.msg_needs_input = input;
        self.menuactive = true;
    }

    pub fn m_quit_request(&mut self) {
        if self.menu.msg_active && self.menu.msg_routine == MsgRoutine::Quit {
            self.quit_response(true);
        }
        self.quit_game();
    }

    pub fn quit_game(&mut self) -> ! {
        if self.io.log_events {
            self.log_players();
        }
        if self.demorecording {
            self.finish_recording();
        }
        self.m_save_defaults();
        self.shutdown();
        crate::quit_with("", 0);
    }

    // ---------------- the items' effects (§4.3) ----------------

    fn own_game(&self) -> bool {
        self.usergame && !self.demoplayback
    }

    fn do_action(&mut self, act: i32, choice: i32) {
        match act {
            A_NEWGAME => {
                if self.netgame && !self.demoplayback {
                    self.start_message(self.text(T_NOTE_NEW_GAME_IN_NETWORK_GAME), MsgRoutine::None, false);
                    return;
                }
                if self.gamemode == COMMERCIAL {
                    self.setup_next_menu(M_SKILL);
                } else {
                    self.setup_next_menu(M_EPISODE);
                }
            }
            A_OPTIONS => self.setup_next_menu(M_OPTIONS),
            A_LOADMENU => {
                if self.netgame {
                    self.start_message(self.text(T_NOTE_LOAD_IN_NETWORK_GAME), MsgRoutine::None, false);
                    return;
                }
                self.read_save_strings();
                self.setup_next_menu(M_LOAD);
            }
            A_SAVEMENU => {
                if !self.own_game() {
                    self.start_message(self.text(T_NOTE_SAVE_WITHOUT_GAME), MsgRoutine::None, false);
                    return;
                }
                if self.gamestate != GS_LEVEL {
                    return;
                }
                self.read_save_strings();
                self.setup_next_menu(M_SAVE);
            }
            A_READTHIS => {
                self.setup_help(false);
            }
            A_QUIT => {
                let i = (self.gametic.rem_euclid(8)) as usize;
                let base = if self.gamemode == COMMERCIAL { T_QUIT_DOOM_II_0 } else { T_QUIT_DOOM_I_0 };
                let t = format!("{}\n\n{}", self.text(base + i), self.text(T_QUIT_ENDING));
                self.start_message(t, MsgRoutine::Quit, true);
            }
            A_ENDGAME => {
                if !self.own_game() {
                    self.snd(SFX_OOF);
                    return;
                }
                if self.netgame {
                    self.start_message(self.text(T_NOTE_END_NETWORK_GAME), MsgRoutine::None, false);
                    return;
                }
                self.start_message(self.text(T_ASK_END_GAME), MsgRoutine::EndGame, true);
            }
            A_MESSAGES => {
                self.ui.show_messages = !self.ui.show_messages;
                let t = if self.ui.show_messages { T_MESSAGES_ON } else { T_MESSAGES_OFF };
                self.priority_message(t);
            }
            A_DETAIL => {
                self.menu.detail ^= 1;
                let (b, d) = (self.menu.screenblocks, self.menu.detail);
                self.r_set_view_size(b, d);
                let cp = self.consoleplayer;
                self.players[cp].message = if d == 0 { T_HIGH_DETAIL } else { T_LOW_DETAIL } as i32;
            }
            A_SCREENSIZE => {
                if choice == 0 && self.menu.screenblocks > 3 {
                    self.menu.screenblocks -= 1;
                } else if choice == 1 && self.menu.screenblocks < 11 {
                    self.menu.screenblocks += 1;
                }
                let (b, d) = (self.menu.screenblocks, self.menu.detail);
                self.r_set_view_size(b, d);
            }
            A_MOUSESENS => {
                let s = &mut self.inp.ctl.mouse_sensitivity;
                if choice == 0 && *s > 0 {
                    *s -= 1;
                } else if choice == 1 && *s < 9 {
                    *s += 1;
                }
            }
            A_SOUNDMENU => self.setup_next_menu(M_SOUND),
            A_SFXVOL => {
                let s = &mut self.snd.sfx_volume;
                if choice == 0 && *s > 0 {
                    *s -= 1;
                } else if choice == 1 && *s < 15 {
                    *s += 1;
                }
            }
            A_MUSVOL => {
                let s = &mut self.snd.music_volume;
                if choice == 0 && *s > 0 {
                    *s -= 1;
                } else if choice == 1 && *s < 15 {
                    *s += 1;
                }
            }
            A_HELPNEXT => {
                if self.menu.help_index + 1 < self.menu.help_pages.len() {
                    self.menu.help_index += 1;
                } else {
                    self.setup_next_menu(M_MAIN);
                }
            }
            _ => {
                if act >= A_HELPNEXT {
                    return;
                }
                if act >= A_SAVESLOT {
                    let slot = (act - A_SAVESLOT) as usize;
                    self.menu.save_entry = true;
                    self.menu.save_slot = slot;
                    self.menu.save_old = self.menu.save_strings[slot].clone();
                    if self.menu.save_strings[slot] == self.text(T_EMPTY_SLOT) || !self.menu.load_ok[slot] {
                        self.menu.save_strings[slot].clear();
                    }
                } else if act >= A_LOADSLOT {
                    let slot = act - A_LOADSLOT;
                    let name = self.save_game_name(slot);
                    self.loadgame_name = name;
                    self.gameaction = GA_LOADGAME;
                    self.m_clear_menus();
                } else if act >= A_SKILL {
                    let sk = act - A_SKILL;
                    if sk == SK_NIGHTMARE {
                        self.start_message(self.text(T_ASK_NIGHTMARE), MsgRoutine::Nightmare, true);
                        return;
                    }
                    let e = if self.gamemode == COMMERCIAL { 1 } else { self.menu.epi + 1 };
                    self.defered_init_new(sk, e, 1);
                    self.m_clear_menus();
                } else if act >= A_EPISODE {
                    let e = act - A_EPISODE;
                    if self.gamemode == SHAREWARE && e > 0 {
                        self.start_message(self.text(T_NOTE_SHAREWARE), MsgRoutine::None, false);
                        self.setup_help(false);
                        return;
                    }
                    self.menu.epi = e;
                    self.setup_next_menu(M_SKILL);
                }
            }
        }
    }

    fn setup_help(&mut self, by_f1: bool) {
        let mut pages: Vec<(String, i32, i32)> = Vec::new();
        let mut noback = false;
        if self.gamemode == COMMERCIAL {
            if self.gameversion >= EXE_FINAL {
                pages.push(("HELP".to_string(), 298, 170));
                noback = by_f1;
            } else {
                pages.push(("HELP".to_string(), 298, 160));
            }
        } else if self.gameversion >= EXE_ULTIMATE {
            pages.push(("HELP1".to_string(), 298, 170));
            noback = by_f1;
        } else {
            pages.push(("HELP2".to_string(), 248, 180));
            pages.push(("HELP1".to_string(), 298, 170));
        }
        self.menu.help_pages = pages;
        self.menu.help_index = 0;
        self.menu.help_noback = noback;
        self.menu.cur = M_HELP;
        self.menu.item_on = 0;
    }

    fn read_save_strings(&mut self) {
        for i in 0..6 {
            let name = self.save_game_name(i as i32);
            match std::fs::read(&name) {
                Ok(d) if d.len() >= 24 => {
                    let mut s = String::new();
                    for &c in d[..24].iter() {
                        if c == 0 {
                            break;
                        }
                        s.push(c as char);
                    }
                    self.menu.save_strings[i] = s;
                    self.menu.load_ok[i] = true;
                }
                Ok(_) => {
                    self.menu.save_strings[i] = self.text(T_EMPTY_SLOT);
                    self.menu.load_ok[i] = false;
                }
                Err(_) => {
                    self.menu.save_strings[i] = self.text(T_EMPTY_SLOT);
                    self.menu.load_ok[i] = false;
                }
            }
        }
    }

    fn do_save(&mut self, slot: usize) {
        self.savedescription = self.menu.save_strings[slot].clone();
        self.inp.savegameslot = slot as i32;
        self.inp.sendsave = true;
        self.m_clear_menus();
        if self.menu.quicksave_slot == -2 {
            self.menu.quicksave_slot = slot as i32;
        }
    }

    fn message_response(&mut self, yes: bool) {
        let r = self.menu.msg_routine;
        match r {
            MsgRoutine::None => {}
            MsgRoutine::Nightmare => {
                if yes {
                    let e = if self.gamemode == COMMERCIAL { 1 } else { self.menu.epi + 1 };
                    self.defered_init_new(SK_NIGHTMARE, e, 1);
                }
            }
            MsgRoutine::EndGame => {
                if yes {
                    let c = self.menu.cur;
                    self.menu.menus[c].last_on = self.menu.item_on;
                    self.m_clear_menus();
                    self.start_title();
                }
            }
            MsgRoutine::Quit => self.quit_response(yes),
            MsgRoutine::QuickSave => {
                if yes {
                    let s = self.menu.quicksave_slot as usize;
                    self.do_save(s);
                    self.snd(SFX_SWTCHX);
                }
            }
            MsgRoutine::QuickLoad => {
                if yes {
                    let s = self.menu.quicksave_slot;
                    self.loadgame_name = self.save_game_name(s);
                    self.gameaction = GA_LOADGAME;
                    self.snd(SFX_SWTCHX);
                }
            }
        }
    }

    fn quit_response(&mut self, yes: bool) {
        if !yes {
            return;
        }
        if !self.netgame {
            let i = ((self.gametic >> 2).rem_euclid(8)) as usize;
            let s1 = [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK];
            let s2 = [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK];
            let s = if self.gamemode == COMMERCIAL { s2[i] } else { s1[i] };
            self.snd(s);
            self.s_update_sounds();
            self.wait_pumping_audio(1500);
        }
        self.quit_game();
    }

    fn quick_save(&mut self) {
        if !self.own_game() {
            self.snd(SFX_OOF);
            return;
        }
        if self.gamestate != GS_LEVEL {
            return;
        }
        if self.menu.quicksave_slot < 0 {
            self.m_start_control_panel();
            self.read_save_strings();
            self.setup_next_menu(M_SAVE);
            self.menu.quicksave_slot = -2;
            return;
        }
        let d = self.menu.save_strings[self.menu.quicksave_slot as usize].clone();
        let t = self.text(T_ASK_QUICKSAVE).replacen("%s", &d, 1);
        self.start_message(t, MsgRoutine::QuickSave, true);
    }

    fn quick_load(&mut self) {
        if self.netgame {
            self.start_message(self.text(T_NOTE_QUICKLOAD_IN_NETWORK_GAME), MsgRoutine::None, false);
            return;
        }
        if self.menu.quicksave_slot < 0 {
            self.start_message(self.text(T_NOTE_NO_QUICKSAVE_SLOT), MsgRoutine::None, false);
            return;
        }
        let d = self.menu.save_strings[self.menu.quicksave_slot as usize].clone();
        let t = self.text(T_ASK_QUICKLOAD).replacen("%s", &d, 1);
        self.start_message(t, MsgRoutine::QuickLoad, true);
    }

    fn item_can_be_chosen(&self, m: usize, i: usize) -> bool {
        let it = &self.menu.menus[m].items[i];
        if it.kind == IT_EMPTY {
            return false;
        }
        if m == M_LOAD && !self.menu.load_ok[i] {
            return false;
        }
        true
    }

    // ---------------- keys (§4.2, §4.4) ----------------

    pub fn m_responder(&mut self, ev: &Event) -> bool {
        let mut key: i32 = -1;
        if ev.type_ == EV_MOUSE && self.menuactive {
            let now = now_tics();
            if now <= self.menu.mouse_move_wait + 5 && now <= self.menu.mouse_wait + 15 {
                return false;
            }
            if now > self.menu.mouse_move_wait + 5 {
                self.menu.mouse_y += ev.data3;
                if self.menu.mouse_y < -30 {
                    key = KEY_DOWNARROW;
                    self.menu.mouse_move_wait = now;
                    self.menu.mouse_y = 0;
                } else if self.menu.mouse_y > 30 {
                    key = KEY_UPARROW;
                    self.menu.mouse_move_wait = now;
                    self.menu.mouse_y = 0;
                }
                self.menu.mouse_x += ev.data2;
                if self.menu.mouse_x < -30 {
                    key = KEY_LEFTARROW;
                    self.menu.mouse_move_wait = now;
                    self.menu.mouse_x = 0;
                } else if self.menu.mouse_x > 30 {
                    key = KEY_RIGHTARROW;
                    self.menu.mouse_move_wait = now;
                    self.menu.mouse_x = 0;
                }
            }
            if now > self.menu.mouse_wait + 15 {
                if ev.data1 & 1 != 0 {
                    key = KEY_ENTER;
                    self.menu.mouse_wait = now;
                }
                if ev.data1 & 2 != 0 {
                    key = KEY_BACKSPACE;
                    self.menu.mouse_wait = now;
                }
            }
        } else if ev.type_ == EV_KEYDOWN {
            key = ev.data1;
        }
        if key == -1 {
            return false;
        }

        // typing a description
        if self.menu.save_entry {
            let slot = self.menu.save_slot;
            match key {
                KEY_BACKSPACE => {
                    self.menu.save_strings[slot].pop();
                }
                KEY_ESCAPE => {
                    self.menu.save_entry = false;
                    self.menu.save_strings[slot] = self.menu.save_old.clone();
                }
                KEY_ENTER => {
                    self.menu.save_entry = false;
                    if !self.menu.save_strings[slot].is_empty() {
                        self.do_save(slot);
                    }
                }
                _ => {
                    let c = (key as u8).to_ascii_uppercase();
                    if key >= 32 && key <= 127 && c >= 32 && c <= 95 {
                        let w = self.text_width(&self.menu.save_strings[slot]);
                        if self.menu.save_strings[slot].len() < 23 && w < 176 {
                            self.menu.save_strings[slot].push(c as char);
                        }
                    }
                }
            }
            return true;
        }

        // notes and questions
        if self.menu.msg_active {
            if self.menu.msg_needs_input && !(key == b' ' as i32 || key == b'n' as i32 || key == b'y' as i32 || key == KEY_ESCAPE) {
                return false;
            }
            self.menu.msg_active = false;
            let yes = key == b'y' as i32;
            self.message_response(yes);
            self.menuactive = false;
            self.snd(SFX_SWTCHX);
            return true;
        }

        if self.io.devparm && key == KEY_F1 {
            self.screenshot();
            return true;
        }

        if !self.menuactive {
            if ev.type_ != EV_KEYDOWN {
                return false;
            }
            match key {
                KEY_MINUS => {
                    if self.automapactive || self.ui.chat_on {
                        return false;
                    }
                    self.do_action(A_SCREENSIZE, 0);
                    self.snd(SFX_STNMOV);
                    return true;
                }
                KEY_EQUALS => {
                    if self.automapactive || self.ui.chat_on {
                        return false;
                    }
                    self.do_action(A_SCREENSIZE, 1);
                    self.snd(SFX_STNMOV);
                    return true;
                }
                KEY_F1 => {
                    self.m_start_control_panel();
                    self.setup_help(true);
                    self.snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F2 => {
                    self.m_start_control_panel();
                    self.snd(SFX_SWTCHN);
                    self.do_action(A_SAVEMENU, 0);
                    return true;
                }
                KEY_F3 => {
                    self.m_start_control_panel();
                    self.snd(SFX_SWTCHN);
                    self.do_action(A_LOADMENU, 0);
                    return true;
                }
                KEY_F4 => {
                    self.m_start_control_panel();
                    self.menu.cur = M_SOUND;
                    self.menu.item_on = 0;
                    self.snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F5 => {
                    self.do_action(A_DETAIL, 0);
                    self.snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F6 => {
                    self.snd(SFX_SWTCHN);
                    self.quick_save();
                    return true;
                }
                KEY_F7 => {
                    self.snd(SFX_SWTCHN);
                    self.do_action(A_ENDGAME, 0);
                    return true;
                }
                KEY_F8 => {
                    self.do_action(A_MESSAGES, 0);
                    self.snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F9 => {
                    self.snd(SFX_SWTCHN);
                    self.quick_load();
                    return true;
                }
                KEY_F10 => {
                    self.snd(SFX_SWTCHN);
                    self.do_action(A_QUIT, 0);
                    return true;
                }
                KEY_F11 => {
                    self.ui.usegamma = (self.ui.usegamma + 1) % 5;
                    let cp = self.consoleplayer;
                    self.players[cp].message = (T_GAMMA_0 + self.ui.usegamma as usize) as i32;
                    self.ui.palette = 0;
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

        // the menu is open
        let m = self.menu.cur;
        let n = self.menu.menus[m].items.len();
        match key {
            KEY_DOWNARROW => {
                loop {
                    self.menu.item_on = if self.menu.item_on + 1 > n - 1 { 0 } else { self.menu.item_on + 1 };
                    self.snd(SFX_PSTOP);
                    if self.menu.menus[m].items[self.menu.item_on].kind != IT_EMPTY {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    self.menu.item_on = if self.menu.item_on == 0 { n - 1 } else { self.menu.item_on - 1 };
                    self.snd(SFX_PSTOP);
                    if self.menu.menus[m].items[self.menu.item_on].kind != IT_EMPTY {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                let it = self.menu.menus[m].items[self.menu.item_on].clone();
                if it.kind == IT_SLIDER {
                    self.snd(SFX_STNMOV);
                    self.do_action(it.act, if key == KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let i = self.menu.item_on;
                let it = self.menu.menus[m].items[i].clone();
                if self.item_can_be_chosen(m, i) {
                    self.menu.menus[m].last_on = i;
                    if it.kind == IT_SLIDER {
                        self.do_action(it.act, 1);
                        self.snd(SFX_STNMOV);
                    } else {
                        self.do_action(it.act, i as i32);
                        self.snd(SFX_PISTOL);
                    }
                }
                true
            }
            KEY_ESCAPE => {
                self.menu.menus[m].last_on = self.menu.item_on;
                self.m_clear_menus();
                self.snd(SFX_SWTCHX);
                true
            }
            KEY_BACKSPACE => {
                self.menu.menus[m].last_on = self.menu.item_on;
                if m == M_HELP {
                    if self.menu.help_index > 0 {
                        self.menu.help_index -= 1;
                        self.snd(SFX_SWTCHN);
                    } else if !self.menu.help_noback {
                        self.setup_next_menu(M_MAIN);
                        self.snd(SFX_SWTCHN);
                    }
                    return true;
                }
                let p = self.menu.menus[m].prev;
                if p >= 0 {
                    self.setup_next_menu(p as usize);
                    self.snd(SFX_SWTCHN);
                }
                true
            }
            _ => {
                let c = (key & 0xff) as u8;
                let c = c.to_ascii_lowercase();
                let on = self.menu.item_on;
                for k in (on + 1..n).chain(0..on + 1) {
                    if self.menu.menus[m].items[k].key == c && c != 0 {
                        self.menu.item_on = k;
                        self.snd(SFX_PSTOP);
                        return true;
                    }
                }
                false
            }
        }
    }

    // ---------------- drawing ----------------

    fn draw_slider(&mut self, x: i32, y: i32, steps: i32, v: i32) {
        self.draw_patch_name(x, y, "M_THERML");
        for k in 0..steps {
            self.draw_patch_name(x + 8 + 8 * k, y, "M_THERMM");
        }
        self.draw_patch_name(x + 8 + 8 * steps, y, "M_THERMR");
        self.draw_patch_name(x + 8 + 8 * v, y, "M_THERMO");
    }

    fn draw_save_frame(&mut self, x: i32, y: i32) {
        self.draw_patch_name(x - 8, y + 7, "M_LSLEFT");
        for k in 0..24 {
            self.draw_patch_name(x + 8 * k, y + 7, "M_LSCNTR");
        }
        self.draw_patch_name(x + 8 * 24, y + 7, "M_LSRGHT");
    }

    pub fn m_drawer(&mut self) {
        self.ui.inhelpscreens = self.menuactive && !self.menu.msg_active && self.menu.cur == M_HELP;
        if self.menu.msg_active {
            let t = self.menu.msg_text.clone();
            let lines: Vec<&str> = t.split('\n').collect();
            let fh = self.font_height();
            let mut y = 100 - (lines.len() as i32 * fh) / 2;
            for l in lines.iter() {
                let w = self.text_width(l);
                let x = 160 - w / 2;
                self.draw_menu_text(x, y, l, 12);
                y += fh;
            }
            return;
        }
        if !self.menuactive {
            return;
        }
        let m = self.menu.cur;
        // what belongs to the menu as a whole
        match m {
            M_MAIN => self.draw_patch_name(94, 2, "M_DOOM"),
            M_EPISODE => self.draw_patch_name(54, 38, "M_EPISOD"),
            M_SKILL => {
                self.draw_patch_name(96, 14, "M_NEWG");
                self.draw_patch_name(54, 38, "M_SKILL");
            }
            M_OPTIONS => {
                self.draw_patch_name(108, 15, "M_OPTTTL");
                let x = self.menu.menus[m].x;
                let y = self.menu.menus[m].y;
                let d = if self.menu.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" };
                self.draw_patch_name(x + 175, y + 16 * 2, d);
                let mm = if self.ui.show_messages { "M_MSGON" } else { "M_MSGOFF" };
                self.draw_patch_name(x + 120, y + 16, mm);
                let sb = self.menu.screenblocks - 3;
                self.draw_slider(x, y + 16 * 4, 9, sb);
                let ms = self.inp.ctl.mouse_sensitivity;
                self.draw_slider(x, y + 16 * 6, 10, ms);
            }
            M_SOUND => {
                self.draw_patch_name(60, 38, "M_SVOL");
                let x = self.menu.menus[m].x;
                let y = self.menu.menus[m].y;
                let a = self.snd.sfx_volume;
                let b = self.snd.music_volume;
                self.draw_slider(x, y + 16, 16, a);
                self.draw_slider(x, y + 16 * 3, 16, b);
            }
            M_LOAD | M_SAVE => {
                self.draw_patch_name(72, 28, if m == M_LOAD { "M_LOADG" } else { "M_SAVEG" });
                let x = self.menu.menus[m].x;
                for i in 0..6 {
                    let y = 54 + 16 * i as i32;
                    self.draw_save_frame(x, y);
                    let s = self.menu.save_strings[i].clone();
                    self.draw_menu_text(x, y, &s, 12);
                }
                if self.menu.save_entry {
                    let slot = self.menu.save_slot;
                    let s = self.menu.save_strings[slot].clone();
                    let w = self.text_width(&s);
                    self.draw_menu_text(x + w, 54 + 16 * slot as i32, "_", 12);
                }
            }
            M_HELP => {
                let (p, _, _) = self.menu.help_pages[self.menu.help_index].clone();
                self.draw_patch_name(0, 0, &p);
            }
            _ => {}
        }
        let x = self.menu.menus[m].x;
        let y = self.menu.menus[m].y;
        let n = self.menu.menus[m].items.len();
        for i in 0..n {
            let name = self.menu.menus[m].items[i].name.clone();
            if !name.is_empty() && self.wad.check_num_for_name(&name) >= 0 {
                self.draw_patch_name(x, y + 16 * i as i32, &name);
            }
        }
        let skull = if self.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        if m == M_HELP {
            let (_, sx, sy) = self.menu.help_pages[self.menu.help_index].clone();
            self.draw_patch_name(sx, sy, skull);
        } else {
            self.draw_patch_name(x - 32, y - 5 + 16 * self.menu.item_on as i32, skull);
        }
    }
}
