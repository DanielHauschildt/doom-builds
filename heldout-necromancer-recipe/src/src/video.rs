//! The 320×200 screen, drawing of flat pictures, palettes, PNG dumps (chapter 09 §1).
use crate::data::tables::GAMMATABLE;
use crate::game::Game;
use crate::wad::fatal;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

pub struct Video {
    /// The visible picture: color numbers.
    pub screen: Vec<u8>,
    /// Palette in effect (0..13, chapter 10 §1.5).
    pub palette: usize,
    /// Gamma level 0..4.
    pub gamma: usize,
    /// PLAYPAL: 14 palettes of 256×RGB.
    pub playpal: Vec<u8>,
}

impl Default for Video {
    fn default() -> Video {
        Video { screen: vec![0; SCREENWIDTH * SCREENHEIGHT], palette: 0, gamma: 0, playpal: Vec::new() }
    }
}

/// Header of a picture in the format of chapter 03.
pub fn patch_header(p: &[u8]) -> (i32, i32, i32, i32) {
    let w = i16::from_le_bytes([p[0], p[1]]) as i32;
    let h = i16::from_le_bytes([p[2], p[3]]) as i32;
    let lo = i16::from_le_bytes([p[4], p[5]]) as i32;
    let to = i16::from_le_bytes([p[6], p[7]]) as i32;
    (w, h, lo, to)
}

/// Draws a picture at (x, y) by chapter 09 §1.2 into a 320-wide buffer.
pub fn draw_patch_buf(buf: &mut [u8], x: i32, y: i32, p: &[u8], flipped: bool) {
    let (w, h, lo, to) = patch_header(p);
    let x0 = x - lo;
    let y0 = y - to;
    let height = (buf.len() / SCREENWIDTH) as i32;
    if x0 < 0 || x0 + w > SCREENWIDTH as i32 || y0 < 0 || y0 + h > height {
        fatal(&format!("Bad V_DrawPatch (x={} y={} w={} h={})", x0, y0, w, h));
    }
    for col in 0..w {
        let src_col = if flipped { w - 1 - col } else { col };
        let off = u32::from_le_bytes([p[8 + src_col as usize * 4], p[9 + src_col as usize * 4], p[10 + src_col as usize * 4], p[11 + src_col as usize * 4]]) as usize;
        let mut q = off;
        loop {
            let Some(&top) = p.get(q) else { break; };
            if top == 0xff { break; }
            let len = p[q + 1] as usize;
            let data = &p[q + 3..q + 3 + len];
            for (i, &c) in data.iter().enumerate() {
                let yy = y0 + top as i32 + i as i32;
                if yy >= 0 && yy < height {
                    buf[yy as usize * SCREENWIDTH + (x0 + col) as usize] = c;
                }
            }
            q += len + 4;
        }
    }
}

impl Game {
    /// Draws a named graphic at (x, y) on the screen (fatal if missing).
    pub fn draw_patch_name(&mut self, x: i32, y: i32, name: &str) {
        let p = self.wad.lump_name(name);
        draw_patch_buf(&mut self.video.screen, x, y, &p, false);
    }
    pub fn draw_patch_lump(&mut self, x: i32, y: i32, lump: usize, flipped: bool) {
        let p = self.wad.lump(lump);
        draw_patch_buf(&mut self.video.screen, x, y, &p, flipped);
    }

    pub fn video_init(&mut self) {
        self.video.playpal = self.wad.lump_name("PLAYPAL").to_vec();
    }

    /// RGB of the current picture by §1.3: palette, gamma curve, lowest two bits cleared.
    pub fn screen_rgb(&self) -> Vec<u8> {
        let pal = &self.video.playpal[self.video.palette * 768..self.video.palette * 768 + 768];
        let gt = &GAMMATABLE[self.video.gamma.min(4)];
        let mut lut = [[0u8; 3]; 256];
        for i in 0..256 {
            for c in 0..3 { lut[i][c] = gt[pal[i * 3 + c] as usize] & !3; }
        }
        let mut out = Vec::with_capacity(SCREENWIDTH * SCREENHEIGHT * 3);
        for &px in &self.video.screen { out.extend_from_slice(&lut[px as usize]); }
        out
    }

    /// Writes the current picture as PNG.
    pub fn write_png(&self, path: &str) {
        let rgb = self.screen_rgb();
        let _ = std::fs::write(path, png_encode(SCREENWIDTH as u32, SCREENHEIGHT as u32, &rgb));
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 }; }
        table[i as usize] = c;
    }
    let mut c = 0xFFFF_FFFFu32;
    for &b in data { c = table[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8); }
    c ^ 0xFFFF_FFFF
}

/// Minimal PNG writer (stored deflate blocks).
pub fn png_encode(w: u32, h: u32, rgb: &[u8]) -> Vec<u8> {
    let mut raw = Vec::new();
    for y in 0..h as usize {
        raw.push(0u8);
        raw.extend_from_slice(&rgb[y * w as usize * 3..(y + 1) * w as usize * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, c) in chunks.iter().enumerate() {
        z.push(if i + 1 == chunks.len() { 1 } else { 0 });
        let len = c.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw { a = (a + x as u32) % 65521; b = (b + a) % 65521; }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut chunk = |ty: &[u8], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut c = ty.to_vec();
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&w.to_be_bytes());
    ihdr.extend_from_slice(&h.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    out
}
