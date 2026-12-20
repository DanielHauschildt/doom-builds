//! Writing a screen to a picture file (PPM; convert to PNG with an outside tool).

use super::screen::{Gfx, Screen, SCREENH, SCREENW};

/// Writes the screen with palette `pal` (0..13) as a binary PPM file.
pub fn write_ppm(scr: &Screen, gfx: &Gfx, pal: usize, path: &str) -> std::io::Result<()> {
    let mut out = format!("P6\n{} {}\n255\n", SCREENW, SCREENH).into_bytes();
    let p = &gfx.playpal[pal.min(13) * 768..pal.min(13) * 768 + 768];
    for &c in &scr.pixels {
        let o = c as usize * 3;
        out.extend_from_slice(&p[o..o + 3]);
    }
    std::fs::write(path, out)
}
