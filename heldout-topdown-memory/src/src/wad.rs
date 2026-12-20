//! Reading the IWAD: the lump directory and the formats of pictures and flats.

use std::collections::HashMap;

pub struct Lump {
    pub name: String,
    pub data: Vec<u8>,
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    index: HashMap<String, usize>,
}

pub fn lump_name(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b.iter().take(8) {
        if c == 0 {
            break;
        }
        s.push((c as char).to_ascii_uppercase());
    }
    s
}

impl Wad {
    pub fn load(path: &str) -> Result<Wad, String> {
        let f = std::fs::read(path).map_err(|e| format!("can't read {}: {}", path, e))?;
        Self::from_bytes(f)
    }

    pub fn from_bytes(f: Vec<u8>) -> Result<Wad, String> {
        if f.len() < 12 || (&f[0..4] != b"IWAD" && &f[0..4] != b"PWAD") {
            return Err("not a WAD file".into());
        }
        let n = i32::from_le_bytes(f[4..8].try_into().unwrap()) as usize;
        let off = i32::from_le_bytes(f[8..12].try_into().unwrap()) as usize;
        let mut lumps = Vec::with_capacity(n);
        let mut index = HashMap::new();
        for i in 0..n {
            let e = off + 16 * i;
            let pos = i32::from_le_bytes(f[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(f[e + 4..e + 8].try_into().unwrap()) as usize;
            let name = lump_name(&f[e + 8..e + 16]);
            let data = if size > 0 && pos + size <= f.len() { f[pos..pos + size].to_vec() } else { Vec::new() };
            index.insert(name.clone(), i); // the last one wins
            lumps.push(Lump { name, data });
        }
        Ok(Wad { lumps, index })
    }

    pub fn num(&self, name: &str) -> Option<usize> {
        self.index.get(&name.to_ascii_uppercase()).copied()
    }

    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.num(name).map(|i| &self.lumps[i].data[..])
    }

    /// Lumps between two markers, e.g. F_START / F_END (also FF_START etc.).
    pub fn range(&self, start: &str, end: &str) -> Vec<usize> {
        let mut out = Vec::new();
        let mut inside = false;
        for (i, l) in self.lumps.iter().enumerate() {
            let n = l.name.as_str();
            if n == start || (start.len() == 7 && n.len() == 8 && n[1..] == *start && n.starts_with(&start[..1])) {
                inside = true;
                continue;
            }
            if n == end || (n.len() == 6 && n[1..] == end[..] && n.starts_with(&end[..1])) {
                inside = false;
                continue;
            }
            if inside && !l.data.is_empty() {
                out.push(i);
            }
        }
        out
    }
}

/// A picture in the patch format (column posts).
#[derive(Clone, Default)]
pub struct Patch {
    pub width: i32,
    pub height: i32,
    pub leftoffset: i32,
    pub topoffset: i32,
    /// For each column the posts: (top row, pixels)
    pub columns: Vec<Vec<(i32, Vec<u8>)>>,
}

impl Patch {
    pub fn parse(d: &[u8]) -> Patch {
        if d.len() < 8 {
            return Patch::default();
        }
        let w = i16::from_le_bytes([d[0], d[1]]) as i32;
        let h = i16::from_le_bytes([d[2], d[3]]) as i32;
        let lo = i16::from_le_bytes([d[4], d[5]]) as i32;
        let to = i16::from_le_bytes([d[6], d[7]]) as i32;
        let mut columns = Vec::with_capacity(w.max(0) as usize);
        for x in 0..w.max(0) as usize {
            let mut posts = Vec::new();
            let o = 8 + 4 * x;
            if o + 4 > d.len() {
                columns.push(posts);
                continue;
            }
            let mut p = u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) as usize;
            let mut last_top: i32 = -1;
            while p < d.len() && d[p] != 0xff {
                let mut top = d[p] as i32;
                // tall patch support: a top not greater than the last is relative
                if top <= last_top {
                    top += last_top;
                }
                last_top = top;
                let len = *d.get(p + 1).unwrap_or(&0) as usize;
                let start = p + 3;
                let end = (start + len).min(d.len());
                posts.push((top, d[start.min(end)..end].to_vec()));
                p += len + 4;
            }
            columns.push(posts);
        }
        Patch { width: w, height: h, leftoffset: lo, topoffset: to, columns }
    }
}
