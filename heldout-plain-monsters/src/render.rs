//! The software renderer (spec/09): 2D layer, BSP walk, walls, planes, sprites.
use crate::fixed::*;
use crate::game::*;
use crate::resource::{column_ofs, posts};
use crate::tables::*;
use crate::wad::i16at;

const MAXVISPLANES: usize = 128;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXOPENINGS: usize = 320 * 64;
const MAXSHORT: i16 = 0x7fff;
const SIL_BOTTOM: u8 = 1;
const SIL_TOP: u8 = 2;
/// Clip arrays are all slices of one pool of i16: two constant arrays, the two sprite clip
/// arrays, then the openings. A reference is the pool index of column 0.
const SCREENHEIGHT_ARRAY: i32 = 0;
const NEGONE_ARRAY: i32 = 320;
const CLIPBOT: i32 = 640;
const CLIPTOP: i32 = 960;
const OPENINGS: usize = 1280;

#[derive(Clone)]
struct VisPlane {
    height: i32,
    picnum: i32,
    light: i32,
    minx: i32,
    maxx: i32,
    top: [u8; 322], // index x + 1
    bottom: [u8; 322],
}
#[derive(Clone, Copy)]
struct DrawSeg {
    seg: usize,
    x1: i32,
    x2: i32,
    scale1: i32,
    scale2: i32,
    scalestep: i32,
    silhouette: u8,
    bsilheight: i32,
    tsilheight: i32,
    sprtopclip: Option<i32>,
    sprbottomclip: Option<i32>,
    maskedcol: Option<i32>,
}
#[derive(Clone, Copy)]
struct VisSprite {
    x1: i32,
    x2: i32,
    gx: i32,
    gy: i32,
    gz: i32,
    gzt: i32,
    startfrac: i32,
    scale: i32,
    xiscale: i32,
    texturemid: i32,
    patch: i32,
    /// colormap offset; None = fuzz
    colormap: Option<usize>,
    flags: i32,
}
#[derive(Clone, Copy)]
enum ColFunc {
    Base,
    Fuzz,
    Translated(usize),
}
#[derive(Default)]
pub struct Rend {
    pub screens: [Vec<u8>; 5],
    pub palette: usize,
    pub usegamma: usize,
    /// (frac, step) of the upper and lower wall edges
    pixhigh: (i32, i32),
    pixlow: (i32, i32),
    /// lines seen this frame (ML_MAPPED is set afterwards)
    mapped: Vec<usize>,
    fuzzpos: usize,
    // --- view size
    pub setblocks: i32,
    pub setdetail: i32,
    pub setsizeneeded: bool,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
    viewwidth: i32,
    detailshift: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: i32,
    centeryfrac: i32,
    projection: i32,
    pspritescale: i32,
    pspriteiscale: i32,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<u32>,
    clipangle: u32,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    scalelight: Vec<[usize; 48]>, // colormap offsets
    zlight: Vec<[usize; 128]>,
    // --- frame
    viewx: i32,
    viewy: i32,
    viewz: i32,
    viewangle: u32,
    viewcos: i32,
    viewsin: i32,
    extralight: i32,
    fixedcolormap: Option<usize>,
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    visplanes: Vec<VisPlane>,
    lastvisplane: usize,
    vissprites: Vec<VisSprite>,
    secseen: Vec<bool>,
    pool: Vec<i16>,
    lastopening: usize,
    floorclip: Vec<i32>,
    ceilingclip: Vec<i32>,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    rw_angle1: u32,
    rw_scalestep: i32,
    // --- planes
    basexscale: i32,
    baseyscale: i32,
    planeheight: i32,
    planelight: usize,
    spanstart: Vec<i32>,
    // --- column drawer
    colormap: usize,
    iscale: i32,
    texturemid: i32,
    sprtopscreen: i32,
    spryscale: i32,
    floorclip_ref: i32,
    ceilingclip_ref: i32,
}

impl Rend {
    pub fn new(blocks: i32, detail: i32) -> Rend {
        let mut r = Rend {
            screens: std::array::from_fn(|i| vec![0; if i == 4 { 320 * 32 } else { 64000 }]),
            setblocks: blocks,
            setdetail: detail,
            setsizeneeded: true,
            floorclip: vec![0; 320],
            ceilingclip: vec![0; 320],
            solidsegs: vec![(0, 0); 400],
            spanstart: vec![0; 256],
            pool: vec![0; OPENINGS + 4 * MAXOPENINGS],
            ..Default::default()
        };
        for i in 0..16 {
            let start = (15 - i) * 4;
            r.zlight.push(std::array::from_fn(|j| {
                let scale = fixed_div(160 * FRACUNIT, (j as i32 + 1) << 20) >> 12;
                (start - scale / 2).clamp(0, 31) as usize * 256
            }));
        }
        r
    }

    // ------------------------------------------------------------ 2D layer
    /// V_DrawPatch / V_DrawPatchFlipped. Patches that do not fit are not drawn.
    pub fn draw_patch(&mut self, x: i32, y: i32, scrn: usize, p: &[u8], flip: bool) {
        let (w, h) = (i16at(p, 0) as i32, i16at(p, 2) as i32);
        let (x, y) = (x - i16at(p, 4) as i32, y - i16at(p, 6) as i32);
        if x < 0 || x + w > 320 || y < 0 || y + h > 200 {
            return;
        }
        let scr = &mut self.screens[scrn];
        for col in 0..w {
            let src = if flip { w - 1 - col } else { col };
            posts(p, column_ofs(p, src), |top, px| {
                let mut d = ((y + top as i32) * 320 + x + col) as usize;
                for &v in px {
                    if let Some(b) = scr.get_mut(d) {
                        *b = v;
                    }
                    d += 320;
                }
            });
        }
    }
    /// R_VideoErase: copies from the background screen.
    pub fn video_erase(&mut self, ofs: i32, n: i32) {
        let r = ofs as usize..(ofs + n) as usize;
        let [a, b, ..] = &mut self.screens;
        a[r.clone()].copy_from_slice(&b[r]);
    }
    pub fn draw_view_border(&mut self) {
        if self.scaledviewwidth == 320 {
            return;
        }
        let top = (168 - self.viewheight) / 2;
        let side = (320 - self.scaledviewwidth) / 2;
        self.video_erase(0, top * 320 + side);
        self.video_erase((self.viewheight + top) * 320 - side, top * 320 + side);
        for i in 1..self.viewheight {
            self.video_erase((top + i) * 320 - side, 2 * side);
        }
    }
    /// The 768 displayed RGB bytes of the current palette.
    pub fn rgb_palette(&self, playpal: &[u8]) -> Vec<u8> {
        playpal[self.palette * 768..][..768].iter().map(|&c| GAMMATABLE[self.usegamma][c as usize] & 0xFC).collect()
    }

    // ------------------------------------------------------------ view size
    pub fn execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        (self.scaledviewwidth, self.viewheight) =
            if self.setblocks == 11 { (320, 200) } else { (self.setblocks * 32, (self.setblocks * 168 / 10) & !7) };
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        let vw = self.viewwidth;
        self.centery = self.viewheight / 2;
        self.centerx = vw / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == 320 { 0 } else { (168 - self.viewheight) >> 1 };
        // R_InitTextureMapping
        let focal = fixed_div(self.centerxfrac, FINETANGENT[3072]);
        let mut v2x: Vec<i32> = FINETANGENT
            .iter()
            .map(|&t| {
                if t > 2 * FRACUNIT {
                    -1
                } else if t < -2 * FRACUNIT {
                    vw + 1
                } else {
                    ((self.centerxfrac - fixed_mul(t, focal) + FRACUNIT - 1) >> 16).clamp(-1, vw + 1)
                }
            })
            .collect();
        self.xtoviewangle = (0..=vw)
            .map(|x| ((v2x.iter().position(|&v| v <= x).unwrap() as u32) << 19).wrapping_sub(ANG90))
            .collect();
        for v in &mut v2x {
            if *v == -1 {
                *v = 0;
            } else if *v == vw + 1 {
                *v = vw;
            }
        }
        self.viewangletox = v2x;
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * vw / 320;
        self.pspriteiscale = FRACUNIT * 320 / vw;
        self.pool[..320].fill(self.viewheight as i16);
        self.pool[320..640].fill(-1);
        let wide = vw << self.detailshift;
        self.yslope = (0..self.viewheight)
            .map(|i| fixed_div(wide / 2 * FRACUNIT, abs32(((i - self.viewheight / 2) << 16) + FRACUNIT / 2)))
            .collect();
        self.distscale = (0..vw as usize).map(|i| fixed_div(FRACUNIT, abs32(cos(self.xtoviewangle[i])))).collect();
        self.scalelight = (0..16)
            .map(|i| {
                std::array::from_fn(|j| ((15 - i) * 4 - j as i32 * 320 / wide / 2).clamp(0, 31) as usize * 256)
            })
            .collect();
    }

    // ------------------------------------------------------------ column and span drawers
    /// R_DrawColumn and friends for rows yl..=yh of column x; texels start at src[pos].
    fn column(&mut self, g: &Game, func: ColFunc, x: i32, mut yl: i32, mut yh: i32, src: &[u8], pos: usize) {
        if let ColFunc::Fuzz = func {
            yl = yl.max(1);
            yh = yh.min(self.viewheight - 2);
        }
        if yh < yl {
            return;
        }
        let low = self.detailshift as usize;
        let mut d = ((yl + self.viewwindowy) * 320 + self.viewwindowx + (x << low)) as usize;
        let n = yh - yl + 1;
        let scr = &mut self.screens[0];
        let step = self.iscale;
        let mut frac = self.texturemid + (yl - self.centery) * step;
        let texel = |i: usize| src.get(pos + i).copied().unwrap_or(0) as usize;
        match func {
            ColFunc::Base => {
                let map = &g.res.colormaps[self.colormap..self.colormap + 256];
                for _ in 0..n {
                    let v = map[texel((frac >> 16 & 127) as usize)];
                    scr[d] = v;
                    scr[d + low] = v;
                    d += 320;
                    frac += step;
                }
            }
            ColFunc::Translated(t) => {
                let map = &g.res.colormaps[self.colormap..self.colormap + 256];
                for _ in 0..n {
                    let i = frac >> 16;
                    let v = map[g.res.translation[t][if i < 0 { 0 } else { texel(i as usize) }] as usize];
                    scr[d] = v;
                    scr[d + low] = v;
                    d += 320;
                    frac += step;
                }
            }
            ColFunc::Fuzz => {
                let map = &g.res.colormaps[6 * 256..7 * 256];
                for _ in 0..n {
                    for d in d..=d + low {
                        let s = if FUZZ[self.fuzzpos] == b'+' { d + 320 } else { d - 320 };
                        scr[d] = map[scr[s] as usize];
                    }
                    self.fuzzpos = (self.fuzzpos + 1) % 50;
                    d += 320;
                }
            }
        }
    }
    /// R_DrawMaskedColumn: `p` is the position of a post list in `buf`.
    fn masked_column(&mut self, g: &Game, func: ColFunc, x: i32, buf: &[u8], mut p: usize) {
        let base = self.texturemid;
        let floor = self.pool[(self.floorclip_ref + x) as usize] as i32;
        let ceil = self.pool[(self.ceilingclip_ref + x) as usize] as i32;
        while p + 1 < buf.len() && buf[p] != 0xff {
            let (top, len) = (buf[p] as i32, buf[p + 1] as i32);
            let topscreen = self.sprtopscreen + self.spryscale * top;
            let bottomscreen = topscreen + self.spryscale * len;
            let yl = ((topscreen + FRACUNIT - 1) >> 16).max(ceil + 1);
            let yh = ((bottomscreen - 1) >> 16).min(floor - 1);
            if yl <= yh {
                self.texturemid = base - (top << 16);
                self.column(g, func, x, yl, yh, buf, p + 3);
            }
            p += len as usize + 4;
        }
        self.texturemid = base;
    }

    // ------------------------------------------------------------ geometry
    fn angle_to(&self, x: i32, y: i32) -> u32 {
        point_to_angle(self.viewx, self.viewy, x, y)
    }
    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let (a, b) = (abs32(x - self.viewx), abs32(y - self.viewy));
        let (dx, dy) = (a.max(b), a.min(b));
        if dx == 0 {
            return 0;
        }
        fixed_div(dx, sin(TANTOANGLE[(fixed_div(dy, dx) >> 5) as usize] + ANG90))
    }
    fn scale_from_global_angle(&self, visangle: u32, normal: u32, dist: i32) -> i32 {
        let sinea = sin(ANG90 + (visangle - self.viewangle));
        let sineb = sin(ANG90 + (visangle - normal));
        let num = fixed_mul(self.projection, sineb) << self.detailshift;
        let den = fixed_mul(dist, sinea);
        if den > num >> 16 { fixed_div(num, den).clamp(256, 64 * FRACUNIT) } else { 64 * FRACUNIT }
    }
    /// Clips an angle pair to the view; returns the column range or None.
    fn clip_angles(&self, a1: u32, a2: u32) -> Option<(i32, i32)> {
        let span = a1 - a2;
        let clip = self.clipangle;
        let (mut a1, mut a2) = (a1 - self.viewangle, a2 - self.viewangle);
        let t = a1 + clip;
        if t > 2 * clip {
            if t - 2 * clip >= span {
                return None;
            }
            a1 = clip;
        }
        let t = clip - a2;
        if t > 2 * clip {
            if t - 2 * clip >= span {
                return None;
            }
            a2 = 0 - clip;
        }
        let x = |a: u32| self.viewangletox[((a + ANG90) >> 19) as usize];
        let (x1, x2) = (x(a1), x(a2));
        (x1 != x2).then_some((x1, x2))
    }

    // ------------------------------------------------------------ frame
    pub fn render_player_view(&mut self, g: &Game, pn: usize) {
        let p = &g.players[pn];
        let m = &g.mobjs[p.mo.unwrap()];
        self.viewx = m.x;
        self.viewy = m.y;
        self.viewangle = m.angle;
        self.viewz = p.viewz;
        self.extralight = p.extralight;
        self.viewsin = sin(m.angle);
        self.viewcos = cos(m.angle);
        self.fixedcolormap = (p.fixedcolormap != 0).then_some(p.fixedcolormap as usize * 256);
        self.solidsegs[0] = (-MAXINT, -1);
        self.solidsegs[1] = (self.viewwidth, MAXINT);
        self.newend = 2;
        self.drawsegs.clear();
        self.vissprites.clear();
        self.mapped.clear();
        self.secseen.clear();
        self.secseen.resize(g.sectors.len(), false);
        self.floorclip.fill(self.viewheight);
        self.ceilingclip.fill(-1);
        self.lastvisplane = 0;
        self.lastopening = OPENINGS;
        let a = self.viewangle - ANG90;
        self.basexscale = fixed_div(cos(a), self.centerxfrac);
        self.baseyscale = -fixed_div(sin(a), self.centerxfrac);

        self.bsp_node(g, g.nodes.len() as i32 - 1);
        self.draw_planes(g);
        self.draw_masked(g, pn);
    }
    fn bsp_node(&mut self, g: &Game, num: i32) {
        if num == -1 || num & 0x8000 != 0 {
            return self.subsector(g, if num == -1 { 0 } else { (num & 0x7fff) as usize });
        }
        let n = &g.nodes[num as usize];
        let side = point_on_side(self.viewx, self.viewy, n.d.x, n.d.y, n.d.dx, n.d.dy);
        self.bsp_node(g, n.children[side] as i32);
        if self.check_bbox(&n.bbox[side ^ 1]) {
            self.bsp_node(g, n.children[side ^ 1] as i32);
        }
    }
    fn check_bbox(&self, b: &[i32; 4]) -> bool {
        const CC: [[usize; 4]; 11] = [
            [3, 0, 2, 1],
            [3, 0, 2, 0],
            [3, 1, 2, 0],
            [0; 4],
            [2, 0, 2, 1],
            [0; 4],
            [3, 1, 3, 0],
            [0; 4],
            [2, 0, 3, 1],
            [2, 1, 3, 1],
            [2, 1, 3, 0],
        ];
        let bx = if self.viewx <= b[BOXLEFT] { 0 } else if self.viewx < b[BOXRIGHT] { 1 } else { 2 };
        let by = if self.viewy >= b[BOXTOP] { 0 } else if self.viewy > b[BOXBOTTOM] { 1 } else { 2 };
        if bx == 1 && by == 1 {
            return true;
        }
        let c = CC[by * 4 + bx];
        let (a1, a2) = (self.angle_to(b[c[0]], b[c[1]]), self.angle_to(b[c[2]], b[c[3]]));
        if a1 - a2 >= ANG180 {
            return true;
        }
        let Some((x1, x2)) = self.clip_angles(a1, a2) else { return false };
        let x2 = x2 - 1;
        let s = self.solidsegs.iter().find(|s| s.1 >= x2).unwrap();
        !(x1 >= s.0 && x2 <= s.1)
    }
    fn subsector(&mut self, g: &Game, num: usize) {
        let ss = &g.subsectors[num];
        let s = &g.sectors[ss.sector];
        let sky = g.res.skyflatnum;
        self.floorplane =
            (s.floorheight < self.viewz).then(|| self.find_plane(sky, s.floorheight, s.floorpic, s.lightlevel));
        self.ceilingplane = (s.ceilingheight > self.viewz || s.ceilingpic == sky)
            .then(|| self.find_plane(sky, s.ceilingheight, s.ceilingpic, s.lightlevel));
        if !self.secseen[ss.sector] {
            self.secseen[ss.sector] = true;
            let light = ((s.lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
            let mut t = s.thinglist;
            while let Some(i) = t {
                self.project_sprite(g, &g.mobjs[i], light);
                t = g.mobjs[i].snext;
            }
        }
        for i in ss.firstline..ss.firstline + ss.numlines {
            self.add_line(g, i);
        }
    }
    fn add_line(&mut self, g: &Game, si: usize) {
        let seg = &g.segs[si];
        let (a1, a2) = (self.angle_to(seg.v1.x, seg.v1.y), self.angle_to(seg.v2.x, seg.v2.y));
        if a1 - a2 >= ANG180 {
            return;
        }
        self.rw_angle1 = a1;
        let Some((x1, x2)) = self.clip_angles(a1, a2) else { return };
        let f = &g.sectors[seg.front];
        if let Some(b) = seg.back {
            let b = &g.sectors[b];
            if b.ceilingheight > f.floorheight && b.floorheight < f.ceilingheight {
                if b.ceilingheight == f.ceilingheight
                    && b.floorheight == f.floorheight
                    && b.ceilingpic == f.ceilingpic
                    && b.floorpic == f.floorpic
                    && b.lightlevel == f.lightlevel
                    && g.sides[seg.side].midtexture == 0
                {
                    return;
                }
                return self.clip_pass(g, si, x1, x2 - 1);
            }
        }
        self.clip_solid(g, si, x1, x2 - 1);
    }
    fn clip_solid(&mut self, g: &Game, si: usize, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, si, first, last);
                self.solidsegs.copy_within(start..self.newend, start + 1);
                self.newend += 1;
                self.solidsegs[start] = (first, last);
                return;
            }
            self.store_wall_range(g, si, first, self.solidsegs[start].0 - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut done = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            self.store_wall_range(g, si, self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                done = true;
                break;
            }
        }
        if !done {
            self.store_wall_range(g, si, self.solidsegs[next].1 + 1, last);
            self.solidsegs[start].1 = last;
        }
        if next == start {
            return;
        }
        // Remove start+1..=next. (The original drags one stale entry along; it is never reached.)
        while next != self.newend {
            next += 1;
            start += 1;
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }
    fn clip_pass(&mut self, g: &Game, si: usize, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                return self.store_wall_range(g, si, first, last);
            }
            self.store_wall_range(g, si, first, self.solidsegs[start].0 - 1);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            self.store_wall_range(g, si, self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        self.store_wall_range(g, si, self.solidsegs[start].1 + 1, last);
    }

    // ------------------------------------------------------------ walls
    fn wall_light(&self, g: &Game, seg: &Seg) -> usize {
        let mut l = (g.sectors[seg.front].lightlevel >> 4) + self.extralight;
        if seg.v1.y == seg.v2.y {
            l -= 1;
        } else if seg.v1.x == seg.v2.x {
            l += 1;
        }
        l.clamp(0, 15) as usize
    }
    fn store_wall_range(&mut self, g: &Game, si: usize, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let seg = &g.segs[si];
        let side = &g.sides[seg.side];
        let line = &g.lines[seg.line];
        self.mapped.push(seg.line);
        let sky = g.res.skyflatnum;
        let theight = |t: i32| g.res.textureheight[t as usize];
        let trans = |t: i32| g.res.texturetranslation[t as usize];

        let normal = seg.angle + ANG90;
        let offangle = (abs32((normal - self.rw_angle1) as i32) as u32).min(ANG90);
        let hyp = self.point_to_dist(seg.v1.x, seg.v1.y);
        let dist = fixed_mul(hyp, sin(ANG90 - offangle));
        let scale_at =
            |r: &Rend, x: i32| r.scale_from_global_angle(r.viewangle + r.xtoviewangle[x as usize], normal, dist);
        let scale1 = scale_at(self, start);
        let mut scale2 = scale1;
        if stop > start {
            scale2 = scale_at(self, stop);
            self.rw_scalestep = (scale2 - scale1) / (stop - start);
        }
        let stopx = stop + 1;
        let f = &g.sectors[seg.front];
        let mut worldtop = f.ceilingheight - self.viewz;
        let mut worldbottom = f.floorheight - self.viewz;
        let (mut midtex, mut toptex, mut bottomtex) = (0, 0, 0);
        let (mut midmid, mut topmid, mut bottommid) = (0, 0, 0);
        let mut masked = None;
        let (mut markfloor, mut markceiling) = (true, true);
        let (mut worldhigh, mut worldlow) = (0, 0);
        let mut ds = DrawSeg {
            seg: si,
            x1: start,
            x2: stop,
            scale1,
            scale2,
            scalestep: self.rw_scalestep,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: None,
            sprbottomclip: None,
            maskedcol: None,
        };
        if let Some(b) = seg.back {
            let b = &g.sectors[b];
            if f.floorheight > b.floorheight {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = f.floorheight;
            } else if b.floorheight > self.viewz {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = MAXINT;
            }
            if f.ceilingheight < b.ceilingheight {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = f.ceilingheight;
            } else if b.ceilingheight < self.viewz {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = MININT;
            }
            if b.ceilingheight <= f.floorheight {
                ds.sprbottomclip = Some(NEGONE_ARRAY);
                ds.bsilheight = MAXINT;
                ds.silhouette |= SIL_BOTTOM;
            }
            if b.floorheight >= f.ceilingheight {
                ds.sprtopclip = Some(SCREENHEIGHT_ARRAY);
                ds.tsilheight = MININT;
                ds.silhouette |= SIL_TOP;
            }
            worldhigh = b.ceilingheight - self.viewz;
            worldlow = b.floorheight - self.viewz;
            if f.ceilingpic == sky && b.ceilingpic == sky {
                worldtop = worldhigh;
            }
            markfloor = worldlow != worldbottom || b.floorpic != f.floorpic || b.lightlevel != f.lightlevel;
            markceiling = worldhigh != worldtop || b.ceilingpic != f.ceilingpic || b.lightlevel != f.lightlevel;
            if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight {
                markceiling = true;
                markfloor = true;
            }
            if worldhigh < worldtop {
                toptex = trans(side.toptexture);
                topmid = if line.flags & ML_DONTPEGTOP != 0 {
                    worldtop
                } else {
                    b.ceilingheight + theight(side.toptexture) - self.viewz
                };
            }
            if worldlow > worldbottom {
                bottomtex = trans(side.bottomtexture);
                bottommid = if line.flags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
            }
            topmid += side.rowoffset;
            bottommid += side.rowoffset;
            if side.midtexture != 0 {
                let r = self.lastopening as i32 - start;
                masked = Some(r);
                ds.maskedcol = masked;
                self.lastopening += (stopx - start) as usize;
            }
        } else {
            midtex = trans(side.midtexture);
            midmid = if line.flags & ML_DONTPEGBOTTOM != 0 {
                f.floorheight + theight(side.midtexture) - self.viewz
            } else {
                worldtop
            };
            midmid += side.rowoffset;
            ds.silhouette = SIL_TOP | SIL_BOTTOM;
            ds.sprtopclip = Some(SCREENHEIGHT_ARRAY);
            ds.sprbottomclip = Some(NEGONE_ARRAY);
            ds.bsilheight = MAXINT;
            ds.tsilheight = MININT;
        }
        let textured = midtex | toptex | bottomtex != 0 || masked.is_some();
        let (mut rw_offset, mut centerangle, mut light) = (0, 0, 0);
        if textured {
            let mut off = normal - self.rw_angle1;
            if off > ANG180 {
                off = 0 - off;
            }
            rw_offset = fixed_mul(hyp, sin(off.min(ANG90)));
            if normal - self.rw_angle1 < ANG180 {
                rw_offset = -rw_offset;
            }
            rw_offset += side.textureoffset + seg.offset;
            centerangle = ANG90 + self.viewangle - normal;
            light = self.wall_light(g, seg);
        }
        if f.floorheight >= self.viewz {
            markfloor = false;
        }
        if f.ceilingheight <= self.viewz && f.ceilingpic != sky {
            markceiling = false;
        }
        worldtop >>= 4;
        worldbottom >>= 4;
        worldhigh >>= 4;
        worldlow >>= 4;
        let step = self.rw_scalestep;
        let edge = |w: i32| ((self.centeryfrac >> 4) - fixed_mul(w, scale1), -fixed_mul(step, w));
        let (mut topfrac, topstep) = edge(worldtop);
        let (mut bottomfrac, bottomstep) = edge(worldbottom);
        // Like the original's globals these stay stale unless the edge is visible.
        let (high, low) = (edge(worldhigh), edge(worldlow));
        if seg.back.is_some() && worldhigh < worldtop {
            self.pixhigh = high;
        }
        if seg.back.is_some() && worldlow > worldbottom {
            self.pixlow = low;
        }
        let ((mut pixhigh, pixhighstep), (mut pixlow, pixlowstep)) = (self.pixhigh, self.pixlow);
        // With no plane to mark (cannot happen for valid heights) marking is skipped.
        let mark = |r: &mut Rend, on: bool, pl: Option<usize>| {
            if on { pl.map(|p| r.check_plane(p, start, stopx - 1)) } else { pl }
        };
        self.ceilingplane = mark(self, markceiling, self.ceilingplane);
        self.floorplane = mark(self, markfloor, self.floorplane);

        // R_RenderSegLoop
        let mut scale = scale1;
        for x in start..stopx {
            let xi = x as usize;
            let mut yl = (topfrac + 4095) >> 12;
            let top = self.ceilingclip[xi] + 1;
            yl = yl.max(top);
            if let (true, Some(p)) = (markceiling, self.ceilingplane) {
                let bottom = (yl - 1).min(self.floorclip[xi] - 1);
                if top <= bottom {
                    self.visplanes[p].top[xi + 1] = top as u8;
                    self.visplanes[p].bottom[xi + 1] = bottom as u8;
                }
            }
            let yh = (bottomfrac >> 12).min(self.floorclip[xi] - 1);
            if let (true, Some(p)) = (markfloor, self.floorplane) {
                let bottom = self.floorclip[xi] - 1;
                let top = (yh + 1).max(self.ceilingclip[xi] + 1);
                if top <= bottom {
                    self.visplanes[p].top[xi + 1] = top as u8;
                    self.visplanes[p].bottom[xi + 1] = bottom as u8;
                }
            }
            let mut texcol = 0;
            if textured {
                let a = fine(centerangle + self.xtoviewangle[xi]);
                let t = if a < 4096 { FINETANGENT[a] } else { FINESINE[a - 4096] };
                texcol = (rw_offset - fixed_mul(t, dist)) >> 16;
                self.colormap = self
                    .fixedcolormap
                    .unwrap_or(self.scalelight[light][((scale as u32 >> 12) as usize).min(47)]);
                self.iscale = (u32::MAX / scale as u32) as i32;
            }
            if midtex != 0 {
                self.wall_column(g, x, yl, yh, midtex, texcol, midmid);
                self.ceilingclip[xi] = self.viewheight;
                self.floorclip[xi] = -1;
            } else {
                if toptex != 0 {
                    let mid = (pixhigh >> 12).min(self.floorclip[xi] - 1);
                    pixhigh += pixhighstep;
                    if mid >= yl {
                        self.wall_column(g, x, yl, mid, toptex, texcol, topmid);
                        self.ceilingclip[xi] = mid;
                    } else {
                        self.ceilingclip[xi] = yl - 1;
                    }
                } else if markceiling {
                    self.ceilingclip[xi] = yl - 1;
                }
                if bottomtex != 0 {
                    let mid = ((pixlow + 4095) >> 12).max(self.ceilingclip[xi] + 1);
                    pixlow += pixlowstep;
                    if mid <= yh {
                        self.wall_column(g, x, mid, yh, bottomtex, texcol, bottommid);
                        self.floorclip[xi] = mid;
                    } else {
                        self.floorclip[xi] = yh + 1;
                    }
                } else if markfloor {
                    self.floorclip[xi] = yh + 1;
                }
                if let Some(m) = masked {
                    self.pool[(m + x) as usize] = texcol as i16;
                }
            }
            scale += step;
            topfrac += topstep;
            bottomfrac += bottomstep;
        }
        self.pixhigh.0 = pixhigh;
        self.pixlow.0 = pixlow;

        let is_masked = masked.is_some();
        if (ds.silhouette & SIL_TOP != 0 || is_masked) && ds.sprtopclip.is_none() {
            ds.sprtopclip = Some(self.save_clip(true, start, stopx));
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || is_masked) && ds.sprbottomclip.is_none() {
            ds.sprbottomclip = Some(self.save_clip(false, start, stopx));
        }
        if is_masked && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }
        if is_masked && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }
        self.drawsegs.push(ds);
    }
    fn save_clip(&mut self, ceiling: bool, start: i32, stopx: i32) -> i32 {
        let base = self.lastopening;
        let src = if ceiling { &self.ceilingclip } else { &self.floorclip };
        let n = (stopx - start) as usize;
        if base + n > self.pool.len() {
            fatal("R_DrawPlanes: opening overflow");
        }
        for (d, s) in self.pool[base..base + n].iter_mut().zip(&src[start as usize..stopx as usize]) {
            *d = *s as i16;
        }
        self.lastopening += n;
        base as i32 - start
    }
    fn wall_column(&mut self, g: &Game, x: i32, yl: i32, yh: i32, tex: i32, col: i32, mid: i32) {
        self.texturemid = mid;
        let (buf, pos, _) = g.res.column(&g.wad, tex, col);
        self.column(g, ColFunc::Base, x, yl, yh, buf, pos);
    }
    fn masked_seg_range(&mut self, g: &Game, ds: &DrawSeg, x1: i32, x2: i32) {
        let seg = &g.segs[ds.seg];
        let (f, b) = (&g.sectors[seg.front], &g.sectors[seg.back.unwrap()]);
        let side = &g.sides[seg.side];
        let tex = g.res.texturetranslation[side.midtexture as usize];
        let light = self.wall_light(g, seg);
        self.spryscale = ds.scale1 + (x1 - ds.x1) * ds.scalestep;
        self.floorclip_ref = ds.sprbottomclip.unwrap();
        self.ceilingclip_ref = ds.sprtopclip.unwrap();
        self.texturemid = side.rowoffset - self.viewz
            + if g.lines[seg.line].flags & ML_DONTPEGBOTTOM != 0 {
                f.floorheight.max(b.floorheight) + g.res.textureheight[tex as usize]
            } else {
                f.ceilingheight.min(b.ceilingheight)
            };
        for x in x1..=x2 {
            let slot = (ds.maskedcol.unwrap() + x) as usize;
            let col = self.pool[slot];
            if col != MAXSHORT {
                let s = self.spryscale;
                self.colormap =
                    self.fixedcolormap.unwrap_or(self.scalelight[light][((s as u32 >> 12) as usize).min(47)]);
                self.sprtopscreen = self.centeryfrac - fixed_mul(self.texturemid, s);
                self.iscale = (u32::MAX / s as u32) as i32;
                let (buf, pos, _) = g.res.column(&g.wad, tex, col as i32);
                if pos >= 3 {
                    self.masked_column(g, ColFunc::Base, x, buf, pos - 3);
                }
                self.pool[slot] = MAXSHORT;
            }
            self.spryscale += ds.scalestep;
        }
    }

    // ------------------------------------------------------------ planes
    fn new_plane(&mut self, height: i32, picnum: i32, light: i32, minx: i32, maxx: i32) -> usize {
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        if i == self.visplanes.len() {
            self.visplanes.push(VisPlane {
                height,
                picnum,
                light,
                minx,
                maxx,
                top: [0; 322],
                bottom: [0; 322],
            });
        }
        let p = &mut self.visplanes[i];
        (p.height, p.picnum, p.light, p.minx, p.maxx) = (height, picnum, light, minx, maxx);
        p.top[1..321].fill(0xff);
        i
    }
    fn find_plane(&mut self, sky: i32, mut height: i32, picnum: i32, mut light: i32) -> usize {
        if picnum == sky {
            height = 0;
            light = 0;
        }
        if let Some(i) = self.visplanes[..self.lastvisplane]
            .iter()
            .position(|p| p.height == height && p.picnum == picnum && p.light == light)
        {
            return i;
        }
        if self.lastvisplane == MAXVISPLANES {
            fatal("R_FindPlane: no more visplanes");
        }
        self.new_plane(height, picnum, light, 320, -1)
    }
    fn check_plane(&mut self, i: usize, start: i32, stop: i32) -> usize {
        let p = &mut self.visplanes[i];
        let (intrl, unionl) = (start.max(p.minx), start.min(p.minx));
        let (intrh, unionh) = (stop.min(p.maxx), stop.max(p.maxx));
        if (intrl..=intrh).all(|x| p.top[x as usize + 1] == 0xff) {
            p.minx = unionl;
            p.maxx = unionh;
            return i;
        }
        let (h, pic, l) = (p.height, p.picnum, p.light);
        self.new_plane(h, pic, l, start, stop)
    }
    fn draw_planes(&mut self, g: &Game) {
        if self.lastvisplane > MAXVISPLANES {
            fatal(&format!("R_DrawPlanes: visplane overflow ({})", self.lastvisplane));
        }
        if self.lastopening - OPENINGS > MAXOPENINGS {
            fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening - OPENINGS));
        }
        let planes = std::mem::take(&mut self.visplanes);
        let mut planes = planes;
        for pl in &mut planes[..self.lastvisplane] {
            if pl.minx > pl.maxx {
                continue;
            }
            if pl.picnum == g.res.skyflatnum {
                self.iscale = self.pspriteiscale >> self.detailshift;
                self.colormap = 0;
                self.texturemid = 100 * FRACUNIT;
                for x in pl.minx..=pl.maxx {
                    let i = x as usize;
                    let (yl, yh) = (pl.top[i + 1] as i32, pl.bottom[i + 1] as i32);
                    if yl <= yh {
                        let a = (self.viewangle + self.xtoviewangle[i]) >> 22;
                        let (buf, pos, _) = g.res.column(&g.wad, g.skytexture, a as i32);
                        self.column(g, ColFunc::Base, x, yl, yh, buf, pos);
                    }
                }
                continue;
            }
            let flat = g.wad.data((g.res.firstflat + g.res.flattranslation[pl.picnum as usize]) as usize);
            self.planeheight = abs32(pl.height - self.viewz);
            self.planelight = ((pl.light >> 4) + self.extralight).clamp(0, 15) as usize;
            pl.top[(pl.maxx + 2) as usize] = 0xff;
            pl.top[pl.minx as usize] = 0xff;
            for x in pl.minx..=pl.maxx + 1 {
                let i = x as usize + 1;
                let v = |a: u8| a as i32;
                let (mut t1, mut b1) = (v(pl.top[i - 1]), v(pl.bottom[i - 1]));
                let (mut t2, mut b2) = (v(pl.top[i]), v(pl.bottom[i]));
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(g, flat, t1, x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(g, flat, b1, x - 1);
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
        }
        self.visplanes = planes;
    }
    /// R_MapPlane + R_DrawSpan (packed 6.10 stepping)
    fn map_plane(&mut self, g: &Game, flat: &[u8], y: i32, x2: i32) {
        let x1 = self.spanstart[y as usize];
        let distance = fixed_mul(self.planeheight, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let a = self.viewangle + self.xtoviewangle[x1 as usize];
        let xfrac = self.viewx + fixed_mul(cos(a), length);
        let yfrac = -self.viewy - fixed_mul(sin(a), length);
        let map = self
            .fixedcolormap
            .unwrap_or(self.zlight[self.planelight][((distance as u32 >> 20) as usize).min(127)]);
        let map = &g.res.colormaps[map..map + 256];
        let pack = |x: i32, y: i32| ((x << 10) as u32 & 0xFFFF_0000) | ((y >> 6) as u32 & 0xFFFF);
        let mut pos = pack(xfrac, yfrac);
        let step = pack(xstep, ystep);
        let low = self.detailshift as usize;
        let mut d = ((y + self.viewwindowy) * 320 + self.viewwindowx + (x1 << low)) as usize;
        let scr = &mut self.screens[0];
        for _ in x1..=x2 {
            let spot = (pos >> 26) | ((pos >> 4) & 0x0FC0);
            let v = map[flat.get(spot as usize).copied().unwrap_or(0) as usize];
            scr[d] = v;
            scr[d + low] = v;
            d += 1 + low;
            pos += step;
        }
    }

    // ------------------------------------------------------------ sprites
    fn project_sprite(&mut self, g: &Game, t: &Mobj, light: usize) {
        let (trx, try_) = (t.x - self.viewx, t.y - self.viewy);
        let tz = fixed_mul(trx, self.viewcos) + fixed_mul(try_, self.viewsin);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let mut tx = -(fixed_mul(try_, self.viewcos) - fixed_mul(trx, self.viewsin));
        if abs32(tx) > tz << 2 {
            return;
        }
        let Some(fr) = g.res.sprites[t.sprite as usize].get((t.frame & 0x7fff) as usize) else {
            fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", t.sprite, t.frame));
        };
        let rot = if fr.rotate {
            ((self.angle_to(t.x, t.y) - t.angle + (ANG45 / 2) * 9) >> 29) as usize
        } else {
            0
        };
        let (lump, flip) = (fr.lump[rot], fr.flip[rot]);
        let width = g.res.spritewidth[lump as usize];
        tx -= g.res.spriteoffset[lump as usize];
        let x1 = (self.centerxfrac + fixed_mul(tx, xscale)) >> 16;
        if x1 > self.viewwidth {
            return;
        }
        tx += width;
        let x2 = ((self.centerxfrac + fixed_mul(tx, xscale)) >> 16) - 1;
        if x2 < 0 || self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let gzt = t.z + g.res.spritetopoffset[lump as usize];
        let iscale = fixed_div(FRACUNIT, xscale);
        let (mut startfrac, xiscale) = if flip { (width - 1, -iscale) } else { (0, iscale) };
        if x1 < 0 {
            startfrac += xiscale * -x1;
        }
        let colormap = if t.flags & MF_SHADOW != 0 {
            None
        } else if self.fixedcolormap.is_some() {
            self.fixedcolormap
        } else if t.frame & 0x8000 != 0 {
            Some(0)
        } else {
            Some(self.scalelight[light][((xscale >> (12 - self.detailshift)) as usize).min(47)])
        };
        self.vissprites.push(VisSprite {
            x1: x1.max(0),
            x2: x2.min(self.viewwidth - 1),
            gx: t.x,
            gy: t.y,
            gz: t.z,
            gzt,
            startfrac,
            scale: xscale << self.detailshift,
            xiscale,
            texturemid: gzt - self.viewz,
            patch: lump,
            colormap,
            flags: t.flags,
        });
    }
    fn draw_vissprite(&mut self, g: &Game, v: &VisSprite) {
        let patch = g.wad.data(v.patch as usize + g.res.firstsprite);
        let func = match v.colormap {
            None => ColFunc::Fuzz,
            Some(_) if v.flags & MF_TRANSLATION != 0 => {
                ColFunc::Translated(((v.flags & MF_TRANSLATION) >> 26) as usize - 1)
            }
            _ => ColFunc::Base,
        };
        self.colormap = v.colormap.unwrap_or(0);
        self.iscale = abs32(v.xiscale) >> self.detailshift;
        self.texturemid = v.texturemid;
        self.spryscale = v.scale;
        self.sprtopscreen = self.centeryfrac - fixed_mul(v.texturemid, v.scale);
        let width = i16at(patch, 0) as i32;
        let mut frac = v.startfrac;
        for x in v.x1..=v.x2 {
            let c = frac >> 16;
            if c < 0 || c >= width {
                fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            self.masked_column(g, func, x, patch, column_ofs(patch, c));
            frac += v.xiscale;
        }
    }
    fn draw_sprite(&mut self, g: &Game, s: &VisSprite) {
        let range = |base: i32, a: i32, b: i32| (base + a) as usize..(base + b + 1).max(base + a) as usize;
        self.pool[range(CLIPBOT, s.x1, s.x2)].fill(-2);
        self.pool[range(CLIPTOP, s.x1, s.x2)].fill(-2);
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.x1 > s.x2 || ds.x2 < s.x1 || (ds.silhouette == 0 && ds.maskedcol.is_none()) {
                continue;
            }
            let (r1, r2) = (ds.x1.max(s.x1), ds.x2.min(s.x2));
            let seg = &g.segs[ds.seg];
            if ds.scale1.max(ds.scale2) < s.scale
                || (ds.scale1.min(ds.scale2) < s.scale
                    && point_on_side(s.gx, s.gy, seg.v1.x, seg.v1.y, seg.v2.x - seg.v1.x, seg.v2.y - seg.v1.y) == 0)
            {
                if ds.maskedcol.is_some() {
                    self.masked_seg_range(g, &ds, r1, r2);
                }
                continue;
            }
            let mut sil = ds.silhouette;
            if s.gz >= ds.bsilheight {
                sil &= !SIL_BOTTOM;
            }
            if s.gzt <= ds.tsilheight {
                sil &= !SIL_TOP;
            }
            for (bit, dst, src) in [(SIL_BOTTOM, CLIPBOT, ds.sprbottomclip), (SIL_TOP, CLIPTOP, ds.sprtopclip)] {
                if sil & bit != 0 {
                    let src = src.unwrap();
                    for x in r1..=r2 {
                        if self.pool[(dst + x) as usize] == -2 {
                            self.pool[(dst + x) as usize] = self.pool[(src + x) as usize];
                        }
                    }
                }
            }
        }
        for (base, v) in [(CLIPBOT, self.viewheight as i16), (CLIPTOP, -1)] {
            self.pool[range(base, s.x1, s.x2)].iter_mut().filter(|p| **p == -2).for_each(|p| *p = v);
        }
        self.floorclip_ref = CLIPBOT;
        self.ceilingclip_ref = CLIPTOP;
        self.draw_vissprite(g, s);
    }
    fn draw_masked(&mut self, g: &Game, pn: usize) {
        let mut sorted = self.vissprites.clone();
        sorted.sort_by_key(|s| s.scale);
        for s in &sorted {
            self.draw_sprite(g, s);
        }
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.maskedcol.is_some() {
                self.masked_seg_range(g, &ds, ds.x1, ds.x2);
            }
        }
        // Weapon sprites
        let p = &g.players[pn];
        let sec = &g.sectors[g.mo_sector(p.mo.unwrap())];
        let light = ((sec.lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        self.floorclip_ref = SCREENHEIGHT_ARRAY;
        self.ceilingclip_ref = NEGONE_ARRAY;
        for psp in &p.psprites {
            let Some(st) = psp.state else { continue };
            let st = &g.states[st as usize];
            let Some(fr) = g.res.sprites[st.sprite as usize].get((st.frame & 0x7fff) as usize) else {
                fatal(&format!("R_DrawPSprite: invalid sprite frame {} : {}", st.sprite, st.frame));
            };
            let lump = fr.lump[0] as usize;
            let width = g.res.spritewidth[lump];
            let mut tx = psp.sx - 160 * FRACUNIT - g.res.spriteoffset[lump];
            let x1 = (self.centerxfrac + fixed_mul(tx, self.pspritescale)) >> 16;
            if x1 > self.viewwidth {
                continue;
            }
            tx += width;
            let x2 = ((self.centerxfrac + fixed_mul(tx, self.pspritescale)) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let (mut startfrac, xiscale) =
                if fr.flip[0] { (width - 1, -self.pspriteiscale) } else { (0, self.pspriteiscale) };
            if x1 < 0 {
                startfrac += xiscale * -x1;
            }
            let inv = p.powers[PW_INVISIBILITY];
            let colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if self.fixedcolormap.is_some() {
                self.fixedcolormap
            } else if st.frame & 0x8000 != 0 {
                Some(0)
            } else {
                Some(self.scalelight[light][47])
            };
            let v = VisSprite {
                x1: x1.max(0),
                x2: x2.min(self.viewwidth - 1),
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac,
                scale: self.pspritescale << self.detailshift,
                xiscale,
                texturemid: (100 << 16) + FRACUNIT / 2 - (psp.sy - g.res.spritetopoffset[lump]),
                patch: lump as i32,
                colormap,
                flags: 0,
            };
            self.draw_vissprite(g, &v);
        }
    }
}
const FUZZ: &[u8; 50] = b"+-+-++-++-+++-+++----+--++++-+-++--++----++++-++-+";

/// R_PointOnSide / R_PointOnSegSide: 0 = front.
pub fn point_on_side(x: i32, y: i32, nx: i32, ny: i32, ndx: i32, ndy: i32) -> usize {
    let r = if ndx == 0 {
        if x <= nx { ndy > 0 } else { ndy < 0 }
    } else if ndy == 0 {
        if y <= ny { ndx < 0 } else { ndx > 0 }
    } else {
        let (dx, dy) = (x - nx, y - ny);
        if (ndy ^ ndx ^ dx ^ dy) < 0 {
            ndy ^ dx < 0
        } else {
            fixed_mul(dy, ndx >> 16) >= fixed_mul(ndy >> 16, dx)
        }
    };
    r as usize
}

impl Game {
    /// R_RenderPlayerView for the displayed player.
    pub fn r_render_view(&mut self) {
        let mut r = std::mem::take(&mut self.r);
        r.render_player_view(self, self.displayplayer);
        for &l in &r.mapped {
            self.lines[l].flags |= ML_MAPPED;
        }
        self.r = r;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec09_reference_values() {
        assert_eq!(FINETANGENT[3072], 65586);
        for blocks in [9, 10] {
            let mut r = Rend::new(blocks, 0);
            r.execute_set_view_size();
            assert_eq!(r.clipangle, 0x2008_0000);
            assert_eq!(r.xtoviewangle[r.viewwidth as usize], 0xDFF8_0000);
            assert_eq!(r.xtoviewangle[r.centerx as usize], 0);
            let z: Vec<usize> = [0, 4, 9, 19, 39, 127].iter().map(|&j| r.zlight[10][j] / 256).collect();
            assert_eq!(z, [0, 4, 12, 16, 18, 20]);
            assert_eq!((r.zlight[15][0], r.zlight[0][127] / 256, r.zlight[8][9] / 256), (0, 31, 20));
            if blocks == 10 {
                assert_eq!((r.scalelight[10][0] / 256, r.scalelight[10][47]), (20, 0));
            }
        }
        assert_eq!(fixed_div(160 << 16, FINETANGENT[3072]), 10477766);
    }
}
