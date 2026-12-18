//! The small font and helpers for graphics by name (chapter 10 §0.2, §0.3).
use crate::game::Game;
use crate::video::{patch_size, Screen};

/// Lump of the font character for byte `c` (small letters as capitals), or None if it draws nothing.
pub fn font_lump(g: &Game, c: u8) -> Option<usize> {
    let c = c.to_ascii_uppercase();
    if !(33..=95).contains(&c) { return None; }
    Some(g.wad.get(&format!("STCFN{:03}", c)))
}

/// Width of a graphic lump.
pub fn lump_width(g: &Game, l: usize) -> i32 { patch_size(g.wad.data(l)).0 }
pub fn lump_height(g: &Game, l: usize) -> i32 { patch_size(g.wad.data(l)).1 }
pub fn width_of(g: &Game, name: &str) -> i32 { lump_width(g, g.wad.get(name)) }
pub fn height_of(g: &Game, name: &str) -> i32 { lump_height(g, g.wad.get(name)) }

/// Height of `!`.
pub fn font_height(g: &Game) -> i32 { height_of(g, "STCFN033") }

/// The width of a text (§0.3): sum of the steps.
pub fn text_width(g: &Game, s: &[u8]) -> i32 {
    s.iter().map(|&c| match font_lump(g, c) { Some(l) => lump_width(g, l), None => 4 }).sum()
}

/// Draws a graphic by name at (x, y), offsets applied; fatal if missing or not fitting.
pub fn draw(g: &Game, scr: &mut Screen, x: i32, y: i32, name: &str) {
    let l = g.wad.get(name);
    scr.draw_patch(x, y, g.wad.data(l));
}

/// Menu text (§4.1): line breaks go back to x and 12 down; a character beyond column 320 ends the text.
pub fn write_text(g: &Game, scr: &mut Screen, x: i32, y: i32, s: &[u8]) {
    let (mut cx, mut cy) = (x, y);
    for &c in s {
        if c == b'\n' { cx = x; cy += 12; continue; }
        match font_lump(g, c) {
            None => cx += 4,
            Some(l) => {
                let w = lump_width(g, l);
                if cx + w > 320 { break; }
                scr.draw_patch(cx, cy, g.wad.data(l));
                cx += w;
            }
        }
    }
}
