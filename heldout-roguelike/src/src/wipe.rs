//! The screen melt (ch09 §14.2, ch10 §7).
use crate::fixed::Rng;
use crate::video::{SCREENHEIGHT, SCREENWIDTH};

const BANDS: usize = SCREENWIDTH / 2;

pub struct Wipe {
    /// the old picture
    start: Vec<u8>,
    /// the new picture (taken at `init_melt`)
    end: Vec<u8>,
    /// offsets; 320 are made, the first 160 are used
    y: [i32; SCREENWIDTH],
    initialized: bool,
}

impl Wipe {
    /// Keeps a copy of the old picture. Call before the new picture is drawn.
    pub fn start(old: &[u8]) -> Wipe {
        Wipe { start: old.to_vec(), end: vec![0; SCREENWIDTH * SCREENHEIGHT], y: [0; SCREENWIDTH], initialized: false }
    }

    /// Takes the completely drawn new picture and makes the 320 display draws. Called
    /// automatically by the first `step` if not called before; call it directly when pictures
    /// aren't shown (the draws must still happen).
    pub fn init_melt(&mut self, new_screen: &[u8], rng: &mut Rng) {
        if self.initialized {
            return;
        }
        self.initialized = true;
        self.end.copy_from_slice(&new_screen[..SCREENWIDTH * SCREENHEIGHT]);
        self.y[0] = -(rng.m_random() % 16);
        for i in 1..SCREENWIDTH {
            let r = (rng.m_random() % 3) - 1;
            self.y[i] = self.y[i - 1] + r;
            if self.y[i] > 0 {
                self.y[i] = 0;
            } else if self.y[i] == -16 {
                self.y[i] = -15;
            }
        }
    }

    /// Makes `ticks` steps (at least one) and composes the picture into `screen`.
    /// On the first call `screen` must hold the new picture. Returns true when the melt is over
    /// (no band changed in any of the steps).
    pub fn step(&mut self, ticks: i32, screen: &mut [u8], rng: &mut Rng) -> bool {
        if !self.initialized {
            self.init_melt(screen, rng);
        }
        let mut done = true;
        for _ in 0..ticks.max(1) {
            for i in 0..BANDS {
                let v = self.y[i];
                if v < 0 {
                    self.y[i] = v + 1;
                    done = false;
                } else if v < SCREENHEIGHT as i32 {
                    let mut dy = if v < 16 { v + 1 } else { 8 };
                    if v + dy >= SCREENHEIGHT as i32 {
                        dy = SCREENHEIGHT as i32 - v;
                    }
                    self.y[i] = v + dy;
                    done = false;
                }
            }
        }
        self.compose(screen);
        done
    }

    fn compose(&self, screen: &mut [u8]) {
        let h = SCREENHEIGHT as i32;
        for i in 0..BANDS {
            let f = self.y[i].clamp(0, h) as usize;
            for x in [2 * i, 2 * i + 1] {
                for row in 0..SCREENHEIGHT {
                    let o = row * SCREENWIDTH + x;
                    screen[o] = if row < f { self.end[o] } else { self.start[(row - f) * SCREENWIDTH + x] };
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn melt_ends_with_new_picture() {
        let old = vec![1u8; SCREENWIDTH * SCREENHEIGHT];
        let mut screen = vec![2u8; SCREENWIDTH * SCREENHEIGHT];
        let mut rng = Rng::default();
        let mut wipe = Wipe::start(&old);
        let mut steps = 0;
        // first step: screen holds the new picture
        let mut done = wipe.step(1, &mut screen, &mut rng);
        assert_eq!(rng.rndindex, 320 & 0xff);
        assert_eq!(screen[0], 1); // band 0 still waits or just started: row 0 shows new only if offset > 0
        while !done {
            done = wipe.step(1, &mut screen, &mut rng);
            steps += 1;
            assert!(steps < 100);
        }
        assert!(screen.iter().all(|&p| p == 2));
    }
}
