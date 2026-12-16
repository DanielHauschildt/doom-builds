//! Menus (spec/10 10.4).
use crate::game::Game;
use crate::input::{Event, *};
use crate::tables::*;
use crate::types::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Id {
    Main,
    Episode,
    New,
    Options,
    Sound,
    Read1,
    Read2,
    Load,
    Save,
}
use Id::*;

/// What a pending message does when it is answered.
#[derive(Clone, Copy, PartialEq)]
enum Answer {
    None,
    Nightmare,
    EndGame,
    Quit,
    QuickSave,
    QuickLoad,
}

/// status (-1 blank, 0 not selectable, 1 normal, 2 slider), patch, hotkey
type Item = (i32, &'static str, u8);

const MAIN: [Item; 6] = [
    (1, "M_NGAME", b'n'),
    (1, "M_OPTION", b'o'),
    (1, "M_LOADG", b'l'),
    (1, "M_SAVEG", b's'),
    (1, "M_RDTHIS", b'r'),
    (1, "M_QUITG", b'q'),
];
const MAIN2: [Item; 5] = [MAIN[0], MAIN[1], MAIN[2], MAIN[3], MAIN[5]];
const EPISODES: [Item; 4] = [(1, "M_EPI1", b'k'), (1, "M_EPI2", b't'), (1, "M_EPI3", b'i'), (1, "M_EPI4", b't')];
const SKILLS: [Item; 5] = [
    (1, "M_JKILL", b'i'),
    (1, "M_ROUGH", b'h'),
    (1, "M_HURT", b'h'),
    (1, "M_ULTRA", b'u'),
    (1, "M_NMARE", b'n'),
];
const OPTIONS: [Item; 8] = [
    (1, "M_ENDGAM", b'e'),
    (1, "M_MESSG", b'm'),
    (1, "M_DETAIL", b'g'),
    (2, "M_SCRNSZ", b's'),
    (-1, "", 0),
    (2, "M_MSENS", b'm'),
    (-1, "", 0),
    (1, "M_SVOL", b's'),
];
const SOUND: [Item; 4] = [(2, "M_SFXVOL", b's'), (-1, "", 0), (2, "M_MUSVOL", b'm'), (-1, "", 0)];
const READ: [Item; 1] = [(1, "", 0)];
const SLOTS: [Item; 6] = [(1, "", b'1'), (1, "", b'2'), (1, "", b'3'), (1, "", b'4'), (1, "", b'5'), (1, "", b'6')];

const QUITSOUNDS: [usize; 8] =
    [sfx_pldeth, sfx_dmpain, sfx_popain, sfx_slop, sfx_telept, sfx_posit1, sfx_posit3, sfx_sgtatk];
const QUITSOUNDS2: [usize; 8] =
    [sfx_vilact, sfx_getpow, sfx_boscub, sfx_slop, sfx_skeswg, sfx_kntdth, sfx_bspact, sfx_sgtatk];
/// Quit messages 1..=8 of spec/10 10.4.3 (the DOS programs have lists of 8)
const ENDMSG: [&str; 8] = [
    "please don't leave, there's more\ndemons to toast!",
    "let's beat it -- this is turning\ninto a bloodbath!",
    "i wouldn't leave if i were you.\ndos is much worse.",
    "you're trying to say you like dos\nbetter than me, right?",
    "don't leave yet -- there's a\ndemon around that corner!",
    "ya know, next time you come in here\ni'm gonna toast ya.",
    "go ahead and leave. see if i care.",
    "are you sure you want to\nquit this great game?",
];

pub struct Menu {
    pub active: bool,
    pub show_messages: bool,
    pub screenblocks: i32,
    pub detail: i32,
    /// a full-screen help page is shown
    pub helpscreen: bool,
    /// the view border must be rebuilt (after a load or save)
    pub fillback: bool,
    /// screen size or detail changed
    pub setsize: bool,
    current: Id,
    item: usize,
    last: [usize; 9],
    skull: usize,
    skullcount: i32,
    episode: i32,
    message: Option<(String, Answer)>,
    message_last_active: bool,
    slots: [Option<String>; 6],
    entering: Option<(usize, String)>,
    /// -1 none, -2 chosen by the next save
    quickslot: i32,
    music_volume: i32,
    /// the quit sound is playing
    pub quitting: bool,
}

impl Menu {
    pub fn new(screenblocks: i32, detail: i32) -> Menu {
        let mut last = [0; 9];
        last[New as usize] = 2;
        Menu {
            active: false,
            show_messages: true,
            screenblocks,
            detail,
            helpscreen: false,
            fillback: false,
            setsize: false,
            current: Main,
            item: 0,
            last,
            skull: 0,
            skullcount: 10,
            episode: 0,
            message: None,
            message_last_active: false,
            slots: Default::default(),
            entering: None,
            quickslot: -1,
            music_volume: 8,
            quitting: false,
        }
    }
    fn goto(&mut self, m: Id) {
        self.current = m;
        self.item = self.last[m as usize];
    }
    fn start_message(&mut self, text: String, a: Answer) {
        self.message_last_active = self.active;
        self.message = Some((text, a));
        self.active = true;
    }
}

pub fn save_name(slot: usize) -> String {
    format!("doomsav{slot}.dsg")
}

impl Game {
    fn m_items(&self) -> &'static [Item] {
        match self.menu.current {
            Main if self.mode == GameMode::Commercial => &MAIN2,
            Main => &MAIN,
            Episode if self.mode == GameMode::Retail => &EPISODES,
            Episode => &EPISODES[..3],
            New => &SKILLS,
            Options => &OPTIONS,
            Sound => &SOUND,
            Read1 | Read2 => &READ,
            Load | Save => &SLOTS,
        }
    }

    fn m_pos(&self) -> (i32, i32) {
        let com = self.mode == GameMode::Commercial;
        match self.menu.current {
            Main => (97, if com { 72 } else { 64 }),
            Episode | New => (48, 63),
            Options => (60, 37),
            Sound => (80, 64),
            Read1 if com => (330, 165),
            Read1 => (280, 185),
            Read2 => (330, 175),
            Load | Save => (80, 54),
        }
    }

    fn m_status(&self, i: usize) -> i32 {
        if self.menu.current == Load && self.menu.slots[i].is_none() {
            return 0;
        }
        self.m_items()[i].0
    }

    fn m_prev(&self) -> Option<Id> {
        match self.menu.current {
            Main => None,
            New if self.mode != GameMode::Commercial => Some(Episode),
            Sound => Some(Options),
            Read2 => Some(Read1),
            _ => Some(Main),
        }
    }

    pub fn m_ticker(&mut self) {
        self.menu.skullcount -= 1;
        if self.menu.skullcount <= 0 {
            self.menu.skull ^= 1;
            self.menu.skullcount = 8;
        }
    }

    pub fn m_start_control_panel(&mut self) {
        if !self.menu.active {
            self.menu.active = true;
            self.menu.goto(Main);
        }
    }

    fn ui(&mut self, sfx: usize) {
        self.s_start(Origin::None, sfx);
    }
    fn m_message(&mut self, key: &str, a: Answer) {
        let s = self.strings[key].clone();
        self.menu.start_message(s, a);
    }

    fn m_read_slots(&mut self) {
        for i in 0..6 {
            self.menu.slots[i] = std::fs::read(save_name(i)).ok().filter(|b| b.len() >= 24).map(|b| {
                let n = b[..24].iter().position(|&c| c == 0).unwrap_or(24);
                String::from_utf8_lossy(&b[..n]).into_owned()
            });
        }
    }

    fn m_load_game(&mut self) {
        if self.netgame {
            self.m_message("LOADNET", Answer::None);
        } else {
            self.menu.goto(Load);
            self.m_read_slots();
        }
    }
    fn m_save_game(&mut self) {
        if !self.usergame {
            self.m_message("SAVEDEAD", Answer::None);
        } else if self.gamestate == GState::Level {
            self.menu.goto(Save);
            self.m_read_slots();
        }
    }
    fn m_do_save(&mut self, slot: usize, text: String) {
        self.savegameslot = slot as i32;
        self.menu.slots[slot] = Some(text.clone());
        self.savedescription = text;
        self.input.sendsave = true;
        self.menu.active = false;
        if self.menu.quickslot == -2 {
            self.menu.quickslot = slot as i32;
        }
    }
    fn m_load_select(&mut self, slot: usize) {
        self.loadname = save_name(slot);
        self.gameaction = GAction::LoadGame;
        self.menu.active = false;
    }

    fn m_end_game(&mut self) {
        if !self.usergame {
            self.ui(sfx_oof);
        } else if self.netgame {
            self.m_message("NETEND", Answer::None);
        } else {
            self.m_message("ENDGAME", Answer::EndGame);
        }
    }
    fn m_quit(&mut self) {
        let s = format!("{}\n\n{}", ENDMSG[(self.gametic % 8) as usize], self.strings["DOSY"]);
        self.menu.start_message(s, Answer::Quit);
    }
    fn m_change_messages(&mut self) {
        self.menu.show_messages = !self.menu.show_messages;
        self.hu.force = true;
        let k = if self.menu.show_messages { "MSGON" } else { "MSGOFF" };
        self.msg(self.consoleplayer, k);
    }
    fn m_change_detail(&mut self) {
        self.menu.detail ^= 1;
        self.menu.setsize = true;
        let k = if self.menu.detail != 0 { "DETAILLO" } else { "DETAILHI" };
        self.msg(self.consoleplayer, k);
    }
    fn m_size(&mut self, more: bool) {
        let b = self.menu.screenblocks + if more { 1 } else { -1 };
        self.menu.screenblocks = b.clamp(3, 11);
        self.menu.setsize = true;
    }
    fn m_quicksave(&mut self) {
        if !self.usergame {
            self.ui(sfx_oof);
        } else if self.gamestate == GState::Level {
            if self.menu.quickslot < 0 {
                self.m_start_control_panel();
                self.m_read_slots();
                self.menu.goto(Save);
                self.menu.quickslot = -2;
            } else {
                self.m_quick_prompt("QSPROMPT", Answer::QuickSave);
            }
        }
    }
    fn m_quickload(&mut self) {
        if self.netgame {
            self.m_message("QLOADNET", Answer::None);
        } else if self.menu.quickslot < 0 {
            self.m_message("QSAVESPOT", Answer::None);
        } else {
            self.m_quick_prompt("QLPROMPT", Answer::QuickLoad);
        }
    }
    fn m_quick_prompt(&mut self, key: &str, a: Answer) {
        let name = self.menu.slots[self.menu.quickslot as usize].clone().unwrap_or_default();
        let s = self.strings[key].replace("%s", &name);
        self.menu.start_message(s, a);
    }

    fn m_answer(&mut self, a: Answer, key: u8) {
        if key != b'y' {
            return;
        }
        match a {
            Answer::None => {}
            Answer::Nightmare => {
                self.g_defered_init_new(4, self.menu.episode + 1, 1);
            }
            Answer::EndGame => {
                self.menu.last[self.menu.current as usize] = self.menu.item;
                self.d_start_title();
            }
            Answer::Quit => {
                if !self.netgame {
                    let t = if self.mode == GameMode::Commercial { QUITSOUNDS2 } else { QUITSOUNDS };
                    self.ui(t[(self.gametic >> 2 & 7) as usize]);
                }
                self.menu.quitting = true;
            }
            Answer::QuickSave => {
                let slot = self.menu.quickslot as usize;
                let text = self.menu.slots[slot].clone().unwrap_or_default();
                self.m_do_save(slot, text);
                self.ui(sfx_swtchx);
            }
            Answer::QuickLoad => {
                self.m_load_select(self.menu.quickslot as usize);
                self.ui(sfx_swtchx);
            }
        }
    }

    /// Runs the routine of menu item `i`; `up` is the slider direction.
    fn m_select(&mut self, i: usize, up: bool) {
        let com = self.mode == GameMode::Commercial;
        let step = |v: i32, max: i32| (v + if up { 1 } else { -1 }).clamp(0, max);
        match (self.menu.current, i) {
            (Main, 0) if self.netgame && !self.demoplayback => self.m_message("NEWGAME", Answer::None),
            (Main, 0) => self.menu.goto(if com { New } else { Episode }),
            (Main, 1) => self.menu.goto(Options),
            (Main, 2) => self.m_load_game(),
            (Main, 3) => self.m_save_game(),
            (Main, 4) if !com => self.menu.goto(if self.ver >= Ver::Ultimate { Read2 } else { Read1 }),
            (Main, _) => self.m_quit(),
            (Episode, _) => {
                if self.mode == GameMode::Shareware && i != 0 {
                    self.m_message("SWSTRING", Answer::None);
                    self.menu.goto(Read1);
                } else {
                    self.menu.episode = i as i32;
                    self.menu.goto(New);
                }
            }
            (New, 4) => self.m_message("NIGHTMARE", Answer::Nightmare),
            (New, _) => {
                self.g_defered_init_new(i as i32, self.menu.episode + 1, 1);
                self.menu.active = false;
            }
            (Options, 0) => self.m_end_game(),
            (Options, 1) => self.m_change_messages(),
            (Options, 2) => self.m_change_detail(),
            (Options, 3) => self.m_size(up),
            (Options, 5) => self.input.sensitivity = step(self.input.sensitivity, 9),
            (Options, _) => self.menu.goto(Sound),
            (Sound, 0) => self.snd.sfx_volume = step(self.snd.sfx_volume / 8, 15) * 8,
            (Sound, _) => self.menu.music_volume = step(self.menu.music_volume, 15),
            (Read1, _) if !com => self.menu.goto(Read2),
            (Read1 | Read2, _) => self.menu.goto(Main),
            (Load, _) => self.m_load_select(i),
            (Save, _) => {
                let t = self.menu.slots[i].clone().unwrap_or_default();
                self.menu.entering = Some((i, t));
            }
        }
    }

    pub fn m_responder(&mut self, ev: Event) -> bool {
        let Event::Down(key) = ev else { return false };
        // save name
        if let Some((slot, mut text)) = self.menu.entering.take() {
            match key {
                KEY_ESCAPE => {}
                KEY_ENTER => {
                    if !text.is_empty() {
                        self.m_do_save(slot, text);
                    }
                }
                _ => {
                    let c = key.to_ascii_uppercase();
                    if key == KEY_BACKSPACE {
                        text.pop();
                    } else if (b' '..=b'_').contains(&c) && text.len() < 23 && self.m_width(&text) < 176 {
                        text.push(c as char);
                    }
                    self.menu.entering = Some((slot, text));
                }
            }
            return true;
        }
        if let Some((_, a)) = &self.menu.message {
            let a = *a;
            if a != Answer::None && !matches!(key, b' ' | b'n' | b'y' | KEY_ESCAPE) {
                return false;
            }
            self.menu.active = self.menu.message_last_active;
            self.menu.message = None;
            self.m_answer(a, key);
            self.menu.active = false;
            self.ui(sfx_swtchx);
            return true;
        }
        if !self.menu.active {
            return self.m_function_key(key);
        }
        let items = self.m_items();
        let n = items.len();
        let i = self.menu.item;
        let cur = self.menu.current as usize;
        match key {
            KEY_DOWN | KEY_UP => loop {
                let d = if key == KEY_DOWN { 1 } else { n - 1 };
                self.menu.item = (self.menu.item + d) % n;
                self.ui(sfx_pstop);
                if self.m_status(self.menu.item) != -1 {
                    break;
                }
            },
            KEY_LEFT | KEY_RIGHT => {
                if self.m_status(i) == 2 {
                    self.ui(sfx_stnmov);
                    self.m_select(i, key == KEY_RIGHT);
                }
            }
            KEY_ENTER => {
                let s = self.m_status(i);
                if s > 0 {
                    self.menu.last[cur] = i;
                    self.m_select(i, true);
                    self.ui(if s == 2 { sfx_stnmov } else { sfx_pistol });
                }
            }
            KEY_ESCAPE => {
                self.menu.last[cur] = i;
                self.menu.active = false;
                self.ui(sfx_swtchx);
            }
            KEY_BACKSPACE => {
                self.menu.last[cur] = i;
                if let Some(p) = self.m_prev() {
                    self.menu.goto(p);
                    self.ui(sfx_swtchn);
                }
            }
            _ => {
                let Some(k) = (1..=n).map(|k| (i + k) % n).find(|&k| key != 0 && items[k].2 == key) else {
                    return false;
                };
                self.menu.item = k;
                self.ui(sfx_pstop);
            }
        }
        true
    }

    /// Keys while the menu is closed
    fn m_function_key(&mut self, key: u8) -> bool {
        if matches!(key, b'-' | b'=') {
            if self.am.active {
                return false;
            }
            self.m_size(key == b'=');
            self.ui(sfx_stnmov);
            return true;
        }
        if key == KEY_ESCAPE {
            self.m_start_control_panel();
            self.ui(sfx_swtchn);
            return true;
        }
        if key == KEY_F11 {
            self.v.gamma = (self.v.gamma + 1) % 5;
            self.msg(self.consoleplayer, &format!("GAMMALVL{}", self.v.gamma));
            self.v.palette = 0;
            return true;
        }
        if !(KEY_F1..KEY_F1 + 10).contains(&key) {
            return false;
        }
        self.ui(sfx_swtchn);
        match key - KEY_F1 {
            0 => {
                self.m_start_control_panel();
                self.menu.current = if self.ver >= Ver::Ultimate && self.mode == GameMode::Retail { Read2 } else { Read1 };
                self.menu.item = 0;
            }
            1 => {
                self.m_start_control_panel();
                self.m_save_game();
            }
            2 => {
                self.m_start_control_panel();
                self.m_load_game();
            }
            3 => {
                self.m_start_control_panel();
                self.menu.current = Sound;
                self.menu.item = 0;
            }
            4 => self.m_change_detail(),
            5 => self.m_quicksave(),
            6 => self.m_end_game(),
            7 => self.m_change_messages(),
            8 => self.m_quickload(),
            _ => self.m_quit(),
        }
        true
    }

    // ---- drawing -------------------------------------------------------------------

    fn m_width(&self, s: &str) -> i32 {
        s.bytes().map(|c| self.font_width(c).unwrap_or(4)).sum()
    }
    fn m_text(&mut self, x: i32, y: i32, s: &str) {
        self.draw_text_line(x, y, s, false);
    }
    fn m_thermo(&mut self, x: i32, y: i32, width: i32, dot: i32) {
        self.patch(x, y, "M_THERML");
        for k in 0..width {
            self.patch(x + 8 + 8 * k, y, "M_THERMM");
        }
        self.patch(x + 8 + 8 * width, y, "M_THERMR");
        self.patch(x + 8 + 8 * dot, y, "M_THERMO");
    }

    pub fn m_drawer(&mut self) {
        self.menu.helpscreen = false;
        if let Some((text, _)) = self.menu.message.clone() {
            let h = self.pinfo("STCFN033").h;
            let mut y = 100 - h * text.split('\n').count() as i32 / 2;
            for l in text.split('\n') {
                let x = 160 - self.m_width(l) / 2;
                self.m_text(x, y, l);
                y += h;
            }
            return;
        }
        if !self.menu.active {
            return;
        }
        let (x, y) = self.m_pos();
        match self.menu.current {
            Main => self.patch(94, 2, "M_DOOM"),
            Episode => self.patch(54, 38, "M_EPISOD"),
            New => {
                self.patch(96, 14, "M_NEWG");
                self.patch(54, 38, "M_SKILL");
            }
            Options => {
                self.patch(108, 15, "M_OPTTTL");
                self.patch(235, 69, if self.menu.detail != 0 { "M_GDLOW" } else { "M_GDHIGH" });
                self.patch(180, 53, if self.menu.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                self.m_thermo(60, 133, 10, self.input.sensitivity);
                self.m_thermo(60, 101, 9, self.menu.screenblocks - 3);
            }
            Sound => {
                self.patch(60, 38, "M_SVOL");
                self.m_thermo(80, 80, 16, self.snd.sfx_volume / 8);
                self.m_thermo(80, 112, 16, self.menu.music_volume);
            }
            Read1 | Read2 => {
                let com = self.mode == GameMode::Commercial;
                let n = match self.menu.current {
                    Read1 if com => "HELP",
                    Read1 => "HELP1",
                    _ if com => "CREDIT",
                    _ if self.ver >= Ver::Ultimate => "HELP1",
                    _ => "HELP2",
                };
                self.menu.helpscreen = true;
                self.patch(0, 0, n);
            }
            Load | Save => {
                self.patch(72, 28, if self.menu.current == Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = y + 16 * i as i32;
                    self.patch(x - 8, y + 7, "M_LSLEFT");
                    for k in 0..24 {
                        self.patch(x + 8 * k, y + 7, "M_LSCNTR");
                    }
                    self.patch(x + 192, y + 7, "M_LSRGHT");
                    let mut t =
                        self.menu.slots[i].clone().unwrap_or_else(|| self.strings["EMPTYSTRING"].clone());
                    if let Some((s, e)) = &self.menu.entering {
                        if *s == i {
                            t = format!("{e}_");
                        }
                    }
                    self.m_text(x, y, &t);
                }
            }
        }
        for (i, it) in self.m_items().iter().enumerate() {
            if !it.1.is_empty() {
                self.patch(x, y + 16 * i as i32, it.1);
            }
        }
        let skull = ["M_SKULL1", "M_SKULL2"][self.menu.skull];
        self.patch(x - 32, y - 5 + 16 * self.menu.item as i32, skull);
    }
}
