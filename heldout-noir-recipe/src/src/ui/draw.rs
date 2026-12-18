// Drawing graphics (chapter 03 picture format) and texts (chapter 10 §0.2, §0.3).
use crate::game::Game;

/// width, height, left offset, top offset of a graphic
pub fn patch_dims(d: &[u8]) -> (i32, i32, i32, i32) {
    if d.len() < 8 {
        return (0, 0, 0, 0);
    }
    let r = |o: usize| i16::from_le_bytes([d[o], d[o + 1]]) as i32;
    (r(0), r(2), r(4), r(6))
}

/// draws one column `col` of a graphic at screen column x, top at y (posts by their row)
fn draw_column(buf: &mut [u8], bw: i32, bh: i32, x: i32, y: i32, d: &[u8], col: i32) {
    if x < 0 || x >= bw {
        return;
    }
    let w = patch_dims(d).0;
    if col < 0 || col >= w {
        return;
    }
    let co = 8 + col as usize * 4;
    if co + 4 > d.len() {
        return;
    }
    let mut p = u32::from_le_bytes([d[co], d[co + 1], d[co + 2], d[co + 3]]) as usize;
    loop {
        if p >= d.len() {
            return;
        }
        let top = d[p];
        if top == 0xff {
            return;
        }
        if p + 1 >= d.len() {
            return;
        }
        let len = d[p + 1] as usize;
        let src = p + 3;
        for i in 0..len {
            let yy = y + top as i32 + i as i32;
            if src + i >= d.len() {
                break;
            }
            if yy >= 0 && yy < bh {
                buf[(yy * bw + x) as usize] = d[src + i];
            }
        }
        p += len + 4;
    }
}

/// draws a graphic at (x, y) with its offsets; `fatal_oob`: a graphic not completely inside is a fatal error
pub fn draw_patch_buf(buf: &mut [u8], bw: i32, bh: i32, x: i32, y: i32, d: &[u8], flip: bool, fatal_oob: bool) {
    let (w, h, lo, to) = patch_dims(d);
    let x0 = x - lo;
    let y0 = y - to;
    if fatal_oob && (x0 < 0 || x0 + w > bw || y0 < 0 || y0 + h > bh) {
        crate::fatal(&format!("Bad V_DrawPatch: graphic at {},{} ({}x{}) outside the screen", x0, y0, w, h));
    }
    for c in 0..w {
        let src = if flip { w - 1 - c } else { c };
        draw_column(buf, bw, bh, x0 + c, y0, d, src);
    }
}

impl Game {
    pub(crate) fn lump_num(&self, name: &str) -> usize {
        match self.wad.check(name) {
            Some(l) => l,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())),
        }
    }
    pub(crate) fn patch_size(&self, lump: usize) -> (i32, i32, i32, i32) {
        patch_dims(self.wad.data(lump))
    }
    pub(crate) fn draw_patch(&mut self, x: i32, y: i32, lump: usize) {
        let d = self.wad.data(lump);
        draw_patch_buf(&mut self.screen, 320, 200, x, y, d, false, true);
    }
    pub(crate) fn draw_patch_flipped(&mut self, x: i32, y: i32, lump: usize) {
        let d = self.wad.data(lump);
        draw_patch_buf(&mut self.screen, 320, 200, x, y, d, true, true);
    }
    pub(crate) fn draw_patch_name(&mut self, x: i32, y: i32, name: &str) {
        let l = self.lump_num(name);
        self.draw_patch(x, y, l);
    }
    /// draws column `col` of a graphic at screen column x from row 0, offsets ignored (F_DrawPatchCol)
    pub(crate) fn draw_patch_col(&mut self, x: i32, lump: usize, col: i32) {
        let d = self.wad.data(lump);
        draw_column(&mut self.screen, 320, 200, x, 0, d, col);
    }

    /// the font graphic for a character, or None for a step of 4 (§0.3)
    pub(crate) fn font_glyph(&self, c: u8) -> Option<usize> {
        let c = c.to_ascii_uppercase();
        if (33..=95).contains(&c) {
            Some(self.ui.font[(c - 33) as usize])
        } else {
            None
        }
    }
    pub(crate) fn glyph_width(&self, l: usize) -> i32 {
        patch_dims(self.wad.data(l)).0
    }
    /// width of a text (one line)
    pub(crate) fn string_width(&self, s: &[u8]) -> i32 {
        let mut w = 0;
        for &c in s {
            match self.font_glyph(c) {
                Some(l) => w += self.glyph_width(l),
                None => w += 4,
            }
        }
        w
    }
    /// menu, finale and cast text: a line break goes back to x and `lineh` down; a character that would go
    /// beyond column 320 ends the text. At most `max` characters (line breaks count).
    pub(crate) fn write_text(&mut self, x: i32, y: i32, s: &[u8], lineh: i32, max: usize) {
        let mut cx = x;
        let mut cy = y;
        for (i, &c) in s.iter().enumerate() {
            if i >= max || c == 0 {
                break;
            }
            if c == b'\n' {
                cx = x;
                cy += lineh;
                continue;
            }
            match self.font_glyph(c) {
                None => cx += 4,
                Some(l) => {
                    let w = self.glyph_width(l);
                    if cx + w > 320 {
                        break;
                    }
                    self.draw_patch(cx, cy, l);
                    cx += w;
                }
            }
        }
    }
    /// a line of messages or chat (§2.1)
    pub(crate) fn draw_text_line(&mut self, x: i32, y: i32, s: &[u8], cursor: bool) {
        let mut x = x;
        for &c in s {
            match self.font_glyph(c) {
                Some(l) => {
                    let w = self.glyph_width(l);
                    if x + w > 320 {
                        break;
                    }
                    self.draw_patch(x, y, l);
                    x += w;
                }
                None => {
                    x += 4;
                    if x >= 320 {
                        break;
                    }
                }
            }
        }
        if cursor {
            let l = self.ui.font[(b'_' - 33) as usize];
            if x + self.glyph_width(l) <= 320 {
                self.draw_patch(x, y, l);
            }
        }
    }
}

// ---------------- tiny PNG encoder for the debug dump ----------------
fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for n in 0..256u32 {
        let mut c = n;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb88320 ^ (c >> 1) } else { c >> 1 };
        }
        table[n as usize] = c;
    }
    let mut c = 0xffffffffu32;
    for &b in data {
        c = table[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8);
    }
    c ^ 0xffffffff
}

pub fn encode_png(w: u32, h: u32, rgb: &[u8]) -> Vec<u8> {
    let mut raw = Vec::with_capacity((w * 3 + 1) as usize * h as usize);
    for y in 0..h as usize {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * w as usize * 3..(y + 1) * w as usize * 3]);
    }
    // zlib with stored blocks
    let mut z = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(c) = chunks.next() {
        z.push(if chunks.peek().is_none() { 1 } else { 0 });
        let len = c.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let chunk = |out: &mut Vec<u8>, kind: &[u8], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut c = kind.to_vec();
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    out
}
