// Menus, notes and questions, function keys (spec chapter 10 §4).
use crate::data::sfx;
use crate::game::*;
use crate::input::*;
use crate::sound::SoundOrigin;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId {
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
pub enum Answer {
    None,
    Nightmare,
    EndGame,
    QuickSave,
    QuickLoad,
    Quit,
}

#[derive(Clone)]
struct Item {
    name: &'static str,
    letter: u8,
    status: i32, // -1 empty, 0 can't choose, 1 normal, 2 slider
}

pub struct MenuState {
    pub current: MenuId,
    pub last_on: [usize; 9],
    pub item_on: usize,
    pub which_skull: usize,
    pub skull_counter: i32,
    pub msg: Option<String>,
    pub msg_needs_input: bool,
    pub msg_routine: Answer,
    pub msg_last_menuactive: bool,
    pub save_enter: bool,
    pub save_slot: usize,
    pub save_old: String,
    pub savestrings: [String; 6],
    pub load_status: [i32; 6],
    pub quicksave_slot: i32,
    pub screenblocks: i32,
    pub detail: i32,
    pub epi: i32,
    pub quit_at_ms: Option<u64>,
    pub inhelp: bool,
}

impl Default for MenuState {
    fn default() -> Self {
        let mut last_on = [0; 9];
        last_on[MenuId::Skill as usize] = 2;
        MenuState {
            current: MenuId::Main,
            last_on,
            item_on: 0,
            which_skull: 0,
            skull_counter: 10,
            msg: None,
            msg_needs_input: false,
            msg_routine: Answer::None,
            msg_last_menuactive: false,
            save_enter: false,
            save_slot: 0,
            save_old: String::new(),
            savestrings: Default::default(),
            load_status: [0; 6],
            quicksave_slot: -1,
            screenblocks: 9,
            detail: 0,
            epi: 0,
            quit_at_ms: None,
            inhelp: false,
        }
    }
}

fn it(name: &'static str, letter: u8, status: i32) -> Item {
    Item { name, letter, status }
}

impl Game {
    fn menu_items(&self, m: MenuId) -> (i32, i32, Vec<Item>) {
        let d2 = self.gamemode == GameMode::Commercial;
        match m {
            MenuId::Main => {
                let mut v = vec![it("M_NGAME", b'n', 1), it("M_OPTION", b'o', 1), it("M_LOADG", b'l', 1), it("M_SAVEG", b's', 1)];
                if !d2 {
                    v.push(it("M_RDTHIS", b'r', 1));
                }
                v.push(it("M_QUITG", b'q', 1));
                (97, if d2 { 72 } else { 64 }, v)
            }
            MenuId::Episode => {
                let mut v = vec![it("M_EPI1", b'k', 1), it("M_EPI2", b't', 1), it("M_EPI3", b'i', 1)];
                if self.gamemode == GameMode::Retail {
                    v.push(it("M_EPI4", b't', 1));
                }
                (48, 63, v)
            }
            MenuId::Skill => (48, 63, vec![it("M_JKILL", b'i', 1), it("M_ROUGH", b'h', 1), it("M_HURT", b'h', 1), it("M_ULTRA", b'u', 1), it("M_NMARE", b'n', 1)]),
            MenuId::Options => (
                60,
                37,
                vec![
                    it("M_ENDGAM", b'e', 1),
                    it("M_MESSG", b'm', 1),
                    it("M_DETAIL", b'g', 1),
                    it("M_SCRNSZ", b's', 2),
                    it("", 0, -1),
                    it("M_MSENS", b'm', 2),
                    it("", 0, -1),
                    it("M_SVOL", b's', 1),
                ],
            ),
            MenuId::Sound => (80, 64, vec![it("M_SFXVOL", b's', 2), it("", 0, -1), it("M_MUSVOL", b'm', 2), it("", 0, -1)]),
            MenuId::Load | MenuId::Save => {
                let v = (0..6)
                    .map(|i| it("", b'1' + i as u8, if m == MenuId::Load { self.ui.menu.load_status[i] } else { 1 }))
                    .collect();
                (80, 54, v)
            }
            MenuId::Help1 | MenuId::Help2 => {
                if d2 {
                    (330, 165, vec![it("", 0, 1)])
                } else if m == MenuId::Help1 && self.gamemode != GameMode::Retail {
                    (280, 185, vec![it("", 0, 1)])
                } else {
                    (330, 175, vec![it("", 0, 1)])
                }
            }
        }
    }

    fn prev_menu(&self, m: MenuId) -> Option<MenuId> {
        match m {
            MenuId::Main => None,
            MenuId::Episode => Some(MenuId::Main),
            MenuId::Skill => Some(if self.gamemode == GameMode::Commercial { MenuId::Main } else { MenuId::Episode }),
            MenuId::Options | MenuId::Load | MenuId::Save => Some(MenuId::Main),
            MenuId::Sound => Some(MenuId::Options),
            MenuId::Help1 => Some(MenuId::Main),
            MenuId::Help2 => Some(if self.gamemode == GameMode::Retail { MenuId::Help2 } else { MenuId::Help1 }),
        }
    }

    fn snd(&mut self, s: i32) {
        self.start_sound(SoundOrigin::None, s);
    }

    pub fn m_ticker(&mut self) {
        let m = &mut self.ui.menu;
        m.skull_counter -= 1;
        if m.skull_counter <= 0 {
            m.which_skull ^= 1;
            m.skull_counter = 8;
        }
    }

    pub fn m_start_control_panel(&mut self) {
        if self.menuactive {
            return;
        }
        self.menuactive = true;
        self.ui.menu.current = MenuId::Main;
        self.ui.menu.item_on = self.ui.menu.last_on[MenuId::Main as usize];
    }

    fn setup_next_menu(&mut self, m: MenuId) {
        self.ui.menu.current = m;
        self.ui.menu.item_on = self.ui.menu.last_on[m as usize];
    }

    fn clear_menus(&mut self) {
        self.menuactive = false;
    }

    fn start_message(&mut self, s: String, routine: Answer, input: bool) {
        let m = &mut self.ui.menu;
        m.msg_last_menuactive = self.menuactive;
        m.msg = Some(s);
        m.msg_routine = routine;
        m.msg_needs_input = input;
        self.menuactive = true;
    }

    fn read_save_strings(&mut self) {
        for i in 0..6 {
            match std::fs::read(crate::save::save_path(i as i32)) {
                Ok(d) if d.len() >= 24 => {
                    let n = d[..24].iter().position(|&c| c == 0).unwrap_or(24);
                    self.ui.menu.savestrings[i] = String::from_utf8_lossy(&d[..n]).to_string();
                    self.ui.menu.load_status[i] = 1;
                }
                _ => {
                    self.ui.menu.savestrings[i] = "empty slot".to_string();
                    self.ui.menu.load_status[i] = 0;
                }
            }
        }
    }

    fn m_set_view_size(&mut self) {
        let (b, d) = (self.ui.menu.screenblocks, self.ui.menu.detail);
        self.rend.set_view_size(b, d);
    }

    fn change_messages(&mut self) {
        let hu = &mut self.ui.hu;
        hu.showmessages = !hu.showmessages;
        let t = if hu.showmessages { self.text_by_key("messages on") } else { self.text_by_key("messages off") };
        self.hu_priority_message(t);
    }

    fn change_detail(&mut self) {
        self.ui.menu.detail = 1 - self.ui.menu.detail;
        self.m_set_view_size();
        let t = if self.ui.menu.detail == 0 { self.text_by_key("high detail") } else { self.text_by_key("low detail") };
        self.players[self.consoleplayer].message = Some(t);
    }

    fn size_display(&mut self, more: bool) {
        let m = &mut self.ui.menu;
        if !more && m.screenblocks > 3 {
            m.screenblocks -= 1;
        }
        if more && m.screenblocks < 11 {
            m.screenblocks += 1;
        }
        self.m_set_view_size();
    }

    fn end_game(&mut self) {
        if !self.usergame {
            self.snd(sfx::OOF);
            return;
        }
        if self.netgame {
            let t = self.text_by_key("note end network game");
            self.start_message(t, Answer::None, false);
            return;
        }
        let t = self.text_by_key("ask end game");
        self.start_message(t, Answer::EndGame, true);
    }

    fn load_game_item(&mut self) {
        if self.netgame {
            let t = self.text_by_key("note load in network game");
            self.start_message(t, Answer::None, false);
            return;
        }
        self.setup_next_menu(MenuId::Load);
        self.read_save_strings();
    }

    fn save_game_item(&mut self) {
        if !self.usergame {
            let t = self.text_by_key("note save without game");
            self.start_message(t, Answer::None, false);
            return;
        }
        if self.gamestate != GameState::Level {
            return;
        }
        self.setup_next_menu(MenuId::Save);
        self.read_save_strings();
    }

    fn do_save(&mut self, slot: usize) {
        self.savegameslot = slot as i32;
        self.savedescription = self.ui.menu.savestrings[slot].clone();
        self.input.sendsave = true;
        self.clear_menus();
        if self.ui.menu.quicksave_slot == -2 {
            self.ui.menu.quicksave_slot = slot as i32;
        }
    }

    fn quick_save(&mut self) {
        if !self.usergame {
            self.snd(sfx::OOF);
            return;
        }
        if self.gamestate != GameState::Level {
            return;
        }
        if self.ui.menu.quicksave_slot < 0 {
            self.m_start_control_panel();
            self.read_save_strings();
            self.setup_next_menu(MenuId::Save);
            self.ui.menu.quicksave_slot = -2;
            return;
        }
        let t = self.text_by_key("ask quicksave").replace("%s", &self.ui.menu.savestrings[self.ui.menu.quicksave_slot as usize]);
        self.start_message(t, Answer::QuickSave, true);
    }

    fn quick_load(&mut self) {
        if self.netgame {
            let t = self.text_by_key("note quickload in network game");
            self.start_message(t, Answer::None, false);
            return;
        }
        if self.ui.menu.quicksave_slot < 0 {
            let t = self.text_by_key("note no quicksave slot");
            self.start_message(t, Answer::None, false);
            return;
        }
        let t = self.text_by_key("ask quickload").replace("%s", &self.ui.menu.savestrings[self.ui.menu.quicksave_slot as usize]);
        self.start_message(t, Answer::QuickLoad, true);
    }

    fn quit_doom(&mut self) {
        let d2 = if self.gamemode == GameMode::Commercial { "Doom II" } else { "Doom I" };
        let t = format!("{}\n\n{}", self.text_by_key(&format!("quit {} {}", d2, self.gametic.rem_euclid(8))), self.text_by_key("quit ending"));
        self.start_message(t, Answer::Quit, true);
    }

    fn answer(&mut self, r: Answer, ch: u8) {
        if ch != b'y' {
            return;
        }
        match r {
            Answer::None => {}
            Answer::Nightmare => {
                let e = self.ui.menu.epi + 1;
                self.defered_init_new(4, e, 1);
                self.clear_menus();
            }
            Answer::EndGame => {
                let cur = self.ui.menu.current;
                self.ui.menu.last_on[cur as usize] = self.ui.menu.item_on;
                self.clear_menus();
                self.start_title();
            }
            Answer::QuickSave => {
                let s = self.ui.menu.quicksave_slot as usize;
                self.do_save(s);
                self.snd(sfx::SWTCHX);
            }
            Answer::QuickLoad => {
                let s = self.ui.menu.quicksave_slot;
                self.load_game(s);
                self.clear_menus();
                self.snd(sfx::SWTCHX);
            }
            Answer::Quit => {
                if !self.netgame {
                    const D1: [i32; 8] = [sfx::PLDETH, sfx::DMPAIN, sfx::POPAIN, sfx::SLOP, sfx::TELEPT, sfx::POSIT1, sfx::POSIT3, sfx::SGTATK];
                    const D2: [i32; 8] = [sfx::VILACT, sfx::GETPOW, sfx::BOSCUB, sfx::SLOP, sfx::SKESWG, sfx::KNTDTH, sfx::BSPACT, sfx::SGTATK];
                    let i = ((self.gametic >> 2) & 7) as usize;
                    let s = if self.gamemode == GameMode::Commercial { D2[i] } else { D1[i] };
                    self.snd(s);
                    self.ui.menu.quit_at_ms = Some(crate::game::now_ms() + 1500);
                } else {
                    self.quit_requested = true;
                }
            }
        }
    }

    /// The effect of choosing an item.
    fn item_routine(&mut self, m: MenuId, choice: usize, slider_more: bool) {
        match m {
            MenuId::Main => {
                let d2 = self.gamemode == GameMode::Commercial;
                let choice = if d2 && choice >= 4 { choice + 1 } else { choice };
                match choice {
                    0 => {
                        if self.netgame && !self.demoplayback {
                            let t = self.text_by_key("note new game in network game");
                            self.start_message(t, Answer::None, false);
                        } else if d2 {
                            self.setup_next_menu(MenuId::Skill);
                        } else {
                            self.setup_next_menu(MenuId::Episode);
                        }
                    }
                    1 => self.setup_next_menu(MenuId::Options),
                    2 => self.load_game_item(),
                    3 => self.save_game_item(),
                    4 => self.setup_next_menu(if self.gamemode == GameMode::Retail { MenuId::Help2 } else { MenuId::Help1 }),
                    _ => self.quit_doom(),
                }
            }
            MenuId::Episode => {
                if self.gamemode == GameMode::Shareware && choice != 0 {
                    let t = self.text_by_key("note shareware");
                    self.start_message(t, Answer::None, false);
                    self.setup_next_menu(MenuId::Help1);
                    return;
                }
                self.ui.menu.epi = choice as i32;
                self.setup_next_menu(MenuId::Skill);
            }
            MenuId::Skill => {
                if choice == 4 {
                    let t = self.text_by_key("ask nightmare");
                    self.start_message(t, Answer::Nightmare, true);
                    return;
                }
                let e = self.ui.menu.epi + 1;
                self.defered_init_new(choice as i32, e, 1);
                self.clear_menus();
            }
            MenuId::Options => match choice {
                0 => self.end_game(),
                1 => self.change_messages(),
                2 => self.change_detail(),
                3 => self.size_display(slider_more),
                5 => {
                    let m = &mut self.input.mouse_sensitivity;
                    if slider_more {
                        if *m < 9 {
                            *m += 1;
                        }
                    } else if *m > 0 {
                        *m -= 1;
                    }
                }
                7 => self.setup_next_menu(MenuId::Sound),
                _ => {}
            },
            MenuId::Sound => {
                let v = if choice == 0 { &mut self.snd.sfx_volume } else { &mut self.snd.music_volume };
                if slider_more {
                    if *v < 15 {
                        *v += 1;
                    }
                } else if *v > 0 {
                    *v -= 1;
                }
            }
            MenuId::Load => {
                self.load_game(choice as i32);
                self.clear_menus();
            }
            MenuId::Save => {
                let mm = &mut self.ui.menu;
                mm.save_enter = true;
                mm.save_slot = choice;
                mm.save_old = mm.savestrings[choice].clone();
                if mm.savestrings[choice] == "empty slot" {
                    mm.savestrings[choice].clear();
                }
            }
            MenuId::Help1 => {
                if self.gamemode == GameMode::Commercial || self.gamemode == GameMode::Retail {
                    self.setup_next_menu(MenuId::Main);
                } else {
                    self.setup_next_menu(MenuId::Help2);
                }
            }
            MenuId::Help2 => {
                self.setup_next_menu(MenuId::Main);
            }
        }
    }

    fn string_width(&self, s: &str) -> i32 {
        let mut w = 0;
        for ch in s.bytes() {
            let c = ch.to_ascii_uppercase() as i32 - 33;
            if !(0..63).contains(&c) {
                w += 4;
            } else if let Some(l) = self.wad.check_num_for_name(&format!("STCFN{:03}", c + 33)) {
                w += crate::wad::rd_i16(self.wad.lump(l), 0);
            }
        }
        w
    }

    /// The menu sees every report first (spec 10 §4.2). Returns true if it used it.
    pub fn m_responder(&mut self, ev: Event) -> bool {
        let Event::KeyDown(ch) = ev else { return false };
        if self.ui.menu.save_enter {
            let mm = &mut self.ui.menu;
            let s = &mut mm.savestrings[mm.save_slot];
            match ch {
                KEY_BACKSPACE => {
                    s.pop();
                }
                KEY_ESCAPE => {
                    mm.save_enter = false;
                    *s = mm.save_old.clone();
                }
                KEY_ENTER => {
                    mm.save_enter = false;
                    if !s.is_empty() {
                        let slot = mm.save_slot;
                        self.do_save(slot);
                    }
                }
                _ => {
                    let c = ch.to_ascii_uppercase();
                    if (32..=95).contains(&c) && s.len() < 23 {
                        let cur = s.clone();
                        if self.string_width(&cur) < 176 {
                            let mm = &mut self.ui.menu;
                            mm.savestrings[mm.save_slot].push(c as char);
                        }
                    }
                }
            }
            return true;
        }
        if self.ui.menu.msg.is_some() {
            if self.ui.menu.msg_needs_input && !(ch == b' ' || ch == b'n' || ch == b'y' || ch == KEY_ESCAPE) {
                return false;
            }
            self.menuactive = self.ui.menu.msg_last_menuactive;
            self.ui.menu.msg = None;
            let r = self.ui.menu.msg_routine;
            self.answer(r, ch);
            self.menuactive = false;
            self.snd(sfx::SWTCHX);
            return true;
        }
        if !self.menuactive {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if self.automapactive {
                        return false;
                    }
                    self.size_display(ch == KEY_EQUALS);
                    self.snd(sfx::STNMOV);
                    return true;
                }
                KEY_F1 => {
                    self.m_start_control_panel();
                    self.ui.menu.current = if self.gamemode == GameMode::Retail { MenuId::Help2 } else { MenuId::Help1 };
                    self.ui.menu.item_on = 0;
                    self.snd(sfx::SWTCHN);
                    return true;
                }
                KEY_F2 => {
                    self.m_start_control_panel();
                    self.snd(sfx::SWTCHN);
                    self.save_game_item();
                    return true;
                }
                KEY_F3 => {
                    self.m_start_control_panel();
                    self.snd(sfx::SWTCHN);
                    self.load_game_item();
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
                    self.change_detail();
                    self.snd(sfx::SWTCHN);
                    return true;
                }
                KEY_F6 => {
                    self.snd(sfx::SWTCHN);
                    self.quick_save();
                    return true;
                }
                KEY_F7 => {
                    self.snd(sfx::SWTCHN);
                    self.end_game();
                    return true;
                }
                KEY_F8 => {
                    self.change_messages();
                    self.snd(sfx::SWTCHN);
                    return true;
                }
                KEY_F9 => {
                    self.snd(sfx::SWTCHN);
                    self.quick_load();
                    return true;
                }
                KEY_F10 => {
                    self.snd(sfx::SWTCHN);
                    self.quit_doom();
                    return true;
                }
                KEY_F11 => {
                    self.video.gamma = (self.video.gamma + 1) % 5;
                    let t = self.text_by_key(&format!("gamma {}", self.video.gamma));
                    self.players[self.consoleplayer].message = Some(t);
                    self.video.palette = 0;
                    return true;
                }
                KEY_ESCAPE => {
                    self.m_start_control_panel();
                    self.snd(sfx::SWTCHN);
                    return true;
                }
                _ => return false,
            }
        }
        let cur = self.ui.menu.current;
        let (_, _, items) = self.menu_items(cur);
        let n = items.len();
        let on = self.ui.menu.item_on.min(n - 1);
        match ch {
            KEY_DOWNARROW => {
                let mut i = on;
                loop {
                    i = if i + 1 > n - 1 { 0 } else { i + 1 };
                    self.snd(sfx::PSTOP);
                    if items[i].status != -1 {
                        break;
                    }
                }
                self.ui.menu.item_on = i;
            }
            KEY_UPARROW => {
                let mut i = on;
                loop {
                    i = if i == 0 { n - 1 } else { i - 1 };
                    self.snd(sfx::PSTOP);
                    if items[i].status != -1 {
                        break;
                    }
                }
                self.ui.menu.item_on = i;
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if items[on].status == 2 {
                    self.snd(sfx::STNMOV);
                    self.item_routine(cur, on, ch == KEY_RIGHTARROW);
                }
            }
            KEY_ENTER => {
                if items[on].status > 0 {
                    self.ui.menu.last_on[cur as usize] = on;
                    if items[on].status == 2 {
                        self.item_routine(cur, on, true);
                        self.snd(sfx::STNMOV);
                    } else {
                        self.item_routine(cur, on, true);
                        self.snd(sfx::PISTOL);
                    }
                }
            }
            KEY_ESCAPE => {
                self.ui.menu.last_on[cur as usize] = on;
                self.clear_menus();
                self.snd(sfx::SWTCHX);
            }
            KEY_BACKSPACE => {
                self.ui.menu.last_on[cur as usize] = on;
                if let Some(p) = self.prev_menu(cur) {
                    if p != cur {
                        self.ui.menu.current = p;
                        self.ui.menu.item_on = self.ui.menu.last_on[p as usize];
                        self.snd(sfx::SWTCHN);
                    }
                }
            }
            _ => {
                let order: Vec<usize> = (on + 1..n).chain(0..=on).collect();
                for i in order {
                    if items[i].letter == ch {
                        self.ui.menu.item_on = i;
                        self.snd(sfx::PSTOP);
                        return true;
                    }
                }
                return false;
            }
        }
        true
    }

    fn write_text(&mut self, x: i32, y: i32, s: &str) {
        let (mut cx, mut cy) = (x, y);
        for ch in s.bytes() {
            if ch == b'\n' {
                cx = x;
                cy += 12;
                continue;
            }
            let c = ch.to_ascii_uppercase() as i32 - 33;
            if !(0..63).contains(&c) {
                cx += 4;
                continue;
            }
            let name = format!("STCFN{:03}", c + 33);
            let Some(l) = self.wad.check_num_for_name(&name) else { continue };
            let w = crate::wad::rd_i16(self.wad.lump(l), 0);
            if cx + w > 320 {
                break;
            }
            self.video.draw_patch_lump(&self.wad, cx, cy, l, false);
            cx += w;
        }
    }

    fn draw_thermo(&mut self, x: i32, y: i32, n: i32, v: i32) {
        self.video.draw_patch(&self.wad, x, y, "M_THERML");
        for k in 0..n {
            self.video.draw_patch(&self.wad, x + 8 + 8 * k, y, "M_THERMM");
        }
        self.video.draw_patch(&self.wad, x + 8 + 8 * n, y, "M_THERMR");
        self.video.draw_patch(&self.wad, x + 8 + 8 * v, y, "M_THERMO");
    }

    pub fn m_drawer(&mut self) {
        self.disp.inhelpscreens = false;
        if let Some(msg) = self.ui.menu.msg.clone() {
            let fh = self.ui.hu.font_height;
            let lines: Vec<&str> = msg.split('\n').collect();
            let mut y = 100 - (lines.len() as i32 * fh) / 2;
            for l in lines {
                let x = 160 - self.string_width(l) / 2;
                self.write_text(x, y, l);
                y += fh;
            }
            return;
        }
        if !self.menuactive {
            return;
        }
        let cur = self.ui.menu.current;
        let wad_p = |g: &mut Game, x: i32, y: i32, n: &str| g.video.draw_patch(&g.wad, x, y, n);
        match cur {
            MenuId::Main => wad_p(self, 94, 2, "M_DOOM"),
            MenuId::Episode => wad_p(self, 54, 38, "M_EPISOD"),
            MenuId::Skill => {
                wad_p(self, 96, 14, "M_NEWG");
                wad_p(self, 54, 38, "M_SKILL");
            }
            MenuId::Options => {
                wad_p(self, 108, 15, "M_OPTTTL");
                let d = if self.ui.menu.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" };
                wad_p(self, 235, 69, d);
                let m = if self.ui.hu.showmessages { "M_MSGON" } else { "M_MSGOFF" };
                wad_p(self, 180, 53, m);
                let sb = self.ui.menu.screenblocks - 3;
                self.draw_thermo(60, 101, 9, sb);
                let ms = self.input.mouse_sensitivity;
                self.draw_thermo(60, 133, 10, ms);
            }
            MenuId::Sound => {
                wad_p(self, 60, 38, "M_SVOL");
                let (s, m) = (self.snd.sfx_volume, self.snd.music_volume);
                self.draw_thermo(80, 80, 16, s);
                self.draw_thermo(80, 112, 16, m);
            }
            MenuId::Load | MenuId::Save => {
                wad_p(self, 72, 28, if cur == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = 54 + 16 * i;
                    wad_p(self, 72, y + 7, "M_LSLEFT");
                    for k in 0..24 {
                        wad_p(self, 80 + 8 * k, y + 7, "M_LSCNTR");
                    }
                    wad_p(self, 272, y + 7, "M_LSRGHT");
                    let s = self.ui.menu.savestrings[i as usize].clone();
                    self.write_text(80, y, &s);
                }
                if cur == MenuId::Save && self.ui.menu.save_enter {
                    let slot = self.ui.menu.save_slot;
                    let s = self.ui.menu.savestrings[slot].clone();
                    let w = self.string_width(&s);
                    self.write_text(80 + w, 54 + 16 * slot as i32, "_");
                }
            }
            MenuId::Help1 | MenuId::Help2 => {
                self.disp.inhelpscreens = true;
                let page = if self.gamemode == GameMode::Commercial {
                    "HELP"
                } else if cur == MenuId::Help1 && self.gamemode != GameMode::Retail {
                    "HELP2"
                } else {
                    "HELP1"
                };
                wad_p(self, 0, 0, page);
            }
        }
        let (x, y, items) = self.menu_items(cur);
        for (i, item) in items.iter().enumerate() {
            if !item.name.is_empty() {
                wad_p(self, x, y + 16 * i as i32, item.name);
            }
        }
        let on = self.ui.menu.item_on as i32;
        let skull = if self.ui.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        let (sx, sy) = match cur {
            MenuId::Help1 | MenuId::Help2 => {
                if self.gamemode == GameMode::Commercial {
                    (298, 160)
                } else if cur == MenuId::Help1 && self.gamemode != GameMode::Retail {
                    (248, 180)
                } else {
                    (298, 170)
                }
            }
            _ => (x - 32, y - 5 + on * 16),
        };
        wad_p(self, sx, sy, skull);
    }
}
