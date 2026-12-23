//! Software renderer: draws a World into an 8-bit paletted frame. Independent of the window.
pub mod automap;
pub mod camera;
pub mod hud;
pub mod kart;

use crate::game::{MKind, World};
use crate::gfx::{Gfx, Pic};
use crate::level::{Level, ML_DONTPEGBOTTOM, ML_DONTPEGTOP};
use std::f64::consts::PI;

pub struct Frame {
    pub w: usize,
    pub h: usize,
    pub pix: Vec<u8>,
    pub depth: Vec<f32>,
}

impl Frame {
    pub fn new(w: usize, h: usize) -> Frame {
        Frame { w, h, pix: vec![0; w * h], depth: vec![f32::INFINITY; w * h] }
    }
    /// Convert to RGB with a palette.
    pub fn to_rgb(&self, pal: &[[u8; 3]; 256]) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.w * self.h * 3);
        for &p in &self.pix {
            out.extend_from_slice(&pal[p as usize]);
        }
        out
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct View {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub angle: f64,
    /// horizon offset in pixels (positive = look down)
    pub pitch: f64,
}

struct Masked {
    x: usize,
    top: i32,
    bot: i32,
    z: f32,
    tex: usize,
    u: i32,
    tex_top_z: f32,
    light: usize,
}

pub struct Renderer {
    pub w: usize,
    pub h: usize,
    focal: f32,
    cx: f32,
    cy: f32,
    top_clip: Vec<i32>,
    bot_clip: Vec<i32>,
    col_tan: Vec<f32>,
    masked: Vec<Masked>,
    view: View,
    fwd: (f32, f32),
    right: (f32, f32),
    vz: f32,
    pub tic: u32,
    pub seen_sectors: Vec<bool>,
    full_cols: usize,
    pub sky_tex: usize,
}

pub const NUMCOLORMAPS: i32 = 32;

/// Light level + distance -> colormap index, after DOOM's diminishing light.
pub fn light_index(light: i32, z: f32, extra: i32) -> usize {
    let lightnum = ((light >> 4) + extra).clamp(0, 15);
    let startmap = (15 - lightnum) * 4;
    (startmap as f32 - 1280.0 / z.max(1.0)).clamp(0.0, 31.0) as usize
}

impl Renderer {
    pub fn new(w: usize, h: usize) -> Renderer {
        let focal = w as f32 / 2.0;
        let cx = w as f32 / 2.0;
        Renderer {
            w,
            h,
            focal,
            cx,
            cy: h as f32 / 2.0,
            top_clip: vec![0; w],
            bot_clip: vec![h as i32; w],
            col_tan: (0..w).map(|x| (x as f32 + 0.5 - cx) / focal).collect(),
            masked: Vec::new(),
            view: View::default(),
            fwd: (1.0, 0.0),
            right: (0.0, -1.0),
            vz: 0.0,
            tic: 0,
            seen_sectors: Vec::new(),
            full_cols: 0,
            sky_tex: 0,
        }
    }

    fn to_view(&self, x: f64, y: f64) -> (f32, f32) {
        let rx = (x - self.view.x) as f32;
        let ry = (y - self.view.y) as f32;
        (rx * self.fwd.0 + ry * self.fwd.1, rx * self.right.0 + ry * self.right.1)
    }

    pub fn render(&mut self, f: &mut Frame, gfx: &Gfx, world: &World, view: View) {
        let lv = &world.level;
        self.view = view;
        self.cy = self.h as f32 / 2.0 + view.pitch as f32;
        self.fwd = (view.angle.cos() as f32, view.angle.sin() as f32);
        self.right = (view.angle.sin() as f32, -view.angle.cos() as f32);
        self.vz = view.z as f32;
        for x in 0..self.w {
            self.top_clip[x] = 0;
            self.bot_clip[x] = self.h as i32;
        }
        self.full_cols = 0;
        self.masked.clear();
        self.seen_sectors = vec![false; lv.sectors.len()];
        f.depth.iter_mut().for_each(|d| *d = f32::INFINITY);
        f.pix.iter_mut().for_each(|p| *p = 0);
        if !lv.nodes.is_empty() {
            self.bsp(f, gfx, world, lv.nodes.len() - 1);
        } else if !lv.subsectors.is_empty() {
            self.subsector(f, gfx, world, 0);
        }
        // masked mid textures
        let masked = std::mem::take(&mut self.masked);
        for m in &masked {
            self.draw_masked_col(f, gfx, m);
        }
        self.masked = masked;
        self.draw_things(f, gfx, world);
    }

    fn bsp(&mut self, f: &mut Frame, gfx: &Gfx, world: &World, n: usize) {
        let lv = &world.level;
        let node = &lv.nodes[n];
        let side = Level::point_on_side(self.view.x, self.view.y, node);
        for (i, s) in [side, side ^ 1].iter().enumerate() {
            if self.full_cols >= self.w {
                return;
            }
            if i == 1 && !self.bbox_visible(&node.bbox[*s]) {
                continue;
            }
            let c = node.child[*s];
            if c & 0x8000 != 0 {
                self.subsector(f, gfx, world, (c & 0x7fff) as usize);
            } else {
                self.bsp(f, gfx, world, c as usize);
            }
        }
    }

    fn bbox_visible(&self, b: &[f64; 4]) -> bool {
        // b: top, bottom, left, right
        let (top, bot, left, right) = (b[0], b[1], b[2], b[3]);
        let (vx, vy) = (self.view.x, self.view.y);
        if vx >= left - 1.0 && vx <= right + 1.0 && vy >= bot - 1.0 && vy <= top + 1.0 {
            return true;
        }
        let corners = [(left, top), (right, top), (left, bot), (right, bot)];
        // angular extent around the box centre direction
        let (cxw, cyw) = ((left + right) / 2.0, (top + bot) / 2.0);
        let base = (cyw - vy).atan2(cxw - vx);
        let mut amin = f64::MAX;
        let mut amax = f64::MIN;
        for (x, y) in corners {
            let a = crate::game::norm_angle((y - vy).atan2(x - vx) - base);
            amin = amin.min(a);
            amax = amax.max(a);
        }
        // relative to view angle
        let rel_min = crate::game::norm_angle(base + amin - self.view.angle);
        let rel_max = rel_min + (amax - amin);
        let half = (self.w as f64 / 2.0 / self.focal as f64).atan() + 0.02;
        // visible range of angles is [-half, half] (left positive)
        let (lo, hi) = (rel_min, rel_max);
        let overlaps = |lo: f64, hi: f64| hi >= -half && lo <= half;
        let (lo2, hi2) = if overlaps(lo, hi) {
            (lo, hi)
        } else if overlaps(lo - 2.0 * PI, hi - 2.0 * PI) {
            (lo - 2.0 * PI, hi - 2.0 * PI)
        } else if overlaps(lo + 2.0 * PI, hi + 2.0 * PI) {
            (lo + 2.0 * PI, hi + 2.0 * PI)
        } else {
            return false;
        };
        let (lo2, hi2) = (lo2.max(-half + 0.001), hi2.min(half - 0.001));
        // angle a (left positive) maps to screen x = cx - tan(a)*focal
        let x1 = (self.cx - (hi2.tan() as f32) * self.focal).floor().max(0.0) as usize;
        let x2 = ((self.cx - (lo2.tan() as f32) * self.focal).ceil() as usize).min(self.w - 1);
        for x in x1..=x2 {
            if self.top_clip[x] < self.bot_clip[x] {
                return true;
            }
        }
        false
    }

    fn subsector(&mut self, f: &mut Frame, gfx: &Gfx, world: &World, ss: usize) {
        let lv = &world.level;
        let sub = &lv.subsectors[ss];
        self.seen_sectors[sub.sector] = true;
        for s in sub.first..sub.first + sub.count {
            self.seg(f, gfx, world, s);
        }
    }

    fn seg(&mut self, f: &mut Frame, gfx: &Gfx, world: &World, si: usize) {
        let lv = &world.level;
        let seg = &lv.segs[si];
        let a = lv.verts[seg.v1];
        let b = lv.verts[seg.v2];
        // back face cull: viewer must be on the right side of v1->v2
        let cross = (self.view.x - a.x) * (b.y - a.y) - (self.view.y - a.y) * (b.x - a.x);
        if cross <= 0.0 {
            return;
        }
        let (mut z1, mut s1) = self.to_view(a.x, a.y);
        let (mut z2, mut s2) = self.to_view(b.x, b.y);
        let seglen = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt() as f32;
        let mut u1 = 0.0f32;
        let mut u2 = seglen;
        const NEAR: f32 = 2.0;
        if z1 < NEAR && z2 < NEAR {
            return;
        }
        if z1 < NEAR {
            let t = (NEAR - z1) / (z2 - z1);
            s1 += (s2 - s1) * t;
            u1 += (u2 - u1) * t;
            z1 = NEAR;
        } else if z2 < NEAR {
            let t = (NEAR - z2) / (z1 - z2);
            s2 += (s1 - s2) * t;
            u2 += (u1 - u2) * t;
            z2 = NEAR;
        }
        let sx1 = self.cx + s1 * self.focal / z1;
        let sx2 = self.cx + s2 * self.focal / z2;
        if sx2 <= sx1 {
            return;
        }
        let x1 = (sx1 - 0.5).ceil().max(0.0) as i32;
        let x2 = ((sx2 - 0.5).ceil() as i32 - 1).min(self.w as i32 - 1);
        if x1 > x2 {
            return;
        }
        let line = &lv.lines[seg.line];
        let side = &lv.sides[seg.sidedef];
        let front = &lv.sectors[seg.front];
        let back = seg.back.map(|b| &lv.sectors[b]);
        let sky = gfx.sky_flat;
        let mut fceil = front.ceil as f32;
        let ffloor = front.floor as f32;
        let (bceil, bfloor) = match back {
            Some(b) => (b.ceil as f32, b.floor as f32),
            None => (0.0, 0.0),
        };
        if let Some(b) = back {
            if front.ceilpic == sky && b.ceilpic == sky {
                fceil = bceil;
            }
        }
        let draw_ceil = (front.ceil as f32) > self.vz || front.ceilpic == sky;
        let draw_floor = ffloor < self.vz;
        let xoff = (side.xoff + seg.offset) as f32;
        let yoff = side.yoff as f32;
        let tic = self.tic;
        let scroll = if line.special == 48 { tic as f32 } else { 0.0 };
        // texture anchors (world z of texture row 0)
        let midtex = gfx.tex_anim[side.mid.min(gfx.tex_anim.len() - 1)];
        let toptex = gfx.tex_anim[side.top.min(gfx.tex_anim.len() - 1)];
        let bottex = gfx.tex_anim[side.bottom.min(gfx.tex_anim.len() - 1)];
        let mut midtex_sw = midtex;
        let mut toptex_sw = toptex;
        let mut bottex_sw = bottex;
        if world.switched_lines.contains(&seg.line) {
            if let Some(&t) = gfx.switch_pairs.get(&midtex) {
                midtex_sw = t;
            }
            if let Some(&t) = gfx.switch_pairs.get(&toptex) {
                toptex_sw = t;
            }
            if let Some(&t) = gfx.switch_pairs.get(&bottex) {
                bottex_sw = t;
            }
        }
        let th = |t: usize| gfx.textures.get(t).map(|t| t.h as f32).unwrap_or(128.0);
        let one_sided = back.is_none();
        let mid_top_z = if one_sided {
            if line.flags & ML_DONTPEGBOTTOM != 0 {
                ffloor + th(midtex_sw)
            } else {
                fceil
            }
        } else {
            0.0
        };
        let top_top_z = if line.flags & ML_DONTPEGTOP != 0 { fceil } else { bceil + th(toptex_sw) };
        let bot_top_z = if line.flags & ML_DONTPEGBOTTOM != 0 { fceil } else { bfloor };
        let iz1 = 1.0 / z1;
        let iz2 = 1.0 / z2;
        let uz1 = u1 * iz1;
        let uz2 = u2 * iz2;
        let dsx = sx2 - sx1;
        let light = front.light;
        // light fake contrast like DOOM: horizontal walls darker, vertical lighter
        let extra = if (a.y - b.y).abs() < 0.01 {
            -1
        } else if (a.x - b.x).abs() < 0.01 {
            1
        } else {
            0
        };
        let ceilpic = gfx.flat_anim[front.ceilpic.min(gfx.flat_anim.len() - 1)];
        let floorpic = gfx.flat_anim[front.floorpic.min(gfx.flat_anim.len() - 1)];
        let h = self.h as i32;
        for x in x1..=x2 {
            let xu = x as usize;
            let ct = self.top_clip[xu];
            let cb = self.bot_clip[xu];
            if ct >= cb {
                continue;
            }
            let alpha = ((x as f32 + 0.5 - sx1) / dsx).clamp(0.0, 1.0);
            let iz = iz1 + (iz2 - iz1) * alpha;
            let z = 1.0 / iz;
            let u = ((uz1 + (uz2 - uz1) * alpha) * z + xoff + scroll) as i32;
            let scale = self.focal * iz;
            let yc = |hgt: f32| -> f32 { self.cy - (hgt - self.vz) * scale };
            let ytop = (yc(fceil) - 0.5).ceil() as i32;
            let ybot = (yc(ffloor) - 0.5).ceil() as i32; // first row below the wall
            let li = light_index(light, z, extra);
            // ceiling
            if draw_ceil {
                let y0 = ct;
                let y1 = ytop.min(cb);
                if y1 > y0 {
                    self.draw_plane_col(f, gfx, xu, y0, y1, front.ceil as f32, ceilpic, light, front.ceilpic == sky);
                }
            }
            // floor
            if draw_floor {
                let y0 = ybot.max(ct);
                let y1 = cb;
                if y1 > y0 {
                    self.draw_plane_col(f, gfx, xu, y0, y1, ffloor, floorpic, light, false);
                }
            }
            if one_sided {
                let y0 = ytop.max(ct);
                let y1 = ybot.min(cb);
                if y1 > y0 {
                    self.draw_wall_col(f, gfx, xu, y0, y1, z, midtex_sw, u, mid_top_z + yoff, li, true);
                }
                self.top_clip[xu] = h;
                self.bot_clip[xu] = 0;
                self.full_cols += 1;
                continue;
            }
            // two sided
            let mut nt = ct;
            let mut nb = cb;
            if bceil < fceil {
                let yb = (yc(bceil) - 0.5).ceil() as i32;
                let y0 = ytop.max(ct);
                let y1 = yb.min(cb);
                if y1 > y0 && toptex_sw != 0 {
                    self.draw_wall_col(f, gfx, xu, y0, y1, z, toptex_sw, u, top_top_z + yoff, li, true);
                }
                nt = nt.max(yb.max(ytop));
            } else if draw_ceil {
                nt = nt.max(ytop);
            }
            if bfloor > ffloor {
                let yb = (yc(bfloor) - 0.5).ceil() as i32;
                let y0 = yb.max(ct);
                let y1 = ybot.min(cb);
                if y1 > y0 && bottex_sw != 0 {
                    self.draw_wall_col(f, gfx, xu, y0, y1, z, bottex_sw, u, bot_top_z + yoff, li, true);
                }
                nb = nb.min(yb.min(ybot));
            } else if draw_floor {
                nb = nb.min(ybot);
            }
            if midtex_sw != 0 && side.mid != 0 {
                let t = &gfx.textures[midtex_sw];
                let top_z = if line.flags & ML_DONTPEGBOTTOM != 0 { ffloor.max(bfloor) + t.h as f32 } else { fceil.min(bceil) } + yoff;
                self.masked.push(Masked { x: xu, top: nt.max(ct), bot: nb.min(cb), z, tex: midtex_sw, u, tex_top_z: top_z, light: li });
            }
            // closed doors etc.
            if bceil <= bfloor || bceil <= ffloor || bfloor >= fceil {
                nt = h;
                nb = 0;
            }
            if nt >= nb && ct < cb {
                self.full_cols += 1;
            }
            self.top_clip[xu] = nt;
            self.bot_clip[xu] = nb;
        }
    }

    fn draw_wall_col(&self, f: &mut Frame, gfx: &Gfx, x: usize, y0: i32, y1: i32, z: f32, tex: usize, u: i32, top_z: f32, li: usize, write_depth: bool) {
        let Some(t) = gfx.textures.get(tex) else { return };
        if tex == 0 {
            return;
        }
        let cm = &gfx.colormaps[li];
        let tw = t.w;
        let thh = t.h;
        let col = u.rem_euclid(tw) as usize;
        let colpix = &t.pix[col * thh as usize..(col + 1) * thh as usize];
        let step = z / self.focal;
        let mut v = top_z - self.vz + (y0 as f32 + 0.5 - self.cy) * step;
        for y in y0..y1 {
            let tv = (v.floor() as i32).rem_euclid(thh) as usize;
            let o = y as usize * f.w + x;
            f.pix[o] = cm[colpix[tv] as usize];
            if write_depth {
                f.depth[o] = z;
            }
            v += step;
        }
    }

    fn draw_masked_col(&self, f: &mut Frame, gfx: &Gfx, m: &Masked) {
        let t = &gfx.textures[m.tex];
        let cm = &gfx.colormaps[m.light];
        let col = m.u.rem_euclid(t.w) as usize;
        let step = m.z / self.focal;
        let mut v = m.tex_top_z - self.vz + (m.top as f32 + 0.5 - self.cy) * step;
        for y in m.top.max(0)..m.bot.min(self.h as i32) {
            let vi = v.floor() as i32;
            v += step;
            if vi < 0 || vi >= t.h {
                continue;
            }
            let ti = col * t.h as usize + vi as usize;
            if t.mask[ti] == 0 {
                continue;
            }
            let o = y as usize * f.w + m.x;
            if m.z < f.depth[o] {
                f.pix[o] = cm[t.pix[ti] as usize];
                f.depth[o] = m.z;
            }
        }
    }

    fn draw_plane_col(&self, f: &mut Frame, gfx: &Gfx, x: usize, y0: i32, y1: i32, height: f32, flat: usize, light: i32, is_sky: bool) {
        if is_sky {
            self.draw_sky_col(f, gfx, x, y0, y1);
            return;
        }
        let Some(fl) = gfx.flats.get(flat) else { return };
        let dh = height - self.vz;
        let t = self.col_tan[x];
        let (fx, fy) = self.fwd;
        let (rx, ry) = self.right;
        let dirx = fx + rx * t;
        let diry = fy + ry * t;
        let vx = self.view.x as f32;
        let vy = self.view.y as f32;
        let lightnum = (light >> 4).clamp(0, 15);
        let startmap = ((15 - lightnum) * 4) as f32;
        for y in y0.max(0)..y1.min(self.h as i32) {
            let dy = self.cy - (y as f32 + 0.5);
            if dy.abs() < 0.01 {
                continue;
            }
            let z = dh * self.focal / dy;
            if z <= 0.0 {
                continue;
            }
            let wx = vx + dirx * z;
            let wy = vy + diry * z;
            let tx = (wx.floor() as i32) & 63;
            let ty = ((-wy).floor() as i32) & 63;
            let li = (startmap - 1280.0 / z.max(1.0)).clamp(0.0, 31.0) as usize;
            let o = y as usize * f.w + x;
            f.pix[o] = gfx.colormaps[li][fl[(ty * 64 + tx) as usize] as usize];
            f.depth[o] = z;
        }
    }

    fn draw_sky_col(&self, f: &mut Frame, gfx: &Gfx, x: usize, y0: i32, y1: i32) {
        let tex = gfx.textures.get(self.sky_tex(gfx));
        let Some(t) = tex else { return };
        let ang = self.view.angle + (-(self.col_tan[x] as f64)).atan();
        // 1024 sky columns per full turn, like DOOM
        let col = ((-ang / (2.0 * PI) * 1024.0).floor() as i32).rem_euclid(t.w) as usize;
        let s = self.h as f32 / 200.0;
        for y in y0.max(0)..y1.min(self.h as i32) {
            let v = (100.0 + (y as f32 + 0.5 - self.cy) / s).floor() as i32;
            let v = v.clamp(0, t.h - 1) as usize;
            let o = y as usize * f.w + x;
            f.pix[o] = t.pix[col * t.h as usize + v];
            f.depth[o] = 1e9;
        }
    }

    fn sky_tex(&self, gfx: &Gfx) -> usize {
        self.sky_tex.min(gfx.textures.len().saturating_sub(1))
    }

    // ------------------------------------------------------------------ things
    /// Project a world point; returns (screen x, screen y, depth)
    pub fn project(&self, x: f64, y: f64, z: f64) -> Option<(f32, f32, f32)> {
        let (dz, s) = self.to_view(x, y);
        if dz < 4.0 {
            return None;
        }
        Some((self.cx + s * self.focal / dz, self.cy - (z as f32 - self.vz) * self.focal / dz, dz))
    }

    /// Draw a sprite picture standing at world position. `scale` scales the picture,
    /// `clip_z` hides the parts below that world height.
    pub fn draw_sprite(&self, f: &mut Frame, gfx: &Gfx, pic: &Pic, flip: bool, x: f64, y: f64, z: f64, scale: f32, li: usize, clip_z: Option<f64>, bias: f32) {
        let (dz, s) = self.to_view(x, y);
        if dz < 4.0 {
            return;
        }
        let ps = self.focal / dz * scale; // pixels per texel
        let left = if flip { pic.w - pic.left } else { pic.left } as f32;
        let sx0 = self.cx + s * self.focal / dz - left * ps;
        let sy0 = self.cy - (z as f32 + pic.top as f32 * scale - self.vz) * self.focal / dz;
        let x0 = sx0.max(0.0).ceil() as i32;
        let x1 = ((sx0 + pic.w as f32 * ps).ceil() as i32).min(self.w as i32);
        let y0 = sy0.max(0.0).ceil() as i32;
        let mut y1 = ((sy0 + pic.h as f32 * ps).ceil() as i32).min(self.h as i32);
        if let Some(cz) = clip_z {
            let yc = (self.cy - (cz as f32 - self.vz) * self.focal / dz).ceil() as i32;
            y1 = y1.min(yc);
        }
        let cm = &gfx.colormaps[li];
        let depth = dz - bias;
        for sx in x0..x1 {
            let mut tx = ((sx as f32 + 0.5 - sx0) / ps) as i32;
            if tx < 0 || tx >= pic.w {
                continue;
            }
            if flip {
                tx = pic.w - 1 - tx;
            }
            let colo = (tx * pic.h) as usize;
            for sy in y0..y1 {
                let ty = ((sy as f32 + 0.5 - sy0) / ps) as i32;
                if ty < 0 || ty >= pic.h {
                    continue;
                }
                let ti = colo + ty as usize;
                if pic.mask[ti] == 0 {
                    continue;
                }
                let o = sy as usize * f.w + sx as usize;
                if depth < f.depth[o] {
                    f.pix[o] = cm[pic.pix[ti] as usize];
                }
            }
        }
    }

    fn sprite_rot(&self, gfx: &Gfx, sprite: usize, frame: u32, tx: f64, ty: f64, tangle: f64) -> Option<(usize, bool)> {
        let frames = gfx.sprites.get(sprite)?;
        let fr = frames.get((frame & 0x7fff) as usize)?;
        if !fr.present {
            return None;
        }
        let rot = if fr.rotate {
            let a = (ty - self.view.y).atan2(tx - self.view.x);
            let r = crate::game::norm_angle(a - tangle + PI + PI / 8.0);
            let r = if r < 0.0 { r + 2.0 * PI } else { r };
            ((r / (PI / 4.0)).floor() as usize) & 7
        } else {
            0
        };
        let sr = fr.rots[rot];
        Some((sr.pic, sr.flip))
    }

    fn draw_things(&mut self, f: &mut Frame, gfx: &Gfx, world: &World) {
        let info = &world.info;
        let lv = &world.level;
        for m in &world.mobjs {
            if m.kind == MKind::TeleDest {
                continue;
            }
            if m.kind == MKind::Pack && m.respawn > 0 {
                continue;
            }
            if !self.seen_sectors.get(m.sector).copied().unwrap_or(false) {
                continue;
            }
            let st = &info.states[m.state];
            let Some((pi, flip)) = self.sprite_rot(gfx, st.sprite, st.frame, m.x, m.y, m.angle) else { continue };
            let pic = &gfx.sprite_pics[pi];
            let (dz, _) = self.to_view(m.x, m.y);
            if dz < 4.0 || dz > 6000.0 {
                continue;
            }
            let bright = st.frame & 0x8000 != 0 || matches!(m.kind, MKind::Pack);
            let sec = &lv.sectors[m.sector];
            let li = if bright { 0 } else { light_index(sec.light, dz, 0) };
            let mut z = m.z;
            if m.kind == MKind::Pack {
                z += 10.0 + ((self.tic as f64 + m.x) * 0.15).sin() * 4.0;
            }
            if matches!(m.kind, MKind::Rocket | MKind::Plasma) || (m.kind == MKind::Fx && m.flags & crate::info::mf::MISSILE == 0 && matches!(info.mobjs[m.mtype].name.as_str(), "MT_ROCKET" | "MT_PLASMA")) {
                z -= pic.h as f64 / 2.0;
            }
            let scale = if m.kind == MKind::Slick { 1.3 } else { 1.0 };
            self.draw_sprite(f, gfx, pic, flip, m.x, m.y, z, scale, li, None, 8.0);
        }
        // karts squeezed in between the chase camera and the followed kart (0)
        // would fill the screen: leave them out
        let follow_dz = world.karts.first().map(|k| self.to_view(k.x, k.y).0).unwrap_or(0.0);
        for (i, k) in world.karts.iter().enumerate() {
            if i > 0 {
                let (dz, _) = self.to_view(k.x, k.y);
                if dz < 100.0 && dz < follow_dz - 8.0 {
                    continue;
                }
            }
            if !self.seen_sectors.get(k.sector).copied().unwrap_or(false) {
                let (dz, _) = self.to_view(k.x, k.y);
                if dz > 300.0 {
                    continue;
                }
            }
            kart::draw_kart(self, f, gfx, world, k);
        }
        for p in &world.particles {
            if let Some((sx, sy, dz)) = self.project(p.x, p.y, p.z) {
                if dz < 24.0 {
                    continue;
                }
                // small round blobs with a darker rim; never bigger than a few pixels
                let r = (p.size as f32 * self.focal / dz).clamp(0.8, 3.5);
                let rim = gfx.colormaps.get(10).map(|c| c[p.color as usize]).unwrap_or(p.color);
                let (x0, x1) = ((sx - r).floor() as i32, (sx + r).ceil() as i32);
                let (y0, y1) = ((sy - r).floor() as i32, (sy + r).ceil() as i32);
                for y in y0.max(0)..y1.min(self.h as i32) {
                    for x in x0.max(0)..x1.min(self.w as i32) {
                        let (dx, dy) = (x as f32 + 0.5 - sx, y as f32 + 0.5 - sy);
                        let d2 = dx * dx + dy * dy;
                        if d2 > r * r {
                            continue;
                        }
                        let o = y as usize * f.w + x as usize;
                        if dz < f.depth[o] {
                            f.pix[o] = if r > 1.5 && d2 > (r - 1.0) * (r - 1.0) { rim } else { p.color };
                        }
                    }
                }
            }
        }
    }

    pub fn view(&self) -> View {
        self.view
    }
    pub fn focal(&self) -> f32 {
        self.focal
    }
    pub fn vz(&self) -> f32 {
        self.vz
    }
    pub fn cxy(&self) -> (f32, f32) {
        (self.cx, self.cy)
    }
    pub fn to_view_pub(&self, x: f64, y: f64) -> (f32, f32) {
        self.to_view(x, y)
    }
}

