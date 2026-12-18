//! The picture: order of drawing, view border, pause sign, screen melt (chapter 10 §0.4, §0.5, §7; chapter 09 §14).
//!
//! How the platform drives it (chapter 01 §3.5):
//! - For each new time step: hand the waiting reports to `crate::ui::responder`, then call
//!   `crate::ui::menu::ticker(g)`, then make a command. Run the waiting tics, update sounds, then call
//!   `display(g, f, 0)` and show `f.screen` with palette `f.palette`.
//! - If `display` returns true (`f.wiping`), a melt runs: until it returns false, run no tics, make no
//!   commands, don't call the menu ticker and leave reports waiting; call `display(g, f, n)` with the number
//!   `n` of 35ths of a second that passed since the previous call (it makes at least one step), and show
//!   `f.screen` after each call. The call that returns false still shows a picture.
//! - Headless runs may simply call `display(g, f, 1)` until it returns false.
use crate::game::*;
use crate::input::Settings;
use crate::render::Renderer;
use crate::ui::{automap, font, hud, menu, stbar};
use crate::video::{Screen, SCREENHEIGHT, SCREENWIDTH};

/// Front-end state that isn't part of the game.
pub struct Frontend {
    pub screen: Screen,
    pub renderer: Renderer,
    pub settings: Settings,
    /// set by the menu when the settings file should be written
    pub settings_dirty: bool,
    /// true while a melt runs (no tics, no commands)
    pub wiping: bool,
    /// -devparm
    pub devparm: bool,
    /// palette number in effect (0..13), chosen by the status bar
    pub palette: usize,
    /// the view size or detail in `settings` changed: takes effect at the next picture
    pub setsizeneeded: bool,
    /// the menu shows a help page (set by the menu drawer)
    pub inhelpscreens: bool,
    /// the view border pattern (rows 0..168), from which border and text strips are restored (chapter 09 §14.1)
    pub backscreen: Screen,
    /// kind of screen of the last picture (None: none / forced)
    oldgamestate: Option<GameState>,
    wipegamestate: Option<GameState>,
    borderdrawcount: i32,
    menuactivestate: bool,
    viewactivestate: bool,
    inhelpscreensstate: bool,
    fullscreen: bool,
    wipe_start: Vec<u8>,
    wipe_end: Vec<u8>,
    wipe_y: Vec<i32>,
}

impl Frontend {
    pub fn new(g: &Game, settings: Settings) -> Frontend {
        Frontend {
            screen: Screen::default(), renderer: Renderer::new(g), settings, settings_dirty: false, wiping: false, devparm: false,
            palette: 0, setsizeneeded: true, inhelpscreens: false, backscreen: Screen::default(), oldgamestate: None,
            wipegamestate: Some(GameState::DemoScreen), borderdrawcount: 0, menuactivestate: false, viewactivestate: false,
            inhelpscreensstate: false, fullscreen: false, wipe_start: Vec::new(), wipe_end: Vec::new(), wipe_y: Vec::new(),
        }
    }

    /// Copies `count` pixels at screen offset `ofs` from the border pattern (R_VideoErase).
    pub fn video_erase(&mut self, ofs: usize, count: usize) {
        let end = (ofs + count).min(SCREENWIDTH * SCREENHEIGHT);
        if ofs >= end { return; }
        self.screen.pixels[ofs..end].copy_from_slice(&self.backscreen.pixels[ofs..end]);
    }
}

/// Fills the border pattern (chapter 09 §14.1).
fn fill_back_screen(g: &Game, f: &mut Frontend) {
    let r = &f.renderer;
    if r.scaledviewwidth == 320 { return; }
    let flat = g.wad.lump(if g.gamemode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" });
    for y in 0..SCREENHEIGHT - 32 {
        for x in 0..SCREENWIDTH {
            f.backscreen.pixels[y * SCREENWIDTH + x] = flat.get(((y & 63) << 6) + (x & 63)).copied().unwrap_or(0);
        }
    }
    let (vx, vy, w, h) = (r.viewwindowx, r.viewwindowy, r.scaledviewwidth, r.viewheight);
    let bs = &mut f.backscreen;
    let p = |n: &str| g.wad.lump(n);
    let mut x = 0;
    while x < w { bs.draw_patch(vx + x, vy - 8, p("BRDR_T")); x += 8; }
    x = 0;
    while x < w { bs.draw_patch(vx + x, vy + h, p("BRDR_B")); x += 8; }
    let mut y = 0;
    while y < h { bs.draw_patch(vx - 8, vy + y, p("BRDR_L")); y += 8; }
    y = 0;
    while y < h { bs.draw_patch(vx + w, vy + y, p("BRDR_R")); y += 8; }
    bs.draw_patch(vx - 8, vy - 8, p("BRDR_TL"));
    bs.draw_patch(vx + w, vy - 8, p("BRDR_TR"));
    bs.draw_patch(vx - 8, vy + h, p("BRDR_BL"));
    bs.draw_patch(vx + w, vy + h, p("BRDR_BR"));
}

/// Paints the whole border around the view from the pattern.
fn draw_view_border(f: &mut Frontend) {
    let r = &f.renderer;
    if r.scaledviewwidth == 320 { return; }
    let top = ((SCREENHEIGHT as i32 - 32) - r.viewheight) / 2;
    let side = (SCREENWIDTH as i32 - r.scaledviewwidth) / 2;
    let vh = r.viewheight;
    let w = SCREENWIDTH as i32;
    // top and one line of the left side
    f.video_erase(0, (top * w + side) as usize);
    // one line of the right side and the bottom
    let ofs = (vh + top) * w - side;
    f.video_erase(ofs as usize, (top * w + side) as usize);
    // the sides
    let mut ofs = top * w + w - side;
    for _ in 1..vh {
        f.video_erase(ofs as usize, (side * 2) as usize);
        ofs += w;
    }
}

/// Draws one picture (chapter 10 §0.4). During a melt, `elapsed_tics` moves it on.
/// Returns true while a melt runs (see the module notes for the platform).
pub fn display(g: &mut Game, f: &mut Frontend, elapsed_tics: i32) -> bool {
    if f.wiping {
        let done = melt_steps(f, elapsed_tics.max(1));
        menu::drawer(g, f);
        f.wiping = !done;
        return f.wiping;
    }
    if g.nodrawers { return false; }

    // 1. view size
    if f.setsizeneeded {
        f.setsizeneeded = false;
        let sb = f.settings.screenblocks.clamp(3, 11);
        let dl = f.settings.detaillevel.clamp(0, 1);
        f.renderer.set_view_size(sb, dl);
        f.oldgamestate = None;
        f.borderdrawcount = 3;
    }
    // 2. melt?
    if g.wipe_request {
        g.wipe_request = false;
        f.wipegamestate = None;
    }
    let wipe = f.wipegamestate != Some(g.gamestate);
    if wipe { f.wipe_start = f.screen.pixels.clone(); }

    let narrow = f.renderer.scaledviewwidth != 320;
    // 3. strips behind message and chat
    if g.gamestate == GameState::Level && g.gametic != 0 && !g.automapactive && narrow { hud::erase(g, f); }

    // 4. the screen itself
    let mut redrawsbar = false;
    match g.gamestate {
        GameState::Level => {
            if g.gametic != 0 {
                if g.automapactive { automap::drawer(g, f); }
                if wipe || (f.renderer.viewheight != 200 && f.fullscreen) { redrawsbar = true; }
                if f.inhelpscreensstate && !f.inhelpscreens { redrawsbar = true; }
                let full = f.renderer.viewheight == 200;
                stbar::drawer(g, f, full, redrawsbar);
                f.fullscreen = full;
                if !g.automapactive { f.renderer.render_player_view(g, &mut f.screen); }
                hud::drawer(g, f);
            }
        }
        GameState::Intermission => crate::ui::intermission::drawer(g, f),
        GameState::Finale => crate::ui::finale::drawer(g, f),
        GameState::DemoScreen => { let n = g.pagename.clone(); font::draw(g, &mut f.screen, 0, 0, &n); }
    }
    // 5. palette 0 for a new kind of screen that isn't a level
    if Some(g.gamestate) != f.oldgamestate && g.gamestate != GameState::Level { f.palette = 0; }
    // 6. the border
    if g.gamestate == GameState::Level && f.oldgamestate != Some(GameState::Level) {
        f.viewactivestate = false;
        fill_back_screen(g, f);
    }
    if g.gamestate == GameState::Level && !g.automapactive && narrow {
        if g.menuactive || f.menuactivestate || !f.viewactivestate { f.borderdrawcount = 3; }
        if f.borderdrawcount > 0 {
            draw_view_border(f);
            f.borderdrawcount -= 1;
        }
    }
    f.menuactivestate = g.menuactive;
    f.viewactivestate = g.viewactive;
    f.inhelpscreensstate = f.inhelpscreens;
    f.oldgamestate = Some(g.gamestate);
    f.wipegamestate = Some(g.gamestate);
    // 7. pause sign
    if g.paused {
        let r = &f.renderer;
        let y = if g.automapactive { 4 } else { r.viewwindowy + 4 };
        let x = r.viewwindowx + (r.scaledviewwidth - 68) / 2;
        font::draw(g, &mut f.screen, x, y, "M_PAUSE");
    }
    // 8. menu
    menu::drawer(g, f);

    if !wipe { return false; }
    // melt start (§7): the new picture is complete; 320 display draws for the strips
    f.wipe_end = f.screen.pixels.clone();
    f.screen.pixels.copy_from_slice(&f.wipe_start);
    let mut y = vec![0i32; 320];
    y[0] = -(g.rng.m() % 16);
    for i in 1..320 {
        let r = y[i - 1] + (g.rng.m() % 3) - 1;
        y[i] = if r > 0 { 0 } else if r == -16 { -15 } else { r };
    }
    y.truncate(160);
    f.wipe_y = y;
    f.wiping = true;
    let done = melt_steps(f, elapsed_tics.max(1));
    menu::drawer(g, f);
    f.wiping = !done;
    f.wiping
}

/// Makes `tics` steps of the melt and composes the picture. Returns true if no strip changed.
fn melt_steps(f: &mut Frontend, tics: i32) -> bool {
    let h = SCREENHEIGHT as i32;
    let mut done = true;
    for _ in 0..tics {
        for v in f.wipe_y.iter_mut() {
            if *v < 0 { *v += 1; done = false; }
            else if *v < h {
                let mut dy = if *v < 16 { *v + 1 } else { 8 };
                if *v + dy >= h { dy = h - *v; }
                *v += dy;
                done = false;
            }
        }
    }
    let w = SCREENWIDTH;
    for (band, &v) in f.wipe_y.iter().enumerate() {
        let v = v.max(0) as usize;
        for x in band * 2..band * 2 + 2 {
            for row in 0..SCREENHEIGHT {
                f.screen.pixels[row * w + x] = if row < v { f.wipe_end[row * w + x] } else { f.wipe_start[(row - v) * w + x] };
            }
        }
    }
    done
}
