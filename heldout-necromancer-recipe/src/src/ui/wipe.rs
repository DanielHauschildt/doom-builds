//! Chapter 10 §7 / chapter 09 §14.2 — screen melt.
use crate::game::Game;
use crate::video::{SCREENHEIGHT, SCREENWIDTH};

#[derive(Default)]
pub struct State {
    /// The old picture.
    pub start: Vec<u8>,
    /// The new picture.
    pub end: Vec<u8>,
    /// Offsets of the 160 strips (2 pixels wide).
    pub y: Vec<i32>,
}

impl Game {
    /// Keeps the current screen as the old picture.
    pub fn wipe_start_screen(&mut self) {
        self.ui.wipe.start = self.video.screen.clone();
    }

    /// Makes the 320 display draws for the offsets; the current screen is the new picture.
    /// The screen shows the old picture again afterwards.
    pub fn wipe_end_screen(&mut self) {
        self.ui.wipe.end = self.video.screen.clone();
        if self.ui.wipe.start.len() != self.video.screen.len() {
            self.ui.wipe.start = vec![0; self.video.screen.len()];
        }
        self.video.screen.copy_from_slice(&self.ui.wipe.start);
        // 320 offsets are made, only the first 160 are used (an original mistake).
        let mut y = vec![0i32; SCREENWIDTH];
        y[0] = -(self.m_random() % 16);
        for i in 1..SCREENWIDTH {
            let r = (self.m_random() % 3) - 1;
            y[i] = y[i - 1] + r;
            if y[i] > 0 { y[i] = 0; } else if y[i] == -16 { y[i] = -15; }
        }
        y.truncate(SCREENWIDTH / 2);
        self.ui.wipe.y = y;
    }

    /// Makes `tics` steps into the screen; true when done (no strip changed in any step).
    pub fn wipe_do_melt(&mut self, tics: i32) -> bool {
        let h = SCREENHEIGHT as i32;
        let mut done = true;
        let w = &mut self.ui.wipe;
        if w.y.is_empty() { return true; }
        for _ in 0..tics.max(1) {
            for v in w.y.iter_mut() {
                if *v < 0 {
                    *v += 1;
                    done = false;
                } else if *v < h {
                    let mut dy = if *v < 16 { *v + 1 } else { 8 };
                    if *v + dy >= h { dy = h - *v; }
                    *v += dy;
                    done = false;
                }
            }
        }
        // Compose the picture.
        let scr = &mut self.video.screen;
        for (i, &v) in w.y.iter().enumerate() {
            let f = v.max(0) as usize;
            for x in [i * 2, i * 2 + 1] {
                for row in 0..SCREENHEIGHT {
                    scr[row * SCREENWIDTH + x] = if row < f { w.end[row * SCREENWIDTH + x] } else { w.start[(row - f) * SCREENWIDTH + x] };
                }
            }
        }
        if done {
            w.y.clear();
        }
        done
    }
}
