//! The side view of VARIANT §7 (640 × 400). Independent of SDL.
#![allow(dead_code)]
pub mod seen;

use crate::fixed::*;
use crate::game::*;
use crate::game::level::{BOXTOP, BOXBOTTOM, BOXLEFT, BOXRIGHT};

pub const SW: usize = 640;
pub const SH: usize = 400;
pub const VIEW_H: usize = 336;
static ZERO_FLAT: [u8; 4096] = [0; 4096];

pub struct Frame {
    pub px: Vec<u8>,
    pub palette: usize,
}

impl Frame {
    pub fn new() -> Frame { Frame { px: vec![0; SW * SH], palette: 0 } }
    pub fn clear(&mut self) { self.px.iter_mut().for_each(|p| *p = 0); }
}

/// Lines in cells of 128 units, for the back-wall rays.
pub struct LineGrid {
    x0: i32, y0: i32, w: i32, h: i32,
    cells: Vec<Vec<u32>>,
}

impl LineGrid {
    pub fn new(lines: &[Line]) -> LineGrid {
        let (mut minx, mut miny, mut maxx, mut maxy) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for l in lines { minx = minx.min(l.bbox[BOXLEFT]); maxx = maxx.max(l.bbox[BOXRIGHT]); miny = miny.min(l.bbox[BOXBOTTOM]); maxy = maxy.max(l.bbox[BOXTOP]); }
        if lines.is_empty() { minx = 0; maxx = 0; miny = 0; maxy = 0; }
        let x0 = minx >> 23; let y0 = miny >> 23;
        let w = (maxx >> 23) - x0 + 1; let h = (maxy >> 23) - y0 + 1;
        let mut cells = vec![Vec::new(); (w * h) as usize];
        for (i, l) in lines.iter().enumerate() {
            for cy in (l.bbox[BOXBOTTOM] >> 23)..=(l.bbox[BOXTOP] >> 23) {
                for cx in (l.bbox[BOXLEFT] >> 23)..=(l.bbox[BOXRIGHT] >> 23) {
                    cells[((cy - y0) * w + (cx - x0)) as usize].push(i as u32);
                }
            }
        }
        LineGrid { x0, y0, w, h, cells }
    }
}

#[derive(Clone, Copy)]
struct Hit {
    t: f64,
    line: usize,
    side: usize,      // side facing the point
    near: usize,      // sector on the point's side
    far: Option<usize>,
    along: f64,       // distance along the line from the side's first end, units
}

pub struct Renderer {
    pub grid: Option<LineGrid>,
    pub serial: u64,
    stamp: Vec<u32>,
    cur: u32,
    hits: Vec<Hit>,
    /// palette index of the brightest white, light grey, dark grey
    pub white: u8,
    pub lgrey: u8,
    pub dgrey: u8,
}

fn nearest_color(pal: &[u8], r: i32, g: i32, b: i32) -> u8 {
    let mut best = 0; let mut bd = i32::MAX;
    for i in 0..256 {
        let (pr, pg, pb) = (pal[i * 3] as i32, pal[i * 3 + 1] as i32, pal[i * 3 + 2] as i32);
        let d = (pr - r).pow(2) + (pg - g).pow(2) + (pb - b).pow(2);
        if d < bd { bd = d; best = i; }
    }
    best as u8
}

impl Renderer {
    pub fn new(g: &Game) -> Renderer {
        let pal = &g.res.playpal;
        let mut white = 0u8; let mut wb = -1;
        for i in 0..256 { let s = pal[i * 3] as i32 + pal[i * 3 + 1] as i32 + pal[i * 3 + 2] as i32; if s > wb { wb = s; white = i as u8; } }
        Renderer { grid: None, serial: u64::MAX, stamp: Vec::new(), cur: 0, hits: Vec::new(), white,
            lgrey: nearest_color(pal, 176, 176, 176), dgrey: nearest_color(pal, 64, 64, 64) }
    }

    fn ensure_grid(&mut self, g: &Game) {
        if self.serial != g.flow.level_serial || self.grid.is_none() {
            self.grid = Some(LineGrid::new(&g.lv.lines));
            self.stamp = vec![0; g.lv.lines.len()];
            self.serial = g.flow.level_serial;
        }
    }

    /// Crossings of the ray from (px, py) along angle a, up to 1024 units, sorted by distance.
    fn cast(&mut self, g: &Game, px: f64, py: f64, dx: f64, dy: f64) {
        self.hits.clear();
        self.cur = self.cur.wrapping_add(1);
        let grid = self.grid.as_ref().unwrap();
        let len = 1024.0;
        // walk the cells along the ray (sample every 32 units, include neighbors)
        let steps = (len / 32.0) as i32 + 1;
        let mut last = (i32::MIN, i32::MIN);
        for k in 0..=steps {
            let t = (k as f64 * 32.0).min(len);
            let x = px + dx * t; let y = py + dy * t;
            let cx = ((x * 65536.0) as i64 >> 23) as i32; let cy = ((y * 65536.0) as i64 >> 23) as i32;
            if (cx, cy) == last { continue; }
            last = (cx, cy);
            for oy in -1..=1 { for ox in -1..=1 {
                let (gx, gy) = (cx + ox - grid.x0, cy + oy - grid.y0);
                if gx < 0 || gy < 0 || gx >= grid.w || gy >= grid.h { continue; }
                for &li in &grid.cells[(gy * grid.w + gx) as usize] {
                    let li = li as usize;
                    if self.stamp[li] == self.cur { continue; }
                    self.stamp[li] = self.cur;
                    let l = &g.lv.lines[li];
                    let (x1, y1) = (l.v1.x as f64 / 65536.0, l.v1.y as f64 / 65536.0);
                    let (x2, y2) = (l.v2.x as f64 / 65536.0, l.v2.y as f64 / 65536.0);
                    let (ex, ey) = (x2 - x1, y2 - y1);
                    let den = dx * ey - dy * ex;
                    if den.abs() < 1e-12 { continue; }
                    let (wx, wy) = (x1 - px, y1 - py);
                    let t = (wx * ey - wy * ex) / den;
                    let u = (wx * dy - wy * dx) / den;
                    if t <= 1e-6 || t > len || u < 0.0 || u > 1.0 { continue; }
                    // side facing the point: front is to the right of v1->v2
                    let cross = ex * (py - y1) - ey * (px - x1);
                    let side = if cross <= 0.0 { 0 } else { 1 };
                    let (near, far) = if side == 0 {
                        (l.frontsector, l.backsector)
                    } else {
                        match l.backsector { Some(b) => (b, Some(l.frontsector)), None => (l.frontsector, None) }
                    };
                    let seglen = (ex * ex + ey * ey).sqrt();
                    let along = if side == 0 { u * seglen } else { (1.0 - u) * seglen };
                    self.hits.push(Hit { t, line: li, side, near, far, along });
                }
            }}
        }
        self.hits.sort_by(|a, b| a.t.partial_cmp(&b.t).unwrap().then(a.line.cmp(&b.line)));
    }

    pub fn light_table(g: &Game, light: i32, extra: i32) -> usize {
        let q = ((light >> 4) + extra).clamp(0, 15);
        (31 - 2 * q) as usize
    }

    /// Draws the level rows 0..336 of the picture.
    pub fn draw_level(&mut self, g: &Game, f: &mut Frame) {
        self.ensure_grid(g);
        let p = g.displayplayer;
        let pl = &g.players[p];
        let route = &pl.route;
        if !route.valid || route.points.is_empty() { return; }
        let c = pl.rpos as f64 / 65536.0;
        let h = g.ui.cam_h as f64 / 65536.0;
        let l = route.length as f64 / 65536.0;
        let fixed = pl.fixedcolormap as usize;
        let extra = pl.extralight;
        let cmap = &g.res.colormap;
        let skyflat = g.res.skyflatnum;
        let skytex = g.res.texturetranslation.get(g.skytexture as usize).copied().unwrap_or(g.skytexture) as usize;
        for x in 0..SW {
            let s = c + (x as f64 - 320.0) * 4.0 / 3.0;
            if s < 0.0 || s > l { continue; }
            let sf = (s * 65536.0).floor() as i32;
            let (pxf, pyf) = route.point_at(sf.clamp(0, route.length));
            let sec = g.sector_at(pxf, pyf);
            let sd = &g.lv.sectors[sec];
            let fl = sd.floorheight as f64 / 65536.0;
            let ce = sd.ceilingheight as f64 / 65536.0;
            let light = if fixed != 0 { fixed } else { Self::light_table(g, sd.lightlevel, extra) };
            let ang = route.piece_angle(sf.clamp(0, route.length)).wrapping_add(ANG90);
            let a = ang as f64 / 4294967296.0 * std::f64::consts::TAU;
            let (px, py) = (pxf as f64 / 65536.0, pyf as f64 / 65536.0);
            self.cast(g, px, py, a.cos(), a.sin());
            let scol = (s.floor() as i64).rem_euclid(64) as usize;
            let floorpic = g.res.flat_pixels(sd.floorpic).unwrap_or(&ZERO_FLAT);
            let ceilpic = if sd.ceilingpic == skyflat { None } else { Some(g.res.flat_pixels(sd.ceilingpic).unwrap_or(&ZERO_FLAT)) };
            for y in 0..VIEW_H {
                let z = h + (240.0 - y as f64) * 4.0 / 3.0;
                let color: u8;
                if z < fl {
                    let row = ((fl - z).floor() as i64).rem_euclid(64) as usize;
                    color = cmap[light * 256 + floorpic[row * 64 + scol] as usize];
                } else if z >= ce {
                    match ceilpic {
                        None => color = self.sky_pixel(g, skytex, x, y, c),
                        Some(cp) => {
                            let row = ((z - ce).floor() as i64).rem_euclid(64) as usize;
                            color = cmap[light * 256 + cp[row * 64 + scol] as usize];
                        }
                    }
                } else {
                    color = self.wall_pixel(g, z, fixed, extra, x, y, c, skytex);
                }
                f.px[y * SW + x] = color;
            }
        }
    }

    fn sky_pixel(&self, g: &Game, skytex: usize, x: usize, y: usize, c: f64) -> u8 {
        let t = match g.res.textures.get(skytex) { Some(t) => t, None => return 0 };
        let row = (y * 128 / 336) as i32;
        let col = (((x as f64 + c * 3.0 / 8.0) / 2.0).floor() as i64).rem_euclid(t.width as i64) as i32;
        let row = row.min(t.height - 1);
        let v = t.px[(col * t.height + row) as usize];
        if v < 0 { 0 } else { v as u8 }
    }

    fn wall_pixel(&self, g: &Game, z: f64, fixed: usize, extra: i32, x: usize, y: usize, c: f64, skytex: usize) -> u8 {
        let skyflat = g.res.skyflatnum;
        for hit in &self.hits {
            let near = &g.lv.sectors[hit.near];
            let l = &g.lv.lines[hit.line];
            let sn = l.sidenum[hit.side];
            let (which, far) = match hit.far {
                None => (1, None),
                Some(fs) => {
                    let fsd = &g.lv.sectors[fs];
                    let ff = fsd.floorheight as f64 / 65536.0;
                    let fc = fsd.ceilingheight as f64 / 65536.0;
                    if z < ff { (2, Some(fsd)) } else if z >= fc { (0, Some(fsd)) } else { continue; }
                }
            };
            if sn < 0 { return 0; }
            let side = &g.lv.sides[sn as usize];
            // an upper part between two sky ceilings shows the sky
            if which == 0 {
                if let Some(fsd) = far {
                    if near.ceilingpic == skyflat && fsd.ceilingpic == skyflat { return self.sky_pixel(g, skytex, x, y, c); }
                }
            }
            let tex = match which { 0 => side.toptexture, 1 => side.midtexture, _ => side.bottomtexture };
            if tex <= 0 { return 0; }
            let named_h = g.res.tex_height(tex) as f64;
            let nf = near.floorheight as f64 / 65536.0;
            let nc = near.ceilingheight as f64 / 65536.0;
            let top = match (which, far) {
                (1, _) => if l.flags & level::ML_DONTPEGBOTTOM != 0 { nf + named_h } else { nc },
                (0, Some(fsd)) => if l.flags & level::ML_DONTPEGTOP != 0 { nc } else { fsd.ceilingheight as f64 / 65536.0 + named_h },
                (_, Some(fsd)) => if l.flags & level::ML_DONTPEGBOTTOM != 0 { nc } else { fsd.floorheight as f64 / 65536.0 },
                _ => nc,
            } + side.rowoffset as f64 / 65536.0;
            let shown = g.res.texturetranslation.get(tex as usize).copied().unwrap_or(tex) as usize;
            let t = match g.res.textures.get(shown) { Some(t) => t, None => return 0 };
            if t.height <= 0 || t.width <= 0 { return 0; }
            let col = ((hit.along + side.textureoffset as f64 / 65536.0).floor() as i64).rem_euclid(t.width as i64) as i32;
            let row = ((top - z).floor() as i64).rem_euclid(named_h.max(1.0) as i64) as i32;
            let row = row.rem_euclid(t.height);
            let v = t.px[(col * t.height + row) as usize];
            if v < 0 { return 0; }
            let light = if fixed != 0 { fixed } else { (Self::light_table(g, near.lightlevel, extra) + 8).min(31) };
            return g.res.colormap[light * 256 + v as usize];
        }
        0
    }

    /// Objects (§7.4) and the marks over the picture (§7.5).
    pub fn draw_objects(&mut self, g: &Game, f: &mut Frame) {
        let p = g.displayplayer;
        let pl = &g.players[p];
        let route = &pl.route;
        if !route.valid || route.points.is_empty() { return; }
        let c = pl.rpos as f64 / 65536.0;
        let h = g.ui.cam_h as f64 / 65536.0;
        let viewed = pl.mo;
        let mut list: Vec<(f64, usize, Fixed)> = Vec::new();
        for (i, m) in g.mobjs.iter().enumerate() {
            if m.removed || m.flags & MF_NOSECTOR != 0 { continue; }
            if Some(i) == viewed { continue; }
            let pos = match route.nearest(m.x, m.y, 128 * FRACUNIT, true) { Some(p) => p, None => continue };
            let (qx, qy) = route.point_at(pos);
            let a = route.piece_angle(pos).wrapping_add(ANG90) as f64 / 4294967296.0 * std::f64::consts::TAU;
            let depth = (m.x - qx) as f64 * a.cos() + (m.y - qy) as f64 * a.sin();
            list.push((depth, i, pos));
        }
        list.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
        if let Some(v) = viewed { if !g.mobjs[v].removed { list.push((0.0, v, pl.rpos)); } }
        for (_, i, pos) in list {
            self.draw_sprite(g, f, i, pos, c, h);
        }
    }

    fn draw_sprite(&self, g: &Game, f: &mut Frame, i: usize, pos: Fixed, c: f64, h: f64) {
        let m = &g.mobjs[i];
        let pl = &g.players[g.displayplayer];
        let route = &pl.route;
        let spr = match g.res.sprites.get(m.sprite as usize) { Some(s) => s, None => return };
        let fr = match spr.get((m.frame & 0x7fff) as usize) { Some(f) => f, None => return };
        let eye_ang = route.piece_angle(pos).wrapping_add(ANG90);
        let (lump, flip) = if fr.rotate {
            let rot = (eye_ang.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (fr.lump[rot], fr.flip[rot])
        } else { (fr.lump[0], fr.flip[0]) };
        if lump < 0 { return; }
        let pic = g.res.sprite_pic(lump as usize);
        let sx = 320.0 + (pos as f64 / 65536.0 - c) * 0.75;
        let zt = m.z as f64 / 65536.0 + pic.top as f64;
        let x0 = sx - pic.left as f64 * 0.75;
        let y0 = 240.0 - (zt - h) * 0.75;
        let w = pic.w as f64 * 0.75; let hh = pic.h as f64 * 0.75;
        let fixed = pl.fixedcolormap as usize;
        let sec = g.lv.subsectors[m.subsector].sector;
        let light = if fixed != 0 { fixed } else if m.frame & 0x8000 != 0 { 0 } else { Self::light_table(g, g.lv.sectors[sec].lightlevel, pl.extralight) };
        let shadow = m.flags & MF_SHADOW != 0;
        let trans = ((m.flags & MF_TRANSLATION) >> MF_TRANSSHIFT) as u8;
        let cmap = &g.res.colormap;
        let xa = x0.ceil().max(0.0) as i32; let xb = (x0 + w).ceil().min(SW as f64) as i32;
        let ya = y0.ceil().max(0.0) as i32; let yb = (y0 + hh).ceil().min(VIEW_H as f64) as i32;
        for x in xa..xb {
            let mut sxp = ((x as f64 - x0) / 0.75) as i32;
            if sxp >= pic.w { sxp = pic.w - 1; }
            if flip { sxp = pic.w - 1 - sxp; }
            for y in ya..yb {
                let syp = (((y as f64 - y0) / 0.75) as i32).min(pic.h - 1);
                let v = pic.at(sxp, syp);
                if v < 0 { continue; }
                let o = y as usize * SW + x as usize;
                if shadow {
                    f.px[o] = cmap[6 * 256 + f.px[o] as usize];
                } else {
                    let mut v = v as u8;
                    if trans != 0 && (0x70..0x80).contains(&v) { v = [0u8, 0x60, 0x40, 0x20][trans as usize] + (v - 0x70); }
                    f.px[o] = cmap[light * 256 + v as usize];
                }
            }
        }
    }

    pub fn draw_marks(&self, g: &mut Game, f: &mut Frame) {
        let p = g.displayplayer;
        if !g.players[p].route.valid { return; }
        let c = g.players[p].rpos as f64 / 65536.0;
        let h = g.ui.cam_h as f64 / 65536.0;
        // target mark
        if g.players[p].health > 0 && g.players[p].mo.is_some() {
            if let Some(t) = g.find_target(p) {
                let m = &g.mobjs[t];
                if let Some(pos) = g.players[p].route.nearest(m.x, m.y, 128 * FRACUNIT, true) {
                    let sx = 320.0 + (pos as f64 / 65536.0 - c) * 0.75;
                    let sy = 240.0 - ((m.z + m.height / 2) as f64 / 65536.0 - h) * 0.75;
                    let (x0, y0) = (sx.round() as i32 - 2, sy.round() as i32 - 2);
                    for y in y0..y0 + 4 { for x in x0..x0 + 4 {
                        if x >= 0 && y >= 0 && (x as usize) < SW && (y as usize) < VIEW_H { f.px[y as usize * SW + x as usize] = self.white; }
                    }}
                }
            }
        }
        // route bar
        let l = g.players[p].route.length.max(1) as f64;
        let share = (g.players[p].rpos as f64 / l).clamp(0.0, 1.0);
        let split = 32 + (share * 576.0) as usize;
        for y in 4..6 { for x in 32..608 { f.px[y * SW + x] = if x < split { self.lgrey } else { self.dgrey }; } }
    }
}

/// The whole picture (chapter 10 §0.4 with VARIANT §7.1). Returns a melt if this picture begins with one.
pub fn render_frame(r: &mut Renderer, g: &mut Game, f: &mut Frame) -> Option<crate::ui::draw::Melt> {
    let kind = g.gamestate;
    let wipe = g.ui.wipe_pending || g.ui.wipegamestate != Some(kind);
    let old = if wipe { Some(f.px.clone()) } else { None };
    f.clear();
    if kind == GameState::Level && g.gametic > 0 && !g.ui.automap.active {
        r.draw_level(g, f);
        r.draw_objects(g, f);
        r.draw_marks(g, f);
        seen::mark_seen(g);
    }
    crate::ui::draw::draw_ui(g, f);
    if g.ui.wipegamestate != Some(kind) && kind != GameState::Level { g.ui.pal_shown = 0; }
    f.palette = g.choose_palette();
    g.ui.wipegamestate = Some(kind);
    g.ui.wipe_pending = false;
    old.map(|o| crate::ui::draw::Melt::start(g, &o))
}

/// RGB bytes of the picture through palette and gamma (chapter 09 §1.3).
pub fn to_rgb(g: &Game, f: &Frame, gamma: usize, out: &mut Vec<u8>) {
    out.clear();
    let pal = &g.res.playpal[f.palette * 768..f.palette * 768 + 768];
    let gt = &crate::data::GAMMA[gamma.min(4)];
    let mut lut = [[0u8; 3]; 256];
    for i in 0..256 { for k in 0..3 { lut[i][k] = gt[pal[i * 3 + k] as usize] & 0xfc; } }
    for &p in &f.px { out.extend_from_slice(&lut[p as usize]); }
}

pub fn write_ppm(path: &str, rgb: &[u8], w: usize, h: usize) {
    let mut d = format!("P6\n{} {}\n255\n", w, h).into_bytes();
    d.extend_from_slice(rgb);
    let _ = std::fs::write(path, d);
}
