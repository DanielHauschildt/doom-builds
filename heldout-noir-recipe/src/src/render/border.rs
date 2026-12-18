// The view border and the melt (chapter 09 §14).
use super::*;
use crate::wad::{rd16, rd32};

/// Draws a picture at x, y by §1.2 into a 320-wide buffer of `h` rows; a picture not entirely on the screen is fatal.
fn draw_patch(buf: &mut [u8], h: i32, x: i32, y: i32, d: &[u8]) {
    if d.len() < 8 {
        return;
    }
    let width = rd16(d, 0) as i32;
    let height = rd16(d, 2) as i32;
    let x = x - rd16(d, 4) as i32;
    let y = y - rd16(d, 6) as i32;
    if x < 0 || x + width > SCREENWIDTH || y < 0 || y + height > SCREENHEIGHT {
        crate::fatal("Bad V_DrawPatch");
    }
    for col in 0..width {
        let ofs = 8 + 4 * col as usize;
        if ofs + 4 > d.len() {
            break;
        }
        let mut p = rd32(d, ofs) as u32 as usize;
        while p < d.len() && d[p] != 0xff {
            let topdelta = d[p] as i32;
            let length = d.get(p + 1).copied().unwrap_or(0) as usize;
            for k in 0..length {
                let yy = y + topdelta + k as i32;
                if yy < h {
                    buf[yy as usize * SCREENWIDTH as usize + (x + col) as usize] = d.get(p + 3 + k).copied().unwrap_or(0);
                }
            }
            p += length + 4;
        }
    }
}

impl Game {
    pub(super) fn draw_view_border_impl(&mut self) {
        let v = &self.view;
        if v.scaledviewwidth == 0 || v.scaledviewwidth == SCREENWIDTH {
            return;
        }
        const H: i32 = SCREENHEIGHT - 32;
        let mut buf = vec![0u8; (SCREENWIDTH * H) as usize];
        let name = if self.is_commercial() { "GRNROCK" } else { "FLOOR7_2" };
        if let Some(l) = self.wad.check(name) {
            let f = self.wad.data(l);
            for y in 0..H as usize {
                for x in 0..SCREENWIDTH as usize {
                    buf[y * SCREENWIDTH as usize + x] = f.get(((y & 63) << 6) + (x & 63)).copied().unwrap_or(0);
                }
            }
        }
        let (l, t) = (v.viewwindowx, v.viewwindowy);
        let (w, h) = (v.scaledviewwidth, v.viewheight);
        let pic = |n: &str| -> Vec<u8> {
            match self.wad.check(n) {
                Some(i) => self.wad.data(i).to_vec(),
                None => crate::fatal(&format!("W_GetNumForName: {} not found!", n)),
            }
        };
        let (pt, pb, pl, pr) = (pic("BRDR_T"), pic("BRDR_B"), pic("BRDR_L"), pic("BRDR_R"));
        let mut x = 0;
        while x < w {
            draw_patch(&mut buf, H, l + x, t - 8, &pt);
            x += 8;
        }
        let mut x = 0;
        while x < w {
            draw_patch(&mut buf, H, l + x, t + h, &pb);
            x += 8;
        }
        let mut y = 0;
        while y < h {
            draw_patch(&mut buf, H, l - 8, t + y, &pl);
            y += 8;
        }
        let mut y = 0;
        while y < h {
            draw_patch(&mut buf, H, l + w, t + y, &pr);
            y += 8;
        }
        draw_patch(&mut buf, H, l - 8, t - 8, &pic("BRDR_TL"));
        draw_patch(&mut buf, H, l + w, t - 8, &pic("BRDR_TR"));
        draw_patch(&mut buf, H, l - 8, t + h, &pic("BRDR_BL"));
        draw_patch(&mut buf, H, l + w, t + h, &pic("BRDR_BR"));
        // copy everything outside the view in rows 0..167
        for y in 0..H {
            for x in 0..SCREENWIDTH {
                if y >= t && y < t + h && x >= l && x < l + w {
                    continue;
                }
                let o = (y * SCREENWIDTH + x) as usize;
                self.screen[o] = buf[o];
            }
        }
    }

    pub(super) fn wipe_end_impl(&mut self) {
        let n = (SCREENWIDTH * SCREENHEIGHT) as usize;
        self.view.wipe_scr_end = self.screen.clone();
        if self.view.wipe_scr_start.len() != n {
            self.view.wipe_scr_start = vec![0; n];
        }
        // the old picture is shown again
        self.screen.copy_from_slice(&self.view.wipe_scr_start);
        // 320 display draws; only the first 160 offsets are used
        let mut y = vec![0i32; SCREENWIDTH as usize];
        y[0] = -(self.rng.m_random() % 16);
        for i in 1..SCREENWIDTH as usize {
            let r = (self.rng.m_random() % 3) - 1;
            y[i] = y[i - 1] + r;
            if y[i] > 0 {
                y[i] = 0;
            } else if y[i] == -16 {
                y[i] = -15;
            }
        }
        self.view.wipe_y = y;
    }

    pub(super) fn wipe_do_impl(&mut self, tics: i32) -> bool {
        let v = &mut self.view;
        if v.wipe_y.is_empty() {
            return true;
        }
        let width = (SCREENWIDTH / 2) as usize;
        let height = SCREENHEIGHT;
        let mut done = true;
        let screen = &mut self.screen;
        for _ in 0..tics.max(1) {
            for i in 0..width {
                let yi = v.wipe_y[i];
                if yi < 0 {
                    v.wipe_y[i] += 1;
                    done = false;
                } else if yi < height {
                    let mut dy = if yi < 16 { yi + 1 } else { 8 };
                    if yi + dy >= height {
                        dy = height - yi;
                    }
                    // newly revealed rows of the new picture
                    for r in yi..yi + dy {
                        let o = r as usize * SCREENWIDTH as usize + 2 * i;
                        screen[o] = v.wipe_scr_end[o];
                        screen[o + 1] = v.wipe_scr_end[o + 1];
                    }
                    let ny = yi + dy;
                    v.wipe_y[i] = ny;
                    // the old picture, moved down
                    for r in ny..height {
                        let o = r as usize * SCREENWIDTH as usize + 2 * i;
                        let s = (r - ny) as usize * SCREENWIDTH as usize + 2 * i;
                        screen[o] = v.wipe_scr_start[s];
                        screen[o + 1] = v.wipe_scr_start[s + 1];
                    }
                    done = false;
                }
            }
        }
        if done {
            v.wipe_y.clear();
        }
        done
    }
}
