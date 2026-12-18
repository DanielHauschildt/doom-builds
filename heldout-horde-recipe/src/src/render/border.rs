//! View window and border (chapter 09 §2, §14.1). OWNER: renderer agent.
use crate::game::Game;
use crate::render::video::{Screen, SCREENWIDTH};

/// Rows above the status bar.
const VIEWAREA_H: i32 = 168;

/// (x, y, width, height) of the view window in screen pixels.
pub fn view_window(blocks: i32, _detail: i32) -> (i32, i32, i32, i32) {
    if blocks >= 11 {
        (0, 0, 320, 200)
    } else {
        let w = blocks * 32;
        let h = (blocks * 168 / 10) & !7;
        ((320 - w) / 2, (168 - h) / 2, w, h)
    }
}

/// The picture of the border pattern around a view of this size (the "back screen").
/// Rows 0..167 hold the flat pattern with the frame pictures; rows below are 0.
pub fn make_back_screen(g: &Game, blocks: i32) -> Screen {
    let mut back = Screen::default();
    if blocks >= 10 {
        return back;
    }
    let flat = if g.is_doom2() { "GRNROCK" } else { "FLOOR7_2" };
    match g.wad.get(flat) {
        Some(d) => {
            for y in 0..VIEWAREA_H {
                for x in 0..SCREENWIDTH as i32 {
                    back.pixels[y as usize * SCREENWIDTH + x as usize] =
                        d.get(((y & 63) * 64 + (x & 63)) as usize).copied().unwrap_or(0);
                }
            }
        }
        None => panic!("FATAL: W_GetNumForName: {} not found!", flat),
    }
    let (l, t, w, h) = view_window(blocks, 0);
    let r = l + w - 1;
    let b = t + h - 1;
    let mut x = l;
    while x <= r {
        back.draw_named(&g.wad, x, t - 8, "BRDR_T");
        x += 8;
    }
    let mut x = l;
    while x <= r {
        back.draw_named(&g.wad, x, b + 1, "BRDR_B");
        x += 8;
    }
    let mut y = t;
    while y <= b {
        back.draw_named(&g.wad, l - 8, y, "BRDR_L");
        y += 8;
    }
    let mut y = t;
    while y <= b {
        back.draw_named(&g.wad, r + 1, y, "BRDR_R");
        y += 8;
    }
    back.draw_named(&g.wad, l - 8, t - 8, "BRDR_TL");
    back.draw_named(&g.wad, r + 1, t - 8, "BRDR_TR");
    back.draw_named(&g.wad, l - 8, b + 1, "BRDR_BL");
    back.draw_named(&g.wad, r + 1, b + 1, "BRDR_BR");
    back
}

fn copy_run(back: &Screen, scr: &mut Screen, y: i32, x: i32, n: i32) {
    if !(0..200).contains(&y) {
        return;
    }
    let x0 = x.clamp(0, SCREENWIDTH as i32) as usize;
    let x1 = (x + n).clamp(0, SCREENWIDTH as i32) as usize;
    let o = y as usize * SCREENWIDTH;
    scr.pixels[o + x0..o + x1].copy_from_slice(&back.pixels[o + x0..o + x1]);
}

/// Paints the whole border from the back screen (rows 0..167 outside the view).
pub fn draw_view_border(back: &Screen, scr: &mut Screen, blocks: i32) {
    if blocks >= 10 {
        return;
    }
    let (l, t, w, h) = view_window(blocks, 0);
    for y in 0..VIEWAREA_H {
        if y < t || y >= t + h {
            copy_run(back, scr, y, 0, SCREENWIDTH as i32);
        } else {
            copy_run(back, scr, y, 0, l);
            copy_run(back, scr, y, l + w, SCREENWIDTH as i32 - (l + w));
        }
    }
}

/// Restores rows y..y+h of the border outside the view (chapter 10 §0.5), with the low detail mistake:
/// in view rows the right strip starts at the view's left edge plus the number of view columns.
pub fn restore_border_rows(back: &Screen, scr: &mut Screen, y: i32, h: i32, blocks: i32, detail: i32) {
    if blocks >= 10 {
        return;
    }
    let (l, t, w, vh) = view_window(blocks, detail);
    let cols = w >> detail.clamp(0, 1);
    for yy in y..y + h {
        if yy < t || yy >= t + vh {
            copy_run(back, scr, yy, 0, SCREENWIDTH as i32);
        } else {
            copy_run(back, scr, yy, 0, l);
            copy_run(back, scr, yy, l + cols, l);
        }
    }
}
