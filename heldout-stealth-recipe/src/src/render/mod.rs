//! The 3D view (chapter 09): walls, floors, ceilings, sky, objects, weapon, view border and screen melt.
//! Follows the rules of chapter 09 to the pixel; names follow the original renderer where it helps.
#![allow(dead_code)]
mod data;
pub mod debug;

use crate::fixed::*;
use crate::game::level::{Map, Node, NF_SUBSECTOR};
use crate::tables::{MF_COLOR, MF_SHADOWED};
use data::Data;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = 320 * 64;
const MAXSEGS: usize = 32;
const FF_FRAMEMASK: i32 = 0x7fff;
const FF_FULLBRIGHT: i32 = 0x8000;
const SIL_BOTTOM: u8 = 1;
const SIL_TOP: u8 = 2;
const MINZ: Fixed = 4 * FRACUNIT;

/// Fuzz pattern (09 §12.1): +1 = row below, -1 = row above.
const FUZZ: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1,
    1, 1, 1, -1, 1, 1, 1, -1, -1, -1,
    -1, 1, -1, -1, 1, 1, 1, 1, -1, 1,
    -1, 1, 1, -1, -1, 1, 1, -1, -1, -1,
    -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

/// Everything the renderer reads from the game for one picture.
pub struct RenderInput<'a> {
    pub map: &'a Map,
    pub mobjs: &'a [crate::game::types::Mobj],
    pub player: &'a crate::game::types::Player,
    pub states: &'a [crate::tables::State],
    pub texturetranslation: &'a [i32],
    pub flattranslation: &'a [i32],
    pub skytexture: i32,
    pub leveltime: i32,
}

/// View size parameters (09 §2, §3.1, §4).
struct View {
    setblocks: i32,
    detailshift: i32,
    scaledviewwidth: i32, // V
    viewwidth: i32,       // W
    viewheight: i32,      // H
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
    scalelight: Vec<[u8; 48]>, // [16]
    zlight: Vec<[u8; 128]>,    // [16]
    pspritescale: Fixed,
    pspriteiscale: Fixed,
}

impl View {
    fn new(setblocks: i32, detail: i32) -> View {
        let (sw, vh) = if setblocks == 11 { (320, 200) } else { (setblocks * 32, (setblocks * 168 / 10) & !7) };
        let ds = if detail != 0 { 1 } else { 0 };
        let w = sw >> ds;
        let centerx = w / 2;
        let centery = vh / 2;
        let centerxfrac = centerx << FRACBITS;
        let centeryfrac = centery << FRACBITS;
        // angle -> column (09 §3.1)
        let f = fixed_div(centerxfrac, crate::tables::TANGENT[3072]);
        let mut viewangletox = vec![0i32; 4096];
        for i in 0..4096 {
            let t = crate::tables::TANGENT[i];
            viewangletox[i] = if t > 2 * FRACUNIT { 0 } else if t < -2 * FRACUNIT { w } else {
                let v = (centerxfrac.wrapping_sub(fixed_mul(t, f)).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                v.clamp(0, w)
            };
        }
        let mut xtoviewangle = vec![0u32; (w + 1) as usize];
        for x in 0..=w {
            let mut i = 0usize;
            while i < 4095 && viewangletox[i] > x { i += 1; }
            xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        let clipangle = xtoviewangle[0];
        let yslope = (0..vh).map(|i| {
            let dy = (((i - vh / 2) << FRACBITS) + FRACUNIT / 2).wrapping_abs();
            fixed_div((sw / 2) * FRACUNIT, dy)
        }).collect();
        let distscale = (0..w).map(|i| {
            let c = finecosine(fine(xtoviewangle[i as usize]));
            fixed_div(FRACUNIT, c.wrapping_abs())
        }).collect();
        let mut scalelight = vec![[0u8; 48]; 16];
        let mut zlight = vec![[0u8; 128]; 16];
        for q in 0..16i32 {
            let startmap = (15 - q) * 4;
            for j in 0..48i32 {
                scalelight[q as usize][j as usize] = (startmap - (j * 320 / sw) / 2).clamp(0, 31) as u8;
            }
            for j in 0..128i32 {
                zlight[q as usize][j as usize] = (startmap - 80 / (j + 1)).clamp(0, 31) as u8;
            }
        }
        View {
            setblocks, detailshift: ds, scaledviewwidth: sw, viewwidth: w, viewheight: vh, centerx, centery, centerxfrac, centeryfrac,
            projection: centerxfrac, viewwindowx: (320 - sw) / 2, viewwindowy: if sw == 320 { 0 } else { (168 - vh) / 2 },
            viewangletox, xtoviewangle, clipangle, yslope, distscale, scalelight, zlight,
            pspritescale: FRACUNIT * w / 320, pspriteiscale: FRACUNIT * 320 / w,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Clip { None, ScreenH, NegOne, At(usize) }

#[derive(Clone, Copy)]
struct DrawSeg {
    curline: usize,
    x1: i32, x2: i32,
    scale1: Fixed, scale2: Fixed, scalestep: Fixed,
    silhouette: u8,
    bsilheight: Fixed, tsilheight: Fixed,
    sprtopclip: Clip, sprbottomclip: Clip,
    /// openings index such that the masked column of x is at masked + (x - x1)
    masked: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum Cm { Fuzz, Table(usize) }

#[derive(Clone, Copy)]
struct VisSprite {
    x1: i32, x2: i32,
    gx: Fixed, gy: Fixed, gz: Fixed, gzt: Fixed,
    startfrac: Fixed, scale: Fixed, xiscale: Fixed, texturemid: Fixed,
    patch: usize,
    colormap: Cm,
    mobjflags: i32,
}

struct Plane {
    height: Fixed, picnum: i32, lightlevel: i32,
    minx: i32, maxx: i32,
    /// index x+1 holds column x; 0xff = no rows
    top: Vec<u8>, bottom: Vec<u8>,
}

/// Per-picture state.
struct Frame {
    viewx: Fixed, viewy: Fixed, viewz: Fixed, viewangle: Angle, viewsin: Fixed, viewcos: Fixed,
    extralight: i32,
    fixedcm: Option<usize>,
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    ceilingclip: Vec<i16>, floorclip: Vec<i16>,
    planes: Vec<Plane>, numplanes: usize,
    floorplane: usize, ceilingplane: usize,
    vissprites: Vec<VisSprite>, numvis: usize,
    sector_valid: Vec<u32>, validcount: u32,
    spanstart: Vec<i32>,
    basexscale: Fixed, baseyscale: Fixed,
    seen: Vec<usize>,
    frontsector: usize,
    // R_AddSprites light row
    spritelights: usize,
}

/// Seg loop variables (R_StoreWallRange / R_RenderSegLoop).
#[derive(Default)]
struct SegVars {
    rw_x: i32, rw_stopx: i32,
    rw_scale: Fixed, rw_scalestep: Fixed,
    rw_distance: Fixed, rw_offset: Fixed, rw_centerangle: Angle, rw_normalangle: Angle,
    topfrac: Fixed, topstep: Fixed, bottomfrac: Fixed, bottomstep: Fixed,
    pixhigh: Fixed, pixhighstep: Fixed, pixlow: Fixed, pixlowstep: Fixed,
    midtexture: i32, toptexture: i32, bottomtexture: i32, maskedtexture: bool,
    rw_midtexturemid: Fixed, rw_toptexturemid: Fixed, rw_bottomtexturemid: Fixed,
    markfloor: bool, markceiling: bool, segtextured: bool,
    walllights: usize, // light row (0..15) or 16 = fixed
    masked_base: usize, // openings index for column rw_x - x1
    ds_x1: i32,
}

pub struct Renderer {
    d: Data,
    v: View,
    pending: Option<(i32, i32)>,
    f: Frame,
    fuzzpos: usize,
    /// Added to the view angle (-left/-right side screens: 90° or 270°); then no weapon is drawn (09 §3).
    pub view_angle_offset: Angle,
    setblocks: i32,
    detail: i32,
}

impl Renderer {
    pub fn new(wad: &crate::wad::Wad, assets: &crate::assets::Assets) -> Renderer { Self::new_ext(wad, assets, false) }

    /// `modified`: a `-file` was given (03 §4.5: sprite pictures then use the last lump of the same full name).
    pub fn new_ext(wad: &crate::wad::Wad, assets: &crate::assets::Assets, modified: bool) -> Renderer {
        let d = Data::new(wad, assets, modified);
        let v = View::new(9, 0);
        let f = Frame {
            viewx: 0, viewy: 0, viewz: 0, viewangle: 0, viewsin: 0, viewcos: 0, extralight: 0, fixedcm: None,
            solidsegs: vec![(0, 0); 512], newend: 0, drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            openings: Vec::with_capacity(MAXOPENINGS * 2), ceilingclip: vec![0; 320], floorclip: vec![0; 320],
            planes: Vec::new(), numplanes: 0, floorplane: usize::MAX, ceilingplane: usize::MAX,
            vissprites: Vec::with_capacity(MAXVISSPRITES), numvis: 0, sector_valid: Vec::new(), validcount: 0,
            spanstart: vec![0; 200], basexscale: 0, baseyscale: 0, seen: Vec::new(), frontsector: 0, spritelights: 0,
        };
        Renderer { d, v, pending: None, f, fuzzpos: 0, view_angle_offset: 0, setblocks: 9, detail: 0 }
    }

    /// Ask for a view size (3..11) and detail (0 high, 1 low). Takes effect at the start of the next picture
    /// (`apply_view_size`, which `render_player_view` also calls).
    pub fn set_view_size(&mut self, screenblocks: i32, detail: i32) {
        self.pending = Some((screenblocks.clamp(3, 11), if detail != 0 { 1 } else { 0 }));
    }
    /// Make a pending view size change take effect (10 §0.4 step 1). Returns true if there was one.
    pub fn apply_view_size(&mut self) -> bool {
        if let Some((b, d)) = self.pending.take() {
            self.setblocks = b;
            self.detail = d;
            self.v = View::new(b, d);
            true
        } else { false }
    }
    pub fn view_size(&self) -> (i32, i32) { (self.setblocks, self.detail) }
    /// x, y, width, height of the view on the 320x200 screen (in screen pixels).
    pub fn view_window(&self) -> (usize, usize, usize, usize) {
        (self.v.viewwindowx as usize, self.v.viewwindowy as usize, self.v.scaledviewwidth as usize, self.v.viewheight as usize)
    }
    /// The 34 light tables of `COLORMAP`.
    pub fn colormaps(&self) -> &[u8] { &self.d.colormaps }
    /// The 14 palettes of `PLAYPAL` (768 bytes each).
    pub fn playpal(&self) -> &[u8] { &self.d.playpal }
    /// Player color translation for color value 1..3 (03 §4.7), 256 bytes.
    pub fn translation(&self, color: usize) -> &[u8] { &self.d.translations[(color - 1) * 256..color * 256] }
    /// Lines marked as seen by the last picture (09 §5.1); the caller sets their automap flag.
    pub fn seen_lines(&self) -> &[usize] { &self.f.seen }

    /// Lump number and mirroring of a sprite picture. `rotation` 0..7 is view 1..8; for single-view pictures any value works.
    /// Fatal error if the sprite or picture doesn't exist.
    pub fn sprite_lump(&self, sprite: i32, frame: i32, rotation: usize) -> (usize, bool) {
        let fr = self.sprite_frame(sprite, frame);
        let r = if fr.rotate { rotation & 7 } else { 0 };
        (fr.lump[r], fr.flip[r])
    }
    /// Raw bytes of a lump (e.g. the sprite picture from `sprite_lump`), to draw with `video::draw_patch`.
    pub fn lump_bytes(&self, lump: usize) -> &[u8] { self.d.lump_data(lump) }

    fn sprite_frame(&self, sprite: i32, frame: i32) -> &data::SpriteFrame {
        if sprite < 0 || sprite as usize >= self.d.sprites.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite number {}", sprite));
        }
        let def = &self.d.sprites[sprite as usize];
        let fr = frame & FF_FRAMEMASK;
        if fr as usize >= def.frames.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, fr));
        }
        &def.frames[fr as usize]
    }

    // ------------------------------------------------------------------
    // Border (09 §14.1, 10 §0.5)

    /// Draw the border pattern with its frame into `back` (rows 0..167), for the current view size. Does nothing at full width.
    /// `doom2` selects the flat GRNROCK instead of FLOOR7_2.
    pub fn fill_back_screen(&self, doom2: bool, back: &mut [u8]) {
        if self.v.scaledviewwidth == 320 { return; }
        let fname = if doom2 { "GRNROCK" } else { "FLOOR7_2" };
        let fl = self.d.check(fname).unwrap_or_else(|| crate::fatal(&format!("W_GetNumForName: {} not found!", fname)));
        let flat = self.d.flat_bytes(fl);
        for y in 0..168usize {
            for x in 0..320usize { back[y * 320 + x] = flat[((y & 63) << 6) + (x & 63)]; }
        }
        let l = self.v.viewwindowx;
        let t = self.v.viewwindowy;
        let w = self.v.scaledviewwidth;
        let h = self.v.viewheight;
        let pat = |n: &str| -> &[u8] {
            let i = self.d.check(n).unwrap_or_else(|| crate::fatal(&format!("W_GetNumForName: {} not found!", n)));
            self.d.lump_data(i)
        };
        let (bt, bb, bl, br) = (pat("BRDR_T"), pat("BRDR_B"), pat("BRDR_L"), pat("BRDR_R"));
        let mut x = 0;
        while x < w { draw_patch_checked(back, l + x, t - 8, bt); x += 8; }
        let mut x = 0;
        while x < w { draw_patch_checked(back, l + x, t + h, bb); x += 8; }
        let mut y = 0;
        while y < h { draw_patch_checked(back, l - 8, t + y, bl); y += 8; }
        let mut y = 0;
        while y < h { draw_patch_checked(back, l + w, t + y, br); y += 8; }
        draw_patch_checked(back, l - 8, t - 8, pat("BRDR_TL"));
        draw_patch_checked(back, l + w, t - 8, pat("BRDR_TR"));
        draw_patch_checked(back, l - 8, t + h, pat("BRDR_BL"));
        draw_patch_checked(back, l + w, t + h, pat("BRDR_BR"));
    }

    /// Copy the whole border (rows 0..167 outside the view) from `back` to `screen`. Does nothing at full width.
    pub fn draw_view_border(&self, back: &[u8], screen: &mut [u8]) {
        if self.v.scaledviewwidth == 320 { return; }
        let (vx, vy, vw, vh) = self.view_window();
        for y in 0..168usize {
            let r = y * 320;
            if y < vy || y >= vy + vh {
                screen[r..r + 320].copy_from_slice(&back[r..r + 320]);
            } else {
                screen[r..r + vx].copy_from_slice(&back[r..r + vx]);
                screen[r + vx + vw..r + 320].copy_from_slice(&back[r + vx + vw..r + 320]);
            }
        }
    }

    /// Restore the border behind a text line (10 §0.5 "Behind texts"): rows y..y+h, with the low-detail mistake
    /// (the right strip starts at view x + view columns W, not at the right edge). Does nothing at full width.
    pub fn restore_border_rows(&self, back: &[u8], screen: &mut [u8], y: usize, h: usize) {
        if self.v.viewwindowx == 0 { return; }
        let vx = self.v.viewwindowx as usize;
        let vy = self.v.viewwindowy as usize;
        let vh = self.v.viewheight as usize;
        let w = self.v.viewwidth as usize;
        for row in y..(y + h).min(200) {
            let r = row * 320;
            if row < vy || row >= vy + vh {
                screen[r..r + 320].copy_from_slice(&back[r..r + 320]);
            } else {
                screen[r..r + vx].copy_from_slice(&back[r..r + vx]);
                let s = r + vx + w;
                let e = (s + vx).min(r + 320).min(screen.len());
                screen[s..e].copy_from_slice(&back[s..e]);
            }
        }
    }

    // ------------------------------------------------------------------
    // The picture

    /// Draw the 3D view of the viewed player into `screen` (320*200). Applies a pending view size change first.
    pub fn render_player_view(&mut self, input: &RenderInput, screen: &mut [u8]) {
        self.apply_view_size();
        let Some(moid) = input.player.mo else { return };
        let mo = &input.mobjs[moid as usize];
        let v = &self.v;
        let f = &mut self.f;
        // R_SetupFrame
        f.viewx = mo.x;
        f.viewy = mo.y;
        f.viewangle = mo.angle.wrapping_add(self.view_angle_offset);
        f.extralight = input.player.extralight;
        f.viewz = input.player.viewz;
        f.viewsin = finesine(fine(f.viewangle));
        f.viewcos = finecosine(fine(f.viewangle));
        f.fixedcm = if input.player.fixedcolormap != 0 { Some(input.player.fixedcolormap.clamp(0, 33) as usize * 256) } else { None };
        f.validcount = f.validcount.wrapping_add(1);
        if f.sector_valid.len() != input.map.sectors.len() { f.sector_valid = vec![0; input.map.sectors.len()]; f.validcount = 1; }
        // clear
        f.solidsegs[0] = (-0x7fffffff, -1);
        f.solidsegs[1] = (v.viewwidth, 0x7fffffff);
        f.newend = 2;
        f.drawsegs.clear();
        f.openings.clear();
        let w = v.viewwidth as usize;
        f.floorclip.clear();
        f.floorclip.resize(w, v.viewheight as i16);
        f.ceilingclip.clear();
        f.ceilingclip.resize(w, -1);
        f.numplanes = 0;
        let a = fine(f.viewangle.wrapping_sub(ANG90));
        f.basexscale = fixed_div(finecosine(a), v.centerxfrac);
        f.baseyscale = fixed_div(finesine(a), v.centerxfrac).wrapping_neg();
        f.numvis = 0;
        f.vissprites.clear();
        f.seen.clear();
        if f.spanstart.len() < v.viewheight as usize { f.spanstart.resize(v.viewheight as usize, 0); }

        let mut ctx = Ctx { d: &self.d, v: &self.v, inp: input, scr: screen, f: &mut self.f, fuzzpos: &mut self.fuzzpos, sv: SegVars::default() };
        let map = input.map;
        if map.nodes.is_empty() { ctx.subsector(0); } else { ctx.bsp((map.nodes.len() - 1) as u16); }
        if ctx.f.openings.len() > MAXOPENINGS {
            crate::fatal(&format!("R_DrawPlanes: opening overflow ({})", ctx.f.openings.len()));
        }
        ctx.draw_planes();
        ctx.draw_masked();
        if self.view_angle_offset == 0 { ctx.draw_player_sprites(); }
    }
}

/// Draw a picture at (x, y) per 09 §1.2: fatal if it doesn't lie entirely on the screen.
pub fn draw_patch_checked(screen: &mut [u8], x: i32, y: i32, patch: &[u8]) {
    let h = crate::video::patch_header(patch);
    let x0 = x - h.leftoffset;
    let y0 = y - h.topoffset;
    if x0 < 0 || x0 + h.width > 320 || y0 < 0 || y0 + h.height > 200 {
        crate::fatal(&format!("Bad V_DrawPatch (x={}, y={})", x, y));
    }
    crate::video::draw_patch(screen, x, y, patch);
}

struct Ctx<'a, 'b> {
    d: &'a Data,
    v: &'a View,
    inp: &'a RenderInput<'b>,
    scr: &'a mut [u8],
    f: &'a mut Frame,
    fuzzpos: &'a mut usize,
    sv: SegVars,
}

#[inline]
fn point_on_side(x: Fixed, y: Fixed, lx: Fixed, ly: Fixed, ldx: Fixed, ldy: Fixed) -> usize {
    let n = Node { x: lx, y: ly, dx: ldx, dy: ldy, bbox: [[0; 4]; 2], children: [0, 0] };
    Map::point_on_node_side(x, y, &n)
}

impl<'a, 'b> Ctx<'a, 'b> {
    #[inline]
    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle { point_to_angle2(self.f.viewx, self.f.viewy, x, y) }

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.f.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.f.viewy).wrapping_abs();
        if dx == 0 && dy == 0 { return 0; }
        if dy > dx { std::mem::swap(&mut dx, &mut dy); }
        let idx = (fixed_div(dy, dx) >> 5).clamp(0, 2048) as usize;
        let angle = (crate::tables::ARCTAN[idx] as u32).wrapping_add(ANG90);
        fixed_div(dx, finesine(fine(angle)))
    }

    fn tex_translate(&self, t: i32) -> i32 {
        let tt = self.inp.texturetranslation;
        if tt.is_empty() || t < 0 || t as usize >= tt.len() { t } else { tt[t as usize] }
    }

    // ---------------- BSP (09 §5.1)

    fn bsp(&mut self, num: u16) {
        if num & NF_SUBSECTOR != 0 {
            self.subsector((num & !NF_SUBSECTOR) as usize);
            return;
        }
        let map = self.inp.map;
        let node = &map.nodes[num as usize];
        let side = Map::point_on_node_side(self.f.viewx, self.f.viewy, node);
        self.bsp(node.children[side]);
        if self.check_bbox(&node.bbox[side ^ 1]) { self.bsp(node.children[side ^ 1]); }
    }

    fn check_bbox(&self, bx: &[Fixed; 4]) -> bool {
        const CHECK: [[usize; 4]; 11] = [
            [3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0; 4], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0],
        ];
        let (vx, vy) = (self.f.viewx, self.f.viewy);
        let boxx = if vx <= bx[2] { 0 } else if vx < bx[3] { 1 } else { 2 };
        let boxy = if vy >= bx[0] { 0 } else if vy > bx[1] { 1 } else { 2 };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 { return true; }
        let c = CHECK[boxpos];
        let (x1, y1, x2, y2) = (bx[c[0]], bx[c[1]], bx[c[2]], bx[c[3]]);
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.f.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.f.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return true; }
        let clip = self.v.clipangle;
        let mut tspan = angle1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return false; }
            angle1 = clip;
        }
        tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return false; }
            angle2 = clip.wrapping_neg();
        }
        let sx1 = self.v.viewangletox[fine(angle1.wrapping_add(ANG90))];
        let mut sx2 = self.v.viewangletox[fine(angle2.wrapping_add(ANG90))];
        if sx1 == sx2 { return false; }
        sx2 -= 1;
        let mut s = 0;
        while self.f.solidsegs[s].1 < sx2 { s += 1; }
        !(sx1 >= self.f.solidsegs[s].0 && sx2 <= self.f.solidsegs[s].1)
    }

    fn subsector(&mut self, num: usize) {
        let map = self.inp.map;
        if num >= map.subsectors.len() { crate::fatal(&format!("R_Subsector: ss {} with numss = {}", num, map.subsectors.len())); }
        let sub = &map.subsectors[num];
        let sec = &map.sectors[sub.sector];
        self.f.frontsector = sub.sector;
        let viewz = self.f.viewz;
        self.f.floorplane = if sec.floorheight < viewz {
            self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel as i32)
        } else { usize::MAX };
        self.f.ceilingplane = if sec.ceilingheight > viewz || sec.ceilingpic == self.d.skyflatnum {
            self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel as i32)
        } else { usize::MAX };
        self.add_sprites(sub.sector);
        for i in 0..sub.numlines { self.add_line(sub.firstline + i); }
        if self.f.newend > MAXSEGS { crate::fatal("R_Subsector: solidsegs overflow (vanilla may crash here)"); }
    }

    fn add_line(&mut self, segi: usize) {
        let map = self.inp.map;
        let seg = &map.segs[segi];
        let v1 = map.vertexes[seg.v1];
        let v2 = map.vertexes[seg.v2];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return; }
        let rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.f.viewangle);
        angle2 = angle2.wrapping_sub(self.f.viewangle);
        let clip = self.v.clipangle;
        let mut tspan = angle1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return; }
            angle1 = clip;
        }
        tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span { return; }
            angle2 = clip.wrapping_neg();
        }
        let x1 = self.v.viewangletox[fine(angle1.wrapping_add(ANG90))];
        let x2 = self.v.viewangletox[fine(angle2.wrapping_add(ANG90))];
        if x1 == x2 { return; }
        let front = &map.sectors[self.f.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = &map.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight { true }
                else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight { false }
                else if back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic && back.lightlevel == front.lightlevel
                    && map.sides[seg.sidedef].midtexture == 0 { return; }
                else { false }
            }
        };
        if solid { self.clip_solid(segi, rw_angle1, x1, x2 - 1); } else { self.clip_pass(segi, rw_angle1, x1, x2 - 1); }
    }

    fn clip_solid(&mut self, segi: usize, a1: Angle, first: i32, last: i32) {
        let mut start = 0usize;
        while self.f.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.f.solidsegs[start].0 {
            if last < self.f.solidsegs[start].0 - 1 {
                self.store_wall_range(segi, a1, first, last);
                let mut next = self.f.newend;
                self.f.newend += 1;
                if self.f.newend >= self.f.solidsegs.len() { crate::fatal("R_ClipSolidWallSegment: solidsegs overflow"); }
                while next != start { self.f.solidsegs[next] = self.f.solidsegs[next - 1]; next -= 1; }
                self.f.solidsegs[next] = (first, last);
                return;
            }
            let sf = self.f.solidsegs[start].0;
            self.store_wall_range(segi, a1, first, sf - 1);
            self.f.solidsegs[start].0 = first;
        }
        if last <= self.f.solidsegs[start].1 { return; }
        let mut next = start;
        let mut crunch = false;
        while last >= self.f.solidsegs[next + 1].0 - 1 {
            let (a, b) = (self.f.solidsegs[next].1 + 1, self.f.solidsegs[next + 1].0 - 1);
            self.store_wall_range(segi, a1, a, b);
            next += 1;
            if last <= self.f.solidsegs[next].1 {
                self.f.solidsegs[start].1 = self.f.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.f.solidsegs[next].1 + 1;
            self.store_wall_range(segi, a1, a, last);
            self.f.solidsegs[start].1 = last;
        }
        // crunch (with the original's extra copied entry)
        if next == start { return; }
        let mut s = start;
        let mut n = next;
        loop {
            let cond = n != self.f.newend;
            n += 1;
            if !cond { break; }
            s += 1;
            let val = if n < self.f.solidsegs.len() { self.f.solidsegs[n] } else { (0, 0) };
            self.f.solidsegs[s] = val;
        }
        self.f.newend = s + 1;
    }

    fn clip_pass(&mut self, segi: usize, a1: Angle, first: i32, last: i32) {
        let mut start = 0usize;
        while self.f.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.f.solidsegs[start].0 {
            if last < self.f.solidsegs[start].0 - 1 {
                self.store_wall_range(segi, a1, first, last);
                return;
            }
            let sf = self.f.solidsegs[start].0;
            self.store_wall_range(segi, a1, first, sf - 1);
        }
        if last <= self.f.solidsegs[start].1 { return; }
        while last >= self.f.solidsegs[start + 1].0 - 1 {
            let (a, b) = (self.f.solidsegs[start].1 + 1, self.f.solidsegs[start + 1].0 - 1);
            self.store_wall_range(segi, a1, a, b);
            start += 1;
            if last <= self.f.solidsegs[start].1 { return; }
        }
        let a = self.f.solidsegs[start].1 + 1;
        self.store_wall_range(segi, a1, a, last);
    }

    // ---------------- Planes (09 §6.1)

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == self.d.skyflatnum { height = 0; lightlevel = 0; }
        for i in 0..self.f.numplanes {
            let p = &self.f.planes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel { return i; }
        }
        self.new_plane(height, picnum, lightlevel, 320, -1)
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.f.numplanes == MAXVISPLANES { crate::fatal("R_FindPlane: no more visplanes"); }
        let w = self.v.viewwidth as usize + 2;
        let i = self.f.numplanes;
        if i == self.f.planes.len() {
            self.f.planes.push(Plane { height, picnum, lightlevel, minx, maxx, top: vec![0xff; 322], bottom: vec![0; 322] });
        } else {
            let p = &mut self.f.planes[i];
            p.height = height; p.picnum = picnum; p.lightlevel = lightlevel; p.minx = minx; p.maxx = maxx;
            p.top[..w].fill(0xff);
            p.bottom[..w].fill(0);
        }
        self.f.numplanes += 1;
        i
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.f.planes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != 0xff { break; }
            x += 1;
        }
        if x > intrh {
            let p = &mut self.f.planes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let (h, pic, l) = (p.height, p.picnum, p.lightlevel);
        self.new_plane(h, pic, l, start, stop)
    }

    // ---------------- Walls (09 §5.2 - §5.5)

    fn scale_from_global_angle(&self, visangle: Angle) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.f.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(self.sv.rw_normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fixed_mul(self.v.projection, sineb).wrapping_shl(self.v.detailshift as u32);
        let den = fixed_mul(self.sv.rw_distance, sinea);
        if den > num >> 16 {
            let s = fixed_div(num, den);
            if s > 64 * FRACUNIT { 64 * FRACUNIT } else if s < 256 { 256 } else { s }
        } else { 64 * FRACUNIT }
    }

    fn store_wall_range(&mut self, segi: usize, rw_angle1: Angle, start: i32, stop: i32) {
        if self.f.drawsegs.len() == MAXDRAWSEGS { return; }
        let map = self.inp.map;
        let seg = &map.segs[segi];
        let side = &map.sides[seg.sidedef];
        let line = &map.lines[seg.linedef];
        let front = &map.sectors[self.f.frontsector];
        let back = seg.backsector.map(|b| &map.sectors[b]);
        let v1 = map.vertexes[seg.v1];
        let v2 = map.vertexes[seg.v2];
        let viewz = self.f.viewz;
        let sky = self.d.skyflatnum;
        self.f.seen.push(seg.linedef);

        let mut sv = SegVars::default();
        sv.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (sv.rw_normalangle.wrapping_sub(rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 { offsetangle = ANG90; }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sineval = finesine(fine(distangle));
        sv.rw_distance = fixed_mul(hyp, sineval);
        sv.rw_x = start;
        sv.ds_x1 = start;
        sv.rw_stopx = stop + 1;
        self.sv = sv;
        let scale1 = self.scale_from_global_angle(self.f.viewangle.wrapping_add(self.v.xtoviewangle[start as usize]));
        let mut ds = DrawSeg {
            curline: segi, x1: start, x2: stop, scale1, scale2: scale1, scalestep: 0, silhouette: 0,
            bsilheight: 0, tsilheight: 0, sprtopclip: Clip::None, sprbottomclip: Clip::None, masked: None,
        };
        let mut sv = std::mem::take(&mut self.sv);
        sv.rw_scale = scale1;
        if stop > start {
            self.sv.rw_normalangle = sv.rw_normalangle;
            self.sv.rw_distance = sv.rw_distance;
            ds.scale2 = self.scale_from_global_angle(self.f.viewangle.wrapping_add(self.v.xtoviewangle[stop as usize]));
            ds.scalestep = ds.scale2.wrapping_sub(scale1) / (stop - start);
            sv.rw_scalestep = ds.scalestep;
        }
        let mut worldtop = front.ceilingheight.wrapping_sub(viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(viewz);
        let mut worldhigh = 0;
        let mut worldlow = 0;
        match back {
            None => {
                sv.midtexture = self.tex_translate(side.midtexture);
                sv.markfloor = true;
                sv.markceiling = true;
                if line.flags & crate::game::level::ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(self.tex_height(side.midtexture));
                    sv.rw_midtexturemid = vtop.wrapping_sub(viewz);
                } else { sv.rw_midtexturemid = worldtop; }
                sv.rw_midtexturemid = sv.rw_midtexturemid.wrapping_add(side.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::ScreenH;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(back) => {
                if front.floorheight > back.floorheight { ds.silhouette = SIL_BOTTOM; ds.bsilheight = front.floorheight; }
                else if back.floorheight > viewz { ds.silhouette = SIL_BOTTOM; ds.bsilheight = i32::MAX; }
                if front.ceilingheight < back.ceilingheight { ds.silhouette |= SIL_TOP; ds.tsilheight = front.ceilingheight; }
                else if back.ceilingheight < viewz { ds.silhouette |= SIL_TOP; ds.tsilheight = i32::MIN; }
                if back.ceilingheight <= front.floorheight { ds.sprbottomclip = Clip::NegOne; ds.bsilheight = i32::MAX; ds.silhouette |= SIL_BOTTOM; }
                if back.floorheight >= front.ceilingheight { ds.sprtopclip = Clip::ScreenH; ds.tsilheight = i32::MIN; ds.silhouette |= SIL_TOP; }
                worldhigh = back.ceilingheight.wrapping_sub(viewz);
                worldlow = back.floorheight.wrapping_sub(viewz);
                if front.ceilingpic == sky && back.ceilingpic == sky { worldtop = worldhigh; }
                sv.markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                sv.markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    sv.markceiling = true;
                    sv.markfloor = true;
                }
                if worldhigh < worldtop {
                    sv.toptexture = self.tex_translate(side.toptexture);
                    if line.flags & crate::game::level::ML_DONTPEGTOP != 0 { sv.rw_toptexturemid = worldtop; } else {
                        let vtop = back.ceilingheight.wrapping_add(self.tex_height(side.toptexture));
                        sv.rw_toptexturemid = vtop.wrapping_sub(viewz);
                    }
                }
                if worldlow > worldbottom {
                    sv.bottomtexture = self.tex_translate(side.bottomtexture);
                    sv.rw_bottomtexturemid = if line.flags & crate::game::level::ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
                }
                sv.rw_toptexturemid = sv.rw_toptexturemid.wrapping_add(side.rowoffset);
                sv.rw_bottomtexturemid = sv.rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    sv.maskedtexture = true;
                    let base = self.f.openings.len();
                    let n = (sv.rw_stopx - sv.rw_x) as usize;
                    self.f.openings.resize(base + n, 0);
                    ds.masked = Some(base);
                    sv.masked_base = base;
                }
            }
        }
        sv.segtextured = sv.midtexture != 0 || sv.toptexture != 0 || sv.bottomtexture != 0 || sv.maskedtexture;
        if sv.segtextured {
            let mut offsetangle = sv.rw_normalangle.wrapping_sub(rw_angle1);
            if offsetangle > ANG180 { offsetangle = offsetangle.wrapping_neg(); }
            if offsetangle > ANG90 { offsetangle = ANG90; }
            let sineval = finesine(fine(offsetangle));
            sv.rw_offset = fixed_mul(hyp, sineval);
            if sv.rw_normalangle.wrapping_sub(rw_angle1) < ANG180 { sv.rw_offset = sv.rw_offset.wrapping_neg(); }
            sv.rw_offset = sv.rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            sv.rw_centerangle = ANG90.wrapping_add(self.f.viewangle).wrapping_sub(sv.rw_normalangle);
            if self.f.fixedcm.is_none() {
                let mut lightnum = ((front.lightlevel as i32) >> 4) + self.f.extralight;
                if v1.y == v2.y { lightnum -= 1; } else if v1.x == v2.x { lightnum += 1; }
                sv.walllights = lightnum.clamp(0, 15) as usize;
            }
        }
        if front.floorheight >= viewz { sv.markfloor = false; }
        if front.ceilingheight <= viewz && front.ceilingpic != sky { sv.markceiling = false; }
        worldtop >>= 4;
        worldbottom >>= 4;
        let cyf4 = self.v.centeryfrac >> 4;
        sv.topstep = fixed_mul(sv.rw_scalestep, worldtop).wrapping_neg();
        sv.topfrac = cyf4.wrapping_sub(fixed_mul(worldtop, sv.rw_scale));
        sv.bottomstep = fixed_mul(sv.rw_scalestep, worldbottom).wrapping_neg();
        sv.bottomfrac = cyf4.wrapping_sub(fixed_mul(worldbottom, sv.rw_scale));
        if back.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                sv.pixhigh = cyf4.wrapping_sub(fixed_mul(worldhigh, sv.rw_scale));
                sv.pixhighstep = fixed_mul(sv.rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                sv.pixlow = cyf4.wrapping_sub(fixed_mul(worldlow, sv.rw_scale));
                sv.pixlowstep = fixed_mul(sv.rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if sv.markceiling { self.f.ceilingplane = self.check_plane(self.f.ceilingplane, sv.rw_x, sv.rw_stopx - 1); }
        if sv.markfloor { self.f.floorplane = self.check_plane(self.f.floorplane, sv.rw_x, sv.rw_stopx - 1); }
        self.sv = sv;
        self.render_seg_loop();
        let sv = &self.sv;
        let n = (sv.rw_stopx - start) as usize;
        if ((ds.silhouette & SIL_TOP) != 0 || sv.maskedtexture) && ds.sprtopclip == Clip::None {
            let base = self.f.openings.len();
            for x in 0..n { let v = self.f.ceilingclip[start as usize + x]; self.f.openings.push(v); }
            ds.sprtopclip = Clip::At(base);
        }
        if ((ds.silhouette & SIL_BOTTOM) != 0 || sv.maskedtexture) && ds.sprbottomclip == Clip::None {
            let base = self.f.openings.len();
            for x in 0..n { let v = self.f.floorclip[start as usize + x]; self.f.openings.push(v); }
            ds.sprbottomclip = Clip::At(base);
        }
        if sv.maskedtexture && ds.silhouette & SIL_TOP == 0 { ds.silhouette |= SIL_TOP; ds.tsilheight = i32::MIN; }
        if sv.maskedtexture && ds.silhouette & SIL_BOTTOM == 0 { ds.silhouette |= SIL_BOTTOM; ds.bsilheight = i32::MAX; }
        self.f.drawsegs.push(ds);
    }

    fn tex_height(&self, t: i32) -> Fixed {
        if t < 0 || t as usize >= self.d.textures.len() { return 0; }
        self.d.textures[t as usize].height << FRACBITS
    }

    #[inline]
    fn tex_column(&self, tex: i32, col: i32) -> usize {
        let t = &self.d.textures[tex as usize];
        t.cols[(col & t.widthmask) as usize]
    }

    fn wall_cmap(&self, light_row: usize, scale: Fixed) -> usize {
        match self.f.fixedcm {
            Some(c) => c,
            None => {
                let mut index = (scale as u32 >> 12) as usize;
                if index >= 48 { index = 47; }
                self.v.scalelight[light_row][index] as usize * 256
            }
        }
    }

    fn render_seg_loop(&mut self) {
        let mut sv = std::mem::take(&mut self.sv);
        let h = self.v.viewheight;
        while sv.rw_x < sv.rw_stopx {
            let x = sv.rw_x as usize;
            let cc = self.f.ceilingclip[x] as i32;
            let fc = self.f.floorclip[x] as i32;
            let mut yl = (sv.topfrac.wrapping_add(4095)) >> 12;
            if yl < cc + 1 { yl = cc + 1; }
            if sv.markceiling {
                let top = cc + 1;
                let mut bottom = yl - 1;
                if bottom >= fc { bottom = fc - 1; }
                if top <= bottom {
                    let p = &mut self.f.planes[self.f.ceilingplane];
                    p.top[x + 1] = top as u8;
                    p.bottom[x + 1] = bottom as u8;
                }
            }
            let mut yh = sv.bottomfrac >> 12;
            if yh >= fc { yh = fc - 1; }
            if sv.markfloor {
                let mut top = yh + 1;
                let bottom = fc - 1;
                if top <= cc { top = cc + 1; }
                if top <= bottom {
                    let p = &mut self.f.planes[self.f.floorplane];
                    p.top[x + 1] = top as u8;
                    p.bottom[x + 1] = bottom as u8;
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0;
            let mut iscale = 0u32;
            if sv.segtextured {
                let angle = fine(sv.rw_centerangle.wrapping_add(self.v.xtoviewangle[x]));
                texturecolumn = sv.rw_offset.wrapping_sub(fixed_mul(finetangent(angle as i64), sv.rw_distance)) >> FRACBITS;
                cmap = self.wall_cmap(sv.walllights, sv.rw_scale);
                iscale = 0xffff_ffffu32 / (sv.rw_scale as u32).max(1);
            }
            if sv.midtexture != 0 {
                let src = self.tex_column(sv.midtexture, texturecolumn);
                self.draw_column(sv.rw_x, yl, yh, src, iscale as i32, sv.rw_midtexturemid, cmap);
                self.f.ceilingclip[x] = h as i16;
                self.f.floorclip[x] = -1;
            } else {
                if sv.toptexture != 0 {
                    let mut mid = sv.pixhigh >> 12;
                    sv.pixhigh = sv.pixhigh.wrapping_add(sv.pixhighstep);
                    if mid >= fc { mid = fc - 1; }
                    if mid >= yl {
                        let src = self.tex_column(sv.toptexture, texturecolumn);
                        self.draw_column(sv.rw_x, yl, mid, src, iscale as i32, sv.rw_toptexturemid, cmap);
                        self.f.ceilingclip[x] = mid as i16;
                    } else { self.f.ceilingclip[x] = (yl - 1) as i16; }
                } else if sv.markceiling { self.f.ceilingclip[x] = (yl - 1) as i16; }
                if sv.bottomtexture != 0 {
                    let mut mid = (sv.pixlow.wrapping_add(4095)) >> 12;
                    sv.pixlow = sv.pixlow.wrapping_add(sv.pixlowstep);
                    let cc2 = self.f.ceilingclip[x] as i32;
                    if mid <= cc2 { mid = cc2 + 1; }
                    if mid <= yh {
                        let src = self.tex_column(sv.bottomtexture, texturecolumn);
                        self.draw_column(sv.rw_x, mid, yh, src, iscale as i32, sv.rw_bottomtexturemid, cmap);
                        self.f.floorclip[x] = mid as i16;
                    } else { self.f.floorclip[x] = (yh + 1) as i16; }
                } else if sv.markfloor { self.f.floorclip[x] = (yh + 1) as i16; }
                if sv.maskedtexture {
                    self.f.openings[sv.masked_base + (sv.rw_x - sv.ds_x1) as usize] = texturecolumn as i16;
                }
            }
            sv.rw_scale = sv.rw_scale.wrapping_add(sv.rw_scalestep);
            sv.topfrac = sv.topfrac.wrapping_add(sv.topstep);
            sv.bottomfrac = sv.bottomfrac.wrapping_add(sv.bottomstep);
            sv.rw_x += 1;
        }
        self.sv = sv;
    }

    // ---------------- Column and span drawing

    /// Wall / sky / masked column: rows yl..=yh, texture byte (frac>>16)&127 from arena position `src`.
    fn draw_column(&mut self, x: i32, yl: i32, yh: i32, src: usize, iscale: i32, texturemid: Fixed, cmap: usize) {
        let count = yh - yl;
        if count < 0 { return; }
        if yl < 0 || yh >= SCREENHEIGHT as i32 || x < 0 || x >= self.v.viewwidth {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let cm = &self.d.colormaps[cmap..cmap + 256];
        let col = &self.d.arena[src..src + 128];
        let mut frac = texturemid.wrapping_add((yl - self.v.centery).wrapping_mul(iscale));
        let sx = (self.v.viewwindowx + (x << self.v.detailshift)) as usize;
        let mut y = (self.v.viewwindowy + yl) as usize;
        let yend = ((self.v.viewwindowy + yh) as usize).min(SCREENHEIGHT - 1);
        let scr = &mut *self.scr;
        if self.v.detailshift == 0 {
            while y <= yend {
                scr[y * 320 + sx] = cm[col[((frac >> 16) & 127) as usize] as usize];
                frac = frac.wrapping_add(iscale);
                y += 1;
            }
        } else {
            while y <= yend {
                let c = cm[col[((frac >> 16) & 127) as usize] as usize];
                scr[y * 320 + sx] = c;
                scr[y * 320 + sx + 1] = c;
                frac = frac.wrapping_add(iscale);
                y += 1;
            }
        }
    }

    /// Translated column (player colors): no remainder by 128; pixel index relative to `src` may be anything.
    fn draw_translated_column(&mut self, x: i32, yl: i32, yh: i32, src: usize, iscale: i32, texturemid: Fixed, cmap: usize, tr: usize) {
        let count = yh - yl;
        if count < 0 { return; }
        if yl < 0 || yh >= SCREENHEIGHT as i32 || x < 0 || x >= self.v.viewwidth {
            crate::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let cm = &self.d.colormaps[cmap..cmap + 256];
        let trt = &self.d.translations[tr * 256..tr * 256 + 256];
        let mut frac = texturemid.wrapping_add((yl - self.v.centery).wrapping_mul(iscale));
        let sx = (self.v.viewwindowx + (x << self.v.detailshift)) as usize;
        let mut y = (self.v.viewwindowy + yl) as usize;
        let yend = ((self.v.viewwindowy + yh) as usize).min(SCREENHEIGHT - 1);
        let arena = &self.d.arena;
        let scr = &mut *self.scr;
        while y <= yend {
            let idx = src as i64 + (frac >> 16) as i64;
            let b = if idx >= 0 && (idx as usize) < arena.len() { arena[idx as usize] } else { 0 };
            let c = cm[trt[b as usize] as usize];
            scr[y * 320 + sx] = c;
            if self.v.detailshift != 0 { scr[y * 320 + sx + 1] = c; }
            frac = frac.wrapping_add(iscale);
            y += 1;
        }
    }

    /// Shadow column (09 §12.1).
    fn draw_fuzz_column(&mut self, x: i32, mut yl: i32, mut yh: i32) {
        let h = self.v.viewheight;
        if yl == 0 { yl = 1; }
        if yh == h - 1 { yh = h - 2; }
        let count = yh - yl;
        if count < 0 { return; }
        if yl < 0 || yh >= SCREENHEIGHT as i32 || x < 0 || x >= self.v.viewwidth {
            crate::fatal(&format!("R_DrawFuzzColumn: {} to {} at {}", yl, yh, x));
        }
        let cm = &self.d.colormaps[6 * 256..7 * 256];
        let sx = (self.v.viewwindowx + (x << self.v.detailshift)) as usize;
        let ncols = 1usize << self.v.detailshift;
        let mut y = (self.v.viewwindowy + yl) as usize;
        let yend = ((self.v.viewwindowy + yh) as usize).min(SCREENHEIGHT - 2);
        let scr = &mut *self.scr;
        while y <= yend {
            let off = FUZZ[*self.fuzzpos] as isize;
            for c in 0..ncols {
                let p = y * 320 + sx + c;
                let q = (p as isize + off * 320) as usize;
                scr[p] = cm[scr[q] as usize];
            }
            *self.fuzzpos += 1;
            if *self.fuzzpos == FUZZ.len() { *self.fuzzpos = 0; }
            y += 1;
        }
    }

    // ---------------- Floors and ceilings (09 §6.2, §6.3)

    fn draw_planes(&mut self) {
        let sky = self.d.skyflatnum;
        for pi in 0..self.f.numplanes {
            let (minx, maxx, picnum, height, lightlevel) = {
                let p = &self.f.planes[pi];
                (p.minx, p.maxx, p.picnum, p.height, p.lightlevel)
            };
            if minx > maxx { continue; }
            if picnum == sky {
                let iscale = self.v.pspriteiscale >> self.v.detailshift;
                let skytex = self.inp.skytexture;
                if skytex < 0 || skytex as usize >= self.d.textures.len() { continue; }
                for x in minx..=maxx {
                    let (t, b) = { let p = &self.f.planes[pi]; (p.top[(x + 1) as usize] as i32, p.bottom[(x + 1) as usize] as i32) };
                    if t <= b {
                        let angle = self.f.viewangle.wrapping_add(self.v.xtoviewangle[x as usize]) >> 22;
                        let src = self.tex_column(skytex, angle as i32);
                        self.draw_column(x, t, b, src, iscale, 100 * FRACUNIT, 0);
                    }
                }
                continue;
            }
            let ft = self.inp.flattranslation;
            let tp = if ft.is_empty() || picnum < 0 || picnum as usize >= ft.len() { picnum } else { ft[picnum as usize] };
            let lump = self.d.firstflat as i64 + tp as i64;
            if lump < 0 || lump as usize >= self.d.num_lumps() { crate::fatal(&format!("W_CacheLumpNum: {} >= numlumps", lump)); }
            let flat: Vec<u8> = self.d.flat_bytes(lump as usize).into_owned();
            let planeheight = height.wrapping_sub(self.f.viewz).wrapping_abs();
            let light = ((lightlevel >> 4) + self.f.extralight).clamp(0, 15) as usize;
            {
                let p = &mut self.f.planes[pi];
                p.top[(maxx + 2) as usize] = 0xff;
                p.top[minx as usize] = 0xff;
            }
            let stop = maxx + 1;
            for x in minx..=stop {
                let (t1, b1, t2, b2) = {
                    let p = &self.f.planes[pi];
                    (p.top[x as usize] as i32, p.bottom[x as usize] as i32, p.top[(x + 1) as usize] as i32, p.bottom[(x + 1) as usize] as i32)
                };
                self.make_spans(x, t1, b1, t2, b2, planeheight, light, &flat);
            }
        }
    }

    fn make_spans(&mut self, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, ph: Fixed, light: usize, flat: &[u8]) {
        while t1 < t2 && t1 <= b1 { let s = self.f.spanstart[t1 as usize]; self.map_plane(t1, s, x - 1, ph, light, flat); t1 += 1; }
        while b1 > b2 && b1 >= t1 { let s = self.f.spanstart[b1 as usize]; self.map_plane(b1, s, x - 1, ph, light, flat); b1 -= 1; }
        while t2 < t1 && t2 <= b2 { self.f.spanstart[t2 as usize] = x; t2 += 1; }
        while b2 > b1 && b2 >= t2 { self.f.spanstart[b2 as usize] = x; b2 -= 1; }
    }

    fn map_plane(&mut self, y: i32, x1: i32, x2: i32, ph: Fixed, light: usize, flat: &[u8]) {
        if x2 < x1 || x1 < 0 || x2 >= self.v.viewwidth || y < 0 || y >= self.v.viewheight {
            return;
        }
        let distance = fixed_mul(ph, self.v.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.f.basexscale);
        let ystep = fixed_mul(distance, self.f.baseyscale);
        let length = fixed_mul(distance, self.v.distscale[x1 as usize]);
        let angle = fine(self.f.viewangle.wrapping_add(self.v.xtoviewangle[x1 as usize]));
        let xfrac = self.f.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.f.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cmap = match self.f.fixedcm {
            Some(c) => c,
            None => {
                let mut index = (distance as u32 >> 20) as usize;
                if index >= 128 { index = 127; }
                self.v.zlight[light][index] as usize * 256
            }
        };
        let cm = &self.d.colormaps[cmap..cmap + 256];
        let pack = |a: Fixed, b: Fixed| -> u32 { (((a >> 6) as u32 & 0xffff) << 16) | ((b >> 6) as u32 & 0xffff) };
        let mut pos = pack(xfrac, yfrac);
        let step = pack(xstep, ystep);
        let row = (self.v.viewwindowy + y) as usize * 320;
        let scr = &mut *self.scr;
        for x in x1..=x2 {
            let spot = (((pos >> 4) & 0x0fc0) | (pos >> 26)) as usize;
            let c = cm[flat[spot] as usize];
            let sx = row + (self.v.viewwindowx + (x << self.v.detailshift)) as usize;
            scr[sx] = c;
            if self.v.detailshift != 0 { scr[sx + 1] = c; }
            pos = pos.wrapping_add(step);
        }
    }

    // ---------------- Objects (09 §8, §9)

    fn add_sprites(&mut self, sec: usize) {
        if self.f.sector_valid[sec] == self.f.validcount { return; }
        self.f.sector_valid[sec] = self.f.validcount;
        let s = &self.inp.map.sectors[sec];
        let lightnum = ((s.lightlevel as i32) >> 4) + self.f.extralight;
        self.f.spritelights = lightnum.clamp(0, 15) as usize;
        let mut t = s.thinglist;
        let mut guard = 0;
        while let Some(id) = t {
            let mo = &self.inp.mobjs[id as usize];
            if !mo.removed { self.project_sprite(id as usize); }
            t = mo.snext;
            guard += 1;
            if guard > 100000 { break; }
        }
    }

    fn sprite_frame(&self, sprite: i32, frame: i32) -> &'a data::SpriteFrame {
        let d: &'a Data = self.d;
        if sprite < 0 || sprite as usize >= d.sprites.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite number {}", sprite));
        }
        let def = &d.sprites[sprite as usize];
        let fr = frame & FF_FRAMEMASK;
        if fr as usize >= def.frames.len() {
            crate::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, fr));
        }
        &def.frames[fr as usize]
    }

    fn project_sprite(&mut self, id: usize) {
        let thing = &self.inp.mobjs[id];
        let f = &*self.f;
        let tr_x = thing.x.wrapping_sub(f.viewx);
        let tr_y = thing.y.wrapping_sub(f.viewy);
        let gxt = fixed_mul(tr_x, f.viewcos);
        let gyt = fixed_mul(tr_y, f.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < MINZ { return; }
        let xscale = fixed_div(self.v.projection, tz);
        let gxt = fixed_mul(tr_x, f.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, f.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) { return; }
        let fr = self.sprite_frame(thing.sprite, thing.frame);
        let (lump, flip) = if fr.rotate {
            let ang = self.point_to_angle(thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (fr.lump[rot], fr.flip[rot])
        } else { (fr.lump[0], fr.flip[0]) };
        let (pw, pleft, ptop) = self.d.patch_dims(lump);
        let (pw, pleft, ptop) = (pw << FRACBITS, pleft << FRACBITS, ptop << FRACBITS);
        tx = tx.wrapping_sub(pleft);
        let x1 = (self.v.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > self.v.viewwidth { return; }
        tx = tx.wrapping_add(pw);
        let x2 = ((self.v.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 { return; }
        if self.f.numvis >= MAXVISSPRITES { return; }
        self.f.numvis += 1;
        let gzt = thing.z.wrapping_add(ptop);
        let iscale = fixed_div(FRACUNIT, xscale);
        let mut vis = VisSprite {
            x1: x1.max(0), x2: if x2 >= self.v.viewwidth { self.v.viewwidth - 1 } else { x2 },
            gx: thing.x, gy: thing.y, gz: thing.z, gzt, startfrac: 0, scale: xscale.wrapping_shl(self.v.detailshift as u32),
            xiscale: iscale, texturemid: gzt.wrapping_sub(self.f.viewz), patch: lump, colormap: Cm::Table(0), mobjflags: thing.flags,
        };
        if flip { vis.startfrac = pw - 1; vis.xiscale = iscale.wrapping_neg(); }
        if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
        vis.colormap = if thing.flags & MF_SHADOWED != 0 { Cm::Fuzz }
            else if let Some(c) = self.f.fixedcm { Cm::Table(c) }
            else if thing.frame & FF_FULLBRIGHT != 0 { Cm::Table(0) }
            else {
                let mut index = xscale >> (12 - self.v.detailshift);
                if index >= 48 { index = 47; }
                if index < 0 { index = 0; }
                Cm::Table(self.v.scalelight[self.f.spritelights][index as usize] as usize * 256)
            };
        self.f.vissprites.push(vis);
    }

    fn draw_masked(&mut self) {
        let mut order: Vec<usize> = (0..self.f.vissprites.len()).collect();
        let vs = &self.f.vissprites;
        order.sort_by_key(|&i| vs[i].scale); // stable: equal scales keep the order of looking
        let mut clipbot = vec![0i32; self.v.viewwidth as usize];
        let mut cliptop = vec![0i32; self.v.viewwidth as usize];
        for &i in &order {
            let spr = self.f.vissprites[i];
            self.draw_sprite(&spr, &mut clipbot, &mut cliptop);
        }
        for di in (0..self.f.drawsegs.len()).rev() {
            let ds = self.f.drawsegs[di];
            if ds.masked.is_some() { self.render_masked_seg_range(di, ds.x1, ds.x2); }
        }
    }

    fn clip_value(&self, c: Clip, ds_x1: i32, x: i32) -> i32 {
        match c {
            Clip::None => -2,
            Clip::ScreenH => self.v.viewheight,
            Clip::NegOne => -1,
            Clip::At(b) => self.f.openings[b + (x - ds_x1) as usize] as i32,
        }
    }

    fn draw_sprite(&mut self, spr: &VisSprite, clipbot: &mut [i32], cliptop: &mut [i32]) {
        for x in spr.x1..=spr.x2 { clipbot[x as usize] = -2; cliptop[x as usize] = -2; }
        let map = self.inp.map;
        for di in (0..self.f.drawsegs.len()).rev() {
            let ds = self.f.drawsegs[di];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.masked.is_none()) { continue; }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            let behind = scale < spr.scale || (lowscale < spr.scale && {
                let seg = &map.segs[ds.curline];
                let v1 = map.vertexes[seg.v1];
                let v2 = map.vertexes[seg.v2];
                point_on_side(spr.gx, spr.gy, v1.x, v1.y, v2.x.wrapping_sub(v1.x), v2.y.wrapping_sub(v1.y)) == 0
            });
            if behind {
                if ds.masked.is_some() { self.render_masked_seg_range(di, r1, r2); }
                continue;
            }
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight { sil &= !SIL_BOTTOM; }
            if spr.gzt <= ds.tsilheight { sil &= !SIL_TOP; }
            for x in r1..=r2 {
                let xi = x as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[xi] == -2 { clipbot[xi] = self.clip_value(ds.sprbottomclip, ds.x1, x); }
                if sil & SIL_TOP != 0 && cliptop[xi] == -2 { cliptop[xi] = self.clip_value(ds.sprtopclip, ds.x1, x); }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xi = x as usize;
            if clipbot[xi] == -2 { clipbot[xi] = self.v.viewheight; }
            if cliptop[xi] == -2 { cliptop[xi] = -1; }
        }
        self.draw_vis_sprite(spr, clipbot, cliptop);
    }

    fn draw_vis_sprite(&mut self, vis: &VisSprite, clipbot: &[i32], cliptop: &[i32]) {
        let pos = self.d.lump_pos[vis.patch];
        if pos == usize::MAX { return; }
        let (pwidth, _, _) = self.d.patch_dims(vis.patch);
        let limit = pos + self.d.lump_size[vis.patch] + data::PAD - 260;
        let mode = match vis.colormap {
            Cm::Fuzz => Mode::Fuzz,
            Cm::Table(c) => {
                let color = ((vis.mobjflags & MF_COLOR) >> 26) & 3;
                if color != 0 { Mode::Trans(c, color as usize - 1) } else { Mode::Normal(c) }
            }
        };
        let iscale = vis.xiscale.wrapping_abs() >> self.v.detailshift;
        let spryscale = vis.scale;
        let sprtopscreen = self.v.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= pwidth {
                crate::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let co = self.d.rd32(pos, 8 + 4 * texturecolumn as usize);
            let colpos = (pos as i64 + co as i64).max(0) as usize;
            self.draw_masked_column(x, colpos, limit, sprtopscreen, spryscale, vis.texturemid, iscale, clipbot[x as usize], cliptop[x as usize], mode);
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    /// Strips of one column (09 §8.3). `colpos` = arena position of the first strip head.
    fn draw_masked_column(&mut self, x: i32, colpos: usize, limit: usize, sprtopscreen: Fixed, spryscale: Fixed, texturemid: Fixed,
        iscale: i32, floorclip: i32, ceilclip: i32, mode: Mode) {
        let mut p = colpos;
        let mut guard = 0;
        loop {
            if p >= limit || guard > 1000 { break; }
            guard += 1;
            let td = self.d.arena[p];
            if td == 0xff { break; }
            let len = self.d.arena[p + 1] as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(td as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(len));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= floorclip { yh = floorclip - 1; }
            if yl <= ceilclip { yl = ceilclip + 1; }
            if yl <= yh {
                let mid = texturemid.wrapping_sub((td as i32) << FRACBITS);
                match mode {
                    Mode::Normal(c) => self.draw_column(x, yl, yh, p + 3, iscale, mid, c),
                    Mode::Trans(c, t) => self.draw_translated_column(x, yl, yh, p + 3, iscale, mid, c, t),
                    Mode::Fuzz => self.draw_fuzz_column(x, yl, yh),
                }
            }
            p += len as usize + 4;
        }
    }

    fn render_masked_seg_range(&mut self, di: usize, x1: i32, x2: i32) {
        let ds = self.f.drawsegs[di];
        let Some(mbase) = ds.masked else { return };
        let map = self.inp.map;
        let seg = &map.segs[ds.curline];
        let front = &map.sectors[seg.frontsector];
        let Some(bs) = seg.backsector else { return };
        let back = &map.sectors[bs];
        let side = &map.sides[seg.sidedef];
        let texnum = self.tex_translate(side.midtexture);
        if texnum <= 0 || texnum as usize >= self.d.textures.len() { return; }
        let v1 = map.vertexes[seg.v1];
        let v2 = map.vertexes[seg.v2];
        let mut lightnum = ((front.lightlevel as i32) >> 4) + self.f.extralight;
        if v1.y == v2.y { lightnum -= 1; } else if v1.x == v2.x { lightnum += 1; }
        let lightrow = lightnum.clamp(0, 15) as usize;
        let scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(scalestep));
        let viewz = self.f.viewz;
        let mut texturemid = if map.lines[seg.linedef].flags & crate::game::level::ML_DONTPEGBOTTOM != 0 {
            front.floorheight.max(back.floorheight).wrapping_add(self.tex_height(texnum)).wrapping_sub(viewz)
        } else {
            front.ceilingheight.min(back.ceilingheight).wrapping_sub(viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let tex = &self.d.textures[texnum as usize];
        for x in x1..=x2 {
            let mi = mbase + (x - ds.x1) as usize;
            let mc = self.f.openings[mi];
            if mc != i16::MAX {
                let cmap = self.wall_cmap(lightrow, spryscale);
                let sprtopscreen = self.v.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                let c = (mc as i32 & tex.widthmask) as usize;
                let lim = tex.mlimit[c];
                if lim != 0 {
                    let colpos = tex.cols[c] - 3;
                    let fc = self.clip_value(ds.sprbottomclip, ds.x1, x);
                    let cc = self.clip_value(ds.sprtopclip, ds.x1, x);
                    self.draw_masked_column(x, colpos, lim, sprtopscreen, spryscale, texturemid, iscale, fc, cc, Mode::Normal(cmap));
                }
                self.f.openings[mi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(scalestep);
        }
    }

    // ---------------- Weapon (09 §11)

    fn draw_player_sprites(&mut self) {
        let player = self.inp.player;
        let Some(moid) = player.mo else { return };
        let mo = &self.inp.mobjs[moid as usize];
        let map = self.inp.map;
        let sec = if mo.subsector < map.subsectors.len() { map.subsectors[mo.subsector].sector } else { map.sector_at(mo.x, mo.y) };
        let lightnum = ((map.sectors[sec].lightlevel as i32) >> 4) + self.f.extralight;
        let lightrow = lightnum.clamp(0, 15) as usize;
        let w = self.v.viewwidth as usize;
        let clipbot = vec![self.v.viewheight; w];
        let cliptop = vec![-1i32; w];
        for i in 0..2 {
            let psp = player.psprites[i];
            let Some(st) = psp.state else { continue };
            if st <= 0 || st as usize >= self.inp.states.len() { continue; }
            let state = &self.inp.states[st as usize];
            let fr = self.sprite_frame(state.sprite, state.frame);
            let (lump, flip) = (fr.lump[0], fr.flip[0]);
            let (pw, pleft, ptop) = self.d.patch_dims(lump);
            let (pw, pleft, ptop) = (pw << FRACBITS, pleft << FRACBITS, ptop << FRACBITS);
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(pleft);
            let x1 = (self.v.centerxfrac.wrapping_add(fixed_mul(tx, self.v.pspritescale))) >> FRACBITS;
            if x1 > self.v.viewwidth { continue; }
            tx = tx.wrapping_add(pw);
            let x2 = ((self.v.centerxfrac.wrapping_add(fixed_mul(tx, self.v.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 { continue; }
            let mut vis = VisSprite {
                x1: x1.max(0), x2: if x2 >= self.v.viewwidth { self.v.viewwidth - 1 } else { x2 },
                gx: 0, gy: 0, gz: 0, gzt: 0, startfrac: 0,
                scale: self.v.pspritescale.wrapping_shl(self.v.detailshift as u32), xiscale: self.v.pspriteiscale,
                texturemid: (100 << FRACBITS) + FRACUNIT / 2 - psp.sy.wrapping_sub(ptop),
                patch: lump, colormap: Cm::Table(0), mobjflags: 0,
            };
            if flip { vis.xiscale = self.v.pspriteiscale.wrapping_neg(); vis.startfrac = pw - 1; }
            if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
            let inv = player.powers[crate::game::types::PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 { Cm::Fuzz }
                else if let Some(c) = self.f.fixedcm { Cm::Table(c) }
                else if state.frame & FF_FULLBRIGHT != 0 { Cm::Table(0) }
                else { Cm::Table(self.v.scalelight[lightrow][47] as usize * 256) };
            self.draw_vis_sprite(&vis, &clipbot, &cliptop);
        }
    }
}

#[derive(Clone, Copy)]
enum Mode { Normal(usize), Trans(usize, usize), Fuzz }

const SIL_BOTH: u8 = 3;

// ----------------------------------------------------------------------
// Screen melt (09 §14.2, 10 §7)

pub struct Melt {
    old: Vec<u8>,
    new: Vec<u8>,
    y: Vec<i32>,
    started: bool,
}

impl Melt {
    pub fn new() -> Melt { Melt { old: Vec::new(), new: Vec::new(), y: Vec::new(), started: false } }

    /// Begin a melt from the old picture to the new one (both 320*200), making the 320 display draws.
    pub fn start(&mut self, from_screen: &[u8], to_screen: &[u8], rng: &mut crate::random::Random) {
        self.old = from_screen.to_vec();
        self.new = to_screen.to_vec();
        self.y = vec![0; 320];
        self.y[0] = -(rng.m() % 16);
        for i in 1..320 {
            let r = (rng.m() % 3) - 1;
            self.y[i] = self.y[i - 1] + r;
            if self.y[i] > 0 { self.y[i] = 0; } else if self.y[i] == -16 { self.y[i] = -15; }
        }
        self.started = false;
    }

    /// Make `tics` steps (at least one) on `screen`. The first call first puts the old picture back on the screen.
    /// Returns true when the melt is over (no band changed in any of the steps).
    pub fn step(&mut self, tics: i32, screen: &mut [u8]) -> bool {
        if !self.started {
            screen[..320 * 200].copy_from_slice(&self.old[..320 * 200]);
            self.started = true;
        }
        let mut done = true;
        for _ in 0..tics.max(1) {
            for i in 0..160usize {
                if self.y[i] < 0 {
                    self.y[i] += 1;
                    done = false;
                } else if self.y[i] < 200 {
                    let mut dy = if self.y[i] < 16 { self.y[i] + 1 } else { 8 };
                    if self.y[i] + dy >= 200 { dy = 200 - self.y[i]; }
                    let y0 = self.y[i] as usize;
                    for r in y0..y0 + dy as usize {
                        let p = r * 320 + 2 * i;
                        screen[p] = self.new[p];
                        screen[p + 1] = self.new[p + 1];
                    }
                    self.y[i] += dy;
                    let f = self.y[i] as usize;
                    for r in f..200 {
                        let p = r * 320 + 2 * i;
                        let q = (r - f) * 320 + 2 * i;
                        screen[p] = self.old[q];
                        screen[p + 1] = self.old[q + 1];
                    }
                    done = false;
                }
            }
        }
        done
    }
}

