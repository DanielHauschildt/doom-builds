//! The 3D view (chapter 09): walls, floors, ceilings, sky, objects, walls
//! with holes and the weapon, plus the view border (§14.1) and the melt (§14.2).
pub mod data;
pub mod wipe;

use crate::draw::video::{Screen, SCREENHEIGHT, SCREENWIDTH};
use crate::game::defs::PW_INVISIBILITY;
use crate::game::fixed::*;
use crate::game::level::{Seg, ML_DONTPEGBOTTOM, ML_DONTPEGTOP, ML_MAPPED, NF_SUBSECTOR};
use crate::game::tables::{MF_COLOR, MF_SHADOWED, TANTOANGLE};
use crate::game::{Game, GameMode};
use data::RenderData;

const MAXDRAWSEGS: usize = 256;
const MAXVISPLANES: usize = 128;
const MAXVISSPRITES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const LIGHTLEVELS: usize = 16;
const LIGHTSEGSHIFT: i32 = 4;
const MAXLIGHTSCALE: usize = 48;
const LIGHTSCALESHIFT: i32 = 12;
const MAXLIGHTZ: usize = 128;
const LIGHTZSHIFT: i32 = 20;
const NUMCOLORMAPS: i32 = 32;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const MINZ: Fixed = 4 * FRACUNIT;
const SBARHEIGHT: i32 = 32;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MAXSHORT: i16 = 0x7fff;
const FF_FRAMEMASK: i32 = 0x7fff;
const FF_FULLBRIGHT: i32 = 0x8000;

const FUZZOFF: i32 = SCREENWIDTH as i32;
const FUZZTABLE: [i32; 50] = [
    FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF,
    FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF,
    FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF,
    FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF,
    -FUZZOFF, FUZZOFF,
];

const CHECKCOORD: [[usize; 4]; 12] = [
    [3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0, 0, 0, 0], [3, 1, 3, 0], [0; 4],
    [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0], [0; 4],
];

/// Limits a sprite column: per column, either a fixed value or a remembered one.
#[derive(Clone, Copy, Debug)]
enum Clip {
    None,
    ScreenH,
    NegOne,
    /// value for column x is `openings[base + x]`
    Open(isize),
}

#[derive(Clone, Copy, Debug)]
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
    sprtopclip: Clip,
    sprbottomclip: Clip,
    maskedtexturecol: Option<isize>,
}

#[derive(Clone)]
struct Visplane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    /// index x + 1; entries 0 and 321 are the pads
    top: [u8; SCREENWIDTH + 2],
    bottom: [u8; SCREENWIDTH + 2],
}

#[derive(Clone, Copy, Debug)]
enum ColMap {
    /// shadow
    Fuzz,
    /// light table index (0..33) and optional player color (1..3)
    Map(usize, usize),
}

#[derive(Clone, Copy, Debug)]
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
    colormap: ColMap,
}

/// One column to draw: a buffer, the offset of pixel 0, scaling.
struct ColDraw<'a> {
    src: &'a [u8],
    base: isize,
    x: i32,
    yl: i32,
    yh: i32,
    texturemid: Fixed,
    iscale: Fixed,
}

pub struct Renderer {
    pub data: RenderData,
    setblocks: i32,
    detailshift: i32,
    scaledviewwidth: i32,
    viewwidth: i32,
    viewheight: i32,
    viewwindowx: i32,
    viewwindowy: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    scalelight: [[usize; MAXLIGHTSCALE]; LIGHTLEVELS],
    zlight: [[usize; MAXLIGHTZ]; LIGHTLEVELS],
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    // frame
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: Option<usize>,
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    ceilingclip: [i16; SCREENWIDTH],
    floorclip: [i16; SCREENWIDTH],
    visplanes: Vec<Visplane>,
    lastvisplane: usize,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    spanstart: [i32; 256],
    basexscale: Fixed,
    baseyscale: Fixed,
    vissprites: Vec<VisSprite>,
    fuzzpos: usize,
    sector_frame: Vec<u32>,
    framecount: u32,
    mapped: Vec<usize>,
    frontsector: usize,
    rw_angle1: Angle,
    sky_tex: i32,
    sky_flat: i32,
    // border
    backscreen: Screen,
    border_flat: Vec<u8>,
    border_patches: Vec<Vec<u8>>,
}

#[inline]
fn tr(v: &[i32], i: i32) -> i32 {
    if v.is_empty() {
        i
    } else {
        v.get(i as usize).copied().unwrap_or(i)
    }
}

impl Renderer {
    pub fn new(g: &Game) -> Renderer {
        let data = RenderData::new(g);
        let flatname = if g.mode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" };
        let border_flat = g.wad.opt(flatname).map(|d| d.to_vec()).unwrap_or_default();
        let border_patches = ["BRDR_T", "BRDR_B", "BRDR_L", "BRDR_R", "BRDR_TL", "BRDR_TR", "BRDR_BL", "BRDR_BR"]
            .iter()
            .map(|n| g.wad.opt(n).map(|d| d.to_vec()).unwrap_or_default())
            .collect();
        let mut r = Renderer {
            data,
            setblocks: 9,
            detailshift: 0,
            scaledviewwidth: 0,
            viewwidth: 0,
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
            scalelight: [[0; MAXLIGHTSCALE]; LIGHTLEVELS],
            zlight: [[0; MAXLIGHTZ]; LIGHTLEVELS],
            yslope: vec![0; SCREENHEIGHT],
            distscale: vec![0; SCREENWIDTH],
            pspritescale: 0,
            pspriteiscale: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: None,
            solidsegs: vec![(0, 0); 1024],
            newend: 0,
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            openings: Vec::with_capacity(MAXOPENINGS),
            ceilingclip: [0; SCREENWIDTH],
            floorclip: [0; SCREENWIDTH],
            visplanes: vec![
                Visplane {
                    height: 0,
                    picnum: 0,
                    lightlevel: 0,
                    minx: 0,
                    maxx: 0,
                    top: [0; SCREENWIDTH + 2],
                    bottom: [0; SCREENWIDTH + 2]
                };
                MAXVISPLANES
            ],
            lastvisplane: 0,
            floorplane: None,
            ceilingplane: None,
            spanstart: [0; 256],
            basexscale: 0,
            baseyscale: 0,
            vissprites: Vec::with_capacity(MAXVISSPRITES),
            fuzzpos: 0,
            sector_frame: Vec::new(),
            framecount: 0,
            mapped: Vec::new(),
            frontsector: 0,
            rw_angle1: 0,
            sky_tex: 0,
            sky_flat: -1,
            backscreen: Screen::default(),
            border_flat,
            border_patches,
        };
        // z light (R_InitLightTables)
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2) as i32 * NUMCOLORMAPS / LIGHTLEVELS as i32;
            for j in 0..MAXLIGHTZ {
                let mut scale = fixed_div((SCREENWIDTH as i32 / 2) * FRACUNIT, ((j as i32) + 1) << LIGHTZSHIFT);
                scale >>= LIGHTSCALESHIFT;
                let level = (startmap - scale / 2).clamp(0, NUMCOLORMAPS - 1);
                r.zlight[i][j] = level as usize;
            }
        }
        r.set_view_size(9, 0);
        r
    }

    /// R_ExecuteSetViewSize.
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        let blocks = blocks.clamp(3, 11);
        self.setblocks = blocks;
        if blocks == 11 {
            self.scaledviewwidth = SCREENWIDTH as i32;
            self.viewheight = SCREENHEIGHT as i32;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.detailshift = detail.clamp(0, 1);
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        self.projection = self.centerxfrac;
        // R_InitBuffer
        self.viewwindowx = (SCREENWIDTH as i32 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == SCREENWIDTH as i32 {
            0
        } else {
            (SCREENHEIGHT as i32 - SBARHEIGHT - self.viewheight) >> 1
        };
        // R_InitTextureMapping
        let focallength = fixed_div(self.centerxfrac, finetangent(3072));
        for i in 0..4096usize {
            let t = finetangent(i as i64);
            let v = if t > FRACUNIT * 2 {
                -1
            } else if t < -FRACUNIT * 2 {
                self.viewwidth + 1
            } else {
                let t = fixed_mul(t, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(-1, self.viewwidth + 1)
            };
            self.viewangletox[i] = v;
        }
        self.xtoviewangle = vec![0; self.viewwidth as usize + 1];
        for x in 0..=self.viewwidth {
            let mut i = 0usize;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..4096usize {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == self.viewwidth + 1 {
                self.viewangletox[i] = self.viewwidth;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * self.viewwidth / SCREENWIDTH as i32;
        self.pspriteiscale = FRACUNIT * SCREENWIDTH as i32 / self.viewwidth;
        self.yslope = vec![0; self.viewheight as usize];
        for i in 0..self.viewheight {
            let dy = ((i - self.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            let dy = dy.wrapping_abs();
            self.yslope[i as usize] = fixed_div((self.viewwidth << self.detailshift) / 2 * FRACUNIT, dy);
        }
        self.distscale = vec![0; self.viewwidth as usize];
        for i in 0..self.viewwidth as usize {
            let cosadj = finecosine(fine(self.xtoviewangle[i])).wrapping_abs();
            self.distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2) as i32 * NUMCOLORMAPS / LIGHTLEVELS as i32;
            for j in 0..MAXLIGHTSCALE {
                let level = startmap - (j as i32) * SCREENWIDTH as i32 / (self.viewwidth << self.detailshift) / 2;
                self.scalelight[i][j] = level.clamp(0, NUMCOLORMAPS - 1) as usize;
            }
        }
        self.fill_back_screen();
    }

    pub fn view_window(&self) -> (i32, i32, i32, i32) {
        (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight)
    }

    // ---------------------------------------------------------------
    // border (§14.1)

    fn fill_back_screen(&mut self) {
        if self.scaledviewwidth == SCREENWIDTH as i32 {
            return;
        }
        let mut s = Screen::default();
        if self.border_flat.len() >= 4096 {
            s.tile_flat(&self.border_flat, 0, 0, SCREENWIDTH as i32, SCREENHEIGHT as i32 - SBARHEIGHT);
        }
        let (l, t, w, h) = (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight);
        let p = &self.border_patches;
        let ok = |i: usize| p[i].len() >= 8;
        if ok(0) {
            let mut x = 0;
            while x < w {
                s.draw_patch(l + x, t - 8, &p[0]);
                x += 8;
            }
        }
        if ok(1) {
            let mut x = 0;
            while x < w {
                s.draw_patch(l + x, t + h, &p[1]);
                x += 8;
            }
        }
        if ok(2) {
            let mut y = 0;
            while y < h {
                s.draw_patch(l - 8, t + y, &p[2]);
                y += 8;
            }
        }
        if ok(3) {
            let mut y = 0;
            while y < h {
                s.draw_patch(l + w, t + y, &p[3]);
                y += 8;
            }
        }
        if ok(4) {
            s.draw_patch(l - 8, t - 8, &p[4]);
        }
        if ok(5) {
            s.draw_patch(l + w, t - 8, &p[5]);
        }
        if ok(6) {
            s.draw_patch(l - 8, t + h, &p[6]);
        }
        if ok(7) {
            s.draw_patch(l + w, t + h, &p[7]);
        }
        self.backscreen = s;
    }

    /// Paints the whole border around a view narrower than 320 (R_DrawViewBorder).
    pub fn draw_view_border(&self, _g: &Game, screen: &mut Screen) {
        if self.scaledviewwidth == SCREENWIDTH as i32 {
            return;
        }
        let (l, t, w, h) = (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight);
        for y in 0..(SCREENHEIGHT as i32 - SBARHEIGHT) {
            for x in 0..SCREENWIDTH as i32 {
                if y >= t && y < t + h && x >= l && x < l + w {
                    continue;
                }
                let i = (y * SCREENWIDTH as i32 + x) as usize;
                screen.pixels[i] = self.backscreen.pixels[i];
            }
        }
    }

    /// Restores the border pattern behind a text line (chapter 10 §0.5).
    pub fn restore_border_rows(&self, _g: &Game, screen: &mut Screen, y: i32, h: i32) {
        if self.viewwindowx == 0 {
            return;
        }
        let mut erase = |ofs: i32, count: i32| {
            for i in ofs.max(0)..(ofs + count).min((SCREENWIDTH * SCREENHEIGHT) as i32) {
                screen.pixels[i as usize] = self.backscreen.pixels[i as usize];
            }
        };
        for yy in y..y + h {
            let yoffset = yy * SCREENWIDTH as i32;
            if yy < self.viewwindowy || yy >= self.viewwindowy + self.viewheight {
                erase(yoffset, SCREENWIDTH as i32);
            } else {
                erase(yoffset, self.viewwindowx);
                erase(yoffset + self.viewwindowx + self.viewwidth, self.viewwindowx);
            }
        }
    }

    // ---------------------------------------------------------------
    // the frame

    pub fn render_player_view(&mut self, g: &mut Game, screen: &mut Screen) {
        let p = g.displayplayer;
        let mo = match g.players[p].mo {
            Some(m) => m,
            None => return,
        };
        self.sky_tex = g.skytexture;
        self.sky_flat = g.skyflatnum;
        {
            let gr: &Game = g;
            let m = &gr.mobjs[mo];
            let pl = &gr.players[p];
            // R_SetupFrame
            self.viewx = m.x;
            self.viewy = m.y;
            self.viewangle = m.angle;
            self.extralight = pl.extralight;
            self.viewz = pl.viewz;
            self.viewsin = finesine(fine(self.viewangle));
            self.viewcos = finecosine(fine(self.viewangle));
            self.fixedcolormap = if pl.fixedcolormap != 0 { Some(pl.fixedcolormap as usize) } else { None };
            self.framecount = self.framecount.wrapping_add(1);
            if self.sector_frame.len() != gr.lvl.sectors.len() {
                self.sector_frame = vec![0; gr.lvl.sectors.len()];
                self.framecount = 1;
            }
            self.mapped.clear();
            // R_ClearClipSegs
            self.solidsegs[0] = (-0x7fffffff, -1);
            self.solidsegs[1] = (self.viewwidth, 0x7fffffff);
            self.newend = 2;
            self.drawsegs.clear();
            self.clear_planes();
            self.vissprites.clear();
            let ghost = gr.sr_ghost();
            if gr.lvl.nodes.is_empty() {
                self.subsector(gr, screen, 0, &ghost);
            } else {
                self.render_bsp_node(gr, screen, (gr.lvl.nodes.len() - 1) as u16, &ghost);
            }
            if self.openings.len() > MAXOPENINGS {
                crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.openings.len()));
            }
            self.draw_planes(gr, screen);
            self.draw_masked(gr, screen, p);
        }
        for &l in &self.mapped {
            g.lvl.lines[l].flags |= ML_MAPPED;
        }
    }

    // ---------------------------------------------------------------
    // BSP (§5.1)

    fn render_bsp_node(&mut self, g: &Game, scr: &mut Screen, bspnum: u16, ghost: &Option<crate::game::speedrun::GhostView>) {
        if bspnum & NF_SUBSECTOR != 0 {
            self.subsector(g, scr, (bspnum & !NF_SUBSECTOR) as usize, ghost);
            return;
        }
        let node = &g.lvl.nodes[bspnum as usize];
        let side = g.lvl.point_on_node_side(self.viewx, self.viewy, node) as usize;
        let (c0, c1, bb) = (node.children[side], node.children[side ^ 1], node.bbox[side ^ 1]);
        self.render_bsp_node(g, scr, c0, ghost);
        if self.check_bbox(&bb) {
            self.render_bsp_node(g, scr, c1, ghost);
        }
    }

    fn check_bbox(&self, b: &[Fixed; 4]) -> bool {
        let boxx = if self.viewx <= b[2] {
            0
        } else if self.viewx < b[3] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= b[0] {
            0
        } else if self.viewy > b[1] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let cc = CHECKCOORD[boxpos];
        let (x1, y1, x2, y2) = (b[cc[0]], b[cc[1]], b[cc[2]], b[cc[3]]);
        let mut angle1 = point_to_angle2(self.viewx, self.viewy, x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = point_to_angle2(self.viewx, self.viewy, x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let ca = self.clipangle;
        let mut tspan = angle1.wrapping_add(ca);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle1 = ca;
        }
        let mut tspan = ca.wrapping_sub(angle2);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle2 = ca.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let sx1 = self.viewangletox[a1];
        let mut sx2 = self.viewangletox[a2];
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

    fn subsector(&mut self, g: &Game, scr: &mut Screen, num: usize, ghost: &Option<crate::game::speedrun::GhostView>) {
        let ss = &g.lvl.subsectors[num];
        let fs = ss.sector;
        self.frontsector = fs;
        let sec = &g.lvl.sectors[fs];
        self.floorplane = if sec.floorheight < self.viewz {
            Some(self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel))
        } else {
            None
        };
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == self.sky_flat {
            Some(self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel))
        } else {
            None
        };
        self.add_sprites(g, fs, ghost);
        for i in 0..ss.numlines {
            self.add_line(g, scr, ss.firstline + i);
        }
        if self.newend > 32 {
            crate::fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, g: &Game, scr: &mut Screen, segnum: usize) {
        let seg = &g.lvl.segs[segnum];
        let v1 = g.lvl.vertexes[seg.v1];
        let v2 = g.lvl.vertexes[seg.v2];
        let mut angle1 = point_to_angle2(self.viewx, self.viewy, v1.x, v1.y);
        let mut angle2 = point_to_angle2(self.viewx, self.viewy, v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let ca = self.clipangle;
        let mut tspan = angle1.wrapping_add(ca);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle1 = ca;
        }
        let mut tspan = ca.wrapping_sub(angle2);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle2 = ca.wrapping_neg();
        }
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let x1 = self.viewangletox[a1];
        let x2 = self.viewangletox[a2];
        if x1 == x2 {
            return;
        }
        let front = &g.lvl.sectors[self.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = &g.lvl.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else if back.ceilingpic == front.ceilingpic
                    && back.floorpic == front.floorpic
                    && back.lightlevel == front.lightlevel
                    && g.lvl.sides[seg.sidedef].midtexture == 0
                {
                    return;
                } else {
                    false
                }
            }
        };
        if solid {
            self.clip_solid(g, scr, segnum, x1, x2 - 1);
        } else {
            self.clip_pass(g, scr, segnum, x1, x2 - 1);
        }
    }

    fn clip_solid(&mut self, g: &Game, scr: &mut Screen, seg: usize, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, seg, first, last);
                let mut next = self.newend;
                self.newend += 1;
                if self.newend >= self.solidsegs.len() {
                    crate::fatal("R_ClipSolidWallSegment: solidsegs overflow");
                }
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = (first, last);
                return;
            }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, scr, seg, first, f - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let (a, b) = (self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            self.store_wall_range(g, scr, seg, a, b);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].1 + 1;
            self.store_wall_range(g, scr, seg, a, last);
            self.solidsegs[start].1 = last;
        }
        // crunch, with the original's extra copy
        if next == start {
            return;
        }
        loop {
            let cont = next != self.newend;
            next += 1;
            if !cont {
                break;
            }
            start += 1;
            if next >= self.solidsegs.len() {
                crate::fatal("R_ClipSolidWallSegment: solidsegs overflow");
            }
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass(&mut self, g: &Game, scr: &mut Screen, seg: usize, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, seg, first, last);
                return;
            }
            let f = self.solidsegs[start].0;
            self.store_wall_range(g, scr, seg, first, f - 1);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let (a, b) = (self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            self.store_wall_range(g, scr, seg, a, b);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, scr, seg, a, last);
    }

    // ---------------------------------------------------------------
    // walls (§5.2 to §5.5)

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dx == 0 && dy == 0 {
            return 0;
        }
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let idx = (fixed_div(dy, dx) >> 5).clamp(0, 2048) as usize;
        let angle = TANTOANGLE[idx].wrapping_add(ANG90) >> ANGLETOFINESHIFT;
        fixed_div(dx, finesine(angle as usize))
    }

    fn scale_from_global_angle(&self, visangle: Angle, normalangle: Angle, distance: Fixed) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fixed_mul(self.projection, sineb).wrapping_shl(self.detailshift as u32);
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

    fn store_wall_range(&mut self, g: &Game, scr: &mut Screen, segnum: usize, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let lvl = &g.lvl;
        let seg: &Seg = &lvl.segs[segnum];
        let sidedef = &lvl.sides[seg.sidedef];
        let linedef = &lvl.lines[seg.linedef];
        self.mapped.push(seg.linedef);
        let front = &lvl.sectors[self.frontsector];
        let back = seg.backsector.map(|b| &lvl.sectors[b]);
        let v1 = lvl.vertexes[seg.v1];
        let v2 = lvl.vertexes[seg.v2];

        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(self.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90.wrapping_sub(offsetangle);
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sineval = finesine(fine(distangle));
        let rw_distance = fixed_mul(hyp, sineval);

        let mut ds = DrawSeg {
            curline: segnum,
            x1: start,
            x2: stop,
            scale1: 0,
            scale2: 0,
            scalestep: 0,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: Clip::None,
            sprbottomclip: Clip::None,
            maskedtexturecol: None,
        };
        let rw_stopx = stop + 1;
        let mut rw_scale = self.scale_from_global_angle(
            self.viewangle.wrapping_add(self.xtoviewangle[start as usize]),
            rw_normalangle,
            rw_distance,
        );
        ds.scale1 = rw_scale;
        let mut rw_scalestep = 0;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(
                self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]),
                rw_normalangle,
                rw_distance,
            );
            rw_scalestep = ds.scale2.wrapping_sub(rw_scale) / (stop - start);
            ds.scalestep = rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }

        let tt = &g.texturetranslation;
        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let mut midtexture = 0;
        let mut toptexture = 0;
        let mut bottomtexture = 0;
        let mut maskedtexture = false;
        let mut markfloor;
        let mut markceiling;
        let mut rw_midtexturemid = 0;
        let mut rw_toptexturemid = 0;
        let mut rw_bottomtexturemid = 0;
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let mut masked_base: isize = 0;
        let theight = |t: i32| -> Fixed { self.data.textures.get(t as usize).map(|x| x.height << FRACBITS).unwrap_or(0) };

        match back {
            None => {
                midtexture = tr(tt, sidedef.midtexture);
                markfloor = true;
                markceiling = true;
                if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(theight(sidedef.midtexture));
                    rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid = rw_midtexturemid.wrapping_add(sidedef.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::ScreenH;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = MAXINT;
                ds.tsilheight = MININT;
            }
            Some(back) => {
                ds.silhouette = 0;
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
                    ds.sprtopclip = Clip::ScreenH;
                    ds.tsilheight = MININT;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == self.sky_flat && back.ceilingpic == self.sky_flat {
                    worldtop = worldhigh;
                }
                markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    markceiling = true;
                    markfloor = true;
                }
                if worldhigh < worldtop {
                    toptexture = tr(tt, sidedef.toptexture);
                    if linedef.flags & ML_DONTPEGTOP != 0 {
                        rw_toptexturemid = worldtop;
                    } else {
                        let vtop = back.ceilingheight.wrapping_add(theight(sidedef.toptexture));
                        rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if worldlow > worldbottom {
                    bottomtexture = tr(tt, sidedef.bottomtexture);
                    if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                        rw_bottomtexturemid = worldtop;
                    } else {
                        rw_bottomtexturemid = worldlow;
                    }
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(sidedef.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(sidedef.rowoffset);
                if sidedef.midtexture != 0 {
                    maskedtexture = true;
                    masked_base = self.openings.len() as isize - start as isize;
                    ds.maskedtexturecol = Some(masked_base);
                    let n = (rw_stopx - start) as usize;
                    self.openings.resize(self.openings.len() + n, 0);
                }
            }
        }

        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0;
        let mut walllights = 0usize;
        if segtextured {
            let mut offsetangle = rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine(fine(offsetangle));
            rw_offset = fixed_mul(hyp, sineval);
            if rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(sidedef.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            walllights = self.wall_light(front.lightlevel, v1.x, v1.y, v2.x, v2.y);
        }
        if front.floorheight >= self.viewz {
            markfloor = false;
        }
        if front.ceilingheight <= self.viewz && front.ceilingpic != self.sky_flat {
            markceiling = false;
        }
        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fixed_mul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, rw_scale));
        let bottomstep = fixed_mul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, rw_scale));
        let mut pixhigh = 0;
        let mut pixhighstep = 0;
        let mut pixlow = 0;
        let mut pixlowstep = 0;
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
                self.ceilingplane = Some(self.check_plane(cp, start, rw_stopx - 1));
            }
        }
        if markfloor {
            if let Some(fp) = self.floorplane {
                self.floorplane = Some(self.check_plane(fp, start, rw_stopx - 1));
            }
        }

        // R_RenderSegLoop
        let vh = self.viewheight;
        for rw_x in start..rw_stopx {
            let xi = rw_x as usize;
            let cclip = self.ceilingclip[xi] as i32;
            let fclip = self.floorclip[xi] as i32;
            let mut yl = (topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            if yl < cclip + 1 {
                yl = cclip + 1;
            }
            if markceiling {
                let top = cclip + 1;
                let mut bottom = yl - 1;
                if bottom >= fclip {
                    bottom = fclip - 1;
                }
                if top <= bottom {
                    if let Some(cp) = self.ceilingplane {
                        self.visplanes[cp].top[xi + 1] = top as u8;
                        self.visplanes[cp].bottom[xi + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = bottomfrac >> HEIGHTBITS;
            if yh >= fclip {
                yh = fclip - 1;
            }
            if markfloor {
                let mut top = yh + 1;
                let bottom = fclip - 1;
                if top <= cclip {
                    top = cclip + 1;
                }
                if top <= bottom {
                    if let Some(fp) = self.floorplane {
                        self.visplanes[fp].top[xi + 1] = top as u8;
                        self.visplanes[fp].bottom[xi + 1] = bottom as u8;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut colormap = 0;
            let mut iscale = 0;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(self.xtoviewangle[xi]) >> ANGLETOFINESHIFT) as i64;
                texturecolumn = rw_offset.wrapping_sub(fixed_mul(finetangent(angle), rw_distance)) >> FRACBITS;
                let mut index = ((rw_scale as u32) >> LIGHTSCALESHIFT) as usize;
                if index >= MAXLIGHTSCALE {
                    index = MAXLIGHTSCALE - 1;
                }
                colormap = match self.fixedcolormap {
                    Some(f) => f,
                    None => self.scalelight[walllights][index],
                };
                iscale = (0xffff_ffffu32 / (rw_scale as u32)) as i32;
            }
            if midtexture != 0 {
                let (src, base) = self.data.column(midtexture, texturecolumn);
                self.draw_column(scr, &ColDraw { src, base: base as isize, x: rw_x, yl, yh, texturemid: rw_midtexturemid, iscale }, colormap);
                self.ceilingclip[xi] = vh as i16;
                self.floorclip[xi] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> HEIGHTBITS;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= fclip {
                        mid = fclip - 1;
                    }
                    if mid >= yl {
                        let (src, base) = self.data.column(toptexture, texturecolumn);
                        self.draw_column(scr, &ColDraw { src, base: base as isize, x: rw_x, yl, yh: mid, texturemid: rw_toptexturemid, iscale }, colormap);
                        self.ceilingclip[xi] = mid as i16;
                    } else {
                        self.ceilingclip[xi] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xi] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = (pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    let cc = self.ceilingclip[xi] as i32;
                    if mid <= cc {
                        mid = cc + 1;
                    }
                    if mid <= yh {
                        let (src, base) = self.data.column(bottomtexture, texturecolumn);
                        self.draw_column(scr, &ColDraw { src, base: base as isize, x: rw_x, yl: mid, yh, texturemid: rw_bottomtexturemid, iscale }, colormap);
                        self.floorclip[xi] = mid as i16;
                    } else {
                        self.floorclip[xi] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xi] = (yh + 1) as i16;
                }
                if maskedtexture {
                    self.openings[(masked_base + rw_x as isize) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }

        // sprite clipping info
        if ((ds.silhouette & SIL_TOP) != 0 || maskedtexture) && matches!(ds.sprtopclip, Clip::None) {
            let base = self.openings.len() as isize - start as isize;
            for x in start..rw_stopx {
                self.openings.push(self.ceilingclip[x as usize]);
            }
            ds.sprtopclip = Clip::Open(base);
        }
        if ((ds.silhouette & SIL_BOTTOM) != 0 || maskedtexture) && matches!(ds.sprbottomclip, Clip::None) {
            let base = self.openings.len() as isize - start as isize;
            for x in start..rw_stopx {
                self.openings.push(self.floorclip[x as usize]);
            }
            ds.sprbottomclip = Clip::Open(base);
        }
        if maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }
        if maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }
        self.drawsegs.push(ds);
    }

    fn wall_light(&self, lightlevel: i32, x1: Fixed, y1: Fixed, x2: Fixed, y2: Fixed) -> usize {
        let mut lightnum = (lightlevel >> LIGHTSEGSHIFT) + self.extralight;
        if y1 == y2 {
            lightnum -= 1;
        } else if x1 == x2 {
            lightnum += 1;
        }
        lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize
    }

    // ---------------------------------------------------------------
    // column drawing

    fn check_col(&self, x: i32, yl: i32, yh: i32) {
        let sx = self.viewwindowx + (x << self.detailshift);
        if sx < 0 || sx >= SCREENWIDTH as i32 || yl < 0 || yh >= SCREENHEIGHT as i32 {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
    }

    /// R_DrawColumn: rows with pixel number modulo 128.
    fn draw_column(&self, scr: &mut Screen, c: &ColDraw, colormap: usize) {
        if c.yh < c.yl {
            return;
        }
        self.check_col(c.x, c.yl, c.yh);
        let cm = &self.data.colormaps[colormap * 256..colormap * 256 + 256];
        let mut frac = c.texturemid.wrapping_add((c.yl - self.centery).wrapping_mul(c.iscale));
        let sx = (self.viewwindowx + (c.x << self.detailshift)) as usize;
        let low = self.detailshift == 1;
        for y in c.yl..=c.yh {
            let idx = c.base + ((frac >> FRACBITS) & 127) as isize;
            let px = if idx >= 0 { c.src.get(idx as usize).copied().unwrap_or(0) } else { 0 };
            let col = cm[px as usize];
            let o = (y + self.viewwindowy) as usize * SCREENWIDTH + sx;
            scr.pixels[o] = col;
            if low {
                scr.pixels[o + 1] = col;
            }
            frac = frac.wrapping_add(c.iscale);
        }
    }

    /// R_DrawTranslatedColumn: no modulo 128.
    fn draw_translated_column(&self, scr: &mut Screen, c: &ColDraw, colormap: usize, trans: usize) {
        if c.yh < c.yl {
            return;
        }
        self.check_col(c.x, c.yl, c.yh);
        let cm = &self.data.colormaps[colormap * 256..colormap * 256 + 256];
        let tt = &self.data.translations[(trans - 1) * 256..trans * 256];
        let mut frac = c.texturemid.wrapping_add((c.yl - self.centery).wrapping_mul(c.iscale));
        let sx = (self.viewwindowx + (c.x << self.detailshift)) as usize;
        let low = self.detailshift == 1;
        for y in c.yl..=c.yh {
            let idx = c.base + (frac >> FRACBITS) as isize;
            let px = if idx >= 0 { c.src.get(idx as usize).copied().unwrap_or(0) } else { 0 };
            let col = cm[tt[px as usize] as usize];
            let o = (y + self.viewwindowy) as usize * SCREENWIDTH + sx;
            scr.pixels[o] = col;
            if low {
                scr.pixels[o + 1] = col;
            }
            frac = frac.wrapping_add(c.iscale);
        }
    }

    /// R_DrawFuzzColumn (§12.1).
    fn draw_fuzz_column(&mut self, scr: &mut Screen, x: i32, mut yl: i32, mut yh: i32) {
        if yl == 0 {
            yl = 1;
        }
        if yh == self.viewheight - 1 {
            yh = self.viewheight - 2;
        }
        if yh < yl {
            return;
        }
        self.check_col(x, yl, yh);
        let sx = (self.viewwindowx + (x << self.detailshift)) as i32;
        let low = self.detailshift == 1;
        let cm = &self.data.colormaps[6 * 256..7 * 256];
        for y in yl..=yh {
            let o = (y + self.viewwindowy) * SCREENWIDTH as i32 + sx;
            let off = FUZZTABLE[self.fuzzpos];
            let rd = |p: i32| -> u8 { scr.pixels.get((p + off) as usize).copied().unwrap_or(0) };
            let a = cm[rd(o) as usize];
            let b = if low { cm[rd(o + 1) as usize] } else { 0 };
            scr.pixels[o as usize] = a;
            if low {
                scr.pixels[o as usize + 1] = b;
            }
            self.fuzzpos += 1;
            if self.fuzzpos == FUZZTABLE.len() {
                self.fuzzpos = 0;
            }
        }
    }

    /// R_DrawMaskedColumn: strips starting at header offset `hdr` of `src`,
    /// with `limit` as the end of the readable strips.
    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(
        &mut self,
        scr: &mut Screen,
        src: &[u8],
        hdr: isize,
        limit: usize,
        x: i32,
        texturemid: Fixed,
        sprtopscreen: Fixed,
        spryscale: Fixed,
        iscale: Fixed,
        ceil: i32,
        floor: i32,
        cmap: ColMap,
    ) {
        if hdr < 0 {
            return;
        }
        let mut h = hdr as usize;
        let mut guard = 0;
        loop {
            if h >= limit || h >= src.len() {
                break;
            }
            let topdelta = src[h];
            if topdelta == 0xff {
                break;
            }
            let length = src.get(h + 1).copied().unwrap_or(0) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= floor {
                yh = floor - 1;
            }
            if yl <= ceil {
                yl = ceil + 1;
            }
            if yl <= yh {
                let c = ColDraw {
                    src,
                    base: h as isize + 3,
                    x,
                    yl,
                    yh,
                    texturemid: texturemid.wrapping_sub((topdelta as i32) << FRACBITS),
                    iscale,
                };
                match cmap {
                    ColMap::Fuzz => self.draw_fuzz_column(scr, x, yl, yh),
                    ColMap::Map(m, 0) => self.draw_column(scr, &c, m),
                    ColMap::Map(m, t) => self.draw_translated_column(scr, &c, m, t),
                }
            }
            h += length as usize + 4;
            guard += 1;
            if guard > 100000 {
                break;
            }
        }
    }

    // ---------------------------------------------------------------
    // planes (§6)

    fn clear_planes(&mut self) {
        for i in 0..self.viewwidth as usize {
            self.floorclip[i] = self.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.lastvisplane = 0;
        self.openings.clear();
        let angle = fine(self.viewangle.wrapping_sub(ANG90));
        self.basexscale = fixed_div(finecosine(angle), self.centerxfrac);
        self.baseyscale = fixed_div(finesine(angle), self.centerxfrac).wrapping_neg();
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, lightlevel: i32) -> usize {
        if self.lastvisplane == MAXVISPLANES {
            crate::fatal("R_FindPlane: no more visplanes");
        }
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        let p = &mut self.visplanes[i];
        p.height = height;
        p.picnum = picnum;
        p.lightlevel = lightlevel;
        p.minx = SCREENWIDTH as i32;
        p.maxx = -1;
        p.top = [0xff; SCREENWIDTH + 2];
        i
    }

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == self.sky_flat {
            height = 0;
            lightlevel = 0;
        }
        for i in 0..self.lastvisplane {
            let p = &self.visplanes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i;
            }
        }
        self.new_plane(height, picnum, lightlevel)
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
        let (h, pic, light) = (p.height, p.picnum, p.lightlevel);
        let n = self.new_plane(h, pic, light);
        self.visplanes[n].minx = start;
        self.visplanes[n].maxx = stop;
        n
    }

    fn draw_planes(&mut self, g: &Game, scr: &mut Screen) {
        for pi in 0..self.lastvisplane {
            let (minx, maxx, picnum, height, lightlevel) = {
                let p = &self.visplanes[pi];
                (p.minx, p.maxx, p.picnum, p.height, p.lightlevel)
            };
            if minx > maxx {
                continue;
            }
            if picnum == self.sky_flat {
                let iscale = self.pspriteiscale >> self.detailshift;
                for x in minx..=maxx {
                    let yl = self.visplanes[pi].top[(x + 1) as usize] as i32;
                    let yh = self.visplanes[pi].bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let (src, base) = self.data.column(self.sky_tex, angle as i32);
                        let c = ColDraw { src, base: base as isize, x, yl, yh, texturemid: 100 * FRACUNIT, iscale };
                        self.draw_column(scr, &c, 0);
                    }
                }
                continue;
            }
            let flatlump = self.data.firstflat as i64 + tr(&g.flattranslation, picnum) as i64;
            let planeheight = height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize;
            {
                let p = &mut self.visplanes[pi];
                p.top[(maxx + 2) as usize] = 0xff;
                p.top[minx as usize] = 0xff;
            }
            let stop = maxx + 1;
            let mut spans: Vec<(i32, i32, i32)> = Vec::new();
            for x in minx..=stop {
                let p = &self.visplanes[pi];
                let (t1, b1) = (p.top[x as usize] as i32, p.bottom[x as usize] as i32);
                let (t2, b2) = if (x + 1) as usize <= SCREENWIDTH + 1 {
                    (p.top[(x + 1) as usize] as i32, p.bottom[(x + 1) as usize] as i32)
                } else {
                    (0xff, 0xff)
                };
                self.make_spans(x, t1, b1, t2, b2, &mut spans);
            }
            let flat = self.data.flat(flatlump);
            let mut flatbuf = [0u8; 4096];
            let n = flat.len().min(4096);
            flatbuf[..n].copy_from_slice(&flat[..n]);
            for (y, x1, x2) in spans {
                self.map_plane(scr, &flatbuf, planeheight, light, y, x1, x2);
            }
        }
    }

    fn make_spans(&mut self, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, spans: &mut Vec<(i32, i32, i32)>) {
        while t1 < t2 && t1 <= b1 {
            spans.push((t1, self.spanstart[(t1 & 255) as usize], x - 1));
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            spans.push((b1, self.spanstart[(b1 & 255) as usize], x - 1));
            b1 -= 1;
        }
        while t2 < t1 && t2 <= b2 {
            self.spanstart[(t2 & 255) as usize] = x;
            t2 += 1;
        }
        while b2 > b1 && b2 >= t2 {
            self.spanstart[(b2 & 255) as usize] = x;
            b2 -= 1;
        }
    }

    fn map_plane(&self, scr: &mut Screen, flat: &[u8; 4096], planeheight: Fixed, light: usize, y: i32, x1: i32, x2: i32) {
        if x2 < x1 || x1 < 0 || x2 >= self.viewwidth || y < 0 || y >= self.viewheight {
            return;
        }
        let distance = fixed_mul(planeheight, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let colormap = match self.fixedcolormap {
            Some(f) => f,
            None => {
                let mut index = ((distance as u32) >> LIGHTZSHIFT) as usize;
                if index >= MAXLIGHTZ {
                    index = MAXLIGHTZ - 1;
                }
                self.zlight[light][index]
            }
        };
        let cm = &self.data.colormaps[colormap * 256..colormap * 256 + 256];
        // R_DrawSpan with 6.10 packing
        let mut position: u32 = (((xfrac as u32) << 10) & 0xffff_0000) | (((yfrac >> 6) as u32) & 0x0000_ffff);
        let step: u32 = (((xstep as u32) << 10) & 0xffff_0000) | (((ystep >> 6) as u32) & 0x0000_ffff);
        let row = (y + self.viewwindowy) as usize * SCREENWIDTH;
        let low = self.detailshift == 1;
        for x in x1..=x2 {
            let ytemp = (position >> 4) & 0x0fc0;
            let xtemp = position >> 26;
            let spot = (xtemp | ytemp) as usize;
            let c = cm[flat[spot] as usize];
            if low {
                let o = row + (self.viewwindowx + 2 * x) as usize;
                scr.pixels[o] = c;
                scr.pixels[o + 1] = c;
            } else {
                scr.pixels[row + (self.viewwindowx + x) as usize] = c;
            }
            position = position.wrapping_add(step);
        }
    }

    // ---------------------------------------------------------------
    // objects (§8, §9)

    fn add_sprites(&mut self, g: &Game, sec: usize, ghost: &Option<crate::game::speedrun::GhostView>) {
        if self.sector_frame[sec] == self.framecount {
            return;
        }
        self.sector_frame[sec] = self.framecount;
        let s = &g.lvl.sectors[sec];
        let lightnum = ((s.lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize;
        let mut t = s.thinglist;
        let mut guard = 0;
        while let Some(id) = t {
            let m = &g.mobjs[id];
            self.project_sprite(m.x, m.y, m.z, m.angle, m.sprite, m.frame, m.flags, lightnum, false);
            t = m.snext;
            guard += 1;
            if guard > 1_000_000 {
                break;
            }
        }
        if let Some(gh) = ghost {
            if gh.sector == sec {
                self.project_sprite(gh.x, gh.y, gh.z, gh.angle, gh.sprite, gh.frame, MF_SHADOWED, lightnum, true);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn project_sprite(&mut self, x: Fixed, y: Fixed, z: Fixed, angle: Angle, sprite: i32, frame: i32, flags: i32, light: usize, ghost: bool) {
        let tr_x = x.wrapping_sub(self.viewx);
        let tr_y = y.wrapping_sub(self.viewy);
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
        let fr = (frame & FF_FRAMEMASK) as usize;
        let sf = match self.data.sprites.get(sprite as usize).and_then(|d| d.frames.get(fr)) {
            Some(f) => *f,
            None => {
                if ghost {
                    return;
                }
                crate::fatal(&format!("R_ProjectSprite: invalid sprite number {} frame {}", sprite, frame));
            }
        };
        let (lump, flip) = if sf.rotate {
            let ang = point_to_angle2(self.viewx, self.viewy, x, y);
            let rot = (ang.wrapping_sub(angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        let ph = crate::draw::video::patch_header(self.data.sprite_lump(lump));
        let spritewidth = ph.width << FRACBITS;
        tx = tx.wrapping_sub(ph.leftoffset << FRACBITS);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(spritewidth);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let gzt = z.wrapping_add(ph.topoffset << FRACBITS);
        let vx1 = if x1 < 0 { 0 } else { x1 };
        let vx2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
        let iscale = fixed_div(FRACUNIT, xscale);
        let (mut startfrac, xiscale) = if flip { (spritewidth - 1, iscale.wrapping_neg()) } else { (0, iscale) };
        if vx1 > x1 {
            startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
        }
        let colormap = if flags & MF_SHADOWED != 0 {
            ColMap::Fuzz
        } else {
            let trans = ((flags & MF_COLOR) >> 26) as usize;
            let m = if let Some(f) = self.fixedcolormap {
                f
            } else if frame & FF_FULLBRIGHT != 0 {
                0
            } else {
                let mut index = (xscale >> (LIGHTSCALESHIFT - self.detailshift)) as i64;
                if index >= MAXLIGHTSCALE as i64 {
                    index = MAXLIGHTSCALE as i64 - 1;
                }
                if index < 0 {
                    index = 0;
                }
                self.scalelight[light][index as usize]
            };
            ColMap::Map(m, trans)
        };
        self.vissprites.push(VisSprite {
            x1: vx1,
            x2: vx2,
            gx: x,
            gy: y,
            gz: z,
            gzt,
            startfrac,
            scale: xscale.wrapping_shl(self.detailshift as u32),
            xiscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            lump,
            colormap,
        });
    }

    fn draw_vis_sprite(&mut self, scr: &mut Screen, vis: &VisSprite, cliptop: &[i16], clipbot: &[i16]) {
        let data = std::mem::replace(&mut self.data.wad, crate::game::wad::Wad::default());
        let patch = data.lump(vis.lump);
        let ph = crate::draw::video::patch_header(patch);
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= ph.width {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let ofs = crate::draw::video::patch_column_ofs(patch, texturecolumn);
            self.draw_masked_column(
                scr,
                patch,
                ofs as isize,
                patch.len(),
                x,
                vis.texturemid,
                sprtopscreen,
                spryscale,
                iscale,
                cliptop[x as usize] as i32,
                clipbot[x as usize] as i32,
                vis.colormap,
            );
            frac = frac.wrapping_add(vis.xiscale);
        }
        self.data.wad = data;
    }

    fn clip_value(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::None => -2,
            Clip::ScreenH => self.viewheight as i16,
            Clip::NegOne => -1,
            Clip::Open(b) => self.openings.get((b + x as isize) as usize).copied().unwrap_or(0),
        }
    }

    fn point_on_seg_side(g: &Game, x: Fixed, y: Fixed, seg: usize) -> i32 {
        let s = &g.lvl.segs[seg];
        let v1 = g.lvl.vertexes[s.v1];
        let v2 = g.lvl.vertexes[s.v2];
        let (lx, ly) = (v1.x, v1.y);
        let ldx = v2.x.wrapping_sub(lx);
        let ldy = v2.y.wrapping_sub(ly);
        if ldx == 0 {
            if x <= lx {
                return (ldy > 0) as i32;
            }
            return (ldy < 0) as i32;
        }
        if ldy == 0 {
            if y <= ly {
                return (ldx < 0) as i32;
            }
            return (ldx > 0) as i32;
        }
        let dx = x.wrapping_sub(lx);
        let dy = y.wrapping_sub(ly);
        if ((ldy ^ ldx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
            if ((ldy ^ dx) as u32) & 0x8000_0000 != 0 {
                return 1;
            }
            return 0;
        }
        let left = fixed_mul(ldy >> FRACBITS, dx);
        let right = fixed_mul(dy, ldx >> FRACBITS);
        if right < left { 0 } else { 1 }
    }

    fn draw_sprite(&mut self, g: &Game, scr: &mut Screen, spr: &VisSprite) {
        let mut clipbot = [-2i16; SCREENWIDTH];
        let mut cliptop = [-2i16; SCREENWIDTH];
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) {
                continue;
            }
            let r1 = if ds.x1 < spr.x1 { spr.x1 } else { ds.x1 };
            let r2 = if ds.x2 > spr.x2 { spr.x2 } else { ds.x2 };
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && Self::point_on_seg_side(g, spr.gx, spr.gy, ds.curline) == 0) {
                if ds.maskedtexturecol.is_some() {
                    self.render_masked_seg_range(g, scr, di, r1, r2);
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
        self.draw_vis_sprite(scr, spr, &cliptop, &clipbot);
    }

    fn render_masked_seg_range(&mut self, g: &Game, scr: &mut Screen, di: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[di];
        let base = match ds.maskedtexturecol {
            Some(b) => b,
            None => return,
        };
        let seg = &g.lvl.segs[ds.curline];
        let front = &g.lvl.sectors[seg.frontsector];
        let back = match seg.backsector {
            Some(b) => &g.lvl.sectors[b],
            None => return,
        };
        let side = &g.lvl.sides[seg.sidedef];
        let line = &g.lvl.lines[seg.linedef];
        let texnum = tr(&g.texturetranslation, side.midtexture);
        let v1 = g.lvl.vertexes[seg.v1];
        let v2 = g.lvl.vertexes[seg.v2];
        let walllights = self.wall_light(front.lightlevel, v1.x, v1.y, v2.x, v2.y);
        let rw_scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(rw_scalestep));
        let theight = self.data.textures.get(texnum as usize).map(|t| t.height << FRACBITS).unwrap_or(0);
        let mut texturemid = if line.flags & ML_DONTPEGBOTTOM != 0 {
            let h = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            h.wrapping_add(theight).wrapping_sub(self.viewz)
        } else {
            let h = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            h.wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let data = std::mem::take(&mut self.data.textures);
        let wad = std::mem::take(&mut self.data.wad);
        for x in x1..=x2 {
            let oi = (base + x as isize) as usize;
            let col = self.openings[oi];
            if col != MAXSHORT {
                let colormap = match self.fixedcolormap {
                    Some(f) => f,
                    None => {
                        let mut index = ((spryscale as u32) >> LIGHTSCALESHIFT) as usize;
                        if index >= MAXLIGHTSCALE {
                            index = MAXLIGHTSCALE - 1;
                        }
                        self.scalelight[walllights][index]
                    }
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32)) as i32;
                if let Some(t) = data.get(texnum as usize) {
                    let c = (col as i32 & t.widthmask) as usize;
                    let (src, start, limit): (&[u8], isize, usize) = match t.cols.get(c).copied().unwrap_or(data::ColSrc::Empty) {
                        data::ColSrc::Patch(l, o) => {
                            let d = wad.lump(l);
                            (d, o as isize - 3, d.len())
                        }
                        data::ColSrc::Comp(o) => (&t.composite, o as isize - 3, t.comp_len),
                        data::ColSrc::Empty => (&t.composite, -3, t.comp_len),
                    };
                    let ceil = self.clip_value(ds.sprtopclip, x) as i32;
                    let floor = self.clip_value(ds.sprbottomclip, x) as i32;
                    self.draw_masked_column(scr, src, start, limit, x, texturemid, sprtopscreen, spryscale, iscale, ceil, floor, ColMap::Map(colormap, 0));
                }
                self.openings[oi] = MAXSHORT;
            }
            spryscale = spryscale.wrapping_add(rw_scalestep);
        }
        self.data.textures = data;
        self.data.wad = wad;
    }

    fn draw_masked(&mut self, g: &Game, scr: &mut Screen, p: usize) {
        if !self.vissprites.is_empty() {
            let mut sorted = std::mem::take(&mut self.vissprites);
            sorted.sort_by(|a, b| a.scale.cmp(&b.scale));
            for spr in &sorted {
                self.draw_sprite(g, scr, spr);
            }
            self.vissprites = sorted;
        }
        for di in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[di].maskedtexturecol.is_some() {
                let (a, b) = (self.drawsegs[di].x1, self.drawsegs[di].x2);
                self.render_masked_seg_range(g, scr, di, a, b);
            }
        }
        self.draw_player_sprites(g, scr, p);
    }

    fn draw_player_sprites(&mut self, g: &Game, scr: &mut Screen, p: usize) {
        let pl = &g.players[p];
        let mo = match pl.mo {
            Some(m) => &g.mobjs[m],
            None => return,
        };
        let sec = g.lvl.subsectors.get(mo.subsector).map(|s| s.sector).unwrap_or(0);
        let lightlevel = g.lvl.sectors.get(sec).map(|s| s.lightlevel).unwrap_or(0);
        let light = ((lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize;
        let top = [-1i16; SCREENWIDTH];
        let bot = [self.viewheight as i16; SCREENWIDTH];
        for psp in pl.psprites.iter() {
            if psp.state == 0 {
                continue;
            }
            let st = g.info.states[psp.state as usize];
            let fr = (st.frame & FF_FRAMEMASK) as usize;
            let sf = match self.data.sprites.get(st.sprite as usize).and_then(|d| d.frames.get(fr)) {
                Some(f) => *f,
                None => crate::fatal(&format!("R_ProjectSprite: invalid sprite number {} frame {}", st.sprite, st.frame)),
            };
            let lump = sf.lump[0];
            let flip = sf.flip[0];
            let ph = crate::draw::video::patch_header(self.data.sprite_lump(lump));
            let spritewidth = ph.width << FRACBITS;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(ph.leftoffset << FRACBITS);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(spritewidth);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let texturemid = (100 << FRACBITS) + FRACUNIT / 2 - (psp.sy.wrapping_sub(ph.topoffset << FRACBITS));
            let vx1 = if x1 < 0 { 0 } else { x1 };
            let vx2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
            let (mut startfrac, xiscale) =
                if flip { (spritewidth - 1, self.pspriteiscale.wrapping_neg()) } else { (0, self.pspriteiscale) };
            if vx1 > x1 {
                startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
            }
            let inv = pl.powers[PW_INVISIBILITY];
            let colormap = if inv > 4 * 32 || inv & 8 != 0 {
                ColMap::Fuzz
            } else if let Some(f) = self.fixedcolormap {
                ColMap::Map(f, 0)
            } else if st.frame & FF_FULLBRIGHT != 0 {
                ColMap::Map(0, 0)
            } else {
                ColMap::Map(self.scalelight[light][MAXLIGHTSCALE - 1], 0)
            };
            let vis = VisSprite {
                x1: vx1,
                x2: vx2,
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac,
                scale: self.pspritescale.wrapping_shl(self.detailshift as u32),
                xiscale,
                texturemid,
                lump,
                colormap,
            };
            self.draw_vis_sprite(scr, &vis, &top, &bot);
        }
    }
}

const SIL_BOTH: i32 = 3;
