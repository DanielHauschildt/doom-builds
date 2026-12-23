//! Input, menus, messages and the automap's state (chapter 01 §2, chapter 10). No SDL here:
//! the window feeds key and mouse events in the codes of `keys`.
#![allow(dead_code)]
pub mod keys;
pub mod automap;

use crate::game::defs::*;
use crate::game::sound::{sfx, Source};
use crate::game::{Game, GameAction, GameState};
use keys::*;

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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Question {
    Nightmare,
    EndGame,
    Quit,
}

pub struct Settings {
    pub mouse_sensitivity: i32,
    pub show_messages: bool,
    pub screenblocks: i32,
    pub detail: i32,
    pub usegamma: usize,
}

pub struct Ui {
    pub keys: [bool; 256],
    pub mouse_buttons: [bool; 3],
    pub mouse_x: i32,
    pub mouse_y: i32,
    pub turnheld: i32,
    pub pause_req: bool,
    pub settings: Settings,
    // menu
    pub menu_on: bool,
    pub menu: MenuId,
    pub item_on: [usize; 8],
    pub skull_tics: i32,
    pub which_skull: usize,
    pub note: Option<(String, Option<Question>)>,
    pub chosen_episode: i32,
    pub quit_at: Option<std::time::Instant>,
    pub help_from_f1: bool,
    pub prev_menu_from: MenuId,
    // messages
    pub msg_text: Option<String>,
    pub msg_countdown: i32,
    pub msg_protected: bool,
    pub last_message: Option<String>,
    pub priority_msg: Option<String>,
    // automap
    pub am: automap::Automap,
    // the time at the start of the program in tics (for the skull)
    pub ticks: i32,
    pub dclick: [(bool, i32, i32); 2],
}

impl Ui {
    pub fn new() -> Ui {
        Ui {
            keys: [false; 256],
            mouse_buttons: [false; 3],
            mouse_x: 0,
            mouse_y: 0,
            turnheld: 0,
            pause_req: false,
            settings: Settings { mouse_sensitivity: 5, show_messages: true, screenblocks: 9, detail: 0, usegamma: 0 },
            menu_on: false,
            menu: MenuId::Main,
            item_on: [0, 0, 2, 0, 0, 0, 0, 0],
            skull_tics: 10,
            which_skull: 0,
            note: None,
            chosen_episode: 1,
            quit_at: None,
            help_from_f1: false,
            prev_menu_from: MenuId::Main,
            msg_text: None,
            msg_countdown: 0,
            msg_protected: false,
            last_message: None,
            priority_msg: None,
            am: automap::Automap::new(),
            ticks: 0,
            dclick: [(false, 0, 0); 2],
        }
    }

    fn menu_index(m: MenuId) -> usize {
        m as usize
    }

    /// Items of a menu: (graphic, letter, selectable). Empty graphic = empty item.
    pub fn items(&self, game: &Game, m: MenuId) -> Vec<(&'static str, u8)> {
        match m {
            MenuId::Main => {
                let mut v = vec![("M_NGAME", b'n'), ("M_OPTION", b'o'), ("M_LOADG", b'l'), ("M_SAVEG", b's')];
                if !game.doom2 {
                    v.push(("M_RDTHIS", b'r'));
                }
                v.push(("M_QUITG", b'q'));
                v
            }
            MenuId::Episode => {
                let mut v = vec![("M_EPI1", b'k'), ("M_EPI2", b't'), ("M_EPI3", b'i')];
                if game.version >= GameVersion::Ultimate && !game.doom2 {
                    v.push(("M_EPI4", b't'));
                }
                v
            }
            MenuId::Skill => vec![("M_JKILL", b'i'), ("M_ROUGH", b'h'), ("M_HURT", b'h'), ("M_ULTRA", b'u'), ("M_NMARE", b'n')],
            MenuId::Options => vec![
                ("M_ENDGAM", b'e'),
                ("M_MESSG", b'm'),
                ("M_DETAIL", b'g'),
                ("M_SCRNSZ", b's'),
                ("", 0),
                ("M_MSENS", b'm'),
                ("", 0),
                ("M_SVOL", b's'),
            ],
            MenuId::Sound => vec![("M_SFXVOL", b's'), ("", 0), ("M_MUSVOL", b'm'), ("", 0)],
            MenuId::Load => (0..6).map(|i| ("", b'1' + i as u8)).collect(),
            MenuId::Help1 | MenuId::Help2 => vec![("", 0)],
        }
    }

    pub fn menu_pos(&self, game: &Game, m: MenuId) -> (i32, i32) {
        match m {
            MenuId::Main => (97, if game.doom2 { 72 } else { 64 }),
            MenuId::Episode | MenuId::Skill => (48, 63),
            MenuId::Options => (60, 37),
            MenuId::Sound => (80, 64),
            MenuId::Load => (80, 54),
            MenuId::Help1 => {
                if game.doom2 { (298, 160) } else { (298, 170) }
            }
            MenuId::Help2 => (248, 180),
        }
    }

    fn prev_menu(&self, game: &Game, m: MenuId) -> Option<MenuId> {
        match m {
            MenuId::Main => None,
            MenuId::Episode => Some(MenuId::Main),
            MenuId::Skill => Some(if game.doom2 { MenuId::Main } else { MenuId::Episode }),
            MenuId::Options => Some(MenuId::Main),
            MenuId::Sound => Some(MenuId::Options),
            MenuId::Load => Some(MenuId::Main),
            MenuId::Help1 => {
                if self.help_from_f1 && game.version >= GameVersion::Ultimate { None } else { Some(MenuId::Main) }
            }
            MenuId::Help2 => Some(MenuId::Main),
        }
    }

    fn open_menu(&mut self, game: &mut Game) {
        if !self.menu_on {
            self.menu_on = true;
            self.menu = MenuId::Main;
            game.menuactive = true;
        }
    }

    fn close_menu(&mut self, game: &mut Game) {
        self.menu_on = false;
        game.menuactive = false;
    }

    fn start_note(&mut self, game: &mut Game, key: &str, q: Option<Question>) {
        let t = game.info.text(key);
        self.note = Some((t, q));
        self.menu_on = true;
        game.menuactive = true;
    }

    fn game_of_own(game: &Game) -> bool {
        game.usergame && !game.demoplayback
    }

    /// Send a message to the local player with priority (menu item for messages).
    fn priority_message(&mut self, game: &Game, key: &str) {
        self.priority_msg = Some(game.info.text(key));
    }

    // ---- §4.3 item effects ----
    fn choose(&mut self, game: &mut Game, m: MenuId, item: usize) {
        match m {
            MenuId::Main => {
                let items = self.items(game, m);
                match items[item].0 {
                    "M_NGAME" => {
                        if game.netgame && !game.demoplayback {
                            self.start_note(game, "note new game in network game", None);
                        } else if game.doom2 {
                            self.menu = MenuId::Skill;
                        } else {
                            self.menu = MenuId::Episode;
                        }
                    }
                    "M_OPTION" => self.menu = MenuId::Options,
                    "M_LOADG" => {
                        if game.netgame {
                            self.start_note(game, "note load in network game", None);
                        } else {
                            self.menu = MenuId::Load;
                        }
                    }
                    "M_SAVEG" => {
                        // the variant §9: there are no saved games
                        self.start_note(game, "note save without game", None);
                    }
                    "M_RDTHIS" => {
                        self.help_from_f1 = false;
                        self.menu = if game.version >= GameVersion::Ultimate { MenuId::Help1 } else { MenuId::Help2 };
                    }
                    "M_QUITG" => self.ask_quit(game),
                    _ => {}
                }
            }
            MenuId::Episode => {
                if game.gamemode == GameMode::Shareware && item > 0 {
                    self.start_note(game, "note shareware", None);
                    self.menu = MenuId::Help1;
                    return;
                }
                self.chosen_episode = item as i32 + 1;
                self.menu = MenuId::Skill;
            }
            MenuId::Skill => {
                if item == 4 {
                    self.start_note(game, "ask nightmare", Some(Question::Nightmare));
                    return;
                }
                let ep = if game.doom2 { 1 } else { self.chosen_episode };
                game.defer_new_game(item as i32, ep, 1);
                self.close_menu(game);
            }
            MenuId::Options => match item {
                0 => self.end_game(game),
                1 => {
                    self.settings.show_messages = !self.settings.show_messages;
                    let k = if self.settings.show_messages { "messages on" } else { "messages off" };
                    self.priority_message(game, k);
                }
                2 => {
                    self.settings.detail ^= 1;
                    let k = if self.settings.detail == 0 { "high detail" } else { "low detail" };
                    let t = game.info.text(k);
                    let cp = game.consoleplayer;
                    game.message(cp, &t);
                }
                7 => self.menu = MenuId::Sound,
                _ => {}
            },
            MenuId::Load => {
                // no saved game exists: a slot without a file can't be chosen
            }
            MenuId::Help1 | MenuId::Help2 => {}
            MenuId::Sound => {}
        }
    }

    fn slider(&self, m: MenuId, item: usize) -> bool {
        matches!((m, item), (MenuId::Options, 3) | (MenuId::Options, 5) | (MenuId::Sound, 0) | (MenuId::Sound, 2))
    }

    fn slider_step(&mut self, game: &mut Game, m: MenuId, item: usize, d: i32) {
        match (m, item) {
            (MenuId::Options, 3) => self.settings.screenblocks = (self.settings.screenblocks + d).clamp(3, 11),
            (MenuId::Options, 5) => self.settings.mouse_sensitivity = (self.settings.mouse_sensitivity + d).clamp(0, 9),
            (MenuId::Sound, 0) => game.sound.sfx_volume = (game.sound.sfx_volume + d).clamp(0, 15),
            (MenuId::Sound, 2) => {
                game.sound.music_volume = (game.sound.music_volume + d).clamp(0, 15);
                let v = game.sound.music_volume;
                game.sound.events.push(crate::game::sound::SoundEvent::MusicVolume(v));
            }
            _ => {}
        }
    }

    fn end_game(&mut self, game: &mut Game) {
        if !Self::game_of_own(game) {
            game.start_sound(Source::Nowhere, sfx("oof"));
            return;
        }
        if game.netgame {
            self.start_note(game, "note end network game", None);
            return;
        }
        self.start_note(game, "ask end game", Some(Question::EndGame));
    }

    fn ask_quit(&mut self, game: &mut Game) {
        let n = game.gametic.rem_euclid(8);
        let key = if game.doom2 { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
        let t = format!("{}\n\n{}", game.info.text(&key), game.info.text("quit ending"));
        self.note = Some((t, Some(Question::Quit)));
        self.menu_on = true;
        game.menuactive = true;
    }

    fn answer(&mut self, game: &mut Game, q: Question, yes: bool) {
        if !yes {
            return;
        }
        match q {
            Question::Nightmare => {
                let ep = if game.doom2 { 1 } else { self.chosen_episode };
                game.defer_new_game(4, ep, 1);
            }
            Question::EndGame => {
                game.usergame = false;
                game.demoplayback = false;
                game.gameaction = GameAction::Nothing;
                game.start_title();
            }
            Question::Quit => {
                if game.netgame {
                    game.flow.quit = Some(String::new());
                } else {
                    let n = ((game.gametic / 4) % 8) as usize;
                    const D1: [&str; 8] = ["pldeth", "dmpain", "popain", "slop", "telept", "posit1", "posit3", "sgtatk"];
                    const D2: [&str; 8] = ["vilact", "getpow", "boscub", "slop", "skeswg", "kntdth", "bspact", "sgtatk"];
                    let s = if game.doom2 { D2[n] } else { D1[n] };
                    game.start_sound(Source::Nowhere, sfx(s));
                    self.quit_at = Some(std::time::Instant::now());
                }
            }
        }
    }

    /// The menu responder (§4.2, §4.4). Returns true if the key was used up.
    fn menu_key(&mut self, game: &mut Game, key: i32) -> bool {
        let snd = |g: &mut Game, s: &str| g.start_sound(Source::Nowhere, sfx(s));
        if let Some((_, q)) = self.note.clone() {
            match q {
                None => {
                    self.note = None;
                    self.close_menu(game);
                    snd(game, "swtchx");
                    return true;
                }
                Some(q) => {
                    if key == b'y' as i32 || key == b'n' as i32 || key == b' ' as i32 || key == KEY_ESCAPE {
                        self.note = None;
                        self.answer(game, q, key == b'y' as i32);
                        self.close_menu(game);
                        if !(q == Question::Quit && key == b'y' as i32) {
                            snd(game, "swtchx");
                        }
                        return true;
                    }
                    return false;
                }
            }
        }
        if !self.menu_on {
            match key {
                KEY_MINUS | KEY_EQUALS => {
                    if game.automapactive {
                        return false;
                    }
                    let d = if key == KEY_MINUS { -1 } else { 1 };
                    self.settings.screenblocks = (self.settings.screenblocks + d).clamp(3, 11);
                    snd(game, "stnmov");
                    return true;
                }
                KEY_F1 => {
                    self.open_menu(game);
                    self.help_from_f1 = true;
                    self.menu = MenuId::Help1;
                    snd(game, "swtchn");
                    return true;
                }
                KEY_F2 => {
                    self.open_menu(game);
                    snd(game, "swtchn");
                    self.start_note(game, "note save without game", None);
                    return true;
                }
                KEY_F3 => {
                    self.open_menu(game);
                    snd(game, "swtchn");
                    self.choose(game, MenuId::Main, 2);
                    return true;
                }
                KEY_F4 => {
                    self.open_menu(game);
                    self.menu = MenuId::Sound;
                    self.item_on[MenuId::Sound as usize] = 0;
                    snd(game, "swtchn");
                    return true;
                }
                KEY_F5 => {
                    self.choose(game, MenuId::Options, 2);
                    snd(game, "swtchn");
                    return true;
                }
                KEY_F6 => {
                    snd(game, "swtchn");
                    if !Self::game_of_own(game) {
                        snd(game, "oof");
                    } else {
                        self.start_note(game, "note save without game", None);
                    }
                    return true;
                }
                KEY_F7 => {
                    snd(game, "swtchn");
                    self.end_game(game);
                    return true;
                }
                KEY_F8 => {
                    self.choose(game, MenuId::Options, 1);
                    snd(game, "swtchn");
                    return true;
                }
                KEY_F9 => {
                    snd(game, "swtchn");
                    if game.netgame {
                        self.start_note(game, "note quickload in network game", None);
                    } else {
                        self.start_note(game, "note no quicksave slot", None);
                    }
                    return true;
                }
                KEY_F10 => {
                    snd(game, "swtchn");
                    self.ask_quit(game);
                    return true;
                }
                KEY_F11 => {
                    self.settings.usegamma = (self.settings.usegamma + 1) % 5;
                    let t = game.info.text(&format!("gamma {}", self.settings.usegamma));
                    let cp = game.consoleplayer;
                    game.message(cp, &t);
                    return true;
                }
                KEY_ESCAPE => {
                    self.open_menu(game);
                    snd(game, "swtchn");
                    return true;
                }
                _ => return false,
            }
        }
        let m = self.menu;
        let mi = m as usize;
        let items = self.items(game, m);
        let n = items.len();
        let cur = self.item_on[mi].min(n - 1);
        match key {
            KEY_DOWNARROW | KEY_UPARROW => {
                let mut i = cur;
                loop {
                    i = if key == KEY_DOWNARROW { (i + 1) % n } else { (i + n - 1) % n };
                    snd(game, "pstop");
                    if !items[i].0.is_empty() || m == MenuId::Load || i == cur {
                        break;
                    }
                }
                self.item_on[mi] = i;
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if self.slider(m, cur) {
                    snd(game, "stnmov");
                    self.slider_step(game, m, cur, if key == KEY_LEFTARROW { -1 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                self.item_on[mi] = cur;
                if m == MenuId::Help1 || m == MenuId::Help2 {
                    if m == MenuId::Help2 {
                        self.menu = MenuId::Help1;
                    } else {
                        self.menu = MenuId::Main;
                    }
                    snd(game, "pistol");
                    return true;
                }
                if self.slider(m, cur) {
                    self.slider_step(game, m, cur, 1);
                    snd(game, "stnmov");
                } else if !(m == MenuId::Load) {
                    self.choose(game, m, cur);
                    snd(game, "pistol");
                }
                true
            }
            KEY_ESCAPE => {
                self.item_on[mi] = cur;
                self.close_menu(game);
                snd(game, "swtchx");
                true
            }
            KEY_BACKSPACE => {
                self.item_on[mi] = cur;
                if m == MenuId::Help1 && self.help_from_f1 && game.version >= GameVersion::Ultimate {
                    return true;
                }
                if let Some(p) = self.prev_menu(game, m) {
                    self.menu = if m == MenuId::Help1 && game.version < GameVersion::Ultimate && !game.doom2 { MenuId::Help2 } else { p };
                    snd(game, "swtchn");
                }
                true
            }
            _ => {
                let ch = (key as u8).to_ascii_lowercase();
                for k in 1..=n {
                    let i = (cur + k) % n;
                    if items[i].1 == ch && ch != 0 {
                        self.item_on[mi] = i;
                        snd(game, "pstop");
                        return true;
                    }
                }
                false
            }
        }
    }

    /// Chapter 01 §2.2: a key goes down.
    pub fn key_down(&mut self, game: &mut Game, key: i32) {
        if self.menu_key(game, key) {
            return;
        }
        let in_level = game.gamestate == GameState::Level;
        if in_level && key == KEY_F12 {
            if game.deathmatch == 0 || game.singledemo {
                let mut d = game.displayplayer;
                loop {
                    d = (d + 1) % 4;
                    if game.playeringame[d] || d == game.consoleplayer {
                        break;
                    }
                }
                game.displayplayer = d;
            }
            return;
        }
        if in_level && key == KEY_BACKSPACE {
            // the view key does nothing in the variant
            return;
        }
        let title = game.gamestate == GameState::DemoScreen || game.demoplayback;
        if title && game.gameaction == GameAction::Nothing && !(game.singledemo && !game.timingdemo) {
            self.open_menu(game);
            game.start_sound(Source::Nowhere, sfx("swtchn"));
            return;
        }
        if in_level {
            if key == KEY_ENTER {
                if let Some(m) = self.last_message.clone() {
                    self.msg_text = Some(m);
                    self.msg_countdown = 140;
                }
                return;
            }
            game.cheat_key(key as u8);
            if self.am.key(game, key, true) {
                return;
            }
        }
        if game.gamestate == GameState::Finale {
            if game.flow.finale.as_ref().map(|f| f.stage == crate::game::flow::FinaleStage::Cast).unwrap_or(false) {
                game.cast_key();
                return;
            }
        }
        if key == KEY_PAUSE {
            self.pause_req = true;
            return;
        }
        if (0..256).contains(&key) {
            self.keys[key as usize] = true;
        }
    }

    pub fn key_up(&mut self, game: &mut Game, key: i32) {
        if game.gamestate == GameState::Level {
            self.am.key(game, key, false);
        }
        if (0..256).contains(&key) {
            self.keys[key as usize] = false;
        }
    }

    pub fn mouse(&mut self, game: &mut Game, buttons: [bool; 3], dx: i32, dy: i32) {
        let title = game.gamestate == GameState::DemoScreen || game.demoplayback;
        if !self.menu_on && title && buttons.iter().any(|&b| b) && game.gameaction == GameAction::Nothing && !(game.singledemo && !game.timingdemo) {
            self.open_menu(game);
            return;
        }
        if self.menu_on {
            if buttons[0] && !self.mouse_buttons[0] {
                self.menu_key(game, KEY_ENTER);
            } else if buttons[1] && !self.mouse_buttons[1] {
                self.menu_key(game, KEY_BACKSPACE);
            }
            self.mouse_buttons = buttons;
            return;
        }
        self.mouse_buttons = buttons;
        let sens = self.settings.mouse_sensitivity + 5;
        self.mouse_x = dx * sens / 10;
        self.mouse_y = dy * sens / 10;
    }

    /// The level starts: everything counts as released.
    pub fn clear_input(&mut self) {
        self.keys = [false; 256];
        self.mouse_buttons = [false; 3];
        self.mouse_x = 0;
        self.mouse_y = 0;
        self.pause_req = false;
    }

    /// Chapter 01 §2.5: make the command of this tic.
    pub fn build_cmd(&mut self, game: &Game) -> TicCmd {
        let mut cmd = TicCmd::default();
        let k = |c: i32| self.keys[c as usize];
        let speed = k(KEY_RSHIFT) as usize;
        let strafe = k(KEY_RALT) || self.mouse_buttons[1];
        let turbo = game.flow.turbo_scale;
        let forwardmove = [25 * turbo / 100, 50 * turbo / 100];
        let sidemove = [24 * turbo / 100, 40 * turbo / 100];
        let angleturn = [640, 1280, 320];
        let turning = k(KEY_RIGHTARROW) || k(KEY_LEFTARROW);
        if turning {
            self.turnheld += 1;
        } else {
            self.turnheld = 0;
        }
        let tspeed = if self.turnheld < 6 { 2 } else { speed };
        let mut forward = 0i32;
        let mut side = 0i32;
        let mut turn = 0i32;
        if strafe {
            if k(KEY_RIGHTARROW) {
                side += sidemove[speed];
            }
            if k(KEY_LEFTARROW) {
                side -= sidemove[speed];
            }
        } else {
            if k(KEY_RIGHTARROW) {
                turn -= angleturn[tspeed];
            }
            if k(KEY_LEFTARROW) {
                turn += angleturn[tspeed];
            }
        }
        if k(KEY_UPARROW) || k(b'w' as i32) {
            forward += forwardmove[speed];
        }
        if k(KEY_DOWNARROW) || k(b's' as i32) {
            forward -= forwardmove[speed];
        }
        if k(b'.' as i32) {
            side += sidemove[speed];
        }
        if k(b',' as i32) {
            side -= sidemove[speed];
        }
        if k(KEY_RCTRL) || self.mouse_buttons[0] {
            cmd.buttons |= BT_ATTACK;
        }
        if k(b' ' as i32) {
            cmd.buttons |= BT_USE;
            self.dclick[0].2 = 0;
        }
        // weapon keys 1-8 (no effect for racers, but kept in the command)
        for i in 0..8 {
            if k(b'1' as i32 + i) {
                cmd.buttons |= BT_CHANGE | ((i as u8) << 3);
                break;
            }
        }
        if self.mouse_buttons[2] {
            forward += forwardmove[speed];
        }
        forward += self.mouse_y;
        if strafe {
            side += self.mouse_x * 2;
        } else {
            turn -= self.mouse_x * 8;
        }
        self.mouse_x = 0;
        self.mouse_y = 0;
        let maxplm = forwardmove[1];
        forward = forward.clamp(-maxplm, maxplm);
        side = side.clamp(-maxplm, maxplm);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = side as i8;
        cmd.angleturn = turn as i16;
        if self.pause_req {
            self.pause_req = false;
            cmd.buttons = BT_SPECIAL | BTS_PAUSE;
        }
        cmd
    }

    /// Once per tic: the skull, messages and the automap.
    pub fn tic(&mut self, game: &mut Game) {
        self.ticks += 1;
        self.skull_tics -= 1;
        if self.skull_tics <= 0 {
            self.which_skull ^= 1;
            self.skull_tics = 8;
        }
        if game.gamestate == GameState::Level {
            if game.automapactive {
                self.am.tic(game);
            }
            // §2.2 messages
            if self.msg_countdown > 0 {
                self.msg_countdown -= 1;
                if self.msg_countdown == 0 {
                    self.msg_text = None;
                    self.msg_protected = false;
                }
            }
            let cp = game.consoleplayer;
            let prio = self.priority_msg.take();
            if let Some(p) = prio {
                self.msg_text = Some(p.clone());
                self.last_message = Some(p);
                self.msg_countdown = 140;
                self.msg_protected = true;
            } else if self.settings.show_messages {
                if let Some(m) = game.players[cp].message.take() {
                    if !self.msg_protected {
                        self.msg_text = Some(m.clone());
                        self.last_message = Some(m);
                        self.msg_countdown = 140;
                    }
                }
            }
        }
    }
}
