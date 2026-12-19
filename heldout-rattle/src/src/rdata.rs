// Textures, flats (chapter 03 §4).
use crate::game::*;
use crate::wad::*;

fn rd16(d: &[u8], p: usize) -> i32 {
    if p + 1 >= d.len() {
        return 0;
    }
    ((d[p] as u16) | ((d[p + 1] as u16) << 8)) as i16 as i32
}
fn rd32(d: &[u8], p: usize) -> i32 {
    if p + 3 >= d.len() {
        return 0;
    }
    (d[p] as u32 | (d[p + 1] as u32) << 8 | (d[p + 2] as u32) << 16 | (d[p + 3] as u32) << 24) as i32
}

impl Game {
    pub fn init_data(&mut self) {
        // patches
        let pn = self.wad.lump_by_name("PNAMES").to_vec();
        let np = rd32(&pn, 0).max(0) as usize;
        let mut patchlookup: Vec<i32> = Vec::new();
        for i in 0..np {
            let off = 4 + i * 8;
            if off + 8 > pn.len() {
                break;
            }
            let n = upper_name(&pn[off..off + 8]);
            patchlookup.push(self.wad.check_num_for_name(&name_str(&n)));
        }
        self.textures = Vec::new();
        for lname in ["TEXTURE1", "TEXTURE2"].iter() {
            let ln = self.wad.check_num_for_name(lname);
            if ln < 0 {
                if *lname == "TEXTURE1" {
                    crate::fatal("W_GetNumForName: TEXTURE1 not found!");
                }
                continue;
            }
            let d = self.wad.lump(ln as usize).to_vec();
            let n = rd32(&d, 0).max(0) as usize;
            for i in 0..n {
                let off = rd32(&d, 4 + i * 4);
                if off < 0 || off as usize > d.len() {
                    crate::fatal("R_InitTextures: bad texture directory");
                }
                let o = off as usize;
                if o + 22 > d.len() {
                    crate::fatal("R_InitTextures: bad texture directory");
                }
                let mut name = [0u8; 8];
                name.copy_from_slice(&upper_name(&d[o..o + 8]));
                let width = rd16(&d, o + 12);
                let height = rd16(&d, o + 14);
                let pc = rd16(&d, o + 20);
                let mut patches = Vec::new();
                for k in 0..pc.max(0) as usize {
                    let po = o + 22 + k * 10;
                    let pidx = rd16(&d, po + 4);
                    let lump = if pidx >= 0 && (pidx as usize) < patchlookup.len() { patchlookup[pidx as usize] } else { -1 };
                    if lump < 0 {
                        crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                    }
                    patches.push(TexPatch { originx: rd16(&d, po), originy: rd16(&d, po + 2), patch: lump });
                }
                self.textures.push(Texture { name, width, height, patches });
            }
        }
        // flats
        let fs = self.wad.check_num_for_name("F_START");
        let fe = self.wad.check_num_for_name("F_END");
        if fs < 0 || fe < 0 {
            crate::fatal("W_GetNumForName: F_START not found!");
        }
        self.firstflat = fs + 1;
        self.numflats = fe - self.firstflat;
    }

    pub fn texture_height(&self, t: i32) -> i32 {
        if t >= 0 && (t as usize) < self.textures.len() {
            self.textures[t as usize].height << 16
        } else {
            0
        }
    }
}
