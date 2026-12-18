//! Everything of chapter 10 (status bar, messages, automap, menus, intermission, finale pictures, melt)
//! plus the paint HUD. No SDL here.
#![allow(dead_code)]
pub mod automap;
pub mod cheat;
mod draw;
pub mod finale;
pub mod gfx;
pub mod inter;
pub mod menu;
pub mod png;
pub mod stbar;
#[cfg(test)]
mod tests;

use crate::game::*;
use crate::input::*;
use crate::render::Renderer;
use crate::settings::Settings;
use crate::video::{DisplayState, Frame};
use gfx::*;

/// Requests from the UI to the program.
#[derive(Debug, Clone, PartialEq)]
pub enum UiRequest {
    Quit,
    /// change the view (Backspace)
    NextView,
    ZoomIn,
    ZoomOut,
}

struct Melt {
    y: Vec<i32>,
    start: Vec<u8>,
    end: Vec<u8>,
    w: usize,
    h: usize,
    t0: std::time::Instant,
    steps_done: i64,
}

pub struct Ui {
    pub requests: Vec<UiRequest>,
    /// the lines the renderer reported as seen in the last level picture
    pub last_seen_lines: Vec<usize>,
    cv: Canvas,
    font: Font,
    pub sb: stbar::StatusBar,
    pub am: automap::Automap,
    pub menu: menu::Menu,
    cheats: cheat::CheatState,
    anims: inter::InterAnims,
    // messages (§2)
    msg_text: String,
    msg_on: bool,
    msg_counter: i32,
    msg_protected: bool,
    msg_prio: bool,
    show_messages: bool,
    chat_on: bool,
    chat_line: String,
    am_was_open: bool,
    cheat_zero_pending: bool,
    last_kind: Option<GameState>,
    melt: Option<Melt>,
    prev_out: Vec<u8>,
    prev_w: usize,
    prev_h: usize,
}

impl Ui {
    pub fn new(game: &Game, _settings: &Settings) -> Ui {
        Ui {
            requests: Vec::new(),
            last_seen_lines: Vec::new(),
            cv: Canvas::new(),
            font: Font::load(game),
            sb: stbar::StatusBar::new(),
            am: automap::Automap::new(),
            menu: menu::Menu::new(),
            cheats: cheat::CheatState::default(),
            anims: inter::InterAnims::default(),
            msg_text: String::new(),
            msg_on: false,
            msg_counter: 0,
            msg_protected: false,
            msg_prio: false,
            show_messages: _settings.show_messages != 0,
            chat_on: false,
            chat_line: String::new(),
            am_was_open: false,
            cheat_zero_pending: false,
            last_kind: Some(GameState::DemoScreen),
            melt: None,
            prev_out: vec![0; 320 * 200],
            prev_w: 320,
            prev_h: 200,
        }
    }

    /// A report from the keyboard or mouse (chapter 01 §2.2 steps 1, 3, 4, 5). Returns true if used up.
    pub fn responder(&mut self, game: &mut Game, settings: &mut Settings, view: u8, ev: &InputEvent) -> bool {
        let mut ev = *ev;
        if let InputEvent::Mouse { buttons, dx, dy } = ev {
            if self.menu.active {
                match self.menu.mouse_key(buttons, dx, dy) {
                    Some(k) => ev = InputEvent::KeyDown(k),
                    None => return false,
                }
            }
        }
        // 1. the menu
        if let InputEvent::KeyDown(k) = ev {
            let mut prio = false;
            let am = game.automapactive;
            let used = {
                let mut c = menu::Ctx { g: game, s: settings, req: &mut self.requests, prio: &mut prio, automap: am, chat: self.chat_on, view };
                self.menu.responder(&mut c, k)
            };
            if prio {
                self.msg_prio = true;
            }
            self.show_messages = settings.show_messages != 0;
            if used {
                return true;
            }
        }
        // 2. the view key
        if let InputEvent::KeyDown(k) = ev {
            if k == settings.key_view && game.gamestate == GameState::Level && !self.menu.active && !self.chat_on && self.menu.msg.is_none() {
                self.requests.push(UiRequest::NextView);
                return true;
            }
        }
        // 3. title loop
        if game.gameaction == GameAction::Nothing && !game.demo.singledemo && (game.demo.playback || game.gamestate == GameState::DemoScreen) {
            let open = match ev {
                InputEvent::KeyDown(_) => true,
                InputEvent::Mouse { buttons, .. } => buttons != 0,
                _ => false,
            };
            if open {
                self.menu.open(game);
            }
            return true;
        }
        // 4. level: chat, cheats, automap
        if game.gamestate == GameState::Level {
            if self.chat_responder(game, &ev) {
                return true;
            }
            if let InputEvent::KeyDown(k) = ev {
                if !self.chat_on && k == KEY_ENTER {
                    self.msg_on = true;
                    self.msg_counter = 140;
                    return true;
                }
                if (0..256).contains(&k) {
                    self.cheats.key(game, k as u8);
                }
            }
            if !game.automapactive {
                if ev == InputEvent::KeyDown(KEY_TAB) {
                    if self.cheat_zero_pending {
                        self.cheat_zero_pending = false;
                        self.cheats.key(game, 0);
                    }
                    self.am.start(game);
                    game.viewactive = false;
                    self.am_was_open = true;
                    return true;
                }
            } else {
                let mut msg = None;
                let (used, closed) = self.am.responder(game, &ev, &mut msg);
                if let Some(m) = msg {
                    let cp = game.consoleplayer;
                    game.players[cp].message = Some(m);
                }
                if closed {
                    self.am_was_open = false;
                    self.cheats.key(game, 0);
                }
                if used {
                    return true;
                }
            }
        }
        // 5. finale
        if game.gamestate == GameState::Finale {
            if let InputEvent::KeyDown(_) = ev {
                if game.cast_key() {
                    return true;
                }
            }
        }
        false
    }

    fn chat_responder(&mut self, game: &mut Game, ev: &InputEvent) -> bool {
        let InputEvent::KeyDown(k) = *ev else { return false };
        if !game.netgame {
            return false;
        }
        if !self.chat_on {
            if k == b't' as i32 {
                self.chat_on = true;
                self.chat_line.clear();
                return true;
            }
            return false;
        }
        match k {
            KEY_ENTER => {
                self.chat_on = false;
                if !self.chat_line.is_empty() {
                    let cp = game.consoleplayer;
                    game.players[cp].message = Some(self.chat_line.clone());
                }
                true
            }
            KEY_BACKSPACE => {
                self.chat_line.pop();
                true
            }
            32..=127 => {
                let c = (k as u8).to_ascii_uppercase();
                if c <= 95 && self.chat_line.len() < 80 {
                    self.chat_line.push(c as char);
                }
                true
            }
            _ => false,
        }
    }

    /// Once per time step, before the command is made (menu animation).
    pub fn menu_ticker(&mut self) {
        let melting = self.melt.is_some();
        self.menu.ticker(melting, &mut self.requests);
    }

    /// Once per game tic, after Game::ticker (status bar, messages, automap).
    pub fn ticker(&mut self, game: &mut Game) {
        let level_tic = game.level_ui_tick;
        game.level_ui_tick = false;
        // the automap closed by the game (death, completion, new game)
        if self.am_was_open && !game.automapactive {
            self.am_was_open = false;
            if game.gamestate == GameState::Level && game.leveltime <= 1 {
                self.cheat_zero_pending = true;
            } else {
                self.cheats.key(game, 0);
            }
        }
        if game.gamestate == GameState::Level && level_tic {
            let cp = game.consoleplayer;
            if let Some(mo) = game.players[cp].mo {
                let key = (mo, game.mobjs.get(mo as usize).map(|m| m.serial).unwrap_or(0), game.levelstarttic);
                if self.sb.body != Some(key) {
                    self.sb.body = Some(key);
                    self.sb.body_created(game);
                    self.msg_on = false;
                    self.msg_text.clear();
                    self.msg_protected = false;
                    self.msg_prio = false;
                    self.chat_on = false;
                    self.chat_line.clear();
                    game.players[cp].message = None;
                }
            }
            self.sb.tick(game);
            if game.automapactive {
                self.am.tick(game);
            }
            // messages
            if self.msg_counter > 0 {
                self.msg_counter -= 1;
                if self.msg_counter == 0 {
                    self.msg_on = false;
                    self.msg_protected = false;
                }
            }
            {
                if self.show_messages || self.msg_prio {
                    if game.players[cp].message.is_some() && (!self.msg_protected || self.msg_prio) {
                        let m = game.players[cp].message.take().unwrap();
                        self.msg_text = m.chars().take(80).collect();
                        self.msg_on = true;
                        self.msg_counter = 140;
                        self.msg_protected = self.msg_prio;
                        self.msg_prio = false;
                    }
                }
            }
            for p in game.players.iter_mut() {
                if p.covered_flash > 0 {
                    p.covered_flash -= 1;
                }
            }
        }
        self.anims.tick(game);
    }

    /// Whether a menu is open (the level stands still in single player).
    pub fn menu_active(&self) -> bool {
        self.menu.active || self.menu.msg.is_some()
    }
    /// While a screen melt runs, no tics run and no commands are made (chapter 01 §3.5).
    pub fn melting(&self) -> bool {
        self.melt.is_some()
    }
    pub fn automap_active(&self) -> bool {
        self.am_was_open
    }
}
