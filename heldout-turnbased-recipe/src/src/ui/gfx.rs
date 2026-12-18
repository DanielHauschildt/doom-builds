//! Drawing helpers shared by the parts of the ui: graphics by name, the font (chapter 10 §0.2, §0.3).

use crate::draw::video::{self, PatchInfo, SCREENWIDTH};
use crate::game::{fatal, Game};

/// The lump of a graphic, if the game file has it.
pub fn lump<'a>(game: &'a Game, name: &str) -> Option<&'a [u8]> {
    game.wad.check_num(name).map(|l| game.wad.lump(l))
}

pub fn exists(game: &Game, name: &str) -> bool {
    game.wad.check_num(name).is_some()
}

/// Header of a graphic; a missing one is a fatal error.
pub fn info(game: &Game, name: &str) -> PatchInfo {
    match lump(game, name) {
        Some(p) => video::patch_info(p),
        None => fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())),
    }
}

/// Draws a graphic at (x, y) with its offsets. Missing or off-screen is fatal.
pub fn draw(screen: &mut [u8], game: &Game, x: i32, y: i32, name: &str) {
    match lump(game, name) {
        Some(p) => video::draw_patch(screen, x, y, p, false),
        None => fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())),
    }
}

/// Draws a graphic if the game file has it.
pub fn draw_opt(screen: &mut [u8], game: &Game, x: i32, y: i32, name: &str) {
    if let Some(p) = lump(game, name) {
        video::draw_patch(screen, x, y, p, false);
    }
}

/// Copies a rectangle from `src` to `dst` (both 320x200), clipped to the screen.
pub fn copy_rect(src: &[u8], dst: &mut [u8], x: i32, y: i32, w: i32, h: i32) {
    for yy in y.max(0)..(y + h).min(200) {
        let x0 = x.max(0);
        let x1 = (x + w).min(SCREENWIDTH as i32);
        if x1 <= x0 {
            continue;
        }
        let o = yy as usize * SCREENWIDTH;
        dst[o + x0 as usize..o + x1 as usize].copy_from_slice(&src[o + x0 as usize..o + x1 as usize]);
    }
}

/// The font `stcfn033` to `stcfn095` (§0.3).
pub struct Font {
    pub lumps: Vec<Option<usize>>,
    pub height: i32,
}

impl Font {
    pub fn load(game: &Game) -> Font {
        let lumps: Vec<Option<usize>> = (33..=95).map(|c| game.wad.check_num(&format!("STCFN{:03}", c))).collect();
        let height = lumps[0].map(|l| video::patch_info(game.wad.lump(l)).height).unwrap_or(7);
        Font { lumps, height }
    }

    /// The lump of a character (already upper case), or None for "moves on by 4".
    pub fn glyph(&self, c: u8) -> Option<usize> {
        let c = c.to_ascii_uppercase();
        if (33..=95).contains(&c) {
            self.lumps[(c - 33) as usize]
        } else {
            None
        }
    }

    pub fn char_width(&self, game: &Game, c: u8) -> i32 {
        match self.glyph(c) {
            Some(l) => video::patch_info(game.wad.lump(l)).width,
            None => 4,
        }
    }

    /// Width of a text (§0.3).
    pub fn width(&self, game: &Game, s: &str) -> i32 {
        s.bytes().map(|c| self.char_width(game, c)).sum()
    }

    /// Menu text (§4.1): line breaks go 12 down; a character beyond column 320 ends the text.
    pub fn write_menu_text(&self, screen: &mut [u8], game: &Game, x: i32, y: i32, s: &str, line_step: i32, max_chars: Option<usize>) {
        let (mut cx, mut cy) = (x, y);
        for (n, c) in s.bytes().enumerate() {
            if let Some(m) = max_chars {
                if n >= m {
                    break;
                }
            }
            if c == b'\n' {
                cx = x;
                cy += line_step;
                continue;
            }
            match self.glyph(c) {
                None => cx += 4,
                Some(l) => {
                    let p = game.wad.lump(l);
                    let w = video::patch_info(p).width;
                    if cx + w > SCREENWIDTH as i32 {
                        break;
                    }
                    video::draw_patch(screen, cx, cy, p, false);
                    cx += w;
                }
            }
        }
    }

    /// A text line of the messages (§2.1): at most 80 characters; returns the x after the text.
    /// With `cursor`, `_` is drawn after it if it fits.
    pub fn draw_line(&self, screen: &mut [u8], game: &Game, x: i32, y: i32, s: &str, cursor: bool) {
        let mut cx = x;
        for c in s.bytes().take(80) {
            match self.glyph(c) {
                Some(l) => {
                    let p = game.wad.lump(l);
                    let w = video::patch_info(p).width;
                    if cx + w > SCREENWIDTH as i32 {
                        break;
                    }
                    video::draw_patch(screen, cx, y, p, false);
                    cx += w;
                }
                None => {
                    cx += 4;
                    if cx >= SCREENWIDTH as i32 {
                        break;
                    }
                }
            }
        }
        if cursor {
            if let Some(l) = self.glyph(b'_') {
                let p = game.wad.lump(l);
                if cx + video::patch_info(p).width <= SCREENWIDTH as i32 {
                    video::draw_patch(screen, cx, y, p, false);
                }
            }
        }
    }
}
