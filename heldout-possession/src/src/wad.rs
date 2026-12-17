//! WAD files and lumps (chapter 03 §1).
use std::path::Path;

#[derive(Clone)]
pub struct Lump {
    pub name: [u8; 8],
    pub data: std::sync::Arc<Vec<u8>>,
    pub offset: usize,
    pub len: usize,
    pub truncated: bool,
}

impl Lump {
    pub fn bytes(&self) -> &[u8] {
        if self.truncated {
            fatal(&format!("lump {} extends past end of file", name_str(&self.name)));
        }
        &self.data[self.offset..self.offset + self.len]
    }
    pub fn name(&self) -> String {
        name_str(&self.name)
    }
}

pub fn name_str(n: &[u8]) -> String {
    let end = n.iter().position(|&c| c == 0).unwrap_or(n.len()).min(8);
    String::from_utf8_lossy(&n[..end]).to_string()
}

/// Upper-cased 8-byte key, zero-terminated.
pub fn name_key(s: &[u8]) -> [u8; 8] {
    let mut k = [0u8; 8];
    for i in 0..8.min(s.len()) {
        if s[i] == 0 {
            break;
        }
        k[i] = s[i].to_ascii_uppercase();
    }
    k
}

pub fn fatal(msg: &str) -> ! {
    eprintln!("Error: {msg}");
    crate::on_fatal();
    std::process::exit(1);
}

#[derive(Clone, Default)]
pub struct Wad {
    pub lumps: Vec<Lump>,
    /// file name (without folders) of the IWAD
    pub iwad_name: String,
    /// lump index of the first lump of each file
    pub file_starts: Vec<usize>,
}

impl Wad {
    pub fn add_file(&mut self, path: &str) -> bool {
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!("couldn't open {path}");
                return false;
            }
        };
        self.file_starts.push(self.lumps.len());
        let is_wad = path.to_ascii_lowercase().ends_with("wad");
        if !is_wad {
            let base = Path::new(path).file_name().unwrap().to_string_lossy().to_string();
            let stem: String = base.split('.').next().unwrap_or("").to_ascii_uppercase();
            let len = data.len();
            self.lumps.push(Lump {
                name: name_key(stem.as_bytes()),
                data: std::sync::Arc::new(data),
                offset: 0,
                len,
                truncated: false,
            });
            return true;
        }
        if data.len() < 12 {
            fatal(&format!("{path} is not a WAD file"));
        }
        let ident = &data[0..4];
        let is_iwad = ident == b"IWAD";
        if !is_iwad && ident != b"PWAD" {
            fatal(&format!("Wad file {path} doesn't have IWAD or PWAD id"));
        }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let dir = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if !is_iwad && n > 4046 {
            fatal("PWAD with too many lumps");
        }
        let arc = std::sync::Arc::new(data);
        for i in 0..n.max(0) as usize {
            let e = dir + i * 16;
            let off = i32::from_le_bytes(arc[e..e + 4].try_into().unwrap()) as usize;
            let len = i32::from_le_bytes(arc[e + 4..e + 8].try_into().unwrap()) as usize;
            let mut name = [0u8; 8];
            name.copy_from_slice(&arc[e + 8..e + 16]);
            let truncated = off.saturating_add(len) > arc.len();
            self.lumps.push(Lump { name: name_key(&name), data: arc.clone(), offset: off, len, truncated });
        }
        true
    }

    /// Last lump with this name.
    pub fn check_num(&self, name: &str) -> Option<usize> {
        let k = name_key(name.as_bytes());
        (0..self.lumps.len()).rev().find(|&i| self.lumps[i].name == k)
    }
    pub fn get_num(&self, name: &str) -> usize {
        self.check_num(name).unwrap_or_else(|| fatal(&format!("W_GetNumForName: {name} not found!")))
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        self.lumps[i].bytes()
    }
    pub fn lump_by_name(&self, name: &str) -> &[u8] {
        self.lump(self.get_num(name))
    }
    pub fn has(&self, name: &str) -> bool {
        self.check_num(name).is_some()
    }
}

#[inline]
pub fn rd_i16(b: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([b[o], b[o + 1]])
}
#[inline]
pub fn rd_u16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
#[inline]
pub fn rd_i32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
