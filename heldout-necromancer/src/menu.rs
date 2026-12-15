//! Menus and menu messages (spec ch10 §10.4, ch16 U10-U14).
use crate::game::*;
use crate::input::*;
use crate::tables::*;
use crate::video::{font_height, string_width, write_text};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Id {
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Read1,
    Read2,
    Load,
    Save,
}

/// What a confirmed y/n message does.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Reply {
    None,
    Nightmare,
    EndGame,
    QuickSave,
    QuickLoad,
    Quit,
}

#[derive(Clone, Copy)]
struct Item {
    /// -1 blank, 0 not selectable, 1 normal, 2 slider
    status: i32,
    patch: &'static str,
    key: u8,
}

struct Message {
    text: String,
    reply: Reply,
    input: bool,
    wasactive: bool,
}

pub struct Menu {
    pub active: bool,
    cur: Id,
    item: usize,
    laston: [usize; 9],
    skull: usize,
    skullcounter: i32,
    epi: i32,
    msg: Option<Message>,
    quicksave: i32,
    entering: bool,
    saveslot: usize,
    oldtext: String,
    slots: [Option<String>; 6],
}

impl Default for Menu {
    fn default() -> Self {
        let mut laston = [0; 9];
        laston[Id::Skill as usize] = 2;
        Menu {
            active: false,
            cur: Id::Main,
            item: 0,
            laston,
            skull: 0,
            skullcounter: 10,
            epi: 0,
            msg: None,
            quicksave: -1,
            entering: false,
            saveslot: 0,
            oldtext: String::new(),
            slots: Default::default(),
        }
    }
}

const fn it(status: i32, patch: &'static str, key: u8) -> Item {
    Item { status, patch, key }
}
const BLANK: Item = it(-1, "", 0);

const QUIT1: [&str; 8] = [
    "are you sure you want to\nquit this great game?",
    "please don't leave, there's more\ndemons to toast!",
    "let's beat it -- this is turning\ninto a bloodbath!",
    "i wouldn't leave if i were you.\ndos is much worse.",
    "you're trying to say you like dos\nbetter than me, right?",
    "don't leave yet -- there's a\ndemon around that corner!",
    "ya know, next time you come in here\ni'm gonna toast ya.",
    "go ahead and leave. see if i care.",
];
const QUIT2: [&str; 8] = [
    "are you sure you want to\nquit this great game?",
    "you want to quit?\nthen, thou hast lost an eighth!",
    "don't go now, there's a \ndimensional shambler waiting\nat the dos prompt!",
    "get outta here and go back\nto your boring programs.",
    "if i were your boss, i'd \n deathmatch ya in a minute!",
    "look, bud. you leave now\nand you forfeit your body count!",
    "just leave. when you come\nback, i'll be waiting with a bat.",
    "you're lucky i don't smack\nyou for thinking about leaving.",
];

pub fn save_file(slot: i32) -> String {
    format!("doomsav{slot}.dsg")
}

impl Game {
    fn m_items(&self, id: Id) -> Vec<Item> {
        match id {
            Id::Main => {
                let mut v = vec![
                    it(1, "M_NGAME", b'n'),
                    it(1, "M_OPTION", b'o'),
                    it(1, "M_LOADG", b'l'),
                    it(1, "M_SAVEG", b's'),
                ];
                if !self.commercial() {
                    v.push(it(1, "M_RDTHIS", b'r'));
                }
                v.push(it(1, "M_QUITG", b'q'));
                v
            }
            Id::Episode => {
                let v = [
                    it(1, "M_EPI1", b'k'),
                    it(1, "M_EPI2", b't'),
                    it(1, "M_EPI3", b'i'),
                    it(1, "M_EPI4", b't'),
                ];
                v[..if self.ult() { 4 } else { 3 }].to_vec()
            }
            Id::Skill => vec![
                it(1, "M_JKILL", b'i'),
                it(1, "M_ROUGH", b'h'),
                it(1, "M_HURT", b'h'),
                it(1, "M_ULTRA", b'u'),
                it(1, "M_NMARE", b'n'),
            ],
            Id::Options => vec![
                it(1, "M_ENDGAM", b'e'),
                it(1, "M_MESSG", b'm'),
                it(1, "M_DETAIL", b'g'),
                it(2, "M_SCRNSZ", b's'),
                BLANK,
                it(2, "M_MSENS", b'm'),
                BLANK,
                it(1, "M_SVOL", b's'),
            ],
            Id::Sound => vec![it(2, "M_SFXVOL", b's'), BLANK, it(2, "M_MUSVOL", b'm'), BLANK],
            Id::Read1 | Id::Read2 => vec![it(1, "", 0)],
            Id::Load => (0..6).map(|i| it(self.menu.slots[i].is_some() as i32, "", b'1' + i as u8)).collect(),
            Id::Save => (0..6).map(|i| it(1, "", b'1' + i)).collect(),
        }
    }

    fn m_pos(&self, id: Id) -> (i32, i32) {
        match id {
            Id::Main => (97, if self.commercial() { 72 } else { 64 }),
            Id::Episode | Id::Skill => (48, 63),
            Id::Options => (60, 37),
            Id::Sound => (80, 64),
            Id::Read1 if self.commercial() => (330, 165),
            Id::Read1 => (280, 185),
            Id::Read2 => (330, 175),
            Id::Load | Id::Save => (80, 54),
        }
    }

    fn m_prev(&self, id: Id) -> Option<Id> {
        match id {
            Id::Main => None,
            Id::Skill if !self.commercial() => Some(Id::Episode),
            Id::Sound => Some(Id::Options),
            Id::Read2 => Some(Id::Read1),
            _ => Some(Id::Main),
        }
    }

    fn m_open(&mut self, id: Id) {
        self.menu.cur = id;
        self.menu.item = self.menu.laston[id as usize];
    }

    pub fn m_start_control_panel(&mut self) {
        if !self.menu.active {
            self.menu.active = true;
            self.m_open(Id::Main);
        }
    }

    pub fn m_ticker(&mut self) {
        self.menu.skullcounter -= 1;
        if self.menu.skullcounter <= 0 {
            self.menu.skull ^= 1;
            self.menu.skullcounter = 8;
        }
    }

    fn m_message(&mut self, text: String, reply: Reply) {
        let wasactive = self.menu.active;
        self.menu.msg = Some(Message { text, reply, input: reply != Reply::None, wasactive });
        self.menu.active = true;
    }

    fn m_note(&mut self, name: &str) {
        let s = self.s(name);
        self.m_message(s, Reply::None);
    }

    fn m_snd(&mut self, s: usize) {
        self.s_start(Org::Null, s);
    }

    fn player_message(&mut self, name: &str) {
        let s = self.s(name);
        self.players[self.consoleplayer].message = Some(s);
    }

    // ------------------------------------------------------------ actions

    fn m_read_save_strings(&mut self) {
        for i in 0..6 {
            self.menu.slots[i] = std::fs::read(save_file(i as i32)).ok().map(|d| {
                let d = &d[..d.len().min(24)];
                String::from_utf8_lossy(d.split(|&b| b == 0).next().unwrap_or(&[])).into_owned()
            });
        }
    }

    fn m_load_game(&mut self) {
        if self.netgame {
            self.m_note("LOADNET");
        } else {
            self.m_read_save_strings();
            self.m_open(Id::Load);
        }
    }

    fn m_save_game(&mut self) {
        if !self.usergame {
            self.m_note("SAVEDEAD");
        } else if self.gamestate == Gs::Level {
            self.m_read_save_strings();
            self.m_open(Id::Save);
        }
    }

    fn m_load_slot(&mut self, slot: i32) {
        self.savename = save_file(slot);
        self.gameaction = Ga::LoadGame;
        self.menu.active = false;
    }

    fn m_do_save(&mut self, slot: usize) {
        self.savegameslot = slot as i32;
        self.savedescription = self.menu.slots[slot].clone().unwrap_or_default();
        self.sendsave = true;
        self.menu.active = false;
        if self.menu.quicksave == -2 {
            self.menu.quicksave = slot as i32;
        }
    }

    fn m_quick_save(&mut self) {
        if !self.usergame {
            self.m_snd(sfx_oof);
        } else if self.gamestate == Gs::Level {
            if self.menu.quicksave < 0 {
                self.m_start_control_panel();
                self.m_read_save_strings();
                self.m_open(Id::Save);
                self.menu.quicksave = -2;
            } else {
                let t = self.menu.slots[self.menu.quicksave as usize].clone().unwrap_or_default();
                let s = self.s("QSPROMPT").replace("%s", &t);
                self.m_message(s, Reply::QuickSave);
            }
        }
    }

    fn m_quick_load(&mut self) {
        if self.netgame {
            self.m_note("QLOADNET");
        } else if self.menu.quicksave < 0 {
            self.m_note("QSAVESPOT");
        } else {
            let t = self.menu.slots[self.menu.quicksave as usize].clone().unwrap_or_default();
            let s = self.s("QLPROMPT").replace("%s", &t);
            self.m_message(s, Reply::QuickLoad);
        }
    }

    fn m_end_game(&mut self) {
        if !self.usergame {
            self.m_snd(sfx_oof);
        } else if self.netgame {
            self.m_note("NETEND");
        } else {
            let s = self.s("ENDGAME");
            self.m_message(s, Reply::EndGame);
        }
    }

    fn m_change_messages(&mut self) {
        self.opts.show_messages = !self.opts.show_messages;
        self.player_message(if self.opts.show_messages { "MSGON" } else { "MSGOFF" });
        self.hu.force = true;
    }

    fn m_change_detail(&mut self) {
        self.opts.detail ^= 1;
        self.r.set_view_size(self.opts.screenblocks, self.opts.detail);
        self.player_message(if self.opts.detail == 0 { "DETAILHI" } else { "DETAILLO" });
    }

    fn m_size_display(&mut self, dir: i32) {
        let b = (self.opts.screenblocks + dir).clamp(3, 11);
        if b != self.opts.screenblocks {
            self.opts.screenblocks = b;
        }
        self.r.set_view_size(b, self.opts.detail);
    }

    fn m_quit(&mut self) {
        let list = if self.commercial() { QUIT2 } else { QUIT1 };
        let s = format!("{}\n\n{}", list[(self.gametic % 8) as usize], self.s("DOSY"));
        self.m_message(s, Reply::Quit);
    }

    fn m_reply(&mut self, r: Reply) {
        match r {
            Reply::None => {}
            Reply::Nightmare => {
                self.defered_init_new(4, self.menu.epi + 1, 1);
                self.menu.active = false;
            }
            Reply::EndGame => {
                self.menu.laston[self.menu.cur as usize] = self.menu.item;
                self.start_title();
            }
            Reply::QuickSave => {
                self.m_do_save(self.menu.quicksave as usize);
                self.m_snd(sfx_swtchx);
            }
            Reply::QuickLoad => {
                self.m_load_slot(self.menu.quicksave);
                self.m_snd(sfx_swtchx);
            }
            Reply::Quit => {
                const S1: [usize; 8] = [
                    sfx_pldeth, sfx_dmpain, sfx_popain, sfx_slop, sfx_telept, sfx_posit1, sfx_posit3, sfx_sgtatk,
                ];
                const S2: [usize; 8] = [
                    sfx_vilact, sfx_getpow, sfx_boscub, sfx_slop, sfx_skeswg, sfx_kntdth, sfx_bspact, sfx_sgtatk,
                ];
                let i = ((self.gametic >> 2) & 7) as usize;
                self.m_snd(if self.commercial() { S2[i] } else { S1[i] });
                self.quit = true;
            }
        }
    }

    fn m_select(&mut self, i: usize) {
        match (self.menu.cur, i) {
            (Id::Main, 0) => {
                if self.netgame && !self.demoplayback {
                    self.m_note("NEWGAME");
                } else {
                    self.m_open(if self.commercial() { Id::Skill } else { Id::Episode });
                }
            }
            (Id::Main, 1) => self.m_open(Id::Options),
            (Id::Main, 2) => self.m_load_game(),
            (Id::Main, 3) => self.m_save_game(),
            (Id::Main, 4) if !self.commercial() => self.m_open(if self.ult() { Id::Read2 } else { Id::Read1 }),
            (Id::Main, _) => self.m_quit(),
            (Id::Episode, _) => {
                if self.gamemode == SHAREWARE && i != 0 {
                    self.m_open(Id::Read1);
                    self.m_note("SWSTRING");
                } else {
                    self.menu.epi = i as i32;
                    self.m_open(Id::Skill);
                }
            }
            (Id::Skill, 4) => {
                let s = self.s("NIGHTMARE");
                self.m_message(s, Reply::Nightmare);
            }
            (Id::Skill, _) => {
                self.defered_init_new(i as i32, self.menu.epi + 1, 1);
                self.menu.active = false;
            }
            (Id::Options, 0) => self.m_end_game(),
            (Id::Options, 1) => self.m_change_messages(),
            (Id::Options, 2) => self.m_change_detail(),
            (Id::Options, 7) => self.m_open(Id::Sound),
            (Id::Read1, _) if !self.commercial() => self.m_open(Id::Read2),
            (Id::Read1 | Id::Read2, _) => self.m_open(Id::Main),
            (Id::Load, _) => self.m_load_slot(i as i32),
            (Id::Save, _) => {
                self.menu.entering = true;
                self.menu.saveslot = i;
                self.menu.oldtext = self.menu.slots[i].clone().unwrap_or_default();
                self.menu.slots[i] = Some(self.menu.oldtext.clone());
            }
            _ => {}
        }
    }

    fn m_slide(&mut self, i: usize, dir: i32) {
        match (self.menu.cur, i) {
            (Id::Options, 3) => self.m_size_display(dir),
            (Id::Options, 5) => self.opts.mouse_sens = (self.opts.mouse_sens + dir).clamp(0, 9),
            (Id::Sound, 0) => self.opts.sfx_volume = (self.opts.sfx_volume + dir).clamp(0, 15),
            (Id::Sound, 2) => self.opts.music_volume = (self.opts.music_volume + dir).clamp(0, 15),
            _ => {}
        }
    }

    // ------------------------------------------------------------ input

    pub fn m_responder(&mut self, ev: Event) -> bool {
        let Event::Key { down: true, key: ch } = ev else { return false };
        if self.menu.entering {
            self.m_enter_text(ch);
            return true;
        }
        if let Some(m) = &self.menu.msg {
            if m.input && !matches!(ch, b' ' | b'n' | b'y' | KEY_ESCAPE) {
                return false;
            }
            let reply = m.reply;
            self.menu.active = m.wasactive;
            self.menu.msg = None;
            if ch == b'y' {
                self.m_reply(reply);
            }
            self.menu.active = false;
            if reply != Reply::Quit || ch != b'y' {
                self.m_snd(sfx_swtchx);
            }
            return true;
        }
        if !self.menu.active {
            return self.m_function_key(ch);
        }
        let items = self.m_items(self.menu.cur);
        let n = items.len();
        let i = self.menu.item.min(n - 1);
        self.menu.item = i;
        match ch {
            KEY_DOWNARROW | KEY_UPARROW => loop {
                let d = if ch == KEY_DOWNARROW { 1 } else { n - 1 };
                self.menu.item = (self.menu.item + d) % n;
                self.m_snd(sfx_pstop);
                if items[self.menu.item].status != -1 {
                    break;
                }
            },
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if items[i].status == 2 {
                    self.m_snd(sfx_stnmov);
                    self.m_slide(i, if ch == KEY_LEFTARROW { -1 } else { 1 });
                }
            }
            KEY_ENTER => {
                if items[i].status > 0 {
                    self.menu.laston[self.menu.cur as usize] = i;
                    if items[i].status == 2 {
                        self.m_slide(i, 1);
                        self.m_snd(sfx_stnmov);
                    } else {
                        self.m_select(i);
                        self.m_snd(sfx_pistol);
                    }
                }
            }
            KEY_ESCAPE => {
                self.menu.laston[self.menu.cur as usize] = i;
                self.menu.active = false;
                self.m_snd(sfx_swtchx);
            }
            KEY_BACKSPACE => {
                self.menu.laston[self.menu.cur as usize] = i;
                if let Some(p) = self.m_prev(self.menu.cur) {
                    self.m_open(p);
                    self.m_snd(sfx_swtchn);
                }
            }
            _ => {
                let Some(j) = (i + 1..n).chain(0..=i).find(|&j| ch != 0 && items[j].key == ch) else {
                    return false;
                };
                self.menu.item = j;
                self.m_snd(sfx_pstop);
            }
        }
        true
    }

    fn m_enter_text(&mut self, ch: u8) {
        let slot = self.menu.saveslot;
        let mut t = self.menu.slots[slot].clone().unwrap_or_default();
        match ch {
            KEY_BACKSPACE => {
                t.pop();
            }
            KEY_ESCAPE => {
                self.menu.entering = false;
                t = std::mem::take(&mut self.menu.oldtext);
            }
            KEY_ENTER => {
                self.menu.entering = false;
                if !t.is_empty() {
                    self.m_do_save(slot);
                }
            }
            _ => {
                let c = ch.to_ascii_uppercase();
                if (b' '..=b'_').contains(&c) && t.len() < 23 && string_width(&self.wad, &t) < 176 {
                    t.push(c as char);
                }
            }
        }
        self.menu.slots[slot] = Some(t);
    }

    fn m_function_key(&mut self, ch: u8) -> bool {
        const F2: u8 = KEY_F1 + 1;
        const F3: u8 = KEY_F1 + 2;
        const F4: u8 = KEY_F1 + 3;
        const F5: u8 = KEY_F1 + 4;
        const F6: u8 = KEY_F1 + 5;
        const F7: u8 = KEY_F1 + 6;
        const F8: u8 = KEY_F1 + 7;
        const F9: u8 = KEY_F1 + 8;
        const F10: u8 = KEY_F1 + 9;
        match ch {
            b'-' | b'=' => {
                if self.am.active {
                    return false;
                }
                self.m_size_display(if ch == b'-' { -1 } else { 1 });
                self.m_snd(sfx_stnmov);
                return true;
            }
            KEY_F11 => {
                self.opts.usegamma = (self.opts.usegamma + 1) % 5;
                self.vid.gamma = self.opts.usegamma;
                self.vid.palette = 0;
                self.player_message(&format!("GAMMALVL{}", self.opts.usegamma));
                return true;
            }
            KEY_F1..=F10 | KEY_ESCAPE => self.m_snd(sfx_swtchn),
            _ => return false,
        }
        match ch {
            KEY_F1 => {
                self.m_start_control_panel();
                self.m_open(if self.ult() && !self.commercial() { Id::Read2 } else { Id::Read1 });
                self.menu.item = 0;
            }
            F2 => {
                self.m_start_control_panel();
                self.m_save_game();
            }
            F3 => {
                self.m_start_control_panel();
                self.m_load_game();
            }
            F4 => {
                self.m_start_control_panel();
                self.m_open(Id::Sound);
                self.menu.item = 0;
            }
            F5 => self.m_change_detail(),
            F6 => self.m_quick_save(),
            F7 => self.m_end_game(),
            F8 => self.m_change_messages(),
            F9 => self.m_quick_load(),
            F10 => self.m_quit(),
            _ => self.m_start_control_panel(),
        }
        true
    }

    // ------------------------------------------------------------ drawing

    fn m_patch(&mut self, n: &str, x: i32, y: i32) {
        if self.wad.check(n).is_some() {
            self.vid.patch(&self.wad, n, 0, x, y);
        }
    }

    fn m_text(&mut self, x: i32, y: i32, s: &str) {
        write_text(&mut self.vid.screens[0], &self.wad, x, y, s);
    }

    fn m_thermo(&mut self, x: i32, y: i32, width: i32, dot: i32) {
        self.m_patch("M_THERML", x, y);
        for k in 0..width {
            self.m_patch("M_THERMM", x + 8 + 8 * k, y);
        }
        self.m_patch("M_THERMR", x + 8 + 8 * width, y);
        self.m_patch("M_THERMO", x + 8 + 8 * dot, y);
    }

    fn m_slots(&mut self) {
        for i in 0..6 {
            let y = 54 + 16 * i as i32;
            self.m_patch("M_LSLEFT", 72, y + 7);
            for k in 0..24 {
                self.m_patch("M_LSCNTR", 80 + 8 * k, y + 7);
            }
            self.m_patch("M_LSRGHT", 272, y + 7);
            let s = self.menu.slots[i].clone().unwrap_or_else(|| self.s("EMPTYSTRING"));
            self.m_text(80, y, &s);
        }
    }

    pub fn m_drawer(&mut self) {
        self.disp.inhelpscreens = false;
        if let Some(m) = &self.menu.msg {
            let text = m.text.clone();
            let h = font_height(&self.wad);
            let mut y = 100 - h * text.split('\n').count() as i32 / 2;
            for l in text.split('\n') {
                let x = 160 - string_width(&self.wad, l) / 2;
                self.m_text(x, y, l);
                y += h;
            }
            return;
        }
        if !self.menu.active {
            return;
        }
        match self.menu.cur {
            Id::Main => self.m_patch("M_DOOM", 94, 2),
            Id::Episode => self.m_patch("M_EPISOD", 54, 38),
            Id::Skill => {
                self.m_patch("M_NEWG", 96, 14);
                self.m_patch("M_SKILL", 54, 38);
            }
            Id::Options => {
                self.m_patch("M_OPTTTL", 108, 15);
                self.m_patch(if self.opts.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" }, 235, 69);
                self.m_patch(if self.opts.show_messages { "M_MSGON" } else { "M_MSGOFF" }, 180, 53);
                self.m_thermo(60, 133, 10, self.opts.mouse_sens);
                self.m_thermo(60, 101, 9, self.opts.screenblocks - 3);
            }
            Id::Sound => {
                self.m_patch("M_SVOL", 60, 38);
                self.m_thermo(80, 80, 16, self.opts.sfx_volume);
                self.m_thermo(80, 112, 16, self.opts.music_volume);
            }
            Id::Read1 | Id::Read2 => {
                self.disp.inhelpscreens = true;
                let n = match self.menu.cur {
                    Id::Read1 if self.commercial() => "HELP",
                    Id::Read1 => "HELP1",
                    _ if self.ult() || self.commercial() => "CREDIT",
                    _ => "HELP2",
                };
                self.m_patch(n, 0, 0);
            }
            Id::Load => {
                self.m_patch("M_LOADG", 72, 28);
                self.m_slots();
            }
            Id::Save => {
                self.m_patch("M_SAVEG", 72, 28);
                self.m_slots();
                if self.menu.entering {
                    let t = self.menu.slots[self.menu.saveslot].clone().unwrap_or_default();
                    let x = 80 + string_width(&self.wad, &t);
                    self.m_text(x, 54 + 16 * self.menu.saveslot as i32, "_");
                }
            }
        }
        let (x, y) = self.m_pos(self.menu.cur);
        for (i, it) in self.m_items(self.menu.cur).iter().enumerate() {
            if !it.patch.is_empty() {
                self.m_patch(it.patch, x, y + 16 * i as i32);
            }
        }
        let s = ["M_SKULL1", "M_SKULL2"][self.menu.skull];
        self.m_patch(s, x - 32, y - 5 + 16 * self.menu.item as i32);
    }
}
