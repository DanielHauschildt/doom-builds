//! The 320x200 picture and drawing of pictures in the patch format (chapter 03 §4.1).
pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

/// Five screens as in the original: 0 is shown, 1-3 scratch (wipe), 4 status bar background.
pub struct Video {
    pub screens: [Vec<u8>; 5],
    /// palette index currently shown (0..13)
    pub palette: usize,
}

impl Video {
    pub fn new() -> Video {
        Video { screens: std::array::from_fn(|_| vec![0u8; SCREENWIDTH * SCREENHEIGHT]), palette: 0 }
    }
}

/// A parsed view of a picture lump.
pub struct Patch<'a> {
    pub data: &'a [u8],
    pub width: i32,
    pub height: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
}

impl<'a> Patch<'a> {
    pub fn new(data: &'a [u8]) -> Patch<'a> {
        if data.len() < 8 {
            return Patch { data, width: 0, height: 0, leftoffset: 0, topoffset: 0 };
        }
        Patch {
            data,
            width: i16::from_le_bytes([data[0], data[1]]) as i32,
            height: i16::from_le_bytes([data[2], data[3]]) as i32,
            leftoffset: i16::from_le_bytes([data[4], data[5]]) as i32,
            topoffset: i16::from_le_bytes([data[6], data[7]]) as i32,
        }
    }
    pub fn column_offset(&self, col: i32) -> usize {
        let o = 8 + col as usize * 4;
        u32::from_le_bytes([self.data[o], self.data[o + 1], self.data[o + 2], self.data[o + 3]]) as usize
    }
    /// Iterates the posts (topdelta, pixels) of a column.
    pub fn posts(&self, col: i32) -> Vec<(i32, &'a [u8])> {
        let mut out = Vec::new();
        let mut o = self.column_offset(col);
        let d: &'a [u8] = self.data;
        while o < d.len() && d[o] != 0xff {
            let top = d[o] as i32;
            let len = d.get(o + 1).copied().unwrap_or(0) as usize;
            let start = (o + 3).min(d.len());
            let end = (o + 3 + len).min(d.len());
            out.push((top, &d[start..end]));
            o += len + 4;
        }
        out
    }
}

/// V_DrawPatch with clipping to the screen (pixels outside are skipped).
pub fn draw_patch(screen: &mut [u8], x: i32, y: i32, data: &[u8]) {
    draw_patch_ex(screen, x, y, data, false, None);
}
pub fn draw_patch_flipped(screen: &mut [u8], x: i32, y: i32, data: &[u8]) {
    draw_patch_ex(screen, x, y, data, true, None);
}
/// Draws with an optional color translation table.
pub fn draw_patch_ex(screen: &mut [u8], x: i32, y: i32, data: &[u8], flip: bool, trans: Option<&[u8]>) {
    let p = Patch::new(data);
    let x0 = x - p.leftoffset;
    let y0 = y - p.topoffset;
    for c in 0..p.width {
        let sx = x0 + c;
        if sx < 0 || sx >= SCREENWIDTH as i32 {
            continue;
        }
        let col = if flip { p.width - 1 - c } else { c };
        for (top, px) in p.posts(col) {
            for (i, &v) in px.iter().enumerate() {
                let sy = y0 + top + i as i32;
                if sy < 0 || sy >= SCREENHEIGHT as i32 {
                    continue;
                }
                let v = match trans {
                    Some(t) => t[v as usize],
                    None => v,
                };
                screen[sy as usize * SCREENWIDTH + sx as usize] = v;
            }
        }
    }
}

/// Copies a rectangle from one screen to another.
pub fn copy_rect(src: &[u8], dst: &mut [u8], x: usize, y: usize, w: usize, h: usize) {
    for yy in y..(y + h).min(SCREENHEIGHT) {
        let a = yy * SCREENWIDTH + x;
        let b = a + w.min(SCREENWIDTH - x);
        dst[a..b].copy_from_slice(&src[a..b]);
    }
}
