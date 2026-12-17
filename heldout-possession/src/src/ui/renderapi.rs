//! The boundary to the renderer (agent C, chapter 09). The integrator implements `ViewRenderer` for
//! `render::Renderer`; `StubRenderer` is a stand-in used by the UI's own tests.
use crate::fixed::Rng;
use crate::game::World;
use crate::video::{Video, SCREENWIDTH};
use crate::wad::Wad;

/// Place of the view on the screen (ch09 §2).
#[derive(Clone, Copy, Debug, Default)]
pub struct ViewWindow {
    /// left column, top row (viewwindowx, viewwindowy)
    pub x: i32,
    pub y: i32,
    /// width on the screen (scaledviewwidth) and height (viewheight)
    pub width: i32,
    pub height: i32,
    /// number of view columns: width, halved in low detail (viewwidth)
    pub columns: i32,
}

pub trait ViewRenderer {
    /// ch10 §0.4 step 1: a changed view size or detail takes effect (R_ExecuteSetViewSize).
    fn set_view_size(&mut self, screenblocks: i32, detail: i32);
    fn window(&self) -> ViewWindow;
    /// The 3D view of `player` into screen 0 (ch09 §13 steps 2-6).
    fn render_player_view(&mut self, w: &World, player: usize, v: &mut Video);
    /// Prepare the border pattern (R_FillBackScreen), called at the first level picture after another kind of screen.
    fn fill_back_screen(&mut self, v: &mut Video);
    /// Paint the whole border (R_DrawViewBorder).
    fn draw_view_border(&mut self, v: &mut Video);
    /// Restore `count` pixels of the border pattern from offset `ofs` of screen 0 (R_VideoErase).
    fn video_erase(&mut self, v: &mut Video, ofs: usize, count: usize);
    /// Keep screen 0 as the old picture of a melt (wipe_StartScreen).
    fn wipe_start(&mut self, v: &mut Video);
    /// Keep screen 0 as the new picture and make the 320 display draws (wipe_EndScreen + init).
    fn wipe_end(&mut self, v: &mut Video, rng: &mut Rng);
}

/// Simple implementation: gray view, border pattern of ch09 §14.1 kept in screen 1.
pub struct StubRenderer {
    pub win: ViewWindow,
    pub wad: Wad,
    pub commercial: bool,
}

impl ViewRenderer for StubRenderer {
    fn set_view_size(&mut self, blocks: i32, detail: i32) {
        let (w, h) = if blocks >= 11 { (320, 200) } else if blocks == 10 { (320, 168) } else { (blocks * 32, (blocks * 168 / 10) & !7) };
        let x = if w == 320 { 0 } else { (320 - w) / 2 };
        let y = if w == 320 { 0 } else { (168 - h) / 2 };
        self.win = ViewWindow { x, y, width: w, height: h, columns: w >> detail };
    }
    fn window(&self) -> ViewWindow {
        self.win
    }
    fn render_player_view(&mut self, _w: &World, _p: usize, v: &mut Video) {
        let ww = self.win;
        for y in ww.y..ww.y + ww.height {
            for x in ww.x..ww.x + ww.width {
                v.screens[0][y as usize * SCREENWIDTH + x as usize] = if ((x / 16) + (y / 16)) & 1 == 0 { 100 } else { 108 };
            }
        }
    }
    fn fill_back_screen(&mut self, v: &mut Video) {
        let ww = self.win;
        if ww.width == 320 {
            return;
        }
        let flat = self.wad.lump_by_name(if self.commercial { "GRNROCK" } else { "FLOOR7_2" }).to_vec();
        for y in 0..168usize {
            for x in 0..320usize {
                v.screens[1][y * 320 + x] = flat[((y & 63) << 6) + (x & 63)];
            }
        }
        let (l, r, t, b) = (ww.x, ww.x + ww.width - 1, ww.y, ww.y + ww.height - 1);
        let p = |n: &str| self.wad.lump_by_name(n).to_vec();
        let (pt, pb, pl, pr) = (p("BRDR_T"), p("BRDR_B"), p("BRDR_L"), p("BRDR_R"));
        let mut x = l;
        while x <= r {
            v.draw_patch(1, x, t - 8, &pt);
            v.draw_patch(1, x, b + 1, &pb);
            x += 8;
        }
        let mut y = t;
        while y <= b {
            v.draw_patch(1, l - 8, y, &pl);
            v.draw_patch(1, r + 1, y, &pr);
            y += 8;
        }
        v.draw_patch(1, l - 8, t - 8, &p("BRDR_TL"));
        v.draw_patch(1, r + 1, t - 8, &p("BRDR_TR"));
        v.draw_patch(1, l - 8, b + 1, &p("BRDR_BL"));
        v.draw_patch(1, r + 1, b + 1, &p("BRDR_BR"));
    }
    fn draw_view_border(&mut self, v: &mut Video) {
        let ww = self.win;
        if ww.width == 320 {
            return;
        }
        let top = ww.y as usize * 320;
        self.video_erase(v, 0, top + ww.x as usize);
        let side = 2 * ww.x as usize;
        let mut ofs = top + ww.x as usize + ww.width as usize;
        for _ in 1..ww.height {
            self.video_erase(v, ofs, side);
            ofs += 320;
        }
        self.video_erase(v, ofs, top + ww.x as usize);
    }
    fn video_erase(&mut self, v: &mut Video, ofs: usize, count: usize) {
        let (a, b) = v.screens.split_at_mut(1);
        a[0][ofs..ofs + count].copy_from_slice(&b[0][ofs..ofs + count]);
    }
    fn wipe_start(&mut self, v: &mut Video) {
        v.screens[2] = v.screens[0].clone();
    }
    fn wipe_end(&mut self, v: &mut Video, rng: &mut Rng) {
        v.screens[3] = v.screens[0].clone();
        for _ in 0..320 {
            rng.m_random();
        }
    }
}
