//! The 320x200 screens, patch drawing and the palette (spec ch09 §2, ch10 §10.0).
use crate::tables::GAMMA;
use crate::wad::{rd16, rd32, Wad};

pub const W: usize = 320;
pub const H: usize = 200;

pub struct Video {
    /// 0 visible frame, 1 background, 2/3 wipe start/end, 4 status bar background
    pub screens: [Vec<u8>; 5],
    /// number of the active PLAYPAL palette
    pub palette: usize,
    pub gamma: usize,
}

impl Default for Video {
    fn default() -> Self {
        Video { screens: std::array::from_fn(|_| vec![0; W * H]), palette: 0, gamma: 0 }
    }
}

pub struct Patch<'a>(pub &'a [u8]);

impl Patch<'_> {
    pub fn width(&self) -> i32 {
        rd16(self.0, 0) as i32
    }
    pub fn height(&self) -> i32 {
        rd16(self.0, 2) as i32
    }
    pub fn left(&self) -> i32 {
        rd16(self.0, 4) as i32
    }
    pub fn top(&self) -> i32 {
        rd16(self.0, 6) as i32
    }
    /// Draws source column `c` at (x, y); pixels outside the screen are dropped.
    fn column(&self, scr: &mut [u8], c: i32, x: i32, y: i32) {
        let d = self.0;
        let mut p = rd32(d, 8 + 4 * c as usize) as usize;
        while p + 1 < d.len() && d[p] != 0xFF {
            let (top, len) = (d[p] as i32, d[p + 1] as usize);
            for (k, &v) in d[p + 3..].iter().take(len).enumerate() {
                let o = (y + top + k as i32) * W as i32 + x;
                if let Some(q) = scr.get_mut(o as usize) {
                    *q = v;
                }
            }
            p += len + 4;
        }
    }
}

/// V_DrawPatch / V_DrawPatchFlipped. Patches not entirely on screen are skipped.
pub fn draw_patch(scr: &mut [u8], data: &[u8], x: i32, y: i32, flip: bool) {
    let p = Patch(data);
    let (x, y, w, h) = (x - p.left(), y - p.top(), p.width(), p.height());
    if x < 0 || x + w > W as i32 || y < 0 || y + h > H as i32 {
        return;
    }
    for c in 0..w {
        p.column(scr, if flip { w - 1 - c } else { c }, x + c, y);
    }
}

impl Video {
    pub fn patch(&mut self, wad: &Wad, name: &str, scrn: usize, x: i32, y: i32) {
        draw_patch(&mut self.screens[scrn], wad.by_name(name), x, y, false);
    }

    /// One raw patch column at the top of the screen (bunny scroll).
    pub fn raw_column(&mut self, wad: &Wad, name: &str, c: i32, x: i32) {
        Patch(wad.by_name(name)).column(&mut self.screens[0], c, x, 0);
    }

    /// Tiles a 64x64 flat over the first `rows` rows.
    pub fn tile(&mut self, wad: &Wad, flat: &str, scrn: usize, rows: usize) {
        let f = wad.by_name(flat);
        for (y, row) in self.screens[scrn].chunks_mut(W).take(rows).enumerate() {
            for (x, p) in row.iter_mut().enumerate() {
                *p = f[(y & 63) * 64 + (x & 63)];
            }
        }
    }

    /// Copies `n` bytes at `ofs` from screen 1 to screen 0 (R_VideoErase).
    pub fn erase(&mut self, ofs: i32, n: i32) {
        if n > 0 {
            let r = ofs as usize..(ofs + n) as usize;
            let (a, b) = self.screens.split_at_mut(1);
            a[0][r.clone()].copy_from_slice(&b[0][r]);
        }
    }

    /// The active palette as the VGA showed it.
    pub fn rgb_palette(&self, playpal: &[u8]) -> [u8; 768] {
        let src = &playpal[self.palette * 768..][..768];
        std::array::from_fn(|i| GAMMA[self.gamma][src[i] as usize] & 0xFC)
    }
}

/// HUD font helpers (STCFN033..095)
pub fn glyph(wad: &Wad, c: u8) -> Option<&[u8]> {
    let c = c.to_ascii_uppercase();
    if !(b'!'..=b'_').contains(&c) {
        return None;
    }
    Some(wad.by_name(&format!("STCFN{c:03}")))
}

pub fn font_height(wad: &Wad) -> i32 {
    Patch(wad.by_name("STCFN033")).height()
}

/// M_StringWidth
pub fn string_width(wad: &Wad, s: &str) -> i32 {
    s.bytes().map(|c| glyph(wad, c).map_or(4, |d| Patch(d).width())).sum()
}

/// M_WriteText
pub fn write_text(scr: &mut [u8], wad: &Wad, x: i32, y: i32, s: &str) {
    let (mut cx, mut cy) = (x, y);
    for c in s.bytes() {
        if c == b'\n' {
            cx = x;
            cy += 12;
            continue;
        }
        let Some(d) = glyph(wad, c) else {
            cx += 4;
            continue;
        };
        let w = Patch(d).width();
        if cx + w > W as i32 {
            break;
        }
        draw_patch(scr, d, cx, cy, false);
        cx += w;
    }
}
