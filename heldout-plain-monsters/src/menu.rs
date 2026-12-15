//! Menus, keyboard state and ticcmd building (spec/10 §10.4, spec/01 §2).
use crate::game::*;
use crate::sound::Origin;
use crate::tables::*;

pub const KEY_TAB: i32 = 9;
pub const KEY_ENTER: i32 = 13;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_MINUS: i32 = 45;
pub const KEY_EQUALS: i32 = 61;
pub const KEY_BACKSPACE: i32 = 127;
pub const KEY_RCTRL: i32 = 157;
pub const KEY_LEFTARROW: i32 = 172;
pub const KEY_UPARROW: i32 = 173;
pub const KEY_RIGHTARROW: i32 = 174;
pub const KEY_DOWNARROW: i32 = 175;
pub const KEY_RSHIFT: i32 = 182;
pub const KEY_RALT: i32 = 184;
pub const KEY_F1: i32 = 187;
pub const KEY_F2: i32 = 188;
pub const KEY_F3: i32 = 189;
pub const KEY_F4: i32 = 190;
pub const KEY_F5: i32 = 191;
pub const KEY_F6: i32 = 192;
pub const KEY_F7: i32 = 193;
pub const KEY_F8: i32 = 194;
pub const KEY_F9: i32 = 195;
pub const KEY_F10: i32 = 196;
pub const KEY_F11: i32 = 215;
pub const KEY_F12: i32 = 216;
pub const KEY_PAUSE: i32 = 255;

#[derive(Clone, Copy, PartialEq)]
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
/// What a y/n message does on 'y'.
#[derive(Clone, Copy, PartialEq)]
enum Ask {
    Nothing,
    Nightmare,
    EndGame,
    QuickSave,
    QuickLoad,
    Quit,
}
/// status (-1 blank, 1 normal, 2 slider), patch, hotkey
type Item = (i32, &'static str, char);

pub struct Menu {
    pub active: bool,
    pub inhelp: bool,
    cur: Id,
    item: usize,
    last: [usize; 9],
    skull: i32,
    skulltics: i32,
    message: Option<(String, Ask, bool)>,
    epi: i32,
    sensitivity: i32,
    entering: bool,
    slot: usize,
    quickslot: i32, // -1 none, -2 picking
    slots: Vec<String>,
    oldtext: String,
    // --- input
    pub keys: [bool; 256],
    turnheld: i32,
    pub sendpause: bool,
    sendsave: bool,
    saveslot: i32,
}
impl Default for Menu {
    fn default() -> Menu {
        let mut last = [0; 9];
        last[Id::Skill as usize] = 2;
        Menu {
            active: false,
            inhelp: false,
            cur: Id::Main,
            item: 0,
            last,
            skull: 0,
            skulltics: 10,
            message: None,
            epi: 0,
            sensitivity: 5,
            entering: false,
            slot: 0,
            quickslot: -1,
            slots: vec![String::new(); 6],
            oldtext: String::new(),
            keys: [false; 256],
            turnheld: 0,
            sendpause: false,
            sendsave: false,
            saveslot: 0,
        }
    }
}
impl Menu {
    pub fn clear_keys(&mut self) {
        self.keys = [false; 256];
        self.sendpause = false;
        self.sendsave = false;
    }
}

impl Game {
    // ------------------------------------------------------------ menu tables
    fn m_items(&self, id: Id) -> Vec<Item> {
        match id {
            Id::Main => {
                let mut v = vec![
                    (1, "M_NGAME", 'n'),
                    (1, "M_OPTION", 'o'),
                    (1, "M_LOADG", 'l'),
                    (1, "M_SAVEG", 's'),
                    (1, "M_RDTHIS", 'r'),
                    (1, "M_QUITG", 'q'),
                ];
                if self.commercial() {
                    v.remove(4);
                }
                v
            }
            Id::Episode => {
                let mut v = vec![(1, "M_EPI1", 'k'), (1, "M_EPI2", 't'), (1, "M_EPI3", 'i'), (1, "M_EPI4", 't')];
                if self.gamemode != GameMode::Retail {
                    v.pop();
                }
                v
            }
            Id::Skill => vec![
                (1, "M_JKILL", 'i'),
                (1, "M_ROUGH", 'h'),
                (1, "M_HURT", 'h'),
                (1, "M_ULTRA", 'u'),
                (1, "M_NMARE", 'n'),
            ],
            Id::Options => vec![
                (1, "M_ENDGAM", 'e'),
                (1, "M_MESSG", 'm'),
                (1, "M_DETAIL", 'g'),
                (2, "M_SCRNSZ", 's'),
                (-1, "", '\0'),
                (2, "M_MSENS", 'm'),
                (-1, "", '\0'),
                (1, "M_SVOL", 's'),
            ],
            Id::Sound => vec![(2, "M_SFXVOL", 's'), (-1, "", '\0'), (2, "M_MUSVOL", 'm'), (-1, "", '\0')],
            Id::Read1 | Id::Read2 => vec![(1, "", '\0')],
            Id::Load | Id::Save => "123456".chars().map(|c| (1, "", c)).collect(),
        }
    }
    fn m_pos(&self, id: Id) -> (i32, i32) {
        match id {
            Id::Main => (97, if self.commercial() { 72 } else { 64 }),
            Id::Episode | Id::Skill => (48, 63),
            Id::Options => (60, 37),
            Id::Sound => (80, 64),
            Id::Read1 => if self.commercial() { (330, 165) } else { (280, 185) },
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
    fn m_goto(&mut self, id: Id) {
        self.menu.cur = id;
        self.menu.item = self.menu.last[id as usize];
    }
    pub fn m_open(&mut self) {
        if !self.menu.active {
            self.menu.active = true;
            self.m_goto(Id::Main);
        }
    }
    fn m_sound(&mut self, sfx: i32) {
        self.s_start_sound(Origin::None, sfx);
    }
    fn m_message(&mut self, text: String, ask: Ask) {
        self.menu.message = Some((text, ask, ask != Ask::Nothing));
        self.menu.active = true;
    }
    pub fn m_ticker(&mut self) {
        self.menu.skulltics -= 1;
        if self.menu.skulltics <= 0 {
            self.menu.skull ^= 1;
            self.menu.skulltics = 8;
        }
    }

    // ------------------------------------------------------------ actions
    fn m_read_slots(&mut self) {
        for i in 0..6 {
            self.menu.slots[i] = match std::fs::read(save_name(i)) {
                Ok(d) if d.len() >= 24 => d[..24].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect(),
                _ => self.string("EMPTYSTRING"),
            };
        }
    }
    fn m_select(&mut self, choice: usize) {
        let com = self.commercial();
        match self.menu.cur {
            Id::Main => match if com && choice == 4 { 5 } else { choice } {
                0 if self.netgame && !self.demoplayback => self.m_message(self.string("NEWGAME"), Ask::Nothing),
                0 => self.m_goto(if com { Id::Skill } else { Id::Episode }),
                1 => self.m_goto(Id::Options),
                2 => self.m_load_menu(),
                3 => self.m_save_menu(),
                4 => self.m_goto(Id::Read1),
                _ => self.m_quit(),
            },
            Id::Episode => {
                if self.gamemode == GameMode::Shareware && choice != 0 {
                    self.m_goto(Id::Read1);
                    self.m_message(self.string("SWSTRING"), Ask::Nothing);
                } else {
                    self.menu.epi = choice as i32;
                    self.m_goto(Id::Skill);
                }
            }
            Id::Skill if choice == 4 => self.m_message(self.string("NIGHTMARE"), Ask::Nightmare),
            Id::Skill => {
                self.g_defered_init_new(choice as i32, self.menu.epi + 1, 1);
                self.menu.active = false;
            }
            Id::Options => match choice {
                0 => self.m_end_game(),
                1 => self.m_toggle_messages(),
                2 => self.m_toggle_detail(),
                _ => self.m_goto(Id::Sound),
            },
            Id::Read1 => self.m_goto(if com { Id::Main } else { Id::Read2 }),
            Id::Read2 => self.m_goto(Id::Main),
            Id::Load => {
                if std::path::Path::new(&save_name(choice)).exists() {
                    self.m_load(choice);
                }
            }
            Id::Save => {
                self.menu.entering = true;
                self.menu.slot = choice;
                self.menu.oldtext = self.menu.slots[choice].clone();
                if self.menu.slots[choice] == self.string("EMPTYSTRING") {
                    self.menu.slots[choice].clear();
                }
            }
            Id::Sound => {}
        }
    }
    fn m_slider(&mut self, up: bool) {
        let bump = |v: i32, max: i32| (v + if up { 1 } else { -1 }).clamp(0, max);
        match (self.menu.cur, self.menu.item) {
            (Id::Options, 3) => self.m_size(up),
            (Id::Options, 5) => self.menu.sensitivity = bump(self.menu.sensitivity, 9),
            (Id::Sound, 0) => self.snd.sfx_volume = bump(self.snd.sfx_volume, 15),
            (Id::Sound, 2) => self.snd.music_volume = bump(self.snd.music_volume, 15),
            _ => {}
        }
    }
    fn m_size(&mut self, up: bool) {
        self.r.setblocks = (self.r.setblocks + if up { 1 } else { -1 }).clamp(3, 11);
        self.r.setsizeneeded = true;
    }
    fn m_toggle_detail(&mut self) {
        self.r.setdetail ^= 1;
        self.r.setsizeneeded = true;
        let m = self.string(if self.r.setdetail == 0 { "DETAILHI" } else { "DETAILLO" });
        self.players[self.consoleplayer].message = Some(m);
    }
    fn m_toggle_messages(&mut self) {
        self.hu.show_messages = !self.hu.show_messages;
        let m = self.string(if self.hu.show_messages { "MSGON" } else { "MSGOFF" });
        self.players[self.consoleplayer].message = Some(m);
        self.hu.force = true;
    }
    fn m_end_game(&mut self) {
        if !self.usergame {
            self.m_sound(SFX_OOF);
        } else if self.netgame {
            self.m_message(self.string("NETEND"), Ask::Nothing);
        } else {
            self.m_message(self.string("ENDGAME"), Ask::EndGame);
        }
    }
    fn m_quit(&mut self) {
        // The per-game DOS quit lists are not in the spec; the generic question is used.
        let t = format!("{}\n\n{}", self.string("QUITMSG"), self.string("DOSY"));
        self.m_message(t, Ask::Quit);
    }
    fn m_load_menu(&mut self) {
        if self.netgame {
            return self.m_message(self.string("LOADNET"), Ask::Nothing);
        }
        self.m_goto(Id::Load);
        self.m_read_slots();
    }
    fn m_save_menu(&mut self) {
        if !self.usergame {
            return self.m_message(self.string("SAVEDEAD"), Ask::Nothing);
        }
        if self.gamestate == GameState::Level {
            self.m_goto(Id::Save);
            self.m_read_slots();
        }
    }
    fn m_load(&mut self, slot: usize) {
        self.loadname = save_name(slot);
        self.gameaction = GameAction::LoadGame;
        self.menu.active = false;
    }
    fn m_do_save(&mut self, slot: usize) {
        self.savedescription = self.menu.slots[slot].clone();
        self.menu.saveslot = slot as i32;
        self.menu.sendsave = true;
        self.menu.active = false;
        if self.menu.quickslot == -2 {
            self.menu.quickslot = slot as i32;
        }
    }
    fn m_quick_save(&mut self) {
        if !self.usergame {
            return self.m_sound(SFX_OOF);
        }
        if self.gamestate != GameState::Level {
            return;
        }
        if self.menu.quickslot < 0 {
            self.m_open();
            self.m_read_slots();
            self.m_goto(Id::Save);
            self.menu.quickslot = -2;
        } else {
            let t = self.string("QSPROMPT").replace("%s", &self.menu.slots[self.menu.quickslot as usize]);
            self.m_message(t, Ask::QuickSave);
        }
    }
    fn m_quick_load(&mut self) {
        if self.netgame {
            self.m_message(self.string("QLOADNET"), Ask::Nothing);
        } else if self.menu.quickslot < 0 {
            self.m_message(self.string("QSAVESPOT"), Ask::Nothing);
        } else {
            let t = self.string("QLPROMPT").replace("%s", &self.menu.slots[self.menu.quickslot as usize]);
            self.m_message(t, Ask::QuickLoad);
        }
    }
    fn m_answer(&mut self, ask: Ask) {
        match ask {
            Ask::Nothing => {}
            Ask::Nightmare => self.g_defered_init_new(4, self.menu.epi + 1, 1),
            Ask::EndGame => {
                self.d_start_title();
            }
            Ask::QuickSave => {
                self.m_do_save(self.menu.quickslot as usize);
                self.m_sound(SFX_SWTCHX);
            }
            Ask::QuickLoad => {
                self.m_load(self.menu.quickslot as usize);
                self.m_sound(SFX_SWTCHX);
            }
            Ask::Quit => self.quit = true,
        }
    }

    // ------------------------------------------------------------ events
    /// M_Responder for a key press; true if eaten.
    fn m_responder(&mut self, ch: i32) -> bool {
        if self.menu.entering {
            let s = self.menu.slot;
            match ch {
                KEY_BACKSPACE => drop(self.menu.slots[s].pop()),
                KEY_ESCAPE => {
                    self.menu.entering = false;
                    self.menu.slots[s] = self.menu.oldtext.clone();
                }
                KEY_ENTER => {
                    self.menu.entering = false;
                    if !self.menu.slots[s].is_empty() {
                        self.m_do_save(s);
                    }
                }
                32..=126 => {
                    let c = (ch as u8 as char).to_ascii_uppercase();
                    let t = &self.menu.slots[s];
                    if (' '..='_').contains(&c) && t.len() < 23 && self.string_width(t) < 176 {
                        self.menu.slots[s].push(c);
                    }
                }
                _ => {}
            }
            return true;
        }
        if let Some((_, ask, needs)) = self.menu.message {
            if needs && ![32, 'n' as i32, 'y' as i32, KEY_ESCAPE].contains(&ch) {
                return false;
            }
            self.menu.message = None;
            if ch == 'y' as i32 {
                self.m_answer(ask);
            }
            self.menu.active = false;
            self.m_sound(SFX_SWTCHX);
            return true;
        }
        if !self.menu.active {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if self.automapactive {
                        return false;
                    }
                    self.m_size(ch == KEY_EQUALS);
                    self.m_sound(SFX_STNMOV);
                }
                KEY_F1 => {
                    self.m_open();
                    self.menu.cur = if self.gamemode == GameMode::Retail { Id::Read2 } else { Id::Read1 };
                    self.menu.item = 0;
                    self.m_sound(SFX_SWTCHN);
                }
                KEY_F2..=KEY_F10 | KEY_ESCAPE => {
                    self.m_sound(SFX_SWTCHN);
                    match ch {
                        KEY_F2 => {
                            self.m_open();
                            self.m_save_menu();
                        }
                        KEY_F3 => {
                            self.m_open();
                            self.m_load_menu();
                        }
                        KEY_F4 => {
                            self.m_open();
                            self.menu.cur = Id::Sound;
                            self.menu.item = 0;
                        }
                        KEY_F5 => self.m_toggle_detail(),
                        KEY_F6 => self.m_quick_save(),
                        KEY_F7 => self.m_end_game(),
                        KEY_F8 => self.m_toggle_messages(),
                        KEY_F9 => self.m_quick_load(),
                        KEY_F10 => self.m_quit(),
                        _ => self.m_open(),
                    }
                }
                KEY_F11 => {
                    self.r.usegamma = (self.r.usegamma + 1) % 5;
                    self.r.palette = 0;
                    let m = self.string(&format!("GAMMALVL{}", self.r.usegamma));
                    self.players[self.consoleplayer].message = Some(m);
                }
                _ => return false,
            }
            return true;
        }
        let items = self.m_items(self.menu.cur);
        let n = items.len();
        let cur = self.menu.cur as usize;
        let (status, ..) = items[self.menu.item];
        match ch {
            KEY_DOWNARROW | KEY_UPARROW => loop {
                let d = if ch == KEY_DOWNARROW { 1 } else { n - 1 };
                self.menu.item = (self.menu.item + d) % n;
                self.m_sound(SFX_PSTOP);
                if items[self.menu.item].0 != -1 {
                    break;
                }
            },
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if status == 2 {
                    self.m_sound(SFX_STNMOV);
                    self.m_slider(ch == KEY_RIGHTARROW);
                }
            }
            KEY_ENTER => {
                self.menu.last[cur] = self.menu.item;
                if status == 2 {
                    self.m_slider(true);
                    self.m_sound(SFX_STNMOV);
                } else if status == 1 {
                    self.m_select(self.menu.item);
                    self.m_sound(SFX_PISTOL);
                }
            }
            KEY_ESCAPE => {
                self.menu.last[cur] = self.menu.item;
                self.menu.active = false;
                self.m_sound(SFX_SWTCHX);
            }
            KEY_BACKSPACE => {
                self.menu.last[cur] = self.menu.item;
                if let Some(p) = self.m_prev(self.menu.cur) {
                    self.m_goto(p);
                    self.m_sound(SFX_SWTCHN);
                }
            }
            _ => {
                let hit = (1..=n).map(|k| (self.menu.item + k) % n).find(|&i| items[i].2 != '\0' && items[i].2 as i32 == ch);
                match hit {
                    Some(i) => {
                        self.menu.item = i;
                        self.m_sound(SFX_PSTOP);
                    }
                    None => return false,
                }
            }
        }
        true
    }
    /// D_ProcessEvents + G_Responder for one key event.
    pub fn key_event(&mut self, key: i32, down: bool) {
        if down && self.m_responder(key) {
            return;
        }
        let level = self.gamestate == GameState::Level;
        if level && down && key == KEY_F12 && (self.singledemo || self.deathmatch == 0) {
            loop {
                self.displayplayer = (self.displayplayer + 1) % 4;
                if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer {
                    return;
                }
            }
        }
        if self.gameaction == GameAction::Nothing
            && !self.singledemo
            && (self.demoplayback || self.gamestate == GameState::DemoScreen)
        {
            if down {
                self.m_open();
            }
            return;
        }
        if level {
            if down {
                if key == KEY_ENTER {
                    self.hu.on = true;
                    self.hu.counter = 140;
                    return;
                }
                if key < 128 {
                    self.st_responder(key);
                }
                if self.am_keydown(key) {
                    return;
                }
            } else {
                self.am_keyup(key);
            }
        }
        if self.gamestate == GameState::Finale && down && self.f_responder() {
            return;
        }
        if down && key == KEY_PAUSE {
            self.menu.sendpause = true;
        } else {
            self.menu.keys[(key & 255) as usize] = down;
        }
    }
    /// G_BuildTiccmd (keyboard only)
    pub fn g_build_ticcmd(&mut self) -> TicCmd {
        let m = &mut self.menu;
        let k = |key: i32| m.keys[key as usize] as i32;
        let turbo = |v: i32| v * self.turbo / 100;
        let (fw, sw) = ([turbo(25), turbo(50)], [turbo(24), turbo(40)]);
        let speed = k(KEY_RSHIFT) as usize;
        let turn = k(KEY_LEFTARROW) - k(KEY_RIGHTARROW);
        let mut cmd = TicCmd::default();
        let mut side = (k('.' as i32) - k(',' as i32)) * sw[speed];
        let forward = (k(KEY_UPARROW) - k(KEY_DOWNARROW)) * fw[speed];
        let held = k(KEY_LEFTARROW) + k(KEY_RIGHTARROW) > 0;
        let turnheld = if held { m.turnheld + 1 } else { 0 };
        if k(KEY_RALT) != 0 {
            side -= turn * sw[speed];
        } else {
            let t = if turnheld < 6 { 2 } else { speed };
            cmd.angleturn = (turn * [640, 1280, 320][t]) as i16;
        }
        if k(KEY_RCTRL) != 0 {
            cmd.buttons |= BT_ATTACK;
        }
        if k(' ' as i32) != 0 {
            cmd.buttons |= BT_USE;
        }
        if let Some(i) = (0..8).find(|&i| k('1' as i32 + i) != 0) {
            cmd.buttons |= BT_CHANGE | (i << 3) as u8;
        }
        cmd.forwardmove = forward.clamp(-fw[1], fw[1]) as i8;
        cmd.sidemove = side.clamp(-fw[1], fw[1]) as i8;
        m.turnheld = turnheld;
        if std::mem::take(&mut m.sendpause) {
            cmd.buttons = BT_SPECIAL | 1;
        }
        if std::mem::take(&mut m.sendsave) {
            cmd.buttons = BT_SPECIAL | 2 | (m.saveslot << 2) as u8;
        }
        cmd
    }

    // ------------------------------------------------------------ drawing
    /// M_WriteText
    fn m_text(&mut self, x: i32, y: i32, s: &str) {
        for (i, l) in s.split('\n').enumerate() {
            self.draw_text(x, y + 12 * i as i32, l);
        }
    }
    fn m_thermo(&mut self, x: i32, y: i32, width: i32, dot: i32) {
        self.draw(x, y, "M_THERML");
        for k in 0..width {
            self.draw(x + 8 + 8 * k, y, "M_THERMM");
        }
        self.draw(x + 8 + 8 * width, y, "M_THERMR");
        self.draw(x + 8 + 8 * dot, y, "M_THERMO");
    }
    pub fn m_drawer(&mut self) {
        self.menu.inhelp = false;
        if let Some((text, ..)) = self.menu.message.clone() {
            let h = self.font_height();
            let mut y = 100 - h * text.split('\n').count() as i32 / 2;
            for l in text.split('\n') {
                self.draw_text(160 - self.string_width(l) / 2, y, l);
                y += h;
            }
            return;
        }
        if !self.menu.active {
            return;
        }
        let cur = self.menu.cur;
        match cur {
            Id::Main => self.draw(94, 2, "M_DOOM"),
            Id::Episode => self.draw(54, 38, "M_EPISOD"),
            Id::Skill => {
                self.draw(96, 14, "M_NEWG");
                self.draw(54, 38, "M_SKILL");
            }
            Id::Options => {
                self.draw(108, 15, "M_OPTTTL");
                self.draw(235, 69, if self.r.setdetail == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                self.draw(180, 53, if self.hu.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                self.m_thermo(60, 133, 10, self.menu.sensitivity);
                self.m_thermo(60, 101, 9, self.r.setblocks - 3);
            }
            Id::Sound => {
                self.draw(60, 38, "M_SVOL");
                self.m_thermo(80, 80, 16, self.snd.sfx_volume);
                self.m_thermo(80, 112, 16, self.snd.music_volume);
            }
            Id::Read1 => {
                self.menu.inhelp = true;
                self.draw(0, 0, if self.commercial() { "HELP" } else { "HELP1" });
            }
            Id::Read2 => {
                self.menu.inhelp = true;
                let credit = matches!(self.gamemode, GameMode::Retail | GameMode::Commercial);
                self.draw(0, 0, if credit { "CREDIT" } else { "HELP2" });
            }
            Id::Load | Id::Save => {
                self.draw(72, 28, if cur == Id::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = 54 + 16 * i as i32;
                    self.draw(72, y + 7, "M_LSLEFT");
                    for k in 0..24 {
                        self.draw(80 + 8 * k, y + 7, "M_LSCNTR");
                    }
                    self.draw(272, y + 7, "M_LSRGHT");
                    let t = self.menu.slots[i].clone();
                    self.m_text(80, y, &t);
                    if self.menu.entering && self.menu.slot == i {
                        self.draw_text(80 + self.string_width(&t), y, "_");
                    }
                }
            }
        }
        let (x, y) = self.m_pos(cur);
        for (i, it) in self.m_items(cur).into_iter().enumerate() {
            if !it.1.is_empty() {
                self.draw(x, y + 16 * i as i32, it.1);
            }
        }
        let skull = if self.menu.skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        self.draw(x - 32, y - 5 + 16 * self.menu.item as i32, skull);
    }
}
pub fn save_name(slot: usize) -> String {
    format!("doomsav{slot}.dsg")
}
