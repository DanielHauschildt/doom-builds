//! Chapter 10.4: menus.
use crate::data::*;
use crate::game::*;
use crate::input::*;
use crate::sound::Origin;

const MAIN: usize = 0;
const EPI: usize = 1;
const NEW: usize = 2;
const OPT: usize = 3;
const SND: usize = 4;
const READ1: usize = 5;
const READ2: usize = 6;
const LOAD: usize = 7;
const SAVE: usize = 8;
const NONE: usize = 99;
type Item = (i32, &'static str, u8);
struct Def { x: i32, y: i32, prev: usize, items: &'static [Item] }
const DEFS: [Def; 9] = [
    Def { x: 97, y: 64, prev: NONE, items: &[(1, "M_NGAME", b'n'), (1, "M_OPTION", b'o'), (1, "M_LOADG", b'l'), (1, "M_SAVEG", b's'), (1, "M_RDTHIS", b'r'), (1, "M_QUITG", b'q')] },
    Def { x: 48, y: 63, prev: MAIN, items: &[(1, "M_EPI1", b'k'), (1, "M_EPI2", b't'), (1, "M_EPI3", b'i'), (1, "M_EPI4", b't')] },
    Def { x: 48, y: 63, prev: EPI, items: &[(1, "M_JKILL", b'i'), (1, "M_ROUGH", b'h'), (1, "M_HURT", b'h'), (1, "M_ULTRA", b'u'), (1, "M_NMARE", b'n')] },
    Def { x: 60, y: 37, prev: MAIN, items: &[(1, "M_ENDGAM", b'e'), (1, "M_MESSG", b'm'), (1, "M_DETAIL", b'g'), (2, "M_SCRNSZ", b's'), (-1, "", 0), (2, "M_MSENS", b'm'), (-1, "", 0), (1, "M_SVOL", b's')] },
    Def { x: 80, y: 64, prev: OPT, items: &[(2, "M_SFXVOL", b's'), (-1, "", 0), (2, "M_MUSVOL", b'm'), (-1, "", 0)] },
    Def { x: 280, y: 185, prev: MAIN, items: &[(1, "", 0)] },
    Def { x: 330, y: 175, prev: READ1, items: &[(1, "", 0)] },
    Def { x: 80, y: 54, prev: MAIN, items: &[(1, "", b'1'), (1, "", b'2'), (1, "", b'3'), (1, "", b'4'), (1, "", b'5'), (1, "", b'6')] },
    Def { x: 80, y: 54, prev: MAIN, items: &[(1, "", b'1'), (1, "", b'2'), (1, "", b'3'), (1, "", b'4'), (1, "", b'5'), (1, "", b'6')] },
];
#[derive(Clone, Copy, PartialEq)]
enum Ask { Nothing, Nightmare, EndGame, QuickSave, QuickLoad, Quit }
pub struct Menu {
    cur: usize, on: usize, last: [usize; 9], anim: i32, skull: usize, epi: i32,
    msg: Option<(String, Ask, bool)>, pub inhelp: bool, slots: Vec<Option<String>>, entry: Option<(usize, String)>, quicksave: i32,
    sens: i32, pub blocks: i32, pub detail: i32,
}
impl Default for Menu {
    fn default() -> Self {
        let mut last = [0; 9]; last[NEW] = 2;
        Menu { cur: MAIN, on: 0, last, anim: 10, skull: 0, epi: 0, msg: None, inhelp: false, slots: vec![None; 6], entry: None, quicksave: -1, sens: 5, blocks: 9, detail: 0 }
    }
}
const ENDMSG: [&str; 8] = ["please don't leave, there's more\ndemons to toast!", "let's beat it -- this is turning\ninto a bloodbath!",
    "i wouldn't leave if i were you.\ndos is much worse.", "you're trying to say you like dos\nbetter than me, right?", "don't leave yet -- there's a\ndemon around that corner!",
    "ya know, next time you come in here\ni'm gonna toast ya.", "go ahead and leave. see if i care.", "get outta here and go back\nto your boring programs."];

impl Game {
    fn msnd(&mut self, s: usize) { self.start_sound(Origin::None, s); }
    fn menu_items(&self, m: usize) -> &'static [Item] {
        const COMM: [Item; 5] = [(1, "M_NGAME", b'n'), (1, "M_OPTION", b'o'), (1, "M_LOADG", b'l'), (1, "M_SAVEG", b's'), (1, "M_QUITG", b'q')];
        if m == MAIN && self.commercial() { return &COMM; }
        let it = DEFS[m].items;
        if m == EPI && self.version < Version::Ultimate { &it[..3] } else { it }
    }
    fn menu_pos(&self, m: usize) -> (i32, i32) {
        match m { MAIN if self.commercial() => (97, 72), READ1 if self.commercial() => (330, 165), _ => (DEFS[m].x, DEFS[m].y) }
    }
    fn goto_menu(&mut self, m: usize) { self.ui.menu.cur = m; self.ui.menu.on = self.ui.menu.last[m]; }
    pub fn start_control_panel(&mut self) { if !self.menuactive { self.menuactive = true; self.goto_menu(MAIN); } }
    fn message(&mut self, s: String, a: Ask, input: bool) { self.ui.menu.msg = Some((s, a, input)); self.menuactive = true; }
    fn msg_id(&mut self, id: &str, a: Ask, input: bool) { let s = self.strings.get(id); self.message(s, a, input); }
    fn read_slots(&mut self) { self.ui.menu.slots = (0..6).map(crate::saveg::slot_name).collect(); }
    fn do_save(&mut self, slot: usize, text: String) {
        self.savegameslot = slot as i32; self.savedescription = text; self.sendsave = true; self.menuactive = false;
        if self.ui.menu.quicksave == -2 { self.ui.menu.quicksave = slot as i32; }
    }
    fn size_display(&mut self, d: i32) {
        let m = &mut self.ui.menu;
        m.blocks = (m.blocks + d).clamp(3, 11);
        self.rend.set_view_size(m.blocks, m.detail);
    }
    fn change_detail(&mut self) {
        let m = &mut self.ui.menu;
        m.detail ^= 1;
        self.rend.set_view_size(m.blocks, m.detail);
        let s = if m.detail == 0 { "DETAILHI" } else { "DETAILLO" };
        self.set_message(self.consoleplayer, s);
    }
    fn change_messages(&mut self) {
        let hu = &mut self.ui.hu;
        hu.show = !hu.show; hu.dontfuck = true;
        let s = if hu.show { "MSGON" } else { "MSGOFF" };
        self.set_message(self.consoleplayer, s);
    }
    fn end_game(&mut self) {
        if !self.usergame { self.msnd(sfx_oof); } else if self.netgame { self.msg_id("NETEND", Ask::Nothing, false); } else { self.msg_id("ENDGAME", Ask::EndGame, true); }
    }
    fn quit_doom(&mut self) {
        let s = format!("{}\n\n{}", ENDMSG[(self.gametic % 8) as usize], self.strings.get("DOSY"));
        self.message(s, Ask::Quit, true);
    }
    fn open_load(&mut self) { if self.netgame { self.msg_id("LOADNET", Ask::Nothing, false); } else { self.goto_menu(LOAD); self.read_slots(); } }
    fn open_save(&mut self) {
        if !self.usergame { self.msg_id("SAVEDEAD", Ask::Nothing, false); }
        else if self.gamestate == GameState::Level { self.goto_menu(SAVE); self.read_slots(); }
    }
    fn quick_save(&mut self) {
        if !self.usergame { self.msnd(sfx_oof); return; }
        if self.gamestate != GameState::Level { return; }
        let q = self.ui.menu.quicksave;
        if q < 0 { self.start_control_panel(); self.read_slots(); self.goto_menu(SAVE); self.ui.menu.quicksave = -2; return; }
        self.read_slots();
        let s = self.strings.get("QSPROMPT").replace("%s", self.ui.menu.slots[q as usize].as_deref().unwrap_or(""));
        self.message(s, Ask::QuickSave, true);
    }
    fn quick_load(&mut self) {
        let q = self.ui.menu.quicksave;
        if self.netgame { self.msg_id("QLOADNET", Ask::Nothing, false); return; }
        if q < 0 { self.msg_id("QSAVESPOT", Ask::Nothing, false); return; }
        self.read_slots();
        let s = self.strings.get("QLPROMPT").replace("%s", self.ui.menu.slots[q as usize].as_deref().unwrap_or(""));
        self.message(s, Ask::QuickLoad, true);
    }
    fn load_select(&mut self, i: usize) { self.load_game(&format!("doomsav{i}.dsg")); self.menuactive = false; }
    fn answer(&mut self, a: Ask) {
        let q = self.ui.menu.quicksave;
        match a {
            Ask::Nothing => {}
            Ask::Nightmare => self.defered_init_new(4, self.ui.menu.epi + 1, 1),
            Ask::EndGame => self.start_title(),
            Ask::QuickSave => { let t = self.ui.menu.slots[q as usize].clone().unwrap_or_default(); self.do_save(q as usize, t); self.msnd(sfx_swtchx); }
            Ask::QuickLoad => { self.load_select(q as usize); self.msnd(sfx_swtchx); }
            Ask::Quit => self.quit = true,
        }
    }
    /// The routine of item `i`; `dir` is the slider direction.
    fn activate(&mut self, i: usize, dir: i32) {
        match (self.ui.menu.cur, i) {
            (MAIN, 0) => if self.netgame && !self.demoplayback { self.msg_id("NEWGAME", Ask::Nothing, false) } else if self.commercial() { self.goto_menu(NEW) } else { self.goto_menu(EPI) },
            (MAIN, 1) => self.goto_menu(OPT),
            (MAIN, 2) => self.open_load(),
            (MAIN, 3) => self.open_save(),
            (MAIN, 4) if !self.commercial() => self.goto_menu(if self.version >= Version::Ultimate { READ2 } else { READ1 }),
            (MAIN, _) => self.quit_doom(),
            (EPI, i) => if self.mode == GameMode::Shareware && i != 0 { self.msg_id("SWSTRING", Ask::Nothing, false); self.goto_menu(READ1); } else { self.ui.menu.epi = i as i32; self.goto_menu(NEW); },
            (NEW, 4) => self.msg_id("NIGHTMARE", Ask::Nightmare, true),
            (NEW, i) => { self.defered_init_new(i as i32, self.ui.menu.epi + 1, 1); self.menuactive = false; }
            (OPT, 0) => self.end_game(),
            (OPT, 1) => self.change_messages(),
            (OPT, 2) => self.change_detail(),
            (OPT, 3) => self.size_display(dir),
            (OPT, 5) => self.ui.menu.sens = (self.ui.menu.sens + dir).clamp(0, 9),
            (OPT, 7) => self.goto_menu(SND),
            (SND, 0) => self.snd.sfx_volume = (self.snd.sfx_volume + dir).clamp(0, 15),
            (SND, 2) => self.snd.music_volume = (self.snd.music_volume + dir).clamp(0, 15),
            (READ1, _) if !self.commercial() => self.goto_menu(READ2),
            (READ1 | READ2, _) => self.goto_menu(MAIN),
            (LOAD, i) => self.load_select(i),
            (SAVE, i) => { let t = self.ui.menu.slots[i].clone().unwrap_or_default(); self.ui.menu.entry = Some((i, t)); }
            _ => {}
        }
    }
    pub fn menu_responder(&mut self, down: bool, key: u8) -> bool {
        if !down { return false; }
        if let Some((slot, mut t)) = self.ui.menu.entry.take() {
            match key {
                KEY_BACKSPACE => { t.pop(); }
                KEY_ESC => return true,
                KEY_ENTER => { if !t.is_empty() { self.do_save(slot, t); } return true; }
                _ => {
                    let c = key.to_ascii_uppercase();
                    if (32..=95).contains(&c) && t.len() < 23 && self.text_width(&t) < 176 { t.push(c as char); }
                }
            }
            self.ui.menu.entry = Some((slot, t));
            return true;
        }
        if let Some((_, a, input)) = self.ui.menu.msg.clone() {
            if input && ![b' ', b'n', b'y', KEY_ESC].contains(&key) { return false; }
            self.ui.menu.msg = None;
            if !input || key == b'y' { self.answer(a); }
            self.menuactive = false;
            self.msnd(sfx_swtchx);
            return true;
        }
        if !self.menuactive {
            const F2: u8 = KEY_F1 + 1; const F3: u8 = KEY_F1 + 2; const F4: u8 = KEY_F1 + 3; const F5: u8 = KEY_F1 + 4; const F6: u8 = KEY_F1 + 5;
            const F7: u8 = KEY_F1 + 6; const F8: u8 = KEY_F1 + 7; const F9: u8 = KEY_F1 + 8; const F10: u8 = KEY_F1 + 9;
            match key {
                b'-' | b'=' => {
                    if self.automapactive { return false; }
                    self.size_display(if key == b'-' { -1 } else { 1 });
                    self.msnd(sfx_stnmov);
                    return true;
                }
                KEY_F11 => {
                    let g = (self.ui.disp.gamma + 1) % 5;
                    self.ui.disp.gamma = g; self.ui.disp.palette = 0;
                    self.set_message(self.consoleplayer, &format!("GAMMALVL{g}"));
                    return true;
                }
                KEY_F1 => { self.start_control_panel(); self.goto_menu(if self.version >= Version::Ultimate { READ2 } else { READ1 }); }
                F2 => { self.start_control_panel(); self.open_save(); }
                F3 => { self.start_control_panel(); self.open_load(); }
                F4 => { self.start_control_panel(); self.goto_menu(SND); self.ui.menu.on = 0; }
                F5 => self.change_detail(),
                F6 => self.quick_save(),
                F7 => self.end_game(),
                F8 => self.change_messages(),
                F9 => self.quick_load(),
                F10 => self.quit_doom(),
                KEY_ESC => self.start_control_panel(),
                _ => return false,
            }
            self.msnd(sfx_swtchn);
            return true;
        }
        let cur = self.ui.menu.cur;
        let items = self.menu_items(cur);
        let on = self.ui.menu.on;
        let st = items[on].0;
        match key {
            KEY_DOWN | KEY_UP => loop {
                let n = items.len();
                let m = &mut self.ui.menu;
                m.on = if key == KEY_DOWN { (m.on + 1) % n } else { (m.on + n - 1) % n };
                let blank = items[m.on].0 == -1;
                self.msnd(sfx_pstop);
                if !blank { break; }
            },
            KEY_LEFT | KEY_RIGHT => if st == 2 { self.msnd(sfx_stnmov); self.activate(on, if key == KEY_LEFT { -1 } else { 1 }); },
            KEY_ENTER => {
                if cur == LOAD && self.ui.menu.slots[on].is_none() { return true; }
                self.ui.menu.last[cur] = on;
                self.activate(on, 1);
                self.msnd(if st == 2 { sfx_stnmov } else { sfx_pistol });
            }
            KEY_ESC => { self.ui.menu.last[cur] = on; self.menuactive = false; self.msnd(sfx_swtchx); }
            KEY_BACKSPACE => {
                self.ui.menu.last[cur] = on;
                let p = if cur == NEW && self.commercial() { MAIN } else { DEFS[cur].prev };
                if p != NONE { self.goto_menu(p); self.msnd(sfx_swtchn); }
            }
            _ => {
                let Some(i) = (on + 1..items.len()).chain(0..=on).find(|&i| items[i].2 == key && key != 0) else { return false };
                self.ui.menu.on = i;
                self.msnd(sfx_pstop);
            }
        }
        true
    }
    pub fn m_ticker(&mut self) {
        let m = &mut self.ui.menu;
        m.anim -= 1;
        if m.anim <= 0 { m.skull ^= 1; m.anim = 8; }
    }
    fn thermo(&mut self, x: i32, y: i32, w: i32, dot: i32) {
        self.patch(x, y, "M_THERML");
        for k in 0..w { self.patch(x + 8 + 8 * k, y, "M_THERMM"); }
        self.patch(x + 8 + 8 * w, y, "M_THERMR");
        self.patch(x + 8 + 8 * dot, y, "M_THERMO");
    }
    pub fn m_drawer(&mut self) {
        self.ui.menu.inhelp = false;
        if let Some((s, _, _)) = self.ui.menu.msg.clone() {
            let h = self.ph("STCFN033");
            let mut y = 100 - h * s.split('\n').count() as i32 / 2;
            for l in s.split('\n') { let x = 160 - self.text_width(l) / 2; self.write_text(x, y, l); y += h; }
            return;
        }
        if !self.menuactive { return; }
        let cur = self.ui.menu.cur;
        match cur {
            MAIN => self.patch(94, 2, "M_DOOM"),
            EPI => self.patch(54, 38, "M_EPISOD"),
            NEW => { self.patch(96, 14, "M_NEWG"); self.patch(54, 38, "M_SKILL"); }
            OPT => {
                let (d, s, b) = (self.ui.menu.detail, self.ui.menu.sens, self.ui.menu.blocks);
                self.patch(108, 15, "M_OPTTTL");
                self.patch(235, 69, if d == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                let on = self.ui.hu.show;
                self.patch(180, 53, if on { "M_MSGON" } else { "M_MSGOFF" });
                self.thermo(60, 133, 10, s);
                self.thermo(60, 101, 9, b - 3);
            }
            SND => { self.patch(60, 38, "M_SVOL"); self.thermo(80, 80, 16, self.snd.sfx_volume); self.thermo(80, 112, 16, self.snd.music_volume); }
            READ1 | READ2 => {
                self.ui.menu.inhelp = true;
                let n = if cur == READ1 { if self.commercial() { "HELP" } else { "HELP1" } } else if self.version >= Version::Ultimate || self.commercial() { "CREDIT" } else { "HELP2" };
                let n = if self.wad.check(n) < 0 { "CREDIT" } else { n };
                self.patch(0, 0, n);
            }
            _ => {
                self.patch(72, 28, if cur == LOAD { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = 54 + 16 * i as i32;
                    self.patch(72, y + 7, "M_LSLEFT");
                    for k in 0..24 { self.patch(80 + 8 * k, y + 7, "M_LSCNTR"); }
                    self.patch(272, y + 7, "M_LSRGHT");
                    let t = match &self.ui.menu.entry {
                        Some((s, t)) if *s == i => format!("{t}_"),
                        _ => self.ui.menu.slots[i].clone().unwrap_or_else(|| self.strings.get("EMPTYSTRING")),
                    };
                    self.write_text(80, y, &t);
                }
            }
        }
        let (x, y) = self.menu_pos(cur);
        for (i, it) in self.menu_items(cur).iter().enumerate() { if !it.1.is_empty() { self.patch(x, y + 16 * i as i32, it.1); } }
        let (on, sk) = (self.ui.menu.on as i32, self.ui.menu.skull);
        self.patch(x - 32, y - 5 + 16 * on, ["M_SKULL1", "M_SKULL2"][sk]);
    }
}
