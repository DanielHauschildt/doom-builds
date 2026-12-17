//! View border (ch09 §14.1) and screen melt (§14.2).
use super::Renderer;
use crate::fixed::Rng;
use crate::video::{Video, SCREENHEIGHT, SCREENWIDTH};
use crate::wad::Wad;

const SBARHEIGHT: usize = 32;

impl Renderer {
    /// R_FillBackScreen: draw the border pattern and frame into `video.screens[1]` (rows 0..167).
    /// Call once after each change of the view size (`begin_frame` returned true) and at program start.
    /// Does nothing at full width (view sizes 10, 11). `commercial` selects `GRNROCK` (Doom II) or `FLOOR7_2`.
    pub fn fill_back_screen(&self, wad: &Wad, commercial: bool, video: &mut Video) {
        if self.scaledviewwidth == SCREENWIDTH as i32 {
            return;
        }
        let name = if commercial { "GRNROCK" } else { "FLOOR7_2" };
        let mut flat = wad.lump_by_name(name).to_vec();
        flat.resize(4096, 0);
        let dest = &mut video.screens[1];
        for y in 0..SCREENHEIGHT - SBARHEIGHT {
            for x in 0..SCREENWIDTH / 64 {
                let o = y * SCREENWIDTH + x * 64;
                dest[o..o + 64].copy_from_slice(&flat[(y & 63) << 6..((y & 63) << 6) + 64]);
            }
        }
        let (vx, vy, vw, vh) = (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight);
        let p = |n: &str| wad.lump_by_name(n);
        let mut x = 0;
        while x < vw {
            video.draw_patch(1, vx + x, vy - 8, p("BRDR_T"));
            x += 8;
        }
        let mut x = 0;
        while x < vw {
            video.draw_patch(1, vx + x, vy + vh, p("BRDR_B"));
            x += 8;
        }
        let mut y = 0;
        while y < vh {
            video.draw_patch(1, vx - 8, vy + y, p("BRDR_L"));
            y += 8;
        }
        let mut y = 0;
        while y < vh {
            video.draw_patch(1, vx + vw, vy + y, p("BRDR_R"));
            y += 8;
        }
        video.draw_patch(1, vx - 8, vy - 8, p("BRDR_TL"));
        video.draw_patch(1, vx + vw, vy - 8, p("BRDR_TR"));
        video.draw_patch(1, vx - 8, vy + vh, p("BRDR_BL"));
        video.draw_patch(1, vx + vw, vy + vh, p("BRDR_BR"));
    }

    /// R_VideoErase: copy `count` bytes at linear offset `ofs` from screen 1 to screen 0
    /// (used by the message line to restore the border behind it).
    pub fn video_erase(video: &mut Video, ofs: usize, count: usize) {
        let end = (ofs + count).min(SCREENWIDTH * SCREENHEIGHT);
        if ofs >= end {
            return;
        }
        let (a, b) = video.screens.split_at_mut(1);
        a[0][ofs..end].copy_from_slice(&b[0][ofs..end]);
    }

    /// R_DrawViewBorder: copy the whole border (rows 0..167 outside the view) from screen 1 to screen 0.
    /// Does nothing at full width.
    pub fn draw_view_border(&self, video: &mut Video) {
        if self.scaledviewwidth == SCREENWIDTH as i32 {
            return;
        }
        let top = ((SCREENHEIGHT - SBARHEIGHT) - self.viewheight as usize) / 2;
        let mut side = (SCREENWIDTH - self.scaledviewwidth as usize) / 2;
        Self::video_erase(video, 0, top * SCREENWIDTH + side);
        let ofs = (self.viewheight as usize + top) * SCREENWIDTH - side;
        Self::video_erase(video, ofs, top * SCREENWIDTH + side);
        let mut ofs = top * SCREENWIDTH + SCREENWIDTH - side;
        side <<= 1;
        for _ in 1..self.viewheight {
            Self::video_erase(video, ofs, side);
            ofs += SCREENWIDTH;
        }
    }
}

/// The screen melt (§14.2).
///
/// Use: `let mut m = Melt::start(&video);` before drawing the new picture (keeps the old one);
/// draw the new picture completely (with the menu); `m.end_screen(&mut video, &mut w.rng)` (keeps the new picture,
/// shows the old one again and makes the 320 display draws); then on each refresh `m.step(&mut video, tics)` with
/// the 35ths of a second passed (at least 1), draw the menu over it, show; stop when it returns true (done).
pub struct Melt {
    start: Vec<u8>,
    end: Vec<u8>,
    y: Vec<i32>,
    pub done: bool,
}

impl Melt {
    /// wipe_StartScreen: remember the old picture (screen 0).
    pub fn start(video: &Video) -> Melt {
        Melt { start: video.screens[0].clone(), end: Vec::new(), y: Vec::new(), done: false }
    }

    /// wipe_EndScreen + wipe_initMelt: remember the new picture, put the old one back on screen 0,
    /// and make the start offsets with 320 display draws.
    pub fn end_screen(&mut self, video: &mut Video, rng: &mut Rng) {
        self.end = video.screens[0].clone();
        video.screens[0].copy_from_slice(&self.start);
        let mut y = vec![0i32; SCREENWIDTH];
        y[0] = -(rng.m_random() % 16);
        for i in 1..SCREENWIDTH {
            let r = (rng.m_random() % 3) - 1;
            y[i] = y[i - 1] + r;
            if y[i] > 0 {
                y[i] = 0;
            } else if y[i] == -16 {
                y[i] = -15;
            }
        }
        self.y = y;
    }

    /// wipe_doMelt: make `tics` steps (at least 1 is made). Returns true (and sets `done`)
    /// when no band changed in any step.
    pub fn step(&mut self, video: &mut Video, tics: i32) -> bool {
        let height = SCREENHEIGHT as i32;
        let mut done = true;
        let scr = &mut video.screens[0];
        for _ in 0..tics.max(1) {
            for i in 0..SCREENWIDTH / 2 {
                if self.y[i] < 0 {
                    self.y[i] += 1;
                    done = false;
                } else if self.y[i] < height {
                    let mut dy = if self.y[i] < 16 { self.y[i] + 1 } else { 8 };
                    if self.y[i] + dy >= height {
                        dy = height - self.y[i];
                    }
                    let x = i * 2;
                    let y0 = self.y[i] as usize;
                    for j in 0..dy as usize {
                        let o = (y0 + j) * SCREENWIDTH + x;
                        scr[o] = self.end[o];
                        scr[o + 1] = self.end[o + 1];
                    }
                    self.y[i] += dy;
                    let ny = self.y[i] as usize;
                    for j in 0..(height as usize - ny) {
                        let o = (ny + j) * SCREENWIDTH + x;
                        let s = j * SCREENWIDTH + x;
                        scr[o] = self.start[s];
                        scr[o + 1] = self.start[s + 1];
                    }
                    done = false;
                }
            }
        }
        self.done = done;
        done
    }
}
