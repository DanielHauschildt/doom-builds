// framebuffer and patch drawing (v_video.c)
use crate::defs::*;
use crate::game::Game;
use crate::rdata::*;

pub struct Video {
    pub screen: Vec<u8>,
    pub wipe_start: Vec<u8>,
    pub wipe_end: Vec<u8>,
    pub palette: usize,
    pub want_screenshot: bool,
}

impl Default for Video {
    fn default() -> Self {
        Video {
            screen: vec![0; SCREENWIDTH * SCREENHEIGHT],
            wipe_start: vec![0; SCREENWIDTH * SCREENHEIGHT],
            wipe_end: vec![0; SCREENWIDTH * SCREENHEIGHT],
            palette: 0,
            want_screenshot: false,
        }
    }
}

pub fn draw_patch_raw(screen: &mut [u8], x: i32, y: i32, p: &[u8], flip: bool) {
    if p.len() < 8 { return; }
    let w = patch_width(p);
    let x0 = x - patch_left(p);
    let y0 = y - patch_top(p);
    for col in 0..w {
        let dx = x0 + col;
        if dx < 0 || dx >= SCREENWIDTH as i32 { continue; }
        let srccol = if flip { w - 1 - col } else { col };
        for_each_post(p, srccol, |top, px| {
            for (k, &c) in px.iter().enumerate() {
                let dy = y0 + top + k as i32;
                if dy >= 0 && dy < SCREENHEIGHT as i32 {
                    screen[dy as usize * SCREENWIDTH + dx as usize] = c;
                }
            }
        });
    }
}

impl Game {
    pub fn v_draw_patch(&mut self, x: i32, y: i32, name: &str) {
        if let Some(l) = self.wad.check_num(name) {
            let p = self.wad.lump(l);
            draw_patch_raw(&mut self.video.screen, x, y, p, false);
        }
    }
    pub fn v_draw_patch_num(&mut self, x: i32, y: i32, lump: usize) {
        let p = self.wad.lump(lump);
        draw_patch_raw(&mut self.video.screen, x, y, p, false);
    }
    pub fn v_draw_patch_flipped(&mut self, x: i32, y: i32, name: &str) {
        if let Some(l) = self.wad.check_num(name) {
            let p = self.wad.lump(l);
            draw_patch_raw(&mut self.video.screen, x, y, p, true);
        }
    }
    pub fn patch_size(&self, name: &str) -> (i32, i32) {
        match self.wad.try_lump(name) {
            Some(p) if p.len() >= 8 => (patch_width(p), patch_height(p)),
            _ => (0, 0),
        }
    }
    /// draw a full-screen raw page (TITLEPIC etc are patches in DOOM)
    pub fn v_draw_page(&mut self, name: &str) {
        self.v_draw_patch(0, 0, name);
    }

    /// HUD font text (STCFN), as M_WriteText
    pub fn write_text(&mut self, x: i32, y: i32, s: &str) {
        let mut cx = x;
        let mut cy = y;
        for ch in s.chars() {
            if ch == '\n' {
                cx = x;
                cy += 12;
                continue;
            }
            let c = ch.to_ascii_uppercase() as i32 - '!' as i32;
            if c < 0 || c >= 63 {
                cx += 4;
                continue;
            }
            let name = format!("STCFN{:03}", c + 33);
            let (w, _) = self.patch_size(&name);
            if cx + w > SCREENWIDTH as i32 { break; }
            self.v_draw_patch(cx, cy, &name);
            cx += w;
        }
    }
    pub fn string_width(&self, s: &str) -> i32 {
        let mut w = 0;
        for ch in s.chars() {
            let c = ch.to_ascii_uppercase() as i32 - '!' as i32;
            if c < 0 || c >= 63 { w += 4; } else { w += self.patch_size(&format!("STCFN{:03}", c + 33)).0; }
        }
        w
    }
    pub fn string_height(&self, s: &str) -> i32 {
        let h = self.patch_size("STCFN065").1;
        h * (1 + s.matches('\n').count() as i32)
    }

    /// convert the framebuffer to RGB using the current palette
    pub fn screen_rgb(&self) -> Vec<u8> {
        let pal = &self.rd.playpal[self.video.palette * 768..self.video.palette * 768 + 768];
        let mut out = Vec::with_capacity(SCREENWIDTH * SCREENHEIGHT * 3);
        for &c in self.video.screen.iter() {
            let i = c as usize * 3;
            out.extend_from_slice(&pal[i..i + 3]);
        }
        out
    }
}

/// minimal PNG writer (stored deflate blocks)
pub fn write_png(path: &str, w: usize, h: usize, rgb: &[u8]) -> std::io::Result<()> {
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
    fn chunk(out: &mut Vec<u8>, ty: &[u8], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut c = ty.to_vec();
        c.extend_from_slice(data);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    }
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, c) in chunks.iter().enumerate() {
        z.push(if i == chunks.len() - 1 { 1 } else { 0 });
        z.extend_from_slice(&(c.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(c.len() as u16)).to_le_bytes());
        z.extend_from_slice(c);
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out)
}
