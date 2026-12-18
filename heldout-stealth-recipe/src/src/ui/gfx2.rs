//! Small drawing helpers shared by the menu, the intermission and the finale (10 §0.2, §0.3).
use crate::game::Game;
use crate::video::{draw_patch, patch_header, SCREENWIDTH};
use crate::wad::Wad;

/// A graphic by name; missing is a fatal error (10 §0.2).
pub fn lump<'a>(wad: &'a Wad, name: &str) -> &'a [u8] { wad.lump(name) }

/// A graphic by name, or None if the game file doesn't have it.
pub fn lump_opt<'a>(wad: &'a Wad, name: &str) -> Option<&'a [u8]> { wad.check(name).map(|i| wad.data(i)) }

/// Draw a graphic at (x, y) with its offsets.
pub fn draw(screen: &mut [u8], wad: &Wad, x: i32, y: i32, name: &str) { draw_patch(screen, x, y, lump(wad, name)); }

pub fn width(p: &[u8]) -> i32 { patch_header(p).width }
pub fn height(p: &[u8]) -> i32 { patch_header(p).height }

pub const HU_FONTSTART: i32 = b'!' as i32;
pub const HU_FONTSIZE: i32 = 63;

/// The font graphic of a character (after upper-casing), or None if it draws nothing.
pub fn font_char(wad: &Wad, c: u8) -> Option<&[u8]> {
    let c = c.to_ascii_uppercase() as i32 - HU_FONTSTART;
    if c < 0 || c >= HU_FONTSIZE { return None; }
    Some(lump(wad, &format!("STCFN{:03}", c + HU_FONTSTART)))
}

/// Font height: the height of `!`.
pub fn font_height(wad: &Wad) -> i32 { height(lump(wad, "STCFN033")) }

/// Width of a text (10 §0.3). Line breaks count like any other non-font character (4), as in the original.
pub fn string_width(wad: &Wad, s: &str) -> i32 {
    s.bytes().map(|c| match font_char(wad, c) { Some(p) => width(p), None => 4 }).sum()
}

/// Menu text (10 §4.1): a line break goes back to x and `line_step` pixels down; a character that would
/// go beyond column 320 ends the text. `limit` = number of characters to consider (finale text).
pub fn write_text(screen: &mut [u8], wad: &Wad, x: i32, y: i32, s: &str, line_step: i32, limit: Option<usize>) {
    let (mut cx, mut cy) = (x, y);
    for (n, c) in s.bytes().enumerate() {
        if let Some(l) = limit { if n >= l { break; } }
        if c == b'\n' { cx = x; cy += line_step; continue; }
        match font_char(wad, c) {
            None => { cx += 4; }
            Some(p) => {
                let w = width(p);
                if cx + w > SCREENWIDTH as i32 { break; }
                draw_patch(screen, cx, cy, p);
                cx += w;
            }
        }
    }
}

/// A sound from nowhere (chapter 11).
pub fn sound(game: &mut Game, sfx: i32) {
    let Game { sound, rng, .. } = game;
    sound.start(rng, None, sfx, None);
}

/// Number of a music track by its name in music.json.
pub fn music_num(name: &str) -> i32 {
    crate::tables::MUSIC_NAMES.iter().position(|&n| n == name).map(|i| i as i32).unwrap_or(0)
}

/// Sprite picture for the cast (03 §4.5): the lump of `sprite`/`frame` in the view for angle 0, or the one for
/// all directions, and whether it is mirrored. For the first pair of a name the last lump counts; the mirrored
/// second pair too (only rotation 0 and 1 matter here).
pub fn sprite_lump(game: &Game, sprite: i32, frame: i32) -> Option<(usize, bool)> {
    let wad = &game.wad;
    let a = &game.assets;
    let name = crate::tables::SPRITE_NAMES.get(sprite as usize)?.as_bytes();
    let fl = b'A' + (frame & 0x7fff) as u8;
    let mut found: Option<(usize, bool)> = None;
    for i in a.firstspritelump..a.lastspritelump {
        let n = &wad.lumps[i].name;
        if &n[0..4] != name { continue; }
        if n[4] == fl && (n[5] == b'0' || n[5] == b'1') { found = Some((i, false)); }
        if n[6] == fl && (n[7] == b'0' || n[7] == b'1') { found = Some((i, true)); }
    }
    found
}
