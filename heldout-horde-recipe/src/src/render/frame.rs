//! One picture in the order of chapter 10 §0.4. OWNER: UI-B agent.
use crate::game::{Game, GameState};
use crate::render::border;
use crate::render::hud_draw;
use crate::render::menu_draw;
use crate::render::video::{Font, Screen};
use crate::render::view::ViewRenderer;
use crate::render::wipe::Wipe;

pub struct Display {
    pub scr: Screen,
    pub view: ViewRenderer,
    pub font: Font,
    pub wipe: Option<Wipe>,
    /// palette number in effect (chapter 10 §1.5)
    pub palette: usize,
    /// the empty status bar (rows 168..200 used)
    pub st_bg: Screen,
    /// the border pattern ("back screen") for the current view size
    pub back: Screen,
    blocks: i32,
    detail: i32,
    size_set: bool,
    /// kind of screen of the last picture for the melt ("wipegamestate"); starts as title page
    wipekind: Option<GameState>,
    /// kind of screen of the last picture for the border ("oldgamestate"); None = forced redraw
    oldkind: Option<GameState>,
    borderdrawcount: i32,
    menuactivestate: bool,
    viewactivestate: bool,
    inhelpstate: bool,
    fullscreen: bool,
    /// local player's number when the program started (face background, chapter 10 §1.2)
    faceback: usize,
    last_time: Option<std::time::Instant>,
}

impl Display {
    pub fn new(g: &Game) -> Display {
        Display {
            scr: Screen::default(),
            view: ViewRenderer::new(g),
            font: Font::load(&g.wad),
            wipe: None,
            palette: 0,
            st_bg: Screen::default(),
            back: Screen::default(),
            blocks: 0,
            detail: 0,
            size_set: false,
            wipekind: Some(GameState::DemoScreen),
            oldkind: None,
            borderdrawcount: 0,
            menuactivestate: false,
            viewactivestate: false,
            inhelpstate: false,
            fullscreen: false,
            faceback: g.consoleplayer,
            last_time: None,
        }
    }

    /// Draws one picture (or starts a melt). Called by the platform layer after a group of tics.
    /// While `melting()`, call `melt_frame` (or `melt_tick`) per refresh instead.
    pub fn display(&mut self, g: &mut Game) {
        // 1. view size / detail
        let blocks = g.ui.cfg.screenblocks.clamp(3, 11);
        let detail = g.ui.cfg.detaillevel.clamp(0, 1);
        if g.ui.menu.setsizeneeded {
            g.ui.menu.setsizeneeded = false;
            g.ui.st.setsizeneeded = true;
        }
        g.ui.st.inhelpscreens = g.ui.menu.active && matches!(g.ui.menu.current, crate::ui::menu::MenuId::Read1 | crate::ui::menu::MenuId::Read2);
        if !self.size_set || blocks != self.blocks || detail != self.detail || g.ui.st.setsizeneeded {
            g.ui.st.setsizeneeded = false;
            self.size_set = true;
            self.blocks = blocks;
            self.detail = detail;
            self.view.set_view_size(blocks, detail);
            self.oldkind = None;
            self.borderdrawcount = 3;
        }
        let (vx, vy, vw, vh) = border::view_window(blocks, detail);
        let kind = g.gamestate;
        // 2. melt?
        let wipe = g.wipe_pending || self.wipekind != Some(kind);
        g.wipe_pending = false;
        let old = if wipe { Some(self.scr.clone()) } else { None };
        let level = kind == GameState::Level && g.gametic != 0;
        let am = g.ui.am.active;
        // 3. border behind message, chat and horde rows
        if level && !am && vw != 320 {
            let mut rows = menu_draw::message_rows(g, &self.font);
            rows.extend(hud_draw::horde_rows(g, &self.font));
            for (y, h) in rows {
                border::restore_border_rows(&self.back, &mut self.scr, y, h, blocks, detail);
            }
        }
        // 4. the screen
        let inhelp = g.ui.st.inhelpscreens;
        match kind {
            GameState::Level => {
                if level {
                    if am {
                        hud_draw::am_drawer(g, &mut self.scr);
                    }
                    let mut redrawsbar = wipe || (vh != 200 && self.fullscreen);
                    if self.inhelpstate && !inhelp {
                        redrawsbar = true;
                    }
                    hud_draw::st_drawer(g, &mut self.scr, &mut self.st_bg, vh == 200, redrawsbar, self.faceback);
                    self.fullscreen = vh == 200;
                }
            }
            GameState::Intermission => hud_draw::wi_drawer(g, &mut self.scr),
            GameState::Finale => hud_draw::f_drawer(g, &mut self.scr, &self.font),
            GameState::DemoScreen => hud_draw::page_drawer(g, &mut self.scr),
        }
        if level && !am {
            self.view.render(g, &mut self.scr);
            self.view.mark_seen(g);
        }
        if level {
            menu_draw::draw_messages(g, &mut self.scr, &self.font);
            hud_draw::horde_drawer(g, &mut self.scr, &self.font);
        }
        // 5. palette 0 for a new kind that isn't a level
        if self.oldkind != Some(kind) && kind != GameState::Level {
            g.ui.st.hw_palette = 0;
        }
        if kind == GameState::Level && self.oldkind != Some(GameState::Level) {
            self.viewactivestate = false;
            self.back = border::make_back_screen(g, blocks);
        }
        // 6. whole border
        let menu = g.ui_menu_active();
        if kind == GameState::Level && !am && vw != 320 {
            if menu || self.menuactivestate || !self.viewactivestate {
                self.borderdrawcount = 3;
            }
            if std::env::var_os("HUD_DEBUG").is_some() { eprintln!("border menu {} mas {} vas {} count {}", menu, self.menuactivestate, self.viewactivestate, self.borderdrawcount); }
            if self.borderdrawcount > 0 {
                border::draw_view_border(&self.back, &mut self.scr, blocks);
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = menu;
        self.viewactivestate = g.viewactive;
        self.inhelpstate = inhelp;
        self.oldkind = Some(kind);
        self.wipekind = Some(kind);
        // 7. pause
        if g.paused {
            let y = if am { 4 } else { vy + 4 };
            if let Some(d) = g.wad.get("M_PAUSE") {
                let d = d.to_vec();
                self.scr.draw_patch(vx + (vw - 68) / 2, y, &d);
            }
        }
        // 8. menus
        menu_draw::draw_menus(g, &mut self.scr, &self.font);
        self.palette = g.ui.st.hw_palette;
        if let Some(old) = old {
            let new = self.scr.clone();
            self.wipe = Some(Wipe::start(g, &old, &new));
            self.scr = old;
        }
        self.dev_dots(g);
    }

    /// -devparm: dots in row 199 for the real time since the last picture (chapter 09 §1.3).
    fn dev_dots(&mut self, g: &Game) {
        if !g.devparm {
            return;
        }
        let now = std::time::Instant::now();
        let tics = match self.last_time {
            Some(t) => (now.duration_since(t).as_secs_f64() * 35.0) as i32,
            None => 0,
        };
        self.last_time = Some(now);
        let n = tics.clamp(0, 20);
        for i in 0..20 {
            self.scr.put(i * 4, 199, if i < n { 255 } else { 0 });
        }
    }

    /// True while a melt runs: then no tics run, and `melt_tick` is called per time step.
    pub fn melting(&self) -> bool {
        self.wipe.is_some()
    }
    pub fn melt_tick(&mut self, tics: i32) {
        if let Some(w) = &mut self.wipe {
            if w.tick(&mut self.scr, tics) {
                self.wipe = None;
            }
        }
    }
    /// One refresh during a melt: `tics` steps (at least 1), then the menu on top (chapter 10 §7).
    pub fn melt_frame(&mut self, g: &Game, tics: i32) {
        self.melt_tick(tics.max(1));
        menu_draw::draw_menus(g, &mut self.scr, &self.font);
        self.dev_dots(g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::*;

    fn game(wad: &str, args: &[&str]) -> Game {
        let home = std::env::var("HOME").unwrap();
        let path = format!("{}/spec/iwads/{}", home, wad);
        let mut a: Vec<String> = vec!["-iwad".into(), path.clone()];
        a.extend(args.iter().map(|s| s.to_string()));
        let mut g = Game::new(Options { args: a }, &path).unwrap();
        g.d_startup();
        g
    }
    fn tick(g: &mut Game, n: i32, cmd: Ticcmd) {
        for _ in 0..n {
            g.netcmds = [cmd; 4];
            g.g_ticker();
        }
    }
    fn shot(d: &mut Display, g: &mut Game, name: &str) {
        d.display(g);
        while d.melting() {
            d.melt_tick(1);
        }
        let pal = crate::render::video::palette_rgb(&g.wad, d.palette, 0);
        let rgb = crate::render::video::to_rgb(&d.scr, &pal);
        let _ = std::fs::create_dir_all("/tmp/uitest");
        crate::render::video::write_png(&format!("/tmp/uitest/{}.png", name), 320, 200, &rgb).unwrap();
    }
    fn fire() -> Ticcmd {
        Ticcmd { buttons: BT_ATTACK, ..Default::default() }
    }

    #[test]
    #[ignore]
    fn scenes_doom1() {
        let mut g = game("freedoom1.wad", &["-warp", "1", "1"]);
        let mut d = Display::new(&g);
        tick(&mut g, 40, Ticcmd::default());
        shot(&mut d, &mut g, "d1_level");
        // automap
        crate::ui::automap::am_responder(&mut g, &crate::ui::Event::KeyDown { code: crate::ui::keys::TAB, ch: 9 });
        tick(&mut g, 2, Ticcmd::default());
        shot(&mut d, &mut g, "d1_automap");
        for c in [b'i', b'd', b'd', b't', b'i', b'd', b'd', b't'] {
            let code = crate::ui::keys::from_ascii(c).unwrap();
            crate::ui::automap::am_responder(&mut g, &crate::ui::Event::KeyDown { code, ch: c });
        }
        crate::ui::automap::am_responder(&mut g, &crate::ui::Event::KeyDown { code: crate::ui::keys::from_ascii(b'g').unwrap(), ch: b'g' });
        crate::ui::automap::am_responder(&mut g, &crate::ui::Event::KeyDown { code: crate::ui::keys::from_ascii(b'm').unwrap(), ch: b'm' });
        tick(&mut g, 2, Ticcmd::default());
        shot(&mut d, &mut g, "d1_automap_cheat");
        crate::ui::automap::am_responder(&mut g, &crate::ui::Event::KeyDown { code: crate::ui::keys::from_ascii(b'0').unwrap(), ch: b'0' });
        tick(&mut g, 2, Ticcmd::default());
        shot(&mut d, &mut g, "d1_automap_big");
        crate::ui::automap::am_responder(&mut g, &crate::ui::Event::KeyDown { code: crate::ui::keys::TAB, ch: 9 });
        // horde
        g.horde_begin(false);
        tick(&mut g, 20, Ticcmd::default());
        shot(&mut d, &mut g, "d1_horde_pause");
        tick(&mut g, 200, Ticcmd::default());
        shot(&mut d, &mut g, "d1_horde_wave");
        g.paused = true;
        shot(&mut d, &mut g, "d1_paused");
        g.paused = false;
        // intermission
        g.g_exit_level();
        tick(&mut g, 1, Ticcmd::default());
        for (i, n) in [(0, 30), (1, 60), (2, 150), (3, 200)] {
            tick(&mut g, n - if i == 0 { 0 } else { 0 }, Ticcmd::default());
            shot(&mut d, &mut g, &format!("d1_inter{}", i));
        }
        tick(&mut g, 1, fire());
        tick(&mut g, 2, Ticcmd::default());
        shot(&mut d, &mut g, "d1_inter_map");
        tick(&mut g, 1, fire());
        tick(&mut g, 4, Ticcmd::default());
        shot(&mut d, &mut g, "d1_inter_end");
        tick(&mut g, 20, Ticcmd::default());
        shot(&mut d, &mut g, "d1_next_level");
        assert_eq!(g.gamemap, 2);
        // finale E1
        g.gamemap = 8;
        g.g_exit_level();
        tick(&mut g, 400, Ticcmd::default());
        shot(&mut d, &mut g, "d1_finale_text");
        tick(&mut g, 2000, Ticcmd::default());
        shot(&mut d, &mut g, "d1_finale_end");
        // E3 bunny
        g.gameepisode = 3;
        g.f_start_finale();
        g.ui.fin.stage = 1;
        g.ui.fin.count = 600;
        shot(&mut d, &mut g, "d1_bunny");
        g.ui.fin.count = 1200;
        shot(&mut d, &mut g, "d1_bunny_end");
    }

    #[test]
    #[ignore]
    fn scenes_doom2() {
        let mut g = game("freedoom2.wad", &[]);
        let mut d = Display::new(&g);
        tick(&mut g, 5, Ticcmd::default());
        shot(&mut d, &mut g, "d2_title");
        let mut g = game("freedoom2.wad", &["-warp", "30"]);
        let mut d = Display::new(&g);
        tick(&mut g, 40, Ticcmd::default());
        g.ui.cfg.screenblocks = 7;
        shot(&mut d, &mut g, "d2_level_small");
        g.ui.cfg.screenblocks = 11;
        shot(&mut d, &mut g, "d2_level_full");
        g.g_exit_level();
        tick(&mut g, 300, Ticcmd::default());
        shot(&mut d, &mut g, "d2_inter");
        tick(&mut g, 1, fire());
        tick(&mut g, 1, Ticcmd::default());
        tick(&mut g, 1, fire());
        tick(&mut g, 3, Ticcmd::default());
        shot(&mut d, &mut g, "d2_inter_end");
        tick(&mut g, 20, Ticcmd::default());
        shot(&mut d, &mut g, "d2_text");
        assert_eq!(g.gamestate, GameState::Finale);
        tick(&mut g, 1000, Ticcmd::default());
        shot(&mut d, &mut g, "d2_text_late");
        tick(&mut g, 1, fire());
        tick(&mut g, 40, Ticcmd::default());
        shot(&mut d, &mut g, "d2_cast");
        for k in 0..6 {
            crate::ui::finale::f_responder(&mut g, &crate::ui::Event::KeyDown { code: 57, ch: b' ' });
            tick(&mut g, 150, Ticcmd::default());
            shot(&mut d, &mut g, &format!("d2_cast{}", k));
        }
    }

    #[test]
    #[ignore]
    fn scenes_net() {
        for dm in [0, 1] {
            let mut g = game("freedoom2.wad", &["-warp", "2"]);
            let mut d = Display::new(&g);
            tick(&mut g, 10, Ticcmd::default());
            g.g_exit_level();
            tick(&mut g, 1, Ticcmd::default());
            g.netgame = true;
            g.deathmatch = dm;
            g.playeringame[1] = true;
            g.wminfo.plyr[1].in_ = true;
            g.wminfo.plyr[0].frags = [0, 3, 0, 0];
            g.wminfo.plyr[1].frags = [-2, 1, 0, 0];
            g.wminfo.plyr[1].skills = 3;
            g.wi_start();
            for k in 0..3 {
                for _ in 0..80 {
                    g.wi_ticker();
                }
                shot(&mut d, &mut g, &format!("net{}_{}", dm, k));
            }
        }
    }
}
