//! The 3D picture (chapter 09 §1 to §12): BSP walk, wall stretches, surfaces, objects, walls with holes, weapon.
//! No SDL here. The renderer reads the game and never changes it.
pub mod data;
mod draw;
mod bsp;
mod planes;
mod things;

use crate::fixed::*;
use crate::game::Game;
use data::*;

pub use data::palette_rgb;

pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;
const SBARHEIGHT: i32 = 32;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = 320 * 64;
const MAXSEGS: usize = 32;
const LIGHTLEVELS: usize = 16;
const MAXLIGHTSCALE: usize = 48;
const MAXLIGHTZ: usize = 128;

pub const SIL_BOTTOM: u8 = 1;
pub const SIL_TOP: u8 = 2;

/// Tables that depend on the view size and detail (§2, §3.1, §4).
#[allow(dead_code)]
pub(crate) struct ViewSize {
    pub setblocks: i32,
    pub detail: i32,
    pub scaledviewwidth: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    pub detailshift: i32,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: i32,
    pub centeryfrac: i32,
    pub projection: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub viewangletox: Vec<i32>,
    pub xtoviewangle: Vec<u32>,
    pub clipangle: u32,
    pub pspritescale: i32,
    pub pspriteiscale: i32,
    pub yslope: Vec<i32>,
    pub distscale: Vec<i32>,
    /// light table number per light step and scale index
    pub scalelight: [[u8; MAXLIGHTSCALE]; LIGHTLEVELS],
    pub zlight: [[u8; MAXLIGHTZ]; LIGHTLEVELS],
}

impl ViewSize {
    fn new(setblocks: i32, detail: i32) -> ViewSize {
        let (scaledviewwidth, viewheight) = if setblocks >= 11 {
            (SCREENWIDTH, SCREENHEIGHT)
        } else {
            (setblocks * 32, (setblocks * 168 / 10) & !7)
        };
        let detailshift = detail;
        let viewwidth = scaledviewwidth >> detailshift;
        let centery = viewheight / 2;
        let centerx = viewwidth / 2;
        let centerxfrac = centerx << 16;
        let centeryfrac = centery << 16;
        let projection = centerxfrac;
        let viewwindowx = (SCREENWIDTH - scaledviewwidth) >> 1;
        let viewwindowy = if scaledviewwidth == SCREENWIDTH { 0 } else { (SCREENHEIGHT - SBARHEIGHT - viewheight) >> 1 };

        // R_InitTextureMapping
        let focallength = fixed_div(centerxfrac, crate::tables::FINETANGENT[FINEANGLES / 4 + 2048 / 2]);
        let mut viewangletox = vec![0i32; FINEANGLES / 2];
        for i in 0..FINEANGLES / 2 {
            let ft = crate::tables::FINETANGENT[i];
            let t = if ft > FRACUNIT * 2 {
                -1
            } else if ft < -FRACUNIT * 2 {
                viewwidth + 1
            } else {
                let t = fixed_mul(ft, focallength);
                let t = (centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> 16;
                t.clamp(-1, viewwidth + 1)
            };
            viewangletox[i] = t;
        }
        let mut xtoviewangle = vec![0u32; viewwidth as usize + 1];
        for x in 0..=viewwidth {
            let mut i = 0usize;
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

        let pspritescale = FRACUNIT * viewwidth / SCREENWIDTH;
        let pspriteiscale = FRACUNIT * SCREENWIDTH / viewwidth;

        let mut yslope = vec![0i32; viewheight as usize];
        for i in 0..viewheight {
            let dy = (((i - viewheight / 2) << 16) + FRACUNIT / 2).wrapping_abs();
            yslope[i as usize] = fixed_div(((viewwidth << detailshift) / 2) * FRACUNIT, dy);
        }
        let mut distscale = vec![0i32; viewwidth as usize];
        for i in 0..viewwidth as usize {
            let cosadj = cos_a(xtoviewangle[i]).wrapping_abs();
            distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        let v = viewwidth << detailshift;
        let mut scalelight = [[0u8; MAXLIGHTSCALE]; LIGHTLEVELS];
        let mut zlight = [[0u8; MAXLIGHTZ]; LIGHTLEVELS];
        for q in 0..LIGHTLEVELS as i32 {
            let startmap = 60 - 4 * q;
            for j in 0..MAXLIGHTSCALE as i32 {
                let level = (startmap - (160 * j) / v).clamp(0, 31);
                scalelight[q as usize][j as usize] = level as u8;
            }
            for j in 0..MAXLIGHTZ as i32 {
                let level = (startmap - 80 / (j + 1)).clamp(0, 31);
                zlight[q as usize][j as usize] = level as u8;
            }
        }
        ViewSize {
            setblocks,
            detail,
            scaledviewwidth,
            viewwidth,
            viewheight,
            detailshift,
            centerx,
            centery,
            centerxfrac,
            centeryfrac,
            projection,
            viewwindowx,
            viewwindowy,
            viewangletox,
            xtoviewangle,
            clipangle,
            pspritescale,
            pspriteiscale,
            yslope,
            distscale,
            scalelight,
            zlight,
        }
    }
}

/// Where a stretch's limits for objects come from (§9.1).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Clip {
    None,
    /// the fixed value H (nothing visible from above)
    ScreenHeight,
    /// the fixed value -1
    NegOne,
    /// remembered columns: index of column 0 in `openings` (may be negative)
    Open(isize),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct DrawSeg {
    pub curline: usize,
    pub x1: i32,
    pub x2: i32,
    pub scale1: i32,
    pub scale2: i32,
    pub scalestep: i32,
    pub silhouette: u8,
    pub bsilheight: i32,
    pub tsilheight: i32,
    pub sprtopclip: Clip,
    pub sprbottomclip: Clip,
    /// index of column 0 in `openings`, if there is a middle texture with a back sector
    pub maskedtexturecol: Option<isize>,
}

#[derive(Clone)]
pub(crate) struct Visplane {
    pub height: i32,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    /// index x+1 holds column x; 0xff = empty
    pub top: Vec<u8>,
    pub bottom: Vec<u8>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct VisSprite {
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
    pub patch: usize,
    /// None = shadow
    pub colormap: Option<u8>,
    pub mobjflags: i32,
}

pub struct Renderer {
    pub(crate) textures: Vec<TexData>,
    pub(crate) colormaps: Vec<u8>,
    pub(crate) translations: [[u8; 256]; 3],
    pub(crate) vs: ViewSize,
    /// position in the shadow pattern (§12.1); never reset
    pub fuzzpos: usize,

    // per picture
    pub(crate) viewx: i32,
    pub(crate) viewy: i32,
    pub(crate) viewz: i32,
    pub(crate) viewangle: u32,
    pub(crate) viewsin: i32,
    pub(crate) viewcos: i32,
    pub(crate) extralight: i32,
    pub(crate) fixedcolormap: Option<u8>,
    pub(crate) validcount: u32,
    pub(crate) sector_valid: Vec<u32>,
    pub(crate) solidsegs: Vec<(i32, i32)>,
    pub(crate) newend: usize,
    pub(crate) drawsegs: Vec<DrawSeg>,
    pub(crate) openings: Vec<i16>,
    pub(crate) ceilingclip: Vec<i16>,
    pub(crate) floorclip: Vec<i16>,
    pub(crate) visplanes: Vec<Visplane>,
    pub(crate) floorplane: Option<usize>,
    pub(crate) ceilingplane: Option<usize>,
    pub(crate) frontsector: usize,
    pub(crate) vissprites: Vec<VisSprite>,
    pub(crate) spritelights: usize,
    pub(crate) basexscale: i32,
    pub(crate) baseyscale: i32,
    pub(crate) spanstart: Vec<i32>,
    /// lines drawn in the last picture (they get the flag "seen", §5.1)
    pub seen_lines: Vec<usize>,
}

impl Renderer {
    pub fn new(game: &Game) -> Renderer {
        let wad = &*game.wad;
        let textures = build_textures(wad, &game.res);
        let colormaps = load_colormaps(wad);
        let vs = ViewSize::new(game.settings.screenblocks.clamp(3, 11), game.settings.detaillevel.clamp(0, 1));
        Renderer {
            textures,
            colormaps,
            translations: build_translations(),
            vs,
            fuzzpos: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: None,
            validcount: 0,
            sector_valid: Vec::new(),
            solidsegs: Vec::new(),
            newend: 0,
            drawsegs: Vec::new(),
            openings: Vec::new(),
            ceilingclip: Vec::new(),
            floorclip: Vec::new(),
            visplanes: Vec::new(),
            floorplane: None,
            ceilingplane: None,
            frontsector: 0,
            vissprites: Vec::new(),
            spritelights: 0,
            basexscale: 0,
            baseyscale: 0,
            spanstart: Vec::new(),
            seen_lines: Vec::new(),
        }
    }

    /// The view window for the current settings: (x, y, width, height) in screen pixels (§2).
    pub fn view_window(game: &Game) -> (i32, i32, i32, i32) {
        let sb = game.settings.screenblocks.clamp(3, 11);
        let (w, h) = if sb >= 11 { (SCREENWIDTH, SCREENHEIGHT) } else { (sb * 32, (sb * 168 / 10) & !7) };
        let x = (SCREENWIDTH - w) >> 1;
        let y = if w == SCREENWIDTH { 0 } else { (SCREENHEIGHT - SBARHEIGHT - h) >> 1 };
        (x, y, w, h)
    }

    /// Sets the flag "seen" on the lines drawn in the last picture (§5.1). The only change the picture makes to the game.
    pub fn mark_seen_lines(&self, game: &mut Game) {
        for &l in &self.seen_lines {
            game.lev.lines[l].flags |= crate::game::ML_MAPPED;
        }
    }

    fn check_view_size(&mut self, game: &Game) {
        let sb = game.settings.screenblocks.clamp(3, 11);
        let dl = game.settings.detaillevel.clamp(0, 1);
        if sb != self.vs.setblocks || dl != self.vs.detail {
            self.vs = ViewSize::new(sb, dl);
        }
    }

    /// Draw the 3D view of `game.displayplayer` into the view window of `fb` (320x200 palette indices).
    pub fn render_player_view(&mut self, game: &Game, fb: &mut [u8]) {
        self.check_view_size(game);
        let player = &game.players[game.displayplayer];
        let Some(mo) = player.mo else { return };
        if game.lev.subsectors.is_empty() || mo >= game.mobjs.len() {
            return;
        }
        let m = &game.mobjs[mo];
        // R_SetupFrame
        self.viewx = m.x;
        self.viewy = m.y;
        self.viewangle = m.angle.wrapping_add(game.viewangleoffset as u32);
        self.extralight = player.extralight;
        self.viewz = player.viewz;
        self.viewsin = sin_a(self.viewangle);
        self.viewcos = cos_a(self.viewangle);
        self.fixedcolormap = if player.fixedcolormap != 0 { Some(player.fixedcolormap as u8) } else { None };
        self.validcount = self.validcount.wrapping_add(1);
        if self.validcount == 0 {
            self.validcount = 1;
            self.sector_valid.iter_mut().for_each(|v| *v = 0);
        }
        if self.sector_valid.len() != game.lev.sectors.len() {
            self.sector_valid = vec![0; game.lev.sectors.len()];
        }
        self.seen_lines.clear();

        // R_ClearClipSegs
        self.solidsegs.clear();
        self.solidsegs.push((-0x7fff_ffff, -1));
        self.solidsegs.push((self.vs.viewwidth, 0x7fff_ffff));
        self.newend = 2;
        // R_ClearDrawSegs
        self.drawsegs.clear();
        self.openings.clear();
        // R_ClearPlanes
        let w = self.vs.viewwidth as usize;
        self.floorclip = vec![self.vs.viewheight as i16; w];
        self.ceilingclip = vec![-1; w];
        self.visplanes.clear();
        let angle = self.viewangle.wrapping_sub(ANG90);
        self.basexscale = fixed_div(cos_a(angle), self.vs.centerxfrac);
        self.baseyscale = fixed_div(sin_a(angle), self.vs.centerxfrac).wrapping_neg();
        // R_ClearSprites
        self.vissprites.clear();

        let start = if game.lev.nodes.is_empty() { None } else { Some(game.lev.nodes.len() - 1) };
        self.render_bsp_node(game, fb, start);
        if self.openings.len() > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.openings.len()));
        }
        self.draw_planes(game, fb);
        self.draw_masked(game, fb);
    }

    #[inline]
    pub(crate) fn cmap(&self, n: u8) -> &[u8] {
        let s = n as usize * 256;
        &self.colormaps[s..s + 256]
    }

    pub(crate) fn wall_light(&self, lightlevel: i16, v1: (i32, i32), v2: (i32, i32)) -> usize {
        let mut lightnum = ((lightlevel as i32) >> 4) + self.extralight;
        if v1.1 == v2.1 {
            lightnum -= 1;
        } else if v1.0 == v2.0 {
            lightnum += 1;
        }
        lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize
    }
}
