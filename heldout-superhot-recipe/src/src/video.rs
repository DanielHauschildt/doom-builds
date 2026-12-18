// The screen: drawing graphics, palettes, PNG output (spec chapter 09 §1, chapter 10 §0.2).
use crate::wad::*;

pub const SW: usize = 320;
pub const SH: usize = 200;

pub struct Video {
    pub screen: Vec<u8>,
    /// The empty status bar (rows 168..199 of a 320x32 picture).
    pub bar_bg: Vec<u8>,
    /// The old picture while melting.
    pub wipe_start: Vec<u8>,
    pub palette: usize,
    pub gamma: usize,
}

impl Default for Video {
    fn default() -> Self {
        Video { screen: vec![0; SW * SH], bar_bg: vec![0; SW * 32], wipe_start: vec![0; SW * SH], palette: 0, gamma: 0 }
    }
}

/// Size and offsets of a graphic: (width, height, leftoffset, topoffset).
pub fn patch_dims(p: &[u8]) -> (i32, i32, i32, i32) {
    (rd_i16(p, 0), rd_i16(p, 2), rd_i16(p, 4), rd_i16(p, 6))
}

/// Draws a graphic into a buffer of the given width and height (spec 09 §1.2).
pub fn draw_patch_buf(buf: &mut [u8], bw: usize, bh: usize, x: i32, y: i32, p: &[u8], flipped: bool, name: &str) {
    let (w, h, lo, to) = patch_dims(p);
    let x0 = x - lo;
    let y0 = y - to;
    if x0 < 0 || y0 < 0 || x0 + w > bw as i32 || y0 + h > bh as i32 {
        fatal(&format!("Bad V_DrawPatch ({} at {},{})", name, x, y));
    }
    for c in 0..w {
        let src_col = if flipped { w - 1 - c } else { c };
        let mut ofs = rd_i32(p, 8 + 4 * src_col as usize) as usize;
        loop {
            let Some(&top) = p.get(ofs) else { break };
            if top == 0xff {
                break;
            }
            let len = p.get(ofs + 1).copied().unwrap_or(0) as usize;
            for k in 0..len {
                let yy = y0 + top as i32 + k as i32;
                if yy >= 0 && (yy as usize) < bh {
                    buf[yy as usize * bw + (x0 + c) as usize] = p.get(ofs + 3 + k).copied().unwrap_or(0);
                }
            }
            ofs += len + 4;
        }
    }
}

impl Video {
    pub fn draw_patch(&mut self, wad: &Wad, x: i32, y: i32, name: &str) {
        let l = wad.check_num_for_name(name).unwrap_or_else(|| fatal(&format!("W_GetNumForName: {} not found!", name)));
        draw_patch_buf(&mut self.screen, SW, SH, x, y, wad.lump(l), false, name);
    }
    pub fn draw_patch_lump(&mut self, wad: &Wad, x: i32, y: i32, lump: usize, flipped: bool) {
        let name = name_str(&wad.lumps[lump].name);
        draw_patch_buf(&mut self.screen, SW, SH, x, y, wad.lump(lump), flipped, &name);
    }
    /// Restores a rectangle of the screen from the empty bar (screen coordinates).
    pub fn copy_from_bar(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(168)..(y + h).min(200) {
            for xx in x.max(0)..(x + w).min(320) {
                self.screen[yy as usize * SW + xx as usize] = self.bar_bg[(yy - 168) as usize * SW + xx as usize];
            }
        }
    }
    /// Fills a rectangle with a 64x64 flat, repeated from the screen's corner.
    pub fn fill_flat(&mut self, flat: &[u8], x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(0)..(y + h).min(SH as i32) {
            for xx in x.max(0)..(x + w).min(SW as i32) {
                self.screen[yy as usize * SW + xx as usize] = flat.get(((yy & 63) * 64 + (xx & 63)) as usize).copied().unwrap_or(0);
            }
        }
    }

    /// RGB picture as shown (palette and gamma, spec 09 §1.3).
    pub fn rgb(&self, playpal: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(SW * SH * 3);
        let pal = &playpal[self.palette * 768..self.palette * 768 + 768];
        let gt = &crate::data::GAMMATABLE[self.gamma];
        for &c in &self.screen {
            for k in 0..3 {
                out.push(gt[pal[c as usize * 3 + k] as usize] & 0xfc);
            }
        }
        out
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut c: u32 = 0xffff_ffff;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

/// Writes an RGB picture as an uncompressed PNG.
pub fn write_png(path: &str, w: usize, h: usize, rgb: &[u8]) -> std::io::Result<()> {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(c) = chunks.next() {
        z.push(if chunks.peek().is_none() { 1 } else { 0 });
        z.extend_from_slice(&(c.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(c.len() as u16)).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut chunk = |typ: &[u8], data: &[u8], out: &mut Vec<u8>| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut td = typ.to_vec();
        td.extend_from_slice(data);
        out.extend_from_slice(&td);
        out.extend_from_slice(&crc32(&td).to_be_bytes());
    };
    let mut ihdr = vec![];
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr, &mut out);
    chunk(b"IDAT", &z, &mut out);
    chunk(b"IEND", &[], &mut out);
    std::fs::write(path, out)
}
