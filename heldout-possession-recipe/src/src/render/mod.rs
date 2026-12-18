//! The 3D view (chapter 09). Draws into a `Screen`; no SDL here.
mod data;
mod things;
mod view;

use crate::fixed::*;
use crate::game::Game;
use crate::video::Screen;
use data::RenderData;
use std::sync::atomic::{AtomicUsize, Ordering};

pub(crate) const MAXDRAWSEGS: usize = 256;
pub(crate) const MAXVISSPRITES: usize = 128;
pub(crate) const MAXVISPLANES: usize = 128;
pub(crate) const MAXOPENINGS: usize = 320 * 64;
pub(crate) const SIL_BOTTOM: u8 = 1;
pub(crate) const SIL_TOP: u8 = 2;
pub(crate) const MAXSHORT: i16 = 32767;

/// Step of the shadow pattern (chapter 09 §12.1); never set back while the program runs.
pub(crate) static FUZZPOS: AtomicUsize = AtomicUsize::new(0);
pub(crate) const FUZZ: [bool; 50] = {
    // true: the row below, false: the row above
    const P: &[u8; 50] = b"+-+-++-++-+++-+++----+--++++-+-++--++----++++-++-+";
    let mut a = [false; 50];
    let mut i = 0;
    while i < 50 { a[i] = P[i] == b'+'; i += 1; }
    a
};

/// Where the clip values of a stretch come from (chapter 09 §9.1).
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Clip { None, Height, NegOne, Open(isize) }

#[derive(Clone, Copy)]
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
    pub masked: Option<isize>,
}

pub(crate) struct Visplane {
    pub height: i32,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    /// indexed by column + 1, with one spare entry at each end
    pub top: Vec<u8>,
    pub bottom: Vec<u8>,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct VisSprite {
    pub x1: i32,
    pub x2: i32,
    pub gx: i32,
    pub gy: i32,
    pub gz: i32,
    pub gzt: i32,
    pub scale: i32,
    pub xiscale: i32,
    pub startfrac: i32,
    pub texturemid: i32,
    pub lump: usize,
    /// None: shadow; otherwise byte offset of the light table
    pub colormap: Option<usize>,
    /// 0 or player color 1..3
    pub trans: usize,
}

/// Everything the renderer keeps between pictures: tables, composed textures, view size.
pub struct Renderer {
    /// view size setting 3..11 and detail (0 high, 1 low) in effect
    pub setblocks: i32,
    pub detail: i32,
    /// screen position and size of the view in screen pixels (chapter 09 §2)
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,

    pub(crate) data: RenderData,
    pub(crate) viewangleoffset: u32,
    // size dependent tables
    pub(crate) viewwidth: i32,
    pub(crate) detailshift: i32,
    pub(crate) centerx: i32,
    pub(crate) centery: i32,
    pub(crate) centerxfrac: i32,
    pub(crate) centeryfrac: i32,
    pub(crate) viewangletox: Vec<i32>,
    pub(crate) xtoviewangle: Vec<u32>,
    pub(crate) clipangle: u32,
    pub(crate) yslope: Vec<i32>,
    pub(crate) distscale: Vec<i32>,
    pub(crate) pspritescale: i32,
    pub(crate) pspriteiscale: i32,
    /// light table numbers [light step][scale index] and [light step][distance index]
    pub(crate) scalelight: [[u8; 48]; 16],
    pub(crate) zlight: [[u8; 128]; 16],
    // per picture
    pub(crate) viewx: i32,
    pub(crate) viewy: i32,
    pub(crate) viewz: i32,
    pub(crate) viewangle: u32,
    pub(crate) viewsin: i32,
    pub(crate) viewcos: i32,
    pub(crate) extralight: i32,
    pub(crate) fixedcolormap: Option<usize>,
    pub(crate) solidsegs: Vec<(i32, i32)>,
    pub(crate) newend: usize,
    pub(crate) drawsegs: Vec<DrawSeg>,
    pub(crate) openings: Vec<i16>,
    pub(crate) lastopening: usize,
    pub(crate) ceilingclip: Vec<i16>,
    pub(crate) floorclip: Vec<i16>,
    pub(crate) visplanes: Vec<Visplane>,
    pub(crate) numvisplanes: usize,
    pub(crate) spanstart: Vec<i32>,
    pub(crate) vissprites: Vec<VisSprite>,
    pub(crate) numvissprites: usize,
    pub(crate) sector_frame: Vec<u32>,
    pub(crate) frame: u32,
    pub(crate) mapped: Vec<usize>,
    pub(crate) clipbot: Vec<i16>,
    pub(crate) cliptop: Vec<i16>,
}

impl Renderer {
    pub fn new(g: &Game) -> Renderer {
        let args = crate::args::Args::from_env();
        let modified = !args.list("-file").is_empty();
        let viewangleoffset = if args.has("-left") { ANG90 } else if args.has("-right") { ANG270 } else { 0 };
        let mut r = Renderer {
            setblocks: 9, detail: 0, viewwindowx: 0, viewwindowy: 0, scaledviewwidth: 320, viewheight: 168,
            data: RenderData::new(&g.wad, &g.tex, modified),
            viewangleoffset,
            viewwidth: 0, detailshift: 0, centerx: 0, centery: 0, centerxfrac: 0, centeryfrac: 0,
            viewangletox: vec![0; 4096], xtoviewangle: Vec::new(), clipangle: 0, yslope: Vec::new(), distscale: Vec::new(),
            pspritescale: 0, pspriteiscale: 0, scalelight: [[0; 48]; 16], zlight: [[0; 128]; 16],
            viewx: 0, viewy: 0, viewz: 0, viewangle: 0, viewsin: 0, viewcos: 0, extralight: 0, fixedcolormap: None,
            solidsegs: vec![(0, 0); 64], newend: 0, drawsegs: Vec::with_capacity(MAXDRAWSEGS), openings: vec![0; MAXOPENINGS + 640],
            lastopening: 0, ceilingclip: Vec::new(), floorclip: Vec::new(), visplanes: Vec::new(), numvisplanes: 0,
            spanstart: Vec::new(), vissprites: Vec::with_capacity(MAXVISSPRITES), numvissprites: 0, sector_frame: Vec::new(), frame: 0,
            mapped: Vec::new(), clipbot: Vec::new(), cliptop: Vec::new(),
        };
        r.set_view_size(9, 0);
        r
    }

    /// Takes effect at the start of the next picture (called by the display code).
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setblocks = blocks;
        self.detail = detail;
        if blocks == 11 { self.scaledviewwidth = 320; self.viewheight = 200; }
        else if blocks == 10 { self.scaledviewwidth = 320; self.viewheight = 168; }
        else { self.scaledviewwidth = blocks * 32; self.viewheight = (blocks * 168 / 10) & !7; }
        self.viewwindowx = (320 - self.scaledviewwidth) / 2;
        self.viewwindowy = if blocks >= 10 { 0 } else { (168 - self.viewheight) / 2 };
        self.execute_set_view_size();
    }

    /// Tables that depend on the view size (chapter 09 §2, §3.1, §4).
    fn execute_set_view_size(&mut self) {
        self.detailshift = self.detail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        let w = self.viewwidth;
        let h = self.viewheight;
        self.centery = h / 2;
        self.centerx = w / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        // texture mapping
        let focallength = fdiv(self.centerxfrac, finetangent(3072));
        for i in 0..4096 {
            let tn = finetangent(i as i32);
            let t = if tn > FRACUNIT * 2 { -1 } else if tn < -FRACUNIT * 2 { w + 1 } else {
                let t = fmul(tn, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(-1, w + 1)
            };
            self.viewangletox[i] = t;
        }
        self.xtoviewangle = vec![0; (w + 1) as usize];
        for x in 0..=w {
            let mut i = 0usize;
            while i < 4095 && self.viewangletox[i] > x { i += 1; }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..4096 {
            if self.viewangletox[i] == -1 { self.viewangletox[i] = 0; }
            else if self.viewangletox[i] == w + 1 { self.viewangletox[i] = w; }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * w / 320;
        self.pspriteiscale = FRACUNIT * 320 / w;
        self.yslope = (0..h).map(|i| {
            let dy = (((i - h / 2) << FRACBITS) + FRACUNIT / 2).abs();
            fdiv((w << self.detailshift) / 2 * FRACUNIT, dy)
        }).collect();
        self.distscale = (0..w).map(|i| {
            let cosadj = finecosine(fine(self.xtoviewangle[i as usize])).abs();
            fdiv(FRACUNIT, cosadj)
        }).collect();
        for i in 0..16 {
            let startmap = (15 - i) * 4;
            for j in 0..48 {
                let level = startmap - j * 320 / (w << self.detailshift) / 2;
                self.scalelight[i as usize][j as usize] = level.clamp(0, 31) as u8;
            }
            for j in 0..128 {
                let scale = fdiv(160 * FRACUNIT, (j + 1) << 20) >> 12;
                let level = startmap - scale / 2;
                self.zlight[i as usize][j as usize] = level.clamp(0, 31) as u8;
            }
        }
        self.ceilingclip = vec![0; w as usize];
        self.floorclip = vec![0; w as usize];
        self.clipbot = vec![0; w as usize];
        self.cliptop = vec![0; w as usize];
        self.spanstart = vec![0; h.max(1) as usize];
        self.visplanes.clear();
    }

    /// Draws the view of the displayed player (chapter 09 §13 steps 2-6). Marks seen lines in `g`.
    pub fn render_player_view(&mut self, g: &mut Game, screen: &mut Screen) {
        let Some(vp) = g.view_params(g.displayplayer) else { return };
        // setup frame
        self.viewx = vp.x;
        self.viewy = vp.y;
        self.viewz = vp.z;
        self.viewangle = vp.angle.wrapping_add(self.viewangleoffset);
        self.extralight = vp.extralight;
        self.viewsin = finesine(fine(self.viewangle));
        self.viewcos = finecosine(fine(self.viewangle));
        self.fixedcolormap = if vp.fixedcolormap != 0 { Some(vp.fixedcolormap as usize * 256) } else { None };
        self.frame = self.frame.wrapping_add(1);
        if self.sector_frame.len() != g.level.m.sectors.len() { self.sector_frame = vec![0; g.level.m.sectors.len()]; }
        // clear
        self.solidsegs[0] = (-0x7fff_ffff, -1);
        self.solidsegs[1] = (self.viewwidth, 0x7fff_ffff);
        self.newend = 2;
        self.drawsegs.clear();
        self.lastopening = 0;
        for x in 0..self.viewwidth as usize { self.floorclip[x] = self.viewheight as i16; self.ceilingclip[x] = -1; }
        self.numvisplanes = 0;
        self.numvissprites = 0;
        self.vissprites.clear();
        self.mapped.clear();

        let gr: &Game = g;
        let scr = &mut screen.pixels[..];
        let nn = gr.level.m.nodes.len();
        if nn == 0 { self.subsector(gr, scr, 0); } else { self.render_bsp_node(gr, scr, nn - 1); }
        if self.lastopening > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        self.draw_planes(gr, scr);
        self.draw_masked(gr, scr, vp.draw_weapon && self.viewangleoffset == 0);
        let mapped = std::mem::take(&mut self.mapped);
        for &l in &mapped { g.level.m.lines[l].flags |= crate::game::level::ML_MAPPED; }
        self.mapped = mapped;
    }

    // ---------------------------------------------------------------- drawing columns

    #[inline]
    pub(crate) fn range_check(&self, x: i32, yl: i32, yh: i32) -> i32 {
        if yl < 0 || yh >= 200 || x as u32 >= 320 {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        // the original would write past the screen here; those rows are never seen
        yh.min(199 - self.viewwindowy)
    }

    /// A wall or sky column: rows yl..=yh, 128 source bytes read with remainder 128.
    pub(crate) fn draw_column(&self, scr: &mut [u8], x: i32, yl: i32, yh: i32, iscale: i32, texturemid: i32, src: &[u8], cmap: usize) {
        if yh < yl { return; }
        let yh = self.range_check(x, yl, yh);
        let cm = &self.data.colormaps[cmap..cmap + 256];
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let sx = (self.viewwindowx + (x << self.detailshift)) as usize;
        let mut p = (self.viewwindowy + yl) as usize * 320 + sx;
        if self.detailshift == 0 {
            for _ in yl..=yh {
                scr[p] = cm[src[((frac >> 16) & 127) as usize] as usize];
                p += 320;
                frac = frac.wrapping_add(iscale);
            }
        } else {
            for _ in yl..=yh {
                let c = cm[src[((frac >> 16) & 127) as usize] as usize];
                scr[p] = c;
                scr[p + 1] = c;
                p += 320;
                frac = frac.wrapping_add(iscale);
            }
        }
    }

    /// A column of a strip for objects and walls with holes (chapter 09 §8.3, §12).
    /// `base` is the position of the strip's first pixel in `data`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_strip(&self, scr: &mut [u8], x: i32, mut yl: i32, mut yh: i32, iscale: i32, texturemid: i32,
                             data: &[u8], base: usize, colormap: Option<usize>, trans: usize) {
        match colormap {
            None => {
                // shadow
                if yl == 0 { yl = 1; }
                if yh == self.viewheight - 1 { yh = self.viewheight - 2; }
                if yh < yl { return; }
                let yh = self.range_check(x, yl, yh);
                let cm = &self.data.colormaps[6 * 256..7 * 256];
                let sx = (self.viewwindowx + (x << self.detailshift)) as usize;
                let mut p = (self.viewwindowy + yl) as usize * 320 + sx;
                let mut fp = FUZZPOS.load(Ordering::Relaxed);
                let n = 1usize << self.detailshift;
                for _ in yl..=yh {
                    let below = FUZZ[fp];
                    for k in 0..n {
                        let q = p + k;
                        let s = if below { scr[q + 320] } else { scr[q - 320] };
                        scr[q] = cm[s as usize];
                    }
                    fp += 1;
                    if fp == 50 { fp = 0; }
                    p += 320;
                }
                FUZZPOS.store(fp, Ordering::Relaxed);
            }
            Some(cmap) => {
                if yh < yl { return; }
                let yh = self.range_check(x, yl, yh);
                let cm = &self.data.colormaps[cmap..cmap + 256];
                let tr: Option<&[u8]> = if trans != 0 { Some(&self.data.translations[(trans - 1) * 256..trans * 256]) } else { None };
                let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
                let sx = (self.viewwindowx + (x << self.detailshift)) as usize;
                let mut p = (self.viewwindowy + yl) as usize * 320 + sx;
                let n = 1usize << self.detailshift;
                for _ in yl..=yh {
                    let c = match tr {
                        None => cm[data.get(base + ((frac >> 16) & 127) as usize).copied().unwrap_or(0) as usize],
                        Some(t) => {
                            let i = base as i64 + (frac >> 16) as i64;
                            let s = if i < 0 { 0 } else { data.get(i as usize).copied().unwrap_or(0) };
                            cm[t[s as usize] as usize]
                        }
                    };
                    for k in 0..n { scr[p + k] = c; }
                    p += 320;
                    frac = frac.wrapping_add(iscale);
                }
            }
        }
    }

    /// Strips of a column, from the head at `pos` (R_DrawMaskedColumn). `end` stops reading heads there.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw_masked_column(&self, scr: &mut [u8], x: i32, data: &[u8], mut pos: usize, end: usize,
                                     sprtopscreen: i32, spryscale: i32, texturemid: i32, iscale: i32,
                                     floorclip: i32, ceilingclip: i32, colormap: Option<usize>, trans: usize) {
        loop {
            if pos >= end { break; }
            let top = data.get(pos).copied().unwrap_or(0xff);
            if top == 0xff { break; }
            let len = data.get(pos + 1).copied().unwrap_or(0) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(top as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(len));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= floorclip { yh = floorclip - 1; }
            if yl <= ceilingclip { yl = ceilingclip + 1; }
            if yl <= yh {
                let tm = texturemid.wrapping_sub((top as i32) << FRACBITS);
                self.draw_strip(scr, x, yl, yh, iscale, tm, data, pos + 3, colormap, trans);
            }
            pos += len as usize + 4;
        }
    }

    #[inline]
    pub(crate) fn clip_val(&self, c: Clip, x: i32) -> i32 {
        match c {
            Clip::Height => self.viewheight,
            Clip::NegOne => -1,
            Clip::Open(b) => self.openings[(b + x as isize) as usize] as i32,
            Clip::None => -2,
        }
    }
}
