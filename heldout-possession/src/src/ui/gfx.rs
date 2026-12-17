//! Drawing helpers for chapter 10: graphics by name, the font (§0.3), text lines.
use crate::video::{for_each_post, patch_header, Video, SCREENHEIGHT, SCREENWIDTH};
use crate::wad::{fatal, Wad};

/// A graphic by name; missing is a fatal error (§0.2).
pub fn pic<'a>(wad: &'a Wad, name: &str) -> &'a [u8] {
    wad.lump_by_name(name)
}
pub fn pic_opt<'a>(wad: &'a Wad, name: &str) -> Option<&'a [u8]> {
    wad.check_num(name).map(|i| wad.lump(i))
}
pub fn width(p: &[u8]) -> i32 {
    patch_header(p).width
}
pub fn height(p: &[u8]) -> i32 {
    patch_header(p).height
}

/// Draw a graphic into screen 0.
pub fn draw(v: &mut Video, x: i32, y: i32, p: &[u8]) {
    v.draw_patch(0, x, y, p)
}
pub fn draw_name(v: &mut Video, wad: &Wad, x: i32, y: i32, name: &str) {
    v.draw_patch(0, x, y, pic(wad, name))
}

/// Draw a graphic into a 320×200 buffer (status bar background).
pub fn draw_buf(buf: &mut [u8], x: i32, y: i32, p: &[u8]) {
    let h = patch_header(p);
    let x0 = x - h.leftoffset;
    let y0 = y - h.topoffset;
    if x0 < 0 || x0 + h.width > SCREENWIDTH as i32 || y0 < 0 || y0 + h.height > SCREENHEIGHT as i32 {
        fatal(&format!("Bad V_DrawPatch (x={x0}, y={y0})"));
    }
    for c in 0..h.width {
        for_each_post(p, c, |top, px| {
            for (i, &b) in px.iter().enumerate() {
                buf[(y0 + top + i as i32) as usize * SCREENWIDTH + (x0 + c) as usize] = b;
            }
        });
    }
}

/// Font graphic of a character (small letters as capitals), None for anything outside `!`..`_`.
pub fn font_char(wad: &Wad, c: u8) -> Option<&[u8]> {
    let c = c.to_ascii_uppercase();
    if (33..=95).contains(&c) {
        Some(pic(wad, &format!("STCFN{:03}", c)))
    } else {
        None
    }
}
pub fn font_height(wad: &Wad) -> i32 {
    height(pic(wad, "STCFN033"))
}
/// Width of a text (§0.3).
pub fn text_width(wad: &Wad, s: &[u8]) -> i32 {
    s.iter().map(|&c| font_char(wad, c).map(width).unwrap_or(4)).sum()
}

/// Menu text (§4.1): line break back to x and 12 down; a character beyond column 320 ends it.
pub fn write_text(v: &mut Video, wad: &Wad, x: i32, y: i32, s: &[u8]) {
    write_text_ex(v, wad, x, y, s, 12, usize::MAX)
}
/// Text with line step `lh`, at most `count` characters (line breaks count).
pub fn write_text_ex(v: &mut Video, wad: &Wad, x: i32, y: i32, s: &[u8], lh: i32, count: usize) {
    let (mut cx, mut cy) = (x, y);
    for &c in s.iter().take(count) {
        if c == b'\n' {
            cx = x;
            cy += lh;
            continue;
        }
        match font_char(wad, c) {
            None => cx += 4,
            Some(p) => {
                let w = width(p);
                if cx + w > SCREENWIDTH as i32 {
                    break;
                }
                v.draw_patch(0, cx, cy, p);
                cx += w;
            }
        }
    }
}

/// A line of the status-line kind (§2.1), with optional cursor `_`.
pub fn draw_hu_line(v: &mut Video, wad: &Wad, x: i32, y: i32, s: &[u8], cursor: bool) {
    let mut x = x;
    for &c in s {
        match font_char(wad, c) {
            Some(p) => {
                let w = width(p);
                if x + w > SCREENWIDTH as i32 {
                    break;
                }
                v.draw_patch(0, x, y, p);
                x += w;
            }
            None => {
                x += 4;
                if x >= SCREENWIDTH as i32 {
                    break;
                }
            }
        }
    }
    if cursor {
        let p = pic(wad, "STCFN095");
        if x + width(p) <= SCREENWIDTH as i32 {
            v.draw_patch(0, x, y, p);
        }
    }
}

/// Column `col` of a graphic at screen column x from row 0, offsets ignored (bunny scroll).
pub fn draw_patch_col(v: &mut Video, x: i32, p: &[u8], col: i32) {
    let s = &mut v.screens[0];
    for_each_post(p, col, |top, px| {
        for (i, &b) in px.iter().enumerate() {
            let y = top + i as i32;
            if (y as usize) < SCREENHEIGHT {
                s[y as usize * SCREENWIDTH + x as usize] = b;
            }
        }
    });
}

/// Fill the screen with a 64×64 flat (finale text).
pub fn tile_flat(v: &mut Video, flat: &[u8]) {
    let s = &mut v.screens[0];
    for y in 0..SCREENHEIGHT {
        for x in 0..SCREENWIDTH {
            s[y * SCREENWIDTH + x] = flat[((y & 63) << 6) + (x & 63)];
        }
    }
}

/// Replace the first %s / %d in a text.
pub fn fmt1(t: &str, arg: &str) -> String {
    for pat in ["%s", "%d", "%i"] {
        if let Some(i) = t.find(pat) {
            return format!("{}{}{}", &t[..i], arg, &t[i + 2..]);
        }
    }
    t.to_string()
}
