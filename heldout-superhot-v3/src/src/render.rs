//! The software 3-D renderer (spec/09). It only reads the game state; the
//! ML_MAPPED flags of drawn lines are written back when a frame is done.
use crate::game::Game;
use crate::gfx::column_ofs;
use crate::math::*;
use crate::tables::*;
use crate::types::*;
use crate::wad::i16le;

const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = 320 * 64;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MINZ: i32 = 4 * FRACUNIT;
const FF_FULLBRIGHT: i32 = 0x8000;
const FF_FRAMEMASK: i32 = 0x7FFF;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MAXSHORT: i16 = 0x7FFF;
/// byte offset of colormap 6, used by the fuzz effect
const FUZZMAP: usize = 6 * 256;

const FUZZ: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1,
    -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

const CHECKCOORD: [[usize; 4]; 12] = [
    [3, 0, 2, 1],
    [3, 0, 2, 0],
    [3, 1, 2, 0],
    [0; 4],
    [2, 0, 2, 1],
    [0; 4],
    [3, 1, 3, 0],
    [0; 4],
    [2, 0, 3, 1],
    [2, 1, 3, 1],
    [2, 1, 3, 0],
    [0; 4],
];

struct Visplane {
    height: i32,
    picnum: i32,
    light: i32,
    minx: i32,
    maxx: i32,
    /// index x+1, so that columns -1 and 320 exist
    top: [u8; 322],
    bottom: [u8; 322],
}

/// A per-column clip array: constant, or a slice of the openings pool.
#[derive(Clone, Copy, PartialEq)]
enum Clip {
    None,
    Neg,
    Height,
    Pool(isize),
}

#[derive(Clone, Copy)]
struct DrawSeg {
    seg: usize,
    x1: i32,
    x2: i32,
    scale1: i32,
    scale2: i32,
    scalestep: i32,
    silhouette: i32,
    bsil: i32,
    tsil: i32,
    topclip: Clip,
    bottomclip: Clip,
    masked: Option<isize>,
}

#[derive(Clone, Copy, Default)]
struct VisSprite {
    x1: i32,
    x2: i32,
    gx: i32,
    gy: i32,
    gz: i32,
    gzt: i32,
    startfrac: i32,
    scale: i32,
    xiscale: i32,
    texturemid: i32,
    patch: usize,
    /// byte offset into COLORMAP, None = shadow
    colormap: Option<usize>,
    flags: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum ColFunc {
    Normal,
    Fuzz,
    Translated(usize),
}

/// Column drawer inputs (dc_*)
#[derive(Clone, Copy)]
struct Dc {
    x: i32,
    yl: i32,
    yh: i32,
    iscale: i32,
    texturemid: i32,
    colormap: usize,
}

pub struct Render {
    // view size
    pub setsizeneeded: bool,
    pub scaledviewwidth: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    detailshift: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: i32,
    centeryfrac: i32,
    projection: i32,
    pspritescale: i32,
    pspriteiscale: i32,
    viewangletox: Vec<i32>,
    xtoviewangle: [u32; 321],
    clipangle: u32,
    yslope: [i32; 200],
    distscale: [i32; 320],
    scalelight: [[usize; 48]; 16],
    zlight: [[usize; 128]; 16],
    /// finetangent followed by finesine, as laid out in the original
    ft: Vec<i32>,
    fuzzpos: usize,

    // frame
    pub screen: Vec<u8>,
    viewx: i32,
    viewy: i32,
    viewz: i32,
    viewangle: u32,
    viewsin: i32,
    viewcos: i32,
    extralight: i32,
    fixedcolormap: Option<usize>,
    stamp: u32,
    sec_seen: Vec<u32>,
    mapped: Vec<usize>,

    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    vissprites: Vec<VisSprite>,
    planes: Vec<Visplane>,
    numplanes: usize,
    openings: Vec<i16>,
    lastopening: usize,
    floorclip: [i16; 320],
    ceilingclip: [i16; 320],
    floorplane: usize,
    ceilingplane: usize,
    basexscale: i32,
    baseyscale: i32,
    cachedheight: [i32; 200],
    cacheddistance: [i32; 200],
    cachedxstep: [i32; 200],
    cachedystep: [i32; 200],

    curline: usize,
    front: usize,
    back: usize,
    rw_angle1: u32,
    rw_normalangle: u32,
    rw_distance: i32,
    rw_scalestep: i32,
}

impl Render {
    pub fn new() -> Render {
        let mut zlight = [[0; 128]; 16];
        for (i, row) in zlight.iter_mut().enumerate() {
            let start = (15 - i as i32) * 4;
            for (j, l) in row.iter_mut().enumerate() {
                let scale = fixed_div(160 * FRACUNIT, (j as i32 + 1) << 20) >> 12;
                *l = (start - scale / 2).clamp(0, 31) as usize * 256;
            }
        }
        let mut ft = FINETANGENT.to_vec();
        ft.extend_from_slice(&FINESINE);
        Render {
            setsizeneeded: true,
            scaledviewwidth: 0,
            viewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            detailshift: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            pspritescale: 0,
            pspriteiscale: 0,
            viewangletox: vec![0; 4096],
            xtoviewangle: [0; 321],
            clipangle: 0,
            yslope: [0; 200],
            distscale: [0; 320],
            scalelight: [[0; 48]; 16],
            zlight,
            ft,
            fuzzpos: 0,
            screen: Vec::new(),
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: None,
            stamp: 0,
            sec_seen: Vec::new(),
            mapped: Vec::new(),
            solidsegs: vec![(0, 0); 340],
            newend: 0,
            drawsegs: Vec::new(),
            vissprites: Vec::new(),
            planes: Vec::new(),
            numplanes: 0,
            openings: vec![0; MAXOPENINGS * 4],
            lastopening: 0,
            floorclip: [0; 320],
            ceilingclip: [0; 320],
            floorplane: NIL,
            ceilingplane: NIL,
            basexscale: 0,
            baseyscale: 0,
            cachedheight: [0; 200],
            cacheddistance: [0; 200],
            cachedxstep: [0; 200],
            cachedystep: [0; 200],
            curline: 0,
            front: 0,
            back: NIL,
            rw_angle1: 0,
            rw_normalangle: 0,
            rw_distance: 0,
            rw_scalestep: 0,
        }
    }

    /// R_ExecuteSetViewSize
    pub fn execute_set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setsizeneeded = false;
        if blocks == 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.detailshift = detail;
        self.viewwidth = self.scaledviewwidth >> detail;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (168 - self.viewheight) >> 1 };
        self.init_texture_mapping();
        let vw = self.viewwidth;
        self.pspritescale = FRACUNIT * vw / 320;
        self.pspriteiscale = FRACUNIT * 320 / vw;
        for i in 0..self.viewheight {
            let dy = iabs(((i - self.viewheight / 2) << 16) + FRACUNIT / 2);
            self.yslope[i as usize] = fixed_div((vw << detail) / 2 * FRACUNIT, dy);
        }
        for i in 0..vw as usize {
            let cosadj = iabs(finecosine((self.xtoviewangle[i] >> 19) as usize));
            self.distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..16 {
            let start = (15 - i) * 4;
            for j in 0..48 {
                let level = start - j * 320 / (vw << detail) / 2;
                self.scalelight[i as usize][j as usize] = level.clamp(0, 31) as usize * 256;
            }
        }
    }

    fn init_texture_mapping(&mut self) {
        let vw = self.viewwidth;
        let focal = fixed_div(self.centerxfrac, FINETANGENT[3072]);
        for i in 0..4096 {
            let ft = FINETANGENT[i];
            self.viewangletox[i] = if ft > 2 * FRACUNIT {
                -1
            } else if ft < -2 * FRACUNIT {
                vw + 1
            } else {
                let t = fixed_mul(ft, focal);
                ((self.centerxfrac - t + FRACUNIT - 1) >> 16).clamp(-1, vw + 1)
            };
        }
        for x in 0..=vw {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << 19).wrapping_sub(ANG90);
        }
        for t in &mut self.viewangletox {
            if *t == -1 {
                *t = 0;
            } else if *t == vw + 1 {
                *t = vw;
            }
        }
        self.clipangle = self.xtoviewangle[0];
    }

    /// R_RenderPlayerView
    pub fn render_player_view(&mut self, g: &mut Game, pn: usize) {
        std::mem::swap(&mut self.screen, &mut g.v.screen);
        self.frame(g, pn);
        std::mem::swap(&mut self.screen, &mut g.v.screen);
        for l in self.mapped.drain(..) {
            g.lines[l].flags |= ML_MAPPED;
        }
    }

    fn frame(&mut self, g: &Game, pn: usize) {
        let p = &g.players[pn];
        let mo = &g.mo[p.mo];
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewangle = mo.angle;
        self.extralight = p.extralight;
        self.viewz = p.viewz;
        self.viewsin = finesine((mo.angle >> 19) as usize);
        self.viewcos = finecosine((mo.angle >> 19) as usize);
        self.fixedcolormap = (p.fixedcolormap != 0).then_some(p.fixedcolormap as usize * 256);
        self.stamp += 1;
        self.sec_seen.resize(g.sectors.len(), 0);
        // clear
        self.solidsegs[0] = (-0x7FFF_FFFF, -1);
        self.solidsegs[1] = (self.viewwidth, 0x7FFF_FFFF);
        self.newend = 2;
        self.drawsegs.clear();
        self.vissprites.clear();
        self.floorclip = [self.viewheight as i16; 320];
        self.ceilingclip = [-1; 320];
        self.numplanes = 0;
        self.lastopening = 0;
        self.cachedheight = [0; 200];
        let a = (self.viewangle.wrapping_sub(ANG90) >> 19) as usize;
        self.basexscale = fixed_div(finecosine(a), self.centerxfrac);
        self.baseyscale = -fixed_div(finesine(a), self.centerxfrac);

        if g.nodes.is_empty() {
            self.subsector(g, 0);
        } else {
            self.bsp_node(g, g.nodes.len() - 1);
        }
        self.draw_planes(g);
        self.draw_masked(g, pn);
    }

    // ---- BSP ------------------------------------------------------------------

    fn angle_to(&self, x: i32, y: i32) -> u32 {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    fn bsp_node(&mut self, g: &Game, n: usize) {
        if n & 0x8000 != 0 {
            self.subsector(g, n & 0x7FFF);
            return;
        }
        let node = &g.nodes[n];
        let side = point_on_node_side(self.viewx, self.viewy, &node.l) as usize;
        self.bsp_node(g, node.children[side]);
        if self.check_bbox(&node.bbox[side ^ 1]) {
            self.bsp_node(g, node.children[side ^ 1]);
        }
    }

    /// Clips a view-relative angle pair to the field of view; None when outside.
    fn clip_angles(&self, a1: u32, a2: u32, span: u32) -> Option<(usize, usize)> {
        let (mut a1, mut a2) = (a1, a2);
        let clip = self.clipangle;
        let t = a1.wrapping_add(clip);
        if t > 2 * clip {
            if t - 2 * clip >= span {
                return None;
            }
            a1 = clip;
        }
        let t = clip.wrapping_sub(a2);
        if t > 2 * clip {
            if t - 2 * clip >= span {
                return None;
            }
            a2 = 0u32.wrapping_sub(clip);
        }
        Some(((a1.wrapping_add(ANG90) >> 19) as usize, (a2.wrapping_add(ANG90) >> 19) as usize))
    }

    fn check_bbox(&self, b: &[i32; 4]) -> bool {
        let boxx = if self.viewx <= b[BOXLEFT] { 0 } else if self.viewx < b[BOXRIGHT] { 1 } else { 2 };
        let boxy = if self.viewy >= b[BOXTOP] { 0 } else if self.viewy > b[BOXBOTTOM] { 1 } else { 2 };
        let pos = (boxy << 2) + boxx;
        if pos == 5 {
            return true;
        }
        let c = &CHECKCOORD[pos];
        let a1 = self.angle_to(b[c[0]], b[c[1]]).wrapping_sub(self.viewangle);
        let a2 = self.angle_to(b[c[2]], b[c[3]]).wrapping_sub(self.viewangle);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 {
            return true;
        }
        let Some((i1, i2)) = self.clip_angles(a1, a2, span) else { return false };
        let (sx1, sx2) = (self.viewangletox[i1], self.viewangletox[i2]);
        if sx1 == sx2 {
            return false;
        }
        let sx2 = sx2 - 1;
        let mut s = 0;
        while self.solidsegs[s].1 < sx2 {
            s += 1;
        }
        !(sx1 >= self.solidsegs[s].0 && sx2 <= self.solidsegs[s].1)
    }

    fn subsector(&mut self, g: &Game, n: usize) {
        let ss = &g.subsectors[n];
        self.front = ss.sector;
        let s = &g.sectors[ss.sector];
        self.floorplane =
            if s.floorheight < self.viewz { self.find_plane(g, s.floorheight, s.floorpic, s.lightlevel) } else { NIL };
        self.ceilingplane = if s.ceilingheight > self.viewz || s.ceilingpic == g.skyflatnum {
            self.find_plane(g, s.ceilingheight, s.ceilingpic, s.lightlevel)
        } else {
            NIL
        };
        self.add_sprites(g, ss.sector);
        for i in ss.firstline..ss.firstline + ss.numlines {
            self.add_line(g, i);
        }
    }

    fn add_line(&mut self, g: &Game, si: usize) {
        let seg = &g.segs[si];
        self.curline = si;
        let a1 = self.angle_to(seg.v1.0, seg.v1.1);
        let a2 = self.angle_to(seg.v2.0, seg.v2.1);
        let span = a1.wrapping_sub(a2);
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = a1;
        let Some((i1, i2)) =
            self.clip_angles(a1.wrapping_sub(self.viewangle), a2.wrapping_sub(self.viewangle), span)
        else {
            return;
        };
        let (x1, x2) = (self.viewangletox[i1], self.viewangletox[i2]);
        if x1 == x2 {
            return;
        }
        self.back = seg.back;
        let mut solid = seg.back == NIL;
        if !solid {
            let (f, b) = (&g.sectors[self.front], &g.sectors[seg.back]);
            if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight {
                solid = true;
            } else if b.ceilingheight == f.ceilingheight
                && b.floorheight == f.floorheight
                && b.ceilingpic == f.ceilingpic
                && b.floorpic == f.floorpic
                && b.lightlevel == f.lightlevel
                && g.sides[seg.side].midtexture == 0
            {
                return;
            }
        }
        if solid {
            self.clip_solid(g, x1, x2 - 1);
        } else {
            self.clip_pass(g, x1, x2 - 1);
        }
    }

    fn clip_solid(&mut self, g: &Game, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, first, last);
                if self.newend + 1 >= self.solidsegs.len() {
                    self.solidsegs.resize(self.newend + 64, (0, 0));
                }
                self.solidsegs.copy_within(start..self.newend, start + 1);
                self.newend += 1;
                self.solidsegs[start] = (first, last);
                return;
            }
            self.store_wall_range(g, first, self.solidsegs[start].0 - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut done = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            self.store_wall_range(g, self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                done = true;
                break;
            }
        }
        if !done {
            self.store_wall_range(g, self.solidsegs[next].1 + 1, last);
            self.solidsegs[start].1 = last;
        }
        if next == start {
            return;
        }
        loop {
            let old = next;
            next += 1;
            if old == self.newend {
                break;
            }
            start += 1;
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass(&mut self, g: &Game, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, first, last);
                return;
            }
            self.store_wall_range(g, first, self.solidsegs[start].0 - 1);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            self.store_wall_range(g, self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        self.store_wall_range(g, self.solidsegs[start].1 + 1, last);
    }

    // ---- walls ----------------------------------------------------------------

    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let (mut dx, mut dy) = (iabs(x - self.viewx), iabs(y - self.viewy));
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        if dx == 0 {
            return 0;
        }
        let a = (TANTOANGLE[(fixed_div(dy, dx) >> 5) as usize].wrapping_add(ANG90) >> 19) as usize;
        fixed_div(dx, finesine(a))
    }

    fn scale_from_global_angle(&self, vis: u32) -> i32 {
        let a = ANG90.wrapping_add(vis.wrapping_sub(self.viewangle));
        let b = ANG90.wrapping_add(vis.wrapping_sub(self.rw_normalangle));
        let num = fixed_mul(self.projection, finesine((b >> 19) as usize)) << self.detailshift;
        let den = fixed_mul(self.rw_distance, finesine((a >> 19) as usize));
        if den > num >> 16 {
            fixed_div(num, den).clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    fn lights(&self, level: i32) -> [usize; 48] {
        self.scalelight[level.clamp(0, 15) as usize]
    }

    fn wall_lights(&self, g: &Game, seg: &Seg, sector: usize) -> [usize; 48] {
        let mut n = (g.sectors[sector].lightlevel >> 4) + self.extralight;
        if seg.v1.1 == seg.v2.1 {
            n -= 1;
        } else if seg.v1.0 == seg.v2.0 {
            n += 1;
        }
        self.lights(n)
    }

    fn store_wall_range(&mut self, g: &Game, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let seg = &g.segs[self.curline];
        let side = &g.sides[seg.side];
        let line = &g.lines[seg.line];
        self.mapped.push(seg.line);

        self.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let diff = self.rw_normalangle.wrapping_sub(self.rw_angle1);
        let offs = (iabs(diff as i32) as u32).min(ANG90);
        let dist = ANG90 - offs;
        let hyp = self.point_to_dist(seg.v1.0, seg.v1.1);
        self.rw_distance = fixed_mul(hyp, finesine((dist >> 19) as usize));

        let mut rw_x = start;
        let rw_stopx = stop + 1;
        let scale1 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]));
        let mut rw_scale = scale1;
        let mut scale2 = scale1;
        if stop > start {
            scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]));
            self.rw_scalestep = (scale2 - rw_scale) / (stop - start);
        }
        let mut ds = DrawSeg {
            seg: self.curline,
            x1: start,
            x2: stop,
            scale1,
            scale2,
            scalestep: self.rw_scalestep,
            silhouette: 0,
            bsil: 0,
            tsil: 0,
            topclip: Clip::None,
            bottomclip: Clip::None,
            masked: None,
        };
        let f = &g.sectors[self.front];
        let viewz = self.viewz;
        let tt = |t: i32| g.texturetranslation[t as usize];
        let th = |t: i32| g.gfx.textures[t as usize].height << 16;
        let mut worldtop = f.ceilingheight - viewz;
        let mut worldbottom = f.floorheight - viewz;
        let (mut worldhigh, mut worldlow) = (0, 0);
        let (mut midtex, mut toptex, mut bottomtex) = (0, 0, 0);
        let (mut midmid, mut topmid, mut bottommid) = (0, 0, 0);
        let mut markfloor;
        let mut markceiling;
        if self.back == NIL {
            midtex = tt(side.midtexture);
            markfloor = true;
            markceiling = true;
            midmid = if line.flags & ML_DONTPEGBOTTOM != 0 {
                f.floorheight + th(side.midtexture) - viewz
            } else {
                worldtop
            };
            midmid += side.rowoffset;
            ds.silhouette = SIL_BOTTOM | SIL_TOP;
            ds.topclip = Clip::Height;
            ds.bottomclip = Clip::Neg;
            ds.bsil = i32::MAX;
            ds.tsil = i32::MIN;
        } else {
            let b = &g.sectors[self.back];
            if f.floorheight > b.floorheight {
                ds.silhouette = SIL_BOTTOM;
                ds.bsil = f.floorheight;
            } else if b.floorheight > viewz {
                ds.silhouette = SIL_BOTTOM;
                ds.bsil = i32::MAX;
            }
            if f.ceilingheight < b.ceilingheight {
                ds.silhouette |= SIL_TOP;
                ds.tsil = f.ceilingheight;
            } else if b.ceilingheight < viewz {
                ds.silhouette |= SIL_TOP;
                ds.tsil = i32::MIN;
            }
            if b.ceilingheight <= f.floorheight {
                ds.bottomclip = Clip::Neg;
                ds.bsil = i32::MAX;
                ds.silhouette |= SIL_BOTTOM;
            }
            if b.floorheight >= f.ceilingheight {
                ds.topclip = Clip::Height;
                ds.tsil = i32::MIN;
                ds.silhouette |= SIL_TOP;
            }
            worldhigh = b.ceilingheight - viewz;
            worldlow = b.floorheight - viewz;
            if f.ceilingpic == g.skyflatnum && b.ceilingpic == g.skyflatnum {
                worldtop = worldhigh;
            }
            markfloor = worldlow != worldbottom || b.floorpic != f.floorpic || b.lightlevel != f.lightlevel;
            markceiling = worldhigh != worldtop || b.ceilingpic != f.ceilingpic || b.lightlevel != f.lightlevel;
            if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight {
                markfloor = true;
                markceiling = true;
            }
            if worldhigh < worldtop {
                toptex = tt(side.toptexture);
                topmid = if line.flags & ML_DONTPEGTOP != 0 {
                    worldtop
                } else {
                    b.ceilingheight + th(side.toptexture) - viewz
                };
            }
            if worldlow > worldbottom {
                bottomtex = tt(side.bottomtexture);
                bottommid = if line.flags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
            }
            topmid += side.rowoffset;
            bottommid += side.rowoffset;
            if side.midtexture != 0 {
                ds.masked = Some(self.lastopening as isize - rw_x as isize);
                self.lastopening += (rw_stopx - rw_x) as usize;
            }
        }
        let segtextured = midtex | toptex | bottomtex != 0 || ds.masked.is_some();
        let mut rw_offset = 0;
        let mut centerangle = 0u32;
        let mut walllights = [0usize; 48];
        if segtextured {
            let mut o = diff;
            if o > ANG180 {
                o = 0u32.wrapping_sub(o);
            }
            let o = o.min(ANG90);
            rw_offset = fixed_mul(hyp, finesine((o >> 19) as usize));
            if diff < ANG180 {
                rw_offset = -rw_offset;
            }
            rw_offset += side.textureoffset + seg.offset;
            centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(self.rw_normalangle);
            walllights = match self.fixedcolormap {
                Some(c) => [c; 48],
                None => self.wall_lights(g, seg, self.front),
            };
        }
        if f.floorheight >= viewz {
            markfloor = false;
        }
        if f.ceilingheight <= viewz && f.ceilingpic != g.skyflatnum {
            markceiling = false;
        }
        worldtop >>= 4;
        worldbottom >>= 4;
        let step = self.rw_scalestep;
        let cy = self.centeryfrac >> 4;
        let topstep = -fixed_mul(step, worldtop);
        let mut topfrac = cy - fixed_mul(worldtop, rw_scale);
        let bottomstep = -fixed_mul(step, worldbottom);
        let mut bottomfrac = cy - fixed_mul(worldbottom, rw_scale);
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if self.back != NIL {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = cy - fixed_mul(worldhigh, rw_scale);
                pixhighstep = -fixed_mul(step, worldhigh);
            }
            if worldlow > worldbottom {
                pixlow = cy - fixed_mul(worldlow, rw_scale);
                pixlowstep = -fixed_mul(step, worldlow);
            }
        }
        if markceiling && self.ceilingplane != NIL {
            self.ceilingplane = self.check_plane(self.ceilingplane, rw_x, rw_stopx - 1);
        }
        if markfloor && self.floorplane != NIL {
            self.floorplane = self.check_plane(self.floorplane, rw_x, rw_stopx - 1);
        }

        // R_RenderSegLoop
        while rw_x < rw_stopx {
            let xi = rw_x as usize;
            let cclip = self.ceilingclip[xi] as i32;
            let fclip = self.floorclip[xi] as i32;
            let yl = ((topfrac + 4095) >> 12).max(cclip + 1);
            if markceiling {
                let top = cclip + 1;
                let bottom = (yl - 1).min(fclip - 1);
                if top <= bottom && self.ceilingplane != NIL {
                    let p = &mut self.planes[self.ceilingplane];
                    p.top[xi + 1] = top as u8;
                    p.bottom[xi + 1] = bottom as u8;
                }
            }
            let yh = (bottomfrac >> 12).min(fclip - 1);
            if markfloor {
                let top = (yh + 1).max(cclip + 1);
                let bottom = fclip - 1;
                if top <= bottom && self.floorplane != NIL {
                    let p = &mut self.planes[self.floorplane];
                    p.top[xi + 1] = top as u8;
                    p.bottom[xi + 1] = bottom as u8;
                }
            }
            let mut col = 0;
            let mut dc = Dc { x: rw_x, yl, yh, iscale: 0, texturemid: midmid, colormap: 0 };
            if segtextured {
                let a = (centerangle.wrapping_add(self.xtoviewangle[xi]) >> 19) as usize;
                col = (rw_offset - fixed_mul(self.ft[a], self.rw_distance)) >> 16;
                dc.colormap = walllights[((rw_scale as u32) >> 12).min(47) as usize];
                dc.iscale = (0xFFFF_FFFFu32 / (rw_scale as u32).max(1)) as i32;
            }
            if midtex != 0 {
                self.wall_column(g, midtex, col, &dc);
                self.ceilingclip[xi] = self.viewheight as i16;
                self.floorclip[xi] = -1;
            } else {
                let mut cc = cclip;
                if toptex != 0 {
                    let mid = (pixhigh >> 12).min(fclip - 1);
                    pixhigh += pixhighstep;
                    if mid >= yl {
                        self.wall_column(g, toptex, col, &Dc { yh: mid, texturemid: topmid, ..dc });
                        cc = mid;
                    } else {
                        cc = yl - 1;
                    }
                } else if markceiling {
                    cc = yl - 1;
                }
                self.ceilingclip[xi] = cc as i16;
                if bottomtex != 0 {
                    let mid = ((pixlow + 4095) >> 12).max(cc + 1);
                    pixlow += pixlowstep;
                    if mid <= yh {
                        self.wall_column(g, bottomtex, col, &Dc { yl: mid, texturemid: bottommid, ..dc });
                        self.floorclip[xi] = mid as i16;
                    } else {
                        self.floorclip[xi] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xi] = (yh + 1) as i16;
                }
                if let Some(base) = ds.masked {
                    self.openings[(base + xi as isize) as usize] = col as i16;
                }
            }
            rw_scale += step;
            topfrac += topstep;
            bottomfrac += bottomstep;
            rw_x += 1;
        }

        let (a, n) = (start as usize, (rw_stopx - start) as usize);
        if (ds.silhouette & SIL_TOP != 0 || ds.masked.is_some()) && ds.topclip == Clip::None {
            let o = self.lastopening;
            self.openings[o..o + n].copy_from_slice(&self.ceilingclip[a..a + n]);
            ds.topclip = Clip::Pool(o as isize - a as isize);
            self.lastopening += n;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || ds.masked.is_some()) && ds.bottomclip == Clip::None {
            let o = self.lastopening;
            self.openings[o..o + n].copy_from_slice(&self.floorclip[a..a + n]);
            ds.bottomclip = Clip::Pool(o as isize - a as isize);
            self.lastopening += n;
        }
        if ds.masked.is_some() {
            if ds.silhouette & SIL_TOP == 0 {
                ds.silhouette |= SIL_TOP;
                ds.tsil = i32::MIN;
            }
            if ds.silhouette & SIL_BOTTOM == 0 {
                ds.silhouette |= SIL_BOTTOM;
                ds.bsil = i32::MAX;
            }
        }
        self.drawsegs.push(ds);
        if self.lastopening + 3 * 320 > self.openings.len() {
            panic!("R_DrawPlanes: opening overflow ({})", self.lastopening);
        }
    }

    fn clip_at(&self, c: Clip, x: i32) -> i32 {
        match c {
            Clip::None | Clip::Neg => -1,
            Clip::Height => self.viewheight,
            Clip::Pool(base) => self.openings[(base + x as isize) as usize] as i32,
        }
    }

    /// R_GetColumn: the byte buffer and the position of texel 0
    fn texture_column<'a>(g: &'a Game, tex: i32, col: i32) -> (&'a [u8], usize) {
        let t = &g.gfx.textures[tex as usize];
        let c = (col & t.mask) as usize;
        let ofs = t.colofs[c] as usize;
        if t.collump[c] > 0 {
            (g.wad.data(t.collump[c] as usize), ofs)
        } else {
            (t.composite.as_deref().unwrap_or(&[]), ofs)
        }
    }

    fn wall_column(&mut self, g: &Game, tex: i32, col: i32, dc: &Dc) {
        if dc.yh < dc.yl {
            return;
        }
        let (src, pos) = Self::texture_column(g, tex, col);
        self.draw_column(g, src, pos, dc, ColFunc::Normal);
    }

    // ---- planes ----------------------------------------------------------------

    fn new_plane(&mut self, height: i32, picnum: i32, light: i32, minx: i32, maxx: i32) -> usize {
        let n = self.numplanes;
        if n == self.planes.len() {
            self.planes.push(Visplane {
                height: 0,
                picnum: 0,
                light: 0,
                minx: 0,
                maxx: 0,
                top: [0; 322],
                bottom: [0; 322],
            });
        }
        self.numplanes += 1;
        let p = &mut self.planes[n];
        (p.height, p.picnum, p.light, p.minx, p.maxx) = (height, picnum, light, minx, maxx);
        p.top[1..321].fill(0xFF);
        n
    }

    fn find_plane(&mut self, g: &Game, height: i32, picnum: i32, light: i32) -> usize {
        let (height, light) = if picnum == g.skyflatnum { (0, 0) } else { (height, light) };
        if let Some(i) = self.planes[..self.numplanes]
            .iter()
            .position(|p| p.height == height && p.picnum == picnum && p.light == light)
        {
            return i;
        }
        if self.numplanes == MAXVISPLANES {
            panic!("R_FindPlane: no more visplanes");
        }
        self.new_plane(height, picnum, light, 320, -1)
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &mut self.planes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        if (intrl..=intrh).all(|x| p.top[x as usize + 1] == 0xFF) {
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let (h, n, l) = (p.height, p.picnum, p.light);
        self.new_plane(h, n, l, start, stop)
    }

    fn draw_planes(&mut self, g: &Game) {
        if self.numplanes > MAXVISPLANES {
            panic!("R_DrawPlanes: visplane overflow ({})", self.numplanes);
        }
        if self.lastopening > MAXOPENINGS {
            panic!("R_DrawPlanes: opening overflow ({})", self.lastopening);
        }
        let mut spanstart = [0i32; 256];
        for i in 0..self.numplanes {
            let p = &self.planes[i];
            let (minx, maxx) = (p.minx, p.maxx);
            if minx > maxx {
                continue;
            }
            if p.picnum == g.skyflatnum {
                for x in minx..=maxx {
                    let p = &self.planes[i];
                    let (yl, yh) = (p.top[x as usize + 1] as i32, p.bottom[x as usize + 1] as i32);
                    if yl <= yh {
                        let a = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let dc = Dc {
                            x,
                            yl,
                            yh,
                            iscale: self.pspriteiscale >> self.detailshift,
                            texturemid: 100 * FRACUNIT,
                            colormap: 0,
                        };
                        self.wall_column(g, g.skytexture, a as i32, &dc);
                    }
                }
                continue;
            }
            let flat = g.wad.data(g.gfx.firstflat + g.flattranslation[p.picnum as usize] as usize);
            let planeheight = iabs(p.height - self.viewz);
            let light = ((p.light >> 4) + self.extralight).clamp(0, 15) as usize;
            let p = &mut self.planes[i];
            p.top[maxx as usize + 2] = 0xFF;
            p.top[minx as usize] = 0xFF;
            for x in minx..=maxx + 1 {
                let p = &self.planes[i];
                let xi = x as usize;
                let (mut t1, mut b1) = (p.top[xi] as i32, p.bottom[xi] as i32);
                let (mut t2, mut b2) = (p.top[xi + 1] as i32, p.bottom[xi + 1] as i32);
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(g, flat, planeheight, light, t1, spanstart[t1 as usize], x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(g, flat, planeheight, light, b1, spanstart[b1 as usize], x - 1);
                    b1 -= 1;
                }
                while t2 < t1 && t2 <= b2 {
                    spanstart[t2 as usize] = x;
                    t2 += 1;
                }
                while b2 > b1 && b2 >= t2 {
                    spanstart[b2 as usize] = x;
                    b2 -= 1;
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn map_plane(&mut self, g: &Game, flat: &[u8], planeheight: i32, light: usize, y: i32, x1: i32, x2: i32) {
        let yi = y as usize;
        if planeheight != self.cachedheight[yi] {
            self.cachedheight[yi] = planeheight;
            let d = fixed_mul(planeheight, self.yslope[yi]);
            self.cacheddistance[yi] = d;
            self.cachedxstep[yi] = fixed_mul(d, self.basexscale);
            self.cachedystep[yi] = fixed_mul(d, self.baseyscale);
        }
        let distance = self.cacheddistance[yi];
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let a = (self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]) >> 19) as usize;
        let xfrac = self.viewx + fixed_mul(finecosine(a), length);
        let yfrac = -self.viewy - fixed_mul(finesine(a), length);
        let cm = match self.fixedcolormap {
            Some(c) => c,
            None => self.zlight[light][((distance as u32) >> 20).min(127) as usize],
        };
        // R_DrawSpan: packed 6.10 coordinates
        let pack = |x: i32, y: i32| (((x as u32) << 10) & 0xFFFF_0000) | ((y >> 6) as u32 & 0xFFFF);
        let mut pos = pack(xfrac, yfrac);
        let step = pack(self.cachedxstep[yi], self.cachedystep[yi]);
        let map = &g.gfx.colormaps[cm..cm + 256];
        let count = (x2 - x1 + 1) as usize;
        let row = ((y + self.viewwindowy) * 320 + self.viewwindowx) as usize;
        let ds = self.detailshift;
        let o = row + ((x1 as usize) << ds);
        for px in self.screen[o..o + (count << ds)].chunks_exact_mut(1 << ds) {
            let spot = ((pos >> 4) & 0x0FC0) | (pos >> 26);
            px.fill(map[flat[spot as usize] as usize]);
            pos = pos.wrapping_add(step);
        }
    }

    // ---- sprites ------------------------------------------------------------------

    fn add_sprites(&mut self, g: &Game, s: usize) {
        if self.sec_seen[s] == self.stamp {
            return;
        }
        self.sec_seen[s] = self.stamp;
        let sec = &g.sectors[s];
        let lights = self.lights((sec.lightlevel >> 4) + self.extralight);
        let mut t = sec.thinglist;
        while t != NIL {
            self.project_sprite(g, &g.mo[t], &lights);
            t = g.mo[t].snext;
        }
    }

    fn project_sprite(&mut self, g: &Game, th: &Mobj, lights: &[usize; 48]) {
        let (trx, try_) = (th.x - self.viewx, th.y - self.viewy);
        let tz = fixed_mul(trx, self.viewcos) + fixed_mul(try_, self.viewsin);
        if tz < MINZ {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let mut tx = -(fixed_mul(try_, self.viewcos) - fixed_mul(trx, self.viewsin));
        if iabs(tx) > tz << 2 {
            return;
        }
        let frames = &g.gfx.sprites[th.sprite as usize];
        let Some(f) = frames.get((th.frame & FF_FRAMEMASK) as usize) else {
            panic!("R_ProjectSprite: invalid sprite frame {} : {}", th.sprite, th.frame);
        };
        let rot = if f.rotate != 0 {
            let a = self.angle_to(th.x, th.y);
            (a.wrapping_sub(th.angle).wrapping_add((ANG45 / 2) * 9) >> 29) as usize
        } else {
            0
        };
        let lump = f.lump[rot] as usize;
        let flip = f.flip[rot];
        let (w, left, top) = g.gfx.spriteinfo[lump];
        tx -= left << 16;
        let x1 = (self.centerxfrac + fixed_mul(tx, xscale)) >> 16;
        if x1 > self.viewwidth {
            return;
        }
        tx += w << 16;
        let x2 = ((self.centerxfrac + fixed_mul(tx, xscale)) >> 16) - 1;
        if x2 < 0 || self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let iscale = fixed_div(FRACUNIT, xscale);
        let gzt = th.z + (top << 16);
        let mut v = VisSprite {
            flags: th.flags,
            scale: xscale << self.detailshift,
            gx: th.x,
            gy: th.y,
            gz: th.z,
            gzt,
            texturemid: gzt - self.viewz,
            x1: x1.max(0),
            x2: x2.min(self.viewwidth - 1),
            startfrac: if flip { (w << 16) - 1 } else { 0 },
            xiscale: if flip { -iscale } else { iscale },
            patch: lump,
            colormap: None,
        };
        if v.x1 > x1 {
            v.startfrac += v.xiscale * (v.x1 - x1);
        }
        v.colormap = if th.flags & MF_SHADOW != 0 {
            None
        } else if self.fixedcolormap.is_some() {
            self.fixedcolormap
        } else if th.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            Some(lights[(xscale >> (12 - self.detailshift)).min(47) as usize])
        };
        self.vissprites.push(v);
    }

    fn draw_masked(&mut self, g: &Game, pn: usize) {
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for i in order {
            let v = self.vissprites[i];
            self.draw_sprite(g, &v);
        }
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.masked.is_some() {
                self.masked_seg_range(g, &ds, ds.x1, ds.x2);
            }
        }
        self.draw_player_sprites(g, pn);
    }

    fn draw_sprite(&mut self, g: &Game, s: &VisSprite) {
        let mut clipbot = [-2i32; 320];
        let mut cliptop = [-2i32; 320];
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.x1 > s.x2 || ds.x2 < s.x1 || (ds.silhouette == 0 && ds.masked.is_none()) {
                continue;
            }
            let (r1, r2) = (ds.x1.max(s.x1), ds.x2.min(s.x2));
            let (low, high) = (ds.scale1.min(ds.scale2), ds.scale1.max(ds.scale2));
            if high < s.scale || (low < s.scale && point_on_seg_side(s.gx, s.gy, &g.segs[ds.seg]) == 0) {
                if ds.masked.is_some() {
                    self.masked_seg_range(g, &ds, r1, r2);
                }
                continue;
            }
            let mut sil = ds.silhouette;
            if s.gz >= ds.bsil {
                sil &= !SIL_BOTTOM;
            }
            if s.gzt <= ds.tsil {
                sil &= !SIL_TOP;
            }
            for x in r1..=r2 {
                let xi = x as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[xi] == -2 {
                    clipbot[xi] = self.clip_at(ds.bottomclip, x);
                }
                if sil & SIL_TOP != 0 && cliptop[xi] == -2 {
                    cliptop[xi] = self.clip_at(ds.topclip, x);
                }
            }
        }
        for x in s.x1.max(0)..=s.x2 {
            let xi = x as usize;
            if clipbot[xi] == -2 {
                clipbot[xi] = self.viewheight;
            }
            if cliptop[xi] == -2 {
                cliptop[xi] = -1;
            }
        }
        self.draw_vis_sprite(g, s, &clipbot, &cliptop);
    }

    fn draw_vis_sprite(&mut self, g: &Game, s: &VisSprite, bot: &[i32; 320], top: &[i32; 320]) {
        let patch = g.wad.data(g.gfx.firstsprite + s.patch);
        let width = i16le(patch, 0);
        let (func, colormap) = match s.colormap {
            None => (ColFunc::Fuzz, 0),
            Some(c) if s.flags & MF_TRANSLATION != 0 => {
                (ColFunc::Translated(((s.flags & MF_TRANSLATION) >> MF_TRANSSHIFT) as usize - 1), c)
            }
            Some(c) => (ColFunc::Normal, c),
        };
        let iscale = iabs(s.xiscale) >> self.detailshift;
        let topscreen = self.centeryfrac - fixed_mul(s.texturemid, s.scale);
        let mut frac = s.startfrac;
        for x in s.x1..=s.x2 {
            let c = frac >> 16;
            if c < 0 || c >= width {
                panic!("R_DrawSpriteRange: bad texturecolumn");
            }
            let dc = Dc { x, yl: 0, yh: 0, iscale, texturemid: s.texturemid, colormap };
            let clip = (bot[x as usize], top[x as usize]);
            self.masked_column(g, patch, column_ofs(patch, c as usize), dc, s.scale, topscreen, clip, func);
            frac += s.xiscale;
        }
    }

    /// R_DrawMaskedColumn; `p` is the offset of the first post
    #[allow(clippy::too_many_arguments)]
    fn masked_column(
        &mut self,
        g: &Game,
        src: &[u8],
        p: usize,
        dc: Dc,
        scale: i32,
        topscreen: i32,
        clip: (i32, i32),
        func: ColFunc,
    ) {
        let mut p = p;
        while let (Some(&topdelta), Some(&length)) = (src.get(p), src.get(p + 1)) {
            if topdelta == 0xFF {
                return;
            }
            let t = topscreen + scale * topdelta as i32;
            let b = t + scale * length as i32;
            let yl = ((t + FRACUNIT - 1) >> 16).max(clip.1 + 1);
            let yh = ((b - 1) >> 16).min(clip.0 - 1);
            if yl <= yh {
                let d = Dc { yl, yh, texturemid: dc.texturemid - ((topdelta as i32) << 16), ..dc };
                self.draw_column(g, src, p + 3, &d, func);
            }
            p += length as usize + 4;
        }
    }

    fn masked_seg_range(&mut self, g: &Game, ds: &DrawSeg, x1: i32, x2: i32) {
        let seg = &g.segs[ds.seg];
        let side = &g.sides[seg.side];
        let (f, b) = (&g.sectors[seg.front], &g.sectors[seg.back]);
        let tex = g.texturetranslation[side.midtexture as usize];
        let lights = self.wall_lights(g, seg, seg.front);
        self.rw_scalestep = ds.scalestep;
        let mut scale = ds.scale1 + (x1 - ds.x1) * ds.scalestep;
        let mut mid = if g.lines[seg.line].flags & ML_DONTPEGBOTTOM != 0 {
            f.floorheight.max(b.floorheight) + (g.gfx.textures[tex as usize].height << 16) - self.viewz
        } else {
            f.ceilingheight.min(b.ceilingheight) - self.viewz
        };
        mid += side.rowoffset;
        let Some(base) = ds.masked else { return };
        for x in x1..=x2 {
            let o = (base + x as isize) as usize;
            let col = self.openings[o];
            if col != MAXSHORT {
                let colormap =
                    self.fixedcolormap.unwrap_or_else(|| lights[((scale as u32) >> 12).min(47) as usize]);
                let top = self.centeryfrac - fixed_mul(mid, scale);
                let iscale = (0xFFFF_FFFFu32 / (scale as u32).max(1)) as i32;
                let (src, pos) = Self::texture_column(g, tex, col as i32);
                if pos >= 3 {
                    let dc = Dc { x, yl: 0, yh: 0, iscale, texturemid: mid, colormap };
                    let clip = (self.clip_at(ds.bottomclip, x), self.clip_at(ds.topclip, x));
                    self.masked_column(g, src, pos - 3, dc, scale, top, clip, ColFunc::Normal);
                }
                self.openings[o] = MAXSHORT;
            }
            scale += ds.scalestep;
        }
    }

    fn draw_player_sprites(&mut self, g: &Game, pn: usize) {
        let p = &g.players[pn];
        let sec = &g.sectors[g.mo_sector(p.mo)];
        let lights = self.lights((sec.lightlevel >> 4) + self.extralight);
        for psp in &p.psprites {
            if psp.state == NIL || psp.state == 0 {
                continue;
            }
            let st = &g.states[psp.state];
            let f = &g.gfx.sprites[st.sprite as usize][(st.frame & FF_FRAMEMASK) as usize];
            let lump = f.lump[0] as usize;
            let (w, left, top) = g.gfx.spriteinfo[lump];
            let mut tx = psp.sx - 160 * FRACUNIT - (left << 16);
            let x1 = (self.centerxfrac + fixed_mul(tx, self.pspritescale)) >> 16;
            if x1 > self.viewwidth {
                continue;
            }
            tx += w << 16;
            let x2 = ((self.centerxfrac + fixed_mul(tx, self.pspritescale)) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let flip = f.flip[0];
            let mut v = VisSprite {
                texturemid: (100 << 16) + FRACUNIT / 2 - (psp.sy - (top << 16)),
                x1: x1.max(0),
                x2: x2.min(self.viewwidth - 1),
                scale: self.pspritescale << self.detailshift,
                xiscale: if flip { -self.pspriteiscale } else { self.pspriteiscale },
                startfrac: if flip { (w << 16) - 1 } else { 0 },
                patch: lump,
                ..Default::default()
            };
            if v.x1 > x1 {
                v.startfrac += v.xiscale * (v.x1 - x1);
            }
            let inv = p.powers[PW_INVISIBILITY];
            v.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if self.fixedcolormap.is_some() {
                self.fixedcolormap
            } else if st.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(lights[47])
            };
            self.draw_vis_sprite(g, &v, &[self.viewheight; 320], &[-1; 320]);
        }
    }

    // ---- column drawers --------------------------------------------------------------

    fn draw_column(&mut self, g: &Game, src: &[u8], pos: usize, dc: &Dc, func: ColFunc) {
        let (mut yl, mut yh) = (dc.yl, dc.yh);
        if func == ColFunc::Fuzz {
            if yl == 0 {
                yl = 1;
            }
            if yh == self.viewheight - 1 {
                yh = self.viewheight - 2;
            }
        }
        if yh < yl {
            return;
        }
        let low = self.detailshift as usize;
        let mut o = ((yl + self.viewwindowy) * 320 + self.viewwindowx + (dc.x << low)) as usize;
        let mut frac = dc.texturemid + (yl - self.centery) * dc.iscale;
        let map = &g.gfx.colormaps[dc.colormap..dc.colormap + 256];
        match func {
            ColFunc::Normal => {
                // the 128 bytes after texel 0, zero past the end of the buffer
                let mut buf = [0u8; 128];
                let tail = &src[pos.min(src.len())..src.len().min(pos + 128)];
                buf[..tail.len()].copy_from_slice(tail);
                for _ in yl..=yh {
                    let c = map[buf[((frac >> 16) & 127) as usize] as usize];
                    self.screen[o] = c;
                    if low != 0 {
                        self.screen[o + 1] = c;
                    }
                    o += 320;
                    frac += dc.iscale;
                }
            }
            ColFunc::Fuzz => {
                for _ in yl..=yh {
                    let f = if FUZZ[self.fuzzpos] > 0 { 320isize } else { -320 };
                    for k in 0..=low {
                        let s = self.screen[((o + k) as isize + f) as usize];
                        self.screen[o + k] = g.gfx.colormaps[FUZZMAP + s as usize];
                    }
                    self.fuzzpos = (self.fuzzpos + 1) % 50;
                    o += 320;
                }
            }
            ColFunc::Translated(t) => {
                let tr = &g.gfx.translation[t];
                for _ in yl..=yh {
                    let i = frac >> 16;
                    let b = if i < 0 { 0 } else { src.get(pos + i as usize).copied().unwrap_or(0) };
                    let c = map[tr[b as usize] as usize];
                    self.screen[o] = c;
                    if low != 0 {
                        self.screen[o + 1] = c;
                    }
                    o += 320;
                    frac += dc.iscale;
                }
            }
        }
    }
}

/// R_PointOnSegSide
fn point_on_seg_side(x: i32, y: i32, s: &Seg) -> i32 {
    let l = Divline { x: s.v1.0, y: s.v1.1, dx: s.v2.0 - s.v1.0, dy: s.v2.1 - s.v1.1 };
    point_on_node_side(x, y, &l)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec09_tables() {
        let mut r = Render::new();
        for (blocks, detail, focal) in [(10, 0, 10477766), (10, 1, 5238883), (9, 0, 9429989)] {
            r.execute_set_view_size(blocks, detail);
            assert_eq!(fixed_div(r.centerxfrac, FINETANGENT[3072]), focal);
            assert_eq!(r.clipangle, 0x2008_0000);
            assert_eq!(r.xtoviewangle[r.viewwidth as usize], 0xDFF8_0000);
            assert_eq!(r.xtoviewangle[r.centerx as usize], 0);
        }
        r.execute_set_view_size(10, 0);
        assert_eq!(r.zlight[15][0] / 256, 0);
        assert_eq!(r.zlight[0][127] / 256, 31);
        assert_eq!(r.zlight[8][9] / 256, 20);
        for (j, v) in [(0, 0), (4, 4), (9, 12), (19, 16), (39, 18), (127, 20)] {
            assert_eq!(r.zlight[10][j] / 256, v);
        }
        assert_eq!(r.scalelight[10][0] / 256, 20);
        assert_eq!(r.scalelight[10][47] / 256, 0);
        r.execute_set_view_size(9, 0);
        assert_eq!(r.pspriteiscale, 72817);
    }
}
