//! The melt between two pictures (f_wipe), on the enlarged picture: the original works on 160
//! column pairs of the 320 x 200 screen, so each of its columns is 4 pixels wide here, and every
//! vertical distance is doubled.

use crate::game::random::Rng;
use crate::render::screen::{Screen, SCREENH, SCREENW};

#[derive(Default)]
pub struct Wipe {
    start: Vec<u8>,
    /// offsets of the 160 column pairs, in rows of the 320 x 200 screen
    y: Vec<i32>,
    active: bool,
}

const LOW_W: usize = 320;
const LOW_H: i32 = 200;

impl Wipe {
    pub fn new() -> Wipe {
        Wipe::default()
    }

    /// wipe_initMelt: remembers the picture that melts away.
    pub fn start(&mut self, before: &Screen, rng: &mut Rng) {
        self.start = before.pixels.clone();
        let mut y = vec![0i32; LOW_W];
        y[0] = -(rng.m_random() % 16);
        for i in 1..LOW_W {
            let r = (rng.m_random() % 3) - 1;
            y[i] = y[i - 1] + r;
            if y[i] > 0 {
                y[i] = 0;
            } else if y[i] == -16 {
                y[i] = -15;
            }
        }
        self.y = y;
        self.active = true;
    }

    pub fn active(&self) -> bool {
        self.active
    }

    /// wipe_doMelt for `ticks` tics, then draws the state into `out`. True when the melt is done.
    pub fn tick(&mut self, after: &Screen, out: &mut Screen, ticks: i32) -> bool {
        if !self.active {
            out.pixels.copy_from_slice(&after.pixels);
            return true;
        }
        let width = LOW_W / 2;
        let mut done = true;
        for _ in 0..ticks.max(0) {
            for i in 0..width {
                let yi = &mut self.y[i];
                if *yi < 0 {
                    *yi += 1;
                    done = false;
                } else if *yi < LOW_H {
                    let mut dy = if *yi < 16 { *yi + 1 } else { 8 };
                    if *yi + dy >= LOW_H {
                        dy = LOW_H - *yi;
                    }
                    *yi += dy;
                    done = false;
                }
            }
        }
        if ticks <= 0 {
            done = self.y[..width].iter().all(|&v| v >= LOW_H);
        }
        // compose: rows above the offset show the new picture, below it the old one moved down
        for i in 0..width {
            let off = (self.y[i].max(0) * 2) as usize;
            for x in i * 4..i * 4 + 4 {
                for row in 0..SCREENH {
                    let o = row * SCREENW + x;
                    out.pixels[o] = if row < off { after.pixels[o] } else { self.start[(row - off) * SCREENW + x] };
                }
            }
        }
        if done {
            self.active = false;
        }
        done
    }
}
