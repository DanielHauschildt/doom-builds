// r_main.c / r_bsp.c / r_segs.c / r_plane.c / r_things.c / r_draw.c / r_sky.c
use crate::defs::*;
use crate::game::*;
use crate::maputl::point_on_node_side;
use crate::tables::*;

const FINEANGLES: usize = 8192;
const FIELDOFVIEW: usize = 2048;
const LIGHTLEVELS: usize = 16;
const LIGHTSEGSHIFT: i32 = 4;
const MAXLIGHTSCALE: usize = 48;
const LIGHTSCALESHIFT: i32 = 12;
const MAXLIGHTZ: usize = 128;
const LIGHTZSHIFT: i32 = 20;
const NUMCOLORMAPS: i32 = 32;
const DISTMAP: i32 = 2;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const MINZ: Fixed = FRACUNIT * 4;
const MAXDRAWSEGS: usize = 256;
const MAXVISPLANES: usize = 128;
const MAXVISSPRITES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MAXSHORT: i16 = 0x7fff;
const FUZZOFF: isize = SCREENWIDTH as isize;
static FUZZOFFSET: [isize; 50] = [
    FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF,
    FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF,
    FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF,
    FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF, FUZZOFF, -FUZZOFF, FUZZOFF,
];
static CHECKCOORD: [[usize; 4]; 12] = [
    [3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0, 0, 0, 0], [2, 0, 2, 1], [0, 0, 0, 0],
    [3, 1, 3, 0], [0, 0, 0, 0], [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0], [0, 0, 0, 0],
];

#[derive(Clone, Copy, Default)]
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
    sprtopclip: Option<isize>,
    sprbottomclip: Option<isize>,
    maskedtexturecol: Option<isize>,
}

#[derive(Clone)]
struct VisPlane {
    height: Fixed,
    picnum: usize,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    top: [u8; SCREENWIDTH + 2],
    bottom: [u8; SCREENWIDTH + 2],
}

impl VisPlane {
    fn new() -> Self {
        VisPlane { height: 0, picnum: 0, lightlevel: 0, minx: 0, maxx: 0, top: [0xff; SCREENWIDTH + 2], bottom: [0; SCREENWIDTH + 2] }
    }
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
    colormap: Option<usize>, // offset into colormaps; None = fuzz
    mobjflags: u32,
}

pub struct RenderState {
    pub skyflatnum: usize,
    pub skytexture: usize,
    pub wipegamestate: Option<GameState>,
    pub screenblocks: i32,
    pub setblocks: i32,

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
    zlight: Vec<[usize; MAXLIGHTZ]>,
    scalelight: Vec<[usize; MAXLIGHTSCALE]>,
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    translation: Vec<u8>,

    // per frame
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: Option<usize>,
    solidsegs: Vec<(i32, i32)>,
    drawsegs: Vec<DrawSeg>,
    visplanes: Vec<VisPlane>,
    openings: Vec<i16>,
    lastopening: isize,
    floorclip: [i16; SCREENWIDTH],
    ceilingclip: [i16; SCREENWIDTH],
    vissprites: Vec<VisSprite>,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    frontsector: usize,
    backsector: Option<usize>,
    curline: usize,
    rw_angle1: Angle,
    spanstart: [i32; SCREENHEIGHT],
    cachedheight: [Fixed; SCREENHEIGHT],
    cacheddistance: [Fixed; SCREENHEIGHT],
    cachedxstep: [Fixed; SCREENHEIGHT],
    cachedystep: [Fixed; SCREENHEIGHT],
    basexscale: Fixed,
    baseyscale: Fixed,
    planeheight: Fixed,
    planezlight: usize,
    fuzzpos: usize,
    // scratch for sprites
    spritelights: usize,
    sprites_light: [usize; MAXLIGHTSCALE],
    walllights: [usize; MAXLIGHTSCALE],
}

impl Default for RenderState {
    fn default() -> Self {
        RenderState {
            skyflatnum: 0, skytexture: 0, wipegamestate: Some(GameState::DemoScreen), screenblocks: 10, setblocks: 10,
            viewwidth: 320, viewheight: 168, viewwindowx: 0, viewwindowy: 0, centerx: 160, centery: 84,
            centerxfrac: 160 << 16, centeryfrac: 84 << 16, projection: 160 << 16,
            viewangletox: vec![0; FINEANGLES / 2], xtoviewangle: vec![0; SCREENWIDTH + 1], clipangle: 0,
            zlight: vec![[0; MAXLIGHTZ]; LIGHTLEVELS], scalelight: vec![[0; MAXLIGHTSCALE]; LIGHTLEVELS],
            yslope: vec![0; SCREENHEIGHT], distscale: vec![0; SCREENWIDTH], pspritescale: FRACUNIT, pspriteiscale: FRACUNIT,
            translation: vec![0; 3 * 256],
            viewx: 0, viewy: 0, viewz: 0, viewangle: 0, viewsin: 0, viewcos: 0, extralight: 0, fixedcolormap: None,
            solidsegs: Vec::with_capacity(64), drawsegs: Vec::with_capacity(MAXDRAWSEGS), visplanes: Vec::with_capacity(MAXVISPLANES),
            openings: vec![0; MAXOPENINGS + 2 * SCREENWIDTH], lastopening: 0, floorclip: [0; SCREENWIDTH], ceilingclip: [0; SCREENWIDTH],
            vissprites: Vec::with_capacity(MAXVISSPRITES), floorplane: None, ceilingplane: None, frontsector: 0, backsector: None,
            curline: 0, rw_angle1: 0, spanstart: [0; SCREENHEIGHT], cachedheight: [0; SCREENHEIGHT], cacheddistance: [0; SCREENHEIGHT],
            cachedxstep: [0; SCREENHEIGHT], cachedystep: [0; SCREENHEIGHT], basexscale: 0, baseyscale: 0, planeheight: 0, planezlight: 0,
            fuzzpos: 0, spritelights: 0, sprites_light: [0; MAXLIGHTSCALE], walllights: [0; MAXLIGHTSCALE],
        }
    }
}

const SCREENHEIGHTARRAY: isize = 0;
const NEGONEARRAY: isize = SCREENWIDTH as isize;

/// the column/span drawer state
struct Col<'a> {
    screen: &'a mut [u8],
    colormaps: &'a [u8],
    wx: i32,
    wy: i32,
}

impl<'a> Col<'a> {
    #[inline]
    fn draw_column(&mut self, x: i32, yl: i32, yh: i32, cmap: usize, src: &[u8], texturemid: Fixed, iscale: Fixed, centery: i32) {
        if yh < yl { return; }
        let mut frac = texturemid.wrapping_add((yl - centery).wrapping_mul(iscale));
        let cm = &self.colormaps[cmap..cmap + 256];
        let mut dest = ((yl + self.wy) as usize) * SCREENWIDTH + (x + self.wx) as usize;
        for _ in yl..=yh {
            let idx = ((frac >> FRACBITS) & 127) as usize;
            let c = if idx < src.len() { src[idx] } else { 0 };
            self.screen[dest] = cm[c as usize];
            dest += SCREENWIDTH;
            frac = frac.wrapping_add(iscale);
        }
    }
    /// masked post column: only srcs within the post are valid
    #[inline]
    fn draw_post(&mut self, x: i32, yl: i32, yh: i32, cmap: usize, src: &[u8], texturemid: Fixed, iscale: Fixed, centery: i32, trans: Option<&[u8]>) {
        if yh < yl { return; }
        let mut frac = texturemid.wrapping_add((yl - centery).wrapping_mul(iscale));
        let cm = &self.colormaps[cmap..cmap + 256];
        let mut dest = ((yl + self.wy) as usize) * SCREENWIDTH + (x + self.wx) as usize;
        for _ in yl..=yh {
            let idx = ((frac >> FRACBITS) & 127) as usize;
            let mut c = if idx < src.len() { src[idx] } else { src.last().copied().unwrap_or(0) };
            if let Some(t) = trans { c = t[c as usize]; }
            self.screen[dest] = cm[c as usize];
            dest += SCREENWIDTH;
            frac = frac.wrapping_add(iscale);
        }
    }
    fn draw_fuzz(&mut self, x: i32, mut yl: i32, mut yh: i32, viewheight: i32, fuzzpos: &mut usize) {
        if yl == 0 { yl = 1; }
        if yh == viewheight - 1 { yh = viewheight - 2; }
        if yh < yl { return; }
        let cm = &self.colormaps[6 * 256..7 * 256];
        let mut dest = ((yl + self.wy) as isize) * SCREENWIDTH as isize + (x + self.wx) as isize;
        for _ in yl..=yh {
            let s = (dest + FUZZOFFSET[*fuzzpos]).clamp(0, (SCREENWIDTH * SCREENHEIGHT - 1) as isize) as usize;
            self.screen[dest as usize] = cm[self.screen[s] as usize];
            *fuzzpos += 1;
            if *fuzzpos == 50 { *fuzzpos = 0; }
            dest += SCREENWIDTH as isize;
        }
    }
}

impl Game {
    pub fn r_init(&mut self) {
        // translation tables
        let r = &mut self.r;
        for i in 0..256usize {
            for t in 0..3 {
                r.translation[t * 256 + i] = if (0x70..=0x7f).contains(&i) {
                    [0x60u8, 0x40, 0x20][t] + (i as u8 & 0xf)
                } else {
                    i as u8
                };
            }
        }
        // light tables (zlight)
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS as i32 - 1 - i as i32) * 2) * NUMCOLORMAPS / LIGHTLEVELS as i32;
            for j in 0..MAXLIGHTZ {
                let mut scale = fixed_div((SCREENWIDTH as i32 / 2) * FRACUNIT, ((j as i32) + 1) << LIGHTZSHIFT);
                scale >>= LIGHTSCALESHIFT;
                let level = (startmap - scale / DISTMAP).clamp(0, NUMCOLORMAPS - 1);
                r.zlight[i][j] = (level * 256) as usize;
            }
        }
        if let Some(v) = crate::args::parm_value("-screenblocks") {
            r.setblocks = v.parse::<i32>().unwrap_or(10).clamp(3, 11);
            r.screenblocks = r.setblocks;
        }
        self.r_execute_set_view_size();
    }

    pub fn r_execute_set_view_size(&mut self) {
        let r = &mut self.r;
        let setblocks = r.setblocks;
        let (sw, vh) = if setblocks == 11 { (SCREENWIDTH as i32, SCREENHEIGHT as i32) } else { (setblocks * 32, (setblocks * 168 / 10) & !7) };
        r.viewwidth = sw;
        r.viewheight = vh;
        r.viewwindowx = (SCREENWIDTH as i32 - sw) >> 1;
        r.viewwindowy = if sw == SCREENWIDTH as i32 { 0 } else { (SCREENHEIGHT as i32 - 32 - vh) >> 1 };
        r.centery = vh / 2;
        r.centerx = sw / 2;
        r.centerxfrac = r.centerx << FRACBITS;
        r.centeryfrac = r.centery << FRACBITS;
        r.projection = r.centerxfrac;
        // R_InitTextureMapping
        let focallength = fixed_div(r.centerxfrac, finetangent(FINEANGLES / 4 + FIELDOFVIEW / 2));
        for i in 0..FINEANGLES / 2 {
            let ft = finetangent(i);
            let t = if ft > FRACUNIT * 2 {
                -1
            } else if ft < -FRACUNIT * 2 {
                sw + 1
            } else {
                let t = fixed_mul(ft, focallength);
                let t = (r.centerxfrac - t + FRACUNIT - 1) >> FRACBITS;
                t.clamp(-1, sw + 1)
            };
            r.viewangletox[i] = t;
        }
        for x in 0..=sw {
            let mut i = 0;
            while r.viewangletox[i] > x { i += 1; }
            r.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..FINEANGLES / 2 {
            if r.viewangletox[i] == -1 { r.viewangletox[i] = 0; } else if r.viewangletox[i] == sw + 1 { r.viewangletox[i] = sw; }
        }
        r.clipangle = r.xtoviewangle[0];
        r.pspritescale = FRACUNIT * sw / SCREENWIDTH as i32;
        r.pspriteiscale = FRACUNIT * SCREENWIDTH as i32 / sw;
        for i in 0..SCREENWIDTH {
            r.openings[SCREENHEIGHTARRAY as usize + i] = vh as i16;
            r.openings[NEGONEARRAY as usize + i] = -1;
        }
        for i in 0..vh as usize {
            let dy = (((i as i32) - vh / 2) << FRACBITS) + FRACUNIT / 2;
            r.yslope[i] = fixed_div((sw / 2) * FRACUNIT, dy.abs());
        }
        for i in 0..sw as usize {
            let cosadj = finecosine((r.xtoviewangle[i] >> ANGLETOFINESHIFT) as usize).abs();
            r.distscale[i] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS as i32 - 1 - i as i32) * 2) * NUMCOLORMAPS / LIGHTLEVELS as i32;
            for j in 0..MAXLIGHTSCALE {
                let level = (startmap - (j as i32) * SCREENWIDTH as i32 / sw / DISTMAP).clamp(0, NUMCOLORMAPS - 1);
                r.scalelight[i][j] = (level * 256) as usize;
            }
        }
    }

    /// R_FillBackScreen + view border, for reduced view sizes
    pub fn r_draw_view_border(&mut self) {
        if self.r.viewwidth == SCREENWIDTH as i32 { return; }
        let name = if self.commercial() { "GRNROCK" } else { "FLOOR7_2" };
        let Some(l) = self.wad.check_num(name) else { return };
        let flat = self.wad.lump(l).to_vec();
        let (wx, wy, vw, vh) = (self.r.viewwindowx, self.r.viewwindowy, self.r.viewwidth, self.r.viewheight);
        for y in 0..(SCREENHEIGHT - 32) as i32 {
            for x in 0..SCREENWIDTH as i32 {
                if x >= wx && x < wx + vw && y >= wy && y < wy + vh { continue; }
                self.video.screen[y as usize * SCREENWIDTH + x as usize] = flat[(((y & 63) << 6) + (x & 63)) as usize];
            }
        }
        let mut x = 0;
        while x < vw {
            self.v_draw_patch(wx + x, wy - 8, "BRDR_T");
            self.v_draw_patch(wx + x, wy + vh, "BRDR_B");
            x += 8;
        }
        let mut y = 0;
        while y < vh {
            self.v_draw_patch(wx - 8, wy + y, "BRDR_L");
            self.v_draw_patch(wx + vw, wy + y, "BRDR_R");
            y += 8;
        }
        self.v_draw_patch(wx - 8, wy - 8, "BRDR_TL");
        self.v_draw_patch(wx + vw, wy - 8, "BRDR_TR");
        self.v_draw_patch(wx - 8, wy + vh, "BRDR_BL");
        self.v_draw_patch(wx + vw, wy + vh, "BRDR_BR");
    }

    pub fn r_view_is_full(&self) -> bool { self.r.setblocks == 11 }

    fn r_point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle2(self.r.viewx, self.r.viewy, x, y)
    }

    fn r_point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.r.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.r.viewy).wrapping_abs();
        if dy > dx { std::mem::swap(&mut dx, &mut dy); }
        let idx = if dx == 0 { 0 } else { ((fixed_div(dy, dx) >> 5) as usize).min(2048) };
        let angle = (tantoangle(idx).wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        fixed_div(dx, finesine(angle))
    }

    pub fn r_render_player_view(&mut self, pn: usize) {
        let Some(mo) = self.players[pn].mo else { return };
        // R_SetupFrame
        {
            let m = &self.mobjs[mo];
            let p = &self.players[pn];
            let r = &mut self.r;
            r.viewx = m.x;
            r.viewy = m.y;
            r.viewangle = m.angle;
            r.extralight = p.extralight;
            r.viewz = p.viewz;
            r.viewsin = finesine((r.viewangle >> ANGLETOFINESHIFT) as usize);
            r.viewcos = finecosine((r.viewangle >> ANGLETOFINESHIFT) as usize);
            r.fixedcolormap = if p.fixedcolormap != 0 { Some(p.fixedcolormap as usize * 256) } else { None };
        }
        self.validcount += 1;
        // clear
        let vw = self.r.viewwidth;
        let vh = self.r.viewheight;
        {
            let r = &mut self.r;
            r.solidsegs.clear();
            r.solidsegs.push((-0x7fffffff, -1));
            r.solidsegs.push((vw, 0x7fffffff));
            r.drawsegs.clear();
            r.visplanes.clear();
            r.vissprites.clear();
            for i in 0..vw as usize {
                r.floorclip[i] = vh as i16;
                r.ceilingclip[i] = -1;
            }
            r.lastopening = 2 * SCREENWIDTH as isize;
            r.cachedheight = [0; SCREENHEIGHT];
            let angle = (r.viewangle.wrapping_sub(ANG90) >> ANGLETOFINESHIFT) as usize;
            r.basexscale = fixed_div(finecosine(angle), r.centerxfrac);
            r.baseyscale = -fixed_div(finesine(angle), r.centerxfrac);
        }
        if self.lv.nodes.is_empty() {
            self.r_subsector(0);
        } else {
            self.r_render_bsp_node(self.lv.nodes.len() as i32 - 1);
        }
        self.r_draw_planes();
        self.r_draw_masked(pn);
    }

    fn r_render_bsp_node(&mut self, bspnum: i32) {
        // iterative-with-recursion version of R_RenderBSPNode
        if bspnum as u16 & NF_SUBSECTOR != 0 {
            if bspnum == -1 { self.r_subsector(0); } else { self.r_subsector((bspnum as u16 & !NF_SUBSECTOR) as usize); }
            return;
        }
        let node = self.lv.nodes[bspnum as usize];
        let side = point_on_node_side(self.r.viewx, self.r.viewy, &node);
        self.r_render_bsp_node(node.children[side] as i32);
        if self.r_check_bbox(&node.bbox[side ^ 1]) {
            self.r_render_bsp_node(node.children[side ^ 1] as i32);
        }
    }

    fn r_check_bbox(&self, bspcoord: &[Fixed; 4]) -> bool {
        let r = &self.r;
        let boxx = if r.viewx <= bspcoord[BOXLEFT] { 0 } else if r.viewx < bspcoord[BOXRIGHT] { 1 } else { 2 };
        let boxy = if r.viewy >= bspcoord[BOXTOP] { 0 } else if r.viewy > bspcoord[BOXBOTTOM] { 1 } else { 2 };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 { return true; }
        let cc = CHECKCOORD[boxpos];
        let (x1, y1, x2, y2) = (bspcoord[cc[0]], bspcoord[cc[1]], bspcoord[cc[2]], bspcoord[cc[3]]);
        let mut angle1 = self.r_point_to_angle(x1, y1).wrapping_sub(r.viewangle);
        let mut angle2 = self.r_point_to_angle(x2, y2).wrapping_sub(r.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return true; }
        let clip = r.clipangle;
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
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let sx1 = r.viewangletox[a1];
        let mut sx2 = r.viewangletox[a2];
        if sx1 == sx2 { return false; }
        sx2 -= 1;
        let mut s = 0;
        while r.solidsegs[s].1 < sx2 { s += 1; }
        if sx1 >= r.solidsegs[s].0 && sx2 <= r.solidsegs[s].1 { return false; }
        true
    }

    fn r_find_plane(&mut self, mut height: Fixed, picnum: usize, mut lightlevel: i32) -> Option<usize> {
        if picnum == self.r.skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        for (i, p) in self.r.visplanes.iter().enumerate() {
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return Some(i);
            }
        }
        if self.r.visplanes.len() >= MAXVISPLANES * 4 { return None; }
        let mut p = VisPlane::new();
        p.height = height;
        p.picnum = picnum;
        p.lightlevel = lightlevel;
        p.minx = SCREENWIDTH as i32;
        p.maxx = -1;
        self.r.visplanes.push(p);
        Some(self.r.visplanes.len() - 1)
    }

    fn r_check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.r.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != 0xff { break; }
            x += 1;
        }
        if x > intrh {
            let p = &mut self.r.visplanes[pl];
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let mut np = VisPlane::new();
        np.height = p.height;
        np.picnum = p.picnum;
        np.lightlevel = p.lightlevel;
        np.minx = start;
        np.maxx = stop;
        self.r.visplanes.push(np);
        self.r.visplanes.len() - 1
    }

    fn r_subsector(&mut self, num: usize) {
        let Some(sub) = self.lv.subsectors.get(num).copied() else { return };
        let fs = sub.sector;
        self.r.frontsector = fs;
        let sec = &self.lv.sectors[fs];
        let (fh, ch, fp, cp, ll) = (sec.floorheight, sec.ceilingheight, sec.floorpic, sec.ceilingpic, sec.lightlevel);
        self.r.floorplane = if fh < self.r.viewz { self.r_find_plane(fh, fp, ll) } else { None };
        self.r.ceilingplane = if ch > self.r.viewz || cp == self.r.skyflatnum { self.r_find_plane(ch, cp, ll) } else { None };
        self.r_add_sprites(fs);
        for i in 0..sub.numlines {
            self.r_add_line(sub.firstline + i);
        }
    }

    fn r_add_line(&mut self, segi: usize) {
        self.r.curline = segi;
        let seg = self.lv.segs[segi];
        let mut angle1 = self.r_point_to_angle(seg.v1.x, seg.v1.y);
        let mut angle2 = self.r_point_to_angle(seg.v2.x, seg.v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 { return; }
        self.r.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.r.viewangle);
        angle2 = angle2.wrapping_sub(self.r.viewangle);
        let clip = self.r.clipangle;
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
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let x1 = self.r.viewangletox[a1];
        let x2 = self.r.viewangletox[a2];
        if x1 == x2 { return; }
        self.r.backsector = seg.backsector;
        let front = &self.lv.sectors[self.r.frontsector];
        match seg.backsector {
            None => self.r_clip_solid_wall_segment(x1, x2 - 1),
            Some(bs) => {
                let back = &self.lv.sectors[bs];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    self.r_clip_solid_wall_segment(x1, x2 - 1);
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    self.r_clip_pass_wall_segment(x1, x2 - 1);
                } else if back.ceilingpic == front.ceilingpic && back.floorpic == front.floorpic && back.lightlevel == front.lightlevel
                    && self.lv.sides[seg.sidedef].midtexture == 0
                {
                } else {
                    self.r_clip_pass_wall_segment(x1, x2 - 1);
                }
            }
        }
    }

    fn r_clip_solid_wall_segment(&mut self, first: i32, last: i32) {
        let mut start = 0;
        while self.r.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.r.solidsegs[start].0 {
            if last < self.r.solidsegs[start].0 - 1 {
                self.r_store_wall_range(first, last);
                self.r.solidsegs.insert(start, (first, last));
                return;
            }
            let f = self.r.solidsegs[start].0;
            self.r_store_wall_range(first, f - 1);
            self.r.solidsegs[start].0 = first;
        }
        if last <= self.r.solidsegs[start].1 { return; }
        let mut next = start;
        loop {
            if last < self.r.solidsegs[next + 1].0 - 1 { break; }
            let (a, b) = (self.r.solidsegs[next].1 + 1, self.r.solidsegs[next + 1].0 - 1);
            self.r_store_wall_range(a, b);
            next += 1;
            if last <= self.r.solidsegs[next].1 {
                self.r.solidsegs[start].1 = self.r.solidsegs[next].1;
                // crunch
                if next != start { self.r.solidsegs.drain(start + 1..=next); }
                return;
            }
        }
        let a = self.r.solidsegs[next].1 + 1;
        self.r_store_wall_range(a, last);
        self.r.solidsegs[start].1 = last;
        if next != start { self.r.solidsegs.drain(start + 1..=next); }
    }

    fn r_clip_pass_wall_segment(&mut self, first: i32, last: i32) {
        let mut start = 0;
        while self.r.solidsegs[start].1 < first - 1 { start += 1; }
        if first < self.r.solidsegs[start].0 {
            if last < self.r.solidsegs[start].0 - 1 {
                self.r_store_wall_range(first, last);
                return;
            }
            let f = self.r.solidsegs[start].0;
            self.r_store_wall_range(first, f - 1);
        }
        if last <= self.r.solidsegs[start].1 { return; }
        while last >= self.r.solidsegs[start + 1].0 - 1 {
            let (a, b) = (self.r.solidsegs[start].1 + 1, self.r.solidsegs[start + 1].0 - 1);
            self.r_store_wall_range(a, b);
            start += 1;
            if last <= self.r.solidsegs[start].1 { return; }
        }
        let a = self.r.solidsegs[start].1 + 1;
        self.r_store_wall_range(a, last);
    }

    fn scale_from_global_angle(&self, visangle: Angle, rw_normalangle: Angle, rw_distance: Fixed) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.r.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(rw_normalangle));
        let sinea = finesine((anglea >> ANGLETOFINESHIFT) as usize);
        let sineb = finesine((angleb >> ANGLETOFINESHIFT) as usize);
        let num = fixed_mul(self.r.projection, sineb);
        let den = fixed_mul(rw_distance, sinea);
        if den > num >> 16 {
            let s = fixed_div(num, den);
            s.clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    fn get_column<'a>(rd: &'a crate::rdata::RenderData, tex: usize, col: i32) -> &'a [u8] {
        let t = &rd.textures[tex];
        let c = (col & t.widthmask) as usize;
        let c = c.min((t.width.max(1) - 1) as usize);
        let base = c * t.height as usize;
        &t.composite[base..]
    }

    fn r_store_wall_range(&mut self, start: i32, stop: i32) {
        if self.r.drawsegs.len() >= MAXDRAWSEGS { return; }
        if start > stop { return; }
        let seg = self.lv.segs[self.r.curline];
        let side = self.lv.sides[seg.sidedef];
        let linedef = seg.linedef;
        self.lv.lines[linedef].flags |= ML_MAPPED;
        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(self.r.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 { offsetangle = ANG90; }
        let distangle = ANG90 - offsetangle;
        let hyp = self.r_point_to_dist(seg.v1.x, seg.v1.y);
        let sineval = finesine((distangle >> ANGLETOFINESHIFT) as usize);
        let rw_distance = fixed_mul(hyp, sineval);
        let mut ds = DrawSeg { curline: self.r.curline, x1: start, x2: stop, ..Default::default() };
        let rw_stopx = stop + 1;
        let mut rw_scale = self.scale_from_global_angle(self.r.viewangle.wrapping_add(self.r.xtoviewangle[start as usize]), rw_normalangle, rw_distance);
        ds.scale1 = rw_scale;
        let mut rw_scalestep = 0;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.r.viewangle.wrapping_add(self.r.xtoviewangle[stop as usize]), rw_normalangle, rw_distance);
            rw_scalestep = (ds.scale2 - rw_scale) / (stop - start);
            ds.scalestep = rw_scalestep;
        } else {
            ds.scale2 = ds.scale1;
        }
        let fsec = self.lv.sectors[self.r.frontsector].clone_lite();
        let viewz = self.r.viewz;
        let skyflat = self.r.skyflatnum;
        let mut worldtop = fsec.ch.wrapping_sub(viewz);
        let mut worldbottom = fsec.fh.wrapping_sub(viewz);
        let (mut midtexture, mut toptexture, mut bottomtexture) = (0usize, 0usize, 0usize);
        let mut maskedtexture = false;
        let (mut rw_midtexturemid, mut rw_toptexturemid, mut rw_bottomtexturemid) = (0, 0, 0);
        let (mut markfloor, mut markceiling);
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let mut maskedcol: Option<isize> = None;
        let texh = |rd: &crate::rdata::RenderData, t: usize| (rd.textures.get(t).map(|t| t.height).unwrap_or(0)) << FRACBITS;
        let tt = |rd: &crate::rdata::RenderData, t: usize| rd.texturetranslation.get(t).copied().unwrap_or(t);
        let backsector = self.r.backsector;
        match backsector {
            None => {
                midtexture = tt(&self.rd, side.midtexture);
                markfloor = true;
                markceiling = true;
                if self.lv.lines[linedef].flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = fsec.fh + texh(&self.rd, side.midtexture);
                    rw_midtexturemid = vtop - viewz;
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid += side.rowoffset;
                ds.silhouette = SIL_TOP | SIL_BOTTOM;
                ds.sprtopclip = Some(SCREENHEIGHTARRAY);
                ds.sprbottomclip = Some(NEGONEARRAY);
                ds.bsilheight = i32::MAX;
                ds.tsilheight = i32::MIN;
            }
            Some(bsi) => {
                let bsec = self.lv.sectors[bsi].clone_lite();
                ds.silhouette = 0;
                if fsec.fh > bsec.fh {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = fsec.fh;
                } else if bsec.fh > viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = i32::MAX;
                }
                if fsec.ch < bsec.ch {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = fsec.ch;
                } else if bsec.ch < viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = i32::MIN;
                }
                if bsec.ch <= fsec.fh {
                    ds.sprbottomclip = Some(NEGONEARRAY);
                    ds.bsilheight = i32::MAX;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if bsec.fh >= fsec.ch {
                    ds.sprtopclip = Some(SCREENHEIGHTARRAY);
                    ds.tsilheight = i32::MIN;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = bsec.ch.wrapping_sub(viewz);
                worldlow = bsec.fh.wrapping_sub(viewz);
                if fsec.cp == skyflat && bsec.cp == skyflat {
                    worldtop = worldhigh;
                }
                markfloor = worldlow != worldbottom || bsec.fp != fsec.fp || bsec.ll != fsec.ll;
                markceiling = worldhigh != worldtop || bsec.cp != fsec.cp || bsec.ll != fsec.ll;
                if bsec.ch <= fsec.fh || bsec.fh >= fsec.ch {
                    markceiling = true;
                    markfloor = true;
                }
                if worldhigh < worldtop {
                    toptexture = tt(&self.rd, side.toptexture);
                    if self.lv.lines[linedef].flags & ML_DONTPEGTOP != 0 {
                        rw_toptexturemid = worldtop;
                    } else {
                        let vtop = bsec.ch + texh(&self.rd, side.toptexture);
                        rw_toptexturemid = vtop - viewz;
                    }
                }
                if worldlow > worldbottom {
                    bottomtexture = tt(&self.rd, side.bottomtexture);
                    if self.lv.lines[linedef].flags & ML_DONTPEGBOTTOM != 0 {
                        rw_bottomtexturemid = worldtop;
                    } else {
                        rw_bottomtexturemid = worldlow;
                    }
                }
                rw_toptexturemid += side.rowoffset;
                rw_bottomtexturemid += side.rowoffset;
                if side.midtexture != 0 {
                    maskedtexture = true;
                    let base = self.r.lastopening - start as isize;
                    maskedcol = Some(base);
                    ds.maskedtexturecol = Some(base);
                    self.r.lastopening += (rw_stopx - start) as isize;
                }
            }
        }
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0;
        if segtextured {
            let mut offsetangle = rw_normalangle.wrapping_sub(self.r.rw_angle1);
            if offsetangle > ANG180 { offsetangle = offsetangle.wrapping_neg(); }
            if offsetangle > ANG90 { offsetangle = ANG90; }
            let sineval = finesine((offsetangle >> ANGLETOFINESHIFT) as usize);
            rw_offset = fixed_mul(hyp, sineval);
            if rw_normalangle.wrapping_sub(self.r.rw_angle1) < ANG180 { rw_offset = -rw_offset; }
            rw_offset = rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.r.viewangle).wrapping_sub(rw_normalangle);
            if self.r.fixedcolormap.is_none() {
                let mut lightnum = (fsec.ll >> LIGHTSEGSHIFT) + self.r.extralight;
                if seg.v1.y == seg.v2.y { lightnum -= 1; } else if seg.v1.x == seg.v2.x { lightnum += 1; }
                let l = lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize;
                self.r.walllights = self.r.scalelight[l];
            }
        }
        if let Some(fc) = self.r.fixedcolormap { self.r.walllights = [fc; MAXLIGHTSCALE]; }
        if fsec.fh >= viewz { markfloor = false; }
        if fsec.ch <= viewz && fsec.cp != skyflat { markceiling = false; }
        worldtop >>= 4;
        worldbottom >>= 4;
        let cyf4 = self.r.centeryfrac >> 4;
        let topstep = -fixed_mul(rw_scalestep, worldtop);
        let mut topfrac = cyf4 - fixed_mul(worldtop, rw_scale);
        let bottomstep = -fixed_mul(rw_scalestep, worldbottom);
        let mut bottomfrac = cyf4 - fixed_mul(worldbottom, rw_scale);
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if backsector.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = cyf4 - fixed_mul(worldhigh, rw_scale);
                pixhighstep = -fixed_mul(rw_scalestep, worldhigh);
            }
            if worldlow > worldbottom {
                pixlow = cyf4 - fixed_mul(worldlow, rw_scale);
                pixlowstep = -fixed_mul(rw_scalestep, worldlow);
            }
        }
        if markceiling {
            if let Some(cp) = self.r.ceilingplane { self.r.ceilingplane = Some(self.r_check_plane(cp, start, rw_stopx - 1)); } else { markceiling = false; }
        }
        if markfloor {
            if let Some(fp) = self.r.floorplane { self.r.floorplane = Some(self.r_check_plane(fp, start, rw_stopx - 1)); } else { markfloor = false; }
        }
        // R_RenderSegLoop
        {
            let vh = self.r.viewheight;
            let centery = self.r.centery;
            let mut col = Col { screen: &mut self.video.screen, colormaps: &self.rd.colormaps, wx: self.r.viewwindowx, wy: self.r.viewwindowy };
            let r = &mut self.r;
            let rd = &self.rd;
            let mut texturecolumn = 0;
            let mut cmap = 0;
            let mut iscale = 0;
            for rw_x in start..rw_stopx {
                let xu = rw_x as usize;
                let mut yl = (topfrac + HEIGHTUNIT - 1) >> HEIGHTBITS;
                if yl < r.ceilingclip[xu] as i32 + 1 { yl = r.ceilingclip[xu] as i32 + 1; }
                if markceiling {
                    let top = r.ceilingclip[xu] as i32 + 1;
                    let mut bottom = yl - 1;
                    if bottom >= r.floorclip[xu] as i32 { bottom = r.floorclip[xu] as i32 - 1; }
                    if top <= bottom {
                        let p = &mut r.visplanes[r.ceilingplane.unwrap()];
                        p.top[xu + 1] = top as u8;
                        p.bottom[xu + 1] = bottom as u8;
                    }
                }
                let mut yh = bottomfrac >> HEIGHTBITS;
                if yh >= r.floorclip[xu] as i32 { yh = r.floorclip[xu] as i32 - 1; }
                if markfloor {
                    let mut top = yh + 1;
                    let bottom = r.floorclip[xu] as i32 - 1;
                    if top <= r.ceilingclip[xu] as i32 { top = r.ceilingclip[xu] as i32 + 1; }
                    if top <= bottom {
                        let p = &mut r.visplanes[r.floorplane.unwrap()];
                        p.top[xu + 1] = top as u8;
                        p.bottom[xu + 1] = bottom as u8;
                    }
                }
                if segtextured {
                    let angle = (rw_centerangle.wrapping_add(r.xtoviewangle[xu]) >> ANGLETOFINESHIFT) as usize & 4095;
                    texturecolumn = rw_offset.wrapping_sub(fixed_mul(finetangent(angle), rw_distance)) >> FRACBITS;
                    let index = ((rw_scale >> LIGHTSCALESHIFT) as usize).min(MAXLIGHTSCALE - 1);
                    cmap = r.walllights[index];
                    iscale = (0xffff_ffffu32 / (rw_scale as u32).max(1)) as i32;
                }
                if midtexture != 0 {
                    let src = Self::get_column(rd, midtexture, texturecolumn);
                    col.draw_column(rw_x, yl, yh, cmap, src, rw_midtexturemid, iscale, centery);
                    r.ceilingclip[xu] = vh as i16;
                    r.floorclip[xu] = -1;
                } else {
                    if toptexture != 0 {
                        let mut mid = pixhigh >> HEIGHTBITS;
                        pixhigh += pixhighstep;
                        if mid >= r.floorclip[xu] as i32 { mid = r.floorclip[xu] as i32 - 1; }
                        if mid >= yl {
                            let src = Self::get_column(rd, toptexture, texturecolumn);
                            col.draw_column(rw_x, yl, mid, cmap, src, rw_toptexturemid, iscale, centery);
                            r.ceilingclip[xu] = mid as i16;
                        } else {
                            r.ceilingclip[xu] = (yl - 1) as i16;
                        }
                    } else if markceiling {
                        r.ceilingclip[xu] = (yl - 1) as i16;
                    }
                    if bottomtexture != 0 {
                        let mut mid = (pixlow + HEIGHTUNIT - 1) >> HEIGHTBITS;
                        pixlow += pixlowstep;
                        if mid <= r.ceilingclip[xu] as i32 { mid = r.ceilingclip[xu] as i32 + 1; }
                        if mid <= yh {
                            let src = Self::get_column(rd, bottomtexture, texturecolumn);
                            col.draw_column(rw_x, mid, yh, cmap, src, rw_bottomtexturemid, iscale, centery);
                            r.floorclip[xu] = mid as i16;
                        } else {
                            r.floorclip[xu] = (yh + 1) as i16;
                        }
                    } else if markfloor {
                        r.floorclip[xu] = (yh + 1) as i16;
                    }
                    if let Some(base) = maskedcol {
                        let idx = (base + rw_x as isize) as usize;
                        if idx < r.openings.len() { r.openings[idx] = texturecolumn as i16; }
                    }
                }
                rw_scale = rw_scale.wrapping_add(rw_scalestep);
                topfrac = topfrac.wrapping_add(topstep);
                bottomfrac = bottomfrac.wrapping_add(bottomstep);
            }
        }
        let r = &mut self.r;
        let n = (rw_stopx - start) as usize;
        if ((ds.silhouette & SIL_TOP) != 0 || maskedtexture) && ds.sprtopclip.is_none() {
            let lo = r.lastopening as usize;
            if lo + n <= r.openings.len() {
                for i in 0..n { r.openings[lo + i] = r.ceilingclip[start as usize + i]; }
                ds.sprtopclip = Some(r.lastopening - start as isize);
                r.lastopening += n as isize;
            }
        }
        if ((ds.silhouette & SIL_BOTTOM) != 0 || maskedtexture) && ds.sprbottomclip.is_none() {
            let lo = r.lastopening as usize;
            if lo + n <= r.openings.len() {
                for i in 0..n { r.openings[lo + i] = r.floorclip[start as usize + i]; }
                ds.sprbottomclip = Some(r.lastopening - start as isize);
                r.lastopening += n as isize;
            }
        }
        if maskedtexture && (ds.silhouette & SIL_TOP) == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if maskedtexture && (ds.silhouette & SIL_BOTTOM) == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        r.drawsegs.push(ds);
    }

    fn r_draw_planes(&mut self) {
        let np = self.r.visplanes.len();
        for pi in 0..np {
            let (minx, maxx, picnum, height, lightlevel) = {
                let p = &self.r.visplanes[pi];
                (p.minx, p.maxx, p.picnum, p.height, p.lightlevel)
            };
            if minx > maxx { continue; }
            if picnum == self.r.skyflatnum {
                let iscale = self.r.pspriteiscale;
                let mut col = Col { screen: &mut self.video.screen, colormaps: &self.rd.colormaps, wx: self.r.viewwindowx, wy: self.r.viewwindowy };
                let r = &self.r;
                let p = &r.visplanes[pi];
                for x in minx..=maxx {
                    let yl = p.top[(x + 1) as usize] as i32;
                    let yh = p.bottom[(x + 1) as usize] as i32;
                    if yl <= yh && yl != 0xff {
                        let angle = r.viewangle.wrapping_add(r.xtoviewangle[x as usize]) >> 22;
                        let src = Self::get_column(&self.rd, r.skytexture, angle as i32);
                        col.draw_column(x, yl, yh, 0, src, 100 * FRACUNIT, iscale, r.centery);
                    }
                }
                continue;
            }
            let flatlump = self.rd.firstflat + self.rd.flattranslation.get(picnum).copied().unwrap_or(picnum);
            let flat: Vec<u8> = {
                let f = self.wad.lump(flatlump);
                if f.len() >= 4096 { f[..4096].to_vec() } else { vec![0; 4096] }
            };
            self.r.planeheight = height.wrapping_sub(self.r.viewz).wrapping_abs();
            let light = ((lightlevel >> LIGHTSEGSHIFT) + self.r.extralight).clamp(0, LIGHTLEVELS as i32 - 1);
            self.r.planezlight = light as usize;
            {
                let p = &mut self.r.visplanes[pi];
                p.top[(maxx + 2) as usize] = 0xff;
                p.top[minx as usize] = 0xff;
            }
            let stop = maxx + 1;
            for x in minx..=stop {
                let (t1, b1, t2, b2) = {
                    let p = &self.r.visplanes[pi];
                    (p.top[x as usize] as i32, p.bottom[x as usize] as i32, p.top[(x + 1) as usize] as i32, p.bottom[(x + 1) as usize] as i32)
                };
                self.r_make_spans(x, t1, b1, t2, b2, &flat);
            }
        }
    }

    fn r_make_spans(&mut self, x: i32, mut t1: i32, mut b1: i32, mut t2: i32, mut b2: i32, flat: &[u8]) {
        while t1 < t2 && t1 <= b1 {
            let s = self.r.spanstart[t1 as usize];
            self.r_map_plane(t1, s, x - 1, flat);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            let s = self.r.spanstart[b1 as usize];
            self.r_map_plane(b1, s, x - 1, flat);
            b1 -= 1;
        }
        while t2 < t1 && t2 <= b2 {
            self.r.spanstart[t2 as usize] = x;
            t2 += 1;
        }
        while b2 > b1 && b2 >= t2 {
            self.r.spanstart[b2 as usize] = x;
            b2 -= 1;
        }
    }

    fn r_map_plane(&mut self, y: i32, x1: i32, x2: i32, flat: &[u8]) {
        if x2 < x1 || x1 < 0 || x2 >= self.r.viewwidth || y < 0 || y >= self.r.viewheight { return; }
        let r = &mut self.r;
        let yu = y as usize;
        let (distance, xstep, ystep);
        if r.planeheight != r.cachedheight[yu] {
            r.cachedheight[yu] = r.planeheight;
            distance = fixed_mul(r.planeheight, r.yslope[yu]);
            r.cacheddistance[yu] = distance;
            xstep = fixed_mul(distance, r.basexscale);
            r.cachedxstep[yu] = xstep;
            ystep = fixed_mul(distance, r.baseyscale);
            r.cachedystep[yu] = ystep;
        } else {
            distance = r.cacheddistance[yu];
            xstep = r.cachedxstep[yu];
            ystep = r.cachedystep[yu];
        }
        let length = fixed_mul(distance, r.distscale[x1 as usize]);
        let angle = (r.viewangle.wrapping_add(r.xtoviewangle[x1 as usize]) >> ANGLETOFINESHIFT) as usize;
        let mut xfrac = r.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let mut yfrac = r.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cmap = match r.fixedcolormap {
            Some(f) => f,
            None => {
                let index = ((distance >> LIGHTZSHIFT) as usize).min(MAXLIGHTZ - 1);
                r.zlight[r.planezlight][index]
            }
        };
        let cm = &self.rd.colormaps[cmap..cmap + 256];
        let row = (y + r.viewwindowy) as usize * SCREENWIDTH + r.viewwindowx as usize;
        for x in x1..=x2 {
            let spot = (((yfrac >> (16 - 6)) & (63 * 64)) + ((xfrac >> 16) & 63)) as usize;
            self.video.screen[row + x as usize] = cm[flat[spot] as usize];
            xfrac = xfrac.wrapping_add(xstep);
            yfrac = yfrac.wrapping_add(ystep);
        }
    }

    // ---------------- sprites ----------------

    fn r_add_sprites(&mut self, sec: usize) {
        if self.lv.sectors[sec].validcount == self.validcount { return; }
        self.lv.sectors[sec].validcount = self.validcount;
        let lightnum = ((self.lv.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.r.extralight).clamp(0, LIGHTLEVELS as i32 - 1);
        self.r.sprites_light = self.r.scalelight[lightnum as usize];
        let mut t = self.lv.sectors[sec].thinglist;
        let mut guard = 0;
        while let Some(m) = t {
            self.r_project_sprite(m);
            t = self.mobjs[m].snext;
            guard += 1;
            if guard > 100000 { break; }
        }
    }

    fn r_project_sprite(&mut self, mi: MobjId) {
        let th = &self.mobjs[mi];
        let r = &self.r;
        let tr_x = th.x.wrapping_sub(r.viewx);
        let tr_y = th.y.wrapping_sub(r.viewy);
        let gxt = fixed_mul(tr_x, r.viewcos);
        let gyt = -fixed_mul(tr_y, r.viewsin);
        let tz = gxt.wrapping_sub(gyt);
        if tz < MINZ { return; }
        let xscale = fixed_div(r.projection, tz);
        let gxt = -fixed_mul(tr_x, r.viewsin);
        let gyt = fixed_mul(tr_y, r.viewcos);
        let mut tx = -(gyt.wrapping_add(gxt));
        if tx.wrapping_abs() > (tz << 2) { return; }
        let Some(sd) = self.rd.sprites.get(th.sprite) else { return };
        let fr = (th.frame & FF_FRAMEMASK) as usize;
        let Some(sf) = sd.frames.get(fr) else { return };
        let (lump, flip) = if sf.rotate {
            let ang = self.r_point_to_angle(th.x, th.y);
            let rot = (ang.wrapping_sub(th.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        if lump < 0 { return; }
        let lump = lump as usize;
        tx = tx.wrapping_sub(self.rd.spriteoffset[lump]);
        let x1 = (r.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > r.viewwidth { return; }
        tx = tx.wrapping_add(self.rd.spritewidth[lump]);
        let x2 = ((r.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 { return; }
        if r.vissprites.len() >= MAXVISSPRITES { return; }
        let mut vis = VisSprite {
            mobjflags: th.flags,
            scale: xscale,
            gx: th.x,
            gy: th.y,
            gz: th.z,
            gzt: th.z.wrapping_add(self.rd.spritetopoffset[lump]),
            ..Default::default()
        };
        vis.texturemid = vis.gzt.wrapping_sub(r.viewz);
        vis.x1 = x1.max(0);
        vis.x2 = if x2 >= r.viewwidth { r.viewwidth - 1 } else { x2 };
        let iscale = fixed_div(FRACUNIT, xscale);
        if flip {
            vis.startfrac = self.rd.spritewidth[lump] - 1;
            vis.xiscale = -iscale;
        } else {
            vis.startfrac = 0;
            vis.xiscale = iscale;
        }
        if vis.x1 > x1 { vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1)); }
        vis.patch = lump;
        vis.colormap = if th.flags & MF_SHADOW != 0 {
            None
        } else if let Some(f) = r.fixedcolormap {
            Some(f)
        } else if th.frame & FF_FULLBRIGHT != 0 {
            Some(0)
        } else {
            let index = ((xscale >> LIGHTSCALESHIFT) as usize).min(MAXLIGHTSCALE - 1);
            Some(r.sprites_light[index])
        };
        self.r.vissprites.push(vis);
    }

    fn draw_masked_column(&mut self, x: i32, patch: &[u8], col: i32, cmap: Option<usize>, texturemid: Fixed, spryscale: Fixed, iscale: Fixed,
        sprtopscreen: Fixed, clipbot: &[i16], cliptop: &[i16], trans: Option<usize>) {
        let r = &mut self.r;
        let mut c = Col { screen: &mut self.video.screen, colormaps: &self.rd.colormaps, wx: r.viewwindowx, wy: r.viewwindowy };
        let xu = x as usize;
        let tr = trans.map(|t| &r.translation[t * 256..t * 256 + 256]);
        let vh = r.viewheight;
        let centery = r.centery;
        let fuzzpos = &mut r.fuzzpos;
        crate::rdata::for_each_post(patch, col, |top, px| {
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(top));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(px.len() as i32));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= clipbot[xu] as i32 { yh = clipbot[xu] as i32 - 1; }
            if yl <= cliptop[xu] as i32 { yl = cliptop[xu] as i32 + 1; }
            if yl <= yh {
                yl = yl.max(0);
                yh = yh.min(vh - 1);
                match cmap {
                    None => c.draw_fuzz(x, yl, yh, vh, fuzzpos),
                    Some(cm) => c.draw_post(x, yl, yh, cm, px, texturemid.wrapping_sub(top << FRACBITS), iscale, centery, tr),
                }
            }
        });
    }

    fn r_draw_vis_sprite(&mut self, vis: &VisSprite, clipbot: &[i16], cliptop: &[i16]) {
        let lumpnum = self.rd.firstspritelump + vis.patch;
        let patch = self.wad.lump(lumpnum).to_vec();
        let trans = if vis.mobjflags & MF_TRANSLATION != 0 { Some((((vis.mobjflags & MF_TRANSLATION) >> 26) as usize).saturating_sub(1)) } else { None };
        let iscale = vis.xiscale.wrapping_abs();
        let spryscale = vis.scale;
        let sprtopscreen = self.r.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let mut frac = vis.startfrac;
        let w = crate::rdata::patch_width(&patch);
        for x in vis.x1..=vis.x2 {
            let tc = frac >> FRACBITS;
            if tc >= 0 && tc < w {
                self.draw_masked_column(x, &patch, tc, vis.colormap, vis.texturemid, spryscale, iscale, sprtopscreen, clipbot, cliptop, trans);
            }
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    fn clip_slice(&self, base: isize) -> Vec<i16> {
        let mut v = vec![0i16; SCREENWIDTH];
        for x in 0..SCREENWIDTH {
            let i = base + x as isize;
            if i >= 0 && (i as usize) < self.r.openings.len() { v[x] = self.r.openings[i as usize]; }
        }
        v
    }

    fn r_render_masked_seg_range(&mut self, dsi: usize, x1: i32, x2: i32) {
        let ds = self.r.drawsegs[dsi];
        let seg = self.lv.segs[ds.curline];
        let Some(bs) = seg.backsector else { return };
        let fsec = &self.lv.sectors[seg.frontsector];
        let bsec = &self.lv.sectors[bs];
        let side = self.lv.sides[seg.sidedef];
        let texnum = self.rd.texturetranslation.get(side.midtexture).copied().unwrap_or(side.midtexture);
        let mut lightnum = (fsec.lightlevel >> LIGHTSEGSHIFT) + self.r.extralight;
        if seg.v1.y == seg.v2.y { lightnum -= 1; } else if seg.v1.x == seg.v2.x { lightnum += 1; }
        let walllights = self.r.scalelight[lightnum.clamp(0, LIGHTLEVELS as i32 - 1) as usize];
        let Some(mcol) = ds.maskedtexturecol else { return };
        let rw_scalestep = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(rw_scalestep));
        let clipbot = self.clip_slice(ds.sprbottomclip.unwrap_or(NEGONEARRAY));
        let cliptop = self.clip_slice(ds.sprtopclip.unwrap_or(SCREENHEIGHTARRAY));
        let texh = self.rd.textures[texnum].height << FRACBITS;
        let mut texturemid = if self.lv.lines[seg.linedef].flags & ML_DONTPEGBOTTOM != 0 {
            fsec.floorheight.max(bsec.floorheight) + texh - self.r.viewz
        } else {
            fsec.ceilingheight.min(bsec.ceilingheight) - self.r.viewz
        };
        texturemid += side.rowoffset;
        let fixed = self.r.fixedcolormap;
        let tex = &self.rd.textures[texnum];
        let (tw, th, wmask) = (tex.width, tex.height, tex.widthmask);
        for x in x1..=x2 {
            let idx = (mcol + x as isize) as usize;
            if idx >= self.r.openings.len() { break; }
            let tcol = self.r.openings[idx];
            if tcol != MAXSHORT {
                let cmap = match fixed { Some(f) => f, None => walllights[((spryscale >> LIGHTSCALESHIFT) as usize).min(MAXLIGHTSCALE - 1)] };
                let sprtopscreen = self.r.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                // build posts from the texture's opaque runs
                let c = ((tcol as i32) & wmask).min(tw - 1).max(0) as usize;
                let base = c * th as usize;
                let tex = &self.rd.textures[texnum];
                let mut y = 0usize;
                let xu = x as usize;
                let mut colc = Col { screen: &mut self.video.screen, colormaps: &self.rd.colormaps, wx: self.r.viewwindowx, wy: self.r.viewwindowy };
                while y < th as usize {
                    if !tex.opaque[base + y] { y += 1; continue; }
                    let s = y;
                    while y < th as usize && tex.opaque[base + y] { y += 1; }
                    let top = s as i32;
                    let len = (y - s) as i32;
                    let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(top));
                    let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(len));
                    let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                    let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
                    if yh >= clipbot[xu] as i32 { yh = clipbot[xu] as i32 - 1; }
                    if yl <= cliptop[xu] as i32 { yl = cliptop[xu] as i32 + 1; }
                    if yl <= yh {
                        let yl = yl.max(0);
                        let yh = yh.min(self.r.viewheight - 1);
                        colc.draw_post(x, yl, yh, cmap, &tex.composite[base + s..base + y], texturemid.wrapping_sub(top << FRACBITS), iscale, self.r.centery, None);
                    }
                }
                self.r.openings[idx] = MAXSHORT;
            }
            spryscale = spryscale.wrapping_add(rw_scalestep);
        }
    }

    fn point_on_seg_side(x: Fixed, y: Fixed, seg: &Seg) -> bool {
        let lx = seg.v1.x;
        let ly = seg.v1.y;
        let ldx = seg.v2.x.wrapping_sub(lx);
        let ldy = seg.v2.y.wrapping_sub(ly);
        if ldx == 0 {
            if x <= lx { return ldy > 0; }
            return ldy < 0;
        }
        if ldy == 0 {
            if y <= ly { return ldx < 0; }
            return ldx > 0;
        }
        let dx = x.wrapping_sub(lx);
        let dy = y.wrapping_sub(ly);
        if ((ldy ^ ldx ^ dx ^ dy) as u32) & 0x8000_0000 != 0 {
            return ((ldy ^ dx) as u32) & 0x8000_0000 != 0;
        }
        let left = fixed_mul(ldy >> FRACBITS, dx);
        let right = fixed_mul(dy, ldx >> FRACBITS);
        right >= left
    }

    fn r_draw_sprite(&mut self, spr: &VisSprite) {
        let mut clipbot = vec![-2i16; SCREENWIDTH];
        let mut cliptop = vec![-2i16; SCREENWIDTH];
        let n = self.r.drawsegs.len();
        for dsi in (0..n).rev() {
            let ds = self.r.drawsegs[dsi];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) { continue; }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && !Self::point_on_seg_side(spr.gx, spr.gy, &self.lv.segs[ds.curline])) {
                if ds.maskedtexturecol.is_some() { self.r_render_masked_seg_range(dsi, r1, r2); }
                continue;
            }
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight { sil &= !SIL_BOTTOM; }
            if spr.gzt <= ds.tsilheight { sil &= !SIL_TOP; }
            for x in r1..=r2 {
                let xu = x as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[xu] == -2 {
                    if let Some(b) = ds.sprbottomclip { clipbot[xu] = self.r.openings[(b + x as isize) as usize]; }
                }
                if sil & SIL_TOP != 0 && cliptop[xu] == -2 {
                    if let Some(t) = ds.sprtopclip { cliptop[xu] = self.r.openings[(t + x as isize) as usize]; }
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xu = x as usize;
            if clipbot[xu] == -2 { clipbot[xu] = self.r.viewheight as i16; }
            if cliptop[xu] == -2 { cliptop[xu] = -1; }
        }
        self.r_draw_vis_sprite(spr, &clipbot, &cliptop);
    }

    fn r_draw_masked(&mut self, pn: usize) {
        let mut sprites = std::mem::take(&mut self.r.vissprites);
        sprites.sort_by_key(|s| s.scale); // stable: ties keep creation order
        for s in sprites.iter() {
            self.r_draw_sprite(s);
        }
        self.r.vissprites = sprites;
        let n = self.r.drawsegs.len();
        for dsi in (0..n).rev() {
            let ds = self.r.drawsegs[dsi];
            if ds.maskedtexturecol.is_some() { self.r_render_masked_seg_range(dsi, ds.x1, ds.x2); }
        }
        self.r_draw_player_sprites(pn);
    }

    fn r_draw_player_sprites(&mut self, pn: usize) {
        let Some(mo) = self.players[pn].mo else { return };
        let ss = self.mobjs[mo].subsector;
        let sec = self.lv.subsectors[ss].sector;
        let lightnum = ((self.lv.sectors[sec].lightlevel >> LIGHTSEGSHIFT) + self.r.extralight).clamp(0, LIGHTLEVELS as i32 - 1);
        let spritelights = self.r.scalelight[lightnum as usize];
        let clipbot = vec![self.r.viewheight as i16; SCREENWIDTH];
        let cliptop = vec![-1i16; SCREENWIDTH];
        for i in 0..2 {
            let psp = self.players[pn].psprites[i];
            let Some(st) = psp.state else { continue };
            let state = self.states[st];
            let Some(sd) = self.rd.sprites.get(state.sprite) else { continue };
            let Some(sf) = sd.frames.get((state.frame & FF_FRAMEMASK) as usize) else { continue };
            if sf.lump[0] < 0 { continue; }
            let lump = sf.lump[0] as usize;
            let flip = sf.flip[0];
            let r = &self.r;
            let mut tx = psp.sx - 160 * FRACUNIT;
            tx -= self.rd.spriteoffset[lump];
            let x1 = (r.centerxfrac + fixed_mul(tx, r.pspritescale)) >> FRACBITS;
            if x1 > r.viewwidth { continue; }
            tx += self.rd.spritewidth[lump];
            let x2 = ((r.centerxfrac + fixed_mul(tx, r.pspritescale)) >> FRACBITS) - 1;
            if x2 < 0 { continue; }
            let mut vis = VisSprite::default();
            vis.texturemid = (100 << FRACBITS) + FRACUNIT / 2 - (psp.sy - self.rd.spritetopoffset[lump]);
            vis.x1 = x1.max(0);
            vis.x2 = if x2 >= r.viewwidth { r.viewwidth - 1 } else { x2 };
            vis.scale = r.pspritescale;
            if flip {
                vis.xiscale = -r.pspriteiscale;
                vis.startfrac = self.rd.spritewidth[lump] - 1;
            } else {
                vis.xiscale = r.pspriteiscale;
                vis.startfrac = 0;
            }
            if vis.x1 > x1 { vis.startfrac += vis.xiscale * (vis.x1 - x1); }
            vis.patch = lump;
            let p = &self.players[pn];
            vis.colormap = if p.powers[PW_INVISIBILITY] > 4 * 32 || (p.powers[PW_INVISIBILITY] & 8) != 0 {
                None
            } else if let Some(f) = r.fixedcolormap {
                Some(f)
            } else if state.frame & FF_FULLBRIGHT != 0 {
                Some(0)
            } else {
                Some(spritelights[MAXLIGHTSCALE - 1])
            };
            self.r_draw_vis_sprite(&vis, &clipbot, &cliptop);
        }
    }
}

struct SecLite { fh: Fixed, ch: Fixed, fp: usize, cp: usize, ll: i32 }
impl Sector {
    fn clone_lite(&self) -> SecLite {
        SecLite { fh: self.floorheight, ch: self.ceilingheight, fp: self.floorpic, cp: self.ceilingpic, ll: self.lightlevel }
    }
}
