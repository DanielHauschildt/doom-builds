//! The 3D view: BSP traversal, wall columns, visplanes, sprites and masked
//! walls, in the manner of the original renderer (floating point).

use super::Frame;
use crate::assets::{Assets, Picture};
use crate::fixed::*;
use crate::game::level::*;
use crate::game::world::{Role, World};
use crate::info::*;

pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub angle: Angle,
    /// vertical shear in pixels (positive looks down)
    pub pitch: f32,
    pub extralight: i32,
    /// mobj hidden from view (none in third person)
    pub hide: Option<usize>,
}

/// Per-kart look used for kart mobjs.
#[derive(Clone, Default)]
pub struct KartLook {
    pub color: usize,
    pub rider_sprite: usize,
    pub rider_frame: i32,
    pub body_angle: Angle,
    pub flame: bool,
    pub sparks: u8,
    pub hidden: bool,
    pub shadow: bool,
}

#[derive(Clone)]
struct Visplane {
    height: f32,
    pic: usize,
    light: i32,
    minx: i32,
    maxx: i32,
    top: Vec<u16>,
    bottom: Vec<u16>,
}

const NOTOP: u16 = 0xffff;

#[derive(Clone)]
struct DrawSeg {
    x1: i32,
    x2: i32,
    depth_lo: f32,
    depth_hi: f32,
    silhouette: u8,
    bsilheight: f32,
    tsilheight: f32,
    sprtop: Option<usize>,    // offset into openings (index x - x1)
    sprbottom: Option<usize>, // offset into openings
    masked: Option<MaskedInfo>,
    seg_v1: (f32, f32),
    seg_v2: (f32, f32),
}

#[derive(Clone)]
struct MaskedInfo {
    texture: usize,
    texturemid: f32,
    light: i32,
    cols: usize, // offset into masked_cols (u, depth) per column
}

#[derive(Clone)]
struct VisSprite {
    x1: i32,
    x2: i32,
    depth: f32,
    gx: f32,
    gy: f32,
    gz: f32,
    gzt: f32,
    startu: f32,
    ustep: f32,
    pic: PicRef,
    light: i32, // colormap index, -1 = fuzz
    order: u32,
    translucent_dim: bool,
}

#[derive(Clone, Copy)]
enum PicRef {
    Sprite(usize),
    Kart(usize, usize),
    Spark(usize),
}

const SIL_BOTTOM: u8 = 1;
const SIL_TOP: u8 = 2;

pub struct ViewRenderer {
    pub w: usize,
    pub h: usize,
    centerx: f32,
    centery: f32,
    proj_x: f32,
    proj_y: f32,
    ceilingclip: Vec<i32>,
    floorclip: Vec<i32>,
    solidsegs: Vec<(i32, i32)>,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i32>,
    masked_cols: Vec<(f32, f32)>,
    planes: Vec<Visplane>,
    sprites: Vec<VisSprite>,
    spanstart: Vec<i32>,
    sector_done: Vec<u32>,
    frame_no: u32,
    // view
    vx: f32,
    vy: f32,
    vz: f32,
    vcos: f32,
    vsin: f32,
    vangle: Angle,
    extralight: i32,
    sky_tex: usize,
    pub kart_pics: Vec<Vec<Picture>>,
    pub spark_pics: Vec<Picture>,
}

#[inline]
fn wall_light_index(lightnum: i32, depth: f32) -> i32 {
    let ln = lightnum.clamp(0, 15);
    let startmap = (15 - ln) * 4;
    let s = 160.0 / depth.max(0.01);
    let j = ((s * 16.0) as i32).min(47);
    (startmap - j / 2).clamp(0, 31)
}

#[inline]
fn plane_light_index(lightnum: i32, depth: f32) -> i32 {
    let ln = lightnum.clamp(0, 15);
    let startmap = (15 - ln) * 4;
    let j = ((depth / 16.0) as i32).clamp(0, 127);
    let scale = 160 / (j + 1);
    (startmap - scale / 2).clamp(0, 31)
}

impl ViewRenderer {
    pub fn new(w: usize, h: usize, palette: &[u8; 768]) -> ViewRenderer {
        let mut r = ViewRenderer {
            w,
            h,
            centerx: w as f32 / 2.0,
            centery: h as f32 / 2.0,
            proj_x: w as f32 / 2.0,
            proj_y: w as f32 / 2.0 * (h as f32 / w as f32) / 0.625,
            ceilingclip: vec![-1; w],
            floorclip: vec![h as i32; w],
            solidsegs: Vec::new(),
            drawsegs: Vec::new(),
            openings: Vec::new(),
            masked_cols: Vec::new(),
            planes: Vec::new(),
            sprites: Vec::new(),
            spanstart: vec![0; h],
            sector_done: Vec::new(),
            frame_no: 0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            vcos: 1.0,
            vsin: 0.0,
            vangle: 0,
            extralight: 0,
            sky_tex: 0,
            kart_pics: Vec::new(),
            spark_pics: Vec::new(),
        };
        r.kart_pics = super::kartgfx::build_kart_pics(palette);
        r.spark_pics = super::kartgfx::build_spark_pics(palette);
        r
    }

    pub fn render(&mut self, fb: &mut Frame, world: &World, assets: &Assets, cam: &Camera, looks: &[KartLook], sky_name: &str) {
        self.frame_no = self.frame_no.wrapping_add(1);
        self.vx = cam.x;
        self.vy = cam.y;
        self.vz = cam.z;
        self.vangle = cam.angle;
        let a = cam.angle as f64 * std::f64::consts::PI * 2.0 / 4294967296.0;
        self.vcos = a.cos() as f32;
        self.vsin = a.sin() as f32;
        // positive pitch looks down: the horizon moves up
        self.centery = self.h as f32 / 2.0 - cam.pitch;
        self.extralight = cam.extralight;
        self.sky_tex = assets.texture_index.get(sky_name).copied().unwrap_or(0);
        for x in 0..self.w {
            self.ceilingclip[x] = -1;
            self.floorclip[x] = self.h as i32;
        }
        self.solidsegs.clear();
        self.solidsegs.push((i32::MIN + 1, -1));
        self.solidsegs.push((self.w as i32, i32::MAX - 1));
        self.drawsegs.clear();
        self.openings.clear();
        self.masked_cols.clear();
        self.planes.clear();
        self.sprites.clear();
        if self.sector_done.len() != world.level.sectors.len() {
            self.sector_done = vec![0; world.level.sectors.len()];
        }
        if !world.level.nodes.is_empty() {
            self.render_node(fb, world, assets, cam, looks, (world.level.nodes.len() - 1) as u16);
        } else if !world.level.subsectors.is_empty() {
            self.render_subsector(fb, world, assets, cam, looks, 0);
        }
        self.draw_planes(fb, world, assets);
        self.draw_masked(fb, world, assets);
    }

    // ------------------------------------------------------------ projection

    #[inline]
    fn to_view(&self, x: f32, y: f32) -> (f32, f32) {
        let dx = x - self.vx;
        let dy = y - self.vy;
        let depth = dx * self.vcos + dy * self.vsin;
        let lateral = -dx * self.vsin + dy * self.vcos; // positive = left
        (depth, lateral)
    }

    /// Clip a view-space segment to the 90 degree frustum. Returns clipped
    /// endpoints and their parameters along the original segment.
    fn clip_segment(&self, d1: f32, l1: f32, d2: f32, l2: f32) -> Option<(f32, f32, f32, f32, f32, f32)> {
        let mut t0 = 0.0f32;
        let mut t1 = 1.0f32;
        // f(t) = a + t*b >= 0 for each plane
        let planes = [
            (d1 - l1, (d2 - l2) - (d1 - l1)), // lateral <= depth  (left edge)
            (d1 + l1, (d2 + l2) - (d1 + l1)), // -lateral <= depth (right edge)
            (d1 - 0.5, d2 - d1),              // near plane
        ];
        for &(a, b) in &planes {
            if b.abs() < 1e-12 {
                if a < 0.0 {
                    return None;
                }
                continue;
            }
            let t = -a / b;
            if b > 0.0 {
                if t > t0 {
                    t0 = t;
                }
            } else if t < t1 {
                t1 = t;
            }
            if t0 > t1 {
                return None;
            }
        }
        let (cd1, cl1) = (d1 + (d2 - d1) * t0, l1 + (l2 - l1) * t0);
        let (cd2, cl2) = (d1 + (d2 - d1) * t1, l1 + (l2 - l1) * t1);
        Some((cd1, cl1, cd2, cl2, t0, t1))
    }

    #[inline]
    fn screen_x(&self, depth: f32, lateral: f32) -> f32 {
        self.centerx - lateral / depth * self.proj_x
    }

    fn check_bbox(&self, bb: &[Fixed; 4]) -> bool {
        let top = bb[BOXTOP] as f32 / 65536.0;
        let bottom = bb[BOXBOTTOM] as f32 / 65536.0;
        let left = bb[BOXLEFT] as f32 / 65536.0;
        let right = bb[BOXRIGHT] as f32 / 65536.0;
        let boxx = if self.vx <= left { 0 } else if self.vx < right { 1 } else { 2 };
        let boxy = if self.vy >= top { 0 } else if self.vy > bottom { 1 } else { 2 };
        let boxpos = boxy * 4 + boxx;
        if boxpos == 5 {
            return true;
        }
        const CC: [[usize; 4]; 11] = [[3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0; 4], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0]];
        let c = CC[boxpos];
        let bf = [top, bottom, left, right];
        let (x1, y1, x2, y2) = (bf[c[0]], bf[c[1]], bf[c[2]], bf[c[3]]);
        let (d1, l1) = self.to_view(x1, y1);
        let (d2, l2) = self.to_view(x2, y2);
        // Conservative: if near the viewer, accept.
        let clipped = match self.clip_segment(d1, l1, d2, l2) {
            Some(c) => c,
            None => {
                // Might be entirely behind; check with angle span
                return false;
            }
        };
        let sx1 = self.screen_x(clipped.0, clipped.1).floor() as i32 - 1;
        let sx2 = self.screen_x(clipped.2, clipped.3).ceil() as i32 + 1;
        let (a, b) = if sx1 <= sx2 { (sx1, sx2) } else { (sx2, sx1) };
        let a = a.max(0);
        let b = b.min(self.w as i32 - 1);
        if a > b {
            return false;
        }
        // covered by a solid seg?
        for &(f, l) in &self.solidsegs {
            if f <= a && l >= b {
                return false;
            }
        }
        true
    }

    fn render_node(&mut self, fb: &mut Frame, world: &World, assets: &Assets, cam: &Camera, looks: &[KartLook], n: u16) {
        if n & NF_SUBSECTOR != 0 {
            let s = if n == 0xffff { 0 } else { (n & !NF_SUBSECTOR) as usize };
            self.render_subsector(fb, world, assets, cam, looks, s);
            return;
        }
        let node = &world.level.nodes[n as usize];
        let side = {
            let nx = node.x as f32 / 65536.0;
            let ny = node.y as f32 / 65536.0;
            let ndx = node.dx as f32 / 65536.0;
            let ndy = node.dy as f32 / 65536.0;
            let cross = (self.vx - nx) * ndy - (self.vy - ny) * ndx;
            if cross > 0.0 {
                0
            } else {
                1
            }
        };
        let children = node.children;
        let bb = node.bbox[side ^ 1];
        self.render_node(fb, world, assets, cam, looks, children[side]);
        if self.check_bbox(&bb) {
            self.render_node(fb, world, assets, cam, looks, children[side ^ 1]);
        }
    }

    fn render_subsector(&mut self, fb: &mut Frame, world: &World, assets: &Assets, cam: &Camera, looks: &[KartLook], ss: usize) {
        let sub = &world.level.subsectors[ss];
        let sec = sub.sector;
        if self.sector_done[sec] != self.frame_no {
            self.sector_done[sec] = self.frame_no;
            self.add_sprites(world, assets, cam, looks, sec);
        }
        for i in sub.firstline..sub.firstline + sub.numlines {
            self.add_line(fb, world, assets, i);
        }
    }

    // ------------------------------------------------------------ walls

    fn add_line(&mut self, fb: &mut Frame, world: &World, assets: &Assets, segi: usize) {
        let seg = &world.level.segs[segi];
        let x1w = seg.v1.0 as f32 / 65536.0;
        let y1w = seg.v1.1 as f32 / 65536.0;
        let x2w = seg.v2.0 as f32 / 65536.0;
        let y2w = seg.v2.1 as f32 / 65536.0;
        let (d1, l1) = self.to_view(x1w, y1w);
        let (d2, l2) = self.to_view(x2w, y2w);
        // backface: viewer must be on the right side of v1->v2
        let cross = (x2w - x1w) * (self.vy - y1w) - (y2w - y1w) * (self.vx - x1w);
        if cross >= 0.0 {
            return;
        }
        let c = match self.clip_segment(d1, l1, d2, l2) {
            Some(c) => c,
            None => return,
        };
        let sx1 = self.screen_x(c.0, c.1);
        let sx2 = self.screen_x(c.2, c.3);
        let x1 = (sx1 - 0.5).ceil() as i32;
        let x2 = (sx2 - 0.5).ceil() as i32 - 1;
        let x1 = x1.max(0);
        let x2 = x2.min(self.w as i32 - 1);
        if x1 > x2 {
            return;
        }
        let front = &world.level.sectors[seg.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = &world.level.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else {
                    let side = &world.level.sides[seg.sidedef];
                    if back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic && back.lightlevel == front.lightlevel && side.midtexture == 0 {
                        return; // invisible line
                    }
                    false
                }
            }
        };
        let geom = SegGeom { d1, l1, d2, l2, len: ((x2w - x1w).powi(2) + (y2w - y1w).powi(2)).sqrt() };
        if solid {
            self.clip_solid(fb, world, assets, segi, &geom, x1, x2);
        } else {
            self.clip_pass(fb, world, assets, segi, &geom, x1, x2);
        }
    }

    fn clip_solid(&mut self, fb: &mut Frame, world: &World, assets: &Assets, segi: usize, g: &SegGeom, first: i32, last: i32) {
        // find first solidseg that touches
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(fb, world, assets, segi, g, first, last);
                self.solidsegs.insert(start, (first, last));
                return;
            }
            let s0 = self.solidsegs[start].0;
            self.store_wall_range(fb, world, assets, segi, g, first, s0 - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let a = self.solidsegs[next].1 + 1;
            let b = self.solidsegs[next + 1].0 - 1;
            if a <= b {
                self.store_wall_range(fb, world, assets, segi, g, a, b);
            }
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                self.solidsegs.drain(start + 1..=next);
                return;
            }
        }
        let a = self.solidsegs[next].1 + 1;
        if a <= last {
            self.store_wall_range(fb, world, assets, segi, g, a, last);
        }
        self.solidsegs[start].1 = last;
        if next != start {
            self.solidsegs.drain(start + 1..=next);
        }
    }

    fn clip_pass(&mut self, fb: &mut Frame, world: &World, assets: &Assets, segi: usize, g: &SegGeom, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(fb, world, assets, segi, g, first, last);
                return;
            }
            let s0 = self.solidsegs[start].0;
            self.store_wall_range(fb, world, assets, segi, g, first, s0 - 1);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut i = start;
        while last >= self.solidsegs[i + 1].0 - 1 {
            let a = self.solidsegs[i].1 + 1;
            let b = self.solidsegs[i + 1].0 - 1;
            if a <= b {
                self.store_wall_range(fb, world, assets, segi, g, a, b);
            }
            i += 1;
            if last <= self.solidsegs[i].1 {
                return;
            }
        }
        let a = self.solidsegs[i].1 + 1;
        if a <= last {
            self.store_wall_range(fb, world, assets, segi, g, a, last);
        }
    }

    fn find_plane(&mut self, height: f32, pic: usize, light: i32, sky: bool) -> usize {
        let (height, light) = if sky { (0.0, 0) } else { (height, light) };
        for (i, p) in self.planes.iter().enumerate() {
            if p.height == height && p.pic == pic && p.light == light {
                return i;
            }
        }
        self.planes.push(Visplane { height, pic, light, minx: self.w as i32, maxx: -1, top: vec![NOTOP; self.w + 2], bottom: vec![0; self.w + 2] });
        self.planes.len() - 1
    }

    fn check_plane(&mut self, pi: usize, start: i32, stop: i32) -> usize {
        let p = &self.planes[pi];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != NOTOP {
                break;
            }
            x += 1;
        }
        if x > intrh {
            let p = &mut self.planes[pi];
            p.minx = unionl;
            p.maxx = unionh;
            return pi;
        }
        let (h, pic, light) = (p.height, p.pic, p.light);
        self.planes.push(Visplane { height: h, pic, light, minx: start, maxx: stop, top: vec![NOTOP; self.w + 2], bottom: vec![0; self.w + 2] });
        self.planes.len() - 1
    }

    fn store_wall_range(&mut self, fb: &mut Frame, world: &World, assets: &Assets, segi: usize, g: &SegGeom, x1: i32, x2: i32) {
        let seg = &world.level.segs[segi];
        let line = &world.level.lines[seg.linedef];
        let side = &world.level.sides[seg.sidedef];
        let front = &world.level.sectors[seg.frontsector];
        let back = seg.backsector.map(|b| &world.level.sectors[b]);
        let vz = self.vz;
        let sky = world.sky_flat;
        let fceil = front.ceilingheight as f32 / 65536.0;
        let ffloor = front.floorheight as f32 / 65536.0;
        let mut worldtop = fceil - vz;
        let worldbottom = ffloor - vz;
        let texanim = &world.texture_anim;
        let tex_of = |t: usize| if t == 0 { 0 } else { texanim.get(t).copied().unwrap_or(t) };
        let midtex;
        let mut toptex = 0;
        let mut bottomtex = 0;
        let mut maskedtex = 0;
        let mut markfloor;
        let mut markceiling;
        let mut worldhigh = 0.0;
        let mut worldlow = 0.0;
        let mut silhouette = 0u8;
        let mut bsilheight = 0.0f32;
        let mut tsilheight = 0.0f32;
        let mut sprtop_full = false;
        let mut sprbottom_full = false;
        let mut rw_midtexturemid = 0.0;
        let mut rw_toptexturemid = 0.0;
        let mut rw_bottomtexturemid = 0.0;
        let rowoff = side.rowoffset as f32 / 65536.0;
        let texh = |t: usize| assets.textures.get(t).map(|x| x.height as f32).unwrap_or(128.0);
        match back {
            None => {
                midtex = tex_of(side.midtexture);
                markfloor = true;
                markceiling = true;
                if line.flags & ML_DONTPEGBOTTOM != 0 {
                    rw_midtexturemid = ffloor + texh(midtex) - vz;
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid += rowoff;
                silhouette = SIL_TOP | SIL_BOTTOM;
                sprtop_full = true;
                sprbottom_full = true;
                bsilheight = f32::MAX;
                tsilheight = f32::MIN;
            }
            Some(b) => {
                midtex = 0;
                let bceil = b.ceilingheight as f32 / 65536.0;
                let bfloor = b.floorheight as f32 / 65536.0;
                if ffloor > bfloor {
                    silhouette = SIL_BOTTOM;
                    bsilheight = ffloor;
                } else if bfloor > vz {
                    silhouette = SIL_BOTTOM;
                    bsilheight = f32::MAX;
                }
                if fceil < bceil {
                    silhouette |= SIL_TOP;
                    tsilheight = fceil;
                } else if bceil < vz {
                    silhouette |= SIL_TOP;
                    tsilheight = f32::MIN;
                }
                if bceil <= ffloor {
                    sprbottom_full = true;
                    bsilheight = f32::MAX;
                    silhouette |= SIL_BOTTOM;
                }
                if bfloor >= fceil {
                    sprtop_full = true;
                    tsilheight = f32::MIN;
                    silhouette |= SIL_TOP;
                }
                worldhigh = bceil - vz;
                worldlow = bfloor - vz;
                if front.ceilingpic == sky && b.ceilingpic == sky {
                    worldtop = worldhigh;
                }
                markfloor = worldlow != worldbottom || b.floorpic != front.floorpic || b.lightlevel != front.lightlevel;
                markceiling = worldhigh != worldtop || b.ceilingpic != front.ceilingpic || b.lightlevel != front.lightlevel;
                if bceil <= ffloor || bfloor >= fceil {
                    markceiling = true;
                    markfloor = true;
                }
                if worldhigh < worldtop {
                    toptex = tex_of(side.toptexture);
                    rw_toptexturemid = if line.flags & ML_DONTPEGTOP != 0 { worldtop } else { bceil + texh(toptex) - vz };
                }
                if worldlow > worldbottom {
                    bottomtex = tex_of(side.bottomtexture);
                    rw_bottomtexturemid = if line.flags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
                }
                rw_toptexturemid += rowoff;
                rw_bottomtexturemid += rowoff;
                if side.midtexture != 0 {
                    maskedtex = tex_of(side.midtexture);
                }
            }
        }
        let segtextured = midtex != 0 || toptex != 0 || bottomtex != 0 || maskedtex != 0;
        // planes
        if ffloor >= vz {
            markfloor = false;
        }
        if fceil <= vz && front.ceilingpic != sky {
            markceiling = false;
        }
        let mut lightnum = (front.lightlevel >> 4) + self.extralight;
        if line.v1.1 == line.v2.1 {
            lightnum -= 1;
        } else if line.v1.0 == line.v2.0 {
            lightnum += 1;
        }
        let mut floorplane = None;
        let mut ceilingplane = None;
        if markfloor {
            let fp = self.find_plane(ffloor, front.floorpic, front.lightlevel, front.floorpic == sky);
            floorplane = Some(self.check_plane(fp, x1, x2));
        }
        if markceiling {
            let cp = self.find_plane(fceil, front.ceilingpic, front.lightlevel, front.ceilingpic == sky);
            ceilingplane = Some(self.check_plane(cp, x1, x2));
        }
        let texoff = side.textureoffset as f32 / 65536.0 + seg.offset as f32 / 65536.0;
        let masked_cols_start = self.masked_cols.len();
        if maskedtex != 0 {
            self.masked_cols.resize(masked_cols_start + (x2 - x1 + 1) as usize, (0.0, 0.0));
        }
        let mut depth_lo = f32::MAX;
        let mut depth_hi = 0.0f32;
        let (d1, l1, dd, dl) = (g.d1, g.l1, g.d2 - g.d1, g.l2 - g.l1);
        let h = self.h as i32;
        for x in x1..=x2 {
            let r = (self.centerx - (x as f32 + 0.5)) / self.proj_x;
            let den = dl - r * dd;
            let mut s = if den.abs() < 1e-9 { 0.0 } else { (r * d1 - l1) / den };
            s = s.clamp(0.0, 1.0);
            let depth = (d1 + s * dd).max(0.5);
            depth_lo = depth_lo.min(depth);
            depth_hi = depth_hi.max(depth);
            let u = texoff + s * g.len;
            let scale = self.proj_y / depth;
            let light = wall_light_index(lightnum, depth);
            let xs = x as usize;
            let cclip = self.ceilingclip[xs];
            let fclip = self.floorclip[xs];
            let ytop = self.centery - worldtop * scale;
            let ybot = self.centery - worldbottom * scale;
            let mut yl = (ytop - 0.5).ceil() as i32;
            if yl < cclip + 1 {
                yl = cclip + 1;
            }
            if markceiling {
                if let Some(cp) = ceilingplane {
                    let top = cclip + 1;
                    let bottom = (yl - 1).min(fclip - 1);
                    if top <= bottom {
                        self.planes[cp].top[xs + 1] = top as u16;
                        self.planes[cp].bottom[xs + 1] = bottom as u16;
                    }
                }
            }
            let mut yh = (ybot - 0.5).ceil() as i32 - 1;
            if yh >= fclip {
                yh = fclip - 1;
            }
            if markfloor {
                if let Some(fp) = floorplane {
                    let top = (yh + 1).max(cclip + 1);
                    let bottom = fclip - 1;
                    if top <= bottom {
                        self.planes[fp].top[xs + 1] = top as u16;
                        self.planes[fp].bottom[xs + 1] = bottom as u16;
                    }
                }
            }
            if back.is_none() {
                if midtex != 0 && segtextured {
                    self.draw_wall_column(fb, assets, midtex, x, yl, yh, u, rw_midtexturemid, scale, light);
                }
                self.ceilingclip[xs] = h;
                self.floorclip[xs] = -1;
            } else {
                // top wall
                if toptex != 0 {
                    let ymid = self.centery - worldhigh * scale;
                    let mut mid = (ymid - 0.5).ceil() as i32 - 1;
                    if mid >= fclip {
                        mid = fclip - 1;
                    }
                    if mid >= yl {
                        self.draw_wall_column(fb, assets, toptex, x, yl, mid, u, rw_toptexturemid, scale, light);
                        self.ceilingclip[xs] = mid;
                    } else {
                        self.ceilingclip[xs] = yl - 1;
                    }
                } else if markceiling {
                    self.ceilingclip[xs] = yl - 1;
                }
                if bottomtex != 0 {
                    let ymid = self.centery - worldlow * scale;
                    let mut mid = (ymid - 0.5).ceil() as i32;
                    if mid <= self.ceilingclip[xs] {
                        mid = self.ceilingclip[xs] + 1;
                    }
                    if mid <= yh {
                        self.draw_wall_column(fb, assets, bottomtex, x, mid, yh, u, rw_bottomtexturemid, scale, light);
                        self.floorclip[xs] = mid;
                    } else {
                        self.floorclip[xs] = yh + 1;
                    }
                } else if markfloor {
                    self.floorclip[xs] = yh + 1;
                }
                if maskedtex != 0 {
                    self.masked_cols[masked_cols_start + (x - x1) as usize] = (u, depth);
                }
            }
        }
        // save sprite clipping info
        let n = (x2 - x1 + 1) as usize;
        let mut sprtop = None;
        let mut sprbottom = None;
        if sprtop_full {
            let o = self.openings.len();
            self.openings.extend(std::iter::repeat(h).take(n));
            sprtop = Some(o);
        }
        if sprbottom_full {
            let o = self.openings.len();
            self.openings.extend(std::iter::repeat(-1).take(n));
            sprbottom = Some(o);
        }
        if (silhouette & SIL_TOP != 0 || maskedtex != 0) && sprtop.is_none() {
            let o = self.openings.len();
            for x in x1..=x2 {
                self.openings.push(self.ceilingclip[x as usize]);
            }
            sprtop = Some(o);
        }
        if (silhouette & SIL_BOTTOM != 0 || maskedtex != 0) && sprbottom.is_none() {
            let o = self.openings.len();
            for x in x1..=x2 {
                self.openings.push(self.floorclip[x as usize]);
            }
            sprbottom = Some(o);
        }
        if maskedtex != 0 && silhouette & SIL_TOP == 0 {
            silhouette |= SIL_TOP;
            tsilheight = f32::MIN;
        }
        if maskedtex != 0 && silhouette & SIL_BOTTOM == 0 {
            silhouette |= SIL_BOTTOM;
            bsilheight = f32::MAX;
        }
        let masked = if maskedtex != 0 {
            let b = back.unwrap();
            let bceil = b.ceilingheight as f32 / 65536.0;
            let bfloor = b.floorheight as f32 / 65536.0;
            let tm = if line.flags & ML_DONTPEGBOTTOM != 0 { ffloor.max(bfloor) + texh(maskedtex) - vz } else { fceil.min(bceil) - vz };
            Some(MaskedInfo { texture: maskedtex, texturemid: tm + rowoff, light: lightnum, cols: masked_cols_start })
        } else {
            None
        };
        let to_f = |v: (Fixed, Fixed)| (v.0 as f32 / 65536.0, v.1 as f32 / 65536.0);
        self.drawsegs.push(DrawSeg {
            x1,
            x2,
            depth_lo,
            depth_hi,
            silhouette,
            bsilheight,
            tsilheight,
            sprtop,
            sprbottom,
            masked,
            seg_v1: to_f(seg.v1),
            seg_v2: to_f(seg.v2),
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_wall_column(&self, fb: &mut Frame, assets: &Assets, tex: usize, x: i32, yl: i32, yh: i32, u: f32, texturemid: f32, scale: f32, light: i32) {
        if yl > yh {
            return;
        }
        let t = match assets.textures.get(tex) {
            Some(t) => t,
            None => return,
        };
        let cmap = &assets.colormaps[light as usize];
        let tw = t.width;
        let th = t.height;
        let col = (u.floor() as i32).rem_euclid(tw);
        let colbase = (col * th) as usize;
        let pix = &t.pic.pixels;
        let iscale = 1.0 / scale;
        let w = fb.width;
        let mut v = texturemid + (yl as f32 + 0.5 - self.centery) * iscale;
        let thf = th as f32;
        for y in yl..=yh {
            let mut row = v % thf;
            if row < 0.0 {
                row += thf;
            }
            let ri = (row as i32).min(th - 1);
            fb.pixels[y as usize * w + x as usize] = cmap[pix[colbase + ri as usize] as usize];
            v += iscale;
        }
    }

    // ------------------------------------------------------------ planes

    fn draw_planes(&mut self, fb: &mut Frame, world: &World, assets: &Assets) {
        let planes = std::mem::take(&mut self.planes);
        for p in &planes {
            if p.minx > p.maxx {
                continue;
            }
            if p.pic == world.sky_flat {
                self.draw_sky(fb, assets, p);
                continue;
            }
            let pic = world.flat_anim.get(p.pic).copied().unwrap_or(p.pic);
            let flat = match assets.flats.get(pic) {
                Some(f) => f,
                None => continue,
            };
            let lightnum = (p.light >> 4) + self.extralight;
            let rel = (p.height - self.vz).abs();
            let mut top = p.top.clone();
            let mut bottom = p.bottom.clone();
            let maxx = p.maxx;
            top[p.minx as usize] = NOTOP; // index x-1 for x = minx
            top[(maxx + 2) as usize] = NOTOP;
            let _ = &mut bottom;
            for x in p.minx..=maxx + 1 {
                let (t1, b1) = (top[x as usize], bottom[x as usize]);
                let (t2, b2) = (top[x as usize + 1], bottom[x as usize + 1]);
                self.make_spans(fb, flat, assets, x, t1, b1, t2, b2, rel, lightnum);
            }
        }
        self.planes = planes;
    }

    #[allow(clippy::too_many_arguments)]
    fn make_spans(&mut self, fb: &mut Frame, flat: &[u8], assets: &Assets, x: i32, t1: u16, b1: u16, t2: u16, b2: u16, rel: f32, lightnum: i32) {
        let (mut t1, mut b1, mut t2, mut b2) = (t1 as i32, b1 as i32, t2 as i32, b2 as i32);
        if t1 == NOTOP as i32 {
            t1 = self.h as i32;
            b1 = -1;
        }
        if t2 == NOTOP as i32 {
            t2 = self.h as i32;
            b2 = -1;
        }
        while t1 < t2 && t1 <= b1 {
            let s = self.spanstart[t1 as usize];
            self.map_plane(fb, flat, assets, t1, s, x - 1, rel, lightnum);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            let s = self.spanstart[b1 as usize];
            self.map_plane(fb, flat, assets, b1, s, x - 1, rel, lightnum);
            b1 -= 1;
        }
        while t2 < t1 && t2 <= b2 {
            self.spanstart[t2 as usize] = x;
            t2 += 1;
        }
        while b2 > b1 && b2 >= t2 {
            self.spanstart[b2 as usize] = x;
            b2 -= 1;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn map_plane(&self, fb: &mut Frame, flat: &[u8], assets: &Assets, y: i32, x1: i32, x2: i32, rel: f32, lightnum: i32) {
        if x2 < x1 || y < 0 || y >= self.h as i32 {
            return;
        }
        let dy = (y as f32 + 0.5 - self.centery).abs().max(0.01);
        let z = rel * self.proj_y / dy;
        let light = plane_light_index(lightnum, z);
        let cmap = &assets.colormaps[light as usize];
        let step = z / self.proj_x;
        // world position for column x: view + f*z + r*((x+0.5-centerx)*step), r = (sin, -cos)
        let off = (x1 as f32 + 0.5 - self.centerx) * step;
        let mut wx = self.vx + self.vcos * z + self.vsin * off;
        let mut wy = self.vy + self.vsin * z - self.vcos * off;
        let sx = self.vsin * step;
        let sy = -self.vcos * step;
        let row = y as usize * fb.width;
        // fixed point stepping for speed
        let mut fx = (wx * 65536.0) as i64;
        let mut fy = (-wy * 65536.0) as i64;
        let fsx = (sx * 65536.0) as i64;
        let fsy = (-sy * 65536.0) as i64;
        for x in x1..=x2 {
            let u = ((fx >> 16) & 63) as usize;
            let v = ((fy >> 16) & 63) as usize;
            fb.pixels[row + x as usize] = cmap[flat[v * 64 + u] as usize];
            fx += fsx;
            fy += fsy;
        }
        wx += 0.0;
        wy += 0.0;
        let _ = (wx, wy);
    }

    fn draw_sky(&self, fb: &mut Frame, assets: &Assets, p: &Visplane) {
        let t = match assets.textures.get(self.sky_tex) {
            Some(t) => t,
            None => return,
        };
        let w = fb.width;
        let rowscale = 200.0 / (self.proj_y * 2.0 * 0.625) * (self.proj_y / self.proj_x);
        for x in p.minx..=p.maxx {
            let top = p.top[x as usize + 1];
            if top == NOTOP {
                continue;
            }
            let bottom = p.bottom[x as usize + 1] as i32;
            let top = top as i32;
            let ang = (self.centerx - (x as f32 + 0.5)) / self.proj_x;
            let a = self.vangle as f64 / 4294967296.0 + (ang as f64).atan() / (std::f64::consts::PI * 2.0);
            let col = ((a * 1024.0).floor() as i64).rem_euclid(t.width as i64) as i32;
            let base = (col * t.height) as usize;
            for y in top..=bottom {
                let row = 100.0 + (y as f32 + 0.5 - self.centery) * rowscale;
                let ri = (row.floor() as i32).rem_euclid(t.height.max(1));
                // fade the sky texture repeat above its top by clamping
                let ri = if row < 0.0 { 0 } else { ri };
                fb.pixels[y as usize * w + x as usize] = t.pic.pixels[base + ri as usize];
            }
        }
    }

    // ------------------------------------------------------------ sprites

    fn add_sprites(&mut self, world: &World, assets: &Assets, cam: &Camera, looks: &[KartLook], sec: usize) {
        let lightnum = (world.level.sectors[sec].lightlevel >> 4) + self.extralight;
        for (id, m) in world.mobjs.iter().enumerate() {
            let m = match m {
                Some(m) => m,
                None => continue,
            };
            if Some(id) == cam.hide || world.level.subsectors[m.subsector].sector != sec {
                continue;
            }
            if m.role == Role::Marker || m.flags & MF_NOSECTOR != 0 {
                continue;
            }
            if m.role == Role::Kart {
                if let Some(k) = m.kart {
                    if let Some(look) = looks.get(k) {
                        self.add_kart(world, assets, m, look, lightnum, id as u32);
                    }
                }
                continue;
            }
            self.add_mobj_sprite(world, assets, m, lightnum, id as u32);
        }
    }

    fn project(&self, gx: f32, gy: f32) -> Option<(f32, f32)> {
        let dx = gx - self.vx;
        let dy = gy - self.vy;
        let tz = dx * self.vcos + dy * self.vsin;
        if tz < 4.0 {
            return None;
        }
        let tx = dx * self.vsin - dy * self.vcos; // to the right
        if tx.abs() > tz * 2.0 + 64.0 {
            return None;
        }
        Some((tz, tx))
    }

    fn add_mobj_sprite(&mut self, _world: &World, assets: &Assets, m: &crate::game::world::Mobj, lightnum: i32, order: u32) {
        let frames = match assets.sprites.get(m.sprite) {
            Some(f) => f,
            None => return,
        };
        let fi = (m.frame & FF_FRAMEMASK) as usize;
        let fr = match frames.get(fi) {
            Some(f) if f.present => f,
            _ => return,
        };
        let gx = m.x as f32 / 65536.0;
        let gy = m.y as f32 / 65536.0;
        // the chase camera can pass right by a decoration: don't let it fill the screen
        if let Some((tz, _)) = self.project(gx, gy) {
            if tz < 32.0 {
                return;
            }
        }
        let (tz, tx) = match self.project(gx, gy) {
            Some(v) => v,
            None => return,
        };
        let rot = if fr.rotate {
            let ang = point_to_angle(m.x - (self.vx * 65536.0) as i32, m.y - (self.vy * 65536.0) as i32);
            (ang.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize
        } else {
            0
        };
        let sr = fr.rots[rot];
        let pic = &assets.sprite_pics[sr.pic];
        let light = if m.frame & FF_FULLBRIGHT != 0 {
            0
        } else {
            wall_light_index(lightnum, tz)
        };
        let light = if m.flags & MF_SHADOW != 0 { -1 } else { light };
        let gz = m.z as f32 / 65536.0;
        self.push_sprite(PicRef::Sprite(sr.pic), pic, sr.flip, gx, gy, gz, tz, tx, light, order, false);
    }

    #[allow(clippy::too_many_arguments)]
    fn push_sprite(&mut self, pref: PicRef, pic: &Picture, flip: bool, gx: f32, gy: f32, gz: f32, tz: f32, tx: f32, light: i32, order: u32, dim: bool) {
        let xscale = self.proj_x / tz;
        let left = tx - pic.leftoffset as f32;
        let x1f = self.centerx + left * xscale;
        let x2f = self.centerx + (left + pic.width as f32) * xscale;
        let x1 = (x1f - 0.5).ceil() as i32;
        let x2 = (x2f - 0.5).ceil() as i32 - 1;
        if x1 > self.w as i32 - 1 || x2 < 0 || x1 > x2 {
            return;
        }
        let gzt = gz + pic.topoffset as f32;
        let ustep = 1.0 / xscale;
        let cx1 = x1.max(0);
        let mut startu = (cx1 as f32 + 0.5 - x1f) * ustep;
        let mut us = ustep;
        if flip {
            startu = pic.width as f32 - startu;
            us = -ustep;
        }
        self.sprites.push(VisSprite { x1: cx1, x2: x2.min(self.w as i32 - 1), depth: tz, gx, gy, gz, gzt, startu, ustep: us, pic: pref, light, order, translucent_dim: dim });
    }

    fn add_kart(&mut self, world: &World, assets: &Assets, m: &crate::game::world::Mobj, look: &KartLook, lightnum: i32, order: u32) {
        if look.hidden {
            return;
        }
        let gx = m.x as f32 / 65536.0;
        let gy = m.y as f32 / 65536.0;
        let (tz, tx) = match self.project(gx, gy) {
            Some(v) => v,
            None => return,
        };
        let gz = m.z as f32 / 65536.0;
        let ang = point_to_angle(m.x - (self.vx * 65536.0) as i32, m.y - (self.vy * 65536.0) as i32);
        let light = wall_light_index(lightnum, tz);
        // rider: monster sprite seated in the kart
        if let Some(frames) = assets.sprites.get(look.rider_sprite) {
            let fi = (look.rider_frame & FF_FRAMEMASK) as usize;
            if let Some(fr) = frames.get(fi).filter(|f| f.present) {
                let rot = if fr.rotate { (ang.wrapping_sub(look.body_angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize } else { 0 };
                let sr = fr.rots[rot];
                let pic = &assets.sprite_pics[sr.pic];
                let rl = if look.rider_frame & FF_FULLBRIGHT != 0 { 0 } else { light };
                // sit: lift so that the hips are at the seat (about 40% of sprite height hidden)
                let seat = gz + 6.0 - (pic.height as f32 * 0.38).min(26.0) + (pic.height as f32 - pic.topoffset as f32).max(0.0);
                let rl = if look.shadow { -1 } else { rl };
                self.push_sprite(PicRef::Sprite(sr.pic), pic, sr.flip, gx, gy, seat, tz + 0.05, tx, rl, order * 4, false);
            }
        }
        // kart body: 32 rotations
        let rel = ang.wrapping_sub(look.body_angle).wrapping_add(ANG180);
        let r32 = ((rel.wrapping_add(1 << 26)) >> 27) as usize & 31;
        if let Some(set) = self.kart_pics.get(look.color) {
            let pic = set[r32].clone();
            self.push_sprite(PicRef::Kart(look.color, r32), &pic, false, gx, gy, gz, tz - 0.05, tx, if look.shadow { -1 } else { light }, order * 4 + 1, false);
        }
        if look.flame || look.sparks > 0 {
            let si = if look.flame { (world.leveltime as usize / 2) % 2 } else { 2 + (look.sparks as usize - 1).min(1) * 2 + (world.leveltime as usize / 2) % 2 };
            if let Some(p) = self.spark_pics.get(si).cloned() {
                // behind the kart
                let (s, c) = ((look.body_angle as f64 / 4294967296.0 * std::f64::consts::TAU).sin() as f32, (look.body_angle as f64 / 4294967296.0 * std::f64::consts::TAU).cos() as f32);
                let bx = gx - c * 20.0;
                let by = gy - s * 20.0;
                if let Some((tz2, tx2)) = self.project(bx, by) {
                    self.push_sprite(PicRef::Spark(si), &p, false, bx, by, gz + 2.0, tz2 - 0.1, tx2, 0, order * 4 + 2, false);
                }
            }
        }
    }

    // ------------------------------------------------------------ masked

    fn draw_masked(&mut self, fb: &mut Frame, world: &World, assets: &Assets) {
        let mut sprites = std::mem::take(&mut self.sprites);
        sprites.sort_by(|a, b| b.depth.partial_cmp(&a.depth).unwrap_or(std::cmp::Ordering::Equal).then(a.order.cmp(&b.order)));
        let mut drawn_masked = vec![false; self.masked_cols.len()];
        for spr in &sprites {
            self.draw_sprite(fb, world, assets, spr, &mut drawn_masked);
        }
        // remaining masked segs
        for i in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[i].masked.is_some() {
                let (a, b) = (self.drawsegs[i].x1, self.drawsegs[i].x2);
                self.render_masked_seg(fb, assets, world, i, a, b, &mut drawn_masked);
            }
        }
        self.sprites = sprites;
    }

    #[allow(clippy::too_many_arguments)]
    fn render_masked_seg(&self, fb: &mut Frame, assets: &Assets, world: &World, dsi: usize, x1: i32, x2: i32, done: &mut [bool]) {
        let ds = &self.drawsegs[dsi];
        let mi = match &ds.masked {
            Some(m) => m,
            None => return,
        };
        let tex = world.texture_anim.get(mi.texture).copied().unwrap_or(mi.texture);
        let t = match assets.textures.get(tex) {
            Some(t) => t,
            None => return,
        };
        let w = fb.width;
        for x in x1.max(ds.x1)..=x2.min(ds.x2) {
            let idx = (x - ds.x1) as usize;
            let (u, depth) = self.masked_cols[mi.cols + idx];
            if depth <= 0.0 {
                continue;
            }
            // mark column drawn by setting depth negative is not possible (immutable); use done flags per seg+col
            let key = mi.cols + idx;
            if done[key] {
                continue;
            }
            done[key] = true;
            let scale = self.proj_y / depth;
            let light = wall_light_index(mi.light, depth);
            let cmap = &assets.colormaps[light as usize];
            let top_clip = ds.sprtop.map(|o| self.openings[o + idx]).unwrap_or(-1);
            let bot_clip = ds.sprbottom.map(|o| self.openings[o + idx]).unwrap_or(self.h as i32);
            let col = (u.floor() as i32).rem_euclid(t.width);
            let base = (col * t.height) as usize;
            let ytop = self.centery - mi.texturemid * scale;
            let iscale = 1.0 / scale;
            for row in 0..t.height {
                if t.pic.mask[base + row as usize] == 0 {
                    continue;
                }
                let y1 = ((ytop + row as f32 * scale) - 0.5).ceil() as i32;
                let y2 = ((ytop + (row + 1) as f32 * scale) - 0.5).ceil() as i32 - 1;
                let y1 = y1.max(top_clip + 1);
                let y2 = y2.min(bot_clip - 1);
                let c = cmap[t.pic.pixels[base + row as usize] as usize];
                for y in y1..=y2 {
                    fb.pixels[y as usize * w + x as usize] = c;
                }
            }
            let _ = iscale;
        }
        let _ = done;
    }

    fn draw_sprite(&self, fb: &mut Frame, world: &World, assets: &Assets, spr: &VisSprite, done: &mut [bool]) {
        let n = (spr.x2 - spr.x1 + 1).max(0) as usize;
        if n == 0 {
            return;
        }
        let mut clipbot = vec![-2i32; n];
        let mut cliptop = vec![-2i32; n];
        for i in (0..self.drawsegs.len()).rev() {
            let ds = &self.drawsegs[i];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.masked.is_none()) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            // is the seg behind the sprite?
            let behind = if ds.depth_lo > spr.depth {
                true
            } else if ds.depth_hi > spr.depth {
                // point on seg side: front (viewer side) => seg is behind sprite
                let (x1, y1) = ds.seg_v1;
                let (x2, y2) = ds.seg_v2;
                let cross = (x2 - x1) * (spr.gy - y1) - (y2 - y1) * (spr.gx - x1);
                cross < 0.0
            } else {
                false
            };
            if behind {
                if ds.masked.is_some() {
                    self.render_masked_seg(fb, assets, world, i, r1, r2, done);
                }
                continue;
            }
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight {
                sil &= !SIL_BOTTOM;
            }
            if spr.gzt <= ds.tsilheight {
                sil &= !SIL_TOP;
            }
            for x in r1..=r2 {
                let si = (x - spr.x1) as usize;
                let di = (x - ds.x1) as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[si] == -2 {
                    if let Some(o) = ds.sprbottom {
                        clipbot[si] = self.openings[o + di];
                    }
                }
                if sil & SIL_TOP != 0 && cliptop[si] == -2 {
                    if let Some(o) = ds.sprtop {
                        cliptop[si] = self.openings[o + di];
                    }
                }
            }
        }
        for i in 0..n {
            if clipbot[i] == -2 {
                clipbot[i] = self.h as i32;
            }
            if cliptop[i] == -2 {
                cliptop[i] = -1;
            }
        }
        let pic: &Picture = match spr.pic {
            PicRef::Sprite(p) => &assets.sprite_pics[p],
            PicRef::Kart(c, r) => &self.kart_pics[c][r],
            PicRef::Spark(s) => &self.spark_pics[s],
        };
        let scale = self.proj_y / spr.depth;
        let ytop = self.centery - (spr.gzt - self.vz) * scale;
        let w = fb.width;
        let fuzz = spr.light < 0;
        let cmap = &assets.colormaps[if fuzz { 6 } else { spr.light as usize }];
        let mut u = spr.startu;
        let _ = spr.translucent_dim;
        for x in spr.x1..=spr.x2 {
            let col = u.floor() as i32;
            u += spr.ustep;
            if col < 0 || col >= pic.width {
                continue;
            }
            let si = (x - spr.x1) as usize;
            let ct = cliptop[si];
            let cb = clipbot[si];
            let base = (col * pic.height) as usize;
            // walk posts
            let mut row = 0;
            while row < pic.height {
                if pic.mask[base + row as usize] == 0 {
                    row += 1;
                    continue;
                }
                let start = row;
                while row < pic.height && pic.mask[base + row as usize] != 0 {
                    row += 1;
                }
                let y1 = ((ytop + start as f32 * scale) - 0.5).ceil() as i32;
                let y2 = ((ytop + row as f32 * scale) - 0.5).ceil() as i32 - 1;
                let y1c = y1.max(ct + 1).max(0);
                let y2c = y2.min(cb - 1).min(self.h as i32 - 1);
                if y1c > y2c {
                    continue;
                }
                let iscale = 1.0 / scale;
                let mut v = start as f32 + ((y1c as f32 + 0.5) - (ytop + start as f32 * scale)) * iscale;
                for y in y1c..=y2c {
                    let off = y as usize * w + x as usize;
                    if fuzz {
                        let sy = if (x + y) & 3 == 0 { (y - 1).max(0) } else { (y + 1).min(self.h as i32 - 1) };
                        fb.pixels[off] = cmap[fb.pixels[sy as usize * w + x as usize] as usize];
                    } else {
                        let r = (v as i32).clamp(start, row - 1);
                        fb.pixels[off] = cmap[pic.pixels[base + r as usize] as usize];
                    }
                    v += iscale;
                }
            }
        }
    }
}

struct SegGeom {
    d1: f32,
    l1: f32,
    d2: f32,
    l2: f32,
    len: f32,
}
