//! Screen melt (chapter 09 §14.2, chapter 10 §7). OWNER: renderer agent.
use crate::game::Game;
use crate::render::video::{Screen, SCREENHEIGHT, SCREENWIDTH};

const BANDS: usize = SCREENWIDTH / 2;

pub struct Wipe {
    old: Screen,
    new: Screen,
    y: [i32; BANDS],
}

impl Wipe {
    /// Starts a melt from `old` to `new`; makes the display draws of the start.
    pub fn start(g: &mut Game, old: &Screen, new: &Screen) -> Wipe {
        let mut ys = [0i32; SCREENWIDTH];
        ys[0] = -(g.m_random() % 16);
        for i in 1..SCREENWIDTH {
            let r = (g.m_random() % 3) - 1;
            ys[i] = ys[i - 1] + r;
            if ys[i] > 0 {
                ys[i] = 0;
            } else if ys[i] == -16 {
                ys[i] = -15;
            }
        }
        let mut y = [0i32; BANDS];
        y.copy_from_slice(&ys[..BANDS]);
        Wipe { old: old.clone(), new: new.clone(), y }
    }

    /// Advances the melt by `tics` (at least one step) and draws it into `scr`; returns true when finished,
    /// i.e. when no band changed in any of the steps.
    pub fn tick(&mut self, scr: &mut Screen, tics: i32) -> bool {
        let h = SCREENHEIGHT as i32;
        let mut changed = false;
        for _ in 0..tics.max(1) {
            for v in self.y.iter_mut() {
                if *v < 0 {
                    *v += 1;
                    changed = true;
                } else if *v < h {
                    let dy = if *v < 16 { *v + 1 } else { 8 };
                    *v = (*v + dy).min(h);
                    changed = true;
                }
            }
        }
        for (b, &v) in self.y.iter().enumerate() {
            let f = v.max(0) as usize;
            for x in [2 * b, 2 * b + 1] {
                for row in 0..SCREENHEIGHT {
                    let o = row * SCREENWIDTH + x;
                    scr.pixels[o] = if row < f {
                        self.new.pixels[o]
                    } else {
                        self.old.pixels[(row - f) * SCREENWIDTH + x]
                    };
                }
            }
        }
        !changed
    }
}
