//! Status bar, messages, automap, menus, intermission, finale and melt (chapter 10),
//! the event responders (chapter 01 §2.2), commands (VARIANT §6) and settings (chapter 01 §8).
//! Nothing here depends on SDL.
#![allow(dead_code)]
pub mod draw;
pub mod keys;
pub mod stbar;
pub mod automap;
pub mod menu;
pub mod wi;
pub mod finale;
pub mod input;
pub mod settings;

use crate::game::*;
use keys::*;

/// A report from keyboard or mouse (chapter 01 §2.1). Keys use the codes of `keys`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    KeyDown(i32),
    KeyUp(i32),
    /// buttons held (bit 0 left, 1 right, 2 middle), movement right and forward
    Mouse { buttons: i32, dx: i32, dy: i32 },
}

#[derive(Default)]
pub struct UiState {
    pub automap: automap::AutomapState,
    pub st: stbar::StState,
    pub hud: stbar::HudState,
    pub menu: menu::MenuState,
    pub wi: wi::WiState,
    pub fin: finale::FinState,
    pub input: input::InputState,
    pub set: settings::Settings,
    pub menu_active: bool,
    /// a rule asks for a melt with the next picture (chapter 10 §7)
    pub wipe_pending: bool,
    /// kind of screen of the last picture; None forces a melt
    pub wipegamestate: Option<GameState>,
    pub camera_snap: bool,
    pub level_start: bool,
    pub clear_input: bool,
    pub screenshot_request: bool,
    /// camera height of VARIANT §7.2
    pub cam_h: i32,
    pub cam_player: usize,
    /// palette of §1.5: number set last (None: forgotten) and the one shown
    pub palette_forget: bool,
    pub pal_set: Option<usize>,
    pub pal_shown: usize,
    /// the program was started with -playdemo
    pub singledemo_start: bool,
    /// the user asked to quit: delay in tics before the program ends
    pub quit_in: Option<i32>,
}

impl Game {
    /// When the local player's body is created (chapter 10 §1, §2.1).
    pub fn ui_player_start(&mut self) {
        self.st_player_start();
    }

    /// The parts of the screen that run in each tic of a level (chapter 01 §3.1).
    pub fn level_ui_ticker(&mut self) {
        self.am_ticker();
        self.st_ticker();
        self.hu_ticker();
        self.camera_ticker();
    }

    /// VARIANT §7.2: the height follows the viewed body's floor below.
    pub fn camera_ticker(&mut self) {
        let p = self.displayplayer;
        let Some(mo) = self.players[p].mo else { return };
        let (fz, z) = (self.mobjs[mo].floorz, self.mobjs[mo].z);
        if self.ui.camera_snap || self.ui.cam_player != p || self.flow.level_started {
            self.ui.cam_h = fz;
            self.ui.cam_player = p;
            self.ui.camera_snap = false;
        } else {
            let diff = fz - self.ui.cam_h;
            let mut step = diff / 4;
            if step.abs() < 4 * 65536 { step = if diff.abs() < 4 * 65536 { diff } else { 4 * 65536 * diff.signum() }; }
            self.ui.cam_h += step;
        }
        let lim = 64 * 65536;
        if self.ui.cam_h > z + lim { self.ui.cam_h = z + lim; }
        if self.ui.cam_h < z - lim { self.ui.cam_h = z - lim; }
    }

    /// The palette for this picture (§1.5).
    pub fn choose_palette(&mut self) -> usize {
        if self.ui.palette_forget { self.ui.palette_forget = false; self.ui.pal_set = None; self.ui.pal_shown = 0; }
        if self.gamestate == GameState::Level {
            let p = self.st_palette();
            if self.ui.pal_set != Some(p) { self.ui.pal_set = Some(p); self.ui.pal_shown = p; }
        }
        self.ui.pal_shown
    }

    /// Hands a report to the first part that uses it (chapter 01 §2.2).
    pub fn responder(&mut self, ev: Event) {
        if self.menu_responder(ev) { return; }
        if let Event::KeyDown(k) = ev {
            if self.gamestate == GameState::Level && k == self.ui.set.key_spy && (self.deathmatch == 0 || self.ui.singledemo_start) {
                loop {
                    self.displayplayer = (self.displayplayer + 1) % 4;
                    if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer { break; }
                }
                return;
            }
        }
        // title loop
        if self.gameaction == GameAction::Nothing && !self.ui.singledemo_start
            && (self.flow.demoplayback || self.gamestate == GameState::DemoScreen) {
            let open = match ev { Event::KeyDown(_) => true, Event::Mouse { buttons, .. } => buttons != 0, _ => false };
            if open { self.menu_start_control_panel(); }
            return;
        }
        if self.gamestate == GameState::Level {
            if let Event::KeyDown(k) = ev { if (0..256).contains(&k) { self.cheat_responder(k as u8); } }
            match ev {
                Event::KeyDown(k) => { if self.am_responder(true, k) { return; } }
                Event::KeyUp(k) => { if self.am_responder(false, k) { return; } }
                _ => {}
            }
            // Enter shows the last message again (§2.3)
            if ev == Event::KeyDown(KEY_ENTER) {
                let h = &mut self.ui.hud;
                h.on = true; h.counter = 140; h.text = h.last.clone();
                return;
            }
        }
        if self.gamestate == GameState::Finale && self.finale_responder(ev) { return; }
        self.ui.input.event(ev, &self.ui.set);
    }

    /// Runs once per time step before the command is made: menu skull, quit delay (chapter 01 §3.5).
    pub fn ui_time_step(&mut self) {
        self.menu_ticker();
        if let Some(t) = self.ui.quit_in.as_mut() {
            *t -= 1;
            if *t <= 0 { self.flow.quit = Some((String::new(), 0)); }
        }
    }
}
