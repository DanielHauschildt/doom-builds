//! Menus (spec 10 §10.4).
use crate::game::*;
use crate::tables::*;

pub const KEY_RIGHT: i32 = 0xae;
pub const KEY_LEFT: i32 = 0xac;
pub const KEY_UP: i32 = 0xad;
pub const KEY_DOWN: i32 = 0xaf;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_ENTER: i32 = 13;
pub const KEY_TAB: i32 = 9;
pub const KEY_BACKSPACE: i32 = 127;
pub const KEY_PAUSE: i32 = 0xff;
pub const KEY_RSHIFT: i32 = 0x80 + 0x36;
pub const KEY_RCTRL: i32 = 0x80 + 0x1d;
pub const KEY_RALT: i32 = 0x80 + 0x38;
/// F1..F10 are consecutive; F11 and F12 are mapped to F1+10 and F1+11 by the window layer.
pub const KEY_F1: i32 = 0x80 + 0x3b;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Do {
    None, NewGame, Options, Load, Save, ReadThis, ReadThis2, FinishRead, Quit, Episode, Skill, EndGame, Messages, Detail, Size, Sens, Sound, SfxVol, MusVol,
    LoadSlot, SaveSlot,
}
#[derive(Clone, Copy)]
struct Item { status: i32, patch: &'static str, act: Do, key: u8 }
const fn it(status: i32, patch: &'static str, act: Do, key: u8) -> Item { Item { status, patch, act, key } }
struct Def { items: Vec<Item>, prev: Option<usize>, x: i32, y: i32, last: usize }

const MAIN: usize = 0;
const EPI: usize = 1;
const NEW: usize = 2;
const OPT: usize = 3;
const SND: usize = 4;
const READ1: usize = 5;
const READ2: usize = 6;
const LOAD: usize = 7;
const SAVE: usize = 8;

#[derive(Clone, Copy, PartialEq)]
enum Ask { None, Nightmare, EndGame, Quit, QuickSave, QuickLoad }

pub struct Menu {
    defs: Vec<Def>, cur: usize, item: usize, skull: bool, skullcnt: i32, epi: i32,
    message: Option<(String, Ask, bool)>, last_active: bool,
    slots: [String; 6], slot_used: [bool; 6], entering: bool, saveslot: usize, oldtext: String, quicksave: i32,
}

const ENDMSG: [&str; 7] = [
    "please don't leave, there's more\ndemons to toast!", "let's beat it -- this is turning\ninto a bloodbath!",
    "i wouldn't leave if i were you.\ndos is much worse.", "you're trying to say you like dos\nbetter than me, right?",
    "don't leave yet -- there's a\ndemon around that corner!", "ya know, next time you come in here\ni'm gonna toast ya.",
    "go ahead and leave. see if i care.",
];

impl Menu {
    pub fn new(mode: i32) -> Menu {
        let com = mode == COMMERCIAL;
        let mut main = vec![
            it(1, "M_NGAME", Do::NewGame, b'n'), it(1, "M_OPTION", Do::Options, b'o'), it(1, "M_LOADG", Do::Load, b'l'),
            it(1, "M_SAVEG", Do::Save, b's'), it(1, "M_RDTHIS", Do::ReadThis, b'r'), it(1, "M_QUITG", Do::Quit, b'q'),
        ];
        if com { main.remove(4); }
        let mut epi = vec![it(1, "M_EPI1", Do::Episode, b'k'), it(1, "M_EPI2", Do::Episode, b't'), it(1, "M_EPI3", Do::Episode, b'i'), it(1, "M_EPI4", Do::Episode, b't')];
        if mode != RETAIL { epi.pop(); }
        let skill = vec![
            it(1, "M_JKILL", Do::Skill, b'i'), it(1, "M_ROUGH", Do::Skill, b'h'), it(1, "M_HURT", Do::Skill, b'h'), it(1, "M_ULTRA", Do::Skill, b'u'),
            it(1, "M_NMARE", Do::Skill, b'n'),
        ];
        let opt = vec![
            it(1, "M_ENDGAM", Do::EndGame, b'e'), it(1, "M_MESSG", Do::Messages, b'm'), it(1, "M_DETAIL", Do::Detail, b'g'),
            it(2, "M_SCRNSZ", Do::Size, b's'), it(-1, "", Do::None, 0), it(2, "M_MSENS", Do::Sens, b'm'), it(-1, "", Do::None, 0), it(1, "M_SVOL", Do::Sound, b's'),
        ];
        let snd = vec![it(2, "M_SFXVOL", Do::SfxVol, b's'), it(-1, "", Do::None, 0), it(2, "M_MUSVOL", Do::MusVol, b'm'), it(-1, "", Do::None, 0)];
        let slots = |a| (0..6).map(|i| it(1, "", a, b'1' + i)).collect::<Vec<_>>();
        let d = |items, prev, x, y, last| Def { items, prev, x, y, last };
        Menu {
            defs: vec![
                d(main, None, 97, if com { 72 } else { 64 }, 0), d(epi, Some(MAIN), 48, 63, 0), d(skill, Some(if com { MAIN } else { EPI }), 48, 63, 2),
                d(opt, Some(MAIN), 60, 37, 0), d(snd, Some(OPT), 80, 64, 0),
                d(vec![it(1, "", if com { Do::FinishRead } else { Do::ReadThis2 }, 0)], Some(MAIN), if com { 330 } else { 280 }, if com { 165 } else { 185 }, 0),
                d(vec![it(1, "", Do::FinishRead, 0)], Some(READ1), 330, 175, 0),
                d(slots(Do::LoadSlot), Some(MAIN), 80, 54, 0), d(slots(Do::SaveSlot), Some(MAIN), 80, 54, 0),
            ],
            cur: MAIN, item: 0, skull: false, skullcnt: 10, epi: 0, message: None, last_active: false, slots: Default::default(),
            slot_used: [false; 6], entering: false, saveslot: 0, oldtext: String::new(), quicksave: -1,
        }
    }
}

impl Game {
    pub fn m_ticker(&mut self) {
        self.menu.skullcnt -= 1;
        if self.menu.skullcnt <= 0 { self.menu.skull = !self.menu.skull; self.menu.skullcnt = 8; }
    }
    pub fn start_control_panel(&mut self) {
        if self.menuactive { return; }
        self.menuactive = true;
        self.setup_menu(MAIN);
    }
    fn setup_menu(&mut self, m: usize) { self.menu.cur = m; self.menu.item = self.menu.defs[m].last; }
    fn ui_sound(&mut self, s: i32) { self.start_sound(Origin::None, s); }
    fn start_message(&mut self, s: String, ask: Ask) {
        self.menu.last_active = self.menuactive;
        self.menu.message = Some((s, ask, ask != Ask::None));
        self.menuactive = true;
    }
    fn message_named(&mut self, name: &str, ask: Ask) { let s = self.s(name); self.start_message(s, ask); }
    fn slot_file(i: usize) -> String { format!("doomsav{}.dsg", i) }
    fn read_save_strings(&mut self) {
        for i in 0..6 {
            match std::fs::read(Game::slot_file(i)) {
                Ok(d) if d.len() >= 24 => {
                    self.menu.slots[i] = d[..24].iter().take_while(|&&b| b != 0).map(|&b| b as char).collect();
                    self.menu.slot_used[i] = true;
                }
                _ => { self.menu.slots[i] = self.s("EMPTYSTRING"); self.menu.slot_used[i] = false; }
            }
        }
    }
    fn load_slot(&mut self, i: usize) { self.savename = Game::slot_file(i); self.gameaction = GA::LoadGame; self.menuactive = false; }
    fn do_save(&mut self, i: usize) {
        self.savegameslot = i as i32;
        self.savedescription = self.menu.slots[i].clone();
        self.input.sendsave = true;
        self.menuactive = false;
        if self.menu.quicksave == -2 { self.menu.quicksave = i as i32; }
    }
    fn size_display(&mut self, c: usize) {
        let b = self.disp.screenblocks + if c == 0 { -1 } else { 1 };
        if (3..=11).contains(&b) { self.disp.screenblocks = b; self.disp.setsizeneeded = true; }
    }
    fn menu_do(&mut self, act: Do, c: usize) {
        let step = |v: i32, max: i32| if c == 0 { (v - 1).max(0) } else { (v + 1).min(max) };
        match act {
            Do::None => {}
            Do::NewGame => if self.netgame && !self.demoplayback { self.message_named("NEWGAME", Ask::None) } else { self.setup_menu(if self.gamemode == COMMERCIAL { NEW } else { EPI }) },
            Do::Episode => {
                if self.gamemode == SHAREWARE && c != 0 { self.message_named("SWSTRING", Ask::None); self.setup_menu(READ1); return; }
                self.menu.epi = c as i32;
                self.setup_menu(NEW);
            }
            Do::Skill => {
                if c == 4 { self.message_named("NIGHTMARE", Ask::Nightmare); return; }
                self.defered_init_new(c as i32, self.menu.epi + 1, 1);
                self.menuactive = false;
            }
            Do::Options => self.setup_menu(OPT),
            Do::Sound => self.setup_menu(SND),
            Do::EndGame => {
                if !self.usergame { self.ui_sound(sfx_oof); } else if self.netgame { self.message_named("NETEND", Ask::None); } else { self.message_named("ENDGAME", Ask::EndGame); }
            }
            Do::Messages => {
                self.hu.show_messages = !self.hu.show_messages;
                let m = self.s(if self.hu.show_messages { "MSGON" } else { "MSGOFF" });
                self.players[self.consoleplayer].message = Some(m);
                self.hu.dontfuckwithme = true;
            }
            Do::Detail => {
                self.disp.detail ^= 1;
                self.disp.setsizeneeded = true;
                let m = self.s(if self.disp.detail == 0 { "DETAILHI" } else { "DETAILLO" });
                self.players[self.consoleplayer].message = Some(m);
            }
            Do::Size => self.size_display(c),
            Do::Sens => self.input.sensitivity = step(self.input.sensitivity, 9),
            Do::SfxVol => self.snd.sfx_volume = step(self.snd.sfx_volume, 15),
            Do::MusVol => self.snd.music_volume = step(self.snd.music_volume, 15),
            Do::ReadThis => self.setup_menu(if self.gameversion >= EXE_ULTIMATE && self.gamemode != COMMERCIAL { READ2 } else { READ1 }),
            Do::ReadThis2 => self.setup_menu(READ2),
            Do::FinishRead => self.setup_menu(MAIN),
            Do::Load => if self.netgame { self.message_named("LOADNET", Ask::None) } else { self.setup_menu(LOAD); self.read_save_strings() },
            Do::Save => {
                if !self.usergame { self.message_named("SAVEDEAD", Ask::None); return; }
                if self.gamestate != GS_LEVEL { return; }
                self.setup_menu(SAVE);
                self.read_save_strings();
            }
            Do::LoadSlot => if self.menu.slot_used[c] { self.load_slot(c) },
            Do::SaveSlot => {
                self.menu.entering = true;
                self.menu.saveslot = c;
                self.menu.oldtext = self.menu.slots[c].clone();
                if !self.menu.slot_used[c] { self.menu.slots[c].clear(); }
            }
            Do::Quit => {
                let m = format!("{}\n\n{}", ENDMSG[self.gametic as usize % ENDMSG.len()], self.s("DOSY"));
                self.start_message(m, Ask::Quit);
            }
        }
    }
    fn answer(&mut self, ask: Ask, yes: bool) {
        if !yes { return; }
        match ask {
            Ask::None => {}
            Ask::Nightmare => { let e = self.menu.epi + 1; self.defered_init_new(4, e, 1) }
            Ask::EndGame => self.start_title(),
            Ask::Quit => self.quit = true,
            Ask::QuickSave => { let q = self.menu.quicksave as usize; self.do_save(q) }
            Ask::QuickLoad => { let q = self.menu.quicksave as usize; self.load_slot(q) }
        }
    }
    /// M_Responder for a key press; true when the key was eaten.
    pub fn m_responder(&mut self, ch: i32) -> bool {
        if self.menu.entering {
            let s = self.menu.saveslot;
            match ch {
                KEY_BACKSPACE => { self.menu.slots[s].pop(); }
                KEY_ESCAPE => { self.menu.entering = false; self.menu.slots[s] = self.menu.oldtext.clone(); }
                KEY_ENTER => { self.menu.entering = false; if !self.menu.slots[s].is_empty() { self.do_save(s); } }
                32..=127 => {
                    let c = (ch as u8).to_ascii_uppercase();
                    if (c == b' ' || Game::font_index(c).is_some()) && self.menu.slots[s].len() < 23 && self.string_width(&self.menu.slots[s]) < 176 { self.menu.slots[s].push(c as char); }
                }
                _ => {}
            }
            return true;
        }
        if let Some((_, ask, input)) = self.menu.message.clone() {
            if input && !matches!(ch, 32 | 110 | 121 | KEY_ESCAPE) { return false; }
            self.menuactive = self.menu.last_active;
            self.menu.message = None;
            self.answer(ask, ch == 121);
            self.menuactive = false;
            self.ui_sound(sfx_swtchx);
            return true;
        }
        if !self.menuactive {
            match ch - KEY_F1 {
                0 => {
                    self.start_control_panel();
                    self.setup_menu(if self.gameversion >= EXE_ULTIMATE && self.gamemode != COMMERCIAL { READ2 } else { READ1 });
                    self.menu.item = 0;
                    self.ui_sound(sfx_swtchn);
                }
                1 => { self.start_control_panel(); self.ui_sound(sfx_swtchn); self.menu_do(Do::Save, 0) }
                2 => { self.start_control_panel(); self.ui_sound(sfx_swtchn); self.menu_do(Do::Load, 0) }
                3 => { self.start_control_panel(); self.setup_menu(SND); self.menu.item = 0; self.ui_sound(sfx_swtchn) }
                4 => { self.menu_do(Do::Detail, 0); self.ui_sound(sfx_swtchn) }
                5 => {
                    self.ui_sound(sfx_swtchn);
                    if !self.usergame { self.ui_sound(sfx_oof); return true; }
                    if self.gamestate != GS_LEVEL { return true; }
                    if self.menu.quicksave < 0 {
                        self.start_control_panel();
                        self.read_save_strings();
                        self.setup_menu(SAVE);
                        self.menu.quicksave = -2;
                    } else {
                        let m = self.s("QSPROMPT").replace("%s", &self.menu.slots[self.menu.quicksave as usize].clone());
                        self.start_message(m, Ask::QuickSave);
                    }
                }
                6 => { self.ui_sound(sfx_swtchn); self.menu_do(Do::EndGame, 0) }
                7 => { self.menu_do(Do::Messages, 0); self.ui_sound(sfx_swtchn) }
                8 => {
                    self.ui_sound(sfx_swtchn);
                    if self.netgame { self.message_named("QLOADNET", Ask::None); } else if self.menu.quicksave < 0 { self.message_named("QSAVESPOT", Ask::None); } else {
                        let m = self.s("QLPROMPT").replace("%s", &self.menu.slots[self.menu.quicksave as usize].clone());
                        self.start_message(m, Ask::QuickLoad);
                    }
                }
                9 => { self.ui_sound(sfx_swtchn); self.menu_do(Do::Quit, 0) }
                10 => {
                    self.gfx.usegamma = (self.gfx.usegamma + 1) % 5;
                    let m = self.s(&format!("GAMMALVL{}", self.gfx.usegamma));
                    self.players[self.consoleplayer].message = Some(m);
                    self.gfx.palette = 0;
                }
                _ => {
                    if (ch == '-' as i32 || ch == '=' as i32) && !self.automapactive {
                        self.size_display((ch == '=' as i32) as usize);
                        self.ui_sound(sfx_stnmov);
                        return true;
                    }
                    if ch == KEY_ESCAPE { self.start_control_panel(); self.ui_sound(sfx_swtchn); return true; }
                    return false;
                }
            }
            return true;
        }
        let (cur, item) = (self.menu.cur, self.menu.item);
        let n = self.menu.defs[cur].items.len();
        let sel = self.menu.defs[cur].items[item];
        match ch {
            KEY_DOWN | KEY_UP => loop {
                self.menu.item = (self.menu.item + if ch == KEY_DOWN { 1 } else { n - 1 }) % n;
                self.ui_sound(sfx_pstop);
                if self.menu.defs[cur].items[self.menu.item].status != -1 { return true; }
            },
            KEY_LEFT | KEY_RIGHT => {
                if sel.status == 2 { self.ui_sound(sfx_stnmov); self.menu_do(sel.act, (ch == KEY_RIGHT) as usize); }
                true
            }
            KEY_ENTER => {
                if sel.act != Do::None && sel.status > 0 {
                    self.menu.defs[cur].last = item;
                    if sel.status == 2 { self.menu_do(sel.act, 1); self.ui_sound(sfx_stnmov); } else { self.menu_do(sel.act, item); self.ui_sound(sfx_pistol); }
                }
                true
            }
            KEY_ESCAPE => { self.menu.defs[cur].last = item; self.menuactive = false; self.ui_sound(sfx_swtchx); true }
            KEY_BACKSPACE => {
                self.menu.defs[cur].last = item;
                if let Some(p) = self.menu.defs[cur].prev { self.setup_menu(p); self.ui_sound(sfx_swtchn); }
                true
            }
            _ => {
                let hit = (item + 1..n).chain(0..=item).find(|&i| ch != 0 && self.menu.defs[cur].items[i].key as i32 == ch);
                if let Some(i) = hit { self.menu.item = i; self.ui_sound(sfx_pstop); return true; }
                false
            }
        }
    }

    fn thermo(&mut self, x: i32, y: i32, width: i32, dot: i32) {
        self.patch(x, y, 0, "M_THERML");
        for k in 0..width { self.patch(x + 8 + 8 * k, y, 0, "M_THERMM"); }
        self.patch(x + 8 + 8 * width, y, 0, "M_THERMR");
        self.patch(x + 8 + 8 * dot, y, 0, "M_THERMO");
    }
    pub fn m_drawer(&mut self) {
        self.disp.inhelpscreens = false;
        if let Some((s, _, _)) = self.menu.message.clone() {
            let mut y = 100 - self.gfx.fonth * s.split('\n').count() as i32 / 2;
            for line in s.split('\n') {
                let x = 160 - self.string_width(line) / 2;
                self.write_text(x, y, line);
                y += self.gfx.fonth;
            }
            return;
        }
        if !self.menuactive { return; }
        let cur = self.menu.cur;
        match cur {
            MAIN => self.patch(94, 2, 0, "M_DOOM"),
            EPI => self.patch(54, 38, 0, "M_EPISOD"),
            NEW => { self.patch(96, 14, 0, "M_NEWG"); self.patch(54, 38, 0, "M_SKILL") }
            OPT => {
                self.patch(108, 15, 0, "M_OPTTTL");
                self.patch(235, 69, 0, if self.disp.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                self.patch(180, 53, 0, if self.hu.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                self.thermo(60, 133, 10, self.input.sensitivity);
                self.thermo(60, 101, 9, self.disp.screenblocks - 3);
            }
            SND => {
                self.patch(60, 38, 0, "M_SVOL");
                self.thermo(80, 80, 16, self.snd.sfx_volume);
                self.thermo(80, 112, 16, self.snd.music_volume);
            }
            READ1 | READ2 => {
                self.disp.inhelpscreens = true;
                let n = match (cur, self.gamemode) { (READ1, COMMERCIAL) => "HELP", (READ1, _) => "HELP1", (_, COMMERCIAL | RETAIL) => "CREDIT", _ => "HELP2" };
                self.patch(0, 0, 0, n);
            }
            _ => {
                self.patch(72, 28, 0, if cur == LOAD { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = 54 + 16 * i as i32;
                    self.patch(72, y + 7, 0, "M_LSLEFT");
                    for k in 0..24 { self.patch(80 + 8 * k, y + 7, 0, "M_LSCNTR"); }
                    self.patch(272, y + 7, 0, "M_LSRGHT");
                    let s = self.menu.slots[i].clone();
                    self.write_text(80, y, &s);
                    if self.menu.entering && i == self.menu.saveslot { let x = 80 + self.string_width(&s); self.write_text(x, y, "_"); }
                }
            }
        }
        let (x, y) = (self.menu.defs[cur].x, self.menu.defs[cur].y);
        for i in 0..self.menu.defs[cur].items.len() {
            let p = self.menu.defs[cur].items[i].patch;
            if !p.is_empty() { self.patch(x, y + 16 * i as i32, 0, p); }
        }
        self.patch(x - 32, y - 5 + 16 * self.menu.item as i32, 0, if self.menu.skull { "M_SKULL2" } else { "M_SKULL1" });
    }
}
