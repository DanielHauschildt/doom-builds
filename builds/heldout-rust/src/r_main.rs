// Software renderer (spec ch. 09): BSP, walls, planes, things, drawers, view border.
#![allow(dead_code)]
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use std::rc::Rc;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MINZ: i32 = 4 * FRACUNIT;
const HEIGHTUNIT: i32 = 1 << 12;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MAXSHORT: i16 = 0x7fff;
const FF_FRAMEMASK: i32 = 0x7fff;
const FF_FULLBRIGHT: i32 = 0x8000;

/// A byte buffer region (patch lump or composite block); reads outside give defined fallbacks.
#[derive(Clone)]
pub struct Src {
    pub data: Rc<Vec<u8>>,
    pub start: usize,
    pub len: usize,
    pub composite: bool,
}
impl Src {
    #[inline]
    pub fn at(&self, i: isize) -> u8 {
        if i >= 0 && (i as usize) < self.len { self.data[self.start + i as usize] }
        else if self.composite && i == -3 { 0xFF }
        else { 0 }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClipRef { None, ScreenHeight, NegOne, Pool(isize) }

#[derive(Clone, Copy, Debug)]
struct DrawSeg {
    curline: usize,
    x1: i32, x2: i32,
    scale1: i32, scale2: i32, scalestep: i32,
    silhouette: i32,
    bsilheight: i32, tsilheight: i32,
    sprtopclip: ClipRef, sprbottomclip: ClipRef,
    maskedtexturecol: ClipRef,
}
impl Default for DrawSeg {
    fn default() -> Self {
        DrawSeg { curline: 0, x1: 0, x2: 0, scale1: 0, scale2: 0, scalestep: 0, silhouette: 0, bsilheight: 0, tsilheight: 0,
                  sprtopclip: ClipRef::None, sprbottomclip: ClipRef::None, maskedtexturecol: ClipRef::None }
    }
}

#[derive(Clone)]
struct Visplane {
    height: i32, picnum: i32, lightlevel: i32, minx: i32, maxx: i32,
    top: [u8; SCREENWIDTH + 2],    // index x+1
    bottom: [u8; SCREENWIDTH + 2],
}

#[derive(Clone, Copy, Default)]
struct VisSprite {
    x1: i32, x2: i32,
    gx: i32, gy: i32, gz: i32, gzt: i32,
    startfrac: i32, scale: i32, xiscale: i32, texturemid: i32,
    patch: i32,
    colormap: Option<usize>, // byte offset in colormaps; None = shadow
    mobjflags: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ColFunc { Base, Fuzz, Trans }

const FUZZOFF: isize = SCREENWIDTH as isize;
const FUZZOFFSET: [isize; 50] = [
    FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF,
    FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF,
    FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF,
    FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF,
    FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF,
    FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF,
    FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
];

pub struct Renderer {
    pub screens: [Vec<u8>; 5],
    pub colormaps: Vec<u8>,
    // view size
    pub setsizeneeded: bool,
    pub setblocks: i32,
    pub setdetail: i32,
    pub scaledviewwidth: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    pub detailshift: i32,
    pub centerx: i32, pub centery: i32,
    pub centerxfrac: i32, pub centeryfrac: i32,
    pub projection: i32,
    pub viewwindowx: i32, pub viewwindowy: i32,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<u32>,
    clipangle: u32,
    pspritescale: i32, pspriteiscale: i32,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    zlight: [[usize; 128]; 16],
    scalelight: [[usize; 48]; 16],
    scalelightfixed: [usize; 48],
    // frame
    viewx: i32, viewy: i32, viewz: i32, viewangle: u32, viewsin: i32, viewcos: i32,
    extralight: i32,
    fixedcolormap: Option<usize>,
    walllights_fixed: bool,
    walllights: usize, // row index into scalelight
    pub framecount: i32,
    // bsp
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    ds_p: usize,
    curline: usize,
    frontsector: usize,
    backsector: Option<usize>,
    rw_angle1: u32,
    // segs
    rw_x: i32, rw_stopx: i32,
    rw_scale: i32, rw_scalestep: i32,
    rw_distance: i32, rw_normalangle: u32, rw_centerangle: u32, rw_offset: i32,
    rw_midtexturemid: i32, rw_toptexturemid: i32, rw_bottomtexturemid: i32,
    worldtop: i32, worldbottom: i32, worldhigh: i32, worldlow: i32,
    topfrac: i32, topstep: i32, bottomfrac: i32, bottomstep: i32,
    pixhigh: i32, pixhighstep: i32, pixlow: i32, pixlowstep: i32,
    segtextured: bool, markfloor: bool, markceiling: bool, maskedtexture: bool,
    toptexture: i32, bottomtexture: i32, midtexture: i32,
    maskedtexturecol: isize, // pool base
    // planes
    visplanes: Vec<Visplane>,
    lastvisplane: usize,
    floorplane: Option<usize>, ceilingplane: Option<usize>,
    floorclip: [i16; SCREENWIDTH],
    ceilingclip: [i16; SCREENWIDTH],
    openings: Vec<i16>,
    lastopening: usize,
    cachedheight: [i32; SCREENHEIGHT],
    cacheddistance: [i32; SCREENHEIGHT],
    cachedxstep: [i32; SCREENHEIGHT],
    cachedystep: [i32; SCREENHEIGHT],
    basexscale: i32, baseyscale: i32,
    planeheight: i32,
    planezlight: usize,
    spanstart: [i32; SCREENHEIGHT],
    ds_source: Option<Src>,
    // things
    vissprites: Vec<VisSprite>,
    vissprite_p: usize,
    spritelights: usize,
    sector_vc: Vec<i32>,
    clipbot: [i16; SCREENWIDTH],
    cliptop: [i16; SCREENWIDTH],
    mfloorclip: [i16; SCREENWIDTH],
    mceilingclip: [i16; SCREENWIDTH],
    sprtopscreen: i32,
    spryscale: i32,
    // drawer state
    colfunc: ColFunc,
    dc_colormap: usize,
    dc_x: i32, dc_yl: i32, dc_yh: i32,
    dc_iscale: i32, dc_texturemid: i32,
    dc_translation: usize,
    pub fuzzpos: usize,
    // caches
    composites: Vec<Option<Rc<Vec<u8>>>>,
    pub mapped_lines: Vec<usize>,
    pub skyflatnum: i32,
}

#[inline]
fn fixed_div_r(a: i32, b: i32) -> i32 { fixed_div(a, b) }

impl Renderer {
    pub fn new(g: &Game, blocks: i32, detail: i32) -> Renderer {
        let mut r = Renderer {
            screens: [vec![0; 64000], vec![0; 64000], vec![0; 64000], vec![0; 64000], vec![0; 320 * 32]],
            colormaps: g.gfx.colormaps.clone(),
            setsizeneeded: true, setblocks: blocks, setdetail: detail,
            scaledviewwidth: 0, viewwidth: 0, viewheight: 0, detailshift: 0,
            centerx: 0, centery: 0, centerxfrac: 0, centeryfrac: 0, projection: 0,
            viewwindowx: 0, viewwindowy: 0,
            viewangletox: vec![0; 4096], xtoviewangle: vec![0; SCREENWIDTH + 1], clipangle: 0,
            pspritescale: 0, pspriteiscale: 0,
            yslope: vec![0; SCREENHEIGHT], distscale: vec![0; SCREENWIDTH],
            zlight: [[0; 128]; 16], scalelight: [[0; 48]; 16], scalelightfixed: [0; 48],
            viewx: 0, viewy: 0, viewz: 0, viewangle: 0, viewsin: 0, viewcos: 0, extralight: 0,
            fixedcolormap: None, walllights_fixed: false, walllights: 0, framecount: 0,
            solidsegs: vec![(0, 0); SCREENWIDTH + 8], newend: 0,
            drawsegs: vec![DrawSeg::default(); MAXDRAWSEGS], ds_p: 0,
            curline: 0, frontsector: 0, backsector: None, rw_angle1: 0,
            rw_x: 0, rw_stopx: 0, rw_scale: 0, rw_scalestep: 0, rw_distance: 0, rw_normalangle: 0, rw_centerangle: 0, rw_offset: 0,
            rw_midtexturemid: 0, rw_toptexturemid: 0, rw_bottomtexturemid: 0,
            worldtop: 0, worldbottom: 0, worldhigh: 0, worldlow: 0,
            topfrac: 0, topstep: 0, bottomfrac: 0, bottomstep: 0, pixhigh: 0, pixhighstep: 0, pixlow: 0, pixlowstep: 0,
            segtextured: false, markfloor: false, markceiling: false, maskedtexture: false,
            toptexture: 0, bottomtexture: 0, midtexture: 0, maskedtexturecol: 0,
            visplanes: Vec::new(), lastvisplane: 0, floorplane: None, ceilingplane: None,
            floorclip: [0; SCREENWIDTH], ceilingclip: [0; SCREENWIDTH],
            openings: vec![0; MAXOPENINGS * 4], lastopening: 0,
            cachedheight: [0; SCREENHEIGHT], cacheddistance: [0; SCREENHEIGHT], cachedxstep: [0; SCREENHEIGHT], cachedystep: [0; SCREENHEIGHT],
            basexscale: 0, baseyscale: 0, planeheight: 0, planezlight: 0, spanstart: [0; SCREENHEIGHT], ds_source: None,
            vissprites: vec![VisSprite::default(); MAXVISSPRITES + 1], vissprite_p: 0, spritelights: 0,
            sector_vc: Vec::new(),
            clipbot: [0; SCREENWIDTH], cliptop: [0; SCREENWIDTH], mfloorclip: [0; SCREENWIDTH], mceilingclip: [0; SCREENWIDTH],
            sprtopscreen: 0, spryscale: 0,
            colfunc: ColFunc::Base, dc_colormap: 0, dc_x: 0, dc_yl: 0, dc_yh: 0, dc_iscale: 0, dc_texturemid: 0, dc_translation: 0,
            fuzzpos: 0,
            composites: vec![None; g.gfx.textures.len()],
            mapped_lines: Vec::new(),
            skyflatnum: -1,
        };
        for _ in 0..MAXVISPLANES + 64 {
            r.visplanes.push(Visplane { height: 0, picnum: 0, lightlevel: 0, minx: 0, maxx: 0, top: [0; SCREENWIDTH + 2], bottom: [0; SCREENWIDTH + 2] });
        }
        r.init_light_tables();
        r
    }

    // ---------------- §4.3 ----------------
    fn init_light_tables(&mut self) {
        for i in 0..16 {
            let startmap = ((15 - i) * 2) * 32 / 16;
            for j in 0..128 {
                let mut scale = fixed_div(160 * FRACUNIT, (j + 1) << 20);
                scale >>= 12;
                let level = (startmap - scale / 2).clamp(0, 31);
                self.zlight[i as usize][j as usize] = (level * 256) as usize;
            }
        }
    }

    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setsizeneeded = true;
        self.setblocks = blocks;
        self.setdetail = detail;
    }

    // ---------------- §5.2 ----------------
    pub fn execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        if self.setblocks == 11 { self.scaledviewwidth = 320; self.viewheight = 200; }
        else { self.scaledviewwidth = self.setblocks * 32; self.viewheight = (self.setblocks * 168 / 10) & !7; }
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        // R_InitBuffer
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (200 - 32 - self.viewheight) >> 1 };
        self.init_texture_mapping();
        self.pspritescale = FRACUNIT * self.viewwidth / 320;
        self.pspriteiscale = FRACUNIT * 320 / self.viewwidth;
        for i in 0..self.viewheight {
            let dy = (((i - self.viewheight / 2) << 16) + FRACUNIT / 2).wrapping_abs();
            self.yslope[i as usize] = fixed_div((self.viewwidth << self.detailshift) / 2 * FRACUNIT, dy);
        }
        for i in 0..self.viewwidth as usize {
            let cosadj = finecosine((self.xtoviewangle[i] >> 19) as usize).abs();
            self.distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..16 {
            let startmap = (15 - i) * 4;
            for j in 0..48 {
                let level = startmap - j * 320 / (self.viewwidth << self.detailshift) / 2;
                self.scalelight[i as usize][j as usize] = (level.clamp(0, 31) * 256) as usize;
            }
        }
    }

    fn init_texture_mapping(&mut self) {
        let focallength = fixed_div(self.centerxfrac, FINETANGENT[3072]);
        for i in 0..4096 {
            let ft = FINETANGENT[i];
            let t = if ft > 2 * FRACUNIT { -1 }
                else if ft < -2 * FRACUNIT { self.viewwidth + 1 }
                else {
                    let t = fixed_mul(ft, focallength);
                    let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> 16;
                    t.clamp(-1, self.viewwidth + 1)
                };
            self.viewangletox[i] = t;
        }
        for x in 0..=self.viewwidth {
            let mut i = 0usize;
            while self.viewangletox[i] > x { i += 1; }
            self.xtoviewangle[x as usize] = ((i as u32) << 19).wrapping_sub(ANG90);
        }
        for i in 0..4096 {
            if self.viewangletox[i] == -1 { self.viewangletox[i] = 0; }
            else if self.viewangletox[i] == self.viewwidth + 1 { self.viewangletox[i] = self.viewwidth; }
        }
        self.clipangle = self.xtoviewangle[0];
    }

    // ---------------- texture columns (§3.1) ----------------
    fn composite(&mut self, g: &Game, tex: usize) -> Rc<Vec<u8>> {
        if let Some(c) = &self.composites[tex] { return c.clone(); }
        let t = &g.gfx.textures[tex];
        let size = t.compositesize;
        let mut block = vec![0u8; size];
        for p in &t.patches {
            let pd = g.wad.lump(p.patch as usize);
            let pw = crate::wad::rd_i16(pd, 0) as i32;
            let x1 = p.originx;
            let x2 = (x1 + pw).min(t.width);
            let mut x = x1.max(0);
            while x < x2 {
                if t.collump[x as usize] < 0 {
                    let mut ofs = crate::wad::rd_i32(pd, 8 + 4 * (x - x1) as usize) as usize;
                    while ofs < pd.len() && pd[ofs] != 0xff {
                        let topdelta = pd[ofs] as i32;
                        let len = pd.get(ofs + 1).copied().unwrap_or(0) as i32;
                        let mut count = len;
                        let mut pos = p.originy + topdelta;
                        if pos < 0 { count += pos; pos = 0; }
                        if pos + count > t.height { count = t.height - pos; }
                        if count > 0 {
                            let dst = t.colofs[x as usize] as usize + pos as usize;
                            let src = ofs + 3;
                            for k in 0..count as usize {
                                let b = if src + k < pd.len() { pd[src + k] } else { 0 };
                                if dst + k < block.len() { block[dst + k] = b; }
                            }
                        }
                        ofs += len as usize + 4;
                    }
                }
                x += 1;
            }
        }
        // model of the following zone block header
        let a8 = (size + 7) & !7;
        block.resize(a8 + 40, 0);
        let sz = (a8 as i32 + 40).to_le_bytes();
        block[a8..a8 + 4].copy_from_slice(&sz);
        block[a8 + 16..a8 + 20].copy_from_slice(&1i32.to_le_bytes());
        block[a8 + 20..a8 + 24].copy_from_slice(&0x1D4A11i32.to_le_bytes());
        let rc = Rc::new(block);
        self.composites[tex] = Some(rc.clone());
        rc
    }

    /// R_GetColumn: returns (source buffer, position of texel 0)
    fn get_column(&mut self, g: &Game, tex: i32, col: i32) -> (Src, isize) {
        let t = &g.gfx.textures[tex as usize];
        let col = (col & t.widthmask) as usize;
        let lump = t.collump.get(col).copied().unwrap_or(0);
        let ofs = t.colofs.get(col).copied().unwrap_or(0) as isize;
        if lump > 0 {
            let l = &g.wad.lumps[lump as usize];
            (Src { data: l.data.clone(), start: l.pos, len: l.size, composite: false }, ofs)
        } else {
            let c = self.composite(g, tex as usize);
            let len = c.len();
            (Src { data: c, start: 0, len, composite: true }, ofs)
        }
    }

    fn lump_src(g: &Game, lump: usize) -> Src {
        let l = &g.wad.lumps[lump];
        Src { data: l.data.clone(), start: l.pos, len: l.size, composite: false }
    }

    // ---------------- §6 ----------------
    fn point_to_angle(&self, x: i32, y: i32) -> u32 { point_to_angle2(self.viewx, self.viewy, x, y) }

    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx { std::mem::swap(&mut dx, &mut dy); }
        if dx == 0 { return 0; }
        let idx = (fixed_div(dy, dx) >> DBITS).clamp(0, 2048) as usize;
        let angle = (TANTOANGLE[idx].wrapping_add(ANG90)) >> 19;
        fixed_div(dx, finesine(angle as usize))
    }

    fn scale_from_global_angle(&self, visangle: u32) -> i32 {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(self.rw_normalangle));
        let sinea = finesine((anglea >> 19) as usize);
        let sineb = finesine((angleb >> 19) as usize);
        let num = fixed_mul(self.projection, sineb) << self.detailshift;
        let den = fixed_mul(self.rw_distance, sinea);
        if den > (num >> 16) {
            let scale = fixed_div(num, den);
            if scale > 64 * FRACUNIT { 64 * FRACUNIT } else if scale < 256 { 256 } else { scale }
        } else {
            64 * FRACUNIT
        }
    }

    fn setup_frame(&mut self, g: &Game, pn: usize) {
        let p = &g.players[pn];
        let mo = &g.mobjs[p.mo.unwrap()];
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewangle = mo.angle;
        self.extralight = p.extralight;
        self.viewz = p.viewz;
        self.viewsin = finesine((self.viewangle >> 19) as usize);
        self.viewcos = finecosine((self.viewangle >> 19) as usize);
        if p.fixedcolormap != 0 {
            let fc = (p.fixedcolormap * 256) as usize;
            self.fixedcolormap = Some(fc);
            self.walllights_fixed = true;
            self.scalelightfixed = [fc; 48];
        } else {
            self.fixedcolormap = None;
            self.walllights_fixed = false;
        }
        self.framecount += 1;
    }

    fn wall_light(&self, index: usize) -> usize {
        if self.walllights_fixed { self.scalelightfixed[index] } else { self.scalelight[self.walllights][index] }
    }

    pub fn render_player_view(&mut self, g: &Game, pn: usize) {
        if self.sector_vc.len() != g.sectors.len() { self.sector_vc = vec![-1; g.sectors.len()]; self.framecount = self.framecount.max(0); }
        self.skyflatnum = g.skyflatnum;
        self.setup_frame(g, pn);
        // clear clip segs
        self.solidsegs[0] = (-0x7fffffff, -1);
        self.solidsegs[1] = (self.viewwidth, 0x7fffffff);
        self.newend = 2;
        self.ds_p = 0;
        self.clear_planes();
        self.vissprite_p = 0;
        if g.nodes.is_empty() { self.subsector(g, 0); } else { self.render_bsp_node(g, g.nodes.len() as i32 - 1); }
        self.draw_planes(g);
        self.draw_masked(g, pn);
    }

    // ---------------- §7 BSP ----------------
    fn clip_solid_wall_segment(&mut self, g: &Game, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, first, last);
                let mut next = self.newend;
                self.newend += 1;
                if self.newend >= self.solidsegs.len() { self.solidsegs.push((0, 0)); }
                while next != start { self.solidsegs[next] = self.solidsegs[next - 1]; next -= 1; }
                self.solidsegs[next] = (first, last);
                return;
            }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, first, f - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 { return; }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let a = self.solidsegs[next].1 + 1;
            let b = self.solidsegs[next + 1].0 - 1;
            self.store_wall_range(g, a, b);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].1 + 1;
            self.store_wall_range(g, a, last);
            self.solidsegs[start].1 = last;
        }
        // crunch
        if next == start { return; }
        loop {
            let old = next;
            next += 1;
            if old == self.newend { break; }
            start += 1;
            if next >= self.solidsegs.len() { self.solidsegs.push((0, 0)); }
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass_wall_segment(&mut self, g: &Game, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 { self.store_wall_range(g, first, last); return; }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, first, f - 1);
        }
        if last <= self.solidsegs[start].1 { return; }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let a = self.solidsegs[start].1 + 1;
            let b = self.solidsegs[start + 1].0 - 1;
            self.store_wall_range(g, a, b);
            start += 1;
            if last <= self.solidsegs[start].1 { return; }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, a, last);
    }

    fn add_line(&mut self, g: &Game, segi: usize) {
        self.curline = segi;
        let seg = &g.segs[segi];
        let (v1x, v1y) = g.vertexes[seg.v1];
        let (v2x, v2y) = g.vertexes[seg.v2];
        let mut angle1 = self.point_to_angle(v1x, v1y);
        let mut angle2 = self.point_to_angle(v2x, v2y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return; }
        self.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clip2 = self.clipangle.wrapping_mul(2);
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span { return; }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span { return; }
            angle2 = self.clipangle.wrapping_neg();
        }
        let x1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> 19) as usize];
        let x2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> 19) as usize];
        if x1 == x2 { return; }
        self.backsector = seg.backsector;
        let front = &g.sectors[self.frontsector];
        match seg.backsector {
            None => { self.clip_solid_wall_segment(g, x1, x2 - 1); }
            Some(b) => {
                let back = &g.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    self.clip_solid_wall_segment(g, x1, x2 - 1);
                    return;
                }
                if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    self.clip_pass_wall_segment(g, x1, x2 - 1);
                    return;
                }
                if back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic
                    && back.lightlevel == front.lightlevel && g.sides[seg.sidedef].midtexture == 0 {
                    return;
                }
                self.clip_pass_wall_segment(g, x1, x2 - 1);
            }
        }
    }

    fn check_bbox(&self, bx: &[i32; 4]) -> bool {
        const CC: [[usize; 4]; 12] = [[3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0, 0, 0, 0],
                                      [2, 0, 2, 1], [0, 0, 0, 0], [3, 1, 3, 0], [0, 0, 0, 0],
                                      [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0], [0, 0, 0, 0]];
        let boxx = if self.viewx <= bx[BOXLEFT] { 0 } else if self.viewx < bx[BOXRIGHT] { 1 } else { 2 };
        let boxy = if self.viewy >= bx[BOXTOP] { 0 } else if self.viewy > bx[BOXBOTTOM] { 1 } else { 2 };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 { return true; }
        let c = CC[boxpos];
        let x1 = bx[c[0]]; let y1 = bx[c[1]]; let x2 = bx[c[2]]; let y2 = bx[c[3]];
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return true; }
        let clip2 = self.clipangle.wrapping_mul(2);
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span { return false; }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span { return false; }
            angle2 = self.clipangle.wrapping_neg();
        }
        let sx1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> 19) as usize];
        let mut sx2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> 19) as usize];
        if sx1 == sx2 { return false; }
        sx2 -= 1;
        let mut start = 0;
        while self.solidsegs[start].1 < sx2 { start += 1; }
        if sx1 >= self.solidsegs[start].0 && sx2 <= self.solidsegs[start].1 { return false; }
        true
    }

    fn subsector(&mut self, g: &Game, num: usize) {
        let sub = &g.subsectors[num];
        self.frontsector = sub.sector;
        let fs = &g.sectors[sub.sector];
        self.floorplane = if fs.floorheight < self.viewz { Some(self.find_plane(fs.floorheight, fs.floorpic, fs.lightlevel)) } else { None };
        self.ceilingplane = if fs.ceilingheight > self.viewz || fs.ceilingpic == self.skyflatnum {
            Some(self.find_plane(fs.ceilingheight, fs.ceilingpic, fs.lightlevel))
        } else { None };
        self.add_sprites(g, sub.sector);
        let (first, n) = (sub.firstline, sub.numlines);
        for s in first..first + n { self.add_line(g, s); }
    }

    fn render_bsp_node(&mut self, g: &Game, bspnum: i32) {
        if bspnum & 0x8000 != 0 {
            let n = if bspnum == -1 { 0 } else { (bspnum & !0x8000) as usize };
            self.subsector(g, n);
            return;
        }
        let node = &g.nodes[bspnum as usize];
        let side = crate::setup::point_on_node_side(self.viewx, self.viewy, node);
        let c0 = node.children[side] as i32;
        let c1 = node.children[side ^ 1] as i32;
        let bb = node.bbox[side ^ 1];
        self.render_bsp_node(g, c0);
        if self.check_bbox(&bb) { self.render_bsp_node(g, c1); }
    }

    // ---------------- §8 walls ----------------
    fn clip_get(&self, r: ClipRef, x: i32) -> i16 {
        match r {
            ClipRef::None => 0,
            ClipRef::ScreenHeight => self.viewheight as i16,
            ClipRef::NegOne => -1,
            ClipRef::Pool(b) => self.openings[(b + x as isize) as usize],
        }
    }

    fn store_wall_range(&mut self, g: &Game, start: i32, stop: i32) {
        if self.ds_p == MAXDRAWSEGS { return; }
        let seg = &g.segs[self.curline];
        let sidedef = &g.sides[seg.sidedef];
        let linedef = seg.linedef;
        self.mapped_lines.push(linedef);
        let line_flags = g.lines[linedef].flags;

        self.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (self.rw_normalangle.wrapping_sub(self.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 { offsetangle = ANG90; }
        let distangle = ANG90 - offsetangle;
        let (v1x, v1y) = g.vertexes[seg.v1];
        let hyp = self.point_to_dist(v1x, v1y);
        let sinev = finesine((distangle >> 19) as usize);
        self.rw_distance = fixed_mul(hyp, sinev);

        let mut ds = DrawSeg::default();
        ds.x1 = start; self.rw_x = start;
        ds.x2 = stop;
        ds.curline = self.curline;
        self.rw_stopx = stop + 1;
        self.rw_scale = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]));
        ds.scale1 = self.rw_scale;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]));
            self.rw_scalestep = (ds.scale2.wrapping_sub(self.rw_scale)) / (stop - start);
            ds.scalestep = self.rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }
        let front = &g.sectors[self.frontsector];
        self.worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        self.worldbottom = front.floorheight.wrapping_sub(self.viewz);
        self.midtexture = 0; self.toptexture = 0; self.bottomtexture = 0; self.maskedtexture = false;
        ds.maskedtexturecol = ClipRef::None;

        match self.backsector {
            None => {
                self.midtexture = g.gfx.texturetranslation[sidedef.midtexture as usize];
                self.markfloor = true; self.markceiling = true;
                if line_flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(g.gfx.textureheight[sidedef.midtexture as usize]);
                    self.rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    self.rw_midtexturemid = self.worldtop;
                }
                self.rw_midtexturemid = self.rw_midtexturemid.wrapping_add(sidedef.rowoffset);
                ds.silhouette = SIL_BOTTOM | SIL_TOP;
                ds.sprtopclip = ClipRef::ScreenHeight;
                ds.sprbottomclip = ClipRef::NegOne;
                ds.bsilheight = MAXINT;
                ds.tsilheight = MININT;
            }
            Some(b) => {
                let back = &g.sectors[b];
                ds.sprtopclip = ClipRef::None; ds.sprbottomclip = ClipRef::None;
                ds.silhouette = 0;
                if front.floorheight > back.floorheight { ds.silhouette = SIL_BOTTOM; ds.bsilheight = front.floorheight; }
                else if back.floorheight > self.viewz { ds.silhouette = SIL_BOTTOM; ds.bsilheight = MAXINT; }
                if front.ceilingheight < back.ceilingheight { ds.silhouette |= SIL_TOP; ds.tsilheight = front.ceilingheight; }
                else if back.ceilingheight < self.viewz { ds.silhouette |= SIL_TOP; ds.tsilheight = MININT; }
                if back.ceilingheight <= front.floorheight { ds.sprbottomclip = ClipRef::NegOne; ds.bsilheight = MAXINT; ds.silhouette |= SIL_BOTTOM; }
                if back.floorheight >= front.ceilingheight { ds.sprtopclip = ClipRef::ScreenHeight; ds.tsilheight = MININT; ds.silhouette |= SIL_TOP; }
                self.worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                self.worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == self.skyflatnum && back.ceilingpic == self.skyflatnum { self.worldtop = self.worldhigh; }
                self.markfloor = self.worldlow != self.worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                self.markceiling = self.worldhigh != self.worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    self.markceiling = true; self.markfloor = true;
                }
                if self.worldhigh < self.worldtop {
                    self.toptexture = g.gfx.texturetranslation[sidedef.toptexture as usize];
                    if line_flags & ML_DONTPEGTOP != 0 { self.rw_toptexturemid = self.worldtop; }
                    else {
                        let vtop = back.ceilingheight.wrapping_add(g.gfx.textureheight[sidedef.toptexture as usize]);
                        self.rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if self.worldlow > self.worldbottom {
                    self.bottomtexture = g.gfx.texturetranslation[sidedef.bottomtexture as usize];
                    if line_flags & ML_DONTPEGBOTTOM != 0 { self.rw_bottomtexturemid = self.worldtop; }
                    else { self.rw_bottomtexturemid = self.worldlow; }
                }
                self.rw_toptexturemid = self.rw_toptexturemid.wrapping_add(sidedef.rowoffset);
                self.rw_bottomtexturemid = self.rw_bottomtexturemid.wrapping_add(sidedef.rowoffset);
                if sidedef.midtexture != 0 {
                    self.maskedtexture = true;
                    self.maskedtexturecol = self.lastopening as isize - self.rw_x as isize;
                    ds.maskedtexturecol = ClipRef::Pool(self.maskedtexturecol);
                    self.lastopening += (self.rw_stopx - self.rw_x) as usize;
                }
            }
        }

        self.segtextured = self.midtexture != 0 || self.toptexture != 0 || self.bottomtexture != 0 || self.maskedtexture;
        if self.segtextured {
            let mut offsetangle = self.rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 { offsetangle = offsetangle.wrapping_neg(); }
            if offsetangle > ANG90 { offsetangle = ANG90; }
            let sinea = finesine((offsetangle >> 19) as usize);
            self.rw_offset = fixed_mul(hyp, sinea);
            if self.rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 { self.rw_offset = self.rw_offset.wrapping_neg(); }
            self.rw_offset = self.rw_offset.wrapping_add(sidedef.textureoffset).wrapping_add(seg.offset);
            self.rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(self.rw_normalangle);
            if self.fixedcolormap.is_none() {
                let mut lightnum = (front.lightlevel >> 4) + self.extralight;
                let (v2x, v2y) = g.vertexes[seg.v2];
                if v1y == v2y { lightnum -= 1; } else if v1x == v2x { lightnum += 1; }
                self.walllights = lightnum.clamp(0, 15) as usize;
            }
        }

        if front.floorheight >= self.viewz { self.markfloor = false; }
        if front.ceilingheight <= self.viewz && front.ceilingpic != self.skyflatnum { self.markceiling = false; }

        self.worldtop >>= 4;
        self.worldbottom >>= 4;
        self.topstep = fixed_mul(self.rw_scalestep, self.worldtop).wrapping_neg();
        self.topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(self.worldtop, self.rw_scale));
        self.bottomstep = fixed_mul(self.rw_scalestep, self.worldbottom).wrapping_neg();
        self.bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(self.worldbottom, self.rw_scale));
        if self.backsector.is_some() {
            self.worldhigh >>= 4;
            self.worldlow >>= 4;
            if self.worldhigh < self.worldtop {
                self.pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(self.worldhigh, self.rw_scale));
                self.pixhighstep = fixed_mul(self.rw_scalestep, self.worldhigh).wrapping_neg();
            }
            if self.worldlow > self.worldbottom {
                self.pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(self.worldlow, self.rw_scale));
                self.pixlowstep = fixed_mul(self.rw_scalestep, self.worldlow).wrapping_neg();
            }
        }
        if self.markceiling { let p = self.ceilingplane.unwrap(); self.ceilingplane = Some(self.check_plane(p, self.rw_x, self.rw_stopx - 1)); }
        if self.markfloor { let p = self.floorplane.unwrap(); self.floorplane = Some(self.check_plane(p, self.rw_x, self.rw_stopx - 1)); }

        self.render_seg_loop(g);

        let n = (self.rw_stopx - start) as usize;
        if ((ds.silhouette & SIL_TOP) != 0 || self.maskedtexture) && ds.sprtopclip == ClipRef::None {
            let lo = self.lastopening;
            self.ensure_openings(lo + n);
            for k in 0..n { self.openings[lo + k] = self.ceilingclip[start as usize + k]; }
            ds.sprtopclip = ClipRef::Pool(lo as isize - start as isize);
            self.lastopening += n;
        }
        if ((ds.silhouette & SIL_BOTTOM) != 0 || self.maskedtexture) && ds.sprbottomclip == ClipRef::None {
            let lo = self.lastopening;
            self.ensure_openings(lo + n);
            for k in 0..n { self.openings[lo + k] = self.floorclip[start as usize + k]; }
            ds.sprbottomclip = ClipRef::Pool(lo as isize - start as isize);
            self.lastopening += n;
        }
        if self.maskedtexture && ds.silhouette & SIL_TOP == 0 { ds.silhouette |= SIL_TOP; ds.tsilheight = MININT; }
        if self.maskedtexture && ds.silhouette & SIL_BOTTOM == 0 { ds.silhouette |= SIL_BOTTOM; ds.bsilheight = MAXINT; }
        self.drawsegs[self.ds_p] = ds;
        self.ds_p += 1;
    }

    fn ensure_openings(&mut self, n: usize) {
        if n > self.openings.len() { self.openings.resize(n + 1024, 0); }
    }

    fn render_seg_loop(&mut self, g: &Game) {
        let mut texturecolumn = 0i32;
        while self.rw_x < self.rw_stopx {
            let x = self.rw_x as usize;
            let mut yl = (self.topfrac.wrapping_add(HEIGHTUNIT - 1)) >> 12;
            if yl < self.ceilingclip[x] as i32 + 1 { yl = self.ceilingclip[x] as i32 + 1; }
            if self.markceiling {
                let top = self.ceilingclip[x] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[x] as i32 { bottom = self.floorclip[x] as i32 - 1; }
                if top <= bottom {
                    let p = &mut self.visplanes[self.ceilingplane.unwrap()];
                    p.top[x + 1] = top as u8; p.bottom[x + 1] = bottom as u8;
                }
            }
            let mut yh = self.bottomfrac >> 12;
            if yh >= self.floorclip[x] as i32 { yh = self.floorclip[x] as i32 - 1; }
            if self.markfloor {
                let mut top = yh + 1;
                let bottom = self.floorclip[x] as i32 - 1;
                if top <= self.ceilingclip[x] as i32 { top = self.ceilingclip[x] as i32 + 1; }
                if top <= bottom {
                    let p = &mut self.visplanes[self.floorplane.unwrap()];
                    p.top[x + 1] = top as u8; p.bottom[x + 1] = bottom as u8;
                }
            }
            if self.segtextured {
                let angle = (self.rw_centerangle.wrapping_add(self.xtoviewangle[x])) >> 19;
                let tan = fine_any(angle as i32 - 4096);
                texturecolumn = self.rw_offset.wrapping_sub(fixed_mul(tan, self.rw_distance)) >> 16;
                let mut index = (self.rw_scale as u32 >> 12) as usize;
                if index >= 48 { index = 47; }
                self.dc_colormap = self.wall_light(index);
                self.dc_x = self.rw_x;
                self.dc_iscale = (0xFFFFFFFFu32 / (self.rw_scale as u32)) as i32;
            }
            if self.midtexture != 0 {
                self.dc_yl = yl; self.dc_yh = yh; self.dc_texturemid = self.rw_midtexturemid;
                let (src, pos) = self.get_column(g, self.midtexture, texturecolumn);
                self.draw_column(&src, pos);
                self.ceilingclip[x] = self.viewheight as i16;
                self.floorclip[x] = -1;
            } else {
                if self.toptexture != 0 {
                    let mut mid = self.pixhigh >> 12;
                    self.pixhigh = self.pixhigh.wrapping_add(self.pixhighstep);
                    if mid >= self.floorclip[x] as i32 { mid = self.floorclip[x] as i32 - 1; }
                    if mid >= yl {
                        self.dc_yl = yl; self.dc_yh = mid; self.dc_texturemid = self.rw_toptexturemid;
                        let (src, pos) = self.get_column(g, self.toptexture, texturecolumn);
                        self.draw_column(&src, pos);
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if self.markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }
                if self.bottomtexture != 0 {
                    let mut mid = (self.pixlow.wrapping_add(HEIGHTUNIT - 1)) >> 12;
                    self.pixlow = self.pixlow.wrapping_add(self.pixlowstep);
                    if mid <= self.ceilingclip[x] as i32 { mid = self.ceilingclip[x] as i32 + 1; }
                    if mid <= yh {
                        self.dc_yl = mid; self.dc_yh = yh; self.dc_texturemid = self.rw_bottomtexturemid;
                        let (src, pos) = self.get_column(g, self.bottomtexture, texturecolumn);
                        self.draw_column(&src, pos);
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if self.markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }
                if self.maskedtexture {
                    let i = (self.maskedtexturecol + x as isize) as usize;
                    self.ensure_openings(i + 1);
                    self.openings[i] = texturecolumn as i16;
                }
            }
            self.rw_scale = self.rw_scale.wrapping_add(self.rw_scalestep);
            self.topfrac = self.topfrac.wrapping_add(self.topstep);
            self.bottomfrac = self.bottomfrac.wrapping_add(self.bottomstep);
            self.rw_x += 1;
        }
    }

    fn render_masked_seg_range(&mut self, g: &Game, dsi: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[dsi];
        let seg = &g.segs[ds.curline];
        let front = &g.sectors[seg.frontsector];
        let back = &g.sectors[seg.backsector.unwrap_or(seg.frontsector)];
        let side = &g.sides[seg.sidedef];
        let texnum = g.gfx.texturetranslation[side.midtexture as usize];
        let mut lightnum = (front.lightlevel >> 4) + self.extralight;
        let (v1x, v1y) = g.vertexes[seg.v1];
        let (v2x, v2y) = g.vertexes[seg.v2];
        if v1y == v2y { lightnum -= 1; } else if v1x == v2x { lightnum += 1; }
        self.walllights = lightnum.clamp(0, 15) as usize;
        let walllights = self.walllights;
        let base = match ds.maskedtexturecol { ClipRef::Pool(b) => b, _ => return };
        self.rw_scalestep = ds.scalestep;
        self.spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(self.rw_scalestep));
        for x in x1..=x2 {
            self.mfloorclip[x as usize] = self.clip_get(ds.sprbottomclip, x);
            self.mceilingclip[x as usize] = self.clip_get(ds.sprtopclip, x);
        }
        let mut texturemid = if g.lines[seg.linedef].flags & ML_DONTPEGBOTTOM != 0 {
            let fh = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            fh.wrapping_add(g.gfx.textureheight[texnum as usize]).wrapping_sub(self.viewz)
        } else {
            let ch = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            ch.wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        self.dc_texturemid = texturemid;
        if let Some(fc) = self.fixedcolormap { self.dc_colormap = fc; }
        for x in x1..=x2 {
            self.dc_x = x;
            let idx = (base + x as isize) as usize;
            let col = self.openings[idx];
            if col != MAXSHORT {
                if self.fixedcolormap.is_none() {
                    let mut index = (self.spryscale as u32 >> 12) as usize;
                    if index >= 48 { index = 47; }
                    self.dc_colormap = self.scalelight[walllights][index];
                }
                self.sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(self.dc_texturemid, self.spryscale));
                self.dc_iscale = (0xFFFFFFFFu32 / (self.spryscale as u32)) as i32;
                let (src, pos) = self.get_column(g, texnum, col as i32);
                self.draw_masked_column(&src, pos - 3);
                self.openings[idx] = MAXSHORT;
            }
            self.spryscale = self.spryscale.wrapping_add(self.rw_scalestep);
        }
    }

    // ---------------- §9 ----------------
    fn draw_masked_column(&mut self, src: &Src, column: isize) {
        let basetexturemid = self.dc_texturemid;
        let mut p = column;
        let mut guard = 0;
        loop {
            let topdelta = src.at(p);
            if topdelta == 0xFF { break; }
            if src.composite && (p < -3 || p as usize >= src.len) { break; }
            if !src.composite && (p < 0 || p as usize >= src.len) { break; }
            guard += 1;
            if guard > 256 { break; }
            let length = src.at(p + 1) as i32;
            let topscreen = self.sprtopscreen.wrapping_add(self.spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(self.spryscale.wrapping_mul(length));
            self.dc_yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> 16;
            self.dc_yh = (bottomscreen.wrapping_sub(1)) >> 16;
            let x = self.dc_x as usize;
            if self.dc_yh >= self.mfloorclip[x] as i32 { self.dc_yh = self.mfloorclip[x] as i32 - 1; }
            if self.dc_yl <= self.mceilingclip[x] as i32 { self.dc_yl = self.mceilingclip[x] as i32 + 1; }
            if self.dc_yl <= self.dc_yh {
                self.dc_texturemid = basetexturemid.wrapping_sub((topdelta as i32) << 16);
                match self.colfunc {
                    ColFunc::Base => self.draw_column(src, p + 3),
                    ColFunc::Fuzz => self.draw_fuzz_column(),
                    ColFunc::Trans => self.draw_translated_column(src, p + 3),
                }
            }
            p += length as isize + 4;
        }
        self.dc_texturemid = basetexturemid;
    }

    // ---------------- §10 planes ----------------
    fn clear_planes(&mut self) {
        for i in 0..self.viewwidth as usize {
            self.floorclip[i] = self.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.lastvisplane = 0;
        self.lastopening = 0;
        self.cachedheight = [0; SCREENHEIGHT];
        let angle = (self.viewangle.wrapping_sub(ANG90) >> 19) as usize;
        self.basexscale = fixed_div(finecosine(angle), self.centerxfrac);
        self.baseyscale = fixed_div(finesine(angle), self.centerxfrac).wrapping_neg();
    }

    fn new_plane(&mut self) -> usize {
        if self.lastvisplane >= self.visplanes.len() {
            self.visplanes.push(Visplane { height: 0, picnum: 0, lightlevel: 0, minx: 0, maxx: 0, top: [0; SCREENWIDTH + 2], bottom: [0; SCREENWIDTH + 2] });
        }
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        i
    }

    fn find_plane(&mut self, mut height: i32, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == self.skyflatnum { height = 0; lightlevel = 0; }
        for i in 0..self.lastvisplane {
            let c = &self.visplanes[i];
            if height == c.height && picnum == c.picnum && lightlevel == c.lightlevel { return i; }
        }
        if self.lastvisplane == MAXVISPLANES { crate::fatal("R_FindPlane: no more visplanes"); }
        let i = self.new_plane();
        let p = &mut self.visplanes[i];
        p.height = height; p.picnum = picnum; p.lightlevel = lightlevel;
        p.minx = SCREENWIDTH as i32; p.maxx = -1;
        for x in 1..=SCREENWIDTH { p.top[x] = 0xFF; }
        i
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let (intrl, unionl, intrh, unionh);
        {
            let p = &self.visplanes[pl];
            if start < p.minx { intrl = p.minx; unionl = start; } else { unionl = p.minx; intrl = start; }
            if stop > p.maxx { intrh = p.maxx; unionh = stop; } else { unionh = p.maxx; intrh = stop; }
        }
        let mut x = intrl;
        while x <= intrh && self.visplanes[pl].top[(x + 1) as usize] == 0xFF { x += 1; }
        if x > intrh {
            let p = &mut self.visplanes[pl];
            p.minx = unionl; p.maxx = unionh;
            return pl;
        }
        let (h, pic, l) = { let p = &self.visplanes[pl]; (p.height, p.picnum, p.lightlevel) };
        let i = self.new_plane();
        let p = &mut self.visplanes[i];
        p.height = h; p.picnum = pic; p.lightlevel = l;
        p.minx = start; p.maxx = stop;
        for x in 1..=SCREENWIDTH { p.top[x] = 0xFF; }
        i
    }

    fn make_spans(&mut self, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32) {
        while t1 < t2 && t1 <= b1 { let s = self.spanstart[t1 as usize]; self.map_plane(t1, s, x - 1); t1 += 1; }
        while b1 > b2 && b1 >= t1 { let s = self.spanstart[b1 as usize]; self.map_plane(b1, s, x - 1); b1 -= 1; }
        while t2 < t1 && t2 <= b2 { self.spanstart[t2 as usize] = x; t2 += 1; }
        while b2 > b1 && b2 >= t2 { self.spanstart[b2 as usize] = x; b2 -= 1; }
    }

    fn map_plane(&mut self, y: i32, x1: i32, x2: i32) {
        let yi = y as usize;
        let (distance, xstep, ystep);
        if self.planeheight != self.cachedheight[yi] {
            self.cachedheight[yi] = self.planeheight;
            distance = fixed_mul(self.planeheight, self.yslope[yi]);
            self.cacheddistance[yi] = distance;
            xstep = fixed_mul(distance, self.basexscale);
            self.cachedxstep[yi] = xstep;
            ystep = fixed_mul(distance, self.baseyscale);
            self.cachedystep[yi] = ystep;
        } else {
            distance = self.cacheddistance[yi];
            xstep = self.cachedxstep[yi];
            ystep = self.cachedystep[yi];
        }
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]) >> 19) as usize;
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let colormap = if let Some(fc) = self.fixedcolormap { fc } else {
            let mut index = (distance as u32 >> 20) as usize;
            if index >= 128 { index = 127; }
            self.zlight[self.planezlight][index]
        };
        self.draw_span(y, x1, x2, xfrac, yfrac, xstep, ystep, colormap);
    }

    fn draw_planes(&mut self, g: &Game) {
        if self.lastvisplane > MAXVISPLANES { crate::fatal(&format!("R_DrawPlanes: visplane overflow ({})", self.lastvisplane)); }
        if self.lastopening > MAXOPENINGS { crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening)); }
        for pi in 0..self.lastvisplane {
            let (minx, maxx, picnum, height, lightlevel) = {
                let p = &self.visplanes[pi];
                (p.minx, p.maxx, p.picnum, p.height, p.lightlevel)
            };
            if minx > maxx { continue; }
            if picnum == self.skyflatnum {
                self.dc_iscale = self.pspriteiscale >> self.detailshift;
                self.dc_colormap = 0;
                self.dc_texturemid = 100 * FRACUNIT;
                for x in minx..=maxx {
                    let (t, b) = { let p = &self.visplanes[pi]; (p.top[(x + 1) as usize] as i32, p.bottom[(x + 1) as usize] as i32) };
                    self.dc_yl = t; self.dc_yh = b;
                    if self.dc_yl <= self.dc_yh {
                        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x as usize])) >> 22;
                        self.dc_x = x;
                        let (src, pos) = self.get_column(g, g.skytexture, angle as i32);
                        self.draw_column(&src, pos);
                    }
                }
                continue;
            }
            let flump = g.gfx.firstflat + g.gfx.flattranslation[picnum as usize];
            self.ds_source = Some(Self::lump_src(g, flump as usize));
            self.planeheight = height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((lightlevel >> 4) + self.extralight).clamp(0, 15);
            self.planezlight = light as usize;
            {
                let p = &mut self.visplanes[pi];
                p.top[(maxx + 2) as usize] = 0xFF;
                p.top[minx as usize] = 0xFF;
            }
            for x in minx..=maxx + 1 {
                let (t1, b1, t2, b2) = {
                    let p = &self.visplanes[pi];
                    (p.top[x as usize] as i32, p.bottom[x as usize] as i32, p.top[(x + 1) as usize] as i32, p.bottom[(x + 1) as usize] as i32)
                };
                self.make_spans(x, t1, b1, t2, b2);
            }
        }
    }

    // ---------------- §11 things ----------------
    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_vc[sec] == self.framecount { return; }
        self.sector_vc[sec] = self.framecount;
        let lightnum = (g.sectors[sec].lightlevel >> 4) + self.extralight;
        self.spritelights = lightnum.clamp(0, 15) as usize;
        let mut t = g.sectors[sec].thinglist;
        while let Some(m) = t {
            self.project_sprite(g, m);
            t = g.mobjs[m].snext;
        }
    }

    fn new_vissprite(&mut self) -> usize {
        if self.vissprite_p == MAXVISSPRITES { return MAXVISSPRITES; }
        self.vissprite_p += 1;
        self.vissprite_p - 1
    }

    fn project_sprite(&mut self, g: &Game, m: usize) {
        let thing = &g.mobjs[m];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < MINZ { return; }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = (gyt.wrapping_add(gxt)).wrapping_neg();
        if tx.wrapping_abs() > (tz << 2) { return; }
        let sprdef = match g.gfx.sprites.get(thing.sprite as usize) { Some(s) => s, None => return };
        let fr = (thing.frame & FF_FRAMEMASK) as usize;
        let sprframe = match sprdef.frames.get(fr) { Some(f) => *f, None => return };
        let (lump, flip) = if sprframe.rotate != 0 {
            let ang = self.point_to_angle(thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9))) >> 29;
            (sprframe.lump[rot as usize], sprframe.flip[rot as usize])
        } else {
            (sprframe.lump[0], sprframe.flip[0])
        };
        let lu = lump as usize;
        tx = tx.wrapping_sub(g.gfx.spriteoffset[lu]);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> 16;
        if x1 > self.viewwidth { return; }
        tx = tx.wrapping_add(g.gfx.spritewidth[lu]);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> 16) - 1;
        if x2 < 0 { return; }
        let vi = self.new_vissprite();
        let mut vis = VisSprite::default();
        vis.mobjflags = thing.flags;
        vis.scale = xscale << self.detailshift;
        vis.gx = thing.x; vis.gy = thing.y; vis.gz = thing.z;
        vis.gzt = thing.z.wrapping_add(g.gfx.spritetopoffset[lu]);
        vis.texturemid = vis.gzt.wrapping_sub(self.viewz);
        vis.x1 = if x1 < 0 { 0 } else { x1 };
        vis.x2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
        let iscale = fixed_div(FRACUNIT, xscale);
        if flip { vis.startfrac = g.gfx.spritewidth[lu] - 1; vis.xiscale = iscale.wrapping_neg(); }
        else { vis.startfrac = 0; vis.xiscale = iscale; }
        if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
        vis.patch = lump;
        if thing.flags & MF_SHADOW != 0 { vis.colormap = None; }
        else if let Some(fc) = self.fixedcolormap { vis.colormap = Some(fc); }
        else if thing.frame & FF_FULLBRIGHT != 0 { vis.colormap = Some(0); }
        else {
            let mut index = (xscale >> (12 - self.detailshift)) as i32;
            if index >= 48 { index = 47; }
            if index < 0 { index = 0; }
            vis.colormap = Some(self.scalelight[self.spritelights][index as usize]);
        }
        self.vissprites[vi] = vis;
    }

    fn draw_vis_sprite(&mut self, g: &Game, vis: &VisSprite) {
        let lump = (vis.patch + g.gfx.firstspritelump) as usize;
        let src = Self::lump_src(g, lump);
        match vis.colormap {
            None => self.colfunc = ColFunc::Fuzz,
            Some(c) => {
                self.dc_colormap = c;
                if vis.mobjflags & MF_TRANSLATION != 0 {
                    self.colfunc = ColFunc::Trans;
                    self.dc_translation = (((vis.mobjflags & MF_TRANSLATION) >> MF_TRANSSHIFT) - 1) as usize;
                }
            }
        }
        self.dc_iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        self.dc_texturemid = vis.texturemid;
        let mut frac = vis.startfrac;
        self.spryscale = vis.scale;
        self.sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(self.dc_texturemid, self.spryscale));
        let width = src.at(0) as i32 | ((src.at(1) as i32) << 8);
        for x in vis.x1..=vis.x2 {
            self.dc_x = x;
            let texturecolumn = frac >> 16;
            if texturecolumn < 0 || texturecolumn >= width {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let o = 8 + 4 * texturecolumn as isize;
            let colofs = (src.at(o) as u32 | (src.at(o + 1) as u32) << 8 | (src.at(o + 2) as u32) << 16 | (src.at(o + 3) as u32) << 24) as isize;
            self.draw_masked_column(&src, colofs);
            frac = frac.wrapping_add(vis.xiscale);
        }
        self.colfunc = ColFunc::Base;
    }

    fn draw_sprite(&mut self, g: &Game, spr: &VisSprite) {
        for x in spr.x1..=spr.x2 { self.clipbot[x as usize] = -2; self.cliptop[x as usize] = -2; }
        let mut di = self.ds_p;
        while di > 0 {
            di -= 1;
            let ds = self.drawsegs[di];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol == ClipRef::None) { continue; }
            let r1 = if ds.x1 < spr.x1 { spr.x1 } else { ds.x1 };
            let r2 = if ds.x2 > spr.x2 { spr.x2 } else { ds.x2 };
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let seg = &g.segs[ds.curline];
            if scale < spr.scale || (lowscale < spr.scale && point_on_seg_side(g, spr.gx, spr.gy, seg) == 0) {
                if ds.maskedtexturecol != ClipRef::None { self.render_masked_seg_range(g, di, r1, r2); }
                continue;
            }
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight { sil &= !SIL_BOTTOM; }
            if spr.gzt <= ds.tsilheight { sil &= !SIL_TOP; }
            if sil == 1 {
                for x in r1..=r2 { if self.clipbot[x as usize] == -2 { self.clipbot[x as usize] = self.clip_get(ds.sprbottomclip, x); } }
            } else if sil == 2 {
                for x in r1..=r2 { if self.cliptop[x as usize] == -2 { self.cliptop[x as usize] = self.clip_get(ds.sprtopclip, x); } }
            } else if sil == 3 {
                for x in r1..=r2 {
                    if self.clipbot[x as usize] == -2 { self.clipbot[x as usize] = self.clip_get(ds.sprbottomclip, x); }
                    if self.cliptop[x as usize] == -2 { self.cliptop[x as usize] = self.clip_get(ds.sprtopclip, x); }
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xi = x as usize;
            if self.clipbot[xi] == -2 { self.clipbot[xi] = self.viewheight as i16; }
            if self.cliptop[xi] == -2 { self.cliptop[xi] = -1; }
            self.mfloorclip[xi] = self.clipbot[xi];
            self.mceilingclip[xi] = self.cliptop[xi];
        }
        self.draw_vis_sprite(g, spr);
    }

    fn draw_masked(&mut self, g: &Game, pn: usize) {
        // stable sort by ascending scale
        let mut order: Vec<usize> = (0..self.vissprite_p).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for i in order {
            let spr = self.vissprites[i];
            if spr.x1 > spr.x2 { continue; }
            self.draw_sprite(g, &spr);
        }
        let mut di = self.ds_p;
        while di > 0 {
            di -= 1;
            if self.drawsegs[di].maskedtexturecol != ClipRef::None {
                let (a, b) = (self.drawsegs[di].x1, self.drawsegs[di].x2);
                self.render_masked_seg_range(g, di, a, b);
            }
        }
        self.draw_player_sprites(g, pn);
    }

    fn draw_player_sprites(&mut self, g: &Game, pn: usize) {
        let p = &g.players[pn];
        let mo = p.mo.unwrap();
        let sec = g.sector_of(mo);
        let lightnum = (g.sectors[sec].lightlevel >> 4) + self.extralight;
        self.spritelights = lightnum.clamp(0, 15) as usize;
        for x in 0..self.viewwidth as usize { self.mfloorclip[x] = self.viewheight as i16; self.mceilingclip[x] = -1; }
        for i in 0..2 {
            let psp = p.psprites[i];
            let st = match psp.state { Some(s) => s, None => continue };
            let state = &g.states[st];
            let sprdef = &g.gfx.sprites[state.sprite as usize];
            let sprframe = match sprdef.frames.get((state.frame & FF_FRAMEMASK) as usize) { Some(f) => *f, None => continue };
            let lump = sprframe.lump[0];
            let flip = sprframe.flip[0];
            let lu = lump as usize;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT).wrapping_sub(g.gfx.spriteoffset[lu]);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> 16;
            if x1 > self.viewwidth { continue; }
            tx = tx.wrapping_add(g.gfx.spritewidth[lu]);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> 16) - 1;
            if x2 < 0 { continue; }
            let mut vis = VisSprite::default();
            vis.mobjflags = 0;
            vis.texturemid = (100 << 16) + FRACUNIT / 2 - (psp.sy.wrapping_sub(g.gfx.spritetopoffset[lu]));
            vis.x1 = if x1 < 0 { 0 } else { x1 };
            vis.x2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
            vis.scale = self.pspritescale << self.detailshift;
            if flip { vis.xiscale = -self.pspriteiscale; vis.startfrac = g.gfx.spritewidth[lu] - 1; }
            else { vis.xiscale = self.pspriteiscale; vis.startfrac = 0; }
            if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
            vis.patch = lump;
            let inv = p.powers[PW_INVISIBILITY];
            if inv > 4 * 32 || inv & 8 != 0 { vis.colormap = None; }
            else if let Some(fc) = self.fixedcolormap { vis.colormap = Some(fc); }
            else if state.frame & FF_FULLBRIGHT != 0 { vis.colormap = Some(0); }
            else { vis.colormap = Some(self.scalelight[self.spritelights][47]); }
            self.draw_vis_sprite(g, &vis);
        }
    }

    // ---------------- §12 drawers ----------------
    #[inline]
    fn scr_ofs(&self, y: i32, x: i32) -> usize {
        ((y + self.viewwindowy) as usize) * SCREENWIDTH + (self.viewwindowx + x) as usize
    }

    fn draw_column(&mut self, src: &Src, pos: isize) {
        let count = self.dc_yh - self.dc_yl;
        if count < 0 { return; }
        let cm = self.dc_colormap;
        let fracstep = self.dc_iscale;
        let mut frac = self.dc_texturemid.wrapping_add((self.dc_yl - self.centery).wrapping_mul(fracstep));
        if self.detailshift == 0 {
            let mut dest = self.scr_ofs(self.dc_yl, self.dc_x);
            let scr = &mut self.screens[0];
            for _ in 0..=count {
                let t = src.at(pos + ((frac >> 16) & 127) as isize);
                scr[dest] = self.colormaps[cm + t as usize];
                dest += SCREENWIDTH;
                frac = frac.wrapping_add(fracstep);
            }
        } else {
            let mut dest = self.scr_ofs(self.dc_yl, self.dc_x << 1);
            let scr = &mut self.screens[0];
            for _ in 0..=count {
                let t = src.at(pos + ((frac >> 16) & 127) as isize);
                let c = self.colormaps[cm + t as usize];
                scr[dest] = c; scr[dest + 1] = c;
                dest += SCREENWIDTH;
                frac = frac.wrapping_add(fracstep);
            }
        }
    }

    fn draw_translated_column(&mut self, src: &Src, pos: isize) {
        let count = self.dc_yh - self.dc_yl;
        if count < 0 { return; }
        let cm = self.dc_colormap;
        let tr = self.dc_translation;
        let fracstep = self.dc_iscale;
        let mut frac = self.dc_texturemid.wrapping_add((self.dc_yl - self.centery).wrapping_mul(fracstep));
        let low = self.detailshift != 0;
        let mut dest = if low { self.scr_ofs(self.dc_yl, self.dc_x << 1) } else { self.scr_ofs(self.dc_yl, self.dc_x) };
        // translation tables (ch09 §4.4)
        for _ in 0..=count {
            let t = src.at(pos + (frac >> 16) as isize);
            let tt = if (0x70..=0x7f).contains(&t) { [0x60u8, 0x40, 0x20][tr] + (t & 15) } else { t };
            let c = self.colormaps[cm + tt as usize];
            self.screens[0][dest] = c;
            if low { self.screens[0][dest + 1] = c; }
            dest += SCREENWIDTH;
            frac = frac.wrapping_add(fracstep);
        }
    }

    fn draw_fuzz_column(&mut self) {
        if self.dc_yl == 0 { self.dc_yl = 1; }
        if self.dc_yh == self.viewheight - 1 { self.dc_yh = self.viewheight - 2; }
        let count = self.dc_yh - self.dc_yl;
        if count < 0 { return; }
        let low = self.detailshift != 0;
        let mut dest = if low { self.scr_ofs(self.dc_yl, self.dc_x << 1) } else { self.scr_ofs(self.dc_yl, self.dc_x) } as isize;
        let scr = &mut self.screens[0];
        for _ in 0..=count {
            let off = FUZZOFFSET[self.fuzzpos];
            let s = scr[(dest + off) as usize];
            scr[dest as usize] = self.colormaps[6 * 256 + s as usize];
            if low {
                let s2 = scr[(dest + 1 + off) as usize];
                scr[dest as usize + 1] = self.colormaps[6 * 256 + s2 as usize];
            }
            self.fuzzpos += 1;
            if self.fuzzpos == 50 { self.fuzzpos = 0; }
            dest += SCREENWIDTH as isize;
        }
    }

    fn draw_span(&mut self, y: i32, x1: i32, x2: i32, xfrac: i32, yfrac: i32, xstep: i32, ystep: i32, cm: usize) {
        let src = self.ds_source.as_ref().unwrap();
        let mut position: u32 = (((xfrac as u32) << 10) & 0xFFFF0000) | (((yfrac >> 6) as u32) & 0x0000FFFF);
        let step: u32 = (((xstep as u32) << 10) & 0xFFFF0000) | (((ystep >> 6) as u32) & 0x0000FFFF);
        let count = x2 - x1;
        if count < 0 { return; }
        let low = self.detailshift != 0;
        let mut dest = if low { self.scr_ofs(y, x1 << 1) } else { self.scr_ofs(y, x1) };
        for _ in 0..=count {
            let ytemp = (position >> 4) & 0x0FC0;
            let xtemp = position >> 26;
            let spot = (xtemp | ytemp) as isize;
            let c = self.colormaps[cm + src.at(spot) as usize];
            self.screens[0][dest] = c;
            if low { self.screens[0][dest + 1] = c; dest += 2; } else { dest += 1; }
            position = position.wrapping_add(step);
        }
    }

    // ---------------- §13 border ----------------
    pub fn fill_back_screen(&mut self, g: &Game) {
        if self.scaledviewwidth == 320 { return; }
        let name = if g.gamemode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" };
        let flat = g.wad.lump_by_name(name).to_vec();
        for y in 0..168 {
            for x in 0..320 {
                self.screens[1][y * 320 + x] = flat.get((y & 63) * 64 + (x & 63)).copied().unwrap_or(0);
            }
        }
        let (vx, vy, sw, vh) = (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight);
        let p = |n: &str| g.wad.lump_by_name(n).to_vec();
        let (t, b, l, r) = (p("BRDR_T"), p("BRDR_B"), p("BRDR_L"), p("BRDR_R"));
        let mut x = 0;
        while x < sw { crate::v_video::draw_patch(&mut self.screens[1], vx + x, vy - 8, &t); x += 8; }
        x = 0;
        while x < sw { crate::v_video::draw_patch(&mut self.screens[1], vx + x, vy + vh, &b); x += 8; }
        let mut y = 0;
        while y < vh { crate::v_video::draw_patch(&mut self.screens[1], vx - 8, vy + y, &l); y += 8; }
        y = 0;
        while y < vh { crate::v_video::draw_patch(&mut self.screens[1], vx + sw, vy + y, &r); y += 8; }
        crate::v_video::draw_patch(&mut self.screens[1], vx - 8, vy - 8, &p("BRDR_TL"));
        crate::v_video::draw_patch(&mut self.screens[1], vx + sw, vy - 8, &p("BRDR_TR"));
        crate::v_video::draw_patch(&mut self.screens[1], vx - 8, vy + vh, &p("BRDR_BL"));
        crate::v_video::draw_patch(&mut self.screens[1], vx + sw, vy + vh, &p("BRDR_BR"));
    }

    pub fn video_erase(&mut self, ofs: usize, n: usize) {
        let (s0, rest) = self.screens.split_at_mut(1);
        s0[0][ofs..ofs + n].copy_from_slice(&rest[0][ofs..ofs + n]);
    }

    pub fn draw_view_border(&mut self) {
        if self.scaledviewwidth == 320 { return; }
        let top = ((168 - self.viewheight) / 2) as usize;
        let side = ((320 - self.scaledviewwidth) / 2) as usize;
        self.video_erase(0, top * 320 + side);
        let mut ofs = (self.viewheight as usize + top) * 320 - side;
        self.video_erase(ofs, top * 320 + side);
        ofs = top * 320 + 320 - side;
        for _ in 1..self.viewheight {
            self.video_erase(ofs, 2 * side);
            ofs += 320;
        }
    }
}

fn point_on_seg_side(g: &Game, x: i32, y: i32, seg: &Seg) -> i32 {
    let (lx, ly) = g.vertexes[seg.v1];
    let (l2x, l2y) = g.vertexes[seg.v2];
    let ldx = l2x.wrapping_sub(lx);
    let ldy = l2y.wrapping_sub(ly);
    if ldx == 0 { return if x <= lx { (ldy > 0) as i32 } else { (ldy < 0) as i32 }; }
    if ldy == 0 { return if y <= ly { (ldx < 0) as i32 } else { (ldx > 0) as i32 }; }
    let dx = x.wrapping_sub(lx);
    let dy = y.wrapping_sub(ly);
    if (ldy ^ ldx ^ dx ^ dy) as u32 & 0x80000000 != 0 {
        return if (ldy ^ dx) as u32 & 0x80000000 != 0 { 1 } else { 0 };
    }
    let left = fixed_mul(ldy >> 16, dx);
    let right = fixed_mul(dy, ldx >> 16);
    if right < left { 0 } else { 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_tables() {
        let g = Game::default();
        for (blocks, vw, fl) in [(11, 320, 10477766), (9, 288, 9429989)] {
            let mut r = Renderer::new(&g, blocks, 0);
            r.execute_set_view_size();
            assert_eq!(r.viewwidth, vw);
            assert_eq!(fixed_div(r.centerxfrac, FINETANGENT[3072]), fl);
            assert_eq!(r.clipangle, 0x20080000);
            assert_eq!(r.xtoviewangle[vw as usize], 0xDFF80000);
            assert_eq!(r.xtoviewangle[r.centerx as usize], 0);
        }
        let mut r = Renderer::new(&g, 10, 1);
        r.execute_set_view_size();
        assert_eq!(r.viewwidth, 160);
        assert_eq!(r.clipangle, 0x20080000);
        let mut r = Renderer::new(&g, 11, 0);
        r.execute_set_view_size();
        assert_eq!(r.zlight[15][0], 0);
        assert_eq!(r.zlight[0][127], 31 * 256);
        assert_eq!(r.zlight[8][9], 20 * 256);
        let z: Vec<usize> = [0, 4, 9, 19, 39, 127].iter().map(|&j| r.zlight[10][j] / 256).collect();
        assert_eq!(z, vec![0, 4, 12, 16, 18, 20]);
        assert_eq!(r.scalelight[10][0], 20 * 256);
        assert_eq!(r.scalelight[10][47], 0);
    }
}
