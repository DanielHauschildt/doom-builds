//! The font of chapter 10 §0.3: `STCFN033` to `STCFN095`, small letters drawn as capitals,
//! every other character (also the space) draws nothing and moves on by 4 pixels.
use crate::video::{Patch, SCREENWIDTH};
use crate::wad::Wad;

pub const FONTSTART: u8 = b'!';
pub const FONTEND: u8 = b'_';

/// The graphic of a character, if it is one of the font (after making it a capital).
pub fn glyph<'a>(wad: &'a Wad, c: u8) -> Option<&'a [u8]> {
    let c = c.to_ascii_uppercase();
    if c < FONTSTART || c > FONTEND {
        return None;
    }
    Some(super::patch(wad, &format!("STCFN{:03}", c)))
}

/// How far a character moves on: the width of its graphic, or 4.
pub fn char_width(wad: &Wad, c: u8) -> i32 {
    match glyph(wad, c) {
        Some(d) => Patch::new(d).width,
        None => 4,
    }
}

/// Font height: the height of `!`.
pub fn height(wad: &Wad) -> i32 {
    Patch::new(super::patch(wad, "STCFN033")).height
}

/// Width of a text: the sum of the steps of its characters (line breaks count as other characters, 4).
pub fn text_width(wad: &Wad, text: &str) -> i32 {
    text.bytes().map(|c| char_width(wad, c)).sum()
}

/// Draws one line of text at (x, y). A character of the font that would go beyond column 320 ends
/// the text (menu rule, chapter 10 §4.1). Line breaks go back to `x` and `line_height` down.
/// Returns the x after the last character.
pub fn draw_text_lh(screen: &mut [u8], wad: &Wad, x: i32, y: i32, text: &str, line_height: i32) -> i32 {
    let mut cx = x;
    let mut cy = y;
    for c in text.bytes() {
        if c == b'\n' {
            cx = x;
            cy += line_height;
            continue;
        }
        match glyph(wad, c) {
            None => cx += 4,
            Some(d) => {
                let w = Patch::new(d).width;
                if cx + w > SCREENWIDTH as i32 {
                    break;
                }
                crate::video::draw_patch(screen, cx, cy, d);
                cx += w;
            }
        }
    }
    cx
}

/// Menu text (chapter 10 §4.1): line breaks go 12 pixels down.
pub fn draw_text(screen: &mut [u8], wad: &Wad, x: i32, y: i32, text: &str) -> i32 {
    draw_text_lh(screen, wad, x, y, text, 12)
}

/// x for a centered text: 160 - width / 2, rounded down.
pub fn centered_x(wad: &Wad, text: &str) -> i32 {
    160 - (text_width(wad, text) >> 1)
}

/// Draws a heads-up line (chapter 10 §2.1): at most 80 characters, stops before a character of the
/// font that would go beyond column 320, and after a step of 4 that reaches 320. Returns the x where
/// drawing stopped and whether it stopped early.
pub fn draw_hud_line(screen: &mut [u8], wad: &Wad, x: i32, y: i32, text: &str) -> (i32, bool) {
    let mut cx = x;
    for c in text.bytes().take(80) {
        match glyph(wad, c) {
            None => {
                cx += 4;
                if cx >= SCREENWIDTH as i32 {
                    return (cx, true);
                }
            }
            Some(d) => {
                let w = Patch::new(d).width;
                if cx + w > SCREENWIDTH as i32 {
                    return (cx, true);
                }
                crate::video::draw_patch(screen, cx, y, d);
                cx += w;
            }
        }
    }
    (cx, false)
}
