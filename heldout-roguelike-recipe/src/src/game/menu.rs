//! Menus, notes, questions and the seed prompt (chapter 10 §4, variant §1.1).
use super::input::*;
use super::*;
use crate::data::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MenuId {
    #[default]
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Read1,
    Read2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    Nightmare,
    EndGame,
    Quit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Normal,
    Slider(i32),
    Empty,
}

pub struct Item {
    pub patch: &'static str,
    pub letter: u8,
    pub kind: Kind,
}

#[derive(Clone, Default)]
pub struct Menu {
    pub active: bool,
    pub current: MenuId,
    pub item_on: [usize; 7],
    /// a note (None) or a question (Some)
    pub message: Option<(String, Option<Answer>)>,
    pub seed_prompt: Option<String>,
    pub which_skull: usize,
    pub skull_counter: i32,
    pub epi: i32,
    pub time: i32,
    pub mousewait: i32,
    pub mouse_acc_y: i32,
    pub mouse_acc_x: i32,
    pub quit_countdown: i32,
    pub pending_skill: i32,
    pub initialized: bool,
}

pub const SAVE_NOTE: &str = "you can't save or load during a run!\n\npress a key.";

fn idx(m: MenuId) -> usize {
    m as usize
}

impl Game {
    pub fn menu_items(&self, m: MenuId) -> Vec<Item> {
        let it = |p, l: u8| Item { patch: p, letter: l, kind: Kind::Normal };
        let empty = || Item { patch: "", letter: 0, kind: Kind::Empty };
        match m {
            MenuId::Main => {
                let mut v = vec![it("M_NGAME", b'n'), it("M_OPTION", b'o'), it("M_LOADG", b'l'), it("M_SAVEG", b's')];
                if !self.commercial() {
                    v.push(it("M_RDTHIS", b'r'));
                }
                v.push(it("M_QUITG", b'q'));
                v
            }
            MenuId::Episode => {
                let mut v = vec![it("M_EPI1", b'k'), it("M_EPI2", b't'), it("M_EPI3", b'i')];
                if self.version >= 8 {
                    v.push(it("M_EPI4", b't'));
                }
                v
            }
            MenuId::Skill => vec![it("M_JKILL", b'i'), it("M_ROUGH", b'h'), it("M_HURT", b'h'), it("M_ULTRA", b'u'), it("M_NMARE", b'n')],
            MenuId::Options => vec![
                it("M_ENDGAM", b'e'),
                it("M_MESSG", b'm'),
                it("M_DETAIL", b'g'),
                Item { patch: "M_SCRNSZ", letter: b's', kind: Kind::Slider(9) },
                empty(),
                Item { patch: "M_MSENS", letter: b'm', kind: Kind::Slider(10) },
                empty(),
                it("M_SVOL", b's'),
            ],
            MenuId::Sound => vec![
                Item { patch: "M_SFXVOL", letter: b's', kind: Kind::Slider(16) },
                empty(),
                Item { patch: "M_MUSVOL", letter: b'm', kind: Kind::Slider(16) },
                empty(),
            ],
            MenuId::Read1 | MenuId::Read2 => vec![Item { patch: "", letter: 0, kind: Kind::Normal }],
        }
    }

    pub fn menu_pos(&self, m: MenuId) -> (i32, i32) {
        match m {
            MenuId::Main => (97, if self.commercial() { 72 } else { 64 }),
            MenuId::Episode | MenuId::Skill => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::Sound => (80, 64),
            MenuId::Read1 => {
                if self.commercial() || self.version >= 8 {
                    (330, if self.commercial() { 165 } else { 175 })
                } else {
                    (280, 185)
                }
            }
            MenuId::Read2 => (330, 175),
        }
    }

    fn menu_prev(&self, m: MenuId) -> Option<MenuId> {
        match m {
            MenuId::Main => None,
            MenuId::Episode => Some(MenuId::Main),
            MenuId::Skill => Some(if self.commercial() { MenuId::Main } else { MenuId::Episode }),
            MenuId::Options => Some(MenuId::Main),
            MenuId::Sound => Some(MenuId::Options),
            MenuId::Read1 => {
                if self.version >= 8 || self.commercial() {
                    None
                } else {
                    Some(MenuId::Main)
                }
            }
            MenuId::Read2 => Some(MenuId::Read1),
        }
    }

    fn menu_sound(&mut self, sfx: i32) {
        self.start_sound(types::SoundOrigin::None, sfx);
    }

    fn menu_setup(&mut self, m: MenuId) {
        self.menu.current = m;
    }

    pub fn menu_start_control_panel(&mut self) {
        if self.menu.active {
            return;
        }
        self.menu.active = true;
        self.menu.current = MenuId::Main;
    }

    fn menu_clear(&mut self) {
        self.menu.active = false;
    }

    fn menu_start_message(&mut self, text: String, q: Option<Answer>) {
        self.menu.message = Some((text, q));
        self.menu.active = true;
    }

    fn menu_save_note(&mut self) {
        self.menu_start_message(SAVE_NOTE.to_string(), None);
    }

    /// Escape on the menu's own ticker: skull animation, delayed quit.
    pub fn menu_ticker(&mut self) {
        if !self.menu.initialized {
            self.menu.initialized = true;
            self.menu.skull_counter = 10;
            self.menu.item_on[idx(MenuId::Skill)] = 2;
        }
        self.menu.time += 1;
        self.menu.skull_counter -= 1;
        if self.menu.skull_counter <= 0 {
            self.menu.which_skull ^= 1;
            self.menu.skull_counter = 8;
        }
        if self.menu.quit_countdown > 0 {
            self.menu.quit_countdown -= 1;
            if self.menu.quit_countdown == 0 {
                self.quit_requested = Some(String::new());
            }
        }
    }

    pub fn menu_quit_request(&mut self) {
        if let Some((_, Some(Answer::Quit))) = self.menu.message {
            self.quit_requested = Some(String::new());
            return;
        }
        self.quit_requested = Some(String::new());
    }

    fn menu_answer(&mut self, a: Answer, yes: bool) {
        match a {
            Answer::Nightmare => {
                if yes {
                    self.menu_open_seed_prompt(4);
                    return;
                }
            }
            Answer::EndGame => {
                if yes {
                    self.menu.current = MenuId::Main;
                    self.start_title();
                }
            }
            Answer::Quit => {
                if yes {
                    if self.netgame {
                        self.quit_requested = Some(String::new());
                    } else {
                        let d1 = [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK];
                        let d2 = [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK];
                        let k = ((self.gametic >> 2) & 7) as usize;
                        let s = if self.commercial() { d2[k] } else { d1[k] };
                        self.menu_sound(s);
                        self.menu.quit_countdown = 52;
                    }
                }
            }
        }
    }

    fn menu_open_seed_prompt(&mut self, skill: i32) {
        self.menu.pending_skill = skill;
        self.menu.seed_prompt = Some(self.suggested_seed().to_string());
        self.menu.active = true;
    }

    fn menu_choose(&mut self, m: MenuId, i: usize) {
        match m {
            MenuId::Main => {
                let mut i = i;
                if self.commercial() && i >= 4 {
                    i += 1;
                }
                match i {
                    0 => {
                        if self.netgame && !self.demoplayback {
                            let t = self.text("note new game in network game");
                            self.menu_start_message(t, None);
                        } else if self.commercial() {
                            self.menu_setup(MenuId::Skill);
                        } else {
                            self.menu_setup(MenuId::Episode);
                        }
                    }
                    1 => self.menu_setup(MenuId::Options),
                    2 | 3 => self.menu_save_note(),
                    4 => self.menu_setup(MenuId::Read1),
                    _ => self.menu_quit_question(),
                }
            }
            MenuId::Episode => {
                if self.edition == Edition::Shareware && i > 0 {
                    let t = self.text("note shareware");
                    self.menu_start_message(t, None);
                    self.menu_setup(MenuId::Read1);
                    return;
                }
                self.menu.epi = i as i32;
                self.menu_setup(MenuId::Skill);
            }
            MenuId::Skill => {
                if i == 4 {
                    let t = self.text("ask nightmare");
                    self.menu_start_message(t, Some(Answer::Nightmare));
                    return;
                }
                self.menu_open_seed_prompt(i as i32);
            }
            MenuId::Options => match i {
                0 => self.menu_end_game(),
                1 => self.menu_change_messages(),
                2 => self.menu_change_detail(),
                7 => self.menu_setup(MenuId::Sound),
                _ => {}
            },
            MenuId::Read1 => {
                if self.commercial() || self.version >= 8 {
                    self.menu_setup(MenuId::Main);
                } else {
                    self.menu_setup(MenuId::Read2);
                }
            }
            MenuId::Read2 => self.menu_setup(MenuId::Main),
            MenuId::Sound => {}
        }
    }

    fn menu_slider(&mut self, m: MenuId, i: usize, dir: i32) {
        match (m, i) {
            (MenuId::Options, 3) => {
                let v = self.screenblocks + dir;
                if (3..=11).contains(&v) {
                    self.screenblocks = v;
                }
                self.hu.border_dirty = 3;
            }
            (MenuId::Options, 5) => self.mouse_sensitivity = (self.mouse_sensitivity + dir).clamp(0, 9),
            (MenuId::Sound, 0) => self.sfx_volume = (self.sfx_volume + dir).clamp(0, 15),
            (MenuId::Sound, 2) => self.music_volume = (self.music_volume + dir).clamp(0, 15),
            _ => {}
        }
    }

    pub fn slider_value(&self, m: MenuId, i: usize) -> i32 {
        match (m, i) {
            (MenuId::Options, 3) => self.screenblocks - 3,
            (MenuId::Options, 5) => self.mouse_sensitivity,
            (MenuId::Sound, 0) => self.sfx_volume,
            (MenuId::Sound, 2) => self.music_volume,
            _ => 0,
        }
    }

    fn menu_end_game(&mut self) {
        if !self.usergame {
            self.menu_sound(SFX_OOF);
            return;
        }
        if self.netgame {
            let t = self.text("note end network game");
            self.menu_start_message(t, None);
            return;
        }
        let t = self.text("ask end game");
        self.menu_start_message(t, Some(Answer::EndGame));
    }

    fn menu_change_messages(&mut self) {
        self.show_messages = !self.show_messages;
        self.priority_message(if self.show_messages { "messages on" } else { "messages off" });
    }

    fn menu_change_detail(&mut self) {
        self.detail_low = !self.detail_low;
        self.hu.border_dirty = 3;
        let k = if self.detail_low { "low detail" } else { "high detail" };
        let t = self.text(k);
        self.players[self.consoleplayer].message = Some(t);
    }

    fn menu_quit_question(&mut self) {
        let k = self.gametic % 8;
        let key = if self.commercial() { format!("quit Doom II {}", k) } else { format!("quit Doom I {}", k) };
        let t = format!("{}\n\n{}", self.text(&key), self.text("quit ending"));
        self.menu_start_message(t, Some(Answer::Quit));
    }

    fn seed_prompt_key(&mut self, k: i32) {
        let Some(mut s) = self.menu.seed_prompt.clone() else { return };
        match k {
            0x30..=0x39 => {
                if s.len() < 9 {
                    if s == "0" {
                        s.clear();
                    }
                    s.push(k as u8 as char);
                }
                self.menu.seed_prompt = Some(s);
                self.menu_sound(SFX_PSTOP);
            }
            KEY_BACKSPACE => {
                s.pop();
                self.menu.seed_prompt = Some(s);
                self.menu_sound(SFX_PSTOP);
            }
            KEY_ENTER => {
                let seed: u32 = s.parse().unwrap_or(0);
                self.menu.seed_prompt = None;
                self.menu_clear();
                let epi = if self.commercial() { 1 } else { self.menu.epi + 1 };
                let skill = self.menu.pending_skill;
                self.defer_init_new(skill, epi, 1, seed, false);
                self.menu_sound(SFX_PISTOL);
            }
            KEY_ESCAPE => {
                self.menu.seed_prompt = None;
                self.menu_clear();
                self.menu_sound(SFX_SWTCHX);
            }
            _ => {}
        }
    }

    /// Turns mouse and joystick reports into keys for the menu.
    fn menu_translate(&mut self, ev: Event) -> Option<i32> {
        match ev {
            Event::KeyDown(k) => Some(k),
            Event::Joy(b, x, y) => {
                let mut key = None;
                if y < 0 {
                    key = Some(KEY_UPARROW);
                } else if y > 0 {
                    key = Some(KEY_DOWNARROW);
                }
                if x < 0 {
                    key = Some(KEY_LEFTARROW);
                } else if x > 0 {
                    key = Some(KEY_RIGHTARROW);
                }
                let question = matches!(self.menu.message, Some((_, Some(_))));
                if b & 1 != 0 {
                    key = Some(if question { b'y' as i32 } else { KEY_ENTER });
                }
                if b & 2 != 0 {
                    key = Some(if question {
                        b'n' as i32
                    } else if self.menu.seed_prompt.is_some() {
                        KEY_ESCAPE
                    } else {
                        KEY_BACKSPACE
                    });
                }
                key
            }
            Event::Mouse(b, dx, dy) => {
                let mut key = None;
                if self.menu.time > self.menu.mousewait {
                    self.menu.mouse_acc_y += dy;
                    if self.menu.mouse_acc_y < -30 {
                        key = Some(KEY_DOWNARROW);
                        self.menu.mousewait = self.menu.time + 5;
                        self.menu.mouse_acc_y = 0;
                    } else if self.menu.mouse_acc_y > 30 {
                        key = Some(KEY_UPARROW);
                        self.menu.mousewait = self.menu.time + 5;
                        self.menu.mouse_acc_y = 0;
                    }
                    self.menu.mouse_acc_x += dx;
                    if self.menu.mouse_acc_x < -30 {
                        key = Some(KEY_LEFTARROW);
                        self.menu.mousewait = self.menu.time + 5;
                        self.menu.mouse_acc_x = 0;
                    } else if self.menu.mouse_acc_x > 30 {
                        key = Some(KEY_RIGHTARROW);
                        self.menu.mousewait = self.menu.time + 5;
                        self.menu.mouse_acc_x = 0;
                    }
                    if b & 1 != 0 {
                        key = Some(KEY_ENTER);
                        self.menu.mousewait = self.menu.time + 15;
                    }
                    if b & 2 != 0 {
                        key = Some(if self.menu.seed_prompt.is_some() { KEY_ESCAPE } else { KEY_BACKSPACE });
                        self.menu.mousewait = self.menu.time + 15;
                    }
                }
                key
            }
            _ => None,
        }
    }

    pub fn menu_responder(&mut self, ev: Event) -> bool {
        let joy_or_mouse = matches!(ev, Event::Joy(..) | Event::Mouse(..));
        if joy_or_mouse && !self.menu.active {
            return false;
        }
        let Some(key) = self.menu_translate(ev) else { return false };
        if self.menu.seed_prompt.is_some() {
            self.seed_prompt_key(key);
            return true;
        }
        if let Some((_, q)) = self.menu.message.clone() {
            match q {
                Some(a) => {
                    if !(key == b' ' as i32 || key == b'n' as i32 || key == b'y' as i32 || key == KEY_ESCAPE) {
                        return false;
                    }
                    self.menu.message = None;
                    self.menu_answer(a, key == b'y' as i32);
                    if self.menu.seed_prompt.is_some() {
                        return true;
                    }
                }
                None => {
                    self.menu.message = None;
                }
            }
            self.menu_clear();
            if !(a_quit_yes(q, key)) {
                self.menu_sound(SFX_SWTCHX);
            }
            return true;
        }
        if self.devparm && key == KEY_F1 {
            self.gameaction = GameAction::Screenshot;
            return true;
        }
        if !self.menu.active {
            match key {
                KEY_MINUS | KEY_EQUALS => {
                    if self.automapactive {
                        return false;
                    }
                    let d = if key == KEY_MINUS { -1 } else { 1 };
                    let v = self.screenblocks + d;
                    if (3..=11).contains(&v) {
                        self.screenblocks = v;
                    }
                    self.hu.border_dirty = 3;
                    self.menu_sound(SFX_STNMOV);
                    return true;
                }
                KEY_F1 => {
                    self.menu_start_control_panel();
                    self.menu.current = MenuId::Read1;
                    self.menu_sound(SFX_SWTCHN);
                    return true;
                }
                KEY_F2 | KEY_F3 | KEY_F6 | KEY_F9 => {
                    if key == KEY_F2 || key == KEY_F3 {
                        self.menu_start_control_panel();
                    }
                    self.menu_sound(SFX_SWTCHN);
                    self.menu_save_note();
                    return true;
                }
                KEY_F4 => {
                    self.menu_start_control_panel();
                    self.menu.current = MenuId::Sound;
                    self.menu.item_on[idx(MenuId::Sound)] = 0;
                    self.menu_sound(SFX_SWTCHN);
                    return true;
                }
                KEY_F5 => {
                    self.menu_change_detail();
                    self.menu_sound(SFX_SWTCHN);
                    return true;
                }
                KEY_F7 => {
                    self.menu_sound(SFX_SWTCHN);
                    self.menu_end_game();
                    return true;
                }
                KEY_F8 => {
                    self.menu_change_messages();
                    self.menu_sound(SFX_SWTCHN);
                    return true;
                }
                KEY_F10 => {
                    self.menu_sound(SFX_SWTCHN);
                    self.menu_quit_question();
                    return true;
                }
                KEY_F11 => {
                    self.usegamma = (self.usegamma + 1) % 5;
                    let t = self.text(&format!("gamma {}", self.usegamma));
                    self.players[self.consoleplayer].message = Some(t);
                    self.hu.gamma_reset_palette = true;
                    return true;
                }
                KEY_ESCAPE => {
                    self.menu_start_control_panel();
                    self.menu_sound(SFX_SWTCHN);
                    return true;
                }
                _ => return false,
            }
        }
        // the menu is open
        let m = self.menu.current;
        let items = self.menu_items(m);
        let n = items.len();
        let mut on = self.menu.item_on[idx(m)].min(n - 1);
        match key {
            KEY_DOWNARROW => {
                loop {
                    on = if on + 1 >= n { 0 } else { on + 1 };
                    self.menu_sound(SFX_PSTOP);
                    if items[on].kind != Kind::Empty {
                        break;
                    }
                }
                self.menu.item_on[idx(m)] = on;
            }
            KEY_UPARROW => {
                loop {
                    on = if on == 0 { n - 1 } else { on - 1 };
                    self.menu_sound(SFX_PSTOP);
                    if items[on].kind != Kind::Empty {
                        break;
                    }
                }
                self.menu.item_on[idx(m)] = on;
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if let Kind::Slider(_) = items[on].kind {
                    self.menu_sound(SFX_STNMOV);
                    self.menu_slider(m, on, if key == KEY_LEFTARROW { -1 } else { 1 });
                }
            }
            KEY_ENTER => {
                self.menu.item_on[idx(m)] = on;
                match items[on].kind {
                    Kind::Slider(_) => {
                        self.menu_slider(m, on, 1);
                        self.menu_sound(SFX_STNMOV);
                    }
                    Kind::Normal => {
                        self.menu_choose(m, on);
                        self.menu_sound(SFX_PISTOL);
                    }
                    Kind::Empty => {}
                }
            }
            KEY_ESCAPE => {
                self.menu.item_on[idx(m)] = on;
                self.menu_clear();
                self.menu_sound(SFX_SWTCHX);
            }
            KEY_BACKSPACE => {
                self.menu.item_on[idx(m)] = on;
                if let Some(p) = self.menu_prev(m) {
                    self.menu.current = p;
                    self.menu_sound(SFX_SWTCHN);
                }
            }
            _ => {
                let c = (key as u8).to_ascii_lowercase();
                let found = (on + 1..n).chain(0..=on).find(|&i| items[i].letter == c && items[i].kind != Kind::Empty);
                match found {
                    Some(i) => {
                        self.menu.item_on[idx(m)] = i;
                        self.menu_sound(SFX_PSTOP);
                    }
                    None => return false,
                }
            }
        }
        true
    }
}

fn a_quit_yes(q: Option<Answer>, key: i32) -> bool {
    q == Some(Answer::Quit) && key == b'y' as i32
}
