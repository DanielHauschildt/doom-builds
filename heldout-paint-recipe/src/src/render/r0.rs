//! The classic picture (chapter 09), used for view 0 and, with a depth buffer, for view 1.
use super::data::*;
use crate::game::fixed::*;
use crate::game::info::{mf, TANTOANGLE};
use crate::game::level::*;
use crate::game::paint::WallPart;
use crate::game::*;
use crate::video::Frame;

const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MAXSHORT: i16 = 0x7fff;
const UNUSED: u16 = 0xffff;
const FUZZ: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];
const CHECKCOORD: [[usize; 4]; 11] = [[3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0; 4], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0]];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cfg {
    pub w: i32,
    pub h: i32,
    pub d: i32,
    pub ox: i32,
    pub oy: i32,
    /// V for light tables
    pub light_v: i32,
    /// shift from scale to light index j
    pub light_shift: u32,
    pub view1: bool,
}

struct Plane {
    height: Fixed,
    picnum: i32,
    light: i32,
    minx: i32,
    maxx: i32,
    top: Vec<u16>,
    bottom: Vec<u16>,
}

#[derive(Clone)]
struct DrawSeg {
    seg: usize,
    x1: i32,
    x2: i32,
    scale1: Fixed,
    scale2: Fixed,
    scalestep: Fixed,
    silhouette: i32,
    bsilheight: Fixed,
    tsilheight: Fixed,
    /// offsets into openings (index of column 0), None: no clip; Some(-1)/(-2) fixed arrays
    sprtopclip: Clip,
    sprbottomclip: Clip,
    maskedcol: Option<isize>,
}

#[derive(Clone, Copy, PartialEq)]
enum Clip {
    None,
    ScreenHeight,
    NegOne,
    Open(isize),
}

#[derive(Clone, Copy)]
enum SprSrc {
    Lump(usize),
    Flag(usize),
}

#[derive(Clone, Copy, PartialEq)]
pub enum DrawMode {
    Normal,
    /// only every second pixel
    Checker,
    /// player never lost: hidden pixels drawn as a chess board
    NeverLost,
}

#[derive(Clone, Copy)]
struct VisSprite {
    x1: i32,
    x2: i32,
    gx: Fixed,
    gy: Fixed,
    gz: Fixed,
    gzt: Fixed,
    startfrac: Fixed,
    scale: Fixed,
    xiscale: Fixed,
    texturemid: Fixed,
    src: SprSrc,
    /// None = shadow
    cmap: Option<usize>,
    flags: u32,
    paint: ObjPaint,
    left: i32,
    top: i32,
    mode: DrawMode,
    zscale: i32,
}

#[derive(Clone, Copy)]
struct SegSplat {
    along: f32,
    zc: f32,
    r: f32,
    part: WallPart,
    color: u8,
    seed: u32,
}

pub struct R0 {
    pub cfg: Cfg,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    scalelight: Vec<[u8; 48]>,
    zlight: Vec<[u8; 128]>,
    centerx: i32,
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    pub viewx: Fixed,
    pub viewy: Fixed,
    pub viewz: Fixed,
    pub viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: Option<usize>,
    solidsegs: Vec<(i32, i32)>,
    ceilingclip: Vec<i16>,
    floorclip: Vec<i16>,
    planes: Vec<Plane>,
    numplanes: usize,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    vissprites: Vec<VisSprite>,
    nvis_limit: usize,
    sector_stamp: Vec<u32>,
    stamp: u32,
    pub seen_lines: Vec<usize>,
    spanstart: Vec<i32>,
    pub zbuf: Vec<i32>,
    pub fuzzpos: usize,
    mark_only: bool,
    flag_patches: Vec<Vec<u8>>,
    splats_by_line: Vec<Vec<usize>>,
    divers: Vec<(f32, f32, f32, f32)>,
    // current seg state
    frontsector: usize,
    pub hide_body: Option<MobjId>,
}

fn clamp_light(l: i32) -> usize {
    l.clamp(0, 15) as usize
}

pub fn encode_patch(img: &Img) -> Vec<u8> {
    let mut v = vec![0u8; 8 + 4 * img.w as usize];
    v[0..2].copy_from_slice(&(img.w as i16).to_le_bytes());
    v[2..4].copy_from_slice(&(img.h as i16).to_le_bytes());
    v[4..6].copy_from_slice(&(img.left as i16).to_le_bytes());
    v[6..8].copy_from_slice(&(img.top as i16).to_le_bytes());
    for x in 0..img.w {
        let o = v.len() as u32;
        v[8 + 4 * x as usize..12 + 4 * x as usize].copy_from_slice(&o.to_le_bytes());
        let mut y = 0;
        while y < img.h {
            if !img.solid[(x * img.h + y) as usize] {
                y += 1;
                continue;
            }
            let s = y;
            while y < img.h && img.solid[(x * img.h + y) as usize] {
                y += 1;
            }
            v.push(s as u8);
            v.push((y - s) as u8);
            v.push(0);
            for k in s..y {
                v.push(img.pix[(x * img.h + k) as usize]);
            }
            v.push(0);
        }
        v.push(0xff);
    }
    v
}

#[inline]
fn byte(buf: &[u8], i: isize) -> u8 {
    if i >= 0 && (i as usize) < buf.len() { buf[i as usize] } else { 0 }
}

/// Angle from the eye (chapter 02) to a point.
#[inline]
fn point_to_dist(vx: Fixed, vy: Fixed, x: Fixed, y: Fixed) -> Fixed {
    let mut dx = x.wrapping_sub(vx).wrapping_abs();
    let mut dy = y.wrapping_sub(vy).wrapping_abs();
    if dy > dx {
        std::mem::swap(&mut dx, &mut dy);
    }
    if dx == 0 {
        return 0;
    }
    let t = ((fixed_div(dy, dx) >> 5) as usize).min(2048);
    let angle = (TANTOANGLE[t].wrapping_add(ANG90)) >> ANGLETOFINESHIFT;
    fixed_div(dx, finesine(angle as usize))
}

impl R0 {
    pub fn new(cfg: Cfg, rd: &RData) -> R0 {
        let mut r = R0 {
            cfg,
            viewangletox: vec![0; 4096],
            xtoviewangle: vec![0; cfg.w as usize + 1],
            clipangle: 0,
            yslope: vec![0; cfg.h as usize],
            distscale: vec![0; cfg.w as usize],
            scalelight: vec![[0; 48]; 16],
            zlight: vec![[0; 128]; 16],
            centerx: cfg.w / 2,
            centery: cfg.h / 2,
            centerxfrac: (cfg.w / 2) << 16,
            centeryfrac: (cfg.h / 2) << 16,
            projection: (cfg.w / 2) << 16,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: None,
            solidsegs: Vec::new(),
            ceilingclip: vec![0; cfg.w as usize],
            floorclip: vec![0; cfg.w as usize],
            planes: Vec::new(),
            numplanes: 0,
            floorplane: None,
            ceilingplane: None,
            drawsegs: Vec::new(),
            openings: Vec::new(),
            vissprites: Vec::new(),
            nvis_limit: 128,
            sector_stamp: Vec::new(),
            stamp: 0,
            seen_lines: Vec::new(),
            spanstart: vec![0; cfg.h as usize],
            zbuf: if cfg.view1 { vec![0; (cfg.w * cfg.h) as usize] } else { Vec::new() },
            fuzzpos: 0,
            mark_only: false,
            flag_patches: rd.flags.iter().map(encode_patch).collect(),
            splats_by_line: Vec::new(),
            divers: Vec::new(),
            frontsector: 0,
            hide_body: None,
        };
        let w = cfg.w;
        let focallength = fixed_div(r.centerxfrac, finetangent(3072));
        for i in 0..4096 {
            let t = finetangent(i);
            let x = if t > FRACUNIT * 2 {
                -1
            } else if t < -FRACUNIT * 2 {
                w + 1
            } else {
                let t = fixed_mul(t, focallength);
                ((r.centerxfrac - t + FRACUNIT - 1) >> 16).clamp(-1, w + 1)
            };
            r.viewangletox[i] = x;
        }
        for x in 0..=w {
            let mut i = 0;
            while r.viewangletox[i] > x {
                i += 1;
            }
            r.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for v in r.viewangletox.iter_mut() {
            if *v == -1 {
                *v = 0;
            } else if *v == w + 1 {
                *v = w;
            }
        }
        r.clipangle = r.xtoviewangle[0];
        let gw = w * cfg.d;
        for i in 0..cfg.h {
            let dy = ((i - cfg.h / 2) << 16) + FRACUNIT / 2;
            r.yslope[i as usize] = fixed_div((gw / 2) * FRACUNIT, dy.abs());
        }
        for i in 0..w as usize {
            let c = finecosine(fine(r.xtoviewangle[i]));
            r.distscale[i] = fixed_div(FRACUNIT, c.abs());
        }
        for i in 0..16 {
            let start = (15 - i) * 4;
            for j in 0..48 {
                r.scalelight[i as usize][j as usize] = (start - (160 * j / cfg.light_v)).clamp(0, 31) as u8;
            }
            for j in 0..128 {
                r.zlight[i as usize][j as usize] = (start - 80 / (j + 1)).clamp(0, 31) as u8;
            }
        }
        r
    }

    #[inline]
    fn pix(&self, x: i32, y: i32, fw: usize) -> usize {
        (self.cfg.oy + y) as usize * fw + (self.cfg.ox + x * self.cfg.d) as usize
    }

    /// Only walks the walls to find the lines view 0 would mark as seen.
    pub fn mark_lines(&mut self, game: &Game, vx: Fixed, vy: Fixed, vangle: Angle) -> Vec<usize> {
        self.mark_only = true;
        self.viewx = vx;
        self.viewy = vy;
        self.viewangle = vangle;
        self.begin_frame(game);
        self.render_bsp(game);
        self.mark_only = false;
        std::mem::take(&mut self.seen_lines)
    }

    fn begin_frame(&mut self, game: &Game) {
        let w = self.cfg.w;
        self.viewsin = sin_a(self.viewangle);
        self.viewcos = cos_a(self.viewangle);
        self.solidsegs.clear();
        self.solidsegs.push((-0x7fffffff, -1));
        self.solidsegs.push((w, 0x7fffffff));
        for x in 0..w as usize {
            self.ceilingclip[x] = -1;
            self.floorclip[x] = self.cfg.h as i16;
        }
        self.numplanes = 0;
        self.drawsegs.clear();
        self.openings.clear();
        self.vissprites.clear();
        self.seen_lines.clear();
        self.stamp = self.stamp.wrapping_add(1);
        if self.sector_stamp.len() != game.level.sectors.len() {
            self.sector_stamp = vec![0; game.level.sectors.len()];
        }
    }

    /// Draws a picture. `eye`: (x, y, z, angle). Returns lines seen.
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, game: &Game, rd: &mut RData, frame: &mut Frame, eye: (Fixed, Fixed, Fixed, Angle), pn: usize, draw_weapon: bool, body_mode: DrawMode) {
        let p = &game.players[pn];
        self.viewx = eye.0;
        self.viewy = eye.1;
        self.viewz = eye.2;
        self.viewangle = eye.3;
        self.extralight = p.extralight;
        self.fixedcolormap = if p.fixedcolormap != 0 { Some(p.fixedcolormap as usize) } else { None };
        self.begin_frame(game);
        if self.cfg.view1 {
            self.zbuf.iter_mut().for_each(|z| *z = 0);
        }
        // splat index
        if self.splats_by_line.len() != game.level.lines.len() {
            self.splats_by_line = vec![Vec::new(); game.level.lines.len()];
        }
        for v in self.splats_by_line.iter_mut() {
            v.clear();
        }
        for (i, s) in game.paint.wall_splats.iter().enumerate() {
            if s.line < self.splats_by_line.len() {
                self.splats_by_line[s.line].push(i);
            }
        }
        self.divers.clear();
        for q in 0..MAXPLAYERS {
            if game.playeringame[q] && game.players[q].diving {
                if let Some(mo) = game.players[q].mo {
                    let m = &game.mobjs[mo as usize];
                    self.divers.push(((m.x >> 16) as f32, (m.y >> 16) as f32, m.momx as f32 / 65536.0, m.momy as f32 / 65536.0));
                }
            }
        }
        self.render_bsp_draw(game, rd, frame);
        if !self.cfg.view1 && self.openings.len() > 20480 {
            fatal("R_DrawPlanes: opening overflow");
        }
        self.draw_planes(game, rd, frame);
        if self.cfg.view1 {
            self.add_all_sprites(game, rd, pn, body_mode);
        }
        self.draw_masked(game, rd, frame);
        if draw_weapon && !p.diving {
            self.draw_psprites(game, rd, frame, pn);
        }
    }

    fn render_bsp(&mut self, game: &Game) {
        let n = game.level.nodes.len();
        if n == 0 {
            self.subsector(game, 0, None);
        } else {
            self.bsp_node(game, n - 1, &mut None);
        }
    }

    fn render_bsp_draw(&mut self, game: &Game, rd: &mut RData, frame: &mut Frame) {
        let n = game.level.nodes.len();
        let mut ctx = Some((rd, frame));
        if n == 0 {
            self.subsector(game, 0, ctx.as_mut().map(|(a, b)| (&mut **a, &mut **b)));
        } else {
            self.bsp_node(game, n - 1, &mut ctx);
        }
    }

    fn bsp_node(&mut self, game: &Game, num: usize, ctx: &mut Option<(&mut RData, &mut Frame)>) {
        let node = &game.level.nodes[num];
        let side = Level::point_on_node_side(self.viewx, self.viewy, node);
        let c = node.children[side];
        if c & 0x8000 != 0 {
            self.subsector(game, (c & 0x7fff) as usize, ctx.as_mut().map(|(a, b)| (&mut **a, &mut **b)));
        } else {
            self.bsp_node(game, c as usize, ctx);
        }
        let node = &game.level.nodes[num];
        if self.check_bbox(&node.bbox[side ^ 1]) {
            let c = node.children[side ^ 1];
            if c & 0x8000 != 0 {
                self.subsector(game, (c & 0x7fff) as usize, ctx.as_mut().map(|(a, b)| (&mut **a, &mut **b)));
            } else {
                self.bsp_node(game, c as usize, ctx);
            }
        }
    }

    fn check_bbox(&self, b: &[Fixed; 4]) -> bool {
        let bx = if self.viewx <= b[BOXLEFT] {
            0
        } else if self.viewx < b[BOXRIGHT] {
            1
        } else {
            2
        };
        let by = if self.viewy >= b[BOXTOP] {
            0
        } else if self.viewy > b[BOXBOTTOM] {
            1
        } else {
            2
        };
        let pos = (by << 2) + bx;
        if pos == 5 {
            return true;
        }
        let cc = CHECKCOORD[pos];
        let (x1, y1, x2, y2) = (b[cc[0]], b[cc[1]], b[cc[2]], b[cc[3]]);
        let mut a1 = point_to_angle2(self.viewx, self.viewy, x1, y1).wrapping_sub(self.viewangle);
        let mut a2 = point_to_angle2(self.viewx, self.viewy, x2, y2).wrapping_sub(self.viewangle);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 {
            return true;
        }
        let ca = self.clipangle;
        let mut tspan = a1.wrapping_add(ca);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            a1 = ca;
        }
        tspan = ca.wrapping_sub(a2);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            a2 = ca.wrapping_neg();
        }
        let sx1 = self.viewangletox[(a1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let mut sx2 = self.viewangletox[(a2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut s = 0;
        while self.solidsegs[s].1 < sx2 {
            s += 1;
        }
        !(sx1 >= self.solidsegs[s].0 && sx2 <= self.solidsegs[s].1)
    }

    fn find_plane(&mut self, game: &Game, mut height: Fixed, picnum: i32, mut light: i32) -> usize {
        if picnum == game.assets.skyflatnum {
            height = 0;
            light = 0;
        }
        for i in 0..self.numplanes {
            let p = &self.planes[i];
            if p.height == height && p.picnum == picnum && p.light == light {
                return i;
            }
        }
        self.new_plane(height, picnum, light, self.cfg.w, -1)
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, light: i32, minx: i32, maxx: i32) -> usize {
        if self.numplanes == 128 && !self.cfg.view1 {
            fatal("R_FindPlane: no more visplanes");
        }
        let w = self.cfg.w as usize + 2;
        if self.numplanes == self.planes.len() {
            self.planes.push(Plane { height, picnum, light, minx, maxx, top: vec![UNUSED; w], bottom: vec![0; w] });
        } else {
            let p = &mut self.planes[self.numplanes];
            p.height = height;
            p.picnum = picnum;
            p.light = light;
            p.minx = minx;
            p.maxx = maxx;
            p.top.iter_mut().for_each(|t| *t = UNUSED);
        }
        self.numplanes += 1;
        self.numplanes - 1
    }

    fn check_plane(&mut self, pi: usize, start: i32, stop: i32) -> usize {
        let p = &self.planes[pi];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != UNUSED {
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
        let (h, pic, l) = (p.height, p.picnum, p.light);
        self.new_plane(h, pic, l, start, stop)
    }

    fn subsector(&mut self, game: &Game, num: usize, mut ctx: Option<(&mut RData, &mut Frame)>) {
        let lv = &game.level;
        let sub = &lv.subsectors[num];
        let sec = &lv.sectors[sub.sector];
        self.frontsector = sub.sector;
        if !self.mark_only {
            self.floorplane = if sec.floorheight < self.viewz { Some(self.find_plane(game, sec.floorheight, sec.floorpic, sec.lightlevel)) } else { None };
            self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == game.assets.skyflatnum { Some(self.find_plane(game, sec.ceilingheight, sec.ceilingpic, sec.lightlevel)) } else { None };
            if !self.cfg.view1 {
                self.add_sprites(game, sub.sector, ctx.as_mut().map(|(a, _)| &mut **a));
            }
        }
        for i in sub.firstline..sub.firstline + sub.numlines {
            self.add_line(game, i, ctx.as_mut().map(|(a, b)| (&mut **a, &mut **b)));
        }
        if !self.cfg.view1 && self.solidsegs.len() > 32 {
            fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, game: &Game, segi: usize, mut ctx: Option<(&mut RData, &mut Frame)>) {
        let lv = &game.level;
        let seg = &lv.segs[segi];
        let a1 = point_to_angle2(self.viewx, self.viewy, seg.v1.x, seg.v1.y);
        let a2 = point_to_angle2(self.viewx, self.viewy, seg.v2.x, seg.v2.y);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 {
            return;
        }
        let rw_angle1 = a1;
        let mut a1 = a1.wrapping_sub(self.viewangle);
        let mut a2 = a2.wrapping_sub(self.viewangle);
        let ca = self.clipangle;
        let mut tspan = a1.wrapping_add(ca);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            a1 = ca;
        }
        tspan = ca.wrapping_sub(a2);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            a2 = ca.wrapping_neg();
        }
        let x1 = self.viewangletox[(a1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let x2 = self.viewangletox[(a2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if x1 == x2 {
            return;
        }
        let front = &lv.sectors[self.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = &lv.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else if back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic && back.lightlevel == front.lightlevel && lv.sides[seg.sidedef].midtexture == 0 {
                    return;
                } else {
                    false
                }
            }
        };
        let (first, last) = (x1, x2 - 1);
        let mut store = |me: &mut R0, a: i32, b: i32| me.store_wall_range(game, segi, rw_angle1, a, b, ctx.as_mut().map(|(x, y)| (&mut **x, &mut **y)));
        let ss = &mut self.solidsegs;
        let _ = ss;
        if solid {
            let mut start = 0;
            while self.solidsegs[start].1 < first - 1 {
                start += 1;
            }
            if first < self.solidsegs[start].0 {
                if last < self.solidsegs[start].0 - 1 {
                    store(self, first, last);
                    self.solidsegs.insert(start, (first, last));
                    return;
                }
                let f = self.solidsegs[start].0;
                store(self, first, f - 1);
                self.solidsegs[start].0 = first;
            }
            if last <= self.solidsegs[start].1 {
                return;
            }
            let mut next = start;
            let mut crunched = false;
            while last >= self.solidsegs[next + 1].0 - 1 {
                let (a, b) = (self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
                store(self, a, b);
                next += 1;
                if last <= self.solidsegs[next].1 {
                    self.solidsegs[start].1 = self.solidsegs[next].1;
                    crunched = true;
                    break;
                }
            }
            if !crunched {
                let a = self.solidsegs[next].1 + 1;
                store(self, a, last);
                self.solidsegs[start].1 = last;
            }
            if next != start {
                self.solidsegs.drain(start + 1..=next);
            }
        } else {
            let mut start = 0;
            while self.solidsegs[start].1 < first - 1 {
                start += 1;
            }
            if first < self.solidsegs[start].0 {
                if last < self.solidsegs[start].0 - 1 {
                    store(self, first, last);
                    return;
                }
                let f = self.solidsegs[start].0;
                store(self, first, f - 1);
            }
            if last <= self.solidsegs[start].1 {
                return;
            }
            while last >= self.solidsegs[start + 1].0 - 1 {
                let (a, b) = (self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
                store(self, a, b);
                start += 1;
                if last <= self.solidsegs[start].1 {
                    return;
                }
            }
            let a = self.solidsegs[start].1 + 1;
            store(self, a, last);
        }
    }

    fn scale_from_angle(&self, visangle: Angle, normal: Angle, dist: Fixed) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normal));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fixed_mul(self.projection, sineb).wrapping_mul(self.cfg.d);
        let den = fixed_mul(dist, sinea);
        if den > num >> 16 {
            fixed_div(num, den).clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    fn sprite_light(&self, light: i32, scale: Fixed) -> usize {
        let j = ((scale as u32) >> self.cfg.light_shift).min(47) as usize;
        self.scalelight[clamp_light(light)][j] as usize
    }

    #[allow(clippy::too_many_arguments)]
    fn store_wall_range(&mut self, game: &Game, segi: usize, rw_angle1: Angle, start: i32, stop: i32, ctx: Option<(&mut RData, &mut Frame)>) {
        if self.drawsegs.len() == 256 && !self.cfg.view1 {
            return;
        }
        let lv = &game.level;
        let seg = &lv.segs[segi];
        if self.mark_only {
            self.seen_lines.push(seg.linedef);
            self.drawsegs.push(DrawSeg { seg: segi, x1: start, x2: stop, scale1: 0, scale2: 0, scalestep: 0, silhouette: 0, bsilheight: 0, tsilheight: 0, sprtopclip: Clip::None, sprbottomclip: Clip::None, maskedcol: None });
            return;
        }
        let Some((rd, frame)) = ctx else { return };
        self.seen_lines.push(seg.linedef);
        let side = &lv.sides[seg.sidedef];
        let line = &lv.lines[seg.linedef];
        let front = &lv.sectors[self.frontsector];
        let back = seg.backsector.map(|b| &lv.sectors[b]);
        let sky = game.assets.skyflatnum;
        let tt = &game.texturetranslation;
        let texh = |t: i32| -> Fixed { game.assets.textures.get(t as usize).map(|x| x.height).unwrap_or(0) << FRACBITS };
        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = point_to_dist(self.viewx, self.viewy, seg.v1.x, seg.v1.y);
        let rw_distance = fixed_mul(hyp, finesine(fine(distangle)));
        let mut ds = DrawSeg { seg: segi, x1: start, x2: stop, scale1: 0, scale2: 0, scalestep: 0, silhouette: 0, bsilheight: 0, tsilheight: 0, sprtopclip: Clip::None, sprbottomclip: Clip::None, maskedcol: None };
        let mut rw_scale = self.scale_from_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]), rw_normalangle, rw_distance);
        ds.scale1 = rw_scale;
        let mut rw_scalestep = 0;
        if stop > start {
            ds.scale2 = self.scale_from_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]), rw_normalangle, rw_distance);
            rw_scalestep = ds.scale2.wrapping_sub(rw_scale) / (stop - start);
            ds.scalestep = rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }
        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let (mut midtex, mut toptex, mut bottomtex) = (0, 0, 0);
        let mut masked = false;
        let (mut rw_midtexturemid, mut rw_toptexturemid, mut rw_bottomtexturemid) = (0, 0, 0);
        let (mut markfloor, mut markceiling);
        let (mut worldhigh, mut worldlow) = (0, 0);
        match back {
            None => {
                midtex = tt.get(side.midtexture as usize).copied().unwrap_or(side.midtexture);
                markfloor = true;
                markceiling = true;
                rw_midtexturemid = if line.flags & ML_DONTPEGBOTTOM != 0 { front.floorheight.wrapping_add(texh(side.midtexture)).wrapping_sub(self.viewz) } else { worldtop };
                rw_midtexturemid = rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTH_;
                ds.sprtopclip = Clip::ScreenHeight;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = MAXINT;
                ds.tsilheight = MININT;
            }
            Some(back) => {
                if front.floorheight > back.floorheight {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = front.floorheight;
                } else if back.floorheight > self.viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = MAXINT;
                }
                if front.ceilingheight < back.ceilingheight {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = front.ceilingheight;
                } else if back.ceilingheight < self.viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = MININT;
                }
                if back.ceilingheight <= front.floorheight {
                    ds.sprbottomclip = Clip::NegOne;
                    ds.bsilheight = MAXINT;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floorheight >= front.ceilingheight {
                    ds.sprtopclip = Clip::ScreenHeight;
                    ds.tsilheight = MININT;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == sky && back.ceilingpic == sky {
                    worldtop = worldhigh;
                }
                markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    markceiling = true;
                    markfloor = true;
                }
                if worldhigh < worldtop {
                    toptex = tt.get(side.toptexture as usize).copied().unwrap_or(side.toptexture);
                    rw_toptexturemid = if line.flags & ML_DONTPEGTOP != 0 { worldtop } else { back.ceilingheight.wrapping_add(texh(side.toptexture)).wrapping_sub(self.viewz) };
                }
                if worldlow > worldbottom {
                    bottomtex = tt.get(side.bottomtexture as usize).copied().unwrap_or(side.bottomtexture);
                    rw_bottomtexturemid = if line.flags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(side.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    masked = true;
                    let base = self.openings.len() as isize - start as isize;
                    ds.maskedcol = Some(base);
                    self.openings.resize(self.openings.len() + (stop - start + 1) as usize, 0);
                }
            }
        }
        let segtextured = midtex != 0 || toptex != 0 || bottomtex != 0 || masked;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0;
        let mut lightnum = 0;
        if segtextured {
            let mut oa = rw_normalangle.wrapping_sub(rw_angle1);
            if oa > ANG180 {
                oa = oa.wrapping_neg();
            }
            if oa > ANG90 {
                oa = ANG90;
            }
            rw_offset = fixed_mul(hyp, finesine(fine(oa)));
            if rw_normalangle.wrapping_sub(rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            lightnum = (front.lightlevel >> 4) + self.extralight;
            if seg.v1.y == seg.v2.y {
                lightnum -= 1;
            } else if seg.v1.x == seg.v2.x {
                lightnum += 1;
            }
        }
        if front.floorheight >= self.viewz {
            markfloor = false;
        }
        if front.ceilingheight <= self.viewz && front.ceilingpic != sky {
            markceiling = false;
        }
        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fixed_mul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, rw_scale));
        let bottomstep = fixed_mul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, rw_scale));
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if back.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, rw_scale));
                pixhighstep = fixed_mul(rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, rw_scale));
                pixlowstep = fixed_mul(rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if markceiling {
            if let Some(cp) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(cp, start, stop));
            }
        }
        if markfloor {
            if let Some(fp) = self.floorplane {
                self.floorplane = Some(self.check_plane(fp, start, stop));
            }
        }
        // wall splats on this side
        let mut splats: Vec<SegSplat> = Vec::new();
        let linelen = ((line.dx as f64).powi(2) + (line.dy as f64).powi(2)).sqrt() as f32 / 65536.0;
        if segtextured && !self.splats_by_line.is_empty() {
            let fs = &lv.sectors[line.frontsector];
            let bs = line.backsector.map(|b| &lv.sectors[b]);
            for &si in &self.splats_by_line[seg.linedef] {
                let s = &game.paint.wall_splats[si];
                if s.side != seg.side {
                    continue;
                }
                let base = match (s.part, bs) {
                    (WallPart::Upper, Some(b)) => fs.ceilingheight.min(b.ceilingheight),
                    (WallPart::Lower, Some(b)) => fs.floorheight.max(b.floorheight),
                    _ => 0,
                };
                splats.push(SegSplat { along: s.along as f32 / 65536.0, zc: (base.wrapping_add(s.z)) as f32 / 65536.0, r: s.radius as f32 / 65536.0, part: s.part, color: s.color, seed: s.seed });
            }
        }
        let wad = rd.wad.clone();
        let assets = game.assets.clone();
        let cfg = self.cfg;
        let fw = frame.w;
        let h = cfg.h;
        let fixed = self.fixedcolormap;
        let mut scratch = [0u8; 128];
        let viewzf = self.viewz as f32 / 65536.0;
        for x in start..=stop {
            let xu = x as usize;
            let cc = self.ceilingclip[xu] as i32;
            let fc = self.floorclip[xu] as i32;
            let mut yl = (topfrac.wrapping_add((1 << 12) - 1)) >> 12;
            if yl < cc + 1 {
                yl = cc + 1;
            }
            if markceiling {
                if let Some(cp) = self.ceilingplane {
                    let top = cc + 1;
                    let mut bottom = yl - 1;
                    if bottom >= fc {
                        bottom = fc - 1;
                    }
                    if top <= bottom {
                        self.planes[cp].top[xu + 1] = top as u16;
                        self.planes[cp].bottom[xu + 1] = bottom as u16;
                    }
                }
            }
            let mut yh = bottomfrac >> 12;
            if yh >= fc {
                yh = fc - 1;
            }
            if markfloor {
                if let Some(fp) = self.floorplane {
                    let mut top = yh + 1;
                    let bottom = fc - 1;
                    if top <= cc {
                        top = cc + 1;
                    }
                    if top <= bottom {
                        self.planes[fp].top[xu + 1] = top as u16;
                        self.planes[fp].bottom[xu + 1] = bottom as u16;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut tcfix = 0;
            let mut cmapi = 0usize;
            let mut iscale = 0u32;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(self.xtoviewangle[xu]) >> ANGLETOFINESHIFT) as usize;
                tcfix = rw_offset.wrapping_sub(fixed_mul(finetangent(angle), rw_distance));
                texturecolumn = tcfix >> 16;
                cmapi = match fixed {
                    Some(f) => f,
                    None => self.sprite_light(lightnum, rw_scale),
                };
                iscale = 0xffff_ffffu32 / (rw_scale as u32).max(1);
            }
            // splat intervals for this column, in map z
            let mut iv: [(f32, f32, u8, WallPart); 8] = [(0.0, 0.0, 0, WallPart::Middle); 8];
            let mut niv = 0;
            if !splats.is_empty() {
                let a = (tcfix.wrapping_sub(side.textureoffset)) as f32 / 65536.0;
                let along = if seg.side == 0 { a } else { linelen - a };
                for s in &splats {
                    if niv >= 8 {
                        break;
                    }
                    for (lo, hi) in splat_column(s.along, s.zc, s.r, s.seed, along) {
                        if niv < 8 && hi > lo {
                            iv[niv] = (lo, hi, s.color, s.part);
                            niv += 1;
                        }
                    }
                }
            }
            let zbase = if cfg.view1 { rw_scale } else { 0 };
            let mut draw_wall = |me: &mut R0, rdm: &mut RData, frame: &mut Frame, tex: i32, y1: i32, y2: i32, tmid: Fixed, part: WallPart| {
                if y1 > y2 || tex <= 0 || tex as usize >= assets.textures.len() {
                    return;
                }
                if !cfg.view1 && (y1 < 0 || y2 >= 200) {
                    fatal("R_DrawColumn: bad column");
                }
                let cm = &rdm.colormaps[cmapi * 256..cmapi * 256 + 256];
                let t = &assets.textures[tex as usize];
                let mut frac = tmid.wrapping_add((y1 - me.centery).wrapping_mul(iscale as i32));
                let fstep = iscale as i32;
                // paint rows
                let mut rows: [(i32, i32, u8); 8] = [(0, 0, 0); 8];
                let mut nr = 0;
                for k in 0..niv {
                    let (lo, hi, c, p) = iv[k];
                    if p != part {
                        continue;
                    }
                    let sc = rw_scale as f32 / 65536.0;
                    let r1 = me.centery as f32 - (hi - viewzf) * sc;
                    let r2 = me.centery as f32 - (lo - viewzf) * sc;
                    rows[nr] = (r1.ceil() as i32, r2.floor() as i32, c);
                    nr += 1;
                }
                let paint_at = |y: i32| -> u8 {
                    for &(a, b, c) in &rows[..nr] {
                        if y >= a && y <= b {
                            return c;
                        }
                    }
                    0
                };
                if cfg.view1 {
                    rdm.dec_tex(&assets, tex as usize);
                    let rdm: &RData = rdm;
                    let img = rdm.tex(tex as usize);
                    let col = (texturecolumn & t.widthmask).rem_euclid(img.w) as usize;
                    let ih = img.h;
                    let src = &img.pix[col * ih as usize..(col + 1) * ih as usize];
                    let cm = &rdm.colormaps[cmapi * 256..cmapi * 256 + 256];
                    for y in y1..=y2 {
                        let mut c = src[(frac >> 16).rem_euclid(ih) as usize];
                        if nr > 0 {
                            let s = paint_at(y);
                            if s != 0 {
                                c = rdm.ramp[s as usize][c as usize];
                            }
                        }
                        let o = me.pix(x, y, fw);
                        frame.pixels[o] = cm[c as usize];
                        me.zbuf[(y * cfg.w + x) as usize] = zbase;
                        frac = frac.wrapping_add(fstep);
                    }
                } else {
                    let c = (texturecolumn & t.widthmask) as usize;
                    let ofs = *t.colofs.get(c).unwrap_or(&0) as usize;
                    let src: &[u8] = match t.collump.get(c).copied().flatten() {
                        Some(l) => {
                            let b = wad.lump(l);
                            &b[ofs.min(b.len())..]
                        }
                        None => &rdm.comp_ext[tex as usize][ofs.min(rdm.comp_ext[tex as usize].len())..],
                    };
                    let n = src.len().min(128);
                    scratch[..n].copy_from_slice(&src[..n]);
                    scratch[n..].iter_mut().for_each(|v| *v = 0);
                    for y in y1..=y2 {
                        let mut c = scratch[((frac >> 16) & 127) as usize];
                        if nr > 0 {
                            let s = paint_at(y);
                            if s != 0 {
                                c = rdm.ramp[s as usize][c as usize];
                            }
                        }
                        let o = me.pix(x, y, fw);
                        frame.pixels[o] = cm[c as usize];
                        if cfg.d == 2 {
                            frame.pixels[o + 1] = cm[c as usize];
                        }
                        frac = frac.wrapping_add(fstep);
                    }
                }
            };
            if midtex != 0 {
                draw_wall(self, rd, frame, midtex, yl, yh, rw_midtexturemid, WallPart::Middle);
                self.ceilingclip[xu] = h as i16;
                self.floorclip[xu] = -1;
            } else {
                if toptex != 0 {
                    let mut mid = pixhigh >> 12;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= fc {
                        mid = fc - 1;
                    }
                    if mid >= yl {
                        draw_wall(self, rd, frame, toptex, yl, mid, rw_toptexturemid, WallPart::Upper);
                        self.ceilingclip[xu] = mid as i16;
                    } else {
                        self.ceilingclip[xu] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xu] = (yl - 1) as i16;
                }
                if bottomtex != 0 {
                    let mut mid = (pixlow.wrapping_add((1 << 12) - 1)) >> 12;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    let ccn = self.ceilingclip[xu] as i32;
                    if mid <= ccn {
                        mid = ccn + 1;
                    }
                    if mid <= yh {
                        draw_wall(self, rd, frame, bottomtex, mid, yh, rw_bottomtexturemid, WallPart::Lower);
                        self.floorclip[xu] = mid as i16;
                    } else {
                        self.floorclip[xu] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xu] = (yh + 1) as i16;
                }
                if let Some(b) = ds.maskedcol {
                    self.openings[(b + x as isize) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }
        if (ds.silhouette & SIL_TOP != 0 || masked) && ds.sprtopclip == Clip::None {
            let b = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.ceilingclip[start as usize..=stop as usize].to_vec());
            ds.sprtopclip = Clip::Open(b);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || masked) && ds.sprbottomclip == Clip::None {
            let b = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.floorclip[start as usize..=stop as usize].to_vec());
            ds.sprbottomclip = Clip::Open(b);
        }
        if masked && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }
        if masked && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }
        self.drawsegs.push(ds);
    }

    fn draw_planes(&mut self, game: &Game, rd: &mut RData, frame: &mut Frame) {
        let wad = rd.wad.clone();
        let assets = game.assets.clone();
        let sky = assets.skyflatnum;
        let fw = frame.w;
        let cfg = self.cfg;
        let mut cachedheight = vec![0; cfg.h as usize];
        let mut cacheddist = vec![0; cfg.h as usize];
        let mut cachedxs = vec![0; cfg.h as usize];
        let mut cachedys = vec![0; cfg.h as usize];
        let a = self.viewangle.wrapping_sub(ANG90);
        let basexscale = fixed_div(finecosine(fine(a)), self.centerxfrac);
        let baseyscale = fixed_div(finesine(fine(a)), self.centerxfrac).wrapping_neg();
        for pi in 0..self.numplanes {
            let (minx, maxx) = (self.planes[pi].minx, self.planes[pi].maxx);
            if minx > maxx {
                continue;
            }
            let picnum = self.planes[pi].picnum;
            if picnum == sky {
                let iscale = (FRACUNIT * 320 / cfg.w) >> (cfg.d - 1);
                let texi = game.skytexture.max(0) as usize;
                if texi >= assets.textures.len() {
                    continue;
                }
                let t = &assets.textures[texi];
                for x in minx..=maxx {
                    let yl = self.planes[pi].top[(x + 1) as usize] as i32;
                    let yh = self.planes[pi].bottom[(x + 1) as usize] as i32;
                    if yl > yh || yl == UNUSED as i32 {
                        continue;
                    }
                    if !cfg.view1 && (yl < 0 || yh >= 200) {
                        fatal("R_DrawColumn: bad column");
                    }
                    let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22) as i32;
                    let mut frac = (100 * FRACUNIT).wrapping_add((yl - self.centery).wrapping_mul(iscale));
                    if cfg.view1 {
                        rd.dec_tex(&assets, texi);
                    }
                    let cm = &rd.colormaps[0..256];
                    if cfg.view1 {
                        let img = rd.tex(texi);
                        let col = (angle & t.widthmask).rem_euclid(img.w) as usize;
                        let ih = img.h;
                        for y in yl..=yh {
                            let c = img.pix[col * ih as usize + (frac >> 16).rem_euclid(ih) as usize];
                            let o = self.pix(x, y, fw);
                            frame.pixels[o] = cm[c as usize];
                            frac = frac.wrapping_add(iscale);
                        }
                    } else {
                        let c = (angle & t.widthmask) as usize;
                        let ofs = *t.colofs.get(c).unwrap_or(&0) as usize;
                        let src: &[u8] = match t.collump.get(c).copied().flatten() {
                            Some(l) => {
                                let b = wad.lump(l);
                                &b[ofs.min(b.len())..]
                            }
                            None => &rd.comp_ext[texi][ofs.min(rd.comp_ext[texi].len())..],
                        };
                        for y in yl..=yh {
                            let c = byte(src, ((frac >> 16) & 127) as isize);
                            let o = self.pix(x, y, fw);
                            frame.pixels[o] = cm[c as usize];
                            if cfg.d == 2 {
                                frame.pixels[o + 1] = cm[c as usize];
                            }
                            frac = frac.wrapping_add(iscale);
                        }
                    }
                }
                continue;
            }
            let flatnum = game.flattranslation.get(picnum as usize).copied().unwrap_or(picnum);
            let src = rd.flat(&wad, &assets, flatnum);
            let height = self.planes[pi].height;
            let planeheight = height.wrapping_sub(self.viewz).wrapping_abs();
            let is_floor = height < self.viewz && game.variant_on;
            let ramp: [[u8; 256]; 3] = if is_floor { *rd.flat_ramp(&wad, &assets, flatnum) } else { [[0; 256]; 3] };
            let light = clamp_light((self.planes[pi].light >> 4) + self.extralight);
            self.planes[pi].top[(maxx + 2) as usize] = UNUSED;
            self.planes[pi].top[minx as usize] = UNUSED;
            let mut x = minx;
            while x <= maxx + 1 {
                let xi = x as usize;
                let (mut t1, mut b1) = (self.planes[pi].top[xi] as i32, self.planes[pi].bottom[xi] as i32);
                let (mut t2, mut b2) = (self.planes[pi].top[xi + 1] as i32, self.planes[pi].bottom[xi + 1] as i32);
                if x == maxx + 1 {
                    t2 = UNUSED as i32;
                    b2 = 0;
                }
                let mut spans: [(i32, i32, i32); 0] = [];
                let _ = &mut spans;
                while t1 < t2 && t1 <= b1 {
                    let s = self.spanstart[t1 as usize];
                    self.map_plane(game, rd, frame, src, &ramp, is_floor, light, planeheight, t1, s, x - 1, (&mut cachedheight, &mut cacheddist, &mut cachedxs, &mut cachedys), basexscale, baseyscale);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    let s = self.spanstart[b1 as usize];
                    self.map_plane(game, rd, frame, src, &ramp, is_floor, light, planeheight, b1, s, x - 1, (&mut cachedheight, &mut cacheddist, &mut cachedxs, &mut cachedys), basexscale, baseyscale);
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
                x += 1;
            }
        }
    }

    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn map_plane(&mut self, game: &Game, rd: &RData, frame: &mut Frame, src: &[u8], ramp: &[[u8; 256]; 3], is_floor: bool, light: usize, planeheight: Fixed, y: i32, x1: i32, x2: i32, cache: (&mut Vec<Fixed>, &mut Vec<Fixed>, &mut Vec<Fixed>, &mut Vec<Fixed>), bxs: Fixed, bys: Fixed) {
        let yu = y as usize;
        let (distance, xstep, ystep);
        if planeheight != cache.0[yu] {
            cache.0[yu] = planeheight;
            distance = fixed_mul(planeheight, self.yslope[yu]);
            cache.1[yu] = distance;
            xstep = fixed_mul(distance, bxs);
            cache.2[yu] = xstep;
            ystep = fixed_mul(distance, bys);
            cache.3[yu] = ystep;
        } else {
            distance = cache.1[yu];
            xstep = cache.2[yu];
            ystep = cache.3[yu];
        }
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cmi = match self.fixedcolormap {
            Some(f) => f,
            None => self.zlight[light][((distance as u32) >> 20).min(127) as usize] as usize,
        };
        let cm = &rd.colormaps[cmi * 256..cmi * 256 + 256];
        let pack = |a: Fixed, b: Fixed| -> u32 { (((a >> 6) as u32 & 0xffff) << 16) | ((b >> 6) as u32 & 0xffff) };
        let mut pos = pack(xfrac, yfrac);
        let step = pack(xstep, ystep);
        let fw = frame.w;
        let cfg = self.cfg;
        let zscale = if cfg.view1 && distance > 0 { fixed_div(self.centerxfrac, distance) } else { 0 };
        let (mut ax, mut ay) = (xfrac as i64, yfrac as i64);
        let paint = &game.paint;
        for x in x1..=x2 {
            let spot = ((pos >> 26) | ((pos >> 4) & 0xfc0)) as usize;
            let mut c = src[spot];
            if is_floor {
                c = floor_paint(rd, paint, ramp, (ax >> 16) as i32, ((-ay) >> 16) as i32, c, &self.divers);
            }
            let o = self.pix(x, y, fw);
            frame.pixels[o] = cm[c as usize];
            if cfg.d == 2 {
                frame.pixels[o + 1] = cm[c as usize];
            }
            if cfg.view1 {
                self.zbuf[(y * cfg.w + x) as usize] = zscale;
            }
            pos = pos.wrapping_add(step);
            ax += xstep as i64;
            ay += ystep as i64;
        }
    }

    fn add_sprites(&mut self, game: &Game, sector: usize, rd: Option<&mut RData>) {
        if self.sector_stamp[sector] == self.stamp {
            return;
        }
        self.sector_stamp[sector] = self.stamp;
        let Some(rd) = rd else { return };
        let light = (game.level.sectors[sector].lightlevel >> 4) + self.extralight;
        let mut t = game.level.sectors[sector].thinglist;
        let mut guard = 0;
        while let Some(id) = t {
            let m = &game.mobjs[id as usize];
            t = m.snext;
            self.project_sprite(game, rd, id, light, DrawMode::Normal);
            guard += 1;
            if guard > 100000 {
                break;
            }
        }
    }

    fn add_all_sprites(&mut self, game: &Game, rd: &mut RData, pn: usize, body_mode: DrawMode) {
        self.nvis_limit = usize::MAX;
        let body = game.players[pn].mo;
        for s in 0..game.level.sectors.len() {
            let light = (game.level.sectors[s].lightlevel >> 4) + self.extralight;
            let mut t = game.level.sectors[s].thinglist;
            let mut guard = 0;
            while let Some(id) = t {
                t = game.mobjs[id as usize].snext;
                let mode = if Some(id) == body { body_mode } else { DrawMode::Normal };
                self.project_sprite(game, rd, id, light, mode);
                guard += 1;
                if guard > 100000 {
                    break;
                }
            }
        }
    }

    fn project_sprite(&mut self, game: &Game, rd: &mut RData, id: MobjId, light: i32, mode: DrawMode) {
        let m = &game.mobjs[id as usize];
        if m.removed {
            return;
        }
        if game.variant_on {
            if is_gore(m.ty) {
                return;
            }
            if let Some(p) = m.player {
                if game.players[p].diving && game.players[p].mo == Some(id) {
                    return;
                }
            }
        }
        if self.hide_body == Some(id) {
            return;
        }
        let tr_x = m.x.wrapping_sub(self.viewx);
        let tr_y = m.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let assets = &game.assets;
        let Some(sd) = assets.sprites.get(m.sprite) else { fatal(&format!("R_ProjectSprite: invalid sprite number {}", m.sprite)) };
        let fr = (m.frame & 0x7fff) as usize;
        let Some(sf) = sd.frames.get(fr) else { fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", m.sprite, m.frame)) };
        let (lump, flip) = if sf.rotate {
            let ang = point_to_angle2(self.viewx, self.viewy, m.x, m.y);
            let rot = (ang.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        let lump = lump.max(0) as usize;
        tx = tx.wrapping_sub(assets.spriteoffset[lump] << 16);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> 16;
        if x1 > self.cfg.w {
            return;
        }
        tx = tx.wrapping_add(assets.spritewidth[lump] << 16);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> 16) - 1;
        if x2 < 0 {
            return;
        }
        let vis_count = self.vissprites.len();
        if vis_count >= self.nvis_limit {
            return;
        }
        let gzt = m.z.wrapping_add(assets.spritetopoffset[lump] << 16);
        let iscale = fixed_div(FRACUNIT, xscale);
        let mut v = VisSprite {
            x1: x1.max(0),
            x2: x2.min(self.cfg.w - 1),
            gx: m.x,
            gy: m.y,
            gz: m.z,
            gzt,
            startfrac: 0,
            scale: xscale.wrapping_mul(self.cfg.d),
            xiscale: iscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            src: SprSrc::Lump(lump),
            cmap: None,
            flags: m.flags,
            paint: obj_paint(game, m),
            left: assets.spriteoffset[lump],
            top: assets.spritetopoffset[lump],
            mode,
            zscale: 0,
        };
        if flip {
            v.startfrac = (assets.spritewidth[lump] << 16) - 1;
            v.xiscale = iscale.wrapping_neg();
        }
        if v.x1 > x1 {
            v.startfrac = v.startfrac.wrapping_add(v.xiscale.wrapping_mul(v.x1 - x1));
        }
        v.cmap = if m.flags & mf::SHADOWED != 0 {
            None
        } else if let Some(f) = self.fixedcolormap {
            Some(f)
        } else if m.frame & 0x8000 != 0 {
            Some(0)
        } else {
            Some(self.sprite_light(light, v.scale))
        };
        if self.cfg.view1 {
            let bias = m.radius.min(16 * FRACUNIT);
            v.zscale = fixed_div(self.projection, (tz - bias).max(2 * FRACUNIT));
        }
        self.vissprites.push(v);
        // the white flag of a surrendered monster
        if game.variant_on && m.flags & crate::game::mobj::MF_SURRENDERED != 0 {
            let ph = ((game.leveltime / 5 + (m.serial as i32 & 7)) & 7) as usize;
            let img = &rd.flags[ph];
            let mut f = v;
            let mut ftx = gyt.wrapping_add(gxt).wrapping_neg().wrapping_sub(img.left << 16);
            let fx1 = (self.centerxfrac.wrapping_add(fixed_mul(ftx, xscale))) >> 16;
            ftx = ftx.wrapping_add(img.w << 16);
            let fx2 = ((self.centerxfrac.wrapping_add(fixed_mul(ftx, xscale))) >> 16) - 1;
            if fx1 > self.cfg.w || fx2 < 0 {
                return;
            }
            f.x1 = fx1.max(0);
            f.x2 = fx2.min(self.cfg.w - 1);
            f.gzt = gzt.wrapping_add((img.h + 2) << 16);
            f.texturemid = f.gzt.wrapping_sub(self.viewz);
            f.xiscale = iscale;
            f.startfrac = if f.x1 > fx1 { iscale.wrapping_mul(f.x1 - fx1) } else { 0 };
            f.src = SprSrc::Flag(ph);
            f.paint = ObjPaint::None;
            f.left = img.left;
            f.top = img.h;
            if f.cmap.is_none() {
                f.cmap = Some(self.sprite_light(light, v.scale));
            }
            self.vissprites.push(f);
        }
    }

    fn draw_masked(&mut self, game: &Game, rd: &mut RData, frame: &mut Frame) {
        let n = self.vissprites.len();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        if self.cfg.view1 {
            // masked middles first (depth tested), then sprites far to near, shadows last
            for di in (0..self.drawsegs.len()).rev() {
                if self.drawsegs[di].maskedcol.is_some() {
                    let (a, b) = (self.drawsegs[di].x1, self.drawsegs[di].x2);
                    self.render_masked_seg(game, rd, frame, di, a, b);
                }
            }
            let opaque: Vec<usize> = order.iter().copied().filter(|&i| self.vissprites[i].cmap.is_some()).collect();
            for &i in &opaque {
                let v = self.vissprites[i];
                let cb = vec![self.cfg.h as i16; self.cfg.w as usize];
                let ct = vec![-1i16; self.cfg.w as usize];
                self.draw_vis_sprite(game, rd, frame, &v, &ct, &cb);
            }
            let shadows: Vec<usize> = order.iter().copied().filter(|&i| self.vissprites[i].cmap.is_none()).collect();
            for &i in &shadows {
                let v = self.vissprites[i];
                let cb = vec![self.cfg.h as i16; self.cfg.w as usize];
                let ct = vec![-1i16; self.cfg.w as usize];
                self.draw_vis_sprite(game, rd, frame, &v, &ct, &cb);
            }
            // never lost: the body's chess board over everything
            for &i in order.iter() {
                let v = self.vissprites[i];
                if v.mode == DrawMode::NeverLost {
                    let mut v2 = v;
                    v2.mode = DrawMode::Checker;
                    v2.zscale = i32::MAX;
                    let cb = vec![self.cfg.h as i16; self.cfg.w as usize];
                    let ct = vec![-1i16; self.cfg.w as usize];
                    self.draw_vis_sprite(game, rd, frame, &v2, &ct, &cb);
                }
            }
            return;
        }
        let w = self.cfg.w as usize;
        let h = self.cfg.h;
        let mut clipbot = vec![0i16; w];
        let mut cliptop = vec![0i16; w];
        for &i in &order {
            let spr = self.vissprites[i];
            for x in spr.x1..=spr.x2 {
                clipbot[x as usize] = -2;
                cliptop[x as usize] = -2;
            }
            for di in (0..self.drawsegs.len()).rev() {
                let ds = &self.drawsegs[di];
                if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedcol.is_none()) {
                    continue;
                }
                let r1 = ds.x1.max(spr.x1);
                let r2 = ds.x2.min(spr.x2);
                let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
                let seg = &game.level.segs[ds.seg];
                let behind = scale < spr.scale || (lowscale < spr.scale && {
                    let node = Node { x: seg.v1.x, y: seg.v1.y, dx: seg.v2.x.wrapping_sub(seg.v1.x), dy: seg.v2.y.wrapping_sub(seg.v1.y), bbox: [[0; 4]; 2], children: [0; 2] };
                    Level::point_on_node_side(spr.gx, spr.gy, &node) == 0
                });
                if behind {
                    if ds.maskedcol.is_some() {
                        self.render_masked_seg(game, rd, frame, di, r1, r2);
                    }
                    continue;
                }
                let ds = &self.drawsegs[di];
                let mut sil = ds.silhouette;
                if spr.gz >= ds.bsilheight {
                    sil &= !SIL_BOTTOM;
                }
                if spr.gzt <= ds.tsilheight {
                    sil &= !SIL_TOP;
                }
                let get = |c: Clip, x: i32| -> i16 {
                    match c {
                        Clip::ScreenHeight => h as i16,
                        Clip::NegOne => -1,
                        Clip::Open(b) => self.openings[(b + x as isize) as usize],
                        Clip::None => -2,
                    }
                };
                for x in r1..=r2 {
                    let xu = x as usize;
                    if sil & SIL_BOTTOM != 0 && clipbot[xu] == -2 {
                        clipbot[xu] = get(ds.sprbottomclip, x);
                    }
                    if sil & SIL_TOP != 0 && cliptop[xu] == -2 {
                        cliptop[xu] = get(ds.sprtopclip, x);
                    }
                }
            }
            for x in spr.x1..=spr.x2 {
                let xu = x as usize;
                if clipbot[xu] == -2 {
                    clipbot[xu] = h as i16;
                }
                if cliptop[xu] == -2 {
                    cliptop[xu] = -1;
                }
            }
            self.draw_vis_sprite(game, rd, frame, &spr, &cliptop, &clipbot);
        }
        for di in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[di].maskedcol.is_some() {
                let (a, b) = (self.drawsegs[di].x1, self.drawsegs[di].x2);
                self.render_masked_seg(game, rd, frame, di, a, b);
            }
        }
    }

    fn render_masked_seg(&mut self, game: &Game, rd: &mut RData, frame: &mut Frame, di: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[di].clone();
        let lv = &game.level;
        let seg = &lv.segs[ds.seg];
        let line = &lv.lines[seg.linedef];
        let side = &lv.sides[seg.sidedef];
        let front = &lv.sectors[seg.frontsector];
        let Some(bi) = seg.backsector else { return };
        let back = &lv.sectors[bi];
        let texnum = game.texturetranslation.get(side.midtexture as usize).copied().unwrap_or(side.midtexture);
        if texnum <= 0 || texnum as usize >= game.assets.textures.len() {
            return;
        }
        let mut lightnum = (front.lightlevel >> 4) + self.extralight;
        if seg.v1.y == seg.v2.y {
            lightnum -= 1;
        } else if seg.v1.x == seg.v2.x {
            lightnum += 1;
        }
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        let t = &game.assets.textures[texnum as usize];
        let mut tmid = if line.flags & ML_DONTPEGBOTTOM != 0 { front.floorheight.max(back.floorheight).wrapping_add(t.height << 16).wrapping_sub(self.viewz) } else { front.ceilingheight.min(back.ceilingheight).wrapping_sub(self.viewz) };
        tmid = tmid.wrapping_add(side.rowoffset);
        let Some(mc) = ds.maskedcol else { return };
        let h = self.cfg.h;
        let wad = rd.wad.clone();
        let assets = game.assets.clone();
        for x in x1..=x2 {
            let oi = (mc + x as isize) as usize;
            let col = self.openings[oi];
            if col != MAXSHORT {
                let cmi = match self.fixedcolormap {
                    Some(f) => f,
                    None => self.sprite_light(lightnum, spryscale),
                };
                let get = |c: Clip| -> i16 {
                    match c {
                        Clip::ScreenHeight => h as i16,
                        Clip::NegOne => -1,
                        Clip::Open(b) => self.openings[(b + x as isize) as usize],
                        Clip::None => -2,
                    }
                };
                let ctop = get(ds.sprtopclip) as i32;
                let cbot = get(ds.sprbottomclip) as i32;
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(tmid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                if self.cfg.view1 {
                    // decoded texture with holes, once in height
                    rd.dec_tex(&assets, texnum as usize);
                    let img = rd.tex(texnum as usize);
                    let c = ((col as i32) & t.widthmask).rem_euclid(img.w);
                    let ylo = ((sprtopscreen as i64 + 0xffff) >> 16).max(ctop as i64 + 1) as i32;
                    let yhi = (((sprtopscreen as i64 + spryscale as i64 * img.h as i64 - 1) >> 16) as i32).min(cbot - 1);
                    let cm = &rd.colormaps[cmi * 256..cmi * 256 + 256];
                    for y in ylo.max(0)..=yhi.min(h - 1) {
                        let ty = ((tmid as i64 + (y - self.centery) as i64 * iscale as i64) >> 16) as i32;
                        if let Some(px) = img.at(c, ty) {
                            let zi = (y * self.cfg.w + x) as usize;
                            if spryscale >= self.zbuf[zi] {
                                self.zbuf[zi] = spryscale;
                                let o = self.pix(x, y, frame.w);
                                frame.pixels[o] = cm[px as usize];
                            }
                        }
                    }
                } else {
                    let c = ((col as i32) & t.widthmask) as usize;
                    let ofs = *t.colofs.get(c).unwrap_or(&0) as isize;
                    let (buf, start, limit): (&[u8], isize, usize) = match t.collump.get(c).copied().flatten() {
                        Some(l) => (wad.lump(l), ofs - 3, usize::MAX),
                        None => {
                            if ofs == 0 {
                                self.openings[oi] = MAXSHORT;
                                spryscale = spryscale.wrapping_add(ds.scalestep);
                                continue;
                            }
                            (&rd.comp_ext[texnum as usize][..], ofs - 3, t.composite.len())
                        }
                    };
                    let spr = ColDraw { x, sprtopscreen, spryscale, texturemid: tmid, iscale, ctop, cbot, cmap: Some(cmi), trans: None, paint: ObjPaint::None, u: 0, top: 0, mode: DrawMode::Normal, zscale: 0 };
                    self.draw_posts(rd, frame, buf, start, limit, &spr);
                }
                self.openings[oi] = MAXSHORT;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
    }

    fn draw_vis_sprite(&mut self, game: &Game, rd: &mut RData, frame: &mut Frame, v: &VisSprite, ctop: &[i16], cbot: &[i16]) {
        let wad = rd.wad.clone();
        let flagbuf;
        let buf: &[u8] = match v.src {
            SprSrc::Lump(l) => wad.lump(game.assets.firstspritelump + l),
            SprSrc::Flag(p) => {
                flagbuf = self.flag_patches[p].clone();
                &flagbuf
            }
        };
        let pw = if buf.len() >= 2 { crate::game::wad::rd_i16(buf, 0) as i32 } else { 0 };
        let tr = (v.flags & mf::COLOR) >> 26;
        let trans = if tr != 0 && v.cmap.is_some() { Some(tr as usize) } else { None };
        let iscale = v.xiscale.wrapping_abs() >> (self.cfg.d - 1);
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(v.texturemid, v.scale));
        let mut frac = v.startfrac;
        for x in v.x1..=v.x2 {
            let tc = frac >> 16;
            if tc < 0 || tc >= pw {
                if self.cfg.view1 {
                    frac = frac.wrapping_add(v.xiscale);
                    continue;
                }
                fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let co = 8 + 4 * tc as usize;
            let cofs = if co + 4 <= buf.len() { crate::game::wad::rd_i32(buf, co) as isize } else { buf.len() as isize };
            let cd = ColDraw { x, sprtopscreen, spryscale: v.scale, texturemid: v.texturemid, iscale, ctop: ctop[x as usize] as i32, cbot: cbot[x as usize] as i32, cmap: v.cmap, trans, paint: v.paint, u: tc - v.left, top: v.top, mode: v.mode, zscale: v.zscale };
            self.draw_posts(rd, frame, buf, cofs, usize::MAX, &cd);
            frac = frac.wrapping_add(v.xiscale);
        }
    }

    fn draw_posts(&mut self, rd: &RData, frame: &mut Frame, buf: &[u8], mut p: isize, limit: usize, cd: &ColDraw) {
        let lim = buf.len().min(limit) as isize;
        let hdr = |i: isize| -> u8 { if i >= 0 && i < lim { buf[i as usize] } else { 0xff } };
        let mut guard = 0;
        let fw = frame.w;
        let cfg = self.cfg;
        let h = cfg.h;
        loop {
            let td = hdr(p);
            if td == 0xff || guard > 300 {
                break;
            }
            guard += 1;
            let len = hdr(p + 1) as i32;
            let topscreen = cd.sprtopscreen.wrapping_add(cd.spryscale.wrapping_mul(td as i32));
            let bottomscreen = topscreen.wrapping_add(cd.spryscale.wrapping_mul(len));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> 16;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> 16;
            if yh >= cd.cbot {
                yh = cd.cbot - 1;
            }
            if yl <= cd.ctop {
                yl = cd.ctop + 1;
            }
            if yl <= yh {
                let tmid = cd.texturemid.wrapping_sub((td as i32) << 16);
                let data = p + 3;
                match cd.cmap {
                    None => {
                        // shadow
                        if cfg.view1 {
                            for y in yl.max(0)..=yh.min(h - 1) {
                                let zi = (y * cfg.w + cd.x) as usize;
                                if cd.zscale >= self.zbuf[zi] {
                                    let o = self.pix(cd.x, y, fw);
                                    frame.pixels[o] = rd.colormaps[6 * 256 + frame.pixels[o] as usize];
                                }
                            }
                        } else {
                            let (yl, yh) = (yl.max(1), if yh == h - 1 { h - 2 } else { yh });
                            if yl <= yh {
                                if yl < 0 || yh >= 200 {
                                    fatal("R_DrawFuzzColumn: bad column");
                                }
                                for y in yl..=yh {
                                    let f = FUZZ[self.fuzzpos] as i32;
                                    for k in 0..cfg.d {
                                        let o = self.pix(cd.x, y, fw) + k as usize;
                                        let s = (o as isize + f as isize * fw as isize) as usize;
                                        frame.pixels[o] = rd.colormaps[6 * 256 + frame.pixels[s] as usize];
                                    }
                                    self.fuzzpos = (self.fuzzpos + 1) % 50;
                                }
                            }
                        }
                    }
                    Some(cmi) => {
                        if !cfg.view1 && (yl < 0 || yh >= 200) {
                            fatal("R_DrawColumn: bad column");
                        }
                        let cm = &rd.colormaps[cmi * 256..cmi * 256 + 256];
                        let mut frac = tmid.wrapping_add((yl - self.centery).wrapping_mul(cd.iscale));
                        for y in yl..=yh {
                            if cfg.view1 && (y < 0 || y >= h) {
                                frac = frac.wrapping_add(cd.iscale);
                                continue;
                            }
                            let idx = if cd.trans.is_some() { frac >> 16 } else { (frac >> 16) & 127 };
                            let mut c = byte(buf, data + idx as isize);
                            if let Some(t) = cd.trans {
                                c = rd.trans[t][c as usize];
                            }
                            if cd.paint != ObjPaint::None {
                                c = rd.obj_color(cd.paint, c, cd.u, td as i32 + idx - cd.top);
                            }
                            frac = frac.wrapping_add(cd.iscale);
                            if cfg.view1 {
                                let zi = (y * cfg.w + cd.x) as usize;
                                let chk = (cd.x + y) & 1 == 0;
                                let draw = match cd.mode {
                                    DrawMode::Checker => chk && cd.zscale >= self.zbuf[zi],
                                    _ => cd.zscale >= self.zbuf[zi],
                                };
                                if !draw {
                                    continue;
                                }
                                if cd.zscale != i32::MAX {
                                    self.zbuf[zi] = cd.zscale;
                                }
                            }
                            let o = self.pix(cd.x, y, fw);
                            frame.pixels[o] = cm[c as usize];
                            if cfg.d == 2 {
                                frame.pixels[o + 1] = cm[c as usize];
                            }
                        }
                    }
                }
            }
            p += len as isize + 4;
        }
    }

    fn draw_psprites(&mut self, game: &Game, rd: &mut RData, frame: &mut Frame, pn: usize) {
        let p = &game.players[pn];
        let Some(mo) = p.mo else { return };
        let sec = game.mobjs[mo as usize].sector(&game.level);
        let light = (game.level.sectors[sec].lightlevel >> 4) + self.extralight;
        let w = self.cfg.w;
        let pspritescale = FRACUNIT * w / 320;
        let pspriteiscale = FRACUNIT * 320 / w;
        let ct = vec![-1i16; w as usize];
        let cb = vec![self.cfg.h as i16; w as usize];
        for i in 0..2 {
            let psp = &p.psprites[i];
            let Some(st) = psp.state else { continue };
            let state = &game.states[st];
            let Some(sd) = game.assets.sprites.get(state.sprite as usize) else { fatal("R_ProjectSprite: invalid sprite number") };
            let Some(sf) = sd.frames.get((state.frame & 0x7fff) as usize) else { fatal("R_ProjectSprite: invalid sprite frame") };
            let lump = sf.lump[0].max(0) as usize;
            let flip = sf.flip[0];
            let a = &game.assets;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT).wrapping_sub(a.spriteoffset[lump] << 16);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, pspritescale))) >> 16;
            if x1 > w {
                continue;
            }
            tx = tx.wrapping_add(a.spritewidth[lump] << 16);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, pspritescale))) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let mut v = VisSprite {
                x1: x1.max(0),
                x2: x2.min(w - 1),
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac: 0,
                scale: pspritescale.wrapping_mul(self.cfg.d),
                xiscale: pspriteiscale,
                texturemid: (100 << 16) + FRACUNIT / 2 - psp.sy.wrapping_sub(a.spritetopoffset[lump] << 16),
                src: SprSrc::Lump(lump),
                cmap: None,
                flags: 0,
                paint: ObjPaint::None,
                left: 0,
                top: 0,
                mode: DrawMode::Normal,
                zscale: 0,
            };
            if flip {
                v.xiscale = pspriteiscale.wrapping_neg();
                v.startfrac = (a.spritewidth[lump] << 16) - 1;
            }
            if v.x1 > x1 {
                v.startfrac = v.startfrac.wrapping_add(v.xiscale.wrapping_mul(v.x1 - x1));
            }
            let inv = p.powers[PW_INVISIBILITY];
            v.cmap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(f) = self.fixedcolormap {
                Some(f)
            } else if state.frame & 0x8000 != 0 {
                Some(0)
            } else {
                Some(self.scalelight[clamp_light(light)][47] as usize)
            };
            self.draw_vis_sprite(game, rd, frame, &v, &ct, &cb);
        }
    }
}

const SIL_BOTH_: i32 = 3;

struct ColDraw {
    x: i32,
    sprtopscreen: Fixed,
    spryscale: Fixed,
    texturemid: Fixed,
    iscale: i32,
    ctop: i32,
    cbot: i32,
    cmap: Option<usize>,
    trans: Option<usize>,
    paint: ObjPaint,
    u: i32,
    top: i32,
    mode: DrawMode,
    zscale: i32,
}

/// Vertical extents (zlo, zhi) of a wall splat in a wall column at `along` (map units).
pub fn splat_column(sa: f32, zc: f32, r: f32, seed: u32, along: f32) -> impl Iterator<Item = (f32, f32)> {
    let da = along - sa;
    let mut out = [(0.0f32, 0.0f32); 4];
    let mut n = 0;
    if da.abs() < r {
        let rag = |ang: f32| -> f32 {
            let s = (seed & 0xffff) as f32 * 0.001;
            let t = (seed >> 16) as f32 * 0.001;
            0.84 + 0.07 * (ang * 5.0 + s).sin() + 0.06 * (ang * 9.0 + t).sin() + 0.03 * (ang * 17.0 + s * 3.0).sin()
        };
        let h0 = (r * r - da * da).sqrt();
        let up = rag(h0.atan2(da)) * r;
        let dn = rag((-h0).atan2(da)) * r;
        let hu = (up * up - da * da).max(0.0).sqrt();
        let hd = (dn * dn - da * da).max(0.0).sqrt();
        if hu > 0.0 || hd > 0.0 {
            out[n] = (zc - hd, zc + hu);
            n += 1;
        }
    }
    // drops
    let nd = 2 + (seed >> 5) % 2;
    for k in 0..nd {
        let hsh = seed.wrapping_mul(2246822519).wrapping_add(k.wrapping_mul(3266489917));
        let ox = (((hsh >> 8) & 1023) as f32 / 1023.0 - 0.5) * 1.2 * r;
        let wdt = 0.8 + ((hsh >> 20) & 3) as f32 * 0.3 + r * 0.02;
        let len = r * (0.45 + ((hsh >> 24) & 255) as f32 / 255.0 * 0.6);
        let dd = (along - sa - ox).abs();
        if dd < wdt && n < 4 {
            // rounded tip
            let tip = (1.0 - (dd / wdt).powi(2)).sqrt() * wdt;
            out[n] = (zc - len - tip, zc);
            n += 1;
        }
    }
    out.into_iter().take(n)
}
