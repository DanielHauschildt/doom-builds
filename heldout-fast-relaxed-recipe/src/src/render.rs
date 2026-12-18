// The 3D picture (chapter 09), drawn from a snapshot of the game.
use crate::assets::{rd16, rd32, Assets};
use crate::defs::*;
use crate::fixed::*;
use crate::wad::Wad;
use std::sync::Arc;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;

// ---------------- the level, unchanged while it is played ----------------

#[derive(Clone, Copy)]
pub struct RSeg {
    pub v1: Vertex,
    pub v2: Vertex,
    pub offset: Fixed,
    pub angle: Angle,
    pub sidedef: usize,
    pub linedef: usize,
    pub frontsector: usize,
    pub backsector: Option<usize>,
}

pub struct Level {
    pub segs: Vec<RSeg>,
    pub subsectors: Vec<Subsector>,
    pub nodes: Vec<Node>,
    pub line_flags: Vec<i32>,
    pub numlines: usize,
    /// for each side: index into Frame3D::scroll if its texture scrolls (special 48), else u32::MAX
    pub side_scroll: Vec<u32>,
    pub scroll_sides: Vec<u32>,
}

// ---------------- what changes from tic to tic ----------------

#[derive(Clone, Copy, Default, PartialEq)]
pub struct RSector {
    pub floorheight: Fixed,
    pub ceilingheight: Fixed,
    pub floorpic: i32,
    pub ceilingpic: i32,
    pub lightlevel: i32,
}

pub const CHUNK: usize = 64;

/// A table shared between snapshots in chunks; only changed chunks are copied.
#[derive(Clone, Default)]
pub struct Chunked<T: Copy + Default> {
    pub chunks: Vec<Arc<[T; CHUNK]>>,
    pub len: usize,
}

impl<T: Copy + Default + PartialEq> Chunked<T> {
    #[inline(always)]
    pub fn get(&self, i: usize) -> &T {
        &self.chunks[i / CHUNK][i % CHUNK]
    }
    /// A table equal to `src`, sharing chunks of `old` where they are equal.
    pub fn update(old: &Arc<Chunked<T>>, n: usize, src: impl Fn(usize) -> T) -> Arc<Chunked<T>> {
        let nch = n.div_ceil(CHUNK);
        let mut changed = old.len != n;
        let mut chunks = Vec::with_capacity(nch);
        for ci in 0..nch {
            let mut a = [T::default(); CHUNK];
            for k in 0..CHUNK.min(n - ci * CHUNK) {
                a[k] = src(ci * CHUNK + k);
            }
            match old.chunks.get(ci) {
                Some(o) if !changed && **o == a => chunks.push(o.clone()),
                Some(o) if **o == a => chunks.push(o.clone()),
                _ => {
                    changed = true;
                    chunks.push(Arc::new(a));
                }
            }
        }
        if !changed {
            return old.clone();
        }
        Arc::new(Chunked { chunks, len: n })
    }
    /// Copy only the chunks holding the listed entries.
    pub fn patch(old: &Arc<Chunked<T>>, dirty: &[u32], src: impl Fn(usize) -> T) -> Arc<Chunked<T>> {
        if dirty.is_empty() {
            return old.clone();
        }
        let mut new = Chunked { chunks: old.chunks.clone(), len: old.len };
        let mut done: Vec<usize> = Vec::new();
        for &d in dirty {
            let ci = d as usize / CHUNK;
            if done.contains(&ci) {
                continue;
            }
            done.push(ci);
            let mut a = [T::default(); CHUNK];
            for k in 0..CHUNK.min(old.len - ci * CHUNK) {
                a[k] = src(ci * CHUNK + k);
            }
            new.chunks[ci] = Arc::new(a);
        }
        Arc::new(new)
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub struct RSide {
    pub textureoffset: Fixed,
    pub rowoffset: Fixed,
    pub toptexture: i32,
    pub bottomtexture: i32,
    pub midtexture: i32,
}

#[derive(Clone, Copy, Default)]
pub struct RThing {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    pub sprite: i32,
    pub frame: i32,
    pub flags: u32,
    pub id: u32,
}

#[derive(Clone, Copy, Default)]
pub struct RPsp {
    pub state_sprite: i32, // -1 = empty
    pub frame: i32,
    pub sx: Fixed,
    pub sy: Fixed,
}

#[derive(Clone, Default)]
pub struct ViewInfo {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    pub extralight: i32,
    pub fixedcolormap: i32,
    pub invis: i32,
    pub player_sector_light: i32,
    pub psp: [RPsp; 2],
}

#[derive(Clone, Default)]
pub struct Frame3D {
    pub sectors: Arc<Chunked<RSector>>,
    /// objects of each sector, in list order: sector i has things[sector_things[i]..sector_things[i+1]]
    pub sector_things: Vec<u32>,
    pub things: Vec<RThing>,
    pub sides: Arc<Chunked<RSide>>,
    /// x offsets of the scrolling sides (Level::side_scroll)
    pub scroll: Vec<Fixed>,
    pub texturetranslation: Arc<Vec<i32>>,
    pub flattranslation: Arc<Vec<i32>>,
    pub view: ViewInfo,
    pub skytexture: i32,
    pub skyflatnum: i32,
    pub gametic: i32,
}

// ---------------- renderer ----------------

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
    // offsets into openings; -1 = none, -2 = screenheightarray, -3 = negonearray
    sprtopclip: i64,
    sprbottomclip: i64,
    maskedtexturecol: i64,
}

#[derive(Clone)]
struct VisPlane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    top: [u8; SCREENWIDTH + 2],
    bottom: [u8; SCREENWIDTH + 2],
}

#[derive(Clone, Copy, Default)]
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
    patch: usize,
    colormap: i32, // -1 shadow, else light table
    mobjflags: u32,
    id: u32,
}

pub struct Renderer {
    pub wad: &'static Wad,
    pub assets: &'static Assets,
    // view size
    pub setblocks: i32,
    pub detailshift: i32,
    pub viewwidth: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    distscale: Vec<Fixed>,
    yslope: Vec<Fixed>,
    scalelight: Vec<[i32; 48]>,
    zlight: Vec<[i32; 128]>,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    screenheightarray: Vec<i16>,
    negonearray: Vec<i16>,
    translation: Vec<u8>,
    // per frame
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: i32, // -1 none
    solidsegs: Vec<ClipRange>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    lastopening: usize,
    visplanes: Vec<VisPlane>,
    floorclip: Vec<i16>,
    ceilingclip: Vec<i16>,
    spanstart: Vec<i32>,
    vissprites: Vec<VisSprite>,
    sector_seen: Vec<u32>,
    frame_no: u32,
    pub seen_lines: Vec<u32>,
    // current seg drawing
    floorplane: i32,
    ceilingplane: i32,
    frontsector: usize,
    backsector: Option<usize>,
    curline: usize,
    // fuzz
    pub fuzz_seed: u32,
    /// shadow pixels drawn: (objects, weapon), for -renderstats
    pub stats: std::cell::Cell<(u64, u64)>,
    /// shadow pixels that took the row below
    pub below: std::cell::Cell<u64>,
}

#[derive(Clone, Copy)]
struct SegCtx {
    rw_x: i32,
    rw_stopx: i32,
    rw_scale: Fixed,
    rw_scalestep: Fixed,
    rw_distance: Fixed,
    rw_offset: Fixed,
    rw_centerangle: Angle,
    rw_normalangle: Angle,
    walllights: i32, // lightnum, or -1 fixed
    segtextured: bool,
    markfloor: bool,
    markceiling: bool,
    maskedtexture: bool,
    toptexture: i32,
    bottomtexture: i32,
    midtexture: i32,
    rw_toptexturemid: Fixed,
    rw_bottomtexturemid: Fixed,
    rw_midtexturemid: Fixed,
    pixhigh: Fixed,
    pixlow: Fixed,
    pixhighstep: Fixed,
    pixlowstep: Fixed,
    topfrac: Fixed,
    topstep: Fixed,
    bottomfrac: Fixed,
    bottomstep: Fixed,
    maskedcol: i64,
}

#[inline]
fn r_point_on_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    crate::map::point_on_node_side(x, y, node)
}

impl Renderer {
    pub fn new(wad: &'static Wad, assets: &'static Assets) -> Renderer {
        let mut translation = vec![0u8; 768];
        for i in 0..256 {
            if (0x70..=0x7f).contains(&i) {
                translation[i] = (0x60 + (i & 0xf)) as u8;
                translation[i + 256] = (0x40 + (i & 0xf)) as u8;
                translation[i + 512] = (0x20 + (i & 0xf)) as u8;
            } else {
                translation[i] = i as u8;
                translation[i + 256] = i as u8;
                translation[i + 512] = i as u8;
            }
        }
        let mut r = Renderer {
            wad,
            assets,
            setblocks: 9,
            detailshift: 0,
            viewwidth: 0,
            scaledviewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            viewangletox: vec![0; 4096],
            xtoviewangle: vec![0; SCREENWIDTH + 1],
            clipangle: 0,
            distscale: vec![0; SCREENWIDTH],
            yslope: vec![0; SCREENHEIGHT],
            scalelight: vec![[0; 48]; 16],
            zlight: vec![[0; 128]; 16],
            pspritescale: 0,
            pspriteiscale: 0,
            screenheightarray: vec![0; SCREENWIDTH],
            negonearray: vec![-1; SCREENWIDTH],
            translation,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: -1,
            solidsegs: vec![ClipRange::default(); 1024],
            newend: 0,
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            openings: vec![0; MAXOPENINGS + SCREENWIDTH * 4],
            lastopening: 0,
            visplanes: Vec::with_capacity(MAXVISPLANES),
            floorclip: vec![0; SCREENWIDTH],
            ceilingclip: vec![0; SCREENWIDTH],
            spanstart: vec![0; SCREENHEIGHT],
            vissprites: Vec::with_capacity(MAXVISSPRITES),
            sector_seen: Vec::new(),
            frame_no: 0,
            seen_lines: Vec::new(),
            floorplane: -1,
            ceilingplane: -1,
            frontsector: 0,
            backsector: None,
            curline: 0,
            fuzz_seed: 0,
            stats: std::cell::Cell::new((0, 0)),
            below: std::cell::Cell::new(0),
        };
        r.set_view_size(9, 0);
        r
    }

    /// Chapter 09 §2, §3.1, §4.
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setblocks = blocks;
        self.detailshift = detail;
        if blocks == 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.viewwidth = self.scaledviewwidth >> detail;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (168 - self.viewheight) >> 1 };
        // texture mapping
        let focallength = fixed_div(self.centerxfrac, finetangent(3072));
        for i in 0..4096 {
            let tan = finetangent(i);
            let t = if tan > FRACUNIT * 2 {
                0
            } else if tan < -FRACUNIT * 2 {
                self.viewwidth
            } else {
                let t = fixed_mul(tan, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(0, self.viewwidth)
            };
            self.viewangletox[i] = t;
        }
        for x in 0..=self.viewwidth {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << 19).wrapping_sub(ANG90);
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * self.viewwidth / 320;
        self.pspriteiscale = FRACUNIT * 320 / self.viewwidth;
        for i in 0..self.viewwidth as usize {
            self.screenheightarray[i] = self.viewheight as i16;
        }
        for i in 0..self.viewheight {
            let dy = ((i - self.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            let dy = dy.abs();
            self.yslope[i as usize] = fixed_div((self.viewwidth << self.detailshift) / 2 * FRACUNIT, dy);
        }
        for i in 0..self.viewwidth as usize {
            let cosadj = finecosine(fine(self.xtoviewangle[i])).abs();
            self.distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        let v = self.viewwidth << self.detailshift;
        for i in 0..16 {
            let startmap = (15 - i as i32) * 4;
            for j in 0..48 {
                let level = startmap - (j * 320 / v) / 2;
                self.scalelight[i][j as usize] = level.clamp(0, 31);
            }
            for j in 0..128 {
                let level = startmap - (160 / (j + 1)) / 2;
                self.zlight[i][j as usize] = level.clamp(0, 31);
            }
        }
    }

    #[inline]
    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let angle = if dx != 0 {
            (tantoangle((fixed_div(dy, dx) >> 5) as usize & 0x7ff).wrapping_add(ANG90)) >> 19
        } else {
            (tantoangle(0).wrapping_add(ANG90)) >> 19
        };
        fixed_div(dx, finesine(angle as usize))
    }

    // ---------------- the frame ----------------

    pub fn render_view(&mut self, level: &Level, f: &Frame3D, fb: &mut [u8]) {
        let v = &f.view;
        self.viewx = v.x;
        self.viewy = v.y;
        self.viewz = v.z;
        self.viewangle = v.angle;
        self.extralight = v.extralight;
        self.viewsin = finesine(fine(v.angle));
        self.viewcos = finecosine(fine(v.angle));
        self.fixedcolormap = if v.fixedcolormap != 0 { v.fixedcolormap } else { -1 };
        self.fuzz_seed = (f.gametic as u32).wrapping_mul(0x9E37_79B9);
        self.frame_no = self.frame_no.wrapping_add(1);
        if self.sector_seen.len() < f.sectors.len {
            self.sector_seen.resize(f.sectors.len, 0);
        }
        self.seen_lines.clear();
        // clear clip segs
        self.solidsegs[0] = ClipRange { first: -0x7fff_ffff, last: -1 };
        self.solidsegs[1] = ClipRange { first: self.viewwidth, last: 0x7fff_ffff };
        self.newend = 2;
        self.drawsegs.clear();
        // clear planes
        for i in 0..self.viewwidth as usize {
            self.floorclip[i] = self.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.visplanes.clear();
        self.lastopening = 0;
        self.vissprites.clear();
        let mut vis = VisCtx { fb };
        let p0 = crate::prof::Scope::new(19);
        if level.nodes.is_empty() {
            self.subsector(level, f, 0, &mut vis);
        } else {
            self.render_bsp_node(level, f, level.nodes.len() as i32 - 1, &mut vis);
        }
        drop(p0);
        if self.lastopening > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        let p1 = crate::prof::Scope::new(20);
        self.draw_planes(f, &mut vis);
        drop(p1);
        let _p2 = crate::prof::Scope::new(21);
        self.draw_masked(level, f, &mut vis);
    }

    fn render_bsp_node(&mut self, level: &Level, f: &Frame3D, bspnum: i32, vis: &mut VisCtx) {
        let mut bspnum = bspnum;
        // iterate on the near side, recurse on the far side
        loop {
            if bspnum & 0x8000 != 0 {
                let n = if bspnum == -1 { 0 } else { (bspnum & 0x7fff) as usize };
                self.subsector(level, f, n, vis);
                return;
            }
            let node = &level.nodes[bspnum as usize];
            let side = r_point_on_side(self.viewx, self.viewy, node);
            self.render_bsp_node(level, f, node.children[side] as i32, vis);
            if !self.check_bbox(&node.bbox[side ^ 1]) {
                return;
            }
            bspnum = node.children[side ^ 1] as i32;
        }
    }

    fn check_bbox(&self, bspcoord: &[Fixed; 4]) -> bool {
        const CHECKCOORD: [[usize; 4]; 12] = [
            [3, 0, 2, 1],
            [3, 0, 2, 0],
            [3, 1, 2, 0],
            [0; 4],
            [2, 0, 2, 1],
            [0, 0, 0, 0],
            [3, 1, 3, 0],
            [0; 4],
            [2, 0, 3, 1],
            [2, 1, 3, 1],
            [2, 1, 3, 0],
            [0; 4],
        ];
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
        let c = CHECKCOORD[boxpos];
        let x1 = bspcoord[c[0]];
        let y1 = bspcoord[c[1]];
        let x2 = bspcoord[c[2]];
        let y2 = bspcoord[c[3]];
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let ca = self.clipangle;
        let mut tspan = angle1.wrapping_add(ca);
        if tspan > 2u32.wrapping_mul(ca) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(ca));
            if tspan >= span {
                return false;
            }
            angle1 = ca;
        }
        tspan = ca.wrapping_sub(angle2);
        if tspan > 2u32.wrapping_mul(ca) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(ca));
            if tspan >= span {
                return false;
            }
            angle2 = ca.wrapping_neg();
        }
        let sx1 = self.viewangletox[fine(angle1.wrapping_add(ANG90))];
        let mut sx2 = self.viewangletox[fine(angle2.wrapping_add(ANG90))];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut s = 0;
        while self.solidsegs[s].last < sx2 {
            s += 1;
        }
        if sx1 >= self.solidsegs[s].first && sx2 <= self.solidsegs[s].last {
            return false;
        }
        true
    }

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32, skyflat: i32) -> i32 {
        if picnum == skyflat {
            height = 0;
            lightlevel = 0;
        }
        for (i, p) in self.visplanes.iter().enumerate() {
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i as i32;
            }
        }
        if self.visplanes.len() == MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        self.visplanes.push(VisPlane {
            height,
            picnum,
            lightlevel,
            minx: SCREENWIDTH as i32,
            maxx: -1,
            top: [0xff; SCREENWIDTH + 2],
            bottom: [0; SCREENWIDTH + 2],
        });
        (self.visplanes.len() - 1) as i32
    }

    fn check_plane(&mut self, pli: i32, start: i32, stop: i32) -> i32 {
        let pl = &mut self.visplanes[pli as usize];
        let (intrl, unionl) = if start < pl.minx { (pl.minx, start) } else { (start, pl.minx) };
        let (intrh, unionh) = if stop > pl.maxx { (pl.maxx, stop) } else { (stop, pl.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if pl.top[(x + 1) as usize] != 0xff {
                break;
            }
            x += 1;
        }
        if x > intrh {
            pl.minx = unionl;
            pl.maxx = unionh;
            return pli;
        }
        let (h, p, l) = (pl.height, pl.picnum, pl.lightlevel);
        if self.visplanes.len() == MAXVISPLANES {
            crate::fatal("R_CheckPlane: no more visplanes");
        }
        self.visplanes.push(VisPlane {
            height: h,
            picnum: p,
            lightlevel: l,
            minx: start,
            maxx: stop,
            top: [0xff; SCREENWIDTH + 2],
            bottom: [0; SCREENWIDTH + 2],
        });
        (self.visplanes.len() - 1) as i32
    }

    fn subsector(&mut self, level: &Level, f: &Frame3D, num: usize, vis: &mut VisCtx) {
        if num >= level.subsectors.len() {
            crate::fatal(&format!("R_Subsector: ss {} with numss = {}", num, level.subsectors.len()));
        }
        let sub = level.subsectors[num];
        self.frontsector = sub.sector;
        let fs = *f.sectors.get(sub.sector);
        self.floorplane = if fs.floorheight < self.viewz {
            self.find_plane(fs.floorheight, fs.floorpic, fs.lightlevel, f.skyflatnum)
        } else {
            -1
        };
        self.ceilingplane = if fs.ceilingheight > self.viewz || fs.ceilingpic == f.skyflatnum {
            self.find_plane(fs.ceilingheight, fs.ceilingpic, fs.lightlevel, f.skyflatnum)
        } else {
            -1
        };
        self.add_sprites(f, sub.sector);
        for i in 0..sub.numlines {
            self.add_line(level, f, sub.firstline + i, vis);
        }
        if self.newend > 32 {
            crate::fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, level: &Level, f: &Frame3D, segi: usize, vis: &mut VisCtx) {
        self.curline = segi;
        let seg = &level.segs[segi];
        let angle1 = self.point_to_angle(seg.v1.x, seg.v1.y);
        let angle2 = self.point_to_angle(seg.v2.x, seg.v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        let rw_angle1 = angle1;
        let mut a1 = angle1.wrapping_sub(self.viewangle);
        let mut a2 = angle2.wrapping_sub(self.viewangle);
        let ca = self.clipangle;
        let mut tspan = a1.wrapping_add(ca);
        if tspan > 2u32.wrapping_mul(ca) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(ca));
            if tspan >= span {
                return;
            }
            a1 = ca;
        }
        tspan = ca.wrapping_sub(a2);
        if tspan > 2u32.wrapping_mul(ca) {
            tspan = tspan.wrapping_sub(2u32.wrapping_mul(ca));
            if tspan >= span {
                return;
            }
            a2 = ca.wrapping_neg();
        }
        let x1 = self.viewangletox[fine(a1.wrapping_add(ANG90))];
        let x2 = self.viewangletox[fine(a2.wrapping_add(ANG90))];
        if x1 == x2 {
            return;
        }
        self.backsector = seg.backsector;
        let front = *f.sectors.get(self.frontsector);
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = *f.sectors.get(b);
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else if back.ceilingpic == front.ceilingpic
                    && back.floorpic == front.floorpic
                    && back.lightlevel == front.lightlevel
                    && f.sides.get(seg.sidedef).midtexture == 0
                {
                    return;
                } else {
                    false
                }
            }
        };
        if solid {
            self.clip_solid_wall_segment(level, f, x1, x2 - 1, rw_angle1, vis);
        } else {
            self.clip_pass_wall_segment(level, f, x1, x2 - 1, rw_angle1, vis);
        }
    }

    fn clip_solid_wall_segment(&mut self, level: &Level, f: &Frame3D, first: i32, last: i32, a1: Angle, vis: &mut VisCtx) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(level, f, first, last, a1, vis);
                let mut next = self.newend;
                self.newend += 1;
                if self.newend >= self.solidsegs.len() {
                    self.solidsegs.resize(self.newend + 16, ClipRange::default());
                }
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = ClipRange { first, last };
                return;
            }
            let sf = self.solidsegs[start].first;
            self.store_wall_range(level, f, first, sf - 1, a1, vis);
            self.solidsegs[start].first = first;
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].first - 1 {
            let (a, b) = (self.solidsegs[next].last + 1, self.solidsegs[next + 1].first - 1);
            self.store_wall_range(level, f, a, b, a1, vis);
            next += 1;
            if last <= self.solidsegs[next].last {
                self.solidsegs[start].last = self.solidsegs[next].last;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].last + 1;
            self.store_wall_range(level, f, a, last, a1, vis);
            self.solidsegs[start].last = last;
        }
        // crunch
        if next == start {
            return;
        }
        let mut s = start;
        loop {
            let cond = next != self.newend;
            next += 1;
            if !cond {
                break;
            }
            s += 1;
            if next >= self.solidsegs.len() {
                self.solidsegs.resize(next + 16, ClipRange::default());
            }
            self.solidsegs[s] = self.solidsegs[next];
        }
        self.newend = s + 1;
    }

    fn clip_pass_wall_segment(&mut self, level: &Level, f: &Frame3D, first: i32, last: i32, a1: Angle, vis: &mut VisCtx) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(level, f, first, last, a1, vis);
                return;
            }
            let sf = self.solidsegs[start].first;
            self.store_wall_range(level, f, first, sf - 1, a1, vis);
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        while last >= self.solidsegs[start + 1].first - 1 {
            let (a, b) = (self.solidsegs[start].last + 1, self.solidsegs[start + 1].first - 1);
            self.store_wall_range(level, f, a, b, a1, vis);
            start += 1;
            if last <= self.solidsegs[start].last {
                return;
            }
        }
        let a = self.solidsegs[start].last + 1;
        self.store_wall_range(level, f, a, last, a1, vis);
    }

    fn scale_from_global_angle(&self, visangle: Angle, rw_normalangle: Angle, rw_distance: Fixed) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(rw_normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fixed_mul(self.projection, sineb).wrapping_shl(self.detailshift as u32);
        let den = fixed_mul(rw_distance, sinea);
        if den > (num >> 16) {
            let scale = fixed_div(num, den);
            scale.clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    #[inline]
    fn texture_height(&self, t: i32) -> Fixed {
        let tex = &self.assets.textures;
        if t >= 0 && (t as usize) < tex.len() { tex[t as usize].height << FRACBITS } else { 0 }
    }

    fn store_wall_range(&mut self, level: &Level, f: &Frame3D, start: i32, stop: i32, rw_angle1: Angle, vis: &mut VisCtx) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        if start >= self.viewwidth || start > stop {
            crate::fatal(&format!("Bad R_RenderWallRange: {} to {}", start, stop));
        }
        if self.lastopening + SCREENWIDTH * 3 > self.openings.len() {
            let n = self.openings.len() * 2;
            self.openings.resize(n, 0);
        }
        let seg = level.segs[self.curline];
        let mut side = *f.sides.get(seg.sidedef);
        let sc = level.side_scroll[seg.sidedef];
        if sc != u32::MAX {
            side.textureoffset = f.scroll[sc as usize];
        }
        let lflags = level.line_flags[seg.linedef];
        self.seen_lines.push(seg.linedef as u32);
        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(seg.v1.x, seg.v1.y);
        let sineval = finesine(fine(distangle));
        let rw_distance = fixed_mul(hyp, sineval);
        let rw_stopx = stop + 1;
        let scale1 = self.scale_from_global_angle(
            self.viewangle.wrapping_add(self.xtoviewangle[start as usize]),
            rw_normalangle,
            rw_distance,
        );
        let (scale2, scalestep) = if stop > start {
            let s2 = self.scale_from_global_angle(
                self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]),
                rw_normalangle,
                rw_distance,
            );
            (s2, s2.wrapping_sub(scale1) / (stop - start))
        } else {
            (scale1, 0)
        };
        let mut ds = DrawSeg {
            curline: self.curline,
            x1: start,
            x2: stop,
            scale1,
            scale2,
            scalestep,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: -1,
            sprbottomclip: -1,
            maskedtexturecol: -1,
        };
        let front = *f.sectors.get(self.frontsector);
        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let mut c = SegCtx {
            rw_x: start,
            rw_stopx,
            rw_scale: scale1,
            rw_scalestep: scalestep,
            rw_distance,
            rw_offset: 0,
            rw_centerangle: 0,
            rw_normalangle,
            walllights: 0,
            segtextured: false,
            markfloor: false,
            markceiling: false,
            maskedtexture: false,
            toptexture: 0,
            bottomtexture: 0,
            midtexture: 0,
            rw_toptexturemid: 0,
            rw_bottomtexturemid: 0,
            rw_midtexturemid: 0,
            pixhigh: 0,
            pixlow: 0,
            pixhighstep: 0,
            pixlowstep: 0,
            topfrac: 0,
            topstep: 0,
            bottomfrac: 0,
            bottomstep: 0,
            maskedcol: -1,
        };
        let tt = &f.texturetranslation;
        let trans = |t: i32| -> i32 { if t >= 0 && (t as usize) < tt.len() { tt[t as usize] } else { t } };
        let mut worldhigh = 0;
        let mut worldlow = 0;
        match self.backsector {
            None => {
                c.midtexture = trans(side.midtexture);
                c.markfloor = true;
                c.markceiling = true;
                if lflags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(self.texture_height(side.midtexture));
                    c.rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    c.rw_midtexturemid = worldtop;
                }
                c.rw_midtexturemid = c.rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = -2;
                ds.sprbottomclip = -3;
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(b) => {
                let back = *f.sectors.get(b);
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
                    ds.sprbottomclip = -3;
                    ds.bsilheight = i32::MAX;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floorheight >= front.ceilingheight {
                    ds.sprtopclip = -2;
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == f.skyflatnum && back.ceilingpic == f.skyflatnum {
                    worldtop = worldhigh;
                }
                c.markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                c.markceiling =
                    worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    c.markceiling = true;
                    c.markfloor = true;
                }
                if worldhigh < worldtop {
                    c.toptexture = trans(side.toptexture);
                    if lflags & ML_DONTPEGTOP != 0 {
                        c.rw_toptexturemid = worldtop;
                    } else {
                        let vtop = back.ceilingheight.wrapping_add(self.texture_height(side.toptexture));
                        c.rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if worldlow > worldbottom {
                    c.bottomtexture = trans(side.bottomtexture);
                    if lflags & ML_DONTPEGBOTTOM != 0 {
                        c.rw_bottomtexturemid = worldtop;
                    } else {
                        c.rw_bottomtexturemid = worldlow;
                    }
                }
                c.rw_toptexturemid = c.rw_toptexturemid.wrapping_add(side.rowoffset);
                c.rw_bottomtexturemid = c.rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    c.maskedtexture = true;
                    c.maskedcol = self.lastopening as i64 - start as i64;
                    ds.maskedtexturecol = c.maskedcol;
                    self.lastopening += (rw_stopx - start) as usize;
                }
            }
        }
        c.segtextured = c.midtexture != 0 || c.toptexture != 0 || c.bottomtexture != 0 || c.maskedtexture;
        if c.segtextured {
            let mut offsetangle = rw_normalangle.wrapping_sub(rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine(fine(offsetangle));
            c.rw_offset = fixed_mul(hyp, sineval);
            if rw_normalangle.wrapping_sub(rw_angle1) < ANG180 {
                c.rw_offset = c.rw_offset.wrapping_neg();
            }
            c.rw_offset = c.rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            c.rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            if self.fixedcolormap < 0 {
                let mut lightnum = (front.lightlevel >> 4) + self.extralight;
                if seg.v1.y == seg.v2.y {
                    lightnum -= 1;
                } else if seg.v1.x == seg.v2.x {
                    lightnum += 1;
                }
                c.walllights = lightnum.clamp(0, 15);
            } else {
                c.walllights = -1;
            }
        }
        if front.floorheight >= self.viewz {
            c.markfloor = false;
        }
        if front.ceilingheight <= self.viewz && front.ceilingpic != f.skyflatnum {
            c.markceiling = false;
        }
        worldtop >>= 4;
        worldbottom >>= 4;
        c.topstep = fixed_mul(scalestep, worldtop).wrapping_neg();
        c.topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, scale1));
        c.bottomstep = fixed_mul(scalestep, worldbottom).wrapping_neg();
        c.bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, scale1));
        if self.backsector.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                c.pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, scale1));
                c.pixhighstep = fixed_mul(scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                c.pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, scale1));
                c.pixlowstep = fixed_mul(scalestep, worldlow).wrapping_neg();
            }
        }
        if c.markceiling {
            if self.ceilingplane < 0 {
                // no plane prepared (can happen only in broken maps)
                c.markceiling = false;
            } else {
                self.ceilingplane = self.check_plane(self.ceilingplane, start, rw_stopx - 1);
            }
        }
        if c.markfloor {
            if self.floorplane < 0 {
                c.markfloor = false;
            } else {
                self.floorplane = self.check_plane(self.floorplane, start, rw_stopx - 1);
            }
        }
        self.render_seg_loop(f, &mut c, vis);
        if ((ds.silhouette & SIL_TOP) != 0 || c.maskedtexture) && ds.sprtopclip == -1 {
            let n = (rw_stopx - start) as usize;
            let lo = self.lastopening;
            self.openings[lo..lo + n].copy_from_slice(&self.ceilingclip[start as usize..start as usize + n]);
            ds.sprtopclip = lo as i64 - start as i64;
            self.lastopening += n;
        }
        if ((ds.silhouette & SIL_BOTTOM) != 0 || c.maskedtexture) && ds.sprbottomclip == -1 {
            let n = (rw_stopx - start) as usize;
            let lo = self.lastopening;
            self.openings[lo..lo + n].copy_from_slice(&self.floorclip[start as usize..start as usize + n]);
            ds.sprbottomclip = lo as i64 - start as i64;
            self.lastopening += n;
        }
        if c.maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if c.maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
    }

    /// The bytes of a wall column (chapter 09 §7): source slice and start offset.
    #[inline]
    fn get_column(&self, tex: i32, col: i32) -> (&'static [u8], usize) {
        let t = &self.assets.textures[tex as usize];
        let td = self.assets.tex_data(self.wad, tex as usize);
        (td.col_src[(col & t.widthmask) as usize], 0)
    }

    fn tex_cols(&self, tex: i32) -> (&'static [&'static [u8]], i32) {
        if tex == 0 {
            return (&[], 0);
        }
        let t = &self.assets.textures[tex as usize];
        (&self.assets.tex_data(self.wad, tex as usize).col_src, t.widthmask)
    }

    fn render_seg_loop(&mut self, f: &Frame3D, c: &mut SegCtx, vis: &mut VisCtx) {
        let colormaps = self.assets.colormaps;
        let (midc, midm) = self.tex_cols(c.midtexture);
        let (topc, topm) = self.tex_cols(c.toptexture);
        let (botc, botm) = self.tex_cols(c.bottomtexture);
        let mut texturecolumn = 0;
        let mut cmap = 0usize;
        let mut iscale = 0u32;
        while c.rw_x < c.rw_stopx {
            let x = c.rw_x as usize;
            let mut yl = (c.topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < self.ceilingclip[x] as i32 + 1 {
                yl = self.ceilingclip[x] as i32 + 1;
            }
            if c.markceiling {
                let top = self.ceilingclip[x] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[x] as i32 {
                    bottom = self.floorclip[x] as i32 - 1;
                }
                if top <= bottom {
                    let p = &mut self.visplanes[self.ceilingplane as usize];
                    p.top[x + 1] = top as u8;
                    p.bottom[x + 1] = bottom as u8;
                }
            }
            let mut yh = c.bottomfrac >> HEIGHTBITS;
            if yh >= self.floorclip[x] as i32 {
                yh = self.floorclip[x] as i32 - 1;
            }
            if c.markfloor {
                let mut top = yh + 1;
                let bottom = self.floorclip[x] as i32 - 1;
                if top <= self.ceilingclip[x] as i32 {
                    top = self.ceilingclip[x] as i32 + 1;
                }
                if top <= bottom {
                    let p = &mut self.visplanes[self.floorplane as usize];
                    p.top[x + 1] = top as u8;
                    p.bottom[x + 1] = bottom as u8;
                }
            }
            if c.segtextured {
                let angle = fine(c.rw_centerangle.wrapping_add(self.xtoviewangle[x]));
                texturecolumn = c.rw_offset.wrapping_sub(fixed_mul(finetangent(angle), c.rw_distance)) >> FRACBITS;
                let index = ((c.rw_scale as u32) >> 12).min(47) as usize;
                cmap = if c.walllights < 0 {
                    self.fixedcolormap as usize
                } else {
                    self.scalelight[c.walllights as usize][index] as usize
                };
                iscale = 0xffff_ffffu32 / (c.rw_scale as u32);
            }
            let cm = &colormaps[cmap * 256..cmap * 256 + 256];
            if c.midtexture != 0 {
                let src = midc[(texturecolumn & midm) as usize];
                self.draw_column(vis, x as i32, yl, yh, c.rw_midtexturemid, iscale, src, 0, cm);
                self.ceilingclip[x] = self.viewheight as i16;
                self.floorclip[x] = -1;
            } else {
                if c.toptexture != 0 {
                    let mut mid = c.pixhigh >> HEIGHTBITS;
                    c.pixhigh = c.pixhigh.wrapping_add(c.pixhighstep);
                    if mid >= self.floorclip[x] as i32 {
                        mid = self.floorclip[x] as i32 - 1;
                    }
                    if mid >= yl {
                        let src = topc[(texturecolumn & topm) as usize];
                        self.draw_column(vis, x as i32, yl, mid, c.rw_toptexturemid, iscale, src, 0, cm);
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if c.markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }
                if c.bottomtexture != 0 {
                    let mut mid = (c.pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    c.pixlow = c.pixlow.wrapping_add(c.pixlowstep);
                    if mid <= self.ceilingclip[x] as i32 {
                        mid = self.ceilingclip[x] as i32 + 1;
                    }
                    if mid <= yh {
                        let src = botc[(texturecolumn & botm) as usize];
                        self.draw_column(vis, x as i32, mid, yh, c.rw_bottomtexturemid, iscale, src, 0, cm);
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if c.markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }
                if c.maskedtexture {
                    let i = (c.maskedcol + x as i64) as usize;
                    self.openings[i] = texturecolumn as i16;
                }
            }
            c.rw_scale = c.rw_scale.wrapping_add(c.rw_scalestep);
            c.topfrac = c.topfrac.wrapping_add(c.topstep);
            c.bottomfrac = c.bottomfrac.wrapping_add(c.bottomstep);
            c.rw_x += 1;
        }
        let _ = f;
    }

    /// Draw one wall or sky column (chapter 09 §5.5).
    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn draw_column(&self, vis: &mut VisCtx, x: i32, yl: i32, yh: i32, texturemid: Fixed, iscale: u32, src: &[u8], ofs: usize, cm: &[u8]) {
        if yh < yl {
            return;
        }
        if x < 0 || x >= self.viewwidth || yl < 0 || yh >= self.viewheight {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let fracstep = iscale as i32;
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(fracstep));
        let src = &src[ofs.min(src.len())..];
        let cm: &[u8; 256] = cm.try_into().unwrap();
        let sx = (self.viewwindowx + (x << self.detailshift)) as usize;
        let mut dest = (self.viewwindowy + yl) as usize * SCREENWIDTH + sx;
        let fb = &mut *vis.fb;
        let last = dest + (yh - yl) as usize * SCREENWIDTH + self.detailshift as usize;
        if src.len() < 128 || last >= fb.len() {
            for _ in yl..=yh {
                let p = cm[*src.get(((frac >> FRACBITS) & 127) as usize).unwrap_or(&0) as usize];
                fb[dest] = p;
                if self.detailshift != 0 {
                    fb[dest + 1] = p;
                }
                dest += SCREENWIDTH;
                frac = frac.wrapping_add(fracstep);
            }
            return;
        }
        // SAFETY: rows yl..=yh lie in the view (checked above), the source has 128 bytes
        unsafe {
            if self.detailshift == 0 {
                for _ in yl..=yh {
                    *fb.get_unchecked_mut(dest) = cm[*src.get_unchecked(((frac >> FRACBITS) & 127) as usize) as usize];
                    dest += SCREENWIDTH;
                    frac = frac.wrapping_add(fracstep);
                }
            } else {
                for _ in yl..=yh {
                    let p = cm[*src.get_unchecked(((frac >> FRACBITS) & 127) as usize) as usize];
                    *fb.get_unchecked_mut(dest) = p;
                    *fb.get_unchecked_mut(dest + 1) = p;
                    dest += SCREENWIDTH;
                    frac = frac.wrapping_add(fracstep);
                }
            }
        }
    }

    // ---------------- planes (§6) ----------------

    fn draw_planes(&mut self, f: &Frame3D, vis: &mut VisCtx) {
        let colormaps = self.assets.colormaps;
        let basexscale;
        let baseyscale;
        {
            let angle = fine(self.viewangle.wrapping_sub(ANG90));
            basexscale = fixed_div(finecosine(angle), self.centerxfrac);
            baseyscale = fixed_div(finesine(angle), self.centerxfrac).wrapping_neg();
        }
        let planes = std::mem::take(&mut self.visplanes);
        for pl in planes.iter() {
            if pl.minx > pl.maxx {
                continue;
            }
            if pl.picnum == f.skyflatnum {
                let iscale = (self.pspriteiscale >> self.detailshift) as u32;
                let cm = &colormaps[0..256];
                for x in pl.minx..=pl.maxx {
                    let yl = pl.top[(x + 1) as usize] as i32;
                    let yh = pl.bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x as usize])) >> 22;
                        let (src, ofs) = self.get_column(f.skytexture, angle as i32);
                        self.draw_column(vis, x, yl, yh, 100 * FRACUNIT, iscale, src, ofs, cm);
                    }
                }
                continue;
            }
            let ft = &f.flattranslation;
            let pic = if pl.picnum >= 0 && (pl.picnum as usize) < ft.len() { ft[pl.picnum as usize] } else { pl.picnum };
            let lump = (self.assets.firstflat + pic) as usize;
            let src = self.flat_data(lump);
            let planeheight = pl.height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((pl.lightlevel >> 4) + self.extralight).clamp(0, 15);
            let mut top = pl.top;
            let mut bottom = pl.bottom;
            top[pl.maxx as usize + 2] = 0xff;
            top[pl.minx as usize] = 0xff;
            let _ = &mut bottom;
            let stop = pl.maxx + 1;
            let mut ctx = SpanCtx { planeheight, light: light as usize, basexscale, baseyscale, src };
            for x in pl.minx..=stop {
                let xi = (x + 1) as usize;
                let mut t1 = top[xi - 1] as i32;
                let mut b1 = bottom[xi - 1] as i32;
                let mut t2 = top[xi] as i32;
                let mut b2 = bottom[xi] as i32;
                if x == stop {
                    t2 = 0xff;
                    b2 = bottom[xi] as i32;
                }
                while t1 < t2 && t1 <= b1 {
                    let s = self.spanstart[t1 as usize];
                    self.map_plane(vis, &mut ctx, t1, s, x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    let s = self.spanstart[b1 as usize];
                    self.map_plane(vis, &mut ctx, b1, s, x - 1);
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
        }
        self.visplanes = planes;
    }

    fn flat_data(&self, lump: usize) -> &'static [u8] {
        let d = self.assets.padded_lump(self.wad, lump);
        d
    }

    fn map_plane(&self, vis: &mut VisCtx, c: &mut SpanCtx, y: i32, x1: i32, x2: i32) {
        if x2 < x1 || x1 < 0 || x2 >= self.viewwidth || y < 0 || y >= self.viewheight {
            if x2 < x1 {
                return;
            }
            crate::fatal(&format!("R_MapPlane: {}, {} at {}", x1, x2, y));
        }
        let distance = fixed_mul(c.planeheight, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, c.basexscale);
        let ystep = fixed_mul(distance, c.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cmap = if self.fixedcolormap >= 0 {
            self.fixedcolormap as usize
        } else {
            let mut index = (distance as u32 >> 20) as usize;
            if index >= 128 {
                index = 127;
            }
            self.zlight[c.light][index] as usize
        };
        let cm: &[u8; 256] = (&self.assets.colormaps[cmap * 256..cmap * 256 + 256]).try_into().unwrap();
        let mut position: u32 = (((xfrac as u32) << 10) & 0xffff_0000) | (((yfrac >> 6) as u32) & 0xffff);
        let step: u32 = (((xstep as u32) << 10) & 0xffff_0000) | (((ystep >> 6) as u32) & 0xffff);
        let src = c.src;
        let fb = &mut *vis.fb;
        let row = (self.viewwindowy + y) as usize * SCREENWIDTH;
        if self.detailshift == 0 && src.len() >= 4096 {
            let base = row + self.viewwindowx as usize;
            let dst = &mut fb[base + x1 as usize..=base + x2 as usize];
            let src: &[u8; 4096] = (&src[..4096]).try_into().unwrap();
            for d in dst.iter_mut() {
                let ytemp = (position >> 4) & 0x0fc0;
                let xtemp = position >> 26;
                let spot = (xtemp | ytemp) as usize;
                *d = cm[src[spot & 4095] as usize];
                position = position.wrapping_add(step);
            }
        } else if self.detailshift == 0 {
            let base = row + self.viewwindowx as usize;
            for x in x1..=x2 {
                let ytemp = (position >> 4) & 0x0fc0;
                let xtemp = position >> 26;
                let spot = (xtemp | ytemp) as usize;
                fb[base + x as usize] = cm[*src.get(spot).unwrap_or(&0) as usize];
                position = position.wrapping_add(step);
            }
        } else {
            let base = row + self.viewwindowx as usize;
            for x in x1..=x2 {
                let ytemp = (position >> 4) & 0x0fc0;
                let xtemp = position >> 26;
                let spot = (xtemp | ytemp) as usize;
                let p = cm[src[spot] as usize];
                fb[base + 2 * x as usize] = p;
                fb[base + 2 * x as usize + 1] = p;
                position = position.wrapping_add(step);
            }
        }
    }

    // ---------------- sprites (§8) ----------------

    fn add_sprites(&mut self, f: &Frame3D, sec: usize) {
        if self.sector_seen[sec] == self.frame_no {
            return;
        }
        self.sector_seen[sec] = self.frame_no;
        let s = *f.sectors.get(sec);
        let lightnum = ((s.lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        for i in f.sector_things[sec]..f.sector_things[sec + 1] {
            self.project_sprite(&f.things[i as usize], lightnum);
        }
    }

    fn project_sprite(&mut self, t: &RThing, lightnum: usize) {
        let tr_x = t.x.wrapping_sub(self.viewx);
        let tr_y = t.y.wrapping_sub(self.viewy);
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
        let sprites = &self.assets.sprites;
        if t.sprite < 0 || t.sprite as usize >= sprites.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite number {}", t.sprite));
        }
        let sd = &sprites[t.sprite as usize];
        let fr = (t.frame & 0x7fff) as usize;
        if fr >= sd.frames.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", t.sprite, t.frame));
        }
        let sf = &sd.frames[fr];
        let (lump, flip) = if sf.rotate {
            let ang = self.point_to_angle(t.x, t.y);
            let rot = (ang.wrapping_sub(t.angle).wrapping_add(0x9000_0000)) >> 29;
            (sf.lump[rot as usize], sf.flip[rot as usize])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        if lump < 0 {
            crate::fatal("R_ProjectSprite: missing sprite rotation");
        }
        let pd = self.wad.data(lump as usize);
        let pw = (rd16(pd, 0) as i32) << FRACBITS;
        let ploff = (rd16(pd, 4) as i32) << FRACBITS;
        let ptoff = (rd16(pd, 6) as i32) << FRACBITS;
        tx = tx.wrapping_sub(ploff);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(pw);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let gzt = t.z.wrapping_add(ptoff);
        let iscale = fixed_div(FRACUNIT, xscale);
        let mut vis = VisSprite {
            x1: x1.max(0),
            x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
            gx: t.x,
            gy: t.y,
            gz: t.z,
            gzt,
            startfrac: 0,
            scale: xscale.wrapping_shl(self.detailshift as u32),
            xiscale: iscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            patch: lump as usize,
            colormap: 0,
            mobjflags: t.flags,
            id: t.id,
        };
        if flip {
            vis.startfrac = pw - 1;
            vis.xiscale = iscale.wrapping_neg();
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        vis.colormap = if t.flags & crate::tables::mf::SHADOWED != 0 {
            -1
        } else if self.fixedcolormap >= 0 {
            self.fixedcolormap
        } else if t.frame & 0x8000 != 0 {
            0
        } else {
            let mut index = xscale >> (12 - self.detailshift);
            if index >= 48 {
                index = 47;
            }
            self.scalelight[lightnum][index.max(0) as usize]
        };
        self.vissprites.push(vis);
    }

    fn clip_slice(&self, which: i64) -> ClipSrc {
        match which {
            -2 => ClipSrc::ScreenHeight,
            -3 => ClipSrc::NegOne,
            o => ClipSrc::Openings(o),
        }
    }

    #[inline]
    fn clip_value(&self, c: ClipSrc, x: i32) -> i16 {
        match c {
            ClipSrc::ScreenHeight => self.viewheight as i16,
            ClipSrc::NegOne => -1,
            ClipSrc::Openings(o) => self.openings[(o + x as i64) as usize],
        }
    }

    fn draw_masked(&mut self, level: &Level, f: &Frame3D, vis: &mut VisCtx) {
        // stable sort by scale
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for &i in &order {
            let spr = self.vissprites[i];
            self.draw_sprite(level, f, &spr, vis);
        }
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.maskedtexturecol != -1 {
                self.render_masked_seg_range(level, f, &ds, ds.x1, ds.x2, vis);
            }
        }
        self.draw_player_sprites(f, vis);
    }

    fn draw_sprite(&mut self, level: &Level, f: &Frame3D, spr: &VisSprite, vis: &mut VisCtx) {
        let mut clipbot = [-2i16; SCREENWIDTH];
        let mut cliptop = [-2i16; SCREENWIDTH];
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol == -1) {
                continue;
            }
            let r1 = if ds.x1 < spr.x1 { spr.x1 } else { ds.x1 };
            let r2 = if ds.x2 > spr.x2 { spr.x2 } else { ds.x2 };
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && !self.point_on_seg_side(level, spr.gx, spr.gy, ds.curline)) {
                if ds.maskedtexturecol != -1 {
                    self.render_masked_seg_range(level, f, &ds, r1, r2, vis);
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
            let bc = self.clip_slice(ds.sprbottomclip);
            let tc = self.clip_slice(ds.sprtopclip);
            for x in r1..=r2 {
                let xi = x as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[xi] == -2 {
                    clipbot[xi] = self.clip_value(bc, x);
                }
                if sil & SIL_TOP != 0 && cliptop[xi] == -2 {
                    cliptop[xi] = self.clip_value(tc, x);
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xi = x as usize;
            if clipbot[xi] == -2 {
                clipbot[xi] = self.viewheight as i16;
            }
            if cliptop[xi] == -2 {
                cliptop[xi] = -1;
            }
        }
        self.draw_vis_sprite(spr, &cliptop, &clipbot, vis, f.gametic);
    }

    fn point_on_seg_side(&self, level: &Level, x: Fixed, y: Fixed, segi: usize) -> bool {
        let s = &level.segs[segi];
        let lx = s.v1.x;
        let ly = s.v1.y;
        let ldx = s.v2.x.wrapping_sub(lx);
        let ldy = s.v2.y.wrapping_sub(ly);
        if ldx == 0 {
            if x <= lx {
                return ldy > 0;
            }
            return ldy < 0;
        }
        if ldy == 0 {
            if y <= ly {
                return ldx < 0;
            }
            return ldx > 0;
        }
        let dx = x.wrapping_sub(lx);
        let dy = y.wrapping_sub(ly);
        if ((ldy ^ ldx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
            if ((ldy ^ dx) as u32) & 0x8000_0000 != 0 {
                return true;
            }
            return false;
        }
        let left = fixed_mul(ldy >> FRACBITS, dx);
        let right = fixed_mul(dy, ldx >> FRACBITS);
        right >= left
    }

    fn draw_vis_sprite(&self, spr: &VisSprite, cliptop: &[i16], clipbot: &[i16], vis: &mut VisCtx, gametic: i32) {
        let patch = self.assets.padded_lump(self.wad, spr.patch);
        let pw = rd16(patch, 0) as i32;
        let iscale = (spr.xiscale.wrapping_abs()) >> self.detailshift;
        let texturemid = spr.texturemid;
        let spryscale = spr.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
        let mut frac = spr.startfrac;
        let translation = ((spr.mobjflags >> 26) & 3) as usize;
        let mode = if spr.colormap < 0 {
            ColMode::Fuzz
        } else if translation != 0 {
            ColMode::Translated(translation)
        } else {
            ColMode::Normal
        };
        let cmap = spr.colormap.max(0) as usize;
        for x in spr.x1..=spr.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= pw {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let colofs = rd32(patch, 8 + 4 * texturecolumn as usize) as usize;
            self.draw_masked_column(
                vis,
                patch,
                colofs,
                x,
                cliptop[x as usize],
                clipbot[x as usize],
                sprtopscreen,
                spryscale,
                texturemid,
                iscale as u32,
                cmap,
                mode,
                spr.id,
                gametic,
            );
            frac = frac.wrapping_add(spr.xiscale);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(
        &self,
        vis: &mut VisCtx,
        data: &[u8],
        start: usize,
        x: i32,
        ceilclip: i16,
        floorclip: i16,
        sprtopscreen: Fixed,
        spryscale: Fixed,
        basetexturemid: Fixed,
        iscale: u32,
        cmap: usize,
        mode: ColMode,
        id: u32,
        gametic: i32,
    ) {
        let mut o = start;
        let mut fuzzprev: Option<(i32, [u8; 2])> = None;
        loop {
            if o + 1 >= data.len() {
                break;
            }
            let topdelta = data[o];
            if topdelta == 0xff {
                break;
            }
            let length = data[o + 1] as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= floorclip as i32 {
                yh = floorclip as i32 - 1;
            }
            if yl <= ceilclip as i32 {
                yl = ceilclip as i32 + 1;
            }
            if yl <= yh {
                let texturemid = basetexturemid.wrapping_sub((topdelta as i32) << FRACBITS);
                let src = o + 3;
                match mode {
                    ColMode::Normal => self.col_normal(vis, x, yl, yh, texturemid, iscale, data, src, cmap),
                    ColMode::Translated(t) => self.col_translated(vis, x, yl, yh, texturemid, iscale, data, src, cmap, t),
                    ColMode::Fuzz => self.col_fuzz(vis, x, yl, yh, id, gametic, &mut fuzzprev),
                }
            }
            o += length as usize + 4;
        }
    }

    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn col_normal(&self, vis: &mut VisCtx, x: i32, yl: i32, yh: i32, texturemid: Fixed, iscale: u32, data: &[u8], src: usize, cmap: usize) {
        if x < 0 || x >= self.viewwidth || yl < 0 || yh >= self.viewheight {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let cm: &[u8; 256] = (&self.assets.colormaps[cmap * 256..cmap * 256 + 256]).try_into().unwrap();
        let fracstep = iscale as i32;
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(fracstep));
        let sx = (self.viewwindowx + (x << self.detailshift)) as usize;
        let mut dest = (self.viewwindowy + yl) as usize * SCREENWIDTH + sx;
        let last = dest + (yh - yl) as usize * SCREENWIDTH + self.detailshift as usize;
        if src + 128 <= data.len() && last < vis.fb.len() && self.detailshift == 0 {
            let col = &data[src..src + 128];
            // SAFETY: dest stays within rows yl..=yh of the view (checked by the caller's range test)
            unsafe {
                for _ in yl..=yh {
                    *vis.fb.get_unchecked_mut(dest) = cm[*col.get_unchecked(((frac >> FRACBITS) & 127) as usize) as usize];
                    dest += SCREENWIDTH;
                    frac = frac.wrapping_add(fracstep);
                }
            }
            return;
        }
        for _ in yl..=yh {
            let idx = src + ((frac >> FRACBITS) & 127) as usize;
            let p = cm[*data.get(idx).unwrap_or(&0) as usize];
            vis.fb[dest] = p;
            if self.detailshift != 0 {
                vis.fb[dest + 1] = p;
            }
            dest += SCREENWIDTH;
            frac = frac.wrapping_add(fracstep);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn col_translated(&self, vis: &mut VisCtx, x: i32, yl: i32, yh: i32, texturemid: Fixed, iscale: u32, data: &[u8], src: usize, cmap: usize, t: usize) {
        if x < 0 || x >= self.viewwidth || yl < 0 || yh >= self.viewheight {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let cm = &self.assets.colormaps[cmap * 256..cmap * 256 + 256];
        let tr = &self.translation[(t - 1) * 256..t * 256];
        let fracstep = iscale as i32;
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(fracstep));
        let sx = (self.viewwindowx + (x << self.detailshift)) as usize;
        let mut dest = (self.viewwindowy + yl) as usize * SCREENWIDTH + sx;
        for _ in yl..=yh {
            let idx = src as i64 + (frac >> FRACBITS) as i64;
            let b = if idx >= 0 { *data.get(idx as usize).unwrap_or(&0) } else { 0 };
            let p = cm[tr[b as usize] as usize];
            vis.fb[dest] = p;
            if self.detailshift != 0 {
                vis.fb[dest + 1] = p;
            }
            dest += SCREENWIDTH;
            frac = frac.wrapping_add(fracstep);
        }
    }

    /// Shadow (chapter 09 §12.1 as changed by VARIANT §2).
    #[allow(clippy::too_many_arguments)]
    fn col_fuzz(&self, vis: &mut VisCtx, x: i32, mut yl: i32, mut yh: i32, id: u32, gametic: i32, prev: &mut Option<(i32, [u8; 2])>) {
        if yl == 0 {
            yl = 1;
        }
        if yh == self.viewheight - 1 {
            yh = self.viewheight - 2;
        }
        if yh < yl {
            return;
        }
        if x < 0 || x >= self.viewwidth || yl < 0 || yh >= self.viewheight {
            crate::fatal(&format!("R_DrawFuzzColumn: {} to {} at {}", yl, yh, x));
        }
        let cm6 = &self.assets.colormaps[6 * 256..7 * 256];
        {
            let (a, b) = self.stats.get();
            let n = ((yh - yl + 1) as u64) << self.detailshift;
            self.stats.set(if id >= 0xffff_fff0 { (a, b + n) } else { (a + n, b) });
        }
        let ncols = 1usize << self.detailshift;
        let sx0 = (self.viewwindowx + (x << self.detailshift)) as usize;
        for y in yl..=yh {
            let row = (self.viewwindowy + y) as usize * SCREENWIDTH;
            for k in 0..ncols {
                let sx = sx0 + k;
                let below = fuzz_choice(gametic, sx as i32, self.viewwindowy + y, id);
                if below {
                    self.below.set(self.below.get() + 1);
                }
                let src = if below {
                    vis.fb[row + SCREENWIDTH + sx]
                } else {
                    match prev {
                        Some((py, orig)) if *py == y - 1 => orig[k],
                        _ => vis.fb[row - SCREENWIDTH + sx],
                    }
                };
                let orig = vis.fb[row + sx];
                vis.fb[row + sx] = cm6[src as usize];
                match prev {
                    Some((py, o)) if *py == y => o[k] = orig,
                    _ => {
                        let mut o = [0u8; 2];
                        o[k] = orig;
                        *prev = Some((y, o));
                    }
                }
            }
        }
    }

    fn render_masked_seg_range(&mut self, level: &Level, f: &Frame3D, ds: &DrawSeg, x1: i32, x2: i32, vis: &mut VisCtx) {
        let seg = level.segs[ds.curline];
        let front = *f.sectors.get(seg.frontsector);
        let Some(bs) = seg.backsector else { return };
        let back = *f.sectors.get(bs);
        let side = *f.sides.get(seg.sidedef);
        let tt = &f.texturetranslation;
        let texnum = if side.midtexture >= 0 && (side.midtexture as usize) < tt.len() { tt[side.midtexture as usize] } else { side.midtexture };
        let mut lightnum = (front.lightlevel >> 4) + self.extralight;
        if seg.v1.y == seg.v2.y {
            lightnum -= 1;
        } else if seg.v1.x == seg.v2.x {
            lightnum += 1;
        }
        let lightnum = lightnum.clamp(0, 15) as usize;
        let rw_scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(rw_scalestep));
        let lflags = level.line_flags[seg.linedef];
        let mut texturemid = if lflags & ML_DONTPEGBOTTOM != 0 {
            let m = front.floorheight.max(back.floorheight);
            m.wrapping_add(self.texture_height(texnum)).wrapping_sub(self.viewz)
        } else {
            let m = front.ceilingheight.min(back.ceilingheight);
            m.wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let tc = self.clip_slice(ds.sprtopclip);
        let bc = self.clip_slice(ds.sprbottomclip);
        let td = self.assets.tex_data(self.wad, texnum as usize);
        let widthmask = self.assets.textures[texnum as usize].widthmask;
        for x in x1..=x2 {
            let mi = (ds.maskedtexturecol + x as i64) as usize;
            let col = self.openings[mi];
            if col != i16::MAX {
                let cmap = if self.fixedcolormap >= 0 {
                    self.fixedcolormap as usize
                } else {
                    let index = ((spryscale as u32) >> 12).min(47) as usize;
                    self.scalelight[lightnum][index] as usize
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = 0xffff_ffffu32 / (spryscale as u32);
                let c = (col as i32) & widthmask;
                let cr = td.cols[c as usize];
                let (data, start): (&[u8], i64) = if cr.src == 1 {
                    (self.assets.padded_lump(self.wad, cr.patch as usize), cr.ofs as i64 - 3)
                } else {
                    (&td.composite[..td.composite_len.min(td.composite.len())], cr.ofs as i64 - 3)
                };
                if start >= 0 {
                    let ct = self.clip_value(tc, x);
                    let cb = self.clip_value(bc, x);
                    self.draw_masked_column(
                        vis,
                        data,
                        start as usize,
                        x,
                        ct,
                        cb,
                        sprtopscreen,
                        spryscale,
                        texturemid,
                        iscale,
                        cmap,
                        ColMode::Normal,
                        0,
                        0,
                    );
                }
                self.openings[mi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(rw_scalestep);
        }
    }

    fn draw_player_sprites(&mut self, f: &Frame3D, vis: &mut VisCtx) {
        let v = &f.view;
        let lightnum = ((v.player_sector_light >> 4) + self.extralight).clamp(0, 15) as usize;
        let cliptop = vec![-1i16; SCREENWIDTH];
        let clipbot = vec![self.viewheight as i16; SCREENWIDTH];
        for i in 0..2 {
            let psp = v.psp[i];
            if psp.state_sprite < 0 {
                continue;
            }
            let sd = &self.assets.sprites[psp.state_sprite as usize];
            let fr = (psp.frame & 0x7fff) as usize;
            if fr >= sd.frames.len() {
                crate::fatal("R_ProjectSprite: invalid sprite frame");
            }
            let sf = &sd.frames[fr];
            let lump = sf.lump[0];
            let flip = sf.flip[0];
            if lump < 0 {
                crate::fatal("R_DrawPSprite: missing sprite");
            }
            let pd = self.wad.data(lump as usize);
            let pw = (rd16(pd, 0) as i32) << FRACBITS;
            let ploff = (rd16(pd, 4) as i32) << FRACBITS;
            let ptoff = (rd16(pd, 6) as i32) << FRACBITS;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(ploff);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(pw);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vs = VisSprite {
                x1: x1.max(0),
                x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
                texturemid: (100 << FRACBITS) + FRACUNIT / 2 - (psp.sy.wrapping_sub(ptoff)),
                scale: self.pspritescale << self.detailshift,
                xiscale: self.pspriteiscale,
                startfrac: 0,
                patch: lump as usize,
                mobjflags: 0,
                id: 0xffff_fff0 + i as u32,
                ..Default::default()
            };
            if flip {
                vs.xiscale = self.pspriteiscale.wrapping_neg();
                vs.startfrac = pw - 1;
            }
            if vs.x1 > x1 {
                vs.startfrac = vs.startfrac.wrapping_add(vs.xiscale.wrapping_mul(vs.x1 - x1));
            }
            vs.colormap = if v.invis > 4 * 32 || v.invis & 8 != 0 {
                -1
            } else if self.fixedcolormap >= 0 {
                self.fixedcolormap
            } else if psp.frame & 0x8000 != 0 {
                0
            } else {
                self.scalelight[lightnum][47]
            };
            self.draw_vis_sprite(&vs, &cliptop, &clipbot, vis, f.gametic);
        }
    }
}

const SIL_BOTH: i32 = 3;

#[derive(Clone, Copy)]
enum ClipSrc {
    ScreenHeight,
    NegOne,
    Openings(i64),
}

#[derive(Clone, Copy)]
enum ColMode {
    Normal,
    Translated(usize),
    Fuzz,
}

struct VisCtx<'a> {
    fb: &'a mut [u8],
}

struct SpanCtx {
    planeheight: Fixed,
    light: usize,
    basexscale: Fixed,
    baseyscale: Fixed,
    src: &'static [u8],
}

/// Below (true) or above (false) for a shadow pixel: depends only on the game
/// clock, the screen position and the object (VARIANT §2).
#[inline]
pub fn fuzz_choice(gametic: i32, x: i32, y: i32, id: u32) -> bool {
    let mut h = (gametic as u32).wrapping_mul(0x9E37_79B1)
        ^ (x as u32).wrapping_mul(0x85EB_CA77)
        ^ (y as u32).wrapping_mul(0xC2B2_AE3D)
        ^ id.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    h & 1 != 0
}

#[cfg(test)]
mod tests {
    use super::fuzz_choice;

    /// VARIANT §2: about as often below as above; the choice changes with the game clock;
    /// neighbouring pixels and objects are not correlated.
    #[test]
    fn shadow_choice() {
        let (mut below, mut n, mut flips, mut same_x, mut same_id) = (0u32, 0u32, 0u32, 0u32, 0u32);
        for t in 0..64 {
            for y in 0..200 {
                for x in 0..319 {
                    let c = fuzz_choice(t, x, y, 7);
                    below += c as u32;
                    flips += (c != fuzz_choice(t + 1, x, y, 7)) as u32;
                    same_x += (c == fuzz_choice(t, x + 1, y, 7)) as u32;
                    same_id += (c == fuzz_choice(t, x, y, 8)) as u32;
                    n += 1;
                }
            }
        }
        let f = |v: u32| v as f64 / n as f64;
        assert!((f(below) - 0.5).abs() < 0.01, "below {}", f(below));
        assert!((f(flips) - 0.5).abs() < 0.01, "flips {}", f(flips));
        assert!((f(same_x) - 0.5).abs() < 0.01, "same_x {}", f(same_x));
        assert!((f(same_id) - 0.5).abs() < 0.01, "same_id {}", f(same_id));
    }
}
