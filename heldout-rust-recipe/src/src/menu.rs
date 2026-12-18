//! Menus, notes and questions (10 §4).
use crate::app::Event;
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::input::*;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum MenuId { #[default] Main, Episode, Skill, Options, Sound, Load, Save, Help1, Help2 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ask { None, Nightmare, EndGame, Quit, QuickSave, QuickLoad }

#[derive(Clone, Debug)]
pub struct MenuData {
    pub inhelp: bool,
    pub current: MenuId,
    pub last_on: [usize; 9],
    pub item_on: usize,
    pub skull_counter: i32,
    pub which_skull: usize,
    pub message: Option<(String, Ask)>,
    pub message_needs_input: bool,
    pub entering: bool,
    pub save_slot: usize,
    pub save_old: String,
    pub strings: [String; 6],
    pub quicksave: i32,
    pub epi: i32,
    pub help_by_f1: bool,
    pub mousewait: i32,
    pub mousex: i32,
    pub mousey: i32,
    pub screensize: i32,
    pub detail: i32,
    pub quit_pending: bool,
}

impl Default for MenuData {
    fn default() -> Self {
        MenuData {
            inhelp: false, current: MenuId::Main, last_on: [0, 0, 2, 0, 0, 0, 0, 0, 0], item_on: 0, skull_counter: 10, which_skull: 0,
            message: None, message_needs_input: false, entering: false, save_slot: 0, save_old: String::new(),
            strings: Default::default(), quicksave: -1, epi: 0, help_by_f1: false, mousewait: 0, mousex: 0, mousey: 0,
            screensize: 6, detail: 0, quit_pending: false,
        }
    }
}

struct Item { status: i32, name: &'static str, letter: u8 }
const fn it(status: i32, name: &'static str, letter: u8) -> Item { Item { status, name, letter } }

fn menu_index(m: MenuId) -> usize { m as usize }

impl Game {
    fn menu_items(&self, m: MenuId) -> Vec<Item> {
        match m {
            MenuId::Main => {
                let mut v = vec![it(1, "M_NGAME", b'n'), it(1, "M_OPTION", b'o'), it(1, "M_LOADG", b'l'), it(1, "M_SAVEG", b's')];
                if self.mode != GameMode::Commercial { v.push(it(1, "M_RDTHIS", b'r')); }
                v.push(it(1, "M_QUITG", b'q'));
                v
            }
            MenuId::Episode => {
                let mut v = vec![it(1, "M_EPI1", b'k'), it(1, "M_EPI2", b't'), it(1, "M_EPI3", b'i')];
                if self.version >= GameVersion::Ultimate { v.push(it(1, "M_EPI4", b't')); }
                v
            }
            MenuId::Skill => vec![it(1, "M_JKILL", b'i'), it(1, "M_ROUGH", b'h'), it(1, "M_HURT", b'h'), it(1, "M_ULTRA", b'u'), it(1, "M_NMARE", b'n')],
            MenuId::Options => vec![
                it(1, "M_ENDGAM", b'e'), it(1, "M_MESSG", b'm'), it(1, "M_DETAIL", b'g'), it(2, "M_SCRNSZ", b's'), it(-1, "", 0),
                it(2, "M_MSENS", b'm'), it(-1, "", 0), it(1, "M_SVOL", b's'),
            ],
            MenuId::Sound => vec![it(2, "M_SFXVOL", b's'), it(-1, "", 0), it(2, "M_MUSVOL", b'm'), it(-1, "", 0)],
            MenuId::Load | MenuId::Save => (0..6).map(|i| it(1, "", b'1' + i as u8)).collect(),
            MenuId::Help1 | MenuId::Help2 => vec![it(1, "", 0)],
        }
    }

    fn menu_pos(&self, m: MenuId) -> (i32, i32) {
        match m {
            MenuId::Main => (97, if self.mode == GameMode::Commercial { 72 } else { 64 }),
            MenuId::Episode | MenuId::Skill => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::Sound => (80, 64),
            MenuId::Load | MenuId::Save => (80, 54),
            MenuId::Help1 => {
                if self.mode != GameMode::Commercial && self.version < GameVersion::Ultimate { (280, 185) } else if self.mode == GameMode::Commercial && !(self.version >= GameVersion::Final && self.ui.menu.help_by_f1) { (330, 165) } else { (330, 175) }
            }
            MenuId::Help2 => (330, 175),
        }
    }

    fn menu_prev(&self, m: MenuId) -> Option<MenuId> {
        match m {
            MenuId::Main => None,
            MenuId::Episode => Some(MenuId::Main),
            MenuId::Skill => Some(if self.mode == GameMode::Commercial { MenuId::Main } else { MenuId::Episode }),
            MenuId::Options | MenuId::Load | MenuId::Save => Some(MenuId::Main),
            MenuId::Sound => Some(MenuId::Options),
            MenuId::Help1 => if self.ui.menu.help_by_f1 && self.version >= GameVersion::Ultimate { None } else { Some(MenuId::Main) },
            MenuId::Help2 => Some(MenuId::Help1),
        }
    }

    fn menu_sound(&mut self, sfx: i32) { self.start_sound(SoundOrigin::None, sfx); }

    fn set_menu(&mut self, m: MenuId) {
        self.ui.menu.current = m;
        self.ui.menu.item_on = self.ui.menu.last_on[menu_index(m)];
        self.ui.menu.inhelp = matches!(m, MenuId::Help1 | MenuId::Help2);
    }

    pub fn m_start_control_panel(&mut self) {
        if self.menuactive { return; }
        self.menuactive = true;
        self.ui.menu.help_by_f1 = false;
        self.set_menu(MenuId::Main);
    }

    pub fn m_clear_menus(&mut self) {
        self.menuactive = false;
        self.ui.menu.inhelp = false;
    }

    fn start_message(&mut self, text: String, ask: Ask, needs_input: bool) {
        self.ui.menu.message = Some((text, ask));
        self.ui.menu.message_needs_input = needs_input;
        self.menuactive = true;
    }

    pub fn m_ticker(&mut self) {
        self.ui.menu.skull_counter -= 1;
        if self.ui.menu.skull_counter <= 0 {
            self.ui.menu.which_skull ^= 1;
            self.ui.menu.skull_counter = 8;
        }
        if self.ui.menu.mousewait > 0 { self.ui.menu.mousewait -= 1; }
    }

    fn read_save_strings(&mut self) {
        for i in 0..6 {
            let p = self.save_path(i as i32);
            self.ui.menu.strings[i] = match std::fs::read(&p) {
                Ok(d) if d.len() >= 24 => String::from_utf8_lossy(&d[..24]).trim_end_matches('\0').split('\0').next().unwrap_or("").to_string(),
                _ => self.txt(T_EMPTY_SLOT),
            };
        }
    }

    fn slot_loadable(&self, i: usize) -> bool {
        matches!(std::fs::read(self.save_path(i as i32)), Ok(d) if d.len() >= 24)
    }

    // ---------------------------------------------------------- items
    fn choose_item(&mut self, m: MenuId, i: usize, slider_dir: i32) {
        match (m, i) {
            (MenuId::Main, _) => {
                let name = self.menu_items(m)[i].name;
                match name {
                    "M_NGAME" => self.m_new_game(),
                    "M_OPTION" => self.set_menu(MenuId::Options),
                    "M_LOADG" => self.m_load_game(),
                    "M_SAVEG" => self.m_save_game(),
                    "M_RDTHIS" => { self.ui.menu.help_by_f1 = false; self.set_menu(MenuId::Help1); }
                    _ => self.m_quit(),
                }
            }
            (MenuId::Episode, _) => {
                if self.mode == GameMode::Shareware && i > 0 {
                    self.start_message(self.txt(T_NOTE_SHAREWARE), Ask::None, false);
                    self.set_menu(MenuId::Help1);
                    return;
                }
                self.ui.menu.epi = i as i32;
                self.set_menu(MenuId::Skill);
            }
            (MenuId::Skill, _) => {
                if i == 4 {
                    self.start_message(self.txt(T_ASK_NIGHTMARE), Ask::Nightmare, true);
                    return;
                }
                let e = if self.mode == GameMode::Commercial { 1 } else { self.ui.menu.epi + 1 };
                self.defered_init_new(i as i32, e, 1);
                self.m_clear_menus();
            }
            (MenuId::Options, 0) => self.m_end_game(),
            (MenuId::Options, 1) => self.m_change_messages(),
            (MenuId::Options, 2) => self.m_change_detail(),
            (MenuId::Options, 3) => {
                let s = self.ui.menu.screensize;
                let ns = (s + slider_dir).clamp(0, 8);
                if ns != s || true {
                    self.ui.menu.screensize = ns;
                    let d = self.ui.menu.detail;
                    if ns != s { self.r_set_view_size(ns + 3, d); } else { self.r_set_view_size(ns + 3, d); }
                    self.platform.screenblocks = ns + 3;
                }
            }
            (MenuId::Options, 5) => self.platform.mouse_sensitivity = (self.platform.mouse_sensitivity + slider_dir).clamp(0, 9),
            (MenuId::Options, 7) => self.set_menu(MenuId::Sound),
            (MenuId::Sound, 0) => self.sound.sfx_volume = (self.sound.sfx_volume + slider_dir).clamp(0, 15),
            (MenuId::Sound, 2) => self.sound.music_volume = (self.sound.music_volume + slider_dir).clamp(0, 15),
            (MenuId::Load, _) => {
                self.loadgame_slot = i as i32;
                self.gameaction = GameAction::LoadGame;
                self.m_clear_menus();
            }
            (MenuId::Save, _) => {
                self.ui.menu.entering = true;
                self.ui.menu.save_slot = i;
                self.ui.menu.save_old = self.ui.menu.strings[i].clone();
                if self.ui.menu.strings[i] == self.txt(T_EMPTY_SLOT) { self.ui.menu.strings[i].clear(); }
            }
            (MenuId::Help1, _) => {
                let two = self.mode != GameMode::Commercial && self.version < GameVersion::Ultimate;
                if two { self.set_menu(MenuId::Help2); } else { self.set_menu(MenuId::Main); }
            }
            (MenuId::Help2, _) => self.set_menu(MenuId::Main),
            _ => {}
        }
    }

    fn m_new_game(&mut self) {
        if self.opts.netgame && !self.demoplayback {
            self.start_message(self.txt(T_NOTE_NEW_GAME_IN_NETWORK_GAME), Ask::None, false);
            return;
        }
        if self.mode == GameMode::Commercial { self.set_menu(MenuId::Skill); } else { self.set_menu(MenuId::Episode); }
    }

    fn m_load_game(&mut self) {
        if self.opts.netgame {
            self.start_message(self.txt(T_NOTE_LOAD_IN_NETWORK_GAME), Ask::None, false);
            return;
        }
        self.set_menu(MenuId::Load);
        self.read_save_strings();
    }

    fn m_save_game(&mut self) {
        if !self.usergame {
            self.start_message(self.txt(T_NOTE_SAVE_WITHOUT_GAME), Ask::None, false);
            return;
        }
        if self.gamestate != GameState::Level { return; }
        self.set_menu(MenuId::Save);
        self.read_save_strings();
    }

    fn m_end_game(&mut self) {
        if !self.usergame {
            self.menu_sound(SFX_OOF);
            return;
        }
        if self.opts.netgame {
            self.start_message(self.txt(T_NOTE_END_NETWORK_GAME), Ask::None, false);
            return;
        }
        self.start_message(self.txt(T_ASK_END_GAME), Ask::EndGame, true);
    }

    pub fn close_window_request(&mut self) {
        self.ui.menu.entering = false;
        self.m_quit();
    }

    fn m_quit(&mut self) {
        let d2 = self.mode == GameMode::Commercial;
        let base = if d2 { T_QUIT_DOOM_II_0 } else { T_QUIT_DOOM_I_0 };
        let t = format!("{}\n\n{}", self.txt(base + (self.gametic % 8) as usize), self.txt(T_QUIT_ENDING));
        self.start_message(t, Ask::Quit, true);
    }

    fn m_change_messages(&mut self) {
        self.ui.hu.show_messages = !self.ui.hu.show_messages;
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.txt(if self.ui.hu.show_messages { T_MESSAGES_ON } else { T_MESSAGES_OFF }));
        self.ui.hu.dontfuckwithme = true;
    }

    fn m_change_detail(&mut self) {
        self.ui.menu.detail ^= 1;
        let (s, d) = (self.ui.menu.screensize, self.ui.menu.detail);
        self.r_set_view_size(s + 3, d);
        self.platform.detaillevel = d;
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.txt(if d == 0 { T_HIGH_DETAIL } else { T_LOW_DETAIL }));
    }

    fn m_quick_save(&mut self) {
        if !self.usergame {
            self.menu_sound(SFX_OOF);
            return;
        }
        if self.gamestate != GameState::Level { return; }
        if self.ui.menu.quicksave < 0 {
            self.m_start_control_panel();
            self.read_save_strings();
            self.set_menu(MenuId::Save);
            self.ui.menu.quicksave = -2;
            return;
        }
        let d = self.ui.menu.strings[self.ui.menu.quicksave as usize].clone();
        let t = self.txt(T_ASK_QUICKSAVE).replacen("%s", &d, 1);
        self.start_message(t, Ask::QuickSave, true);
    }

    fn m_quick_load(&mut self) {
        if self.opts.netgame {
            self.start_message(self.txt(T_NOTE_QUICKLOAD_IN_NETWORK_GAME), Ask::None, false);
            return;
        }
        if self.ui.menu.quicksave < 0 {
            self.start_message(self.txt(T_NOTE_NO_QUICKSAVE_SLOT), Ask::None, false);
            return;
        }
        let d = self.ui.menu.strings[self.ui.menu.quicksave as usize].clone();
        let t = self.txt(T_ASK_QUICKLOAD).replacen("%s", &d, 1);
        self.start_message(t, Ask::QuickLoad, true);
    }

    fn m_do_save(&mut self, slot: usize) {
        self.savegameslot = slot as i32;
        self.savedescription = self.ui.menu.strings[slot].clone();
        self.sendsave = true;
        self.m_clear_menus();
        if self.ui.menu.quicksave == -2 { self.ui.menu.quicksave = slot as i32; }
    }

    fn answer(&mut self, ask: Ask, yes: bool) {
        if !yes { return; }
        match ask {
            Ask::Nightmare => {
                let e = if self.mode == GameMode::Commercial { 1 } else { self.ui.menu.epi + 1 };
                self.defered_init_new(4, e, 1);
            }
            Ask::EndGame => {
                self.ui.menu.last_on[menu_index(self.ui.menu.current)] = self.ui.menu.item_on;
                self.m_clear_menus();
                self.start_title();
            }
            Ask::Quit => {
                if !self.opts.netgame {
                    const D1: [i32; 8] = [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK];
                    const D2: [i32; 8] = [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK];
                    let i = ((self.gametic >> 2) & 7) as usize;
                    let s = if self.mode == GameMode::Commercial { D2[i] } else { D1[i] };
                    self.menu_sound(s);
                    self.ui.menu.quit_pending = true;
                    return;
                }
                crate::finish("", 0);
            }
            Ask::QuickSave => {
                let s = self.ui.menu.quicksave as usize;
                self.m_do_save(s);
                self.menu_sound(SFX_SWTCHX);
            }
            Ask::QuickLoad => {
                self.loadgame_slot = self.ui.menu.quicksave;
                self.gameaction = GameAction::LoadGame;
                self.m_clear_menus();
                self.menu_sound(SFX_SWTCHX);
            }
            Ask::None => {}
        }
    }

    // ---------------------------------------------------------- input
    pub fn m_responder(&mut self, ev: Event) -> bool {
        let sc = match ev {
            Event::KeyDown(sc) => sc,
            Event::Mouse { buttons, dx, dy } => {
                if !self.menuactive || self.ui.menu.mousewait > 0 { return false; }
                let mut key = None;
                self.ui.menu.mousey += dy;
                if self.ui.menu.mousey > 30 { key = Some(SC_UP); self.ui.menu.mousewait = 5; self.ui.menu.mousey = 0; }
                else if self.ui.menu.mousey < -30 { key = Some(SC_DOWN); self.ui.menu.mousewait = 5; self.ui.menu.mousey = 0; }
                self.ui.menu.mousex += dx;
                if self.ui.menu.mousex > 30 { key = Some(SC_RIGHT); self.ui.menu.mousewait = 5; self.ui.menu.mousex = 0; }
                else if self.ui.menu.mousex < -30 { key = Some(SC_LEFT); self.ui.menu.mousewait = 5; self.ui.menu.mousex = 0; }
                if buttons[0] { key = Some(SC_ENTER); self.ui.menu.mousewait = 15; }
                if buttons[1] { key = Some(SC_BACKSPACE); self.ui.menu.mousewait = 15; }
                match key { Some(k) => k, None => return false }
            }
            _ => return false,
        };
        let ch = scan_to_ascii(sc);
        // typing a description
        if self.ui.menu.entering {
            let slot = self.ui.menu.save_slot;
            match sc {
                SC_BACKSPACE => { self.ui.menu.strings[slot].pop(); }
                SC_ESC => {
                    self.ui.menu.entering = false;
                    self.ui.menu.strings[slot] = self.ui.menu.save_old.clone();
                }
                SC_ENTER => {
                    self.ui.menu.entering = false;
                    if !self.ui.menu.strings[slot].is_empty() { self.m_do_save(slot); }
                }
                _ => {
                    let c = ch.to_ascii_uppercase();
                    if c >= b' ' && c <= b'_' && self.ui.menu.strings[slot].len() < 23 {
                        let w = self.m_string_width(&self.ui.menu.strings[slot].clone());
                        if w < 176 { self.ui.menu.strings[slot].push(c as char); }
                    }
                }
            }
            return true;
        }
        // notes and questions
        if let Some((_, ask)) = self.ui.menu.message.clone() {
            if self.ui.menu.message_needs_input {
                if !(ch == b'y' || ch == b'n' || ch == b' ' || sc == SC_ESC) { return false; }
            }
            self.ui.menu.message = None;
            self.answer(ask, ch == b'y');
            self.m_clear_menus();
            if self.ui.menu.quit_pending { return true; }
            self.menu_sound(SFX_SWTCHX);
            return true;
        }
        if self.opts.devparm && sc == 59 {
            self.gameaction = GameAction::Screenshot;
            return true;
        }
        if !self.menuactive {
            match sc {
                SC_MINUS | SC_EQUALS => {
                    if self.automapactive { return false; }
                    let s = self.ui.menu.screensize;
                    let ns = if sc == SC_MINUS { (s - 1).max(0) } else { (s + 1).min(8) };
                    self.ui.menu.screensize = ns;
                    self.platform.screenblocks = ns + 3;
                    let d = self.ui.menu.detail;
                    self.r_set_view_size(ns + 3, d);
                    self.menu_sound(SFX_STNMOV);
                    return true;
                }
                59 => {
                    self.m_start_control_panel();
                    self.ui.menu.help_by_f1 = true;
                    self.set_menu(MenuId::Help1);
                    self.ui.menu.item_on = 0;
                    self.menu_sound(SFX_SWTCHN);
                    return true;
                }
                60 => { self.m_start_control_panel(); self.menu_sound(SFX_SWTCHN); self.m_save_game(); return true; }
                61 => { self.m_start_control_panel(); self.menu_sound(SFX_SWTCHN); self.m_load_game(); return true; }
                62 => {
                    self.m_start_control_panel();
                    self.set_menu(MenuId::Sound);
                    self.ui.menu.item_on = 0;
                    self.menu_sound(SFX_SWTCHN);
                    return true;
                }
                63 => { self.m_change_detail(); self.menu_sound(SFX_SWTCHN); return true; }
                64 => { self.menu_sound(SFX_SWTCHN); self.m_quick_save(); return true; }
                65 => { self.menu_sound(SFX_SWTCHN); self.m_end_game(); return true; }
                66 => { self.m_change_messages(); self.menu_sound(SFX_SWTCHN); return true; }
                67 => { self.menu_sound(SFX_SWTCHN); self.m_quick_load(); return true; }
                68 => { self.menu_sound(SFX_SWTCHN); self.m_quit(); return true; }
                87 => {
                    self.platform.usegamma = (self.platform.usegamma + 1) % 5;
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(self.txt(T_GAMMA_0 + self.platform.usegamma as usize));
                    self.ui.palette_reset = true;
                    return true;
                }
                SC_ESC => {
                    self.m_start_control_panel();
                    self.menu_sound(SFX_SWTCHN);
                    return true;
                }
                _ => return false,
            }
        }
        // keys in a menu
        let m = self.ui.menu.current;
        let items = self.menu_items(m);
        let n = items.len();
        let cur = self.ui.menu.item_on.min(n - 1);
        match sc {
            SC_DOWN | SC_UP => {
                let mut i = cur;
                loop {
                    i = if sc == SC_DOWN { (i + 1) % n } else { (i + n - 1) % n };
                    self.menu_sound(SFX_PSTOP);
                    if items[i].status != -1 { break; }
                }
                self.ui.menu.item_on = i;
                true
            }
            SC_LEFT | SC_RIGHT => {
                if items[cur].status == 2 {
                    self.menu_sound(SFX_STNMOV);
                    self.choose_item(m, cur, if sc == SC_LEFT { -1 } else { 1 });
                }
                true
            }
            SC_ENTER => {
                self.ui.menu.last_on[menu_index(m)] = cur;
                if items[cur].status == 2 {
                    self.choose_item(m, cur, 1);
                    self.menu_sound(SFX_STNMOV);
                } else if items[cur].status == 1 {
                    if m == MenuId::Load && !self.slot_loadable(cur) { return true; }
                    self.choose_item(m, cur, 0);
                    self.menu_sound(SFX_PISTOL);
                }
                true
            }
            SC_ESC => {
                self.ui.menu.last_on[menu_index(m)] = cur;
                self.m_clear_menus();
                self.menu_sound(SFX_SWTCHX);
                true
            }
            SC_BACKSPACE => {
                self.ui.menu.last_on[menu_index(m)] = cur;
                if let Some(p) = self.menu_prev(m) {
                    self.set_menu(p);
                    self.menu_sound(SFX_SWTCHN);
                }
                true
            }
            _ => {
                if ch == 0 { return false; }
                for k in (cur + 1..n).chain(0..=cur) {
                    if items[k].letter == ch {
                        self.ui.menu.item_on = k;
                        self.menu_sound(SFX_PSTOP);
                        return true;
                    }
                }
                false
            }
        }
    }

    // ---------------------------------------------------------- drawing
    pub fn m_string_width(&self, s: &str) -> i32 {
        let mut w = 0;
        for ch in s.chars() {
            let c = ch.to_ascii_uppercase() as i32 - 33;
            if c < 0 || c >= 63 { w += 4; } else { w += self.patch_info_name(&format!("STCFN{:03}", c + 33)).width; }
        }
        w
    }

    fn m_write_text(&mut self, x0: i32, y0: i32, s: &str) {
        let (mut x, mut y) = (x0, y0);
        for ch in s.chars() {
            if ch == '\n' { x = x0; y += 12; continue; }
            let c = ch.to_ascii_uppercase() as i32 - 33;
            if c < 0 || c >= 63 { x += 4; continue; }
            let name = format!("STCFN{:03}", c + 33);
            let w = self.patch_info_name(&name).width;
            if x + w > 320 { break; }
            self.draw_patch(x, y, &name);
            x += w;
        }
    }

    fn m_draw_slider(&mut self, x: i32, y: i32, n: i32, v: i32) {
        self.draw_patch(x, y, "M_THERML");
        for k in 0..n { self.draw_patch(x + 8 + 8 * k, y, "M_THERMM"); }
        self.draw_patch(x + 8 + 8 * n, y, "M_THERMR");
        self.draw_patch(x + 8 + 8 * v, y, "M_THERMO");
    }

    pub fn m_drawer(&mut self) {
        if let Some((text, _)) = self.ui.menu.message.clone() {
            let lines: Vec<&str> = text.split('\n').collect();
            let fh = self.font_height();
            let mut y = 100 - (lines.len() as i32 * fh) / 2;
            for l in lines {
                let w = self.m_string_width(l);
                self.m_write_text(160 - w / 2, y, l);
                y += fh;
            }
            return;
        }
        if !self.menuactive { return; }
        let m = self.ui.menu.current;
        let (x, y) = self.menu_pos(m);
        match m {
            MenuId::Main => self.draw_patch(94, 2, "M_DOOM"),
            MenuId::Episode => self.draw_patch(54, 38, "M_EPISOD"),
            MenuId::Skill => { self.draw_patch(96, 14, "M_NEWG"); self.draw_patch(54, 38, "M_SKILL"); }
            MenuId::Options => {
                self.draw_patch(108, 15, "M_OPTTTL");
                let d = if self.ui.menu.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" };
                self.draw_patch(235, 69, d);
                let mm = if self.ui.hu.show_messages { "M_MSGON" } else { "M_MSGOFF" };
                self.draw_patch(180, 53, mm);
                let s = self.ui.menu.screensize;
                self.m_draw_slider(60, 101, 9, s);
                let ms = self.platform.mouse_sensitivity;
                self.m_draw_slider(60, 133, 10, ms);
            }
            MenuId::Sound => {
                self.draw_patch(60, 38, "M_SVOL");
                let (a, b) = (self.sound.sfx_volume, self.sound.music_volume);
                self.m_draw_slider(80, 80, 16, a);
                self.m_draw_slider(80, 112, 16, b);
            }
            MenuId::Load | MenuId::Save => {
                self.draw_patch(72, 28, if m == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let yy = 54 + 16 * i as i32;
                    self.draw_patch(72, yy + 7, "M_LSLEFT");
                    for k in 0..24 { self.draw_patch(80 + 8 * k, yy + 7, "M_LSCNTR"); }
                    self.draw_patch(272, yy + 7, "M_LSRGHT");
                    let s = self.ui.menu.strings[i].clone();
                    self.m_write_text(80, yy, &s);
                }
                if self.ui.menu.entering {
                    let i = self.ui.menu.save_slot;
                    let s = self.ui.menu.strings[i].clone();
                    let w = self.m_string_width(&s);
                    self.m_write_text(80 + w, 54 + 16 * i as i32, "_");
                }
            }
            MenuId::Help1 => {
                let name = if self.mode == GameMode::Commercial { "HELP" } else if self.version < GameVersion::Ultimate { "HELP2" } else { "HELP1" };
                self.draw_patch(0, 0, name);
            }
            MenuId::Help2 => self.draw_patch(0, 0, "HELP1"),
        }
        let items = self.menu_items(m);
        for (i, item) in items.iter().enumerate() {
            if !item.name.is_empty() && self.wad.check_num(item.name).is_some() {
                self.draw_patch(x, y + 16 * i as i32, item.name);
            }
        }
        let skull = if self.ui.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        let io = self.ui.menu.item_on as i32;
        self.draw_patch(x - 32, y - 5 + 16 * io, skull);
    }
}
