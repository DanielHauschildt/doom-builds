//! Everything drawn over the 3D view and the other screens (chapter 10). No SDL.

mod automap;
mod finale;
mod gfx;
mod hud;
mod intermission;
mod menu;
mod stbar;
mod test;

use crate::draw::render::Renderer;
use crate::game::input::{Config, InputEvent};
use crate::game::*;

pub use test::ui_test;

/// A running screen melt (§7).
struct Melt {
    old: Vec<u8>,
    new: Vec<u8>,
    y: Vec<i32>,
}

pub struct Ui {
    pub config: Config,
    pub quit_requested: bool,
    /// Time to wait after `quit_requested` before the program ends (the quit sound plays meanwhile).
    pub quit_delay_ms: u32,
    font: gfx::Font,
    st: stbar::StatusBar,
    hud: hud::Hud,
    am: automap::Automap,
    menu: menu::Menu,
    // settings
    show_messages: bool,
    detail: i32,
    screenblocks: i32,
    mouse_sensitivity: i32,
    usegamma: usize,
    // display state (§0.4)
    first_display: bool,
    wipegamestate: Option<GameState>,
    oldgamestate: Option<GameState>,
    fullscreen: bool,
    borderdrawcount: i32,
    menuactivestate: bool,
    viewactivestate: bool,
    inhelpscreensstate: bool,
    palette: usize,
    melt: Option<Melt>,
    /// A new or loaded game closed the automap: the cheats get their key 0 when it opens next.
    am_feed_pending: bool,
}

impl Ui {
    pub fn new(game: &mut Game, config: Config) -> Ui {
        let show_messages = config.get("show_messages") != 0;
        let detail = config.get("detaillevel").clamp(0, 1);
        let screenblocks = config.get("screenblocks").clamp(3, 11);
        let mouse_sensitivity = config.get("mouse_sensitivity").clamp(0, 9);
        let usegamma = config.get("usegamma").clamp(0, 4) as usize;
        game.sound.sfx_volume = config.get("sfx_volume").clamp(0, 15);
        game.sound.music_volume = config.get("music_volume").clamp(0, 15);
        game.input.mouse_sensitivity = mouse_sensitivity;
        let ui = Ui {
            font: gfx::Font::load(game),
            st: stbar::StatusBar::new(game),
            hud: hud::Hud::new(&config, game),
            am: automap::Automap::new(),
            menu: menu::Menu::new(game),
            config,
            quit_requested: false,
            quit_delay_ms: 0,
            show_messages,
            detail,
            screenblocks,
            mouse_sensitivity,
            usegamma,
            first_display: true,
            wipegamestate: Some(GameState::DemoScreen),
            oldgamestate: None,
            fullscreen: false,
            borderdrawcount: 0,
            menuactivestate: false,
            viewactivestate: false,
            inhelpscreensstate: false,
            palette: 0,
            melt: None,
            am_feed_pending: false,
        };
        game.menuactive = false;
        ui
    }

    pub fn gamma(&self) -> usize {
        self.usegamma
    }

    pub fn menu_active(&self) -> bool {
        self.menu.active
    }

    pub fn automap_active(&self) -> bool {
        self.am.active
    }

    /// The chat character for the next command (§2.4); the frontend puts it into the command's `chatchar`.
    pub fn take_chat_char(&mut self) -> u8 {
        self.hud.dequeue_chat_char()
    }

    fn sync(&self, game: &mut Game) {
        game.menuactive = self.menu.active;
    }

    /// AM_Stop with the key 0 for the cheats (§3.2).
    fn am_stop(&mut self, game: &mut Game) {
        self.am.stop();
        self.feed_cheats_zero(game);
    }

    fn feed_cheats_zero(&mut self, game: &mut Game) {
        let gs = game.gamestate;
        game.gamestate = GameState::Level;
        game.cheat_responder(0);
        game.gamestate = gs;
    }

    fn am_open(&mut self, game: &mut Game) {
        if self.am.start(game) || self.am_feed_pending {
            self.feed_cheats_zero(game);
        }
        self.am_feed_pending = false;
        game.viewactive = false;
        self.st.firsttime = true;
    }

    /// The requests the game leaves for the parts that show things.
    fn process_hooks(&mut self, game: &mut Game) {
        if game.automap_close_request {
            game.automap_close_request = false;
            if self.am.active {
                let c = game.consoleplayer;
                let new_game = game.gamestate == GameState::Level && game.players[c].playerstate != PlayerState::Dead;
                if new_game {
                    self.am.close_silently();
                    self.am_feed_pending = true;
                } else {
                    self.am_stop(game);
                }
            }
        }
        if game.st_start_pending {
            game.st_start_pending = false;
            self.st.start(game);
            self.palette = 0;
        }
        if game.hu_start_pending {
            game.hu_start_pending = false;
            self.hud.start(game);
        }
        if game.wipe_request {
            game.wipe_request = false;
            self.wipegamestate = None;
        }
    }

    /// One input report, in the order of ch01 §2.2. Returns true if used.
    pub fn responder(&mut self, game: &mut Game, renderer: &mut Renderer, ev: InputEvent) -> bool {
        self.process_hooks(game);
        let r = self.responder_inner(game, renderer, ev);
        self.sync(game);
        r
    }

    fn responder_inner(&mut self, game: &mut Game, renderer: &mut Renderer, ev: InputEvent) -> bool {
        if let InputEvent::KeyDown(k) = ev {
            if k == crate::game::input::KEY_PRTSCR {
                if game.gameaction == GameAction::Nothing {
                    game.gameaction = GameAction::Screenshot;
                }
                return true;
            }
        }
        if self.menu_responder(game, renderer, &ev) {
            return true;
        }
        if let InputEvent::KeyDown(k) = ev {
            if game.gamestate == GameState::Level && k == game.input.key_spy && (game.gl.singledemo || game.deathmatch == 0) {
                game.spy_key();
                return true;
            }
        }
        if game.gameaction == GameAction::Nothing && !game.gl.singledemo && (game.gl.demoplayback || game.gamestate == GameState::DemoScreen) {
            let open = match ev {
                InputEvent::KeyDown(_) => true,
                InputEvent::Mouse { buttons, .. } => buttons != 0,
                InputEvent::Joystick { buttons, .. } => buttons != 0,
                InputEvent::KeyUp(_) => false,
            };
            if open {
                self.menu.start_control_panel();
            }
            return true;
        }
        if game.gamestate == GameState::Level {
            if self.hud.responder(game, &ev) {
                return true;
            }
            if let InputEvent::KeyDown(k) = ev {
                if (0..256).contains(&k) {
                    game.cheat_responder(k as u8);
                }
            }
            if !self.am.active {
                if let InputEvent::KeyDown(k) = ev {
                    if k == crate::game::input::KEY_TAB {
                        self.am_open(game);
                        return true;
                    }
                }
            } else {
                let (used, _closed) = self.am.responder(game, &ev);
                if !self.am.active {
                    // closed with its key: AM_Stop feeds the cheats
                    self.feed_cheats_zero(game);
                }
                if used {
                    return true;
                }
            }
        }
        if game.gamestate == GameState::Finale {
            if let InputEvent::KeyDown(_) = ev {
                if game.f_cast_responder() {
                    return true;
                }
            }
        }
        false
    }

    /// Once per time step before the command is made.
    pub fn menu_ticker(&mut self, game: &mut Game) {
        self.menu.ticker();
        self.sync(game);
    }

    /// After each game tic: status bar, automap and messages of a level.
    pub fn ticker(&mut self, game: &mut Game) {
        self.process_hooks(game);
        if game.gamestate == GameState::Level {
            self.st.ticker(game);
            self.am.ticker(game);
            self.hud.ticker(game, self.show_messages);
        }
        self.sync(game);
    }

    pub fn melt_active(&self) -> bool {
        self.melt.is_some()
    }

    /// Draws one complete picture (§0.4). Returns the palette to show.
    pub fn display(&mut self, game: &mut Game, renderer: &mut Renderer, screen: &mut Vec<u8>) -> usize {
        self.process_hooks(game);
        if screen.len() != 320 * 200 {
            screen.resize(320 * 200, 0);
        }
        if self.first_display {
            self.first_display = false;
            renderer.set_view_size(self.screenblocks, self.detail);
        }
        // 1. view size
        if renderer.execute_set_view_size() {
            self.oldgamestate = None;
            self.borderdrawcount = 3;
        }
        // 2. melt?
        let gs = game.gamestate;
        let wipe = self.wipegamestate != Some(gs);
        let old = if wipe { Some(screen.clone()) } else { None };
        let (vx, vy, vw, vh) = renderer.view_window();
        let level = gs == GameState::Level && game.gametic != 0;
        // 3. strips behind message and chat
        if level && !self.am.active && vx != 0 {
            let fh = self.font.height;
            renderer.restore_border_rows(game, screen, 0, fh + 1);
            renderer.restore_border_rows(game, screen, fh + 1, fh + 1);
        }
        // 4. the screen
        match gs {
            GameState::Level => {
                if level {
                    if self.am.active {
                        self.am.drawer(game, screen);
                    }
                    let mut redrawsbar = wipe || (vh != 200 && self.fullscreen);
                    if self.inhelpscreensstate && !self.menu.inhelpscreens {
                        redrawsbar = true;
                    }
                    self.st.drawer(game, screen, vh == 200, redrawsbar, self.am.active);
                    if let Some(p) = self.st.palette_stuff(game) {
                        self.palette = p;
                    }
                    self.fullscreen = vh == 200;
                }
            }
            GameState::Intermission => intermission::drawer(game, screen),
            GameState::Finale => finale::drawer(game, &self.font, screen),
            GameState::DemoScreen => finale::page_drawer(game, screen),
        }
        if level && !self.am.active {
            let dp = game.displayplayer;
            renderer.render_player_view(game, dp, screen);
        }
        if level {
            self.hud.drawer(game, &self.font, screen, self.am.active);
        }
        // 5. palette 0 for a new kind of screen
        if Some(gs) != self.oldgamestate && gs != GameState::Level {
            self.palette = 0;
            self.st.palette = -1;
        }
        // 6. view border
        if gs == GameState::Level && self.oldgamestate != Some(GameState::Level) {
            self.viewactivestate = false;
        }
        if gs == GameState::Level && !self.am.active && vw != 320 {
            if self.menu.active || self.menuactivestate || !self.viewactivestate {
                self.borderdrawcount = 3;
            }
            if self.borderdrawcount > 0 {
                renderer.draw_view_border(game, screen);
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = self.menu.active;
        self.viewactivestate = game.viewactive;
        self.inhelpscreensstate = self.menu.inhelpscreens;
        self.oldgamestate = Some(gs);
        self.wipegamestate = Some(gs);
        // 7. pause
        if game.paused {
            let y = if self.am.active { 4 } else { vy + 4 };
            gfx::draw(screen, game, vx + (vw - 68) / 2, y, "M_PAUSE");
        }
        // 8. menu
        self.menu_drawer(game, screen);
        if let Some(old) = old {
            let new = screen.clone();
            let mut y = vec![0i32; 320];
            y[0] = -(game.rng.m_random() % 16);
            for i in 1..320 {
                let r = (game.rng.m_random() % 3) - 1;
                y[i] = y[i - 1] + r;
                if y[i] > 0 {
                    y[i] = 0;
                } else if y[i] == -16 {
                    y[i] = -15;
                }
            }
            y.truncate(160);
            screen.copy_from_slice(&old);
            self.melt = Some(Melt { old, new, y });
        }
        self.sync(game);
        self.palette
    }

    /// Advances a running melt by `tics` steps and writes the picture. Returns true when it is finished.
    pub fn melt_tick(&mut self, game: &mut Game, screen: &mut Vec<u8>, tics: i32) -> bool {
        let Some(m) = self.melt.as_mut() else {
            return true;
        };
        if screen.len() != 320 * 200 {
            screen.resize(320 * 200, 0);
        }
        let mut done = true;
        for _ in 0..tics.max(1) {
            for i in 0..160 {
                let v = m.y[i];
                if v < 0 {
                    m.y[i] += 1;
                    done = false;
                } else if v < 200 {
                    let mut dy = if v < 16 { v + 1 } else { 8 };
                    if v + dy >= 200 {
                        dy = 200 - v;
                    }
                    let nv = v + dy;
                    for x in [2 * i, 2 * i + 1] {
                        for row in 0..nv as usize {
                            screen[row * 320 + x] = m.new[row * 320 + x];
                        }
                        for row in nv as usize..200 {
                            screen[row * 320 + x] = m.old[(row - nv as usize) * 320 + x];
                        }
                    }
                    m.y[i] = nv;
                    done = false;
                }
            }
        }
        self.menu_drawer(game, screen);
        if done {
            self.melt = None;
        }
        done
    }
}
