//! Menus, notes and questions, function keys (chapter 10 §4).
//!
//! The menu never calls game logic: what it wants is queued as a [`MenuRequest`] that the engine
//! takes with [`Menu::take_requests`] after every call of [`Menu::responder`].
use crate::event::*;
use crate::game::{Edition, Game, GameState, GameVersion};
use crate::tables::*;
use crate::ui::gfx2::{self, draw, lump_opt, sound, string_width, write_text};
use crate::video::Video;

/// What the menu asks the engine to do, in the order asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuRequest {
    /// New game from the menu (01 §4.3): pending change "new game" with this skill (0-4), episode, map 1.
    NewGame { skill: i32, episode: i32 },
    /// Load slot 0-5 (12 §6): pending change "load" of `<save_dir>/doomsav<slot>.dsg`.
    LoadGame(i32),
    /// Save to slot 0-5 with this description (12 §4.2): the next command carries the save button.
    SaveGame(i32, String),
    /// "End game" answered yes: go to the title loop (01 §7, step 1).
    EndGame,
    /// Quit the program (01 §7.1). `wait`: the quit sound was started, end 1.5 seconds later (not in a network game).
    Quit { wait: bool },
    /// The view size setting changed (or a step at the slider's end was made): 3 to 11 (chapter 09, 10 §0.5).
    ChangeViewSize(i32),
    /// Detail: 0 high, 1 low.
    ChangeDetail(i32),
    /// Gamma level 0-4: show palette 0 with this gamma (10 §1.5) without changing the remembered palette number.
    Gamma(i32),
    /// Sound volume 0-15.
    SfxVolume(i32),
    /// Music volume 0-15.
    MusicVolume(i32),
    /// Mouse sensitivity 0-9.
    MouseSensitivity(i32),
    /// Messages switched on (true) or off (false).
    ShowMessages(bool),
    /// Give the local player this message (10 §2.2); `priority` for the messages-toggle message.
    Message { text: String, priority: bool },
    /// Developer mode F1: save a picture of the screen.
    Screenshot,
}

/// The values the menu shows and changes; the engine loads/saves them from the settings file (01 §8.2).
#[derive(Clone, Debug)]
pub struct Settings {
    pub screenblocks: i32,
    pub detail: i32,
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub show_messages: bool,
    pub usegamma: i32,
    /// joystick buttons used in the menu (10 §4.2): fire = Enter, use = Backspace
    pub joyb_fire: i32,
    pub joyb_use: i32,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { screenblocks: 9, detail: 0, mouse_sensitivity: 5, sfx_volume: 8, music_volume: 8, show_messages: true, usegamma: 0, joyb_fire: 0, joyb_use: 3 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MenuId { Main = 0, Episode, NewGame, Options, Read1, Read2, Sound, Load, Save }
const NUM_MENUS: usize = 9;

#[derive(Clone, Copy)]
struct Item { status: i8, name: &'static str, key: u8 }
const fn it(status: i8, name: &'static str, key: u8) -> Item { Item { status, name, key } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Routine { None, Nightmare, EndGame, Quit, QuickSave, QuickLoad }

struct Message { text: String, needs_input: bool, routine: Routine, last_active: bool }

const EMPTYSTRING: &str = "empty slot";
const SAVESTRINGSIZE: usize = 24;

pub struct Menu {
    pub settings: Settings,
    /// Set by the engine before each responder call: the automap / chat line is open (10 §4.4 `-`, `=`).
    pub automap_active: bool,
    pub chat_on: bool,
    active: bool,
    current: MenuId,
    item_on: usize,
    last_on: [usize; NUM_MENUS],
    message: Option<Message>,
    // save/load
    savegamestrings: [String; 6],
    load_ok: [bool; 6],
    save_entering: bool,
    save_slot: usize,
    save_old: String,
    quick_save_slot: i32,
    epi: i32,
    // skull
    skull_counter: i32,
    which_skull: usize,
    // mouse wait (counted in ticker calls = time steps)
    time: i32,
    mousewait: i32,
    mousex: i32,
    mousey: i32,
    requests: Vec<MenuRequest>,
}

fn ultimate(game: &Game) -> bool { game.version == GameVersion::Ultimate }

#[allow(dead_code)]
impl Menu {
    pub fn new(settings: Settings) -> Menu {
        let mut last_on = [0; NUM_MENUS];
        last_on[MenuId::NewGame as usize] = 2; // "hurt me plenty"
        Menu {
            settings, automap_active: false, chat_on: false, active: false, current: MenuId::Main, item_on: 0, last_on, message: None,
            savegamestrings: Default::default(), load_ok: [false; 6], save_entering: false, save_slot: 0, save_old: String::new(),
            quick_save_slot: -1, epi: 0, skull_counter: 10, which_skull: 0, time: 0, mousewait: 0, mousex: 0, mousey: 0, requests: Vec::new(),
        }
    }

    /// The menu (or a note/question) is open: the frontend shows it and a single-player game halts.
    pub fn is_active(&self) -> bool { self.active }
    /// A note or question is shown.
    pub fn message_active(&self) -> bool { self.message.is_some() }
    pub fn take_requests(&mut self) -> Vec<MenuRequest> { std::mem::take(&mut self.requests) }

    /// Once per time step (01 §3.5), not during a screen melt: the skull animation.
    pub fn ticker(&mut self) {
        self.time += 1;
        self.skull_counter -= 1;
        if self.skull_counter <= 0 { self.which_skull ^= 1; self.skull_counter = 8; }
    }

    /// Open the main menu with its stored item (M_StartControlPanel). Used by the title loop (01 §2.2 step 3). No sound.
    pub fn open(&mut self, game: &mut Game) {
        self.start_control_panel();
        game.menuactive = self.active;
    }

    /// The window was closed: like the item quit; if the quit question is already there, it counts as yes (10 §4.5).
    pub fn window_close(&mut self, game: &mut Game) {
        if matches!(&self.message, Some(m) if m.routine == Routine::Quit) {
            self.responder(game, &Event::KeyDown(b'y' as i32));
        } else {
            self.message = None;
            self.save_entering = false;
            self.quit_doom(game);
        }
        game.menuactive = self.active;
    }

    fn start_control_panel(&mut self) {
        if self.active { return; }
        self.active = true;
        self.current = MenuId::Main;
        self.item_on = self.last_on[MenuId::Main as usize];
    }
    fn setup_next_menu(&mut self, m: MenuId) {
        self.current = m;
        self.item_on = self.last_on[m as usize];
    }
    fn clear_menus(&mut self) { self.active = false; }
    fn start_message(&mut self, text: String, routine: Routine, needs_input: bool) {
        self.message = Some(Message { text, needs_input, routine, last_active: self.active });
        self.active = true;
    }

    // ---- menu definitions (10 §4.1) ----
    fn items(&self, m: MenuId, game: &Game) -> Vec<Item> {
        match m {
            MenuId::Main => {
                let mut v = vec![it(1, "M_NGAME", b'n'), it(1, "M_OPTION", b'o'), it(1, "M_LOADG", b'l'), it(1, "M_SAVEG", b's')];
                if !game.commercial() { v.push(it(1, "M_RDTHIS", b'r')); }
                v.push(it(1, "M_QUITG", b'q'));
                v
            }
            MenuId::Episode => {
                let mut v = vec![it(1, "M_EPI1", b'k'), it(1, "M_EPI2", b't'), it(1, "M_EPI3", b'i')];
                if ultimate(game) { v.push(it(1, "M_EPI4", b't')); }
                v
            }
            MenuId::NewGame => vec![it(1, "M_JKILL", b'i'), it(1, "M_ROUGH", b'h'), it(1, "M_HURT", b'h'), it(1, "M_ULTRA", b'u'), it(1, "M_NMARE", b'n')],
            MenuId::Options => vec![it(1, "M_ENDGAM", b'e'), it(1, "M_MESSG", b'm'), it(1, "M_DETAIL", b'g'), it(2, "M_SCRNSZ", b's'),
                it(-1, "", 0), it(2, "M_MSENS", b'm'), it(-1, "", 0), it(1, "M_SVOL", b's')],
            MenuId::Read1 | MenuId::Read2 => vec![it(1, "", 0)],
            MenuId::Sound => vec![it(2, "M_SFXVOL", b's'), it(-1, "", 0), it(2, "M_MUSVOL", b'm'), it(-1, "", 0)],
            MenuId::Load => (0..6).map(|i| it(if self.load_ok[i] { 1 } else { 0 }, "", b'1' + i as u8)).collect(),
            MenuId::Save => (0..6).map(|i| it(1, "", b'1' + i as u8)).collect(),
        }
    }
    fn pos(&self, m: MenuId, game: &Game) -> (i32, i32) {
        match m {
            MenuId::Main => if game.commercial() { (97, 72) } else { (97, 64) },
            MenuId::Episode | MenuId::NewGame => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::Sound => (80, 64),
            MenuId::Load | MenuId::Save => (80, 54),
            MenuId::Read1 => if game.commercial() { (330, 165) } else { (280, 185) },
            MenuId::Read2 => (330, 175),
        }
    }
    fn prev(&self, m: MenuId, game: &Game) -> Option<MenuId> {
        match m {
            MenuId::Main => None,
            MenuId::Episode | MenuId::Options | MenuId::Load | MenuId::Save | MenuId::Read1 => Some(MenuId::Main),
            MenuId::NewGame => Some(if game.commercial() { MenuId::Main } else { MenuId::Episode }),
            MenuId::Sound => Some(MenuId::Options),
            // Ultimate Doom: the only help page; Backspace does nothing (10 §4.6)
            MenuId::Read2 => if ultimate(game) { None } else { Some(MenuId::Read1) },
        }
    }
    /// The help page opened by F1 and by the main menu item.
    fn first_help(&self, game: &Game) -> MenuId {
        if game.commercial() { MenuId::Read1 } else if ultimate(game) { MenuId::Read2 } else { MenuId::Read1 }
    }

    // ---- responder (10 §4.2 - §4.5) ----
    /// Every input report goes here first (01 §2.2). Returns true if the menu used it.
    pub fn responder(&mut self, game: &mut Game, ev: &Event) -> bool {
        let r = self.responder_inner(game, ev);
        game.menuactive = self.active;
        r
    }

    fn responder_inner(&mut self, game: &mut Game, ev: &Event) -> bool {
        let mut ch: i32 = -1;
        match *ev {
            Event::Joystick { buttons, x, y } => {
                if self.active {
                    if y < 0 { ch = KEY_UPARROW; } else if y > 0 { ch = KEY_DOWNARROW; }
                    if x < 0 { ch = KEY_LEFTARROW; } else if x > 0 { ch = KEY_RIGHTARROW; }
                    let pressed = |b: i32| b >= 0 && b < 31 && buttons & (1 << b) != 0;
                    let question = matches!(&self.message, Some(m) if m.needs_input);
                    if pressed(self.settings.joyb_fire) { ch = if question { b'y' as i32 } else { KEY_ENTER }; }
                    if pressed(self.settings.joyb_use) {
                        ch = if question { b'n' as i32 } else if self.save_entering { KEY_ESCAPE } else { KEY_BACKSPACE };
                    }
                }
            }
            Event::Mouse { buttons, dx, dy } => {
                if self.active && self.mousewait < self.time {
                    self.mousey += dy;
                    if self.mousey < -30 { ch = KEY_DOWNARROW; self.mousewait = self.time + 5; self.mousey = 0; }
                    else if self.mousey > 30 { ch = KEY_UPARROW; self.mousewait = self.time + 5; self.mousey = 0; }
                    self.mousex += dx;
                    if self.mousex < -30 { ch = KEY_LEFTARROW; self.mousewait = self.time + 5; self.mousex = 0; }
                    else if self.mousex > 30 { ch = KEY_RIGHTARROW; self.mousewait = self.time + 5; self.mousex = 0; }
                    if buttons & 1 != 0 { ch = KEY_ENTER; self.mousewait = self.time + 15; }
                    if buttons & 2 != 0 { ch = KEY_BACKSPACE; self.mousewait = self.time + 15; }
                }
            }
            Event::KeyDown(k) => ch = k,
            Event::KeyUp(_) => {}
        }
        if ch == -1 { return false; }

        // typing a description (10 §4.3)
        if self.save_entering {
            let s = self.save_slot;
            match ch {
                KEY_BACKSPACE => { self.savegamestrings[s].pop(); }
                KEY_ESCAPE => { self.save_entering = false; self.savegamestrings[s] = self.save_old.clone(); }
                KEY_ENTER => {
                    self.save_entering = false;
                    if !self.savegamestrings[s].is_empty() { self.do_save(s as i32); }
                }
                _ => {
                    let c = if (b'a' as i32..=b'z' as i32).contains(&ch) { ch - 32 } else { ch };
                    if (32..=95).contains(&c) && self.savegamestrings[s].len() < SAVESTRINGSIZE - 1
                        && string_width(&game.wad, &self.savegamestrings[s]) < (SAVESTRINGSIZE as i32 - 2) * 8 {
                        self.savegamestrings[s].push(c as u8 as char);
                    }
                }
            }
            return true;
        }

        // notes and questions (10 §4.5)
        if let Some(m) = &self.message {
            if m.needs_input && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE) { return false; }
            let m = self.message.take().unwrap();
            self.active = m.last_active;
            if self.message_routine(game, m.routine, ch) { return true; } // program quits
            self.active = false;
            sound(game, SFX_SWTCHX);
            return true;
        }

        if game.opts.devparm && ch == KEY_F1 {
            self.requests.push(MenuRequest::Screenshot);
            return true;
        }

        // function keys (10 §4.4)
        if !self.active {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if self.automap_active || self.chat_on { return false; }
                    self.size_display(if ch == KEY_MINUS { 0 } else { 1 });
                    sound(game, SFX_STNMOV);
                    return true;
                }
                KEY_F1 => {
                    self.start_control_panel();
                    self.current = self.first_help(game);
                    self.item_on = 0;
                    sound(game, SFX_SWTCHN);
                    return true;
                }
                KEY_F2 => { self.start_control_panel(); sound(game, SFX_SWTCHN); self.save_game(game); return true; }
                KEY_F3 => { self.start_control_panel(); sound(game, SFX_SWTCHN); self.load_game(game); return true; }
                KEY_F4 => {
                    self.start_control_panel();
                    self.current = MenuId::Sound;
                    self.item_on = 0;
                    sound(game, SFX_SWTCHN);
                    return true;
                }
                KEY_F5 => { self.change_detail(game); sound(game, SFX_SWTCHN); return true; }
                KEY_F6 => { sound(game, SFX_SWTCHN); self.quick_save(game); return true; }
                KEY_F7 => { sound(game, SFX_SWTCHN); self.end_game(game); return true; }
                KEY_F8 => { self.change_messages(game); sound(game, SFX_SWTCHN); return true; }
                KEY_F9 => { sound(game, SFX_SWTCHN); self.quick_load(game); return true; }
                KEY_F10 => { sound(game, SFX_SWTCHN); self.quit_doom(game); return true; }
                KEY_F11 => {
                    self.settings.usegamma += 1;
                    if self.settings.usegamma > 4 { self.settings.usegamma = 0; }
                    let g = self.settings.usegamma;
                    self.requests.push(MenuRequest::Message { text: game.info.text(&format!("gamma {}", g)).to_string(), priority: false });
                    self.requests.push(MenuRequest::Gamma(g));
                    return true;
                }
                _ => {}
            }
            if ch == KEY_ESCAPE {
                self.start_control_panel();
                sound(game, SFX_SWTCHN);
                return true;
            }
            return false;
        }

        // keys in a menu (10 §4.2)
        let items = self.items(self.current, game);
        let n = items.len();
        let cur = self.current as usize;
        match ch {
            KEY_DOWNARROW => {
                loop {
                    self.item_on = if self.item_on + 1 > n - 1 { 0 } else { self.item_on + 1 };
                    sound(game, SFX_PSTOP);
                    if items[self.item_on].status != -1 { break; }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    self.item_on = if self.item_on == 0 { n - 1 } else { self.item_on - 1 };
                    sound(game, SFX_PSTOP);
                    if items[self.item_on].status != -1 { break; }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if items[self.item_on].status == 2 {
                    sound(game, SFX_STNMOV);
                    self.slider(game, self.item_on, if ch == KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let st = items[self.item_on].status;
                if st > 0 {
                    self.last_on[cur] = self.item_on;
                    if st == 2 {
                        self.slider(game, self.item_on, 1);
                        sound(game, SFX_STNMOV);
                    } else {
                        self.activate(game, self.item_on);
                        sound(game, SFX_PISTOL);
                    }
                }
                true
            }
            KEY_ESCAPE => {
                self.last_on[cur] = self.item_on;
                self.clear_menus();
                sound(game, SFX_SWTCHX);
                true
            }
            KEY_BACKSPACE => {
                self.last_on[cur] = self.item_on;
                if let Some(p) = self.prev(self.current, game) {
                    self.current = p;
                    self.item_on = self.last_on[p as usize];
                    sound(game, SFX_SWTCHN);
                }
                true
            }
            _ => {
                let order = ((self.item_on + 1)..n).chain(0..=self.item_on);
                for i in order {
                    if items[i].key != 0 && items[i].key as i32 == ch {
                        self.item_on = i;
                        sound(game, SFX_PSTOP);
                        return true;
                    }
                }
                false
            }
        }
    }

    /// Effect of the answer to a note/question. Returns true if the program quits (no further sound).
    fn message_routine(&mut self, game: &mut Game, r: Routine, ch: i32) -> bool {
        let yes = ch == b'y' as i32;
        match r {
            Routine::None => {}
            Routine::Nightmare => {
                if yes {
                    self.requests.push(MenuRequest::NewGame { skill: 4, episode: self.epi + 1 });
                    self.clear_menus();
                }
            }
            Routine::EndGame => {
                if yes {
                    self.last_on[self.current as usize] = self.item_on;
                    self.clear_menus();
                    self.requests.push(MenuRequest::EndGame);
                }
            }
            Routine::Quit => {
                if yes {
                    if !game.netgame {
                        let t = ((game.gametic >> 2) & 7) as usize;
                        let s = if game.commercial() {
                            [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK][t]
                        } else {
                            [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK][t]
                        };
                        sound(game, s);
                    }
                    self.requests.push(MenuRequest::Quit { wait: !game.netgame });
                    return true;
                }
            }
            Routine::QuickSave => {
                if yes {
                    self.do_save(self.quick_save_slot);
                    sound(game, SFX_SWTCHX);
                }
            }
            Routine::QuickLoad => {
                if yes {
                    self.load_select(self.quick_save_slot);
                    sound(game, SFX_SWTCHX);
                }
            }
        }
        false
    }

    // ---- item effects (10 §4.3) ----
    fn activate(&mut self, game: &mut Game, item: usize) {
        match self.current {
            MenuId::Main => {
                let mut i = item;
                if game.commercial() && i >= 4 { i += 1; } // no "read this"
                match i {
                    0 => {
                        if game.netgame && !game.demo.playback {
                            self.start_message(game.info.text("note new game in network game").to_string(), Routine::None, false);
                        } else if game.commercial() {
                            self.setup_next_menu(MenuId::NewGame);
                        } else {
                            self.setup_next_menu(MenuId::Episode);
                        }
                    }
                    1 => self.setup_next_menu(MenuId::Options),
                    2 => self.load_game(game),
                    3 => self.save_game(game),
                    4 => { let h = self.first_help(game); self.setup_next_menu(h); }
                    _ => self.quit_doom(game),
                }
            }
            MenuId::Episode => {
                if game.edition == Edition::Shareware && item > 0 {
                    self.start_message(game.info.text("note shareware").to_string(), Routine::None, false);
                    self.setup_next_menu(MenuId::Read1);
                    return;
                }
                self.epi = item as i32;
                self.setup_next_menu(MenuId::NewGame);
            }
            MenuId::NewGame => {
                if item == 4 {
                    self.start_message(game.info.text("ask nightmare").to_string(), Routine::Nightmare, true);
                    return;
                }
                let episode = if game.commercial() { 1 } else { self.epi + 1 };
                self.requests.push(MenuRequest::NewGame { skill: item as i32, episode });
                self.clear_menus();
            }
            MenuId::Options => match item {
                0 => self.end_game(game),
                1 => self.change_messages(game),
                2 => self.change_detail(game),
                7 => self.setup_next_menu(MenuId::Sound),
                _ => {}
            },
            MenuId::Read1 => {
                if game.commercial() { self.setup_next_menu(MenuId::Main); } else { self.setup_next_menu(MenuId::Read2); }
            }
            MenuId::Read2 => self.setup_next_menu(MenuId::Main),
            MenuId::Sound => {}
            MenuId::Load => {
                self.load_select(item as i32);
            }
            MenuId::Save => {
                // start typing a description
                self.save_entering = true;
                self.save_slot = item;
                self.save_old = self.savegamestrings[item].clone();
                if self.savegamestrings[item] == EMPTYSTRING { self.savegamestrings[item].clear(); }
            }
        }
    }

    fn slider(&mut self, _game: &mut Game, item: usize, dir: i32) {
        let s = &mut self.settings;
        match (self.current, item) {
            (MenuId::Options, 3) => self.size_display(dir),
            (MenuId::Options, 5) => {
                if dir == 0 { if s.mouse_sensitivity > 0 { s.mouse_sensitivity -= 1; } } else if s.mouse_sensitivity < 9 { s.mouse_sensitivity += 1; }
                self.requests.push(MenuRequest::MouseSensitivity(s.mouse_sensitivity));
            }
            (MenuId::Sound, 0) => {
                if dir == 0 { if s.sfx_volume > 0 { s.sfx_volume -= 1; } } else if s.sfx_volume < 15 { s.sfx_volume += 1; }
                self.requests.push(MenuRequest::SfxVolume(s.sfx_volume));
            }
            (MenuId::Sound, 2) => {
                if dir == 0 { if s.music_volume > 0 { s.music_volume -= 1; } } else if s.music_volume < 15 { s.music_volume += 1; }
                self.requests.push(MenuRequest::MusicVolume(s.music_volume));
            }
            _ => {}
        }
    }

    fn size_display(&mut self, dir: i32) {
        let s = &mut self.settings;
        let size = s.screenblocks - 3;
        if dir == 0 { if size > 0 { s.screenblocks -= 1; } } else if size < 8 { s.screenblocks += 1; }
        self.requests.push(MenuRequest::ChangeViewSize(s.screenblocks));
    }

    fn change_detail(&mut self, game: &Game) {
        self.settings.detail = 1 - self.settings.detail;
        self.requests.push(MenuRequest::ChangeDetail(self.settings.detail));
        let t = if self.settings.detail == 0 { "high detail" } else { "low detail" };
        self.requests.push(MenuRequest::Message { text: game.info.text(t).to_string(), priority: false });
    }

    fn change_messages(&mut self, game: &Game) {
        self.settings.show_messages = !self.settings.show_messages;
        self.requests.push(MenuRequest::ShowMessages(self.settings.show_messages));
        let t = if self.settings.show_messages { "messages on" } else { "messages off" };
        self.requests.push(MenuRequest::Message { text: game.info.text(t).to_string(), priority: true });
    }

    fn end_game(&mut self, game: &mut Game) {
        if !game.usergame { sound(game, SFX_OOF); return; }
        if game.netgame {
            self.start_message(game.info.text("note end network game").to_string(), Routine::None, false);
            return;
        }
        self.start_message(game.info.text("ask end game").to_string(), Routine::EndGame, true);
    }

    fn quit_doom(&mut self, game: &Game) {
        let k = game.gametic.rem_euclid(8);
        let key = if game.commercial() { format!("quit Doom II {}", k) } else { format!("quit Doom I {}", k) };
        let text = format!("{}\n\n{}", game.info.text(&key), game.info.text("quit ending"));
        self.start_message(text, Routine::Quit, true);
    }

    fn read_save_strings(&mut self, game: &Game) {
        for i in 0..6 {
            let path = format!("{}/doomsav{}.dsg", game.save_dir, i);
            match std::fs::read(&path) {
                Err(_) => { self.savegamestrings[i] = EMPTYSTRING.to_string(); self.load_ok[i] = false; }
                Ok(d) => {
                    let b = &d[..d.len().min(SAVESTRINGSIZE)];
                    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
                    self.savegamestrings[i] = b[..end].iter().map(|&c| c as char).collect();
                    self.load_ok[i] = d.len() >= SAVESTRINGSIZE;
                }
            }
        }
    }

    fn load_game(&mut self, game: &Game) {
        if game.netgame {
            self.start_message(game.info.text("note load in network game").to_string(), Routine::None, false);
            return;
        }
        self.setup_next_menu(MenuId::Load);
        self.read_save_strings(game);
    }
    fn load_select(&mut self, slot: i32) {
        self.requests.push(MenuRequest::LoadGame(slot));
        self.clear_menus();
    }
    fn save_game(&mut self, game: &Game) {
        if !game.usergame {
            self.start_message(game.info.text("note save without game").to_string(), Routine::None, false);
            return;
        }
        if game.gamestate != GameState::Level { return; }
        self.setup_next_menu(MenuId::Save);
        self.read_save_strings(game);
    }
    fn do_save(&mut self, slot: i32) {
        self.requests.push(MenuRequest::SaveGame(slot, self.savegamestrings[slot as usize].clone()));
        self.clear_menus();
        if self.quick_save_slot == -2 { self.quick_save_slot = slot; }
    }
    fn quick_save(&mut self, game: &mut Game) {
        if !game.usergame { sound(game, SFX_OOF); return; }
        if game.gamestate != GameState::Level { return; }
        if self.quick_save_slot < 0 {
            self.start_control_panel();
            self.read_save_strings(game);
            self.setup_next_menu(MenuId::Save);
            self.quick_save_slot = -2;
            return;
        }
        let t = game.info.text("ask quicksave").replacen("%s", &self.savegamestrings[self.quick_save_slot as usize], 1);
        self.start_message(t, Routine::QuickSave, true);
    }
    fn quick_load(&mut self, game: &Game) {
        if game.netgame {
            self.start_message(game.info.text("note quickload in network game").to_string(), Routine::None, false);
            return;
        }
        if self.quick_save_slot < 0 {
            self.start_message(game.info.text("note no quicksave slot").to_string(), Routine::None, false);
            return;
        }
        let t = game.info.text("ask quickload").replacen("%s", &self.savegamestrings[self.quick_save_slot as usize], 1);
        self.start_message(t, Routine::QuickLoad, true);
    }

    // ---- drawing (10 §4.1, §4.5) ----
    /// Draw the menu or the note/question on top of the picture (10 §0.4 step 8).
    pub fn drawer(&mut self, game: &Game, video: &mut Video) {
        let wad = game.wad.clone();
        let wad = &*wad;
        let scr = &mut video.screens[0][..];
        if let Some(m) = &self.message {
            let fh = gfx2::font_height(wad);
            let lines: Vec<&str> = m.text.split('\n').collect();
            let mut y = 100 - (lines.len() as i32 * fh) / 2;
            // the original stops at the end of the text: a final empty line draws nothing
            for l in lines {
                let x = 160 - string_width(wad, l) / 2;
                write_text(scr, wad, x, y, l, 12, None);
                y += fh;
            }
            return;
        }
        if !self.active { return; }
        let (mx, my) = self.pos(self.current, game);
        // titles and what belongs to the menu as a whole
        match self.current {
            MenuId::Main => draw(scr, wad, 94, 2, "M_DOOM"),
            MenuId::Episode => draw(scr, wad, 54, 38, "M_EPISOD"),
            MenuId::NewGame => { draw(scr, wad, 96, 14, "M_NEWG"); draw(scr, wad, 54, 38, "M_SKILL"); }
            MenuId::Options => {
                draw(scr, wad, 108, 15, "M_OPTTTL");
                draw(scr, wad, mx + 175, my + 16 * 2, if self.settings.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                draw(scr, wad, mx + 120, my + 16, if self.settings.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                thermo(scr, wad, mx, my + 16 * 4, 9, self.settings.screenblocks - 3);
                thermo(scr, wad, mx, my + 16 * 6, 10, self.settings.mouse_sensitivity);
            }
            MenuId::Sound => {
                draw(scr, wad, 60, 38, "M_SVOL");
                thermo(scr, wad, mx, my + 16, 16, self.settings.sfx_volume);
                thermo(scr, wad, mx, my + 16 * 3, 16, self.settings.music_volume);
            }
            MenuId::Read1 => draw(scr, wad, 0, 0, if game.commercial() { "HELP" } else { "HELP2" }),
            MenuId::Read2 => draw(scr, wad, 0, 0, "HELP1"),
            MenuId::Load | MenuId::Save => {
                draw(scr, wad, 72, 28, if self.current == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = my + 16 * i as i32;
                    draw(scr, wad, mx - 8, y + 7, "M_LSLEFT");
                    for k in 0..24 { draw(scr, wad, mx + 8 * k, y + 7, "M_LSCNTR"); }
                    draw(scr, wad, mx + 8 * 24, y + 7, "M_LSRGHT");
                    write_text(scr, wad, mx, y, &self.savegamestrings[i], 12, None);
                }
                if self.current == MenuId::Save && self.save_entering {
                    let w = string_width(wad, &self.savegamestrings[self.save_slot]);
                    write_text(scr, wad, mx + w, my + 16 * self.save_slot as i32, "_", 12, None);
                }
            }
        }
        // items, then the skull
        for (i, item) in self.items(self.current, game).iter().enumerate() {
            if item.name.is_empty() { continue; }
            if let Some(p) = lump_opt(wad, item.name) { crate::video::draw_patch(scr, mx, my + 16 * i as i32, p); }
        }
        let skull = if self.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        draw(scr, wad, mx - 32, my - 5 + self.item_on as i32 * 16, skull);
    }
}

/// Slider (10 §4.1).
fn thermo(scr: &mut [u8], wad: &crate::wad::Wad, x: i32, y: i32, n: i32, v: i32) {
    draw(scr, wad, x, y, "M_THERML");
    for k in 0..n { draw(scr, wad, x + 8 + 8 * k, y, "M_THERMM"); }
    draw(scr, wad, x + 8 + 8 * n, y, "M_THERMR");
    draw(scr, wad, x + 8 + 8 * v, y, "M_THERMO");
}
