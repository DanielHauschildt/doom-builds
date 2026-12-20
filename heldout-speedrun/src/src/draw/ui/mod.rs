//! Drawing of the screens over the game (chapter 10): status bar, texts,
//! automap, menus, intermission, finale and the speedrun texts.
pub mod stbar;
pub mod hud;
pub mod automap;
pub mod menu;
pub mod wi;
pub mod finale;

use crate::draw::video::{patch_header, Screen, SCREENWIDTH};
use crate::game::Game;

/// The font of chapter 10 §0.3, as lump numbers.
pub struct Font {
    pub lumps: [Option<usize>; 63],
    pub height: i32,
}

impl Font {
    pub fn new(g: &Game) -> Font {
        let mut lumps = [None; 63];
        for (i, l) in lumps.iter_mut().enumerate() {
            *l = g.wad.check_num(&format!("STCFN{:03}", i + 33));
        }
        let height = lumps[0].map(|l| patch_header(g.wad.lump(l)).height).unwrap_or(7);
        Font { lumps, height }
    }

    /// Lump of a character, None for one outside the font (a step of 4).
    pub fn glyph<'a>(&self, g: &'a Game, c: u8) -> Option<&'a [u8]> {
        let c = c.to_ascii_uppercase();
        if (33..=95).contains(&c) {
            match self.lumps[(c - 33) as usize] {
                Some(l) => Some(g.wad.lump(l)),
                None => crate::fatal(&format!("W_GetNumForName: STCFN{:03} not found!", c)),
            }
        } else {
            None
        }
    }

    pub fn width_of(&self, g: &Game, c: u8) -> i32 {
        match self.glyph(g, c) {
            Some(p) => patch_header(p).width,
            None => 4,
        }
    }

    /// Width of a text: the sum of its steps.
    pub fn text_width(&self, g: &Game, s: &str) -> i32 {
        s.bytes().map(|c| self.width_of(g, c)).sum()
    }

    /// A text line as messages are drawn (chapter 10 §2.1): stops before a
    /// character that would go beyond 320, and after a step of 4 that
    /// reaches 320. With `cursor`, `_` follows if it fits.
    pub fn draw_line(&self, g: &Game, scr: &mut Screen, x: i32, y: i32, s: &str, cursor: bool) {
        let mut x = x;
        for c in s.bytes().take(80) {
            match self.glyph(g, c) {
                Some(p) if c != b' ' => {
                    let w = patch_header(p).width;
                    if x + w > SCREENWIDTH as i32 {
                        break;
                    }
                    scr.draw_patch(x, y, p);
                    x += w;
                }
                _ => {
                    x += 4;
                    if x >= SCREENWIDTH as i32 {
                        break;
                    }
                }
            }
        }
        if cursor {
            if let Some(p) = self.glyph(g, b'_') {
                if x + patch_header(p).width <= SCREENWIDTH as i32 {
                    scr.draw_patch(x, y, p);
                }
            }
        }
    }

    /// Menu text (chapter 10 §4.1): a line break goes back to x and
    /// `line_step` down; a character that would go beyond 320 ends the text.
    /// At most `count` characters (a line break counts) if given.
    pub fn draw_text(&self, g: &Game, scr: &mut Screen, x: i32, y: i32, s: &str, line_step: i32, count: Option<usize>) {
        let (mut cx, mut cy) = (x, y);
        for (n, c) in s.bytes().enumerate() {
            if let Some(m) = count {
                if n >= m {
                    break;
                }
            }
            if c == b'\n' {
                cx = x;
                cy += line_step;
                continue;
            }
            match self.glyph(g, c) {
                Some(p) => {
                    let w = patch_header(p).width;
                    if cx + w > SCREENWIDTH as i32 {
                        break;
                    }
                    scr.draw_patch(cx, cy, p);
                    cx += w;
                }
                None => cx += 4,
            }
        }
    }
}

/// A graphic by name; missing is a fatal error.
pub fn patch<'a>(g: &'a Game, name: &str) -> &'a [u8] {
    match g.wad.check_num(name) {
        Some(l) => g.wad.lump(l),
        None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
    }
}

/// Draws a graphic by name at (x, y) with its offsets.
pub fn draw_named(g: &Game, scr: &mut Screen, x: i32, y: i32, name: &str) {
    let p = patch(g, name);
    scr.draw_patch(x, y, p);
}

/// The speedrun texts of a level picture (VARIANT §5). `r` and `t` are the
/// first column right of the view and the top row of the view (320 and 0
/// with the automap open).
pub fn draw_speedrun_hud(g: &Game, font: &Font, scr: &mut Screen, r: i32, t: i32) {
    let lines = g.sr_hud_lines();
    for (k, line) in lines.iter().enumerate() {
        if let Some(s) = line {
            let w = font.text_width(g, s);
            let x = (r - 2 - w).max(0);
            let y = t + 2 + k as i32 * (font.height + 1);
            font.draw_line(g, scr, x, y, s, false);
        }
    }
}
