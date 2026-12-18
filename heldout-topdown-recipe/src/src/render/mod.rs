//! Drawing: turns the game state into a 640×400 picture of color numbers.
//! Doesn't depend on SDL.
pub mod png;
pub mod seen;
pub mod sprites;
pub mod topdown;
pub mod ui;

pub const SCREENWIDTH: usize = 640;
pub const SCREENHEIGHT: usize = 400;
/// rows 0..LEVEL_ROWS show the level (Views §2)
pub const LEVEL_ROWS: usize = 336;

/// A picture of color numbers, 640×400.
#[derive(Clone)]
pub struct Frame {
    pub pixels: Vec<u8>,
}

impl Frame {
    pub fn new() -> Frame {
        Frame { pixels: vec![0; SCREENWIDTH * SCREENHEIGHT] }
    }
}

/// Converts a frame to RGB with a PLAYPAL palette (0..13) and gamma level.
pub fn to_rgb(wad: &crate::game::wad::Wad, frame: &Frame, palette: usize, gamma: usize) -> Vec<u8> {
    let pal = wad.get("PLAYPAL").unwrap_or(&[]);
    let base = palette * 768;
    let gt = &crate::game::data::GAMMATABLE[gamma.min(4)];
    let mut out = Vec::with_capacity(frame.pixels.len() * 3);
    for &p in &frame.pixels {
        let o = base + p as usize * 3;
        for k in 0..3 {
            out.push(gt[*pal.get(o + k).unwrap_or(&0) as usize]);
        }
    }
    out
}
