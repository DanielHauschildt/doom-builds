//! Menus, notes and questions (chapter 10 §4).
use super::canvas::{font_height, width, Canvas};
use super::input::Event;
use super::settings::key;
use crate::app::App;
use crate::game::sound::Org;
use crate::game::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Id {
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Load,
    Save,
    /// the first and the second help page
    Help,
    Help2,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ask {
    Nightmare,
    EndGame,
    QuickSave,
    QuickLoad,
    Quit,
}

pub struct Menu {
    pub open: bool,
    pub id: Id,
    item: usize,
    stored: [usize; 9],
    /// a note, or a question
    pub note: Option<(String, Option<Ask>)>,
    skull: bool,
    skullcount: i32,
    typing: Option<(String, String)>,
    descs: Vec<Option<String>>,
    /// slot for quick saves; −2: the next saved game decides
    quick: i32,
    episode: i32,
    /// opened by F1
    by_key: bool,
    /// time until the program ends
    pub leaving: Option<i32>,
    wait: i32,
    mx: i32,
    my: i32,
    buttons: u32,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            open: false, id: Id::Main, item: 0, stored: [0, 0, 2, 0, 0, 0, 0, 0, 0], note: None, skull: false, skullcount: 10, typing: None,
            descs: vec![None; 6], quick: -1, episode: 1, by_key: false, leaving: None, wait: 0, mx: 0, my: 0, buttons: 0,
        }
    }
}

impl Menu {
    pub fn active(&self) -> bool {
        self.open || self.note.is_some()
    }
    pub fn tic(&mut self) {
        self.wait -= 1;
        self.skullcount -= 1;
        if self.skullcount <= 0 {
            self.skull = !self.skull;
            self.skullcount = 8;
        }
    }
    pub fn help(&self) -> bool {
        self.open && matches!(self.id, Id::Help | Id::Help2) && self.note.is_none()
    }
}

impl App {
    /// Items of a menu: graphic, letter. No letter: empty; an upper-case letter marks a slider.
    fn items(&self, id: Id) -> Vec<(&'static str, char)> {
        match id {
            Id::Main if self.g.doom2() => vec![("M_NGAME", 'n'), ("M_OPTION", 'o'), ("M_LOADG", 'l'), ("M_SAVEG", 's'), ("M_QUITG", 'q')],
            Id::Main => vec![("M_NGAME", 'n'), ("M_OPTION", 'o'), ("M_LOADG", 'l'), ("M_SAVEG", 's'), ("M_RDTHIS", 'r'), ("M_QUITG", 'q')],
            Id::Episode => {
                let mut v = vec![("M_EPI1", 'k'), ("M_EPI2", 't'), ("M_EPI3", 'i'), ("M_EPI4", 't')];
                if self.g.version < Version::Ultimate {
                    v.pop();
                }
                v
            }
            Id::Skill => vec![("M_JKILL", 'i'), ("M_ROUGH", 'h'), ("M_HURT", 'h'), ("M_ULTRA", 'u'), ("M_NMARE", 'n')],
            Id::Options => vec![("M_ENDGAM", 'e'), ("M_MESSG", 'm'), ("M_DETAIL", 'g'), ("M_SCRNSZ", 'S'), ("", ' '), ("M_MSENS", 'M'), ("", ' '), ("M_SVOL", 's')],
            Id::Sound => vec![("M_SFXVOL", 'S'), ("", ' '), ("M_MUSVOL", 'M'), ("", ' ')],
            Id::Load | Id::Save => "123456".chars().map(|c| ("", c)).collect(),
            Id::Help | Id::Help2 => vec![("", '\0')],
        }
    }
    fn place(&self, id: Id) -> (i32, i32) {
        match id {
            Id::Main => (97, if self.g.doom2() { 72 } else { 64 }),
            Id::Episode | Id::Skill => (48, 63),
            Id::Options => (60, 37),
            Id::Sound => (80, 64),
            Id::Load | Id::Save => (80, 54),
            Id::Help | Id::Help2 => (0, 0),
        }
    }
    fn before(&self, id: Id) -> Option<Id> {
        match id {
            Id::Main => None,
            Id::Skill if !self.g.doom2() => Some(Id::Episode),
            Id::Sound => Some(Id::Options),
            Id::Help2 => Some(Id::Help),
            Id::Help if self.g.version >= Version::Ultimate => None,
            _ => Some(Id::Main),
        }
    }
    fn beep(&mut self, name: &str) {
        if let Some(i) = tables::SFX.iter().position(|s| s.0 == name) {
            self.g.sound(Org::None, i as i32);
        }
    }
    fn go(&mut self, id: Id) {
        self.menu.id = id;
        self.menu.item = self.menu.stored[id as usize];
    }
    pub fn open_menu(&mut self) {
        if !self.menu.open {
            self.menu.open = true;
            self.go(Id::Main);
        }
    }
    fn note(&mut self, text: &str, ask: Option<Ask>) {
        let t = self.g.text(text);
        self.menu.note = Some((t, ask));
    }
    fn own_game(&self) -> bool {
        self.g.usergame && !self.g.demo.playing
    }
    fn level(&self) -> bool {
        self.g.phase == Phase::Level
    }
    fn say(&mut self, key: &str) {
        let t = self.g.text(key);
        self.g.players[self.g.consoleplayer].message = Some(t);
    }

    fn read_descs(&mut self) {
        self.menu.descs = (0..6)
            .map(|i| {
                let d = std::fs::read(self.g.save_path(i)).ok()?;
                (d.len() >= 24).then(|| d[..24].iter().take_while(|c| **c != 0).map(|&c| c as char).collect())
            })
            .collect();
    }

    fn slider(&mut self, up: bool) {
        let step = |v: i32, lo: i32, hi: i32| if up { (v + 1).min(hi) } else { (v - 1).max(lo) };
        match (self.menu.id, self.menu.item) {
            (Id::Options, 3) => self.resize(up),
            (Id::Options, _) => {
                let v = step(self.set.num("mouse_sensitivity"), 0, 9);
                self.set.set("mouse_sensitivity", v);
            }
            (_, 0) => {
                self.g.snd.sfx_volume = step(self.g.snd.sfx_volume, 0, 15);
                self.set.set("sfx_volume", self.g.snd.sfx_volume);
            }
            _ => {
                self.g.snd.music_volume = step(self.g.snd.music_volume, 0, 15);
                self.set.set("music_volume", self.g.snd.music_volume);
            }
        }
    }
    fn resize(&mut self, up: bool) {
        let v = self.set.num("screenblocks");
        self.set.set("screenblocks", (v + if up { 1 } else { -1 }).clamp(3, 11));
        self.size_changed = true;
    }
    fn quick_save(&mut self) {
        if !self.own_game() {
            return self.beep("oof");
        }
        if !self.level() {
            return;
        }
        if self.menu.quick < 0 {
            self.menu.open = true;
            self.read_descs();
            self.go(Id::Save);
            self.menu.quick = -2;
            return;
        }
        self.read_descs();
        let d = self.slot_text(self.menu.quick as usize);
        let t = self.g.text("ask quicksave").replacen("%s", &d, 1);
        self.menu.note = Some((t, Some(Ask::QuickSave)));
    }
    fn slot_text(&self, i: usize) -> String {
        self.menu.descs[i].clone().unwrap_or_else(|| "empty slot".into())
    }
    fn save_in(&mut self, slot: i32) {
        self.g.save.desc = self.slot_text(slot as usize);
        self.input.save = Some(slot);
        if self.menu.quick == -2 {
            self.menu.quick = slot;
        }
    }
    fn load_from(&mut self, slot: i32) {
        self.g.save.load_slot = slot;
        self.g.pending = Pending::LoadGame;
    }
    fn messages(&mut self) {
        self.hud.show = !self.hud.show;
        self.set.set("show_messages", self.hud.show as i32);
        self.say(if self.hud.show { "messages on" } else { "messages off" });
        self.hud.priority = true;
    }
    fn detail(&mut self) {
        let v = 1 - self.set.num("detaillevel").clamp(0, 1);
        self.set.set("detaillevel", v);
        self.size_changed = true;
        self.say(if v == 0 { "high detail" } else { "low detail" });
    }
    fn end_game(&mut self) {
        if !self.own_game() {
            self.beep("oof");
        } else if self.g.netgame {
            self.note("note end network game", None);
        } else {
            self.note("ask end game", Some(Ask::EndGame));
        }
    }
    pub fn ask_quit(&mut self) {
        if let Some((_, Some(Ask::Quit))) = self.menu.note {
            return self.answer(true);
        }
        let k = format!("quit Doom {} {}", if self.g.doom2() { "II" } else { "I" }, self.g.gametic.rem_euclid(8));
        let t = format!("{}\n\n{}", self.g.text(&k), self.g.text("quit ending"));
        self.menu.note = Some((t, Some(Ask::Quit)));
    }
    fn do_save_item(&mut self) {
        if !self.own_game() {
            self.note("note save without game", None);
        } else if self.level() {
            self.read_descs();
            self.go(Id::Save);
        }
    }
    fn do_load_item(&mut self) {
        if self.g.netgame {
            self.note("note load in network game", None);
        } else {
            self.read_descs();
            self.go(Id::Load);
        }
    }
    fn start_new(&mut self, skill: i32) {
        self.g.new_game_later(skill, if self.g.doom2() { 1 } else { self.menu.episode }, 1);
    }

    /// The effect of the chosen item.
    fn choose(&mut self) {
        let n = self.menu.item;
        match self.menu.id {
            Id::Main => match (n, self.g.doom2()) {
                (0, d2) => {
                    if self.g.netgame && !self.g.demo.playing {
                        self.note("note new game in network game", None);
                    } else {
                        self.go(if d2 { Id::Skill } else { Id::Episode });
                    }
                }
                (1, _) => self.go(Id::Options),
                (2, _) => self.do_load_item(),
                (3, _) => self.do_save_item(),
                (4, false) => {
                    self.menu.by_key = false;
                    self.go(Id::Help);
                }
                _ => self.ask_quit(),
            },
            Id::Episode => {
                if self.g.edition == Edition::Shareware && n > 0 {
                    self.note("note shareware", None);
                    self.go(Id::Help);
                } else {
                    self.menu.episode = n as i32 + 1;
                    self.go(Id::Skill);
                }
            }
            Id::Skill if n == 4 => self.note("ask nightmare", Some(Ask::Nightmare)),
            Id::Skill => {
                self.start_new(n as i32);
                self.menu.open = false;
            }
            Id::Options => match n {
                0 => self.end_game(),
                1 => self.messages(),
                2 => self.detail(),
                _ => self.go(Id::Sound),
            },
            Id::Load => {
                self.load_from(n as i32);
                self.menu.open = false;
            }
            Id::Save => {
                let old = self.menu.descs[n].clone().unwrap_or_default();
                self.menu.typing = Some((old.clone(), old));
            }
            Id::Help if self.g.version < Version::Ultimate && !self.g.doom2() => self.go(Id::Help2),
            Id::Help | Id::Help2 => self.go(Id::Main),
            Id::Sound => {}
        }
    }

    fn answer(&mut self, yes: bool) {
        let Some((_, ask)) = self.menu.note.take() else { return };
        self.menu.open = false;
        if yes {
            match ask {
                Some(Ask::Nightmare) => self.start_new(4),
                Some(Ask::EndGame) => self.g.start_title(),
                Some(Ask::QuickSave) => {
                    self.save_in(self.menu.quick);
                    self.beep("swtchx");
                }
                Some(Ask::QuickLoad) => {
                    self.load_from(self.menu.quick);
                    self.beep("swtchx");
                }
                Some(Ask::Quit) => {
                    if self.g.netgame {
                        self.g.quit = true;
                        return;
                    }
                    let n = (self.g.gametic >> 2 & 7) as usize;
                    // `slop` is never played in the variant
                    let s = if self.g.doom2() {
                        ["vilact", "getpow", "boscub", "", "skeswg", "kntdth", "bspact", "sgtatk"][n]
                    } else {
                        ["pldeth", "dmpain", "popain", "", "telept", "posit1", "posit3", "sgtatk"][n]
                    };
                    self.beep(s);
                    self.menu.leaving = Some(52);
                    return;
                }
                None => {}
            }
        }
        self.beep("swtchx");
    }

    pub fn menu_event(&mut self, e: Event) -> bool {
        let k = match e {
            Event::Down(k) => k,
            Event::Up(_) => return false,
            Event::Mouse(b, dx, dy) => {
                if !self.menu.active() {
                    self.menu.buttons = b;
                    return false;
                }
                let m = &mut self.menu;
                if m.wait > 0 {
                    return true;
                }
                (m.mx, m.my) = (m.mx + dx, m.my + dy);
                let mut k = 0;
                if m.my.abs() > 30 {
                    k = if m.my > 0 { key::UP } else { key::DOWN };
                    m.my = 0;
                    m.wait = 5;
                }
                if m.mx.abs() > 30 {
                    k = if m.mx > 0 { key::RIGHT } else { key::LEFT };
                    m.mx = 0;
                    m.wait = 5;
                }
                for (i, to) in [(0, key::ENTER), (1, key::BACK)] {
                    if b >> i & 1 != 0 {
                        k = to;
                        m.wait = 15;
                    }
                }
                if k == 0 {
                    return true;
                }
                k
            }
        };
        if self.menu.leaving.is_some() {
            return true;
        }
        if let Some((text, old)) = &mut self.menu.typing {
            match k {
                key::ENTER => {
                    let t = text.clone();
                    self.menu.typing = None;
                    let n = self.menu.item;
                    self.menu.descs[n] = Some(t.clone());
                    if !t.is_empty() {
                        self.save_in(n as i32);
                        self.menu.open = false;
                    }
                }
                key::ESC => {
                    let (o, n) = (old.clone(), self.menu.item);
                    self.menu.descs[n] = (!o.is_empty()).then_some(o);
                    self.menu.typing = None;
                }
                key::BACK => {
                    text.pop();
                }
                _ => {
                    let c = k.to_ascii_uppercase();
                    if (32..=95).contains(&c) && text.len() < 23 && width(&self.gfx, text) < 176 {
                        text.push(c as char);
                    }
                }
            }
            return true;
        }
        if let Some((_, ask)) = &self.menu.note {
            if ask.is_some() && !matches!(k, b'y' | b'n' | b' ' | key::ESC) {
                return false;
            }
            self.answer(ask.is_some() && k == b'y');
            return true;
        }
        if self.devparm && k == key::F1 {
            self.g.pending = Pending::Screenshot;
            return true;
        }
        if !self.menu.open {
            match k {
                b'-' | b'=' => {
                    if self.g.automap_open || self.hud.chat {
                        return false;
                    }
                    if self.view >= 2 && self.level() {
                        self.zoom = (self.zoom + if k == b'=' { 1 } else { -1 }).clamp(0, 2);
                        return true;
                    }
                    self.resize(k == b'=');
                    self.beep("stnmov");
                }
                key::F1 => {
                    self.menu.open = true;
                    self.menu.by_key = true;
                    self.go(Id::Help);
                    self.beep("swtchn");
                }
                key::F2 | key::F3 => {
                    self.open_menu();
                    self.beep("swtchn");
                    if k == key::F2 { self.do_save_item() } else { self.do_load_item() }
                }
                key::F4 => {
                    self.menu.open = true;
                    self.go(Id::Sound);
                    self.menu.item = 0;
                    self.beep("swtchn");
                }
                key::F5 => {
                    self.detail();
                    self.beep("swtchn");
                }
                key::F6 => {
                    self.beep("swtchn");
                    self.quick_save();
                }
                key::F7 => {
                    self.beep("swtchn");
                    self.end_game();
                }
                key::F8 => {
                    self.messages();
                    self.beep("swtchn");
                }
                key::F9 => {
                    self.beep("swtchn");
                    if self.g.netgame {
                        self.note("note quickload in network game", None);
                    } else if self.menu.quick < 0 {
                        self.note("note no quicksave slot", None);
                    } else {
                        self.read_descs();
                        let d = self.slot_text(self.menu.quick as usize);
                        let t = self.g.text("ask quickload").replacen("%s", &d, 1);
                        self.menu.note = Some((t, Some(Ask::QuickLoad)));
                    }
                }
                key::F10 => {
                    self.beep("swtchn");
                    self.ask_quit();
                }
                key::F11 => {
                    let v = (self.set.num("usegamma") + 1).rem_euclid(5);
                    self.set.set("usegamma", v);
                    self.say(&format!("gamma {v}"));
                    self.shown_pal = 0;
                }
                key::ESC => {
                    self.open_menu();
                    self.beep("swtchn");
                }
                _ => return false,
            }
            return true;
        }
        let items = self.items(self.menu.id);
        let n = items.len();
        let slider = items[self.menu.item].1.is_ascii_uppercase();
        let store = |m: &mut Menu| m.stored[m.id as usize] = m.item;
        match k {
            key::DOWN | key::UP => loop {
                self.menu.item = (self.menu.item + if k == key::DOWN { 1 } else { n - 1 }) % n;
                self.beep("pstop");
                if items[self.menu.item].1 != ' ' {
                    break;
                }
            },
            key::LEFT | key::RIGHT => {
                if slider {
                    self.beep("stnmov");
                    self.slider(k == key::RIGHT);
                }
            }
            key::ENTER => {
                store(&mut self.menu);
                if slider {
                    self.slider(true);
                    self.beep("stnmov");
                } else if !(self.menu.id == Id::Load && self.menu.descs[self.menu.item].is_none()) {
                    self.choose();
                    self.beep("pistol");
                }
            }
            key::ESC => {
                store(&mut self.menu);
                self.menu.open = false;
                self.beep("swtchx");
            }
            key::BACK => {
                store(&mut self.menu);
                if let Some(b) = self.before(self.menu.id) {
                    if !(self.menu.by_key && self.menu.id == Id::Help) || self.g.version < Version::Ultimate {
                        self.go(b);
                        self.beep("swtchn");
                    }
                }
            }
            _ => {
                let c = k as char;
                let at = (1..=n).map(|d| (self.menu.item + d) % n).find(|&i| items[i].1.to_ascii_lowercase() == c && c != ' ' && c != '\0');
                match at {
                    Some(i) => {
                        self.menu.item = i;
                        self.beep("pstop");
                    }
                    None => return false,
                }
            }
        }
        true
    }

    /// Draws what is open, over everything else.
    pub fn draw_menu(&self, cv: &mut Canvas) {
        let gfx = &self.gfx;
        if let Some((t, _)) = &self.menu.note {
            let h = font_height(gfx);
            let lines: Vec<&str> = t.split('\n').collect();
            let mut y = 100 - lines.len() as i32 * h / 2;
            for l in lines {
                cv.text(gfx, 160 - width(gfx, l) / 2, y, l);
                y += h;
            }
            return;
        }
        if !self.menu.open {
            return;
        }
        let id = self.menu.id;
        let (x, y) = self.place(id);
        let slider = |cv: &mut Canvas, x: i32, y: i32, n: i32, v: i32| {
            cv.named(gfx, "M_THERML", x, y);
            for k in 0..n {
                cv.named(gfx, "M_THERMM", x + 8 + 8 * k, y);
            }
            cv.named(gfx, "M_THERMR", x + 8 + 8 * n, y);
            cv.named(gfx, "M_THERMO", x + 8 + 8 * v, y);
        };
        let mut skull = (x - 32, y - 5 + 16 * self.menu.item as i32);
        match id {
            Id::Main => cv.named(gfx, "M_DOOM", 94, 2),
            Id::Episode => cv.named(gfx, "M_EPISOD", 54, 38),
            Id::Skill => {
                cv.named(gfx, "M_NEWG", 96, 14);
                cv.named(gfx, "M_SKILL", 54, 38);
            }
            Id::Options => {
                cv.named(gfx, "M_OPTTTL", 108, 15);
                cv.named(gfx, if self.set.num("detaillevel") != 0 { "M_GDLOW" } else { "M_GDHIGH" }, 235, 69);
                cv.named(gfx, if self.hud.show { "M_MSGON" } else { "M_MSGOFF" }, 180, 53);
                slider(cv, 60, 133, 10, self.set.num("mouse_sensitivity"));
                slider(cv, 60, 101, 9, self.set.num("screenblocks") - 3);
            }
            Id::Sound => {
                cv.named(gfx, "M_SVOL", 60, 38);
                slider(cv, 80, 80, 16, self.g.snd.sfx_volume);
                slider(cv, 80, 112, 16, self.g.snd.music_volume);
            }
            Id::Load | Id::Save => {
                cv.named(gfx, if id == Id::Load { "M_LOADG" } else { "M_SAVEG" }, 72, 28);
                for i in 0..6 {
                    let y = 54 + 16 * i;
                    cv.named(gfx, "M_LSLEFT", 72, y + 7);
                    for k in 0..24 {
                        cv.named(gfx, "M_LSCNTR", 80 + 8 * k, y + 7);
                    }
                    cv.named(gfx, "M_LSRGHT", 272, y + 7);
                    let t = match &self.menu.typing {
                        Some((t, _)) if self.menu.item == i as usize => format!("{t}_"),
                        _ => self.slot_text(i as usize),
                    };
                    cv.text(gfx, 80, y, &t);
                }
            }
            Id::Help | Id::Help2 => {
                let doom2 = self.g.doom2();
                let old = self.g.version < Version::Ultimate;
                let page = if doom2 { "HELP" } else if id == Id::Help && old { "HELP2" } else { "HELP1" };
                let page = if gfx.pic(page).is_some() { page } else if gfx.pic("HELP").is_some() { "HELP" } else { "HELP1" };
                cv.named(gfx, page, 0, 0);
                skull = if doom2 {
                    (298, if self.g.mission == Mission::Doom2 { 160 } else { 170 })
                } else if id == Id::Help && old {
                    (248, 180)
                } else {
                    (298, 170)
                };
            }
        }
        for (i, (n, _)) in self.items(id).iter().enumerate() {
            if let Some(p) = gfx.pic(n).filter(|_| !n.is_empty()) {
                cv.pic(&p, x, y + 16 * i as i32);
            }
        }
        cv.named(gfx, if self.menu.skull { "M_SKULL2" } else { "M_SKULL1" }, skull.0, skull.1);
    }
}
