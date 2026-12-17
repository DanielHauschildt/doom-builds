// The 3D view (chapter 09).
use crate::fixed::*;
use crate::frame::*;
use crate::game::point_on_node_side;
use crate::gfx::*;
use crate::level::*;
use crate::tables::*;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const SIL_BOTH: i32 = 3;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;

pub struct View {
    pub setblocks: i32,
    pub detailshift: i32,
    pub scaledviewwidth: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: Fixed,
    pub centeryfrac: Fixed,
    pub projection: Fixed,
    pub viewangletox: Vec<i32>,
    pub xtoviewangle: Vec<u32>,
    pub clipangle: u32,
    pub yslope: Vec<Fixed>,
    pub distscale: Vec<Fixed>,
    pub scalelight: [[u8; 48]; 16], // light table numbers
    pub zlight: [[u8; 128]; 16],
    pub pspritescale: Fixed,
    pub pspriteiscale: Fixed,
}

impl View {
    pub fn new(setblocks: i32, detail: i32) -> View {
        let (scaledviewwidth, viewheight) = if setblocks >= 11 {
            (320, 200)
        } else if setblocks == 10 {
            (320, 168)
        } else {
            (setblocks * 32, (setblocks * 168 / 10) & !7)
        };
        let detailshift = detail;
        let viewwidth = scaledviewwidth >> detailshift;
        let centery = viewheight / 2;
        let centerx = viewwidth / 2;
        let centerxfrac = centerx << FRACBITS;
        let centeryfrac = centery << FRACBITS;
        let projection = centerxfrac;
        let viewwindowx = (320 - scaledviewwidth) >> 1;
        let viewwindowy = if scaledviewwidth == 320 { 0 } else { (200 - 32 - viewheight) >> 1 };
        // texture mapping
        let focallength = fixed_div(centerxfrac, finetangent(3072));
        let mut viewangletox = vec![0i32; 4096];
        for i in 0..4096 {
            let ft = finetangent(i);
            let t = if ft > FRACUNIT * 2 {
                -1
            } else if ft < -FRACUNIT * 2 {
                viewwidth + 1
            } else {
                let t = fixed_mul(ft, focallength);
                let t = (centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(-1, viewwidth + 1)
            };
            viewangletox[i] = t;
        }
        let mut xtoviewangle = vec![0u32; viewwidth as usize + 1];
        for x in 0..=viewwidth {
            let mut i = 0;
            while viewangletox[i] > x {
                i += 1;
            }
            xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for v in viewangletox.iter_mut() {
            if *v == -1 {
                *v = 0;
            } else if *v == viewwidth + 1 {
                *v = viewwidth;
            }
        }
        let clipangle = xtoviewangle[0];
        let pspritescale = FRACUNIT * viewwidth / 320;
        let pspriteiscale = FRACUNIT * 320 / viewwidth;
        let mut yslope = vec![0; viewheight as usize];
        for i in 0..viewheight {
            let dy = ((i - viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            let dy = dy.abs();
            yslope[i as usize] = fixed_div((viewwidth << detailshift) / 2 * FRACUNIT, dy);
        }
        let mut distscale = vec![0; viewwidth as usize];
        for i in 0..viewwidth as usize {
            let cosadj = finecosine((xtoviewangle[i] >> ANGLETOFINESHIFT) as usize).abs();
            distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        let mut scalelight = [[0u8; 48]; 16];
        let mut zlight = [[0u8; 128]; 16];
        for i in 0..16 {
            let startmap = (15 - i) * 4;
            for j in 0..48 {
                let level = startmap - j * 320 / (viewwidth << detailshift) / 2;
                scalelight[i as usize][j as usize] = level.clamp(0, 31) as u8;
            }
            for j in 0..128 {
                let level = startmap - 80 / (j + 1);
                zlight[i as usize][j as usize] = level.clamp(0, 31) as u8;
            }
        }
        View {
            setblocks,
            detailshift,
            scaledviewwidth,
            viewwidth,
            viewheight,
            viewwindowx,
            viewwindowy,
            centerx,
            centery,
            centerxfrac,
            centeryfrac,
            projection,
            viewangletox,
            xtoviewangle,
            clipangle,
            yslope,
            distscale,
            scalelight,
            zlight,
            pspritescale,
            pspriteiscale,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct ClipRange {
    first: i32,
    last: i32,
}

#[derive(Clone, Copy)]
struct DrawSeg {
    curline: usize,
    x1: i32,
    x2: i32,
    scale1: Fixed,
    scale2: Fixed,
    scalestep: Fixed,
    silhouette: i32,
    bsilheight: Fixed,
    tsilheight: Fixed,
    sprtopclip: i32,    // index into openings, -1 none, -2 screenheightarray, -3 negonearray
    sprbottomclip: i32, // same
    maskedtexturecol: i32, // index into openings (already minus x1? no: base such that [x] valid), i32::MIN none
}

#[derive(Clone, Copy)]
struct VisPlane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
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
    patch: u32, // arena offset
    colormap: i32, // -1 shadow; else light table number
    translation: usize,
    id: u32,
}

const NONE_CLIP: i32 = -1;
const SCREENH_CLIP: i32 = -2;
const NEGONE_CLIP: i32 = -3;

pub struct Renderer {
    pub view: View,
    pub stbar_cache: crate::screen::StbarCache,
    solidsegs: Vec<ClipRange>,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    ceilingclip: [i16; 320],
    floorclip: [i16; 320],
    visplanes: Vec<VisPlane>,
    plane_top: Vec<[u8; 322]>,
    plane_bottom: Vec<[u8; 322]>,
    spanstart: [i32; 200],
    vissprites: Vec<VisSprite>,
    sector_seen: Vec<u32>,
    frame_no: u32,
    // per-frame state
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: i32,
    basexscale: Fixed,
    baseyscale: Fixed,
    // seg globals
    rw: SegState,
    gametic: i32,
}

#[derive(Default, Clone, Copy)]
struct SegState {
    curline: usize,
    frontsector: usize,
    backsector: i32,
    rw_angle1: Angle,
    rw_normalangle: Angle,
    rw_distance: Fixed,
    floorplane: i32,
    ceilingplane: i32,
}

#[inline(always)]
fn colormap(g: &Gfx, n: i32) -> &[u8] {
    &g.colormaps[(n as usize) * 256..(n as usize) * 256 + 256]
}

impl Renderer {
    pub fn new(setblocks: i32, detail: i32) -> Renderer {
        let view = View::new(setblocks, detail);
        Renderer {
            view,
            stbar_cache: None,
            solidsegs: Vec::with_capacity(64),
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            openings: Vec::with_capacity(320 * 64 * 4),
            ceilingclip: [0; 320],
            floorclip: [0; 320],
            visplanes: Vec::with_capacity(MAXVISPLANES),
            plane_top: vec![[0xff; 322]; MAXVISPLANES + 1],
            plane_bottom: vec![[0; 322]; MAXVISPLANES + 1],
            spanstart: [0; 200],
            vissprites: Vec::with_capacity(MAXVISSPRITES),
            sector_seen: Vec::new(),
            frame_no: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: 0,
            basexscale: 0,
            baseyscale: 0,
            rw: SegState::default(),
            gametic: 0,
        }
    }

    #[inline]
    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle(x.wrapping_sub(self.viewx), y.wrapping_sub(self.viewy))
    }

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        if dx == 0 {
            return 0;
        }
        let t = (fixed_div(dy, dx) >> 5) as usize;
        let t = t.min(2048);
        let angle = (TANTOANGLE[t].wrapping_add(ANG90)) >> ANGLETOFINESHIFT;
        fixed_div(dx, finesine(angle as usize))
    }

    pub fn render(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8]) {
        let (viewwidth, viewheight, centerxfrac) = (self.view.viewwidth, self.view.viewheight, self.view.centerxfrac);
        self.viewx = f.viewx;
        self.viewy = f.viewy;
        self.viewz = f.viewz;
        self.viewangle = f.viewangle;
        self.viewsin = sin_a(f.viewangle);
        self.viewcos = cos_a(f.viewangle);
        self.extralight = f.extralight;
        self.fixedcolormap = f.fixedcolormap;
        self.gametic = f.gametic;
        // clear clip segs
        self.solidsegs.clear();
        self.solidsegs.push(ClipRange { first: -0x7fffffff, last: -1 });
        self.solidsegs.push(ClipRange { first: viewwidth, last: 0x7fffffff });
        self.drawsegs.clear();
        self.openings.clear();
        // planes
        for i in 0..viewwidth as usize {
            self.floorclip[i] = viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.visplanes.clear();
        let angle = (self.viewangle.wrapping_sub(ANG90)) >> ANGLETOFINESHIFT;
        self.basexscale = fixed_div(finecosine(angle as usize), centerxfrac);
        self.baseyscale = fixed_div(finesine(angle as usize), centerxfrac).wrapping_neg();
        self.vissprites.clear();
        self.frame_no = self.frame_no.wrapping_add(1);
        if self.sector_seen.len() < f.sectors.len() {
            self.sector_seen.resize(f.sectors.len(), 0);
        }
        // BSP
        if f.geom.nodes.is_empty() {
            self.subsector(f, g, screen, 0);
        } else {
            self.render_bsp_node(f, g, screen, f.geom.nodes.len() - 1);
        }
        self.draw_planes(f, g, screen);
        self.draw_masked(f, g, screen);
    }

    fn render_bsp_node(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8], mut bspnum: usize) {
        loop {
            let node = &f.geom.nodes[bspnum];
            let side = point_on_node_side(self.viewx, self.viewy, node);
            let c = node.children[side];
            if c & 0x8000 != 0 {
                self.subsector(f, g, screen, (c & 0x7fff) as usize);
            } else {
                self.render_bsp_node(f, g, screen, c as usize);
            }
            let bbox = node.bbox[side ^ 1];
            if !self.check_bbox(&bbox) {
                return;
            }
            let c = node.children[side ^ 1];
            if c & 0x8000 != 0 {
                self.subsector(f, g, screen, (c & 0x7fff) as usize);
                return;
            }
            bspnum = c as usize;
        }
    }

    fn check_bbox(&self, bspcoord: &[Fixed; 4]) -> bool {
        const CHECKCOORD: [[usize; 4]; 11] =
            [[3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0, 0, 0, 0], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0]];
        let boxx = if self.viewx <= bspcoord[BOXLEFT] {
            0
        } else if self.viewx < bspcoord[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bspcoord[BOXTOP] {
            0
        } else if self.viewy > bspcoord[BOXBOTTOM] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let cc = CHECKCOORD[boxpos];
        let x1 = bspcoord[cc[0]];
        let y1 = bspcoord[cc[1]];
        let x2 = bspcoord[cc[2]];
        let y2 = bspcoord[cc[3]];
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let clipangle = self.view.clipangle;
        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > 2u32.wrapping_mul(clipangle) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(clipangle));
            if tspan >= span {
                return false;
            }
            angle1 = clipangle;
        }
        tspan = clipangle.wrapping_sub(angle2);
        if tspan > 2u32.wrapping_mul(clipangle) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(clipangle));
            if tspan >= span {
                return false;
            }
            angle2 = clipangle.wrapping_neg();
        }
        let sx1 = self.view.viewangletox[(angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let mut sx2 = self.view.viewangletox[(angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut i = 0;
        while self.solidsegs[i].last < sx2 {
            i += 1;
        }
        if sx1 >= self.solidsegs[i].first && sx2 <= self.solidsegs[i].last {
            return false;
        }
        true
    }

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32, skyflatnum: i32) -> i32 {
        if picnum == skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        for (i, p) in self.visplanes.iter().enumerate() {
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i as i32;
            }
        }
        if self.visplanes.len() == MAXVISPLANES {
            crate::wad::fatal("R_FindPlane: no more visplanes");
        }
        let i = self.visplanes.len();
        self.visplanes.push(VisPlane { height, picnum, lightlevel, minx: 320, maxx: -1 });
        self.plane_top[i] = [0xff; 322];
        i as i32
    }

    fn check_plane(&mut self, pl: i32, start: i32, stop: i32) -> i32 {
        let p = self.visplanes[pl as usize];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let top = &self.plane_top[pl as usize];
        let mut x = intrl;
        while x <= intrh {
            if top[(x + 1) as usize] != 0xff {
                break;
            }
            x += 1;
        }
        if x > intrh {
            let pm = &mut self.visplanes[pl as usize];
            pm.minx = unionl;
            pm.maxx = unionh;
            return pl;
        }
        if self.visplanes.len() == MAXVISPLANES {
            crate::wad::fatal("R_CheckPlane: no more visplanes");
        }
        let i = self.visplanes.len();
        self.visplanes.push(VisPlane { height: p.height, picnum: p.picnum, lightlevel: p.lightlevel, minx: start, maxx: stop });
        self.plane_top[i] = [0xff; 322];
        i as i32
    }

    fn subsector(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8], num: usize) {
        let sub = f.geom.subsectors[num];
        let fs = sub.sector as usize;
        let sec = f.sectors[fs];
        self.rw.frontsector = fs;
        self.rw.floorplane = if sec.floorheight < self.viewz {
            self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel, f.skyflatnum)
        } else {
            -1
        };
        self.rw.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == f.skyflatnum {
            self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel, f.skyflatnum)
        } else {
            -1
        };
        self.add_sprites(f, g, fs);
        for i in 0..sub.numlines {
            self.add_line(f, g, screen, (sub.firstline + i) as usize);
        }
    }

    fn add_line(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8], segi: usize) {
        let line = &f.geom.segs[segi];
        self.rw.curline = segi;
        let mut angle1 = self.point_to_angle(line.v1.x, line.v1.y);
        let mut angle2 = self.point_to_angle(line.v2.x, line.v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.rw.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clipangle = self.view.clipangle;
        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > 2u32.wrapping_mul(clipangle) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(clipangle));
            if tspan >= span {
                return;
            }
            angle1 = clipangle;
        }
        tspan = clipangle.wrapping_sub(angle2);
        if tspan > 2u32.wrapping_mul(clipangle) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(clipangle));
            if tspan >= span {
                return;
            }
            angle2 = clipangle.wrapping_neg();
        }
        let x1 = self.view.viewangletox[(angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let x2 = self.view.viewangletox[(angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if x1 == x2 {
            return;
        }
        let bs = line.backsector;
        self.rw.backsector = bs;
        let front = f.sectors[self.rw.frontsector];
        if bs < 0 {
            self.clip_solid(f, g, screen, x1, x2 - 1);
            return;
        }
        let back = f.sectors[bs as usize];
        if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
            self.clip_solid(f, g, screen, x1, x2 - 1);
            return;
        }
        if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
            self.clip_pass(f, g, screen, x1, x2 - 1);
            return;
        }
        if back.ceilingpic == front.ceilingpic
            && back.floorpic == front.floorpic
            && back.lightlevel == front.lightlevel
            && f.sides[line.sidedef as usize].midtexture == 0
        {
            return;
        }
        self.clip_pass(f, g, screen, x1, x2 - 1);
    }

    fn clip_solid(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8], first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(f, g, screen, first, last);
                self.solidsegs.insert(start, ClipRange { first, last });
                return;
            }
            let sf = self.solidsegs[start].first;
            self.store_wall_range(f, g, screen, first, sf - 1);
            self.solidsegs[start].first = first;
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        let mut next = start;
        while last >= self.solidsegs[next + 1].first - 1 {
            let (a, b) = (self.solidsegs[next].last + 1, self.solidsegs[next + 1].first - 1);
            self.store_wall_range(f, g, screen, a, b);
            next += 1;
            if last <= self.solidsegs[next].last {
                self.solidsegs[start].last = self.solidsegs[next].last;
                self.solidsegs.drain(start + 1..=next);
                return;
            }
        }
        let a = self.solidsegs[next].last + 1;
        self.store_wall_range(f, g, screen, a, last);
        self.solidsegs[start].last = last;
        if next != start {
            self.solidsegs.drain(start + 1..=next);
        }
    }

    fn clip_pass(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8], first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(f, g, screen, first, last);
                return;
            }
            let sf = self.solidsegs[start].first;
            self.store_wall_range(f, g, screen, first, sf - 1);
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        while last >= self.solidsegs[start + 1].first - 1 {
            let (a, b) = (self.solidsegs[start].last + 1, self.solidsegs[start + 1].first - 1);
            self.store_wall_range(f, g, screen, a, b);
            start += 1;
            if last <= self.solidsegs[start].last {
                return;
            }
        }
        let a = self.solidsegs[start].last + 1;
        self.store_wall_range(f, g, screen, a, last);
    }

    fn scale_from_global_angle(&self, visangle: Angle) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(self.rw.rw_normalangle));
        let sinea = sin_a(anglea);
        let sineb = sin_a(angleb);
        let num = fixed_mul(self.view.projection, sineb) << self.view.detailshift;
        let den = fixed_mul(self.rw.rw_distance, sinea);
        if den > num >> 16 {
            let s = fixed_div(num, den);
            if s > 64 * FRACUNIT {
                64 * FRACUNIT
            } else if s < 256 {
                256
            } else {
                s
            }
        } else {
            64 * FRACUNIT
        }
    }

    fn store_wall_range(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8], start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let v = &self.view;
        let viewheight = v.viewheight;
        let seg = &f.geom.segs[self.rw.curline];
        let sidedef = f.sides[seg.sidedef as usize];
        let lineflags = f.geom.lines[seg.linedef as usize].flags;
        self.rw.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (self.rw.rw_normalangle.wrapping_sub(self.rw.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(seg.v1.x, seg.v1.y);
        let sineval = sin_a(distangle);
        self.rw.rw_distance = fixed_mul(hyp, sineval);
        let rw_x0 = start;
        let rw_stopx = stop + 1;
        let scale1 = self.scale_from_global_angle(self.viewangle.wrapping_add(v.xtoviewangle[start as usize]));
        let mut ds = DrawSeg {
            curline: self.rw.curline,
            x1: start,
            x2: stop,
            scale1,
            scale2: scale1,
            scalestep: 0,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: NONE_CLIP,
            sprbottomclip: NONE_CLIP,
            maskedtexturecol: i32::MIN,
        };
        let mut rw_scalestep = 0;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(v.xtoviewangle[stop as usize]));
            rw_scalestep = ds.scale2.wrapping_sub(scale1) / (stop - start);
            ds.scalestep = rw_scalestep;
        }
        let front = f.sectors[self.rw.frontsector];
        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let mut midtexture = 0;
        let mut toptexture = 0;
        let mut bottomtexture = 0;
        let mut maskedtexture = false;
        let mut rw_midtexturemid = 0;
        let mut rw_toptexturemid = 0;
        let mut rw_bottomtexturemid = 0;
        let mut markfloor;
        let mut markceiling;
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let bs = self.rw.backsector;
        let texheight = |t: i32| -> Fixed { g.textures[t as usize].height << FRACBITS };
        if bs < 0 {
            midtexture = f.texturetranslation[sidedef.midtexture as usize];
            markfloor = true;
            markceiling = true;
            if lineflags & ML_DONTPEGBOTTOM != 0 {
                let vtop = front.floorheight.wrapping_add(texheight(sidedef.midtexture));
                rw_midtexturemid = vtop.wrapping_sub(self.viewz);
            } else {
                rw_midtexturemid = worldtop;
            }
            rw_midtexturemid = rw_midtexturemid.wrapping_add(sidedef.rowoffset);
            ds.silhouette = SIL_BOTH;
            ds.sprtopclip = SCREENH_CLIP;
            ds.sprbottomclip = NEGONE_CLIP;
            ds.bsilheight = i32::MAX;
            ds.tsilheight = i32::MIN;
        } else {
            let back = f.sectors[bs as usize];
            if front.floorheight > back.floorheight {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = front.floorheight;
            } else if back.floorheight > self.viewz {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = i32::MAX;
            }
            if front.ceilingheight < back.ceilingheight {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = front.ceilingheight;
            } else if back.ceilingheight < self.viewz {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = i32::MIN;
            }
            if back.ceilingheight <= front.floorheight {
                ds.sprbottomclip = NEGONE_CLIP;
                ds.bsilheight = i32::MAX;
                ds.silhouette |= SIL_BOTTOM;
            }
            if back.floorheight >= front.ceilingheight {
                ds.sprtopclip = SCREENH_CLIP;
                ds.tsilheight = i32::MIN;
                ds.silhouette |= SIL_TOP;
            }
            worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
            worldlow = back.floorheight.wrapping_sub(self.viewz);
            if front.ceilingpic == f.skyflatnum && back.ceilingpic == f.skyflatnum {
                worldtop = worldhigh;
            }
            markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
            markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
            if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                markceiling = true;
                markfloor = true;
            }
            if worldhigh < worldtop {
                toptexture = f.texturetranslation[sidedef.toptexture as usize];
                if lineflags & ML_DONTPEGTOP != 0 {
                    rw_toptexturemid = worldtop;
                } else {
                    let vtop = back.ceilingheight.wrapping_add(texheight(sidedef.toptexture));
                    rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                }
            }
            if worldlow > worldbottom {
                bottomtexture = f.texturetranslation[sidedef.bottomtexture as usize];
                if lineflags & ML_DONTPEGBOTTOM != 0 {
                    rw_bottomtexturemid = worldtop;
                } else {
                    rw_bottomtexturemid = worldlow;
                }
            }
            rw_toptexturemid = rw_toptexturemid.wrapping_add(sidedef.rowoffset);
            rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(sidedef.rowoffset);
            if sidedef.midtexture != 0 {
                maskedtexture = true;
                let base = self.openings.len() as i32;
                ds.maskedtexturecol = base - rw_x0;
                self.openings.resize(self.openings.len() + (rw_stopx - rw_x0) as usize, 0);
            }
        }
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0;
        let mut walllights = 0usize;
        if segtextured {
            let mut offsetangle = self.rw.rw_normalangle.wrapping_sub(self.rw.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = sin_a(offsetangle);
            rw_offset = fixed_mul(hyp, sineval);
            if self.rw.rw_normalangle.wrapping_sub(self.rw.rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(sidedef.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(self.rw.rw_normalangle);
            let mut lightnum = (front.lightlevel >> 4) + self.extralight;
            if seg.v1.y == seg.v2.y {
                lightnum -= 1;
            } else if seg.v1.x == seg.v2.x {
                lightnum += 1;
            }
            walllights = lightnum.clamp(0, 15) as usize;
        }
        if front.floorheight >= self.viewz {
            markfloor = false;
        }
        if front.ceilingheight <= self.viewz && front.ceilingpic != f.skyflatnum {
            markceiling = false;
        }
        let centeryfrac4 = v.centeryfrac >> 4;
        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fixed_mul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = centeryfrac4.wrapping_sub(fixed_mul(worldtop, scale1));
        let bottomstep = fixed_mul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = centeryfrac4.wrapping_sub(fixed_mul(worldbottom, scale1));
        let mut pixhigh = 0;
        let mut pixhighstep = 0;
        let mut pixlow = 0;
        let mut pixlowstep = 0;
        if bs >= 0 {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = centeryfrac4.wrapping_sub(fixed_mul(worldhigh, scale1));
                pixhighstep = fixed_mul(rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = centeryfrac4.wrapping_sub(fixed_mul(worldlow, scale1));
                pixlowstep = fixed_mul(rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if markceiling && self.rw.ceilingplane >= 0 {
            self.rw.ceilingplane = self.check_plane(self.rw.ceilingplane, rw_x0, rw_stopx - 1);
        }
        if markfloor && self.rw.floorplane >= 0 {
            self.rw.floorplane = self.check_plane(self.rw.floorplane, rw_x0, rw_stopx - 1);
        }
        // seg loop
        let mut rw_scale = scale1;
        let dshift = self.view.detailshift;
        let fixedcm = self.fixedcolormap;
        let cp = self.rw.ceilingplane;
        let fp = self.rw.floorplane;
        for rw_x in rw_x0..rw_stopx {
            let xu = rw_x as usize;
            let mut yl = (topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < self.ceilingclip[xu] as i32 + 1 {
                yl = self.ceilingclip[xu] as i32 + 1;
            }
            if markceiling && cp >= 0 {
                let top = self.ceilingclip[xu] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[xu] as i32 {
                    bottom = self.floorclip[xu] as i32 - 1;
                }
                if top <= bottom {
                    self.plane_top[cp as usize][xu + 1] = top as u8;
                    self.plane_bottom[cp as usize][xu + 1] = bottom as u8;
                }
            }
            let mut yh = bottomfrac >> HEIGHTBITS;
            if yh >= self.floorclip[xu] as i32 {
                yh = self.floorclip[xu] as i32 - 1;
            }
            if markfloor && fp >= 0 {
                let mut top = yh + 1;
                let bottom = self.floorclip[xu] as i32 - 1;
                if top <= self.ceilingclip[xu] as i32 {
                    top = self.ceilingclip[xu] as i32 + 1;
                }
                if top <= bottom {
                    self.plane_top[fp as usize][xu + 1] = top as u8;
                    self.plane_bottom[fp as usize][xu + 1] = bottom as u8;
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0i32;
            let mut iscale = 0u32;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(self.view.xtoviewangle[xu])) >> ANGLETOFINESHIFT;
                texturecolumn = rw_offset.wrapping_sub(fixed_mul(finetangent(angle as usize), self.rw.rw_distance));
                texturecolumn >>= FRACBITS;
                let index = ((rw_scale as u32) >> 12).min(47) as usize;
                cmap = if fixedcm != 0 { fixedcm } else { self.view.scalelight[walllights][index] as i32 };
                iscale = 0xffffffffu32 / (rw_scale as u32).max(1);
            }
            if midtexture != 0 {
                draw_wall_column(g, screen, &self.view, rw_x, yl, yh, rw_midtexturemid, iscale, midtexture, texturecolumn, cmap, dshift);
                self.ceilingclip[xu] = viewheight as i16;
                self.floorclip[xu] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> HEIGHTBITS;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= self.floorclip[xu] as i32 {
                        mid = self.floorclip[xu] as i32 - 1;
                    }
                    if mid >= yl {
                        draw_wall_column(g, screen, &self.view, rw_x, yl, mid, rw_toptexturemid, iscale, toptexture, texturecolumn, cmap, dshift);
                        self.ceilingclip[xu] = mid as i16;
                    } else {
                        self.ceilingclip[xu] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xu] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = (pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    if mid <= self.ceilingclip[xu] as i32 {
                        mid = self.ceilingclip[xu] as i32 + 1;
                    }
                    if mid <= yh {
                        draw_wall_column(g, screen, &self.view, rw_x, mid, yh, rw_bottomtexturemid, iscale, bottomtexture, texturecolumn, cmap, dshift);
                        self.floorclip[xu] = mid as i16;
                    } else {
                        self.floorclip[xu] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xu] = (yh + 1) as i16;
                }
                if maskedtexture {
                    self.openings[(ds.maskedtexturecol + rw_x) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }
        if (ds.silhouette & SIL_TOP != 0 || maskedtexture) && ds.sprtopclip == NONE_CLIP {
            let base = self.openings.len() as i32;
            self.openings.extend_from_slice(&self.ceilingclip[start as usize..rw_stopx as usize]);
            ds.sprtopclip = base - start;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture) && ds.sprbottomclip == NONE_CLIP {
            let base = self.openings.len() as i32;
            self.openings.extend_from_slice(&self.floorclip[start as usize..rw_stopx as usize]);
            ds.sprbottomclip = base - start;
        }
        if maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
    }

    // ---------- planes ----------
    fn draw_planes(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8]) {
        let v = &self.view;
        for pi in 0..self.visplanes.len() {
            let pl = self.visplanes[pi];
            if pl.minx > pl.maxx {
                continue;
            }
            if pl.picnum == f.skyflatnum {
                let iscale = (v.pspriteiscale >> v.detailshift) as u32;
                let tex = f.skytexture;
                for x in pl.minx..=pl.maxx {
                    let yl = self.plane_top[pi][(x + 1) as usize] as i32;
                    let yh = self.plane_bottom[pi][(x + 1) as usize] as i32;
                    if yl <= yh && yl != 0xff {
                        let angle = (self.viewangle.wrapping_add(v.xtoviewangle[x as usize])) >> 22;
                        draw_wall_column(g, screen, v, x, yl, yh, 100 * FRACUNIT, iscale, tex, angle as i32, 0, v.detailshift);
                    }
                }
                continue;
            }
            let flatn = f.flattranslation.get(pl.picnum as usize).copied().unwrap_or(pl.picnum);
            let src = g.flats.get(flatn as usize).copied().unwrap_or(0) as usize;
            let planeheight = pl.height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((pl.lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
            let mut top = self.plane_top[pi];
            let bottom = self.plane_bottom[pi];
            top[(pl.maxx + 2) as usize] = 0xff;
            top[pl.minx as usize] = 0xff;
            let stop = pl.maxx + 1;
            let mut sp = SpanCtx { planeheight, light, src, basexscale: self.basexscale, baseyscale: self.baseyscale };
            for x in pl.minx..=stop {
                let mut t1 = top[x as usize] as i32;
                let mut b1 = bottom[x as usize] as i32;
                let mut t2 = top[(x + 1) as usize] as i32;
                let mut b2 = bottom[(x + 1) as usize] as i32;
                if t1 == 0xff {
                    t1 = 0xff;
                    b1 = 0;
                }
                if t2 == 0xff {
                    b2 = 0;
                }
                while t1 < t2 && t1 <= b1 {
                    map_plane(&mut sp, self, g, screen, t1, self.spanstart[t1 as usize], x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    map_plane(&mut sp, self, g, screen, b1, self.spanstart[b1 as usize], x - 1);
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
            let _ = &mut sp;
        }
    }

    // ---------- sprites ----------
    fn add_sprites(&mut self, f: &Frame, g: &Gfx, sec: usize) {
        if self.sector_seen[sec] == self.frame_no {
            return;
        }
        self.sector_seen[sec] = self.frame_no;
        let s = f.sectors[sec];
        let lightnum = ((s.lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        for ti in s.things_start..s.things_end {
            self.project_sprite(f, g, &f.things[ti as usize], lightnum);
        }
    }

    fn project_sprite(&mut self, _f: &Frame, g: &Gfx, t: &RThing, lightnum: usize) {
        let v = &self.view;
        let tr_x = t.x.wrapping_sub(self.viewx);
        let tr_y = t.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fixed_div(v.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gxt.wrapping_add(gyt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let Some(sprdef) = g.sprites.get(t.sprite as usize) else { crate::wad::fatal("R_ProjectSprite: invalid sprite number") };
        let fr = (t.frame & 0x7fff) as usize;
        let Some(sprframe) = sprdef.get(fr) else { crate::wad::fatal("R_ProjectSprite: invalid sprite frame") };
        let (lump, flip) = if sprframe.rotate {
            let ang = self.point_to_angle(t.x, t.y);
            let rot = (ang.wrapping_sub(t.angle).wrapping_add((ANG45 / 2).wrapping_mul(9))) >> 29;
            (sprframe.lump[rot as usize], sprframe.flip[rot as usize])
        } else {
            (sprframe.lump[0], sprframe.flip[0])
        };
        if lump < 0 {
            return;
        }
        let sl = &g.sprlumps[lump as usize];
        tx = tx.wrapping_sub(sl.leftoffset << FRACBITS);
        let x1 = (v.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > v.viewwidth {
            return;
        }
        tx = tx.wrapping_add(sl.width << FRACBITS);
        let x2 = ((v.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() >= MAXVISSPRITES {
            return;
        }
        let gzt = t.z.wrapping_add(sl.topoffset << FRACBITS);
        let iscale = fixed_div(FRACUNIT, xscale);
        let vx1 = if x1 < 0 { 0 } else { x1 };
        let vx2 = if x2 >= v.viewwidth { v.viewwidth - 1 } else { x2 };
        let (mut startfrac, xiscale) = if flip { ((sl.width << FRACBITS) - 1, iscale.wrapping_neg()) } else { (0, iscale) };
        if vx1 > x1 {
            startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
        }
        let colormap = if t.flags & crate::tables::MF_SHADOWED != 0 {
            -1
        } else if self.fixedcolormap != 0 {
            self.fixedcolormap
        } else if t.frame & 0x8000 != 0 {
            0
        } else {
            let index = ((xscale >> (12 - v.detailshift)) as i32).clamp(i32::MIN, 47);
            let index = if index < 0 { 47 } else { index };
            v.scalelight[lightnum][index as usize] as i32
        };
        self.vissprites.push(VisSprite {
            x1: vx1,
            x2: vx2,
            gx: t.x,
            gy: t.y,
            gz: t.z,
            gzt,
            startfrac,
            scale: xscale << v.detailshift,
            xiscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            patch: sl.data,
            colormap,
            translation: ((t.flags & MF_COLOR) >> 26) as usize,
            id: t.id,
        });
    }

    fn draw_masked(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8]) {
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for &i in order.iter() {
            let spr = self.vissprites[i];
            self.draw_sprite(f, g, screen, &spr);
        }
        for d in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[d];
            if ds.maskedtexturecol != i32::MIN {
                self.render_masked_seg_range(f, g, screen, d, ds.x1, ds.x2);
            }
        }
        self.draw_player_sprites(f, g, screen);
    }

    fn clip_val(&self, base: i32, x: i32) -> i16 {
        match base {
            SCREENH_CLIP => self.view.viewheight as i16,
            NEGONE_CLIP => -1,
            _ => self.openings[(base + x) as usize],
        }
    }

    fn draw_sprite(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8], spr: &VisSprite) {
        let mut clipbot = [-2i16; 320];
        let mut cliptop = [-2i16; 320];
        for d in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[d];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol == i32::MIN) {
                continue;
            }
            let r1 = if ds.x1 < spr.x1 { spr.x1 } else { ds.x1 };
            let r2 = if ds.x2 > spr.x2 { spr.x2 } else { ds.x2 };
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let seg = &f.geom.segs[ds.curline];
            if scale < spr.scale
                || (lowscale < spr.scale && point_on_seg_side(spr.gx, spr.gy, seg) == 0)
            {
                if ds.maskedtexturecol != i32::MIN {
                    self.render_masked_seg_range(f, g, screen, d, r1, r2);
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
                let xu = x as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[xu] == -2 {
                    clipbot[xu] = self.clip_val(ds.sprbottomclip, x);
                }
                if sil & SIL_TOP != 0 && cliptop[xu] == -2 {
                    cliptop[xu] = self.clip_val(ds.sprtopclip, x);
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xu = x as usize;
            if clipbot[xu] == -2 {
                clipbot[xu] = self.view.viewheight as i16;
            }
            if cliptop[xu] == -2 {
                cliptop[xu] = -1;
            }
        }
        self.draw_vis_sprite(g, screen, spr, &cliptop, &clipbot);
    }

    fn draw_vis_sprite(&self, g: &Gfx, screen: &mut [u8], vis: &VisSprite, ceilclip: &[i16; 320], floorclip: &[i16; 320]) {
        let v = &self.view;
        let iscale = (vis.xiscale.wrapping_abs() >> v.detailshift) as u32;
        let texturemid = vis.texturemid;
        let mut frac = vis.startfrac;
        let spryscale = vis.scale;
        let sprtopscreen = v.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
        let a = &g.arena;
        let pbase = vis.patch as usize;
        let pw = i16::from_le_bytes([a[pbase], a[pbase + 1]]) as i32;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= pw {
                crate::wad::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let co = pbase + 8 + 4 * texturecolumn as usize;
            let colofs = u32::from_le_bytes([a[co], a[co + 1], a[co + 2], a[co + 3]]) as usize;
            let col = pbase + colofs;
            self.draw_masked_column(
                g,
                screen,
                x,
                col,
                sprtopscreen,
                spryscale,
                texturemid,
                iscale,
                vis.colormap,
                vis.translation,
                ceilclip[x as usize] as i32,
                floorclip[x as usize] as i32,
                vis.id,
                false,
                usize::MAX,
            );
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(
        &self,
        g: &Gfx,
        screen: &mut [u8],
        x: i32,
        mut col: usize,
        sprtopscreen: Fixed,
        spryscale: Fixed,
        basetexturemid: Fixed,
        iscale: u32,
        cmap: i32,
        translation: usize,
        mceilingclip: i32,
        mfloorclip: i32,
        id: u32,
        _composite: bool,
        limit: usize,
    ) {
        let a = &g.arena;
        let v = &self.view;
        loop {
            if col >= limit || col + 1 >= a.len() {
                break;
            }
            let topdelta = a[col];
            if topdelta == 0xff {
                break;
            }
            let length = a[col + 1] as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= mfloorclip {
                yh = mfloorclip - 1;
            }
            if yl <= mceilingclip {
                yl = mceilingclip + 1;
            }
            if yl <= yh {
                let texturemid = basetexturemid.wrapping_sub((topdelta as i32) << FRACBITS);
                let src = col + 3;
                if cmap < 0 {
                    draw_fuzz_column(g, screen, v, x, yl, yh, id, self.gametic);
                } else if translation != 0 {
                    draw_column_raw(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, Some(translation), false);
                } else {
                    draw_column_raw(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, None, true);
                }
            }
            col += length as usize + 4;
        }
    }

    fn render_masked_seg_range(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8], d: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[d];
        let seg = &f.geom.segs[ds.curline];
        let front = f.sectors[seg.frontsector as usize];
        let back = f.sectors[seg.backsector.max(0) as usize];
        let side = f.sides[seg.sidedef as usize];
        let texnum = f.texturetranslation[side.midtexture as usize];
        let mut lightnum = (front.lightlevel >> 4) + self.extralight;
        if seg.v1.y == seg.v2.y {
            lightnum -= 1;
        } else if seg.v1.x == seg.v2.x {
            lightnum += 1;
        }
        let walllights = lightnum.clamp(0, 15) as usize;
        let rw_scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(rw_scalestep));
        let lineflags = f.geom.lines[seg.linedef as usize].flags;
        let tex = &g.textures[texnum as usize];
        let mut texturemid = if lineflags & ML_DONTPEGBOTTOM != 0 {
            let h = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            h.wrapping_add(tex.height << FRACBITS).wrapping_sub(self.viewz)
        } else {
            let h = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            h.wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        for x in x1..=x2 {
            let mi = (ds.maskedtexturecol + x) as usize;
            let mcol = self.openings[mi];
            if mcol != i16::MAX {
                let cmap = if self.fixedcolormap != 0 {
                    self.fixedcolormap
                } else {
                    self.view.scalelight[walllights][((spryscale as u32) >> 12).min(47) as usize] as i32
                };
                let sprtopscreen = self.view.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = 0xffffffffu32 / (spryscale as u32).max(1);
                let c = (mcol as i32 & tex.widthmask) as usize;
                let colstart = tex.cols[c] as usize;
                let (start, limit) = if tex.composite[c] {
                    if colstart == tex.comp_start as usize {
                        (usize::MAX, 0)
                    } else {
                        (colstart - 3, tex.comp_end as usize)
                    }
                } else {
                    (colstart - 3, usize::MAX)
                };
                if start != usize::MAX {
                    let ceil = self.clip_val(ds.sprtopclip, x) as i32;
                    let floor = self.clip_val(ds.sprbottomclip, x) as i32;
                    self.draw_masked_column(g, screen, x, start, sprtopscreen, spryscale, texturemid, iscale, cmap, 0, ceil, floor, 0, false, limit);
                }
                self.openings[mi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(rw_scalestep);
        }
    }

    fn draw_player_sprites(&mut self, f: &Frame, g: &Gfx, screen: &mut [u8]) {
        let lightnum = ((f.player_light >> 4) + self.extralight).clamp(0, 15) as usize;
        let ceil = [-1i16; 320];
        let floor = [self.view.viewheight as i16; 320];
        for i in 0..2 {
            let psp = f.psp[i];
            if !psp.on {
                continue;
            }
            let v = &self.view;
            let Some(sprdef) = g.sprites.get(psp.sprite as usize) else { crate::wad::fatal("R_ProjectSprite: invalid sprite number") };
            let Some(sprframe) = sprdef.get((psp.frame & 0x7fff) as usize) else { crate::wad::fatal("R_ProjectSprite: invalid sprite frame") };
            let lump = sprframe.lump[0];
            let flip = sprframe.flip[0];
            if lump < 0 {
                continue;
            }
            let sl = &g.sprlumps[lump as usize];
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(sl.leftoffset << FRACBITS);
            let x1 = (v.centerxfrac.wrapping_add(fixed_mul(tx, v.pspritescale))) >> FRACBITS;
            if x1 > v.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(sl.width << FRACBITS);
            let x2 = ((v.centerxfrac.wrapping_add(fixed_mul(tx, v.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let texturemid = (100 << FRACBITS) + FRACUNIT / 2 - (psp.sy.wrapping_sub(sl.topoffset << FRACBITS));
            let vx1 = if x1 < 0 { 0 } else { x1 };
            let vx2 = if x2 >= v.viewwidth { v.viewwidth - 1 } else { x2 };
            let (mut startfrac, xiscale) =
                if flip { ((sl.width << FRACBITS) - 1, v.pspriteiscale.wrapping_neg()) } else { (0, v.pspriteiscale) };
            if vx1 > x1 {
                startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
            }
            let colormap = if f.invis > 4 * 32 || f.invis & 8 != 0 {
                -1
            } else if self.fixedcolormap != 0 {
                self.fixedcolormap
            } else if psp.frame & 0x8000 != 0 {
                0
            } else {
                v.scalelight[lightnum][47] as i32
            };
            let vis = VisSprite {
                x1: vx1,
                x2: vx2,
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac,
                scale: v.pspritescale << v.detailshift,
                xiscale,
                texturemid,
                patch: sl.data,
                colormap,
                translation: 0,
                id: 0xffff_fff0 + i as u32,
            };
            self.draw_vis_sprite(g, screen, &vis, &ceil, &floor);
        }
    }
}

pub fn point_on_seg_side(x: Fixed, y: Fixed, seg: &Seg) -> usize {
    let node = Node { x: seg.v1.x, y: seg.v1.y, dx: seg.v2.x.wrapping_sub(seg.v1.x), dy: seg.v2.y.wrapping_sub(seg.v1.y), bbox: [[0; 4]; 2], children: [0; 2] };
    point_on_node_side(x, y, &node)
}

struct SpanCtx {
    planeheight: Fixed,
    light: usize,
    src: usize,
    basexscale: Fixed,
    baseyscale: Fixed,
}

fn map_plane(sp: &mut SpanCtx, r: &Renderer, g: &Gfx, screen: &mut [u8], y: i32, x1: i32, x2: i32) {
    let v = &r.view;
    let distance = fixed_mul(sp.planeheight, v.yslope[y as usize]);
    let xstep = fixed_mul(distance, sp.basexscale);
    let ystep = fixed_mul(distance, sp.baseyscale);
    let length = fixed_mul(distance, v.distscale[x1 as usize]);
    let angle = (r.viewangle.wrapping_add(v.xtoviewangle[x1 as usize])) >> ANGLETOFINESHIFT;
    let xfrac = r.viewx.wrapping_add(fixed_mul(finecosine(angle as usize), length));
    let yfrac = r.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle as usize), length));
    let cmap = if r.fixedcolormap != 0 {
        r.fixedcolormap
    } else {
        let index = ((distance as u32) >> 20).min(127) as usize;
        v.zlight[sp.light][index] as i32
    };
    let cm = colormap(g, cmap);
    let mut position = ((xfrac.wrapping_shl(10)) as u32 & 0xffff0000) | (((yfrac >> 6) as u32) & 0xffff);
    let step = ((xstep.wrapping_shl(10)) as u32 & 0xffff0000) | (((ystep >> 6) as u32) & 0xffff);
    let flat = &g.arena[sp.src..sp.src + 4096];
    let row = ((v.viewwindowy + y) as usize) * SCREENWIDTH;
    if v.detailshift == 0 {
        let base = row + v.viewwindowx as usize;
        let mut x = x1;
        #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512vbmi", target_feature = "avx512bw"))]
        {
            if x2 - x1 + 1 >= 16 && sp.src + 4096 + 4 <= g.arena.len() && base + x2 as usize + 1 <= screen.len() {
                let n16 = ((x2 - x1 + 1) / 16) as usize;
                unsafe { span16(&g.arena[sp.src..], cm.try_into().unwrap(), &mut screen[base + x1 as usize..], position, step, n16) };
                x += 16 * n16 as i32;
                position = position.wrapping_add(step.wrapping_mul(16 * n16 as u32));
            }
        }
        while x <= x2 {
            let spot = ((position >> 4) & 0x0fc0) | (position >> 26);
            screen[base + x as usize] = cm[flat[spot as usize] as usize];
            position = position.wrapping_add(step);
            x += 1;
        }
    } else {
        let base = row + v.viewwindowx as usize;
        for x in x1..=x2 {
            let spot = ((position >> 4) & 0x0fc0) | (position >> 26);
            let c = cm[flat[spot as usize] as usize];
            screen[base + 2 * x as usize] = c;
            screen[base + 2 * x as usize + 1] = c;
            position = position.wrapping_add(step);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_wall_column(g: &Gfx, screen: &mut [u8], v: &View, x: i32, yl: i32, yh: i32, texturemid: Fixed, iscale: u32, tex: i32, col: i32, cmap: i32, _d: i32) {
    if yh < yl {
        return;
    }
    let t = &g.textures[tex as usize];
    let c = (col & t.widthmask) as usize;
    let src = t.cols[c] as usize;
    draw_column_raw(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, None, true);
}

#[allow(clippy::too_many_arguments)]
#[inline]
fn draw_column_raw(g: &Gfx, screen: &mut [u8], v: &View, x: i32, yl: i32, yh: i32, texturemid: Fixed, iscale: u32, src: usize, cmap: i32, trans: Option<usize>, mask: bool) {
    if yh < yl {
        return;
    }
    if yl < 0 || yh >= v.viewheight {
        crate::wad::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
    }
    let double = v.detailshift != 0;
    match (mask, trans, double) {
        (true, None, false) => col_loop::<true, false, false>(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, 0),
        (true, None, true) => col_loop::<true, false, true>(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, 0),
        (false, None, false) => col_loop::<false, false, false>(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, 0),
        (false, None, true) => col_loop::<false, false, true>(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, 0),
        (true, Some(t), false) => col_loop::<true, true, false>(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, t),
        (true, Some(t), true) => col_loop::<true, true, true>(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, t),
        (false, Some(t), false) => col_loop::<false, true, false>(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, t),
        (false, Some(t), true) => col_loop::<false, true, true>(g, screen, v, x, yl, yh, texturemid, iscale, src, cmap, t),
    }
}

/// The column loop; the caller has checked yl..=yh against the view.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
fn col_loop<const MASK: bool, const TRANS: bool, const DOUBLE: bool>(
    g: &Gfx,
    screen: &mut [u8],
    v: &View,
    x: i32,
    yl: i32,
    yh: i32,
    texturemid: Fixed,
    iscale: u32,
    src: usize,
    cmap: i32,
    t: usize,
) {
    let cm: &[u8; 256] = g.colormaps[(cmap as usize) * 256..(cmap as usize) * 256 + 256].try_into().unwrap();
    let tr: &[u8; 256] = &g.translations[if TRANS { t } else { 0 }];
    let a = g.arena;
    let fracstep = iscale as i32;
    let mut frac = texturemid.wrapping_add((yl - v.centery).wrapping_mul(fracstep));
    let sx = (v.viewwindowx + (x << v.detailshift)) as usize;
    let mut dest = ((v.viewwindowy + yl) as usize) * SCREENWIDTH + sx;
    let n = (yh - yl + 1) as usize;
    // the destination range lies inside the view window (checked by the caller)
    assert!(dest + (n - 1) * SCREENWIDTH + (DOUBLE as usize) < screen.len());
    let sp = screen.as_mut_ptr();
    // source range check once for the whole column when possible
    let fast = if MASK {
        src + 128 <= a.len()
    } else {
        let f0 = frac as i64;
        let f1 = f0 + (n as i64 - 1) * fracstep as i64;
        f1 <= i32::MAX as i64 && f0 >= 0 && src + ((f1 >> FRACBITS) as usize) < a.len()
    };
    if fast {
        let ap = a.as_ptr();
        for _ in 0..n {
            let idx = if MASK { ((frac >> FRACBITS) & 127) as usize } else { (frac >> FRACBITS) as usize };
            let mut c = unsafe { *ap.add(src + idx) };
            if TRANS {
                c = tr[c as usize];
            }
            let c = cm[c as usize];
            unsafe {
                *sp.add(dest) = c;
                if DOUBLE {
                    *sp.add(dest + 1) = c;
                }
            }
            dest += SCREENWIDTH;
            frac = frac.wrapping_add(fracstep);
        }
    } else {
        for _ in 0..n {
            let idx = if MASK { ((frac >> FRACBITS) & 127) as usize } else { (frac >> FRACBITS) as isize as usize };
            let p = src.wrapping_add(idx);
            let mut c = if p < a.len() { a[p] } else { 0 };
            if TRANS {
                c = tr[c as usize];
            }
            let c = cm[c as usize];
            unsafe {
                *sp.add(dest) = c;
                if DOUBLE {
                    *sp.add(dest + 1) = c;
                }
            }
            dest += SCREENWIDTH;
            frac = frac.wrapping_add(fracstep);
        }
    }
}

#[inline]
fn fuzz_dir(gametic: i32, sx: usize, y: usize, id: u32) -> bool {
    let mut h = (gametic as u32).wrapping_mul(0x9E3779B1) ^ (sx as u32).wrapping_mul(0x85EBCA77) ^ (y as u32).wrapping_mul(0xC2B2AE3D) ^ id.wrapping_mul(0x27D4EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A2D39);
    h ^= h >> 15;
    h & 1 != 0
}

fn draw_fuzz_column(g: &Gfx, screen: &mut [u8], v: &View, x: i32, mut yl: i32, mut yh: i32, id: u32, gametic: i32) {
    if yl == 0 {
        yl = 1;
    }
    if yh == v.viewheight - 1 {
        yh = v.viewheight - 2;
    }
    if yh < yl {
        return;
    }
    let cm = colormap(g, 6);
    let cols = if v.detailshift != 0 { 2 } else { 1 };
    for k in 0..cols {
        let sx = (v.viewwindowx + (x << v.detailshift)) as usize + k;
        // read the column as it is before this strip
        let y0 = (v.viewwindowy + yl - 1) as usize;
        let y1 = (v.viewwindowy + yh + 1) as usize;
        let mut buf = [0u8; 202];
        for y in y0..=y1 {
            buf[y - y0] = screen[y * SCREENWIDTH + sx];
        }
        for y in (v.viewwindowy + yl) as usize..=(v.viewwindowy + yh) as usize {
            let below = fuzz_dir(gametic, sx & !(cols - 1), y, id);
            let srcy = if below { y + 1 } else { y - 1 };
            screen[y * SCREENWIDTH + sx] = cm[buf[srcy - y0] as usize];
        }
    }
}

/// 16 span pixels at a time: flat texels by gather, colormap by byte permutes.
/// `flat` must have 4 readable bytes past texel 4095; `out` at least 16 * n16 bytes.
#[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512vbmi", target_feature = "avx512bw"))]
#[inline]
unsafe fn span16(flat: &[u8], cm: &[u8; 256], out: &mut [u8], position: u32, step: u32, n16: usize) {
    use std::arch::x86_64::*;
    unsafe {
        let c0 = _mm512_loadu_si512(cm.as_ptr() as *const _);
        let c1 = _mm512_loadu_si512(cm.as_ptr().add(64) as *const _);
        let c2 = _mm512_loadu_si512(cm.as_ptr().add(128) as *const _);
        let c3 = _mm512_loadu_si512(cm.as_ptr().add(192) as *const _);
        let k = _mm512_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
        let mut pos = _mm512_add_epi32(_mm512_set1_epi32(position as i32), _mm512_mullo_epi32(k, _mm512_set1_epi32(step as i32)));
        let step16 = _mm512_set1_epi32(step.wrapping_mul(16) as i32);
        let m_fc0 = _mm512_set1_epi32(0x0fc0);
        let m_ff = _mm512_set1_epi32(0xff);
        let fp = flat.as_ptr();
        let op = out.as_mut_ptr();
        for i in 0..n16 {
            let spot = _mm512_or_si512(_mm512_and_si512(_mm512_srli_epi32::<4>(pos), m_fc0), _mm512_srli_epi32::<26>(pos));
            let texel = _mm512_and_si512(_mm512_i32gather_epi32::<1>(spot, fp as *const _), m_ff);
            let idx = _mm512_castsi128_si512(_mm512_cvtepi32_epi8(texel));
            let lo = _mm512_permutex2var_epi8(c0, idx, c1);
            let hi = _mm512_permutex2var_epi8(c2, idx, c3);
            let px = _mm512_mask_blend_epi8(_mm512_movepi8_mask(idx), lo, hi);
            _mm_storeu_si128(op.add(i * 16) as *mut __m128i, _mm512_castsi512_si128(px));
            pos = _mm512_add_epi32(pos, step16);
        }
    }
}
