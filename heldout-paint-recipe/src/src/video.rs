//! Pictures as color numbers (PLAYPAL indices). No SDL here.

#[derive(Clone, Debug)]
pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub pixels: Vec<u8>,
}

impl Frame {
    pub fn new(w: usize, h: usize) -> Frame {
        Frame { w, h, pixels: vec![0; w * h] }
    }
    pub fn resize(&mut self, w: usize, h: usize) {
        if self.w != w || self.h != h {
            *self = Frame::new(w, h);
        }
    }
    pub fn clear(&mut self, c: u8) {
        self.pixels.fill(c);
    }
}

/// What the display shows besides the picture.
#[derive(Clone, Copy, Debug, Default)]
pub struct DisplayState {
    /// palette number 0..13 of PLAYPAL (chapter 10 §1.5)
    pub palette: usize,
    /// paint: strength 0..8 of a blue flash instead of red (palette 1..8 then means blue)
    pub blue: bool,
}
