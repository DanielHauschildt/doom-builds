//! Menus, notes and questions (spec chapter 10 section 4).
use crate::game::*;
use crate::input::*;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Page { #[default] Main, Episode, Skill, Options, Sound, Load, Save, Help1, Help2 }

#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    None, NewGame, Options, Load, Save, Help, Quit, Episode(i32), Skill(i32), EndGame, Messages, Detail, Size, Mouse, Sound,
    SfxVol, MusVol, LoadSlot(i32), SaveSlot(i32), Help2, HelpEnd,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Ask { Note, Nightmare, EndGame, Quit, QuickSave, QuickLoad }

/// graphic, letter, is a slider, effect
type Item = (&'static str, u8, bool, Act);

#[derive(Default)]
pub struct Menu {
    pub active: bool,
    page: Page,
    item: usize,
    stored: [usize; 9],
    skull: usize,
    skullcount: i32,
    ask: Option<(String, Ask)>,
    epi: i32,
    slots: [Option<String>; 6],
    typing: Option<(usize, String, String)>,
    quickslot: Option<usize>,
    pickquick: bool,
    /// tics until the program ends
    pub quitting: Option<i32>,
    mouse: (i32, i32),
    mousewait: i32,
}

impl Menu {
    pub fn new() -> Menu {
        let mut m = Menu { skullcount: 10, ..Default::default() };
        m.stored[Page::Skill as usize] = 2;
        m
    }
}

impl Game {
    fn m_items(&self, p: Page) -> Vec<Item> {
        use Act::*;
        let e: Item = ("", 0, false, None);
        match p {
            Page::Main => {
                let mut v: Vec<Item> = vec![
                    ("M_NGAME", b'n', false, NewGame),
                    ("M_OPTION", b'o', false, Options),
                    ("M_LOADG", b'l', false, Load),
                    ("M_SAVEG", b's', false, Save),
                ];
                if !self.commercial() {
                    v.push(("M_RDTHIS", b'r', false, Help));
                }
                v.push(("M_QUITG", b'q', false, Quit));
                v
            }
            Page::Episode => {
                let mut v: Vec<Item> =
                    vec![("M_EPI1", b'k', false, Episode(1)), ("M_EPI2", b't', false, Episode(2)), ("M_EPI3", b'i', false, Episode(3))];
                if self.version >= VULT {
                    v.push(("M_EPI4", b't', false, Episode(4)));
                }
                v
            }
            Page::Skill => vec![
                ("M_JKILL", b'i', false, Skill(0)),
                ("M_ROUGH", b'h', false, Skill(1)),
                ("M_HURT", b'h', false, Skill(2)),
                ("M_ULTRA", b'u', false, Skill(3)),
                ("M_NMARE", b'n', false, Skill(4)),
            ],
            Page::Options => vec![
                ("M_ENDGAM", b'e', false, EndGame),
                ("M_MESSG", b'm', false, Messages),
                ("M_DETAIL", b'g', false, Detail),
                ("M_SCRNSZ", b's', true, Size),
                e,
                ("M_MSENS", b'm', true, Mouse),
                e,
                ("M_SVOL", b's', false, Sound),
            ],
            Page::Sound => vec![("M_SFXVOL", b's', true, SfxVol), e, ("M_MUSVOL", b'm', true, MusVol), e],
            Page::Load => (0..6).map(|i| ("", b'1' + i as u8, false, LoadSlot(i))).collect(),
            Page::Save => (0..6).map(|i| ("", b'1' + i as u8, false, SaveSlot(i))).collect(),
            Page::Help1 => vec![("", 0, false, if self.version < VULT && !self.commercial() { Help2 } else { HelpEnd })],
            Page::Help2 => vec![("", 0, false, HelpEnd)],
        }
    }
    fn m_place(&self, p: Page) -> (i32, i32) {
        match p {
            Page::Main => (97, if self.commercial() { 72 } else { 64 }),
            Page::Episode | Page::Skill => (48, 63),
            Page::Options => (60, 37),
            Page::Sound => (80, 64),
            Page::Load | Page::Save => (80, 54),
            // the skull stands 32 left and 5 above
            Page::Help1 => {
                if self.version < VULT && !self.commercial() { (280, 185) } else if self.commercial() && self.version < VULT { (330, 165) } else { (330, 175) }
            }
            Page::Help2 => (330, 175),
        }
    }
    fn m_before(&self, p: Page) -> Option<Page> {
        match p {
            Page::Main => None,
            Page::Skill if !self.commercial() => Some(Page::Episode),
            Page::Sound => Some(Page::Options),
            Page::Help1 if self.version >= VULT => None,
            Page::Help2 => Some(Page::Help1),
            _ => Some(Page::Main),
        }
    }
    fn m_goto(&mut self, p: Page) {
        self.menu.page = p;
        self.menu.item = self.menu.stored[p as usize];
    }
    pub fn m_start_control(&mut self) {
        if !self.menu.active {
            self.menu.active = true;
            self.m_goto(Page::Main);
        }
    }
    fn m_note(&mut self, key: &str) {
        let t = self.txt(key);
        self.m_ask(t, Ask::Note);
    }
    fn m_ask(&mut self, t: String, a: Ask) {
        self.menu.ask = Some((t, a));
        self.menu.active = true;
    }

    pub fn m_ticker(&mut self) {
        let m = &mut self.menu;
        m.skullcount -= 1;
        if m.skullcount <= 0 {
            m.skull ^= 1;
            m.skullcount = 8;
        }
        if m.mousewait > 0 {
            m.mousewait -= 1;
        }
        if let Some(q) = m.quitting.as_mut() {
            *q -= 1;
            if *q <= 0 {
                self.quit = true;
            }
        }
    }

    fn own_game(&self) -> bool {
        self.usergame
    }

    // ---- what the items do ----
    fn m_act(&mut self, a: Act, dir: i32) {
        let me = self.consoleplayer;
        match a {
            Act::None => {}
            Act::NewGame => {
                if self.netgame && !self.demoplayback {
                    self.m_note("note new game in network game");
                } else {
                    self.m_goto(if self.commercial() { Page::Skill } else { Page::Episode });
                }
            }
            Act::Episode(e) => {
                if self.edition == Edition::Shareware && e > 1 {
                    self.m_note("note shareware");
                    self.m_goto(Page::Help1);
                } else {
                    self.menu.epi = e;
                    self.m_goto(Page::Skill);
                }
            }
            Act::Skill(s) => {
                if s == 4 {
                    let t = self.txt("ask nightmare");
                    self.m_ask(t, Ask::Nightmare);
                } else {
                    let e = if self.commercial() { 1 } else { self.menu.epi };
                    self.defered_init_new(s, e, 1);
                    self.menu.active = false;
                }
            }
            Act::Options => self.m_goto(Page::Options),
            Act::Sound => self.m_goto(Page::Sound),
            Act::Load => {
                if self.netgame {
                    self.m_note("note load in network game");
                } else {
                    self.m_read_slots();
                    self.m_goto(Page::Load);
                }
            }
            Act::Save => {
                if !self.own_game() {
                    self.m_note("note save without game");
                } else if self.phase == Phase::Level {
                    self.m_read_slots();
                    self.m_goto(Page::Save);
                }
            }
            Act::LoadSlot(i) => {
                if self.menu.slots[i as usize].is_some() {
                    self.saveslot = i;
                    self.pending = Pending::LoadGame;
                    self.menu.active = false;
                }
            }
            Act::SaveSlot(i) => {
                let empty = self.txt("empty slot");
                let old = self.menu.slots[i as usize].clone().unwrap_or(empty.clone());
                let t = if old == empty { String::new() } else { old.clone() };
                self.menu.typing = Some((i as usize, t, old));
            }
            Act::Help => self.m_goto(Page::Help1),
            Act::Help2 => self.m_goto(Page::Help2),
            Act::HelpEnd => self.m_goto(Page::Main),
            Act::Quit => {
                let k = if self.commercial() { "quit Doom II" } else { "quit Doom I" };
                let t = format!("{}\n\n{}", self.txt(&format!("{} {}", k, self.gametic % 8)), self.txt("quit ending"));
                self.m_ask(t, Ask::Quit);
            }
            Act::EndGame => {
                if !self.own_game() {
                    self.sound_none(SFX_OOF);
                } else if self.netgame {
                    self.m_note("note end network game");
                } else {
                    let t = self.txt("ask end game");
                    self.m_ask(t, Ask::EndGame);
                }
            }
            Act::Messages => {
                let v = 1 - self.cfg.num("show_messages");
                self.cfg.set("show_messages", v);
                self.msg(me, if v != 0 { "messages on" } else { "messages off" });
                self.hu.priority = true;
            }
            Act::Detail => {
                self.disp.detail ^= 1;
                self.disp.setsize = true;
                self.cfg.set("detaillevel", self.disp.detail);
                self.msg(me, if self.disp.detail == 0 { "high detail" } else { "low detail" });
            }
            Act::Size => {
                let v = (self.disp.screenblocks + dir).clamp(3, 11);
                self.disp.screenblocks = v;
                self.disp.setsize = true;
                self.cfg.set("screenblocks", v);
            }
            Act::Mouse => {
                let v = (self.cfg.num("mouse_sensitivity") + dir).clamp(0, 9);
                self.cfg.set("mouse_sensitivity", v);
            }
            Act::SfxVol => {
                let v = (self.cfg.num("sfx_volume") + dir).clamp(0, 15);
                self.cfg.set("sfx_volume", v);
                self.snd.volume = v * 8;
            }
            Act::MusVol => {
                let v = (self.cfg.num("music_volume") + dir).clamp(0, 15);
                self.cfg.set("music_volume", v);
            }
        }
    }

    fn m_answer(&mut self, a: Ask, yes: bool) {
        if !yes {
            return;
        }
        match a {
            Ask::Note => {}
            Ask::Nightmare => {
                let e = if self.commercial() { 1 } else { self.menu.epi };
                self.defered_init_new(4, e, 1);
            }
            Ask::EndGame => self.start_title(),
            Ask::Quit => {
                if self.netgame {
                    self.quit = true;
                    return;
                }
                let n = (self.gametic >> 2) as usize & 7;
                let s = if self.commercial() {
                    [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK][n]
                } else {
                    [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK][n]
                };
                self.sound_none(s);
                self.menu.quitting = Some(53);
            }
            Ask::QuickSave => {
                if let Some(s) = self.menu.quickslot {
                    self.m_do_save(s);
                }
                self.sound_none(SFX_SWTCHX);
            }
            Ask::QuickLoad => {
                if let Some(s) = self.menu.quickslot {
                    self.m_act(Act::LoadSlot(s as i32), 0);
                }
                self.sound_none(SFX_SWTCHX);
            }
        }
    }
    fn m_do_save(&mut self, slot: usize) {
        self.savedesc = self.menu.slots[slot].clone().unwrap_or_default();
        self.input.sendsave = Some(slot as i32);
        self.menu.active = false;
        if self.menu.pickquick {
            self.menu.pickquick = false;
            self.menu.quickslot = Some(slot);
        }
    }

    pub fn save_path(&self, slot: i32) -> String {
        format!("{}doomsav{}.dsg", self.params.savedir, slot)
    }
    fn m_read_slots(&mut self) {
        for i in 0..6 {
            self.menu.slots[i] = std::fs::read(self.save_path(i as i32)).ok().filter(|d| d.len() >= 24).map(|d| {
                d[..24].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
            });
        }
    }

    // ---- keys ----
    /// Returns true if the report was used.
    pub fn m_responder(&mut self, ev: Event) -> bool {
        if self.menu.quitting.is_some() {
            return true;
        }
        let k = match ev {
            Event::Down(k) => k,
            Event::Up(_) => return false,
            Event::Mouse(b, x, y) => {
                if !self.menu.active || self.menu.mousewait > 0 {
                    return false;
                }
                let mut k = 0;
                let m = &mut self.menu;
                m.mouse.0 += x;
                m.mouse.1 += y;
                if m.mouse.1 < -30 {
                    k = KEY_DOWN;
                    m.mouse.1 = 0;
                } else if m.mouse.1 > 30 {
                    k = KEY_UP;
                    m.mouse.1 = 0;
                }
                if m.mouse.0 < -30 {
                    k = KEY_LEFT;
                    m.mouse.0 = 0;
                } else if m.mouse.0 > 30 {
                    k = KEY_RIGHT;
                    m.mouse.0 = 0;
                }
                if k != 0 {
                    m.mousewait = 6;
                }
                if b & 1 != 0 {
                    k = KEY_ENTER;
                    m.mousewait = 16;
                }
                if b & 2 != 0 {
                    k = KEY_BACKSPACE;
                    m.mousewait = 16;
                }
                if k == 0 {
                    return false;
                }
                k
            }
        };
        if let Some((slot, mut t, old)) = self.menu.typing.take() {
            match k {
                KEY_BACKSPACE => {
                    t.pop();
                }
                KEY_ESCAPE => {
                    let empty = self.txt("empty slot");
                    if old != empty {
                        self.menu.slots[slot] = Some(old);
                    }
                    return true;
                }
                KEY_ENTER => {
                    self.menu.slots[slot] = Some(t.clone());
                    if !t.is_empty() {
                        self.m_do_save(slot);
                    }
                    return true;
                }
                _ => {
                    let c = k.to_ascii_uppercase();
                    if (b' '..=b'_').contains(&c) && t.len() < 23 && self.text_width(&t) < 176 {
                        t.push(c as char);
                    }
                }
            }
            self.menu.typing = Some((slot, t, old));
            return true;
        }
        if let Some((t, a)) = self.menu.ask.take() {
            if a != Ask::Note && !matches!(k, b' ' | KEY_ESCAPE | b'y' | b'n') {
                self.menu.ask = Some((t, a));
                return false;
            }
            self.m_answer(a, k == b'y');
            if self.menu.quitting.is_some() {
                return true;
            }
            self.menu.active = false;
            self.sound_none(SFX_SWTCHX);
            return true;
        }
        if self.params.devparm && k == KEY_F1 {
            self.pending = Pending::Screenshot;
            return true;
        }
        if !self.menu.active {
            return self.m_function_key(k);
        }
        let items = self.m_items(self.menu.page);
        let n = items.len();
        let page = self.menu.page;
        let it = items[self.menu.item.min(n - 1)];
        match k {
            KEY_DOWN | KEY_UP => {
                loop {
                    let i = self.menu.item;
                    self.menu.item = if k == KEY_DOWN { (i + 1) % n } else { (i + n - 1) % n };
                    self.sound_none(SFX_PSTOP);
                    if items[self.menu.item].3 != Act::None {
                        break;
                    }
                }
            }
            KEY_LEFT | KEY_RIGHT => {
                if it.2 {
                    self.sound_none(SFX_STNMOV);
                    self.m_act(it.3, if k == KEY_LEFT { -1 } else { 1 });
                }
            }
            KEY_ENTER => {
                let empty = matches!(it.3, Act::LoadSlot(i) if self.menu.slots[i as usize].is_none());
                if it.3 != Act::None && !empty {
                    self.menu.stored[page as usize] = self.menu.item;
                    self.m_act(it.3, 1);
                    self.sound_none(if it.2 { SFX_STNMOV } else { SFX_PISTOL });
                }
            }
            KEY_ESCAPE => {
                self.menu.stored[page as usize] = self.menu.item;
                self.menu.active = false;
                self.sound_none(SFX_SWTCHX);
            }
            KEY_BACKSPACE => {
                self.menu.stored[page as usize] = self.menu.item;
                if let Some(p) = self.m_before(page) {
                    self.m_goto(p);
                    self.sound_none(SFX_SWTCHN);
                }
            }
            0 => return false,
            _ => {
                let cur = self.menu.item;
                for i in (cur + 1..n).chain(0..=cur) {
                    if items[i].1 == k {
                        self.menu.item = i;
                        self.sound_none(SFX_PSTOP);
                        return true;
                    }
                }
                return false;
            }
        }
        true
    }

    fn m_function_key(&mut self, k: u8) -> bool {
        const F2: u8 = KEY_F1 + 1;
        const F3: u8 = KEY_F1 + 2;
        const F4: u8 = KEY_F1 + 3;
        const F5: u8 = KEY_F1 + 4;
        const F6: u8 = KEY_F1 + 5;
        const F7: u8 = KEY_F1 + 6;
        const F8: u8 = KEY_F1 + 7;
        const F9: u8 = KEY_F1 + 8;
        const F10: u8 = KEY_F1 + 9;
        match k {
            b'-' | b'=' => {
                if self.am.active || self.hu.chat {
                    return false;
                }
                self.m_act(Act::Size, if k == b'-' { -1 } else { 1 });
                self.sound_none(SFX_STNMOV);
            }
            KEY_F1 => {
                self.m_start_control();
                self.m_goto(Page::Help1);
                self.menu.item = 0;
                self.sound_none(SFX_SWTCHN);
            }
            F2 | F3 => {
                self.m_start_control();
                self.sound_none(SFX_SWTCHN);
                self.m_act(if k == F2 { Act::Save } else { Act::Load }, 0);
            }
            F4 => {
                self.m_start_control();
                self.m_goto(Page::Sound);
                self.menu.item = 0;
                self.sound_none(SFX_SWTCHN);
            }
            F5 => {
                self.m_act(Act::Detail, 0);
                self.sound_none(SFX_SWTCHN);
            }
            F6 => {
                self.sound_none(SFX_SWTCHN);
                self.m_quicksave();
            }
            F7 => {
                self.sound_none(SFX_SWTCHN);
                self.m_act(Act::EndGame, 0);
            }
            F8 => {
                self.m_act(Act::Messages, 0);
                self.sound_none(SFX_SWTCHN);
            }
            F9 => {
                self.sound_none(SFX_SWTCHN);
                if self.netgame {
                    self.m_note("note quickload in network game");
                } else if let Some(s) = self.menu.quickslot {
                    let t = self.txt("ask quickload").replacen("%s", self.menu.slots[s].as_deref().unwrap_or(""), 1);
                    self.m_ask(t, Ask::QuickLoad);
                } else {
                    self.m_note("note no quicksave slot");
                }
            }
            F10 => {
                self.sound_none(SFX_SWTCHN);
                self.m_act(Act::Quit, 0);
            }
            KEY_F11 => {
                self.disp.gamma = (self.disp.gamma + 1) % 5;
                self.cfg.set("usegamma", self.disp.gamma as i32);
                let me = self.consoleplayer;
                self.msg(me, &format!("gamma {}", self.disp.gamma));
                self.palette = 0;
            }
            KEY_ESCAPE => {
                self.m_start_control();
                self.sound_none(SFX_SWTCHN);
            }
            _ => return false,
        }
        true
    }
    fn m_quicksave(&mut self) {
        if !self.own_game() {
            self.sound_none(SFX_OOF);
        } else if self.phase == Phase::Level {
            if let Some(s) = self.menu.quickslot {
                let t = self.txt("ask quicksave").replacen("%s", self.menu.slots[s].as_deref().unwrap_or(""), 1);
                self.m_ask(t, Ask::QuickSave);
            } else {
                self.m_start_control();
                self.m_read_slots();
                self.m_goto(Page::Save);
                self.menu.pickquick = true;
            }
        }
    }
    /// The window is to be closed.
    pub fn m_close_window(&mut self) {
        if matches!(self.menu.ask, Some((_, Ask::Quit))) {
            self.responder(Event::Down(b'y'));
        } else {
            self.m_act(Act::Quit, 0);
        }
    }

    // ---- drawing ----
    fn m_text(&mut self, x: i32, y: i32, t: &str) {
        let (x0, mut x, mut y) = (x, x, y);
        for c in t.chars() {
            if c == '\n' {
                x = x0;
                y += 12;
                continue;
            }
            match self.font(c) {
                None => x += 4,
                Some(p) => {
                    if x + p.width > 320 {
                        break;
                    }
                    self.draw_pic(x, y, &p);
                    x += p.width;
                }
            }
        }
    }
    fn m_slider(&mut self, x: i32, y: i32, n: i32, v: i32) {
        self.draw_name(x, y, "M_THERML");
        for k in 0..n {
            self.draw_name(x + 8 + 8 * k, y, "M_THERMM");
        }
        self.draw_name(x + 8 + 8 * n, y, "M_THERMR");
        self.draw_name(x + 8 + 8 * v, y, "M_THERMO");
    }

    pub fn m_drawer(&mut self) {
        self.disp.inhelp = false;
        if let Some((t, _)) = self.menu.ask.clone() {
            let h = self.font_height();
            let lines: Vec<&str> = t.split('\n').collect();
            let mut y = 100 - lines.len() as i32 * h / 2;
            for l in lines {
                let x = 160 - self.text_width(l) / 2;
                self.m_text(x, y, l);
                y += h;
            }
            return;
        }
        if !self.menu.active {
            return;
        }
        let page = self.menu.page;
        match page {
            Page::Main => self.draw_name(94, 2, "M_DOOM"),
            Page::Episode => self.draw_name(54, 38, "M_EPISOD"),
            Page::Skill => {
                self.draw_name(96, 14, "M_NEWG");
                self.draw_name(54, 38, "M_SKILL");
            }
            Page::Options => {
                self.draw_name(108, 15, "M_OPTTTL");
                self.draw_name(235, 69, if self.disp.detail != 0 { "M_GDLOW" } else { "M_GDHIGH" });
                self.draw_name(180, 53, if self.cfg.num("show_messages") != 0 { "M_MSGON" } else { "M_MSGOFF" });
                let v = self.cfg.num("mouse_sensitivity");
                self.m_slider(60, 133, 10, v);
                let v = self.disp.screenblocks - 3;
                self.m_slider(60, 101, 9, v);
            }
            Page::Sound => {
                self.draw_name(60, 38, "M_SVOL");
                let v = self.cfg.num("sfx_volume");
                self.m_slider(80, 80, 16, v);
                let v = self.cfg.num("music_volume");
                self.m_slider(80, 112, 16, v);
            }
            Page::Load | Page::Save => {
                self.draw_name(72, 28, if page == Page::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6usize {
                    let y = 54 + 16 * i as i32;
                    self.draw_name(72, y + 7, "M_LSLEFT");
                    for k in 0..24 {
                        self.draw_name(80 + 8 * k, y + 7, "M_LSCNTR");
                    }
                    self.draw_name(272, y + 7, "M_LSRGHT");
                    let mut t = self.menu.slots[i].clone().unwrap_or_else(|| self.txt("empty slot"));
                    if let Some((s, typed, _)) = &self.menu.typing {
                        if *s == i {
                            t = typed.clone() + "_";
                        }
                    }
                    self.m_text(80, y, &t);
                }
            }
            Page::Help1 | Page::Help2 => {
                self.disp.inhelp = true;
                let n = if self.commercial() {
                    "HELP"
                } else if self.version < VULT && page == Page::Help1 {
                    "HELP2"
                } else {
                    "HELP1"
                };
                self.draw_name(0, 0, n);
            }
        }
        let (x, y) = self.m_place(page);
        for (i, it) in self.m_items(page).iter().enumerate() {
            if !it.0.is_empty() {
                if let Some(p) = self.pic_opt(it.0) {
                    self.draw_pic(x, y + 16 * i as i32, &p);
                }
            }
        }
        let name = ["M_SKULL1", "M_SKULL2"][self.menu.skull];
        let i = self.menu.item as i32;
        self.draw_name(x - 32, y - 5 + i * 16, name);
    }
}
