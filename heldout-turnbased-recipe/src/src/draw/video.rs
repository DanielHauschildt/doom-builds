//! The 320x200 screen, drawing flat pictures (chapter 09 §1.2), palettes and PNG output.

use crate::game::data::GAMMA_TABLE;
use crate::game::fatal;
use crate::game::wad::{rd16, rd32, Wad};

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

/// A screen of color numbers, row by row.
pub type Screen = Vec<u8>;

pub fn new_screen() -> Screen {
    vec![0; SCREENWIDTH * SCREENHEIGHT]
}

/// Header of a picture in the format of chapter 03 §4.1.
#[derive(Clone, Copy, Debug)]
pub struct PatchInfo {
    pub width: i32,
    pub height: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
}

pub fn patch_info(p: &[u8]) -> PatchInfo {
    if p.len() < 8 {
        return PatchInfo { width: 0, height: 0, leftoffset: 0, topoffset: 0 };
    }
    PatchInfo { width: rd16(p, 0) as i32, height: rd16(p, 2) as i32, leftoffset: rd16(p, 4) as i32, topoffset: rd16(p, 6) as i32 }
}

/// Calls `f(row, color)` for every opaque pixel of column `col` of the picture.
pub fn patch_column(p: &[u8], col: i32, mut f: impl FnMut(i32, u8)) {
    let ofs = rd32(p, 8 + 4 * col as usize) as usize;
    let mut i = ofs;
    while i < p.len() && p[i] != 0xff {
        let top = p[i] as i32;
        let len = *p.get(i + 1).unwrap_or(&0) as usize;
        for k in 0..len {
            if let Some(&c) = p.get(i + 3 + k) {
                f(top + k as i32, c);
            }
        }
        i += len + 4;
    }
}

/// Draws a picture with its offsets; a picture that doesn't fit is a fatal error.
pub fn draw_patch(screen: &mut [u8], x: i32, y: i32, p: &[u8], flipped: bool) {
    let pi = patch_info(p);
    let x0 = x - pi.leftoffset;
    let y0 = y - pi.topoffset;
    if x0 < 0 || x0 + pi.width > SCREENWIDTH as i32 || y0 < 0 || y0 + pi.height > SCREENHEIGHT as i32 {
        fatal(&format!("Bad V_DrawPatch (x={}, y={}, w={}, h={})", x0, y0, pi.width, pi.height));
    }
    for c in 0..pi.width {
        let src = if flipped { pi.width - 1 - c } else { c };
        let sx = (x0 + c) as usize;
        patch_column(p, src, |row, color| {
            let sy = y0 + row;
            if sy >= 0 && (sy as usize) < SCREENHEIGHT {
                screen[sy as usize * SCREENWIDTH + sx] = color;
            }
        });
    }
}

/// Like draw_patch, but parts outside the screen are cut off instead of being an error.
pub fn draw_patch_clipped(screen: &mut [u8], x: i32, y: i32, p: &[u8], flipped: bool) {
    let pi = patch_info(p);
    let x0 = x - pi.leftoffset;
    let y0 = y - pi.topoffset;
    for c in 0..pi.width {
        let sx = x0 + c;
        if sx < 0 || sx >= SCREENWIDTH as i32 {
            continue;
        }
        let src = if flipped { pi.width - 1 - c } else { c };
        patch_column(p, src, |row, color| {
            let sy = y0 + row;
            if sy >= 0 && (sy as usize) < SCREENHEIGHT {
                screen[sy as usize * SCREENWIDTH + sx as usize] = color;
            }
        });
    }
}

/// Draws a full-screen raw picture or a picture by lump name at (0,0).
pub fn draw_patch_by_name(screen: &mut [u8], wad: &Wad, x: i32, y: i32, name: &str) {
    match wad.check_num(name) {
        Some(l) => draw_patch(screen, x, y, wad.lump(l), false),
        None => fatal(&format!("W_GetNumForName: {} not found!", name.to_uppercase())),
    }
}

/// The 14 palettes of PLAYPAL.
pub struct Palettes {
    pub data: Vec<u8>,
}

impl Palettes {
    pub fn load(wad: &Wad) -> Palettes {
        Palettes { data: wad.lump_by_name("PLAYPAL").to_vec() }
    }

    /// RGB of palette `pal` after the gamma curve, with the lowest two bits cleared (chapter 09 §1.3).
    pub fn rgb(&self, pal: usize, gamma: usize) -> [[u8; 3]; 256] {
        let mut out = [[0u8; 3]; 256];
        let base = pal * 768;
        for i in 0..256 {
            for c in 0..3 {
                let v = *self.data.get(base + i * 3 + c).unwrap_or(&0);
                out[i][c] = GAMMA_TABLE[gamma.min(4)][v as usize] & !3;
            }
        }
        out
    }
}

/// Converts a screen to 24-bit RGB.
pub fn to_rgb(screen: &[u8], pal: &[[u8; 3]; 256]) -> Vec<u8> {
    let mut v = Vec::with_capacity(screen.len() * 3);
    for &c in screen {
        v.extend_from_slice(&pal[c as usize]);
    }
    v
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb88320 ^ (c >> 1) } else { c >> 1 };
        }
        table[i as usize] = c;
    }
    let mut crc = 0xffffffffu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8);
    }
    crc ^ 0xffffffff
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &d in data {
        a = (a + d as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// Writes an RGB picture as PNG (stored deflate blocks, no compression).
pub fn write_png(path: &str, width: usize, height: usize, rgb: &[u8]) -> std::io::Result<()> {
    let mut raw = Vec::with_capacity((width * 3 + 1) * height);
    for y in 0..height {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * width * 3..(y + 1) * width * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(c) = chunks.next() {
        z.push(if chunks.peek().is_none() { 1 } else { 0 });
        let len = c.len() as u16;
        z.extend_from_slice(&len.to_le_bytes());
        z.extend_from_slice(&(!len).to_le_bytes());
        z.extend_from_slice(c);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut chunk = |typ: &[u8], data: &[u8], out: &mut Vec<u8>| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut c = typ.to_vec();
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(width as u32).to_be_bytes());
    ihdr.extend_from_slice(&(height as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr, &mut out);
    chunk(b"IDAT", &z, &mut out);
    chunk(b"IEND", &[], &mut out);
    std::fs::write(path, out)
}

/// Writes a screen as PNG, each pixel doubled horizontally and the rows stretched 1.2 times is left to viewers:
/// the file has the plain 320x200 pixels scaled by `scale`.
pub fn write_screen_png(path: &str, screen: &[u8], pal: &[[u8; 3]; 256], scale: usize) -> std::io::Result<()> {
    let rgb = to_rgb(screen, pal);
    if scale <= 1 {
        return write_png(path, SCREENWIDTH, SCREENHEIGHT, &rgb);
    }
    let (w, h) = (SCREENWIDTH * scale, SCREENHEIGHT * scale);
    let mut big = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let s = ((y / scale) * SCREENWIDTH + x / scale) * 3;
            let d = (y * w + x) * 3;
            big[d..d + 3].copy_from_slice(&rgb[s..s + 3]);
        }
    }
    write_png(path, w, h, &big)
}
