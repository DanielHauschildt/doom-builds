//! Texture columns, composites, light tables and translations (chapter 03 §4, chapter 09 §7, §12.2).
use crate::wad::*;

/// One wall texture prepared for drawing.
pub struct TexData {
    /// texture width mask: largest power of two not above the width, minus 1
    pub widthmask: i32,
    /// height as a fixed-point number
    pub height: i32,
    /// per column: patch lump (> 0) or 0 / -1 for a put-together column
    pub col_lump: Vec<i32>,
    /// per column: position in the patch lump or in the composite buffer (lowest 16 bits)
    pub col_ofs: Vec<u16>,
    /// put-together columns, followed by the stand-in for unrelated memory (§7)
    pub composite: Vec<u8>,
    /// size of the put-together columns in bytes
    pub composite_size: usize,
}

/// A source of column bytes: a buffer and a position in it. Reads outside the buffer give 0 (§7).
#[derive(Clone, Copy)]
pub struct ColSrc<'a> {
    pub buf: &'a [u8],
    pub base: isize,
}

impl<'a> ColSrc<'a> {
    #[inline]
    pub fn get(&self, i: i32) -> u8 {
        let p = self.base + i as isize;
        if p < 0 || p as usize >= self.buf.len() {
            0
        } else {
            self.buf[p as usize]
        }
    }
    #[inline]
    pub fn offset(&self, d: isize) -> ColSrc<'a> {
        ColSrc { buf: self.buf, base: self.base + d }
    }
}

fn rd_i16_safe(d: &[u8], o: usize) -> i16 {
    if o + 2 <= d.len() {
        rd_i16(d, o)
    } else {
        0
    }
}
fn rd_i32_safe(d: &[u8], o: usize) -> i32 {
    if o + 4 <= d.len() {
        rd_i32(d, o)
    } else {
        0
    }
}

/// Header of a picture lump: width, height, left offset, top offset.
pub fn patch_header(d: &[u8]) -> (i32, i32, i32, i32) {
    (rd_i16_safe(d, 0) as i32, rd_i16_safe(d, 2) as i32, rd_i16_safe(d, 4) as i32, rd_i16_safe(d, 6) as i32)
}

/// Offset of column `c` of a picture lump.
pub fn patch_colofs(d: &[u8], c: i32) -> i32 {
    rd_i32_safe(d, 8 + 4 * c as usize)
}

pub fn build_textures(wad: &Wad, res: &crate::game::resources::Resources) -> Vec<TexData> {
    let mut out = Vec::with_capacity(res.textures.len());
    for t in &res.textures {
        let width = t.width.max(0) as usize;
        let theight = t.height;
        let mut j = 1i32;
        while j * 2 <= t.width {
            j <<= 1;
        }
        let mut col_lump = vec![0i32; width];
        let mut col_ofs = vec![0u16; width];
        let mut patchcount = vec![0u8; width];
        // R_GenerateLookup
        for p in &t.patches {
            let lump = p.lump.unwrap_or(0);
            let d = wad.lump(lump);
            let x1 = p.originx;
            let x2 = x1 + rd_i16_safe(d, 0) as i32;
            let mut x = x1.max(0);
            let x2 = x2.min(t.width);
            while x < x2 {
                let xi = x as usize;
                patchcount[xi] = patchcount[xi].wrapping_add(1);
                col_lump[xi] = lump as i32;
                col_ofs[xi] = (patch_colofs(d, x - x1).wrapping_add(3)) as u16;
                x += 1;
            }
        }
        let mut compsize: usize = 0;
        for x in 0..width {
            if patchcount[x] == 0 {
                eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&t.name));
                // undefined column: use the first put-together column (§7)
                col_lump[x] = 0;
                col_ofs[x] = 0;
                break;
            }
            if patchcount[x] > 1 {
                col_lump[x] = -1;
                col_ofs[x] = compsize as u16;
                if compsize as i64 > 0x10000 - theight as i64 {
                    crate::fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&t.name)));
                }
                compsize += theight.max(0) as usize;
            }
        }
        // R_GenerateComposite
        let n = (compsize + 7) & !7;
        let mut comp = vec![0u8; n + 24 + 256];
        for p in &t.patches {
            let lump = p.lump.unwrap_or(0);
            let d = wad.lump(lump);
            let x1 = p.originx;
            let x2 = (x1 + rd_i16_safe(d, 0) as i32).min(t.width);
            let mut x = x1.max(0);
            while x < x2 {
                let xi = x as usize;
                if col_lump[xi] < 0 {
                    let co = patch_colofs(d, x - x1);
                    let cache = col_ofs[xi] as usize;
                    // R_DrawColumnInCache
                    let tail = wad.lump_tail(lump);
                    let mut pos = co.max(0) as usize;
                    loop {
                        let Some(&top) = tail.get(pos) else { break };
                        if top == 0xff {
                            break;
                        }
                        let len = *tail.get(pos + 1).unwrap_or(&0) as i32;
                        let mut count = len;
                        let mut position = p.originy + top as i32;
                        if position < 0 {
                            count += position;
                            position = 0;
                        }
                        if position + count > theight {
                            count = theight - position;
                        }
                        for k in 0..count.max(0) {
                            let v = *tail.get(pos + 3 + k as usize).unwrap_or(&0);
                            let di = cache + (position + k) as usize;
                            if di < comp.len() {
                                comp[di] = v;
                            }
                        }
                        pos += len as usize + 4;
                    }
                }
                x += 1;
            }
        }
        let put = |c: &mut Vec<u8>, at: usize, v: u32| c[at..at + 4].copy_from_slice(&v.to_le_bytes());
        put(&mut comp, n, (n + 40) as u32);
        put(&mut comp, n + 16, 1);
        put(&mut comp, n + 20, 0x1D4A11);
        out.push(TexData {
            widthmask: j - 1,
            height: t.height.wrapping_shl(16),
            col_lump,
            col_ofs,
            composite: comp,
            composite_size: compsize,
        });
    }
    out
}

impl TexData {
    /// R_GetColumn: the bytes of a texture column (§7). Returns the source and whether it is put together.
    pub fn column<'a>(&'a self, wad: &'a Wad, col: i32) -> (ColSrc<'a>, bool) {
        if self.col_lump.is_empty() {
            return (ColSrc { buf: &self.composite, base: 0 }, true);
        }
        let c = (col & self.widthmask) as usize;
        let c = c.min(self.col_lump.len() - 1);
        let lump = self.col_lump[c];
        let ofs = self.col_ofs[c] as isize;
        if lump > 0 {
            (ColSrc { buf: wad.lump_tail(lump as usize), base: ofs }, false)
        } else {
            (ColSrc { buf: &self.composite, base: ofs }, true)
        }
    }
}

/// Translation tables for player colors 1..3 (§12.2).
pub fn build_translations() -> [[u8; 256]; 3] {
    let mut t = [[0u8; 256]; 3];
    for i in 0..256usize {
        if (0x70..=0x7f).contains(&i) {
            t[0][i] = 0x60 + (i as u8 & 0xf);
            t[1][i] = 0x40 + (i as u8 & 0xf);
            t[2][i] = 0x20 + (i as u8 & 0xf);
        } else {
            t[0][i] = i as u8;
            t[1][i] = i as u8;
            t[2][i] = i as u8;
        }
    }
    t
}

/// The COLORMAP lump, 34 light tables of 256 bytes.
pub fn load_colormaps(wad: &Wad) -> Vec<u8> {
    let mut v = vec![0u8; 34 * 256];
    if let Some(l) = wad.check_num("COLORMAP") {
        let d = wad.lump(l);
        let n = d.len().min(v.len());
        v[..n].copy_from_slice(&d[..n]);
    }
    v
}

/// Palette `n` (0..13) of PLAYPAL as RGB bytes, through the brightness curve `gamma` (0..4) with the lowest two bits
/// cleared (chapter 09 §1.3). `gamma` = None gives the raw palette.
pub fn palette_rgb(wad: &Wad, n: usize, gamma: Option<usize>) -> [u8; 768] {
    let mut out = [0u8; 768];
    if let Some(l) = wad.check_num("PLAYPAL") {
        let d = wad.lump(l);
        for i in 0..768 {
            let v = *d.get(n * 768 + i).unwrap_or(&0);
            out[i] = match gamma {
                Some(g) => crate::tables::GAMMATABLE[g.min(4)][v as usize] & !3,
                None => v,
            };
        }
    }
    out
}
