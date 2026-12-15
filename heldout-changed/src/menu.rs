//! Menus, notes and questions (chapter 10 §4)
use crate::game::*;
use crate::input::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum M {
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
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ask {
    Note,
    Nightmare,
    EndGame,
    Quit,
    QuickSave,
    QuickLoad,
}
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Empty,
    Normal,
    Slider,
}
struct Item {
    kind: Kind,
    pic: &'static str,
    letter: u8,
}
const fn it(pic: &'static str, letter: u8) -> Item {
    Item { kind: Kind::Normal, pic, letter }
}
const fn sl(pic: &'static str, letter: u8) -> Item {
    Item { kind: Kind::Slider, pic, letter }
}
const EMPTY: Item = Item { kind: Kind::Empty, pic: "", letter: 0 };

pub struct Menu {
    pub savedesc: String,
    cur: M,
    item: i32,
    last: [i32; 9],
    ask: Option<(Ask, String, bool)>,
    skullcount: i32,
    skull: bool,
    epi: i32,
    desc: [(String, bool); 6],
    typing: bool,
    oldtext: String,
    /// -1 none, -2 the next slot saved
    quick: i32,
    pub help: bool,
    pub sfxvol: i32,
    pub musvol: i32,
    pub mouse: i32,
    pub detail: i32,
    pub blocks: i32,
    /// the program ends when this many tics are over
    pub quitting: Option<i32>,
    help_is_f1: bool,
}
impl Menu {
    pub fn new(blocks: i32, detail: i32) -> Menu {
        Menu {
            savedesc: String::new(),
            cur: M::Main,
            item: 0,
            last: [0, 0, 2, 0, 0, 0, 0, 0, 0],
            ask: None,
            skullcount: 10,
            skull: false,
            epi: 0,
            desc: Default::default(),
            typing: false,
            oldtext: String::new(),
            quick: -1,
            help: false,
            sfxvol: 8,
            musvol: 8,
            mouse: 5,
            detail,
            blocks,
            quitting: None,
            help_is_f1: false,
        }
    }
    pub fn tick(&mut self) {
        self.skullcount -= 1;
        if self.skullcount <= 0 {
            self.skull = !self.skull;
            self.skullcount = 8;
        }
    }
}

impl Game {
    fn items(&self, m: M) -> Vec<Item> {
        match m {
            M::Main => {
                let mut v = vec![it("M_NGAME", b'n'), it("M_OPTION", b'o'), it("M_LOADG", b'l'), it("M_SAVEG", b's')];
                if !self.doom2() {
                    v.push(it("M_RDTHIS", b'r'));
                }
                v.push(it("M_QUITG", b'q'));
                v
            }
            M::Episode => {
                let mut v = vec![it("M_EPI1", b'k'), it("M_EPI2", b't'), it("M_EPI3", b'i')];
                if self.ultimate {
                    v.push(it("M_EPI4", b't'));
                }
                v
            }
            M::Skill => vec![it("M_JKILL", b'i'), it("M_ROUGH", b'h'), it("M_HURT", b'h'), it("M_ULTRA", b'u'), it("M_NMARE", b'n')],
            M::Options => vec![
                it("M_ENDGAM", b'e'),
                it("M_MESSG", b'm'),
                it("M_DETAIL", b'g'),
                sl("M_SCRNSZ", b's'),
                EMPTY,
                sl("M_MSENS", b'm'),
                EMPTY,
                it("M_SVOL", b's'),
            ],
            M::Sound => vec![sl("M_SFXVOL", b's'), EMPTY, sl("M_MUSVOL", b'm'), EMPTY],
            M::Load | M::Save => (1..=6).map(|i| it("", b'0' + i)).collect(),
            M::Help1 | M::Help2 => vec![it("", 0)],
        }
    }
    fn menu_pos(&self, m: M) -> (i32, i32) {
        match m {
            M::Main => (97, if self.doom2() { 72 } else { 64 }),
            M::Episode | M::Skill => (48, 63),
            M::Options => (60, 37),
            M::Sound => (80, 64),
            M::Load | M::Save => (80, 54),
            M::Help2 => (280, 185),
            M::Help1 if self.doom2() && !self.final_doom_f1() => (330, 165),
            M::Help1 => (330, 175),
        }
    }
    fn final_doom_f1(&self) -> bool {
        self.mission != Mission::Doom2 && self.mission != Mission::Doom && self.menu.help_is_f1
    }
    pub fn menu_open(&mut self) {
        if self.menuactive {
            return;
        }
        self.menuactive = true;
        self.menu_to(M::Main);
    }
    fn menu_to(&mut self, m: M) {
        self.menu.cur = m;
        self.menu.item = self.menu.last[m as usize];
    }
    fn menu_snd(&mut self, s: &str) {
        self.sound(Org::Nowhere, s);
    }
    fn note(&mut self, key: &str) {
        let t = self.d.text(key);
        self.ask(Ask::Note, t);
    }
    fn ask(&mut self, a: Ask, t: String) {
        self.menu.ask = Some((a, t, self.menuactive));
        self.menuactive = true;
    }
    fn net_blocked(&self) -> bool {
        self.netgame && !self.demoplayback
    }
    pub fn menu_quit(&mut self) {
        if matches!(self.menu.ask, Some((Ask::Quit, ..))) {
            self.answer(true);
        } else {
            self.item_quit();
        }
    }
    fn item_quit(&mut self) {
        let k = format!("quit Doom {} {}", if self.doom2() { "II" } else { "I" }, self.gametic & 7);
        let t = format!("{}\n\n{}", self.d.text(&k), self.d.text("quit ending"));
        self.ask(Ask::Quit, t);
    }
    fn item_end(&mut self) {
        if !self.usergame {
            self.menu_snd("oof");
        } else if self.netgame {
            self.note("note end network game");
        } else {
            let t = self.d.text("ask end game");
            self.ask(Ask::EndGame, t);
        }
    }
    fn item_messages(&mut self) {
        self.hu.showmessages = !self.hu.showmessages;
        let t = self.d.text(if self.hu.showmessages { "messages on" } else { "messages off" });
        let c = self.consoleplayer;
        self.players[c].message = Some(t);
        self.hu.priority = true;
    }
    fn item_detail(&mut self) {
        self.menu.detail ^= 1;
        self.disp.resize = true;
        let t = self.d.text(if self.menu.detail == 0 { "high detail" } else { "low detail" });
        let c = self.consoleplayer;
        self.players[c].message = Some(t);
    }
    fn item_size(&mut self, d: i32) {
        self.menu.blocks = (self.menu.blocks + d).clamp(3, 11);
        self.disp.resize = true;
    }
    fn item_save(&mut self) {
        if !self.usergame {
            self.note("note save without game");
        } else if self.phase == Phase::Level {
            self.read_descs();
            self.menu_to(M::Save);
        }
    }
    fn item_load(&mut self) {
        if self.netgame {
            self.note("note load in network game");
        } else {
            self.read_descs();
            self.menu_to(M::Load);
        }
    }
    fn read_descs(&mut self) {
        for i in 0..6 {
            let b = std::fs::read(self.save_name(i as i32)).unwrap_or_default();
            self.menu.desc[i] = if b.len() >= 24 {
                let n = b[..24].iter().position(|&c| c == 0).unwrap_or(24);
                (String::from_utf8_lossy(&b[..n]).to_string(), true)
            } else {
                ("empty slot".into(), false)
            };
        }
    }
    fn do_save(&mut self, slot: i32) {
        self.input.save = Some(slot);
        self.menu.savedesc = self.menu.desc[slot as usize].0.clone();
        self.menuactive = false;
        if self.menu.quick == -2 {
            self.menu.quick = slot;
        }
    }
    fn slider(&mut self, d: i32) {
        let m = &mut self.menu;
        match (m.cur, m.item) {
            (M::Options, 3) => self.item_size(d),
            (M::Options, _) => m.mouse = (m.mouse + d).clamp(0, 9),
            (_, 0) => {
                m.sfxvol = (m.sfxvol + d).clamp(0, 15);
                self.snd.volume = m.sfxvol * 8;
            }
            _ => m.musvol = (m.musvol + d).clamp(0, 15),
        }
    }
    fn choose(&mut self) {
        let i = self.menu.item;
        match self.menu.cur {
            M::Main => {
                let k = if self.doom2() && i == 4 { 5 } else { i };
                match k {
                    0 => {
                        if self.net_blocked() {
                            self.note("note new game in network game");
                        } else {
                            self.menu_to(if self.doom2() { M::Skill } else { M::Episode });
                        }
                    }
                    1 => self.menu_to(M::Options),
                    2 => self.item_load(),
                    3 => self.item_save(),
                    4 => self.menu_to(if self.ultimate { M::Help1 } else { M::Help2 }),
                    _ => self.item_quit(),
                }
            }
            M::Episode => {
                if self.edition == Edition::Shareware && i > 0 {
                    self.note("note shareware");
                    return;
                }
                self.menu.epi = i;
                self.menu_to(M::Skill);
            }
            M::Skill => {
                if i == 4 {
                    let t = self.d.text("ask nightmare");
                    self.ask(Ask::Nightmare, t);
                } else {
                    self.action = Action::NewGame(i, self.menu.epi + 1, 1);
                    self.menuactive = false;
                }
            }
            M::Options => match i {
                0 => self.item_end(),
                1 => self.item_messages(),
                2 => self.item_detail(),
                _ => self.menu_to(M::Sound),
            },
            M::Sound => {}
            M::Load => {
                self.action = Action::LoadGame(self.save_name(i));
                self.menuactive = false;
            }
            M::Save => {
                self.menu.typing = true;
                let m = &mut self.menu;
                let (d, has) = &mut m.desc[i as usize];
                m.oldtext = d.clone();
                if !*has && d == "empty slot" {
                    d.clear();
                }
            }
            M::Help2 => self.menu_to(M::Help1),
            M::Help1 => self.menu_to(M::Main),
        }
    }
    fn answer(&mut self, yes: bool) {
        let Some((a, _, _)) = self.menu.ask.take() else { return };
        if yes {
            match a {
                Ask::Note => {}
                Ask::Nightmare => self.action = Action::NewGame(4, self.menu.epi + 1, 1),
                Ask::EndGame => self.start_title(),
                Ask::Quit => {
                    if !self.netgame {
                        let t = ((self.gametic >> 2) & 7) as usize;
                        let s = if self.doom2() {
                            ["vilact", "getpow", "boscub", "slop", "skeswg", "kntdth", "bspact", "sgtatk"][t]
                        } else {
                            ["pldeth", "dmpain", "popain", "slop", "telept", "posit1", "posit3", "sgtatk"][t]
                        };
                        self.menu_snd(s);
                        self.menu.quitting = Some(52);
                    } else {
                        self.menu.quitting = Some(0);
                    }
                }
                Ask::QuickSave => {
                    let q = self.menu.quick;
                    self.do_save(q);
                    self.menu_snd("swtchx");
                }
                Ask::QuickLoad => {
                    self.action = Action::LoadGame(self.save_name(self.menu.quick));
                    self.menu_snd("swtchx");
                }
            }
        }
        self.menuactive = false;
        self.menu_snd("swtchx");
    }
    /// true: the key is used up
    pub fn menu_key(&mut self, key: u8, down: bool) -> bool {
        if !down {
            return false;
        }
        if self.menu.typing {
            let i = self.menu.item as usize;
            match key {
                K_BACKSPACE => {
                    self.menu.desc[i].0.pop();
                }
                K_ESC => {
                    self.menu.typing = false;
                    self.menu.desc[i].0 = self.menu.oldtext.clone();
                }
                K_ENTER => {
                    self.menu.typing = false;
                    if !self.menu.desc[i].0.is_empty() {
                        self.do_save(i as i32);
                    }
                }
                _ => {
                    let c = key.to_ascii_uppercase();
                    let s = &self.menu.desc[i].0;
                    if (32..=95).contains(&c) && s.len() < 23 && self.text_width(s) < 176 {
                        self.menu.desc[i].0.push(c as char);
                    }
                }
            }
            return true;
        }
        if let Some((a, ..)) = &self.menu.ask {
            if *a != Ask::Note && !matches!(key, b'y' | b'n' | b' ' | K_ESC) {
                return false;
            }
            self.answer(key == b'y');
            return true;
        }
        if self.opt.devparm && key == K_F1 {
            self.action = Action::Screenshot;
            return true;
        }
        if !self.menuactive {
            return self.function_key(key);
        }
        let items = self.items(self.menu.cur);
        let n = items.len() as i32;
        let i = self.menu.item;
        let kind = items[i as usize].kind;
        match key {
            K_DOWN | K_UP => {
                let d = if key == K_DOWN { 1 } else { n - 1 };
                loop {
                    self.menu.item = (self.menu.item + d) % n;
                    self.menu_snd("pstop");
                    if items[self.menu.item as usize].kind != Kind::Empty {
                        break;
                    }
                }
            }
            K_LEFT | K_RIGHT => {
                if kind == Kind::Slider {
                    self.menu_snd("stnmov");
                    self.slider(if key == K_LEFT { -1 } else { 1 });
                }
            }
            K_ENTER => {
                if self.menu.cur == M::Load && !self.menu.desc[i as usize].1 {
                    return true;
                }
                self.menu.last[self.menu.cur as usize] = i;
                if kind == Kind::Slider {
                    self.slider(1);
                    self.menu_snd("stnmov");
                } else {
                    self.choose();
                    self.menu_snd("pistol");
                }
            }
            K_ESC => {
                self.menu.last[self.menu.cur as usize] = i;
                self.menuactive = false;
                self.menu_snd("swtchx");
            }
            K_BACKSPACE => {
                self.menu.last[self.menu.cur as usize] = i;
                let prev = match self.menu.cur {
                    M::Main => None,
                    M::Skill if !self.doom2() => Some(M::Episode),
                    M::Sound => Some(M::Options),
                    M::Help1 if self.ultimate => None,
                    M::Help1 if !self.doom2() => Some(M::Help2),
                    _ => Some(M::Main),
                };
                if let Some(p) = prev {
                    self.menu_to(p);
                    self.menu_snd("swtchn");
                }
            }
            _ => {
                let hit = (1..=n).map(|k| (i + k) % n).find(|&k| items[k as usize].letter == key && key != 0);
                let Some(k) = hit else { return false };
                self.menu.item = k;
                self.menu_snd("pstop");
            }
        }
        true
    }
    fn function_key(&mut self, key: u8) -> bool {
        match key {
            b'-' | b'=' => {
                if self.am.active || self.hu.chat_on {
                    return false;
                }
                self.item_size(if key == b'-' { -1 } else { 1 });
                self.menu_snd("stnmov");
                return true;
            }
            K_ESC => {
                self.menu_open();
                self.menu_snd("swtchn");
                return true;
            }
            K_F11 => {
                self.v.gamma = (self.v.gamma + 1) % 5;
                let t = self.d.text(&format!("gamma {}", self.v.gamma));
                let c = self.consoleplayer;
                self.players[c].message = Some(t);
                self.v.pal = 0;
                return true;
            }
            _ => {}
        }
        if !(K_F1..K_F1 + 10).contains(&key) {
            return false;
        }
        let n = key - K_F1 + 1;
        if !matches!(n, 5 | 8) {
            self.menu_snd("swtchn");
        }
        match n {
            1 => {
                self.menuactive = true;
                self.menu.help_is_f1 = true;
                self.menu.cur = if self.ultimate || self.doom2() { M::Help1 } else { M::Help2 };
                self.menu.item = 0;
            }
            2 => {
                self.menu_open();
                self.item_save();
            }
            3 => {
                self.menu_open();
                self.item_load();
            }
            4 => {
                self.menu_open();
                self.menu.cur = M::Sound;
                self.menu.item = 0;
            }
            5 => {
                self.item_detail();
                self.menu_snd("swtchn");
            }
            6 => {
                if !self.usergame {
                    self.menu_snd("oof");
                } else if self.phase == Phase::Level {
                    if self.menu.quick < 0 {
                        self.menu_open();
                        self.read_descs();
                        self.menu_to(M::Save);
                        self.menu.quick = -2;
                    } else {
                        let t = self.d.text("ask quicksave").replacen("%s", &self.menu.desc[self.menu.quick as usize].0, 1);
                        self.ask(Ask::QuickSave, t);
                    }
                }
            }
            7 => self.item_end(),
            8 => {
                self.item_messages();
                self.menu_snd("swtchn");
            }
            9 => {
                if self.netgame {
                    self.note("note quickload in network game");
                } else if self.menu.quick < 0 {
                    self.note("note no quicksave slot");
                } else {
                    let t = self.d.text("ask quickload").replacen("%s", &self.menu.desc[self.menu.quick as usize].0, 1);
                    self.ask(Ask::QuickLoad, t);
                }
            }
            _ => self.item_quit(),
        }
        true
    }

    // ------------------------------------------------------------ drawing
    fn thermo(&mut self, x: i32, y: i32, n: i32, v: i32) {
        self.draw("M_THERML", x, y);
        for k in 0..n {
            self.draw("M_THERMM", x + 8 + 8 * k, y);
        }
        self.draw("M_THERMR", x + 8 + 8 * n, y);
        self.draw("M_THERMO", x + 8 + 8 * v, y);
    }
    pub fn menu_draw(&mut self) {
        self.menu.help = false;
        if let Some((_, t, _)) = &self.menu.ask {
            let t = t.clone();
            let h = self.font_height();
            let lines: Vec<&str> = t.split('\n').collect();
            let mut y = 100 - lines.len() as i32 * h / 2;
            for l in lines {
                let x = 160 - self.text_width(l) / 2;
                self.write_text(l.as_bytes(), x, y, 12);
                y += h;
            }
            return;
        }
        if !self.menuactive {
            return;
        }
        let cur = self.menu.cur;
        match cur {
            M::Main => self.draw("M_DOOM", 94, 2),
            M::Episode => self.draw("M_EPISOD", 54, 38),
            M::Skill => {
                self.draw("M_NEWG", 96, 14);
                self.draw("M_SKILL", 54, 38);
            }
            M::Options => {
                self.draw("M_OPTTTL", 108, 15);
                self.draw(if self.menu.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" }, 235, 69);
                self.draw(if self.hu.showmessages { "M_MSGON" } else { "M_MSGOFF" }, 180, 53);
                self.thermo(60, 133, 10, self.menu.mouse);
                self.thermo(60, 101, 9, self.menu.blocks - 3);
            }
            M::Sound => {
                self.draw("M_SVOL", 60, 38);
                self.thermo(80, 80, 16, self.menu.sfxvol);
                self.thermo(80, 112, 16, self.menu.musvol);
            }
            M::Load | M::Save => {
                self.draw(if cur == M::Load { "M_LOADG" } else { "M_SAVEG" }, 72, 28);
                for i in 0..6 {
                    let y = 54 + 16 * i as i32;
                    self.draw("M_LSLEFT", 72, y + 7);
                    for k in 0..24 {
                        self.draw("M_LSCNTR", 80 + 8 * k, y + 7);
                    }
                    self.draw("M_LSRGHT", 272, y + 7);
                    let mut t = self.menu.desc[i].0.clone();
                    if self.menu.typing && i as i32 == self.menu.item {
                        t.push('_');
                    }
                    self.write_text(t.as_bytes(), 80, y, 12);
                }
            }
            M::Help1 => {
                self.menu.help = true;
                let n = if self.doom2() { "HELP" } else { "HELP1" };
                self.draw(n, 0, 0);
            }
            M::Help2 => {
                self.menu.help = true;
                self.draw("HELP2", 0, 0);
            }
        }
        let (x, y) = self.menu_pos(cur);
        for (i, m) in self.items(cur).iter().enumerate() {
            if !m.pic.is_empty() && self.wad.check(m.pic).is_some() {
                self.draw(m.pic, x, y + 16 * i as i32);
            }
        }
        self.draw(if self.menu.skull { "M_SKULL2" } else { "M_SKULL1" }, x - 32, y - 5 + 16 * self.menu.item);
    }
}
