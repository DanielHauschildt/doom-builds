//! Caches built once from the game files: texture columns (ch03 §4.2, ch09 §7), sprite frames (ch03 §4.5),
//! light tables and player color tables (ch03 §4.6–4.7).
use crate::game::wad::{i16le, i32le};
use crate::game::Game;

pub(super) struct Texture {
    #[allow(dead_code)]
    pub width: i32,
    pub height: i32,
    /// column mask: largest power of two not above the width, minus 1
    pub mask: i32,
    /// lump of the patch for this column, or -1 for a put-together column
    pub col_lump: Vec<i64>,
    /// position of the column in the patch lump (+3) or in `composite`, lowest 16 bits only
    pub col_ofs: Vec<u16>,
    /// put-together columns, then the made-up memory of ch09 §7, then zeros
    pub composite: Vec<u8>,
    /// bytes of put-together columns
    pub comp_size: usize,
}

#[derive(Clone, Copy)]
pub(super) struct Frame {
    pub rotate: bool,
    pub lump: [usize; 8],
    pub flip: [bool; 8],
}

pub(super) struct Res {
    pub textures: Vec<Texture>,
    pub sprites: Vec<Vec<Frame>>,
    pub colormaps: Vec<u8>,
    pub trans: [[u8; 256]; 3],
}

fn rd_u8(d: &[u8], p: usize) -> u8 {
    d.get(p).copied().unwrap_or(0)
}

pub(super) fn patch_colofs(d: &[u8], c: i32) -> u32 {
    let o = 8 + 4 * c as usize;
    if c >= 0 && o + 4 <= d.len() {
        i32le(d, o) as u32
    } else {
        0
    }
}

pub(super) fn patch_hdr(d: &[u8], o: usize) -> i32 {
    if o + 2 <= d.len() {
        i16le(d, o) as i32
    } else {
        0
    }
}

impl Res {
    pub fn new(g: &Game) -> Res {
        let textures = g.textures.iter().map(|def| build_texture(g, def)).collect();
        let sprites = build_sprites(g);
        let mut colormaps = g.wad.get("COLORMAP").map(|d| d.to_vec()).unwrap_or_default();
        if colormaps.len() < 34 * 256 {
            if colormaps.is_empty() {
                colormaps = (0..34 * 256).map(|i| (i & 255) as u8).collect();
            } else {
                colormaps.resize(34 * 256, 0);
            }
        }
        let mut trans = [[0u8; 256]; 3];
        for i in 0..256 {
            for (k, base) in [0x60usize, 0x40, 0x20].iter().enumerate() {
                trans[k][i] = if (0x70..=0x7f).contains(&i) { (base + (i & 15)) as u8 } else { i as u8 };
            }
        }
        Res { textures, sprites, colormaps, trans }
    }
}

fn build_texture(g: &Game, def: &crate::game::TextureDef) -> Texture {
    let name = crate::game::wad::name_str(&def.name);
    let w = def.width.max(0) as usize;
    let height = def.height;
    let n = w.max(1);
    let mut count = vec![0u8; n];
    let mut col_lump = vec![-2i64; n];
    let mut col_ofs = vec![0u16; n];
    let mut plumps = Vec::new();
    for &(ox, _oy, pi) in &def.patches {
        let l = match g.pname_lump(pi) {
            Some(l) => l,
            None => panic!("FATAL: R_InitTextures: Missing patch in texture {}", name),
        };
        plumps.push(l);
        let d = g.wad.lump(l);
        let pw = patch_hdr(d, 0);
        let x1 = ox;
        let x2 = (x1 + pw).min(w as i32);
        let mut x = x1.max(0);
        while x < x2 {
            let xu = x as usize;
            count[xu] = count[xu].wrapping_add(1);
            col_lump[xu] = l as i64;
            col_ofs[xu] = (patch_colofs(d, x - x1).wrapping_add(3)) as u16;
            x += 1;
        }
    }
    let mut size = 0usize;
    for x in 0..w {
        if count[x] == 0 {
            eprintln!("R_GenerateLookup: column without a patch ({})", name);
            break;
        }
        if count[x] > 1 {
            col_lump[x] = -1;
            col_ofs[x] = size as u16;
            if size as i64 > 0x10000 - height as i64 {
                panic!("FATAL: R_GenerateLookup: texture {} is >64k", name);
            }
            size += height.max(0) as usize;
        }
    }
    for x in 0..n {
        if col_lump[x] == -2 {
            // undefined: first put-together column
            col_lump[x] = -1;
            col_ofs[x] = 0;
        }
    }
    let n8 = (size + 7) & !7;
    let mut composite = vec![0u8; n8 + 24 + 1024];
    composite[n8..n8 + 4].copy_from_slice(&((n8 + 40) as u32).to_le_bytes());
    composite[n8 + 16..n8 + 20].copy_from_slice(&1u32.to_le_bytes());
    composite[n8 + 20..n8 + 24].copy_from_slice(&0x1D4A11u32.to_le_bytes());
    // generate composite columns
    for (pi, &(ox, oy, _)) in def.patches.iter().enumerate() {
        let d = g.wad.lump(plumps[pi]);
        let pw = patch_hdr(d, 0);
        let x1 = ox;
        let x2 = (x1 + pw).min(w as i32);
        let mut x = x1.max(0);
        while x < x2 {
            let xu = x as usize;
            if col_lump[xu] < 0 {
                let mut p = patch_colofs(d, x - x1) as usize;
                let base = col_ofs[xu] as usize;
                while p < d.len() && d[p] != 0xff {
                    let top = d[p] as i32;
                    let len = rd_u8(d, p + 1) as i32;
                    let mut count = len;
                    let mut pos = oy + top;
                    if pos < 0 {
                        count += pos;
                        pos = 0;
                    }
                    if pos + count > height {
                        count = height - pos;
                    }
                    for i in 0..count.max(0) {
                        let dst = base + (pos + i) as usize;
                        if dst < composite.len() {
                            composite[dst] = rd_u8(d, p + 3 + i as usize);
                        }
                    }
                    p += len as usize + 4;
                }
            }
            x += 1;
        }
    }
    let mut j = 1;
    while j * 2 <= def.width {
        j <<= 1;
    }
    Texture { width: def.width, height, mask: j - 1, col_lump, col_ofs, composite, comp_size: size }
}

fn build_sprites(g: &Game) -> Vec<Vec<Frame>> {
    let start = g.wad.find("S_START").map(|i| i + 1);
    let end = g.wad.find("S_END");
    let modified = g.opts.has("-file");
    let mut out = Vec::new();
    for sname in &g.info.sprnames {
        let sn = sname.to_ascii_uppercase();
        let sb = sn.as_bytes();
        // rotate: -1 unknown, 0 single, 1 rotations
        let mut tmp: Vec<(i32, [i64; 8], [bool; 8])> = vec![(-1, [-1; 8], [false; 8]); 29];
        let mut maxframe = -1i32;
        if let (Some(s), Some(e)) = (start, end) {
            for l in s..e {
                let name = g.wad.name(l);
                let nb = name.as_bytes();
                if nb.len() < 4 || &nb[..4] != &sb[..4.min(sb.len())] {
                    continue;
                }
                let c = |i: usize| nb.get(i).copied().unwrap_or(0) as i32;
                let patched = if modified { g.wad.find(&name).unwrap_or(l) } else { l };
                install(&mut tmp, &mut maxframe, &sn, patched, c(4) - 'A' as i32, c(5) - '0' as i32, false);
                if nb.len() > 6 {
                    install(&mut tmp, &mut maxframe, &sn, l, c(6) - 'A' as i32, c(7) - '0' as i32, true);
                }
            }
        }
        let mut frames = Vec::new();
        for f in 0..=maxframe {
            let (rot, lumps, flips) = tmp[f as usize];
            match rot {
                -1 => panic!("FATAL: R_InitSprites: No patches found for {} frame {}", sn, (f as u8 + b'A') as char),
                1 => {
                    if lumps.iter().any(|&l| l == -1) {
                        panic!("FATAL: R_InitSprites: Sprite {} frame {} is missing rotations", sn, (f as u8 + b'A') as char);
                    }
                }
                _ => {}
            }
            let mut lump = [0usize; 8];
            for r in 0..8 {
                lump[r] = lumps[r] as usize;
            }
            frames.push(Frame { rotate: rot == 1, lump, flip: flips });
        }
        out.push(frames);
    }
    out
}

fn install(
    tmp: &mut [(i32, [i64; 8], [bool; 8])],
    maxframe: &mut i32,
    sn: &str,
    lump: usize,
    frame: i32,
    rotation: i32,
    flipped: bool,
) {
    if frame as u32 >= 29 || rotation as u32 > 8 {
        panic!("FATAL: R_InstallSpriteLump: Bad frame characters in lump {}", lump);
    }
    if frame > *maxframe {
        *maxframe = frame;
    }
    let t = &mut tmp[frame as usize];
    if rotation == 0 {
        if t.0 == 0 {
            panic!("FATAL: R_InitSprites: Sprite {} frame {} has multip rot=0 lump", sn, (frame as u8 + b'A') as char);
        }
        if t.0 == 1 {
            panic!("FATAL: R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sn, (frame as u8 + b'A') as char);
        }
        t.0 = 0;
        for r in 0..8 {
            t.1[r] = lump as i64;
            t.2[r] = flipped;
        }
        return;
    }
    if t.0 == 0 {
        panic!("FATAL: R_InitSprites: Sprite {} frame {} has rotations and a rot=0 lump", sn, (frame as u8 + b'A') as char);
    }
    t.0 = 1;
    let r = (rotation - 1) as usize;
    if t.1[r] != -1 {
        panic!("FATAL: R_InitSprites: Sprite {} : {} : {} has two lumps mapped to it", sn, (frame as u8 + b'A') as char, (b'1' + r as u8) as char);
    }
    t.1[r] = lump as i64;
    t.2[r] = flipped;
}
