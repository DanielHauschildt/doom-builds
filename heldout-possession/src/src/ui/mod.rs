//! Chapter 10 — status bar, messages, automap, menus, intermission, finale, composition of the picture. OWNER: agent D.
//! No SDL here.
//!
//! # Boundary to the game loop (integrator)
//! Create one `Ui::new(faceback)` at program start (`faceback` = consoleplayer at start, 0 for recordings).
//! Every call gets a `UiCtx` with the loop's state. Effects that the loop must carry out come back as
//! `MenuAction`s from `Ui::take_actions()` (drain after every responder/ticker/drawer call).
//!
//! Input (ch01 §2.2): `menu_responder` first (every phase); in a level `chat_responder`, then the cheats
//! (integrator), then `automap_responder`; in the finale `finale_responder`. Each returns true if it used the report.
//! Per command made: `chat_char()` gives the chat letter of the command.
//! Per time step (after the reports): `menu_ticker()`. Per tic: `level_ticker` (after the level, also when it
//! stands still), `intermission_ticker`, `finale_ticker`.
//! Hooks: `player_spawned` (local body created), `level_started` (each level start, forces the melt),
//! `game_started` (new or loaded game), `level_completed` (ch01 §6.2 step 2), `start_intermission`,
//! `world_done` (next level entered after the intermission/text), `start_finale`.
//! Drawing: `drawer` once per picture; returns true if the picture begins with a melt: the old picture was given
//! to `ViewRenderer::wipe_start`, the new one to `wipe_end` (320 draws made); the loop then runs the melt steps
//! and calls `melt_overlay` before showing each melt picture.
pub mod automap;
pub mod finale;
pub mod gfx;
pub mod hud;
pub mod menu;
pub mod renderapi;
pub mod settings;
pub mod stbar;
pub mod wi;

#[cfg(test)]
mod dump;

pub use finale::FinaleStart;
#[allow(unused_imports)]
pub use renderapi::{ViewRenderer, ViewWindow};
pub use settings::Settings;
#[allow(unused_imports)]
pub use wi::{IntermissionStart, WbPlayer};

use crate::event::Event;
use crate::game::*;
use crate::video::Video;
use crate::wad::Wad;
use std::path::Path;

/// Kind of screen (gamestate).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Level,
    Intermission,
    Finale,
    /// title pages and the like (`UiCtx::page` names the graphic)
    Title,
}

/// What the game loop tells the UI on each call.
pub struct UiCtx<'a> {
    pub wad: &'a Wad,
    pub settings: &'a mut Settings,
    pub phase: Phase,
    /// game clock (gametic)
    pub gametic: i32,
    /// real-time tic counter (I_GetTime), for the menu's mouse wait
    pub time: i32,
    pub paused: bool,
    /// a game of one's own is running (§4.3)
    pub usergame: bool,
    pub demoplayback: bool,
    /// recording started from the command line (`-playdemo`)
    pub singledemo: bool,
    pub devparm: bool,
    /// folder of `doomsav<n>.dsg`
    pub save_dir: &'a Path,
    /// title page graphic in `Phase::Title`
    pub page: Option<&'a str>,
}

/// Requests from the UI to the game loop.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuAction {
    /// new game (ch01 §4.3), skill 0..4, episode from 1 (1 in Doom II), map 1
    NewGame { skill: i32, episode: i32 },
    /// load slot 0..5 (chapter 12)
    LoadGame { slot: usize },
    /// save to slot with description (chapter 12; becomes the save button of the next command)
    SaveGame { slot: usize, description: String },
    /// end game: go to the title loop (D_StartTitle)
    EndGame,
    /// end the program after `delay_ms` (the quit sound plays meanwhile)
    Quit { delay_ms: u32 },
    /// developer F1: save a picture of the screen
    ScreenShot,
    SfxVolume(i32),
    MusicVolume(i32),
    /// gamma level changed (settings.usegamma); palette 0 is shown
    Gamma(i32),
    /// the cheats get this key as if typed (closing the automap feeds 0, §3.2)
    CheatKey(i32),
    ChangeMusic { name: String, looping: bool },
    /// the intermission is over: G_WorldDone
    IntermissionDone,
    /// Doom II text screen ended by a button: going to the next level becomes pending
    FinaleDone,
}

/// Side effects collected while handling menus.
#[derive(Default)]
pub struct Effects {
    pub actions: Vec<MenuAction>,
    pub setsize: bool,
    pub palette0: bool,
    pub msg_priority: bool,
}

pub struct Ui {
    pub sb: stbar::StatusBar,
    pub hud: hud::Hud,
    pub am: automap::Automap,
    pub menu: menu::Menu,
    pub wi: wi::Intermission,
    pub fin: finale::Finale,
    fx: Effects,
    // composition (D_Display)
    wipegamestate: Option<Phase>,
    oldgamestate: Option<Phase>,
    /// false = the mark "automap hides the view" is set
    pub viewactive: bool,
    viewactivestate: bool,
    menuactivestate: bool,
    inhelpscreensstate: bool,
    fullscreen: bool,
    borderdrawcount: i32,
    setsizeneeded: bool,
    last_dead: bool,
}

impl Ui {
    pub fn new(faceback: usize) -> Ui {
        Ui {
            sb: stbar::StatusBar::new(faceback),
            hud: hud::Hud::new(),
            am: automap::Automap::new(),
            menu: menu::Menu::new(),
            wi: wi::Intermission::new(),
            fin: finale::Finale::new(),
            fx: Effects::default(),
            wipegamestate: Some(Phase::Title),
            oldgamestate: None,
            viewactive: true,
            viewactivestate: false,
            menuactivestate: false,
            inhelpscreensstate: false,
            fullscreen: false,
            borderdrawcount: 0,
            setsizeneeded: true,
            last_dead: false,
        }
    }

    pub fn take_actions(&mut self) -> Vec<MenuAction> {
        self.apply_fx();
        std::mem::take(&mut self.fx.actions)
    }
    fn apply_fx(&mut self) {
        if self.fx.msg_priority {
            self.hud.dontfuckwithme = true;
            self.fx.msg_priority = false;
        }
        if self.fx.setsize {
            self.setsizeneeded = true;
            self.fx.setsize = false;
        }
    }

    pub fn menu_active(&self) -> bool {
        self.menu.active
    }
    pub fn automap_active(&self) -> bool {
        self.am.active
    }
    pub fn chat_on(&self) -> bool {
        self.hud.chat_on
    }
    /// The view size or detail was changed from outside (settings loaded): takes effect at the next picture.
    pub fn set_view_size_needed(&mut self) {
        self.setsizeneeded = true;
    }
    /// Open the main menu without sound (title loop input, ch01 §2.2 step 3).
    pub fn open_menu(&mut self) {
        self.menu.start_control_panel();
    }
    /// The window of the program was closed (§4.5).
    pub fn quit_request(&mut self, w: &mut World, ctx: &mut UiCtx) {
        self.menu.quit_request(w, ctx, &mut self.fx);
        self.apply_fx();
    }

    // ---------------- hooks ----------------

    /// The local player's body was created (ST_Start, HU_Start).
    pub fn player_spawned(&mut self, w: &mut World) {
        self.sb.start(w);
        self.fx.palette0 = true;
        self.hud.start(w);
        self.last_dead = false;
    }
    /// A level starts (G_DoLoadLevel): its first picture melts.
    pub fn level_started(&mut self, _w: &World) {
        self.wipegamestate = None;
    }
    /// A new or loaded game starts (G_InitNew): the automap closes, the mark is removed.
    pub fn game_started(&mut self) {
        self.am.close_silently();
        self.viewactive = true;
    }
    /// The level is completed (G_DoCompleted).
    pub fn level_completed(&mut self) {
        if self.am.active && self.am.stop() {
            self.fx.actions.push(MenuAction::CheatKey(0));
        }
        self.viewactive = false;
        self.sb.palette = -1;
        self.fx.palette0 = true;
    }
    pub fn start_intermission(&mut self, w: &mut World, s: &IntermissionStart) {
        self.wi.start(w, s);
    }
    /// The next level is entered after the intermission (G_DoWorldDone).
    pub fn world_done(&mut self) {
        self.viewactive = true;
    }
    pub fn start_finale(&mut self, w: &mut World, s: FinaleStart) {
        self.viewactive = false;
        if self.am.active {
            self.am.close_silently();
        }
        self.fin.start(w, s, &mut self.fx.actions);
    }

    // ---------------- input ----------------

    pub fn menu_responder(&mut self, w: &mut World, ctx: &mut UiCtx, ev: &Event) -> bool {
        let r = self.menu.responder(w, ctx, &mut self.fx, self.am.active, self.hud.chat_on, ev);
        self.apply_fx();
        r
    }
    pub fn chat_responder(&mut self, w: &mut World, ctx: &mut UiCtx, ev: &Event) -> bool {
        self.hud.responder(w, ctx.settings, ev)
    }
    pub fn automap_responder(&mut self, w: &mut World, _ctx: &mut UiCtx, ev: &Event) -> bool {
        let (rc, change) = self.am.responder(w, ev);
        match change {
            Some(true) => {
                if self.am.start(w) {
                    self.fx.actions.push(MenuAction::CheatKey(0));
                }
                self.sb.firsttime = true;
                self.viewactive = false;
            }
            Some(false) => {
                self.viewactive = true;
                if self.am.stop() {
                    self.fx.actions.push(MenuAction::CheatKey(0));
                }
            }
            None => {}
        }
        rc
    }
    pub fn finale_responder(&mut self, w: &mut World, _ctx: &mut UiCtx, ev: &Event) -> bool {
        self.fin.responder(w, ev)
    }
    pub fn chat_char(&mut self) -> u8 {
        self.hud.dequeue()
    }

    // ---------------- tickers ----------------

    pub fn menu_ticker(&mut self) {
        self.menu.ticker();
    }
    /// Status bar, automap, messages (ch01 §3.1 step 7).
    pub fn level_ticker(&mut self, w: &mut World, ctx: &mut UiCtx) {
        let cp = w.opts.consoleplayer;
        let dead = w.players[cp].playerstate == PlayerState::Dead;
        if dead && !self.last_dead && self.am.active && self.am.stop() {
            self.fx.actions.push(MenuAction::CheatKey(0));
        }
        self.last_dead = dead;
        self.sb.ticker(w);
        self.am.ticker(w);
        self.hud.ticker(w, ctx.settings.show_messages != 0);
    }
    pub fn intermission_ticker(&mut self, w: &mut World, _ctx: &mut UiCtx) {
        if self.wi.ticker(w, &mut self.fx.actions) {
            self.fx.actions.push(MenuAction::IntermissionDone);
        }
    }
    pub fn finale_ticker(&mut self, w: &mut World, _ctx: &mut UiCtx) {
        self.fin.ticker(w, &mut self.fx.actions);
        if self.fin.force_wipe {
            self.fin.force_wipe = false;
            self.wipegamestate = None;
        }
    }

    // ---------------- drawing ----------------

    /// D_Display (§0.4). Returns true if this picture begins with a melt.
    pub fn drawer(&mut self, w: &mut World, ctx: &mut UiCtx, r: &mut dyn ViewRenderer, v: &mut Video) -> bool {
        let wad = ctx.wad;
        if self.fx.palette0 {
            self.fx.palette0 = false;
            v.palette = 0;
        }
        if self.setsizeneeded {
            self.setsizeneeded = false;
            r.set_view_size(ctx.settings.screenblocks, ctx.settings.detaillevel);
            self.oldgamestate = None;
            self.borderdrawcount = 3;
        }
        let gs = ctx.phase;
        let wipe = self.wipegamestate != Some(gs);
        if wipe {
            r.wipe_start(v);
        }
        let win = r.window();
        let level = gs == Phase::Level && ctx.gametic != 0;
        if level && !self.am.active {
            self.hud.erase(wad, v, win, r);
        }
        match gs {
            Phase::Level => {
                if ctx.gametic != 0 {
                    if self.am.active {
                        self.am.drawer(w, wad, v, ctx.singledemo);
                    }
                    let mut redraw = wipe || (win.height != 200 && self.fullscreen);
                    if self.inhelpscreensstate && !self.menu.inhelpscreens {
                        redraw = true;
                    }
                    self.sb.drawer(w, wad, v, win.height == 200, self.am.active, redraw);
                    self.fullscreen = win.height == 200;
                }
            }
            Phase::Intermission => self.wi.drawer(v, wad),
            Phase::Finale => self.fin.drawer(w, wad, v),
            Phase::Title => {
                if let Some(p) = ctx.page {
                    gfx::draw_name(v, wad, 0, 0, p);
                }
            }
        }
        if level && !self.am.active {
            let p = w.opts.displayplayer;
            r.render_player_view(w, p, v);
        }
        if level {
            self.hud.drawer(wad, v, self.am.active);
        }
        if gs != Phase::Level && self.oldgamestate != Some(gs) {
            v.palette = 0;
        }
        if gs == Phase::Level && self.oldgamestate != Some(Phase::Level) {
            self.viewactivestate = false;
            r.fill_back_screen(v);
        }
        if gs == Phase::Level && !self.am.active && win.width != 320 {
            if self.menu.active || self.menuactivestate || !self.viewactivestate {
                self.borderdrawcount = 3;
            }
            if self.borderdrawcount != 0 {
                r.draw_view_border(v);
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = self.menu.active;
        self.viewactivestate = self.viewactive;
        self.inhelpscreensstate = self.menu.inhelpscreens;
        self.oldgamestate = Some(gs);
        self.wipegamestate = Some(gs);
        if ctx.paused {
            let y = if self.am.active { 4 } else { win.y + 4 };
            gfx::draw_name(v, wad, win.x + (win.width - 68) / 2, y, "M_PAUSE");
        }
        self.menu.drawer(w, ctx, v);
        if wipe {
            r.wipe_end(v, &mut w.rng);
        }
        wipe
    }

    /// Draw the menu over a melt picture (§7).
    pub fn melt_overlay(&mut self, w: &mut World, ctx: &mut UiCtx, v: &mut Video) {
        self.menu.drawer(w, ctx, v);
    }
}
