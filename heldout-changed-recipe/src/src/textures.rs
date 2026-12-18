// Texture definitions from PNAMES / TEXTURE1 / TEXTURE2 (chapter 03 §4.2).
use crate::wad::*;

#[derive(Clone)]
pub struct TexPatch { pub originx: i32, pub originy: i32, pub patch: Option<usize> /* lump */ }

#[derive(Clone)]
pub struct TextureDef {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<TexPatch>,
}

pub fn load_texture_defs(wad: &Wad) -> Vec<TextureDef> {
    let pnames = wad.lump_by_name("PNAMES");
    let nummappatches = rd_i32(pnames, 0).max(0) as usize;
    let mut patchlookup: Vec<Option<usize>> = Vec::with_capacity(nummappatches);
    for i in 0..nummappatches {
        let o = 4 + i * 8;
        if o + 8 > pnames.len() {
            patchlookup.push(None);
            continue;
        }
        let n = name_from_bytes(&pnames[o..o + 8]);
        patchlookup.push(wad.check_num8(&n));
    }
    let mut defs = Vec::new();
    for lname in ["TEXTURE1", "TEXTURE2"] {
        let Some(li) = wad.check_num(lname) else { continue };
        let data = wad.lump(li);
        let num = rd_i32(data, 0).max(0) as usize;
        for i in 0..num {
            let off = rd_i32(data, 4 + i * 4);
            if off < 0 || off as usize > data.len() {
                crate::fatal("R_InitTextures: bad texture directory");
            }
            let o = off as usize;
            let name = name_from_bytes(&data[o..o + 8]);
            let width = rd_i16(data, o + 12);
            let height = rd_i16(data, o + 14);
            let pcount = rd_i16(data, o + 20).max(0) as usize;
            let mut patches = Vec::with_capacity(pcount);
            for p in 0..pcount {
                let po = o + 22 + p * 10;
                let originx = rd_i16(data, po);
                let originy = rd_i16(data, po + 2);
                let pi = rd_i16(data, po + 4);
                let patch = if pi >= 0 && (pi as usize) < patchlookup.len() { patchlookup[pi as usize] } else { None };
                if patch.is_none() {
                    crate::fatal(&format!("R_InitTextures: Missing patch in texture {}", name_str(&name)));
                }
                patches.push(TexPatch { originx, originy, patch });
            }
            defs.push(TextureDef { name, width, height, patches });
        }
    }
    defs
}

/// First texture with the name (case-insensitive, 8 letters). "-" is 0.
pub fn texture_num(defs: &[TextureDef], name: &[u8]) -> Option<i32> {
    if !name.is_empty() && name[0] == b'-' {
        return Some(0);
    }
    let n = name_from_bytes(name);
    for (i, d) in defs.iter().enumerate() {
        if d.name == n {
            return Some(i as i32);
        }
    }
    None
}
