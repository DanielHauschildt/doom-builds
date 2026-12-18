// Texture columns, flats and translation tables prepared for drawing (chapter 09 §7, §12.2).
use crate::rdata::GfxData;
use crate::wad::*;
use std::collections::HashMap;

/// bytes of zeros after each lump / composite in the pool, so that row reads (at most 127 past a column start,
/// or a strip that starts near the end) never leave the pool. "After the end of the file ... use 0" (§7).
const PAD: usize = 1024;

/// One texture column as seen by the drawers.
#[derive(Clone, Copy, Default)]
pub struct TexCol {
    /// pool offset of the first pixel (R_GetColumn)
    pub start: u32,
    /// pool offset at which reading strip heads stops (end of the patch lump, or end of the put-together columns)
    pub limit: u32,
    /// first put-together column: a wall with holes draws nothing here (§10)
    pub nodraw: bool,
}

#[derive(Default)]
pub struct TexData {
    /// all patch lumps and composites, each followed by padding
    pub pool: Vec<u8>,
    /// per texture: its columns (indexed by column & widthmask)
    pub cols: Vec<Vec<TexCol>>,
    pub widthmask: Vec<i32>,
    /// texture height in fixed point
    pub height: Vec<i32>,
    /// flats, 4096 bytes each
    pub flats: Vec<u8>,
    /// player color translations: 3 tables of 256
    pub translation: Vec<u8>,
    /// COLORMAP, padded to 34 light tables
    pub colormaps: Vec<u8>,
}

impl TexData {
    pub fn build(gfx: &GfxData, w: &Wad) -> TexData {
        let mut pool: Vec<u8> = Vec::new();
        let mut patch_base: HashMap<usize, (usize, usize)> = HashMap::new();
        let mut cols = Vec::with_capacity(gfx.textures.len());
        let mut widthmask = Vec::with_capacity(gfx.textures.len());
        let mut height = Vec::with_capacity(gfx.textures.len());
        for tex in &gfx.textures {
            // the composite, followed by the "unrelated memory" of §7
            let n = tex.composite.len();
            let comp_base = pool.len();
            pool.extend_from_slice(&tex.composite);
            let n8 = (n + 7) & !7;
            pool.resize(comp_base + n8, 0);
            let mut trailer = [0u8; 24];
            trailer[0..4].copy_from_slice(&((n8 as u32).wrapping_add(40)).to_le_bytes());
            trailer[16..20].copy_from_slice(&1u32.to_le_bytes());
            trailer[20..24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
            pool.extend_from_slice(&trailer);
            pool.resize(pool.len() + PAD, 0);
            let comp_end = comp_base + n;
            let mut tc = Vec::with_capacity(tex.width.max(0) as usize);
            for x in 0..tex.width.max(0) as usize {
                let lump = tex.collump[x];
                let ofs = tex.colofs[x] as usize;
                if lump > 0 {
                    let l = lump as usize;
                    let (base, len) = *patch_base.entry(l).or_insert_with(|| {
                        let d = w.data(l);
                        let b = pool.len();
                        pool.extend_from_slice(d);
                        pool.resize(pool.len() + PAD, 0);
                        (b, d.len())
                    });
                    tc.push(TexCol { start: (base + ofs) as u32, limit: (base + len) as u32, nodraw: false });
                } else {
                    // put-together column; a column without any patch uses the first put-together column
                    let ofs = if lump == 0 { 0 } else { ofs };
                    tc.push(TexCol { start: (comp_base + ofs) as u32, limit: comp_end as u32, nodraw: ofs == 0 });
                }
            }
            if tc.is_empty() {
                tc.push(TexCol { start: comp_base as u32, limit: comp_end as u32, nodraw: true });
            }
            cols.push(tc);
            widthmask.push(tex.widthmask);
            height.push(tex.height << 16);
        }
        let mut flats = vec![0u8; gfx.numflats * 4096];
        for i in 0..gfx.numflats {
            let d = w.data(gfx.firstflat + i);
            let n = d.len().min(4096);
            flats[i * 4096..i * 4096 + n].copy_from_slice(&d[..n]);
        }
        let mut translation = vec![0u8; 768];
        for i in 0..256usize {
            for t in 0..3 {
                translation[t * 256 + i] = if (0x70..=0x7f).contains(&i) {
                    [0x60u8, 0x40, 0x20][t] + (i as u8 & 0xf)
                } else {
                    i as u8
                };
            }
        }
        let mut colormaps = gfx.colormaps.clone();
        if colormaps.len() < 34 * 256 {
            colormaps.resize(34 * 256, 0);
        }
        TexData { pool, cols, widthmask, height, flats, translation, colormaps }
    }

    /// R_GetColumn: the column for a texture column number (remainder by the texture width, never negative)
    #[inline]
    pub fn column(&self, tex: usize, col: i32) -> TexCol {
        let c = match self.cols.get(tex) {
            Some(c) => c,
            None => return TexCol::default(),
        };
        let i = (col & self.widthmask[tex]) as usize;
        if i < c.len() { c[i] } else { c[0] }
    }
}
