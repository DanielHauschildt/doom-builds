//! PNG pictures of chosen tics for testing, without a window:
//! `-shotdir <dir>` with `-shotat t1,t2,...` and/or `-shotevery n`.
//! With either option every tic is drawn, as `-timedemo` would.
use crate::draw::display::Display;
use crate::game::Game;

pub struct Shots {
    display: Option<Display>,
    dir: String,
    at: Vec<i32>,
    every: i32,
    pub count: usize,
}

impl Shots {
    pub fn new(g: &mut Game) -> Shots {
        let dir = g.args.value("-shotdir").unwrap_or_default();
        let at: Vec<i32> = g
            .args
            .value("-shotat")
            .map(|v| v.split(',').filter_map(|s| s.trim().parse().ok()).collect())
            .unwrap_or_default();
        let every: i32 = g.args.value("-shotevery").and_then(|v| v.parse().ok()).unwrap_or(0);
        let display = if !dir.is_empty() && !g.nodrawers {
            let _ = std::fs::create_dir_all(&dir);
            Some(Display::new(g))
        } else {
            None
        };
        Shots { display, dir, at, every, count: 0 }
    }

    pub fn after_tic(&mut self, g: &mut Game) {
        let Some(d) = self.display.as_mut() else { return };
        if d.draw(g) {
            while !d.wipe_step(g, 1) {}
        }
        let t = g.gametic;
        if self.at.contains(&t) || (self.every > 0 && t % self.every == 0) {
            let path = format!("{}/shot_{:06}.png", self.dir, t);
            if d.save_png(g, &path).is_ok() {
                self.count += 1;
            }
        }
    }

    pub fn finish(&mut self, g: &mut Game) {
        if let Some(d) = self.display.as_mut() {
            let path = format!("{}/shot_last.png", self.dir);
            let _ = d.save_png(g, &path);
        }
    }
}
