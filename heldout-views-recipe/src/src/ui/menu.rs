//! Menus, notes and questions (chapter 10 §4).
use super::*;
use crate::game::flow::{key, Event};
use crate::sound::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MenuId {
    #[default]
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Load,
    Save,
    Read1,
    Read2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer {
    None,
    Nightmare,
    EndGame,
    Quit,
    QuickSave,
    QuickLoad,
}

#[derive(Default)]
pub struct MenuState {
    pub current: MenuId,
    pub item_on: usize,
    last_on: [usize; 9],
    pub skull_counter: i32,
    pub which_skull: usize,
    pub message: Option<(String, bool, Answer)>,
    pub save_enter: bool,
    pub save_slot: usize,
    pub save_old: String,
    pub savestrings: [String; 6],
    pub slot_ok: [bool; 6],
    pub quicksave_slot: i32,
    pub epi: i32,
    pub f1_pages: bool,
    pub mousewait: i32,
    pub buttonwait: i32,
    mx: i32,
    my: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
}

impl MenuState {
    pub fn init(&mut self) {
        self.skull_counter = 10;
        self.quicksave_slot = -1;
        self.last_on[MenuId::Skill as usize] = 2;
        self.sfx_volume = 8;
        self.music_volume = 8;
    }
}

/// (status, graphic, letter): status 0 empty, 1 normal, 2 slider
type Item = (i32, &'static str, u8);

impl Game {
    fn menu_items(&self, m: MenuId) -> Vec<Item> {
        match m {
            MenuId::Main => {
                let mut v = vec![(1, "m_ngame", b'n'), (1, "m_option", b'o'), (1, "m_loadg", b'l'), (1, "m_saveg", b's')];
                if self.mode != Mode::Commercial {
                    v.push((1, "m_rdthis", b'r'));
                }
                v.push((1, "m_quitg", b'q'));
                v
            }
            MenuId::Episode => {
                let mut v = vec![(1, "m_epi1", b'k'), (1, "m_epi2", b't'), (1, "m_epi3", b'i')];
                if self.mode == Mode::Retail {
                    v.push((1, "m_epi4", b't'));
                }
                v
            }
            MenuId::Skill => vec![(1, "m_jkill", b'i'), (1, "m_rough", b'h'), (1, "m_hurt", b'h'), (1, "m_ultra", b'u'), (1, "m_nmare", b'n')],
            MenuId::Options => vec![
                (1, "m_endgam", b'e'),
                (1, "m_messg", b'm'),
                (1, "m_detail", b'g'),
                (2, "m_scrnsz", b's'),
                (0, "", 0),
                (2, "m_msens", b'm'),
                (0, "", 0),
                (1, "m_svol", b's'),
            ],
            MenuId::Sound => vec![(2, "m_sfxvol", b's'), (0, "", 0), (2, "m_musvol", b'm'), (0, "", 0)],
            MenuId::Load => (0..6).map(|i| (if self.ui.menu.slot_ok[i] { 1 } else { 0 }, "", b'1' + i as u8)).collect(),
            MenuId::Save => (0..6).map(|i| (1, "", b'1' + i as u8)).collect(),
            MenuId::Read1 | MenuId::Read2 => vec![(1, "", 0)],
        }
    }

    fn menu_pos(&self, m: MenuId) -> (i32, i32) {
        match m {
            MenuId::Main => (97, if self.mode == Mode::Commercial { 72 } else { 64 }),
            MenuId::Episode | MenuId::Skill => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::Sound => (80, 64),
            MenuId::Load | MenuId::Save => (80, 54),
            MenuId::Read1 | MenuId::Read2 => {
                let (sx, sy) = self.help_page(m).1;
                (sx + 32, sy + 5)
            }
        }
    }

    /// help page graphic and skull place
    fn help_page(&self, m: MenuId) -> (&'static str, (i32, i32)) {
        if self.mode == Mode::Commercial {
            if self.mission == Mission::Doom2 {
                ("help", (298, 160))
            } else {
                ("help", (298, 170))
            }
        } else if self.mode == Mode::Retail {
            ("help1", (298, 170))
        } else if m == MenuId::Read1 {
            ("help2", (248, 180))
        } else {
            ("help1", (298, 170))
        }
    }

    fn menu_prev(&self, m: MenuId) -> Option<MenuId> {
        match m {
            MenuId::Main => None,
            MenuId::Episode | MenuId::Options | MenuId::Load | MenuId::Save => Some(MenuId::Main),
            MenuId::Skill => Some(if self.mode == Mode::Commercial { MenuId::Main } else { MenuId::Episode }),
            MenuId::Sound => Some(MenuId::Options),
            MenuId::Read1 => {
                if self.ui.menu.f1_pages && (self.mode == Mode::Retail || (self.mode == Mode::Commercial && self.mission != Mission::Doom2)) {
                    None
                } else {
                    Some(MenuId::Main)
                }
            }
            MenuId::Read2 => Some(MenuId::Read1),
        }
    }

    fn setup_menu(&mut self, m: MenuId) {
        self.ui.menu.current = m;
        self.ui.menu.item_on = self.ui.menu.last_on[m as usize];
    }

    pub fn m_start_control_panel(&mut self) {
        if self.ui.menuactive {
            return;
        }
        self.ui.menuactive = true;
        self.setup_menu(MenuId::Main);
    }

    fn m_clear(&mut self) {
        self.ui.menuactive = false;
    }

    fn m_message(&mut self, s: String, input: bool, ans: Answer) {
        self.ui.menu.message = Some((s, input, ans));
        self.ui.menuactive = true;
    }

    fn savegame_path(&self, slot: usize) -> String {
        format!("{}/doomsav{}.dsg", self.savedir, slot)
    }

    fn read_save_strings(&mut self) {
        for i in 0..6 {
            match std::fs::read(self.savegame_path(i)) {
                Ok(d) if d.len() >= 24 => {
                    let s: Vec<u8> = d[..24].iter().take_while(|&&b| b != 0).cloned().collect();
                    self.ui.menu.savestrings[i] = String::from_utf8_lossy(&s).into_owned();
                    self.ui.menu.slot_ok[i] = true;
                }
                _ => {
                    self.ui.menu.savestrings[i] = "empty slot".into();
                    self.ui.menu.slot_ok[i] = false;
                }
            }
        }
    }

    pub fn m_ticker(&mut self) {
        self.ui.menu.skull_counter -= 1;
        if self.ui.menu.skull_counter <= 0 {
            self.ui.menu.which_skull ^= 1;
            self.ui.menu.skull_counter = 8;
        }
        if self.ui.menu.mousewait > 0 {
            self.ui.menu.mousewait -= 1;
        }
        if self.ui.menu.buttonwait > 0 {
            self.ui.menu.buttonwait -= 1;
        }
    }

    // --------------------------------------------------------- item effects
    fn m_choose(&mut self, m: MenuId, i: usize, dir: i32) {
        match m {
            MenuId::Main => {
                let i = if self.mode == Mode::Commercial && i >= 4 { i + 1 } else { i };
                match i {
                    0 => {
                        if self.netgame && !self.demoplayback {
                            let t = self.text("note new game in network game");
                            self.m_message(t, false, Answer::None);
                        } else if self.mode == Mode::Commercial {
                            self.setup_menu(MenuId::Skill);
                        } else {
                            self.setup_menu(MenuId::Episode);
                        }
                    }
                    1 => self.setup_menu(MenuId::Options),
                    2 => self.m_load_game(),
                    3 => self.m_save_game(),
                    4 => {
                        self.ui.menu.f1_pages = false;
                        self.setup_menu(MenuId::Read1);
                        self.ui.menu.item_on = 0;
                    }
                    _ => self.m_quit(),
                }
            }
            MenuId::Episode => {
                if self.mode == Mode::Shareware && i != 0 {
                    let t = self.text("note shareware");
                    self.m_message(t, false, Answer::None);
                    self.setup_menu(MenuId::Read1);
                    return;
                }
                self.ui.menu.epi = i as i32;
                self.setup_menu(MenuId::Skill);
            }
            MenuId::Skill => {
                if i == 4 {
                    let t = self.text("ask nightmare");
                    self.m_message(t, true, Answer::Nightmare);
                    return;
                }
                let e = self.ui.menu.epi + 1;
                self.defered_init_new(i as i32, e, 1);
                self.m_clear();
            }
            MenuId::Options => match i {
                0 => self.m_end_game(),
                1 => self.m_change_messages(),
                2 => self.m_change_detail(),
                3 => {
                    let ss = self.ui.screenblocks - 3;
                    if dir < 0 && ss > 0 {
                        self.ui.screenblocks -= 1;
                    } else if dir > 0 && ss < 8 {
                        self.ui.screenblocks += 1;
                    }
                    self.ui.setsizeneeded = true;
                }
                5 => {
                    let s = &mut self.ui.mouse_sensitivity;
                    if dir < 0 && *s > 0 {
                        *s -= 1;
                    } else if dir > 0 && *s < 9 {
                        *s += 1;
                    }
                    self.ctl.mouse_sensitivity = *s;
                }
                7 => self.setup_menu(MenuId::Sound),
                _ => {}
            },
            MenuId::Sound => {
                let v = if i == 0 { &mut self.ui.menu.sfx_volume } else { &mut self.ui.menu.music_volume };
                if dir < 0 && *v > 0 {
                    *v -= 1;
                } else if dir > 0 && *v < 15 {
                    *v += 1;
                }
                self.snd.sfx_volume = self.ui.menu.sfx_volume;
                self.snd.music_volume = self.ui.menu.music_volume;
            }
            MenuId::Load => {
                self.loadgame_slot = i as i32;
                self.gameaction = GameAction::LoadGame;
                self.m_clear();
            }
            MenuId::Save => {
                self.ui.menu.save_enter = true;
                self.ui.menu.save_slot = i;
                self.ui.menu.save_old = self.ui.menu.savestrings[i].clone();
                if self.ui.menu.savestrings[i] == "empty slot" {
                    self.ui.menu.savestrings[i].clear();
                }
            }
            MenuId::Read1 => {
                if self.mode == Mode::Shareware || self.mode == Mode::Registered {
                    self.setup_menu(MenuId::Read2);
                } else {
                    self.setup_menu(MenuId::Main);
                }
            }
            MenuId::Read2 => self.setup_menu(MenuId::Main),
        }
    }

    fn m_load_game(&mut self) {
        if self.netgame {
            let t = self.text("note load in network game");
            self.m_message(t, false, Answer::None);
            return;
        }
        self.setup_menu(MenuId::Load);
        self.read_save_strings();
    }

    fn m_save_game(&mut self) {
        if !self.usergame {
            let t = self.text("note save without game");
            self.m_message(t, false, Answer::None);
            return;
        }
        if self.gamestate != GameState::Level {
            return;
        }
        self.setup_menu(MenuId::Save);
        self.read_save_strings();
    }

    fn m_end_game(&mut self) {
        if !self.usergame {
            self.start_sound_none(SFX_OOF);
            return;
        }
        if self.netgame {
            let t = self.text("note end network game");
            self.m_message(t, false, Answer::None);
            return;
        }
        let t = self.text("ask end game");
        self.m_message(t, true, Answer::EndGame);
    }

    fn m_change_messages(&mut self) {
        self.ui.show_messages = !self.ui.show_messages;
        let t = if self.ui.show_messages { "messages on" } else { "messages off" };
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text(t));
        self.ui.hu.dontfuck = true;
    }

    fn m_change_detail(&mut self) {
        self.ui.detail_low = !self.ui.detail_low;
        self.ui.setsizeneeded = true;
        let t = if self.ui.detail_low { "low detail" } else { "high detail" };
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text(t));
    }

    fn m_quit(&mut self) {
        let d2 = self.mode == Mode::Commercial;
        let n = self.gametic.rem_euclid(8);
        let t = self.text(&format!("quit Doom {} {}", if d2 { "II" } else { "I" }, n));
        let e = self.text("quit ending");
        self.m_message(format!("{}\n\n{}", t, e), true, Answer::Quit);
    }

    fn m_quick_save(&mut self) {
        if !self.usergame {
            self.start_sound_none(SFX_OOF);
            return;
        }
        if self.gamestate != GameState::Level {
            return;
        }
        if self.ui.menu.quicksave_slot < 0 {
            self.m_start_control_panel();
            self.read_save_strings();
            self.setup_menu(MenuId::Save);
            self.ui.menu.quicksave_slot = -2;
            return;
        }
        let d = self.ui.menu.savestrings[self.ui.menu.quicksave_slot as usize].clone();
        let t = self.text("ask quicksave").replacen("%s", &d, 1);
        self.m_message(t, true, Answer::QuickSave);
    }

    fn m_quick_load(&mut self) {
        if self.netgame {
            let t = self.text("note quickload in network game");
            self.m_message(t, false, Answer::None);
            return;
        }
        if self.ui.menu.quicksave_slot < 0 {
            let t = self.text("note no quicksave slot");
            self.m_message(t, false, Answer::None);
            return;
        }
        let d = self.ui.menu.savestrings[self.ui.menu.quicksave_slot as usize].clone();
        let t = self.text("ask quickload").replacen("%s", &d, 1);
        self.m_message(t, true, Answer::QuickLoad);
    }

    fn m_do_save(&mut self, slot: usize) {
        self.savegameslot = slot as i32;
        self.savedescription = self.ui.menu.savestrings[slot].clone();
        self.sendsave = true;
        self.m_clear();
        if self.ui.menu.quicksave_slot == -2 {
            self.ui.menu.quicksave_slot = slot as i32;
        }
    }

    fn m_answer(&mut self, ans: Answer, c: u8) {
        if c != b'y' {
            return;
        }
        match ans {
            Answer::Nightmare => {
                let e = self.ui.menu.epi + 1;
                self.defered_init_new(4, e, 1);
                self.m_clear();
            }
            Answer::EndGame => {
                let m = self.ui.menu.current;
                self.ui.menu.last_on[m as usize] = self.ui.menu.item_on;
                self.m_clear();
                self.start_title();
            }
            Answer::Quit => {
                if !self.netgame {
                    let d1 = [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK];
                    let d2 = [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK];
                    let i = ((self.gametic >> 2) & 7) as usize;
                    let s = if self.mode == Mode::Commercial { d2[i] } else { d1[i] };
                    self.start_sound_none(s);
                    self.ui.quit_delay = 53;
                } else {
                    self.quit_requested = true;
                }
            }
            Answer::QuickSave => {
                let s = self.ui.menu.quicksave_slot as usize;
                self.m_do_save(s);
                self.start_sound_none(SFX_SWTCHX);
            }
            Answer::QuickLoad => {
                self.loadgame_slot = self.ui.menu.quicksave_slot;
                self.gameaction = GameAction::LoadGame;
                self.m_clear();
                self.start_sound_none(SFX_SWTCHX);
            }
            Answer::None => {}
        }
    }

    /// M_Responder: true if the report is used up
    pub fn m_responder(&mut self, ev: Event) -> bool {
        let mut ch: i32 = -1;
        match ev {
            Event::KeyDown(k) => ch = k as i32,
            Event::Joystick(b, x, y, _) if self.ui.menuactive || self.ui.menu.message.is_some() => {
                if y < 0 {
                    ch = key::UP as i32;
                } else if y > 0 {
                    ch = key::DOWN as i32;
                }
                if x < 0 {
                    ch = key::LEFT as i32;
                } else if x > 0 {
                    ch = key::RIGHT as i32;
                }
                if b & (1 << self.ctl.joyb_fire.max(0)) != 0 && self.ctl.joyb_fire >= 0 {
                    ch = key::ENTER as i32;
                }
                if b & (1 << self.ctl.joyb_use.max(0)) != 0 && self.ctl.joyb_use >= 0 {
                    ch = if self.ui.menu.save_enter { key::ESCAPE as i32 } else { key::BACKSPACE as i32 };
                }
                if let Some((_, true, _)) = self.ui.menu.message {
                    if ch == key::ENTER as i32 {
                        ch = key::from_char(b'y') as i32;
                    } else if ch == key::BACKSPACE as i32 {
                        ch = key::from_char(b'n') as i32;
                    }
                }
            }
            Event::Mouse(b, dx, dy) if self.ui.menuactive || self.ui.menu.message.is_some() => {
                if self.ui.menu.mousewait == 0 && (dx != 0 || dy != 0) {
                    let m = &mut self.ui.menu;
                    m.my += dy;
                    m.mx += dx;
                    if m.my > 30 {
                        ch = key::UP as i32;
                        m.my = 0;
                        m.mousewait = 5;
                    } else if m.my < -30 {
                        ch = key::DOWN as i32;
                        m.my = 0;
                        m.mousewait = 5;
                    }
                    if m.mx > 30 {
                        ch = key::RIGHT as i32;
                        m.mx = 0;
                        m.mousewait = 5;
                    } else if m.mx < -30 {
                        ch = key::LEFT as i32;
                        m.mx = 0;
                        m.mousewait = 5;
                    }
                }
                if self.ui.menu.buttonwait == 0 {
                    if b & 1 != 0 {
                        ch = key::ENTER as i32;
                        self.ui.menu.buttonwait = 15;
                    }
                    if b & 2 != 0 {
                        ch = key::BACKSPACE as i32;
                        self.ui.menu.buttonwait = 15;
                    }
                }
            }
            _ => {}
        }
        if ch == -1 {
            return false;
        }
        let k = ch as u8;
        // typing a description
        if self.ui.menu.save_enter {
            let slot = self.ui.menu.save_slot;
            match k {
                key::BACKSPACE => {
                    self.ui.menu.savestrings[slot].pop();
                }
                key::ESCAPE => {
                    self.ui.menu.save_enter = false;
                    self.ui.menu.savestrings[slot] = self.ui.menu.save_old.clone();
                }
                key::ENTER => {
                    self.ui.menu.save_enter = false;
                    if !self.ui.menu.savestrings[slot].is_empty() {
                        self.m_do_save(slot);
                    }
                }
                _ => {
                    let c = key::to_char(k).to_ascii_uppercase();
                    if (b' '..=b'_').contains(&c) && self.ui.menu.savestrings[slot].len() < 23 {
                        let w = { let s = self.ui.menu.savestrings[slot].clone(); self.text_width(&s) };
                        if w < 176 {
                            self.ui.menu.savestrings[slot].push(c as char);
                        }
                    }
                }
            }
            return true;
        }
        // note or question
        if let Some((_, input, ans)) = self.ui.menu.message.clone() {
            let c = key::to_char(k);
            if input && !(c == b' ' || c == b'n' || c == b'y' || k == key::ESCAPE) {
                return false;
            }
            self.ui.menu.message = None;
            self.m_answer(ans, c);
            self.ui.menuactive = false;
            if !self.quit_requested && self.ui.quit_delay == 0 {
                self.start_sound_none(SFX_SWTCHX);
            }
            return true;
        }
        if self.devparm && k == key::F1 {
            self.screenshot_requested = true;
            return true;
        }
        if !self.ui.menuactive {
            match k {
                key::MINUS | key::EQUALS => {
                    if self.ui.automapactive || self.ui.hu.chat_on {
                        return false;
                    }
                    if self.views.view >= 2 && self.gamestate == GameState::Level {
                        let z = &mut self.views.zoom;
                        if k == key::MINUS {
                            *z = z.saturating_sub(1);
                        } else if *z < 2 {
                            *z += 1;
                        }
                        return true;
                    }
                    if k == key::MINUS {
                        if self.ui.screenblocks > 3 {
                            self.ui.screenblocks -= 1;
                        }
                    } else if self.ui.screenblocks < 11 {
                        self.ui.screenblocks += 1;
                    }
                    self.ui.setsizeneeded = true;
                    self.start_sound_none(SFX_STNMOV);
                    return true;
                }
                key::F1 => {
                    self.m_start_control_panel();
                    self.ui.menu.f1_pages = true;
                    let m = if self.mode == Mode::Shareware || self.mode == Mode::Registered { MenuId::Read1 } else { MenuId::Read1 };
                    self.ui.menu.current = m;
                    self.ui.menu.item_on = 0;
                    self.start_sound_none(SFX_SWTCHN);
                    return true;
                }
                key::F2 => {
                    self.m_start_control_panel();
                    self.start_sound_none(SFX_SWTCHN);
                    self.m_save_game();
                    return true;
                }
                key::F3 => {
                    self.m_start_control_panel();
                    self.start_sound_none(SFX_SWTCHN);
                    self.m_load_game();
                    return true;
                }
                key::F4 => {
                    self.m_start_control_panel();
                    self.ui.menu.current = MenuId::Sound;
                    self.ui.menu.item_on = 0;
                    self.start_sound_none(SFX_SWTCHN);
                    return true;
                }
                key::F5 => {
                    self.m_change_detail();
                    self.start_sound_none(SFX_SWTCHN);
                    return true;
                }
                key::F6 => {
                    self.start_sound_none(SFX_SWTCHN);
                    self.m_quick_save();
                    return true;
                }
                key::F7 => {
                    self.start_sound_none(SFX_SWTCHN);
                    self.m_end_game();
                    return true;
                }
                key::F8 => {
                    self.m_change_messages();
                    self.start_sound_none(SFX_SWTCHN);
                    return true;
                }
                key::F9 => {
                    self.start_sound_none(SFX_SWTCHN);
                    self.m_quick_load();
                    return true;
                }
                key::F10 => {
                    self.start_sound_none(SFX_SWTCHN);
                    self.m_quit();
                    return true;
                }
                key::F11 => {
                    self.ui.usegamma = (self.ui.usegamma + 1) % 5;
                    let cp = self.consoleplayer;
                    self.players[cp].message = Some(self.text(&format!("gamma {}", self.ui.usegamma)));
                    self.ui.palette = 0;
                    return true;
                }
                key::ESCAPE => {
                    self.m_start_control_panel();
                    self.start_sound_none(SFX_SWTCHN);
                    return true;
                }
                _ => return false,
            }
        }
        // menu open
        let m = self.ui.menu.current;
        let items = self.menu_items(m);
        let n = items.len();
        let on = self.ui.menu.item_on.min(n - 1);
        match k {
            key::DOWN => {
                let mut i = on;
                loop {
                    i = if i + 1 > n - 1 { 0 } else { i + 1 };
                    self.start_sound_none(SFX_PSTOP);
                    if items[i].0 != 0 || i == on {
                        break;
                    }
                }
                self.ui.menu.item_on = i;
                true
            }
            key::UP => {
                let mut i = on;
                loop {
                    i = if i == 0 { n - 1 } else { i - 1 };
                    self.start_sound_none(SFX_PSTOP);
                    if items[i].0 != 0 || i == on {
                        break;
                    }
                }
                self.ui.menu.item_on = i;
                true
            }
            key::LEFT | key::RIGHT => {
                if items[on].0 == 2 {
                    self.start_sound_none(SFX_STNMOV);
                    self.m_choose(m, on, if k == key::LEFT { -1 } else { 1 });
                }
                true
            }
            key::ENTER => {
                if items[on].0 != 0 {
                    self.ui.menu.last_on[m as usize] = on;
                    if items[on].0 == 2 {
                        self.m_choose(m, on, 1);
                        self.start_sound_none(SFX_STNMOV);
                    } else {
                        self.m_choose(m, on, 0);
                        self.start_sound_none(SFX_PISTOL);
                    }
                }
                true
            }
            key::ESCAPE => {
                self.ui.menu.last_on[m as usize] = on;
                self.m_clear();
                self.start_sound_none(SFX_SWTCHX);
                true
            }
            key::BACKSPACE => {
                self.ui.menu.last_on[m as usize] = on;
                if let Some(p) = self.menu_prev(m) {
                    self.setup_menu(p);
                    self.start_sound_none(SFX_SWTCHN);
                }
                true
            }
            _ => {
                let c = key::to_char(k);
                for i in (on + 1..n).chain(0..=on) {
                    if items[i].2 == c && c != 0 {
                        self.ui.menu.item_on = i;
                        self.start_sound_none(SFX_PSTOP);
                        return true;
                    }
                }
                false
            }
        }
    }

    fn draw_slider(&mut self, scr: &mut Scr, x: i32, y: i32, n: i32, v: i32) {
        let l = self.patch("m_therml");
        scr.draw_patch(x, y, &l, false);
        let m = self.patch("m_thermm");
        for k in 0..n {
            scr.draw_patch(x + 8 + 8 * k, y, &m, false);
        }
        let r = self.patch("m_thermr");
        scr.draw_patch(x + 8 + 8 * n, y, &r, false);
        let o = self.patch("m_thermo");
        scr.draw_patch(x + 8 + 8 * v, y, &o, false);
    }

    /// M_Drawer
    pub fn m_drawer(&mut self, scr: &mut Scr) {
        self.ui.inhelpscreens = false;
        if let Some((msg, _, _)) = self.ui.menu.message.clone() {
            let fh = self.font_height();
            let lines: Vec<&str> = msg.split('\n').collect();
            let mut y = 100 - (lines.len() as i32 * fh) / 2;
            for l in lines {
                let w = self.text_width(l);
                self.draw_menu_text(scr, 160 - w / 2, y, l);
                y += fh;
            }
            return;
        }
        if !self.ui.menuactive {
            return;
        }
        let m = self.ui.menu.current;
        let (x, y) = self.menu_pos(m);
        let mut pd = |g: &mut Game, scr: &mut Scr, name: &str, x: i32, y: i32| {
            let p = g.patch(name);
            scr.draw_patch(x, y, &p, false);
        };
        match m {
            MenuId::Main => pd(self, scr, "m_doom", 94, 2),
            MenuId::Episode => pd(self, scr, "m_episod", 54, 38),
            MenuId::Skill => {
                pd(self, scr, "m_newg", 96, 14);
                pd(self, scr, "m_skill", 54, 38);
            }
            MenuId::Options => {
                pd(self, scr, "m_optttl", 108, 15);
                pd(self, scr, ["m_gdhigh", "m_gdlow"][self.ui.detail_low as usize], 235, 69);
                pd(self, scr, ["m_msgoff", "m_msgon"][self.ui.show_messages as usize], 180, 53);
                let (sb, ms) = (self.ui.screenblocks - 3, self.ui.mouse_sensitivity);
                self.draw_slider(scr, 60, 101, 9, sb);
                self.draw_slider(scr, 60, 133, 10, ms);
            }
            MenuId::Sound => {
                pd(self, scr, "m_svol", 60, 38);
                let (a, b) = (self.ui.menu.sfx_volume, self.ui.menu.music_volume);
                self.draw_slider(scr, 80, 80, 16, a);
                self.draw_slider(scr, 80, 112, 16, b);
            }
            MenuId::Load | MenuId::Save => {
                pd(self, scr, if m == MenuId::Load { "m_loadg" } else { "m_saveg" }, 72, 28);
                for i in 0..6 {
                    let yy = y + 16 * i;
                    pd(self, scr, "m_lsleft", x - 8, yy + 7);
                    for k in 0..24 {
                        pd(self, scr, "m_lscntr", x + 8 * k, yy + 7);
                    }
                    pd(self, scr, "m_lsrght", x + 8 * 24, yy + 7);
                    let s = self.ui.menu.savestrings[i as usize].clone();
                    self.draw_menu_text(scr, x, yy, &s);
                }
                if m == MenuId::Save && self.ui.menu.save_enter {
                    let s = self.ui.menu.savestrings[self.ui.menu.save_slot].clone();
                    let w = self.text_width(&s);
                    self.draw_menu_text(scr, x + w, y + 16 * self.ui.menu.save_slot as i32, "_");
                }
            }
            MenuId::Read1 | MenuId::Read2 => {
                self.ui.inhelpscreens = true;
                let (name, _) = self.help_page(m);
                pd(self, scr, name, 0, 0);
            }
        }
        let items = self.menu_items(m);
        for (i, it) in items.iter().enumerate() {
            if !it.1.is_empty() {
                if let Some(p) = self.patch_opt(it.1) {
                    scr.draw_patch(x, y + 16 * i as i32, &p, false);
                }
            }
        }
        let sk = self.patch(["m_skull1", "m_skull2"][self.ui.menu.which_skull]);
        scr.draw_patch(x - 32, y - 5 + self.ui.menu.item_on as i32 * 16, &sk, false);
    }
}

impl Game {
    /// Closing the window acts like quit (§4.5). Returns true when the program should end now.
    pub fn window_close(&mut self) -> bool {
        if let Some((_, _, Answer::Quit)) = self.ui.menu.message {
            self.ui.menu.message = None;
            self.m_answer(Answer::Quit, b'y');
            self.ui.menuactive = false;
            return self.netgame;
        }
        self.m_start_control_panel();
        self.ui.menu.message = None;
        self.m_quit();
        false
    }
}
