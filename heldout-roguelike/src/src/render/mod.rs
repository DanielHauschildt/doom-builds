//! The 3D picture (chapter 09): BSP walk, walls, floors/ceilings, sky, sprites, weapon, view border.
mod bsp;
pub mod data;
mod debug;
pub mod draw;
mod plane;
mod things;

pub use debug::debug_render;

use crate::fixed::*;
use crate::play::world::World;
use crate::textures::Textures;
use crate::video::{SCREENHEIGHT, SCREENWIDTH};
use crate::wad::Wad;
use data::GfxData;
use draw::ViewGeom;

pub const MAXDRAWSEGS: usize = 256;
pub const MAXVISSPRITES: usize = 128;
pub const MAXVISPLANES: usize = 128;
pub const MAXOPENINGS: usize = SCREENWIDTH * 64;
pub const MAXSEGS: usize = 32;
const SOLIDSEGS_CAP: usize = 512;
const OPENINGS_CAP: usize = SCREENWIDTH * MAXDRAWSEGS * 3 + SCREENWIDTH;

pub const LIGHTLEVELS: usize = 16;
pub const LIGHTSEGSHIFT: i32 = 4;
pub const MAXLIGHTSCALE: usize = 48;
pub const LIGHTSCALESHIFT: u32 = 12;
pub const MAXLIGHTZ: usize = 128;
pub const LIGHTZSHIFT: u32 = 20;
pub const NUMCOLORMAPS: i32 = 32;
pub const SBARHEIGHT: i32 = 32;

pub const SIL_NONE: i32 = 0;
pub const SIL_BOTTOM: i32 = 1;
pub const SIL_TOP: i32 = 2;
pub const SIL_BOTH: i32 = 3;

/// Where a drawseg's sprite clip values come from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Clip {
    None,
    /// screenheightarray: viewheight in every column
    ScreenHeight,
    /// negonearray: -1 in every column
    NegOne,
    /// openings[base + x]
    Open(i32),
}

#[derive(Clone, Copy)]
pub struct DrawSeg {
    pub curline: usize,
    pub x1: i32,
    pub x2: i32,
    pub scale1: Fixed,
    pub scale2: Fixed,
    pub scalestep: Fixed,
    pub silhouette: i32,
    pub bsilheight: Fixed,
    pub tsilheight: Fixed,
    pub sprtopclip: Clip,
    pub sprbottomclip: Clip,
    /// openings[base + x] holds the texture column
    pub maskedtexturecol: Option<i32>,
}

impl Default for DrawSeg {
    fn default() -> Self {
        DrawSeg {
            curline: 0,
            x1: 0,
            x2: 0,
            scale1: 0,
            scale2: 0,
            scalestep: 0,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: Clip::None,
            sprbottomclip: Clip::None,
            maskedtexturecol: None,
        }
    }
}

#[derive(Clone)]
pub struct Visplane {
    pub height: Fixed,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    /// index x + 1; 0xff = empty
    pub top: [u8; SCREENWIDTH + 2],
    pub bottom: [u8; SCREENWIDTH + 2],
}

impl Default for Visplane {
    fn default() -> Self {
        Visplane { height: 0, picnum: 0, lightlevel: 0, minx: 0, maxx: -1, top: [0xff; SCREENWIDTH + 2], bottom: [0; SCREENWIDTH + 2] }
    }
}

#[derive(Clone, Copy, Default)]
pub struct VisSprite {
    pub x1: i32,
    pub x2: i32,
    pub gx: Fixed,
    pub gy: Fixed,
    pub gz: Fixed,
    pub gzt: Fixed,
    pub startfrac: Fixed,
    pub scale: Fixed,
    pub xiscale: Fixed,
    pub texturemid: Fixed,
    /// sprite lump number (relative to the sprite range)
    pub patch: i32,
    /// light table, None = shadow
    pub colormap: Option<usize>,
    pub mobjflags: i32,
}

pub struct Renderer {
    pub gfx: GfxData,
    pub g: ViewGeom,
    /// settings asked for (take effect at the next picture)
    setblocks: i32,
    setdetail: i32,
    setsizeneeded: bool,
    /// view size currently in effect
    pub screenblocks: i32,
    pub detail: i32,
    /// Doom II: background flat GRNROCK instead of FLOOR7_2
    pub commercial: bool,

    // tables
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    scalelight: [[usize; MAXLIGHTSCALE]; LIGHTLEVELS],
    zlight: [[usize; MAXLIGHTZ]; LIGHTLEVELS],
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
    skyflatnum: i32,
    skytexture: i32,
    sector_frame: Vec<u32>,
    framecount: u32,

    // walls
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    ds_count: usize,
    openings: Vec<i16>,
    lastopening: usize,
    ceilingclip: [i16; SCREENWIDTH],
    floorclip: [i16; SCREENWIDTH],
    frontsector: usize,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,

    // planes
    visplanes: Vec<Visplane>,
    lastvisplane: usize,
    spanstart: [i32; SCREENHEIGHT],
    basexscale: Fixed,
    baseyscale: Fixed,

    // sprites
    vissprites: Vec<VisSprite>,
    num_vissprites: usize,
    sorted: Vec<(Fixed, u16)>,
    spritelights: usize,
    clipbot: [i16; SCREENWIDTH],
    cliptop: [i16; SCREENWIDTH],
    /// position in the shadow pattern; never reset (ch09 §12.1)
    pub fuzzpos: usize,

    /// Lines drawn in the last picture (the integrator sets their "seen" flag, ML_MAPPED).
    pub seen_lines: Vec<usize>,
    seen_mark: Vec<u32>,

    // border
    border_bg: [Vec<u8>; 2],
    border_patches: Vec<Vec<u8>>,
    background: Vec<u8>,
}

impl Renderer {
    pub fn new(wad: &Wad, tex: &Textures, _world_info: &crate::info::Info) -> Renderer {
        let gfx = GfxData::load(wad, tex);
        let flat_of = |name: &str| -> Vec<u8> {
            let mut v = vec![0u8; 4096];
            if let Some(d) = wad.lump_by_name(name) {
                let n = d.len().min(4096);
                v[..n].copy_from_slice(&d[..n]);
            }
            v
        };
        let border_bg = [flat_of("FLOOR7_2"), flat_of("GRNROCK")];
        let border_patches = ["BRDR_T", "BRDR_B", "BRDR_L", "BRDR_R", "BRDR_TL", "BRDR_TR", "BRDR_BL", "BRDR_BR"]
            .iter()
            .map(|n| wad.lump_by_name(n).map(|d| d.to_vec()).unwrap_or_default())
            .collect();
        let mut r = Renderer {
            gfx,
            g: ViewGeom::default(),
            setblocks: 9,
            setdetail: 0,
            setsizeneeded: true,
            screenblocks: 9,
            detail: 0,
            commercial: wad.check_num("MAP01").is_some(),
            viewangletox: vec![0; 4096],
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
            skyflatnum: -1,
            skytexture: 0,
            sector_frame: Vec::new(),
            framecount: 0,
            solidsegs: vec![(0, 0); SOLIDSEGS_CAP],
            newend: 0,
            drawsegs: vec![DrawSeg::default(); MAXDRAWSEGS],
            ds_count: 0,
            openings: vec![0; OPENINGS_CAP],
            lastopening: 0,
            ceilingclip: [0; SCREENWIDTH],
            floorclip: [0; SCREENWIDTH],
            frontsector: 0,
            floorplane: None,
            ceilingplane: None,
            visplanes: vec![Visplane::default(); MAXVISPLANES],
            lastvisplane: 0,
            spanstart: [0; SCREENHEIGHT],
            basexscale: 0,
            baseyscale: 0,
            vissprites: vec![VisSprite::default(); MAXVISSPRITES],
            num_vissprites: 0,
            sorted: Vec::with_capacity(MAXVISSPRITES),
            spritelights: 0,
            clipbot: [0; SCREENWIDTH],
            cliptop: [0; SCREENWIDTH],
            fuzzpos: 0,
            seen_lines: Vec::with_capacity(4096),
            seen_mark: Vec::new(),
            border_bg,
            border_patches,
            background: vec![0; SCREENWIDTH * SCREENHEIGHT],
        };
        r.execute_set_view_size();
        r
    }

    /// R_SetViewSize: takes effect at the start of the next picture (or `apply_view_size`).
    pub fn set_view_size(&mut self, screenblocks: i32, detail: i32) {
        self.setblocks = screenblocks.clamp(3, 11);
        self.setdetail = if detail != 0 { 1 } else { 0 };
        self.setsizeneeded = true;
    }

    /// Applies a pending view size change now. Returns true if one was pending (the integrator
    /// then sets its border counter to 3, ch09 §14.1).
    pub fn apply_view_size(&mut self) -> bool {
        if self.setsizeneeded {
            self.execute_set_view_size();
            true
        } else {
            false
        }
    }

    /// Left column, top row, width (screen pixels) and height of the view window.
    pub fn view_window(&self) -> (i32, i32, i32, i32) {
        (self.g.viewwindowx, self.g.viewwindowy, self.g.scaledviewwidth, self.g.viewheight)
    }

    fn execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        let (scaledviewwidth, viewheight) = if self.setblocks == 11 {
            (SCREENWIDTH as i32, SCREENHEIGHT as i32)
        } else {
            (self.setblocks * 32, (self.setblocks * 168 / 10) & !7)
        };
        self.screenblocks = self.setblocks;
        self.detail = self.setdetail;
        let detailshift = self.setdetail;
        let viewwidth = scaledviewwidth >> detailshift;
        let mut g = ViewGeom {
            viewwidth,
            viewheight,
            scaledviewwidth,
            viewwindowx: (SCREENWIDTH as i32 - scaledviewwidth) >> 1,
            viewwindowy: 0,
            detailshift,
            centerx: viewwidth / 2,
            centery: viewheight / 2,
            centerxfrac: (viewwidth / 2) << FRACBITS,
            centeryfrac: (viewheight / 2) << FRACBITS,
        };
        g.viewwindowy = if scaledviewwidth == SCREENWIDTH as i32 { 0 } else { (SCREENHEIGHT as i32 - SBARHEIGHT - viewheight) >> 1 };
        self.g = g;
        self.init_texture_mapping();
        self.pspritescale = FRACUNIT * viewwidth / SCREENWIDTH as i32;
        self.pspriteiscale = FRACUNIT * SCREENWIDTH as i32 / viewwidth;
        for i in 0..viewheight as usize {
            let dy = (((i as i32) - viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            let dy = dy.abs();
            self.yslope[i] = fixed_div((viewwidth << detailshift) / 2 * FRACUNIT, dy);
        }
        for i in 0..viewwidth as usize {
            let cosadj = finecosine(fine(self.xtoviewangle[i])).abs();
            self.distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS as i32 - 1 - i as i32) * 2) * NUMCOLORMAPS / LIGHTLEVELS as i32;
            for j in 0..MAXLIGHTSCALE {
                let level = startmap - j as i32 * SCREENWIDTH as i32 / (viewwidth << detailshift) / 2;
                self.scalelight[i][j] = level.clamp(0, NUMCOLORMAPS - 1) as usize;
            }
            for j in 0..MAXLIGHTZ {
                let scale = fixed_div((SCREENWIDTH as i32 / 2) * FRACUNIT, ((j as i32) + 1) << LIGHTZSHIFT);
                let scale = scale >> LIGHTSCALESHIFT;
                let level = startmap - scale / 2;
                self.zlight[i][j] = level.clamp(0, NUMCOLORMAPS - 1) as usize;
            }
        }
        self.fill_back_screen();
    }

    /// R_InitTextureMapping (ch09 §3.1).
    fn init_texture_mapping(&mut self) {
        let viewwidth = self.g.viewwidth;
        let centerxfrac = self.g.centerxfrac;
        let focallength = fixed_div(centerxfrac, finetangent(4096 / 2 + 2048 / 2));
        for i in 0..4096usize {
            let tan = finetangent(i as i32);
            let t = if tan > FRACUNIT * 2 {
                -1
            } else if tan < -FRACUNIT * 2 {
                viewwidth + 1
            } else {
                let t = fixed_mul(tan, focallength);
                let t = (centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(-1, viewwidth + 1)
            };
            self.viewangletox[i] = t;
        }
        for x in 0..=viewwidth {
            let mut i = 0usize;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..4096usize {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == viewwidth + 1 {
                self.viewangletox[i] = viewwidth;
            }
        }
        self.clipangle = self.xtoviewangle[0];
    }

    #[inline]
    pub(crate) fn cmap(&self, n: usize) -> &[u8] {
        &self.gfx.colormaps[n * 256..n * 256 + 256]
    }

    /// R_RenderPlayerView: draws the 3D view of `player` into `screen` (320x200).
    pub fn render_player_view(&mut self, w: &World, player: usize, screen: &mut [u8]) {
        self.render_player_view_ex(w, player, screen, 0)
    }

    /// As `render_player_view`, with an extra view angle (`-left`/`-right`: ANG90 / ANG270; no weapon then).
    pub fn render_player_view_ex(&mut self, w: &World, player: usize, screen: &mut [u8], viewangleoffset: Angle) {
        if self.setsizeneeded {
            self.execute_set_view_size();
        }
        let p = &w.players[player];
        let Some(moid) = p.mo else { return };
        let mo = w.mo(moid);
        // R_SetupFrame
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewangle = mo.angle.wrapping_add(viewangleoffset);
        self.extralight = p.extralight;
        self.viewz = p.viewz;
        self.viewsin = finesine(fine(self.viewangle));
        self.viewcos = finecosine(fine(self.viewangle));
        self.fixedcolormap = if p.fixedcolormap != 0 { Some(p.fixedcolormap as usize) } else { None };
        self.skyflatnum = w.skyflatnum;
        self.skytexture = w.skytexture;
        self.framecount = self.framecount.wrapping_add(1);
        if self.framecount == 0 {
            self.framecount = 1;
            self.sector_frame.iter_mut().for_each(|v| *v = 0);
            self.seen_mark.iter_mut().for_each(|v| *v = 0);
        }
        if self.sector_frame.len() != w.level.sectors.len() {
            self.sector_frame = vec![0; w.level.sectors.len()];
        }
        if self.seen_mark.len() != w.level.lines.len() {
            self.seen_mark = vec![0; w.level.lines.len()];
        }
        self.seen_lines.clear();

        // clear
        self.solidsegs[0] = (-0x7fffffff, -1);
        self.solidsegs[1] = (self.g.viewwidth, 0x7fffffff);
        self.newend = 2;
        self.ds_count = 0;
        self.clear_planes();
        self.num_vissprites = 0;

        if w.level.nodes.is_empty() {
            if !w.level.subsectors.is_empty() {
                self.subsector(w, screen, 0);
            }
        } else {
            self.render_bsp_node(w, screen, w.level.nodes.len() - 1);
        }
        if self.lastopening > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        self.draw_planes(w, screen);
        self.draw_masked(w, screen, viewangleoffset == 0, player);
    }

    // ------------------------------------------------------------ border

    /// R_FillBackScreen: prepares the pattern around a reduced view (ch09 §14.1).
    fn fill_back_screen(&mut self) {
        if self.g.scaledviewwidth == SCREENWIDTH as i32 {
            return;
        }
        let flat = &self.border_bg[if self.commercial { 1 } else { 0 }];
        let rows = (SCREENHEIGHT as i32 - SBARHEIGHT) as usize;
        let mut bg = std::mem::take(&mut self.background);
        bg.resize(SCREENWIDTH * SCREENHEIGHT, 0);
        for y in 0..rows {
            for x in 0..SCREENWIDTH {
                bg[y * SCREENWIDTH + x] = flat[((y & 63) << 6) + (x & 63)];
            }
        }
        let (l, t, vw, vh) = (self.g.viewwindowx, self.g.viewwindowy, self.g.scaledviewwidth, self.g.viewheight);
        let bp = &self.border_patches;
        let mut x = 0;
        while x < vw {
            draw_patch_checked(&mut bg, l + x, t - 8, &bp[0]);
            x += 8;
        }
        let mut x = 0;
        while x < vw {
            draw_patch_checked(&mut bg, l + x, t + vh, &bp[1]);
            x += 8;
        }
        let mut y = 0;
        while y < vh {
            draw_patch_checked(&mut bg, l - 8, t + y, &bp[2]);
            y += 8;
        }
        let mut y = 0;
        while y < vh {
            draw_patch_checked(&mut bg, l + vw, t + y, &bp[3]);
            y += 8;
        }
        draw_patch_checked(&mut bg, l - 8, t - 8, &bp[4]);
        draw_patch_checked(&mut bg, l + vw, t - 8, &bp[5]);
        draw_patch_checked(&mut bg, l - 8, t + vh, &bp[6]);
        draw_patch_checked(&mut bg, l + vw, t + vh, &bp[7]);
        self.background = bg;
    }

    /// Sets the Doom II flag (GRNROCK) and rebuilds the border pattern.
    pub fn set_commercial(&mut self, commercial: bool) {
        if self.commercial != commercial {
            self.commercial = commercial;
            self.fill_back_screen();
        }
    }

    /// R_DrawViewBorder: draws the whole border pattern (rows 0..167 outside the view) when
    /// the view is narrower than 320. The integrator decides when (ch09 §14.1 counter).
    pub fn draw_view_border(&self, screen: &mut [u8]) {
        if self.g.scaledviewwidth == SCREENWIDTH as i32 {
            return;
        }
        let (l, t, vw, vh) = (self.g.viewwindowx, self.g.viewwindowy, self.g.scaledviewwidth, self.g.viewheight);
        let rows = (SCREENHEIGHT as i32 - SBARHEIGHT) as usize;
        for y in 0..rows {
            let yi = y as i32;
            let o = y * SCREENWIDTH;
            if yi < t || yi >= t + vh {
                screen[o..o + SCREENWIDTH].copy_from_slice(&self.background[o..o + SCREENWIDTH]);
            } else {
                screen[o..o + l as usize].copy_from_slice(&self.background[o..o + l as usize]);
                let r = (l + vw) as usize;
                screen[o + r..o + SCREENWIDTH].copy_from_slice(&self.background[o + r..o + SCREENWIDTH]);
            }
        }
    }

    /// HUlib_eraseTextLine: restores the border pattern behind a text line from row `y` over
    /// `h` rows (font height + 1), outside the view (ch10 §0.5), including the low-detail
    /// mistake (the right strip starts at the view's left edge + view columns). Does nothing at full width.
    pub fn erase_text_rows(&self, screen: &mut [u8], y: i32, h: i32) {
        let vx = self.g.viewwindowx;
        if vx == 0 {
            return;
        }
        for yy in y.max(0)..(y + h).min(SCREENHEIGHT as i32) {
            let o = yy as usize * SCREENWIDTH;
            if yy < self.g.viewwindowy || yy >= self.g.viewwindowy + self.g.viewheight {
                screen[o..o + SCREENWIDTH].copy_from_slice(&self.background[o..o + SCREENWIDTH]);
            } else {
                let l = vx as usize;
                screen[o..o + l].copy_from_slice(&self.background[o..o + l]);
                let r = (vx + self.g.viewwidth) as usize;
                let e = (r + l).min(SCREENWIDTH);
                screen[o + r..o + e].copy_from_slice(&self.background[o + r..o + e]);
            }
        }
    }

    /// Copies the border pattern back into a rectangle of the screen (rows < 168 only),
    /// for the strips behind messages (ch10 §0.5). Does nothing at full width.
    pub fn restore_background_rect(&self, screen: &mut [u8], x: i32, y: i32, width: i32, height: i32) {
        if self.g.scaledviewwidth == SCREENWIDTH as i32 {
            return;
        }
        let rows = SCREENHEIGHT as i32 - SBARHEIGHT;
        for yy in y.max(0)..(y + height).min(rows) {
            for xx in x.max(0)..(x + width).min(SCREENWIDTH as i32) {
                let o = yy as usize * SCREENWIDTH + xx as usize;
                screen[o] = self.background[o];
            }
        }
    }
}

/// V_DrawPatch with the fatal check of ch09 §1.2.
fn draw_patch_checked(screen: &mut [u8], x: i32, y: i32, data: &[u8]) {
    if data.len() < 8 {
        return;
    }
    let p = crate::video::Patch::new(data);
    let x0 = x - p.leftoffset;
    let y0 = y - p.topoffset;
    if x0 < 0 || x0 + p.width > SCREENWIDTH as i32 || y0 < 0 || y0 + p.height > SCREENHEIGHT as i32 {
        crate::fatal(&format!("Bad V_DrawPatch x={} y={}", x, y));
    }
    crate::video::draw_patch(screen, x, y, data);
}

#[inline]
pub(crate) fn tex_trans(w: &World, t: i32) -> i32 {
    if t >= 0 && (t as usize) < w.texturetranslation.len() {
        w.texturetranslation[t as usize]
    } else {
        t
    }
}

#[inline]
pub(crate) fn flat_trans(w: &World, f: i32) -> i32 {
    if f >= 0 && (f as usize) < w.flattranslation.len() {
        w.flattranslation[f as usize]
    } else {
        f
    }
}
