// The 3D view, view border and screen melt (chapter 09 + VARIANT.md §2).
//
// The renderer keeps all its state in `RenderState` (`Game::view`). While a picture is drawn, the state and the
// screen are taken out of `Game`, so that the drawing code can read the game (level, graphics) freely.
/// the context for the column drawers, borrowing only the light tables of the state
macro_rules! dc {
    ($s:expr) => {
        crate::render::draw::Dc { geo: $s.geo(), colormaps: &$s.data.colormaps, translation: &$s.data.translation }
    };
}

mod border;
mod bsp;
pub mod data;
pub mod draw;
mod plane;
mod things;
#[cfg(test)]
mod tests;


use crate::game::Game;
use crate::math::*;
use crate::tables::FINETANGENT;

pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;
pub const MAXDRAWSEGS: usize = 256;
pub const MAXVISSPRITES: usize = 128;
pub const MAXVISPLANES: usize = 128;
pub const MAXOPENINGS: usize = 320 * 64;
pub const MAXSEGS: usize = 32;
pub const SIL_BOTTOM: i32 = 1;
pub const SIL_TOP: i32 = 2;
pub const LIGHTLEVELS: usize = 16;
pub const MAXLIGHTSCALE: usize = 48;
pub const MAXLIGHTZ: usize = 128;

/// Where the clip values of a stretch come from (§9.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Clip {
    None,
    /// the fixed value H in all columns ("screenheightarray")
    Height,
    /// the fixed value -1 in all columns ("negonearray")
    NegOne,
    /// remembered columns: value for column x is openings[base + x]
    Open(isize),
}

#[derive(Clone, Copy)]
pub struct DrawSeg {
    pub curline: usize,
    pub x1: i32,
    pub x2: i32,
    pub scale1: i32,
    pub scale2: i32,
    pub scalestep: i32,
    pub silhouette: i32,
    pub bsilheight: i32,
    pub tsilheight: i32,
    pub sprtopclip: Clip,
    pub sprbottomclip: Clip,
    /// texture columns of the middle texture with holes: openings[base + x]
    pub maskedtexturecol: Option<isize>,
}

#[derive(Clone)]
pub struct Visplane {
    pub height: i32,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    /// indexed by column + 1 (one column of padding on each side); 0xff = no rows
    pub top: [u8; 322],
    pub bottom: [u8; 322],
}

#[derive(Clone, Copy, Default)]
pub struct VisSprite {
    pub x1: i32,
    pub x2: i32,
    pub gx: i32,
    pub gy: i32,
    pub gz: i32,
    pub gzt: i32,
    pub startfrac: i32,
    pub scale: i32,
    pub xiscale: i32,
    pub texturemid: i32,
    /// sprite lump number relative to the first sprite lump
    pub patch: i32,
    /// light table, None = shadow
    pub colormap: Option<u8>,
    /// player color 0..3
    pub translation: i32,
}

#[derive(Default)]
pub struct RenderState {
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
    pub detailshift: i32,

    /// the settings last given to r_set_view_size
    pub setblocks: i32,
    pub setdetail: i32,
    /// set when r_set_view_size changed the view (the caller may clear it; used for the border counter)
    pub size_changed: bool,
    /// 0, or 90°/270° for the side screens of `-left` / `-right` (no weapon is drawn then)
    pub viewangleoffset: u32,

    pub viewwidth: i32,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: i32,
    pub centeryfrac: i32,
    pub projection: i32,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<u32>,
    clipangle: u32,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    scalelight: Vec<[u8; MAXLIGHTSCALE]>,
    zlight: Vec<[u8; MAXLIGHTZ]>,
    pspritescale: i32,
    pspriteiscale: i32,

    pub data: data::TexData,
    initialized: bool,

    // per picture
    viewx: i32,
    viewy: i32,
    viewz: i32,
    viewangle: u32,
    viewsin: i32,
    viewcos: i32,
    extralight: i32,
    fixedcolormap: Option<u8>,
    framecount: u32,
    sector_frame: Vec<u32>,
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    planes: Vec<Visplane>,
    lastvisplane: usize,
    floorclip: Vec<i16>,
    ceilingclip: Vec<i16>,
    vissprites: Vec<VisSprite>,
    basexscale: i32,
    baseyscale: i32,
    mapped: Vec<usize>,
    spanstart: Vec<i32>,
    /// position in the shadow pattern; never set back (§12.1)
    fuzzpos: usize,

    // current subsector / wall piece
    frontsector: usize,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    curline: usize,
    rw_angle1: u32,

    // melt
    wipe_scr_start: Vec<u8>,
    wipe_scr_end: Vec<u8>,
    wipe_y: Vec<i32>,
}

/// light step from a sector light (chapter 09 §4 with VARIANT §2), not yet limited
#[inline]
pub fn light_step(lightlevel: i32, extralight: i32) -> i32 {
    // VARIANT §2: two steps darker, before the wall correction and before limiting to 0..15
    (lightlevel >> 4) + extralight - 2
}

impl RenderState {
    fn execute_set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setblocks = blocks;
        self.setdetail = detail;
        if blocks == 11 {
            self.scaledviewwidth = SCREENWIDTH;
            self.viewheight = SCREENHEIGHT;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.detailshift = detail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        self.projection = self.centerxfrac;
        self.viewwindowx = (SCREENWIDTH - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == SCREENWIDTH { 0 } else { (SCREENHEIGHT - 32 - self.viewheight) >> 1 };

        // §3.1 columns and angles
        let w = self.viewwidth;
        let focallength = fixed_div(self.centerxfrac, FINETANGENT[FINEANGLES / 4 + 1024]);
        self.viewangletox = vec![0; FINEANGLES / 2];
        for i in 0..FINEANGLES / 2 {
            let t = FINETANGENT[i];
            self.viewangletox[i] = if t > FRACUNIT * 2 {
                0
            } else if t < -FRACUNIT * 2 {
                w
            } else {
                let t2 = fixed_mul(t, focallength);
                let v = (self.centerxfrac.wrapping_sub(t2).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                v.clamp(0, w)
            };
        }
        self.xtoviewangle = vec![0; (w + 1) as usize];
        for x in 0..=w {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        self.clipangle = self.xtoviewangle[0];

        self.pspritescale = FRACUNIT * self.viewwidth / SCREENWIDTH;
        self.pspriteiscale = FRACUNIT * SCREENWIDTH / self.viewwidth;
        let h = self.viewheight;
        self.yslope = (0..h)
            .map(|i| {
                let dy = (((i - h / 2) << FRACBITS) + FRACUNIT / 2).wrapping_abs();
                fixed_div(((self.viewwidth << self.detailshift) / 2) * FRACUNIT, dy)
            })
            .collect();
        self.distscale = (0..w)
            .map(|i| {
                let cosadj = finecosine(fine(self.xtoviewangle[i as usize])).wrapping_abs();
                fixed_div(FRACUNIT, cosadj)
            })
            .collect();
        // §4 light tables for walls and objects
        let v = self.viewwidth << self.detailshift;
        self.scalelight = (0..LIGHTLEVELS)
            .map(|i| {
                let startmap = 60 - 4 * i as i32;
                let mut a = [0u8; MAXLIGHTSCALE];
                for (j, e) in a.iter_mut().enumerate() {
                    *e = (startmap - 160 * j as i32 / v).clamp(0, 31) as u8;
                }
                a
            })
            .collect();
        self.floorclip = vec![0; SCREENWIDTH as usize];
        self.ceilingclip = vec![0; SCREENWIDTH as usize];
    }
}

impl Game {
    /// once at startup, after self.gfx is loaded
    pub fn r_init(&mut self) {
        let v = &mut self.view;
        v.data = data::TexData::build(&self.gfx, &self.wad);
        v.zlight = (0..LIGHTLEVELS)
            .map(|i| {
                let startmap = 60 - 4 * i as i32;
                let mut a = [0u8; MAXLIGHTZ];
                for (j, e) in a.iter_mut().enumerate() {
                    *e = (startmap - 80 / (j as i32 + 1)).clamp(0, 31) as u8;
                }
                a
            })
            .collect();
        v.spanstart = vec![0; SCREENHEIGHT as usize];
        v.solidsegs = vec![(0, 0); MAXSEGS * 4];
        v.initialized = true;
        if v.setblocks == 0 {
            v.execute_set_view_size(9, 0);
        }
    }

    /// screenblocks 3..11, detail 0 high / 1 low; takes effect before the next frame
    pub fn r_set_view_size(&mut self, blocks: i32, detail: i32) {
        let blocks = blocks.clamp(3, 11);
        let detail = detail.clamp(0, 1);
        if blocks != self.view.setblocks || detail != self.view.setdetail || self.view.xtoviewangle.is_empty() {
            self.view.size_changed = true;
        }
        self.view.execute_set_view_size(blocks, detail);
    }

    /// draws the 3D view of player pn (walls, floors, sprites, weapon) into self.screen
    pub fn r_render_player_view(&mut self, pn: usize) {
        if !self.view.initialized {
            self.r_init();
        }
        let mo = match self.players[pn].mo {
            Some(m) => m,
            None => return,
        };
        let mut v = std::mem::take(&mut self.view);
        let mut screen = std::mem::take(&mut self.screen);
        if screen.len() < (SCREENWIDTH * SCREENHEIGHT) as usize {
            screen.resize((SCREENWIDTH * SCREENHEIGHT) as usize, 0);
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            v.render_player_view(self, pn, mo, &mut screen);
        }));
        for &l in &v.mapped {
            self.level.lines[l].flags |= crate::defs::ML_MAPPED;
        }
        v.mapped.clear();
        self.view = v;
        self.screen = screen;
        if let Err(e) = r {
            std::panic::resume_unwind(e);
        }
    }

    /// redraws the border around a reduced view (call when the view is smaller than the full screen)
    pub fn r_draw_view_border(&mut self) {
        self.draw_view_border_impl();
    }
    /// screen melt: remember the current self.screen as the start picture
    pub fn wipe_start(&mut self) {
        self.view.wipe_scr_start = self.screen.clone();
    }
    /// screen melt: remember the newly drawn self.screen as the end picture and set up the melt
    pub fn wipe_end(&mut self) {
        self.wipe_end_impl();
    }
    /// screen melt: advance by `tics`, write the mixed picture to self.screen; true when finished
    pub fn wipe_do(&mut self, tics: i32) -> bool {
        self.wipe_do_impl(tics)
    }
}

impl RenderState {
    fn render_player_view(&mut self, g: &Game, pn: usize, mo: crate::defs::MobjId, screen: &mut [u8]) {
        // R_SetupFrame
        let player = &g.players[pn];
        let m = &g.mobjs[mo as usize];
        self.viewx = m.x;
        self.viewy = m.y;
        self.viewangle = m.angle.wrapping_add(self.viewangleoffset);
        self.extralight = player.extralight;
        self.viewz = player.viewz;
        self.viewsin = finesine(fine(self.viewangle));
        self.viewcos = finecosine(fine(self.viewangle));
        self.fixedcolormap = if player.fixedcolormap != 0 { Some(player.fixedcolormap as u8) } else { None };
        self.framecount = self.framecount.wrapping_add(1);
        if self.framecount == 0 {
            self.framecount = 1;
        }
        if self.sector_frame.len() != g.level.sectors.len() {
            self.sector_frame = vec![0; g.level.sectors.len()];
        }
        // R_ClearClipSegs
        if self.solidsegs.len() < 8 {
            self.solidsegs.resize(8, (0, 0));
        }
        self.solidsegs[0] = (-0x7fff_ffff, -1);
        self.solidsegs[1] = (self.viewwidth, 0x7fff_ffff);
        self.newend = 2;
        // R_ClearDrawSegs, R_ClearPlanes, R_ClearSprites
        self.drawsegs.clear();
        self.openings.clear();
        self.lastvisplane = 0;
        for x in 0..self.viewwidth as usize {
            self.floorclip[x] = self.viewheight as i16;
            self.ceilingclip[x] = -1;
        }
        let angle = fine(self.viewangle.wrapping_sub(ANG90));
        self.basexscale = fixed_div(finecosine(angle), self.centerxfrac);
        self.baseyscale = fixed_div(finesine(angle), self.centerxfrac).wrapping_neg();
        self.vissprites.clear();
        self.mapped.clear();

        // walls, in the order of visiting
        if g.level.nodes.is_empty() {
            self.subsector(g, 0, screen);
        } else {
            self.render_bsp_node(g, (g.level.nodes.len() - 1) as u16, screen);
        }
        if self.openings.len() > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.openings.len()));
        }
        self.draw_planes(g, screen);
        self.draw_masked(g, pn, screen);
    }
}
