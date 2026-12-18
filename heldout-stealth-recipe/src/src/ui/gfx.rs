//! Small helpers for drawing graphics of the user interface (10 §0.2).
use crate::video::{draw_patch, patch_header, SCREENHEIGHT, SCREENWIDTH};
use crate::wad::Wad;

/// A graphic (picture lump) with its name, copied out of the game file.
#[derive(Clone, Default)]
pub struct Pic { pub name: String, pub data: Vec<u8> }

impl Pic {
    /// Loads a graphic; a missing one is a fatal error (10 §0.2).
    pub fn load(wad: &Wad, name: &str) -> Pic { Pic { name: name.to_string(), data: wad.lump(name).to_vec() } }
    /// Loads a graphic if the game file has it.
    pub fn try_load(wad: &Wad, name: &str) -> Option<Pic> {
        wad.check(name).map(|i| Pic { name: name.to_string(), data: wad.data(i).to_vec() })
    }
    pub fn width(&self) -> i32 { patch_header(&self.data).width }
    pub fn height(&self) -> i32 { patch_header(&self.data).height }
    pub fn leftoffset(&self) -> i32 { patch_header(&self.data).leftoffset }
    pub fn topoffset(&self) -> i32 { patch_header(&self.data).topoffset }
    /// The field of the graphic drawn at (x, y): its rectangle moved by its offsets (x0, y0, w, h).
    pub fn field(&self, x: i32, y: i32) -> (i32, i32, i32, i32) {
        let h = patch_header(&self.data);
        (x - h.leftoffset, y - h.topoffset, h.width, h.height)
    }
}

/// Draws a graphic at (x, y). A graphic that doesn't lie completely inside the picture is a fatal error (10 §0.2).
pub fn draw_pic(screen: &mut [u8], x: i32, y: i32, pic: &Pic) {
    let (x0, y0, w, h) = pic.field(x, y);
    if x0 < 0 || y0 < 0 || x0 + w > SCREENWIDTH as i32 || y0 + h > SCREENHEIGHT as i32 {
        crate::fatal(&format!("Bad V_DrawPatch: {} at ({}, {})", pic.name, x, y));
    }
    draw_patch(screen, x, y, &pic.data);
}

/// Fills a rectangle of the 320-wide picture with one color (clipped to the picture).
pub fn fill_rect(screen: &mut [u8], x: i32, y: i32, w: i32, h: i32, color: u8) {
    let x0 = x.max(0); let x1 = (x + w).min(SCREENWIDTH as i32);
    let y0 = y.max(0); let y1 = (y + h).min(SCREENHEIGHT as i32);
    for r in y0..y1 {
        for c in x0..x1 { screen[r as usize * SCREENWIDTH + c as usize] = color; }
    }
}
