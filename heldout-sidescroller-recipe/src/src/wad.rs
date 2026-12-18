//! Game files (chapter 03 §1) and pictures (§4).
#![allow(dead_code)]
use std::collections::HashMap;

pub struct Wad {
    pub names: Vec<String>,
    pub lumps: Vec<Vec<u8>>,
    pub files: Vec<String>,
    map: HashMap<String, usize>,
}

pub fn upper8(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b.iter().take(8) {
        if c == 0 { break; }
        s.push((c as char).to_ascii_uppercase());
    }
    s
}

impl Wad {
    pub fn new() -> Wad { Wad { names: vec![], lumps: vec![], files: vec![], map: HashMap::new() } }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {path}: {e}"))?;
        self.files.push(path.to_string());
        if !path.to_ascii_lowercase().ends_with("wad") {
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_ascii_uppercase().chars().take(8).collect();
            self.push(stem, data);
            return Ok(());
        }
        if data.len() < 12 { return Err(format!("{path} is too short")); }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err(format!("Wad file {path} doesn't have IWAD or PWAD id"));
        }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let off = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if id == b"PWAD" && n > 4046 { return Err("PWAD with too many lumps".into()); }
        for i in 0..n as usize {
            let e = off + i * 16;
            if e + 16 > data.len() { return Err(format!("{path}: directory beyond end of file")); }
            let fpos = i32::from_le_bytes(data[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(data[e + 4..e + 8].try_into().unwrap()) as usize;
            let name = upper8(&data[e + 8..e + 16]);
            let body = if size == 0 { vec![] } else if fpos + size <= data.len() { data[fpos..fpos + size].to_vec() } else { vec![] };
            self.push(name, body);
        }
        Ok(())
    }

    fn push(&mut self, name: String, data: Vec<u8>) {
        let i = self.names.len();
        self.map.insert(name.clone(), i);
        self.names.push(name);
        self.lumps.push(data);
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        let n: String = name.to_ascii_uppercase().chars().take(8).collect();
        self.map.get(&n).copied()
    }
    pub fn get(&self, name: &str) -> Option<&[u8]> { self.find(name).map(|i| &self.lumps[i][..]) }
    pub fn lump(&self, i: usize) -> &[u8] { &self.lumps[i] }
    pub fn must(&self, name: &str) -> &[u8] {
        match self.get(name) { Some(d) => d, None => crate::fatal(&format!("W_GetNumForName: {name} not found!")) }
    }
    /// lump numbers strictly between the two markers
    pub fn range(&self, start: &str, end: &str) -> (usize, usize) {
        let a = self.find(start).unwrap_or(0);
        let b = self.find(end).unwrap_or(a);
        (a + 1, b.max(a + 1))
    }
}

pub fn rd16(d: &[u8], o: usize) -> i32 { if o + 2 <= d.len() { i16::from_le_bytes([d[o], d[o + 1]]) as i32 } else { 0 } }
pub fn rdu16(d: &[u8], o: usize) -> i32 { if o + 2 <= d.len() { u16::from_le_bytes([d[o], d[o + 1]]) as i32 } else { 0 } }
pub fn rd32(d: &[u8], o: usize) -> i32 { if o + 4 <= d.len() { i32::from_le_bytes(d[o..o + 4].try_into().unwrap()) } else { 0 } }

/// A picture in the picture format, decoded to a dense array (-1 = transparent).
#[derive(Clone, Default)]
pub struct Pic {
    pub w: i32,
    pub h: i32,
    pub left: i32,
    pub top: i32,
    pub px: Vec<i16>,
}

impl Pic {
    pub fn parse(d: &[u8]) -> Pic {
        if d.len() < 8 { return Pic::default(); }
        let w = rd16(d, 0).max(0);
        let h = rd16(d, 2).max(0);
        let left = rd16(d, 4);
        let top = rd16(d, 6);
        let mut px = vec![-1i16; (w * h) as usize];
        for x in 0..w {
            let mut p = rd32(d, 8 + 4 * x as usize) as usize;
            let mut guard = 0;
            while p < d.len() && d[p] != 255 && guard < 256 {
                let row = d[p] as i32;
                let n = if p + 1 < d.len() { d[p + 1] as i32 } else { 0 };
                for k in 0..n {
                    let y = row + k;
                    let s = p + 3 + k as usize;
                    if y < h && s < d.len() { px[(y * w + x) as usize] = d[s] as i16; }
                }
                p += n as usize + 4;
                guard += 1;
            }
        }
        Pic { w, h, left, top, px }
    }
    #[inline]
    pub fn at(&self, x: i32, y: i32) -> i16 { self.px[(y * self.w + x) as usize] }
}
