//! Chapter 10 §4 — menus, function keys, notes and questions, help pages.
use crate::defs::*;
use crate::game::Game;
use crate::info::*;
use crate::input::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId { Main = 0, Episode, NewGame, Options, ReadThis1, ReadThis2, Sound, Load, Save }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Routine { None, Quit, EndGame, Nightmare, QuickSave, QuickLoad }

struct Message { text: String, routine: Routine, needs_input: bool, last_menu_active: bool }

#[derive(Clone, Copy)]
struct Item { status: i8, name: &'static str, key: u8 }

const fn it(status: i8, name: &'static str, key: u8) -> Item { Item { status, name, key } }

pub struct State {
    pub current: MenuId,
    pub item_on: usize,
    last_on: [usize; 9],
    pub which_skull: usize,
    skull_counter: i32,
    message: Option<Message>,
    save_strings: [String; 6],
    load_ok: [bool; 6],
    save_string_enter: bool,
    save_slot: usize,
    save_old: String,
    quick_save_slot: i32,
    epi: i32,
    mouse_wait: i64,
    mouse_x: i32,
    mouse_y: i32,
    /// A help page was drawn in the last picture (for the status bar, chapter 10 §1.2).
    pub inhelpscreens: bool,
    /// The next message of the local player has priority (chapter 10 §2.2). Set by the messages item and F8;
    /// the message code uses it up.
    pub message_priority: bool,
    /// The chat line is open (set by the chat code); `-` and `=` are then passed on (chapter 10 §4.4).
    pub chat_on: bool,
    font: Vec<Option<(usize, i32)>>,
    font_height: i32,
}

impl Default for State {
    fn default() -> State {
        let mut last_on = [0; 9];
        last_on[MenuId::NewGame as usize] = 2;
        State {
            current: MenuId::Main, item_on: 0, last_on, which_skull: 0, skull_counter: 10, message: None,
            save_strings: Default::default(), load_ok: [false; 6], save_string_enter: false, save_slot: 0,
            save_old: String::new(), quick_save_slot: -1, epi: 0, mouse_wait: 0, mouse_x: 0, mouse_y: 0,
            inhelpscreens: false, message_priority: false, chat_on: false, font: Vec::new(), font_height: 7,
        }
    }
}

fn now_tics() -> i64 { (crate::sys::now_ms() * 35 / 1000) as i64 }

impl Game {
    pub fn m_init(&mut self) {
        let mut font = Vec::new();
        for c in 33..=95 {
            let l = self.wad.check_num(&format!("STCFN{:03}", c));
            font.push(l.map(|l| (l, crate::video::patch_header(&self.wad.lump(l)).0)));
        }
        if let Some(Some((l, _))) = font.first() {
            self.ui.menu.font_height = crate::video::patch_header(&self.wad.lump(*l)).1;
        }
        self.ui.menu.font = font;
        self.ui.menu.current = MenuId::Main;
        self.ui.menu.item_on = self.ui.menu.last_on[MenuId::Main as usize];
    }

    /// Once per time step (chapter 01 §3.5).
    pub fn m_ticker(&mut self) {
        let m = &mut self.ui.menu;
        m.skull_counter -= 1;
        if m.skull_counter <= 0 {
            m.which_skull ^= 1;
            m.skull_counter = 8;
        }
    }

    // ---------------- menu definitions (§4.1, §4.6) ----------------

    fn is_ultimate_help(&self) -> bool { self.gamemode != GameMode::Commercial && self.gameversion >= GameVersion::Ultimate }
    fn is_final(&self) -> bool { self.gamemode == GameMode::Commercial && self.gameversion >= GameVersion::Final }

    fn m_items(&self, id: MenuId) -> Vec<Item> {
        match id {
            MenuId::Main => {
                if self.gamemode == GameMode::Commercial {
                    vec![it(1, "M_NGAME", b'n'), it(1, "M_OPTION", b'o'), it(1, "M_LOADG", b'l'), it(1, "M_SAVEG", b's'), it(1, "M_QUITG", b'q')]
                } else {
                    vec![it(1, "M_NGAME", b'n'), it(1, "M_OPTION", b'o'), it(1, "M_LOADG", b'l'), it(1, "M_SAVEG", b's'),
                        it(1, "M_RDTHIS", b'r'), it(1, "M_QUITG", b'q')]
                }
            }
            MenuId::Episode => {
                let mut v = vec![it(1, "M_EPI1", b'k'), it(1, "M_EPI2", b't'), it(1, "M_EPI3", b'i')];
                if self.gameversion >= GameVersion::Ultimate { v.push(it(1, "M_EPI4", b't')); }
                v
            }
            MenuId::NewGame => vec![it(1, "M_JKILL", b'i'), it(1, "M_ROUGH", b'h'), it(1, "M_HURT", b'h'), it(1, "M_ULTRA", b'u'), it(1, "M_NMARE", b'n')],
            MenuId::Options => vec![it(1, "M_ENDGAM", b'e'), it(1, "M_MESSG", b'm'), it(1, "M_DETAIL", b'g'), it(2, "M_SCRNSZ", b's'),
                it(-1, "", 0), it(2, "M_MSENS", b'm'), it(-1, "", 0), it(1, "M_SVOL", b's')],
            MenuId::ReadThis1 | MenuId::ReadThis2 => vec![it(1, "", 0)],
            MenuId::Sound => vec![it(2, "M_SFXVOL", b's'), it(-1, "", 0), it(2, "M_MUSVOL", b'm'), it(-1, "", 0)],
            MenuId::Load => (0..6).map(|i| it(if self.ui.menu.load_ok[i] { 1 } else { 0 }, "", b'1' + i as u8)).collect(),
            MenuId::Save => (0..6).map(|i| it(1, "", b'1' + i as u8)).collect(),
        }
    }

    fn m_pos(&self, id: MenuId) -> (i32, i32) {
        match id {
            MenuId::Main => if self.gamemode == GameMode::Commercial { (97, 72) } else { (97, 64) },
            MenuId::Episode | MenuId::NewGame => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::ReadThis1 => if self.gamemode == GameMode::Commercial { (330, 165) } else { (280, 185) },
            MenuId::ReadThis2 => (330, 175),
            MenuId::Sound => (80, 64),
            MenuId::Load | MenuId::Save => (80, 54),
        }
    }

    fn m_prev(&self, id: MenuId) -> Option<MenuId> {
        match id {
            MenuId::Main => None,
            MenuId::Episode => Some(MenuId::Main),
            MenuId::NewGame => Some(if self.gamemode == GameMode::Commercial { MenuId::Main } else { MenuId::Episode }),
            MenuId::Options | MenuId::Load | MenuId::Save => Some(MenuId::Main),
            MenuId::ReadThis1 => Some(MenuId::Main),
            MenuId::ReadThis2 => if self.is_ultimate_help() || self.is_final() { None } else { Some(MenuId::ReadThis1) },
            MenuId::Sound => Some(MenuId::Options),
        }
    }

    fn m_setup_next_menu(&mut self, id: MenuId) {
        self.ui.menu.current = id;
        self.ui.menu.item_on = self.ui.menu.last_on[id as usize];
    }

    pub fn m_start_control_panel(&mut self) {
        if self.menuactive { return; }
        self.menuactive = true;
        self.m_setup_next_menu(MenuId::Main);
    }

    fn m_clear_menus(&mut self) { self.menuactive = false; }

    fn m_start_message(&mut self, text: String, routine: Routine, needs_input: bool) {
        self.ui.menu.message = Some(Message { text, routine, needs_input, last_menu_active: self.menuactive });
        self.menuactive = true;
    }

    fn m_note(&mut self, key: &str) {
        let t = self.text(key);
        self.m_start_message(t, Routine::None, false);
    }

    fn m_snd(&mut self, sfx: usize) { self.start_sound(SoundOrigin::None, sfx); }

    fn local_message(&mut self, key: &str) {
        let t = self.text(key);
        let cp = self.consoleplayer;
        self.players[cp].message = Some(t);
    }

    // ---------------- item effects (§4.3) ----------------

    fn m_new_game(&mut self) {
        if self.netgame && !self.demoplayback {
            self.m_note("note new game in network game");
            return;
        }
        if self.gamemode == GameMode::Commercial { self.m_setup_next_menu(MenuId::NewGame); } else { self.m_setup_next_menu(MenuId::Episode); }
    }

    fn m_episode(&mut self, choice: usize) {
        if self.gamemode == GameMode::Shareware && choice != 0 {
            self.m_note("note shareware");
            self.m_setup_next_menu(MenuId::ReadThis1);
            return;
        }
        self.ui.menu.epi = choice as i32;
        self.m_setup_next_menu(MenuId::NewGame);
    }

    fn m_choose_skill(&mut self, choice: usize) {
        if choice == 4 {
            let t = self.text("ask nightmare");
            self.m_start_message(t, Routine::Nightmare, true);
            return;
        }
        self.g_defered_init_new(choice as i32, self.ui.menu.epi + 1, 1);
        self.m_clear_menus();
    }

    fn m_end_game(&mut self) {
        if !self.usergame {
            self.m_snd(SFX_OOF);
            return;
        }
        if self.netgame {
            self.m_note("note end network game");
            return;
        }
        let t = self.text("ask end game");
        self.m_start_message(t, Routine::EndGame, true);
    }

    fn m_change_messages(&mut self) {
        let c = &mut self.input.cfg;
        c.show_messages = 1 - c.show_messages;
        let on = c.show_messages != 0;
        self.local_message(if on { "messages on" } else { "messages off" });
        self.ui.menu.message_priority = true;
    }

    fn m_change_detail(&mut self) {
        let c = &mut self.input.cfg;
        c.detaillevel = 1 - c.detaillevel;
        let (b, d) = (c.screenblocks, c.detaillevel);
        self.r_set_view_size(b, d);
        self.local_message(if d == 0 { "high detail" } else { "low detail" });
    }

    fn m_size_display(&mut self, choice: i32) {
        let c = &mut self.input.cfg;
        if choice == 0 {
            if c.screenblocks > 3 { c.screenblocks -= 1; }
        } else if c.screenblocks < 11 {
            c.screenblocks += 1;
        }
        let (b, d) = (c.screenblocks, c.detaillevel);
        self.r_set_view_size(b, d);
    }

    fn m_read_save_strings(&mut self) {
        for i in 0..6 {
            match self.read_save_description(i as i32) {
                Some(s) => { self.ui.menu.save_strings[i] = s; self.ui.menu.load_ok[i] = true; }
                None => { self.ui.menu.save_strings[i] = "empty slot".to_string(); self.ui.menu.load_ok[i] = false; }
            }
        }
    }

    fn m_load_game(&mut self) {
        if self.netgame {
            self.m_note("note load in network game");
            return;
        }
        self.m_setup_next_menu(MenuId::Load);
        self.m_read_save_strings();
    }

    fn m_load_select(&mut self, slot: usize) {
        self.g_load_game(slot as i32);
        self.m_clear_menus();
    }

    fn m_save_game(&mut self) {
        if !self.usergame {
            self.m_note("note save without game");
            return;
        }
        if self.gamestate != GameState::Level { return; }
        self.m_setup_next_menu(MenuId::Save);
        self.m_read_save_strings();
    }

    fn m_save_select(&mut self, slot: usize) {
        let m = &mut self.ui.menu;
        m.save_string_enter = true;
        m.save_slot = slot;
        m.save_old = m.save_strings[slot].clone();
        if m.save_strings[slot] == "empty slot" { m.save_strings[slot].clear(); }
    }

    fn m_do_save(&mut self, slot: usize) {
        let d = self.ui.menu.save_strings[slot].clone();
        self.g_save_game(slot as i32, &d);
        self.m_clear_menus();
        if self.ui.menu.quick_save_slot == -2 { self.ui.menu.quick_save_slot = slot as i32; }
    }

    fn with_slot_name(&self, key: &str, name: &str) -> String {
        let t = self.text(key);
        match t.find("%s") {
            Some(p) => format!("{}{}{}", &t[..p], name, &t[p + 2..]),
            None => t,
        }
    }

    fn m_quick_save(&mut self) {
        if !self.usergame {
            self.m_snd(SFX_OOF);
            return;
        }
        if self.gamestate != GameState::Level { return; }
        if self.ui.menu.quick_save_slot < 0 {
            self.m_start_control_panel();
            self.m_read_save_strings();
            self.m_setup_next_menu(MenuId::Save);
            self.ui.menu.quick_save_slot = -2;
            return;
        }
        let name = self.ui.menu.save_strings[self.ui.menu.quick_save_slot as usize].clone();
        let t = self.with_slot_name("ask quicksave", &name);
        self.m_start_message(t, Routine::QuickSave, true);
    }

    fn m_quick_load(&mut self) {
        if self.netgame {
            self.m_note("note quickload in network game");
            return;
        }
        if self.ui.menu.quick_save_slot < 0 {
            self.m_note("note no quicksave slot");
            return;
        }
        let name = self.ui.menu.save_strings[self.ui.menu.quick_save_slot as usize].clone();
        let t = self.with_slot_name("ask quickload", &name);
        self.m_start_message(t, Routine::QuickLoad, true);
    }

    fn m_quit_doom(&mut self) {
        let n = self.gametic.rem_euclid(8);
        let key = if self.gamemode == GameMode::Commercial { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
        let t = format!("{}\n\n{}", self.text(&key), self.text("quit ending"));
        self.m_start_message(t, Routine::Quit, true);
    }

    fn m_quit_response(&mut self) {
        if !self.netgame {
            const D1: [usize; 8] = [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK];
            const D2: [usize; 8] = [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK];
            let i = ((self.gametic >> 2) & 7) as usize;
            let s = if self.gamemode == GameMode::Commercial { D2[i] } else { D1[i] };
            self.m_snd(s);
            std::thread::sleep(std::time::Duration::from_millis(1500));
        }
        self.quit(0);
    }

    fn m_run_routine(&mut self, r: Routine, ch: i32) {
        let yes = ch == b'y' as i32;
        match r {
            Routine::None => {}
            Routine::Quit => { if yes { self.m_quit_response(); } }
            Routine::EndGame => {
                if yes {
                    let cur = self.ui.menu.current as usize;
                    self.ui.menu.last_on[cur] = self.ui.menu.item_on;
                    self.m_clear_menus();
                    self.d_start_title();
                }
            }
            Routine::Nightmare => {
                if yes {
                    self.g_defered_init_new(4, self.ui.menu.epi + 1, 1);
                    self.m_clear_menus();
                }
            }
            Routine::QuickSave => {
                if yes {
                    let s = self.ui.menu.quick_save_slot as usize;
                    self.m_do_save(s);
                    self.m_snd(SFX_SWTCHX);
                }
            }
            Routine::QuickLoad => {
                if yes {
                    let s = self.ui.menu.quick_save_slot as usize;
                    self.m_load_select(s);
                    self.m_snd(SFX_SWTCHX);
                }
            }
        }
    }

    fn m_read_this(&mut self) {
        if self.is_ultimate_help() { self.m_setup_next_menu(MenuId::ReadThis2); } else { self.m_setup_next_menu(MenuId::ReadThis1); }
    }

    /// Effect of an item that isn't a slider.
    fn m_choose(&mut self, id: MenuId, i: usize) {
        match id {
            MenuId::Main => {
                let name = self.m_items(MenuId::Main)[i].name;
                match name {
                    "M_NGAME" => self.m_new_game(),
                    "M_OPTION" => self.m_setup_next_menu(MenuId::Options),
                    "M_LOADG" => self.m_load_game(),
                    "M_SAVEG" => self.m_save_game(),
                    "M_RDTHIS" => self.m_read_this(),
                    _ => self.m_quit_doom(),
                }
            }
            MenuId::Episode => self.m_episode(i),
            MenuId::NewGame => self.m_choose_skill(i),
            MenuId::Options => match i {
                0 => self.m_end_game(),
                1 => self.m_change_messages(),
                2 => self.m_change_detail(),
                7 => self.m_setup_next_menu(MenuId::Sound),
                _ => {}
            },
            MenuId::ReadThis1 => {
                if self.gamemode == GameMode::Commercial { self.m_setup_next_menu(MenuId::Main); } else { self.m_setup_next_menu(MenuId::ReadThis2); }
            }
            MenuId::ReadThis2 => self.m_setup_next_menu(MenuId::Main),
            MenuId::Sound => {}
            MenuId::Load => self.m_load_select(i),
            MenuId::Save => self.m_save_select(i),
        }
    }

    /// One step of a slider: choice 0 = less, 1 = more.
    fn m_slider(&mut self, id: MenuId, i: usize, choice: i32) {
        match (id, i) {
            (MenuId::Options, 3) => self.m_size_display(choice),
            (MenuId::Options, 5) => {
                let c = &mut self.input.cfg;
                if choice == 0 { if c.mouse_sensitivity > 0 { c.mouse_sensitivity -= 1; } } else if c.mouse_sensitivity < 9 { c.mouse_sensitivity += 1; }
            }
            (MenuId::Sound, 0) => {
                let v = &mut self.snd.sfx_volume;
                if choice == 0 { if *v > 0 { *v -= 1; } } else if *v < 15 { *v += 1; }
            }
            (MenuId::Sound, 2) => {
                let v = &mut self.snd.music_volume;
                if choice == 0 { if *v > 0 { *v -= 1; } } else if *v < 15 { *v += 1; }
            }
            _ => {}
        }
    }

    /// Closing the window of the program (§4.5).
    pub fn m_window_close(&mut self) {
        if self.menuactive && self.ui.menu.message.as_ref().map(|m| m.routine == Routine::Quit).unwrap_or(false) {
            self.m_quit_response();
        }
        self.m_snd(SFX_SWTCHN);
        self.m_quit_doom();
    }

    // ---------------- keys (§4.2, §4.4, §4.5) ----------------

    pub fn m_responder(&mut self, ev: &Event) -> bool {
        let mut ch: i32 = -1;
        match ev.ty {
            EvType::Joystick if self.menuactive => {
                if ev.data3 < 0 { ch = KEY_UPARROW; } else if ev.data3 > 0 { ch = KEY_DOWNARROW; }
                if ev.data2 < 0 { ch = KEY_LEFTARROW; } else if ev.data2 > 0 { ch = KEY_RIGHTARROW; }
                let question = self.ui.menu.message.as_ref().map(|m| m.needs_input).unwrap_or(false);
                let (fb, ub) = (self.input.cfg.joyb_fire, self.input.cfg.joyb_use);
                let pressed = |b: i32| (0..31).contains(&b) && ev.data1 & (1 << b) != 0;
                if pressed(fb) { ch = if question { b'y' as i32 } else { KEY_ENTER }; }
                if pressed(ub) {
                    ch = if question { b'n' as i32 } else if self.ui.menu.save_string_enter { KEY_ESCAPE } else { KEY_BACKSPACE };
                }
            }
            EvType::Mouse if self.menuactive => {
                let now = now_tics();
                let m = &mut self.ui.menu;
                if m.mouse_wait < now {
                    m.mouse_y += ev.data3;
                    if m.mouse_y < -30 { ch = KEY_DOWNARROW; m.mouse_wait = now + 5; m.mouse_y = 0; }
                    else if m.mouse_y > 30 { ch = KEY_UPARROW; m.mouse_wait = now + 5; m.mouse_y = 0; }
                    m.mouse_x += ev.data2;
                    if m.mouse_x < -30 { ch = KEY_LEFTARROW; m.mouse_wait = now + 5; m.mouse_x = 0; }
                    else if m.mouse_x > 30 { ch = KEY_RIGHTARROW; m.mouse_wait = now + 5; m.mouse_x = 0; }
                    if ev.data1 & 1 != 0 { ch = KEY_ENTER; m.mouse_wait = now + 15; }
                    if ev.data1 & 2 != 0 { ch = KEY_BACKSPACE; m.mouse_wait = now + 15; }
                }
            }
            EvType::KeyDown => ch = ev.data1,
            _ => {}
        }
        if ch == -1 { return false; }

        // typing a description
        if self.ui.menu.save_string_enter {
            let m = &mut self.ui.menu;
            let slot = m.save_slot;
            match ch {
                KEY_BACKSPACE => { m.save_strings[slot].pop(); }
                KEY_ESCAPE => {
                    m.save_string_enter = false;
                    m.save_strings[slot] = m.save_old.clone();
                }
                KEY_ENTER => {
                    m.save_string_enter = false;
                    if !m.save_strings[slot].is_empty() { self.m_do_save(slot); }
                }
                _ => {
                    let c = if (0..256).contains(&ch) { (ch as u8).to_ascii_uppercase() } else { 0 };
                    if (32..=95).contains(&c) && m.save_strings[slot].len() < 23 {
                        let w = self.m_string_width(&self.ui.menu.save_strings[slot]);
                        if w < 176 { self.ui.menu.save_strings[slot].push(c as char); }
                    }
                }
            }
            return true;
        }

        // notes and questions
        if self.ui.menu.message.is_some() {
            let needs = self.ui.menu.message.as_ref().unwrap().needs_input;
            if needs && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE) { return false; }
            let msg = self.ui.menu.message.take().unwrap();
            self.menuactive = msg.last_menu_active;
            self.m_run_routine(msg.routine, ch);
            self.menuactive = false;
            self.m_snd(SFX_SWTCHX);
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
                    if self.automapactive || self.ui.menu.chat_on { return false; }
                    self.m_size_display(if ch == KEY_MINUS { 0 } else { 1 });
                    self.m_snd(SFX_STNMOV);
                    return true;
                }
                KEY_F1 => {
                    self.m_start_control_panel();
                    let id = if self.is_ultimate_help() || self.is_final() { MenuId::ReadThis2 } else { MenuId::ReadThis1 };
                    self.ui.menu.current = id;
                    self.ui.menu.item_on = 0;
                    self.m_snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F2 => {
                    self.m_start_control_panel();
                    self.m_snd(SFX_SWTCHN);
                    self.m_save_game();
                    return true;
                }
                KEY_F3 => {
                    self.m_start_control_panel();
                    self.m_snd(SFX_SWTCHN);
                    self.m_load_game();
                    return true;
                }
                KEY_F4 => {
                    self.m_start_control_panel();
                    self.ui.menu.current = MenuId::Sound;
                    self.ui.menu.item_on = 0;
                    self.m_snd(SFX_SWTCHN);
                    return true;
                }
                KEY_F5 => { self.m_change_detail(); self.m_snd(SFX_SWTCHN); return true; }
                KEY_F6 => { self.m_snd(SFX_SWTCHN); self.m_quick_save(); return true; }
                KEY_F7 => { self.m_snd(SFX_SWTCHN); self.m_end_game(); return true; }
                KEY_F8 => { self.m_change_messages(); self.m_snd(SFX_SWTCHN); return true; }
                KEY_F9 => { self.m_snd(SFX_SWTCHN); self.m_quick_load(); return true; }
                KEY_F10 => { self.m_snd(SFX_SWTCHN); self.m_quit_doom(); return true; }
                KEY_F11 => {
                    let c = &mut self.input.cfg;
                    c.usegamma += 1;
                    if c.usegamma > 4 { c.usegamma = 0; }
                    let gm = c.usegamma;
                    self.video.gamma = gm as usize;
                    self.local_message(&format!("gamma {}", gm));
                    self.video.palette = 0;
                    return true;
                }
                _ => {}
            }
            if ch == KEY_ESCAPE {
                self.m_start_control_panel();
                self.m_snd(SFX_SWTCHN);
                return true;
            }
            return false;
        }

        // keys in a menu
        let cur = self.ui.menu.current;
        let items = self.m_items(cur);
        let n = items.len();
        match ch {
            KEY_DOWNARROW => {
                loop {
                    let m = &mut self.ui.menu;
                    m.item_on = if m.item_on + 1 > n - 1 { 0 } else { m.item_on + 1 };
                    self.m_snd(SFX_PSTOP);
                    if items[self.ui.menu.item_on].status != -1 { break; }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    let m = &mut self.ui.menu;
                    m.item_on = if m.item_on == 0 { n - 1 } else { m.item_on - 1 };
                    self.m_snd(SFX_PSTOP);
                    if items[self.ui.menu.item_on].status != -1 { break; }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                let i = self.ui.menu.item_on;
                if items[i].status == 2 {
                    self.m_snd(SFX_STNMOV);
                    self.m_slider(cur, i, if ch == KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let i = self.ui.menu.item_on;
                if items[i].status > 0 {
                    self.ui.menu.last_on[cur as usize] = i;
                    if items[i].status == 2 {
                        self.m_slider(cur, i, 1);
                        self.m_snd(SFX_STNMOV);
                    } else {
                        self.m_choose(cur, i);
                        self.m_snd(SFX_PISTOL);
                    }
                }
                true
            }
            KEY_ESCAPE => {
                self.ui.menu.last_on[cur as usize] = self.ui.menu.item_on;
                self.m_clear_menus();
                self.m_snd(SFX_SWTCHX);
                true
            }
            KEY_BACKSPACE => {
                self.ui.menu.last_on[cur as usize] = self.ui.menu.item_on;
                if let Some(p) = self.m_prev(cur) {
                    self.m_setup_next_menu(p);
                    self.m_snd(SFX_SWTCHN);
                }
                true
            }
            _ => {
                let on = self.ui.menu.item_on;
                let found = (on + 1..n).chain(0..=on).find(|&i| items[i].key != 0 && items[i].key as i32 == ch);
                match found {
                    Some(i) => {
                        self.ui.menu.item_on = i;
                        self.m_snd(SFX_PSTOP);
                        true
                    }
                    None => false,
                }
            }
        }
    }

    // ---------------- drawing ----------------

    /// Width of a text by chapter 10 §0.3.
    pub fn m_string_width(&self, s: &str) -> i32 {
        let mut w = 0;
        for b in s.bytes() {
            let c = b.to_ascii_uppercase() as i32 - 33;
            match self.ui.menu.font.get(c as usize) {
                Some(Some((_, fw))) if c >= 0 => w += fw,
                _ => w += 4,
            }
        }
        w
    }

    /// Menu text (§4.1).
    pub fn m_write_text(&mut self, x: i32, y: i32, s: &str) {
        let (mut cx, mut cy) = (x, y);
        for b in s.bytes() {
            if b == b'\n' {
                cx = x;
                cy += 12;
                continue;
            }
            let c = b.to_ascii_uppercase() as i32 - 33;
            if !(0..63).contains(&c) {
                cx += 4;
                continue;
            }
            let Some((lump, w)) = self.ui.menu.font[c as usize] else {
                crate::wad::fatal(&format!("W_GetNumForName: STCFN{:03} not found!", c + 33));
            };
            if cx + w > 320 { break; }
            self.draw_patch_lump(cx, cy, lump, false);
            cx += w;
        }
    }

    fn m_draw_thermo(&mut self, x: i32, y: i32, width: i32, dot: i32) {
        let mut xx = x;
        self.draw_patch_name(xx, y, "M_THERML");
        xx += 8;
        for _ in 0..width {
            self.draw_patch_name(xx, y, "M_THERMM");
            xx += 8;
        }
        self.draw_patch_name(xx, y, "M_THERMR");
        self.draw_patch_name(x + 8 + dot * 8, y, "M_THERMO");
    }

    fn m_draw_save_load(&mut self, title: &str) {
        self.draw_patch_name(72, 28, title);
        for i in 0..6 {
            let y = 54 + 16 * i as i32;
            self.draw_patch_name(72, y + 7, "M_LSLEFT");
            for k in 0..24 { self.draw_patch_name(80 + 8 * k, y + 7, "M_LSCNTR"); }
            self.draw_patch_name(272, y + 7, "M_LSRGHT");
            let s = self.ui.menu.save_strings[i].clone();
            self.m_write_text(80, y, &s);
        }
    }

    pub fn m_drawer(&mut self) {
        self.ui.menu.inhelpscreens = false;
        if let Some(msg) = &self.ui.menu.message {
            let text = msg.text.clone();
            let fh = self.ui.menu.font_height;
            let nlines = 1 + text.bytes().filter(|&b| b == b'\n').count() as i32;
            let mut y = 100 - nlines * fh / 2;
            let mut lines: Vec<&str> = text.split('\n').collect();
            if text.ends_with('\n') || text.is_empty() { lines.pop(); }
            for line in lines {
                let x = 160 - self.m_string_width(line) / 2;
                self.m_write_text(x, y, line);
                y += fh;
            }
            return;
        }
        if !self.menuactive { return; }
        let cur = self.ui.menu.current;
        match cur {
            MenuId::Main => self.draw_patch_name(94, 2, "M_DOOM"),
            MenuId::Episode => self.draw_patch_name(54, 38, "M_EPISOD"),
            MenuId::NewGame => {
                self.draw_patch_name(96, 14, "M_NEWG");
                self.draw_patch_name(54, 38, "M_SKILL");
            }
            MenuId::Options => {
                self.draw_patch_name(108, 15, "M_OPTTTL");
                let c = &self.input.cfg;
                let (det, msgs, sens, blocks) = (c.detaillevel, c.show_messages, c.mouse_sensitivity, c.screenblocks);
                self.draw_patch_name(60 + 175, 37 + 16 * 2, if det == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                self.draw_patch_name(60 + 120, 37 + 16, if msgs == 0 { "M_MSGOFF" } else { "M_MSGON" });
                self.m_draw_thermo(60, 37 + 16 * 6, 10, sens);
                self.m_draw_thermo(60, 37 + 16 * 4, 9, blocks - 3);
            }
            MenuId::ReadThis1 => {
                self.ui.menu.inhelpscreens = true;
                self.draw_patch_name(0, 0, if self.gamemode == GameMode::Commercial { "HELP" } else { "HELP2" });
            }
            MenuId::ReadThis2 => {
                self.ui.menu.inhelpscreens = true;
                self.draw_patch_name(0, 0, if self.gamemode == GameMode::Commercial { "HELP" } else { "HELP1" });
            }
            MenuId::Sound => {
                self.draw_patch_name(60, 38, "M_SVOL");
                let (s, m) = (self.snd.sfx_volume, self.snd.music_volume);
                self.m_draw_thermo(80, 64 + 16, 16, s);
                self.m_draw_thermo(80, 64 + 16 * 3, 16, m);
            }
            MenuId::Load => self.m_draw_save_load("M_LOADG"),
            MenuId::Save => {
                self.m_draw_save_load("M_SAVEG");
                if self.ui.menu.save_string_enter {
                    let slot = self.ui.menu.save_slot;
                    let w = self.m_string_width(&self.ui.menu.save_strings[slot]);
                    self.m_write_text(80 + w, 54 + 16 * slot as i32, "_");
                }
            }
        }
        let (x, y) = self.m_pos(cur);
        let items = self.m_items(cur);
        for (i, item) in items.iter().enumerate() {
            if item.name.is_empty() { continue; }
            if let Some(l) = self.wad.check_num(item.name) {
                self.draw_patch_lump(x, y + 16 * i as i32, l, false);
            }
        }
        let skull = if self.ui.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        let item_on = self.ui.menu.item_on as i32;
        self.draw_patch_name(x - 32, y - 5 + item_on * 16, skull);
    }
}
