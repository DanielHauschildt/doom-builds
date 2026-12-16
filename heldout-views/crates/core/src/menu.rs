//! Chapter 10 §4: menus, notes and questions. Drawing is in the render crate.
use crate::game::Event;
use crate::settings::*;
use crate::sound::Src;
use crate::tables::*;
use crate::wad::i16le;
use crate::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum MenuId { Main, Episode, Skill, Options, Sound, Load, Save, Help1, Help2 }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ask { Note, QuickSave, QuickLoad, EndGame, Quit, Nightmare }
#[derive(Clone, Copy, PartialEq)]
pub enum Item { Empty, Normal, Slider }

pub struct Menu {
    pub active: bool,
    pub cur: MenuId,
    pub on: usize,
    last: [usize; 9],
    pub skull: usize,
    skull_count: i32,
    pub ask: Option<(String, Ask)>,
    pub typing: Option<usize>,
    old_desc: String,
    pub desc: [String; 6],
    exists: [bool; 6],
    quick: i32,
    episode: i32,
    /// counts requests to set the view size or detail (§0.5)
    pub view_changes: u32,
    /// yes to quitting with a sound: the program ends 1.5 seconds later
    pub quit_wait: bool,
    mouse: (i32, i32),
    mouse_wait: i32,
    clock: i32,
}
impl Default for Menu {
    fn default() -> Self {
        Menu { active: false, cur: MenuId::Main, on: 0, last: [0, 0, 2, 0, 0, 0, 0, 0, 0], skull: 0, skull_count: 10, ask: None, typing: None, old_desc: String::new(),
            desc: Default::default(), exists: [false; 6], quick: -1, episode: 0, view_changes: 0, quit_wait: false, mouse: (0, 0), mouse_wait: 0, clock: 0 }
    }
}
impl Game {
    /// Graphic, letter and kind of each item.
    pub fn menu_items(&self, m: MenuId) -> Vec<(&'static str, u8, Item)> {
        use Item::*;
        let d2 = self.doom2();
        match m {
            MenuId::Main => {
                let mut v = vec![("M_NGAME", b'n', Normal), ("M_OPTION", b'o', Normal), ("M_LOADG", b'l', Normal), ("M_SAVEG", b's', Normal), ("M_RDTHIS", b'r', Normal), ("M_QUITG", b'q', Normal)];
                if d2 {
                    v.remove(4);
                }
                v
            }
            MenuId::Episode => {
                let mut v = vec![("M_EPI1", b'k', Normal), ("M_EPI2", b't', Normal), ("M_EPI3", b'i', Normal), ("M_EPI4", b't', Normal)];
                if self.version < Version::Ultimate {
                    v.pop();
                }
                v
            }
            MenuId::Skill => vec![("M_JKILL", b'i', Normal), ("M_ROUGH", b'h', Normal), ("M_HURT", b'h', Normal), ("M_ULTRA", b'u', Normal), ("M_NMARE", b'n', Normal)],
            MenuId::Options => vec![("M_ENDGAM", b'e', Normal), ("M_MESSG", b'm', Normal), ("M_DETAIL", b'g', Normal), ("M_SCRNSZ", b's', Slider), ("", 0, Empty),
                ("M_MSENS", b'm', Slider), ("", 0, Empty), ("M_SVOL", b's', Normal)],
            MenuId::Sound => vec![("M_SFXVOL", b's', Slider), ("", 0, Empty), ("M_MUSVOL", b'm', Slider), ("", 0, Empty)],
            MenuId::Load | MenuId::Save => (0..6).map(|i| ("", b'1' + i, Normal)).collect(),
            MenuId::Help1 | MenuId::Help2 => vec![("", 0, Normal)],
        }
    }
    pub fn menu_pos(&self, m: MenuId) -> (i32, i32) {
        match m {
            MenuId::Main => (97, if self.doom2() { 72 } else { 64 }),
            MenuId::Episode | MenuId::Skill => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::Sound => (80, 64),
            MenuId::Load | MenuId::Save => (80, 54),
            MenuId::Help1 | MenuId::Help2 => { let s = self.help_page(m == MenuId::Help2).1; (s.0 + 32, s.1 + 5) }
        }
    }
    /// Graphic and place of the skull of a help page (§4.6).
    pub fn help_page(&self, second: bool) -> (&'static str, (i32, i32)) {
        if self.doom2() && self.version < Version::Final {
            ("HELP", (298, 160))
        } else if self.version >= Version::Final && self.version != Version::Chex {
            ("HELP", (298, 170))
        } else if self.version >= Version::Ultimate || second {
            ("HELP1", (298, 170))
        } else {
            ("HELP2", (248, 180))
        }
    }
    fn menu_before(&self, m: MenuId) -> Option<MenuId> {
        match m {
            MenuId::Main => None,
            MenuId::Skill if !self.doom2() => Some(MenuId::Episode),
            MenuId::Sound => Some(MenuId::Options),
            MenuId::Help2 => Some(MenuId::Help1),
            MenuId::Help1 if self.version >= Version::Ultimate => None,
            _ => Some(MenuId::Main),
        }
    }
    pub fn text_width(&self, t: &str) -> i32 {
        t.bytes().map(|c| {
            let c = c.to_ascii_uppercase();
            if (33..=95).contains(&c) { self.wad.find(&format!("STCFN{c:03}")).map_or(4, |l| i16le(self.wad.data(l), 0) as i32) } else { 4 }
        }).sum()
    }
    /// Once per time step.
    pub fn menu_tick(&mut self) {
        let m = &mut self.menu;
        m.clock += 1;
        m.skull_count -= 1;
        if m.skull_count <= 0 {
            m.skull ^= 1;
            m.skull_count = 8;
        }
    }
    fn click(&mut self, s: i32) { self.sound(Src::None, s); }
    fn set_menu(&mut self, m: MenuId) {
        self.menu.cur = m;
        self.menu.on = self.menu.last[m as usize].min(self.menu_items(m).len() - 1);
    }
    pub fn open_menu(&mut self) {
        if !self.menu.active {
            self.menu.active = true;
            self.set_menu(MenuId::Main);
        }
    }
    fn close_menu(&mut self) { self.menu.active = false; }
    fn question(&mut self, text: String, a: Ask) {
        self.menu.active = true;
        self.menu.ask = Some((text, a));
    }
    fn note(&mut self, key: &str) {
        let t = self.text(key);
        self.question(t, Ask::Note);
    }
    fn read_descriptions(&mut self) {
        for i in 0..6 {
            let d = self.store.read(&format!("doomsav{i}.dsg"));
            match d {
                Some(d) if d.len() >= 24 => {
                    self.menu.desc[i] = d[..24].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
                    self.menu.exists[i] = true;
                }
                _ => {
                    self.menu.desc[i] = "empty slot".into();
                    self.menu.exists[i] = false;
                }
            }
        }
    }
    fn do_menu_save(&mut self, slot: usize) {
        self.save_slot = slot as i32;
        self.save_desc = self.menu.desc[slot].clone();
        self.input.send_save = true;
        self.close_menu();
        if self.menu.quick == -2 {
            self.menu.quick = slot as i32;
        }
    }
    fn load_item(&mut self) {
        if self.netgame {
            return self.note("note load in network game");
        }
        self.read_descriptions();
        self.set_menu(MenuId::Load);
    }
    fn save_item(&mut self) {
        if !self.usergame {
            return self.note("note save without game");
        }
        if self.phase != Phase::Level {
            return;
        }
        self.read_descriptions();
        self.set_menu(MenuId::Save);
    }
    fn end_item(&mut self) {
        if !self.usergame {
            self.click(SFX_OOF);
        } else if self.netgame {
            self.note("note end network game");
        } else {
            let t = self.text("ask end game");
            self.question(t, Ask::EndGame);
        }
    }
    fn messages_item(&mut self) {
        self.set.show_messages = (self.set.show_messages == 0) as i32;
        let t = if self.set.show_messages != 0 { "messages on" } else { "messages off" };
        self.say(self.localplayer, t);
        self.hu.priority = true;
    }
    fn detail_item(&mut self) {
        self.set.detaillevel ^= 1;
        self.menu.view_changes += 1;
        self.say(self.localplayer, if self.set.detaillevel == 0 { "high detail" } else { "low detail" });
    }
    fn size_item(&mut self, d: i32) {
        self.set.screenblocks = (self.set.screenblocks + d).clamp(3, 11);
        self.menu.view_changes += 1;
    }
    fn quit_item(&mut self) {
        let k = format!("quit Doom {} {}", if self.doom2() { "II" } else { "I" }, self.gametic & 7);
        let t = format!("{}\n\n{}", self.text(&k), self.text("quit ending"));
        self.question(t, Ask::Quit);
    }
    fn quick_save(&mut self) {
        if !self.usergame {
            return self.click(SFX_OOF);
        }
        if self.phase != Phase::Level {
            return;
        }
        if self.menu.quick < 0 {
            self.open_menu();
            self.read_descriptions();
            self.set_menu(MenuId::Save);
            self.menu.quick = -2;
            return;
        }
        let t = self.text("ask quicksave").replacen("%s", &self.menu.desc[self.menu.quick as usize], 1);
        self.question(t, Ask::QuickSave);
    }
    fn quick_load(&mut self) {
        if self.netgame {
            return self.note("note quickload in network game");
        }
        if self.menu.quick < 0 {
            return self.note("note no quicksave slot");
        }
        let t = self.text("ask quickload").replacen("%s", &self.menu.desc[self.menu.quick as usize], 1);
        self.question(t, Ask::QuickLoad);
    }
    fn help_item(&mut self) { self.set_menu(MenuId::Help1); }
    fn new_from_menu(&mut self, skill: i32) {
        self.new_game = (skill, self.menu.episode + 1, 1);
        self.pending = Pending::NewGame;
        self.close_menu();
    }
    fn answered(&mut self, a: Ask) {
        match a {
            Ask::Note => {}
            Ask::QuickSave => {
                self.do_menu_save(self.menu.quick as usize);
                self.click(SFX_SWTCHX);
            }
            Ask::QuickLoad => {
                self.pending = Pending::Load(self.menu.quick);
                self.click(SFX_SWTCHX);
            }
            Ask::EndGame => {
                self.menu.last[self.menu.cur as usize] = self.menu.on;
                self.end_game();
            }
            Ask::Nightmare => self.new_from_menu(4),
            Ask::Quit => {
                if !self.netgame {
                    let t = (self.gametic >> 2) & 7;
                    let s = if self.doom2() {
                        [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK]
                    } else {
                        [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK]
                    }[t as usize];
                    self.click(s);
                    self.menu.quit_wait = true;
                }
                self.quit = true;
            }
        }
    }
    /// Enter, or a step on a slider.
    fn choose(&mut self, dir: i32) {
        let on = self.menu.on;
        match self.menu.cur {
            MenuId::Main => match if self.doom2() && on == 4 { 5 } else { on } {
                0 => {
                    if self.netgame && !self.demo.playing {
                        self.note("note new game in network game")
                    } else {
                        self.set_menu(if self.doom2() || self.version == Version::Chex { MenuId::Skill } else { MenuId::Episode })
                    }
                }
                1 => self.set_menu(MenuId::Options),
                2 => self.load_item(),
                3 => self.save_item(),
                4 => self.help_item(),
                _ => self.quit_item(),
            },
            MenuId::Episode => {
                if self.edition == Edition::Shareware && on > 0 {
                    self.note("note shareware");
                    self.set_menu(MenuId::Help1);
                } else {
                    self.menu.episode = on as i32;
                    self.set_menu(MenuId::Skill);
                }
            }
            MenuId::Skill => {
                if self.doom2() {
                    self.menu.episode = 0;
                }
                if on == 4 {
                    let t = self.text("ask nightmare");
                    self.question(t, Ask::Nightmare);
                } else {
                    self.new_from_menu(on as i32);
                }
            }
            MenuId::Options => match on {
                0 => self.end_item(),
                1 => self.messages_item(),
                2 => self.detail_item(),
                3 => self.size_item(dir),
                5 => self.set.mouse_sensitivity = if dir > 0 { (self.set.mouse_sensitivity + 1).min(self.set.mouse_sensitivity.max(9)) } else { (self.set.mouse_sensitivity - 1).max(0) },
                _ => self.set_menu(MenuId::Sound),
            },
            MenuId::Sound => {
                let v = if on == 0 { &mut self.set.sfx_volume } else { &mut self.set.music_volume };
                *v = (*v + dir).clamp(0, 15);
            }
            MenuId::Load => {
                self.pending = Pending::Load(on as i32);
                self.close_menu();
            }
            MenuId::Save => {
                self.menu.typing = Some(on);
                self.menu.old_desc = self.menu.desc[on].clone();
                if !self.menu.exists[on] {
                    self.menu.desc[on].clear();
                }
            }
            MenuId::Help1 => {
                let two = !self.doom2() && self.version < Version::Ultimate;
                self.set_menu(if two { MenuId::Help2 } else { MenuId::Main })
            }
            MenuId::Help2 => self.set_menu(MenuId::Main),
        }
    }
    fn mouse_key(&mut self, buttons: u32, dx: i32, dy: i32) -> Option<i32> {
        let m = &mut self.menu;
        if !m.active || m.mouse_wait >= m.clock {
            return None;
        }
        let mut key = None;
        m.mouse.1 += dy;
        if m.mouse.1 < -30 {
            key = Some(KEY_DOWN);
            m.mouse.1 = 0;
        } else if m.mouse.1 > 30 {
            key = Some(KEY_UP);
            m.mouse.1 = 0;
        }
        m.mouse.0 += dx;
        if m.mouse.0 < -30 {
            key = Some(KEY_LEFT);
            m.mouse.0 = 0;
        } else if m.mouse.0 > 30 {
            key = Some(KEY_RIGHT);
            m.mouse.0 = 0;
        }
        if key.is_some() {
            m.mouse_wait = m.clock + 5;
        }
        if buttons & 1 != 0 {
            key = Some(KEY_ENTER);
            m.mouse_wait = m.clock + 15;
        }
        if buttons & 2 != 0 {
            key = Some(KEY_BACKSPACE);
            m.mouse_wait = m.clock + 15;
        }
        key
    }
    pub fn menu_responder(&mut self, ev: &Event) -> bool {
        let key = match *ev {
            Event::Close => {
                if matches!(self.menu.ask, Some((_, Ask::Quit))) {
                    self.answered(Ask::Quit);
                } else {
                    self.click(SFX_SWTCHN);
                    self.quit_item();
                }
                return true;
            }
            Event::Down(k) => k,
            Event::Mouse { buttons, dx, dy } => match self.mouse_key(buttons, dx, dy) { Some(k) => k, None => return false },
            Event::Up(_) => return false,
        };
        if let Some(i) = self.menu.typing {
            self.type_key(i, key);
            return true;
        }
        if let Some((_, a)) = self.menu.ask {
            if a != Ask::Note && ![32, KEY_ESCAPE, 'y' as i32, 'n' as i32].contains(&key) {
                return false;
            }
            self.menu.ask = None;
            if a != Ask::Note && key == 'y' as i32 {
                self.answered(a);
            }
            self.menu.active = false;
            self.click(SFX_SWTCHX);
            return true;
        }
        if key == KEY_F1 && self.opt.devparm {
            self.pending = Pending::Screenshot;
            return true;
        }
        if !self.menu.active {
            return self.function_key(key);
        }
        let items = self.menu_items(self.menu.cur);
        let n = items.len();
        match key {
            KEY_DOWN | KEY_UP => loop {
                self.menu.on = (self.menu.on + if key == KEY_DOWN { 1 } else { n - 1 }) % n;
                self.click(SFX_PSTOP);
                if items[self.menu.on].2 != Item::Empty {
                    break;
                }
            },
            KEY_LEFT | KEY_RIGHT => {
                if items[self.menu.on].2 == Item::Slider {
                    self.click(SFX_STNMOV);
                    self.choose(if key == KEY_RIGHT { 1 } else { -1 });
                }
            }
            KEY_ENTER => {
                let on = self.menu.on;
                let usable = items[on].2 != Item::Empty && !(self.menu.cur == MenuId::Load && !self.menu.exists[on]);
                if usable {
                    self.menu.last[self.menu.cur as usize] = on;
                    self.choose(1);
                    self.click(if items[on].2 == Item::Slider { SFX_STNMOV } else { SFX_PISTOL });
                }
            }
            KEY_ESCAPE => {
                self.menu.last[self.menu.cur as usize] = self.menu.on;
                self.close_menu();
                self.click(SFX_SWTCHX);
            }
            KEY_BACKSPACE => {
                self.menu.last[self.menu.cur as usize] = self.menu.on;
                if let Some(m) = self.menu_before(self.menu.cur) {
                    self.set_menu(m);
                    self.click(SFX_SWTCHN);
                }
            }
            _ => {
                let on = self.menu.on;
                let hit = (on + 1..n).chain(0..=on).find(|&i| items[i].1 != 0 && items[i].1 as i32 == key);
                let Some(i) = hit else { return false };
                self.menu.on = i;
                self.click(SFX_PSTOP);
            }
        }
        true
    }
    fn type_key(&mut self, i: usize, key: i32) {
        match key {
            KEY_BACKSPACE => {
                self.menu.desc[i].pop();
            }
            KEY_ESCAPE => {
                self.menu.typing = None;
                self.menu.desc[i] = std::mem::take(&mut self.menu.old_desc);
            }
            KEY_ENTER => {
                self.menu.typing = None;
                if !self.menu.desc[i].is_empty() {
                    self.do_menu_save(i);
                }
            }
            _ => {
                let c = if (97..=122).contains(&key) { key - 32 } else { key };
                if (32..=95).contains(&c) && self.menu.desc[i].len() < 23 && self.text_width(&self.menu.desc[i]) < 176 {
                    self.menu.desc[i].push(c as u8 as char);
                }
            }
        }
    }
    fn function_key(&mut self, key: i32) -> bool {
        match key {
            45 | 61 => {
                if self.am.active || self.hu.chat {
                    return false;
                }
                self.size_item(if key == 61 { 1 } else { -1 });
                self.click(SFX_STNMOV);
            }
            KEY_F1 => {
                self.open_menu();
                self.help_item();
                self.click(SFX_SWTCHN);
            }
            KEY_F2 => {
                self.open_menu();
                self.click(SFX_SWTCHN);
                self.save_item();
            }
            KEY_F3 => {
                self.open_menu();
                self.click(SFX_SWTCHN);
                self.load_item();
            }
            KEY_F4 => {
                self.open_menu();
                self.set_menu(MenuId::Sound);
                self.menu.on = 0;
                self.click(SFX_SWTCHN);
            }
            KEY_F5 => {
                self.detail_item();
                self.click(SFX_SWTCHN);
            }
            KEY_F6 => {
                self.click(SFX_SWTCHN);
                self.quick_save();
            }
            KEY_F7 => {
                self.click(SFX_SWTCHN);
                self.end_item();
            }
            KEY_F8 => {
                self.messages_item();
                self.click(SFX_SWTCHN);
            }
            KEY_F9 => {
                self.click(SFX_SWTCHN);
                self.quick_load();
            }
            KEY_F10 => {
                self.click(SFX_SWTCHN);
                self.quit_item();
            }
            KEY_F11 => {
                self.set.usegamma = (self.set.usegamma + 1) % 5;
                self.say(self.localplayer, ["gamma 0", "gamma 1", "gamma 2", "gamma 3", "gamma 4"][self.set.usegamma as usize]);
                self.pal_shown = 0;
            }
            KEY_ESCAPE => {
                self.open_menu();
                self.click(SFX_SWTCHN);
            }
            _ => return false,
        }
        true
    }
}
