//! 2D drawing on the frame buffer in 320x200 virtual coordinates.

use super::Frame;
use crate::assets::{Assets, Picture};
use crate::wad::Wad;
use std::collections::HashMap;
use std::sync::Arc;

pub struct Gfx {
    wad: Arc<Wad>,
    cache: HashMap<String, Option<Picture>>,
}

impl Gfx {
    pub fn new(wad: Arc<Wad>) -> Gfx {
        Gfx { wad, cache: HashMap::new() }
    }
    pub fn get(&mut self, name: &str) -> Option<&Picture> {
        if !self.cache.contains_key(name) {
            let p = self.wad.get(name).and_then(Picture::decode);
            self.cache.insert(name.to_string(), p);
        }
        self.cache.get(name).and_then(|p| p.as_ref())
    }
    pub fn has(&mut self, name: &str) -> bool {
        self.get(name).is_some()
    }
}

/// Mapping from virtual 320x200 to the frame.
#[derive(Clone, Copy)]
pub struct Vmap {
    pub sx: f32,
    pub sy: f32,
    pub ox: f32,
    pub oy: f32,
}

pub fn vmap(fb: &Frame) -> Vmap {
    let sy = fb.height as f32 / 200.0;
    let sx = sy * 1.0;
    let ox = (fb.width as f32 - 320.0 * sx) / 2.0;
    Vmap { sx, sy, ox, oy: 0.0 }
}

/// Draw a picture at virtual (x,y) honoring its offsets, scaled.
pub fn draw_pic(fb: &mut Frame, pic: &Picture, x: f32, y: f32) {
    draw_pic_ex(fb, pic, x, y, 1.0, None, false);
}

pub fn draw_pic_ex(fb: &mut Frame, pic: &Picture, x: f32, y: f32, scale: f32, remap: Option<&[u8; 256]>, flip: bool) {
    let m = vmap(fb);
    let x0 = m.ox + (x - pic.leftoffset as f32 * scale) * m.sx;
    let y0 = m.oy + (y - pic.topoffset as f32 * scale) * m.sy;
    let w = pic.width as f32 * scale * m.sx;
    let h = pic.height as f32 * scale * m.sy;
    let px1 = x0.round() as i32;
    let py1 = y0.round() as i32;
    let px2 = (x0 + w).round() as i32;
    let py2 = (y0 + h).round() as i32;
    let fw = fb.width as i32;
    let fh = fb.height as i32;
    for px in px1.max(0)..px2.min(fw) {
        let mut sx = (((px as f32 + 0.5) - x0) / w * pic.width as f32) as i32;
        if flip {
            sx = pic.width - 1 - sx;
        }
        if sx < 0 || sx >= pic.width {
            continue;
        }
        let base = (sx * pic.height) as usize;
        for py in py1.max(0)..py2.min(fh) {
            let sy = (((py as f32 + 0.5) - y0) / h * pic.height as f32) as i32;
            if sy < 0 || sy >= pic.height {
                continue;
            }
            let i = base + sy as usize;
            if pic.mask[i] != 0 {
                let c = pic.pixels[i];
                fb.pixels[py as usize * fb.width + px as usize] = match remap {
                    Some(r) => r[c as usize],
                    None => c,
                };
            }
        }
    }
}

/// Draw a picture stretched to cover the whole frame (title screens).
pub fn draw_fullscreen(fb: &mut Frame, pic: &Picture) {
    let fw = fb.width;
    let fh = fb.height;
    // keep 320x200 pictures at 4:3 but fill the frame height
    let m = vmap(fb);
    for py in 0..fh {
        let sy = ((py as f32 + 0.5) / fh as f32 * pic.height as f32) as i32;
        for px in 0..fw {
            let vx = (px as f32 + 0.5 - m.ox) / m.sx;
            let sx = (vx / 320.0 * pic.width as f32) as i32;
            if sx < 0 || sx >= pic.width || sy >= pic.height {
                fb.pixels[py * fw + px] = 0;
                continue;
            }
            let i = (sx * pic.height + sy) as usize;
            fb.pixels[py * fw + px] = if pic.mask[i] != 0 { pic.pixels[i] } else { 0 };
        }
    }
}

pub fn fill_flat(fb: &mut Frame, assets: &Assets, name: &str) {
    let f = match assets.flat_index.get(name) {
        Some(&i) => &assets.flats[i],
        None => return,
    };
    let m = vmap(fb);
    for py in 0..fb.height {
        let vy = (py as f32 / m.sy) as usize;
        for px in 0..fb.width {
            let vx = ((px as f32 - m.ox) / m.sx).max(0.0) as usize;
            fb.pixels[py * fb.width + px] = f[(vy & 63) * 64 + (vx & 63)];
        }
    }
}

pub fn fill_rect(fb: &mut Frame, x: f32, y: f32, w: f32, h: f32, color: u8) {
    let m = vmap(fb);
    let x1 = ((m.ox + x * m.sx).round() as i32).max(0);
    let y1 = ((m.oy + y * m.sy).round() as i32).max(0);
    let x2 = ((m.ox + (x + w) * m.sx).round() as i32).min(fb.width as i32);
    let y2 = ((m.oy + (y + h) * m.sy).round() as i32).min(fb.height as i32);
    for py in y1..y2 {
        for px in x1..x2 {
            fb.pixels[py as usize * fb.width + px as usize] = color;
        }
    }
}

/// Darken a region using a colormap (light level).
pub fn shade_rect(fb: &mut Frame, assets: &Assets, x: f32, y: f32, w: f32, h: f32, level: usize) {
    let m = vmap(fb);
    let x1 = ((m.ox + x * m.sx).round() as i32).max(0);
    let y1 = ((m.oy + y * m.sy).round() as i32).max(0);
    let x2 = ((m.ox + (x + w) * m.sx).round() as i32).min(fb.width as i32);
    let y2 = ((m.oy + (y + h) * m.sy).round() as i32).min(fb.height as i32);
    let cm = &assets.colormaps[level.min(31)];
    for py in y1..y2 {
        for px in x1..x2 {
            let i = py as usize * fb.width + px as usize;
            fb.pixels[i] = cm[fb.pixels[i] as usize];
        }
    }
}

pub fn shade_all(fb: &mut Frame, assets: &Assets, level: usize) {
    let cm = &assets.colormaps[level.min(31)];
    for p in fb.pixels.iter_mut() {
        *p = cm[*p as usize];
    }
}

fn font_lump(c: char) -> Option<String> {
    let c = c.to_ascii_uppercase();
    let n = c as u32;
    if (33..=95).contains(&n) {
        Some(format!("STCFN{:03}", n))
    } else if c == '|' {
        Some("STCFN121".into())
    } else {
        None
    }
}

pub fn text_width(gfx: &mut Gfx, s: &str) -> f32 {
    let mut w = 0.0;
    for c in s.chars() {
        match font_lump(c).and_then(|n| gfx.get(&n).map(|p| p.width)) {
            Some(pw) => w += pw as f32,
            None => w += 4.0,
        }
    }
    w
}

pub fn draw_text(fb: &mut Frame, gfx: &mut Gfx, x: f32, y: f32, s: &str) {
    draw_text_ex(fb, gfx, x, y, s, 1.0, None);
}

pub fn draw_text_ex(fb: &mut Frame, gfx: &mut Gfx, x: f32, y: f32, s: &str, scale: f32, remap: Option<&[u8; 256]>) {
    let mut cx = x;
    let mut cy = y;
    for c in s.chars() {
        if c == '\n' {
            cx = x;
            cy += 10.0 * scale;
            continue;
        }
        match font_lump(c) {
            Some(n) => {
                if let Some(p) = gfx.get(&n) {
                    let p = p.clone();
                    draw_pic_ex(fb, &p, cx, cy, scale, remap, false);
                    cx += p.width as f32 * scale;
                } else {
                    cx += 4.0 * scale;
                }
            }
            None => cx += 4.0 * scale,
        }
    }
}

pub fn draw_text_centered(fb: &mut Frame, gfx: &mut Gfx, y: f32, s: &str, scale: f32, remap: Option<&[u8; 256]>) {
    let w = text_width(gfx, s) * scale;
    draw_text_ex(fb, gfx, 160.0 - w / 2.0, y, s, scale, remap);
}

/// Big status bar numbers (STTNUM).
pub fn draw_bignum(fb: &mut Frame, gfx: &mut Gfx, x: f32, y: f32, s: &str, scale: f32) -> f32 {
    let mut cx = x;
    for c in s.chars() {
        let name = match c {
            '0'..='9' => format!("STTNUM{}", c),
            '%' => "STTPRCNT".into(),
            '-' => "STTMINUS".into(),
            _ => {
                cx += 6.0 * scale;
                continue;
            }
        };
        if let Some(p) = gfx.get(&name) {
            let p = p.clone();
            draw_pic_ex(fb, &p, cx, y, scale, None, false);
            cx += p.width as f32 * scale;
        }
    }
    cx
}

pub fn bignum_width(gfx: &mut Gfx, s: &str) -> f32 {
    let mut w = 0.0;
    for c in s.chars() {
        let name = match c {
            '0'..='9' => format!("STTNUM{}", c),
            _ => {
                w += 6.0;
                continue;
            }
        };
        w += gfx.get(&name).map(|p| p.width as f32).unwrap_or(14.0);
    }
    w
}

/// A colour remap table that maps the red font ramp to another ramp.
pub fn make_remap(pal: &[u8; 768], target: (u8, u8, u8)) -> [u8; 256] {
    let mut pm = super::kartgfx::PalMatch::new(pal);
    let mut t = [0u8; 256];
    for i in 0..256 {
        let (r, g, b) = (pal[i * 3] as f32, pal[i * 3 + 1] as f32, pal[i * 3 + 2] as f32);
        let lum = (r * 0.5 + g * 0.3 + b * 0.2) / 255.0;
        let is_reddish = r > g * 1.4 && r > b * 1.4;
        if is_reddish {
            let k = (lum * 2.2).min(1.3);
            t[i] = pm.nearest(
                (target.0 as f32 * k).min(255.0) as u8,
                (target.1 as f32 * k).min(255.0) as u8,
                (target.2 as f32 * k).min(255.0) as u8,
            );
        } else {
            t[i] = i as u8;
        }
    }
    t
}
