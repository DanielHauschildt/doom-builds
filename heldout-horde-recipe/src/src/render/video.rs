//! The 320×200 picture and flat graphics (chapter 09 §1, chapter 10 §0.2–§0.3). No SDL here.
use crate::game::wad::Wad;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

#[derive(Clone)]
pub struct Screen {
    pub pixels: Vec<u8>,
}

impl Default for Screen {
    fn default() -> Self {
        Screen { pixels: vec![0; SCREENWIDTH * SCREENHEIGHT] }
    }
}

/// A graphic in the picture format of chapter 03.
pub struct Patch<'a> {
    pub data: &'a [u8],
}

impl<'a> Patch<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Patch { data }
    }
    fn u16(&self, o: usize) -> i32 {
        u16::from_le_bytes([self.data[o], self.data[o + 1]]) as i32
    }
    pub fn width(&self) -> i32 {
        self.u16(0)
    }
    pub fn height(&self) -> i32 {
        self.u16(2)
    }
    pub fn leftoffset(&self) -> i32 {
        self.u16(4) as i16 as i32
    }
    pub fn topoffset(&self) -> i32 {
        self.u16(6) as i16 as i32
    }
    /// Calls `f(row, color)` for every opaque pixel of column `c`.
    pub fn column(&self, c: i32, mut f: impl FnMut(i32, u8)) {
        let o = 8 + 4 * c as usize;
        let mut p = u32::from_le_bytes([self.data[o], self.data[o + 1], self.data[o + 2], self.data[o + 3]]) as usize;
        while p < self.data.len() && self.data[p] != 0xff {
            let top = self.data[p] as i32;
            let len = self.data.get(p + 1).copied().unwrap_or(0) as usize;
            for i in 0..len {
                if let Some(&v) = self.data.get(p + 3 + i) {
                    f(top + i as i32, v);
                }
            }
            p += len + 4;
        }
    }
}

impl Screen {
    pub fn put(&mut self, x: i32, y: i32, c: u8) {
        if (0..SCREENWIDTH as i32).contains(&x) && (0..SCREENHEIGHT as i32).contains(&y) {
            self.pixels[y as usize * SCREENWIDTH + x as usize] = c;
        }
    }
    pub fn get(&self, x: i32, y: i32) -> u8 {
        self.pixels[y as usize * SCREENWIDTH + x as usize]
    }
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: u8) {
        for yy in y..y + h {
            for xx in x..x + w {
                self.put(xx, yy, c);
            }
        }
    }

    /// Draws a graphic at (x, y) (chapter 09 §1.2). Off-screen is a fatal error there; here it returns Err.
    pub fn draw_patch_checked(&mut self, x: i32, y: i32, data: &[u8], flipped: bool) -> Result<(), String> {
        if data.len() < 8 {
            return Err("bad patch".into());
        }
        let p = Patch::new(data);
        let x0 = x - p.leftoffset();
        let y0 = y - p.topoffset();
        let w = p.width();
        let h = p.height();
        if x0 < 0 || y0 < 0 || x0 + w > SCREENWIDTH as i32 || y0 + h > SCREENHEIGHT as i32 {
            return Err(format!("Bad V_DrawPatch x={} y={} w={} h={}", x0, y0, w, h));
        }
        for c in 0..w {
            let src = if flipped { w - 1 - c } else { c };
            let col = x0 + c;
            p.column(src, |row, v| {
                let yy = y0 + row;
                if (0..SCREENHEIGHT as i32).contains(&yy) {
                    self.pixels[yy as usize * SCREENWIDTH + col as usize] = v;
                }
            });
        }
        Ok(())
    }

    /// Draws a graphic; an off-screen one is a fatal error (chapter 10 §0.2).
    pub fn draw_patch(&mut self, x: i32, y: i32, data: &[u8]) {
        if let Err(e) = self.draw_patch_checked(x, y, data, false) {
            panic!("FATAL: {}", e);
        }
    }
    pub fn draw_patch_flipped(&mut self, x: i32, y: i32, data: &[u8]) {
        if let Err(e) = self.draw_patch_checked(x, y, data, true) {
            panic!("FATAL: {}", e);
        }
    }

    /// Draws a lump by name; a missing lump is a fatal error.
    pub fn draw_named(&mut self, wad: &Wad, x: i32, y: i32, name: &str) {
        match wad.get(name) {
            Some(d) => {
                let d = d.to_vec();
                self.draw_patch(x, y, &d)
            }
            None => panic!("FATAL: W_GetNumForName: {} not found!", name.to_ascii_uppercase()),
        }
    }

    /// Fills the screen with a 64×64 flat as a tiled pattern, as used for borders and text screens.
    pub fn tile_flat(&mut self, flat: &[u8], x: i32, y: i32, w: i32, h: i32) {
        if flat.len() < 4096 {
            return;
        }
        for yy in y.max(0)..(y + h).min(SCREENHEIGHT as i32) {
            for xx in x.max(0)..(x + w).min(SCREENWIDTH as i32) {
                self.pixels[yy as usize * SCREENWIDTH + xx as usize] = flat[((yy & 63) * 64 + (xx & 63)) as usize];
            }
        }
    }
}

/// The font of chapter 10 §0.3.
pub struct Font {
    /// graphics for characters 33..=95 (None if missing)
    pub chars: Vec<Option<Vec<u8>>>,
    pub height: i32,
}

impl Font {
    pub fn load(wad: &Wad) -> Font {
        let mut chars = Vec::new();
        for c in 33..=95 {
            chars.push(wad.get(&format!("STCFN{:03}", c)).map(|d| d.to_vec()));
        }
        let height = chars[0].as_ref().map(|d| Patch::new(d).height()).unwrap_or(7);
        Font { chars, height }
    }
    fn glyph(&self, ch: u8) -> Option<&Vec<u8>> {
        let c = ch.to_ascii_uppercase();
        if (33..=95).contains(&c) {
            self.chars[(c - 33) as usize].as_ref()
        } else {
            None
        }
    }
    pub fn char_width(&self, ch: u8) -> i32 {
        match self.glyph(ch) {
            Some(d) => Patch::new(d).width(),
            None => 4,
        }
    }
    pub fn text_width(&self, s: &str) -> i32 {
        s.bytes().map(|b| self.char_width(b)).sum()
    }
    /// Draws text with its first character's top left at (x, y). Characters that would leave the screen stop the text.
    pub fn draw(&self, scr: &mut Screen, mut x: i32, y: i32, s: &str) {
        for b in s.bytes() {
            match self.glyph(b) {
                Some(d) => {
                    let w = Patch::new(d).width();
                    if x + w > SCREENWIDTH as i32 {
                        break;
                    }
                    let _ = scr.draw_patch_checked(x, y, d, false);
                    x += w;
                }
                None => x += 4,
            }
        }
    }
}

/// Palette + gamma (chapter 09 §1.3): returns 256 RGB triples.
pub fn palette_rgb(wad: &Wad, palnum: usize, gamma: usize) -> [[u8; 3]; 256] {
    let mut out = [[0u8; 3]; 256];
    let Some(pal) = wad.get("PLAYPAL") else { return out };
    let t = crate::game::fixed::tables();
    let g = gamma.min(4);
    for i in 0..256 {
        for k in 0..3 {
            let v = pal.get(palnum * 768 + i * 3 + k).copied().unwrap_or(0) as usize;
            out[i][k] = (t.gamma[g][v] as u8) & !3;
        }
    }
    out
}

/// Expands the indexed picture to RGB.
pub fn to_rgb(scr: &Screen, pal: &[[u8; 3]; 256]) -> Vec<u8> {
    let mut v = Vec::with_capacity(SCREENWIDTH * SCREENHEIGHT * 3);
    for &p in &scr.pixels {
        v.extend_from_slice(&pal[p as usize]);
    }
    v
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &x in data {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    (b << 16) | a
}

/// Writes an RGB image as PNG (stored deflate blocks, no compression).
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
        let n = c.len() as u16;
        z.extend_from_slice(&n.to_le_bytes());
        z.extend_from_slice(&(!n).to_le_bytes());
        z.extend_from_slice(c);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut chunk = |ty: &[u8], d: &[u8]| {
        out.extend_from_slice(&(d.len() as u32).to_be_bytes());
        let mut c = ty.to_vec();
        c.extend_from_slice(d);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    std::fs::write(path, out)
}
