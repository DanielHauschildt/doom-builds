//! Views 2 (isometric) and 3 (from above), Views §4-§6, with the paint look.
use super::data::*;
use super::r0::splat_column;
use super::vis::*;
use crate::game::info::mf;
use crate::game::level::*;
use crate::game::paint::WallPart;
use crate::game::*;
use crate::video::Frame;

pub const W: i32 = 640;
pub const H: i32 = 336;
const FAR: f32 = 1.0e9;
const KNOWN_OFS: f32 = 1.0e6;

pub struct Iso {
    pub zbuf: Vec<f32>,
    pub fbase: Vec<u8>,
    pub flight: Vec<u8>,
    pub objid: Vec<u32>,
    pub view: u8,
    pub k: f32,
    pub cx: f32,
    pub cy: f32,
    pub cz: f32,
}

pub struct Ctx<'a> {
    pub game: &'a Game,
    pub vis: &'a Vis,
    pub known: &'a Known,
    pub polys: &'a [Vec<(f32, f32)>],
    pub pn: usize,
    pub allmap: bool,
    pub divers: &'a [(f32, f32, f32, f32)],
}

struct Spr {
    id: MobjId,
    lump: usize,
    flip: bool,
    col: f32,
    row: f32,
    depth: f32,
    cmap: Option<usize>,
    trans: usize,
    paint: ObjPaint,
    never_lost: bool,
    surrendered: bool,
    north: f32,
}

impl Iso {
    pub fn new() -> Iso {
        let n = (W * H) as usize;
        Iso { zbuf: vec![FAR; n], fbase: vec![0; n], flight: vec![255; n], objid: vec![u32::MAX; n], view: 2, k: 1.0, cx: 0.0, cy: 0.0, cz: 0.0 }
    }

    pub fn new_small() -> Iso {
        Iso { zbuf: Vec::new(), fbase: Vec::new(), flight: Vec::new(), objid: Vec::new(), view: 2, k: 1.0, cx: 0.0, cy: 0.0, cz: 0.0 }
    }

    #[inline]
    pub fn proj(&self, e: f32, n: f32, h: f32) -> (f32, f32) {
        if self.view == 2 {
            (320.0 + (e - n) * 0.625 * self.k, 168.0 - (e + n) * 0.3125 * self.k - h * 0.75 * self.k)
        } else {
            (320.0 + e * 0.75 * self.k, 168.0 - n * 0.75 * self.k)
        }
    }

    /// Map point at height h (relative to the center) under the pixel center (col, row).
    #[inline]
    pub fn unproj(&self, col: f32, row: f32, h: f32) -> (f32, f32) {
        if self.view == 2 {
            let u = (col - 320.0) / (0.625 * self.k);
            let v = (168.0 - row - h * 0.75 * self.k) / (0.3125 * self.k);
            ((u + v) * 0.5, (v - u) * 0.5)
        } else {
            ((col - 320.0) / (0.75 * self.k), (168.0 - row) / (0.75 * self.k))
        }
    }

    fn light(&self, c: &Ctx, sector: usize) -> usize {
        let q = ((c.game.level.sectors[sector].lightlevel >> 4) + c.game.players[c.pn].extralight).clamp(0, 15);
        (31 - 2 * q) as usize
    }

    /// 0 visible, 1 only known, 2 neither
    #[inline]
    fn state(&self, c: &Ctx, x: f32, y: f32, sector: usize) -> u8 {
        if c.vis.visible(x, y) {
            0
        } else if c.allmap || c.known.known_at(c.pn, x, y, sector) {
            1
        } else {
            2
        }
    }

    pub fn draw(&mut self, c: &Ctx, rd: &mut RData, frame: &mut Frame) {
        let fixed = c.game.players[c.pn].fixedcolormap;
        let fixed = if fixed != 0 { Some(fixed as usize) } else { None };
        self.zbuf.iter_mut().for_each(|z| *z = FAR);
        self.flight.iter_mut().for_each(|z| *z = 255);
        self.objid.iter_mut().for_each(|z| *z = u32::MAX);
        let fw = frame.w;
        let game = c.game;
        let lv = &game.level;
        let wad = rd.wad.clone();
        let assets = game.assets.clone();
        // ---- floors
        for (si, poly) in c.polys.iter().enumerate() {
            if poly.len() < 3 {
                continue;
            }
            let sec = lv.subsectors[si].sector;
            let s = &lv.sectors[sec];
            let h = s.floorheight as f32 / 65536.0 - self.cz;
            let pts: Vec<(f32, f32)> = poly.iter().map(|&(x, y)| self.proj(x - self.cx, y - self.cy, h)).collect();
            let (mut y0, mut y1) = (f32::MAX, f32::MIN);
            for p in &pts {
                y0 = y0.min(p.1);
                y1 = y1.max(p.1);
            }
            let r0 = ((y0 - 0.5).ceil() as i32).max(0);
            let r1 = ((y1 - 0.5).ceil() as i32 - 1).min(H - 1);
            if r0 > r1 {
                continue;
            }
            let (mut x0, mut x1) = (f32::MAX, f32::MIN);
            for p in &pts {
                x0 = x0.min(p.0);
                x1 = x1.max(p.0);
            }
            if x1 < 0.0 || x0 > W as f32 {
                continue;
            }
            let sky = s.floorpic == assets.skyflatnum;
            let flatnum = game.flattranslation.get(s.floorpic as usize).copied().unwrap_or(s.floorpic);
            let flat: Vec<u8> = rd.flat(&wad, &assets, flatnum)[..4096].to_vec();
            let ramp = *rd.flat_ramp(&wad, &assets, flatnum);
            let base_light = self.light(c, sec);
            for row in r0..=r1 {
                let yc = row as f32 + 0.5;
                let (mut xl, mut xr) = (f32::MAX, f32::MIN);
                for i in 0..pts.len() {
                    let a = pts[i];
                    let b = pts[(i + 1) % pts.len()];
                    if (a.1 <= yc) != (b.1 <= yc) {
                        let x = a.0 + (yc - a.1) / (b.1 - a.1) * (b.0 - a.0);
                        xl = xl.min(x);
                        xr = xr.max(x);
                    }
                }
                if xl > xr {
                    continue;
                }
                let c0 = ((xl - 0.5).ceil() as i32).max(0);
                let c1 = ((xr - 0.5).ceil() as i32 - 1).min(W - 1);
                for col in c0..=c1 {
                    let (e, n) = self.unproj(col as f32 + 0.5, yc, h);
                    let (x, y) = (e + self.cx, n + self.cy);
                    let st = self.state(c, x, y, sec);
                    if st == 2 {
                        continue;
                    }
                    let mut key = if self.view == 2 { e + n } else { 0.0 };
                    if st == 1 {
                        key += KNOWN_OFS;
                    }
                    let pi = (row * W + col) as usize;
                    if self.view == 2 && key >= self.zbuf[pi] {
                        continue;
                    }
                    self.zbuf[pi] = key;
                    let o = row as usize * fw + col as usize;
                    if sky {
                        frame.pixels[o] = 0;
                        continue;
                    }
                    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
                    let mut t = flat[(((-iy - 1) & 63) * 64 + (ix & 63)) as usize];
                    if game.variant_on {
                        t = floor_paint(rd, &game.paint, &ramp, ix, iy, t, c.divers);
                    }
                    let l = match (st, fixed) {
                        (1, Some(_)) => 31,
                        (1, None) => (base_light + 12).min(31),
                        (_, Some(f)) => f,
                        _ => base_light,
                    };
                    frame.pixels[o] = rd.colormaps[l * 256 + t as usize];
                    self.fbase[pi] = t;
                    self.flight[pi] = l as u8;
                }
            }
        }
        // ---- walls and foot lines (view 2)
        if self.view == 2 {
            self.draw_walls(c, rd, frame, fixed);
        }
        // ---- objects
        let mut sprs: Vec<Spr> = Vec::new();
        let camdir: u32 = if self.view == 2 { ANG45 } else { ANG90 };
        let body = game.players[c.pn].mo;
        for s in 0..lv.sectors.len() {
            let mut t = lv.sectors[s].thinglist;
            let mut guard = 0;
            while let Some(id) = t {
                guard += 1;
                if guard > 100000 {
                    break;
                }
                let m = &game.mobjs[id as usize];
                t = m.snext;
                if m.removed || (game.variant_on && is_gore(m.ty)) {
                    continue;
                }
                if let Some(p) = m.player {
                    if game.variant_on && game.players[p].diving && game.players[p].mo == Some(id) {
                        continue;
                    }
                }
                let (x, y) = (m.x as f32 / 65536.0, m.y as f32 / 65536.0);
                if !c.vis.visible(x, y) {
                    continue;
                }
                let Some(sd) = assets.sprites.get(m.sprite) else { continue };
                let Some(sf) = sd.frames.get((m.frame & 0x7fff) as usize) else { continue };
                let (lump, flip) = if sf.rotate {
                    let rot = (camdir.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
                    (sf.lump[rot], sf.flip[rot])
                } else {
                    (sf.lump[0], sf.flip[0])
                };
                let (e, n) = (x - self.cx, y - self.cy);
                let z = m.z as f32 / 65536.0;
                let (col, row) = if self.view == 2 {
                    self.proj(e, n, z - self.cz)
                } else {
                    let lift = ((m.z - m.floorz).max(0) as f32 / 65536.0) * 0.5 * 0.75 * self.k;
                    let (a, b) = self.proj(e, n, 0.0);
                    (a, b - lift)
                };
                let cmap = if m.flags & mf::SHADOWED != 0 {
                    None
                } else if let Some(f) = fixed {
                    Some(f)
                } else if m.frame & 0x8000 != 0 {
                    Some(0)
                } else {
                    Some(self.light(c, s))
                };
                let living = m.flags & mf::SHOOTABLE != 0 && m.health > 0;
                let never_lost = Some(id) == body || (self.view == 2 && living);
                sprs.push(Spr {
                    id,
                    lump: lump.max(0) as usize,
                    flip,
                    col,
                    row,
                    depth: e + n - (m.radius as f32 / 65536.0).min(16.0),
                    cmap,
                    trans: ((m.flags & mf::COLOR) >> 26) as usize,
                    paint: obj_paint(game, m),
                    never_lost,
                    surrendered: game.variant_on && m.flags & crate::game::mobj::MF_SURRENDERED != 0,
                    north: y,
                });
                // dark spot (view 3)
                if self.view == 3 && m.z > m.floorz {
                    let (a, b) = self.proj(e, n, 0.0);
                    let wdt = assets.spritewidth.get(lump.max(0) as usize).copied().unwrap_or(16) as f32 * 0.75 * self.k;
                    let (rx, ry) = (wdt * 0.5, wdt * 0.25);
                    for py in ((b - ry).floor() as i32).max(0)..=((b + ry).ceil() as i32).min(H - 1) {
                        for px in ((a - rx).floor() as i32).max(0)..=((a + rx).ceil() as i32).min(W - 1) {
                            let (dx, dy) = ((px as f32 + 0.5 - a) / rx, (py as f32 + 0.5 - b) / ry);
                            if dx * dx + dy * dy <= 1.0 {
                                let pi = (py * W + px) as usize;
                                if self.flight[pi] != 255 {
                                    let l = (self.flight[pi] as usize + 10).min(31);
                                    frame.pixels[py as usize * fw + px as usize] = rd.colormaps[l * 256 + self.fbase[pi] as usize];
                                }
                            }
                        }
                    }
                }
            }
        }
        if self.view == 3 {
            self.draw_lines(c, rd, frame);
        }
        self.draw_aim_line(c, rd, frame);
        if self.view == 2 {
            sprs.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal));
            // opaque first, then shadows
            for pass in 0..2 {
                for s in sprs.iter().filter(|s| (s.cmap.is_none()) == (pass == 1)) {
                    self.draw_spr(c, rd, frame, s, false);
                }
            }
        } else {
            sprs.sort_by(|a, b| b.north.partial_cmp(&a.north).unwrap_or(std::cmp::Ordering::Equal));
            for s in &sprs {
                self.draw_spr(c, rd, frame, s, false);
            }
        }
        for s in sprs.iter().filter(|s| s.never_lost && s.cmap.is_some()) {
            self.draw_spr(c, rd, frame, s, true);
        }
    }

    fn draw_spr(&mut self, c: &Ctx, rd: &mut RData, frame: &mut Frame, s: &Spr, checker: bool) {
        let assets = c.game.assets.clone();
        let fw = frame.w;
        let sc = 0.75 * self.k;
        let img = rd.sprite(&assets, s.lump) as *const Img;
        // SAFETY: the decoded picture lives in rd as long as rd isn't changed; we only read colormaps below.
        let img = unsafe { &*img };
        let leaveflag = s.surrendered;
        let parts: [(Option<&Img>, f32, f32); 2] = [(Some(img), s.col - img.left as f32 * sc, s.row - img.top as f32 * sc), (None, 0.0, 0.0)];
        let flag_ph = ((c.game.leveltime / 5 + (s.id as i32 & 7)) & 7) as usize;
        let flag = &rd.flags[flag_ph] as *const Img;
        let flag = unsafe { &*flag };
        let mut list = vec![parts[0]];
        if leaveflag {
            let top = s.row - img.top as f32 * sc - 2.0 * sc;
            list.push((Some(flag), s.col - flag.left as f32 * sc, top - flag.h as f32 * sc));
        }
        for (pi, &(im, x0, y0)) in list.iter().enumerate() {
            let Some(im) = im else { continue };
            let is_flag = pi == 1;
            let c0 = (x0.floor() as i32).max(0);
            let c1 = ((x0 + im.w as f32 * sc).ceil() as i32).min(W - 1);
            let r0 = (y0.floor() as i32).max(0);
            let r1 = ((y0 + im.h as f32 * sc).ceil() as i32).min(H - 1);
            for py in r0..=r1 {
                let v = ((py as f32 + 0.5 - y0) / sc).floor() as i32;
                if v < 0 || v >= im.h {
                    continue;
                }
                for px in c0..=c1 {
                    if checker && (px + py) & 1 != 0 {
                        continue;
                    }
                    let mut u = ((px as f32 + 0.5 - x0) / sc).floor() as i32;
                    if u < 0 || u >= im.w {
                        continue;
                    }
                    if s.flip && !is_flag {
                        u = im.w - 1 - u;
                    }
                    let Some(mut t) = im.at(u, v) else { continue };
                    let pi = (py * W + px) as usize;
                    if self.view == 2 && !checker && s.depth >= self.zbuf[pi] {
                        continue;
                    }
                    let o = py as usize * fw + px as usize;
                    match s.cmap {
                        None => {
                            frame.pixels[o] = rd.colormaps[6 * 256 + frame.pixels[o] as usize];
                        }
                        Some(cm) => {
                            if !is_flag {
                                if s.trans != 0 {
                                    t = rd.trans[s.trans][t as usize];
                                }
                                t = rd.obj_color(s.paint, t, u - im.left, v - im.top);
                            }
                            frame.pixels[o] = rd.colormaps[cm * 256 + t as usize];
                            if !checker {
                                self.zbuf[pi] = s.depth;
                                self.objid[pi] = s.id;
                            }
                        }
                    }
                }
            }
        }
    }

    #[inline]
    fn put(&mut self, frame: &mut Frame, px: i32, py: i32, key: f32, color: u8, test: bool) {
        if px < 0 || py < 0 || px >= W || py >= H {
            return;
        }
        let pi = (py * W + px) as usize;
        if test {
            if key >= self.zbuf[pi] {
                return;
            }
            self.zbuf[pi] = key;
        }
        frame.pixels[py as usize * frame.w + px as usize] = color;
    }

    fn draw_walls(&mut self, c: &Ctx, rd: &mut RData, frame: &mut Frame, fixed: Option<usize>) {
        let game = c.game;
        let lv = &game.level;
        let assets = game.assets.clone();
        let sky = assets.skyflatnum;
        let fw = frame.w;
        let mut splats_by_line: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
        for (i, s) in game.paint.wall_splats.iter().enumerate() {
            splats_by_line.entry(s.line).or_default().push(i);
        }
        let texh = |t: i32| -> f32 { assets.textures.get(t as usize).map(|x| x.height).unwrap_or(0) as f32 };
        let foot = rd.c_footgrey;
        for (li, l) in lv.lines.iter().enumerate() {
            let (vx1, vy1, vx2, vy2) = (l.v1.x as f32 / 65536.0, l.v1.y as f32 / 65536.0, l.v2.x as f32 / 65536.0, l.v2.y as f32 / 65536.0);
            let len = ((vx2 - vx1).powi(2) + (vy2 - vy1).powi(2)).sqrt();
            if len < 0.01 {
                continue;
            }
            for sidei in 0..2 {
                let sn = l.sidenum[sidei];
                if sn < 0 {
                    continue;
                }
                let side = &lv.sides[sn as usize];
                let fsec = side.sector;
                let f = &lv.sectors[fsec];
                let bsec = if l.sidenum[sidei ^ 1] >= 0 { Some(lv.sides[l.sidenum[sidei ^ 1] as usize].sector) } else { None };
                let (p1, p2) = if sidei == 0 { ((vx1, vy1), (vx2, vy2)) } else { ((vx2, vy2), (vx1, vy1)) };
                let (dx, dy) = ((p2.0 - p1.0) / len, (p2.1 - p1.1) / len);
                let (nx, ny) = (dy, -dx);
                let facing = nx + ny < 0.0;
                let ff = f.floorheight as f32 / 65536.0;
                let fc = f.ceilingheight as f32 / 65536.0;
                let closed;
                let fence = bsec.is_some() && l.flags & ML_BLOCKING != 0 && side.midtexture != 0;
                // parts: (zlo, zhi, tex, top edge, part, masked)
                let mut parts: Vec<(f32, f32, i32, f32, WallPart, bool)> = Vec::new();
                let tt = |t: i32| game.texturetranslation.get(t as usize).copied().unwrap_or(t);
                let ro = side.rowoffset as f32 / 65536.0;
                match bsec {
                    None => {
                        closed = true;
                        let top = if l.flags & ML_DONTPEGBOTTOM != 0 { ff + texh(side.midtexture) } else { fc };
                        parts.push((ff, fc.min(ff + 96.0), tt(side.midtexture), top + ro, WallPart::Middle, false));
                    }
                    Some(b) => {
                        let b = &lv.sectors[b];
                        let bf = b.floorheight as f32 / 65536.0;
                        let bc = b.ceilingheight as f32 / 65536.0;
                        let open = bc.min(fc) - bf.max(ff);
                        closed = open <= 0.0;
                        let cap = fc.min(ff + 96.0);
                        let both_sky = f.ceilingpic == sky && b.ceilingpic == sky;
                        let lower_top = if l.flags & ML_DONTPEGBOTTOM != 0 { fc } else { bf };
                        let upper_top = if l.flags & ML_DONTPEGTOP != 0 { fc } else { bc + texh(side.toptexture) };
                        if closed {
                            let split = bf.clamp(ff, cap);
                            parts.push((ff, split, tt(side.bottomtexture), lower_top + ro, WallPart::Lower, false));
                            parts.push((split, cap, tt(side.toptexture), upper_top + ro, WallPart::Upper, false));
                        } else {
                            if open < 56.0 && !both_sky {
                                parts.push((bc.min(fc), cap, tt(side.toptexture), upper_top + ro, WallPart::Upper, false));
                            }
                            if bf > ff {
                                parts.push((ff, bf, tt(side.bottomtexture), lower_top + ro, WallPart::Lower, false));
                            }
                        }
                        if fence {
                            let mt = tt(side.midtexture);
                            let hi = ff.max(bf);
                            let top = if l.flags & ML_DONTPEGBOTTOM != 0 { hi + texh(mt) } else { fc.min(bc) };
                            parts.push((hi, hi + 64.0, mt, top + ro, WallPart::Middle, true));
                        }
                    }
                }
                let (e1, n1) = (p1.0 - self.cx, p1.1 - self.cy);
                let (e2, n2) = (p2.0 - self.cx, p2.1 - self.cy);
                let lightb = self.light(c, fsec);
                if !facing {
                    if closed || fence {
                        // foot line on the floor
                        let h = ff - self.cz;
                        let (a, b) = (self.proj(e1, n1, h), self.proj(e2, n2, h));
                        let steps = (((b.0 - a.0).abs().max((b.1 - a.1).abs())) * 2.0).ceil().max(1.0) as i32;
                        for k in 0..=steps {
                            let t = k as f32 / steps as f32;
                            let (x, y) = (p1.0 + (p2.0 - p1.0) * t, p1.1 + (p2.1 - p1.1) * t);
                            let st = self.state(c, x + nx, y + ny, fsec);
                            if st == 2 {
                                continue;
                            }
                            let l = match (st, fixed) {
                                (1, Some(_)) => 31,
                                (1, None) => (lightb + 12).min(31),
                                (_, Some(f)) => f,
                                _ => lightb,
                            };
                            let col = rd.colormaps[l * 256 + foot as usize];
                            let px = a.0 + (b.0 - a.0) * t;
                            let py = a.1 + (b.1 - a.1) * t;
                            let key = (x - self.cx) + (y - self.cy) - 0.6 + if st == 1 { KNOWN_OFS } else { 0.0 };
                            self.put(frame, px.floor() as i32, py.floor() as i32, key, col, true);
                            self.put(frame, px.floor() as i32, py.floor() as i32 - 1, key, col, true);
                        }
                    }
                    continue;
                }
                let c1 = 320.0 + (e1 - n1) * 0.625 * self.k;
                let c2 = 320.0 + (e2 - n2) * 0.625 * self.k;
                if (c2 - c1).abs() < 0.01 {
                    continue;
                }
                let (cl, cr) = (c1.min(c2), c1.max(c2));
                let col0 = ((cl - 0.5).ceil() as i32).max(0);
                let col1 = ((cr - 0.5).ceil() as i32 - 1).min(W - 1);
                if col0 > col1 {
                    continue;
                }
                let ws: Vec<(f32, f32, f32, u32, WallPart, u8)> = splats_by_line
                    .get(&li)
                    .map(|v| {
                        v.iter()
                            .filter_map(|&i| {
                                let s = &game.paint.wall_splats[i];
                                if s.side != sidei {
                                    return None;
                                }
                                let base = match (s.part, bsec) {
                                    (WallPart::Upper, Some(b)) => f.ceilingheight.min(lv.sectors[b].ceilingheight),
                                    (WallPart::Lower, Some(b)) => f.floorheight.max(lv.sectors[b].floorheight),
                                    _ => 0,
                                };
                                let along = if sidei == 0 { s.along as f32 / 65536.0 } else { len - s.along as f32 / 65536.0 };
                                Some((along, base.wrapping_add(s.z) as f32 / 65536.0, s.radius as f32 / 65536.0, s.seed, s.part, s.color))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                for &(zlo, zhi, tex, topz, part, masked) in &parts {
                    if zhi <= zlo || tex <= 0 || tex as usize >= assets.textures.len() {
                        continue;
                    }
                    let widthmask = assets.textures[tex as usize].widthmask;
                    let toff = side.textureoffset as f32 / 65536.0;
                    for col in col0..=col1 {
                        let t = ((col as f32 + 0.5 - c1) / (c2 - c1)).clamp(0.0, 1.0);
                        let (x, y) = (p1.0 + (p2.0 - p1.0) * t, p1.1 + (p2.1 - p1.1) * t);
                        let st = self.state(c, x + nx, y + ny, fsec);
                        if st == 2 {
                            continue;
                        }
                        let (e, n) = (x - self.cx, y - self.cy);
                        let key = e + n - 0.5 + if st == 1 { KNOWN_OFS } else { 0.0 };
                        let rtop = 168.0 - (e + n) * 0.3125 * self.k - (zhi - self.cz) * 0.75 * self.k;
                        let rbot = 168.0 - (e + n) * 0.3125 * self.k - (zlo - self.cz) * 0.75 * self.k;
                        let ra = ((rtop - 0.5).ceil() as i32).max(0);
                        let rb = ((rbot - 0.5).ceil() as i32 - 1).min(H - 1);
                        if ra > rb {
                            continue;
                        }
                        let along = t * len;
                        let mut iv: Vec<(f32, f32, u8)> = Vec::new();
                        for s in &ws {
                            if s.4 != part {
                                continue;
                            }
                            for (lo, hi) in splat_column(s.0, s.1, s.2, s.3, along) {
                                iv.push((lo, hi, s.5));
                            }
                        }
                        let l = match (st, fixed) {
                            (1, Some(_)) => 31,
                            (1, None) => (lightb + 12).min(31),
                            (_, Some(f)) => f,
                            _ => lightb,
                        };
                        rd.dec_tex(&assets, tex as usize);
                        let rd: &RData = rd;
                        let img = rd.tex(tex as usize);
                        let u = (((along + toff).floor() as i32) & widthmask).rem_euclid(img.w);
                        let (iw, ih) = (img.w, img.h);
                        let _ = iw;
                        let zstep = 1.0 / (0.75 * self.k);
                        let mut z = self.cz + (168.0 - (ra as f32 + 0.5) - (e + n) * 0.3125 * self.k) * zstep;
                        for row in ra..=rb {
                            let vv = (topz - z).floor() as i32;
                            let zz = z;
                            z -= zstep;
                            let texel = if masked {
                                match img.at(u, vv) {
                                    Some(p) => p,
                                    None => continue,
                                }
                            } else {
                                img.pix[(u * ih + vv.rem_euclid(ih)) as usize]
                            };
                            let pi = (row * W + col) as usize;
                            if key >= self.zbuf[pi] {
                                continue;
                            }
                            self.zbuf[pi] = key;
                            let mut tx = texel;
                            for &(lo, hi, sc) in &iv {
                                if zz >= lo && zz <= hi {
                                    tx = rd.ramp[sc as usize][tx as usize];
                                    break;
                                }
                            }
                            frame.pixels[row as usize * fw + col as usize] = rd.colormaps[l * 256 + tx as usize];
                        }
                    }
                }
            }
        }
    }

    fn draw_lines(&mut self, c: &Ctx, rd: &mut RData, frame: &mut Frame) {
        let game = c.game;
        let lv = &game.level;
        for l in &lv.lines {
            let f = &lv.sectors[l.frontsector];
            let (thick, color, other) = match l.backsector {
                None => (3, rd.c_lgrey, None),
                Some(_) if l.flags & ML_SECRET != 0 => (3, rd.c_lgrey, l.backsector),
                Some(bi) => {
                    let b = &lv.sectors[bi];
                    let open = f.ceilingheight.min(b.ceilingheight) - f.floorheight.max(b.floorheight);
                    let df = (f.floorheight - b.floorheight).abs() >> 16;
                    if open <= 0 {
                        let col = match l.special {
                            26 | 32 | 99 | 133 => rd.c_blue,
                            27 | 34 | 136 | 137 => rd.c_yellow,
                            28 | 33 | 134 | 135 => rd.c_red,
                            _ => rd.c_brown,
                        };
                        (3, col, Some(bi))
                    } else if df > 24 {
                        (2, rd.c_mgrey, Some(bi))
                    } else if df >= 1 {
                        (1, rd.c_dgrey, Some(bi))
                    } else {
                        continue;
                    }
                }
            };
            let mut light = self.light(c, l.frontsector);
            if let Some(b) = other {
                light = light.min(self.light(c, b));
            }
            let fixed = game.players[c.pn].fixedcolormap;
            let (x1, y1, x2, y2) = (l.v1.x as f32 / 65536.0, l.v1.y as f32 / 65536.0, l.v2.x as f32 / 65536.0, l.v2.y as f32 / 65536.0);
            let len = ((x2 - x1).powi(2) + (y2 - y1).powi(2)).sqrt().max(0.01);
            let (nx, ny) = ((y2 - y1) / len, -(x2 - x1) / len);
            let a = self.proj(x1 - self.cx, y1 - self.cy, 0.0);
            let b = self.proj(x2 - self.cx, y2 - self.cy, 0.0);
            if (a.0 < -4.0 && b.0 < -4.0) || (a.1 < -4.0 && b.1 < -4.0) || (a.0 > W as f32 + 4.0 && b.0 > W as f32 + 4.0) || (a.1 > H as f32 + 4.0 && b.1 > H as f32 + 4.0) {
                continue;
            }
            let steps = (((b.0 - a.0).abs().max((b.1 - a.1).abs())) * 1.5).ceil().max(1.0) as i32;
            for k in 0..=steps {
                let t = k as f32 / steps as f32;
                let (x, y) = (x1 + (x2 - x1) * t, y1 + (y2 - y1) * t);
                let vis = c.vis.visible(x + nx, y + ny) || c.vis.visible(x - nx, y - ny);
                let lt = if vis {
                    if fixed != 0 { fixed as usize } else { light }
                } else {
                    let kn = c.allmap || c.known.known_at(c.pn, x + nx, y + ny, l.frontsector) || other.map(|o| c.known.known_at(c.pn, x - nx, y - ny, o)).unwrap_or(false);
                    if !kn {
                        continue;
                    }
                    if fixed != 0 { 31 } else { (light + 12).min(31) }
                };
                let col = rd.colormaps[lt * 256 + color as usize];
                let px = (a.0 + (b.0 - a.0) * t).floor() as i32;
                let py = (a.1 + (b.1 - a.1) * t).floor() as i32;
                let (lo, hi) = match thick {
                    3 => (-1, 1),
                    2 => (0, 1),
                    _ => (0, 0),
                };
                for oy in lo..=hi {
                    for ox in lo..=hi {
                        self.put(frame, px + ox, py + oy, 0.0, col, false);
                    }
                }
            }
        }
    }

    fn draw_aim_line(&mut self, c: &Ctx, rd: &RData, frame: &mut Frame) {
        let game = c.game;
        let p = &game.players[c.pn];
        let Some(mo) = p.mo else { return };
        if p.playerstate != PlayerState::Live || p.health <= 0 {
            return;
        }
        let m = &game.mobjs[mo as usize];
        let (ox, oy) = (m.x as f32 / 65536.0, m.y as f32 / 65536.0);
        let ang = m.angle as f32 / 4294967296.0 * std::f32::consts::TAU;
        let (dx, dy) = (ang.cos(), ang.sin());
        let mut maxd = 1024.0f32;
        let lv = &game.level;
        for l in &lv.lines {
            let block = match l.backsector {
                None => true,
                Some(b) => {
                    let f = &lv.sectors[l.frontsector];
                    let b = &lv.sectors[b];
                    f.ceilingheight.min(b.ceilingheight) - f.floorheight.max(b.floorheight) <= 0
                }
            };
            if !block {
                continue;
            }
            let (ax, ay) = (l.v1.x as f32 / 65536.0 - ox, l.v1.y as f32 / 65536.0 - oy);
            let (ux, uy) = (l.dx as f32 / 65536.0, l.dy as f32 / 65536.0);
            let den = dx * uy - dy * ux;
            if den.abs() < 1e-6 {
                continue;
            }
            let t = (ax * uy - ay * ux) / den;
            let s = (ax * dy - ay * dx) / den;
            if t > 0.0 && (0.0..=1.0).contains(&s) && t < maxd {
                maxd = t;
            }
        }
        let col = rd.c_darkred;
        let mut acc = 0.0f32;
        let mut last: Option<(f32, f32)> = None;
        let mut d = 0.0f32;
        while d < maxd {
            let (x, y) = (ox + dx * d, oy + dy * d);
            let sec = lv.subsectors[lv.point_in_subsector((x * 65536.0) as i32, (y * 65536.0) as i32)].sector;
            let h = lv.sectors[sec].floorheight as f32 / 65536.0 - self.cz;
            let sp = self.proj(x - self.cx, y - self.cy, h);
            if let Some(l) = last {
                acc += ((sp.0 - l.0).powi(2) + (sp.1 - l.1).powi(2)).sqrt();
            }
            last = Some(sp);
            if acc >= 8.0 {
                acc -= 8.0;
                let key = (x - self.cx) + (y - self.cy) - 0.7;
                self.put(frame, sp.0.floor() as i32, sp.1.floor() as i32, key, col, self.view == 2);
            }
            d += 0.5;
        }
    }
}
