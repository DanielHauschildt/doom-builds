// Status bar, messages, automap, menus, intermission, finale (chapter 10).
// The screen melt pixel work and the view border are in render.rs; this module only decides when they happen.
#![allow(dead_code)]
use crate::defs::*;
use crate::game::Game;

mod am;
mod draw;
mod finale;
mod hu;
mod menu;
mod st;
mod wi;

pub use draw::*;

#[derive(Default)]
pub struct Ui {
    // ---- settings (set by the platform before ui_init) ----
    /// 3..11
    pub screenblocks: i32,
    /// 0 high, 1 low
    pub detaillevel: i32,
    pub show_messages: bool,
    pub chat_macros: [String; 10],

    // ---- font (§0.3) ----
    pub(crate) font: Vec<usize>,
    pub(crate) font_height: i32,

    // ---- picture order (§0.4) ----
    /// kind of screen of the last picture (None = forced melt)
    wipegamestate: Option<GameState>,
    /// kind of screen of the last picture for palette/border purposes (None after a view size change)
    oldgamestate: Option<GameState>,
    setsizeneeded: bool,
    borderdrawcount: i32,
    menuactivestate: bool,
    viewactivestate: bool,
    pub(crate) inhelpscreens: bool,
    inhelpscreensstate: bool,
    fullscreen: bool,
    /// border pattern behind the texts (§0.5), with the view geometry it was made for
    backscreen: Vec<u8>,
    backscreen_geom: (i32, i32, i32, i32),

    pub(crate) st: st::StState,
    pub(crate) hu: hu::HuState,
    pub(crate) am: am::AmState,
    pub(crate) menu: menu::MenuState,
    pub(crate) wi: wi::WiState,
    pub(crate) fi: finale::FinaleState,

    // debug hooks
    dbg_shots: Vec<i32>,
    dbg_keys: Vec<(i32, i32)>,
    dbg_loaded: bool,
    initialized: bool,
    dbg_drawall: bool,
}

impl Game {
    /// once at startup (after r_init)
    pub fn ui_init(&mut self) {
        self.ui.initialized = true;
        if self.ui.screenblocks == 0 {
            self.ui.screenblocks = 9;
        }
        self.ui.screenblocks = self.ui.screenblocks.clamp(3, 11);
        self.ui.detaillevel = self.ui.detaillevel.clamp(0, 1);
        for i in 0..10 {
            if self.ui.chat_macros[i].is_empty() {
                self.ui.chat_macros[i] = self.text(&format!("chat macro {}", i));
            }
        }
        // font
        let mut font = Vec::with_capacity(63);
        for c in 33..=95 {
            font.push(self.lump_num(&format!("STCFN{:03}", c)));
        }
        self.ui.font = font;
        self.ui.font_height = patch_dims(self.wad.data(self.ui.font[0])).1;
        self.ui.wipegamestate = Some(GameState::DemoScreen);
        self.ui.oldgamestate = None;
        self.st_init();
        self.hu_init();
        self.am_init();
        self.m_init();
        let (b, d) = (self.ui.screenblocks, self.ui.detaillevel);
        self.r_set_view_size(b, d);
        self.ui.setsizeneeded = true;
    }

    /// called by the menu when the view size or detail changes (§0.4 step 1, §0.5)
    pub(crate) fn ui_set_view_size(&mut self) {
        let (b, d) = (self.ui.screenblocks, self.ui.detaillevel);
        self.r_set_view_size(b, d);
        self.ui.setsizeneeded = true;
    }

    /// (x, y, width, height, detailshift) of the 3D view
    pub(crate) fn view_geom(&self) -> (i32, i32, i32, i32, i32) {
        let v = &self.view;
        if v.scaledviewwidth > 0 && v.viewheight > 0 {
            return (v.viewwindowx, v.viewwindowy, v.scaledviewwidth, v.viewheight, v.detailshift);
        }
        // the renderer hasn't set it (yet): compute it as chapter 09 does
        let blocks = self.ui.screenblocks.clamp(3, 11);
        let (w, h) = if blocks == 11 { (320, 200) } else { (blocks * 32, (blocks * 168 / 10) & !7) };
        let x = (320 - w) >> 1;
        let y = if w == 320 { 0 } else { (168 - h) >> 1 };
        (x, y, w, h, self.ui.detaillevel)
    }

    /// draws the whole frame into self.screen (chapter 10 §0.4). Returns true if a screen melt must run
    /// (then wipe_start was called before drawing and wipe_end after).
    pub fn d_display(&mut self) -> bool {
        if !self.ui.initialized {
            self.ui_init();
        }
        let mut redrawsbar = false;
        // 1. a changed view size takes effect
        if self.ui.setsizeneeded {
            self.ui.setsizeneeded = false;
            self.ui.oldgamestate = None;
            self.ui.borderdrawcount = 3;
        }
        // 2. melt
        let wipe = self.wipe_pending || self.wipegamestate_force || self.ui.wipegamestate != Some(self.gamestate);
        self.wipe_pending = false;
        self.wipegamestate_force = false;
        if wipe {
            self.wipe_start();
        }
        let level = self.gamestate == GameState::Level;
        let (vx, vy, vw, vh, _) = self.view_geom();
        // 3. restore the border behind the texts
        if level && self.gametic != 0 {
            self.hu_erase();
        }
        // 4. the screen
        match self.gamestate {
            GameState::Level => {
                if self.gametic != 0 {
                    if self.automapactive {
                        self.am_drawer();
                    }
                    if wipe || (vh != 200 && self.ui.fullscreen) {
                        redrawsbar = true;
                    }
                    if self.ui.inhelpscreensstate && !self.ui.inhelpscreens {
                        redrawsbar = true;
                    }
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
        if level && self.gametic != 0 {
            self.hu_drawer();
        }
        // 5. palette 0 for a new kind of screen that isn't a level
        if Some(self.gamestate) != self.ui.oldgamestate && !level {
            self.palette_index = 0;
        }
        if level && self.ui.oldgamestate != Some(GameState::Level) {
            self.ui.viewactivestate = false;
        }
        // 6. the view border
        if level && !self.automapactive && vw != 320 {
            if self.menuactive || self.ui.menuactivestate || !self.ui.viewactivestate {
                self.ui.borderdrawcount = 3;
            }
            if self.ui.borderdrawcount > 0 {
                self.r_draw_view_border();
                self.ui.borderdrawcount -= 1;
            }
        }
        self.ui.menuactivestate = self.menuactive;
        self.ui.viewactivestate = self.viewactive;
        self.ui.inhelpscreensstate = self.ui.inhelpscreens;
        self.ui.oldgamestate = Some(self.gamestate);
        self.ui.wipegamestate = Some(self.gamestate);
        // 7. pause
        if self.paused {
            let y = if self.automapactive { 4 } else { vy + 4 };
            self.draw_patch_name(vx + (vw - 68) / 2, y, "M_PAUSE");
        }
        // 8. menu
        self.m_drawer();
        if wipe {
            self.wipe_end();
        }
        wipe
    }

    /// the border pattern of chapter 09 §14.1, for restoring the strips behind the texts (§0.5)
    pub(crate) fn ensure_backscreen(&mut self) {
        let (vx, vy, vw, vh, _) = self.view_geom();
        let geom = (vx, vy, vw, vh);
        if self.ui.backscreen.len() == 320 * 200 && self.ui.backscreen_geom == geom {
            return;
        }
        self.ui.backscreen_geom = geom;
        let mut buf = vec![0u8; 320 * 200];
        if vw < 320 {
            let flat = if self.is_commercial() { "GRNROCK" } else { "FLOOR7_2" };
            if let Some(l) = self.wad.check(flat) {
                let src = self.wad.data(l);
                if src.len() >= 4096 {
                    for y in 0..168usize {
                        for x in 0..320usize {
                            buf[y * 320 + x] = src[((y & 63) << 6) + (x & 63)];
                        }
                    }
                }
            }
            let put = |g: &Game, buf: &mut Vec<u8>, name: &str, x: i32, y: i32| {
                if let Some(l) = g.wad.check(name) {
                    draw_patch_buf(buf, 320, 200, x, y, g.wad.data(l), false, false);
                }
            };
            let mut x = vx;
            while x < vx + vw {
                put(self, &mut buf, "BRDR_T", x, vy - 8);
                put(self, &mut buf, "BRDR_B", x, vy + vh);
                x += 8;
            }
            let mut y = vy;
            while y < vy + vh {
                put(self, &mut buf, "BRDR_L", vx - 8, y);
                put(self, &mut buf, "BRDR_R", vx + vw, y);
                y += 8;
            }
            put(self, &mut buf, "BRDR_TL", vx - 8, vy - 8);
            put(self, &mut buf, "BRDR_TR", vx + vw, vy - 8);
            put(self, &mut buf, "BRDR_BL", vx - 8, vy + vh);
            put(self, &mut buf, "BRDR_BR", vx + vw, vy + vh);
        }
        self.ui.backscreen = buf;
    }

    /// copies `count` pixels at `ofs` from the border pattern to the screen (R_VideoErase)
    pub(crate) fn video_erase(&mut self, ofs: i32, count: i32) {
        if count <= 0 || ofs < 0 {
            return;
        }
        let a = ofs as usize;
        let b = ((ofs + count) as usize).min(320 * 200);
        if a >= b {
            return;
        }
        self.screen[a..b].copy_from_slice(&self.ui.backscreen[a..b]);
    }

    /// a key or other report from the debug hook, and the picture dump (UMBRA_UISHOT / UMBRA_UIKEYS)
    pub(crate) fn ui_debug_tic(&mut self) {
        if !self.ui.dbg_loaded {
            self.ui.dbg_loaded = true;
            self.ui.dbg_drawall = std::env::var("UMBRA_UIDRAWALL").is_ok();
            if let Ok(v) = std::env::var("UMBRA_UISHOT") {
                self.ui.dbg_shots = v.split(',').filter_map(|s| s.trim().parse().ok()).collect();
            }
            if let Ok(v) = std::env::var("UMBRA_UIKEYS") {
                // "tic:key,tic:key"; key is a number or a single character
                for part in v.split(',') {
                    let mut it = part.splitn(2, ':');
                    let t = it.next().and_then(|s| s.trim().parse::<i32>().ok());
                    let k = it.next().map(|s| s.trim().to_string());
                    if let (Some(t), Some(k)) = (t, k) {
                        let key = match k.parse::<i32>() {
                            Ok(n) if k.len() == 1 && n >= 0 => b'0' as i32 + n,
                            Ok(n) => n,
                            Err(_) => k.bytes().next().unwrap_or(0) as i32,
                        };
                        self.ui.dbg_keys.push((t, key));
                    }
                }
            }
        }
        if self.ui.dbg_shots.is_empty() && self.ui.dbg_keys.is_empty() && !self.ui.dbg_drawall {
            return;
        }
        if !self.ui.initialized {
            // the platform hasn't initialized the interface (headless run): do it now, as at startup
            self.ui_init();
            if self.gamestate == GameState::Level && self.players[self.consoleplayer].mo.is_some() {
                self.st_start();
                self.hu_start();
            }
        }
        let tic = self.gametic;
        // a key goes down at its tic and up one tic later; key -1 completes the level, -2 quits
        let ups: Vec<i32> = self.ui.dbg_keys.iter().filter(|(t, k)| *t + 1 == tic && *k >= 0).map(|(_, k)| *k).collect();
        for k in ups {
            let ev = crate::input::Event::key(false, k);
            self.responder(&ev);
        }
        let keys: Vec<i32> = self.ui.dbg_keys.iter().filter(|(t, _)| *t == tic).map(|(_, k)| *k).collect();
        for k in keys {
            match k {
                -1 => self.exit_level(),
                -2 => self.quit_with(String::new(), 0),
                -3 => self.secret_exit_level(),
                _ => {
                    let ev = crate::input::Event::key(true, k);
                    self.responder(&ev);
                }
            }
        }
        if self.ui.dbg_drawall && !self.ui.dbg_shots.contains(&tic) {
            self.d_display();
        }
        if self.ui.dbg_shots.contains(&tic) {
            self.d_display();
            let dir = std::env::var("UMBRA_UISHOT_DIR").unwrap_or_else(|_| "/tmp".to_string());
            let path = format!("{}/uishot_{:06}.png", dir, tic);
            let pal: Vec<u8> = if self.gfx.playpal.len() >= 768 { self.gfx.playpal[0..768].to_vec() } else { (0..768).map(|i| (i / 3) as u8).collect() };
            let mut rgb = Vec::with_capacity(320 * 200 * 3);
            for &p in &self.screen {
                let i = p as usize * 3;
                rgb.extend_from_slice(&pal[i..i + 3]);
            }
            if let Err(e) = std::fs::write(&path, draw::encode_png(320, 200, &rgb)) {
                eprintln!("uishot: {}", e);
            } else {
                eprintln!("uishot: wrote {} (state {:?}, palette {})", path, self.gamestate, self.palette_index);
            }
        }
    }
}
