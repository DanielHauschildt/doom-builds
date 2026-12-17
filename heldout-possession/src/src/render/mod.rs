//! Chapter 09 — the 3D picture. OWNER: agent C. Doesn't depend on SDL.
//!
//! Usage per picture (agent D composes the whole screen, ch10 §0.4):
//! 1. `renderer.begin_frame()` at the start of each picture: applies a pending view size change (returns true if it
//!    changed; then the border counter becomes 3 and the background screen must be refilled with `fill_back_screen`).
//! 2. `let vp = Renderer::view_params(&w, player); renderer.render_player_view(&w, &vp, &mut video);`
//! 3. Lines drawn this picture are in `renderer.mapped_lines`; the caller (holding `&mut World`) should call
//!    `renderer.apply_mapped(&mut w.level)` to set their *seen* flag (ch09 §5.1).
//! 4. Border (§14.1): `fill_back_screen` / `draw_view_border` / `video_erase`; melt (§14.2): `Melt`.
#![allow(clippy::too_many_arguments)]
pub mod border;
pub mod data;
pub mod testbed;

#[allow(unused_imports)]
pub use border::Melt;

use crate::assets::Assets;
use crate::fixed::*;
use crate::game::{PspDef, World, PW_INVISIBILITY};
use crate::info::{Info, FF_FRAMEMASK, FF_FULLBRIGHT, MF_SHADOW, MF_TRANSLATION, MF_TRANSSHIFT};
use crate::level::{Level, Node, Seg, ML_DONTPEGBOTTOM, ML_DONTPEGTOP, ML_MAPPED, NF_SUBSECTOR};
use crate::video::{Video, SCREENHEIGHT, SCREENWIDTH};
use crate::wad::{fatal, Wad};
use data::RenderData;

const SBARHEIGHT: i32 = 32;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const MAXSEGS: usize = 32;
const LIGHTLEVELS: usize = 16;
const MAXLIGHTSCALE: usize = 48;
const MAXLIGHTZ: usize = 128;
const MINZ: Fixed = 4 * FRACUNIT;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const FUZZTABLE: usize = 50;
const FUZZ: [i32; FUZZTABLE] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1,
    1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

/// What the eye sees from (ch09 §3, VARIANT §8).
#[derive(Clone, Copy, Debug, Default)]
pub struct ViewParams {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    pub extralight: i32,
    pub fixedcolormap: i32,
    /// object at the eye, not drawn (the body, or the host)
    pub viewer: Option<usize>,
    /// weapon pictures to draw, None while possessing (VARIANT §8)
    pub psprites: Option<[PspDef; 2]>,
    /// the viewed player's number (for colors of the weapon, shadow etc.)
    pub player: usize,
}

#[derive(Clone, Copy, Default)]
struct ClipRange {
    first: i32,
    last: i32,
}

/// Where the clip values of a stretch are.
#[derive(Clone, Copy, PartialEq)]
enum Clip {
    None,
    NegOne,
    ScreenHeight,
    /// value at column x is openings[base + x]
    Open(isize),
}

#[derive(Clone, Copy)]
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
    sprtopclip: Clip,
    sprbottomclip: Clip,
    /// masked texture columns: openings[base + x]
    maskedtexturecol: Option<isize>,
}

struct Visplane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    /// index x+1 (pads at 0 and 321)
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
    lump: usize,
    /// None = shadow; else light table number
    colormap: Option<usize>,
    mobjflags: u32,
}

/// Per-stretch values of R_StoreWallRange / R_RenderSegLoop.
#[derive(Default)]
struct SegCtx {
    normalangle: Angle,
    distance: Fixed,
    offset: Fixed,
    centerangle: Angle,
    midtexture: i32,
    toptexture: i32,
    bottomtexture: i32,
    maskedtexture: bool,
    segtextured: bool,
    markfloor: bool,
    markceiling: bool,
    midtexturemid: Fixed,
    toptexturemid: Fixed,
    bottomtexturemid: Fixed,
    walllight: usize,
}

/// One column to draw (dc_* of the original).
struct Col<'a> {
    x: i32,
    yl: i32,
    yh: i32,
    iscale: Fixed,
    texturemid: Fixed,
    src: &'a [u8],
    base: isize,
    cmap: &'a [u8],
}

pub struct Renderer {
    pub data: RenderData,
    pending: Option<(i32, i32)>,
    setblocks: i32,
    setdetail: i32,
    // ---- view size (ch09 §2) ----
    /// view columns W
    pub viewwidth: i32,
    /// screen columns V
    pub scaledviewwidth: i32,
    /// rows H
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub detailshift: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    scalelight: [[usize; MAXLIGHTSCALE]; LIGHTLEVELS],
    zlight: [[usize; MAXLIGHTZ]; LIGHTLEVELS],
    // ---- frame ----
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: Option<usize>,
    skyflatnum: i32,
    skytexture: i32,
    solidsegs: Vec<ClipRange>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    visplanes: Vec<Box<Visplane>>,
    numvisplanes: usize,
    floorclip: [i16; SCREENWIDTH],
    ceilingclip: [i16; SCREENWIDTH],
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    vissprites: Vec<VisSprite>,
    numvissprites: usize,
    sector_frame: Vec<u32>,
    framecount: u32,
    basexscale: Fixed,
    baseyscale: Fixed,
    spanstart: [i32; 256],
    /// shadow pattern position (never reset, ch09 §12.1)
    fuzzpos: usize,
    /// lines drawn in the last picture (to get the *seen* flag)
    pub mapped_lines: Vec<usize>,
    texturetranslation: Vec<i32>,
    flattranslation: Vec<i32>,
}

impl Renderer {
    /// Build textures, sprites and tables. View size 9, high detail until `set_view_size`.
    pub fn new(wad: &Wad, assets: &Assets, info: &Info) -> Renderer {
        let mut r = Renderer {
            data: RenderData::new(wad, assets, info),
            pending: None,
            setblocks: 9,
            setdetail: 0,
            viewwidth: 0,
            scaledviewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            detailshift: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            viewangletox: vec![0; FINEANGLES / 2],
            xtoviewangle: vec![0; SCREENWIDTH + 1],
            clipangle: 0,
            yslope: vec![0; SCREENHEIGHT],
            distscale: vec![0; SCREENWIDTH],
            pspritescale: 0,
            pspriteiscale: 0,
            scalelight: [[0; MAXLIGHTSCALE]; LIGHTLEVELS],
            zlight: [[0; MAXLIGHTZ]; LIGHTLEVELS],
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: None,
            skyflatnum: 0,
            skytexture: 0,
            solidsegs: vec![ClipRange::default(); 64],
            newend: 0,
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            openings: Vec::with_capacity(MAXOPENINGS),
            visplanes: Vec::new(),
            numvisplanes: 0,
            floorclip: [0; SCREENWIDTH],
            ceilingclip: [0; SCREENWIDTH],
            floorplane: None,
            ceilingplane: None,
            vissprites: Vec::with_capacity(MAXVISSPRITES),
            numvissprites: 0,
            sector_frame: Vec::new(),
            framecount: 0,
            basexscale: 0,
            baseyscale: 0,
            spanstart: [0; 256],
            fuzzpos: 0,
            mapped_lines: Vec::new(),
            texturetranslation: Vec::new(),
            flattranslation: Vec::new(),
        };
        // R_InitLightTables: zlight
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2 * 32 / LIGHTLEVELS) as i32;
            for j in 0..MAXLIGHTZ {
                let scale = fixed_div((SCREENWIDTH as i32 / 2) * FRACUNIT, ((j as i32) + 1) << 20) >> 12;
                let level = (startmap - scale / 2).clamp(0, 31);
                r.zlight[i][j] = level as usize;
            }
        }
        r.execute_set_view_size();
        r
    }

    /// Request a view size (3..11) and detail (0 high, 1 low). Takes effect at the next `begin_frame` (ch09 §2).
    pub fn set_view_size(&mut self, screenblocks: i32, detail: i32) {
        self.pending = Some((screenblocks, detail));
    }

    /// Start of a picture: applies a pending size change. Returns true if one was applied
    /// (the caller then refills the background with `fill_back_screen` and sets the border counter to 3).
    pub fn begin_frame(&mut self) -> bool {
        if let Some((b, d)) = self.pending.take() {
            self.setblocks = b;
            self.setdetail = d;
            self.execute_set_view_size();
            return true;
        }
        false
    }

    /// Current view size setting (3..11) and detail.
    pub fn view_size(&self) -> (i32, i32) {
        (self.setblocks, self.setdetail)
    }

    /// R_ExecuteSetViewSize.
    fn execute_set_view_size(&mut self) {
        let setblocks = self.setblocks;
        if setblocks == 11 {
            self.scaledviewwidth = SCREENWIDTH as i32;
            self.viewheight = SCREENHEIGHT as i32;
        } else {
            self.scaledviewwidth = setblocks * 32;
            self.viewheight = (setblocks * 168 / 10) & !7;
        }
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        self.projection = self.centerxfrac;
        // R_InitBuffer
        self.viewwindowx = (SCREENWIDTH as i32 - self.scaledviewwidth) >> 1;
        self.viewwindowy =
            if self.scaledviewwidth == SCREENWIDTH as i32 { 0 } else { (SCREENHEIGHT as i32 - SBARHEIGHT - self.viewheight) >> 1 };
        // R_InitTextureMapping
        let focallength = fixed_div(self.centerxfrac, finetangent((FINEANGLES / 4 + 2048 / 2) as i32));
        for i in 0..FINEANGLES / 2 {
            let ft = finetangent(i as i32);
            let t = if ft > FRACUNIT * 2 {
                -1
            } else if ft < -FRACUNIT * 2 {
                self.viewwidth + 1
            } else {
                let t = fixed_mul(ft, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(-1, self.viewwidth + 1)
            };
            self.viewangletox[i] = t;
        }
        for x in 0..=self.viewwidth {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..FINEANGLES / 2 {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == self.viewwidth + 1 {
                self.viewangletox[i] = self.viewwidth;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * self.viewwidth / SCREENWIDTH as i32;
        self.pspriteiscale = FRACUNIT * SCREENWIDTH as i32 / self.viewwidth;
        for i in 0..self.viewheight {
            let dy = ((i - self.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            self.yslope[i as usize] = fixed_div((self.viewwidth << self.detailshift) / 2 * FRACUNIT, dy.abs());
        }
        for i in 0..self.viewwidth as usize {
            let cosadj = finecosine(fine(self.xtoviewangle[i])).abs();
            self.distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2 * 32 / LIGHTLEVELS) as i32;
            for j in 0..MAXLIGHTSCALE as i32 {
                let level = startmap - j * SCREENWIDTH as i32 / (self.viewwidth << self.detailshift) / 2;
                self.scalelight[i][j as usize] = level.clamp(0, 31) as usize;
            }
        }
    }

    /// The view of a player (ch09 §3 with VARIANT §8).
    pub fn view_params(w: &World, player: usize) -> ViewParams {
        let p = &w.players[player];
        if let Some(h) = p.host {
            let m = w.mo(h);
            let mut z = m.z.wrapping_add(m.height).wrapping_sub(m.height >> 2);
            let lim = m.ceilingz.wrapping_sub(4 * FRACUNIT);
            if z > lim {
                z = lim;
            }
            return ViewParams {
                x: m.x,
                y: m.y,
                z,
                angle: m.angle,
                extralight: 0,
                fixedcolormap: p.fixedcolormap,
                viewer: Some(h),
                psprites: None,
                player,
            };
        }
        let (x, y, angle) = match p.mo {
            Some(id) => {
                let m = w.mo(id);
                (m.x, m.y, m.angle)
            }
            None => (0, 0, 0),
        };
        ViewParams {
            x,
            y,
            z: p.viewz,
            angle,
            extralight: p.extralight,
            fixedcolormap: p.fixedcolormap,
            viewer: p.mo,
            psprites: Some(p.psprites),
            player,
        }
    }

    /// Set the *seen* flag of the lines drawn in the last picture.
    pub fn apply_mapped(&mut self, level: &mut Level) {
        for &l in &self.mapped_lines {
            level.lines[l].flags |= ML_MAPPED;
        }
        self.mapped_lines.clear();
    }

    /// Draw the 3D view into `video.screens[0]` (ch09 §13 steps 2 to 6).
    pub fn render_player_view(&mut self, w: &World, vp: &ViewParams, video: &mut Video) {
        let scr = &mut video.screens[0][..];
        self.setup_frame(w, vp);
        // R_ClearClipSegs
        self.solidsegs[0] = ClipRange { first: -0x7fff_ffff, last: -1 };
        self.solidsegs[1] = ClipRange { first: self.viewwidth, last: 0x7fff_ffff };
        self.newend = 2;
        self.drawsegs.clear();
        // R_ClearPlanes
        for i in 0..self.viewwidth as usize {
            self.floorclip[i] = self.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.numvisplanes = 0;
        self.openings.clear();
        let angle = fine(self.viewangle.wrapping_sub(ANG90));
        self.basexscale = fixed_div(finecosine(angle), self.centerxfrac);
        self.baseyscale = fixed_div(finesine(angle), self.centerxfrac).wrapping_neg();
        self.vissprites.clear();
        self.numvissprites = 0;

        let lv = &w.level;
        if lv.nodes.is_empty() {
            self.subsector(w, scr, 0);
        } else {
            self.render_bsp_node(w, scr, lv.nodes.len() - 1);
        }
        if self.openings.len() > MAXOPENINGS {
            fatal(&format!("R_DrawPlanes: opening overflow ({})", self.openings.len()));
        }
        self.draw_planes(scr);
        self.draw_masked(w, vp, scr);
    }

    fn setup_frame(&mut self, w: &World, vp: &ViewParams) {
        self.viewx = vp.x;
        self.viewy = vp.y;
        self.viewz = vp.z;
        self.viewangle = vp.angle;
        self.extralight = vp.extralight;
        self.viewsin = finesine(fine(self.viewangle));
        self.viewcos = finecosine(fine(self.viewangle));
        self.fixedcolormap = if vp.fixedcolormap != 0 { Some(vp.fixedcolormap as usize) } else { None };
        self.skyflatnum = w.skyflatnum;
        self.skytexture = w.sky_texture;
        self.framecount = self.framecount.wrapping_add(1);
        if self.sector_frame.len() != w.level.sectors.len() {
            self.sector_frame = vec![0; w.level.sectors.len()];
            self.framecount = 1;
        }
        self.texturetranslation.clone_from(&w.specs.texturetranslation);
        self.flattranslation.clone_from(&w.specs.flattranslation);
        self.mapped_lines.clear();
    }

    #[inline]
    fn tex_trans(&self, t: i32) -> i32 {
        match self.texturetranslation.get(t as usize) {
            Some(&v) if t >= 0 => v,
            _ => t,
        }
    }
    #[inline]
    fn flat_trans(&self, f: i32) -> i32 {
        match self.flattranslation.get(f as usize) {
            Some(&v) if f >= 0 => v,
            _ => f,
        }
    }
    #[inline]
    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    /// R_PointToDist (ch02 §7).
    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dx == 0 && dy == 0 {
            return 0;
        }
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let idx = ((fixed_div(dy, dx) as u32) >> 5) as usize;
        let angle = tantoangle(idx.min(2048)).wrapping_add(ANG90) >> ANGLETOFINESHIFT;
        fixed_div(dx, finesine(angle as usize))
    }

    // ------------------------------------------------------------ BSP (§5.1)

    fn render_bsp_node(&mut self, w: &World, scr: &mut [u8], bspnum: usize) {
        let mut num = bspnum;
        loop {
            let node = &w.level.nodes[num];
            let side = crate::level::point_on_node_side(self.viewx, self.viewy, node);
            let c = node.children[side];
            if c & NF_SUBSECTOR != 0 {
                self.subsector(w, scr, (c & !NF_SUBSECTOR) as usize);
            } else {
                self.render_bsp_node(w, scr, c as usize);
            }
            let node = &w.level.nodes[num];
            if !self.check_bbox(&node.bbox[side ^ 1]) {
                return;
            }
            let c = node.children[side ^ 1];
            if c & NF_SUBSECTOR != 0 {
                self.subsector(w, scr, (c & !NF_SUBSECTOR) as usize);
                return;
            }
            num = c as usize;
        }
    }

    fn check_bbox(&self, bsp: &[Fixed; 4]) -> bool {
        const CHECK: [[usize; 4]; 11] = [
            [3, 0, 2, 1],
            [3, 0, 2, 0],
            [3, 1, 2, 0],
            [0, 0, 0, 0],
            [2, 0, 2, 1],
            [0, 0, 0, 0],
            [3, 1, 3, 0],
            [0, 0, 0, 0],
            [2, 0, 3, 1],
            [2, 1, 3, 1],
            [2, 1, 3, 0],
        ];
        let boxx = if self.viewx <= bsp[2] {
            0
        } else if self.viewx < bsp[3] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bsp[0] {
            0
        } else if self.viewy > bsp[1] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = CHECK[boxpos];
        let (x1, y1, x2, y2) = (bsp[c[0]], bsp[c[1]], bsp[c[2]], bsp[c[3]]);
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let clip = self.clipangle;
        let mut tspan = angle1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle1 = clip;
        }
        tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle2 = clip.wrapping_neg();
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
        !(sx1 >= self.solidsegs[s].first && sx2 <= self.solidsegs[s].last)
    }

    fn subsector(&mut self, w: &World, scr: &mut [u8], num: usize) {
        let lv = &w.level;
        let Some(sub) = lv.subsectors.get(num) else { fatal(&format!("R_Subsector: ss {num} with numss = {}", lv.subsectors.len())) };
        let fs = lv.sector(sub.sector);
        self.floorplane = if fs.floorheight < self.viewz { Some(self.find_plane(fs.floorheight, fs.floorpic, fs.lightlevel)) } else { None };
        self.ceilingplane = if fs.ceilingheight > self.viewz || fs.ceilingpic == self.skyflatnum {
            Some(self.find_plane(fs.ceilingheight, fs.ceilingpic, fs.lightlevel))
        } else {
            None
        };
        self.add_sprites(w, sub.sector);
        for i in 0..sub.numlines {
            self.add_line(w, scr, sub.firstline + i, sub.sector);
        }
        if self.newend > MAXSEGS {
            fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, w: &World, scr: &mut [u8], segi: usize, frontsec: usize) {
        let lv = &w.level;
        let seg = &lv.segs[segi];
        let v1 = lv.vertexes[seg.v1];
        let v2 = lv.vertexes[seg.v2];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        let rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clip = self.clipangle;
        let mut tspan = angle1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle1 = clip;
        }
        tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle2 = clip.wrapping_neg();
        }
        let x1 = self.viewangletox[fine(angle1.wrapping_add(ANG90))];
        let x2 = self.viewangletox[fine(angle2.wrapping_add(ANG90))];
        if x1 == x2 {
            return;
        }
        let fs = lv.sector(frontsec);
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let bs = lv.sector(b);
                if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
                    true
                } else if bs.ceilingheight != fs.ceilingheight || bs.floorheight != fs.floorheight {
                    false
                } else if bs.ceilingpic == fs.ceilingpic
                    && bs.floorpic == fs.floorpic
                    && bs.lightlevel == fs.lightlevel
                    && lv.sides[seg.sidedef].midtexture == 0
                {
                    return;
                } else {
                    false
                }
            }
        };
        if solid {
            self.clip_solid(w, scr, segi, frontsec, rw_angle1, x1, x2 - 1);
        } else {
            self.clip_pass(w, scr, segi, frontsec, rw_angle1, x1, x2 - 1);
        }
    }

    fn clip_solid(&mut self, w: &World, scr: &mut [u8], seg: usize, fsec: usize, a1: Angle, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(w, scr, seg, fsec, a1, first, last);
                if self.newend + 2 >= self.solidsegs.len() {
                    self.solidsegs.resize(self.solidsegs.len() * 2, ClipRange::default());
                }
                let mut next = self.newend;
                self.newend += 1;
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = ClipRange { first, last };
                return;
            }
            let f = self.solidsegs[start].first;
            self.store_wall_range(w, scr, seg, fsec, a1, first, f - 1);
            self.solidsegs[start].first = first;
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].first - 1 {
            let (a, b) = (self.solidsegs[next].last + 1, self.solidsegs[next + 1].first - 1);
            self.store_wall_range(w, scr, seg, fsec, a1, a, b);
            next += 1;
            if last <= self.solidsegs[next].last {
                self.solidsegs[start].last = self.solidsegs[next].last;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].last + 1;
            self.store_wall_range(w, scr, seg, fsec, a1, a, last);
            self.solidsegs[start].last = last;
        }
        // crunch (with the original's off-by-one: one entry too many remains)
        if next == start {
            return;
        }
        if self.newend + 2 >= self.solidsegs.len() {
            self.solidsegs.resize(self.solidsegs.len() * 2, ClipRange::default());
        }
        loop {
            let n = next;
            next += 1;
            if n == self.newend {
                break;
            }
            start += 1;
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass(&mut self, w: &World, scr: &mut [u8], seg: usize, fsec: usize, a1: Angle, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(w, scr, seg, fsec, a1, first, last);
                return;
            }
            let f = self.solidsegs[start].first;
            self.store_wall_range(w, scr, seg, fsec, a1, first, f - 1);
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        while last >= self.solidsegs[start + 1].first - 1 {
            let (a, b) = (self.solidsegs[start].last + 1, self.solidsegs[start + 1].first - 1);
            self.store_wall_range(w, scr, seg, fsec, a1, a, b);
            start += 1;
            if last <= self.solidsegs[start].last {
                return;
            }
        }
        let a = self.solidsegs[start].last + 1;
        self.store_wall_range(w, scr, seg, fsec, a1, a, last);
    }

    // ------------------------------------------------------------ planes (§6)

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == self.skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        for i in 0..self.numvisplanes {
            let p = &self.visplanes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i;
            }
        }
        self.new_plane(height, picnum, lightlevel, SCREENWIDTH as i32, -1)
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.numvisplanes == MAXVISPLANES {
            fatal("R_FindPlane: no more visplanes");
        }
        if self.numvisplanes == self.visplanes.len() {
            self.visplanes.push(Box::new(Visplane {
                height: 0,
                picnum: 0,
                lightlevel: 0,
                minx: 0,
                maxx: 0,
                top: [0xff; SCREENWIDTH + 2],
                bottom: [0; SCREENWIDTH + 2],
            }));
        }
        let p = &mut self.visplanes[self.numvisplanes];
        p.height = height;
        p.picnum = picnum;
        p.lightlevel = lightlevel;
        p.minx = minx;
        p.maxx = maxx;
        p.top = [0xff; SCREENWIDTH + 2];
        self.numvisplanes += 1;
        self.numvisplanes - 1
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != 0xff {
                break;
            }
            x += 1;
        }
        if x > intrh {
            let p = &mut self.visplanes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let (h, pic, l) = (p.height, p.picnum, p.lightlevel);
        self.new_plane(h, pic, l, start, stop)
    }

    fn draw_planes(&mut self, scr: &mut [u8]) {
        for pi in 0..self.numvisplanes {
            let (minx, maxx, picnum, height, lightlevel) = {
                let p = &self.visplanes[pi];
                (p.minx, p.maxx, p.picnum, p.height, p.lightlevel)
            };
            if minx > maxx {
                continue;
            }
            if picnum == self.skyflatnum {
                let iscale = self.pspriteiscale >> self.detailshift;
                let tex = self.skytexture.max(0) as usize;
                for x in minx..=maxx {
                    let yl = self.visplanes[pi].top[(x + 1) as usize] as i32;
                    let yh = self.visplanes[pi].bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22) as i32;
                        let (b, o) = self.data.column(tex, angle);
                        let c = Col {
                            x,
                            yl,
                            yh,
                            iscale,
                            texturemid: 100 * FRACUNIT,
                            src: &self.data.bufs[b],
                            base: o as isize,
                            cmap: &self.data.colormaps[0..256],
                        };
                        self.draw_column(scr, &c);
                    }
                }
                continue;
            }
            let ft = self.flat_trans(picnum);
            let flat: [u8; 4096] = *self.data.flat(ft);
            let planeheight = height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((lightlevel >> 4) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize;
            {
                let p = &mut self.visplanes[pi];
                p.top[(maxx + 2) as usize] = 0xff;
                p.top[minx as usize] = 0xff;
            }
            let stop = maxx + 1;
            for x in minx..=stop {
                let p = &self.visplanes[pi];
                let t1 = p.top[x as usize] as i32;
                let b1 = p.bottom[x as usize] as i32;
                let t2 = p.top[(x + 1) as usize] as i32;
                let b2 = p.bottom[(x + 1) as usize] as i32;
                self.make_spans(scr, x, t1, b1, t2, b2, planeheight, light, &flat);
            }
        }
    }

    fn make_spans(&mut self, scr: &mut [u8], x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, ph: Fixed, light: usize, flat: &[u8; 4096]) {
        while t1 < t2 && t1 <= b1 {
            self.map_plane(scr, t1, self.spanstart[t1 as usize & 255], x - 1, ph, light, flat);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            self.map_plane(scr, b1, self.spanstart[b1 as usize & 255], x - 1, ph, light, flat);
            b1 -= 1;
        }
        while t2 < t1 && t2 <= b2 {
            self.spanstart[t2 as usize & 255] = x;
            t2 += 1;
        }
        while b2 > b1 && b2 >= t2 {
            self.spanstart[b2 as usize & 255] = x;
            b2 -= 1;
        }
    }

    fn map_plane(&self, scr: &mut [u8], y: i32, x1: i32, x2: i32, ph: Fixed, light: usize, flat: &[u8; 4096]) {
        if y >= self.viewheight || x1 > x2 || x1 < 0 || x2 >= self.viewwidth {
            return;
        }
        let distance = fixed_mul(ph, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cm = match self.fixedcolormap {
            Some(f) => f,
            None => {
                let index = ((distance as u32) >> 20).min(MAXLIGHTZ as u32 - 1) as usize;
                self.zlight[light][index]
            }
        };
        let cmap = &self.data.colormaps[cm * 256..cm * 256 + 256];
        let mut position: u32 = (((xfrac << 10) as u32) & 0xffff_0000) | (((yfrac >> 6) as u32) & 0xffff);
        let step: u32 = (((xstep << 10) as u32) & 0xffff_0000) | (((ystep >> 6) as u32) & 0xffff);
        let sy = (self.viewwindowy + y) as usize;
        if sy >= SCREENHEIGHT {
            return;
        }
        let row = &mut scr[sy * SCREENWIDTH..sy * SCREENWIDTH + SCREENWIDTH];
        let d = self.detailshift as usize;
        let vx = self.viewwindowx as usize;
        for x in x1..=x2 {
            let spot = ((position >> 4) & 0x0fc0) | (position >> 26);
            let c = cmap[flat[spot as usize] as usize];
            let sx = vx + ((x as usize) << d);
            row[sx] = c;
            if d == 1 {
                row[sx + 1] = c;
            }
            position = position.wrapping_add(step);
        }
    }

    // ------------------------------------------------------------ walls (§5.2 to §5.5)

    fn scale_from_global_angle(&self, visangle: Angle, normalangle: Angle, distance: Fixed) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fixed_mul(self.projection, sineb) << self.detailshift;
        let den = fixed_mul(distance, sinea);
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

    fn store_wall_range(&mut self, w: &World, scr: &mut [u8], segi: usize, fsec: usize, rw_angle1: Angle, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let lv = &w.level;
        let seg: &Seg = &lv.segs[segi];
        let side = &lv.sides[seg.sidedef];
        let line = &lv.lines[seg.linedef];
        self.mapped_lines.push(seg.linedef);
        let fs = lv.sector(fsec);
        let bs = seg.backsector.map(|b| lv.sector(b));
        let v1 = lv.vertexes[seg.v1];
        let v2 = lv.vertexes[seg.v2];

        let mut c = SegCtx { normalangle: seg.angle.wrapping_add(ANG90), ..Default::default() };
        let mut offsetangle = (c.normalangle.wrapping_sub(rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sineval = finesine(fine(distangle));
        c.distance = fixed_mul(hyp, sineval);

        let rw_stopx = stop + 1;
        let scale1 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]), c.normalangle, c.distance);
        let (scale2, scalestep) = if stop > start {
            let s2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]), c.normalangle, c.distance);
            (s2, s2.wrapping_sub(scale1) / (stop - start))
        } else {
            (scale1, 0)
        };
        let mut ds = DrawSeg {
            seg: segi,
            x1: start,
            x2: stop,
            scale1,
            scale2,
            scalestep,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: Clip::None,
            sprbottomclip: Clip::None,
            maskedtexturecol: None,
        };
        let mut worldtop = fs.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = fs.floorheight.wrapping_sub(self.viewz);
        let mut worldhigh = 0;
        let mut worldlow = 0;
        match bs {
            None => {
                c.midtexture = self.tex_trans(side.midtexture);
                c.markfloor = true;
                c.markceiling = true;
                c.midtexturemid = if line.flags & ML_DONTPEGBOTTOM != 0 {
                    let th = self.data.textures.get(side.midtexture as usize).map_or(0, |t| t.height_fixed);
                    fs.floorheight.wrapping_add(th).wrapping_sub(self.viewz)
                } else {
                    worldtop
                };
                c.midtexturemid = c.midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::ScreenHeight;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(bs) => {
                if fs.floorheight > bs.floorheight {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = fs.floorheight;
                } else if bs.floorheight > self.viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = i32::MAX;
                }
                if fs.ceilingheight < bs.ceilingheight {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = fs.ceilingheight;
                } else if bs.ceilingheight < self.viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = i32::MIN;
                }
                if bs.ceilingheight <= fs.floorheight {
                    ds.sprbottomclip = Clip::NegOne;
                    ds.bsilheight = i32::MAX;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if bs.floorheight >= fs.ceilingheight {
                    ds.sprtopclip = Clip::ScreenHeight;
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = bs.ceilingheight.wrapping_sub(self.viewz);
                worldlow = bs.floorheight.wrapping_sub(self.viewz);
                if fs.ceilingpic == self.skyflatnum && bs.ceilingpic == self.skyflatnum {
                    worldtop = worldhigh;
                }
                c.markfloor = worldlow != worldbottom || bs.floorpic != fs.floorpic || bs.lightlevel != fs.lightlevel;
                c.markceiling = worldhigh != worldtop || bs.ceilingpic != fs.ceilingpic || bs.lightlevel != fs.lightlevel;
                if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
                    c.markceiling = true;
                    c.markfloor = true;
                }
                if worldhigh < worldtop {
                    c.toptexture = self.tex_trans(side.toptexture);
                    c.toptexturemid = if line.flags & ML_DONTPEGTOP != 0 {
                        worldtop
                    } else {
                        let th = self.data.textures.get(side.toptexture as usize).map_or(0, |t| t.height_fixed);
                        bs.ceilingheight.wrapping_add(th).wrapping_sub(self.viewz)
                    };
                }
                if worldlow > worldbottom {
                    c.bottomtexture = self.tex_trans(side.bottomtexture);
                    c.bottomtexturemid = if line.flags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
                }
                c.toptexturemid = c.toptexturemid.wrapping_add(side.rowoffset);
                c.bottomtexturemid = c.bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    c.maskedtexture = true;
                    let base = self.openings.len() as isize - start as isize;
                    ds.maskedtexturecol = Some(base);
                    self.openings.resize(self.openings.len() + (rw_stopx - start) as usize, 0);
                }
            }
        }
        c.segtextured = c.midtexture != 0 || c.toptexture != 0 || c.bottomtexture != 0 || c.maskedtexture;
        if c.segtextured {
            let mut offsetangle = c.normalangle.wrapping_sub(rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine(fine(offsetangle));
            c.offset = fixed_mul(hyp, sineval);
            if c.normalangle.wrapping_sub(rw_angle1) < ANG180 {
                c.offset = c.offset.wrapping_neg();
            }
            c.offset = c.offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            c.centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(c.normalangle);
            if self.fixedcolormap.is_none() {
                let mut lightnum = (fs.lightlevel >> 4) + self.extralight;
                if v1.y == v2.y {
                    lightnum -= 1;
                } else if v1.x == v2.x {
                    lightnum += 1;
                }
                c.walllight = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
            }
        }
        if fs.floorheight >= self.viewz {
            c.markfloor = false;
        }
        if fs.ceilingheight <= self.viewz && fs.ceilingpic != self.skyflatnum {
            c.markceiling = false;
        }
        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fixed_mul(scalestep, worldtop).wrapping_neg();
        let mut topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, scale1));
        let bottomstep = fixed_mul(scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, scale1));
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if bs.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, scale1));
                pixhighstep = fixed_mul(scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, scale1));
                pixlowstep = fixed_mul(scalestep, worldlow).wrapping_neg();
            }
        }
        if c.markceiling {
            if let Some(cp) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(cp, start, rw_stopx - 1));
            }
        }
        if c.markfloor {
            if let Some(fp) = self.floorplane {
                self.floorplane = Some(self.check_plane(fp, start, rw_stopx - 1));
            }
        }

        // R_RenderSegLoop
        let mut rw_scale = scale1;
        let cp = self.ceilingplane;
        let fp = self.floorplane;
        for x in start..rw_stopx {
            let xi = x as usize;
            let mut yl = (topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < self.ceilingclip[xi] as i32 + 1 {
                yl = self.ceilingclip[xi] as i32 + 1;
            }
            if c.markceiling {
                let top = self.ceilingclip[xi] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[xi] as i32 {
                    bottom = self.floorclip[xi] as i32 - 1;
                }
                if top <= bottom {
                    if let Some(cp) = cp {
                        self.visplanes[cp].top[xi + 1] = top as u8;
                        self.visplanes[cp].bottom[xi + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = bottomfrac >> HEIGHTBITS;
            if yh >= self.floorclip[xi] as i32 {
                yh = self.floorclip[xi] as i32 - 1;
            }
            if c.markfloor {
                let mut top = yh + 1;
                let bottom = self.floorclip[xi] as i32 - 1;
                if top <= self.ceilingclip[xi] as i32 {
                    top = self.ceilingclip[xi] as i32 + 1;
                }
                if top <= bottom {
                    if let Some(fp) = fp {
                        self.visplanes[fp].top[xi + 1] = top as u8;
                        self.visplanes[fp].bottom[xi + 1] = bottom as u8;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut cm = 0usize;
            let mut iscale = 0;
            if c.segtextured {
                let angle = (c.centerangle.wrapping_add(self.xtoviewangle[xi]) >> ANGLETOFINESHIFT) as i32;
                texturecolumn = c.offset.wrapping_sub(fixed_mul(finetangent(angle), c.distance)) >> FRACBITS;
                let index = ((rw_scale as u32) >> 12).min(MAXLIGHTSCALE as u32 - 1) as usize;
                cm = match self.fixedcolormap {
                    Some(f) => f,
                    None => self.scalelight[c.walllight][index],
                };
                iscale = (0xffff_ffffu32 / (rw_scale as u32)) as i32;
            }
            if c.midtexture != 0 {
                self.wall_column(scr, x, yl, yh, iscale, c.midtexturemid, c.midtexture, texturecolumn, cm);
                self.ceilingclip[xi] = self.viewheight as i16;
                self.floorclip[xi] = -1;
            } else {
                if c.toptexture != 0 {
                    let mut mid = pixhigh >> HEIGHTBITS;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= self.floorclip[xi] as i32 {
                        mid = self.floorclip[xi] as i32 - 1;
                    }
                    if mid >= yl {
                        self.wall_column(scr, x, yl, mid, iscale, c.toptexturemid, c.toptexture, texturecolumn, cm);
                        self.ceilingclip[xi] = mid as i16;
                    } else {
                        self.ceilingclip[xi] = (yl - 1) as i16;
                    }
                } else if c.markceiling {
                    self.ceilingclip[xi] = (yl - 1) as i16;
                }
                if c.bottomtexture != 0 {
                    let mut mid = (pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    if mid <= self.ceilingclip[xi] as i32 {
                        mid = self.ceilingclip[xi] as i32 + 1;
                    }
                    if mid <= yh {
                        self.wall_column(scr, x, mid, yh, iscale, c.bottomtexturemid, c.bottomtexture, texturecolumn, cm);
                        self.floorclip[xi] = mid as i16;
                    } else {
                        self.floorclip[xi] = (yh + 1) as i16;
                    }
                } else if c.markfloor {
                    self.floorclip[xi] = (yh + 1) as i16;
                }
                if let Some(base) = ds.maskedtexturecol {
                    self.openings[(base + x as isize) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }

        // save clips for sprites and masked textures
        let n = (rw_stopx - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || c.maskedtexture) && ds.sprtopclip == Clip::None {
            let base = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.ceilingclip[start as usize..start as usize + n]);
            ds.sprtopclip = Clip::Open(base);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || c.maskedtexture) && ds.sprbottomclip == Clip::None {
            let base = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.floorclip[start as usize..start as usize + n]);
            ds.sprbottomclip = Clip::Open(base);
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

    fn wall_column(&self, scr: &mut [u8], x: i32, yl: i32, yh: i32, iscale: Fixed, texturemid: Fixed, tex: i32, col: i32, cm: usize) {
        if yh < yl {
            return;
        }
        let Some(_) = self.data.textures.get(tex as usize) else { return };
        let (b, o) = self.data.column(tex as usize, col);
        let c = Col { x, yl, yh, iscale, texturemid, src: &self.data.bufs[b], base: o as isize, cmap: &self.data.colormaps[cm * 256..cm * 256 + 256] };
        self.draw_column(scr, &c);
    }

    // ------------------------------------------------------------ column drawers

    #[inline]
    fn check_column(&self, c: &Col) -> bool {
        if c.yh < c.yl {
            return false;
        }
        if c.x < 0 || (c.x << self.detailshift) >= SCREENWIDTH as i32 || c.yl < 0 || c.yh >= SCREENHEIGHT as i32 {
            fatal(&format!("R_DrawColumn: {} to {} at {}", c.yl, c.yh, c.x));
        }
        true
    }

    /// R_DrawColumn(Low): rows wrap at 128.
    fn draw_column(&self, scr: &mut [u8], c: &Col) {
        if !self.check_column(c) {
            return;
        }
        let d = self.detailshift as usize;
        let sx = self.viewwindowx as usize + ((c.x as usize) << d);
        let mut frac = c.texturemid.wrapping_add((c.yl - self.centery).wrapping_mul(c.iscale));
        let base = c.base;
        let fast = base >= 0 && (base as usize) + 128 <= c.src.len();
        for y in c.yl..=c.yh {
            let sy = (self.viewwindowy + y) as usize;
            if sy >= SCREENHEIGHT {
                break;
            }
            let idx = (frac >> FRACBITS) & 127;
            let px = if fast {
                c.src[base as usize + idx as usize]
            } else {
                *c.src.get((base + idx as isize) as usize).unwrap_or(&0)
            };
            let v = c.cmap[px as usize];
            let o = sy * SCREENWIDTH + sx;
            scr[o] = v;
            if d == 1 {
                scr[o + 1] = v;
            }
            frac = frac.wrapping_add(c.iscale);
        }
    }

    /// R_DrawTranslatedColumn: no wrap at 128.
    fn draw_translated_column(&self, scr: &mut [u8], c: &Col, trans: &[u8; 256]) {
        if !self.check_column(c) {
            return;
        }
        let d = self.detailshift as usize;
        let sx = self.viewwindowx as usize + ((c.x as usize) << d);
        let mut frac = c.texturemid.wrapping_add((c.yl - self.centery).wrapping_mul(c.iscale));
        for y in c.yl..=c.yh {
            let sy = (self.viewwindowy + y) as usize;
            if sy >= SCREENHEIGHT {
                break;
            }
            let i = c.base + (frac >> FRACBITS) as isize;
            let px = if i >= 0 { *c.src.get(i as usize).unwrap_or(&0) } else { 0 };
            let v = c.cmap[trans[px as usize] as usize];
            let o = sy * SCREENWIDTH + sx;
            scr[o] = v;
            if d == 1 {
                scr[o + 1] = v;
            }
            frac = frac.wrapping_add(c.iscale);
        }
    }

    /// R_DrawFuzzColumn(Low) (§12.1).
    fn draw_fuzz_column(&mut self, scr: &mut [u8], x: i32, mut yl: i32, mut yh: i32) {
        if yl == 0 {
            yl = 1;
        }
        if yh == self.viewheight - 1 {
            yh = self.viewheight - 2;
        }
        if yh < yl {
            return;
        }
        if x < 0 || (x << self.detailshift) >= SCREENWIDTH as i32 || yl < 0 || yh >= SCREENHEIGHT as i32 {
            fatal(&format!("R_DrawFuzzColumn: {yl} to {yh} at {x}"));
        }
        let d = self.detailshift as usize;
        let sx = self.viewwindowx as usize + ((x as usize) << d);
        let cmap = &self.data.colormaps[6 * 256..7 * 256];
        for y in yl..=yh {
            let sy = (self.viewwindowy + y) as usize;
            if sy >= SCREENHEIGHT {
                break;
            }
            let off = FUZZ[self.fuzzpos] as isize * SCREENWIDTH as isize;
            for k in 0..=d {
                let o = sy * SCREENWIDTH + sx + k;
                let src = (o as isize + off).clamp(0, (SCREENWIDTH * SCREENHEIGHT - 1) as isize) as usize;
                scr[o] = cmap[scr[src] as usize];
            }
            self.fuzzpos += 1;
            if self.fuzzpos == FUZZTABLE {
                self.fuzzpos = 0;
            }
        }
    }

    // ------------------------------------------------------------ sprites (§8, §9)

    fn add_sprites(&mut self, w: &World, sec: usize) {
        if sec >= self.sector_frame.len() {
            return;
        }
        if self.sector_frame[sec] == self.framecount {
            return;
        }
        self.sector_frame[sec] = self.framecount;
        let s = &w.level.sectors[sec];
        let light = ((s.lightlevel >> 4) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize;
        let mut t = s.thinglist;
        while let Some(id) = t {
            self.project_sprite(w, id, light);
            t = w.mobjs[id].snext;
        }
    }

    fn project_sprite(&mut self, w: &World, id: usize, light: usize) {
        let th = &w.mobjs[id];
        let tr_x = th.x.wrapping_sub(self.viewx);
        let tr_y = th.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < MINZ {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        if th.sprite < 0 || th.sprite as usize >= self.data.sprites.len() {
            fatal(&format!("R_ProjectSprite: invalid sprite number {} ", th.sprite));
        }
        let sprdef = &self.data.sprites[th.sprite as usize];
        let fr = th.frame & FF_FRAMEMASK;
        if fr as usize >= sprdef.len() {
            fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {} ", th.sprite, th.frame));
        }
        let sprframe = &sprdef[fr as usize];
        let (lump, flip) = if sprframe.rotate {
            let ang = self.point_to_angle(th.x, th.y);
            let rot = (ang.wrapping_sub(th.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sprframe.lump[rot], sprframe.flip[rot])
        } else {
            (sprframe.lump[0], sprframe.flip[0])
        };
        let sl = self.data.sprite_lumps[&lump];
        tx = tx.wrapping_sub(sl.leftoffset << FRACBITS);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(sl.width << FRACBITS);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        self.numvissprites += 1;
        if self.numvissprites > MAXVISSPRITES {
            return;
        }
        let mut vis = VisSprite {
            mobjflags: th.flags,
            scale: xscale << self.detailshift,
            gx: th.x,
            gy: th.y,
            gz: th.z,
            gzt: th.z.wrapping_add(sl.topoffset << FRACBITS),
            ..Default::default()
        };
        vis.texturemid = vis.gzt.wrapping_sub(self.viewz);
        vis.x1 = x1.max(0);
        vis.x2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
        let iscale = fixed_div(FRACUNIT, xscale);
        if flip {
            vis.startfrac = (sl.width << FRACBITS) - 1;
            vis.xiscale = iscale.wrapping_neg();
        } else {
            vis.startfrac = 0;
            vis.xiscale = iscale;
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        vis.lump = lump;
        vis.colormap = if th.flags & MF_SHADOW != 0 {
            None
        } else if let Some(f) = self.fixedcolormap {
            Some(f)
        } else if th.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            let index = ((xscale >> (12 - self.detailshift)) as u32).min(MAXLIGHTSCALE as u32 - 1) as usize;
            Some(self.scalelight[light][index])
        };
        self.vissprites.push(vis);
    }

    fn draw_masked(&mut self, w: &World, vp: &ViewParams, scr: &mut [u8]) {
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for &i in &order {
            let spr = self.vissprites[i];
            self.draw_sprite(w, scr, &spr);
        }
        for di in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[di].maskedtexturecol.is_some() {
                let (x1, x2) = (self.drawsegs[di].x1, self.drawsegs[di].x2);
                self.render_masked_seg_range(w, scr, di, x1, x2);
            }
        }
        if let Some(psp) = vp.psprites {
            self.draw_player_sprites(w, vp, scr, &psp);
        }
    }

    fn clip_value(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::None => 0,
            Clip::NegOne => -1,
            Clip::ScreenHeight => self.viewheight as i16,
            Clip::Open(b) => self.openings[(b + x as isize) as usize],
        }
    }

    fn draw_sprite(&mut self, w: &World, scr: &mut [u8], spr: &VisSprite) {
        let mut clipbot = [-2i16; SCREENWIDTH];
        let mut cliptop = [-2i16; SCREENWIDTH];
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && !self.point_on_seg_side(spr.gx, spr.gy, &w.level, ds.seg)) {
                if ds.maskedtexturecol.is_some() {
                    self.render_masked_seg_range(w, scr, di, r1, r2);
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
                let xi = x as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[xi] == -2 {
                    clipbot[xi] = self.clip_value(ds.sprbottomclip, x);
                }
                if sil & SIL_TOP != 0 && cliptop[xi] == -2 {
                    cliptop[xi] = self.clip_value(ds.sprtopclip, x);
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
        self.draw_vis_sprite(scr, spr, &clipbot, &cliptop);
    }

    fn point_on_seg_side(&self, x: Fixed, y: Fixed, lv: &Level, segi: usize) -> bool {
        let seg = &lv.segs[segi];
        let v1 = lv.vertexes[seg.v1];
        let v2 = lv.vertexes[seg.v2];
        let n = Node { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y), ..Default::default() };
        crate::level::point_on_node_side(x, y, &n) != 0
    }

    /// R_DrawVisSprite with the clip arrays.
    fn draw_vis_sprite(&mut self, scr: &mut [u8], vis: &VisSprite, clipbot: &[i16], cliptop: &[i16]) {
        let sl = self.data.sprite_lumps[&vis.lump];
        let buf = sl.buf as usize;
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let trans_idx = ((vis.mobjflags & MF_TRANSLATION) >> MF_TRANSSHIFT) as usize;
        let mut frac = vis.startfrac;
        let pwidth = crate::wad::rd_i16(&self.data.bufs[buf], 0) as i32;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= pwidth {
                fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let colofs = crate::wad::rd_i32(&self.data.bufs[buf], 8 + texturecolumn as usize * 4) as usize;
            self.draw_masked_column(scr, x, buf, colofs, usize::MAX, sprtopscreen, spryscale, iscale, vis.texturemid, clipbot[x as usize], cliptop[x as usize], vis.colormap, trans_idx);
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    /// R_DrawMaskedColumn: strips of a column starting at `ofs` (header) in buffer `buf`, until `end`.
    fn draw_masked_column(
        &mut self,
        scr: &mut [u8],
        x: i32,
        buf: usize,
        mut ofs: usize,
        end: usize,
        sprtopscreen: Fixed,
        spryscale: Fixed,
        iscale: Fixed,
        basetexturemid: Fixed,
        floorclip: i16,
        ceilingclip: i16,
        colormap: Option<usize>,
        trans: usize,
    ) {
        let blen = self.data.bufs[buf].len();
        loop {
            if ofs + 1 >= blen || ofs >= end {
                break;
            }
            let top = self.data.bufs[buf][ofs];
            if top == 0xff {
                break;
            }
            let len = self.data.bufs[buf][ofs + 1] as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(top as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(len));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= floorclip as i32 {
                yh = floorclip as i32 - 1;
            }
            if yl <= ceilingclip as i32 {
                yl = ceilingclip as i32 + 1;
            }
            if yl <= yh {
                let texturemid = basetexturemid.wrapping_sub((top as i32) << FRACBITS);
                match colormap {
                    None => self.draw_fuzz_column(scr, x, yl, yh),
                    Some(cm) => {
                        let c = Col {
                            x,
                            yl,
                            yh,
                            iscale,
                            texturemid,
                            src: &self.data.bufs[buf],
                            base: (ofs + 3) as isize,
                            cmap: &self.data.colormaps[cm * 256..cm * 256 + 256],
                        };
                        if trans != 0 {
                            self.draw_translated_column(scr, &c, &self.data.translations[trans]);
                        } else {
                            self.draw_column(scr, &c);
                        }
                    }
                }
            }
            ofs += len as usize + 4;
        }
    }

    fn render_masked_seg_range(&mut self, w: &World, scr: &mut [u8], di: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[di];
        let lv = &w.level;
        let seg = &lv.segs[ds.seg];
        let fs = lv.sector(seg.frontsector);
        let Some(b) = seg.backsector else { return };
        let bs = lv.sector(b);
        let side = &lv.sides[seg.sidedef];
        let line = &lv.lines[seg.linedef];
        let texnum = self.tex_trans(side.midtexture);
        if texnum < 0 || texnum as usize >= self.data.textures.len() {
            return;
        }
        let v1 = lv.vertexes[seg.v1];
        let v2 = lv.vertexes[seg.v2];
        let mut lightnum = (fs.lightlevel >> 4) + self.extralight;
        if v1.y == v2.y {
            lightnum -= 1;
        } else if v1.x == v2.x {
            lightnum += 1;
        }
        let walllight = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
        let Some(mbase) = ds.maskedtexturecol else { return };
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        let tex = &self.data.textures[texnum as usize];
        let (theight, comp, compsize) = (tex.height_fixed, tex.composite as usize, tex.composite_size);
        let mut texturemid = if line.flags & ML_DONTPEGBOTTOM != 0 {
            fs.floorheight.max(bs.floorheight).wrapping_add(theight).wrapping_sub(self.viewz)
        } else {
            fs.ceilingheight.min(bs.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        for x in x1..=x2 {
            let mi = (mbase + x as isize) as usize;
            let col = self.openings[mi];
            if col != i16::MAX {
                let cm = match self.fixedcolormap {
                    Some(f) => f,
                    None => self.scalelight[walllight][((spryscale as u32) >> 12).min(MAXLIGHTSCALE as u32 - 1) as usize],
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32)) as i32;
                let (b, o) = self.data.column(texnum as usize, col as i32);
                // strips are read from 3 bytes before the column's first pixel (§10)
                if o >= 3 {
                    let end = if b == comp { compsize } else { usize::MAX };
                    let fc = self.clip_value(ds.sprbottomclip, x);
                    let cc = self.clip_value(ds.sprtopclip, x);
                    self.draw_masked_column(scr, x, b, o - 3, end, sprtopscreen, spryscale, iscale, texturemid, fc, cc, Some(cm), 0);
                }
                self.openings[mi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
    }

    fn draw_player_sprites(&mut self, w: &World, vp: &ViewParams, scr: &mut [u8], psp: &[PspDef; 2]) {
        let p = &w.players[vp.player];
        let light = match p.mo {
            Some(id) => {
                let ss = w.mobjs[id].subsector;
                let sec = w.level.subsectors.get(ss).map_or(0, |s| s.sector);
                ((w.level.sector(sec).lightlevel >> 4) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize
            }
            None => 0,
        };
        let clipbot = [self.viewheight as i16; SCREENWIDTH];
        let cliptop = [-1i16; SCREENWIDTH];
        for ps in psp.iter() {
            let Some(st) = ps.state else { continue };
            let state = &w.info.states[st];
            if state.sprite < 0 || state.sprite as usize >= self.data.sprites.len() {
                fatal(&format!("R_ProjectSprite: invalid sprite number {} ", state.sprite));
            }
            let sprdef = &self.data.sprites[state.sprite as usize];
            let fr = (state.frame & FF_FRAMEMASK) as usize;
            if fr >= sprdef.len() {
                fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {} ", state.sprite, state.frame));
            }
            let lump = sprdef[fr].lump[0];
            let flip = sprdef[fr].flip[0];
            let sl = self.data.sprite_lumps[&lump];
            let mut tx = ps.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(sl.leftoffset << FRACBITS);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(sl.width << FRACBITS);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vis = VisSprite {
                texturemid: (100 << FRACBITS) + FRACUNIT / 2 - ps.sy.wrapping_sub(sl.topoffset << FRACBITS),
                x1: x1.max(0),
                x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
                scale: self.pspritescale << self.detailshift,
                lump,
                ..Default::default()
            };
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = (sl.width << FRACBITS) - 1;
            } else {
                vis.xiscale = self.pspriteiscale;
                vis.startfrac = 0;
            }
            if vis.x1 > x1 {
                vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
            }
            let inv = p.powers[PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(f) = self.fixedcolormap {
                Some(f)
            } else if state.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(self.scalelight[light][MAXLIGHTSCALE - 1])
            };
            self.draw_vis_sprite(scr, &vis, &clipbot, &cliptop);
        }
    }
}

const SIL_BOTH: i32 = 3;
