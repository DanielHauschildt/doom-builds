//! Walls, floors, ceilings, sky and walls with holes for view 1, with a depth for every pixel.
use super::{clip_range, plane_light, range_open, scale_light, Cam, CENTERX, CENTERY, FOCAL, VH, VW};
use crate::assets::{Assets, Texture};
use crate::fixed::*;
use crate::game::defs::*;
use crate::game::Game;
use crate::wad::Wad;

const UNIT: f64 = 65536.0;
const NEAR: f64 = 1.0;
const UNSET: u16 = 0xFFFF;
/// "Not a floor" in the floor tag of a pixel.
pub const NOFLOOR: i16 = i16::MIN;

pub struct Plane {
    height: Fixed,
    pic: i32,
    light: i32,
    minx: i32,
    maxx: i32,
    /// indexed by column + 1, with unset columns at both ends
    top: Vec<u16>,
    bottom: Vec<u16>,
}

#[derive(Clone, Copy, PartialEq)]
enum PlaneRef {
    None,
    Sky,
    P(usize),
}

/// One stretch of a wall with holes, drawn after the solid world.
struct MaskedSeg {
    tex: usize,
    /// top edge of the texture minus the eye height, plus the row offset
    tmid: f64,
    q: i32,
    first: usize,
    count: usize,
}

#[derive(Clone, Copy)]
struct MaskedCol {
    x: i32,
    d: f64,
    u: f64,
    top: i32,
    bottom: i32,
}

pub struct World {
    /// distance of each pixel along the view direction
    pub depth: Vec<f32>,
    /// height (whole units) of the floor shown in each pixel, or NOFLOOR
    pub ftag: Vec<i16>,
    ceilclip: Vec<i32>,
    floorclip: Vec<i32>,
    solid: Vec<(i32, i32)>,
    planes: Vec<Plane>,
    nplanes: usize,
    masked: Vec<MaskedSeg>,
    mcols: Vec<MaskedCol>,
    /// left part of the direction of each column per unit of depth
    tx: Vec<f64>,
    skycol: Vec<i32>,
    spanstart: Vec<i32>,
    ranges: Vec<(i32, i32)>,
    /// sectors with a visited subsector in this picture
    pub sector_seen: Vec<bool>,
}

/// Everything a picture needs to read.
struct Ctx<'a> {
    game: &'a Game,
    assets: &'a Assets,
    wad: &'a Wad,
    cam: &'a Cam,
    sky: i32,
    skytex: usize,
}

impl World {
    pub fn new() -> World {
        let tx = (0..VW).map(|x| (CENTERX - (x as f64 + 0.5)) / FOCAL).collect();
        World {
            depth: vec![f32::INFINITY; VW * VH],
            ftag: vec![NOFLOOR; VW * VH],
            ceilclip: vec![-1; VW],
            floorclip: vec![VH as i32; VW],
            solid: Vec::new(),
            planes: Vec::new(),
            nplanes: 0,
            masked: Vec::new(),
            mcols: Vec::new(),
            tx,
            skycol: vec![0; VW],
            spanstart: vec![0; VH],
            ranges: Vec::new(),
            sector_seen: Vec::new(),
        }
    }


    pub fn render(&mut self, game: &Game, assets: &Assets, wad: &Wad, cam: &Cam, fb: &mut [u8]) {
        for d in self.depth.iter_mut() {
            *d = f32::INFINITY;
        }
        for t in self.ftag.iter_mut() {
            *t = NOFLOOR;
        }
        for c in self.ceilclip.iter_mut() {
            *c = -1;
        }
        for c in self.floorclip.iter_mut() {
            *c = VH as i32;
        }
        self.solid.clear();
        self.solid.push((i32::MIN + 1, -1));
        self.solid.push((VW as i32, i32::MAX - 1));
        self.nplanes = 0;
        self.masked.clear();
        self.mcols.clear();
        self.sector_seen.clear();
        self.sector_seen.resize(game.sectors.len(), false);
        let skytex = game.flow.texturetranslation.get(game.skytexture).copied().unwrap_or(game.skytexture);
        let ctx = Ctx { game, assets, wad, cam, sky: game.flow.skyflatnum, skytex };
        // sky columns: 1024 texture columns make a full turn
        if skytex < assets.textures.len() {
            let t = &assets.textures[skytex];
            for x in 0..VW {
                let a = cam.angle as f64 / 4294967296.0 + self.tx[x].atan() / (2.0 * std::f64::consts::PI);
                let c = (a * 1024.0).floor() as i64;
                self.skycol[x] = (c as i32) & t.widthmask;
            }
        }
        if game.nodes.is_empty() {
            self.subsector(&ctx, 0, fb);
        } else {
            self.node(&ctx, game.nodes.len() - 1, fb);
        }
        self.draw_planes(&ctx, fb);
        self.draw_masked(&ctx, fb);
    }

    fn node(&mut self, ctx: &Ctx, num: usize, fb: &mut [u8]) {
        let node = &ctx.game.nodes[num];
        let side = crate::game::map::point_on_side_node(ctx.cam.fx, ctx.cam.fy, node);
        let c = node.children[side];
        if c & 0x8000 != 0 {
            self.subsector(ctx, (c & 0x7fff) as usize, fb);
        } else {
            self.node(ctx, c as usize, fb);
        }
        if self.solid.len() == 2 && self.solid[0].1 >= self.solid[1].0 - 1 {
            return;
        }
        if self.box_visible(ctx.cam, &node.bbox[side ^ 1]) {
            let c = node.children[side ^ 1];
            if c & 0x8000 != 0 {
                self.subsector(ctx, (c & 0x7fff) as usize, fb);
            } else {
                self.node(ctx, c as usize, fb);
            }
        }
    }

    /// Is any open column inside the box's angle as seen from the camera?
    fn box_visible(&self, cam: &Cam, bbox: &[Fixed; 4]) -> bool {
        let top = bbox[BOXTOP] as f64 / UNIT;
        let bottom = bbox[BOXBOTTOM] as f64 / UNIT;
        let left = bbox[BOXLEFT] as f64 / UNIT;
        let right = bbox[BOXRIGHT] as f64 / UNIT;
        let m = 1.0;
        if cam.x >= left - m && cam.x <= right + m && cam.y >= bottom - m && cam.y <= top + m {
            return true;
        }
        let corners = [(left, top), (right, top), (left, bottom), (right, bottom)];
        let view = |px: f64, py: f64| {
            let dx = px - cam.x;
            let dy = py - cam.y;
            let d = dx * cam.cos + dy * cam.sin;
            let l = -dx * cam.sin + dy * cam.cos;
            l.atan2(d)
        };
        let cx = (left + right) * 0.5;
        let cy = (top + bottom) * 0.5;
        let ac = view(cx, cy);
        let pi = std::f64::consts::PI;
        let mut lo = f64::MAX;
        let mut hi = f64::MIN;
        for &(px, py) in corners.iter() {
            let mut r = view(px, py) - ac;
            while r > pi {
                r -= 2.0 * pi;
            }
            while r < -pi {
                r += 2.0 * pi;
            }
            lo = lo.min(r);
            hi = hi.max(r);
        }
        if hi - lo >= pi - 1e-6 {
            return true;
        }
        let q = pi / 4.0;
        for k in [-1.0f64, 0.0, 1.0] {
            let a1 = ac + lo + k * 2.0 * pi;
            let a2 = ac + hi + k * 2.0 * pi;
            if a2 < -q || a1 > q {
                continue;
            }
            let a1 = a1.max(-q);
            let a2 = a2.min(q);
            let xl = CENTERX - a2.tan() * FOCAL;
            let xr = CENTERX - a1.tan() * FOCAL;
            let x1 = ((xl - 0.5).ceil() as i32 - 1).max(0);
            let x2 = ((xr - 0.5).ceil() as i32 + 1).min(VW as i32 - 1);
            if x1 > x2 {
                continue;
            }
            if range_open(&self.solid, x1, x2) {
                return true;
            }
        }
        false
    }

    fn find_plane(&mut self, height: Fixed, pic: i32, light: i32) -> usize {
        for i in 0..self.nplanes {
            let p = &self.planes[i];
            if p.height == height && p.pic == pic && p.light == light {
                return i;
            }
        }
        self.new_plane(height, pic, light)
    }

    fn new_plane(&mut self, height: Fixed, pic: i32, light: i32) -> usize {
        if self.nplanes == self.planes.len() {
            self.planes.push(Plane {
                height,
                pic,
                light,
                minx: VW as i32,
                maxx: -1,
                top: vec![UNSET; VW + 2],
                bottom: vec![0; VW + 2],
            });
        } else {
            let p = &mut self.planes[self.nplanes];
            p.height = height;
            p.pic = pic;
            p.light = light;
            p.minx = VW as i32;
            p.maxx = -1;
            for t in p.top.iter_mut() {
                *t = UNSET;
            }
        }
        self.nplanes += 1;
        self.nplanes - 1
    }

    /// Chapter 09 §6.1: a surface that already has rows in these columns is split off.
    fn check_plane(&mut self, idx: usize, start: i32, stop: i32) -> usize {
        let p = &mut self.planes[idx];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != UNSET {
                break;
            }
            x += 1;
        }
        if x > intrh {
            p.minx = unionl;
            p.maxx = unionh;
            return idx;
        }
        let (h, pic, light) = (p.height, p.pic, p.light);
        let n = self.new_plane(h, pic, light);
        let p = &mut self.planes[n];
        p.minx = start;
        p.maxx = stop;
        n
    }

    fn subsector(&mut self, ctx: &Ctx, num: usize, fb: &mut [u8]) {
        let game = ctx.game;
        if num >= game.subsectors.len() {
            return;
        }
        let ss = &game.subsectors[num];
        let sec = &game.sectors[ss.sector];
        self.sector_seen[ss.sector] = true;
        let mut floor = PlaneRef::None;
        let mut ceil = PlaneRef::None;
        if sec.floorheight < ctx.cam.fz {
            floor = if sec.floorpic == ctx.sky {
                PlaneRef::Sky
            } else {
                PlaneRef::P(self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel))
            };
        }
        if sec.ceilingheight > ctx.cam.fz || sec.ceilingpic == ctx.sky {
            ceil = if sec.ceilingpic == ctx.sky {
                PlaneRef::Sky
            } else {
                PlaneRef::P(self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel))
            };
        }
        for i in ss.firstline..ss.firstline + ss.numlines {
            if i < game.segs.len() {
                self.add_line(ctx, i, &mut floor, &mut ceil, fb);
            }
        }
    }

    fn add_line(&mut self, ctx: &Ctx, segi: usize, floor: &mut PlaneRef, ceil: &mut PlaneRef, fb: &mut [u8]) {
        let game = ctx.game;
        let cam = ctx.cam;
        let seg = &game.segs[segi];
        let x1w = seg.v1.0 as f64 / UNIT;
        let y1w = seg.v1.1 as f64 / UNIT;
        let x2w = seg.v2.0 as f64 / UNIT;
        let y2w = seg.v2.1 as f64 / UNIT;
        // seen from the front (right) side only
        let cross = (cam.x - x1w) * (y2w - y1w) - (cam.y - y1w) * (x2w - x1w);
        if cross <= 0.0 {
            return;
        }
        let (d1, l1) = to_view(cam, x1w, y1w);
        let (d2, l2) = to_view(cam, x2w, y2w);
        // clip against the near plane and the sides of the view
        let mut t0 = 0.0f64;
        let mut t1 = 1.0f64;
        for (fa, fbv) in [(d1 - NEAR, d2 - NEAR), (d1 - l1, d2 - l2), (d1 + l1, d2 + l2)] {
            if fa < 0.0 && fbv < 0.0 {
                return;
            }
            if fa < 0.0 {
                t0 = t0.max(fa / (fa - fbv));
            } else if fbv < 0.0 {
                t1 = t1.min(fa / (fa - fbv));
            }
        }
        if t0 >= t1 {
            return;
        }
        let (pd0, pl0) = if t0 == 0.0 { (d1, l1) } else { (d1 + t0 * (d2 - d1), l1 + t0 * (l2 - l1)) };
        let (pd1, pl1) = if t1 == 1.0 { (d2, l2) } else { (d1 + t1 * (d2 - d1), l1 + t1 * (l2 - l1)) };
        let sx0 = CENTERX - pl0 / pd0 * FOCAL;
        let sx1 = CENTERX - pl1 / pd1 * FOCAL;
        let xa = ((sx0 - 0.5).ceil().max(0.0).min(VW as f64)) as i32;
        let xb = ((sx1 - 0.5).ceil().max(0.0).min(VW as f64)) as i32;
        if xa >= xb {
            return;
        }
        let front = &game.sectors[seg.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = &game.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else if back.ceilingpic == front.ceilingpic
                    && back.floorpic == front.floorpic
                    && back.lightlevel == front.lightlevel
                    && game.sides[seg.sidedef].midtexture == 0
                {
                    return;
                } else {
                    false
                }
            }
        };
        let mut ranges = std::mem::take(&mut self.ranges);
        clip_range(&mut self.solid, xa, xb - 1, solid, &mut ranges);
        let sv = SegView { d1, l1, d2, l2, t0, t1, len: ((x2w - x1w).powi(2) + (y2w - y1w).powi(2)).sqrt() };
        for &(a, b) in ranges.iter() {
            self.store_wall(ctx, segi, a, b, &sv, floor, ceil, fb);
        }
        self.ranges = ranges;
    }

    #[allow(clippy::too_many_arguments)]
    fn store_wall(
        &mut self,
        ctx: &Ctx,
        segi: usize,
        start: i32,
        stop: i32,
        sv: &SegView,
        floorp: &mut PlaneRef,
        ceilp: &mut PlaneRef,
        fb: &mut [u8],
    ) {
        let game = ctx.game;
        let assets = ctx.assets;
        let cam = ctx.cam;
        let seg = &game.segs[segi];
        let side = &game.sides[seg.sidedef];
        let line = &game.lines[seg.linedef];
        let front = &game.sectors[seg.frontsector];
        let back = seg.backsector.map(|b| &game.sectors[b]);
        let sky = ctx.sky;
        let tt = &game.flow.texturetranslation;
        let trans = |t: usize| -> usize { tt.get(t).copied().unwrap_or(t) };
        let texh = |t: usize| -> Fixed { game.flow.tex_heights.get(t).copied().unwrap_or(0) };
        let valid = |t: usize| t != 0 && t < assets.textures.len();

        let mut worldtop = front.ceilingheight;
        let worldbottom = front.floorheight;
        let mut markfloor;
        let mut markceiling;
        let mut midtex = 0usize;
        let mut toptex = 0usize;
        let mut bottomtex = 0usize;
        let mut mid_t = 0i64;
        let mut top_t = 0i64;
        let mut bot_t = 0i64;
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let mut maskedtex = 0usize;
        let rowoff = side.rowoffset as i64;
        match back {
            None => {
                if side.midtexture != 0 {
                    midtex = trans(side.midtexture);
                    mid_t = if line.flags & ML_DONTPEGBOTTOM != 0 {
                        front.floorheight as i64 + texh(side.midtexture) as i64
                    } else {
                        worldtop as i64
                    } + rowoff;
                }
                markfloor = true;
                markceiling = true;
            }
            Some(bk) => {
                if front.ceilingpic == sky && bk.ceilingpic == sky {
                    worldtop = bk.ceilingheight;
                }
                worldhigh = bk.ceilingheight;
                worldlow = bk.floorheight;
                markfloor = worldlow != worldbottom || bk.floorpic != front.floorpic || bk.lightlevel != front.lightlevel;
                markceiling = worldhigh != worldtop || bk.ceilingpic != front.ceilingpic || bk.lightlevel != front.lightlevel;
                if bk.ceilingheight <= front.floorheight || bk.floorheight >= front.ceilingheight {
                    markfloor = true;
                    markceiling = true;
                }
                if worldhigh < worldtop && side.toptexture != 0 {
                    toptex = trans(side.toptexture);
                    top_t = if line.flags & ML_DONTPEGTOP != 0 {
                        worldtop as i64
                    } else {
                        bk.ceilingheight as i64 + texh(side.toptexture) as i64
                    } + rowoff;
                }
                if worldlow > worldbottom && side.bottomtexture != 0 {
                    bottomtex = trans(side.bottomtexture);
                    bot_t = if line.flags & ML_DONTPEGBOTTOM != 0 { worldtop as i64 } else { worldlow as i64 } + rowoff;
                }
                if side.midtexture != 0 {
                    maskedtex = trans(side.midtexture);
                }
            }
        }
        if front.floorheight >= cam.fz {
            markfloor = false;
        }
        if front.ceilingheight <= cam.fz && front.ceilingpic != sky {
            markceiling = false;
        }
        if markceiling && *ceilp == PlaneRef::None {
            markceiling = false;
        }
        if markfloor && *floorp == PlaneRef::None {
            markfloor = false;
        }
        if markceiling {
            if let PlaneRef::P(i) = *ceilp {
                *ceilp = PlaneRef::P(self.check_plane(i, start, stop));
            }
        }
        if markfloor {
            if let PlaneRef::P(i) = *floorp {
                *floorp = PlaneRef::P(self.check_plane(i, start, stop));
            }
        }
        // light of the wall
        let mut q = (front.lightlevel >> 4) + cam.extralight;
        if seg.v1.1 == seg.v2.1 {
            q -= 1;
        } else if seg.v1.0 == seg.v2.0 {
            q += 1;
        }
        let q = q.clamp(0, 15);
        let fixedmap = cam.fixedcolormap;
        let cmaps = &assets.colormaps;

        let camz = cam.z;
        let ftop = worldtop as f64 / UNIT - camz;
        let fbot = worldbottom as f64 / UNIT - camz;
        let fhigh = worldhigh as f64 / UNIT - camz;
        let flow = worldlow as f64 / UNIT - camz;
        let midtex = if valid(midtex) { Some(&assets.textures[midtex]) } else { None };
        let toptex = if valid(toptex) { Some(&assets.textures[toptex]) } else { None };
        let bottomtex = if valid(bottomtex) { Some(&assets.textures[bottomtex]) } else { None };
        let mid_rel = mid_t as f64 / UNIT - camz;
        let top_rel = top_t as f64 / UNIT - camz;
        let bot_rel = bot_t as f64 / UNIT - camz;
        let texoff = (seg.offset as f64 + side.textureoffset as f64) / UNIT;
        let has_back = back.is_some();
        let masked_first = self.mcols.len();
        let ceilsky = *ceilp == PlaneRef::Sky;
        let floorsky = *floorp == PlaneRef::Sky;

        let dd = sv.d2 - sv.d1;
        let dl = sv.l2 - sv.l1;
        for x in start..=stop {
            let xi = x as usize;
            let txv = self.tx[xi];
            let den = dl - txv * dd;
            let mut t = if den.abs() > 1e-12 { (txv * sv.d1 - sv.l1) / den } else { sv.t0 };
            if !(t >= sv.t0) {
                t = sv.t0;
            }
            if t > sv.t1 {
                t = sv.t1;
            }
            let d = (sv.d1 + t * dd).max(NEAR);
            let scale = FOCAL / d;
            let inv = d / FOCAL;
            let first_below = |h: f64| -> i32 {
                let yf = CENTERY - h * scale;
                (yf - 0.5).ceil().clamp(-100000.0, 100000.0) as i32
            };
            let u = t * sv.len + texoff;
            let df = d as f32;
            let uc = self.ceilclip[xi];
            let lc = self.floorclip[xi];
            let a = first_below(ftop).max(uc + 1);
            let zb = (first_below(fbot) - 1).min(lc - 1);
            let light = if fixedmap != 0 { fixedmap as usize } else { scale_light(q, d) };
            let cmap = &cmaps[light * 256..light * 256 + 256];
            if markceiling {
                let top = uc + 1;
                let bot = (a - 1).min(lc - 1);
                if top <= bot {
                    if ceilsky {
                        self.draw_sky(ctx, fb, x, top, bot, df);
                    } else if let PlaneRef::P(pi) = *ceilp {
                        let p = &mut self.planes[pi];
                        p.top[xi + 1] = top as u16;
                        p.bottom[xi + 1] = bot as u16;
                    }
                }
            }
            if markfloor {
                let top = (zb + 1).max(uc + 1);
                let bot = lc - 1;
                if top <= bot {
                    if floorsky {
                        self.draw_sky(ctx, fb, x, top, bot, df);
                    } else if let PlaneRef::P(pi) = *floorp {
                        let p = &mut self.planes[pi];
                        p.top[xi + 1] = top as u16;
                        p.bottom[xi + 1] = bot as u16;
                    }
                }
            }
            if !has_back {
                if let Some(tex) = midtex {
                    draw_wall_col(fb, &mut self.depth, &mut self.ftag, x, a, zb, tex, u, mid_rel, inv, cmap, df);
                }
                self.ceilclip[xi] = VH as i32;
                self.floorclip[xi] = -1;
                continue;
            }
            let mut nu = uc;
            let mut nl = lc;
            if let Some(tex) = toptex {
                let y = (first_below(fhigh) - 1).min(lc - 1);
                if y >= a {
                    draw_wall_col(fb, &mut self.depth, &mut self.ftag, x, a, y, tex, u, top_rel, inv, cmap, df);
                    nu = y;
                } else {
                    nu = a - 1;
                }
            } else if markceiling {
                nu = a - 1;
            }
            if let Some(tex) = bottomtex {
                let y = first_below(flow).max(nu + 1);
                if y <= zb {
                    draw_wall_col(fb, &mut self.depth, &mut self.ftag, x, y, zb, tex, u, bot_rel, inv, cmap, df);
                    nl = y;
                } else {
                    nl = zb + 1;
                }
            } else if markfloor {
                nl = zb + 1;
            }
            self.ceilclip[xi] = nu;
            self.floorclip[xi] = nl;
            if maskedtex != 0 && nu + 1 <= nl - 1 {
                self.mcols.push(MaskedCol { x, d, u, top: nu + 1, bottom: nl - 1 });
            }
        }
        if maskedtex != 0 && maskedtex < assets.textures.len() && self.mcols.len() > masked_first {
            let bk = back.unwrap();
            let shown_h = assets.textures[maskedtex].height as i64 * FRACUNIT as i64;
            let topedge = if line.flags & ML_DONTPEGBOTTOM != 0 {
                front.floorheight.max(bk.floorheight) as i64 + shown_h
            } else {
                front.ceilingheight.min(bk.ceilingheight) as i64
            } + rowoff;
            let mut mq = (front.lightlevel >> 4) + cam.extralight;
            if seg.v1.1 == seg.v2.1 {
                mq -= 1;
            } else if seg.v1.0 == seg.v2.0 {
                mq += 1;
            }
            self.masked.push(MaskedSeg {
                tex: maskedtex,
                tmid: topedge as f64 / UNIT - camz,
                q: mq.clamp(0, 15),
                first: masked_first,
                count: self.mcols.len() - masked_first,
            });
        }
    }

    fn draw_sky(&mut self, ctx: &Ctx, fb: &mut [u8], x: i32, y0: i32, y1: i32, d: f32) {
        let y0 = y0.max(0);
        let y1 = y1.min(VH as i32 - 1);
        if ctx.skytex >= ctx.assets.textures.len() {
            for y in y0..=y1 {
                let i = y as usize * VW + x as usize;
                self.depth[i] = d;
            }
            return;
        }
        let tex = &ctx.assets.textures[ctx.skytex];
        let h = tex.height.max(1);
        let col = &tex.pixels[(self.skycol[x as usize] as usize) * h as usize..][..h as usize];
        for y in y0..=y1 {
            // row: 100 units at the middle, half a texture row per pixel
            let r = ((100.0 + (y as f64 + 0.5 - CENTERY) * 0.5).floor() as i32).rem_euclid(h);
            let i = y as usize * VW + x as usize;
            fb[i] = col[r as usize];
            self.depth[i] = d;
        }
    }

    /// Chapter 09 §6.2: the surfaces, in rows.
    fn draw_planes(&mut self, ctx: &Ctx, fb: &mut [u8]) {
        let cam = ctx.cam;
        for pi in 0..self.nplanes {
            let (minx, maxx) = (self.planes[pi].minx, self.planes[pi].maxx);
            if minx > maxx {
                continue;
            }
            let p = &mut self.planes[pi];
            p.top[minx as usize] = UNSET;
            p.top[(maxx + 2) as usize] = UNSET;
            let flatnum = ctx.game.flow.flattranslation.get(p.pic as usize).copied().unwrap_or(p.pic);
            let flat = ctx.assets.flat_pixels(ctx.wad, flatnum);
            let hrel = p.height as f64 / UNIT - cam.z;
            let is_floor = hrel < 0.0;
            let tag = if is_floor { (p.height >> 16).clamp(-32767, 32767) as i16 } else { NOFLOOR };
            let q = ((p.light >> 4) + cam.extralight).clamp(0, 15);
            let info = SpanInfo { flat, hrel, tag, q };
            let top = std::mem::take(&mut self.planes[pi].top);
            let bottom = std::mem::take(&mut self.planes[pi].bottom);
            for x in minx..=maxx + 1 {
                let xi = x as usize;
                let mut t1 = if top[xi] == UNSET { 1000 } else { top[xi] as i32 };
                let mut b1 = if top[xi] == UNSET { -1 } else { bottom[xi] as i32 };
                let mut t2 = if top[xi + 1] == UNSET { 1000 } else { top[xi + 1] as i32 };
                let mut b2 = if top[xi + 1] == UNSET { -1 } else { bottom[xi + 1] as i32 };
                while t1 < t2 && t1 <= b1 {
                    self.map_span(ctx, &info, fb, t1, self.spanstart[t1 as usize], x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_span(ctx, &info, fb, b1, self.spanstart[b1 as usize], x - 1);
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
            self.planes[pi].top = top;
            self.planes[pi].bottom = bottom;
        }
    }

    fn map_span(&mut self, ctx: &Ctx, info: &SpanInfo, fb: &mut [u8], y: i32, x1: i32, x2: i32) {
        if y < 0 || y >= VH as i32 || x1 > x2 {
            return;
        }
        let cam = ctx.cam;
        let dy = y as f64 + 0.5 - CENTERY;
        let mut dist = if dy.abs() > 1e-9 { -info.hrel * FOCAL / dy } else { 1e9 };
        if !(dist > 0.0) || !dist.is_finite() {
            dist = 1e6;
        }
        let light = if cam.fixedcolormap != 0 { cam.fixedcolormap as usize } else { plane_light(info.q, dist) };
        let cmap = &ctx.assets.colormaps[light * 256..light * 256 + 256];
        let row = y as usize * VW;
        let df = dist as f32;
        let flat = match info.flat {
            Some(f) => f,
            None => {
                for x in x1..=x2 {
                    let i = row + x as usize;
                    self.depth[i] = df;
                    self.ftag[i] = info.tag;
                }
                return;
            }
        };
        // world position of the pixel centre of column x1, and the step per column
        let txv = self.tx[x1 as usize];
        let wx = cam.x + dist * (cam.cos - txv * cam.sin);
        let wy = cam.y + dist * (cam.sin + txv * cam.cos);
        let sx = dist * cam.sin / FOCAL;
        let sy = -dist * cam.cos / FOCAL;
        let mut u = (wx.rem_euclid(64.0) * UNIT) as i32;
        let mut v = ((-wy).rem_euclid(64.0) * UNIT) as i32;
        let du = (sx * UNIT) as i32;
        let dv = (-sy * UNIT) as i32;
        for x in x1..=x2 {
            let i = row + x as usize;
            let spot = (((v >> 16) & 63) << 6) as usize + ((u >> 16) & 63) as usize;
            fb[i] = cmap[flat[spot] as usize];
            self.depth[i] = df;
            self.ftag[i] = info.tag;
            u = u.wrapping_add(du);
            v = v.wrapping_add(dv);
        }
    }

    /// Chapter 09 §10, with a depth for each pixel: the texture appears once in height.
    fn draw_masked(&mut self, ctx: &Ctx, fb: &mut [u8]) {
        let cam = ctx.cam;
        let assets = ctx.assets;
        for ms in self.masked.iter() {
            let tex = &assets.textures[ms.tex];
            let h = tex.height;
            for mc in &self.mcols[ms.first..ms.first + ms.count] {
                let col = ((mc.u.floor() as i64) as i32 & tex.widthmask) as usize;
                if col >= tex.width as usize {
                    continue;
                }
                let scale = FOCAL / mc.d;
                // rows where the texture is: from tmid down tmid - h
                let ytop = CENTERY - ms.tmid * scale;
                let ybot = ytop + h as f64 * scale;
                let y0 = ((ytop - 0.5).ceil() as i64).max(mc.top as i64).max(0) as i32;
                let y1 = (((ybot - 0.5).ceil() as i64) - 1).min(mc.bottom as i64).min(VH as i64 - 1) as i32;
                if y0 > y1 {
                    continue;
                }
                let light = if cam.fixedcolormap != 0 { cam.fixedcolormap as usize } else { scale_light(ms.q, mc.d) };
                let cmap = &assets.colormaps[light * 256..light * 256 + 256];
                let base = col * h as usize;
                let df = mc.d as f32;
                let inv = mc.d / FOCAL;
                for y in y0..=y1 {
                    let r = ((y as f64 + 0.5 - ytop) * inv).floor() as i32;
                    if r < 0 || r >= h {
                        continue;
                    }
                    let k = base + r as usize;
                    if !tex.opaque[k] {
                        continue;
                    }
                    let i = y as usize * VW + mc.x as usize;
                    if df < self.depth[i] {
                        fb[i] = cmap[tex.pixels[k] as usize];
                        self.depth[i] = df;
                        self.ftag[i] = NOFLOOR;
                    }
                }
            }
        }
    }
}

struct SegView {
    d1: f64,
    l1: f64,
    d2: f64,
    l2: f64,
    t0: f64,
    t1: f64,
    len: f64,
}

struct SpanInfo<'a> {
    flat: Option<&'a [u8]>,
    hrel: f64,
    tag: i16,
    q: i32,
}

/// Depth and left side of a point in the camera's view.
#[inline]
pub fn to_view(cam: &Cam, x: f64, y: f64) -> (f64, f64) {
    let dx = x - cam.x;
    let dy = y - cam.y;
    (dx * cam.cos + dy * cam.sin, -dx * cam.sin + dy * cam.cos)
}

/// One column of a wall: rows y0..=y1, the texture's top edge `trel` above the eye.
#[allow(clippy::too_many_arguments)]
#[inline]
fn draw_wall_col(
    fb: &mut [u8],
    depth: &mut [f32],
    ftag: &mut [i16],
    x: i32,
    y0: i32,
    y1: i32,
    tex: &Texture,
    u: f64,
    trel: f64,
    inv: f64,
    cmap: &[u8],
    d: f32,
) {
    let y0 = y0.max(0);
    let y1 = y1.min(VH as i32 - 1);
    if y0 > y1 {
        return;
    }
    let h = tex.height.max(1);
    let col = ((u.floor() as i64) as i32 & tex.widthmask) as usize;
    let col = col.min(tex.width.max(1) as usize - 1);
    let pix = &tex.pixels[col * h as usize..col * h as usize + h as usize];
    // texture row at the centre of row y0
    // rows go down from the top edge
    let v = trel - (CENTERY - (y0 as f64 + 0.5)) * inv;
    let hf = h as f64;
    let v = v.rem_euclid(hf);
    let mut frac = (v * UNIT) as i64;
    let step = (inv * UNIT) as i64;
    let hmax = (h as i64) << 16;
    let mut i = y0 as usize * VW + x as usize;
    if h & (h - 1) == 0 {
        let mask = h - 1;
        let mut f = frac as i32;
        let st = step as i32;
        for _ in y0..=y1 {
            let r = ((f >> 16) & mask) as usize;
            fb[i] = cmap[pix[r] as usize];
            depth[i] = d;
            ftag[i] = NOFLOOR;
            f = f.wrapping_add(st);
            i += VW;
        }
    } else {
        let step = step % hmax;
        for _ in y0..=y1 {
            if frac >= hmax {
                frac -= hmax;
            }
            let r = ((frac >> 16) as usize).min(h as usize - 1);
            fb[i] = cmap[pix[r] as usize];
            depth[i] = d;
            ftag[i] = NOFLOOR;
            frac += step;
            i += VW;
        }
    }
}
