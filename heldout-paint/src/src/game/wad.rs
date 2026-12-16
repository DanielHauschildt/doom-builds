//! Game files (chapter 03 §1).
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct Lump {
    pub name: String,
    file: usize,
    pos: usize,
    len: usize,
}

#[derive(Clone, Default)]
pub struct Wad {
    files: Vec<Arc<Vec<u8>>>,
    pub lumps: Vec<Lump>,
    index: HashMap<String, usize>,
    /// number of lumps in the IWAD
    pub iwad_lumps: usize,
    pub iwad_name: String,
    pub has_pwad: bool,
}

pub fn lump_name(b: &[u8]) -> String {
    b.iter().take(8).take_while(|&&c| c != 0).map(|&c| (c as char).to_ascii_uppercase()).collect()
}

fn i32le(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl Wad {
    /// Adds a file. Its name decides whether it is a WAD or a single lump.
    pub fn add(&mut self, name: &str, data: Vec<u8>) -> Result<(), String> {
        let first = self.files.is_empty();
        let f = self.files.len();
        let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
        if base.to_ascii_lowercase().ends_with("wad") {
            if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") {
                return Err(format!("Wad file {name} doesn't have IWAD or PWAD id"));
            }
            let n = i32le(&data, 4).max(0) as usize;
            let dir = i32le(&data, 8).max(0) as usize;
            if &data[0..4] == b"PWAD" && n > 4046 {
                return Err(format!("Error: Vanilla limit for lumps in a WAD is 4046, PWAD {name} has {n}"));
            }
            if dir + n * 16 > data.len() {
                return Err(format!("Wad file {name} is cut off"));
            }
            for i in 0..n {
                let e = &data[dir + i * 16..dir + i * 16 + 16];
                self.lumps.push(Lump {
                    name: lump_name(&e[8..16]),
                    file: f,
                    pos: i32le(e, 0).max(0) as usize,
                    len: i32le(e, 4).max(0) as usize,
                });
            }
        } else {
            let n: String = base.split('.').next().unwrap().chars().take(8).collect();
            self.lumps.push(Lump { name: n.to_ascii_uppercase(), file: f, pos: 0, len: data.len() });
        }
        self.files.push(Arc::new(data));
        if first {
            self.iwad_lumps = self.lumps.len();
            self.iwad_name = base.to_ascii_lowercase();
        } else {
            self.has_pwad = true;
        }
        for (i, l) in self.lumps.iter().enumerate() {
            self.index.insert(l.name.clone(), i);
        }
        Ok(())
    }

    /// The last lump with this name.
    pub fn find(&self, name: &str) -> Option<usize> {
        let n: String = name.chars().take(8).map(|c| c.to_ascii_uppercase()).collect();
        self.index.get(&n).copied()
    }
    pub fn data(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        let f = &self.files[l.file];
        if l.pos + l.len > f.len() { fatal(&format!("W_ReadLump: lump {} is cut off", l.name)) }
        &f[l.pos..l.pos + l.len]
    }
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.find(name).map(|i| self.data(i))
    }
    pub fn must(&self, name: &str) -> &[u8] {
        match self.get(name) {
            Some(d) => d,
            None => fatal(&format!("W_GetNumForName: {name} not found!")),
        }
    }
}

/// A fatal error: the program ends with this message and a status other than 0. The outer program may catch it
/// to write a recording that is being made.
pub struct Fatal(pub String);
pub fn fatal(msg: &str) -> ! {
    std::panic::panic_any(Fatal(msg.to_string()))
}
