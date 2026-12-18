//! The 3D view (chapter 09): walls, floors and ceilings, sky, objects, walls with holes, the weapon, the view border.
//! A port of the original r_*.c behaviour, including its quirks.

use super::rdata::{ColSrc, RData, SpriteDims};
use super::video::{self, draw_patch, Palettes, SCREENHEIGHT, SCREENWIDTH};
use crate::game::fatal;
use crate::game::fixed::*;
use crate::game::level::*;
use crate::game::mobj::{MF_SHADOW, MF_TRANSLATION, MF_TRANSSHIFT};
use crate::game::{Game, GameMode, PW_INVISIBILITY};

const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const MAXSEGS: usize = 32;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const LIGHTLEVELS: usize = 16;
const MAXLIGHTSCALE: usize = 48;
const MAXLIGHTZ: usize = 128;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const FF_FRAMEMASK: i32 = 0x7fff;
const FF_FULLBRIGHT: i32 = 0x8000;
const MAXSHORT: i16 = 0x7fff;

const FUZZTABLE: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, //
    1, 1, 1, -1, 1, 1, 1, -1, -1, -1, //
    -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, //
    -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, //
    -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

#[derive(Clone, Copy, PartialEq)]
enum Clip {
    None,
    ScreenH,
    NegOne,
    /// openings[base + x]
    Open(isize),
}

#[derive(Clone, Copy)]
struct DrawSeg {
    x1: i32,
    x2: i32,
    curline: usize,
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

struct Visplane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    /// Index x + 1 (one pad on each side).
    top: [u8; SCREENWIDTH + 2],
    bottom: [u8; SCREENWIDTH + 2],
}

impl Visplane {
    fn new() -> Visplane {
        Visplane { height: 0, picnum: 0, lightlevel: 0, minx: 0, maxx: 0, top: [0xff; SCREENWIDTH + 2], bottom: [0; SCREENWIDTH + 2] }
    }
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
    patch: usize,
    /// Light table, None for a shadow.
    colormap: Option<usize>,
    mobjflags: i32,
}

#[derive(Clone, Copy, Default)]
struct ClipRange {
    first: i32,
    last: i32,
}

/// Values fixed for one picture that the column and span drawers need.
#[derive(Clone, Copy)]
struct ViewGeom {
    winx: i32,
    winy: i32,
    detailshift: i32,
    centery: i32,
    viewheight: i32,
}

/// One column to draw (R_DrawColumn's globals).
struct Dc<'a> {
    x: i32,
    yl: i32,
    yh: i32,
    iscale: Fixed,
    texturemid: Fixed,
    colormap: usize,
    src: &'a [u8],
    start: isize,
}

#[inline]
fn byte_at(src: &[u8], i: isize) -> u8 {
    if i < 0 {
        0
    } else {
        *src.get(i as usize).unwrap_or(&0)
    }
}

/// Plain column, with remainder by 128 (or without, for translated columns).
fn draw_column(scr: &mut [u8], g: &ViewGeom, dc: &Dc, cmaps: &[u8], trans: Option<&[u8; 256]>) {
    let count = dc.yh - dc.yl;
    if count < 0 {
        return;
    }
    if dc.x as u32 >= SCREENWIDTH as u32 || dc.yl < 0 || dc.yh >= SCREENHEIGHT as i32 {
        fatal(&format!("R_DrawColumn: {} to {} at {}", dc.yl, dc.yh, dc.x));
    }
    let cm = &cmaps[dc.colormap * 256..dc.colormap * 256 + 256];
    let sx = (g.winx + (dc.x << g.detailshift)) as usize;
    let mut frac = dc.texturemid.wrapping_add((dc.yl - g.centery).wrapping_mul(dc.iscale));
    for y in dc.yl..=dc.yh {
        let c = match trans {
            None => cm[byte_at(dc.src, dc.start + ((frac >> FRACBITS) & 127) as isize) as usize],
            Some(t) => cm[t[byte_at(dc.src, dc.start + (frac >> FRACBITS) as isize) as usize] as usize],
        };
        let o = (g.winy + y) as usize * SCREENWIDTH + sx;
        if o < scr.len() {
            scr[o] = c;
            if g.detailshift == 1 && o + 1 < scr.len() {
                scr[o + 1] = c;
            }
        }
        frac = frac.wrapping_add(dc.iscale);
    }
}

fn draw_fuzz_column(scr: &mut [u8], g: &ViewGeom, dc: &Dc, cmaps: &[u8], fuzzpos: &mut usize) {
    let mut yl = dc.yl;
    let mut yh = dc.yh;
    if yl == 0 {
        yl = 1;
    }
    if yh == g.viewheight - 1 {
        yh = g.viewheight - 2;
    }
    if yh - yl < 0 {
        return;
    }
    if dc.x as u32 >= SCREENWIDTH as u32 || yl < 0 || yh >= SCREENHEIGHT as i32 {
        fatal(&format!("R_DrawFuzzColumn: {} to {} at {}", yl, yh, dc.x));
    }
    let cm = &cmaps[6 * 256..7 * 256];
    let sx = (g.winx + (dc.x << g.detailshift)) as isize;
    for y in yl..=yh {
        let o = (g.winy + y) as isize * SCREENWIDTH as isize + sx;
        let off = FUZZTABLE[*fuzzpos] as isize * SCREENWIDTH as isize;
        for k in 0..(1 + g.detailshift as isize) {
            let p = o + k;
            let src = p + off;
            if p >= 0 && (p as usize) < scr.len() {
                let v = if src >= 0 && (src as usize) < scr.len() { scr[src as usize] } else { 0 };
                scr[p as usize] = cm[v as usize];
            }
        }
        *fuzzpos += 1;
        if *fuzzpos == FUZZTABLE.len() {
            *fuzzpos = 0;
        }
    }
}

fn abs_angle_diff_to_90(a: Angle) -> Angle {
    // size of a signed difference, at most 90 degrees
    let s = a as i32;
    let m = s.wrapping_abs() as u32;
    if m > ANG90 { ANG90 } else { m }
}

/// Side of a line through (lx,ly) with direction (ldx,ldy): R_PointOnSide / R_PointOnSegSide.
fn point_on_side(x: Fixed, y: Fixed, lx: Fixed, ly: Fixed, ldx: Fixed, ldy: Fixed) -> usize {
    if ldx == 0 {
        if x <= lx {
            return (ldy > 0) as usize;
        }
        return (ldy < 0) as usize;
    }
    if ldy == 0 {
        if y <= ly {
            return (ldx < 0) as usize;
        }
        return (ldx > 0) as usize;
    }
    let dx = x.wrapping_sub(lx);
    let dy = y.wrapping_sub(ly);
    if (ldy ^ ldx ^ dx ^ dy) < 0 {
        if (ldy ^ dx) < 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(ldy >> FRACBITS, dx);
    let right = fixed_mul(dy, ldx >> FRACBITS);
    if right < left { 0 } else { 1 }
}

const CHECKCOORD: [[usize; 4]; 12] = [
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
    [0, 0, 0, 0],
];

/// State of the wall piece being stored (r_segs.c globals).
#[derive(Default)]
struct SegState {
    rw_x: i32,
    rw_stopx: i32,
    rw_scale: Fixed,
    rw_scalestep: Fixed,
    rw_normalangle: Angle,
    rw_distance: Fixed,
    rw_offset: Fixed,
    rw_centerangle: Angle,
    rw_midtexturemid: Fixed,
    rw_toptexturemid: Fixed,
    rw_bottomtexturemid: Fixed,
    midtexture: i32,
    toptexture: i32,
    bottomtexture: i32,
    maskedtexture: bool,
    segtextured: bool,
    markfloor: bool,
    markceiling: bool,
    walllights: usize, // light step row, or usize::MAX for fixed
    topfrac: Fixed,
    topstep: Fixed,
    bottomfrac: Fixed,
    bottomstep: Fixed,
    pixhigh: Fixed,
    pixhighstep: Fixed,
    pixlow: Fixed,
    pixlowstep: Fixed,
    maskedcol_base: isize,
}

pub struct Renderer {
    /// Requested view size setting 3..11 and detail (0 high, 1 low).
    pub screenblocks: i32,
    pub detail: i32,
    setsizeneeded: bool,
    rd: RData,
    sprdims: std::collections::HashMap<usize, SpriteDims>,

    // View size dependent values.
    viewwidth: i32,
    scaledviewwidth: i32,
    viewheight: i32,
    detailshift: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    viewwindowx: i32,
    viewwindowy: i32,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    scalelight: [[u8; MAXLIGHTSCALE]; LIGHTLEVELS],
    zlight: [[u8; MAXLIGHTZ]; LIGHTLEVELS],
    pspritescale: Fixed,
    pspriteiscale: Fixed,

    // Per picture.
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: Option<usize>,
    solidsegs: Vec<ClipRange>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    visplanes: Vec<Visplane>,
    lastvisplane: usize,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    floorclip: [i16; SCREENWIDTH],
    ceilingclip: [i16; SCREENWIDTH],
    vissprites: Vec<VisSprite>,
    sector_seen: Vec<u32>,
    framecount: u32,
    mapped: Vec<usize>,
    frontsector: usize,
    backsector: Option<usize>,
    curline: usize,
    rw_angle1: Angle,
    spritelights: usize,
    basexscale: Fixed,
    baseyscale: Fixed,
    spanstart: [i32; SCREENHEIGHT],
    /// Position in the shadow pattern; never set back (ch09 §12.1).
    fuzzpos: usize,
}

impl Renderer {
    pub fn new(game: &Game) -> Renderer {
        let mut r = Renderer {
            screenblocks: 9,
            detail: 0,
            setsizeneeded: true,
            rd: RData::load(game),
            sprdims: std::collections::HashMap::new(),
            viewwidth: 0,
            scaledviewwidth: 0,
            viewheight: 0,
            detailshift: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            viewangletox: vec![0; FINEANGLES / 2],
            xtoviewangle: vec![0; SCREENWIDTH + 1],
            clipangle: 0,
            yslope: vec![0; SCREENHEIGHT],
            distscale: vec![0; SCREENWIDTH],
            scalelight: [[0; MAXLIGHTSCALE]; LIGHTLEVELS],
            zlight: [[0; MAXLIGHTZ]; LIGHTLEVELS],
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
            solidsegs: vec![ClipRange::default(); 4096],
            newend: 0,
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            openings: Vec::with_capacity(MAXOPENINGS),
            visplanes: (0..MAXVISPLANES).map(|_| Visplane::new()).collect(),
            lastvisplane: 0,
            floorplane: None,
            ceilingplane: None,
            floorclip: [0; SCREENWIDTH],
            ceilingclip: [0; SCREENWIDTH],
            vissprites: Vec::with_capacity(MAXVISSPRITES),
            sector_seen: Vec::new(),
            framecount: 0,
            mapped: Vec::new(),
            frontsector: 0,
            backsector: None,
            curline: 0,
            rw_angle1: 0,
            spritelights: 0,
            basexscale: 0,
            baseyscale: 0,
            spanstart: [0; SCREENHEIGHT],
            fuzzpos: 0,
        };
        // zlight (R_InitLightTables)
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2 * 32 / LIGHTLEVELS) as i32;
            for j in 0..MAXLIGHTZ {
                let mut scale = fixed_div((SCREENWIDTH as i32 / 2) * FRACUNIT, ((j + 1) as i32) << 20);
                scale >>= 12;
                let level = (startmap - scale / 2).clamp(0, 31);
                r.zlight[i][j] = level as u8;
            }
        }
        r.execute_set_view_size();
        r
    }

    /// Requests a view size / detail change; it takes effect at the start of the next picture (ch09 §2).
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        self.screenblocks = blocks.clamp(3, 11);
        self.detail = detail.clamp(0, 1);
        self.setsizeneeded = true;
    }

    /// Applies a pending view size change. Returns true if one was applied.
    pub fn execute_set_view_size(&mut self) -> bool {
        if !self.setsizeneeded {
            return false;
        }
        self.setsizeneeded = false;
        let blocks = self.screenblocks;
        if blocks == 11 {
            self.scaledviewwidth = SCREENWIDTH as i32;
            self.viewheight = SCREENHEIGHT as i32;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.detailshift = self.detail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        self.projection = self.centerxfrac;
        self.viewwindowx = (SCREENWIDTH as i32 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == SCREENWIDTH as i32 { 0 } else { (168 - self.viewheight) >> 1 };
        // R_InitTextureMapping
        let focallength = fixed_div(self.centerxfrac, finetangent((FINEANGLES / 4 + 2048 / 2) as i64));
        let vw = self.viewwidth;
        for i in 0..FINEANGLES / 2 {
            let ft = finetangent(i as i64);
            let t = if ft > FRACUNIT * 2 {
                -1
            } else if ft < -FRACUNIT * 2 {
                vw + 1
            } else {
                let t = fixed_mul(ft, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(-1, vw + 1)
            };
            self.viewangletox[i] = t;
        }
        for x in 0..=vw {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..FINEANGLES / 2 {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == vw + 1 {
                self.viewangletox[i] = vw;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * vw / SCREENWIDTH as i32;
        self.pspriteiscale = FRACUNIT * SCREENWIDTH as i32 / vw;
        for i in 0..self.viewheight {
            let dy = ((i - self.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            let dy = dy.abs();
            self.yslope[i as usize] = fixed_div((vw << self.detailshift) / 2 * FRACUNIT, dy);
        }
        for i in 0..vw as usize {
            let cosadj = finecosine(fine(self.xtoviewangle[i])).abs();
            self.distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2 * 32 / LIGHTLEVELS) as i32;
            for j in 0..MAXLIGHTSCALE as i32 {
                let level = startmap - j * SCREENWIDTH as i32 / (vw << self.detailshift) / 2;
                self.scalelight[i][j as usize] = level.clamp(0, 31) as u8;
            }
        }
        true
    }

    /// Position and size of the 3D view on the screen: (x, y, width, height).
    pub fn view_window(&self) -> (i32, i32, i32, i32) {
        (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight)
    }

    fn geom(&self) -> ViewGeom {
        ViewGeom { winx: self.viewwindowx, winy: self.viewwindowy, detailshift: self.detailshift, centery: self.centery, viewheight: self.viewheight }
    }

    // ------------------------------------------------------------------ border

    /// The border background (R_FillBackScreen): rows 0..167 of a full screen.
    fn back_screen(&self, game: &Game) -> Vec<u8> {
        let mut b = vec![0u8; SCREENWIDTH * SCREENHEIGHT];
        let name = if game.gamemode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" };
        let flat = game.wad.lump_by_name(name);
        for y in 0..168usize {
            for x in 0..SCREENWIDTH {
                b[y * SCREENWIDTH + x] = *flat.get(((y & 63) << 6) + (x & 63)).unwrap_or(&0);
            }
        }
        let (l, t, w, h) = (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight);
        let p = |n: &str| game.wad.lump_by_name(n);
        let mut x = 0;
        while x < w {
            draw_patch(&mut b, l + x, t - 8, p("BRDR_T"), false);
            x += 8;
        }
        let mut x = 0;
        while x < w {
            draw_patch(&mut b, l + x, t + h, p("BRDR_B"), false);
            x += 8;
        }
        let mut y = 0;
        while y < h {
            draw_patch(&mut b, l - 8, t + y, p("BRDR_L"), false);
            y += 8;
        }
        let mut y = 0;
        while y < h {
            draw_patch(&mut b, l + w, t + y, p("BRDR_R"), false);
            y += 8;
        }
        draw_patch(&mut b, l - 8, t - 8, p("BRDR_TL"), false);
        draw_patch(&mut b, l + w, t - 8, p("BRDR_TR"), false);
        draw_patch(&mut b, l - 8, t + h, p("BRDR_BL"), false);
        draw_patch(&mut b, l + w, t + h, p("BRDR_BR"), false);
        b
    }

    /// Paints the view border pattern around a small view (ch09 §14.1).
    pub fn draw_view_border(&self, game: &Game, screen: &mut [u8]) {
        if self.scaledviewwidth == SCREENWIDTH as i32 {
            return;
        }
        let b = self.back_screen(game);
        let (l, t, w, h) = (self.viewwindowx, self.viewwindowy, self.scaledviewwidth, self.viewheight);
        for y in 0..168i32 {
            for x in 0..SCREENWIDTH as i32 {
                if y >= t && y < t + h && x >= l && x < l + w {
                    continue;
                }
                let o = y as usize * SCREENWIDTH + x as usize;
                screen[o] = b[o];
            }
        }
    }

    /// Restores the border pattern in rows y..y+h outside the view (ch10 §0.5), with the original's wrong
    /// right strip in low detail.
    pub fn restore_border_rows(&self, game: &Game, screen: &mut [u8], y: i32, h: i32) {
        if self.viewwindowx == 0 {
            return;
        }
        let b = self.back_screen(game);
        let copy = |screen: &mut [u8], ofs: usize, count: usize| {
            let end = (ofs + count).min(SCREENWIDTH * 168);
            if ofs < end {
                screen[ofs..end].copy_from_slice(&b[ofs..end]);
            }
        };
        for row in y.max(0)..(y + h).min(SCREENHEIGHT as i32) {
            let yo = row as usize * SCREENWIDTH;
            if row < self.viewwindowy || row >= self.viewwindowy + self.viewheight {
                copy(screen, yo, SCREENWIDTH);
            } else {
                copy(screen, yo, self.viewwindowx as usize);
                copy(screen, yo + (self.viewwindowx + self.viewwidth) as usize, self.viewwindowx as usize);
            }
        }
    }

    // ------------------------------------------------------------------ helpers

    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle2(self.viewx, self.viewy, x, y)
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
        let idx = (fixed_div(dy, dx) >> 5) as usize;
        let angle = tantoangle(idx.min(2048)).wrapping_add(ANG90);
        fixed_div(dx, finesine(fine(angle)))
    }

    fn sprite_dims(&mut self, game: &Game, lump: usize) -> SpriteDims {
        *self.sprdims.entry(lump).or_insert_with(|| RData::sprite_dims(&game.wad, lump))
    }

    /// Bytes of a wall texture column: (buffer, offset of pixel 0, is composite).
    fn get_column<'a>(rd: &'a RData, game: &'a Game, tex: i32, col: i32) -> (&'a [u8], usize, bool) {
        let t = match rd.textures.get(tex as usize) {
            Some(t) => t,
            None => return (&[], 0, false),
        };
        let c = (col & t.widthmask) as usize;
        match t.cols.get(c) {
            Some(ColSrc::Patch(l, o)) => (game.wad.lump(*l), *o, false),
            Some(ColSrc::Composite(o)) => (&t.composite, *o, true),
            None => (&t.composite, 0, true),
        }
    }

    fn tex_height(&self, tex: i32) -> Fixed {
        self.rd.textures.get(tex as usize).map(|t| t.height).unwrap_or(0)
    }

    fn translate_tex(game: &Game, t: i32) -> i32 {
        *game.texturetranslation.get(t as usize).unwrap_or(&t)
    }

    fn light_row(&self, lightlevel: i32) -> usize {
        ((lightlevel >> 4) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize
    }

    // ------------------------------------------------------------------ main

    /// Draws the 3D view of the given player into the screen (ch09 §13).
    pub fn render_player_view(&mut self, game: &mut Game, player: usize, screen: &mut [u8]) {
        self.execute_set_view_size();
        // ch09 §3: no view while the game clock is 0.
        if game.gametic == 0 {
            return;
        }
        {
            let g: &Game = &*game;
            if !self.setup_frame(g, player) {
                return;
            }
            self.mapped.clear();
            self.clear_clip_segs();
            self.drawsegs.clear();
            self.clear_planes();
            self.vissprites.clear();
            if g.level.nodes.is_empty() {
                self.subsector(g, 0, screen);
            } else {
                self.render_bsp_node(g, g.level.nodes.len() - 1, screen);
            }
            self.draw_planes(g, screen);
            self.draw_masked(g, player, screen);
        }
        for &l in &self.mapped {
            game.level.lines[l].flags |= ML_MAPPED;
        }
    }

    fn setup_frame(&mut self, g: &Game, player: usize) -> bool {
        let p = &g.players[player];
        let mo = match p.mo {
            Some(m) => &g.mobjs[m],
            None => return false,
        };
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewangle = mo.angle;
        self.extralight = p.extralight;
        // Project decision: before the first level tic the eye is at the body's z + 41.
        self.viewz = if g.leveltime == 0 { mo.z.wrapping_add(41 * FRACUNIT) } else { p.viewz };
        self.viewsin = finesine(fine(self.viewangle));
        self.viewcos = finecosine(fine(self.viewangle));
        self.fixedcolormap = if p.fixedcolormap != 0 { Some(p.fixedcolormap as usize) } else { None };
        self.framecount = self.framecount.wrapping_add(1);
        if self.sector_seen.len() != g.level.sectors.len() {
            self.sector_seen = vec![0; g.level.sectors.len()];
            self.framecount = 1;
        }
        true
    }

    fn clear_clip_segs(&mut self) {
        self.solidsegs[0] = ClipRange { first: -0x7fffffff, last: -1 };
        self.solidsegs[1] = ClipRange { first: self.viewwidth, last: 0x7fffffff };
        self.newend = 2;
    }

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

    // ------------------------------------------------------------------ BSP (r_bsp.c)

    fn render_bsp_node(&mut self, g: &Game, bspnum: usize, scr: &mut [u8]) {
        let node = &g.level.nodes[bspnum];
        let side = point_on_side(self.viewx, self.viewy, node.x, node.y, node.dx, node.dy);
        let c = node.children[side];
        if c & NF_SUBSECTOR != 0 {
            self.subsector(g, (c & !NF_SUBSECTOR) as usize, scr);
        } else {
            self.render_bsp_node(g, c as usize, scr);
        }
        let node = &g.level.nodes[bspnum];
        if self.check_bbox(&node.bbox[side ^ 1]) {
            let c = node.children[side ^ 1];
            if c & NF_SUBSECTOR != 0 {
                self.subsector(g, (c & !NF_SUBSECTOR) as usize, scr);
            } else {
                self.render_bsp_node(g, c as usize, scr);
            }
        }
    }

    fn check_bbox(&self, b: &[Fixed; 4]) -> bool {
        let boxx = if self.viewx <= b[BOXLEFT] {
            0
        } else if self.viewx < b[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= b[BOXTOP] {
            0
        } else if self.viewy > b[BOXBOTTOM] {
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
        let mut tspan = clip.wrapping_sub(angle2);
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
        if sx1 >= self.solidsegs[s].first && sx2 <= self.solidsegs[s].last {
            return false;
        }
        true
    }

    fn subsector(&mut self, g: &Game, num: usize, scr: &mut [u8]) {
        if num >= g.level.subsectors.len() {
            fatal(&format!("R_Subsector: ss {} with numss = {}", num, g.level.subsectors.len()));
        }
        let sub = &g.level.subsectors[num];
        let fs = sub.sector;
        self.frontsector = fs;
        let sec = &g.level.sectors[fs];
        self.floorplane = if sec.floorheight < self.viewz { Some(self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel, g)) } else { None };
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == g.skyflatnum {
            Some(self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel, g))
        } else {
            None
        };
        self.add_sprites(g, fs);
        for i in 0..sub.numlines {
            self.add_line(g, sub.firstline + i, scr);
        }
        if self.newend > MAXSEGS {
            fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, g: &Game, segi: usize, scr: &mut [u8]) {
        self.curline = segi;
        let seg = &g.level.segs[segi];
        let v1 = g.level.vertexes[seg.v1];
        let v2 = g.level.vertexes[seg.v2];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = angle1;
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
        let mut tspan = clip.wrapping_sub(angle2);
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
        self.backsector = seg.backsector;
        let front = &g.level.sectors[self.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = &g.level.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else {
                    if back.ceilingpic == front.ceilingpic
                        && back.floorpic == front.floorpic
                        && back.lightlevel == front.lightlevel
                        && g.level.sides[seg.sidedef].midtexture == 0
                    {
                        return;
                    }
                    false
                }
            }
        };
        if solid {
            self.clip_solid_wall_segment(g, x1, x2 - 1, scr);
        } else {
            self.clip_pass_wall_segment(g, x1, x2 - 1, scr);
        }
    }

    fn clip_solid_wall_segment(&mut self, g: &Game, first: i32, last: i32, scr: &mut [u8]) {
        let mut start = 0usize;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                // A new post, entirely visible.
                self.store_wall_range(g, first, last, scr);
                let mut next = self.newend;
                self.newend += 1;
                if self.newend >= self.solidsegs.len() {
                    fatal("R_ClipSolidWallSegment: solidsegs overflow");
                }
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = ClipRange { first, last };
                return;
            }
            let f = self.solidsegs[start].first;
            self.store_wall_range(g, first, f - 1, scr);
            self.solidsegs[start].first = first;
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].first - 1 {
            let (a, b) = (self.solidsegs[next].last + 1, self.solidsegs[next + 1].first - 1);
            self.store_wall_range(g, a, b, scr);
            next += 1;
            if last <= self.solidsegs[next].last {
                self.solidsegs[start].last = self.solidsegs[next].last;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].last + 1;
            self.store_wall_range(g, a, last, scr);
            self.solidsegs[start].last = last;
        }
        // crunch (with the original's off-by-one: one stale entry too many remains)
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
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass_wall_segment(&mut self, g: &Game, first: i32, last: i32, scr: &mut [u8]) {
        let mut start = 0usize;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(g, first, last, scr);
                return;
            }
            let f = self.solidsegs[start].first;
            self.store_wall_range(g, first, f - 1, scr);
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        while last >= self.solidsegs[start + 1].first - 1 {
            let (a, b) = (self.solidsegs[start].last + 1, self.solidsegs[start + 1].first - 1);
            self.store_wall_range(g, a, b, scr);
            start += 1;
            if last <= self.solidsegs[start].last {
                return;
            }
        }
        let a = self.solidsegs[start].last + 1;
        self.store_wall_range(g, a, last, scr);
    }

    // ------------------------------------------------------------------ planes (r_plane.c)

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32, g: &Game) -> usize {
        if picnum == g.skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        for i in 0..self.lastvisplane {
            let p = &self.visplanes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i;
            }
        }
        self.new_plane(height, picnum, lightlevel, SCREENWIDTH as i32, -1)
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.lastvisplane == MAXVISPLANES {
            fatal("R_FindPlane: no more visplanes");
        }
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        let p = &mut self.visplanes[i];
        p.height = height;
        p.picnum = picnum;
        p.lightlevel = lightlevel;
        p.minx = minx;
        p.maxx = maxx;
        p.top = [0xff; SCREENWIDTH + 2];
        i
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

    fn draw_planes(&mut self, g: &Game, scr: &mut [u8]) {
        if self.drawsegs.len() > MAXDRAWSEGS {
            fatal("R_DrawPlanes: drawsegs overflow");
        }
        if self.lastvisplane > MAXVISPLANES {
            fatal("R_DrawPlanes: visplane overflow");
        }
        if self.openings.len() > MAXOPENINGS {
            fatal(&format!("R_DrawPlanes: opening overflow ({})", self.openings.len()));
        }
        let geom = self.geom();
        for pi in 0..self.lastvisplane {
            let (minx, maxx, picnum) = (self.visplanes[pi].minx, self.visplanes[pi].maxx, self.visplanes[pi].picnum);
            if minx > maxx {
                continue;
            }
            if picnum == g.skyflatnum {
                let iscale = self.pspriteiscale >> self.detailshift;
                for x in minx..=maxx {
                    let yl = self.visplanes[pi].top[(x + 1) as usize] as i32;
                    let yh = self.visplanes[pi].bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let (src, start, _) = Self::get_column(&self.rd, g, g.skytexture, angle as i32);
                        let dc = Dc { x, yl, yh, iscale, texturemid: 100 * FRACUNIT, colormap: 0, src, start: start as isize };
                        draw_column(scr, &geom, &dc, &self.rd.colormaps, None);
                    }
                }
                continue;
            }
            let ft = *g.flattranslation.get(picnum as usize).unwrap_or(&picnum);
            let lumpi = g.tex.firstflat as i64 + ft as i64;
            let flat: &[u8] = if lumpi >= 0 && (lumpi as usize) < g.wad.lumps.len() { g.wad.lump(lumpi as usize) } else { &[] };
            let planeheight = self.visplanes[pi].height.wrapping_sub(self.viewz).wrapping_abs();
            let light = self.light_row(self.visplanes[pi].lightlevel);
            {
                let p = &mut self.visplanes[pi];
                p.top[(maxx + 2) as usize] = 0xff;
                p.top[minx as usize] = 0xff;
            }
            let stop = maxx + 1;
            for x in minx..=stop {
                let p = &self.visplanes[pi];
                let (t1, b1, t2, b2) =
                    (p.top[x as usize] as i32, p.bottom[x as usize] as i32, p.top[(x + 1) as usize] as i32, p.bottom[(x + 1) as usize] as i32);
                self.make_spans(x, t1, b1, t2, b2, planeheight, light, flat, &geom, scr);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn make_spans(&mut self, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, ph: Fixed, light: usize, flat: &[u8], geom: &ViewGeom, scr: &mut [u8]) {
        while t1 < t2 && t1 <= b1 {
            self.map_plane(t1, self.spanstart[t1 as usize], x - 1, ph, light, flat, geom, scr);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            self.map_plane(b1, self.spanstart[b1 as usize], x - 1, ph, light, flat, geom, scr);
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
    fn map_plane(&self, y: i32, x1: i32, x2: i32, ph: Fixed, light: usize, flat: &[u8], geom: &ViewGeom, scr: &mut [u8]) {
        let distance = fixed_mul(ph, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cmap = match self.fixedcolormap {
            Some(f) => f,
            None => {
                let index = ((distance as u32) >> 20).min(MAXLIGHTZ as u32 - 1) as usize;
                self.zlight[light][index] as usize
            }
        };
        if x2 < x1 || x1 < 0 || x2 >= SCREENWIDTH as i32 || y as u32 > SCREENHEIGHT as u32 {
            fatal(&format!("R_DrawSpan: {} to {} at {}", x1, x2, y));
        }
        let cm = &self.rd.colormaps[cmap * 256..cmap * 256 + 256];
        let pack = |a: Fixed, b: Fixed| -> u32 { ((((a >> 6) as u32) & 0xffff) << 16) | (((b >> 6) as u32) & 0xffff) };
        let mut pos = pack(xfrac, yfrac);
        let step = pack(xstep, ystep);
        let row = (geom.winy + y) as usize * SCREENWIDTH;
        for x in x1..=x2 {
            let spot = (((pos >> 10) & 63) << 6) | (pos >> 26);
            let c = cm[*flat.get(spot as usize).unwrap_or(&0) as usize];
            let o = row + (geom.winx + (x << geom.detailshift)) as usize;
            if o < scr.len() {
                scr[o] = c;
                if geom.detailshift == 1 && o + 1 < scr.len() {
                    scr[o + 1] = c;
                }
            }
            pos = pos.wrapping_add(step);
        }
    }

    // ------------------------------------------------------------------ walls (r_segs.c)

    fn scale_from_global_angle(&self, visangle: Angle, normalangle: Angle, distance: Fixed) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fixed_mul(self.projection, sineb) << self.detailshift;
        let den = fixed_mul(distance, sinea);
        if den > num >> 16 {
            let scale = fixed_div(num, den);
            if scale > 64 * FRACUNIT {
                64 * FRACUNIT
            } else if scale < 256 {
                256
            } else {
                scale
            }
        } else {
            64 * FRACUNIT
        }
    }

    fn store_wall_range(&mut self, g: &Game, start: i32, stop: i32, scr: &mut [u8]) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let lv = &g.level;
        let seg = &lv.segs[self.curline];
        let side = &lv.sides[seg.sidedef];
        let line = &lv.lines[seg.linedef];
        self.mapped.push(seg.linedef);
        let front = &lv.sectors[self.frontsector];
        let v1 = lv.vertexes[seg.v1];
        let v2 = lv.vertexes[seg.v2];
        let mut s = SegState::default();
        s.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let offsetangle = abs_angle_diff_to_90(s.rw_normalangle.wrapping_sub(self.rw_angle1));
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sineval = finesine(fine(distangle));
        s.rw_distance = fixed_mul(hyp, sineval);
        s.rw_x = start;
        s.rw_stopx = stop + 1;
        let scale1 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]), s.rw_normalangle, s.rw_distance);
        s.rw_scale = scale1;
        let (scale2, scalestep) = if stop > start {
            let sc2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]), s.rw_normalangle, s.rw_distance);
            (sc2, sc2.wrapping_sub(scale1) / (stop - start))
        } else {
            (scale1, 0)
        };
        s.rw_scalestep = scalestep;
        let mut ds = DrawSeg {
            x1: start,
            x2: stop,
            curline: self.curline,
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
        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let mut worldhigh = 0;
        let mut worldlow = 0;
        match self.backsector {
            None => {
                s.midtexture = Self::translate_tex(g, side.midtexture);
                s.markfloor = true;
                s.markceiling = true;
                if line.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(self.tex_height(side.midtexture));
                    s.rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    s.rw_midtexturemid = worldtop;
                }
                s.rw_midtexturemid = s.rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::ScreenH;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(b) => {
                let back = &lv.sectors[b];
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
                    ds.sprbottomclip = Clip::NegOne;
                    ds.bsilheight = i32::MAX;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floorheight >= front.ceilingheight {
                    ds.sprtopclip = Clip::ScreenH;
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == g.skyflatnum && back.ceilingpic == g.skyflatnum {
                    worldtop = worldhigh;
                }
                s.markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                s.markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    s.markceiling = true;
                    s.markfloor = true;
                }
                if worldhigh < worldtop {
                    s.toptexture = Self::translate_tex(g, side.toptexture);
                    if line.flags & ML_DONTPEGTOP != 0 {
                        s.rw_toptexturemid = worldtop;
                    } else {
                        let vtop = back.ceilingheight.wrapping_add(self.tex_height(side.toptexture));
                        s.rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if worldlow > worldbottom {
                    s.bottomtexture = Self::translate_tex(g, side.bottomtexture);
                    if line.flags & ML_DONTPEGBOTTOM != 0 {
                        s.rw_bottomtexturemid = worldtop;
                    } else {
                        s.rw_bottomtexturemid = worldlow;
                    }
                }
                s.rw_toptexturemid = s.rw_toptexturemid.wrapping_add(side.rowoffset);
                s.rw_bottomtexturemid = s.rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    s.maskedtexture = true;
                    let base = self.openings.len() as isize - s.rw_x as isize;
                    ds.maskedtexturecol = Some(base);
                    s.maskedcol_base = base;
                    let n = (s.rw_stopx - s.rw_x) as usize;
                    self.openings.extend(std::iter::repeat_n(0i16, n));
                }
            }
        }
        s.segtextured = s.midtexture != 0 || s.toptexture != 0 || s.bottomtexture != 0 || s.maskedtexture;
        s.walllights = usize::MAX;
        if s.segtextured {
            let mut offsetangle = s.rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine(fine(offsetangle));
            s.rw_offset = fixed_mul(hyp, sineval);
            if s.rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 {
                s.rw_offset = s.rw_offset.wrapping_neg();
            }
            s.rw_offset = s.rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            s.rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(s.rw_normalangle);
            if self.fixedcolormap.is_none() {
                let mut lightnum = (front.lightlevel >> 4) + self.extralight;
                if v1.y == v2.y {
                    lightnum -= 1;
                } else if v1.x == v2.x {
                    lightnum += 1;
                }
                s.walllights = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
            }
        }
        if front.floorheight >= self.viewz {
            s.markfloor = false;
        }
        if front.ceilingheight <= self.viewz && front.ceilingpic != g.skyflatnum {
            s.markceiling = false;
        }
        worldtop >>= 4;
        worldbottom >>= 4;
        s.topstep = fixed_mul(s.rw_scalestep, worldtop).wrapping_neg();
        s.topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, s.rw_scale));
        s.bottomstep = fixed_mul(s.rw_scalestep, worldbottom).wrapping_neg();
        s.bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, s.rw_scale));
        if self.backsector.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                s.pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, s.rw_scale));
                s.pixhighstep = fixed_mul(s.rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                s.pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, s.rw_scale));
                s.pixlowstep = fixed_mul(s.rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if s.markceiling {
            if let Some(cp) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(cp, s.rw_x, s.rw_stopx - 1));
            }
        }
        if s.markfloor {
            if let Some(fp) = self.floorplane {
                self.floorplane = Some(self.check_plane(fp, s.rw_x, s.rw_stopx - 1));
            }
        }
        self.render_seg_loop(g, &mut s, scr);
        let n = (s.rw_stopx - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || s.maskedtexture) && ds.sprtopclip == Clip::None {
            let base = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.ceilingclip[start as usize..start as usize + n]);
            ds.sprtopclip = Clip::Open(base);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || s.maskedtexture) && ds.sprbottomclip == Clip::None {
            let base = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.floorclip[start as usize..start as usize + n]);
            ds.sprbottomclip = Clip::Open(base);
        }
        if s.maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if s.maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
    }

    fn render_seg_loop(&mut self, g: &Game, s: &mut SegState, scr: &mut [u8]) {
        let geom = self.geom();
        while s.rw_x < s.rw_stopx {
            let x = s.rw_x as usize;
            let cclip = self.ceilingclip[x] as i32;
            let fclip = self.floorclip[x] as i32;
            let mut yl = s.topfrac.wrapping_add(HEIGHTUNIT - 1) >> HEIGHTBITS;
            if yl < cclip + 1 {
                yl = cclip + 1;
            }
            if s.markceiling {
                let top = cclip + 1;
                let mut bottom = yl - 1;
                if bottom >= fclip {
                    bottom = fclip - 1;
                }
                if top <= bottom {
                    if let Some(cp) = self.ceilingplane {
                        self.visplanes[cp].top[x + 1] = top as u8;
                        self.visplanes[cp].bottom[x + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = s.bottomfrac >> HEIGHTBITS;
            if yh >= fclip {
                yh = fclip - 1;
            }
            if s.markfloor {
                let mut top = yh + 1;
                let bottom = fclip - 1;
                if top <= cclip {
                    top = cclip + 1;
                }
                if top <= bottom {
                    if let Some(fp) = self.floorplane {
                        self.visplanes[fp].top[x + 1] = top as u8;
                        self.visplanes[fp].bottom[x + 1] = bottom as u8;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut colormap = 0;
            let mut iscale = 0;
            if s.segtextured {
                let angle = (s.rw_centerangle.wrapping_add(self.xtoviewangle[x]) >> ANGLETOFINESHIFT) as i64;
                texturecolumn = s.rw_offset.wrapping_sub(fixed_mul(finetangent(angle), s.rw_distance)) >> FRACBITS;
                let index = ((s.rw_scale as u32) >> 12).min(MAXLIGHTSCALE as u32 - 1) as usize;
                colormap = match self.fixedcolormap {
                    Some(f) => f,
                    None => self.scalelight[s.walllights][index] as usize,
                };
                iscale = (0xffff_ffffu32 / (s.rw_scale as u32).max(1)) as i32;
            }
            if s.midtexture != 0 {
                let (src, start, _) = Self::get_column(&self.rd, g, s.midtexture, texturecolumn);
                let dc = Dc { x: s.rw_x, yl, yh, iscale, texturemid: s.rw_midtexturemid, colormap, src, start: start as isize };
                draw_column(scr, &geom, &dc, &self.rd.colormaps, None);
                self.ceilingclip[x] = self.viewheight as i16;
                self.floorclip[x] = -1;
            } else {
                if s.toptexture != 0 {
                    let mut mid = s.pixhigh >> HEIGHTBITS;
                    s.pixhigh = s.pixhigh.wrapping_add(s.pixhighstep);
                    if mid >= fclip {
                        mid = fclip - 1;
                    }
                    if mid >= yl {
                        let (src, start, _) = Self::get_column(&self.rd, g, s.toptexture, texturecolumn);
                        let dc = Dc { x: s.rw_x, yl, yh: mid, iscale, texturemid: s.rw_toptexturemid, colormap, src, start: start as isize };
                        draw_column(scr, &geom, &dc, &self.rd.colormaps, None);
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if s.markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }
                if s.bottomtexture != 0 {
                    let mut mid = s.pixlow.wrapping_add(HEIGHTUNIT - 1) >> HEIGHTBITS;
                    s.pixlow = s.pixlow.wrapping_add(s.pixlowstep);
                    let cc = self.ceilingclip[x] as i32;
                    if mid <= cc {
                        mid = cc + 1;
                    }
                    if mid <= yh {
                        let (src, start, _) = Self::get_column(&self.rd, g, s.bottomtexture, texturecolumn);
                        let dc = Dc { x: s.rw_x, yl: mid, yh, iscale, texturemid: s.rw_bottomtexturemid, colormap, src, start: start as isize };
                        draw_column(scr, &geom, &dc, &self.rd.colormaps, None);
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if s.markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }
                if s.maskedtexture {
                    let i = (s.maskedcol_base + s.rw_x as isize) as usize;
                    self.openings[i] = texturecolumn as i16;
                }
            }
            s.rw_scale = s.rw_scale.wrapping_add(s.rw_scalestep);
            s.topfrac = s.topfrac.wrapping_add(s.topstep);
            s.bottomfrac = s.bottomfrac.wrapping_add(s.bottomstep);
            s.rw_x += 1;
        }
    }

    // ------------------------------------------------------------------ things (r_things.c)

    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_seen[sec] == self.framecount {
            return;
        }
        self.sector_seen[sec] = self.framecount;
        self.spritelights = self.light_row(g.level.sectors[sec].lightlevel);
        let mut t = g.level.sectors[sec].thinglist;
        let mut guard = 0;
        while let Some(id) = t {
            let mo = &g.mobjs[id];
            if !mo.removed {
                self.project_sprite(g, id);
            }
            t = mo.snext;
            guard += 1;
            if guard > 100000 {
                break;
            }
        }
    }

    fn sprite_frame(&self, sprite: i32, frame: i32) -> &super::rdata::SpriteFrame {
        let sd = match self.rd.sprites.get(sprite as usize) {
            Some(s) => s,
            None => fatal(&format!("R_ProjectSprite: invalid sprite number {} ", sprite)),
        };
        match sd.frames.get((frame & FF_FRAMEMASK) as usize) {
            Some(f) => f,
            None => fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {} ", sprite, frame)),
        }
    }

    fn project_sprite(&mut self, g: &Game, id: usize) {
        let thing = &g.mobjs[id];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < FRACUNIT * 4 {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let fr = *self.sprite_frame(thing.sprite, thing.frame);
        let (lump, flip) = if fr.rotate {
            let ang = self.point_to_angle(thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (fr.lump[rot], fr.flip[rot])
        } else {
            (fr.lump[0], fr.flip[0])
        };
        let dims = self.sprite_dims(g, lump);
        tx = tx.wrapping_sub(dims.offset);
        let x1 = self.centerxfrac.wrapping_add(fixed_mul(tx, xscale)) >> FRACBITS;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(dims.width);
        let x2 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale)) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let iscale = fixed_div(FRACUNIT, xscale);
        let mut vis = VisSprite {
            x1: x1.max(0),
            x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt: thing.z.wrapping_add(dims.topoffset),
            startfrac: 0,
            scale: xscale << self.detailshift,
            xiscale: iscale,
            texturemid: thing.z.wrapping_add(dims.topoffset).wrapping_sub(self.viewz),
            patch: lump,
            colormap: None,
            mobjflags: thing.flags,
        };
        if flip {
            vis.startfrac = dims.width - 1;
            vis.xiscale = iscale.wrapping_neg();
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        vis.colormap = if thing.flags & MF_SHADOW != 0 {
            None
        } else if let Some(f) = self.fixedcolormap {
            Some(f)
        } else if thing.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            let index = ((xscale >> (12 - self.detailshift)) as u32).min(MAXLIGHTSCALE as u32 - 1) as usize;
            Some(self.scalelight[self.spritelights][index] as usize)
        };
        self.vissprites.push(vis);
    }

    fn clip_value(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::None => -2,
            Clip::ScreenH => self.viewheight as i16,
            Clip::NegOne => -1,
            Clip::Open(b) => self.openings[(b + x as isize) as usize],
        }
    }

    fn draw_masked(&mut self, g: &Game, player: usize, scr: &mut [u8]) {
        // Stable sort by scale, smallest first.
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for i in order {
            let spr = self.vissprites[i];
            self.draw_sprite(g, &spr, scr);
        }
        for d in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[d].maskedtexturecol.is_some() {
                let (x1, x2) = (self.drawsegs[d].x1, self.drawsegs[d].x2);
                self.render_masked_seg_range(g, d, x1, x2, scr);
            }
        }
        self.draw_player_sprites(g, player, scr);
    }

    fn draw_sprite(&mut self, g: &Game, spr: &VisSprite, scr: &mut [u8]) {
        let mut clipbot = [-2i16; SCREENWIDTH];
        let mut cliptop = [-2i16; SCREENWIDTH];
        for d in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[d];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) {
                continue;
            }
            let r1 = if ds.x1 < spr.x1 { spr.x1 } else { ds.x1 };
            let r2 = if ds.x2 > spr.x2 { spr.x2 } else { ds.x2 };
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let behind = scale < spr.scale || (lowscale < spr.scale && {
                let seg = &g.level.segs[ds.curline];
                let v1 = g.level.vertexes[seg.v1];
                let v2 = g.level.vertexes[seg.v2];
                point_on_side(spr.gx, spr.gy, v1.x, v1.y, v2.x.wrapping_sub(v1.x), v2.y.wrapping_sub(v1.y)) == 0
            });
            if behind {
                if ds.maskedtexturecol.is_some() {
                    self.render_masked_seg_range(g, d, r1, r2, scr);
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
        self.draw_vis_sprite(g, spr, &cliptop, &clipbot, scr);
    }

    fn draw_vis_sprite(&mut self, g: &Game, vis: &VisSprite, ctop: &[i16; SCREENWIDTH], cbot: &[i16; SCREENWIDTH], scr: &mut [u8]) {
        let patch = g.wad.lump(vis.patch);
        let pw = if patch.len() >= 2 { video::patch_info(patch).width } else { 0 };
        let trans = if vis.colormap.is_some() && vis.mobjflags & MF_TRANSLATION != 0 {
            let t = ((vis.mobjflags & MF_TRANSLATION) >> MF_TRANSSHIFT) as usize;
            Some(&self.rd.translations[t - 1])
        } else {
            None
        };
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let geom = self.geom();
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= pw {
                fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let co = 8 + 4 * texturecolumn as usize;
            let colofs = if co + 4 <= patch.len() { crate::game::wad::rd32(patch, co) as isize } else { patch.len() as isize };
            let mc = MaskedCol { buf: patch, start: colofs, end: patch.len() as isize };
            draw_masked_column(
                scr,
                &geom,
                &mc,
                x,
                sprtopscreen,
                spryscale,
                iscale,
                vis.texturemid,
                vis.colormap,
                trans,
                ctop[x as usize] as i32,
                cbot[x as usize] as i32,
                &self.rd.colormaps,
                &mut self.fuzzpos,
            );
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    fn render_masked_seg_range(&mut self, g: &Game, d: usize, x1: i32, x2: i32, scr: &mut [u8]) {
        let ds = self.drawsegs[d];
        let lv = &g.level;
        let seg = &lv.segs[ds.curline];
        let front = &lv.sectors[seg.frontsector];
        let back = match seg.backsector {
            Some(b) => &lv.sectors[b],
            None => return,
        };
        let side = &lv.sides[seg.sidedef];
        let texnum = Self::translate_tex(g, side.midtexture);
        let v1 = lv.vertexes[seg.v1];
        let v2 = lv.vertexes[seg.v2];
        let mut lightnum = (front.lightlevel >> 4) + self.extralight;
        if v1.y == v2.y {
            lightnum -= 1;
        } else if v1.x == v2.x {
            lightnum += 1;
        }
        let walllights = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
        let mcbase = ds.maskedtexturecol.unwrap();
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        let mut texturemid = if lv.lines[seg.linedef].flags & ML_DONTPEGBOTTOM != 0 {
            let h = if front.floorheight > back.floorheight { front.floorheight } else { back.floorheight };
            h.wrapping_add(self.tex_height(texnum)).wrapping_sub(self.viewz)
        } else {
            let h = if front.ceilingheight < back.ceilingheight { front.ceilingheight } else { back.ceilingheight };
            h.wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let geom = self.geom();
        for x in x1..=x2 {
            let mi = (mcbase + x as isize) as usize;
            let col = self.openings[mi];
            if col != MAXSHORT {
                let cmap = match self.fixedcolormap {
                    Some(f) => f,
                    None => {
                        let index = ((spryscale as u32) >> 12).min(MAXLIGHTSCALE as u32 - 1) as usize;
                        self.scalelight[walllights][index] as usize
                    }
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                let (buf, start, composite) = Self::get_column(&self.rd, g, texnum, col as i32);
                let ok = !composite || start >= 3;
                if ok {
                    let end = if composite {
                        self.rd.textures.get(texnum as usize).map(|t| t.compsize).unwrap_or(0) as isize
                    } else {
                        buf.len() as isize
                    };
                    let mc = MaskedCol { buf, start: start as isize - 3, end };
                    let ct = self.clip_value(ds.sprtopclip, x) as i32;
                    let cb = self.clip_value(ds.sprbottomclip, x) as i32;
                    draw_masked_column(
                        scr,
                        &geom,
                        &mc,
                        x,
                        sprtopscreen,
                        spryscale,
                        iscale,
                        texturemid,
                        Some(cmap),
                        None,
                        ct,
                        cb,
                        &self.rd.colormaps,
                        &mut self.fuzzpos,
                    );
                }
                self.openings[mi] = MAXSHORT;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
    }

    fn draw_player_sprites(&mut self, g: &Game, player: usize, scr: &mut [u8]) {
        let p = &g.players[player];
        let mo = match p.mo {
            Some(m) => m,
            None => return,
        };
        let sec = g.mo_sector(mo);
        self.spritelights = self.light_row(g.level.sectors[sec].lightlevel);
        let ctop = [-1i16; SCREENWIDTH];
        let cbot = [self.viewheight as i16; SCREENWIDTH];
        for i in 0..2 {
            let psp = p.psprites[i];
            if psp.state == 0 {
                continue;
            }
            let st = &g.info.states[psp.state as usize];
            let fr = *self.sprite_frame(st.sprite, st.frame);
            let lump = fr.lump[0];
            let flip = fr.flip[0];
            let dims = self.sprite_dims(g, lump);
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(dims.offset);
            let x1 = self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale)) >> FRACBITS;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(dims.width);
            let x2 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale)) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vis = VisSprite {
                x1: x1.max(0),
                x2: if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 },
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac: 0,
                scale: self.pspritescale << self.detailshift,
                xiscale: self.pspriteiscale,
                texturemid: (100 << FRACBITS) + FRACUNIT / 2 - psp.sy.wrapping_sub(dims.topoffset),
                patch: lump,
                colormap: None,
                mobjflags: 0,
            };
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = dims.width - 1;
            }
            if vis.x1 > x1 {
                vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
            }
            let inv = p.powers[PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(f) = self.fixedcolormap {
                Some(f)
            } else if st.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(self.scalelight[self.spritelights][MAXLIGHTSCALE - 1] as usize)
            };
            self.draw_vis_sprite(g, &vis, &ctop, &cbot, scr);
        }
    }
}

const SIL_BOTH: i32 = 3;

/// A column made of strips: bytes, position of the first strip head, end of the readable strips.
struct MaskedCol<'a> {
    buf: &'a [u8],
    start: isize,
    end: isize,
}

#[allow(clippy::too_many_arguments)]
fn draw_masked_column(
    scr: &mut [u8],
    geom: &ViewGeom,
    col: &MaskedCol,
    x: i32,
    sprtopscreen: Fixed,
    spryscale: Fixed,
    iscale: Fixed,
    basetexturemid: Fixed,
    colormap: Option<usize>,
    trans: Option<&[u8; 256]>,
    ceilclip: i32,
    floorclip: i32,
    cmaps: &[u8],
    fuzzpos: &mut usize,
) {
    let mut p = col.start;
    let mut guard = 0;
    while p < col.end && p >= 0 {
        let topdelta = byte_at(col.buf, p);
        if topdelta == 0xff {
            break;
        }
        let length = byte_at(col.buf, p + 1) as i32;
        let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
        let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
        let mut yl = topscreen.wrapping_add(FRACUNIT - 1) >> FRACBITS;
        let mut yh = bottomscreen.wrapping_sub(1) >> FRACBITS;
        if yh >= floorclip {
            yh = floorclip - 1;
        }
        if yl <= ceilclip {
            yl = ceilclip + 1;
        }
        if yl <= yh {
            let dc = Dc {
                x,
                yl,
                yh,
                iscale,
                texturemid: basetexturemid.wrapping_sub((topdelta as i32) << FRACBITS),
                colormap: colormap.unwrap_or(0),
                src: col.buf,
                start: p + 3,
            };
            match colormap {
                None => draw_fuzz_column(scr, geom, &dc, cmaps, fuzzpos),
                Some(_) => draw_column(scr, geom, &dc, cmaps, trans),
            }
        }
        p += length as isize + 4;
        guard += 1;
        if guard > 10000 {
            break;
        }
    }
}

// ---------------------------------------------------------------------- test

/// Test entry point: `-rendertest` on the command line.
/// Options: -iwad f, -warp e m | -warp m, -skill n, -tics n, -out prefix, -turn deg (step between shots),
/// -shots n, -size n, -detail n, -walk n (tics walking forward before the shots).
pub fn render_test(args: &[String]) {
    let get = |name: &str| args.iter().position(|a| a == name);
    let num_after = |i: usize| -> Vec<i32> { args[i + 1..].iter().map_while(|s| s.parse::<i32>().ok()).collect() };
    let iwad = get("-iwad").and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| "freedoom1.wad".into());
    let skill = get("-skill").and_then(|i| num_after(i).first().copied()).unwrap_or(3) - 1;
    let tics = get("-tics").and_then(|i| num_after(i).first().copied()).unwrap_or(1);
    let walk = get("-walk").and_then(|i| num_after(i).first().copied()).unwrap_or(0);
    let shots = get("-shots").and_then(|i| num_after(i).first().copied()).unwrap_or(4);
    let turn = get("-turn").and_then(|i| num_after(i).first().copied()).unwrap_or(90);
    let size = get("-size").and_then(|i| num_after(i).first().copied()).unwrap_or(10);
    let detail = get("-detail").and_then(|i| num_after(i).first().copied()).unwrap_or(0);
    let out = get("-out").and_then(|i| args.get(i + 1)).cloned().unwrap_or_else(|| "shot".into());
    let mut game = Game::new(&crate::game::setup::StartOptions {
        iwad,
        files: vec![],
        gameversion: None,
        pack: None,
        nodeh: false,
        nosound: true,
    });
    let (mut ep, mut map) = (1, 1);
    if let Some(i) = get("-warp") {
        let v = num_after(i);
        if game.gamemode == GameMode::Commercial {
            map = *v.first().unwrap_or(&1);
        } else if v.len() >= 2 {
            ep = v[0];
            map = v[1];
        } else if let Some(&m) = v.first() {
            map = m;
        }
    }
    game.init_new(skill, ep, map);
    for _ in 0..tics {
        game.ticker(crate::game::TicCmd::default());
    }
    for _ in 0..walk {
        game.ticker(crate::game::TicCmd { forwardmove: 50, ..Default::default() });
    }
    let p = game.displayplayer;
    if let Some(i) = get("-power") {
        let v = num_after(i);
        if v.len() >= 2 {
            game.players[p].powers[v[0] as usize] = v[1];
        }
        game.ticker(crate::game::TicCmd::default());
    }
    if let Some(i) = get("-pos") {
        let v = num_after(i);
        if let (Some(mo), true) = (game.players[p].mo, v.len() >= 3) {
            game.unset_thing_position(mo);
            game.mobjs[mo].x = v[0] << FRACBITS;
            game.mobjs[mo].y = v[1] << FRACBITS;
            game.mobjs[mo].angle = ((v[2] as i64 * (1i64 << 32)) / 360) as u32;
            game.set_thing_position(mo);
            let sec = game.mo_sector(mo);
            let fz = game.level.sectors[sec].floorheight;
            game.mobjs[mo].z = fz;
            game.mobjs[mo].floorz = fz;
            game.mobjs[mo].ceilingz = game.level.sectors[sec].ceilingheight;
            game.players[p].viewz = fz + 41 * FRACUNIT;
        }
    }
    let mut r = Renderer::new(&game);
    r.set_view_size(size, detail);
    let pal = Palettes::load(&game.wad).rgb(0, 0);
    let mut screen = video::new_screen();
    for s in 0..shots {
        r.render_player_view(&mut game, p, &mut screen);
        r.draw_view_border(&game, &mut screen);
        let path = format!("{}_{}.png", out, s);
        if std::env::var("RT_RAW").is_ok() {
            let _ = std::fs::write(format!("{}_{}.raw", out, s), &screen);
        }
        if let Err(e) = video::write_screen_png(&path, &screen, &pal, 2) {
            eprintln!("{}: {}", path, e);
        }
        if let Some(mo) = game.players[p].mo {
            game.mobjs[mo].angle = game.mobjs[mo].angle.wrapping_add(((turn as i64 * (1i64 << 32)) / 360) as u32);
        }
    }
}
