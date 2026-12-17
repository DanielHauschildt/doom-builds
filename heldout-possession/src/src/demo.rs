//! Recording format (chapter 12 §1–§3, ch16 §16.5.18).
use crate::game::*;
use crate::wad::{fatal, Wad};

#[derive(Clone, Debug, Default)]
pub struct DemoHeader {
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub deathmatch: i32,
    pub respawn: bool,
    pub fast: bool,
    pub nomonsters: bool,
    pub consoleplayer: usize,
    pub playeringame: [bool; MAXPLAYERS],
}

pub fn version_byte(v: GameVersion) -> u8 {
    match v {
        GameVersion::V1_666 => 106,
        GameVersion::V1_7 => 107,
        GameVersion::V1_8 => 108,
        _ => 109,
    }
}

/// `-playdemo name`: the file name(.lmp) if it exists, else a lump.
pub fn load_demo_data(wad: &Wad, name: &str) -> Vec<u8> {
    let fname = if name.to_ascii_lowercase().ends_with(".lmp") { name.to_string() } else { format!("{name}.lmp") };
    if let Ok(d) = std::fs::read(&fname) {
        return d;
    }
    if let Ok(d) = std::fs::read(name) {
        return d;
    }
    match wad.check_num(name) {
        Some(i) => wad.lump(i).to_vec(),
        None => fatal(&format!("W_GetNumForName: {name} not found!")),
    }
}

pub struct DemoPlay {
    pub data: Vec<u8>,
    pub pos: usize,
    pub header: DemoHeader,
}

impl DemoPlay {
    pub fn new(data: Vec<u8>, version: GameVersion) -> DemoPlay {
        if data.is_empty() {
            fatal("empty demo");
        }
        let first = data[0];
        let mut h = DemoHeader::default();
        let pos;
        if first <= 4 {
            if version != GameVersion::V1_2 {
                fatal(&format!(
                    "Demo is from a different game version! (read {}, should be {})",
                    first,
                    version_byte(version)
                ));
            }
            h.skill = data[0] as i32;
            h.episode = data[1] as i32;
            h.map = data[2] as i32;
            for i in 0..4 {
                h.playeringame[i] = data[3 + i] != 0;
            }
            pos = 7;
        } else {
            let want = version_byte(version);
            if first != want || version == GameVersion::V1_2 && first != 109 {
                fatal(&format!("Demo is from a different game version! (read {first}, should be {want})"));
            }
            if data.len() < 13 {
                fatal("demo too short");
            }
            h.skill = data[1] as i32;
            h.episode = data[2] as i32;
            h.map = data[3] as i32;
            h.deathmatch = data[4] as i32;
            h.respawn = data[5] != 0;
            h.fast = data[6] != 0;
            h.nomonsters = data[7] != 0;
            h.consoleplayer = (data[8] & 3) as usize;
            for i in 0..4 {
                h.playeringame[i] = data[9 + i] != 0;
            }
            pos = 13;
        }
        DemoPlay { data, pos, header: h }
    }

    /// Next command (forward, side, turn high byte, buttons), or None at the end marker.
    pub fn read(&mut self) -> Option<(i8, i8, i8, u8)> {
        if self.pos >= self.data.len() || self.data[self.pos] == 0x80 {
            return None;
        }
        let g = |i: usize| -> u8 { self.data.get(i).copied().unwrap_or(0) };
        let c = (g(self.pos) as i8, g(self.pos + 1) as i8, g(self.pos + 2) as i8, g(self.pos + 3));
        self.pos += 4;
        Some(c)
    }
}

pub struct DemoRec {
    pub path: String,
    pub buf: Vec<u8>,
    pub maxsize: usize,
}

impl DemoRec {
    pub fn new(path: String, maxsize: usize) -> DemoRec {
        DemoRec { path, buf: Vec::new(), maxsize }
    }
    pub fn write_header(&mut self, w: &World, version: GameVersion) {
        let o = &w.opts;
        if version == GameVersion::V1_2 {
            self.buf.extend_from_slice(&[o.skill as u8, o.episode as u8, o.map as u8]);
        } else {
            self.buf.extend_from_slice(&[
                version_byte(version),
                o.skill as u8,
                o.episode as u8,
                o.map as u8,
                o.deathmatch as u8,
                o.respawnparm as u8,
                o.fastparm as u8,
                o.nomonsters as u8,
                o.consoleplayer as u8,
            ]);
        }
        for i in 0..4 {
            self.buf.push(w.playeringame[i] as u8);
        }
    }
    /// Room for one more command (ch12 §2: less than 16 bytes before the end ends recording).
    pub fn room(&self) -> bool {
        self.buf.len() + 16 <= self.maxsize
    }
    pub fn write_cmd(&mut self, cmd: &TicCmd) {
        self.buf.push(cmd.forwardmove as u8);
        self.buf.push(cmd.sidemove as u8);
        self.buf.push(((cmd.angleturn as i32 + 128) >> 8) as u8);
        self.buf.push(cmd.buttons);
    }
    pub fn finish(&self) {
        let mut b = self.buf.clone();
        b.push(0x80);
        if let Err(e) = std::fs::write(&self.path, &b) {
            eprintln!("couldn't write {}: {e}", self.path);
        }
    }
}
