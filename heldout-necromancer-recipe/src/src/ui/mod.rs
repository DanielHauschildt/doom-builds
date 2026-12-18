//! Status bar, messages, automap, menus, intermission, finale, melt (chapter 10).
//! Each submodule owns its state struct and its `impl Game` functions.
use crate::defs::*;
use crate::game::Game;
use crate::video::{patch_header, SCREENWIDTH};

pub mod am;
pub mod finale;
pub mod hu;
pub mod menu;
pub mod st;
pub mod wi;
pub mod wipe;

pub struct Ui {
    pub st: st::State,
    pub hu: hu::State,
    pub am: am::State,
    pub menu: menu::State,
    pub wi: wi::State,
    pub finale: finale::State,
    pub wipe: wipe::State,

    /// Set by the menu while it draws a help page (chapter 10 §4.6); read by §1.2 ("second picture after a help page").
    /// The menu should set it to false at the start of `m_drawer` and true when it draws a help page.
    pub inhelpscreens: bool,

    // ---- bookkeeping of chapter 10 §0.4 / chapter 09 §14 between pictures ----
    /// Font lumps `stcfn033`..`stcfn095` (§0.3).
    pub font: Vec<usize>,
    /// Kind of screen of the last picture; None = "none" (forces palette 0 / view border).
    pub oldgamestate: Option<GameState>,
    /// Kind of screen for the melt check; None = a rule asks for a melt. Starts as "title page".
    pub wipegamestate: Option<GameState>,
    pub viewactivestate: bool,
    pub menuactivestate: bool,
    pub inhelpscreensstate: bool,
    /// The last level picture had a full-screen view.
    pub fullscreen: bool,
    /// Pictures that still paint the whole view border (chapter 09 §14.1).
    pub borderdrawcount: i32,
    /// Real-time tic of the last picture, for the `-devparm` dots (chapter 09 §1.3).
    pub devparm_lasttic: i64,
}

impl Default for Ui {
    fn default() -> Ui {
        Ui {
            st: Default::default(),
            hu: Default::default(),
            am: Default::default(),
            menu: Default::default(),
            wi: Default::default(),
            finale: Default::default(),
            wipe: Default::default(),
            inhelpscreens: false,
            font: Vec::new(),
            oldgamestate: None,
            wipegamestate: Some(GameState::DemoScreen),
            viewactivestate: false,
            menuactivestate: false,
            inhelpscreensstate: false,
            fullscreen: false,
            borderdrawcount: 0,
            devparm_lasttic: 0,
        }
    }
}

/// Width of a picture lump.
pub fn patch_width(p: &[u8]) -> i32 { patch_header(p).0 }
/// Height of a picture lump.
pub fn patch_height(p: &[u8]) -> i32 { patch_header(p).1 }

impl Game {
    /// Keeps the flags that the menu/settings code and the message code share in step
    /// (they were written separately). Called after events and before each picture.
    pub fn ui_glue(&mut self) {
        self.ui.hu.show_messages = self.input.cfg.show_messages != 0;
        if self.ui.menu.message_priority {
            self.ui.hu.message_priority = true;
            self.ui.menu.message_priority = false;
        }
        self.ui.menu.chat_on = self.ui.hu.chat_on;
        self.ui.inhelpscreens = self.ui.menu.inhelpscreens;
    }

    pub fn level_setup_hook(&mut self) { self.r_level_setup(); }

    /// Once at startup after data and settings are loaded.
    pub fn ui_init(&mut self) {
        let mut font = Vec::with_capacity(63);
        for c in 33..=95 {
            font.push(self.wad.get_num(&format!("STCFN{:03}", c)));
        }
        self.ui.font = font;
        self.st_init();
        self.m_init();
    }
    /// Once per time step, before the command is made (chapter 01 §3.5).
    pub fn menu_ticker(&mut self) { self.m_ticker(); }

    // ---------- font (§0.3) ----------
    /// The font lump of a character (small letters as capitals), None if it draws nothing.
    pub fn font_lump(&self, c: u8) -> Option<usize> {
        let c = c.to_ascii_uppercase();
        if (33..=95).contains(&c) { Some(self.ui.font[(c - 33) as usize]) } else { None }
    }
    /// Font height: the height of `!`.
    pub fn font_height(&self) -> i32 { patch_height(&self.wad.lump(self.ui.font[0])) }
    /// Width of a text by §0.3.
    pub fn text_width(&self, s: &str) -> i32 {
        s.bytes().map(|c| match self.font_lump(c) { Some(l) => patch_width(&self.wad.lump(l)), None => 4 }).sum()
    }
    pub fn lump_width(&self, name: &str) -> i32 { patch_width(&self.wad.lump_name(name)) }
    pub fn lump_height(&self, name: &str) -> i32 { patch_height(&self.wad.lump_name(name)) }

    /// Draws one picture into self.video.screen (chapter 10 §0.4). Returns true if a melt starts with it;
    /// the 320 display draws of the melt are already made then (chapter 09 §14.2).
    ///
    /// The view-border counter follows chapter 09 §14.1 (it is kept here because chapter 10 §0.4 step 6 decides
    /// when the border is painted): "automap hides the view" is looked at as it was at the previous picture.
    pub fn d_display(&mut self) -> bool {
        let mut redrawsbar = false;
        // 1. view size
        if self.r_execute_set_view_size() {
            self.ui.oldgamestate = None;
            self.ui.borderdrawcount = 3;
        }
        // 2. melt?
        if self.wipe_pending {
            // chapter 01 §4.2: a level start always melts, also from level to level.
            self.wipe_pending = false;
            self.ui.wipegamestate = None;
        }
        let gs = self.gamestate;
        let level = gs == GameState::Level;
        let wipe = Some(gs) != self.ui.wipegamestate;
        if wipe { self.wipe_start_screen(); }
        // 3. border behind message and chat
        if level && self.gametic != 0 { self.hu_erase(); }
        // 4. the screen
        match gs {
            GameState::Level => {
                if self.gametic != 0 {
                    if self.automapactive { self.am_drawer(); }
                    let vh = self.r_view_window().3;
                    if wipe || (vh != 200 && self.ui.fullscreen) { redrawsbar = true; }
                    if self.ui.inhelpscreensstate && !self.ui.inhelpscreens { redrawsbar = true; }
                    self.st_drawer(vh == 200, redrawsbar);
                    self.ui.fullscreen = vh == 200;
                }
            }
            GameState::Intermission => self.wi_drawer(),
            GameState::Finale => self.f_drawer(),
            GameState::DemoScreen => {
                let name = self.pagename.clone();
                self.draw_patch_name(0, 0, &name);
            }
        }
        if level && !self.automapactive && self.gametic != 0 {
            let dp = self.displayplayer;
            self.r_render_player_view(dp);
        }
        if level && self.gametic != 0 { self.hu_drawer(); }
        // 5. palette 0 for a new kind of screen that isn't a level
        if Some(gs) != self.ui.oldgamestate && !level { self.video.palette = 0; }
        // 6. view border
        if level && self.ui.oldgamestate != Some(GameState::Level) { self.ui.viewactivestate = false; }
        let (vx, vy, vw, _vh) = self.r_view_window();
        if level && !self.automapactive && vw != SCREENWIDTH as i32 {
            if self.menuactive || self.ui.menuactivestate || !self.ui.viewactivestate { self.ui.borderdrawcount = 3; }
            if self.ui.borderdrawcount > 0 {
                self.r_draw_view_border();
                self.ui.borderdrawcount -= 1;
            }
        }
        self.ui.menuactivestate = self.menuactive;
        self.ui.viewactivestate = !self.automap_hides_view;
        self.ui.inhelpscreensstate = self.ui.inhelpscreens;
        self.ui.oldgamestate = Some(gs);
        self.ui.wipegamestate = Some(gs);
        // 7. pause sign
        if self.paused {
            let y = if self.automapactive { 4 } else { vy + 4 };
            self.draw_patch_name(vx + (vw - 68) / 2, y, "M_PAUSE");
        }
        // 8. menu
        self.m_drawer();
        if wipe {
            self.wipe_end_screen();
        } else {
            self.draw_devparm_dots();
        }
        wipe
    }

    /// Makes `tics` melt steps, draws the menu over it. Returns true when the melt is over.
    pub fn d_wipe_step(&mut self, tics: i32) -> bool {
        let done = self.wipe_do_melt(tics);
        self.m_drawer();
        self.draw_devparm_dots();
        done
    }

    /// Chapter 09 §1.3: with `-devparm`, 20 dots in row 199 show the real tics since the last picture.
    fn draw_devparm_dots(&mut self) {
        if !self.devparm { return; }
        let now = (crate::sys::now_ms() * 35 / 1000) as i64;
        let tics = (now - self.ui.devparm_lasttic).clamp(0, 20) as usize;
        self.ui.devparm_lasttic = now;
        let row = 199 * SCREENWIDTH;
        for i in 0..20 {
            self.video.screen[row + i * 4] = if i < tics { 255 } else { 0 };
        }
    }
}
