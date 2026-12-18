//! Render data: wall textures (column lookup and put-together columns), sprites, light tables
//! (chapter 03 §4, chapter 09 §7).
use crate::game::Game;
use crate::wad::{fatal, name_str, rd32, Wad};

/// One wall texture as the renderer sees it.
#[derive(Default)]
pub struct RTexture {
    pub width: i32,
    /// Height as a fixed-point number.
    pub height: i32,
    pub widthmask: i32,
    /// Per column: lump of the single patch (> 0), or -1 for a put-together column, 0 for none.
    pub collump: Vec<i32>,
    /// Per column: position in the patch lump (pixel start) or in the put-together block; 16 bits.
    pub colofs: Vec<u16>,
    /// Put-together columns, followed by the memory model of §7 ("after the last put-together column").
    pub composite: Vec<u8>,
    /// Size of all put-together columns in bytes (not rounded).
    pub compositesize: usize,
}

#[derive(Clone, Copy, Default)]
pub struct SpriteFrame {
    pub rotate: bool,
    /// Absolute lump numbers.
    pub lump: [usize; 8],
    pub flip: [bool; 8],
}

#[derive(Clone, Default)]
pub struct SpriteDef {
    pub frames: Vec<SpriteFrame>,
}

#[derive(Default)]
pub struct RData {
    pub textures: Vec<RTexture>,
    pub sprites: Vec<SpriteDef>,
    /// COLORMAP: 34 light tables of 256.
    pub colormaps: Vec<u8>,
    /// Player color translations 1..3 (index (n-1)*256).
    pub translations: Vec<u8>,
}

/// A place in memory from which a column is read: bytes outside `data` read as 0.
#[derive(Clone, Copy)]
pub struct ColSrc<'a> {
    pub data: &'a [u8],
    pub base: isize,
}

impl<'a> ColSrc<'a> {
    #[inline]
    pub fn get(&self, i: isize) -> u8 {
        let p = self.base + i;
        if p < 0 { return 0; }
        *self.data.get(p as usize).unwrap_or(&0)
    }
}

fn patch_col_ofs(p: &[u8], col: i32) -> i32 {
    if col < 0 { return 0; }
    rd32(p, 8 + col as usize * 4)
}

fn build_texture(wad: &Wad, def: &crate::textures::TextureDef) -> RTexture {
    let width = def.width.max(0);
    let mut t = RTexture { width: def.width, height: def.height << 16, ..Default::default() };
    let mut j = 1;
    while j * 2 <= def.width { j <<= 1; }
    t.widthmask = j - 1;
    let w = width as usize;
    t.collump = vec![0; w];
    t.colofs = vec![0; w];
    let mut patchcount = vec![0u8; w];
    // R_GenerateLookup
    for p in &def.patches {
        let Some(lump) = p.patch else { continue };
        let real = wad.lump(lump);
        let pw = crate::wad::rd16(&real, 0) as i32;
        let x1 = p.originx;
        let mut x2 = x1 + pw;
        let mut x = x1.max(0);
        if x2 > def.width { x2 = def.width; }
        while x < x2 {
            patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
            t.collump[x as usize] = lump as i32;
            t.colofs[x as usize] = (patch_col_ofs(&real, x - x1).wrapping_add(3)) as u16;
            x += 1;
        }
    }
    let mut size: usize = 0;
    for x in 0..w {
        if patchcount[x] == 0 {
            eprintln!("R_GenerateLookup: column without a patch ({})", name_str(&def.name));
            break;
        }
        if patchcount[x] > 1 {
            t.collump[x] = -1;
            t.colofs[x] = size as u16;
            if size as i64 > 0x10000 - def.height as i64 {
                fatal(&format!("R_GenerateLookup: texture {} is >64k", name_str(&def.name)));
            }
            size += def.height.max(0) as usize;
        }
    }
    t.compositesize = size;
    // The block of put-together columns plus the memory that follows it (§7).
    let n = (size + 7) & !7;
    let mut block = vec![0u8; n + 256];
    block[n..n + 4].copy_from_slice(&((n as u32).wrapping_add(40)).to_le_bytes());
    block[n + 16..n + 20].copy_from_slice(&1u32.to_le_bytes());
    block[n + 20..n + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
    // R_GenerateComposite
    let h = def.height;
    for p in &def.patches {
        let Some(lump) = p.patch else { continue };
        let real = wad.lump(lump);
        let pw = crate::wad::rd16(&real, 0) as i32;
        let x1 = p.originx;
        let mut x2 = x1 + pw;
        let mut x = x1.max(0);
        if x2 > def.width { x2 = def.width; }
        while x < x2 {
            if t.collump[x as usize] >= 0 { x += 1; continue; }
            let mut pos = patch_col_ofs(&real, x - x1) as isize;
            let cache = t.colofs[x as usize] as usize;
            // R_DrawColumnInCache
            loop {
                if pos < 0 || pos as usize >= real.len() { break; }
                let top = real[pos as usize];
                if top == 0xff { break; }
                let len = *real.get(pos as usize + 1).unwrap_or(&0) as i32;
                let mut count = len;
                let mut position = p.originy + top as i32;
                if position < 0 { count += position; position = 0; }
                if position + count > h { count = h - position; }
                for k in 0..count.max(0) {
                    let src = pos as usize + 3 + k as usize;
                    let dst = cache + (position + k) as usize;
                    if dst < block.len() { block[dst] = *real.get(src).unwrap_or(&0); }
                }
                pos += len as isize + 4;
            }
            x += 1;
        }
    }
    t.composite = block;
    t
}

impl RData {
    /// R_GetColumn: the memory a wall column is read from (first pixel at index 0).
    pub fn get_column<'a>(&'a self, wad: &'a Wad, tex: i32, col: i32) -> ColSrc<'a> {
        let Some(t) = self.textures.get(tex as usize) else { return ColSrc { data: &[], base: 0 } };
        let c = (col & t.widthmask) as usize;
        if c >= t.collump.len() { return ColSrc { data: &t.composite, base: 0 }; }
        let lump = t.collump[c];
        let ofs = t.colofs[c] as isize;
        if lump > 0 {
            ColSrc { data: &wad.lumps[lump as usize].data, base: ofs }
        } else {
            ColSrc { data: &t.composite, base: ofs }
        }
    }

    /// Whether the column of `tex` is a put-together one (and its byte limit), for walls with holes (§10).
    pub fn column_is_composite(&self, tex: i32, col: i32) -> bool {
        let Some(t) = self.textures.get(tex as usize) else { return true };
        let c = (col & t.widthmask) as usize;
        if c >= t.collump.len() { return true; }
        t.collump[c] <= 0
    }
}

impl Game {
    pub(super) fn r_init_data(&mut self) {
        let mut d = RData::default();
        for def in &self.td.textures { d.textures.push(build_texture(&self.wad, def)); }
        let cm = self.wad.lump_name("COLORMAP");
        let mut colormaps = cm.to_vec();
        if colormaps.len() < 34 * 256 { colormaps.resize(34 * 256, 0); }
        d.colormaps = colormaps;
        let mut tr = vec![0u8; 3 * 256];
        for i in 0..256usize {
            if (0x70..=0x7f).contains(&i) {
                tr[i] = (0x60 + (i & 0xf)) as u8;
                tr[256 + i] = (0x40 + (i & 0xf)) as u8;
                tr[512 + i] = (0x20 + (i & 0xf)) as u8;
            } else {
                tr[i] = i as u8;
                tr[256 + i] = i as u8;
                tr[512 + i] = i as u8;
            }
        }
        d.translations = tr;
        d.sprites = self.init_sprite_defs();
        self.rend.data = d;
    }

    /// R_InitSpriteDefs (chapter 03 §4.5).
    fn init_sprite_defs(&self) -> Vec<SpriteDef> {
        let args = crate::args::Args::from_env();
        let modified = !args.values_after("-file").is_empty();
        let first = self.td.firstspritelump;
        let last = self.td.lastspritelump;
        let mut out = Vec::new();
        for name in crate::info::SPRNAMES.iter() {
            let nb = name.as_bytes();
            // rotate: -1 unknown, 0 false, 1 true
            let mut tmp: Vec<(i32, [i64; 8], [bool; 8])> = vec![(-1, [-1; 8], [false; 8]); 29];
            let mut maxframe: i32 = -1;
            let mut install = |lump: usize, frame: u32, rotation: u32, flipped: bool, lname: usize| {
                if frame >= 29 || rotation > 8 {
                    fatal(&format!("R_InstallSpriteLump: Bad frame characters in lump {}", lname));
                }
                if frame as i32 > maxframe { maxframe = frame as i32; }
                let f = &mut tmp[frame as usize];
                let fc = (b'A' + frame as u8) as char;
                if rotation == 0 {
                    if f.0 == 0 { fatal(&format!("R_InitSprites: Sprite {} frame {} has multip rot=0 lump", name, fc)); }
                    if f.0 == 1 { fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, fc)); }
                    f.0 = 0;
                    for r in 0..8 { f.1[r] = lump as i64; f.2[r] = flipped; }
                    return;
                }
                if f.0 == 0 { fatal(&format!("R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", name, fc)); }
                f.0 = 1;
                let r = (rotation - 1) as usize;
                if f.1[r] != -1 {
                    fatal(&format!("R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", name, fc, (b'1' + r as u8) as char));
                }
                f.1[r] = lump as i64;
                f.2[r] = flipped;
            };
            if first <= last && last < self.wad.lumps.len() {
                for l in first..=last {
                    let ln = self.wad.lumps[l].name;
                    if ln[0..4] != nb[0..4] { continue; }
                    let frame = (ln[4] as u32).wrapping_sub(b'A' as u32);
                    let rotation = (ln[5] as u32).wrapping_sub(b'0' as u32);
                    let patched = if modified { self.wad.check_num8(&ln).unwrap_or(l) } else { l };
                    install(patched, frame, rotation, false, l);
                    if ln[6] != 0 {
                        let frame = (ln[6] as u32).wrapping_sub(b'A' as u32);
                        let rotation = (ln[7] as u32).wrapping_sub(b'0' as u32);
                        install(l, frame, rotation, true, l);
                    }
                }
            }
            let mut def = SpriteDef::default();
            if maxframe >= 0 {
                for f in 0..=(maxframe as usize) {
                    let t = &tmp[f];
                    match t.0 {
                        -1 => fatal(&format!("R_InitSprites: No patches found for {} frame {}", name, (b'A' + f as u8) as char)),
                        1 => {
                            for r in 0..8 {
                                if t.1[r] == -1 {
                                    fatal(&format!("R_InitSprites: Sprite {} frame {} is missing rotations", name, (b'A' + f as u8) as char));
                                }
                            }
                        }
                        _ => {}
                    }
                    let mut sf = SpriteFrame { rotate: t.0 == 1, ..Default::default() };
                    for r in 0..8 { sf.lump[r] = t.1[r] as usize; sf.flip[r] = t.2[r]; }
                    def.frames.push(sf);
                }
            }
            out.push(def);
        }
        out
    }
}
