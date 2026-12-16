//! Chapter 03 §4: numbers of textures, flats and sprites (what the game rules need), without any drawing.
use crate::tables::*;
use crate::wad::*;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
pub struct PatchRef {
    pub x: i32,
    pub y: i32,
    /// lump number of the patch, or −1 if it is missing
    pub lump: i32,
}
#[derive(Clone, Debug)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub patches: Vec<PatchRef>,
}
#[derive(Clone, Copy, Debug)]
pub struct SprFrame {
    pub rotate: bool,
    pub lump: [i32; 8],
    pub flip: [bool; 8],
}
#[derive(Default)]
pub struct Res {
    pub textures: Vec<Texture>,
    texnum: HashMap<[u8; 8], i32>,
    pub first_flat: i32,
    pub num_flats: i32,
    pub sky_flat: i32,
    pub sprites: Vec<Vec<SprFrame>>,
    /// (is a wall texture, first, count)
    pub anims: Vec<(bool, i32, i32)>,
    /// pairs: off, on, off, on …
    pub switches: Vec<i32>,
}
impl Res {
    pub fn load(wad: &Wad, switch_game: i32) -> Res {
        let mut r = Res::default();
        let pn = wad.lump("PNAMES");
        let n = i32le(pn, 0) as usize;
        let patches: Vec<i32> =
            (0..n).map(|i| wad.find8(&pn[4 + i * 8..12 + i * 8]).map_or(-1, |l| l as i32)).collect();
        for t in ["TEXTURE1", "TEXTURE2"] {
            let Some(l) = wad.find(t) else {
                if t == "TEXTURE1" {
                    crate::fatal("TEXTURE1 not found")
                }
                continue;
            };
            let d = wad.data(l);
            for i in 0..i32le(d, 0) as usize {
                let o = i32le(d, 4 + i * 4) as usize;
                if o > d.len() {
                    crate::fatal(format!("bad texture directory in {t}"));
                }
                let name = name8(&d[o..o + 8]);
                let cnt = i16le(d, o + 20) as usize;
                let mut ps = Vec::new();
                for p in 0..cnt {
                    let q = o + 22 + p * 10;
                    let pi = i16le(d, q + 4) as usize;
                    let lump = patches.get(pi).copied().unwrap_or(-1);
                    if lump < 0 {
                        crate::fatal(format!("missing patch in texture {}", String::from_utf8_lossy(&name)));
                    }
                    ps.push(PatchRef { x: i16le(d, q) as i32, y: i16le(d, q + 2) as i32, lump });
                }
                let num = r.textures.len() as i32;
                r.texnum.entry(name).or_insert(num);
                r.textures.push(Texture {
                    name,
                    width: i16le(d, o + 12) as i32,
                    height: i16le(d, o + 14) as i32,
                    patches: ps,
                });
            }
        }
        r.first_flat = wad.get("F_START") as i32 + 1;
        r.num_flats = wad.get("F_END") as i32 - r.first_flat;
        r.sky_flat = r.flat(wad, b"F_SKY1");
        r.load_sprites(wad);
        for &(tex, a, b) in ANIMS.iter() {
            let (f, l) = if tex {
                let Some(f) = r.find_texture(a.as_bytes()) else { continue };
                (f, r.texture(b.as_bytes()))
            } else {
                if wad.find(a).is_none() {
                    continue;
                }
                (r.flat(wad, a.as_bytes()), r.flat(wad, b.as_bytes()))
            };
            if l - f + 1 < 2 {
                crate::fatal(format!("bad cycle from {a} to {b}"));
            }
            r.anims.push((tex, f, l - f + 1));
        }
        for &(a, b, g) in SWITCHES.iter() {
            if g <= switch_game {
                let x = [r.texture(a.as_bytes()), r.texture(b.as_bytes())];
                r.switches.extend(x);
            }
        }
        r
    }
    pub fn find_texture(&self, name: &[u8]) -> Option<i32> {
        if name.first() == Some(&b'-') {
            return Some(0);
        }
        self.texnum.get(&name8(name)).copied()
    }
    pub fn texture(&self, name: &[u8]) -> i32 {
        self.find_texture(name)
            .unwrap_or_else(|| crate::fatal(format!("texture {} not found", String::from_utf8_lossy(name))))
    }
    pub fn flat(&self, wad: &Wad, name: &[u8]) -> i32 {
        match wad.find8(name) {
            Some(l) => l as i32 - self.first_flat,
            None => crate::fatal(format!("flat {} not found", String::from_utf8_lossy(name))),
        }
    }
    fn load_sprites(&mut self, wad: &Wad) {
        let (s, e) = (wad.get("S_START") + 1, wad.get("S_END"));
        let mut by: HashMap<[u8; 4], Vec<usize>> = HashMap::new();
        for i in s..e {
            let n = &wad.lumps[i].name;
            by.entry([n[0], n[1], n[2], n[3]]).or_default().push(i);
        }
        for sp in SPRITES.iter() {
            let k: [u8; 4] = sp.as_bytes().try_into().unwrap();
            // per picture: kind (0 none, 1 all directions, 2 eight views)
            let mut fr: Vec<(i32, SprFrame)> = Vec::new();
            let mut install = |lump: usize, f: u8, rot: u8, flip: bool| {
                let f = f.wrapping_sub(b'A') as usize;
                let rot = rot.wrapping_sub(b'0') as usize;
                if f >= 29 || rot > 8 {
                    crate::fatal(format!("bad sprite lump {}", wad.name(lump)));
                }
                while fr.len() <= f {
                    fr.push((0, SprFrame { rotate: false, lump: [-1; 8], flip: [false; 8] }));
                }
                let x = &mut fr[f];
                if rot == 0 {
                    if x.0 != 0 {
                        crate::fatal(format!("sprite {sp}: picture with several views for all directions"));
                    }
                    x.0 = 1;
                    x.1.lump = [lump as i32; 8];
                    x.1.flip = [flip; 8];
                } else {
                    if x.0 == 1 || x.1.lump[rot - 1] != -1 {
                        crate::fatal(format!("sprite {sp}: two lumps for one view"));
                    }
                    x.0 = 2;
                    x.1.rotate = true;
                    x.1.lump[rot - 1] = lump as i32;
                    x.1.flip[rot - 1] = flip;
                }
            };
            for &l in by.get(&k).map(|v| v.as_slice()).unwrap_or(&[]) {
                let n = wad.lumps[l].name;
                let l1 = if wad.added { wad.find8(&n).unwrap() } else { l };
                install(l1, n[4], n[5], false);
                if n[6] != 0 {
                    install(l, n[6], n[7], true);
                }
            }
            for (i, f) in fr.iter().enumerate() {
                if f.0 == 0 {
                    crate::fatal(format!("sprite {sp}: picture {i} is missing"));
                }
                if f.0 == 2 && f.1.lump.contains(&-1) {
                    crate::fatal(format!("sprite {sp}: picture {i} lacks views"));
                }
            }
            self.sprites.push(fr.into_iter().map(|f| f.1).collect());
        }
    }
}
