//! The 3D view (chapter 09, except the melt §14.2).
//!
//! Files: `data.rs` (textures, sprites, light tables), `view.rs` (walls, surfaces, objects, weapon),
//! `draw.rs` (column and span drawing). The view border (§14.1) is in this file.
//!
//! **View border split (§14.1 / chapter 10 §0.5).** The renderer owns the border picture and the
//! counter `borderdrawcount`:
//! - `r_execute_set_view_size()` sets the counter to 3 when a change is applied.
//! - The display code (chapter 10 §0.4 step 6) calls [`Game::r_border_step`] once per picture, only in a
//!   level with the automap closed. It passes `force = true` when, per §14.1, the counter must become 3
//!   in this picture: the menu is open or was open in the previous picture, or the mark "automap hides
//!   the view" was set at the previous picture, or this is the first picture of the level phase.
//!   (The "first one after a change of the view size" case is already covered by `r_execute_set_view_size`.)
//!   `r_border_step` does nothing at view sizes 10 and 11; otherwise, if the counter isn't 0, it paints
//!   the whole border and lowers the counter by 1.
//! - `r_draw_view_border()` paints the whole border unconditionally (no counter).
//! - `r_restore_border_rect()` copies the border pattern back into a rectangle (chapter 10 §0.5 "behind
//!   texts"). The low-detail quirk of chapter 10 §0.5 is left to the caller: compute the wrong right strip
//!   from `r_view_columns()` (view columns *W*, which is half the width in low detail).
use crate::game::Game;
use crate::video::{draw_patch_buf, SCREENWIDTH};

mod data;
mod draw;
mod view;

pub use data::RData;

/// A source of sprite clip values for a drawn stretch (§9.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clip {
    None,
    /// Constant H ("nothing visible" upper limit).
    ScreenHeight,
    /// Constant -1.
    NegOne,
    /// Value at column x is openings[base + x].
    Open(i32),
}

#[derive(Clone, Copy, Debug)]
pub struct DrawSeg {
    pub curline: usize,
    pub x1: i32,
    pub x2: i32,
    pub scale1: i32,
    pub scale2: i32,
    pub scalestep: i32,
    pub silhouette: i32,
    pub bsilheight: i32,
    pub tsilheight: i32,
    pub sprtopclip: Clip,
    pub sprbottomclip: Clip,
    /// openings[base + x] holds the texture column for walls with holes.
    pub maskedtexturecol: Option<i32>,
}

#[derive(Clone)]
pub struct Visplane {
    pub height: i32,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    /// Index x + 1 (one pad entry on each side).
    pub top: [u8; 322],
    pub bottom: [u8; 322],
}

#[derive(Clone, Copy, Default, Debug)]
pub struct VisSprite {
    pub x1: i32,
    pub x2: i32,
    pub gx: i32,
    pub gy: i32,
    pub gz: i32,
    pub gzt: i32,
    pub startfrac: i32,
    pub scale: i32,
    pub xiscale: i32,
    pub texturemid: i32,
    pub patch: usize,
    /// None: shadow; Some(n): light table n (0..33).
    pub colormap: Option<usize>,
    pub mobjflags: u32,
}

/// Everything the renderer keeps (`g.rend`).
#[derive(Default)]
pub struct RenderState {
    pub data: RData,
    pub initialized: bool,

    // ---- view size ----
    pub setsizeneeded: bool,
    pub size_requested: bool,
    pub setblocks: i32,
    pub setdetail: i32,
    /// Width *V* in screen pixels.
    pub scaledviewwidth: i32,
    /// *W*, number of view columns.
    pub viewwidth: i32,
    /// *H*.
    pub viewheight: i32,
    pub detailshift: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: i32,
    pub centeryfrac: i32,
    pub projection: i32,
    pub viewangletox: Vec<i32>,
    pub xtoviewangle: Vec<u32>,
    pub clipangle: u32,
    pub yslope: Vec<i32>,
    pub distscale: Vec<i32>,
    pub pspritescale: i32,
    pub pspriteiscale: i32,
    pub scalelight: Vec<[u8; 48]>,
    pub zlight: Vec<[u8; 128]>,

    // ---- border ----
    pub borderdrawcount: i32,
    pub backscreen: Vec<u8>,
    pub backscreen_valid: bool,

    // ---- per picture ----
    pub viewx: i32,
    pub viewy: i32,
    pub viewz: i32,
    pub viewangle: u32,
    pub viewangleoffset: u32,
    pub viewsin: i32,
    pub viewcos: i32,
    pub extralight: i32,
    pub fixedcolormap: Option<usize>,
    pub framecount: u32,
    pub sector_frame: Vec<u32>,
    pub solidsegs: Vec<(i32, i32)>,
    pub newend: usize,
    pub drawsegs: Vec<DrawSeg>,
    pub openings: Vec<i16>,
    pub lastopening: i32,
    pub floorclip: Vec<i16>,
    pub ceilingclip: Vec<i16>,
    pub visplanes: Vec<Visplane>,
    pub lastvisplane: usize,
    pub floorplane: Option<usize>,
    pub ceilingplane: Option<usize>,
    pub basexscale: i32,
    pub baseyscale: i32,
    pub spanstart: Vec<i32>,
    pub vissprites: Vec<VisSprite>,
    pub frontsector: usize,
    pub mapped: Vec<usize>,
    pub screen: Vec<u8>,
    /// Step of the shadow pattern (§12.1); never set back.
    pub fuzzpos: usize,
}

impl Game {
    /// Once at startup, after the game data is loaded.
    pub fn r_init(&mut self) {
        self.r_init_data();
        let args = crate::args::Args::from_env();
        if args.has("-left") { self.rend.viewangleoffset = crate::fixed::ANG90; }
        if args.has("-right") { self.rend.viewangleoffset = crate::fixed::ANG270; }
        if !self.rend.size_requested {
            self.rend.setblocks = 9;
            self.rend.setdetail = 0;
        }
        self.rend.initialized = true;
        // Make the view geometry usable at once; the first picture still reports a change.
        self.r_apply_view_size();
        self.rend.setsizeneeded = true;
    }

    /// True in low detail (chapter 10 §0.5 needs it).
    pub fn r_low_detail(&self) -> bool { self.rend.detailshift != 0 }

    /// Asks for a new view size (3..11) and detail (0 high, 1 low); takes effect at the next picture.
    pub fn r_set_view_size(&mut self, blocks: i32, detail: i32) {
        self.rend.setsizeneeded = true;
        self.rend.size_requested = true;
        self.rend.setblocks = blocks;
        self.rend.setdetail = detail;
    }

    /// Called at the start of each picture (chapter 10 §0.4 step 1). Returns true if the size changed.
    /// Sets the border counter to 3 when it applies a change.
    pub fn r_execute_set_view_size(&mut self) -> bool {
        if !self.rend.setsizeneeded { return false; }
        self.rend.setsizeneeded = false;
        self.r_apply_view_size();
        self.rend.borderdrawcount = 3;
        true
    }

    /// Draws the 3D view of `player` into `self.video.screen` (chapter 09 §13 steps 2–6).
    pub fn r_render_player_view(&mut self, player: usize) {
        if !self.rend.initialized { return; }
        let Some(_) = self.players[player].mo else { return };
        let mut r = std::mem::take(&mut self.rend);
        r.screen = std::mem::take(&mut self.video.screen);
        r.render_player_view(self, player);
        self.video.screen = std::mem::take(&mut r.screen);
        for &l in &r.mapped {
            self.level.lines[l].flags |= crate::level::ML_MAPPED;
        }
        r.mapped.clear();
        self.rend = r;
    }

    /// Paints the whole view border (chapter 09 §14.1) — pattern and frame. Nothing at sizes 10 and 11.
    pub fn r_draw_view_border(&mut self) {
        if self.rend.scaledviewwidth == SCREENWIDTH as i32 { return; }
        self.r_fill_back_screen();
        let (l, t, w, h) = self.r_view_window();
        let bs = &self.rend.backscreen;
        let sc = &mut self.video.screen;
        for y in 0..168usize {
            for x in 0..SCREENWIDTH {
                let inside = (x as i32) >= l && (x as i32) < l + w && (y as i32) >= t && (y as i32) < t + h;
                if !inside { sc[y * SCREENWIDTH + x] = bs[y * SCREENWIDTH + x]; }
            }
        }
    }

    /// The border counter of §14.1 (see the module documentation). Call once per picture in a level
    /// with the automap closed.
    pub fn r_border_step(&mut self, force: bool) {
        if self.rend.scaledviewwidth == SCREENWIDTH as i32 { return; }
        if force { self.rend.borderdrawcount = 3; }
        if self.rend.borderdrawcount != 0 {
            self.r_draw_view_border();
            self.rend.borderdrawcount -= 1;
        }
    }

    /// Restores the border pattern in a rectangle of the screen (for chapter 10 §0.5).
    pub fn r_restore_border_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.r_fill_back_screen();
        let bs = &self.rend.backscreen;
        let sc = &mut self.video.screen;
        for yy in y.max(0)..(y + h).min(200) {
            for xx in x.max(0)..(x + w).min(SCREENWIDTH as i32) {
                let i = yy as usize * SCREENWIDTH + xx as usize;
                sc[i] = bs[i];
            }
        }
    }

    /// View window: (left, top, width, height) in screen pixels.
    pub fn r_view_window(&self) -> (i32, i32, i32, i32) {
        let r = &self.rend;
        if r.scaledviewwidth == 0 { return (0, 0, 320, 168); }
        (r.viewwindowx, r.viewwindowy, r.scaledviewwidth, r.viewheight)
    }

    /// The `-devparm` timing dots of §1.3, drawn last over everything: `tics` = tics of real time since
    /// the last picture. Called by the display/platform code when `g.devparm` is set.
    pub fn r_draw_devparm_dots(&mut self, tics: i32) {
        let n = tics.clamp(0, 20);
        for i in 0..20 {
            self.video.screen[199 * SCREENWIDTH + (i * 4) as usize] = if i < n { 255 } else { 0 };
        }
    }

    /// Number of view columns *W* (half the window width in low detail).
    pub fn r_view_columns(&self) -> i32 { self.rend.viewwidth }

    /// Called after a level has been set up.
    pub fn r_level_setup(&mut self) {
        let n = self.level.sectors.len();
        self.rend.sector_frame = vec![0; n];
    }

    fn r_apply_view_size(&mut self) {
        let r = &mut self.rend;
        let blocks = r.setblocks.clamp(3, 11);
        let detail = if r.setdetail != 0 { 1 } else { 0 };
        if blocks == 11 {
            r.scaledviewwidth = 320;
            r.viewheight = 200;
        } else {
            r.scaledviewwidth = blocks * 32;
            r.viewheight = (blocks * 168 / 10) & !7;
        }
        r.detailshift = detail;
        r.viewwidth = r.scaledviewwidth >> detail;
        r.setup_geometry();
        r.backscreen_valid = false;
    }

    /// R_FillBackScreen: the pattern and frame of §14.1 in a buffer of its own.
    fn r_fill_back_screen(&mut self) {
        if self.rend.backscreen_valid { return; }
        let mut buf = vec![0u8; SCREENWIDTH * 200];
        if self.rend.scaledviewwidth != SCREENWIDTH as i32 && self.rend.scaledviewwidth != 0 {
            let name = if self.is_commercial() { "GRNROCK" } else { "FLOOR7_2" };
            let src = self.wad.lump_name(name);
            for y in 0..168usize {
                for x in 0..SCREENWIDTH {
                    buf[y * SCREENWIDTH + x] = *src.get(((y & 63) << 6) + (x & 63)).unwrap_or(&0);
                }
            }
            let (l, t, w, h) = self.r_view_window();
            let get = |n: &str| self.wad.lump_name(n);
            let p = get("BRDR_T");
            let mut x = 0;
            while x < w { draw_patch_buf(&mut buf, l + x, t - 8, &p, false); x += 8; }
            let p = get("BRDR_B");
            let mut x = 0;
            while x < w { draw_patch_buf(&mut buf, l + x, t + h, &p, false); x += 8; }
            let p = get("BRDR_L");
            let mut y = 0;
            while y < h { draw_patch_buf(&mut buf, l - 8, t + y, &p, false); y += 8; }
            let p = get("BRDR_R");
            let mut y = 0;
            while y < h { draw_patch_buf(&mut buf, l + w, t + y, &p, false); y += 8; }
            draw_patch_buf(&mut buf, l - 8, t - 8, &get("BRDR_TL"), false);
            draw_patch_buf(&mut buf, l + w, t - 8, &get("BRDR_TR"), false);
            draw_patch_buf(&mut buf, l - 8, t + h, &get("BRDR_BL"), false);
            draw_patch_buf(&mut buf, l + w, t + h, &get("BRDR_BR"), false);
        }
        self.rend.backscreen = buf;
        self.rend.backscreen_valid = true;
    }
}
