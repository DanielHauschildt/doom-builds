//! Chapter 10 §4: menus, notes and questions (kart: saved games don't exist).
use super::Settings;
use super::gfx::Gfx;
use super::keys::*;
use crate::game::flow::sfx_num;
use crate::game::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId {
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Load,
    Help1,
    Help2,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    Nightmare,
    EndGame,
    Quit,
}

pub struct Menu {
    pub current: Option<MenuId>,
    chosen: std::collections::HashMap<u8, usize>,
    note: Option<(String, Option<Ask>)>,
    skull_tics: i32,
    skull: usize,
    episode: i32,
    pub mouse_sens: i32,
    quit_tics: i32,
}

struct Item {
    name: &'static str,
    letter: char,
    slider: bool,
}

const fn it(name: &'static str, letter: char) -> Item {
    Item { name, letter, slider: false }
}
const fn sl(name: &'static str, letter: char) -> Item {
    Item { name, letter, slider: true }
}
const EMPTY: Item = Item { name: "", letter: '\0', slider: false };

fn sfx(s: &mut Vec<usize>, name: &str) {
    let n = sfx_num(name);
    if n != 0 {
        s.push(n);
    }
}

impl Menu {
    pub fn new() -> Menu {
        let mut chosen = std::collections::HashMap::new();
        chosen.insert(MenuId::Skill as u8, 2);
        Menu { current: None, chosen, note: None, skull_tics: 10, skull: 0, episode: 1, mouse_sens: 5, quit_tics: -1 }
    }

    pub fn active(&self) -> bool {
        self.current.is_some() || self.note.is_some()
    }

    pub fn tick(&mut self) {
        self.skull_tics -= 1;
        if self.skull_tics <= 0 {
            self.skull ^= 1;
            self.skull_tics = 8;
        }
        if self.quit_tics > 0 {
            self.quit_tics -= 1;
        }
    }

    pub fn quit_ready(&self) -> bool {
        self.quit_tics == 0
    }

    fn items(&self, g: &Game, m: MenuId) -> Vec<Item> {
        match m {
            MenuId::Main => {
                let mut v = vec![it("M_NGAME", 'n'), it("M_OPTION", 'o'), it("M_LOADG", 'l'), it("M_SAVEG", 's')];
                if !g.is_commercial() {
                    v.push(it("M_RDTHIS", 'r'));
                }
                v.push(it("M_QUITG", 'q'));
                v
            }
            MenuId::Episode => {
                let mut v = vec![it("M_EPI1", 'k'), it("M_EPI2", 't'), it("M_EPI3", 'i')];
                if g.gameversion >= GameVersion::Ultimate {
                    v.push(it("M_EPI4", 't'));
                }
                v
            }
            MenuId::Skill => vec![it("M_JKILL", 'i'), it("M_ROUGH", 'h'), it("M_HURT", 'h'), it("M_ULTRA", 'u'), it("M_NMARE", 'n')],
            MenuId::Options => vec![
                it("M_ENDGAM", 'e'),
                it("M_MESSG", 'm'),
                it("M_DETAIL", 'g'),
                sl("M_SCRNSZ", 's'),
                EMPTY,
                sl("M_MSENS", 'm'),
                EMPTY,
                it("M_SVOL", 's'),
            ],
            MenuId::Sound => vec![sl("M_SFXVOL", 's'), EMPTY, sl("M_MUSVOL", 'm'), EMPTY],
            MenuId::Load => (0..6).map(|i| Item { name: "", letter: (b'1' + i) as char, slider: false }).collect(),
            MenuId::Help1 | MenuId::Help2 => vec![it("", '\0')],
        }
    }

    fn pos(&self, g: &Game, m: MenuId) -> (i32, i32) {
        match m {
            MenuId::Main => (97, if g.is_commercial() { 72 } else { 64 }),
            MenuId::Episode | MenuId::Skill => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::Sound => (80, 64),
            MenuId::Load => (80, 54),
            MenuId::Help1 => (if g.gameversion < GameVersion::Ultimate && !g.is_commercial() { 248 } else { 298 }, if g.is_commercial() { 160 } else if g.gameversion < GameVersion::Ultimate { 180 } else { 170 }),
            MenuId::Help2 => (298, 170),
        }
    }

    fn prev(&self, g: &Game, m: MenuId) -> Option<MenuId> {
        match m {
            MenuId::Main => None,
            MenuId::Episode => Some(MenuId::Main),
            MenuId::Skill => Some(if g.is_commercial() { MenuId::Main } else { MenuId::Episode }),
            MenuId::Options | MenuId::Load => Some(MenuId::Main),
            MenuId::Sound => Some(MenuId::Options),
            MenuId::Help1 => Some(MenuId::Main),
            MenuId::Help2 => Some(MenuId::Help1),
        }
    }

    fn sel(&self, m: MenuId) -> usize {
        *self.chosen.get(&(m as u8)).unwrap_or(&0)
    }

    pub fn open_main(&mut self, s: &mut Vec<usize>) {
        if self.current.is_none() && self.note.is_none() {
            self.current = Some(MenuId::Main);
            sfx(s, "swtchn");
        }
    }

    fn set_note(&mut self, text: String, ask: Option<Ask>) {
        self.note = Some((text, ask));
    }

    fn help_pages(g: &Game) -> MenuId {
        MenuId::Help1
    }

    #[allow(clippy::too_many_arguments)]
    pub fn responder(&mut self, g: &mut Game, ev: Event, st: &mut Settings, s: &mut Vec<usize>, quit: &mut bool, shot: &mut bool, devparm: bool) -> bool {
        let key = match ev {
            Event::KeyDown(k) => k,
            Event::Quit => {
                if let Some((_, Some(Ask::Quit))) = self.note {
                    *quit = true;
                } else {
                    self.quit_question(g);
                }
                return true;
            }
            _ => return false,
        };
        if self.quit_tics >= 0 {
            return true;
        }
        // notes and questions
        if let Some((_, ask)) = self.note.clone() {
            match ask {
                None => {
                    self.note = None;
                    self.current = None;
                    sfx(s, "swtchx");
                    return true;
                }
                Some(a) => {
                    if ![b'y' as i32, b'n' as i32, b' ' as i32, ESCAPE].contains(&key) {
                        return false;
                    }
                    let yes = key == b'y' as i32;
                    self.note = None;
                    self.current = None;
                    if yes {
                        match a {
                            Ask::Nightmare => g.defer_init_new(4, self.episode, 1),
                            Ask::EndGame => {
                                g.start_title();
                                g.gamestate = GameState::DemoScreen;
                            }
                            Ask::Quit => {
                                if g.netgame {
                                    *quit = true;
                                    return true;
                                }
                                let snd = if g.is_commercial() {
                                    ["vilact", "getpow", "boscub", "slop", "skeswg", "kntdth", "bspact", "sgtatk"]
                                } else {
                                    ["pldeth", "dmpain", "popain", "slop", "telept", "posit1", "posit3", "sgtatk"]
                                };
                                sfx(s, snd[((g.gametic >> 2) & 7) as usize]);
                                self.quit_tics = 52;
                                return true;
                            }
                        }
                    }
                    sfx(s, "swtchx");
                    return true;
                }
            }
        }
        if devparm && key == F1 {
            *shot = true;
            return true;
        }
        let Some(m) = self.current else {
            // function keys
            match key {
                MINUS | EQUALS => {
                    if g.automapactive || g.gamestate != GameState::Level {
                        return false;
                    }
                    st.screenblocks = (st.screenblocks + if key == MINUS { -1 } else { 1 }).clamp(3, 11);
                    sfx(s, "stnmov");
                    return true;
                }
                F1 => {
                    self.current = Some(Self::help_pages(g));
                    sfx(s, "swtchn");
                }
                F2 | F6 => {
                    sfx(s, "swtchn");
                    self.save_note(g);
                }
                F3 | F9 => {
                    sfx(s, "swtchn");
                    if key == F3 {
                        self.current = Some(MenuId::Load);
                    } else if g.netgame {
                        self.set_note(g.text("note quickload in network game"), None);
                    } else {
                        self.set_note(g.text("note no quicksave slot"), None);
                    }
                }
                F4 => {
                    self.current = Some(MenuId::Sound);
                    self.chosen.insert(MenuId::Sound as u8, 0);
                    sfx(s, "swtchn");
                }
                F5 => {
                    st.detail ^= 1;
                    g.players[g.consoleplayer].message = Some(g.text(if st.detail == 0 { "high detail" } else { "low detail" }));
                    sfx(s, "swtchn");
                }
                F7 => {
                    sfx(s, "swtchn");
                    self.end_game(g, s);
                }
                F8 => {
                    st.show_messages = !st.show_messages;
                    sfx(s, "swtchn");
                }
                F10 => {
                    sfx(s, "swtchn");
                    self.quit_question(g);
                }
                F11 => {
                    st.gamma = (st.gamma + 1) % 5;
                    g.players[g.consoleplayer].message = Some(g.text(&format!("gamma {}", st.gamma)));
                }
                ESCAPE => self.open_main(s),
                _ => return false,
            }
            return true;
        };
        let items = self.items(g, m);
        let mut cur = self.sel(m).min(items.len().saturating_sub(1));
        match key {
            DOWN | UP => {
                loop {
                    cur = if key == DOWN { (cur + 1) % items.len() } else { (cur + items.len() - 1) % items.len() };
                    sfx(s, "pstop");
                    if !items[cur].name.is_empty() || m == MenuId::Load {
                        break;
                    }
                }
                self.chosen.insert(m as u8, cur);
            }
            LEFT | RIGHT => {
                if items[cur].slider {
                    sfx(s, "stnmov");
                    self.slide(g, m, cur, if key == LEFT { -1 } else { 1 }, st);
                }
            }
            ENTER => {
                self.chosen.insert(m as u8, cur);
                if items[cur].slider {
                    self.slide(g, m, cur, 1, st);
                    sfx(s, "stnmov");
                } else {
                    self.choose(g, m, cur, st, s);
                }
            }
            ESCAPE => {
                self.chosen.insert(m as u8, cur);
                self.current = None;
                sfx(s, "swtchx");
            }
            BACKSPACE => {
                self.chosen.insert(m as u8, cur);
                if let Some(p) = self.prev(g, m) {
                    self.current = Some(p);
                    sfx(s, "swtchn");
                }
            }
            k => {
                let c = (k as u8 as char).to_ascii_lowercase();
                let n = items.len();
                for d in 1..=n {
                    let i = (cur + d) % n;
                    if items[i].letter == c && c != '\0' {
                        self.chosen.insert(m as u8, i);
                        sfx(s, "pstop");
                        return true;
                    }
                }
                return false;
            }
        }
        true
    }

    fn save_note(&mut self, g: &Game) {
        self.set_note(g.text("note save without game"), None);
    }

    fn quit_question(&mut self, g: &Game) {
        let n = g.gametic & 7;
        let key = if g.is_commercial() { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
        let text = format!("{}\n\n{}", g.text(&key), g.text("quit ending"));
        self.set_note(text, Some(Ask::Quit));
    }

    fn end_game(&mut self, g: &Game, s: &mut Vec<usize>) {
        if !g.usergame {
            sfx(s, "oof");
        } else if g.netgame {
            self.set_note(g.text("note end network game"), None);
        } else {
            self.set_note(g.text("ask end game"), Some(Ask::EndGame));
        }
    }

    fn slide(&mut self, _g: &mut Game, m: MenuId, cur: usize, d: i32, st: &mut Settings) {
        match (m, cur) {
            (MenuId::Options, 3) => st.screenblocks = (st.screenblocks + d).clamp(3, 11),
            (MenuId::Options, 5) => self.mouse_sens = (self.mouse_sens + d).clamp(0, 9),
            (MenuId::Sound, 0) => st.sfx_volume = (st.sfx_volume + d).clamp(0, 15),
            (MenuId::Sound, 2) => st.music_volume = (st.music_volume + d).clamp(0, 15),
            _ => {}
        }
    }

    fn choose(&mut self, g: &mut Game, m: MenuId, cur: usize, st: &mut Settings, s: &mut Vec<usize>) {
        let name = self.items(g, m)[cur].name;
        match (m, name) {
            (MenuId::Main, "M_NGAME") => {
                if g.netgame && !g.demoplayback {
                    self.set_note(g.text("note new game in network game"), None);
                } else {
                    self.current = Some(if g.is_commercial() { MenuId::Skill } else { MenuId::Episode });
                }
            }
            (MenuId::Main, "M_OPTION") => self.current = Some(MenuId::Options),
            (MenuId::Main, "M_LOADG") => {
                if g.netgame {
                    self.set_note(g.text("note load in network game"), None);
                } else {
                    self.current = Some(MenuId::Load);
                }
            }
            (MenuId::Main, "M_SAVEG") => self.save_note(g),
            (MenuId::Main, "M_RDTHIS") => self.current = Some(MenuId::Help1),
            (MenuId::Main, "M_QUITG") => self.quit_question(g),
            (MenuId::Episode, _) => {
                if g.gamemode == GameMode::Shareware && cur > 0 {
                    self.set_note(g.text("note shareware"), None);
                    self.current = Some(MenuId::Help1);
                    return;
                }
                self.episode = cur as i32 + 1;
                self.current = Some(MenuId::Skill);
            }
            (MenuId::Skill, _) => {
                if g.is_commercial() {
                    self.episode = 1;
                }
                if cur == 4 {
                    self.set_note(g.text("ask nightmare"), Some(Ask::Nightmare));
                    return;
                }
                g.defer_init_new(cur as i32, self.episode, 1);
                self.current = None;
            }
            (MenuId::Options, "M_ENDGAM") => self.end_game(g, s),
            (MenuId::Options, "M_MESSG") => {
                st.show_messages = !st.show_messages;
            }
            (MenuId::Options, "M_DETAIL") => {
                st.detail ^= 1;
                g.players[g.consoleplayer].message = Some(g.text(if st.detail == 0 { "high detail" } else { "low detail" }));
            }
            (MenuId::Options, "M_SVOL") => self.current = Some(MenuId::Sound),
            (MenuId::Load, _) => return, // no saved games: the slot can't be chosen
            (MenuId::Help1, _) => {
                self.current = if g.gameversion < GameVersion::Ultimate && !g.is_commercial() { Some(MenuId::Help2) } else { Some(MenuId::Main) };
            }
            (MenuId::Help2, _) => self.current = Some(MenuId::Main),
            _ => {}
        }
        sfx(s, "pistol");
    }

    pub fn draw(&self, g: &Game, gx: &mut Gfx, st: &Settings) {
        if let Some((text, _)) = &self.note {
            let lines: Vec<&str> = text.split('\n').collect();
            let h = gx.font_height();
            let mut y = 100 - (lines.len() as i32 * h) / 2;
            for l in lines {
                let w = gx.text_width(l);
                gx.text(l, 160 - w / 2, y, 1, 0);
                y += h;
            }
            return;
        }
        let Some(m) = self.current else { return };
        let (x, y) = self.pos(g, m);
        let cur = self.sel(m);
        let skull = if self.skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        match m {
            MenuId::Help1 | MenuId::Help2 => {
                let page = if m == MenuId::Help2 {
                    "HELP1"
                } else if g.is_commercial() {
                    "HELP"
                } else if g.gameversion < GameVersion::Ultimate {
                    "HELP2"
                } else {
                    "HELP1"
                };
                gx.patch(page, 0, 0);
                gx.patch(skull, x, y);
                return;
            }
            MenuId::Main => gx.patch("M_DOOM", 94, 2),
            MenuId::Episode => gx.patch("M_EPISOD", 54, 38),
            MenuId::Skill => {
                gx.patch("M_NEWG", 96, 14);
                gx.patch("M_SKILL", 54, 38);
            }
            MenuId::Options => {
                gx.patch("M_OPTTTL", 108, 15);
                gx.patch(if st.show_messages { "M_MSGON" } else { "M_MSGOFF" }, 180, 53);
                gx.patch(if st.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" }, 235, 69);
                Self::slider(gx, 60, 101, 9, st.screenblocks - 3);
                Self::slider(gx, 60, 133, 10, self.mouse_sens);
            }
            MenuId::Sound => {
                gx.patch("M_SVOL", 60, 38);
                Self::slider(gx, 80, 80, 16, st.sfx_volume);
                Self::slider(gx, 80, 112, 16, st.music_volume);
            }
            MenuId::Load => {
                gx.patch("M_LOADG", 72, 28);
                for i in 0..6 {
                    let yy = 54 + 16 * i;
                    gx.patch("M_LSLEFT", 72, yy + 7);
                    for k in 0..24 {
                        gx.patch("M_LSCNTR", 80 + 8 * k, yy + 7);
                    }
                    gx.patch("M_LSRGHT", 272, yy + 7);
                    let t = g.text("empty slot");
                    gx.text(&t, 80, yy, 1, 12);
                }
            }
        }
        for (i, item) in self.items(g, m).iter().enumerate() {
            if !item.name.is_empty() {
                gx.patch(item.name, x, y + 16 * i as i32);
            }
        }
        gx.patch(skull, x - 32, y - 5 + 16 * cur as i32);
    }

    fn slider(gx: &mut Gfx, x: i32, y: i32, n: i32, v: i32) {
        gx.patch("M_THERML", x, y);
        for k in 0..n {
            gx.patch("M_THERMM", x + 8 + 8 * k, y);
        }
        gx.patch("M_THERMR", x + 8 + 8 * n, y);
        gx.patch("M_THERMO", x + 8 + 8 * v, y);
    }
}
