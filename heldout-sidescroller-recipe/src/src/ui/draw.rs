//! Drawing the 320 × 200 parts at twice the size.
use crate::game::Game;
use crate::render::{Frame, SW, SH};
use crate::game::GameState;
use crate::wad::Pic;

/// Draws a picture at (x, y) of the 320 × 200 screen, each pixel as 2 × 2.
pub fn patch(f: &mut Frame, x: i32, y: i32, p: &Pic, flip: bool) {
    let x0 = x - p.left; let y0 = y - p.top;
    for c in 0..p.w {
        let sc = if flip { p.w - 1 - c } else { c };
        let dx = x0 + c;
        if dx < 0 || dx >= 320 { continue; }
        for r in 0..p.h {
            let dy = y0 + r;
            if dy < 0 || dy >= 200 { continue; }
            let v = p.at(sc, r);
            if v < 0 { continue; }
            let o = (dy as usize * 2) * SW + dx as usize * 2;
            f.px[o] = v as u8; f.px[o + 1] = v as u8; f.px[o + SW] = v as u8; f.px[o + SW + 1] = v as u8;
        }
    }
}

pub fn patch_name(g: &Game, f: &mut Frame, x: i32, y: i32, name: &str) {
    if let Some(p) = g.res.pic(name) { patch(f, x, y, &p, false); }
}


/// Status bar, messages, automap, intermission, finale, page, pause sign and menu (chapter 10 §0.4, VARIANT §7.1).
pub fn draw_ui(g: &mut Game, f: &mut Frame) {
    match g.gamestate {
        GameState::Level => {
            if g.gametic > 0 {
                if g.ui.automap.active { super::automap::draw_automap(g, f); }
                super::stbar::draw_stbar(g, f);
                super::stbar::draw_hud(g, f);
            }
        }
        GameState::Intermission => super::wi::draw_intermission(g, f),
        GameState::Finale => super::finale::draw_finale(g, f),
        GameState::DemoScreen => { let n = g.flow.pagename.clone(); patch_name(g, f, 0, 0, &n); }
    }
    if g.paused { patch_name(g, f, 126, 4, "M_PAUSE"); }
    super::menu::draw_menu(g, f);
}

/// The screen melt (chapter 10 §7) on the enlarged pictures: 160 strips of 4 pixels.
pub struct Melt {
    pub y: [i32; 160],
    pub old: Vec<u8>,
}

impl Melt {
    /// Starts a melt with the old picture; makes the 320 display draws.
    pub fn start(g: &mut Game, old: &[u8]) -> Melt {
        let mut y = [0i32; 160];
        let mut prev = 0;
        for i in 0..320 {
            let v = if i == 0 { -((g.rng.m() % 16) as i32) } else {
                let r = (g.rng.m() % 3) as i32 - 1;
                let mut v = prev + r;
                if v > 0 { v = 0; } else if v == -16 { v = -15; }
                v
            };
            if i < 160 { y[i] = v; }
            prev = v;
        }
        Melt { y, old: old.to_vec() }
    }
    /// One step; returns true if no strip was below 200.
    pub fn step(&mut self) -> bool {
        let mut done = true;
        for v in self.y.iter_mut() {
            if *v < 0 { *v += 1; done = false; }
            else if *v < 200 {
                let mut dy = if *v < 16 { *v + 1 } else { 8 };
                if *v + dy >= 200 { dy = 200 - *v; }
                *v += dy;
                done = false;
            }
        }
        done
    }
    /// The picture of the melt: upper rows new, below them the old picture moved down.
    pub fn compose(&self, new: &[u8], out: &mut [u8]) {
        for (i, &v) in self.y.iter().enumerate() {
            let v2 = (v.max(0) * 2) as usize;
            for x in i * 4..i * 4 + 4 {
                for y in 0..SH {
                    out[y * SW + x] = if y < v2 { new[y * SW + x] } else { self.old[(y - v2) * SW + x] };
                }
            }
        }
    }
}
