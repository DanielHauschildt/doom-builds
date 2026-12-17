// Graphics resources: palette, light tables, textures, flats, sprites, patches (chapter 03 §4, chapter 09 §7).
use crate::tables::*;
use crate::textures::TexDefs;
use crate::wad::*;

pub struct SpriteFrame {
    pub rotate: bool,
    pub lump: [i32; 8], // index into sprite lumps (relative to firstspritelump)
    pub flip: [bool; 8],
}

pub struct SpriteLump {
    pub data: u32, // arena offset of the picture
    pub width: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
}

pub struct Tex {
    pub width: i32,
    pub height: i32,
    pub widthmask: i32,
    pub cols: Vec<u32>,       // arena offset of each column's first pixel
    pub composite: Vec<bool>, // column is put together
    pub comp_start: u32,      // arena offset of the composite block
    pub comp_end: u32,        // end of put-together columns
}

pub struct Gfx {
    pub arena: &'static [u8],
    pub palettes: Vec<[u8; 768]>, // after gamma 0 and low bits cleared
    pub colormaps: Vec<u8>,       // 34*256
    pub textures: Vec<Tex>,
    pub flats: Vec<u32>, // arena offset of flat n
    pub numflats: usize,
    pub sprites: Vec<Vec<SpriteFrame>>,
    pub sprlumps: Vec<SpriteLump>,
    pub translations: [[u8; 256]; 4],
}

pub struct Patch {
    pub off: u32,
    pub width: i32,
    pub height: i32,
    pub left: i32,
    pub top: i32,
}

fn i16_at(d: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([d[o], d[o + 1]]) as i32
}
fn i32_at(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

impl Gfx {
    /// `par`: number of threads to use.
    pub fn new(wad: &Wad, td: &TexDefs, par: usize) -> Gfx {
        // arena: all files one after another, each followed by zeros
        let file_base = &wad.file_base;
        let lump_off = |l: usize| -> u32 { file_base[wad.lumps[l].file] + wad.lumps[l].offset as u32 };

        // palettes
        let pal = wad.lump_data("PLAYPAL");
        let mut palettes = Vec::new();
        for p in 0..14 {
            let mut a = [0u8; 768];
            for i in 0..768 {
                a[i] = GAMMA0[pal[p * 768 + i] as usize] & !3;
            }
            palettes.push(a);
        }
        let colormaps = wad.lump_data("COLORMAP").to_vec();

        // textures
        let build = |ti: usize, t: &crate::textures::TexInfo| -> (Tex, Vec<u8>, Vec<u32>) {
            let width = t.width.max(1);
            let mut j = 1;
            while j * 2 <= width {
                j <<= 1;
            }
            let mut patchcount = vec![0u8; width as usize];
            let mut collump = vec![-1i64; width as usize];
            let mut colofs = vec![0u16; width as usize];
            let mut lastpatch = vec![-1i64; width as usize];
            for &(ox, _oy, pi) in t.patches.iter() {
                let Some(Some(pl)) = td.pnames.get(pi as usize) else { continue };
                let pd = wad.data(*pl);
                let pw = i16_at(pd, 0);
                let x1 = ox;
                let mut x2 = x1 + pw;
                let mut x = if x1 < 0 { 0 } else { x1 };
                if x2 > width {
                    x2 = width;
                }
                while x < x2 {
                    patchcount[x as usize] = patchcount[x as usize].wrapping_add(1);
                    collump[x as usize] = *pl as i64;
                    lastpatch[x as usize] = *pl as i64;
                    colofs[x as usize] = (i32_at(pd, 8 + 4 * (x - x1) as usize) + 3) as u16;
                    x += 1;
                }
            }
            let mut compsize: u32 = 0;
            let mut composite = vec![false; width as usize];
            let mut comp_ofs = vec![0u32; width as usize];
            for x in 0..width as usize {
                if patchcount[x] == 0 {
                    break;
                }
                if patchcount[x] > 1 {
                    collump[x] = -1;
                    composite[x] = true;
                    comp_ofs[x] = compsize & 0xffff;
                    if compsize as i64 > 0x10000 - t.height as i64 {
                        fatal(&format!("R_GenerateLookup: texture {} is >64k", ti));
                    }
                    compsize += t.height as u32;
                }
            }
            // build the composite block
            let rounded = (compsize as usize + 7) & !7;
            let mut block = vec![0u8; rounded + 64 + 128];
            if compsize > 0 {
                for &(ox, oy, pi) in t.patches.iter() {
                    let Some(Some(pl)) = td.pnames.get(pi as usize) else { continue };
                    let pd = wad.data(*pl);
                    let pw = i16_at(pd, 0);
                    let x1 = ox;
                    let mut x2 = x1 + pw;
                    let mut x = if x1 < 0 { 0 } else { x1 };
                    if x2 > width {
                        x2 = width;
                    }
                    while x < x2 {
                        if collump[x as usize] < 0 && composite[x as usize] {
                            let mut p = i32_at(pd, 8 + 4 * (x - x1) as usize) as usize;
                            let base = comp_ofs[x as usize] as usize;
                            loop {
                                if p >= pd.len() || pd[p] == 0xff {
                                    break;
                                }
                                let topdelta = pd[p] as i32;
                                let len = pd.get(p + 1).copied().unwrap_or(0) as i32;
                                let mut count = len;
                                let mut position = oy + topdelta;
                                let mut src = p + 3;
                                if position < 0 {
                                    count += position;
                                    position = 0;
                                }
                                let _ = &mut src;
                                if position + count > t.height {
                                    count = t.height - position;
                                }
                                if count > 0 {
                                    for k in 0..count as usize {
                                        let v = pd.get(src + k).copied().unwrap_or(0);
                                        block[base + position as usize + k] = v;
                                    }
                                }
                                p += len as usize + 4;
                            }
                        }
                        x += 1;
                    }
                }
            }
            // tail after the put-together columns
            let n = rounded;
            let put = |b: &mut Vec<u8>, at: usize, v: u32| {
                b[at..at + 4].copy_from_slice(&v.to_le_bytes());
            };
            put(&mut block, n, (n + 40) as u32);
            put(&mut block, n + 16, 1);
            put(&mut block, n + 20, 0x1D4A11);
            let mut cols = vec![0u32; width as usize];
            for x in 0..width as usize {
                if collump[x] >= 0 {
                    cols[x] = lump_off(collump[x] as usize).wrapping_add(colofs[x] as u32);
                } else if !composite[x] && lastpatch[x] >= 0 {
                    cols[x] = lump_off(lastpatch[x] as usize).wrapping_add(colofs[x] as u32);
                } else {
                    cols[x] = u32::MAX; // composite: fixed below
                }
            }
            let _ = ti;
            (Tex { width, height: t.height, widthmask: j - 1, cols, composite, comp_start: 0, comp_end: compsize }, block, comp_ofs)
        };
        // the textures are independent: build them on several threads (page faults of the
        // mapped WAD and the column scans run in parallel)
        let n = td.textures.len();
        let par = par.max(1).min(n.max(1));
        let mut built: Vec<(Tex, Vec<u8>, Vec<u32>)> = Vec::with_capacity(n);
        if par <= 1 {
            built.extend(td.textures.iter().enumerate().map(|(ti, t)| build(ti, t)));
        } else {
            let chunk = n.div_ceil(par);
            let parts: Vec<Vec<(Tex, Vec<u8>, Vec<u32>)>> = std::thread::scope(|s| {
                let hs: Vec<_> = (0..par)
                    .map(|k| {
                        let build = &build;
                        s.spawn(move || (k * chunk..((k + 1) * chunk).min(n)).map(|ti| build(ti, &td.textures[ti])).collect::<Vec<_>>())
                    })
                    .collect();
                hs.into_iter().map(|h| h.join().unwrap()).collect()
            });
            for p in parts {
                built.extend(p);
            }
        }
        let mut textures = Vec::with_capacity(n);
        let mut comp_blocks: Vec<(usize, Vec<u8>, Vec<u32>)> = Vec::with_capacity(n);
        for (ti, (t, b, c)) in built.into_iter().enumerate() {
            textures.push(t);
            comp_blocks.push((ti, b, c));
        }
        for (ti, block, comp_ofs) in comp_blocks {
            let start = crate::mem::append(&block);
            let tex = &mut textures[ti];
            tex.comp_start = start;
            tex.comp_end = start + tex.comp_end;
            for x in 0..tex.cols.len() {
                if tex.cols[x] == u32::MAX {
                    tex.cols[x] = if tex.composite[x] { start + comp_ofs[x] } else { start };
                }
            }
        }
        // flats
        let mut flats = Vec::new();
        for i in 0..td.numflats {
            flats.push(lump_off(td.firstflat + i));
        }
        // sprites
        let first = td.firstspritelump;
        let last = td.lastspritelump;
        let mut sprlumps = Vec::new();
        for l in first..=last {
            let d = wad.data(l);
            if d.len() >= 8 {
                sprlumps.push(SpriteLump { data: lump_off(l), width: i16_at(d, 0), leftoffset: i16_at(d, 4), topoffset: i16_at(d, 6) });
            } else {
                sprlumps.push(SpriteLump { data: lump_off(l), width: 0, leftoffset: 0, topoffset: 0 });
            }
        }
        let mut sprites = Vec::new();
        for name in SPRNAMES.iter() {
            let nb = name.as_bytes();
            let mut frames: Vec<SpriteFrame> = Vec::new();
            let install = |frames: &mut Vec<SpriteFrame>, lump: i32, frame: usize, rot: i32, flipped: bool| {
                while frames.len() <= frame {
                    frames.push(SpriteFrame { rotate: false, lump: [-1; 8], flip: [false; 8] });
                }
                let f = &mut frames[frame];
                if rot == 0 {
                    f.rotate = false;
                    for r in 0..8 {
                        f.lump[r] = lump;
                        f.flip[r] = flipped;
                    }
                    return;
                }
                f.rotate = true;
                let r = (rot - 1) as usize;
                if r < 8 {
                    f.lump[r] = lump;
                    f.flip[r] = flipped;
                }
            };
            for l in first..=last {
                let n = &wad.lumps[l].name;
                if &n[0..4] != nb {
                    continue;
                }
                let frame = n[4].wrapping_sub(b'A') as usize;
                let rot = n[5] as i32 - b'0' as i32;
                if frame < 29 {
                    install(&mut frames, (l - first) as i32, frame, rot, false);
                }
                if n[6] != 0 {
                    let frame = n[6].wrapping_sub(b'A') as usize;
                    let rot = n[7] as i32 - b'0' as i32;
                    if frame < 29 {
                        install(&mut frames, (l - first) as i32, frame, rot, true);
                    }
                }
            }
            sprites.push(frames);
        }
        let mut translations = [[0u8; 256]; 4];
        for i in 0..256 {
            for t in 0..4 {
                translations[t][i] = i as u8;
            }
            if (0x70..=0x7f).contains(&i) {
                translations[1][i] = 0x60 + (i as u8 & 0xf);
                translations[2][i] = 0x40 + (i as u8 & 0xf);
                translations[3][i] = 0x20 + (i as u8 & 0xf);
            }
        }
        crate::mem::append_zeros(1024);
        let arena = crate::mem::arena();
        Gfx { arena, palettes, colormaps, textures, flats, numflats: td.numflats, sprites, sprlumps, translations }
    }
}

/// Looks up a picture (status bar, font, border) by name.
pub fn patch(wad: &Wad, g: &Gfx, name: &str) -> Option<Patch> {
    let l = wad.check(name)?;
    let d = wad.data(l);
    if d.len() < 8 {
        return None;
    }
    // find arena offset: same layout as in Gfx::new
    let base = wad.file_base[wad.lumps[l].file];
    let off = base + wad.lumps[l].offset as u32;
    let _ = g;
    Some(Patch { off, width: i16_at(d, 0), height: i16_at(d, 2), left: i16_at(d, 4), top: i16_at(d, 6) })
}
