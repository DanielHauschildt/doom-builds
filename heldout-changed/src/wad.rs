//! Game files (chapter 03 §1)
use crate::fatal;
pub struct Lump {
    pub name: [u8; 8],
    pub data: std::rc::Rc<Vec<u8>>,
    pub off: usize,
    pub len: usize,
}
#[derive(Default)]
pub struct Wad {
    pub lumps: Vec<Lump>,
    idx: std::collections::HashMap<[u8; 8], usize>,
}
pub fn norm(n: &str) -> [u8; 8] {
    normb(n.as_bytes())
}
pub fn normb(n: &[u8]) -> [u8; 8] {
    let mut r = [0u8; 8];
    for (i, &c) in n.iter().take(8).enumerate() {
        if c == 0 {
            break;
        }
        r[i] = c.to_ascii_uppercase();
    }
    r
}
pub fn i16at(b: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([b[o], b[o + 1]]) as i32
}
pub fn i32at(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
impl Wad {
    pub fn add(&mut self, path: &str) -> bool {
        let path = path.trim_start_matches('~');
        let Ok(b) = std::fs::read(path) else {
            eprintln!(" couldn't open {path}");
            return false;
        };
        let b = std::rc::Rc::new(b);
        if !path.to_ascii_lowercase().ends_with("wad") {
            let base = std::path::Path::new(path).file_name().unwrap().to_string_lossy().to_string();
            let base = base.split('.').next().unwrap().to_string();
            let len = b.len();
            self.lumps.push(Lump { name: norm(&base), data: b, off: 0, len });
            self.idx.insert(norm(&base), self.lumps.len() - 1);
            return true;
        }
        if b.len() < 12 || (&b[..4] != b"IWAD" && &b[..4] != b"PWAD") {
            fatal(&format!("Wad file {path} doesn't have IWAD or PWAD id"));
        }
        let n = i32at(&b, 4);
        let o = i32at(&b, 8);
        if &b[..4] == b"PWAD" && n > 4046 {
            fatal("PWAD has more than 4046 lumps");
        }
        for i in 0..n.max(0) as usize {
            let e = o as usize + i * 16;
            if e + 16 > b.len() {
                fatal("directory beyond end of file");
            }
            self.lumps.push(Lump {
                name: normb(&b[e + 8..e + 16]),
                data: b.clone(),
                off: i32at(&b, e) as usize,
                len: i32at(&b, e + 4).max(0) as usize,
            });
            self.idx.insert(normb(&b[e + 8..e + 16]), self.lumps.len() - 1);
        }
        true
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        self.check8(&norm(name))
    }
    pub fn check8(&self, n: &[u8; 8]) -> Option<usize> {
        self.idx.get(n).copied()
    }
    pub fn num(&self, name: &str) -> usize {
        self.check(name).unwrap_or_else(|| fatal(&format!("W_GetNumForName: {name} not found!")))
    }
    pub fn data(&self, n: usize) -> &[u8] {
        if n >= self.lumps.len() {
            fatal(&format!("lump {n} >= numlumps"));
        }
        let l = &self.lumps[n];
        if l.off + l.len > l.data.len() {
            fatal(&format!("lump {n} beyond the end of its file"));
        }
        &l.data[l.off..l.off + l.len]
    }
    pub fn get(&self, name: &str) -> &[u8] {
        self.data(self.num(name))
    }
}
