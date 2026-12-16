//! Chapter 03 §1: game files.
use std::collections::HashMap;
use std::rc::Rc;

pub struct Lump {
    pub name: [u8; 8],
    file: usize,
    pos: usize,
    len: usize,
}
#[derive(Default)]
pub struct Wad {
    files: Vec<Rc<Vec<u8>>>,
    pub lumps: Vec<Lump>,
    index: HashMap<[u8; 8], usize>,
    /// number of lumps of the IWAD, and whether further files were added
    pub iwad_lumps: usize,
    pub added: bool,
}
pub fn name8(s: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (d, &c) in n.iter_mut().zip(s.iter()) {
        if c == 0 {
            break;
        }
        *d = c.to_ascii_uppercase();
    }
    n
}
pub fn i16le(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
pub fn i32le(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
impl Wad {
    /// Adds a file. `name` decides between a WAD and a single lump.
    pub fn add(&mut self, name: &str, data: Vec<u8>) {
        let fi = self.files.len();
        if name.len() >= 3 && name[name.len() - 3..].eq_ignore_ascii_case("wad") {
            if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") {
                crate::fatal(format!("{name} is not a game file (no IWAD or PWAD mark)"));
            }
            let n = i32le(&data, 4);
            let o = i32le(&data, 8);
            if &data[0..4] == b"PWAD" && n > 4046 {
                crate::fatal(format!("{name} has more than 4046 lumps"));
            }
            if n < 0 || o < 0 || (o as usize).saturating_add(n as usize * 16) > data.len() {
                crate::fatal(format!("{name}: damaged directory"));
            }
            for i in 0..n as usize {
                let e = o as usize + i * 16;
                let l = Lump {
                    name: name8(&data[e + 8..e + 16]),
                    file: fi,
                    pos: i32le(&data, e).max(0) as usize,
                    len: i32le(&data, e + 4).max(0) as usize,
                };
                self.index.insert(l.name, self.lumps.len());
                self.lumps.push(l);
            }
        } else {
            let base = name.rsplit(['/', '\\']).next().unwrap_or(name);
            let base = base.split('.').next().unwrap_or(base);
            let l = Lump { name: name8(base.as_bytes()), file: fi, pos: 0, len: data.len() };
            self.index.insert(l.name, self.lumps.len());
            self.lumps.push(l);
        }
        if fi == 0 {
            self.iwad_lumps = self.lumps.len();
        } else {
            self.added = true;
        }
        self.files.push(Rc::new(data));
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.index.get(&name8(name.as_bytes())).copied()
    }
    pub fn find8(&self, name: &[u8]) -> Option<usize> {
        self.index.get(&name8(name)).copied()
    }
    pub fn get(&self, name: &str) -> usize {
        self.find(name).unwrap_or_else(|| crate::fatal(format!("lump {name} not found")))
    }
    pub fn len(&self, i: usize) -> usize {
        self.lumps.get(i).map_or(0, |l| l.len)
    }
    pub fn is_empty(&self) -> bool {
        self.lumps.is_empty()
    }
    pub fn data(&self, i: usize) -> &[u8] {
        let l = self.lumps.get(i).unwrap_or_else(|| crate::fatal(format!("no lump number {i}")));
        self.files[l.file].get(l.pos..l.pos + l.len).unwrap_or_else(|| {
            crate::fatal(format!("lump {} lies outside its file", String::from_utf8_lossy(&l.name)))
        })
    }
    pub fn lump(&self, name: &str) -> &[u8] {
        self.data(self.get(name))
    }
    pub fn name(&self, i: usize) -> String {
        String::from_utf8_lossy(&self.lumps[i].name).trim_end_matches('\0').to_string()
    }
}
