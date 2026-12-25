//! Drawing: an 8-bit paletted frame buffer, the 3D view, and 2D graphics.
//! Nothing here depends on the window system.

pub mod draw;
pub mod kartgfx;
pub mod png;
pub mod scene;
pub mod view;

/// A paletted frame buffer. `palette` selects one of the PLAYPAL palettes.
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
    pub palette: usize,
}

impl Frame {
    pub fn new(width: usize, height: usize) -> Frame {
        Frame { width, height, pixels: vec![0; width * height], palette: 0 }
    }
    /// Scale factor from the 320x200 virtual screen.
    pub fn scale(&self) -> f32 {
        (self.width as f32 / 320.0).min(self.height as f32 / 200.0)
    }
    pub fn to_rgb(&self, palettes: &[[u8; 768]], out: &mut Vec<u8>) {
        out.clear();
        out.reserve(self.width * self.height * 3);
        let pal = &palettes[self.palette.min(palettes.len() - 1)];
        for &p in &self.pixels {
            let i = p as usize * 3;
            out.extend_from_slice(&pal[i..i + 3]);
        }
    }
    /// Write as binary PPM, stretched to 4:3 aspect when `aspect` is set.
    pub fn write_ppm(&self, palettes: &[[u8; 768]], path: &str, aspect: bool) -> std::io::Result<()> {
        let mut rgb = Vec::new();
        self.to_rgb(palettes, &mut rgb);
        let (w, h) = (self.width, self.height);
        let oh = if aspect { w * 3 / 4 } else { h };
        let mut data = format!("P6\n{} {}\n255\n", w, oh).into_bytes();
        for y in 0..oh {
            let sy = (y * h / oh).min(h - 1);
            data.extend_from_slice(&rgb[sy * w * 3..(sy + 1) * w * 3]);
        }
        std::fs::write(path, data)
    }
}
