//! Software renderer of the 3D view (chapter 09), parametrized so that the
//! third-person view (VARIANT §3) can use it with a larger picture, a depth
//! buffer and without the original limits.

use crate::fixed::*;
use crate::game::types::*;
use crate::game::Game;
use std::sync::Arc;

pub const MAXVISPLANES: usize = 128;
pub const MAXDRAWSEGS: usize = 256;
pub const MAXVISSPRITES: usize = 128;
pub const MAXOPENINGS: usize = 320 * 64;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const FF_FULLBRIGHT: i32 = 0x8000;
const FF_FRAMEMASK: i32 = 0x7fff;
pub const MF_TRANSLATION: u32 = 0x0c00_0000;
const MF_SHADOW: u32 = crate::data::MF_SHADOWED;
const NOPLANE: u16 = 0xffff;

const FUZZ: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1,
    1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

/// Size and placement of a 3D view on its screen.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cfg {
    pub sw: usize,
    pub sh: usize,
    /// number of view columns (W) and rows (H)
    pub w: i32,
    pub h: i32,
    /// 1 = high detail, 2 = low
    pub d: i32,
    pub winx: i32,
    pub winy: i32,
    /// V used for the brightness of walls and objects, and shift applied to scales for it
    pub light_v: i32,
    pub light_shift: u32,
    /// VARIANT view 1 rules: depth buffer, no limits, repeat by own height
    pub variant: bool,
}

impl Cfg {
    /// Chapter 09 §2 for a view size and detail on the 320x200 screen.
    pub fn classic(size: i32, low: bool) -> Cfg {
        let (v, hgt, x, y) = if size >= 11 {
            (320, 200, 0, 0)
        } else if size == 10 {
            (320, 168, 0, 0)
        } else {
            let v = 32 * size;
            let h = (168 * size / 10) & !7;
            (v, h, (320 - v) / 2, (168 - h) / 2)
        };
        let d = if low { 2 } else { 1 };
        Cfg { sw: 320, sh: 200, w: v / d, h: hgt, d, winx: x, winy: y, light_v: v, light_shift: 0, variant: false }
    }
}

/// The eye.
#[derive(Clone, Copy, Default, Debug)]
pub struct Camera {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
    pub angle: Angle,
    pub extralight: i32,
    pub fixedcolormap: i32,
    /// player whose weapon is drawn (view 0)
    pub psprites: Option<usize>,
    /// variant: viewed body (mobj) and how it is drawn: 0 normal, 1 chessboard, 2 hidden
    pub body: Option<(MobjId, u8)>,
    /// variant view 1: don't mark lines
    pub mark_only: bool,
}

#[derive(Clone, Copy)]
enum Clip {
    None,
    ScreenH,
    NegOne,
    Open(isize),
}

#[derive(Clone, Copy)]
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
    top: Vec<u16>, // index x+1
    bottom: Vec<u16>,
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
    patch: i32,
    colormap: i32, // -1 shadow
    mobjflags: u32,
    depth: Fixed,
    radius: Fixed,
    mobj: MobjId,
}

/// A column source: bytes of a lump/composite from a start offset (may read on, 0 after the end).
#[derive(Clone, Copy)]
struct Src<'a> {
    buf: &'a [u8],
    off: isize,
}
impl<'a> Src<'a> {
    #[inline(always)]
    fn at(&self, i: isize) -> u8 {
        let p = self.off + i;
        if p < 0 || p as usize >= self.buf.len() {
            0
        } else {
            self.buf[p as usize]
        }
    }
}

pub struct Renderer {
    pub cfg: Cfg,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    scalelight: [[u8; 48]; 16],
    zlight: [[u8; 128]; 16],
    centerx: i32,
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    pub fuzzpos: usize,
    translations: [[u8; 256]; 3],
    // per frame
    cam: Camera,
    viewsin: Fixed,
    viewcos: Fixed,
    solidsegs: Vec<(i32, i32)>,
    drawsegs: Vec<DrawSeg>,
    drawsegs_count: usize,
    openings: Vec<i16>,
    visplanes: Vec<Visplane>,
    numvisplanes: usize,
    ceilingclip: Vec<i16>,
    floorclip: Vec<i16>,
    vissprites: Vec<VisSprite>,
    sector_done: Vec<bool>,
    spanstart: Vec<i32>,
    basexscale: Fixed,
    baseyscale: Fixed,
    /// lines that got the flag seen in this picture
    pub seen: Vec<usize>,
    /// depth per view pixel (variant): distance in fixed units; bit 0 set = flat
    pub zbuf: Vec<u32>,
    // seg state
    s: SegState,
}

#[derive(Default, Clone, Copy)]
struct SegState {
    curline: usize,
    rw_angle1: Angle,
    rw_normalangle: Angle,
    rw_distance: Fixed,
    rw_x: i32,
    rw_stopx: i32,
    rw_scale: Fixed,
    rw_scalestep: Fixed,
    rw_offset: Fixed,
    rw_centerangle: Angle,
    rw_midtexturemid: Fixed,
    rw_toptexturemid: Fixed,
    rw_bottomtexturemid: Fixed,
    midtexture: i32,
    toptexture: i32,
    bottomtexture: i32,
    midheight: Fixed,
    topheight: Fixed,
    bottomheight: Fixed,
    maskedtexture: bool,
    maskedcol: isize,
    segtextured: bool,
    markfloor: bool,
    markceiling: bool,
    walllights: usize,
    worldtop: Fixed,
    worldbottom: Fixed,
    worldhigh: Fixed,
    worldlow: Fixed,
    pixhigh: Fixed,
    pixlow: Fixed,
    pixhighstep: Fixed,
    pixlowstep: Fixed,
    topfrac: Fixed,
    topstep: Fixed,
    bottomfrac: Fixed,
    bottomstep: Fixed,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    frontsector: usize,
}

fn fatal(s: &str) -> ! {
    crate::fatal(s)
}

impl Renderer {
    pub fn new(cfg: Cfg) -> Renderer {
        let mut translations = [[0u8; 256]; 3];
        for (k, t) in translations.iter_mut().enumerate() {
            for i in 0..256 {
                t[i] = if (0x70..=0x7f).contains(&i) { ([0x60, 0x40, 0x20][k] + (i & 15)) as u8 } else { i as u8 };
            }
        }
        let mut r = Renderer {
            cfg,
            viewangletox: vec![0; FINEANGLES / 2],
            xtoviewangle: vec![],
            clipangle: 0,
            yslope: vec![],
            distscale: vec![],
            scalelight: [[0; 48]; 16],
            zlight: [[0; 128]; 16],
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            pspritescale: 0,
            pspriteiscale: 0,
            fuzzpos: 0,
            translations,
            cam: Camera::default(),
            viewsin: 0,
            viewcos: 0,
            solidsegs: vec![],
            drawsegs: vec![],
            drawsegs_count: 0,
            openings: vec![],
            visplanes: vec![],
            numvisplanes: 0,
            ceilingclip: vec![],
            floorclip: vec![],
            vissprites: vec![],
            sector_done: vec![],
            spanstart: vec![],
            basexscale: 0,
            baseyscale: 0,
            seen: vec![],
            zbuf: vec![],
            s: SegState::default(),
        };
        r.set_cfg(cfg);
        r
    }

    /// R_ExecuteSetViewSize
    pub fn set_cfg(&mut self, cfg: Cfg) {
        self.cfg = cfg;
        let w = cfg.w;
        let h = cfg.h;
        self.centery = h / 2;
        self.centerx = w / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        self.projection = self.centerxfrac;
        // texture mapping (§3.1)
        let focallength = fixed_div(self.centerxfrac, finetangent(FINEANGLES / 4 + 2048 / 2));
        for i in 0..FINEANGLES / 2 {
            let tn = finetangent(i);
            let t = if tn > FRACUNIT * 2 {
                -1
            } else if tn < -FRACUNIT * 2 {
                w + 1
            } else {
                let t = fixed_mul(tn, focallength);
                let t = (self.centerxfrac - t + FRACUNIT - 1) >> FRACBITS;
                t.clamp(-1, w + 1)
            };
            self.viewangletox[i] = t;
        }
        self.xtoviewangle = vec![0; w as usize + 1];
        for x in 0..=w {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..FINEANGLES / 2 {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == w + 1 {
                self.viewangletox[i] = w;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * w / 320;
        self.pspriteiscale = FRACUNIT * 320 / w;
        self.yslope = (0..h)
            .map(|i| {
                let dy = (((i - h / 2) << FRACBITS) + FRACUNIT / 2).wrapping_abs();
                fixed_div((w * cfg.d) / 2 * FRACUNIT, dy)
            })
            .collect();
        self.distscale = (0..w as usize)
            .map(|i| {
                let c = finecosine((self.xtoviewangle[i] >> ANGLETOFINESHIFT) as usize).wrapping_abs();
                fixed_div(FRACUNIT, c)
            })
            .collect();
        for i in 0..16 {
            let startmap = (15 - i) * 4;
            for j in 0..48 {
                let level = startmap - j * 320 / cfg.light_v / 2;
                self.scalelight[i as usize][j as usize] = level.clamp(0, 31) as u8;
            }
            for j in 0..128 {
                let scale = fixed_div(160 * FRACUNIT, (j + 1) << 20) >> 12;
                let level = startmap - scale / 2;
                self.zlight[i as usize][j as usize] = level.clamp(0, 31) as u8;
            }
        }
        self.ceilingclip = vec![0; w as usize];
        self.floorclip = vec![0; w as usize];
        self.spanstart = vec![0; h as usize];
        if cfg.variant {
            self.zbuf = vec![u32::MAX; (w * h) as usize];
        }
    }

    #[inline]
    fn pix(&self, x: i32, y: i32) -> usize {
        (self.cfg.winy + y) as usize * self.cfg.sw + (self.cfg.winx + x * self.cfg.d) as usize
    }

    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle2(self.cam.x, self.cam.y, x, y)
    }

    /// R_RenderPlayerView. Draws the view into `screen` (sw * sh bytes).
    pub fn render(&mut self, g: &Game, cam: Camera, screen: &mut [u8], draw: bool) {
        self.cam = cam;
        self.viewsin = sin_a(cam.angle);
        self.viewcos = cos_a(cam.angle);
        self.seen.clear();
        // clear clip segs
        self.solidsegs.clear();
        self.solidsegs.push((-0x7fffffff, -1));
        self.solidsegs.push((self.cfg.w, 0x7fffffff));
        self.drawsegs.clear();
        self.drawsegs_count = 0;
        self.openings.clear();
        for x in 0..self.cfg.w as usize {
            self.floorclip[x] = self.cfg.h as i16;
            self.ceilingclip[x] = -1;
        }
        self.numvisplanes = 0;
        let ang = (cam.angle.wrapping_sub(ANG90) >> ANGLETOFINESHIFT) as usize;
        self.basexscale = fixed_div(finecosine(ang), self.centerxfrac);
        self.baseyscale = fixed_div(finesine(ang), self.centerxfrac).wrapping_neg();
        self.vissprites.clear();
        self.sector_done.clear();
        self.sector_done.resize(g.sectors.len(), false);
        if self.cfg.variant {
            self.zbuf.iter_mut().for_each(|z| *z = u32::MAX);
            for y in 0..self.cfg.h {
                let p = self.pix(0, y);
                screen[p..p + self.cfg.w as usize].iter_mut().for_each(|b| *b = 0);
            }
        }
        if g.nodes.is_empty() {
            self.subsector(g, 0, screen, draw);
        } else {
            self.bsp_node(g, g.nodes.len() - 1, screen, draw);
        }
        if !draw {
            return;
        }
        if !self.cfg.variant && self.openings.len() > MAXOPENINGS {
            fatal(&format!("R_DrawPlanes: opening overflow ({})", self.openings.len()));
        }
        self.draw_planes(g, screen);
        self.draw_masked(g, screen);
    }

    fn bsp_node(&mut self, g: &Game, num: usize, screen: &mut [u8], draw: bool) {
        let node = &g.nodes[num];
        let side = node_side(self.cam.x, self.cam.y, node);
        let c = node.children[side];
        if c & NF_SUBSECTOR != 0 {
            self.subsector(g, (c & !NF_SUBSECTOR) as usize, screen, draw);
        } else {
            self.bsp_node(g, c as usize, screen, draw);
        }
        if self.check_bbox(&node.bbox[side ^ 1]) {
            let c = node.children[side ^ 1];
            if c & NF_SUBSECTOR != 0 {
                self.subsector(g, (c & !NF_SUBSECTOR) as usize, screen, draw);
            } else {
                self.bsp_node(g, c as usize, screen, draw);
            }
        }
    }

    fn check_bbox(&self, b: &[Fixed; 4]) -> bool {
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
        let (vx, vy) = (self.cam.x, self.cam.y);
        let boxx = if vx <= b[BOXLEFT] {
            0
        } else if vx < b[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if vy >= b[BOXTOP] {
            0
        } else if vy > b[BOXBOTTOM] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = CHECK[boxpos];
        let (x1, y1, x2, y2) = (b[c[0]], b[c[1]], b[c[2]], b[c[3]]);
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.cam.angle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.cam.angle);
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
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let sx1 = self.viewangletox[a1];
        let mut sx2 = self.viewangletox[a2];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut i = 0;
        while self.solidsegs[i].1 < sx2 {
            i += 1;
        }
        !(sx1 >= self.solidsegs[i].0 && sx2 <= self.solidsegs[i].1)
    }

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut light: i32, sky: i32) -> usize {
        if picnum == sky {
            height = 0;
            light = 0;
        }
        for i in 0..self.numvisplanes {
            let p = &self.visplanes[i];
            if p.height == height && p.picnum == picnum && p.lightlevel == light {
                return i;
            }
        }
        self.new_plane(height, picnum, light, i32::MAX, -1)
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, light: i32, minx: i32, maxx: i32) -> usize {
        if !self.cfg.variant && self.numvisplanes == MAXVISPLANES {
            fatal("R_FindPlane: no more visplanes");
        }
        let n = self.numvisplanes;
        let w = self.cfg.w as usize + 2;
        if n == self.visplanes.len() {
            self.visplanes.push(Visplane {
                height,
                picnum,
                lightlevel: light,
                minx,
                maxx,
                top: vec![NOPLANE; w],
                bottom: vec![0; w],
            });
        } else {
            let p = &mut self.visplanes[n];
            p.height = height;
            p.picnum = picnum;
            p.lightlevel = light;
            p.minx = minx;
            p.maxx = maxx;
            p.top.iter_mut().for_each(|t| *t = NOPLANE);
        }
        self.numvisplanes += 1;
        n
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &self.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != NOPLANE {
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

    fn subsector(&mut self, g: &Game, num: usize, screen: &mut [u8], draw: bool) {
        let sub = &g.subsectors[num];
        let fs = &g.sectors[sub.sector];
        self.s.frontsector = sub.sector;
        let sky = g.res.skyflatnum;
        self.s.floorplane = if fs.floorheight < self.cam.z {
            Some(self.find_plane(fs.floorheight, fs.floorpic, fs.lightlevel, sky))
        } else {
            None
        };
        self.s.ceilingplane = if fs.ceilingheight > self.cam.z || fs.ceilingpic == sky {
            Some(self.find_plane(fs.ceilingheight, fs.ceilingpic, fs.lightlevel, sky))
        } else {
            None
        };
        if draw {
            self.add_sprites(g, sub.sector);
        }
        for l in sub.firstline..sub.firstline + sub.numlines {
            self.add_line(g, l, screen, draw);
        }
        if !self.cfg.variant && self.solidsegs.len() > 32 {
            fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, g: &Game, l: usize, screen: &mut [u8], draw: bool) {
        let seg = &g.segs[l];
        let v1 = &g.vertexes[seg.v1];
        let v2 = &g.vertexes[seg.v2];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.s.rw_angle1 = angle1;
        self.s.curline = l;
        angle1 = angle1.wrapping_sub(self.cam.angle);
        angle2 = angle2.wrapping_sub(self.cam.angle);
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
        let x1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let x2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if x1 == x2 {
            return;
        }
        let fs = &g.sectors[seg.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let bs = &g.sectors[b];
                if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
                    true
                } else if bs.ceilingheight != fs.ceilingheight || bs.floorheight != fs.floorheight {
                    false
                } else if bs.ceilingpic == fs.ceilingpic
                    && bs.floorpic == fs.floorpic
                    && bs.lightlevel == fs.lightlevel
                    && g.sides[seg.sidedef].midtexture == 0
                {
                    return;
                } else {
                    false
                }
            }
        };
        if solid {
            self.clip_solid(g, x1, x2 - 1, screen, draw);
        } else {
            self.clip_pass(g, x1, x2 - 1, screen, draw);
        }
    }

    fn clip_solid(&mut self, g: &Game, first: i32, last: i32, screen: &mut [u8], draw: bool) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, first, last, screen, draw);
                self.solidsegs.insert(start, (first, last));
                return;
            }
            let e = self.solidsegs[start].0 - 1;
            self.store_wall_range(g, first, e, screen, draw);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let (a, b) = (self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            self.store_wall_range(g, a, b, screen, draw);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            let a = self.solidsegs[next].1 + 1;
            self.store_wall_range(g, a, last, screen, draw);
            self.solidsegs[start].1 = last;
        }
        if next != start {
            self.solidsegs.drain(start + 1..=next);
        }
    }

    fn clip_pass(&mut self, g: &Game, first: i32, last: i32, screen: &mut [u8], draw: bool) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, first, last, screen, draw);
                return;
            }
            let e = self.solidsegs[start].0 - 1;
            self.store_wall_range(g, first, e, screen, draw);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let (a, b) = (self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            self.store_wall_range(g, a, b, screen, draw);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, a, last, screen, draw);
    }

    fn scale_from_global_angle(&self, visangle: Angle) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.cam.angle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(self.s.rw_normalangle));
        let sinea = sin_a(anglea);
        let sineb = sin_a(angleb);
        let num = fixed_mul(self.projection, sineb) << (self.cfg.d - 1);
        let den = fixed_mul(self.s.rw_distance, sinea);
        if den > num >> 16 {
            fixed_div(num, den).clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    fn light_index(&self, lightlevel: i32, extra: i32) -> usize {
        ((lightlevel >> 4) + extra).clamp(0, 15) as usize
    }

    fn store_wall_range(&mut self, g: &Game, start: i32, stop: i32, screen: &mut [u8], draw: bool) {
        if !self.cfg.variant && self.drawsegs_count == MAXDRAWSEGS {
            return;
        }
        self.drawsegs_count += 1;
        let seg = &g.segs[self.s.curline];
        self.seen.push(seg.linedef);
        if !draw {
            return;
        }
        let side = &g.sides[seg.sidedef];
        let line = &g.lines[seg.linedef];
        let fs = &g.sectors[seg.frontsector];
        let v1 = g.vertexes[seg.v1];
        let v2 = g.vertexes[seg.v2];
        let viewz = self.cam.z;
        let sky = g.res.skyflatnum;
        let s = &mut self.s;
        s.rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (s.rw_normalangle.wrapping_sub(s.rw_angle1) as i32).unsigned_abs();
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = point_to_dist(self.cam.x, self.cam.y, v1.x, v1.y);
        s.rw_distance = fixed_mul(hyp, sin_a(distangle));
        s.rw_x = start;
        s.rw_stopx = stop + 1;
        let mut ds = DrawSeg {
            curline: s.curline,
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
        let sc1 = self.scale_from_global_angle(self.cam.angle.wrapping_add(self.xtoviewangle[start as usize]));
        self.s.rw_scale = sc1;
        ds.scale1 = sc1;
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.cam.angle.wrapping_add(self.xtoviewangle[stop as usize]));
            ds.scalestep = (ds.scale2 - sc1) / (stop - start);
            self.s.rw_scalestep = ds.scalestep;
        } else {
            ds.scale2 = ds.scale1;
            self.s.rw_scalestep = 0; // unused for single column (kept as in original: stale)
        }
        let tt = &g.texturetranslation;
        let res = &g.res;
        let texh = |t: i32| -> Fixed { res.textures[t as usize].height << FRACBITS };
        let s = &mut self.s;
        s.worldtop = fs.ceilingheight - viewz;
        s.worldbottom = fs.floorheight - viewz;
        s.midtexture = 0;
        s.toptexture = 0;
        s.bottomtexture = 0;
        s.maskedtexture = false;
        match seg.backsector {
            None => {
                s.midtexture = tt[side.midtexture as usize];
                s.midheight = texh(s.midtexture);
                s.markfloor = true;
                s.markceiling = true;
                if line.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = fs.floorheight + texh(side.midtexture);
                    s.rw_midtexturemid = vtop - viewz;
                } else {
                    s.rw_midtexturemid = s.worldtop;
                }
                s.rw_midtexturemid += side.rowoffset;
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::ScreenH;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = MAXINT;
                ds.tsilheight = MININT;
            }
            Some(b) => {
                let bs = &g.sectors[b];
                if fs.floorheight > bs.floorheight {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = fs.floorheight;
                } else if bs.floorheight > viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = MAXINT;
                }
                if fs.ceilingheight < bs.ceilingheight {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = fs.ceilingheight;
                } else if bs.ceilingheight < viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = MININT;
                }
                if bs.ceilingheight <= fs.floorheight {
                    ds.sprbottomclip = Clip::NegOne;
                    ds.bsilheight = MAXINT;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if bs.floorheight >= fs.ceilingheight {
                    ds.sprtopclip = Clip::ScreenH;
                    ds.tsilheight = MININT;
                    ds.silhouette |= SIL_TOP;
                }
                s.worldhigh = bs.ceilingheight - viewz;
                s.worldlow = bs.floorheight - viewz;
                if fs.ceilingpic == sky && bs.ceilingpic == sky {
                    s.worldtop = s.worldhigh;
                }
                s.markfloor = s.worldlow != s.worldbottom || bs.floorpic != fs.floorpic || bs.lightlevel != fs.lightlevel;
                s.markceiling =
                    s.worldhigh != s.worldtop || bs.ceilingpic != fs.ceilingpic || bs.lightlevel != fs.lightlevel;
                if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
                    s.markceiling = true;
                    s.markfloor = true;
                }
                if s.worldhigh < s.worldtop {
                    s.toptexture = tt[side.toptexture as usize];
                    s.topheight = texh(s.toptexture);
                    if line.flags & ML_DONTPEGTOP != 0 {
                        s.rw_toptexturemid = s.worldtop;
                    } else {
                        let vtop = bs.ceilingheight + texh(side.toptexture);
                        s.rw_toptexturemid = vtop - viewz;
                    }
                }
                if s.worldlow > s.worldbottom {
                    s.bottomtexture = tt[side.bottomtexture as usize];
                    s.bottomheight = texh(s.bottomtexture);
                    s.rw_bottomtexturemid =
                        if line.flags & ML_DONTPEGBOTTOM != 0 { s.worldtop } else { s.worldlow };
                }
                s.rw_toptexturemid += side.rowoffset;
                s.rw_bottomtexturemid += side.rowoffset;
                if side.midtexture != 0 {
                    s.maskedtexture = true;
                    let base = self.openings.len() as isize - s.rw_x as isize;
                    s.maskedcol = base;
                    ds.maskedtexturecol = Some(base);
                    let n = (s.rw_stopx - s.rw_x) as usize;
                    self.openings.resize(self.openings.len() + n, 0);
                }
            }
        }
        let s = &mut self.s;
        s.segtextured = s.midtexture != 0 || s.toptexture != 0 || s.bottomtexture != 0 || s.maskedtexture;
        if s.segtextured {
            let mut offsetangle = s.rw_normalangle.wrapping_sub(s.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            s.rw_offset = fixed_mul(hyp, sin_a(offsetangle));
            if s.rw_normalangle.wrapping_sub(s.rw_angle1) < ANG180 {
                s.rw_offset = -s.rw_offset;
            }
            s.rw_offset += side.textureoffset + seg.offset;
            s.rw_centerangle = ANG90.wrapping_add(self.cam.angle).wrapping_sub(s.rw_normalangle);
            let mut ln = (fs.lightlevel >> 4) + self.cam.extralight;
            if v1.y == v2.y {
                ln -= 1;
            } else if v1.x == v2.x {
                ln += 1;
            }
            s.walllights = ln.clamp(0, 15) as usize;
        }
        if fs.floorheight >= viewz {
            s.markfloor = false;
        }
        if fs.ceilingheight <= viewz && fs.ceilingpic != sky {
            s.markceiling = false;
        }
        s.worldtop >>= 4;
        s.worldbottom >>= 4;
        s.topstep = fixed_mul(s.rw_scalestep, s.worldtop).wrapping_neg();
        s.topfrac = (self.centeryfrac >> 4) - fixed_mul(s.worldtop, s.rw_scale);
        s.bottomstep = fixed_mul(s.rw_scalestep, s.worldbottom).wrapping_neg();
        s.bottomfrac = (self.centeryfrac >> 4) - fixed_mul(s.worldbottom, s.rw_scale);
        if seg.backsector.is_some() {
            s.worldhigh >>= 4;
            s.worldlow >>= 4;
            if s.worldhigh < s.worldtop {
                s.pixhigh = (self.centeryfrac >> 4) - fixed_mul(s.worldhigh, s.rw_scale);
                s.pixhighstep = fixed_mul(s.rw_scalestep, s.worldhigh).wrapping_neg();
            }
            if s.worldlow > s.worldbottom {
                s.pixlow = (self.centeryfrac >> 4) - fixed_mul(s.worldlow, s.rw_scale);
                s.pixlowstep = fixed_mul(s.rw_scalestep, s.worldlow).wrapping_neg();
            }
        }
        let (rx, rs) = (self.s.rw_x, self.s.rw_stopx);
        if self.s.markceiling {
            if let Some(cp) = self.s.ceilingplane {
                self.s.ceilingplane = Some(self.check_plane(cp, rx, rs - 1));
            }
        }
        if self.s.markfloor {
            if let Some(fp) = self.s.floorplane {
                self.s.floorplane = Some(self.check_plane(fp, rx, rs - 1));
            }
        }
        self.render_seg_loop(g, screen);
        let n = (rs - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || self.s.maskedtexture) && matches!(ds.sprtopclip, Clip::None) {
            let base = self.openings.len();
            for x in start..rs {
                self.openings.push(self.ceilingclip[x as usize]);
            }
            let _ = n;
            ds.sprtopclip = Clip::Open(base as isize - start as isize);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || self.s.maskedtexture) && matches!(ds.sprbottomclip, Clip::None) {
            let base = self.openings.len();
            for x in start..rs {
                self.openings.push(self.floorclip[x as usize]);
            }
            ds.sprbottomclip = Clip::Open(base as isize - start as isize);
        }
        if self.s.maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }
        if self.s.maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }
        self.drawsegs.push(ds);
    }

    fn render_seg_loop(&mut self, g: &Game, screen: &mut [u8]) {
        let h = self.cfg.h;
        let mut s = self.s;
        while s.rw_x < s.rw_stopx {
            let x = s.rw_x as usize;
            let cc = self.ceilingclip[x] as i32;
            let fc = self.floorclip[x] as i32;
            let mut yl = (s.topfrac + HEIGHTUNIT - 1) >> HEIGHTBITS;
            if yl < cc + 1 {
                yl = cc + 1;
            }
            if s.markceiling {
                let top = cc + 1;
                let mut bottom = yl - 1;
                if bottom >= fc {
                    bottom = fc - 1;
                }
                if top <= bottom {
                    if let Some(cp) = s.ceilingplane {
                        self.visplanes[cp].top[x + 1] = top as u16;
                        self.visplanes[cp].bottom[x + 1] = bottom as u16;
                    }
                }
            }
            let mut yh = s.bottomfrac >> HEIGHTBITS;
            if yh >= fc {
                yh = fc - 1;
            }
            if s.markfloor {
                let mut top = yh + 1;
                let bottom = fc - 1;
                if top <= cc {
                    top = cc + 1;
                }
                if top <= bottom {
                    if let Some(fp) = s.floorplane {
                        self.visplanes[fp].top[x + 1] = top as u16;
                        self.visplanes[fp].bottom[x + 1] = bottom as u16;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0usize;
            let mut iscale = 0;
            if s.segtextured {
                let angle = (s.rw_centerangle.wrapping_add(self.xtoviewangle[x]) >> ANGLETOFINESHIFT) as i64;
                texturecolumn = (s.rw_offset - fixed_mul(tan_raw(angle), s.rw_distance)) >> FRACBITS;
                let mut index = ((s.rw_scale as u32) >> (12 + self.cfg.light_shift)) as usize;
                if index >= 48 {
                    index = 47;
                }
                cmap = self.scalelight[s.walllights][index] as usize;
                iscale = (0xffff_ffffu32 / (s.rw_scale as u32)) as i32;
            }
            let depth = if self.cfg.variant { self.wall_depth(s.rw_scale) } else { 0 };
            if s.midtexture != 0 {
                self.wall_column(g, screen, x as i32, yl, yh, s.rw_midtexturemid, iscale, s.midtexture, texturecolumn, cmap, depth);
                self.ceilingclip[x] = h as i16;
                self.floorclip[x] = -1;
            } else {
                if s.toptexture != 0 {
                    let mut mid = s.pixhigh >> HEIGHTBITS;
                    s.pixhigh += s.pixhighstep;
                    if mid >= fc {
                        mid = fc - 1;
                    }
                    if mid >= yl {
                        self.wall_column(g, screen, x as i32, yl, mid, s.rw_toptexturemid, iscale, s.toptexture, texturecolumn, cmap, depth);
                        self.ceilingclip[x] = mid as i16;
                    } else {
                        self.ceilingclip[x] = (yl - 1) as i16;
                    }
                } else if s.markceiling {
                    self.ceilingclip[x] = (yl - 1) as i16;
                }
                if s.bottomtexture != 0 {
                    let mut mid = (s.pixlow + HEIGHTUNIT - 1) >> HEIGHTBITS;
                    s.pixlow += s.pixlowstep;
                    let cc2 = self.ceilingclip[x] as i32;
                    if mid <= cc2 {
                        mid = cc2 + 1;
                    }
                    if mid <= yh {
                        self.wall_column(g, screen, x as i32, mid, yh, s.rw_bottomtexturemid, iscale, s.bottomtexture, texturecolumn, cmap, depth);
                        self.floorclip[x] = mid as i16;
                    } else {
                        self.floorclip[x] = (yh + 1) as i16;
                    }
                } else if s.markfloor {
                    self.floorclip[x] = (yh + 1) as i16;
                }
                if s.maskedtexture {
                    let i = (s.maskedcol + x as isize) as usize;
                    self.openings[i] = texturecolumn as i16;
                }
            }
            s.rw_scale = s.rw_scale.wrapping_add(s.rw_scalestep);
            s.topfrac = s.topfrac.wrapping_add(s.topstep);
            s.bottomfrac = s.bottomfrac.wrapping_add(s.bottomstep);
            s.rw_x += 1;
        }
        self.s = s;
    }

    #[inline]
    fn wall_depth(&self, scale: Fixed) -> u32 {
        let sc = (scale as u32).max(1) as u64;
        let d = ((self.projection as u64) << 16) / sc;
        (d.min(u32::MAX as u64 - 2) as u32) & !1
    }

    fn tex_column<'a>(&self, g: &'a Game, tex: i32, col: i32) -> (Src<'a>, bool) {
        let t = &g.res.textures[tex as usize];
        let c = (col & t.widthmask) as usize;
        let (buf, off) = &t.cols[c];
        (Src { buf: &buf[..], off: *off as isize }, t.composite[c])
    }

    #[allow(clippy::too_many_arguments)]
    fn wall_column(
        &mut self,
        g: &Game,
        screen: &mut [u8],
        x: i32,
        yl: i32,
        yh: i32,
        texturemid: Fixed,
        iscale: Fixed,
        tex: i32,
        col: i32,
        cmap: usize,
        depth: u32,
    ) {
        if yh < yl {
            return;
        }
        if !self.cfg.variant && (yl < 0 || yh >= 200) {
            fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let (src, _) = self.tex_column(g, tex, col);
        let cmap = self.colormap(g, cmap);
        let modv = if self.cfg.variant { g.res.textures[tex as usize].height.max(1) } else { 128 };
        self.draw_column(screen, x, yl, yh, texturemid, iscale, src, cmap, modv, depth);
    }

    #[inline]
    fn colormap<'a>(&self, g: &'a Game, cmap: usize) -> &'a [u8] {
        let m = if self.cam.fixedcolormap != 0 { self.cam.fixedcolormap as usize } else { cmap };
        &g.res.colormaps[m * 256..m * 256 + 256]
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_column(
        &mut self,
        screen: &mut [u8],
        x: i32,
        yl: i32,
        yh: i32,
        texturemid: Fixed,
        iscale: Fixed,
        src: Src,
        cmap: &[u8],
        modv: i32,
        depth: u32,
    ) {
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let sw = self.cfg.sw;
        let mut p = self.pix(x, yl);
        let w = self.cfg.w as usize;
        for y in yl..=yh {
            let row = if modv == 128 { (frac >> 16) & 127 } else { (frac >> 16).rem_euclid(modv) };
            let c = cmap[src.at(row as isize) as usize];
            screen[p] = c;
            if self.cfg.d == 2 {
                screen[p + 1] = c;
            }
            if self.cfg.variant {
                self.zbuf[y as usize * w + x as usize] = depth;
            }
            p += sw;
            frac = frac.wrapping_add(iscale);
        }
    }

    fn draw_planes(&mut self, g: &Game, screen: &mut [u8]) {
        let sky = g.res.skyflatnum;
        for i in 0..self.numvisplanes {
            let (minx, maxx) = (self.visplanes[i].minx, self.visplanes[i].maxx);
            if minx > maxx {
                continue;
            }
            if self.visplanes[i].picnum == sky {
                let iscale = self.pspriteiscale >> (self.cfg.d - 1);
                let tex = g.skytexture;
                let modv = if self.cfg.variant { g.res.textures[tex as usize].height.max(1) } else { 128 };
                let cm = &g.res.colormaps[0..256];
                for x in minx..=maxx {
                    let t = self.visplanes[i].top[(x + 1) as usize] as i32;
                    let b = self.visplanes[i].bottom[(x + 1) as usize] as i32;
                    if t == NOPLANE as i32 || t > b {
                        continue;
                    }
                    if !self.cfg.variant && (t < 0 || b >= 200) {
                        fatal("R_DrawColumn: sky");
                    }
                    let angle = self.cam.angle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                    let (src, _) = self.tex_column(g, tex, angle as i32);
                    self.draw_column(screen, x, t, b, 100 * FRACUNIT, iscale, src, cm, modv, u32::MAX - 1);
                }
                continue;
            }
            let pic = g.flattranslation[self.visplanes[i].picnum as usize];
            let flat = g.res.flat_data(pic);
            let planeheight = (self.visplanes[i].height - self.cam.z).wrapping_abs();
            let light = self.light_index(self.visplanes[i].lightlevel, self.cam.extralight);
            let top = std::mem::take(&mut self.visplanes[i].top);
            let mut topv = top;
            let bottom = std::mem::take(&mut self.visplanes[i].bottom);
            topv[(maxx + 2) as usize] = NOPLANE;
            topv[minx as usize] = NOPLANE;
            let stop = maxx + 1;
            for x in minx..=stop {
                let (mut t1, mut b1) = (topv[x as usize] as i32, bottom[x as usize] as i32);
                let (mut t2, mut b2) = (topv[(x + 1) as usize] as i32, bottom[(x + 1) as usize] as i32);
                if x == stop {
                    t2 = NOPLANE as i32;
                    b2 = 0;
                }
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(g, screen, flat, planeheight, light, t1, self.spanstart[t1 as usize], x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(g, screen, flat, planeheight, light, b1, self.spanstart[b1 as usize], x - 1);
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
            self.visplanes[i].top = topv;
            self.visplanes[i].bottom = bottom;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn map_plane(&mut self, g: &Game, screen: &mut [u8], flat: &[u8], planeheight: Fixed, light: usize, y: i32, x1: i32, x2: i32) {
        let distance = fixed_mul(planeheight, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = self.cam.angle.wrapping_add(self.xtoviewangle[x1 as usize]);
        let xfrac = self.cam.x.wrapping_add(fixed_mul(cos_a(angle), length));
        let yfrac = self.cam.y.wrapping_neg().wrapping_sub(fixed_mul(sin_a(angle), length));
        let cmapn = {
            let mut index = ((distance as u32) >> 20) as usize;
            if index >= 128 {
                index = 127;
            }
            self.zlight[light][index] as usize
        };
        let cmap = self.colormap(g, cmapn);
        let pack = |a: Fixed, b: Fixed| -> u32 { (((a >> 6) as u32 & 0xffff) << 16) | ((b >> 6) as u32 & 0xffff) };
        let mut n = pack(xfrac, yfrac);
        let step = pack(xstep, ystep);
        let mut p = self.pix(x1, y);
        let w = self.cfg.w as usize;
        let depth = (distance as u32).min(u32::MAX - 3) | 1;
        for x in x1..=x2 {
            let spot = ((n >> 10) & 63) * 64 + (n >> 26);
            let c = cmap[*flat.get(spot as usize).unwrap_or(&0) as usize];
            screen[p] = c;
            if self.cfg.d == 2 {
                screen[p + 1] = c;
            }
            if self.cfg.variant {
                self.zbuf[y as usize * w + x as usize] = depth;
            }
            p += self.cfg.d as usize;
            n = n.wrapping_add(step);
        }
    }

    // ---------------- sprites ----------------

    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_done[sec] {
            return;
        }
        self.sector_done[sec] = true;
        let light = self.light_index(g.sectors[sec].lightlevel, self.cam.extralight);
        let mut t = g.sectors[sec].thinglist;
        while t != NIL {
            self.project_sprite(g, t, light);
            t = g.mobjs[t as usize].snext;
        }
    }

    fn sprite_lump(&self, g: &Game, sprite: i32, frame: i32, rot: usize) -> (i32, bool) {
        let sd = match g.res.sprites.get(sprite as usize) {
            Some(s) => s,
            None => fatal(&format!("R_ProjectSprite: invalid sprite number {}", sprite)),
        };
        let f = match sd.frames.get((frame & FF_FRAMEMASK) as usize) {
            Some(f) => f,
            None => fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", sprite, frame)),
        };
        if f.rotate {
            (f.lump[rot], f.flip[rot])
        } else {
            (f.lump[0], f.flip[0])
        }
    }

    fn project_sprite(&mut self, g: &Game, id: MobjId, light: usize) {
        let th = &g.mobjs[id as usize];
        let tr_x = th.x.wrapping_sub(self.cam.x);
        let tr_y = th.y.wrapping_sub(self.cam.y);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let ang = self.point_to_angle(th.x, th.y);
        let rot = (ang.wrapping_sub(th.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
        let (lump, flip) = self.sprite_lump(g, th.sprite, th.frame, rot);
        let res = &g.res;
        tx = tx.wrapping_sub(res.spriteoffset[lump as usize]);
        let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS;
        if x1 > self.cfg.w {
            return;
        }
        tx = tx.wrapping_add(res.spritewidth[lump as usize]);
        let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if !self.cfg.variant && self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let d = self.cfg.d;
        let mut vis = VisSprite {
            x1: x1.max(0),
            x2: x2.min(self.cfg.w - 1),
            gx: th.x,
            gy: th.y,
            gz: th.z,
            gzt: th.z.wrapping_add(res.spritetopoffset[lump as usize]),
            startfrac: 0,
            scale: xscale << (d - 1),
            xiscale: 0,
            texturemid: 0,
            patch: lump,
            colormap: 0,
            mobjflags: th.flags,
            depth: tz,
            radius: th.radius,
            mobj: id,
        };
        vis.texturemid = vis.gzt.wrapping_sub(self.cam.z);
        let iscale = fixed_div(FRACUNIT, xscale);
        if flip {
            vis.startfrac = res.spritewidth[lump as usize] - 1;
            vis.xiscale = -iscale;
        } else {
            vis.xiscale = iscale;
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        vis.colormap = if th.flags & MF_SHADOW != 0 {
            -1
        } else if self.cam.fixedcolormap != 0 {
            self.cam.fixedcolormap
        } else if th.frame & FF_FULLBRIGHT != 0 {
            0
        } else {
            let mut index = ((xscale as u32) >> (12 - (d as u32 - 1) + self.cfg.light_shift)) as usize;
            if index >= 48 {
                index = 47;
            }
            self.scalelight[light][index] as i32
        };
        self.vissprites.push(vis);
    }

    fn clip_val(&self, c: Clip, x: i32) -> i32 {
        match c {
            Clip::None => -2,
            Clip::ScreenH => self.cfg.h,
            Clip::NegOne => -1,
            Clip::Open(b) => self.openings[(b + x as isize) as usize] as i32,
        }
    }

    fn draw_masked(&mut self, g: &Game, screen: &mut [u8]) {
        // stable sort by scale, smallest first
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        if self.cfg.variant {
            for i in (0..self.drawsegs.len()).rev() {
                if self.drawsegs[i].maskedtexturecol.is_some() {
                    let (a, b) = (self.drawsegs[i].x1, self.drawsegs[i].x2);
                    self.render_masked_seg_range(g, screen, i, a, b);
                }
            }
            let body = self.cam.body;
            let mut last = None;
            for &i in &order {
                let v = self.vissprites[i];
                if let Some((m, mode)) = body {
                    if v.mobj == m {
                        last = Some((v, mode));
                        continue;
                    }
                }
                self.draw_vis_sprite_z(g, screen, &v, 0);
            }
            if let Some((v, mode)) = last {
                if mode < 2 {
                    self.draw_vis_sprite_z(g, screen, &v, 1 + mode);
                }
            }
            return;
        }
        for &i in &order {
            let v = self.vissprites[i];
            self.draw_sprite(g, screen, &v);
        }
        for i in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[i].maskedtexturecol.is_some() {
                let (a, b) = (self.drawsegs[i].x1, self.drawsegs[i].x2);
                self.render_masked_seg_range(g, screen, i, a, b);
            }
        }
        if let Some(p) = self.cam.psprites {
            self.draw_player_sprites(g, screen, p);
        }
    }

    fn draw_sprite(&mut self, g: &Game, screen: &mut [u8], spr: &VisSprite) {
        let n = (spr.x2 - spr.x1 + 1).max(0) as usize;
        let mut clipbot = vec![-2i32; n];
        let mut cliptop = vec![-2i32; n];
        for di in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[di];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol.is_none()) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && !seg_side(g, spr.gx, spr.gy, ds.curline)) {
                if ds.maskedtexturecol.is_some() {
                    self.render_masked_seg_range(g, screen, di, r1, r2);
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
            for r in r1..=r2 {
                let i = (r - spr.x1) as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[i] == -2 {
                    clipbot[i] = self.clip_val(ds.sprbottomclip, r);
                }
                if sil & SIL_TOP != 0 && cliptop[i] == -2 {
                    cliptop[i] = self.clip_val(ds.sprtopclip, r);
                }
            }
        }
        for i in 0..n {
            if clipbot[i] == -2 {
                clipbot[i] = self.cfg.h;
            }
            if cliptop[i] == -2 {
                cliptop[i] = -1;
            }
        }
        self.draw_vis_sprite(g, screen, spr, &cliptop, &clipbot, spr.x1);
    }

    fn sprite_patch_data<'a>(&self, g: &'a Game, lump: i32) -> &'a Arc<Vec<u8>> {
        let l = g.res.firstspritelump + lump as usize;
        g.wad.lump_padded(l)
    }

    fn draw_vis_sprite(&mut self, g: &Game, screen: &mut [u8], vis: &VisSprite, ctop: &[i32], cbot: &[i32], cbase: i32) {
        let data = self.sprite_patch_data(g, vis.patch).clone();
        let width = rd16(&data, 0);
        let iscale = vis.xiscale.wrapping_abs() >> (self.cfg.d - 1);
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let mut frac = vis.startfrac;
        let trans = if vis.colormap >= 0 && vis.mobjflags & MF_TRANSLATION != 0 {
            Some(((vis.mobjflags & MF_TRANSLATION) >> 26) as usize - 1)
        } else {
            None
        };
        for x in vis.x1..=vis.x2 {
            let tc = frac >> FRACBITS;
            if tc < 0 || tc >= width {
                fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let colofs = rd32u(&data, 8 + tc as usize * 4);
            let i = (x - cbase) as usize;
            self.draw_masked_column(
                screen,
                &data,
                colofs as isize,
                x,
                sprtopscreen,
                spryscale,
                vis.texturemid,
                iscale,
                ctop[i],
                cbot[i],
                vis.colormap,
                trans,
                false,
                g,
            );
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(
        &mut self,
        screen: &mut [u8],
        data: &[u8],
        mut pos: isize,
        x: i32,
        sprtopscreen: Fixed,
        spryscale: Fixed,
        texturemid: Fixed,
        iscale: Fixed,
        ctop: i32,
        cbot: i32,
        colormap: i32,
        trans: Option<usize>,
        composite_stop: bool,
        g: &Game,
    ) {
        let src = Src { buf: data, off: 0 };
        loop {
            if composite_stop && (pos < 0 || pos as usize >= data.len()) {
                break;
            }
            let topdelta = src.at(pos);
            if topdelta == 0xff {
                break;
            }
            let length = src.at(pos + 1) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= cbot {
                yh = cbot - 1;
            }
            if yl <= ctop {
                yl = ctop + 1;
            }
            if yl <= yh {
                let tm = texturemid.wrapping_sub((topdelta as i32) << FRACBITS);
                let s = Src { buf: data, off: pos + 3 };
                if colormap < 0 {
                    self.fuzz_column(g, screen, x, yl, yh);
                } else {
                    if !self.cfg.variant && (yl < 0 || yh >= 200) {
                        fatal("R_DrawColumn: masked");
                    }
                    let cm = &g.res.colormaps[colormap as usize * 256..colormap as usize * 256 + 256];
                    let mut frac = tm.wrapping_add((yl - self.centery).wrapping_mul(iscale));
                    let mut p = self.pix(x, yl);
                    for _ in yl..=yh {
                        let c = match trans {
                            Some(t) => cm[self.translations[t][s.at((frac >> 16) as isize) as usize] as usize],
                            None => cm[s.at(((frac >> 16) & 127) as isize) as usize],
                        };
                        screen[p] = c;
                        if self.cfg.d == 2 {
                            screen[p + 1] = c;
                        }
                        p += self.cfg.sw;
                        frac = frac.wrapping_add(iscale);
                    }
                }
            }
            pos += length as isize + 4;
        }
    }

    fn fuzz_column(&mut self, g: &Game, screen: &mut [u8], x: i32, mut yl: i32, mut yh: i32) {
        if yl == 0 {
            yl = 1;
        }
        if yh == self.cfg.h - 1 {
            yh = self.cfg.h - 2;
        }
        if yh < yl {
            return;
        }
        let cm = &g.res.colormaps[6 * 256..7 * 256];
        let sw = self.cfg.sw as isize;
        let mut p = self.pix(x, yl) as isize;
        for _ in yl..=yh {
            let off = FUZZ[self.fuzzpos] as isize * sw;
            screen[p as usize] = cm[screen[(p + off) as usize] as usize];
            if self.cfg.d == 2 {
                screen[p as usize + 1] = cm[screen[(p + 1 + off) as usize] as usize];
            }
            self.fuzzpos += 1;
            if self.fuzzpos == 50 {
                self.fuzzpos = 0;
            }
            p += sw;
        }
    }

    fn render_masked_seg_range(&mut self, g: &Game, screen: &mut [u8], di: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[di];
        let seg = &g.segs[ds.curline];
        let fs = &g.sectors[seg.frontsector];
        let bs = &g.sectors[seg.backsector.unwrap_or(seg.frontsector)];
        let side = &g.sides[seg.sidedef];
        let line = &g.lines[seg.linedef];
        let texnum = g.texturetranslation[side.midtexture as usize];
        let v1 = g.vertexes[seg.v1];
        let v2 = g.vertexes[seg.v2];
        let mut ln = (fs.lightlevel >> 4) + self.cam.extralight;
        if v1.y == v2.y {
            ln -= 1;
        } else if v1.x == v2.x {
            ln += 1;
        }
        let walllights = ln.clamp(0, 15) as usize;
        let base = ds.maskedtexturecol.unwrap();
        let step = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(step));
        let tex = &g.res.textures[texnum as usize];
        let mut tm = if line.flags & ML_DONTPEGBOTTOM != 0 {
            fs.floorheight.max(bs.floorheight).wrapping_add(tex.height << FRACBITS).wrapping_sub(self.cam.z)
        } else {
            fs.ceilingheight.min(bs.ceilingheight).wrapping_sub(self.cam.z)
        };
        tm = tm.wrapping_add(side.rowoffset);
        for x in x1..=x2 {
            let oi = (base + x as isize) as usize;
            let col = self.openings[oi];
            if col != i16::MAX {
                let cmapn = if self.cam.fixedcolormap != 0 {
                    self.cam.fixedcolormap
                } else {
                    let mut index = ((spryscale as u32) >> (12 + self.cfg.light_shift)) as usize;
                    if index >= 48 {
                        index = 47;
                    }
                    self.scalelight[walllights][index] as i32
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(tm, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                let c = (col as i32 & tex.widthmask) as usize;
                let (buf, off) = &tex.cols[c];
                let composite = tex.composite[c];
                let ctop = self.clip_val(ds.sprtopclip, x);
                let cbot = self.clip_val(ds.sprbottomclip, x);
                if !(composite && *off < 3) {
                    let depth = if self.cfg.variant { self.wall_depth(spryscale) } else { 0 };
                    if self.cfg.variant {
                        self.masked_column_z(g, screen, &buf[..], *off as isize - 3, x, sprtopscreen, spryscale, tm, iscale, ctop, cbot, cmapn, None, depth, 0, composite);
                    } else {
                        let data = buf.clone();
                        self.draw_masked_column(screen, &data, *off as isize - 3, x, sprtopscreen, spryscale, tm, iscale, ctop, cbot, cmapn, None, composite, g);
                    }
                }
                self.openings[oi] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(step);
        }
    }

    fn draw_player_sprites(&mut self, g: &Game, screen: &mut [u8], pn: usize) {
        let pl = &g.players[pn];
        let mo = match pl.mo {
            Some(m) => &g.mobjs[m as usize],
            None => return,
        };
        let sec = g.subsectors[mo.subsector].sector;
        let light = self.light_index(g.sectors[sec].lightlevel, self.cam.extralight);
        let w = self.cfg.w as usize;
        let ctop = vec![-1i32; w];
        let cbot = vec![self.cfg.h; w];
        for psp in pl.psprites.iter() {
            if psp.state == 0 {
                continue;
            }
            let st = &g.d.states[psp.state as usize];
            let (lump, flip) = self.sprite_lump(g, st.sprite, st.frame, 0);
            let res = &g.res;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(res.spriteoffset[lump as usize]);
            let x1 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS;
            if x1 > self.cfg.w {
                continue;
            }
            tx = tx.wrapping_add(res.spritewidth[lump as usize]);
            let x2 = ((self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vis = VisSprite {
                x1: x1.max(0),
                x2: x2.min(self.cfg.w - 1),
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac: 0,
                scale: self.pspritescale << (self.cfg.d - 1),
                xiscale: 0,
                texturemid: (100 << FRACBITS) + FRACUNIT / 2 - (psp.sy - res.spritetopoffset[lump as usize]),
                patch: lump,
                colormap: 0,
                mobjflags: 0,
                depth: 0,
                radius: 0,
                mobj: NIL,
            };
            if flip {
                vis.xiscale = -self.pspriteiscale;
                vis.startfrac = res.spritewidth[lump as usize] - 1;
            } else {
                vis.xiscale = self.pspriteiscale;
            }
            if vis.x1 > x1 {
                vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
            }
            let inv = pl.powers[PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                -1
            } else if self.cam.fixedcolormap != 0 {
                self.cam.fixedcolormap
            } else if st.frame & FF_FULLBRIGHT != 0 {
                0
            } else {
                self.scalelight[light][47] as i32
            };
            self.draw_vis_sprite(g, screen, &vis, &ctop, &cbot, 0);
        }
    }

    // ---------------- variant (depth tested) sprites ----------------

    /// mode 0 normal, 1 viewed body (chessboard where hidden), 2 chessboard always
    fn draw_vis_sprite_z(&mut self, g: &Game, screen: &mut [u8], vis: &VisSprite, mode: u8) {
        let data = self.sprite_patch_data(g, vis.patch).clone();
        let width = rd16(&data, 0);
        let iscale = vis.xiscale.wrapping_abs();
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let mut frac = vis.startfrac;
        let trans = if vis.colormap >= 0 && vis.mobjflags & MF_TRANSLATION != 0 {
            Some(((vis.mobjflags & MF_TRANSLATION) >> 26) as usize - 1)
        } else {
            None
        };
        let depth = ((vis.depth as u32) & !1).max(2);
        let h = self.cfg.h;
        for x in vis.x1..=vis.x2 {
            let tc = frac >> FRACBITS;
            frac = frac.wrapping_add(vis.xiscale);
            if tc < 0 || tc >= width {
                continue;
            }
            let colofs = rd32u(&data, 8 + tc as usize * 4);
            self.masked_column_z(g, screen, &data, colofs as isize, x, sprtopscreen, spryscale, vis.texturemid, iscale, -1, h, vis.colormap, trans, depth, mode + 10, false);
        }
    }

    /// Draws a column with strips, testing and writing the depth buffer.
    /// mode: 0 masked wall, 10 sprite, 11 viewed body, 12 chessboard body
    #[allow(clippy::too_many_arguments)]
    fn masked_column_z(
        &mut self,
        g: &Game,
        screen: &mut [u8],
        data: &[u8],
        mut pos: isize,
        x: i32,
        sprtopscreen: Fixed,
        spryscale: Fixed,
        texturemid: Fixed,
        iscale: Fixed,
        ctop: i32,
        cbot: i32,
        colormap: i32,
        trans: Option<usize>,
        depth: u32,
        mode: u8,
        composite_stop: bool,
    ) {
        let src = Src { buf: data, off: 0 };
        let w = self.cfg.w as usize;
        let lenient: u32 = 24 << 16;
        loop {
            if composite_stop && (pos < 0 || pos as usize >= data.len()) {
                break;
            }
            let topdelta = src.at(pos);
            if topdelta == 0xff {
                break;
            }
            let length = src.at(pos + 1) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            yh = yh.min(cbot - 1).min(self.cfg.h - 1);
            yl = yl.max(ctop + 1).max(0);
            if yl <= yh {
                let tm = texturemid.wrapping_sub((topdelta as i32) << FRACBITS);
                let s = Src { buf: data, off: pos + 3 };
                let cm6 = &g.res.colormaps[6 * 256..7 * 256];
                let cm = if colormap >= 0 { &g.res.colormaps[colormap as usize * 256..colormap as usize * 256 + 256] } else { cm6 };
                let mut frac = tm.wrapping_add((yl - self.centery).wrapping_mul(iscale));
                let mut p = self.pix(x, yl);
                for y in yl..=yh {
                    let zi = y as usize * w + x as usize;
                    let zb = self.zbuf[zi];
                    let visible = if mode >= 10 && zb & 1 == 1 {
                        depth < zb.saturating_add(lenient)
                    } else {
                        depth < zb
                    };
                    let chess = (x + y) & 1 == 0;
                    let draw = match mode {
                        11 => visible || chess,
                        12 => chess,
                        _ => visible,
                    };
                    if draw {
                        if colormap < 0 {
                            screen[p] = cm6[screen[p] as usize];
                        } else {
                            let c = match trans {
                                Some(t) => cm[self.translations[t][s.at((frac >> 16) as isize) as usize] as usize],
                                None => cm[s.at(((frac >> 16) & 127) as isize) as usize],
                            };
                            screen[p] = c;
                            self.zbuf[zi] = depth;
                        }
                    }
                    p += self.cfg.sw;
                    frac = frac.wrapping_add(iscale);
                }
            }
            pos += length as isize + 4;
        }
    }
}

#[inline]
fn rd16(d: &[u8], o: usize) -> i32 {
    if o + 2 > d.len() {
        return 0;
    }
    i16::from_le_bytes([d[o], d[o + 1]]) as i32
}
#[inline]
fn rd32u(d: &[u8], o: usize) -> u32 {
    if o + 4 > d.len() {
        return 0;
    }
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

const SIL_BOTH: i32 = 3;

/// R_PointOnSide for a node
pub fn node_side(x: Fixed, y: Fixed, node: &Node) -> usize {
    side_test(x, y, node.x, node.y, node.dx, node.dy)
}

fn side_test(x: Fixed, y: Fixed, lx: Fixed, ly: Fixed, ldx: Fixed, ldy: Fixed) -> usize {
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
    if (ldy ^ ldx ^ dx ^ dy) as u32 & 0x8000_0000 != 0 {
        if (ldy ^ dx) as u32 & 0x8000_0000 != 0 {
            return 1;
        }
        return 0;
    }
    let left = fixed_mul(ldy >> FRACBITS, dx);
    let right = fixed_mul(dy, ldx >> FRACBITS);
    if right < left {
        0
    } else {
        1
    }
}

/// R_PointOnSegSide: true = back side
fn seg_side(g: &Game, x: Fixed, y: Fixed, seg: usize) -> bool {
    let s = &g.segs[seg];
    let v1 = g.vertexes[s.v1];
    let v2 = g.vertexes[s.v2];
    side_test(x, y, v1.x, v1.y, v2.x.wrapping_sub(v1.x), v2.y.wrapping_sub(v1.y)) == 1
}
