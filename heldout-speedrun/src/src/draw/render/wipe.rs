//! The screen melt (chapter 09 §14.2, chapter 10 §7).
use crate::draw::video::{Screen, SCREENHEIGHT, SCREENWIDTH};
use crate::game::fixed::Rng;

pub struct Wipe {
    old: Screen,
    new: Screen,
    /// offsets of the 160 bands
    y: Vec<i32>,
}

impl Wipe {
    /// Starts a melt from `old` to `new`, with 320 display draws.
    pub fn start(old: &Screen, new: &Screen, rng: &mut Rng) -> Wipe {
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
        y.truncate(SCREENWIDTH / 2);
        Wipe { old: old.clone(), new: new.clone(), y }
    }

    /// Makes `steps` steps. True when no band changed in any of them.
    pub fn step(&mut self, steps: i32) -> bool {
        let height = SCREENHEIGHT as i32;
        let mut done = true;
        for _ in 0..steps.max(1) {
            for v in self.y.iter_mut() {
                if *v < 0 {
                    *v += 1;
                    done = false;
                } else if *v < height {
                    let mut dy = if *v < 16 { *v + 1 } else { 8 };
                    if *v + dy >= height {
                        dy = height - *v;
                    }
                    *v += dy;
                    done = false;
                }
            }
        }
        done
    }

    /// The current picture of the melt.
    pub fn draw(&self, screen: &mut Screen) {
        let h = SCREENHEIGHT as i32;
        for (band, &v) in self.y.iter().enumerate() {
            let f = v.clamp(0, h);
            for x in [band * 2, band * 2 + 1] {
                for row in 0..h {
                    let i = row as usize * SCREENWIDTH + x;
                    screen.pixels[i] = if row < f {
                        self.new.pixels[i]
                    } else {
                        self.old.pixels[(row - f) as usize * SCREENWIDTH + x]
                    };
                }
            }
        }
    }
}
