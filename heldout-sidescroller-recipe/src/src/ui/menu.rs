//! Menus, notes, questions and function keys (chapter 10 §4).
use super::draw::*;
use super::keys::*;
use super::Event;
use crate::data::sound_num;
use crate::game::*;
use crate::render::Frame;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MenuId { #[default] Main, Episode, Skill, Options, Sound, Load, Save, Read }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Q { Note, Nightmare, EndGame, Quit, QuickSave, QuickLoad }

#[derive(Clone, Copy)]
struct Item { kind: i32, pic: &'static str, key: u8 }
const fn it(kind: i32, pic: &'static str, key: u8) -> Item { Item { kind, pic, key } }

pub struct MenuState {
    pub current: MenuId,
    pub item_on: usize,
    pub last_on: [usize; 8],
    pub skull_counter: i32,
    pub which_skull: usize,
    pub msg: Option<(String, Q)>,
    pub msg_last_active: bool,
    pub save_enter: bool,
    pub save_slot: usize,
    pub save_old: String,
    pub slots: [String; 6],
    pub slot_ok: [bool; 6],
    pub quicksave_slot: i32,
    pub epi: i32,
    pub read_by_f1: bool,
    pub clock: i32,
    pub mouse_wait: i32,
    pub mouse_acc: (i32, i32),
    pub last_buttons: i32,
}

impl Default for MenuState {
    fn default() -> Self {
        let mut last_on = [0; 8];
        last_on[MenuId::Skill as usize] = 2;
        MenuState {
            current: MenuId::Main, item_on: 0, last_on, skull_counter: 10, which_skull: 0, msg: None, msg_last_active: false,
            save_enter: false, save_slot: 0, save_old: String::new(), slots: Default::default(), slot_ok: [false; 6],
            quicksave_slot: -1, epi: 0, read_by_f1: false, clock: 0, mouse_wait: 0, mouse_acc: (0, 0), last_buttons: 0,
        }
    }
}

const EMPTY_SLOT: &str = "empty slot";

impl Game {
    fn menu_items(&self, id: MenuId) -> Vec<Item> {
        match id {
            MenuId::Main => {
                let mut v = vec![it(1, "M_NGAME", b'n'), it(1, "M_OPTION", b'o'), it(1, "M_LOADG", b'l'), it(1, "M_SAVEG", b's')];
                if self.mode != Mode::Commercial { v.push(it(1, "M_RDTHIS", b'r')); }
                v.push(it(1, "M_QUITG", b'q'));
                v
            }
            MenuId::Episode => {
                let mut v = vec![it(1, "M_EPI1", b'k'), it(1, "M_EPI2", b't'), it(1, "M_EPI3", b'i')];
                if self.version == Version::Ultimate { v.push(it(1, "M_EPI4", b't')); }
                v
            }
            MenuId::Skill => vec![it(1, "M_JKILL", b'i'), it(1, "M_ROUGH", b'h'), it(1, "M_HURT", b'h'), it(1, "M_ULTRA", b'u'), it(1, "M_NMARE", b'n')],
            MenuId::Options => vec![it(1, "M_ENDGAM", b'e'), it(1, "M_MESSG", b'm'), it(1, "M_DETAIL", b'g'), it(2, "M_SCRNSZ", b's'),
                it(-1, "", 0), it(2, "M_MSENS", b'm'), it(-1, "", 0), it(1, "M_SVOL", b's')],
            MenuId::Sound => vec![it(2, "M_SFXVOL", b's'), it(-1, "", 0), it(2, "M_MUSVOL", b'm'), it(-1, "", 0)],
            MenuId::Load => (0..6).map(|i| it(if self.ui.menu.slot_ok[i] { 1 } else { 0 }, "", b'1' + i as u8)).collect(),
            MenuId::Save => (0..6).map(|i| it(1, "", b'1' + i as u8)).collect(),
            MenuId::Read => vec![it(1, "", 0)],
        }
    }
    fn menu_pos(&self, id: MenuId) -> (i32, i32) {
        match id {
            MenuId::Main => (97, if self.mode == Mode::Commercial { 72 } else { 64 }),
            MenuId::Episode | MenuId::Skill => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::Sound => (80, 64),
            MenuId::Load | MenuId::Save => (80, 54),
            MenuId::Read => (330, if self.mode == Mode::Commercial { 165 } else { 175 }),
        }
    }
    fn menu_prev(&self, id: MenuId) -> Option<MenuId> {
        match id {
            MenuId::Main => None,
            MenuId::Episode | MenuId::Options | MenuId::Load | MenuId::Save => Some(MenuId::Main),
            MenuId::Skill => Some(if self.mode == Mode::Commercial { MenuId::Main } else { MenuId::Episode }),
            MenuId::Sound => Some(MenuId::Options),
            MenuId::Read => if self.ui.menu.read_by_f1 && self.version == Version::Ultimate { None } else { Some(MenuId::Main) },
        }
    }

    fn snd(&mut self, name: &str) { self.start_sound(None, sound_num(name)); }

    pub fn menu_start_control_panel(&mut self) {
        if self.ui.menu_active { return; }
        self.ui.menu_active = true;
        self.ui.menu.current = MenuId::Main;
        self.ui.menu.item_on = self.ui.menu.last_on[MenuId::Main as usize];
    }
    fn setup_next_menu(&mut self, id: MenuId) {
        self.ui.menu.current = id;
        self.ui.menu.item_on = self.ui.menu.last_on[id as usize];
    }
    pub fn clear_menus(&mut self) { self.ui.menu_active = false; }

    fn start_message(&mut self, text: String, q: Q) {
        self.ui.menu.msg_last_active = self.ui.menu_active;
        self.ui.menu.msg = Some((text, q));
        self.ui.menu_active = true;
    }

    fn read_save_strings(&mut self) {
        for i in 0..6 {
            match std::fs::read(self.save_path(i as i32)) {
                Ok(d) => {
                    let n = d.len().min(24);
                    self.ui.menu.slots[i] = d[..n].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
                    self.ui.menu.slot_ok[i] = d.len() >= 24;
                }
                Err(_) => { self.ui.menu.slots[i] = EMPTY_SLOT.into(); self.ui.menu.slot_ok[i] = false; }
            }
        }
    }

    // ----- item effects (§4.3) -----
    fn m_new_game(&mut self) {
        if self.netgame && !self.flow.demoplayback { let t = self.text("note new game in network game"); self.start_message(t, Q::Note); return; }
        if self.mode == Mode::Commercial { self.setup_next_menu(MenuId::Skill); } else { self.setup_next_menu(MenuId::Episode); }
    }
    fn m_episode(&mut self, choice: usize) {
        if self.mode == Mode::Shareware && choice > 0 {
            let t = self.text("note shareware"); self.start_message(t, Q::Note);
            self.setup_next_menu(MenuId::Read);
            return;
        }
        self.ui.menu.epi = choice as i32;
        self.setup_next_menu(MenuId::Skill);
    }
    fn m_skill(&mut self, choice: usize) {
        if choice == 4 { let t = self.text("ask nightmare"); self.start_message(t, Q::Nightmare); return; }
        let e = if self.mode == Mode::Commercial { 1 } else { self.ui.menu.epi + 1 };
        self.defered_init_new(choice as i32, e, 1);
        self.clear_menus();
    }
    pub fn m_end_game(&mut self) {
        if !self.usergame { self.snd("oof"); return; }
        if self.netgame { let t = self.text("note end network game"); self.start_message(t, Q::Note); return; }
        let t = self.text("ask end game"); self.start_message(t, Q::EndGame);
    }
    pub fn m_change_messages(&mut self) {
        self.ui.hud.show_messages = !self.ui.hud.show_messages;
        self.ui.set.show_messages = self.ui.hud.show_messages as i32;
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text(if self.ui.hud.show_messages { "messages on" } else { "messages off" }));
        self.ui.hud.priority_next = true;
    }
    fn m_change_detail(&mut self) {
        self.ui.set.detaillevel = 1 - self.ui.set.detaillevel;
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text(if self.ui.set.detaillevel == 0 { "high detail" } else { "low detail" }));
    }
    fn m_size_display(&mut self, more: bool) {
        let s = &mut self.ui.set.screenblocks;
        if more { if *s < 11 { *s += 1; } } else if *s > 3 { *s -= 1; }
    }
    fn m_load_game(&mut self) {
        if self.netgame { let t = self.text("note load in network game"); self.start_message(t, Q::Note); return; }
        self.setup_next_menu(MenuId::Load);
        self.read_save_strings();
    }
    fn m_save_game(&mut self) {
        if !self.usergame { let t = self.text("note save without game"); self.start_message(t, Q::Note); return; }
        if self.gamestate != GameState::Level { return; }
        self.setup_next_menu(MenuId::Save);
        self.read_save_strings();
    }
    fn m_quit(&mut self) {
        let k = if self.mode == Mode::Commercial { "quit Doom II" } else { "quit Doom I" };
        let t = format!("{}\n\n{}", self.text(&format!("{} {}", k, self.gametic.rem_euclid(8))), self.text("quit ending"));
        self.start_message(t, Q::Quit);
    }
    fn load_select(&mut self, slot: usize) {
        self.flow.loadgame_slot = slot as i32;
        self.gameaction = GameAction::LoadGame;
        self.clear_menus();
    }
    fn do_save(&mut self, slot: usize) {
        self.flow.savegame_slot = slot as i32;
        self.flow.savedescription = self.ui.menu.slots[slot].clone();
        self.ui.input.save_request = Some(slot as i32);
        self.clear_menus();
        if self.ui.menu.quicksave_slot == -2 { self.ui.menu.quicksave_slot = slot as i32; }
    }
    fn m_quick_save(&mut self) {
        if !self.usergame { self.snd("oof"); return; }
        if self.gamestate != GameState::Level { return; }
        if self.ui.menu.quicksave_slot < 0 {
            self.menu_start_control_panel();
            self.read_save_strings();
            self.setup_next_menu(MenuId::Save);
            self.ui.menu.quicksave_slot = -2;
            return;
        }
        let t = self.text("ask quicksave").replace("%s", &self.ui.menu.slots[self.ui.menu.quicksave_slot as usize]);
        self.start_message(t, Q::QuickSave);
    }
    fn m_quick_load(&mut self) {
        if self.netgame { let t = self.text("note quickload in network game"); self.start_message(t, Q::Note); return; }
        if self.ui.menu.quicksave_slot < 0 { let t = self.text("note no quicksave slot"); self.start_message(t, Q::Note); return; }
        let t = self.text("ask quickload").replace("%s", &self.ui.menu.slots[self.ui.menu.quicksave_slot as usize]);
        self.start_message(t, Q::QuickLoad);
    }

    fn item_effect(&mut self, choice: usize) {
        match self.ui.menu.current {
            MenuId::Main => {
                let mut c = choice;
                if self.mode == Mode::Commercial && c >= 4 { c += 1; }
                match c {
                    0 => self.m_new_game(),
                    1 => self.setup_next_menu(MenuId::Options),
                    2 => self.m_load_game(),
                    3 => self.m_save_game(),
                    4 => { self.ui.menu.read_by_f1 = false; self.setup_next_menu(MenuId::Read); self.ui.menu.item_on = 0; }
                    _ => self.m_quit(),
                }
            }
            MenuId::Episode => self.m_episode(choice),
            MenuId::Skill => self.m_skill(choice),
            MenuId::Options => match choice {
                0 => self.m_end_game(),
                1 => self.m_change_messages(),
                2 => self.m_change_detail(),
                7 => self.setup_next_menu(MenuId::Sound),
                _ => {}
            },
            MenuId::Sound => {}
            MenuId::Load => self.load_select(choice),
            MenuId::Save => {
                let m = &mut self.ui.menu;
                m.save_enter = true;
                m.save_slot = choice;
                m.save_old = m.slots[choice].clone();
                if m.slots[choice] == EMPTY_SLOT { m.slots[choice].clear(); }
            }
            MenuId::Read => self.setup_next_menu(MenuId::Main),
        }
    }
    fn slider(&mut self, more: bool) {
        let d = if more { 1 } else { -1 };
        match (self.ui.menu.current, self.ui.menu.item_on) {
            (MenuId::Options, 3) => self.m_size_display(more),
            (MenuId::Options, 5) => { let s = &mut self.ui.set.mouse_sensitivity; *s = (*s + d).clamp(0, 9); }
            (MenuId::Sound, 0) => { let s = &mut self.ui.set.sfx_volume; *s = (*s + d).clamp(0, 15); self.snd.sfx_volume = *s; }
            (MenuId::Sound, 2) => { let s = &mut self.ui.set.music_volume; *s = (*s + d).clamp(0, 15); self.snd.music_volume = *s; }
            _ => {}
        }
    }

    fn answer(&mut self, key: i32) {
        let (_, q) = self.ui.menu.msg.take().unwrap();
        self.ui.menu_active = self.ui.menu.msg_last_active;
        let yes = key == b'y' as i32;
        let mut sound = true;
        match q {
            Q::Note => {}
            Q::Nightmare => if yes { let e = if self.mode == Mode::Commercial { 1 } else { self.ui.menu.epi + 1 }; self.defered_init_new(4, e, 1); self.clear_menus(); },
            Q::EndGame => if yes {
                let c = self.ui.menu.current; self.ui.menu.last_on[c as usize] = self.ui.menu.item_on;
                self.clear_menus();
                self.start_title();
            },
            Q::Quit => if yes {
                if self.netgame { self.flow.quit = Some((String::new(), 0)); }
                else {
                    let t = self.gametic >> 2 & 7;
                    let n = if self.mode == Mode::Commercial {
                        ["vilact", "getpow", "boscub", "slop", "skeswg", "kntdth", "bspact", "sgtatk"][t as usize]
                    } else { ["pldeth", "dmpain", "popain", "slop", "telept", "posit1", "posit3", "sgtatk"][t as usize] };
                    self.snd(n);
                    self.ui.quit_in = Some(53);
                }
                sound = false;
            },
            Q::QuickSave => if yes { let s = self.ui.menu.quicksave_slot as usize; self.do_save(s); self.snd("swtchx"); },
            Q::QuickLoad => if yes { let s = self.ui.menu.quicksave_slot as usize; self.load_select(s); self.snd("swtchx"); },
        }
        self.ui.menu_active = false;
        if sound { self.snd("swtchx"); }
    }

    /// The menu sees every report first (chapter 01 §2.2 step 1).
    pub fn menu_responder(&mut self, ev: Event) -> bool {
        let mut key = match ev { Event::KeyDown(k) => k, _ => -1 };
        if let Event::Mouse { buttons, dx, dy } = ev {
            if !self.ui.menu_active { self.ui.menu.last_buttons = buttons; return false; }
            let m = &mut self.ui.menu;
            let newly = buttons & !m.last_buttons;
            m.last_buttons = buttons;
            if m.clock < m.mouse_wait { return false; }
            m.mouse_acc.0 += dx; m.mouse_acc.1 += dy;
            let mut wait = 0;
            if m.mouse_acc.1 > 30 { key = KEY_UPARROW; wait = 5; m.mouse_acc.1 = 0; }
            else if m.mouse_acc.1 < -30 { key = KEY_DOWNARROW; wait = 5; m.mouse_acc.1 = 0; }
            if m.mouse_acc.0 > 30 { key = KEY_RIGHTARROW; wait = 5; m.mouse_acc.0 = 0; }
            else if m.mouse_acc.0 < -30 { key = KEY_LEFTARROW; wait = 5; m.mouse_acc.0 = 0; }
            if newly & 1 != 0 { key = KEY_ENTER; wait = 15; }
            if newly & 2 != 0 { key = KEY_BACKSPACE; wait = 15; }
            if key < 0 { return false; }
            m.mouse_wait = m.clock + wait;
        }
        if key < 0 { return false; }

        // typing a description
        if self.ui.menu.save_enter {
            let m = &mut self.ui.menu;
            let s = m.save_slot;
            match key {
                KEY_BACKSPACE => { m.slots[s].pop(); }
                KEY_ESCAPE => { m.save_enter = false; m.slots[s] = m.save_old.clone(); }
                KEY_ENTER => {
                    m.save_enter = false;
                    if !m.slots[s].is_empty() { self.do_save(s); }
                }
                _ => {
                    let c = (key as u8 as char).to_ascii_uppercase();
                    if key < 128 && (c == ' ' || ('!'..='_').contains(&c)) {
                        let w = super::stbar::text_width(self, &self.ui.menu.slots[s]);
                        let m = &mut self.ui.menu;
                        if m.slots[s].len() < 23 && w < 176 { m.slots[s].push(c); }
                    }
                }
            }
            return true;
        }
        // notes and questions
        if let Some((_, q)) = &self.ui.menu.msg {
            if *q != Q::Note && !(key == b' ' as i32 || key == b'n' as i32 || key == b'y' as i32 || key == KEY_ESCAPE) { return false; }
            self.answer(key);
            return true;
        }
        if key == KEY_PRTSCR { self.gameaction = GameAction::Screenshot; return true; }
        if !self.ui.menu_active {
            match key {
                k if k == b'-' as i32 || k == b'=' as i32 => {
                    if self.ui.automap.active { return false; }
                    self.m_size_display(k == b'=' as i32);
                    self.snd("stnmov");
                    return true;
                }
                KEY_F1 => {
                    self.menu_start_control_panel();
                    self.ui.menu.read_by_f1 = true;
                    self.ui.menu.current = MenuId::Read; self.ui.menu.item_on = 0;
                    self.snd("swtchn"); return true;
                }
                KEY_F2 => { self.menu_start_control_panel(); self.snd("swtchn"); self.m_save_game(); return true; }
                KEY_F3 => { self.menu_start_control_panel(); self.snd("swtchn"); self.m_load_game(); return true; }
                KEY_F4 => { self.menu_start_control_panel(); self.ui.menu.current = MenuId::Sound; self.ui.menu.item_on = 0; self.snd("swtchn"); return true; }
                KEY_F5 => { self.m_change_detail(); self.snd("swtchn"); return true; }
                KEY_F6 => { self.snd("swtchn"); self.m_quick_save(); return true; }
                KEY_F7 => { self.snd("swtchn"); self.m_end_game(); return true; }
                KEY_F8 => { self.m_change_messages(); self.snd("swtchn"); return true; }
                KEY_F9 => { self.snd("swtchn"); self.m_quick_load(); return true; }
                KEY_F10 => { self.snd("swtchn"); self.m_quit(); return true; }
                KEY_F11 => {
                    let g = (self.ui.set.usegamma + 1) % 5;
                    self.ui.set.usegamma = g;
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(self.text(&format!("gamma {}", g)));
                    self.ui.pal_shown = 0;
                    return true;
                }
                KEY_ESCAPE => { self.menu_start_control_panel(); self.snd("swtchn"); return true; }
                _ => return false,
            }
        }
        let items = self.menu_items(self.ui.menu.current);
        let n = items.len();
        let cur = self.ui.menu.current;
        match key {
            KEY_DOWNARROW | KEY_UPARROW => {
                loop {
                    let m = &mut self.ui.menu;
                    m.item_on = if key == KEY_DOWNARROW { (m.item_on + 1) % n } else { (m.item_on + n - 1) % n };
                    self.snd("pstop");
                    if items[self.ui.menu.item_on].kind != -1 { break; }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if items[self.ui.menu.item_on].kind == 2 { self.snd("stnmov"); self.slider(key == KEY_RIGHTARROW); }
                true
            }
            KEY_ENTER => {
                let i = self.ui.menu.item_on;
                if items[i].kind >= 1 {
                    self.ui.menu.last_on[cur as usize] = i;
                    if items[i].kind == 2 { self.slider(true); self.snd("stnmov"); } else { self.item_effect(i); self.snd("pistol"); }
                }
                true
            }
            KEY_ESCAPE => {
                self.ui.menu.last_on[cur as usize] = self.ui.menu.item_on;
                self.clear_menus();
                self.snd("swtchx");
                true
            }
            KEY_BACKSPACE => {
                self.ui.menu.last_on[cur as usize] = self.ui.menu.item_on;
                if let Some(p) = self.menu_prev(cur) { self.setup_next_menu(p); self.snd("swtchn"); }
                true
            }
            _ => {
                let on = self.ui.menu.item_on;
                for i in (on + 1..n).chain(0..=on) {
                    if items[i].key as i32 == key && key != 0 { self.ui.menu.item_on = i; self.snd("pstop"); return true; }
                }
                false
            }
        }
    }

    /// Once per time step (chapter 01 §3.5): the skull.
    pub fn menu_ticker(&mut self) {
        let m = &mut self.ui.menu;
        m.clock += 1;
        m.skull_counter -= 1;
        if m.skull_counter <= 0 { m.which_skull ^= 1; m.skull_counter = 8; }
    }
}

/// Menu text (§4.1): line breaks go back to x and 12 down.
pub fn menu_text(g: &Game, f: &mut Frame, x: i32, y: i32, s: &str) {
    let (mut cx, mut cy) = (x, y);
    for ch in s.chars() {
        if ch == '\n' { cx = x; cy += 12; continue; }
        let c = ch.to_ascii_uppercase() as i32;
        if !(33..=95).contains(&c) { cx += 4; continue; }
        let Some(p) = g.res.pic(&format!("STCFN{:03}", c)) else { cx += 4; continue };
        if cx + p.w > 320 { break; }
        patch(f, cx, cy, &p, false);
        cx += p.w;
    }
}

fn slider(g: &Game, f: &mut Frame, x: i32, y: i32, n: i32, v: i32) {
    patch_name(g, f, x, y, "M_THERML");
    for k in 0..n { patch_name(g, f, x + 8 + 8 * k, y, "M_THERMM"); }
    patch_name(g, f, x + 8 + 8 * n, y, "M_THERMR");
    patch_name(g, f, x + 8 + 8 * v, y, "M_THERMO");
}

/// Draws the menu or the note/question on top of everything (§0.4 step 8).
pub fn draw_menu(g: &Game, f: &mut Frame) {
    let m = &g.ui.menu;
    if let Some((text, _)) = &m.msg {
        let fh = super::stbar::font_height(g);
        let lines: Vec<&str> = text.split('\n').collect();
        let mut y = 100 - (lines.len() as i32 * fh) / 2;
        for l in lines {
            let x = 160 - super::stbar::text_width(g, l) / 2;
            menu_text(g, f, x, y, l);
            y += fh;
        }
        return;
    }
    if !g.ui.menu_active { return; }
    let id = m.current;
    let (x, y) = g.menu_pos(id);
    match id {
        MenuId::Main => patch_name(g, f, 94, 2, "M_DOOM"),
        MenuId::Episode => patch_name(g, f, 54, 38, "M_EPISOD"),
        MenuId::Skill => { patch_name(g, f, 96, 14, "M_NEWG"); patch_name(g, f, 54, 38, "M_SKILL"); }
        MenuId::Options => {
            patch_name(g, f, 108, 15, "M_OPTTTL");
            patch_name(g, f, 180, 53, if g.ui.hud.show_messages { "M_MSGON" } else { "M_MSGOFF" });
            patch_name(g, f, 235, 69, if g.ui.set.detaillevel == 0 { "M_GDHIGH" } else { "M_GDLOW" });
            slider(g, f, 60, 101, 9, g.ui.set.screenblocks - 3);
            slider(g, f, 60, 133, 10, g.ui.set.mouse_sensitivity);
        }
        MenuId::Sound => {
            patch_name(g, f, 60, 38, "M_SVOL");
            slider(g, f, 80, 80, 16, g.ui.set.sfx_volume);
            slider(g, f, 80, 112, 16, g.ui.set.music_volume);
        }
        MenuId::Load | MenuId::Save => {
            patch_name(g, f, 72, 28, if id == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
            for i in 0..6 {
                let yy = y + 16 * i as i32;
                patch_name(g, f, 72, yy + 7, "M_LSLEFT");
                for k in 0..24 { patch_name(g, f, 80 + 8 * k, yy + 7, "M_LSCNTR"); }
                patch_name(g, f, 272, yy + 7, "M_LSRGHT");
                menu_text(g, f, 80, yy, &m.slots[i]);
            }
            if id == MenuId::Save && m.save_enter {
                let w = super::stbar::text_width(g, &m.slots[m.save_slot]);
                menu_text(g, f, 80 + w, y + 16 * m.save_slot as i32, "_");
            }
        }
        MenuId::Read => {
            let page = if g.mode == Mode::Commercial { "HELP" } else { "HELP1" };
            patch_name(g, f, 0, 0, page);
        }
    }
    for (i, item) in g.menu_items(id).iter().enumerate() {
        if !item.pic.is_empty() { patch_name(g, f, x, y + 16 * i as i32, item.pic); }
    }
    let skull = if m.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
    patch_name(g, f, x - 32, y - 5 + 16 * m.item_on as i32, skull);
}
