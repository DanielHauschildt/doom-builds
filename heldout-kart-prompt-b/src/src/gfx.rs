//! Graphics resources from the WAD: palette, colormaps, patches, textures, flats, sprites.
use crate::wad::{name8, rd16, rd32, rdu16, Wad};
use std::collections::HashMap;

/// A decoded picture. Column-major, `pix[x*h+y]`, `mask` != 0 where opaque.
#[derive(Clone, Default)]
pub struct Pic {
    pub w: i32,
    pub h: i32,
    pub left: i32,
    pub top: i32,
    pub pix: Vec<u8>,
    pub mask: Vec<u8>,
}

impl Pic {
    pub fn decode(d: &[u8]) -> Option<Pic> {
        if d.len() < 8 {
            return None;
        }
        let w = rd16(d, 0) as i32;
        let h = rd16(d, 2) as i32;
        if w <= 0 || h <= 0 || w > 4096 || h > 4096 || d.len() < 8 + 4 * w as usize {
            return None;
        }
        let mut p = Pic { w, h, left: rd16(d, 4) as i32, top: rd16(d, 6) as i32, pix: vec![0; (w * h) as usize], mask: vec![0; (w * h) as usize] };
        for x in 0..w as usize {
            let mut o = rd32(d, 8 + 4 * x) as usize;
            let mut lasttop: i32 = -1;
            loop {
                if o >= d.len() {
                    break;
                }
                let mut top = d[o] as i32;
                if top == 255 {
                    break;
                }
                // tall patch support
                if top <= lasttop {
                    top += lasttop;
                }
                lasttop = top;
                if o + 1 >= d.len() {
                    break;
                }
                let len = d[o + 1] as usize;
                for j in 0..len {
                    let y = top + j as i32;
                    if y >= 0 && y < h && o + 3 + j < d.len() {
                        let idx = x * h as usize + y as usize;
                        p.pix[idx] = d[o + 3 + j];
                        p.mask[idx] = 1;
                    }
                }
                o += len + 4;
            }
        }
        Some(p)
    }
}

#[derive(Clone)]
pub struct Texture {
    pub name: String,
    pub w: i32,
    pub h: i32,
    pub pix: Vec<u8>, // column-major
    pub mask: Vec<u8>,
    pub masked: bool,
}

#[derive(Clone, Copy, Default)]
pub struct SprRot {
    pub pic: usize, // index into Gfx::sprite_pics
    pub flip: bool,
}

#[derive(Clone, Default)]
pub struct SprFrame {
    pub rotate: bool,
    pub rots: [SprRot; 8],
    pub present: bool,
}

pub struct Gfx {
    pub palettes: Vec<[[u8; 3]; 256]>,
    pub colormaps: Vec<[u8; 256]>,
    pub textures: Vec<Texture>,
    pub tex_index: HashMap<String, usize>,
    pub flats: Vec<Vec<u8>>,
    pub flat_names: Vec<String>,
    pub flat_index: HashMap<String, usize>,
    pub sprite_pics: Vec<Pic>,
    pub sprites: Vec<Vec<SprFrame>>, // by sprite number
    pub pics: HashMap<String, Pic>,  // cache of named UI patches
    pub sky_flat: usize,
    pub tex_anim: Vec<usize>,
    pub flat_anim: Vec<usize>,
    tex_anim_defs: Vec<(usize, usize)>,
    flat_anim_defs: Vec<(usize, usize)>,
    pub switch_pairs: HashMap<usize, usize>,
}

const ANIM_FLATS: [(&str, &str); 9] = [
    ("NUKAGE3", "NUKAGE1"), ("FWATER4", "FWATER1"), ("SWATER4", "SWATER1"), ("LAVA4", "LAVA1"), ("BLOOD3", "BLOOD1"),
    ("RROCK08", "RROCK05"), ("SLIME04", "SLIME01"), ("SLIME08", "SLIME05"), ("SLIME12", "SLIME09"),
];
const ANIM_TEXTURES: [(&str, &str); 13] = [
    ("BLODGR4", "BLODGR1"), ("SLADRIP3", "SLADRIP1"), ("BLODRIP4", "BLODRIP1"), ("FIREWALL", "FIREWALA"), ("GSTFONT3", "GSTFONT1"),
    ("FIRELAVA", "FIRELAV3"), ("FIREMAG3", "FIREMAG1"), ("FIREBLU2", "FIREBLU1"), ("ROCKRED3", "ROCKRED1"), ("BFALL4", "BFALL1"),
    ("SFALL4", "SFALL1"), ("WFALL4", "WFALL1"), ("DBRAIN4", "DBRAIN1"),
];

impl Gfx {
    pub fn load(wad: &Wad, sprnames: &[String]) -> Gfx {
        let pp = wad.get("PLAYPAL").expect("PLAYPAL");
        let mut palettes = Vec::new();
        for p in 0..pp.len() / 768 {
            let mut pal = [[0u8; 3]; 256];
            for i in 0..256 {
                for c in 0..3 {
                    pal[i][c] = pp[p * 768 + i * 3 + c];
                }
            }
            palettes.push(pal);
        }
        let cm = wad.get("COLORMAP").expect("COLORMAP");
        let mut colormaps = Vec::new();
        for m in 0..cm.len() / 256 {
            let mut t = [0u8; 256];
            t.copy_from_slice(&cm[m * 256..m * 256 + 256]);
            colormaps.push(t);
        }
        // patches
        let pn = wad.get("PNAMES").expect("PNAMES");
        let np = rd32(pn, 0) as usize;
        let mut pnames = Vec::new();
        for i in 0..np {
            pnames.push(name8(&pn[4 + i * 8..12 + i * 8]));
        }
        let patch_range: std::collections::HashSet<usize> = wad.range(&["P_START", "PP_START"], &["P_END", "PP_END"]).into_iter().collect();
        let mut patch_cache: HashMap<String, Option<Pic>> = HashMap::new();
        let mut textures = Vec::new();
        for tl in ["TEXTURE1", "TEXTURE2"] {
            let Some(t) = wad.get(tl) else { continue };
            let n = rd32(t, 0) as usize;
            for i in 0..n {
                let o = rd32(t, 4 + 4 * i) as usize;
                let name = name8(&t[o..o + 8]);
                let w = rd16(t, o + 12) as i32;
                let h = rd16(t, o + 14) as i32;
                let pc = rd16(t, o + 20) as usize;
                let mut tex = Texture { name: name.clone(), w, h, pix: vec![0; (w * h) as usize], mask: vec![0; (w * h) as usize], masked: false };
                for j in 0..pc {
                    let po = o + 22 + j * 10;
                    let ox = rd16(t, po) as i32;
                    let oy = rd16(t, po + 2) as i32;
                    let pi = rd16(t, po + 4) as usize;
                    let Some(pname) = pnames.get(pi) else { continue };
                    let pic = patch_cache.entry(pname.clone()).or_insert_with(|| {
                        // prefer a lump inside the patch markers
                        let idx = wad.lumps.iter().enumerate().rev().find(|(k, l)| l.name == *pname && patch_range.contains(k)).map(|(k, _)| k).or_else(|| wad.find(pname));
                        idx.and_then(|k| Pic::decode(&wad.lumps[k].data))
                    });
                    let Some(pic) = pic else { continue };
                    for px in 0..pic.w {
                        let tx = ox + px;
                        if tx < 0 || tx >= w {
                            continue;
                        }
                        for py in 0..pic.h {
                            let ty = oy + py;
                            if ty < 0 || ty >= h {
                                continue;
                            }
                            let si = (px * pic.h + py) as usize;
                            if pic.mask[si] != 0 {
                                let di = (tx * h + ty) as usize;
                                tex.pix[di] = pic.pix[si];
                                tex.mask[di] = 1;
                            }
                        }
                    }
                }
                tex.masked = tex.mask.iter().any(|&m| m == 0);
                textures.push(tex);
            }
        }
        let mut tex_index = HashMap::new();
        for (i, t) in textures.iter().enumerate() {
            tex_index.entry(t.name.clone()).or_insert(i);
        }
        // flats
        let mut flats = Vec::new();
        let mut flat_names = Vec::new();
        let mut flat_index = HashMap::new();
        for i in wad.range(&["F_START", "FF_START"], &["F_END", "FF_END"]) {
            let l = &wad.lumps[i];
            if l.data.len() < 4096 {
                continue;
            }
            flat_index.insert(l.name.clone(), flats.len());
            flat_names.push(l.name.clone());
            flats.push(l.data[..4096].to_vec());
        }
        // sprites
        let mut sprite_pics = Vec::new();
        let mut sprites: Vec<Vec<SprFrame>> = vec![Vec::new(); sprnames.len()];
        let sl = wad.range(&["S_START", "SS_START"], &["S_END", "SS_END"]);
        let mut by_prefix: HashMap<String, Vec<usize>> = HashMap::new();
        for &i in &sl {
            let n = &wad.lumps[i].name;
            if n.len() >= 6 {
                by_prefix.entry(n[..4].to_string()).or_default().push(i);
            }
        }
        for (si, sn) in sprnames.iter().enumerate() {
            let Some(list) = by_prefix.get(sn) else { continue };
            let mut frames: Vec<SprFrame> = Vec::new();
            for &li in list {
                let n = wad.lumps[li].name.as_bytes().to_vec();
                let Some(pic) = Pic::decode(&wad.lumps[li].data) else { continue };
                let pidx = sprite_pics.len();
                sprite_pics.push(pic);
                let mut install = |fr: u8, rot: u8, flip: bool| {
                    let f = (fr.wrapping_sub(b'A')) as usize;
                    if f > 28 {
                        return;
                    }
                    if frames.len() <= f {
                        frames.resize(f + 1, SprFrame::default());
                    }
                    let fr = &mut frames[f];
                    fr.present = true;
                    if rot == b'0' {
                        fr.rotate = false;
                        for r in 0..8 {
                            fr.rots[r] = SprRot { pic: pidx, flip };
                        }
                    } else {
                        fr.rotate = true;
                        let r = (rot - b'1') as usize;
                        if r < 8 {
                            fr.rots[r] = SprRot { pic: pidx, flip };
                        }
                    }
                };
                install(n[4], n[5], false);
                if n.len() >= 8 {
                    install(n[6], n[7], true);
                }
            }
            sprites[si] = frames;
        }
        let sky_flat = *flat_index.get("F_SKY1").unwrap_or(&0);
        let mut g = Gfx {
            palettes,
            colormaps,
            tex_anim: (0..textures.len()).collect(),
            flat_anim: (0..flats.len()).collect(),
            textures,
            tex_index,
            flats,
            flat_names,
            flat_index,
            sprite_pics,
            sprites,
            pics: HashMap::new(),
            sky_flat,
            tex_anim_defs: Vec::new(),
            flat_anim_defs: Vec::new(),
            switch_pairs: HashMap::new(),
        };
        for (last, first) in ANIM_FLATS {
            if let (Some(&a), Some(&b)) = (g.flat_index.get(first), g.flat_index.get(last)) {
                if b > a {
                    g.flat_anim_defs.push((a, b));
                }
            }
        }
        for (last, first) in ANIM_TEXTURES {
            if let (Some(&a), Some(&b)) = (g.tex_index.get(first), g.tex_index.get(last)) {
                if b > a {
                    g.tex_anim_defs.push((a, b));
                }
            }
        }
        let names: Vec<String> = g.textures.iter().map(|t| t.name.clone()).collect();
        for (i, n) in names.iter().enumerate() {
            if let Some(rest) = n.strip_prefix("SW1") {
                if let Some(&j) = g.tex_index.get(&format!("SW2{}", rest)) {
                    g.switch_pairs.insert(i, j);
                    g.switch_pairs.insert(j, i);
                }
            }
        }
        // load UI pictures lazily via pic()
        for i in 0..wad.lumps.len() {
            let n = &wad.lumps[i].name;
            let ui = ["M_", "ST", "WI", "TITLEPIC", "INTERPIC", "HELP", "CREDIT", "BOSSBACK", "VICTORY", "PFUB", "END", "CWILV", "AMMNUM", "BRDR"];
            if ui.iter().any(|p| n.starts_with(p)) && !sl.contains(&i) {
                if let Some(p) = Pic::decode(&wad.lumps[i].data) {
                    g.pics.insert(n.clone(), p);
                }
            }
        }
        g
    }

    pub fn tex(&self, name: &str) -> usize {
        // 0 means "no texture" ("-" or unknown); texture 0 is never drawn in DOOM
        if name == "-" || name.is_empty() {
            return 0;
        }
        *self.tex_index.get(&name.to_ascii_uppercase()).unwrap_or(&0)
    }
    pub fn flat(&self, name: &str) -> usize {
        *self.flat_index.get(&name.to_ascii_uppercase()).unwrap_or(&0)
    }
    /// Advance texture and flat animations to game tic `tic` (8 tics per frame).
    pub fn animate(&mut self, tic: u32) {
        for &(a, b) in &self.flat_anim_defs {
            let n = b - a + 1;
            for i in a..=b {
                self.flat_anim[i] = a + (i - a + (tic as usize / 8)) % n;
            }
        }
        for &(a, b) in &self.tex_anim_defs {
            let n = b - a + 1;
            for i in a..=b {
                self.tex_anim[i] = a + (i - a + (tic as usize / 8)) % n;
            }
        }
    }
    pub fn pic(&self, name: &str) -> Option<&Pic> {
        self.pics.get(name)
    }
}

/// Unused helper to keep rdu16 referenced for possible future formats.
#[allow(dead_code)]
pub fn u16le(d: &[u8], o: usize) -> u16 {
    rdu16(d, o)
}
