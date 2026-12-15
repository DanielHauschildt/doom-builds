//! Screens, 2D patch drawing, palette (spec 09 §2, 17 §17.1) and the melt (09 §14).
use crate::fatal;
use crate::game::Game;
use crate::tables::GAMMATABLE;
use crate::wad::*;

pub const SW: usize = 320;
pub const SH: usize = 200;

pub struct Video {
    /// 0 frame, 1 background, 2 wipe start, 3 wipe end, 4 status bar background (320x32 used)
    pub screens: [Vec<u8>; 5],
    /// number of the active PLAYPAL palette
    pub palnum: usize,
    pub usegamma: usize,
    melt: Option<Vec<i32>>,
}

/// Chapter 17: red survives, everything else becomes contrasty grey.
pub fn noir(r: i32, g: i32, b: i32) -> (i32, i32, i32) {
    if r >= 80 && r >= 2 * g && r >= 2 * b {
        return (r, g >> 2, b >> 2);
    }
    let y = (77 * r + 150 * g + 29 * b) >> 8;
    let y = if y < 128 { (y * y) >> 7 } else { 255 - (((255 - y) * (255 - y)) >> 7) };
    (y, y, y)
}

impl Video {
    pub fn new() -> Video {
        Video { screens: std::array::from_fn(|_| vec![0; SW * SH]), palnum: 0, usegamma: 0, melt: None }
    }

    /// The displayed 768-byte RGB palette.
    pub fn palette(&self, playpal: &[u8]) -> Vec<u8> {
        let p = &playpal[self.palnum * 768..self.palnum * 768 + 768];
        let gm = &GAMMATABLE[self.usegamma];
        p.chunks_exact(3)
            .flat_map(|c| {
                let (r, g, b) = noir(c[0] as i32, c[1] as i32, c[2] as i32);
                [gm[r as usize] & 0xFC, gm[g as usize] & 0xFC, gm[b as usize] & 0xFC]
            })
            .collect()
    }

    fn patch_impl(&mut self, x: i32, y: i32, s: usize, p: &[u8], flip: bool) {
        if p.len() < 8 {
            return;
        }
        let (w, h) = (i16le(p, 0), i16le(p, 2));
        let x = x - i16le(p, 4);
        let y = y - i16le(p, 6);
        if x < 0 || x + w > SW as i32 || y < 0 || y + h > SH as i32 {
            if flip {
                fatal("Bad V_DrawPatch in V_DrawPatchFlipped");
            }
            return; // whole patch skipped
        }
        let scr = &mut self.screens[s];
        for col in 0..w {
            let src = if flip { w - 1 - col } else { col };
            let mut o = i32le(p, 8 + src as usize * 4) as usize;
            while o < p.len() && p[o] != 0xFF {
                let top = p[o] as usize;
                let len = p[o + 1] as usize;
                let mut d = (y as usize + top) * SW + (x + col) as usize;
                for k in 0..len {
                    if d < scr.len() {
                        scr[d] = p.get(o + 3 + k).copied().unwrap_or(0);
                    }
                    d += SW;
                }
                o += len + 4;
            }
        }
    }
    /// V_DrawPatch
    pub fn patch(&mut self, x: i32, y: i32, s: usize, p: &[u8]) {
        self.patch_impl(x, y, s, p, false)
    }
    pub fn patch_flipped(&mut self, x: i32, y: i32, s: usize, p: &[u8]) {
        self.patch_impl(x, y, s, p, true)
    }
    pub fn named(&mut self, g: &Game, x: i32, y: i32, s: usize, name: &str) {
        self.patch(x, y, s, g.res.wad.lump(name));
    }

    pub fn copy_rect(&mut self, sx: usize, sy: usize, from: usize, w: usize, h: usize, dx: usize, dy: usize, to: usize) {
        for r in 0..h {
            let so = (sy + r) * SW + sx;
            let d = (dy + r) * SW + dx;
            if from == to {
                self.screens[to].copy_within(so..so + w, d);
            } else {
                let (a, b) = if from < to {
                    let (l, r) = self.screens.split_at_mut(to);
                    (&l[from], &mut r[0])
                } else {
                    let (l, r) = self.screens.split_at_mut(from);
                    (&r[0], &mut l[to])
                };
                b[d..d + w].copy_from_slice(&a[so..so + w]);
            }
        }
    }

    pub fn tile_flat(&mut self, s: usize, flat: &[u8], rows: usize) {
        for y in 0..rows {
            for x in 0..SW {
                self.screens[s][y * SW + x] = flat[(y & 63) * 64 + (x & 63)];
            }
        }
    }

    // ------------------------------------------------------------ melt

    pub fn wipe_start(&mut self) {
        self.screens[2] = self.screens[0].clone();
    }
    /// wipe_EndScreen + wipe_initMelt: draws exactly 320 M_Random numbers.
    pub fn wipe_begin_melt(&mut self, g: &mut Game) {
        self.screens[3] = self.screens[0].clone();
        self.screens[0] = self.screens[2].clone();
        let mut y = vec![0i32; SW];
        y[0] = -(g.m_random() % 16);
        for i in 1..SW {
            let r = (g.m_random() % 3) - 1;
            y[i] = y[i - 1] + r;
            if y[i] > 0 {
                y[i] = 0;
            } else if y[i] == -16 {
                y[i] = -15;
            }
        }
        self.melt = Some(y);
    }
    /// One wipe_ScreenWipe call; returns true when finished.
    pub fn wipe_step(&mut self, ticks: i32) -> bool {
        let Some(mut y) = self.melt.take() else { return true };
        let (st, rest) = {
            let [a, _, b, c, _] = &mut self.screens;
            (a, (&*b, &*c))
        };
        let (start, end) = rest;
        let mut done = true;
        for _ in 0..ticks {
            for i in 0..SW / 2 {
                if y[i] < 0 {
                    y[i] += 1;
                    done = false;
                } else if y[i] < SH as i32 {
                    let dy = (if y[i] < 16 { y[i] + 1 } else { 8 }).min(SH as i32 - y[i]);
                    for r in y[i]..y[i] + dy {
                        let o = r as usize * SW + i * 2;
                        st[o..o + 2].copy_from_slice(&end[o..o + 2]);
                    }
                    y[i] += dy;
                    for r in 0..SH - y[i] as usize {
                        let s = r * SW + i * 2;
                        let d = (r + y[i] as usize) * SW + i * 2;
                        st[d..d + 2].copy_from_slice(&start[s..s + 2]);
                    }
                    done = false;
                }
            }
        }
        if !done {
            self.melt = Some(y);
        }
        done
    }
    /// Skips the intermediate steps: the revealed end screen is what stays visible.
    pub fn wipe_finish(&mut self) {
        self.screens[0] = self.screens[3].clone();
        self.melt = None;
    }
}

#[cfg(test)]
mod tests {
    use super::noir;
    #[test]
    fn spec17_verification() {
        assert_eq!(noir(255, 255, 255), (255, 255, 255));
        assert_eq!(noir(0, 0, 0), (0, 0, 0));
        assert_eq!(noir(255, 0, 0), (255, 0, 0));
        assert_eq!(noir(0, 255, 0), (168, 168, 168));
    }
}
