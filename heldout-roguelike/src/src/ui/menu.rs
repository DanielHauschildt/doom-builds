//! Menus, notes, questions and help pages (chapter 10 §4), with the roguelike seed prompt
//! (VARIANT §1.1) and the "no saving during a run" note (VARIANT §7).
//!
//! The menu never starts or changes games itself: it changes the settings it is given and emits
//! `MenuAction`s, which the integrator carries out (`Menu::take_actions`) right after each call.
use super::{font, GameId, Mission, UiHost};
use crate::info::{GameMode, Info, Version};
use crate::input::*;
use crate::wad::Wad;

/// Settings that the menu shows and changes directly (chapter 01 §8.2).
#[derive(Clone, Copy, Debug)]
pub struct MenuSettings {
    pub show_messages: bool,
    /// 0 high, 1 low
    pub detail: i32,
    /// 3 to 11
    pub screenblocks: i32,
    /// 0 to 9
    pub mouse_sensitivity: i32,
    /// 0 to 15
    pub sfx_volume: i32,
    /// 0 to 15
    pub music_volume: i32,
    /// 0 to 4
    pub gamma: i32,
}
impl Default for MenuSettings {
    fn default() -> Self {
        MenuSettings { show_messages: true, detail: 0, screenblocks: 9, mouse_sensitivity: 5, sfx_volume: 8, music_volume: 8, gamma: 0 }
    }
}

/// One saved-game slot as read when the load or save menu opens (chapter 10 §4.3 "Descriptions").
#[derive(Clone, Debug, Default)]
pub struct SaveSlot {
    /// None: no file (shown as the text `empty slot`). Otherwise the first 24 bytes up to a 0.
    pub description: Option<String>,
    /// The file exists and has at least 24 bytes.
    pub loadable: bool,
}

/// What the menu must know about the program. Built by the integrator for each call.
pub struct MenuCtx<'a> {
    pub game: GameId,
    pub wad: &'a Wad,
    pub info: &'a Info,
    /// Game clock (chapter 00 §4): chooses the quit message and sound.
    pub gametic: i32,
    /// Real time in tics (I_GetTime) for the mouse waits of §4.2.
    pub time: i32,
    /// A level is shown (phase level).
    pub in_level: bool,
    /// A game of one's own runs (started by menu, command line, cheat or loading; not title loop or playback).
    pub usergame: bool,
    pub netgame: bool,
    pub demoplayback: bool,
    pub automap_open: bool,
    pub chat_open: bool,
    /// VARIANT §7 applies (not deathmatch, not a version-109 playback): saving and loading are off.
    pub roguelike: bool,
    /// The seed the seed prompt starts with (VARIANT §1).
    pub suggested_seed: u32,
    /// Joystick button numbers of `joyb_fire` and `joyb_use` (−1 none).
    pub joyb_fire: i32,
    pub joyb_use: i32,
    /// Reads the six saved-game slots (called when the load or save menu opens).
    pub read_slots: &'a dyn Fn() -> [SaveSlot; 6],
}

/// Effects for the integrator, in the order they happened.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuAction {
    /// A new game becomes the pending change (chapter 01 §4.3), with the run seed (VARIANT §1.1).
    /// `episode` is 1 in Doom II; map 1.
    NewGame { skill: i32, episode: i32, seed: u32 },
    /// Yes to "end game": go to the title loop (step 1).
    EndGame,
    /// Quit the program after `delay_ms` (1500 after the quit sound, 0 in a network game).
    Quit { delay_ms: u32 },
    /// The local player gets this message. `priority`: §2.2 (use `Hud::post_priority`).
    Message { text: String, priority: bool },
    /// The view size or detail was set (R_SetViewSize with the current settings): §0.5 border rules.
    SetViewSize,
    SfxVolume(i32),
    MusicVolume(i32),
    /// A gamma level was chosen: show palette 0 with it (chapter 10 §1.5), without changing the
    /// status bar's remembered palette number.
    Gamma(i32),
    /// Load the slot (chapter 12) — only outside the roguelike rules.
    LoadGame(usize),
    /// Save into the slot with this description (chapter 12) — only outside the roguelike rules.
    SaveGame { slot: usize, description: String },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MenuId {
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Load,
    Save,
    Help(usize),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Routine {
    NewGame,
    Options,
    LoadMenu,
    SaveMenu,
    ReadThis,
    Quit,
    Episode,
    Skill,
    EndGame,
    Messages,
    Detail,
    ScreenSize,
    MouseSens,
    SoundMenu,
    SfxVol,
    MusicVol,
    LoadSlot,
    SaveSlot,
    HelpNext,
}

#[derive(Clone, Copy)]
struct Item {
    /// -1 empty, 0 can't be chosen, 1 normal, 2 slider
    status: i32,
    name: &'static str,
    routine: Option<Routine>,
    key: i32,
}
const fn it(status: i32, name: &'static str, routine: Routine, key: u8) -> Item {
    Item { status, name, routine: Some(routine), key: key as i32 }
}
const EMPTY: Item = Item { status: -1, name: "", routine: None, key: 0 };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum QRoutine {
    None,
    Nightmare,
    EndGame,
    Quit,
    QuickSave,
    QuickLoad,
}

struct Message {
    text: String,
    needs_input: bool,
    routine: QRoutine,
}

const LINEHEIGHT: i32 = 16;
const SKULLXOFF: i32 = -32;

pub struct Menu {
    active: bool,
    current: MenuId,
    item_on: usize,
    last_on: [usize; 8],
    message: Option<Message>,
    /// seed prompt digits, Some while it is open
    seed_prompt: Option<String>,
    episode: i32,
    pending_skill: i32,
    which_skull: usize,
    skull_counter: i32,
    // save strings
    slots: [SaveSlot; 6],
    save_strings: [String; 6],
    save_string_enter: bool,
    save_slot: usize,
    save_old: String,
    /// None: not remembered, Some(-2): the next menu save is remembered
    quicksave_slot: i32,
    // mouse
    mousewait: i32,
    mousex: i32,
    mousey: i32,
    lastx: i32,
    lasty: i32,
    in_help: bool,
    actions: Vec<MenuAction>,
}

fn menu_index(m: MenuId) -> usize {
    match m {
        MenuId::Main => 0,
        MenuId::Episode => 1,
        MenuId::Skill => 2,
        MenuId::Options => 3,
        MenuId::Sound => 4,
        MenuId::Load => 5,
        MenuId::Save => 6,
        MenuId::Help(_) => 7,
    }
}

/// Help pages of a version: (graphic, skull x, skull y), and whether Backspace works (chapter 10 §4.6).
fn help_pages(game: &GameId) -> (Vec<(&'static str, i32, i32)>, bool) {
    if game.version == Version::Final || game.version == Version::Final2 || game.mission == Mission::Plutonia || game.mission == Mission::Tnt {
        (vec![("HELP", 298, 170)], false)
    } else if game.mode == GameMode::Commercial {
        (vec![("HELP", 298, 160)], true)
    } else if game.ultimate_or_later() {
        (vec![("HELP1", 298, 170)], false)
    } else {
        (vec![("HELP2", 248, 180), ("HELP1", 298, 170)], true)
    }
}

impl Menu {
    pub fn new() -> Menu {
        let mut last_on = [0usize; 8];
        last_on[menu_index(MenuId::Skill)] = 2;
        Menu {
            active: false,
            current: MenuId::Main,
            item_on: 0,
            last_on,
            message: None,
            seed_prompt: None,
            episode: 1,
            pending_skill: 2,
            which_skull: 0,
            skull_counter: 10,
            slots: Default::default(),
            save_strings: Default::default(),
            save_string_enter: false,
            save_slot: 0,
            save_old: String::new(),
            quicksave_slot: -1,
            mousewait: 0,
            mousex: 0,
            mousey: 0,
            lastx: 0,
            lasty: 0,
            in_help: false,
            actions: Vec::new(),
        }
    }

    /// The menu, a note, a question or the seed prompt is open (halts a single-player game).
    pub fn is_active(&self) -> bool {
        self.active
    }
    /// A note or question is shown.
    pub fn message_open(&self) -> bool {
        self.message.is_some()
    }
    /// A help page is drawn (for the status bar's complete drawing, §1.2). True after a drawer call
    /// that drew a help page, until the next drawer call.
    pub fn in_help_screen(&self) -> bool {
        self.in_help
    }
    /// Effects since the last call.
    pub fn take_actions(&mut self) -> Vec<MenuAction> {
        std::mem::take(&mut self.actions)
    }

    /// The skull animation: once per time step (chapter 01 §3.5), not during a screen melt.
    pub fn ticker(&mut self) {
        self.skull_counter -= 1;
        if self.skull_counter <= 0 {
            self.which_skull ^= 1;
            self.skull_counter = 8;
        }
    }

    /// M_StartControlPanel: opens the main menu with its stored item; nothing if already open.
    /// Used by the title loop (chapter 01 §2.2 step 3).
    pub fn open(&mut self) {
        if self.active {
            return;
        }
        self.active = true;
        self.current = MenuId::Main;
        self.item_on = self.last_on[0];
    }

    /// Closes everything (M_ClearMenus).
    pub fn close(&mut self) {
        self.active = false;
    }

    fn items(&self, ctx_game: &GameId, m: MenuId) -> Vec<Item> {
        match m {
            MenuId::Main => {
                let mut v = vec![
                    it(1, "M_NGAME", Routine::NewGame, b'n'),
                    it(1, "M_OPTION", Routine::Options, b'o'),
                    it(1, "M_LOADG", Routine::LoadMenu, b'l'),
                    it(1, "M_SAVEG", Routine::SaveMenu, b's'),
                    it(1, "M_RDTHIS", Routine::ReadThis, b'r'),
                    it(1, "M_QUITG", Routine::Quit, b'q'),
                ];
                if ctx_game.commercial() {
                    v.remove(4);
                }
                v
            }
            MenuId::Episode => {
                let mut v = vec![
                    it(1, "M_EPI1", Routine::Episode, b'k'),
                    it(1, "M_EPI2", Routine::Episode, b't'),
                    it(1, "M_EPI3", Routine::Episode, b'i'),
                ];
                if ctx_game.ultimate_or_later() {
                    v.push(it(1, "M_EPI4", Routine::Episode, b't'));
                }
                v
            }
            MenuId::Skill => vec![
                it(1, "M_JKILL", Routine::Skill, b'i'),
                it(1, "M_ROUGH", Routine::Skill, b'h'),
                it(1, "M_HURT", Routine::Skill, b'h'),
                it(1, "M_ULTRA", Routine::Skill, b'u'),
                it(1, "M_NMARE", Routine::Skill, b'n'),
            ],
            MenuId::Options => vec![
                it(1, "M_ENDGAM", Routine::EndGame, b'e'),
                it(1, "M_MESSG", Routine::Messages, b'm'),
                it(1, "M_DETAIL", Routine::Detail, b'g'),
                it(2, "M_SCRNSZ", Routine::ScreenSize, b's'),
                EMPTY,
                it(2, "M_MSENS", Routine::MouseSens, b'm'),
                EMPTY,
                it(1, "M_SVOL", Routine::SoundMenu, b's'),
            ],
            MenuId::Sound => vec![it(2, "M_SFXVOL", Routine::SfxVol, b's'), EMPTY, it(2, "M_MUSVOL", Routine::MusicVol, b'm'), EMPTY],
            MenuId::Load => (0..6)
                .map(|i| Item { status: if self.slots[i].loadable { 1 } else { 0 }, name: "", routine: Some(Routine::LoadSlot), key: b'1' as i32 + i as i32 })
                .collect(),
            MenuId::Save => (0..6).map(|i| Item { status: 1, name: "", routine: Some(Routine::SaveSlot), key: b'1' as i32 + i as i32 }).collect(),
            MenuId::Help(_) => vec![it(1, "", Routine::HelpNext, 0)],
        }
    }

    fn menu_pos(&self, game: &GameId, m: MenuId) -> (i32, i32) {
        match m {
            MenuId::Main => (97, if game.commercial() { 72 } else { 64 }),
            MenuId::Episode | MenuId::Skill => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::Sound => (80, 64),
            MenuId::Load | MenuId::Save => (80, 54),
            MenuId::Help(p) => {
                let (pages, _) = help_pages(game);
                let (_, sx, sy) = pages[p.min(pages.len() - 1)];
                (sx - SKULLXOFF, sy + 5)
            }
        }
    }

    fn prev_menu(&self, game: &GameId, m: MenuId) -> Option<MenuId> {
        match m {
            MenuId::Main => None,
            MenuId::Episode => Some(MenuId::Main),
            MenuId::Skill => Some(if game.commercial() { MenuId::Main } else { MenuId::Episode }),
            MenuId::Options => Some(MenuId::Main),
            MenuId::Sound => Some(MenuId::Options),
            MenuId::Load | MenuId::Save => Some(MenuId::Main),
            MenuId::Help(p) => {
                let (_, back) = help_pages(game);
                if !back {
                    None
                } else if p == 0 {
                    Some(MenuId::Main)
                } else {
                    Some(MenuId::Help(p - 1))
                }
            }
        }
    }

    fn setup_next_menu(&mut self, m: MenuId) {
        self.current = m;
        self.item_on = self.last_on[menu_index(m)];
    }

    fn start_message(&mut self, text: String, routine: QRoutine, needs_input: bool) {
        self.message = Some(Message { text, needs_input, routine });
        self.active = true;
    }

    fn note(&mut self, ctx: &MenuCtx, key: &str) {
        self.start_message(ctx.info.text(key).to_string(), QRoutine::None, false);
    }

    fn run_note(&mut self) {
        self.start_message("you can't save or load during a run!\n\npress a key.".to_string(), QRoutine::None, false);
    }

    fn read_save_strings(&mut self, ctx: &MenuCtx) {
        self.slots = (ctx.read_slots)();
        for i in 0..6 {
            self.save_strings[i] = match &self.slots[i].description {
                Some(d) => d.clone(),
                None => "empty slot".to_string(),
            };
        }
    }

    // ------------------------------------------------------------ item effects

    fn item_load(&mut self, ctx: &MenuCtx) {
        if ctx.roguelike {
            self.run_note();
            return;
        }
        if ctx.netgame {
            self.note(ctx, "note load in network game");
            return;
        }
        self.setup_next_menu(MenuId::Load);
        self.read_save_strings(ctx);
    }

    fn item_save(&mut self, ctx: &MenuCtx) {
        if ctx.roguelike {
            self.run_note();
            return;
        }
        if !ctx.usergame {
            self.note(ctx, "note save without game");
            return;
        }
        if !ctx.in_level {
            return;
        }
        self.setup_next_menu(MenuId::Save);
        self.read_save_strings(ctx);
    }

    fn quick_save(&mut self, ctx: &MenuCtx, host: &mut dyn UiHost) {
        if ctx.roguelike {
            self.run_note();
            return;
        }
        if !ctx.usergame {
            host.start_sound(super::sfx("oof"));
            return;
        }
        if !ctx.in_level {
            return;
        }
        if self.quicksave_slot < 0 {
            self.open();
            self.read_save_strings(ctx);
            self.setup_next_menu(MenuId::Save);
            self.quicksave_slot = -2;
            return;
        }
        let t = ctx.info.text("ask quicksave").replacen("%s", &self.save_strings[self.quicksave_slot as usize], 1);
        self.start_message(t, QRoutine::QuickSave, true);
    }

    fn quick_load(&mut self, ctx: &MenuCtx) {
        if ctx.roguelike {
            self.run_note();
            return;
        }
        if ctx.netgame {
            self.note(ctx, "note quickload in network game");
            return;
        }
        if self.quicksave_slot < 0 {
            self.note(ctx, "note no quicksave slot");
            return;
        }
        let t = ctx.info.text("ask quickload").replacen("%s", &self.save_strings[self.quicksave_slot as usize], 1);
        self.start_message(t, QRoutine::QuickLoad, true);
    }

    fn end_game(&mut self, ctx: &MenuCtx, host: &mut dyn UiHost) {
        if !ctx.usergame {
            host.start_sound(super::sfx("oof"));
            return;
        }
        if ctx.netgame {
            self.note(ctx, "note end network game");
            return;
        }
        self.start_message(ctx.info.text("ask end game").to_string(), QRoutine::EndGame, true);
    }

    fn quit(&mut self, ctx: &MenuCtx) {
        let base = if ctx.game.commercial() { "quit Doom II " } else { "quit Doom I " };
        let n = ctx.gametic.rem_euclid(8);
        let t = format!("{}\n\n{}", ctx.info.text(&format!("{}{}", base, n)), ctx.info.text("quit ending"));
        self.start_message(t, QRoutine::Quit, true);
    }

    fn change_messages(&mut self, ctx: &MenuCtx, s: &mut MenuSettings) {
        s.show_messages = !s.show_messages;
        let key = if s.show_messages { "messages on" } else { "messages off" };
        self.actions.push(MenuAction::Message { text: ctx.info.text(key).to_string(), priority: true });
    }

    fn change_detail(&mut self, ctx: &MenuCtx, s: &mut MenuSettings) {
        s.detail = 1 - s.detail;
        self.actions.push(MenuAction::SetViewSize);
        let key = if s.detail == 0 { "high detail" } else { "low detail" };
        self.actions.push(MenuAction::Message { text: ctx.info.text(key).to_string(), priority: false });
    }

    fn size_display(&mut self, s: &mut MenuSettings, more: bool) {
        let size = s.screenblocks - 3;
        if !more && size > 0 {
            s.screenblocks -= 1;
        }
        if more && size < 8 {
            s.screenblocks += 1;
        }
        self.actions.push(MenuAction::SetViewSize);
    }

    fn do_routine(&mut self, r: Routine, choice: usize, ctx: &MenuCtx, s: &mut MenuSettings, host: &mut dyn UiHost) {
        match r {
            Routine::NewGame => {
                if ctx.netgame && !ctx.demoplayback {
                    self.note(ctx, "note new game in network game");
                    return;
                }
                if ctx.game.commercial() {
                    self.setup_next_menu(MenuId::Skill);
                } else {
                    self.setup_next_menu(MenuId::Episode);
                }
            }
            Routine::Options => self.setup_next_menu(MenuId::Options),
            Routine::LoadMenu => self.item_load(ctx),
            Routine::SaveMenu => self.item_save(ctx),
            Routine::ReadThis => self.setup_next_menu(MenuId::Help(0)),
            Routine::Quit => self.quit(ctx),
            Routine::Episode => {
                if ctx.game.mode == GameMode::Shareware && choice != 0 {
                    self.note(ctx, "note shareware");
                    self.setup_next_menu(MenuId::Help(0));
                    return;
                }
                self.episode = choice as i32 + 1;
                self.setup_next_menu(MenuId::Skill);
            }
            Routine::Skill => {
                if choice == 4 {
                    self.pending_skill = 4;
                    self.start_message(ctx.info.text("ask nightmare").to_string(), QRoutine::Nightmare, true);
                    return;
                }
                self.pending_skill = choice as i32;
                self.open_seed_prompt(ctx);
            }
            Routine::EndGame => self.end_game(ctx, host),
            Routine::Messages => self.change_messages(ctx, s),
            Routine::Detail => self.change_detail(ctx, s),
            Routine::ScreenSize => self.size_display(s, choice == 1),
            Routine::MouseSens => {
                if choice == 0 && s.mouse_sensitivity > 0 {
                    s.mouse_sensitivity -= 1;
                } else if choice == 1 && s.mouse_sensitivity < 9 {
                    s.mouse_sensitivity += 1;
                }
            }
            Routine::SoundMenu => self.setup_next_menu(MenuId::Sound),
            Routine::SfxVol => {
                if choice == 0 && s.sfx_volume > 0 {
                    s.sfx_volume -= 1;
                } else if choice == 1 && s.sfx_volume < 15 {
                    s.sfx_volume += 1;
                }
                self.actions.push(MenuAction::SfxVolume(s.sfx_volume));
            }
            Routine::MusicVol => {
                if choice == 0 && s.music_volume > 0 {
                    s.music_volume -= 1;
                } else if choice == 1 && s.music_volume < 15 {
                    s.music_volume += 1;
                }
                self.actions.push(MenuAction::MusicVolume(s.music_volume));
            }
            Routine::LoadSlot => {
                self.actions.push(MenuAction::LoadGame(choice));
                self.close();
            }
            Routine::SaveSlot => {
                self.save_string_enter = true;
                self.save_slot = choice;
                self.save_old = self.save_strings[choice].clone();
                if self.save_strings[choice] == "empty slot" {
                    self.save_strings[choice].clear();
                }
            }
            Routine::HelpNext => {
                let (pages, _) = help_pages(&ctx.game);
                match self.current {
                    MenuId::Help(p) if p + 1 < pages.len() => self.setup_next_menu(MenuId::Help(p + 1)),
                    _ => self.setup_next_menu(MenuId::Main),
                }
            }
        }
    }

    fn open_seed_prompt(&mut self, ctx: &MenuCtx) {
        self.active = true;
        self.seed_prompt = Some(format!("{}", ctx.suggested_seed));
    }

    fn do_save(&mut self, slot: usize) {
        self.actions.push(MenuAction::SaveGame { slot, description: self.save_strings[slot].clone() });
        self.close();
        if self.quicksave_slot == -2 {
            self.quicksave_slot = slot as i32;
        }
    }

    // ------------------------------------------------------------ input

    /// Translates a report into a key of the menu (§4.2 mouse and joystick rules). None: the
    /// report doesn't count (it is passed on).
    fn translate(&mut self, ev: &Event, ctx: &MenuCtx) -> Option<i32> {
        match *ev {
            Event::KeyDown(k) => Some(k),
            Event::KeyUp(_) => None,
            Event::Mouse { buttons, dx, dy } => {
                if !self.active || self.mousewait >= ctx.time {
                    return None;
                }
                let mut ch = None;
                self.mousey += dy;
                if self.mousey < self.lasty - 30 {
                    ch = Some(KEY_DOWNARROW);
                    self.mousewait = ctx.time + 5;
                    self.lasty -= 30;
                    self.mousey = self.lasty;
                } else if self.mousey > self.lasty + 30 {
                    ch = Some(KEY_UPARROW);
                    self.mousewait = ctx.time + 5;
                    self.lasty += 30;
                    self.mousey = self.lasty;
                }
                self.mousex += dx;
                if self.mousex < self.lastx - 30 {
                    ch = Some(KEY_LEFTARROW);
                    self.mousewait = ctx.time + 5;
                    self.lastx -= 30;
                    self.mousex = self.lastx;
                } else if self.mousex > self.lastx + 30 {
                    ch = Some(KEY_RIGHTARROW);
                    self.mousewait = ctx.time + 5;
                    self.lastx += 30;
                    self.mousex = self.lastx;
                }
                let seed = self.seed_prompt.is_some();
                if buttons & 1 != 0 {
                    ch = Some(KEY_ENTER);
                    self.mousewait = ctx.time + 15;
                }
                if buttons & 2 != 0 {
                    ch = Some(if seed { KEY_ESCAPE } else { KEY_BACKSPACE });
                    self.mousewait = ctx.time + 15;
                }
                ch
            }
            Event::Joystick { buttons, x, y } => {
                if !self.active {
                    return None;
                }
                let mut ch = None;
                if y < 0 {
                    ch = Some(KEY_UPARROW);
                } else if y > 0 {
                    ch = Some(KEY_DOWNARROW);
                }
                if x < 0 {
                    ch = Some(KEY_LEFTARROW);
                } else if x > 0 {
                    ch = Some(KEY_RIGHTARROW);
                }
                let question = self.message.as_ref().map(|m| m.needs_input).unwrap_or(false);
                let pressed = |b: i32| b >= 0 && b < 31 && buttons & (1 << b) != 0;
                if pressed(ctx.joyb_fire) {
                    ch = Some(if question { b'y' as i32 } else { KEY_ENTER });
                }
                if pressed(ctx.joyb_use) {
                    ch = Some(if question {
                        b'n' as i32
                    } else if self.save_string_enter || self.seed_prompt.is_some() {
                        KEY_ESCAPE
                    } else {
                        KEY_BACKSPACE
                    });
                }
                ch
            }
        }
    }

    /// Offers a report to the menu (first in chapter 01 §2.2, in every phase). Returns true if it
    /// was used up. Afterwards take the actions with `take_actions`.
    pub fn responder(&mut self, ev: &Event, ctx: &MenuCtx, s: &mut MenuSettings, host: &mut dyn UiHost) -> bool {
        let Some(ch) = self.translate(ev, ctx) else { return false };

        // the seed prompt (VARIANT §1.1): every key is used up
        if let Some(digits) = self.seed_prompt.as_mut() {
            if (b'0' as i32..=b'9' as i32).contains(&ch) {
                if digits == "0" {
                    digits.clear();
                }
                if digits.len() < 9 {
                    digits.push(ch as u8 as char);
                }
                host.start_sound(super::sfx("pstop"));
            } else if ch == KEY_BACKSPACE {
                digits.pop();
                host.start_sound(super::sfx("pstop"));
            } else if ch == KEY_ENTER {
                let seed: u32 = if digits.is_empty() { 0 } else { digits.parse().unwrap_or(0) };
                self.seed_prompt = None;
                self.close();
                self.actions.push(MenuAction::NewGame { skill: self.pending_skill, episode: if ctx.game.commercial() { 1 } else { self.episode }, seed });
                host.start_sound(super::sfx("pistol"));
            } else if ch == KEY_ESCAPE {
                self.seed_prompt = None;
                self.close();
                host.start_sound(super::sfx("swtchx"));
            }
            return true;
        }

        // typing a description
        if self.save_string_enter {
            let slot = self.save_slot;
            match ch {
                KEY_BACKSPACE => {
                    self.save_strings[slot].pop();
                }
                KEY_ESCAPE => {
                    self.save_string_enter = false;
                    self.save_strings[slot] = self.save_old.clone();
                }
                KEY_ENTER => {
                    self.save_string_enter = false;
                    if !self.save_strings[slot].is_empty() {
                        self.do_save(slot);
                    }
                }
                _ => {
                    let c = if (0..128).contains(&ch) { (ch as u8).to_ascii_uppercase() } else { 0 };
                    let in_font = c == b' ' || (c >= font::FONTSTART && c <= font::FONTEND);
                    if in_font && self.save_strings[slot].len() < 23 && font::text_width(ctx.wad, &self.save_strings[slot]) < 176 {
                        self.save_strings[slot].push(c as char);
                    }
                }
            }
            return true;
        }

        // notes and questions
        if let Some(m) = &self.message {
            if m.needs_input && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE) {
                return false;
            }
            let routine = m.routine;
            self.message = None;
            let yes = ch == b'y' as i32;
            let mut seed_prompt = false;
            match routine {
                QRoutine::None => {}
                QRoutine::Nightmare => {
                    if yes {
                        seed_prompt = true;
                    }
                }
                QRoutine::EndGame => {
                    if yes {
                        self.last_on[menu_index(self.current)] = self.item_on;
                        self.close();
                        self.actions.push(MenuAction::EndGame);
                    }
                }
                QRoutine::Quit => {
                    if yes {
                        self.close();
                        if ctx.netgame {
                            self.actions.push(MenuAction::Quit { delay_ms: 0 });
                        } else {
                            let tbl: [&str; 8] = if ctx.game.commercial() {
                                ["vilact", "getpow", "boscub", "slop", "skeswg", "kntdth", "bspact", "sgtatk"]
                            } else {
                                ["pldeth", "dmpain", "popain", "slop", "telept", "posit1", "posit3", "sgtatk"]
                            };
                            host.start_sound(super::sfx(tbl[((ctx.gametic >> 2) & 7) as usize]));
                            self.actions.push(MenuAction::Quit { delay_ms: 1500 });
                        }
                        return true;
                    }
                }
                QRoutine::QuickSave => {
                    if yes {
                        self.do_save(self.quicksave_slot as usize);
                        host.start_sound(super::sfx("swtchx"));
                    }
                }
                QRoutine::QuickLoad => {
                    if yes {
                        self.actions.push(MenuAction::LoadGame(self.quicksave_slot as usize));
                        self.close();
                        host.start_sound(super::sfx("swtchx"));
                    }
                }
            }
            self.close();
            if seed_prompt {
                // VARIANT §1.1: after the question for nightmare the seed prompt replaces the menu
                self.open_seed_prompt(ctx);
            }
            host.start_sound(super::sfx("swtchx"));
            return true;
        }

        // function keys
        if !self.active {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if ctx.automap_open || ctx.chat_open {
                        return false;
                    }
                    self.size_display(s, ch == KEY_EQUALS);
                    host.start_sound(super::sfx("stnmov"));
                    return true;
                }
                KEY_F1 => {
                    self.open();
                    let (pages, _) = help_pages(&ctx.game);
                    // from Ultimate on (and Doom II/Final Doom) the last page directly
                    let p = if ctx.game.ultimate_or_later() || ctx.game.commercial() { pages.len() - 1 } else { 0 };
                    self.current = MenuId::Help(p);
                    self.item_on = 0;
                    host.start_sound(super::sfx("swtchn"));
                    return true;
                }
                KEY_F2 => {
                    self.open();
                    host.start_sound(super::sfx("swtchn"));
                    self.item_save(ctx);
                    return true;
                }
                KEY_F3 => {
                    self.open();
                    host.start_sound(super::sfx("swtchn"));
                    self.item_load(ctx);
                    return true;
                }
                KEY_F4 => {
                    self.open();
                    self.current = MenuId::Sound;
                    self.item_on = 0;
                    host.start_sound(super::sfx("swtchn"));
                    return true;
                }
                KEY_F5 => {
                    self.change_detail(ctx, s);
                    host.start_sound(super::sfx("swtchn"));
                    return true;
                }
                KEY_F6 => {
                    host.start_sound(super::sfx("swtchn"));
                    self.quick_save(ctx, host);
                    return true;
                }
                KEY_F7 => {
                    host.start_sound(super::sfx("swtchn"));
                    self.end_game(ctx, host);
                    return true;
                }
                KEY_F8 => {
                    self.change_messages(ctx, s);
                    host.start_sound(super::sfx("swtchn"));
                    return true;
                }
                KEY_F9 => {
                    host.start_sound(super::sfx("swtchn"));
                    self.quick_load(ctx);
                    return true;
                }
                KEY_F10 => {
                    host.start_sound(super::sfx("swtchn"));
                    self.quit(ctx);
                    return true;
                }
                KEY_F11 => {
                    s.gamma += 1;
                    if s.gamma > 4 {
                        s.gamma = 0;
                    }
                    self.actions.push(MenuAction::Message { text: ctx.info.text(&format!("gamma {}", s.gamma)).to_string(), priority: false });
                    self.actions.push(MenuAction::Gamma(s.gamma));
                    return true;
                }
                KEY_ESCAPE => {
                    self.open();
                    host.start_sound(super::sfx("swtchn"));
                    return true;
                }
                _ => return false,
            }
        }

        // keys in a menu
        let items = self.items(&ctx.game, self.current);
        let n = items.len();
        let mi = menu_index(self.current);
        match ch {
            KEY_DOWNARROW => {
                loop {
                    self.item_on = if self.item_on + 1 > n - 1 { 0 } else { self.item_on + 1 };
                    host.start_sound(super::sfx("pstop"));
                    if items[self.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    self.item_on = if self.item_on == 0 { n - 1 } else { self.item_on - 1 };
                    host.start_sound(super::sfx("pstop"));
                    if items[self.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                let item = items[self.item_on];
                if let Some(r) = item.routine {
                    if item.status == 2 {
                        host.start_sound(super::sfx("stnmov"));
                        self.do_routine(r, if ch == KEY_RIGHTARROW { 1 } else { 0 }, ctx, s, host);
                    }
                }
                true
            }
            KEY_ENTER => {
                let item = items[self.item_on];
                if let Some(r) = item.routine {
                    if item.status != 0 {
                        self.last_on[mi] = self.item_on;
                        if item.status == 2 {
                            self.do_routine(r, 1, ctx, s, host);
                            host.start_sound(super::sfx("stnmov"));
                        } else {
                            self.do_routine(r, self.item_on, ctx, s, host);
                            host.start_sound(super::sfx("pistol"));
                        }
                    }
                }
                true
            }
            KEY_ESCAPE => {
                self.last_on[mi] = self.item_on;
                self.close();
                host.start_sound(super::sfx("swtchx"));
                true
            }
            KEY_BACKSPACE => {
                self.last_on[mi] = self.item_on;
                if let Some(p) = self.prev_menu(&ctx.game, self.current) {
                    self.setup_next_menu(p);
                    host.start_sound(super::sfx("swtchn"));
                }
                true
            }
            _ => {
                for i in (self.item_on + 1..n).chain(0..=self.item_on) {
                    if items[i].key != 0 && items[i].key == ch {
                        self.item_on = i;
                        host.start_sound(super::sfx("pstop"));
                        return true;
                    }
                }
                false
            }
        }
    }

    /// "Closing the window of the program acts like quit. If the question to quit is already there,
    /// it counts as yes." (§4.5)
    pub fn window_close(&mut self, ctx: &MenuCtx, s: &mut MenuSettings, host: &mut dyn UiHost) {
        if let Some(m) = &self.message {
            if m.routine == QRoutine::Quit {
                self.responder(&Event::KeyDown(b'y' as i32), ctx, s, host);
                return;
            }
        }
        self.seed_prompt = None;
        self.save_string_enter = false;
        self.message = None;
        self.open();
        self.quit(ctx);
    }

    // ------------------------------------------------------------ drawing

    /// Draws the menu or a question on top of everything (§0.4 step 8). Call every picture.
    pub fn drawer(&mut self, screen: &mut [u8], wad: &Wad, game: &GameId, s: &MenuSettings) {
        self.in_help = false;
        if let Some(d) = &self.seed_prompt {
            let text = format!("RUN SEED\n\n{}_\n\nENTER STARTS THE RUN", d);
            draw_message(screen, wad, &text);
            return;
        }
        if let Some(m) = &self.message {
            draw_message(screen, wad, &m.text);
            return;
        }
        if !self.active {
            return;
        }
        // titles and what belongs to the menu as a whole
        match self.current {
            MenuId::Main => super::draw_named(screen, wad, 94, 2, "M_DOOM"),
            MenuId::Episode => super::draw_named(screen, wad, 54, 38, "M_EPISOD"),
            MenuId::Skill => {
                super::draw_named(screen, wad, 96, 14, "M_NEWG");
                super::draw_named(screen, wad, 54, 38, "M_SKILL");
            }
            MenuId::Options => {
                super::draw_named(screen, wad, 108, 15, "M_OPTTTL");
                super::draw_named(screen, wad, 180, 53, if s.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                super::draw_named(screen, wad, 235, 69, if s.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                draw_thermo(screen, wad, 60, 101, 9, s.screenblocks - 3);
                draw_thermo(screen, wad, 60, 133, 10, s.mouse_sensitivity);
            }
            MenuId::Sound => {
                super::draw_named(screen, wad, 60, 38, "M_SVOL");
                draw_thermo(screen, wad, 80, 80, 16, s.sfx_volume);
                draw_thermo(screen, wad, 80, 112, 16, s.music_volume);
            }
            MenuId::Load | MenuId::Save => {
                super::draw_named(screen, wad, 72, 28, if self.current == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = 54 + 16 * i as i32;
                    super::draw_named(screen, wad, 72, y + 7, "M_LSLEFT");
                    for k in 0..24 {
                        super::draw_named(screen, wad, 80 + 8 * k, y + 7, "M_LSCNTR");
                    }
                    super::draw_named(screen, wad, 272, y + 7, "M_LSRGHT");
                    font::draw_text(screen, wad, 80, y, &self.save_strings[i]);
                }
                if self.current == MenuId::Save && self.save_string_enter {
                    let w = font::text_width(wad, &self.save_strings[self.save_slot]);
                    font::draw_text(screen, wad, 80 + w, 54 + 16 * self.save_slot as i32, "_");
                }
            }
            MenuId::Help(p) => {
                self.in_help = true;
                let (pages, _) = help_pages(game);
                let (name, _, _) = pages[p.min(pages.len() - 1)];
                super::draw_named(screen, wad, 0, 0, name);
            }
        }
        let items = self.items(game, self.current);
        let (x, y0) = self.menu_pos(game, self.current);
        for (i, item) in items.iter().enumerate() {
            if !item.name.is_empty() {
                super::draw_if_present(screen, wad, x, y0 + LINEHEIGHT * i as i32, item.name);
            }
        }
        let skull = if self.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        super::draw_named(screen, wad, x + SKULLXOFF, y0 - 5 + self.item_on as i32 * LINEHEIGHT, skull);
    }
}

/// A note or question (§4.5): lines centered, the first at 100 − lines × font height ÷ 2.
pub fn draw_message(screen: &mut [u8], wad: &Wad, text: &str) {
    let h = font::height(wad);
    let lines: Vec<&str> = text.split('\n').collect();
    let mut y = 100 - (lines.len() as i32 * h) / 2;
    for l in lines {
        let x = 160 - font::text_width(wad, l) / 2;
        font::draw_text(screen, wad, x, y, l);
        y += h;
    }
}

/// Slider (§4.1).
fn draw_thermo(screen: &mut [u8], wad: &Wad, x: i32, y: i32, n: i32, v: i32) {
    super::draw_named(screen, wad, x, y, "M_THERML");
    let mut xx = x + 8;
    for _ in 0..n {
        super::draw_named(screen, wad, xx, y, "M_THERMM");
        xx += 8;
    }
    super::draw_named(screen, wad, xx, y, "M_THERMR");
    super::draw_named(screen, wad, x + 8 + v * 8, y, "M_THERMO");
}

pub fn uitest(t: &mut super::uitest::Ctx) {
    use super::uitest::TestHost;
    let info = t.info.clone();
    let game = t.game;
    let slots = || -> [SaveSlot; 6] {
        let mut s: [SaveSlot; 6] = Default::default();
        s[1] = SaveSlot { description: Some("E1M3 BEFORE THE BOSS".into()), loadable: true };
        s
    };
    let wad = t.wad.clone();
    let mk = |roguelike: bool| MenuCtx {
        game,
        wad: &wad,
        info: &info,
        gametic: 1234,
        time: 1000,
        in_level: true,
        usergame: true,
        netgame: false,
        demoplayback: false,
        automap_open: false,
        chat_open: false,
        roguelike,
        suggested_seed: 4711,
        joyb_fire: 0,
        joyb_use: 3,
        read_slots: &slots,
    };
    let mut s = MenuSettings::default();
    let mut m = Menu::new();
    let title = if t.game.commercial() { "TITLEPIC" } else { "TITLEPIC" };
    let draw_bg = |t: &mut super::uitest::Ctx| {
        super::pages::draw_page(&mut t.video.screens[0], &t.wad, title);
    };
    let shot = |t: &mut super::uitest::Ctx, m: &mut Menu, s: &MenuSettings, name: &str| {
        draw_bg(t);
        m.drawer(&mut t.video.screens[0], &t.wad, &t.game, s);
        t.save(name, 0);
    };
    let key = |m: &mut Menu, s: &mut MenuSettings, host: &mut TestHost, k: i32, rl: bool| {
        let ctx = mk(rl);
        m.responder(&Event::KeyDown(k), &ctx, s, host);
        let a = m.take_actions();
        if !a.is_empty() {
            println!("actions: {:?}", a);
        }
    };
    let h = &mut TestHost { rng: Default::default(), log: Vec::new() };
    key(&mut m, &mut s, h, KEY_ESCAPE, true);
    shot(t, &mut m, &s, "menu_main");
    key(&mut m, &mut s, h, KEY_ENTER, true); // new game
    if !t.game.commercial() {
        shot(t, &mut m, &s, "menu_episode");
        key(&mut m, &mut s, h, KEY_DOWNARROW, true);
        key(&mut m, &mut s, h, KEY_ENTER, true);
    }
    shot(t, &mut m, &s, "menu_skill");
    key(&mut m, &mut s, h, b'n' as i32, true);
    key(&mut m, &mut s, h, KEY_ENTER, true); // nightmare question
    shot(t, &mut m, &s, "menu_nightmare");
    key(&mut m, &mut s, h, b'y' as i32, true);
    key(&mut m, &mut s, h, b'2' as i32, true);
    key(&mut m, &mut s, h, KEY_BACKSPACE, true);
    shot(t, &mut m, &s, "menu_seed");
    key(&mut m, &mut s, h, KEY_ENTER, true);
    // options
    key(&mut m, &mut s, h, KEY_ESCAPE, true);
    key(&mut m, &mut s, h, b'o' as i32, true);
    key(&mut m, &mut s, h, KEY_ENTER, true);
    key(&mut m, &mut s, h, KEY_DOWNARROW, true);
    key(&mut m, &mut s, h, KEY_DOWNARROW, true);
    key(&mut m, &mut s, h, KEY_DOWNARROW, true);
    key(&mut m, &mut s, h, KEY_LEFTARROW, true);
    shot(t, &mut m, &s, "menu_options");
    key(&mut m, &mut s, h, KEY_DOWNARROW, true);
    key(&mut m, &mut s, h, KEY_DOWNARROW, true);
    key(&mut m, &mut s, h, KEY_ENTER, true);
    key(&mut m, &mut s, h, KEY_RIGHTARROW, true);
    shot(t, &mut m, &s, "menu_sound");
    key(&mut m, &mut s, h, KEY_BACKSPACE, true);
    key(&mut m, &mut s, h, KEY_UPARROW, true);
    key(&mut m, &mut s, h, KEY_UPARROW, true);
    key(&mut m, &mut s, h, KEY_UPARROW, true);
    key(&mut m, &mut s, h, KEY_UPARROW, true);
    key(&mut m, &mut s, h, KEY_UPARROW, true);
    key(&mut m, &mut s, h, KEY_ENTER, true); // end game question
    shot(t, &mut m, &s, "menu_endgame");
    key(&mut m, &mut s, h, b'n' as i32, true);
    // save note (roguelike)
    key(&mut m, &mut s, h, KEY_F2, true);
    shot(t, &mut m, &s, "menu_savenote");
    key(&mut m, &mut s, h, b'x' as i32, true);
    // load / save menus outside the roguelike rules
    key(&mut m, &mut s, h, KEY_F3, false);
    m.ticker();
    for _ in 0..10 {
        m.ticker();
    }
    shot(t, &mut m, &s, "menu_load");
    key(&mut m, &mut s, h, KEY_ESCAPE, false);
    key(&mut m, &mut s, h, KEY_F2, false);
    key(&mut m, &mut s, h, KEY_DOWNARROW, false);
    key(&mut m, &mut s, h, KEY_DOWNARROW, false);
    key(&mut m, &mut s, h, KEY_ENTER, false);
    for c in "my game".bytes() {
        key(&mut m, &mut s, h, c as i32, false);
        draw_bg(t);
        m.drawer(&mut t.video.screens[0], &t.wad, &t.game, &s);
    }
    shot(t, &mut m, &s, "menu_save_typing");
    key(&mut m, &mut s, h, KEY_ENTER, false);
    // help
    key(&mut m, &mut s, h, KEY_F1, true);
    shot(t, &mut m, &s, "menu_help");
    key(&mut m, &mut s, h, KEY_ESCAPE, true);
    // quit
    key(&mut m, &mut s, h, KEY_F10, true);
    shot(t, &mut m, &s, "menu_quit");
    println!("sounds: {:?}", h.log);
}
