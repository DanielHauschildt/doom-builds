//! The software renderer (r_*.c): BSP walk, walls, visplanes, sprites.
//! Reproduces the original's fixed point arithmetic, including its inaccuracies.
use crate::defs::*;
use crate::game::Game;
use crate::info::*;
use crate::p_setup::point_on_node_side;
use crate::res::Res;
use crate::tables::*;
use crate::wad::*;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;
const SBARHEIGHT: i32 = 32;
const MINZ: i32 = 4 * FU;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const LIGHTLEVELS: usize = 16;
const MAXLIGHTSCALE: usize = 48;
const MAXLIGHTZ: usize = 128;
const LIGHTSCALESHIFT: i32 = 12;
const LIGHTZSHIFT: i32 = 20;
const LIGHTSEGSHIFT: i32 = 4;
const NUMCOLORMAPS: i32 = 32;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const SIL_BOTTOM: u8 = 1;
const SIL_TOP: u8 = 2;
const BASEYCENTER: i32 = 100;
const DRAWN: i16 = i16::MAX;

/// Offsets in `Renderer::openings` of the constant clip arrays.
const SCREENHEIGHTARRAY: isize = 0;
const NEGONEARRAY: isize = SCREENWIDTH as isize;
const NOCLIP: isize = isize::MIN;

static FUZZOFFSET: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1,
    -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

/// Where the pixels of a texture column come from.
#[derive(Clone, Copy)]
enum ColSrc {
    Lump(usize, usize),
    Composite(usize),
}

struct TexData {
    widthmask: i32,
    cols: Vec<ColSrc>,
    composite: Vec<u8>,
}

#[derive(Clone, Copy, Default)]
struct SpriteFrame {
    present: bool,
    rotate: bool,
    /// Index relative to the first sprite lump, and horizontal flip flag.
    lump: [usize; 8],
    flip: [bool; 8],
}

struct Visplane {
    height: i32,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    // index 0 is column -1
    top: [u8; SCREENWIDTH + 2],
    bottom: [u8; SCREENWIDTH + 2],
}

#[derive(Clone, Copy)]
struct DrawSeg {
    curline: usize,
    x1: i32,
    x2: i32,
    scale1: i32,
    scale2: i32,
    scalestep: i32,
    silhouette: u8,
    bsilheight: i32,
    tsilheight: i32,
    sprtopclip: isize,
    sprbottomclip: isize,
    maskedcol: isize,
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
    patch: usize,
    /// Colormap number, or None for the fuzz effect.
    colormap: Option<usize>,
    mobjflags: i32,
}

/// Parameters that stay constant while one column is drawn.
#[derive(Clone, Copy, PartialEq)]
enum ColMode {
    Normal,
    Fuzz,
    Translated(usize),
}

pub struct Renderer {
    pub screen: Vec<u8>,
    colormaps: Vec<u8>,
    tex: Vec<TexData>,
    firstsprite: usize,
    spritewidth: Vec<i32>,
    spriteoffset: Vec<i32>,
    spritetopoffset: Vec<i32>,
    sprites: Vec<Vec<SpriteFrame>>,
    // --- view geometry ---
    pub scaledviewwidth: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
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
    scalelight: [[u8; MAXLIGHTSCALE]; LIGHTLEVELS],
    zlight: [[u8; MAXLIGHTZ]; LIGHTLEVELS],
    // --- frame state ---
    viewx: i32,
    viewy: i32,
    viewz: i32,
    viewangle: u32,
    viewcos: i32,
    viewsin: i32,
    extralight: i32,
    fixedcolormap: usize,
    framecount: i32,
    fuzzpos: usize,
    solidsegs: Vec<(i32, i32)>,
    visplanes: Vec<Visplane>,
    floorplane: usize,
    ceilingplane: usize,
    openings: Vec<i16>,
    floorclip: [i16; SCREENWIDTH],
    ceilingclip: [i16; SCREENWIDTH],
    drawsegs: Vec<DrawSeg>,
    vissprites: Vec<VisSprite>,
    basexscale: i32,
    baseyscale: i32,
    cachedheight: [i32; SCREENHEIGHT],
    cacheddistance: [i32; SCREENHEIGHT],
    cachedxstep: [i32; SCREENHEIGHT],
    cachedystep: [i32; SCREENHEIGHT],
    spanstart: [i32; 256],
    frontsector: usize,
    backsector: usize,
    rw_angle1: u32,
    scalestep: i32,
}


impl Renderer {
    pub fn new(res: &Res, screenblocks: i32, detail: i32) -> Renderer {
        let wad = &res.wad;
        let firstsprite = wad.num("S_START") + 1;
        let lastsprite = wad.num("S_END");
        let mut spritewidth = Vec::new();
        let mut spriteoffset = Vec::new();
        let mut spritetopoffset = Vec::new();
        for l in firstsprite..lastsprite {
            let p = wad.lump(l);
            let g = |o: usize| if p.len() >= 8 { i16at(p, o) << 16 } else { 0 };
            spritewidth.push(g(0));
            spriteoffset.push(g(4));
            spritetopoffset.push(g(6));
        }
        let sprites = SPRNAMES.iter().map(|n| load_sprite(wad, firstsprite, lastsprite, n)).collect();
        let mut openings = vec![0i16; SCREENWIDTH * 2];
        openings[SCREENWIDTH..].fill(-1);
        let mut r = Renderer {
            screen: vec![0; SCREENWIDTH * SCREENHEIGHT],
            colormaps: wad.get("COLORMAP").to_vec(),
            tex: (0..res.textures.len()).map(|i| load_texture(res, i)).collect(),
            firstsprite,
            spritewidth,
            spriteoffset,
            spritetopoffset,
            sprites,
            scaledviewwidth: 0,
            viewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            detailshift: detail,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            pspritescale: 0,
            pspriteiscale: 0,
            viewangletox: vec![0; 4096],
            xtoviewangle: vec![0; SCREENWIDTH + 1],
            clipangle: 0,
            yslope: vec![0; SCREENHEIGHT],
            distscale: vec![0; SCREENWIDTH],
            scalelight: [[0; MAXLIGHTSCALE]; LIGHTLEVELS],
            zlight: [[0; MAXLIGHTZ]; LIGHTLEVELS],
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewcos: 0,
            viewsin: 0,
            extralight: 0,
            fixedcolormap: 0,
            framecount: 0,
            fuzzpos: 0,
            solidsegs: Vec::new(),
            visplanes: Vec::new(),
            floorplane: NIL,
            ceilingplane: NIL,
            openings,
            floorclip: [0; SCREENWIDTH],
            ceilingclip: [0; SCREENWIDTH],
            drawsegs: Vec::new(),
            vissprites: Vec::new(),
            basexscale: 0,
            baseyscale: 0,
            cachedheight: [0; SCREENHEIGHT],
            cacheddistance: [0; SCREENHEIGHT],
            cachedxstep: [0; SCREENHEIGHT],
            cachedystep: [0; SCREENHEIGHT],
            spanstart: [0; 256],
            frontsector: NIL,
            backsector: NIL,
            rw_angle1: 0,
            scalestep: 0,
        };
        r.set_view_size(screenblocks);
        r
    }

    /// R_ExecuteSetViewSize
    fn set_view_size(&mut self, blocks: i32) {
        if blocks == 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = blocks * 32;
            self.viewheight = (blocks * 168 / 10) & !7;
        }
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy =
            if self.scaledviewwidth == 320 { 0 } else { (200 - SBARHEIGHT - self.viewheight) >> 1 };
        self.init_texture_mapping();
        self.pspritescale = FU * self.viewwidth / 320;
        self.pspriteiscale = FU * 320 / self.viewwidth;
        self.openings[..SCREENWIDTH].fill(self.viewheight as i16);
        for i in 0..self.viewheight {
            let dy = (((i - self.viewheight / 2) << 16) + FU / 2).abs();
            self.yslope[i as usize] = fdiv((self.viewwidth << self.detailshift) / 2 * FU, dy);
        }
        for i in 0..self.viewwidth as usize {
            let cosadj = fcos(fa(self.xtoviewangle[i])).abs();
            self.distscale[i] = fdiv(FU, cosadj);
        }
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) as i32 * 2) * NUMCOLORMAPS / LIGHTLEVELS as i32;
            for j in 0..MAXLIGHTSCALE {
                let level = startmap - j as i32 * 320 / (self.viewwidth << self.detailshift) / 2;
                self.scalelight[i][j] = level.clamp(0, NUMCOLORMAPS - 1) as u8;
            }
            for j in 0..MAXLIGHTZ {
                let scale = fdiv(160 * FU, (j as i32 + 1) << LIGHTZSHIFT) >> LIGHTSCALESHIFT;
                self.zlight[i][j] = (startmap - scale / 2).clamp(0, NUMCOLORMAPS - 1) as u8;
            }
        }
    }

    fn init_texture_mapping(&mut self) {
        // calc focallength so FIELDOFVIEW (2048) angles covers SCREENWIDTH
        let focal = fdiv(self.centerxfrac, FINETANGENT[2048 + 1024]);
        let vw = self.viewwidth;
        for i in 0..4096 {
            let ft = FINETANGENT[i];
            self.viewangletox[i] = if ft > FU * 2 {
                -1
            } else if ft < -FU * 2 {
                vw + 1
            } else {
                let t = fmul(ft, focal);
                ((self.centerxfrac - t + FU - 1) >> 16).clamp(-1, vw + 1)
            };
        }
        // xtoviewangle is the smallest view angle that maps to x
        for x in 0..=vw {
            let i = self.viewangletox.iter().position(|&v| v <= x).unwrap();
            self.xtoviewangle[x as usize] = ((i as u32) << ANGSHIFT).wrapping_sub(ANG90);
        }
        // take out the fencepost cases from viewangletox
        for v in self.viewangletox.iter_mut() {
            if *v == -1 {
                *v = 0;
            } else if *v == vw + 1 {
                *v = vw;
            }
        }
        self.clipangle = self.xtoviewangle[0];
    }

    // ---- column and span drawers ----

    #[allow(clippy::too_many_arguments)]
    fn draw_column(&mut self, mode: ColMode, x: i32, mut yl: i32, mut yh: i32, iscale: i32, texturemid: i32, src: &[u8], cmap: usize) {
        if mode == ColMode::Fuzz {
            // adjust borders
            if yl == 0 {
                yl = 1;
            }
            if yh == self.viewheight - 1 {
                yh = self.viewheight - 2;
            }
        }
        if yh < yl {
            return;
        }
        let wide = self.detailshift as usize;
        let mut dest = ((yl + self.viewwindowy) as usize) * SCREENWIDTH
            + ((x << self.detailshift) + self.viewwindowx) as usize;
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let cm = cmap * 256;
        for _ in yl..=yh {
            match mode {
                ColMode::Fuzz => {
                    for d in dest..=dest + wide {
                        let s = if FUZZOFFSET[self.fuzzpos] > 0 { d + SCREENWIDTH } else { d - SCREENWIDTH };
                        self.screen[d] = self.colormaps[6 * 256 + self.screen[s] as usize];
                    }
                    self.fuzzpos = (self.fuzzpos + 1) % FUZZOFFSET.len();
                }
                _ => {
                    // the original reads whatever follows short columns in memory
                    let mut p = src.get(((frac >> 16) & 127) as usize).copied().unwrap_or(0);
                    if let ColMode::Translated(t) = mode {
                        if p & 0xf0 == 0x70 {
                            p = (p & 0xf) | [0x60, 0x40, 0x20][t - 1];
                        }
                    }
                    let c = self.colormaps[cm + p as usize];
                    self.screen[dest..=dest + wide].fill(c);
                    frac = frac.wrapping_add(iscale);
                }
            }
            dest += SCREENWIDTH;
        }
    }

    fn wall_column<'a>(res: &'a Res, tex: &'a [TexData], t: usize, col: i32) -> &'a [u8] {
        let t = &tex[t];
        match t.cols[(col & t.widthmask) as usize] {
            ColSrc::Lump(l, o) => res.wad.lump(l).get(o..).unwrap_or(&[]),
            ColSrc::Composite(o) => t.composite.get(o..).unwrap_or(&[]),
        }
    }

    // ---- frame ----

    pub fn render_player_view(&mut self, g: &mut Game) {
        let p = &g.players[g.displayplayer];
        let m = &g.m[p.mo];
        self.viewx = m.x;
        self.viewy = m.y;
        self.viewz = p.viewz;
        self.viewangle = m.angle;
        self.extralight = p.extralight;
        self.fixedcolormap = p.fixedcolormap as usize;
        self.viewsin = fsin(fa(self.viewangle));
        self.viewcos = fcos(fa(self.viewangle));
        self.framecount += 1;
        // clear buffers
        self.solidsegs.clear();
        self.solidsegs.push((-0x7fffffff, -1));
        self.solidsegs.push((self.viewwidth, 0x7fffffff));
        self.drawsegs.clear();
        self.vissprites.clear();
        self.visplanes.clear();
        self.openings.truncate(SCREENWIDTH * 2);
        self.floorclip.fill(self.viewheight as i16);
        self.ceilingclip.fill(-1);
        self.cachedheight.fill(0);
        let a = fa(self.viewangle.wrapping_sub(ANG90)); // left to right mapping
        self.basexscale = fdiv(fcos(a), self.centerxfrac);
        self.baseyscale = fdiv(fsin(a), self.centerxfrac).wrapping_neg();

        if g.nodes.is_empty() {
            self.subsector(g, 0);
        } else {
            self.render_bsp_node(g, g.nodes.len() as u16 - 1);
        }
        self.draw_planes(g);
        self.draw_masked(g);
    }

    fn point_to_angle(&self, x: i32, y: i32) -> u32 {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let frac = if dx != 0 { fdiv(dy, dx) } else { 0 };
        let angle = fa(TANTOANGLE[(frac >> 5) as usize].wrapping_add(ANG90));
        fdiv(dx, fsin(angle)) // use as cosine
    }

    // ---- BSP traversal (r_bsp.c) ----

    fn render_bsp_node(&mut self, g: &mut Game, n: u16) {
        if n & 0x8000 != 0 {
            self.subsector(g, if n == 0xffff { 0 } else { (n & 0x7fff) as usize });
            return;
        }
        let node = g.nodes[n as usize];
        let side = point_on_node_side(self.viewx, self.viewy, &node.d);
        self.render_bsp_node(g, node.children[side]);
        // possibly divide back space
        if self.check_bbox(&node.bbox[side ^ 1]) {
            self.render_bsp_node(g, node.children[side ^ 1]);
        }
    }

    /// Clips an angle span to the view; None if it is completely outside.
    fn clip_angles(&self, angle1: u32, angle2: u32, span: u32) -> Option<(u32, u32)> {
        let clip = self.clipangle;
        let mut a1 = angle1;
        let mut a2 = angle2;
        let mut tspan = a1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return None; // totally off the left edge
            }
            a1 = clip;
        }
        let mut tspan = clip.wrapping_sub(a2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return None; // totally off the right edge
            }
            a2 = clip.wrapping_neg();
        }
        Some((a1, a2))
    }

    fn check_bbox(&self, b: &[i32; 4]) -> bool {
        // find the corners of the box that define the edges from current viewpoint
        let boxx = if self.viewx <= b[BOXLEFT] { 0 } else if self.viewx < b[BOXRIGHT] { 1 } else { 2 };
        let boxy = if self.viewy >= b[BOXTOP] { 0 } else if self.viewy > b[BOXBOTTOM] { 1 } else { 2 };
        const CHECKCOORD: [[usize; 4]; 11] = [
            [3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0, 0, 0, 0],
            [2, 0, 2, 1], [0, 0, 0, 0], [3, 1, 3, 0], [0, 0, 0, 0],
            [2, 0, 3, 1], [2, 1, 3, 1], [2, 1, 3, 0],
        ];
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = CHECKCOORD[boxpos];
        let angle1 = self.point_to_angle(b[c[0]], b[c[1]]).wrapping_sub(self.viewangle);
        let angle2 = self.point_to_angle(b[c[2]], b[c[3]]).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true; // sitting on a line
        }
        let Some((a1, a2)) = self.clip_angles(angle1, angle2, span) else { return false };
        // find the first clippost that touches the source post
        let sx1 = self.viewangletox[fa(a1.wrapping_add(ANG90))];
        let sx2 = self.viewangletox[fa(a2.wrapping_add(ANG90))];
        if sx1 == sx2 {
            return false; // does not cross a pixel
        }
        let sx2 = sx2 - 1;
        let s = self.solidsegs.iter().find(|s| s.1 >= sx2).unwrap();
        !(sx1 >= s.0 && sx2 <= s.1) // the clippost contains the new span
    }

    fn subsector(&mut self, g: &mut Game, num: usize) {
        let sub = g.subsectors[num];
        let sec = &g.sectors[sub.sector];
        self.frontsector = sub.sector;
        self.floorplane = if sec.floorheight < self.viewz {
            self.find_plane(g, sec.floorheight, sec.floorpic, sec.lightlevel)
        } else {
            NIL
        };
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == g.res.skyflat {
            self.find_plane(g, sec.ceilingheight, sec.ceilingpic, sec.lightlevel)
        } else {
            NIL
        };
        self.add_sprites(g, sub.sector);
        for i in sub.firstline..sub.firstline + sub.numlines {
            self.add_line(g, i);
        }
    }

    fn add_line(&mut self, g: &mut Game, seg: usize) {
        let s = g.segs[seg];
        let angle1 = self.point_to_angle(s.v1.x, s.v1.y);
        let angle2 = self.point_to_angle(s.v2.x, s.v2.y);
        // clip to view edges
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return; // back side
        }
        self.rw_angle1 = angle1; // global angle needed by segcalc
        let Some((a1, a2)) =
            self.clip_angles(angle1.wrapping_sub(self.viewangle), angle2.wrapping_sub(self.viewangle), span)
        else {
            return;
        };
        // the seg is in the view range, but not necessarily visible
        let x1 = self.viewangletox[fa(a1.wrapping_add(ANG90))];
        let x2 = self.viewangletox[fa(a2.wrapping_add(ANG90))];
        if x1 == x2 {
            return;
        }
        self.backsector = s.back;
        let solid = if s.back == NIL {
            true // single sided line
        } else {
            let f = &g.sectors[self.frontsector];
            let b = &g.sectors[s.back];
            if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight {
                true // closed door
            } else if b.ceilingheight != f.ceilingheight || b.floorheight != f.floorheight {
                false // window
            } else if b.ceilingpic == f.ceilingpic
                && b.floorpic == f.floorpic
                && b.lightlevel == f.lightlevel
                && g.sides[s.side].midtexture == 0
            {
                return; // reject empty lines used for triggers and special events
            } else {
                false
            }
        };
        if solid {
            self.clip_solid(g, seg, x1, x2 - 1);
        } else {
            self.clip_pass(g, seg, x1, x2 - 1);
        }
    }

    fn clip_solid(&mut self, g: &mut Game, seg: usize, first: i32, last: i32) {
        // find the first range that touches the range (adjacent pixels are touching)
        let start = self.solidsegs.iter().position(|s| s.1 >= first - 1).unwrap();
        let s = self.solidsegs[start];
        if first < s.0 {
            if last < s.0 - 1 {
                // post is entirely visible (above start), so insert a new clippost
                self.store_wall_range(g, seg, first, last);
                self.solidsegs.insert(start, (first, last));
                return;
            }
            // there is a fragment above *start
            self.store_wall_range(g, seg, first, s.0 - 1);
            self.solidsegs[start].0 = first;
        }
        // bottom contained in start?
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        loop {
            if last < self.solidsegs[next + 1].0 - 1 {
                // there is a fragment after *next
                self.store_wall_range(g, seg, self.solidsegs[next].1 + 1, last);
                self.solidsegs[start].1 = last;
                break;
            }
            // there is a fragment between two posts
            self.store_wall_range(g, seg, self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            next += 1;
            if last <= self.solidsegs[next].1 {
                // bottom is contained in next
                self.solidsegs[start].1 = self.solidsegs[next].1;
                break;
            }
        }
        // remove start+1 to next from the clip list
        self.solidsegs.drain(start + 1..=next);
    }

    fn clip_pass(&mut self, g: &mut Game, seg: usize, first: i32, last: i32) {
        let mut i = self.solidsegs.iter().position(|s| s.1 >= first - 1).unwrap();
        let s = self.solidsegs[i];
        if first < s.0 {
            if last < s.0 - 1 {
                self.store_wall_range(g, seg, first, last);
                return;
            }
            self.store_wall_range(g, seg, first, s.0 - 1);
        }
        if last <= s.1 {
            return;
        }
        while last >= self.solidsegs[i + 1].0 - 1 {
            self.store_wall_range(g, seg, self.solidsegs[i].1 + 1, self.solidsegs[i + 1].0 - 1);
            i += 1;
            if last <= self.solidsegs[i].1 {
                return;
            }
        }
        self.store_wall_range(g, seg, self.solidsegs[i].1 + 1, last);
    }

    // ---- walls (r_segs.c) ----

    fn scale_from_global_angle(&self, visangle: u32, normal: u32, dist: i32) -> i32 {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normal));
        // both sines are always positive
        let num = fmul(self.projection, fsin(fa(angleb))) << self.detailshift;
        let den = fmul(dist, fsin(fa(anglea)));
        if den > num >> 16 { fdiv(num, den).clamp(256, 64 * FU) } else { 64 * FU }
    }

    /// Light table row for a wall, with fake contrast.
    fn wall_light(&self, light: i32, s: &Seg) -> usize {
        let mut l = (light >> LIGHTSEGSHIFT) + self.extralight;
        if s.v1.y == s.v2.y {
            l -= 1;
        } else if s.v1.x == s.v2.x {
            l += 1;
        }
        l.clamp(0, LIGHTLEVELS as i32 - 1) as usize
    }

    fn scale_map(&self, row: usize, scale: i32) -> usize {
        if self.fixedcolormap != 0 {
            return self.fixedcolormap;
        }
        self.scalelight[row][((scale >> LIGHTSCALESHIFT) as usize).min(MAXLIGHTSCALE - 1)] as usize
    }

    fn store_wall_range(&mut self, g: &mut Game, seg: usize, start: i32, stop: i32) {
        // don't overflow and crash
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        if start >= self.viewwidth || start > stop {
            panic!("Bad R_RenderWallRange: {start} to {stop}");
        }
        let s = g.segs[seg];
        let sidedef = g.sides[s.side];
        let lflags = g.lines[s.line].flags;
        let texheight = |t: i32| g.res.textures[t as usize].height << 16;
        // calculate rw_distance for scale calculation
        let normal = s.angle.wrapping_add(ANG90);
        let offsetangle = (normal.wrapping_sub(self.rw_angle1) as i32).unsigned_abs().min(ANG90);
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(s.v1.x, s.v1.y);
        let distance = fmul(hyp, fsin(fa(distangle)));
        // calculate scale at both ends and step
        let scale_at = |x: i32| {
            self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[x as usize]), normal, distance)
        };
        let mut rw_scale = scale_at(start);
        let mut ds = DrawSeg {
            curline: seg, x1: start, x2: stop, scale1: rw_scale, scale2: rw_scale, scalestep: 0, silhouette: 0,
            bsilheight: 0, tsilheight: 0, sprtopclip: NOCLIP, sprbottomclip: NOCLIP, maskedcol: NOCLIP,
        };
        if stop > start {
            ds.scale2 = scale_at(stop);
            self.scalestep = ds.scale2.wrapping_sub(rw_scale) / (stop - start);
            ds.scalestep = self.scalestep;
        }
        let scalestep = self.scalestep;
        // calculate texture boundaries and decide if floor / ceiling marks are needed
        let f = &g.sectors[self.frontsector];
        let vz = self.viewz;
        let mut worldtop = f.ceilingheight.wrapping_sub(vz);
        let mut worldbottom = f.floorheight.wrapping_sub(vz);
        let (mut midtexture, mut toptexture, mut bottomtexture) = (0, 0, 0);
        let (mut midmid, mut topmid, mut bottommid) = (0i32, 0i32, 0i32);
        let mut masked = NOCLIP;
        let (mut worldhigh, mut worldlow) = (0, 0);
        let (mut markfloor, mut markceiling);
        if self.backsector == NIL {
            midtexture = g.texturetranslation[sidedef.midtexture as usize] as usize;
            // a single sided line is terminal, so it must mark ends
            markfloor = true;
            markceiling = true;
            midmid = if lflags & ML_DONTPEGBOTTOM != 0 {
                f.floorheight.wrapping_add(texheight(sidedef.midtexture)).wrapping_sub(vz)
            } else {
                worldtop
            };
            midmid = midmid.wrapping_add(sidedef.rowoffset);
            ds.silhouette = SIL_BOTTOM | SIL_TOP;
            ds.sprtopclip = SCREENHEIGHTARRAY;
            ds.sprbottomclip = NEGONEARRAY;
            ds.bsilheight = i32::MAX;
            ds.tsilheight = i32::MIN;
        } else {
            let b = &g.sectors[self.backsector];
            if f.floorheight > b.floorheight {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = f.floorheight;
            } else if b.floorheight > vz {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = i32::MAX;
            }
            if f.ceilingheight < b.ceilingheight {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = f.ceilingheight;
            } else if b.ceilingheight < vz {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = i32::MIN;
            }
            if b.ceilingheight <= f.floorheight {
                ds.sprbottomclip = NEGONEARRAY;
                ds.bsilheight = i32::MAX;
                ds.silhouette |= SIL_BOTTOM;
            }
            if b.floorheight >= f.ceilingheight {
                ds.sprtopclip = SCREENHEIGHTARRAY;
                ds.tsilheight = i32::MIN;
                ds.silhouette |= SIL_TOP;
            }
            worldhigh = b.ceilingheight.wrapping_sub(vz);
            worldlow = b.floorheight.wrapping_sub(vz);
            // hack to allow height changes in outdoor areas
            if f.ceilingpic == g.res.skyflat && b.ceilingpic == g.res.skyflat {
                worldtop = worldhigh;
            }
            markfloor = worldlow != worldbottom || b.floorpic != f.floorpic || b.lightlevel != f.lightlevel;
            markceiling = worldhigh != worldtop || b.ceilingpic != f.ceilingpic || b.lightlevel != f.lightlevel;
            if b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight {
                // closed door
                markceiling = true;
                markfloor = true;
            }
            if worldhigh < worldtop {
                toptexture = g.texturetranslation[sidedef.toptexture as usize] as usize;
                topmid = if lflags & ML_DONTPEGTOP != 0 {
                    worldtop
                } else {
                    b.ceilingheight.wrapping_add(texheight(sidedef.toptexture)).wrapping_sub(vz)
                };
            }
            if worldlow > worldbottom {
                bottomtexture = g.texturetranslation[sidedef.bottomtexture as usize] as usize;
                // when bottom unpegged, the top of the texture is at the top of the wall
                bottommid = if lflags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow };
            }
            topmid = topmid.wrapping_add(sidedef.rowoffset);
            bottommid = bottommid.wrapping_add(sidedef.rowoffset);
            // allocate space for masked texture tables
            if sidedef.midtexture != 0 {
                masked = self.openings.len() as isize - start as isize;
                ds.maskedcol = masked;
                self.openings.resize(self.openings.len() + (stop + 1 - start) as usize, 0);
            }
        }
        // calculate rw_offset (only needed for textured lines)
        let has_masked = masked != NOCLIP;
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || has_masked;
        let (mut rw_offset, mut centerangle, mut lightrow) = (0i32, 0u32, 0);
        if segtextured {
            let mut oa = normal.wrapping_sub(self.rw_angle1);
            if oa > ANG180 {
                oa = oa.wrapping_neg();
            }
            rw_offset = fmul(hyp, fsin(fa(oa.min(ANG90))));
            if normal.wrapping_sub(self.rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(sidedef.textureoffset).wrapping_add(s.offset);
            centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(normal);
            lightrow = self.wall_light(f.lightlevel, &s);
        }
        // if a floor / ceiling plane is on the wrong side of the view plane, it is definitely
        // invisible and doesn't need to be marked
        if f.floorheight >= vz {
            markfloor = false; // above view plane
        }
        if f.ceilingheight <= vz && f.ceilingpic != g.res.skyflat {
            markceiling = false; // below view plane
        }
        // calculate incremental stepping values for texture edges
        worldtop >>= 4;
        worldbottom >>= 4;
        let cy = self.centeryfrac >> 4;
        let edge = |w: i32| (cy.wrapping_sub(fmul(w, rw_scale)), fmul(scalestep, w).wrapping_neg());
        let (mut topfrac, topstep) = edge(worldtop);
        let (mut bottomfrac, bottomstep) = edge(worldbottom);
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if self.backsector != NIL {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                (pixhigh, pixhighstep) = edge(worldhigh);
            }
            if worldlow > worldbottom {
                (pixlow, pixlowstep) = edge(worldlow);
            }
        }
        // render it
        if markceiling && self.ceilingplane != NIL {
            self.ceilingplane = self.check_plane(self.ceilingplane, start, stop);
        }
        if markfloor && self.floorplane != NIL {
            self.floorplane = self.check_plane(self.floorplane, start, stop);
        }

        // R_RenderSegLoop
        for x in start..=stop {
            let xu = x as usize;
            let (cc, fc) = (self.ceilingclip[xu] as i32, self.floorclip[xu] as i32);
            // mark floor / ceiling areas; no space above wall?
            let yl = ((topfrac + HEIGHTUNIT - 1) >> HEIGHTBITS).max(cc + 1);
            if markceiling {
                let top = cc + 1;
                let bottom = (yl - 1).min(fc - 1);
                if top <= bottom && self.ceilingplane != NIL {
                    let pl = &mut self.visplanes[self.ceilingplane];
                    pl.top[xu + 1] = top as u8;
                    pl.bottom[xu + 1] = bottom as u8;
                }
            }
            let yh = (bottomfrac >> HEIGHTBITS).min(fc - 1);
            if markfloor {
                let top = (yh + 1).max(cc + 1);
                let bottom = fc - 1;
                if top <= bottom && self.floorplane != NIL {
                    let pl = &mut self.visplanes[self.floorplane];
                    pl.top[xu + 1] = top as u8;
                    pl.bottom[xu + 1] = bottom as u8;
                }
            }
            // texturecolumn and lighting are independent of wall tiers
            let (mut texturecolumn, mut cmap, mut iscale) = (0, 0, 0);
            if segtextured {
                let angle = fa(centerangle.wrapping_add(self.xtoviewangle[xu]));
                let tan = if angle < 4096 { FINETANGENT[angle] } else { FINESINE[angle - 4096] };
                texturecolumn = rw_offset.wrapping_sub(fmul(tan, distance)) >> 16;
                cmap = self.scale_map(lightrow, rw_scale);
                iscale = (0xffff_ffffu32 / rw_scale as u32) as i32;
            }
            // draw the wall tiers
            if midtexture != 0 {
                // single sided line
                self.draw_wall(g, midtexture, texturecolumn, x, yl, yh, iscale, midmid, cmap);
                self.ceilingclip[xu] = self.viewheight as i16;
                self.floorclip[xu] = -1;
            } else {
                // two sided line
                if toptexture != 0 {
                    let mid = (pixhigh >> HEIGHTBITS).min(fc - 1);
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= yl {
                        self.draw_wall(g, toptexture, texturecolumn, x, yl, mid, iscale, topmid, cmap);
                        self.ceilingclip[xu] = mid as i16;
                    } else {
                        self.ceilingclip[xu] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xu] = (yl - 1) as i16; // no top wall
                }
                if bottomtexture != 0 {
                    let mid =
                        ((pixlow + HEIGHTUNIT - 1) >> HEIGHTBITS).max(self.ceilingclip[xu] as i32 + 1);
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    if mid <= yh {
                        self.draw_wall(g, bottomtexture, texturecolumn, x, mid, yh, iscale, bottommid, cmap);
                        self.floorclip[xu] = mid as i16;
                    } else {
                        self.floorclip[xu] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xu] = (yh + 1) as i16; // no bottom wall
                }
                if has_masked {
                    // save texturecol for backdrawing of masked mid texture
                    self.openings[(masked + x as isize) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }

        // save sprite clipping info
        let range = start as usize..stop as usize + 1;
        if (ds.silhouette & SIL_TOP != 0 || has_masked) && ds.sprtopclip == NOCLIP {
            ds.sprtopclip = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.ceilingclip[range.clone()]);
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || has_masked) && ds.sprbottomclip == NOCLIP {
            ds.sprbottomclip = self.openings.len() as isize - start as isize;
            self.openings.extend_from_slice(&self.floorclip[range]);
        }
        if has_masked && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if has_masked && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_wall(&mut self, g: &Game, tex: usize, col: i32, x: i32, yl: i32, yh: i32, iscale: i32, mid: i32, cmap: usize) {
        if yl > yh {
            return;
        }
        let texs = std::mem::take(&mut self.tex);
        let src = Self::wall_column(&g.res, &texs, tex, col);
        self.draw_column(ColMode::Normal, x, yl, yh, iscale, mid, src, cmap);
        self.tex = texs;
    }

    fn render_masked_seg_range(&mut self, g: &Game, di: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[di];
        let s = g.segs[ds.curline];
        let (f, b) = (&g.sectors[s.front], &g.sectors[s.back]);
        let side = &g.sides[s.side];
        let texnum = g.texturetranslation[side.midtexture as usize] as usize;
        let row = self.wall_light(f.lightlevel, &s);
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        // find positioning
        let mut mid = if g.lines[s.line].flags & ML_DONTPEGBOTTOM != 0 {
            f.floorheight.max(b.floorheight).wrapping_add(g.res.textures[texnum].height << 16)
        } else {
            f.ceilingheight.min(b.ceilingheight)
        };
        mid = mid.wrapping_sub(self.viewz).wrapping_add(side.rowoffset);
        let texs = std::mem::take(&mut self.tex);
        for x in x1..=x2 {
            let ci = (ds.maskedcol + x as isize) as usize;
            let col = self.openings[ci];
            if col != DRAWN {
                let cmap = self.scale_map(row, spryscale);
                let iscale = (0xffff_ffffu32 / spryscale as u32) as i32;
                let fclip = self.openings[(ds.sprbottomclip + x as isize) as usize] as i32;
                let cclip = self.openings[(ds.sprtopclip + x as isize) as usize] as i32;
                // the column is drawn as posts: 3 bytes before the pixels starts the post header
                let t = &texs[texnum];
                let data = match t.cols[(col as i32 & t.widthmask) as usize] {
                    ColSrc::Lump(l, o) => g.res.wad.lump(l).get(o - 3..).unwrap_or(&[]),
                    ColSrc::Composite(o) if o >= 3 => &t.composite[o - 3..],
                    ColSrc::Composite(_) => &[],
                };
                self.draw_masked_column(ColMode::Normal, data, x, spryscale, iscale, mid, cmap, fclip, cclip);
                self.openings[ci] = DRAWN;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
        self.tex = texs;
    }

    // ---- visplanes (r_plane.c) ----

    fn new_plane(&mut self, height: i32, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        self.visplanes.push(Visplane {
            height, picnum, lightlevel, minx, maxx, top: [0xff; SCREENWIDTH + 2], bottom: [0; SCREENWIDTH + 2],
        });
        self.visplanes.len() - 1
    }

    fn find_plane(&mut self, g: &Game, mut height: i32, picnum: i32, mut light: i32) -> usize {
        if picnum == g.res.skyflat {
            height = 0; // all skys map together
            light = 0;
        }
        self.visplanes.iter().position(|p| p.height == height && p.picnum == picnum && p.lightlevel == light)
            .unwrap_or_else(|| self.new_plane(height, picnum, light, SCREENWIDTH as i32, -1))
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &mut self.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        if (intrl..=intrh).all(|x| p.top[x as usize + 1] == 0xff) {
            p.minx = unionl;
            p.maxx = unionh;
            return pl; // use the same one
        }
        let (h, pic, l) = (p.height, p.picnum, p.lightlevel);
        self.new_plane(h, pic, l, start, stop)
    }

    fn draw_planes(&mut self, g: &Game) {
        let planes = std::mem::take(&mut self.visplanes);
        let texs = std::mem::take(&mut self.tex);
        for mut pl in planes {
            if pl.minx > pl.maxx {
                continue;
            }
            if pl.picnum == g.res.skyflat {
                // the sky is always drawn full bright, even with the invulnerability map
                let iscale = self.pspriteiscale >> self.detailshift;
                for x in pl.minx..=pl.maxx {
                    let (yl, yh) = (pl.top[x as usize + 1] as i32, pl.bottom[x as usize + 1] as i32);
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let src = Self::wall_column(&g.res, &texs, g.skytexture as usize, angle as i32);
                        self.draw_column(ColMode::Normal, x, yl, yh, iscale, 100 * FU, src, 0);
                    }
                }
                continue;
            }
            let flat = g.res.wad.lump(g.res.firstflat + g.flattranslation[pl.picnum as usize] as usize);
            let planeheight = pl.height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((pl.lightlevel >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1);
            pl.top[pl.maxx as usize + 2] = 0xff;
            pl.top[pl.minx as usize] = 0xff;
            for x in pl.minx..=pl.maxx + 1 {
                let i = x as usize;
                // R_MakeSpans
                let (mut t1, mut b1) = (pl.top[i] as i32, pl.bottom[i] as i32);
                let (mut t2, mut b2) = (pl.top[i + 1] as i32, pl.bottom[i + 1] as i32);
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(flat, planeheight, light as usize, t1, self.spanstart[t1 as usize], x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(flat, planeheight, light as usize, b1, self.spanstart[b1 as usize], x - 1);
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
        self.tex = texs;
    }

    fn map_plane(&mut self, flat: &[u8], planeheight: i32, light: usize, y: i32, x1: i32, x2: i32) {
        let yu = y as usize;
        if planeheight != self.cachedheight[yu] {
            self.cachedheight[yu] = planeheight;
            let d = fmul(planeheight, self.yslope[yu]);
            self.cacheddistance[yu] = d;
            self.cachedxstep[yu] = fmul(d, self.basexscale);
            self.cachedystep[yu] = fmul(d, self.baseyscale);
        }
        let distance = self.cacheddistance[yu];
        let length = fmul(distance, self.distscale[x1 as usize]);
        let a = fa(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fmul(fcos(a), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fmul(fsin(a), length));
        let cmap = if self.fixedcolormap != 0 {
            self.fixedcolormap
        } else {
            self.zlight[light][((distance >> LIGHTZSHIFT) as u32 as usize).min(MAXLIGHTZ - 1)] as usize
        };
        // R_DrawSpan: x and y positions are packed as 6.10 fixed point into one word
        let pack = |x: i32, y: i32| (((x as u32) << 10) & 0xffff_0000) | (((y as u32) >> 6) & 0xffff);
        let mut position = pack(xfrac, yfrac);
        let step = pack(self.cachedxstep[yu], self.cachedystep[yu]);
        let wide = self.detailshift as usize;
        let mut dest =
            (y + self.viewwindowy) as usize * SCREENWIDTH + ((x1 << self.detailshift) + self.viewwindowx) as usize;
        for _ in x1..=x2 {
            let spot = ((position >> 4) & 0x0fc0) | (position >> 26);
            let c = self.colormaps[cmap * 256 + flat[spot as usize] as usize];
            self.screen[dest..=dest + wide].fill(c);
            dest += 1 + wide;
            position = position.wrapping_add(step);
        }
    }

    // ---- sprites (r_things.c) ----

    fn light_row(&self, light: i32) -> usize {
        ((light >> LIGHTSEGSHIFT) + self.extralight).clamp(0, LIGHTLEVELS as i32 - 1) as usize
    }

    fn add_sprites(&mut self, g: &mut Game, sec: usize) {
        // a sector might have been split into several subsectors during BSP building
        if g.sectors[sec].rvalid == self.framecount {
            return;
        }
        g.sectors[sec].rvalid = self.framecount;
        let row = self.light_row(g.sectors[sec].lightlevel);
        let mut t = g.sectors[sec].thinglist;
        while t != NIL {
            self.project_sprite(g, &g.m[t], row);
            t = g.m[t].snext;
        }
    }

    fn sprite_frame(&self, sprite: i32, frame: i32) -> SpriteFrame {
        let f = self.sprites[sprite as usize].get((frame & 0x7fff) as usize).copied().unwrap_or_default();
        if !f.present {
            panic!("R_ProjectSprite: invalid sprite frame {} : {}", SPRNAMES[sprite as usize], frame);
        }
        f
    }

    fn project_sprite(&mut self, _g: &Game, m: &Mobj, row: usize) {
        // transform the origin point
        let tr_x = m.x.wrapping_sub(self.viewx);
        let tr_y = m.y.wrapping_sub(self.viewy);
        let tz = fmul(tr_x, self.viewcos).wrapping_add(fmul(tr_y, self.viewsin));
        if tz < MINZ {
            return; // thing is behind view plane
        }
        let xscale = fdiv(self.projection, tz);
        let mut tx = fmul(tr_y, self.viewcos).wrapping_sub(fmul(tr_x, self.viewsin)).wrapping_neg();
        // -(gyt+gxt) with gxt = -FixedMul(tr_x, viewsin)
        if tx.wrapping_abs() > (tz << 2) {
            return; // too far off the side
        }
        let f = self.sprite_frame(m.sprite, m.frame);
        let rot = if f.rotate {
            let ang = self.point_to_angle(m.x, m.y);
            (ang.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize
        } else {
            0
        };
        let (lump, flip) = (f.lump[rot], f.flip[rot]);
        // calculate edges of the shape
        tx = tx.wrapping_sub(self.spriteoffset[lump]);
        let x1 = self.centerxfrac.wrapping_add(fmul(tx, xscale)) >> 16;
        if x1 > self.viewwidth {
            return; // off the right side
        }
        tx = tx.wrapping_add(self.spritewidth[lump]);
        let x2 = (self.centerxfrac.wrapping_add(fmul(tx, xscale)) >> 16) - 1;
        if x2 < 0 {
            return; // off the left side
        }
        let gzt = m.z.wrapping_add(self.spritetopoffset[lump]);
        let iscale = fdiv(FU, xscale);
        let (mut startfrac, xiscale) =
            if flip { (self.spritewidth[lump] - 1, iscale.wrapping_neg()) } else { (0, iscale) };
        let vx1 = x1.max(0);
        if vx1 > x1 {
            startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
        }
        let colormap = if m.flags & MF_SHADOW != 0 {
            None
        } else if self.fixedcolormap != 0 {
            Some(self.fixedcolormap)
        } else if m.frame & 0x8000 != 0 {
            Some(0)
        } else {
            let i = (xscale >> (LIGHTSCALESHIFT - self.detailshift)) as usize;
            Some(self.scalelight[row][i.min(MAXLIGHTSCALE - 1)] as usize)
        };
        let v = VisSprite {
            x1: vx1,
            x2: x2.min(self.viewwidth - 1),
            gx: m.x,
            gy: m.y,
            gz: m.z,
            gzt,
            startfrac,
            scale: xscale << self.detailshift,
            xiscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            patch: lump,
            colormap,
            mobjflags: m.flags,
        };
        // R_NewVisSprite: sprites beyond the limit are dropped
        if self.vissprites.len() < MAXVISSPRITES {
            self.vissprites.push(v);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(&mut self, mode: ColMode, data: &[u8], x: i32, spryscale: i32, iscale: i32, mid: i32, cmap: usize, fclip: i32, cclip: i32) {
        let sprtopscreen = self.centeryfrac.wrapping_sub(fmul(mid, spryscale));
        let mut p = 0;
        while p + 1 < data.len() && data[p] != 0xff {
            let (topdelta, length) = (data[p] as i32, data[p + 1] as i32);
            // calculate unclipped screen coordinates for post
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let yl = (topscreen.wrapping_add(FU - 1) >> 16).max(cclip + 1);
            let yh = (bottomscreen.wrapping_sub(1) >> 16).min(fclip - 1);
            if yl <= yh {
                let src = data.get(p + 3..).unwrap_or(&[]);
                self.draw_column(mode, x, yl, yh, iscale, mid.wrapping_sub(topdelta << 16), src, cmap);
            }
            p += length as usize + 4;
        }
    }

    fn draw_vis_sprite(&mut self, g: &Game, v: &VisSprite, fclip: &dyn Fn(usize) -> i32, cclip: &dyn Fn(usize) -> i32) {
        let patch = g.res.wad.lump(self.firstsprite + v.patch);
        let trans = ((v.mobjflags >> 26) & 3) as usize;
        let mode = match v.colormap {
            None => ColMode::Fuzz,
            Some(_) if trans != 0 => ColMode::Translated(trans),
            _ => ColMode::Normal,
        };
        let iscale = v.xiscale.wrapping_abs() >> self.detailshift;
        let mut frac = v.startfrac;
        for x in v.x1..=v.x2 {
            let col = (frac >> 16) as usize;
            if col >= i16at(patch, 0) as usize {
                panic!("R_DrawSpriteRange: bad texturecolumn");
            }
            let ofs = i32at(patch, 8 + col * 4) as usize;
            let (f, c) = (fclip(x as usize), cclip(x as usize));
            self.draw_masked_column(mode, &patch[ofs..], x, v.scale, iscale, v.texturemid, v.colormap.unwrap_or(0), f, c);
            frac = frac.wrapping_add(v.xiscale);
        }
    }

    fn point_on_seg_side(x: i32, y: i32, s: &Seg) -> bool {
        let d = Divline { x: s.v1.x, y: s.v1.y, dx: s.v2.x.wrapping_sub(s.v1.x), dy: s.v2.y.wrapping_sub(s.v1.y) };
        point_on_node_side(x, y, &d) != 0
    }

    fn draw_sprite(&mut self, g: &Game, spr: &VisSprite) {
        let mut clipbot = [-2i16; SCREENWIDTH];
        let mut cliptop = [-2i16; SCREENWIDTH];
        // scan drawsegs from end to start for obscuring segs; the first drawseg that has a
        // greater scale is the clip seg
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            // determine if the drawseg obscures the sprite
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedcol == NOCLIP) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let lowscale = ds.scale1.min(ds.scale2);
            let scale = ds.scale1.max(ds.scale2);
            if scale < spr.scale
                || (lowscale < spr.scale && !Self::point_on_seg_side(spr.gx, spr.gy, &g.segs[ds.curline]))
            {
                // masked mid texture?
                if ds.maskedcol != NOCLIP {
                    self.render_masked_seg_range(g, i, r1, r2);
                }
                continue; // seg is behind sprite
            }
            // clip this piece of the sprite
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight {
                sil &= !SIL_BOTTOM;
            }
            if spr.gzt <= ds.tsilheight {
                sil &= !SIL_TOP;
            }
            for x in r1 as usize..=r2 as usize {
                if sil & SIL_BOTTOM != 0 && clipbot[x] == -2 {
                    clipbot[x] = self.openings[(ds.sprbottomclip + x as isize) as usize];
                }
                if sil & SIL_TOP != 0 && cliptop[x] == -2 {
                    cliptop[x] = self.openings[(ds.sprtopclip + x as isize) as usize];
                }
            }
        }
        // all clipping has been performed, so draw the sprite; check for unclipped columns
        let vh = self.viewheight;
        self.draw_vis_sprite(
            g,
            spr,
            &|x| if clipbot[x] == -2 { vh } else { clipbot[x] as i32 },
            &|x| if cliptop[x] == -2 { -1 } else { cliptop[x] as i32 },
        );
    }

    fn draw_player_sprites(&mut self, g: &Game) {
        let p = &g.players[g.displayplayer];
        let sec = g.subsectors[g.m[p.mo].subsector].sector;
        let row = self.light_row(g.sectors[sec].lightlevel);
        for psp in &p.psprites {
            if psp.state == 0 {
                continue;
            }
            let st = g.res.states[psp.state as usize];
            let f = self.sprite_frame(st.sprite, st.frame);
            let (lump, flip) = (f.lump[0], f.flip[0]);
            // calculate edges of the shape
            let mut tx = psp.sx.wrapping_sub(160 * FU).wrapping_sub(self.spriteoffset[lump]);
            let x1 = self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale)) >> 16;
            if x1 > self.viewwidth {
                continue; // off the right side
            }
            tx = tx.wrapping_add(self.spritewidth[lump]);
            let x2 = (self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale)) >> 16) - 1;
            if x2 < 0 {
                continue; // off the left side
            }
            let (mut startfrac, xiscale) =
                if flip { (self.spritewidth[lump] - 1, -self.pspriteiscale) } else { (0, self.pspriteiscale) };
            let vx1 = x1.max(0);
            if vx1 > x1 {
                startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
            }
            let inv = p.powers[PW_INVIS];
            let colormap = if inv > 4 * 32 || inv & 8 != 0 {
                None // shadow draw
            } else if self.fixedcolormap != 0 {
                Some(self.fixedcolormap)
            } else if st.frame & 0x8000 != 0 {
                Some(0)
            } else {
                Some(self.scalelight[row][MAXLIGHTSCALE - 1] as usize)
            };
            let v = VisSprite {
                x1: vx1,
                x2: x2.min(self.viewwidth - 1),
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac,
                scale: self.pspritescale << self.detailshift,
                xiscale,
                texturemid: (BASEYCENTER << 16) + FU / 2 - (psp.sy - self.spritetopoffset[lump]),
                patch: lump,
                colormap,
                mobjflags: 0,
            };
            let vh = self.viewheight;
            self.draw_vis_sprite(g, &v, &|_| vh, &|_| -1);
        }
    }

    fn draw_masked(&mut self, g: &Game) {
        // back to front; the original's selection sort keeps the order of equal scales
        let mut order = std::mem::take(&mut self.vissprites);
        order.sort_by_key(|v| v.scale);
        for v in &order {
            self.draw_sprite(g, v);
        }
        self.vissprites = order;
        // render any remaining masked mid textures
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.maskedcol != NOCLIP {
                self.render_masked_seg_range(g, i, ds.x1, ds.x2);
            }
        }
        self.draw_player_sprites(g);
    }
}

fn load_texture(res: &Res, n: usize) -> TexData {
    let t = &res.textures[n];
    let w = t.width as usize;
    let mut widthmask = 1;
    while widthmask * 2 <= t.width {
        widthmask <<= 1;
    }
    // R_GenerateLookup: columns covered by a single patch are used straight from its lump
    let mut count = vec![0u8; w];
    let mut cols = vec![ColSrc::Composite(0); w];
    let span = |p: &crate::res::TexPatch, lump: &[u8]| {
        let x2 = (p.originx + i16at(lump, 0)).min(t.width);
        p.originx.max(0)..x2
    };
    for p in &t.patches {
        let lump = res.wad.lump(p.lump);
        for x in span(p, lump) {
            count[x as usize] = count[x as usize].saturating_add(1);
            let ofs = i32at(lump, 8 + (x - p.originx) as usize * 4) as usize;
            cols[x as usize] = ColSrc::Lump(p.lump, ofs + 3);
        }
    }
    let mut size = 0;
    for x in 0..w {
        if count[x] != 1 {
            cols[x] = ColSrc::Composite(size);
            size += t.height as usize;
        }
    }
    // R_GenerateComposite
    let mut composite = vec![0u8; size];
    for p in &t.patches {
        let lump = res.wad.lump(p.lump);
        for x in span(p, lump) {
            let ColSrc::Composite(base) = cols[x as usize] else { continue };
            let mut o = i32at(lump, 8 + (x - p.originx) as usize * 4) as usize;
            while lump[o] != 0xff {
                let length = lump[o + 1] as i32;
                let mut pos = p.originy + lump[o] as i32;
                let mut n = length;
                if pos < 0 {
                    n += pos; // sic: the source pointer is not advanced
                    pos = 0;
                }
                n = n.min(t.height - pos);
                if n > 0 {
                    let (d, s, n) = (base + pos as usize, o + 3, n as usize);
                    composite[d..d + n].copy_from_slice(&lump[s..s + n]);
                }
                o += length as usize + 4;
            }
        }
    }
    TexData { widthmask: widthmask - 1, cols, composite }
}

fn load_sprite(wad: &Wad, first: usize, last: usize, name: &str) -> Vec<SpriteFrame> {
    let mut frames: Vec<SpriteFrame> = Vec::new();
    for l in first..last {
        let n = wad.lumps[l].name.as_bytes();
        if n.len() < 6 || &n[..4] != name.as_bytes() {
            continue;
        }
        let mut install = |frame: u8, rot: u8, flip: bool| {
            let f = frame.wrapping_sub(b'A') as usize;
            let r = rot.wrapping_sub(b'0') as usize;
            if f >= 29 || r > 8 {
                return;
            }
            if frames.len() <= f {
                frames.resize(f + 1, SpriteFrame::default());
            }
            let fr = &mut frames[f];
            fr.present = true;
            if r == 0 {
                // the lump should be used for all rotations
                fr.rotate = false;
                fr.lump = [l - first; 8];
                fr.flip = [flip; 8];
            } else {
                fr.rotate = true;
                fr.lump[r - 1] = l - first;
                fr.flip[r - 1] = flip;
            }
        };
        install(n[4], n[5], false);
        if n.len() >= 8 {
            install(n[6], n[7], true);
        }
    }
    frames
}
