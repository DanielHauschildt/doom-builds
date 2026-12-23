//! The menus (chapter 10).
use crate::doom::keys::*;
use crate::doom::{Doom, Event, GameState};
use crate::info::*;
use crate::render::draw::Screen;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MenuId {
    #[default]
    Main,
    Episode,
    NewGame,
    Options,
    Sound,
    Load,
    Save,
    ReadThis1,
    ReadThis2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MsgAction {
    None,
    Nightmare,
    EndGame,
    Quit,
}

#[derive(Default)]
pub struct Menu {
    pub active: bool,
    pub current: MenuId,
    pub item_on: [usize; 9],
    pub skull_counter: i32,
    pub which_skull: usize,
    pub message: Option<(String, MsgAction, bool)>,
    pub episode: i32,
    pub quit_count: i32,
    pub screen_size: i32,
}

struct Item {
    status: i32, // 0 none, 1 ok, 2 slider
    pic: &'static str,
    key: char,
}

fn items(m: MenuId, commercial: bool) -> Vec<Item> {
    let it = |s, p, k| Item { status: s, pic: p, key: k };
    match m {
        MenuId::Main => {
            let mut v = vec![it(1, "M_NGAME", 'n'), it(1, "M_OPTION", 'o'), it(1, "M_LOADG", 'l'), it(1, "M_SAVEG", 's')];
            if !commercial {
                v.push(it(1, "M_RDTHIS", 'r'));
            }
            v.push(it(1, "M_QUITG", 'q'));
            v
        }
        MenuId::Episode => vec![it(1, "M_EPI1", 'k'), it(1, "M_EPI2", 't'), it(1, "M_EPI3", 'i'), it(1, "M_EPI4", 't')],
        MenuId::NewGame => vec![it(1, "M_JKILL", 'i'), it(1, "M_ROUGH", 'h'), it(1, "M_HURT", 'h'), it(1, "M_ULTRA", 'u'), it(1, "M_NMARE", 'n')],
        MenuId::Options => vec![
            it(1, "M_ENDGAM", 'e'),
            it(1, "M_MESSG", 'm'),
            it(1, "M_DETAIL", 'g'),
            it(2, "M_SCRNSZ", 's'),
            it(-1, "", '\0'),
            it(2, "M_MSENS", 'm'),
            it(-1, "", '\0'),
            it(1, "M_SVOL", 's'),
        ],
        MenuId::Sound => vec![it(2, "M_SFXVOL", 's'), it(-1, "", '\0'), it(2, "M_MUSVOL", 'm'), it(-1, "", '\0')],
        MenuId::Load | MenuId::Save => (0..6).map(|_| it(0, "", '\0')).collect(),
        MenuId::ReadThis1 | MenuId::ReadThis2 => vec![it(1, "", '\0')],
    }
}

fn pos(m: MenuId) -> (i32, i32) {
    match m {
        MenuId::Main => (97, 64),
        MenuId::Episode => (48, 63),
        MenuId::NewGame => (48, 63),
        MenuId::Options => (60, 37),
        MenuId::Sound => (80, 64),
        MenuId::Load | MenuId::Save => (80, 54),
        MenuId::ReadThis1 | MenuId::ReadThis2 => (330, 175),
    }
}

fn prev(m: MenuId, commercial: bool) -> Option<MenuId> {
    match m {
        MenuId::Main => None,
        MenuId::Episode => Some(MenuId::Main),
        MenuId::NewGame => Some(if commercial { MenuId::Main } else { MenuId::Episode }),
        MenuId::Options | MenuId::Load | MenuId::Save | MenuId::ReadThis1 => Some(MenuId::Main),
        MenuId::Sound => Some(MenuId::Options),
        MenuId::ReadThis2 => Some(MenuId::ReadThis1),
    }
}

impl Doom {
    /// M_StartControlPanel
    pub fn open_menu(&mut self) {
        if self.menu.active {
            return;
        }
        self.menu.active = true;
        self.menu.current = MenuId::Main;
        if self.menu.item_on[MenuId::NewGame as usize] == 0 && self.menu.screen_size == 0 {
            self.menu.item_on[MenuId::NewGame as usize] = 2;
        }
        self.menu.screen_size = self.cfg.screenblocks - 3;
    }
}

impl Menu {
    pub fn ticker(&mut self) {
        self.skull_counter -= 1;
        if self.skull_counter <= 0 {
            self.which_skull ^= 1;
            self.skull_counter = 8;
        }
        if self.quit_count > 0 {
            self.quit_count -= 1;
        }
    }

    fn start_message(&mut self, s: String, action: MsgAction, yesno: bool) {
        self.message = Some((s, action, yesno));
    }

    fn clear(&mut self) {
        self.active = false;
    }

    pub fn responder(&mut self, d: &mut Doom, ev: Event) -> bool {
        let Event::KeyDown(key) = ev else {
            return false;
        };
        if self.quit_count > 0 {
            return true;
        }
        let commercial = d.commercial();
        if let Some((_, action, yesno)) = self.message.clone() {
            if yesno && !(key == b' ' as i32 || key == ESCAPE || key == b'y' as i32 || key == b'n' as i32) {
                return true;
            }
            self.message = None;
            d.sound(SFX_SWTCHX);
            if key == b'y' as i32 {
                match action {
                    MsgAction::Nightmare => {
                        d.defered_init_new(4, self.episode + 1, 1);
                        self.clear();
                    }
                    MsgAction::EndGame => {
                        self.clear();
                        d.start_title();
                    }
                    MsgAction::Quit => {
                        let snd = if commercial {
                            [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK]
                        } else {
                            [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK]
                        };
                        d.sound(snd[((d.gametic >> 2) & 7) as usize]);
                        self.quit_count = 105;
                        d.quit_pending = true;
                    }
                    MsgAction::None => {}
                }
            }
            return true;
        }
        // keys that work without the menu
        if !self.active {
            let in_automap = d.automap.active && d.gamestate == GameState::Level;
            match key {
                MINUS if !in_automap => {
                    if self.screen_size > 0 {
                        self.screen_size -= 1;
                        d.cfg.screenblocks = self.screen_size + 3;
                    }
                    d.sound(SFX_STNMOV);
                    return true;
                }
                EQUALS if !in_automap => {
                    if self.screen_size < 8 {
                        self.screen_size += 1;
                        d.cfg.screenblocks = self.screen_size + 3;
                    }
                    d.sound(SFX_STNMOV);
                    return true;
                }
                F1 => {
                    self.active = true;
                    self.current = if commercial { MenuId::ReadThis2 } else { MenuId::ReadThis1 };
                    d.sound(SFX_SWTCHN);
                    return true;
                }
                F2 | F6 => {
                    // no saved games in this variant
                    self.start_message(d.g.strings.get("SAVEDEAD"), MsgAction::None, false);
                    d.sound(SFX_SWTCHN);
                    return true;
                }
                F3 => {
                    self.active = true;
                    self.current = MenuId::Load;
                    d.sound(SFX_SWTCHN);
                    return true;
                }
                F4 => {
                    self.active = true;
                    self.current = MenuId::Sound;
                    d.sound(SFX_SWTCHN);
                    return true;
                }
                F5 => {
                    d.cfg.detail ^= 1;
                    let s = if d.cfg.detail == 0 { "DETAILHI" } else { "DETAILLO" };
                    d.player_message(&d.g.strings.get(s));
                    d.sound(SFX_SWTCHN);
                    return true;
                }
                F7 => {
                    d.sound(SFX_SWTCHN);
                    self.end_game(d);
                    return true;
                }
                F8 => {
                    self.toggle_messages(d);
                    d.sound(SFX_SWTCHN);
                    return true;
                }
                F9 => {
                    self.start_message(d.g.strings.get("QSAVESPOT"), MsgAction::None, false);
                    d.sound(SFX_SWTCHN);
                    return true;
                }
                F10 => {
                    d.sound(SFX_SWTCHN);
                    self.quit(d);
                    return true;
                }
                F11 => {
                    d.cfg.usegamma = (d.cfg.usegamma + 1) % 5;
                    d.player_message(&d.g.strings.get(&format!("GAMMALVL{}", d.cfg.usegamma)));
                    return true;
                }
                _ => {}
            }
            if key == ESCAPE {
                d.open_menu_into(self);
                d.sound(SFX_SWTCHN);
                return true;
            }
            return false;
        }
        let list = items(self.current, commercial);
        let ci = self.current as usize;
        let mut on = self.item_on[ci].min(list.len().saturating_sub(1));
        match key {
            DOWNARROW => {
                loop {
                    on = if on + 1 >= list.len() { 0 } else { on + 1 };
                    if list[on].status != -1 {
                        break;
                    }
                }
                self.item_on[ci] = on;
                d.sound(SFX_PSTOP);
            }
            UPARROW => {
                loop {
                    on = if on == 0 { list.len() - 1 } else { on - 1 };
                    if list[on].status != -1 {
                        break;
                    }
                }
                self.item_on[ci] = on;
                d.sound(SFX_PSTOP);
            }
            LEFTARROW | RIGHTARROW => {
                if list.get(on).map(|i| i.status == 2).unwrap_or(false) {
                    d.sound(SFX_STNMOV);
                    self.slider(d, on, key == RIGHTARROW);
                }
            }
            ENTER => {
                if let Some(it) = list.get(on) {
                    if it.status == 1 {
                        self.item_on[ci] = on;
                        self.choose(d, on);
                        d.sound(SFX_PISTOL);
                    } else if it.status == 2 {
                        self.slider(d, on, true);
                        d.sound(SFX_STNMOV);
                    }
                }
            }
            ESCAPE => {
                self.clear();
                d.sound(SFX_SWTCHX);
            }
            BACKSPACE => {
                if let Some(p) = prev(self.current, commercial) {
                    self.current = p;
                    d.sound(SFX_SWTCHN);
                }
            }
            _ => {
                let c = (key as u8 as char).to_ascii_lowercase();
                for i in (on + 1..list.len()).chain(0..=on) {
                    if list[i].key == c && list[i].status > 0 {
                        self.item_on[ci] = i;
                        d.sound(SFX_PSTOP);
                        break;
                    }
                }
            }
        }
        true
    }

    fn slider(&mut self, d: &mut Doom, on: usize, right: bool) {
        let delta = if right { 1 } else { -1 };
        match (self.current, on) {
            (MenuId::Options, 3) => {
                self.screen_size = (self.screen_size + delta).clamp(0, 8);
                d.cfg.screenblocks = self.screen_size + 3;
            }
            (MenuId::Options, 5) => d.cfg.mouse_sensitivity = (d.cfg.mouse_sensitivity + delta).clamp(0, 9),
            (MenuId::Sound, 0) => d.cfg.sfx_volume = (d.cfg.sfx_volume + delta).clamp(0, 15),
            (MenuId::Sound, 2) => d.cfg.music_volume = (d.cfg.music_volume + delta).clamp(0, 15),
            _ => {}
        }
    }

    fn toggle_messages(&mut self, d: &mut Doom) {
        d.cfg.show_messages = !d.cfg.show_messages;
        let s = if d.cfg.show_messages { "MSGON" } else { "MSGOFF" };
        d.message = Some((d.g.strings.get(s), 4 * 35));
    }

    fn end_game(&mut self, d: &mut Doom) {
        if !d.usergame {
            d.sound(SFX_OOF);
            return;
        }
        if d.g.netgame {
            self.start_message(d.g.strings.get("NETEND"), MsgAction::None, false);
            return;
        }
        self.start_message(d.g.strings.get("ENDGAME"), MsgAction::EndGame, true);
    }

    fn quit(&mut self, d: &mut Doom) {
        let mut msgs = vec![d.g.strings.get("QUITMSG")];
        for i in 1..=14 {
            let s = d.g.strings.get(&format!("QUITMSG{}", i));
            if !s.is_empty() {
                msgs.push(s);
            }
        }
        let m = &msgs[((d.gametic >> 2) as usize) % msgs.len()];
        let s = format!("{}\n\n{}", m, d.g.strings.get("DOSY"));
        self.start_message(s, MsgAction::Quit, true);
    }

    fn choose(&mut self, d: &mut Doom, on: usize) {
        let commercial = d.commercial();
        match self.current {
            MenuId::Main => {
                let which = if commercial && on >= 4 { on + 1 } else { on };
                match which {
                    0 => {
                        if d.g.netgame && !d.demoplayback {
                            self.start_message(d.g.strings.get("NEWGAME"), MsgAction::None, false);
                        } else {
                            self.current = if commercial { MenuId::NewGame } else { MenuId::Episode };
                        }
                    }
                    1 => self.current = MenuId::Options,
                    2 => {
                        if d.g.netgame {
                            self.start_message(d.g.strings.get("LOADNET"), MsgAction::None, false);
                        } else {
                            self.current = MenuId::Load;
                        }
                    }
                    3 => {
                        // saving: always the note
                        self.start_message(d.g.strings.get("SAVEDEAD"), MsgAction::None, false);
                    }
                    4 => self.current = MenuId::ReadThis1,
                    _ => self.quit(d),
                }
            }
            MenuId::Episode => {
                self.episode = on as i32;
                self.current = MenuId::NewGame;
            }
            MenuId::NewGame => {
                if on == 4 {
                    self.start_message(d.g.strings.get("NIGHTMARE"), MsgAction::Nightmare, true);
                    return;
                }
                d.defered_init_new(on as i32, self.episode + 1, 1);
                self.clear();
            }
            MenuId::Options => match on {
                0 => self.end_game(d),
                1 => self.toggle_messages(d),
                2 => {
                    d.cfg.detail ^= 1;
                    let s = if d.cfg.detail == 0 { "DETAILHI" } else { "DETAILLO" };
                    d.message = Some((d.g.strings.get(s), 4 * 35));
                }
                7 => self.current = MenuId::Sound,
                _ => {}
            },
            MenuId::ReadThis1 => self.current = MenuId::ReadThis2,
            MenuId::ReadThis2 => self.clear(),
            _ => {}
        }
    }

    pub fn draw(&self, d: &Doom, s: &mut Screen) {
        let commercial = d.commercial();
        if let Some((msg, _, _)) = &self.message {
            let lines: Vec<&str> = msg.split('\n').collect();
            let h = lines.len() as i32 * 8;
            let mut y = 100 - h / 2;
            for l in lines {
                let w = s.text_width(l);
                s.text(l, 160 - w / 2, y);
                y += 8;
            }
            return;
        }
        if !self.active {
            return;
        }
        let (x, y) = pos(self.current);
        match self.current {
            MenuId::Main => s.draw("M_DOOM", 94, 2),
            MenuId::Episode => s.draw("M_EPISOD", 54, 38),
            MenuId::NewGame => {
                s.draw("M_NEWG", 96, 14);
                s.draw("M_SKILL", 54, 38);
            }
            MenuId::Options => {
                s.draw("M_OPTTTL", 108, 15);
                s.draw(if d.cfg.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" }, x + 175, y + 16 * 2);
                s.draw(if d.cfg.show_messages { "M_MSGON" } else { "M_MSGOFF" }, x + 120, y + 16);
                thermo(s, x, y + 16 * 4, 9, self.screen_size);
                thermo(s, x, y + 16 * 6, 10, d.cfg.mouse_sensitivity);
            }
            MenuId::Sound => {
                s.draw("M_SVOL", 60, 38);
                thermo(s, x, y + 16, 16, d.cfg.sfx_volume);
                thermo(s, x, y + 16 * 3, 16, d.cfg.music_volume);
            }
            MenuId::Load | MenuId::Save => {
                s.draw(if self.current == MenuId::Load { "M_LOADG" } else { "M_SAVEG" }, 72, 28);
                let empty = d.g.strings.get("EMPTYSTRING");
                for i in 0..6 {
                    let yy = y + 16 * i;
                    s.draw("M_LSLEFT", x - 8, yy + 7);
                    for k in 0..24 {
                        s.draw("M_LSCNTR", x + k * 8, yy + 7);
                    }
                    s.draw("M_LSRGHT", x + 24 * 8, yy + 7);
                    s.text(&empty, x, yy);
                }
            }
            MenuId::ReadThis1 => {
                s.draw(if commercial { "HELP" } else { "HELP1" }, 0, 0);
                return;
            }
            MenuId::ReadThis2 => {
                s.draw(if commercial { "HELP" } else { "CREDIT" }, 0, 0);
                return;
            }
        }
        let list = items(self.current, commercial);
        for (i, it) in list.iter().enumerate() {
            if !it.pic.is_empty() {
                s.draw(it.pic, x, y + 16 * i as i32);
            }
        }
        let on = self.item_on[self.current as usize];
        let skull = if self.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        s.draw(skull, x - 32, y - 5 + 16 * on as i32);
    }
}

fn thermo(s: &mut Screen, x: i32, y: i32, width: i32, dot: i32) {
    let mut xx = x;
    s.draw("M_THERML", xx, y);
    xx += 8;
    for _ in 0..width {
        s.draw("M_THERMM", xx, y);
        xx += 8;
    }
    s.draw("M_THERMR", xx, y);
    s.draw("M_THERMO", x + 8 + dot * 8, y);
}

impl Doom {
    pub fn open_menu_into(&mut self, m: &mut Menu) {
        m.active = true;
        m.current = MenuId::Main;
        m.screen_size = self.cfg.screenblocks - 3;
        if m.item_on[MenuId::NewGame as usize] == 0 {
            m.item_on[MenuId::NewGame as usize] = 2;
        }
    }
}
