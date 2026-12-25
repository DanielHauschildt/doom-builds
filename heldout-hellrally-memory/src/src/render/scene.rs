//! The level seen from the third person camera, with a depth buffer.
use super::camera::Camera;
use super::{SCREENW, VIEWH};
use crate::assets::Assets;
use crate::game::Game;
use crate::info::*;
use crate::level::*;

const W: usize = SCREENW;
const H: usize = VIEWH;
const CX: f64 = 320.0;
const CY: f64 = 168.0;
const PROJ: f64 = 320.0;
const NEAR: f64 = 1.0;

#[derive(Clone, Copy)]
struct Masked {
    x: usize,
    z: f32,
    tex: usize,
    col: i32,
    texmid: f64,
    light: u8,
    top: i32,
    bot: i32,
}

#[derive(Clone, Copy)]
pub struct Vis {
    pub xl: f64,
    pub tz: f64,
    pub scale: f64,
    pub gzt: f64,
    pub pic: usize,
    pub flip: bool,
    pub cmap: u8,
    pub translation: u8, // 0 none, 1..3
    pub shadow: bool,
    pub body: bool,
    pub sector: usize,
    pub id: u32,
}

pub struct Scene {
    pub depth: Vec<f32>,
    floorsec: Vec<u32>,
    owner: Vec<u32>,
    top: Vec<i32>,
    bot: Vec<i32>,
    masked: Vec<Masked>,
    pub vis: Vec<Vis>,
    sector_frame: Vec<u32>,
    frame: u32,
    // camera
    cx: f64,
    cy: f64,
    cz: f64,
    fwd: (f64, f64),
    right: (f64, f64),
    viewangle: u32,
    colk: Vec<f64>,
    invdy: Vec<f64>,
    zlight: [[u8; 128]; 16],
    scalelight: [[u8; 48]; 16],
    fixedcmap: Option<u8>,
    open_cols: usize,
    skytex: usize,
    pub mark_only: bool,
    pub mapped_lines: Vec<usize>,
}

fn fx(v: i32) -> f64 {
    v as f64 / 65536.0
}

impl Scene {
    pub fn new() -> Scene {
        let mut zlight = [[0u8; 128]; 16];
        let mut scalelight = [[0u8; 48]; 16];
        for i in 0..16 {
            let startmap = ((16 - 1 - i) * 2) * 32 / 16;
            for j in 0..128 {
                let scale = crate::tables::fixed_div(160 * 65536, ((j + 1) as i32) << 20) >> 12;
                let level = (startmap as i32 - scale / 2).clamp(0, 31);
                zlight[i][j] = level as u8;
            }
            for j in 0..48 {
                let level = (startmap as i32 - j as i32 * 320 / 320 / 2).clamp(0, 31);
                scalelight[i][j] = level as u8;
            }
        }
        Scene {
            depth: vec![0.0; W * H],
            floorsec: vec![0; W * H],
            owner: vec![0; W * H],
            top: vec![0; W],
            bot: vec![0; W],
            masked: Vec::new(),
            vis: Vec::new(),
            sector_frame: Vec::new(),
            frame: 0,
            cx: 0.0,
            cy: 0.0,
            cz: 0.0,
            fwd: (1.0, 0.0),
            right: (0.0, -1.0),
            viewangle: 0,
            colk: (0..W).map(|x| (x as f64 + 0.5 - CX) / PROJ).collect(),
            invdy: (0..H).map(|y| PROJ / (y as f64 + 0.5 - CY).abs()).collect(),
            zlight,
            scalelight,
            fixedcmap: None,
            open_cols: W,
            skytex: 0,
            mark_only: false,
            mapped_lines: Vec::new(),
        }
    }

    /// Draws the level into rows 0..336 of `fb` (640 wide).
    pub fn render(&mut self, g: &Game, cam: &Camera, fb: &mut [u8], fixedcmap: i32) {
        let a = &*g.assets;
        self.frame = self.frame.wrapping_add(1);
        if self.sector_frame.len() != g.level.sectors.len() {
            self.sector_frame = vec![0; g.level.sectors.len()];
        }
        self.cx = cam.x;
        self.cy = cam.y;
        self.cz = cam.z;
        self.viewangle = cam.angle;
        let ang = cam.angle as f64 / 4294967296.0 * std::f64::consts::TAU;
        self.fwd = (ang.cos(), ang.sin());
        self.right = (ang.sin(), -ang.cos());
        self.fixedcmap = if fixedcmap != 0 { Some(fixedcmap as u8) } else { None };
        self.skytex = sky_texture(g);
        for v in fb[..W * H].iter_mut() {
            *v = 0;
        }
        for d in self.depth.iter_mut() {
            *d = f32::INFINITY;
        }
        for d in self.floorsec.iter_mut() {
            *d = 0;
        }
        for d in self.owner.iter_mut() {
            *d = 0;
        }
        for x in 0..W {
            self.top[x] = 0;
            self.bot[x] = H as i32 - 1;
        }
        self.open_cols = W;
        self.masked.clear();
        self.vis.clear();
        if !g.level.nodes.is_empty() {
            self.bsp(g, a, g.level.nodes.len() - 1, fb);
        } else if !g.level.subsectors.is_empty() {
            self.subsector(g, a, 0, fb);
        }
        self.draw_masked(g, a, fb);
        self.draw_sprites(g, a, cam, fb);
    }

    fn bsp(&mut self, g: &Game, a: &Assets, n: usize, fb: &mut [u8]) {
        if self.open_cols == 0 {
            return;
        }
        if n & NF_SUBSECTOR as usize != 0 {
            self.subsector(g, a, n & !(NF_SUBSECTOR as usize), fb);
            return;
        }
        let node = g.level.nodes[n];
        let side = Level::point_on_side((self.cx * 65536.0) as i32, (self.cy * 65536.0) as i32, &node);
        self.bsp(g, a, node.children[side] as usize, fb);
        if self.bbox_visible(&node.bbox[side ^ 1]) {
            self.bsp(g, a, node.children[side ^ 1] as usize, fb);
        }
    }

    fn bbox_visible(&self, bb: &[i32; 4]) -> bool {
        let (t, b, l, r) = (fx(bb[BOXTOP]), fx(bb[BOXBOTTOM]), fx(bb[BOXLEFT]), fx(bb[BOXRIGHT]));
        if self.cx >= l && self.cx <= r && self.cy >= b && self.cy <= t {
            return true;
        }
        let mut minx = f64::MAX;
        let mut maxx = f64::MIN;
        for (px, py) in [(l, b), (l, t), (r, b), (r, t)] {
            let dx = px - self.cx;
            let dy = py - self.cy;
            let z = dx * self.fwd.0 + dy * self.fwd.1;
            let s = dx * self.right.0 + dy * self.right.1;
            if z < NEAR {
                // a corner behind the camera: be conservative on its side
                if s < 0.0 {
                    minx = f64::MIN;
                } else {
                    maxx = f64::MAX;
                }
                if z <= 0.0 && s.abs() < 1e-9 {
                    return true;
                }
                continue;
            }
            let sx = CX + s / z * PROJ;
            minx = minx.min(sx);
            maxx = maxx.max(sx);
        }
        if minx > maxx {
            return true;
        }
        let xa = (minx.max(-1.0).floor() as i64).max(0) as usize;
        let xb = (maxx.min(W as f64 + 1.0).ceil() as i64).min(W as i64 - 1);
        if xb < 0 || xa >= W {
            return false;
        }
        (xa..=xb as usize).any(|x| self.top[x] <= self.bot[x])
    }

    fn subsector(&mut self, g: &Game, a: &Assets, num: usize, fb: &mut [u8]) {
        let ss = g.level.subsectors[num];
        if !self.mark_only && self.sector_frame[ss.sector] != self.frame {
            self.sector_frame[ss.sector] = self.frame;
            self.add_sprites(g, a, ss.sector);
        }
        for si in ss.firstline..ss.firstline + ss.numlines {
            self.seg(g, a, si, fb);
            if self.open_cols == 0 {
                return;
            }
        }
    }

    fn light_for(&self, light: i32) -> usize {
        ((light >> 4).clamp(0, 15)) as usize
    }

    #[inline]
    fn cmap_wall(&self, lightnum: usize, z: f64) -> u8 {
        if let Some(c) = self.fixedcmap {
            return c;
        }
        let idx = ((2560.0 / z) as usize).min(47);
        self.scalelight[lightnum][idx]
    }

    fn seg(&mut self, g: &Game, a: &Assets, si: usize, fb: &mut [u8]) {
        let seg = g.level.segs[si];
        let line = &g.level.lines[seg.linedef];
        let (v1x, v1y, v2x, v2y) = (fx(seg.v1.x), fx(seg.v1.y), fx(seg.v2.x), fx(seg.v2.y));
        let cross = (v2x - v1x) * (self.cy - v1y) - (v2y - v1y) * (self.cx - v1x);
        if cross >= 0.0 {
            return;
        }
        let d1 = (v1x - self.cx, v1y - self.cy);
        let d2 = (v2x - self.cx, v2y - self.cy);
        let z1 = d1.0 * self.fwd.0 + d1.1 * self.fwd.1;
        let s1 = d1.0 * self.right.0 + d1.1 * self.right.1;
        let z2 = d2.0 * self.fwd.0 + d2.1 * self.fwd.1;
        let s2 = d2.0 * self.right.0 + d2.1 * self.right.1;
        if z1 < NEAR && z2 < NEAR {
            return;
        }
        let (mut cz1, mut cs1, mut cz2, mut cs2) = (z1, s1, z2, s2);
        if cz1 < NEAR {
            let t = (NEAR - z1) / (z2 - z1);
            cz1 = NEAR;
            cs1 = s1 + t * (s2 - s1);
        }
        if cz2 < NEAR {
            let t = (NEAR - z1) / (z2 - z1);
            cz2 = NEAR;
            cs2 = s1 + t * (s2 - s1);
        }
        let sx1 = CX + cs1 / cz1 * PROJ;
        let sx2 = CX + cs2 / cz2 * PROJ;
        if sx2 <= sx1 {
            return;
        }
        let xa = ((sx1 - 0.5).ceil().max(0.0)) as i64;
        let xb = ((sx2 - 0.5).ceil() as i64 - 1).min(W as i64 - 1);
        if xa > xb || xb < 0 || xa >= W as i64 {
            return;
        }
        let front = &g.level.sectors[seg.frontsector];
        let back = seg.backsector.map(|b| &g.level.sectors[b]);
        let side = &g.level.sides[line.sidenum[seg.side] as usize];
        if self.mark_only {
            // view 0: mark lines that would be drawn
            let mut drawn = false;
            for x in xa as usize..=xb as usize {
                if self.top[x] <= self.bot[x] {
                    drawn = true;
                    break;
                }
            }
            if drawn {
                self.mapped_lines.push(seg.linedef);
            }
            let solid = match back {
                None => true,
                Some(b) => b.ceilingheight <= front.floorheight || b.floorheight >= front.ceilingheight,
            };
            if solid {
                for x in xa as usize..=xb as usize {
                    if self.top[x] <= self.bot[x] {
                        self.top[x] = 1;
                        self.bot[x] = 0;
                        self.open_cols -= 1;
                    }
                }
            }
            return;
        }
        let tt = &g.spec.texturetranslation;
        let tr = |t: i32| -> usize { if t <= 0 { 0 } else { tt.get(t as usize).copied().unwrap_or(t) as usize } };
        let midtex = tr(side.midtexture);
        let toptex = tr(side.toptexture);
        let bottex = tr(side.bottomtexture);
        let seglen = ((v2x - v1x).powi(2) + (v2y - v1y).powi(2)).sqrt();
        let u0 = fx(side.textureoffset) + fx(seg.offset);
        let sky = a.skyflatnum;
        let fc = fx(front.ceilingheight) - self.cz;
        let ff = fx(front.floorheight) - self.cz;
        let front_sky = front.ceilingpic == sky;
        let mut lightnum = (front.lightlevel >> 4) as i32;
        if seg.v1.y == seg.v2.y {
            lightnum -= 1;
        } else if seg.v1.x == seg.v2.x {
            lightnum += 1;
        }
        let lightnum = lightnum.clamp(0, 15) as usize;
        let plane_light = self.light_for(front.lightlevel);
        let ffl = &g.spec.flattranslation;
        let floorflat = ffl.get(front.floorpic).copied().unwrap_or(front.floorpic);
        let ceilflat = ffl.get(front.ceilingpic).copied().unwrap_or(front.ceilingpic);
        // pegging
        let rowoff = fx(side.rowoffset);
        let unpeg_bottom = line.flags & ML_DONTPEGBOTTOM != 0;
        let unpeg_top = line.flags & ML_DONTPEGTOP != 0;
        let texh = |t: usize| a.textures.get(t).map(|x| x.height as f64).unwrap_or(128.0);
        let (mut bc, mut bf, mut back_sky) = (0.0, 0.0, false);
        if let Some(b) = back {
            bc = fx(b.ceilingheight) - self.cz;
            bf = fx(b.floorheight) - self.cz;
            back_sky = b.ceilingpic == sky;
        }
        let both_sky = front_sky && back_sky;
        let bc_eff = if both_sky { fc } else { bc };
        let midmid = if back.is_none() {
            if unpeg_bottom { ff + texh(midtex) } else { fc }
        } else if unpeg_bottom {
            ff.max(bf) + texh(midtex)
        } else {
            fc.min(bc)
        } + rowoff;
        let topmid = (if unpeg_top { fc } else { bc + texh(toptex) }) + rowoff;
        let botmid = (if unpeg_bottom { fc } else { bf }) + rowoff;
        let has_upper = back.is_some() && bc_eff < fc;
        let has_lower = back.is_some() && bf > ff;
        let ceil_vis = fc > 0.0 || front_sky;
        let floor_vis = ff < 0.0 || front.floorpic == sky;
        let dz = z2 - z1;
        let ds = s2 - s1;
        for x in xa as usize..=xb as usize {
            let top = self.top[x];
            let bot = self.bot[x];
            if top > bot {
                continue;
            }
            let k = self.colk[x];
            let den = ds - k * dz;
            let mut t = if den.abs() > 1e-12 { (k * z1 - s1) / den } else { 0.0 };
            t = t.clamp(0.0, 1.0);
            let z = (z1 + t * dz).max(NEAR);
            let u = u0 + t * seglen;
            let scale = PROJ / z;
            let row = |h: f64| -> i32 { ((CY - h * scale) - 0.5).ceil() as i32 };
            let yc = row(fc);
            let yf = row(ff);
            let cmap = self.cmap_wall(lightnum, z);
            let zf = z as f32;
            // ceiling
            if ceil_vis {
                let y2 = (yc - 1).min(bot);
                if front_sky {
                    self.draw_sky_col(a, x, top, y2, zf, fb);
                } else {
                    self.draw_plane_col(a, x, top, y2, fc, ceilflat, plane_light, 0, fb);
                }
            }
            if floor_vis {
                let y1 = yf.max(top);
                if front.floorpic == sky {
                    self.draw_sky_col(a, x, y1, bot, zf, fb);
                } else {
                    self.draw_plane_col(a, x, y1, bot, ff, floorflat, plane_light, seg.frontsector as u32 + 1, fb);
                }
            }
            match back {
                None => {
                    self.draw_wall_col(a, x, yc.max(top), (yf - 1).min(bot), midtex, u, midmid, scale, cmap, zf, fb);
                    self.top[x] = 1;
                    self.bot[x] = 0;
                    self.open_cols -= 1;
                }
                Some(_) => {
                    let mut ntop = top;
                    let mut nbot = bot;
                    if ceil_vis {
                        ntop = ntop.max(yc);
                    }
                    if floor_vis {
                        nbot = nbot.min(yf - 1);
                    }
                    if has_upper {
                        let ybc = row(bc_eff);
                        let (y1, y2) = (yc.max(top), (ybc - 1).min(bot));
                        if toptex != 0 {
                            self.draw_wall_col(a, x, y1, y2, toptex, u, topmid, scale, cmap, zf, fb);
                        } else if fc > 0.0 && !front_sky {
                            self.draw_plane_col(a, x, y1, y2.min(CY as i32 - 1), fc, ceilflat, plane_light, 0, fb);
                        }
                        ntop = ntop.max(ybc);
                    }
                    if has_lower {
                        let ybf = row(bf);
                        let (y1, y2) = (ybf.max(top), (yf - 1).min(bot));
                        if bottex != 0 {
                            self.draw_wall_col(a, x, y1, y2, bottex, u, botmid, scale, cmap, zf, fb);
                        } else if ff < 0.0 {
                            self.draw_plane_col(a, x, y1.max(CY as i32), y2, ff, floorflat, plane_light, seg.frontsector as u32 + 1, fb);
                        }
                        nbot = nbot.min(ybf - 1);
                    }
                    if midtex != 0 {
                        let wt = a.textures[midtex].width.max(1);
                        let col = (u.floor() as i64).rem_euclid(wt as i64) as i32;
                        self.masked.push(Masked { x, z: zf, tex: midtex, col, texmid: midmid, light: cmap, top: ntop.max(top), bot: nbot.min(bot) });
                    }
                    if ntop > nbot {
                        self.top[x] = 1;
                        self.bot[x] = 0;
                        self.open_cols -= 1;
                    } else {
                        self.top[x] = ntop;
                        self.bot[x] = nbot;
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_wall_col(&mut self, a: &Assets, x: usize, y1: i32, y2: i32, tex: usize, u: f64, texmid: f64, scale: f64, cmap: u8, z: f32, fb: &mut [u8]) {
        if y1 > y2 || tex == 0 {
            return;
        }
        let t = &a.textures[tex];
        let (w, h) = (t.width.max(1) as i64, t.height.max(1) as i64);
        let col = (u.floor() as i64).rem_euclid(w) as usize;
        let colpix = &t.pic.pixels[col * h as usize..(col + 1) * h as usize];
        let cm = &a.colormaps[cmap as usize];
        let iscale = 1.0 / scale;
        let mut v = texmid + (y1 as f64 + 0.5 - CY) * iscale;
        let hf = h as f64;
        for y in y1..=y2 {
            let ty = (v - (v / hf).floor() * hf) as usize;
            let i = y as usize * W + x;
            fb[i] = cm[colpix[ty.min(h as usize - 1)] as usize];
            self.depth[i] = z;
            v += iscale;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_plane_col(&mut self, a: &Assets, x: usize, y1: i32, y2: i32, h: f64, flat: usize, lightnum: usize, secid: u32, fb: &mut [u8]) {
        if y1 > y2 {
            return;
        }
        let Some(fl) = a.flats.get(flat) else { return };
        let k = self.colk[x];
        let dirx = self.fwd.0 + k * self.right.0;
        let diry = self.fwd.1 + k * self.right.1;
        let ah = h.abs();
        let zl = &self.zlight[lightnum];
        for y in y1.max(0)..=y2.min(H as i32 - 1) {
            let yy = y as usize;
            // only rows on the right side of the horizon
            if (h > 0.0 && (yy as f64 + 0.5) > CY) || (h < 0.0 && (yy as f64 + 0.5) < CY) {
                continue;
            }
            let dist = ah * self.invdy[yy];
            let wx = self.cx + dist * dirx;
            let wy = self.cy + dist * diry;
            let tx = (wx.floor() as i64 & 63) as usize;
            let ty = ((-wy).floor() as i64 & 63) as usize;
            let cmap = match self.fixedcmap {
                Some(c) => c,
                None => zl[((dist / 16.0) as usize).min(127)],
            };
            let i = yy * W + x;
            fb[i] = a.colormaps[cmap as usize][fl[ty * 64 + tx] as usize];
            self.depth[i] = dist as f32;
            self.floorsec[i] = secid;
        }
    }

    fn draw_sky_col(&mut self, a: &Assets, x: usize, y1: i32, y2: i32, z: f32, fb: &mut [u8]) {
        if y1 > y2 {
            return;
        }
        let t = &a.textures[self.skytex];
        let h = t.height.max(1) as usize;
        let ang = self.viewangle.wrapping_add(xtoviewangle(x));
        let col = ((ang >> 22) as usize) % t.width.max(1) as usize;
        let colpix = &t.pic.pixels[col * h..(col + 1) * h];
        let cm = &a.colormaps[self.fixedcmap.unwrap_or(0) as usize];
        for y in y1.max(0)..=y2.min(H as i32 - 1) {
            let v = 100.0 + (y as f64 + 0.5 - CY) * 0.5;
            let ty = (v.floor() as i64).rem_euclid(h as i64) as usize;
            let i = y as usize * W + x;
            fb[i] = cm[colpix[ty] as usize];
            self.depth[i] = z;
        }
    }

    fn draw_masked(&mut self, _g: &Game, a: &Assets, fb: &mut [u8]) {
        let list = std::mem::take(&mut self.masked);
        for m in &list {
            let t = &a.textures[m.tex];
            let h = t.height as usize;
            let scale = PROJ / m.z as f64;
            let iscale = 1.0 / scale;
            // texel rows 0..h, no repeat
            let ytop = CY - m.texmid * scale;
            let y1 = ((ytop - 0.5).ceil() as i32).max(m.top).max(0);
            let y2 = (((ytop + h as f64 * scale) - 0.5).ceil() as i32 - 1).min(m.bot).min(H as i32 - 1);
            let cm = &a.colormaps[m.light as usize];
            let base = m.col as usize * h;
            for y in y1..=y2 {
                let v = m.texmid + (y as f64 + 0.5 - CY) * iscale;
                if v < 0.0 {
                    continue;
                }
                let ty = v as usize;
                if ty >= h {
                    break;
                }
                if !t.pic.opaque[base + ty] {
                    continue;
                }
                let i = y as usize * W + m.x;
                if self.depth[i] < m.z {
                    continue;
                }
                fb[i] = cm[t.pic.pixels[base + ty] as usize];
                self.depth[i] = m.z;
                self.floorsec[i] = 0;
            }
        }
        self.masked = list;
    }

    // ---------------- sprites ----------------
    fn add_sprites(&mut self, g: &Game, a: &Assets, sector: usize) {
        let lightnum = self.light_for(g.level.sectors[sector].lightlevel);
        for &id in g.level.sectors[sector].thinglist.iter().rev() {
            let Some(m) = g.try_mo(Some(id)) else { continue };
            if m.resting {
                continue;
            }
            let (sprite, frame) = racer_picture(g, id);
            self.project(g, a, id, m.x, m.y, m.z, m.angle, sprite, frame, lightnum, sector);
            // drift sparks
            if let Some(r) = m.racer {
                let rc = &g.kart.racers[r];
                if rc.drift != 0 && rc.charge >= 35 && g.leveltime % 4 == 0 {
                    let spr = if rc.charge >= 80 { SPR_BAL1 } else { SPR_PUFF };
                    let ang = m.angle.wrapping_add(crate::tables::ANG180);
                    let t = crate::game::t();
                    let px = m.x + 16 * t.cos_a(ang);
                    let py = m.y + 16 * t.sin_a(ang);
                    self.project(g, a, usize::MAX, px, py, m.z + 12 * crate::tables::FRACUNIT, 0, spr, 0x8000, lightnum, sector);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn project(&mut self, g: &Game, a: &Assets, id: usize, x: i32, y: i32, z: i32, angle: u32, sprite: u16, frame: u32, lightnum: usize, sector: usize) {
        let (ox, oy) = (fx(x) - self.cx, fx(y) - self.cy);
        let tz = ox * self.fwd.0 + oy * self.fwd.1;
        if tz < 4.0 {
            return;
        }
        let tx = ox * self.right.0 + oy * self.right.1;
        if tx.abs() > tz * 4.0 {
            return;
        }
        let Some(def) = a.sprites.get(sprite as usize) else { return };
        let fi = (frame & 0x7fff) as usize;
        let Some(sf) = def.frames.get(fi) else { return };
        let (lump, flip) = if sf.rotate {
            let ang = crate::game::t().point_to_angle((self.cx * 65536.0) as i32, (self.cy * 65536.0) as i32, x, y);
            let rot = (ang.wrapping_sub(angle).wrapping_add((crate::tables::ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        if lump < 0 {
            return;
        }
        let pic = &a.sprite_pics[lump as usize];
        let scale = PROJ / tz;
        let sx = CX + tx / tz * PROJ;
        let off = if flip { (pic.width - pic.leftoffset) as f64 } else { pic.leftoffset as f64 };
        let xl = sx - off * scale;
        let gzt = fx(z) + pic.topoffset as f64 - self.cz;
        let mo = g.try_mo(Some(id));
        let flags = mo.map(|m| m.flags).unwrap_or(0);
        let fullbright = frame & 0x8000 != 0;
        let mut cmap = if let Some(c) = self.fixedcmap {
            c
        } else if fullbright {
            0
        } else {
            self.scalelight[lightnum][((2560.0 / tz) as usize).min(47)]
        };
        if let Some(r) = mo.and_then(|m| m.racer) {
            if g.kart.racers[r].shield != 0 {
                cmap = 32;
            }
        }
        let translation = ((flags & MF_TRANSLATION) >> MF_TRANSSHIFT) as u8;
        self.vis.push(Vis {
            xl,
            tz,
            scale,
            gzt,
            pic: lump as usize,
            flip,
            cmap,
            translation,
            shadow: flags & MF_SHADOW != 0 && cmap != 32,
            body: false,
            sector,
            id: if id == usize::MAX { u32::MAX } else { id as u32 },
        });
    }

    fn draw_sprites(&mut self, g: &Game, a: &Assets, cam: &Camera, fb: &mut [u8]) {
        let body = cam.body;
        let (bx, by) = g.try_mo(Some(body)).map(|m| (fx(m.x), fx(m.y))).unwrap_or((0.0, 0.0));
        let camdist = ((bx - cam.x).powi(2) + (by - cam.y).powi(2)).sqrt();
        let mut list = std::mem::take(&mut self.vis);
        list.sort_by(|p, q| q.tz.partial_cmp(&p.tz).unwrap_or(std::cmp::Ordering::Equal));
        let mut body_vis = None;
        for (n, v) in list.iter_mut().enumerate() {
            if v.id as usize == body {
                v.body = true;
                if camdist < 24.0 {
                    continue;
                }
                body_vis = Some(*v);
                self.draw_vis(a, v, (n + 1) as u32, camdist < 48.0, false, fb);
            } else {
                self.draw_vis(a, v, (n + 1) as u32, false, false, fb);
            }
        }
        // the player is never lost
        if let Some(v) = body_vis {
            if camdist >= 48.0 {
                let n = list.iter().position(|x| x.body).unwrap() + 1;
                self.draw_vis(a, &v, n as u32, false, true, fb);
            }
        }
        self.vis = list;
    }

    fn draw_vis(&mut self, a: &Assets, v: &Vis, owner: u32, checker_only: bool, lost_pass: bool, fb: &mut [u8]) {
        let pic = &a.sprite_pics[v.pic];
        let (pw, ph) = (pic.width as f64, pic.height as f64);
        let x1 = ((v.xl - 0.5).ceil().max(0.0)) as i64;
        let x2 = ((v.xl + pw * v.scale - 0.5).ceil() as i64 - 1).min(W as i64 - 1);
        let ytop = CY - v.gzt * v.scale;
        let y1 = ((ytop - 0.5).ceil().max(0.0)) as i64;
        let y2 = ((ytop + ph * v.scale - 0.5).ceil() as i64 - 1).min(H as i64 - 1);
        if x1 > x2 || y1 > y2 {
            return;
        }
        let iscale = 1.0 / v.scale;
        let cm = &a.colormaps[v.cmap as usize];
        let shadowmap = &a.colormaps[6];
        let trans = if v.translation > 0 { Some(&a.translations[(v.translation - 1) as usize]) } else { None };
        let zf = v.tz as f32;
        let own = v.sector as u32 + 1;
        for x in x1..=x2 {
            let mut tcol = ((x as f64 + 0.5 - v.xl) * iscale) as i32;
            tcol = tcol.clamp(0, pic.width - 1);
            if v.flip {
                tcol = pic.width - 1 - tcol;
            }
            let base = tcol as usize * pic.height as usize;
            for y in y1..=y2 {
                let ty = ((y as f64 + 0.5 - ytop) * iscale) as i32;
                if ty < 0 || ty >= pic.height {
                    continue;
                }
                let si = base + ty as usize;
                if !pic.opaque[si] {
                    continue;
                }
                let i = y as usize * W + x as usize;
                let checker = (x + y) & 1 == 0;
                if lost_pass {
                    if self.owner[i] == owner || !checker {
                        continue;
                    }
                } else {
                    let visible = self.depth[i] >= zf || self.floorsec[i] == own;
                    if !visible {
                        continue;
                    }
                    if checker_only && !checker {
                        continue;
                    }
                }
                if v.shadow && !lost_pass {
                    fb[i] = shadowmap[fb[i] as usize];
                } else {
                    let mut c = pic.pixels[si];
                    if let Some(t) = trans {
                        c = t[c as usize];
                    }
                    fb[i] = cm[c as usize];
                }
                self.owner[i] = owner;
            }
        }
    }
}

pub fn xtoviewangle(x: usize) -> u32 {
    let k = (x as f64 + 0.5 - CX) / PROJ;
    let a = -(k.atan());
    (a / std::f64::consts::TAU * 4294967296.0) as i64 as u32
}

pub fn sky_texture(g: &Game) -> usize {
    let name = match g.gamemode {
        crate::game::GameMode::Commercial => {
            if g.gamemap < 12 {
                "SKY1"
            } else if g.gamemap < 21 {
                "SKY2"
            } else {
                "SKY3"
            }
        }
        _ => match g.gameepisode {
            1 => "SKY1",
            2 => "SKY2",
            3 => "SKY3",
            _ => "SKY4",
        },
    };
    g.assets.texture_num(name).max(0) as usize
}

/// The picture of a racer (§7) or the state's picture.
pub fn racer_picture(g: &Game, id: usize) -> (u16, u32) {
    let m = g.mo(id);
    let Some(r) = m.racer else { return (m.sprite, m.frame) };
    let rc = &g.kart.racers[r];
    let info = &g.mobjinfo[m.typ];
    let st = |s: u16| {
        let s = &g.states[s as usize];
        (s.sprite, s.frame)
    };
    if rc.spin != 0 && info.painstate != 0 {
        return st(info.painstate);
    }
    if let Some(t) = rc.fired_tic {
        if g.leveltime - t < 8 {
            let s = if info.missilestate != 0 { info.missilestate } else { info.meleestate };
            if s != 0 {
                return st(s);
            }
        }
    }
    let (f, _) = g.racer_fg(id);
    if f.abs() < 65536 || info.seestate == 0 {
        return st(info.spawnstate);
    }
    // the loop that begins at the see-state
    let mut list = vec![info.seestate];
    let mut s = g.states[info.seestate as usize].next;
    while s != info.seestate && s != 0 && list.len() < 16 && !list.contains(&s) {
        list.push(s);
        s = g.states[s as usize].next;
    }
    st(list[((g.leveltime / 2) as usize) % list.len()])
}
