//! Shared render data: light tables, textures, flats, sprites, paint look tables.
use crate::game::paint::{THEIRS, YOURS};
use crate::game::wad::{rd_i16, rd_i32, Wad};
use crate::game::*;
use std::sync::Arc;

/// A fully decoded picture (column-major), for views 1-3 and paint look.
pub struct Img {
    pub w: i32,
    pub h: i32,
    pub left: i32,
    pub top: i32,
    pub pix: Vec<u8>,
    pub solid: Vec<bool>,
}

impl Img {
    #[inline]
    pub fn at(&self, x: i32, y: i32) -> Option<u8> {
        if x < 0 || y < 0 || x >= self.w || y >= self.h {
            return None;
        }
        let i = (x * self.h + y) as usize;
        if self.solid[i] { Some(self.pix[i]) } else { None }
    }
}

/// How an object's pixels are recolored.
#[derive(Clone, Copy, PartialEq)]
pub enum ObjPaint {
    None,
    Blotch { share: u32, sx: i32, sy: i32 },
    Full(u8),
}

pub struct RData {
    pub wad: Arc<Wad>,
    pub colormaps: Vec<u8>,
    pub palette: Vec<u8>,
    pub lum: [i32; 256],
    pub trans: [[u8; 256]; 4],
    /// global paint ramp by lightness, [side][color]
    pub ramp: [[u8; 256]; 3],
    flat_ramps: Vec<Option<Box<[[u8; 256]; 3]>>>,
    /// per texture: composite buffer with the tail pattern of chapter 09 §7
    pub comp_ext: Vec<Vec<u8>>,
    dec_tex: Vec<Option<Box<Img>>>,
    spr: Vec<Option<Box<Img>>>,
    /// floor noise 256x256: dx, dy (units), wet
    pub noise: Vec<(i8, i8, u8)>,
    /// blotch ranks 64x64, uniform 0..4095
    pub blotch: Vec<u16>,
    pub flags: Vec<Img>,
    pub white: u8,
    pub c_lgrey: u8,
    pub c_mgrey: u8,
    pub c_dgrey: u8,
    pub c_brown: u8,
    pub c_blue: u8,
    pub c_yellow: u8,
    pub c_red: u8,
    pub c_darkred: u8,
    pub c_footgrey: u8,
}

fn lcg(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s >> 8
}

impl RData {
    pub fn new(game: &Game) -> RData {
        let wad = game.wad.clone();
        let cm = wad.lump_by_name("COLORMAP").to_vec();
        let mut colormaps = vec![0u8; 34 * 256];
        let n = cm.len().min(colormaps.len());
        colormaps[..n].copy_from_slice(&cm[..n]);
        let pal = wad.lump_by_name("PLAYPAL")[..768].to_vec();
        let mut lum = [0i32; 256];
        for c in 0..256 {
            let (r, g, b) = (pal[c * 3] as i32, pal[c * 3 + 1] as i32, pal[c * 3 + 2] as i32);
            lum[c] = (r * 299 + g * 587 + b * 114) / 1000;
        }
        let mut trans = [[0u8; 256]; 4];
        for (t, base) in [(0usize, 0x70u8), (1, 0x60), (2, 0x40), (3, 0x20)] {
            for i in 0..256 {
                trans[t][i] = if (0x70..=0x7f).contains(&i) { base + (i as u8 & 15) } else { i as u8 };
            }
        }
        let mut ramp = [[0u8; 256]; 3];
        for c in 0..256 {
            let idx = (13 - lum[c] * 13 / 110).clamp(0, 15) as u8;
            ramp[0][c] = c as u8;
            ramp[YOURS as usize][c] = 208 + idx;
            ramp[THEIRS as usize][c] = 192 + idx;
        }
        let assets = game.assets.clone();
        let mut comp_ext = Vec::with_capacity(assets.textures.len());
        for t in &assets.textures {
            let mut v = t.composite.clone();
            let nn = (v.len() + 7) & !7;
            v.resize(nn + 24, 0);
            let w = |v: &mut Vec<u8>, o: usize, x: u32| v[o..o + 4].copy_from_slice(&x.to_le_bytes());
            w(&mut v, nn, (nn + 40) as u32);
            w(&mut v, nn + 16, 1);
            w(&mut v, nn + 20, 0x1D4A11);
            v.resize(nn + 24 + 512, 0);
            comp_ext.push(v);
        }
        let near = |r: i32, g: i32, b: i32| -> u8 {
            let mut best = 0;
            let mut bd = i32::MAX;
            for c in 0..256 {
                let d = (pal[c * 3] as i32 - r).pow(2) + (pal[c * 3 + 1] as i32 - g).pow(2) + (pal[c * 3 + 2] as i32 - b).pow(2);
                if d < bd {
                    bd = d;
                    best = c;
                }
            }
            best as u8
        };
        // floor noise: sum of sines with integer wave numbers (period 256)
        let mut seed = 12345u32;
        let mut waves = Vec::new();
        for _ in 0..10 {
            let kx = (lcg(&mut seed) % 9) as f32 + 3.0;
            let ky = (lcg(&mut seed) % 9) as f32 - 4.0;
            let ph = (lcg(&mut seed) % 1000) as f32 * 0.00628;
            let ph2 = (lcg(&mut seed) % 1000) as f32 * 0.00628;
            waves.push((kx, ky, ph, ph2));
        }
        let mut noise = vec![(0i8, 0i8, 0u8); 65536];
        let tau = std::f32::consts::TAU / 256.0;
        for y in 0..256 {
            for x in 0..256 {
                let (mut a, mut b) = (0.0f32, 0.0f32);
                for (i, &(kx, ky, ph, ph2)) in waves.iter().enumerate() {
                    let amp = if i < 4 { 1.0 } else { 0.5 };
                    let (k1, k2) = if i % 2 == 0 { (kx, ky) } else { (ky, kx) };
                    a += amp * ((k1 * x as f32 + k2 * y as f32) * tau * (1.0 + (i / 4) as f32) + ph).sin();
                    b += amp * ((k2 * x as f32 - k1 * y as f32) * tau * (1.0 + (i / 4) as f32) + ph2).sin();
                }
                noise[y * 256 + x] = ((a * 2.2).clamp(-6.0, 6.0).round() as i8, (b * 2.2).clamp(-6.0, 6.0).round() as i8, 0);
            }
        }
        // wet spots: a few small discs
        for cy in 0..8 {
            for cx in 0..8 {
                if lcg(&mut seed) % 3 != 0 {
                    continue;
                }
                let px = cx * 32 + (lcg(&mut seed) % 24) as i32 + 4;
                let py = cy * 32 + (lcg(&mut seed) % 24) as i32 + 4;
                let r = 1.5 + (lcg(&mut seed) % 20) as f32 * 0.1;
                for dy in -4..=4 {
                    for dx in -4..=4 {
                        if ((dx * dx + dy * dy) as f32) <= r * r {
                            let i = (((py + dy) & 255) * 256 + ((px + dx) & 255)) as usize;
                            noise[i].2 = if ((dx * dx + dy * dy) as f32) <= r * r * 0.3 { 2 } else { 1 };
                        }
                    }
                }
            }
        }
        // blotch: smooth value noise 64x64, rank-equalized
        let mut grid = [[0f32; 8]; 8];
        let mut grid2 = [[0f32; 16]; 16];
        for r in grid.iter_mut() {
            for v in r.iter_mut() {
                *v = (lcg(&mut seed) % 1000) as f32;
            }
        }
        for r in grid2.iter_mut() {
            for v in r.iter_mut() {
                *v = (lcg(&mut seed) % 1000) as f32;
            }
        }
        let interp = |g: &dyn Fn(usize, usize) -> f32, n: usize, x: f32, y: f32| -> f32 {
            let (x0, y0) = (x.floor() as usize, y.floor() as usize);
            let (fx, fy) = (x - x0 as f32, y - y0 as f32);
            let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
            let a = g(x0 % n, y0 % n) * (1.0 - fx) + g((x0 + 1) % n, y0 % n) * fx;
            let b = g(x0 % n, (y0 + 1) % n) * (1.0 - fx) + g((x0 + 1) % n, (y0 + 1) % n) * fx;
            a * (1.0 - fy) + b * fy
        };
        let mut vals: Vec<(f32, usize)> = Vec::with_capacity(4096);
        for y in 0..64 {
            for x in 0..64 {
                let v = interp(&|a, b| grid[b][a], 8, x as f32 / 8.0, y as f32 / 8.0) + 0.4 * interp(&|a, b| grid2[b][a], 16, x as f32 / 4.0, y as f32 / 4.0);
                vals.push((v, y * 64 + x));
            }
        }
        vals.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let mut blotch = vec![0u16; 4096];
        for (rank, &(_, i)) in vals.iter().enumerate() {
            blotch[i] = rank as u16;
        }
        let white = near(255, 255, 255);
        let grey = near(200, 200, 200);
        let stick = near(120, 80, 40);
        // flag pictures: 8 phases, 16 wide, 24 high; stick at columns 0-1, cloth 14 wide
        let mut flags = Vec::new();
        for ph in 0..8 {
            let (w, h) = (16, 22);
            let mut img = Img { w, h, left: 1, top: h, pix: vec![0; (w * h) as usize], solid: vec![false; (w * h) as usize] };
            for y in 0..h {
                for x in 0..2 {
                    let i = (x * h + y) as usize;
                    img.pix[i] = stick;
                    img.solid[i] = true;
                }
            }
            for x in 2..16 {
                let t = ph as f32 * std::f32::consts::TAU / 8.0 - (x - 2) as f32 * 0.55;
                let off = (t.sin() * 1.6 * ((x - 1) as f32 / 14.0)).round() as i32;
                let shade = if t.cos() > 0.3 { grey } else { white };
                for y in 0..10 {
                    let yy = y + off + 1;
                    if (0..h).contains(&yy) {
                        let i = (x * h + yy) as usize;
                        img.pix[i] = shade;
                        img.solid[i] = true;
                    }
                }
            }
            flags.push(img);
        }
        RData {
            colormaps,
            lum,
            trans,
            ramp,
            flat_ramps: vec![None; assets.numflats.max(1)],
            comp_ext,
            dec_tex: (0..assets.textures.len()).map(|_| None).collect(),
            spr: (0..assets.numspritelumps).map(|_| None).collect(),
            noise,
            blotch,
            flags,
            white,
            c_lgrey: near(190, 190, 190),
            c_mgrey: near(128, 128, 128),
            c_dgrey: near(80, 80, 80),
            c_brown: near(150, 100, 50),
            c_blue: near(40, 40, 255),
            c_yellow: near(255, 255, 0),
            c_red: near(255, 0, 0),
            c_darkred: near(130, 0, 0),
            c_footgrey: near(60, 60, 60),
            palette: pal,
            wad,
        }
    }

    #[inline]
    pub fn cmap(&self, light: usize) -> &[u8] {
        &self.colormaps[light * 256..light * 256 + 256]
    }

    pub fn flat<'a>(&self, wad: &'a Wad, assets: &crate::game::assets::Assets, flat: i32) -> &'a [u8] {
        let l = assets.firstflat as i32 + flat;
        if flat < 0 || l as usize >= wad.lumps.len() {
            return &[0u8; 4096];
        }
        let b = wad.lump(l as usize);
        if b.len() < 4096 { &[0u8; 4096] } else { b }
    }

    /// Paint ramp for a flat: [side][color]
    pub fn flat_ramp(&mut self, wad: &Wad, assets: &crate::game::assets::Assets, flat: i32) -> &[[u8; 256]; 3] {
        let fi = (flat.max(0) as usize).min(self.flat_ramps.len() - 1);
        if self.flat_ramps[fi].is_none() {
            let b = self.flat(wad, assets, flat);
            let (mut mn, mut mx) = (255, 0);
            for &c in b.iter().take(4096) {
                mn = mn.min(self.lum[c as usize]);
                mx = mx.max(self.lum[c as usize]);
            }
            let mid = (mn + mx) / 2;
            let half = ((mx - mn) / 2).max(10);
            let mut r = Box::new([[0u8; 256]; 3]);
            for c in 0..256 {
                let idx = (6 + (mid - self.lum[c]) * 5 / half).clamp(1, 14) as u8;
                r[0][c] = c as u8;
                r[1][c] = 208 + idx;
                r[2][c] = 192 + idx;
            }
            self.flat_ramps[fi] = Some(r);
        }
        self.flat_ramps[fi].as_ref().unwrap()
    }

    /// Decoded texture (for views 1-3): repeat by own height.
    pub fn tex(&self, t: usize) -> &Img {
        self.dec_tex[t].as_ref().unwrap()
    }
    pub fn spr_img(&self, l: usize) -> &Img {
        self.spr[l].as_ref().unwrap()
    }

    pub fn dec_tex(&mut self, assets: &crate::game::assets::Assets, t: usize) -> &Img {
        if self.dec_tex[t].is_none() {
            let tex = &assets.textures[t];
            let (w, h) = (tex.width.max(1), tex.height.max(1));
            let mut img = Img { w, h, left: 0, top: 0, pix: vec![0; (w * h) as usize], solid: vec![false; (w * h) as usize] };
            for p in &tex.patches {
                let Some(l) = p.lump else { continue };
                let pd = self.wad.lump(l);
                if pd.len() < 8 {
                    continue;
                }
                let pw = rd_i16(pd, 0) as i32;
                for c in 0..pw {
                    let x = p.originx + c;
                    if x < 0 || x >= w {
                        continue;
                    }
                    let co = 8 + 4 * c as usize;
                    if co + 4 > pd.len() {
                        break;
                    }
                    let mut po = rd_i32(pd, co) as usize;
                    while po < pd.len() && pd[po] != 0xff {
                        let td = pd[po] as i32;
                        let len = *pd.get(po + 1).unwrap_or(&0) as i32;
                        for k in 0..len {
                            let y = p.originy + td + k;
                            if y >= 0 && y < h {
                                let i = (x * h + y) as usize;
                                img.pix[i] = *pd.get(po + 3 + k as usize).unwrap_or(&0);
                                img.solid[i] = true;
                            }
                        }
                        po += len as usize + 4;
                    }
                }
            }
            self.dec_tex[t] = Some(Box::new(img));
        }
        self.dec_tex[t].as_ref().unwrap()
    }

    /// Decoded sprite lump (index relative to the first sprite lump).
    pub fn sprite(&mut self, assets: &crate::game::assets::Assets, l: usize) -> &Img {
        if self.spr[l].is_none() {
            let pd = self.wad.lump(assets.firstspritelump + l);
            let img = decode_patch(pd);
            self.spr[l] = Some(Box::new(img));
        }
        self.spr[l].as_ref().unwrap()
    }

    /// Color of an object pixel before the light table. u, v are relative to the picture's origin.
    #[inline]
    pub fn obj_color(&self, mode: ObjPaint, c: u8, u: i32, v: i32) -> u8 {
        match mode {
            ObjPaint::None => c,
            ObjPaint::Full(s) => self.ramp[s as usize][c as usize],
            ObjPaint::Blotch { share, sx, sy } => {
                let b = self.blotch[(((v + sy) & 63) * 64 + ((u + sx) & 63)) as usize] as u32;
                if b < share { self.ramp[YOURS as usize][c as usize] } else { c }
            }
        }
    }
}

pub fn decode_patch(pd: &[u8]) -> Img {
    if pd.len() < 8 {
        return Img { w: 1, h: 1, left: 0, top: 0, pix: vec![0], solid: vec![false] };
    }
    let w = (rd_i16(pd, 0) as i32).max(1);
    let h = (rd_i16(pd, 2) as i32).max(1);
    let mut img = Img { w, h, left: rd_i16(pd, 4) as i32, top: rd_i16(pd, 6) as i32, pix: vec![0; (w * h) as usize], solid: vec![false; (w * h) as usize] };
    for x in 0..w {
        let co = 8 + 4 * x as usize;
        if co + 4 > pd.len() {
            break;
        }
        let mut po = rd_i32(pd, co) as usize;
        let mut guard = 0;
        while po < pd.len() && pd[po] != 0xff && guard < 256 {
            guard += 1;
            let td = pd[po] as i32;
            let len = *pd.get(po + 1).unwrap_or(&0) as i32;
            for k in 0..len {
                let y = td + k;
                if y < h {
                    let i = (x * h + y) as usize;
                    img.pix[i] = *pd.get(po + 3 + k as usize).unwrap_or(&0);
                    img.solid[i] = true;
                }
            }
            po += len as usize + 4;
        }
    }
    img
}

/// Gore decorations that aren't drawn (paint §7).
pub fn is_gore(ty: usize) -> bool {
    use crate::game::info::mt::*;
    matches!(ty, GREEN_COLUMN_WITH_HEART | 101..=125 | 128..=136) && ty != DEAD_LOST_SOUL && ty != SKULL_ON_A_POLE && ty != SKULLS_AND_CANDLES
}

/// Side color of an object for the paint look; also says whether to paint it.
pub fn obj_paint(game: &Game, m: &Mobj) -> ObjPaint {
    use crate::game::info::mt;
    use crate::game::mobj::MF_SURRENDERED;
    if !game.variant_on {
        return ObjPaint::None;
    }
    if m.flags & MF_SURRENDERED != 0 {
        return ObjPaint::Full(YOURS);
    }
    let owner_player = |o: Option<MobjId>| o.map(|o| game.mobjs.get(o as usize).map(|t| t.player.is_some()).unwrap_or(false));
    match m.ty {
        mt::PLASMA_SHOT | mt::BFG_SHOT | mt::BFG_HIT | mt::BULLET_PUFF => ObjPaint::Full(YOURS),
        mt::ROCKET => match owner_player(m.target) {
            Some(false) => ObjPaint::Full(THEIRS),
            _ => ObjPaint::Full(YOURS),
        },
        mt::IMP_SHOT | mt::CACODEMON_SHOT | mt::BARON_SHOT | mt::REVENANT_MISSILE | mt::MANCUBUS_SHOT | mt::ARACHNOTRON_SHOT | mt::SPAWN_CUBE | mt::ARCH_VILE_FIRE | mt::SPAWN_FIRE => ObjPaint::Full(THEIRS),
        mt::BLOOD => {
            // blood near a player's body is from a player
            for p in 0..MAXPLAYERS {
                if !game.playeringame[p] {
                    continue;
                }
                if let Some(mo) = game.players[p].mo {
                    let b = &game.mobjs[mo as usize];
                    if (b.x - m.x).abs() < b.radius + 12 * FRACUNIT && (b.y - m.y).abs() < b.radius + 12 * FRACUNIT {
                        return ObjPaint::Full(THEIRS);
                    }
                }
            }
            ObjPaint::Full(YOURS)
        }
        _ => {
            let monster = m.ty == mt::LOST_SOUL || m.flags & crate::game::info::mf::COUNTS_AS_KILL != 0;
            if monster && m.player.is_none() {
                let sh = game.mobjinfo[m.ty].spawnhealth.max(1);
                let miss = (1.0 - m.health.max(0) as f32 / sh as f32).clamp(0.0, 1.0);
                if miss <= 0.0 {
                    return ObjPaint::None;
                }
                let s = m.serial.wrapping_mul(2654435761);
                ObjPaint::Blotch { share: (miss * 4096.0) as u32, sx: (s & 63) as i32, sy: ((s >> 8) & 63) as i32 }
            } else {
                ObjPaint::None
            }
        }
    }
}

/// Paint at a floor pixel: returns the color before the light table and a light change (negative = lighter).
/// x, y in map units (integer).
#[inline]
pub fn floor_paint(rd: &RData, paint: &crate::game::paint::Paint, ramp: &[[u8; 256]; 3], x: i32, y: i32, texel: u8, divers: &[(f32, f32, f32, f32)]) -> u8 {
    let n = rd.noise[((y & 255) * 256 + (x & 255)) as usize];
    let side = paint.square((x + n.0 as i32) >> 4, (y + n.1 as i32) >> 4);
    if side == 0 {
        return texel;
    }
    let mut c = ramp[side as usize][texel as usize];
    let base = if side == YOURS { 208 } else { 192 };
    let mut lift = n.2 as i32 * 2;
    for &(dx, dy, mx, my) in divers {
        let ex = x as f32 - dx;
        let ey = y as f32 - dy;
        let d2 = ex * ex + ey * ey;
        if d2 < 256.0 {
            // bulge: lighter in the middle, a dark rim
            let d = d2.sqrt();
            lift += if d < 13.0 { ((13.0 - d) * 0.45) as i32 + 1 } else { -2 };
        } else {
            let sp = (mx * mx + my * my).sqrt();
            if sp > 1.0 && d2 < 96.0 * 96.0 {
                // wake: a V behind the diver
                let (ux, uy) = (mx / sp, my / sp);
                let back = -(ex * ux + ey * uy);
                let side_d = (ex * uy - ey * ux).abs();
                if back > 0.0 {
                    let edge = back * 0.45 + 10.0;
                    let dd = (side_d - edge).abs();
                    if dd < 2.5 && back < 40.0 + sp * 6.0 {
                        lift += 2;
                    }
                }
            }
        }
    }
    if lift != 0 {
        c = (c as i32 - lift).clamp(base, base + 15) as u8;
    }
    c
}
