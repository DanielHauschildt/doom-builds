//! WAD container and shared immutable resources (spec 03).
use crate::fatal;
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub pos: usize,
    pub size: usize,
    file: usize,
}

pub struct Wad {
    files: Vec<Vec<u8>>,
    pub lumps: Vec<Lump>,
    index: HashMap<[u8; 8], usize>,
}

pub fn i16le(d: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([d[o], d[o + 1]]) as i32
}
pub fn u16le(d: &[u8], o: usize) -> usize {
    u16::from_le_bytes([d[o], d[o + 1]]) as usize
}
pub fn i32le(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// Copies up to 8 bytes, zeroing everything after the first NUL.
pub fn name8(b: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, &c) in b.iter().take(8).enumerate() {
        if c == 0 {
            break;
        }
        n[i] = c;
    }
    n
}
fn key(s: &[u8]) -> [u8; 8] {
    let mut k = name8(s);
    k.make_ascii_uppercase();
    k
}

impl Wad {
    pub fn new() -> Wad {
        Wad { files: vec![], lumps: vec![], index: HashMap::new() }
    }

    pub fn add_file(&mut self, path: &str) {
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(e) => fatal(&format!("couldn't open {}: {}", path, e)),
        };
        let fi = self.files.len();
        if !path.to_ascii_lowercase().ends_with("wad") {
            let base = std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().to_uppercase()).unwrap_or_default();
            if base.len() > 8 {
                fatal(&format!("Filename base of {} >8 chars", path));
            }
            let size = data.len();
            self.files.push(data);
            self.push(name8(base.as_bytes()), 0, size, fi);
            return;
        }
        if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") {
            fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = i32le(&data, 4) as usize;
        let o = i32le(&data, 8) as usize;
        if o + n * 16 > data.len() {
            fatal(&format!("Wad file {}: bad directory", path));
        }
        let ents: Vec<_> = (0..n)
            .map(|i| {
                let e = o + i * 16;
                (name8(&data[e + 8..e + 16]), i32le(&data, e) as usize, i32le(&data, e + 4) as usize)
            })
            .collect();
        self.files.push(data);
        for (nm, p, s) in ents {
            if s > 0 && p + s > self.files[fi].len() {
                fatal("W_ReadLump: short read");
            }
            self.push(nm, p, s, fi);
        }
    }

    fn push(&mut self, name: [u8; 8], pos: usize, size: usize, file: usize) {
        self.index.insert(name, self.lumps.len());
        self.lumps.push(Lump { name, pos, size, file });
    }

    pub fn check8(&self, name: &[u8]) -> Option<usize> {
        self.index.get(&key(name)).copied()
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        self.check8(name.as_bytes())
    }
    pub fn get(&self, name: &str) -> usize {
        self.check(name).unwrap_or_else(|| fatal(&format!("W_GetNumForName: {} not found!", name)))
    }
    pub fn data(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        if l.size == 0 {
            return &[];
        }
        &self.files[l.file][l.pos..l.pos + l.size]
    }
    pub fn lump(&self, name: &str) -> &[u8] {
        self.data(self.get(name))
    }
}

pub struct TexPatch {
    pub originx: i32,
    pub originy: i32,
    pub lump: usize,
}
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

/// WAD plus the name tables that game logic needs (texture and flat numbers).
pub struct Res {
    pub wad: Wad,
    pub textures: Vec<Texture>,
    texindex: HashMap<[u8; 8], usize>,
    pub firstflat: usize,
    pub numflats: usize,
}

impl Res {
    pub fn new(wad: Wad) -> Res {
        let pn = wad.lump("PNAMES");
        let np = i32le(pn, 0) as usize;
        let look: Vec<Option<usize>> = (0..np).map(|i| wad.check8(&pn[4 + i * 8..12 + i * 8])).collect();
        let mut textures = vec![];
        for t in ["TEXTURE1", "TEXTURE2"] {
            let d = match wad.check(t) {
                Some(n) => wad.data(n),
                None if t == "TEXTURE2" => continue,
                None => fatal("W_GetNumForName: TEXTURE1 not found!"),
            };
            for i in 0..i32le(d, 0) as usize {
                let o = i32le(d, 4 + i * 4) as usize;
                if o + 22 > d.len() {
                    fatal("R_InitTextures: bad texture directory");
                }
                let name = name8(&d[o..o + 8]);
                let patches = (0..i16le(d, o + 20) as usize)
                    .map(|j| {
                        let p = o + 22 + j * 10;
                        let lump = look[i16le(d, p + 4) as usize]
                            .unwrap_or_else(|| fatal(&format!("R_InitTextures: Missing patch in texture {}", String::from_utf8_lossy(&name))));
                        TexPatch { originx: i16le(d, p), originy: i16le(d, p + 2), lump }
                    })
                    .collect();
                textures.push(Texture { name, width: i16le(d, o + 12), height: i16le(d, o + 14), patches });
            }
        }
        let mut texindex = HashMap::new();
        for (i, t) in textures.iter().enumerate() {
            texindex.entry(key(&t.name)).or_insert(i);
        }
        let firstflat = wad.get("F_START") + 1;
        let numflats = wad.get("F_END") - firstflat;
        Res { wad, textures, texindex, firstflat, numflats }
    }

    pub fn check_texture(&self, name: &[u8]) -> Option<i32> {
        if name.first() == Some(&b'-') {
            return Some(0);
        }
        self.texindex.get(&key(name)).map(|&i| i as i32)
    }
    pub fn texture(&self, name: &[u8]) -> i32 {
        self.check_texture(name)
            .unwrap_or_else(|| fatal(&format!("R_TextureNumForName: {} not found", String::from_utf8_lossy(&name8(name)))))
    }
    pub fn flat(&self, name: &[u8]) -> i32 {
        match self.wad.check8(name) {
            Some(i) => i as i32 - self.firstflat as i32,
            None => fatal(&format!("R_FlatNumForName: {} not found", String::from_utf8_lossy(&name8(name)))),
        }
    }
    pub fn textureheight(&self, t: i32) -> i32 {
        self.textures[t as usize].height << 16
    }
}
