//! Software 3D renderer (spec ch09, ch17.6). Reads the game state, never changes it:
//! linedefs that became visible are collected in `mapped` and flagged by the caller.
use crate::game::*;
use crate::gfx::Gfx;
use crate::level::*;
use crate::math::*;
use crate::tables::*;
use crate::wad::{rd16, rd32, Wad};

const W: usize = 320;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = W * 64;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const LIGHTLEVELS: i32 = 16;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const FF_FULLBRIGHT: i32 = 0x8000;
const FF_FRAMEMASK: i32 = 0x7fff;
/// "colormap" of shadow sprites: draw with the fuzz effect
const FUZZ: usize = usize::MAX;
const NONE: usize = usize::MAX;
const MAXSHORT: i16 = 0x7fff;

#[rustfmt::skip]
const FUZZOFFSET: [i8; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1,
    -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

const CHECKCOORD: [[usize; 4]; 12] = [
    [3, 0, 2, 1], [3, 0, 2, 0], [3, 1, 2, 0], [0; 4], [2, 0, 2, 1], [0; 4], [3, 1, 3, 0], [0; 4], [2, 0, 3, 1],
    [2, 1, 3, 1], [2, 1, 3, 0], [0; 4],
];

#[derive(Clone, Copy, PartialEq)]
enum Clip {
    None,
    /// screenheightarray
    Height,
    /// negonearray
    NegOne,
    /// openings, with the index of column 0
    Pool(isize),
}

#[derive(Clone, Copy)]
struct DrawSeg {
    seg: usize,
    x1: i32,
    x2: i32,
    scale1: i32,
    scale2: i32,
    scalestep: i32,
    silhouette: i32,
    bsilheight: i32,
    tsilheight: i32,
    sprtopclip: Clip,
    sprbottomclip: Clip,
    maskedcol: Clip,
}

struct Visplane {
    height: i32,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    /// index 0 is column -1
    top: [u8; W + 2],
    bottom: [u8; W + 2],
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
    colormap: usize,
    flags: i32,
}

/// Which column drawer is active.
#[derive(Clone, Copy, PartialEq)]
enum ColFunc {
    Base,
    Fuzz,
    Translated(usize),
}

pub struct Render {
    // view size (§5)
    pub setblocks: i32,
    pub setdetail: i32,
    pub setsizeneeded: bool,
    pub scaledviewwidth: i32,
    pub viewheight: i32,
    viewwidth: i32,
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
    xtoviewangle: [u32; W + 1],
    clipangle: u32,
    yslope: [i32; 200],
    distscale: [i32; W],
    /// colormap byte offsets
    scalelight: [[usize; 48]; 16],
    zlight: [[usize; 128]; 16],

    // per frame
    viewx: i32,
    viewy: i32,
    viewz: i32,
    viewangle: u32,
    viewsin: i32,
    viewcos: i32,
    extralight: i32,
    fixedcolormap: usize,
    solidsegs: Vec<(i32, i32)>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    visplanes: Vec<Visplane>,
    lastvisplane: usize,
    openings: Vec<i16>,
    lastopening: usize,
    vissprites: Vec<VisSprite>,
    secvisited: Vec<bool>,
    pub mapped: Vec<usize>,
    floorclip: [i16; W],
    ceilingclip: [i16; W],
    cachedheight: [i32; 200],
    cacheddistance: [i32; 200],
    cachedxstep: [i32; 200],
    cachedystep: [i32; 200],
    basexscale: i32,
    baseyscale: i32,
    spanstart: [i32; 256],

    // current seg
    curline: usize,
    frontsector: usize,
    backsector: usize,
    floorplane: usize,
    ceilingplane: usize,
    rw_angle1: u32,
    rw_normalangle: u32,
    rw_distance: i32,

    composites: Vec<Option<Vec<u8>>>,
    /// persists over the whole program run
    fuzzpos: usize,
}

impl Default for Render {
    fn default() -> Self {
        Render {
            setblocks: 9,
            setdetail: 0,
            setsizeneeded: true,
            scaledviewwidth: 0,
            viewheight: 0,
            viewwidth: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            detailshift: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            pspritescale: 0,
            pspriteiscale: 0,
            viewangletox: vec![0; 4096],
            xtoviewangle: [0; W + 1],
            clipangle: 0,
            yslope: [0; 200],
            distscale: [0; W],
            scalelight: [[0; 48]; 16],
            zlight: [[0; 128]; 16],
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: 0,
            solidsegs: vec![(0, 0); W + 8],
            newend: 0,
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            visplanes: Vec::new(),
            lastvisplane: 0,
            openings: vec![0; MAXOPENINGS * 4],
            lastopening: 0,
            vissprites: Vec::with_capacity(MAXVISSPRITES),
            secvisited: Vec::new(),
            mapped: Vec::new(),
            floorclip: [0; W],
            ceilingclip: [0; W],
            cachedheight: [0; 200],
            cacheddistance: [0; 200],
            cachedxstep: [0; 200],
            cachedystep: [0; 200],
            basexscale: 0,
            baseyscale: 0,
            spanstart: [0; 256],
            curline: 0,
            frontsector: 0,
            backsector: 0,
            floorplane: NONE,
            ceilingplane: NONE,
            rw_angle1: 0,
            rw_normalangle: 0,
            rw_distance: 0,
            composites: Vec::new(),
            fuzzpos: 0,
        }
    }
}

/// 128 texels from a byte position; bytes past the end of the buffer read as 0.
#[inline]
fn texels(buf: &[u8], pos: usize) -> [u8; 128] {
    let mut t = [0u8; 128];
    if let Some(s) = buf.get(pos..pos + 128) {
        t.copy_from_slice(s);
    } else if pos < buf.len() {
        t[..buf.len() - pos].copy_from_slice(&buf[pos..]);
    }
    t
}

/// R_GenerateComposite, followed by the modelled heap bytes of §3.1.
fn generate_composite(wad: &Wad, gfx: &Gfx, t: usize) -> Vec<u8> {
    let tex = &gfx.textures[t];
    let mut block = vec![0u8; tex.compositesize];
    for p in &tex.patches {
        let d = wad.data(p.lump);
        let x2 = (p.x + rd16(d, 0) as i32).min(tex.width);
        for x in p.x.max(0)..x2 {
            if tex.collump[x as usize] >= 0 {
                continue;
            }
            let base = tex.colofs[x as usize] as usize;
            let mut o = rd32(d, 8 + 4 * (x - p.x) as usize) as usize;
            while o + 1 < d.len() && d[o] != 0xFF {
                let len = d[o + 1] as i32;
                let (mut pos, mut count) = (p.y + d[o] as i32, len);
                if pos < 0 {
                    count += pos;
                    pos = 0;
                }
                count = count.min(tex.height - pos);
                if count > 0 {
                    let (b, s, n) = (base + pos as usize, o + 3, count as usize);
                    block[b..b + n].copy_from_slice(&d[s..s + n]);
                }
                o += len as usize + 4;
            }
        }
    }
    let size = block.len().next_multiple_of(8);
    block.resize(size + 40, 0);
    block[size..size + 4].copy_from_slice(&(size as i32 + 40).to_le_bytes());
    block[size + 16..size + 20].copy_from_slice(&1i32.to_le_bytes());
    block[size + 20..size + 24].copy_from_slice(&0x1D4A11i32.to_le_bytes());
    block
}

impl Render {
    /// R_SetViewSize
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setsizeneeded = true;
        self.setblocks = blocks;
        self.setdetail = detail;
    }

    /// R_ExecuteSetViewSize (with R_InitBuffer, R_InitTextureMapping, R_InitLightTables)
    pub fn execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        if self.setblocks == 11 {
            self.scaledviewwidth = 320;
            self.viewheight = 200;
        } else {
            self.scaledviewwidth = self.setblocks * 32;
            self.viewheight = (self.setblocks * 168 / 10) & !7;
        }
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        let vw = self.viewwidth;
        self.centery = self.viewheight / 2;
        self.centerx = vw / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        self.viewwindowx = (320 - self.scaledviewwidth) >> 1;
        self.viewwindowy =
            if self.scaledviewwidth == 320 { 0 } else { (200 - 32 - self.viewheight) >> 1 };

        let focal = fdiv(self.centerxfrac, FT[3072]);
        for i in 0..4096 {
            let ft = FT[i];
            self.viewangletox[i] = if ft > 2 * FRACUNIT {
                -1
            } else if ft < -2 * FRACUNIT {
                vw + 1
            } else {
                ((self.centerxfrac - fmul(ft, focal) + FRACUNIT - 1) >> 16).clamp(-1, vw + 1)
            };
        }
        for x in 0..=vw {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << 19) - ANG90;
        }
        for v in &mut self.viewangletox {
            *v = (*v).clamp(0, vw);
        }
        self.clipangle = self.xtoviewangle[0];

        self.pspritescale = FRACUNIT * vw / 320;
        self.pspriteiscale = FRACUNIT * 320 / vw;
        for i in 0..self.viewheight {
            let dy = iabs(((i - self.viewheight / 2) << 16) + FRACUNIT / 2);
            self.yslope[i as usize] = fdiv((vw << self.detailshift) / 2 * FRACUNIT, dy);
        }
        for i in 0..vw as usize {
            self.distscale[i] = fdiv(FRACUNIT, iabs(cos(fine(self.xtoviewangle[i]))));
        }
        for i in 0..LIGHTLEVELS {
            let startmap = (LIGHTLEVELS - 1 - i) * 4;
            for j in 0..48 {
                let level = startmap - j * 320 / (vw << self.detailshift) / 2;
                self.scalelight[i as usize][j as usize] = level.clamp(0, 31) as usize * 256;
            }
            for j in 0..128 {
                let scale = fdiv(160 * FRACUNIT, (j + 1) << 20) >> 12;
                self.zlight[i as usize][j as usize] = (startmap - scale / 2).clamp(0, 31) as usize * 256;
            }
        }
    }

    // ------------------------------------------------------------ frame

    pub fn render_player_view(&mut self, g: &Game, scr: &mut [u8], player: usize) {
        let p = &g.players[player];
        let m = &g.mo[p.mo];
        self.viewx = m.x;
        self.viewy = m.y;
        self.viewz = p.viewz;
        self.viewangle = m.angle;
        self.extralight = p.extralight;
        self.viewsin = sin(fine(m.angle));
        self.viewcos = cos(fine(m.angle));
        self.fixedcolormap = p.fixedcolormap as usize * 256;

        let vw = self.viewwidth;
        self.solidsegs[0] = (-0x7fff_ffff, -1);
        self.solidsegs[1] = (vw, i32::MAX);
        self.newend = 2;
        self.drawsegs.clear();
        self.floorclip[..vw as usize].fill(self.viewheight as i16);
        self.ceilingclip[..vw as usize].fill(-1);
        self.lastvisplane = 0;
        self.lastopening = 0;
        self.cachedheight = [0; 200];
        let angle = fine(self.viewangle - ANG90);
        self.basexscale = fdiv(cos(angle), self.centerxfrac);
        self.baseyscale = -fdiv(sin(angle), self.centerxfrac);
        self.vissprites.clear();
        self.mapped.clear();
        self.secvisited.clear();
        self.secvisited.resize(g.lv.sectors.len(), false);
        self.composites.resize_with(g.gfx.textures.len(), || None);

        if g.lv.nodes.is_empty() {
            self.subsector(g, scr, 0);
        } else {
            self.render_bsp_node(g, scr, g.lv.nodes.len() - 1);
        }
        self.draw_planes(g, scr);
        self.draw_masked(g, scr, player);
    }

    fn angle_to(&self, x: i32, y: i32) -> u32 {
        point_to_angle(self.viewx, self.viewy, x, y)
    }

    fn point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = iabs(x - self.viewx);
        let mut dy = iabs(y - self.viewy);
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        if dx == 0 {
            return 0;
        }
        let a = fine(TANTOANGLE[(fdiv(dy, dx) >> 5) as usize] + ANG90);
        fdiv(dx, sin(a))
    }

    fn scale_from_global_angle(&self, visangle: u32) -> i32 {
        let sinea = sin(fine(ANG90 + (visangle - self.viewangle)));
        let sineb = sin(fine(ANG90 + (visangle - self.rw_normalangle)));
        let num = fmul(self.projection, sineb) << self.detailshift;
        let den = fmul(self.rw_distance, sinea);
        if den > (num >> 16) {
            fdiv(num, den).clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    // ------------------------------------------------------------ BSP

    fn render_bsp_node(&mut self, g: &Game, scr: &mut [u8], bspnum: usize) {
        if bspnum & 0x8000 != 0 {
            self.subsector(g, scr, bspnum & !0x8000);
            return;
        }
        let node = &g.lv.nodes[bspnum];
        let side = point_on_side(self.viewx, self.viewy, node);
        self.render_bsp_node(g, scr, node.children[side]);
        if self.check_bbox(&node.bbox[side ^ 1]) {
            self.render_bsp_node(g, scr, node.children[side ^ 1]);
        }
    }

    /// Clips a span of view angles to the field of view; None = outside.
    #[inline]
    fn clip_angles(&self, mut a1: u32, mut a2: u32, span: u32) -> Option<(i32, i32)> {
        let ca = self.clipangle;
        let mut t = a1 + ca;
        if t > 2 * ca {
            t -= 2 * ca;
            if t >= span {
                return None;
            }
            a1 = ca;
        }
        t = ca - a2;
        if t > 2 * ca {
            t -= 2 * ca;
            if t >= span {
                return None;
            }
            a2 = ca.wrapping_neg();
        }
        let x1 = self.viewangletox[fine(a1 + ANG90)];
        let x2 = self.viewangletox[fine(a2 + ANG90)];
        (x1 != x2).then_some((x1, x2 - 1))
    }

    fn check_bbox(&self, b: &[i32; 4]) -> bool {
        let (top, bottom, left, right) = (b[0], b[1], b[2], b[3]);
        let boxx = if self.viewx <= left { 0 } else if self.viewx < right { 1 } else { 2 };
        let boxy = if self.viewy >= top { 0 } else if self.viewy > bottom { 1 } else { 2 };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = &CHECKCOORD[boxpos];
        let a1 = self.angle_to(b[c[0]], b[c[1]]) - self.viewangle;
        let a2 = self.angle_to(b[c[2]], b[c[3]]) - self.viewangle;
        let span = a1 - a2;
        if span >= ANG180 {
            return true;
        }
        let Some((x1, x2)) = self.clip_angles(a1, a2, span) else { return false };
        let mut i = 0;
        while self.solidsegs[i].1 < x2 {
            i += 1;
        }
        !(x1 >= self.solidsegs[i].0 && x2 <= self.solidsegs[i].1)
    }

    fn subsector(&mut self, g: &Game, scr: &mut [u8], num: usize) {
        let sub = g.lv.subs[num];
        let s = &g.lv.sectors[sub.sector];
        self.frontsector = sub.sector;
        self.floorplane = if s.floorheight < self.viewz {
            self.find_plane(g, s.floorheight, s.floorpic, s.lightlevel)
        } else {
            NONE
        };
        self.ceilingplane = if s.ceilingheight > self.viewz || s.ceilingpic == g.gfx.skyflatnum {
            self.find_plane(g, s.ceilingheight, s.ceilingpic, s.lightlevel)
        } else {
            NONE
        };
        self.add_sprites(g, sub.sector);
        for i in sub.firstline..sub.firstline + sub.numlines {
            self.add_line(g, scr, i);
        }
    }

    fn add_line(&mut self, g: &Game, scr: &mut [u8], li: usize) {
        let seg = &g.lv.segs[li];
        self.curline = li;
        let a1 = self.angle_to(seg.v1.0, seg.v1.1);
        let a2 = self.angle_to(seg.v2.0, seg.v2.1);
        let span = a1 - a2;
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = a1;
        let Some((x1, x2)) = self.clip_angles(a1 - self.viewangle, a2 - self.viewangle, span) else { return };
        self.backsector = seg.back;
        if seg.back != NIL {
            let f = &g.lv.sectors[self.frontsector];
            let b = &g.lv.sectors[seg.back];
            if !(b.ceilingheight <= f.floorheight || b.floorheight >= f.ceilingheight) {
                if b.ceilingheight == f.ceilingheight
                    && b.floorheight == f.floorheight
                    && b.ceilingpic == f.ceilingpic
                    && b.floorpic == f.floorpic
                    && b.lightlevel == f.lightlevel
                    && g.lv.sides[seg.side].midtexture == 0
                {
                    return;
                }
                self.clip_pass(g, scr, x1, x2);
                return;
            }
        }
        self.clip_solid(g, scr, x1, x2);
    }

    fn clip_solid(&mut self, g: &Game, scr: &mut [u8], first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, first, last);
                self.solidsegs.copy_within(start..self.newend, start + 1);
                self.newend += 1;
                self.solidsegs[start] = (first, last);
                return;
            }
            self.store_wall_range(g, scr, first, self.solidsegs[start].0 - 1);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].0 - 1 {
            self.store_wall_range(g, scr, self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                crunch = true;
                break;
            }
        }
        if !crunch {
            self.store_wall_range(g, scr, self.solidsegs[next].1 + 1, last);
            self.solidsegs[start].1 = last;
        }
        if next == start {
            return;
        }
        loop {
            let old = next;
            next += 1;
            if old == self.newend {
                break;
            }
            start += 1;
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass(&mut self, g: &Game, scr: &mut [u8], first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, first, last);
                return;
            }
            self.store_wall_range(g, scr, first, self.solidsegs[start].0 - 1);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            self.store_wall_range(g, scr, self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        self.store_wall_range(g, scr, self.solidsegs[start].1 + 1, last);
    }

    // ------------------------------------------------------------ walls

    /// scalelight row with the fake contrast of axis-aligned walls
    fn wall_light(&self, seg: &Seg, lightlevel: i32) -> usize {
        let mut l = (lightlevel >> 4) + self.extralight;
        if seg.v1.1 == seg.v2.1 {
            l -= 1;
        } else if seg.v1.0 == seg.v2.0 {
            l += 1;
        }
        l.clamp(0, 15) as usize
    }

    fn store_wall_range(&mut self, g: &Game, scr: &mut [u8], start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let seg = &g.lv.segs[self.curline];
        let side = &g.lv.sides[seg.side];
        let flags = g.lv.lines[seg.line].flags;
        let front = g.lv.sectors[self.frontsector];
        let sky = g.gfx.skyflatnum;
        self.mapped.push(seg.line);

        self.rw_normalangle = seg.angle + ANG90;
        let normdiff = self.rw_normalangle - self.rw_angle1;
        let offsetangle = ((normdiff as i32).wrapping_abs() as u32).min(ANG90);
        let hyp = self.point_to_dist(seg.v1.0, seg.v1.1);
        self.rw_distance = fmul(hyp, sin(fine(ANG90 - offsetangle)));

        let mut scale = self.scale_from_global_angle(self.viewangle + self.xtoviewangle[start as usize]);
        let mut ds = DrawSeg {
            seg: self.curline,
            x1: start,
            x2: stop,
            scale1: scale,
            scale2: scale,
            scalestep: 0,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: Clip::None,
            sprbottomclip: Clip::None,
            maskedcol: Clip::None,
        };
        if stop > start {
            ds.scale2 = self.scale_from_global_angle(self.viewangle + self.xtoviewangle[stop as usize]);
            ds.scalestep = (ds.scale2 - scale) / (stop - start);
        }
        let scalestep = ds.scalestep;

        let viewz = self.viewz;
        let mut worldtop = front.ceilingheight - viewz;
        let mut worldbottom = front.floorheight - viewz;
        let (mut worldhigh, mut worldlow) = (0, 0);
        let (mut midtex, mut toptex, mut bottomtex) = (0, 0, 0);
        let (mut midmid, mut topmid, mut bottommid) = (0, 0, 0);
        let (mut markfloor, mut markceiling);
        let two_sided = self.backsector != NIL;
        if !two_sided {
            midtex = g.gfx.textrans[side.midtexture];
            markfloor = true;
            markceiling = true;
            midmid = if flags & ML_DONTPEGBOTTOM != 0 {
                front.floorheight + g.gfx.texture_height(side.midtexture) - viewz
            } else {
                worldtop
            } + side.rowoffset;
            ds.silhouette = SIL_TOP | SIL_BOTTOM;
            ds.sprtopclip = Clip::Height;
            ds.sprbottomclip = Clip::NegOne;
            ds.bsilheight = i32::MAX;
            ds.tsilheight = i32::MIN;
        } else {
            let back = &g.lv.sectors[self.backsector];
            if front.floorheight > back.floorheight {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = front.floorheight;
            } else if back.floorheight > viewz {
                ds.silhouette = SIL_BOTTOM;
                ds.bsilheight = i32::MAX;
            }
            if front.ceilingheight < back.ceilingheight {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = front.ceilingheight;
            } else if back.ceilingheight < viewz {
                ds.silhouette |= SIL_TOP;
                ds.tsilheight = i32::MIN;
            }
            if back.ceilingheight <= front.floorheight {
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = i32::MAX;
                ds.silhouette |= SIL_BOTTOM;
            }
            if back.floorheight >= front.ceilingheight {
                ds.sprtopclip = Clip::Height;
                ds.tsilheight = i32::MIN;
                ds.silhouette |= SIL_TOP;
            }
            worldhigh = back.ceilingheight - viewz;
            worldlow = back.floorheight - viewz;
            if front.ceilingpic == sky && back.ceilingpic == sky {
                worldtop = worldhigh;
            }
            let light = back.lightlevel != front.lightlevel;
            markfloor = worldlow != worldbottom || back.floorpic != front.floorpic || light;
            markceiling = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || light;
            if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                markfloor = true;
                markceiling = true;
            }
            if worldhigh < worldtop {
                toptex = g.gfx.textrans[side.toptexture];
                topmid = if flags & ML_DONTPEGTOP != 0 {
                    worldtop
                } else {
                    back.ceilingheight + g.gfx.texture_height(side.toptexture) - viewz
                } + side.rowoffset;
            }
            if worldlow > worldbottom {
                bottomtex = g.gfx.textrans[side.bottomtexture];
                bottommid = if flags & ML_DONTPEGBOTTOM != 0 { worldtop } else { worldlow } + side.rowoffset;
            }
            if side.midtexture != 0 {
                ds.maskedcol = Clip::Pool(self.lastopening as isize - start as isize);
                self.lastopening += (stop + 1 - start) as usize;
            }
        }
        let masked = ds.maskedcol != Clip::None;
        let segtextured = midtex | toptex | bottomtex != 0 || masked;
        let (mut rw_offset, mut centerangle, mut lights) = (0, 0u32, 0);
        if segtextured {
            let mut oa = normdiff;
            if oa > ANG180 {
                oa = oa.wrapping_neg();
            }
            rw_offset = fmul(hyp, sin(fine(oa.min(ANG90))));
            if normdiff < ANG180 {
                rw_offset = -rw_offset;
            }
            rw_offset += side.textureoffset + seg.offset;
            centerangle = ANG90 + self.viewangle - self.rw_normalangle;
            lights = self.wall_light(seg, front.lightlevel);
        }
        if front.floorheight >= viewz {
            markfloor = false;
        }
        if front.ceilingheight <= viewz && front.ceilingpic != sky {
            markceiling = false;
        }

        worldtop >>= 4;
        worldbottom >>= 4;
        let cy = self.centeryfrac >> 4;
        let topstep = -fmul(scalestep, worldtop);
        let mut topfrac = cy - fmul(worldtop, scale);
        let bottomstep = -fmul(scalestep, worldbottom);
        let mut bottomfrac = cy - fmul(worldbottom, scale);
        let (mut pixhigh, mut pixhighstep, mut pixlow, mut pixlowstep) = (0, 0, 0, 0);
        if two_sided {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = cy - fmul(worldhigh, scale);
                pixhighstep = -fmul(scalestep, worldhigh);
            }
            if worldlow > worldbottom {
                pixlow = cy - fmul(worldlow, scale);
                pixlowstep = -fmul(scalestep, worldlow);
            }
        }
        if markceiling {
            self.ceilingplane = self.check_plane(self.ceilingplane, start, stop);
        }
        if markfloor {
            self.floorplane = self.check_plane(self.floorplane, start, stop);
        }

        // R_RenderSegLoop
        let cmaps = &g.gfx.colormaps;
        for x in start..=stop {
            let xi = x as usize;
            let (mut cc, mut fc) = (self.ceilingclip[xi] as i32, self.floorclip[xi] as i32);
            let yl = ((topfrac + 4095) >> 12).max(cc + 1);
            if markceiling {
                let top = cc + 1;
                let bottom = (yl - 1).min(fc - 1);
                if top <= bottom {
                    let pl = &mut self.visplanes[self.ceilingplane];
                    pl.top[xi + 1] = top as u8;
                    pl.bottom[xi + 1] = bottom as u8;
                }
            }
            let yh = (bottomfrac >> 12).min(fc - 1);
            if markfloor {
                let top = (yh + 1).max(cc + 1);
                let bottom = fc - 1;
                if top <= bottom {
                    let pl = &mut self.visplanes[self.floorplane];
                    pl.top[xi + 1] = top as u8;
                    pl.bottom[xi + 1] = bottom as u8;
                }
            }
            let (mut texcol, mut cmap, mut iscale) = (0, &cmaps[..256], 0);
            if segtextured {
                let a = fine(centerangle + self.xtoviewangle[xi]);
                texcol = (rw_offset - fmul(FT[a], self.rw_distance)) >> 16;
                let m = if self.fixedcolormap != 0 {
                    self.fixedcolormap
                } else {
                    self.scalelight[lights][((scale as u32 >> 12) as usize).min(47)]
                };
                cmap = &cmaps[m..m + 256];
                iscale = (u32::MAX / scale as u32) as i32;
            }
            if midtex != 0 {
                self.wall_column(g, scr, midtex, texcol, x, yl, yh, midmid, iscale, cmap);
                cc = self.viewheight;
                fc = -1;
            } else {
                if toptex != 0 {
                    let mid = (pixhigh >> 12).min(fc - 1);
                    pixhigh += pixhighstep;
                    if mid >= yl {
                        self.wall_column(g, scr, toptex, texcol, x, yl, mid, topmid, iscale, cmap);
                        cc = mid;
                    } else {
                        cc = yl - 1;
                    }
                } else if markceiling {
                    cc = yl - 1;
                }
                if bottomtex != 0 {
                    let mid = ((pixlow + 4095) >> 12).max(cc + 1);
                    pixlow += pixlowstep;
                    if mid <= yh {
                        self.wall_column(g, scr, bottomtex, texcol, x, mid, yh, bottommid, iscale, cmap);
                        fc = mid;
                    } else {
                        fc = yh + 1;
                    }
                } else if markfloor {
                    fc = yh + 1;
                }
                if let Clip::Pool(b) = ds.maskedcol {
                    self.openings[(b + x as isize) as usize] = texcol as i16;
                }
            }
            self.ceilingclip[xi] = cc as i16;
            self.floorclip[xi] = fc as i16;
            scale += scalestep;
            topfrac += topstep;
            bottomfrac += bottomstep;
        }

        let (a, b) = (start as usize, stop as usize + 1);
        if (ds.silhouette & SIL_TOP != 0 || masked) && ds.sprtopclip == Clip::None {
            let lo = self.lastopening;
            self.openings[lo..lo + b - a].copy_from_slice(&self.ceilingclip[a..b]);
            ds.sprtopclip = Clip::Pool(lo as isize - a as isize);
            self.lastopening += b - a;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || masked) && ds.sprbottomclip == Clip::None {
            let lo = self.lastopening;
            self.openings[lo..lo + b - a].copy_from_slice(&self.floorclip[a..b]);
            ds.sprbottomclip = Clip::Pool(lo as isize - a as isize);
            self.lastopening += b - a;
        }
        if masked && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = i32::MIN;
        }
        if masked && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = i32::MAX;
        }
        self.drawsegs.push(ds);
    }

    /// Makes sure the composite of a texture exists when the column needs it.
    fn prepare(&mut self, g: &Game, tex: usize, col: i32) -> usize {
        let t = &g.gfx.textures[tex];
        let c = (col & t.widthmask) as usize;
        if t.collump[c] <= 0 && self.composites[tex].is_none() {
            self.composites[tex] = Some(generate_composite(&g.wad, &g.gfx, tex));
        }
        c
    }

    /// R_GetColumn followed by the opaque column drawer
    #[inline]
    fn wall_column(
        &mut self, g: &Game, scr: &mut [u8], tex: usize, col: i32, x: i32, yl: i32, yh: i32, mid: i32, iscale: i32,
        cmap: &[u8],
    ) {
        if yh < yl {
            return;
        }
        let c = self.prepare(g, tex, col);
        let t = &g.gfx.textures[tex];
        let buf: &[u8] = if t.collump[c] > 0 {
            g.wad.data(t.collump[c] as usize)
        } else {
            self.composites[tex].as_deref().unwrap()
        };
        let px = texels(buf, t.colofs[c] as usize);
        self.draw_column(scr, &px, x, yl, yh, mid, iscale, cmap);
    }

    // ------------------------------------------------------------ drawers

    #[inline]
    fn dest(&self, x: i32, y: i32) -> usize {
        ((y + self.viewwindowy) * 320 + self.viewwindowx + (x << self.detailshift)) as usize
    }

    #[inline]
    fn draw_column(
        &self, scr: &mut [u8], src: &[u8; 128], x: i32, yl: i32, yh: i32, texturemid: i32, iscale: i32, cmap: &[u8],
    ) {
        if yh < yl {
            return;
        }
        let cmap: &[u8; 256] = cmap.try_into().unwrap();
        let mut frac = texturemid + (yl - self.centery) * iscale;
        let d = self.dest(x, yl);
        let low = self.detailshift != 0;
        for px in scr[d..].chunks_mut(W).take((yh - yl + 1) as usize) {
            let c = cmap[src[((frac >> 16) & 127) as usize] as usize];
            px[0] = c;
            if low {
                px[1] = c;
            }
            frac += iscale;
        }
    }

    fn draw_fuzz_column(&mut self, scr: &mut [u8], cmaps: &[u8], x: i32, mut yl: i32, mut yh: i32) {
        yl = yl.max(1);
        if yh == self.viewheight - 1 {
            yh = self.viewheight - 2;
        }
        let dark = &cmaps[6 * 256..7 * 256];
        for y in yl..=yh {
            let d = self.dest(x, y);
            let s = if FUZZOFFSET[self.fuzzpos] > 0 { d + W } else { d - W };
            scr[d] = dark[scr[s] as usize];
            if self.detailshift != 0 {
                scr[d + 1] = dark[scr[s + 1] as usize];
            }
            self.fuzzpos = (self.fuzzpos + 1) % 50;
        }
    }

    /// R_DrawMaskedColumn: draws the posts found at `p` in `buf`.
    #[inline]
    fn draw_masked_column(
        &mut self, g: &Game, scr: &mut [u8], buf: &[u8], mut p: usize, x: i32, spryscale: i32, sprtop: i32,
        texturemid: i32, iscale: i32, clip: (i32, i32), cmap: usize, func: ColFunc,
    ) {
        let cmaps = &g.gfx.colormaps;
        while p + 1 < buf.len() && buf[p] != 0xFF {
            let (topdelta, length) = (buf[p] as i32, buf[p + 1] as i32);
            let topscreen = sprtop + spryscale * topdelta;
            let bottomscreen = topscreen + spryscale * length;
            let yl = ((topscreen + FRACUNIT - 1) >> 16).max(clip.0 + 1);
            let yh = ((bottomscreen - 1) >> 16).min(clip.1 - 1);
            if yl <= yh {
                let mid = texturemid - (topdelta << 16);
                match func {
                    ColFunc::Base => {
                        let px = texels(buf, p + 3);
                        self.draw_column(scr, &px, x, yl, yh, mid, iscale, &cmaps[cmap..cmap + 256]);
                    }
                    ColFunc::Fuzz => self.draw_fuzz_column(scr, cmaps, x, yl, yh),
                    ColFunc::Translated(t) => {
                        let mut frac = mid + (yl - self.centery) * iscale;
                        let mut d = self.dest(x, yl);
                        for _ in yl..=yh {
                            let o = (p + 3) as isize + (frac >> 16) as isize;
                            let v = if frac < 0 { 0 } else { buf.get(o as usize).copied().unwrap_or(0) };
                            let c = cmaps[cmap + g.gfx.translations[t + v as usize] as usize];
                            scr[d] = c;
                            if self.detailshift != 0 {
                                scr[d + 1] = c;
                            }
                            d += W;
                            frac += iscale;
                        }
                    }
                }
            }
            p += length as usize + 4;
        }
    }

    // ------------------------------------------------------------ planes

    /// Returns the index of a fresh visplane.
    fn new_plane(&mut self, height: i32, picnum: i32, lightlevel: i32, minx: i32, maxx: i32) -> usize {
        if self.lastvisplane == self.visplanes.len() {
            self.visplanes.push(Visplane {
                height: 0,
                picnum: 0,
                lightlevel: 0,
                minx: 0,
                maxx: 0,
                top: [0; W + 2],
                bottom: [0; W + 2],
            });
        }
        let i = self.lastvisplane;
        self.lastvisplane += 1;
        let p = &mut self.visplanes[i];
        p.height = height;
        p.picnum = picnum;
        p.lightlevel = lightlevel;
        p.minx = minx;
        p.maxx = maxx;
        p.top[1..=W].fill(0xFF);
        i
    }

    fn find_plane(&mut self, g: &Game, mut height: i32, picnum: i32, mut lightlevel: i32) -> usize {
        if picnum == g.gfx.skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        if let Some(i) = self.visplanes[..self.lastvisplane]
            .iter()
            .position(|p| p.height == height && p.picnum == picnum && p.lightlevel == lightlevel)
        {
            return i;
        }
        if self.lastvisplane == MAXVISPLANES {
            panic!("R_FindPlane: no more visplanes");
        }
        self.new_plane(height, picnum, lightlevel, 320, -1)
    }

    fn check_plane(&mut self, i: usize, start: i32, stop: i32) -> usize {
        let p = &mut self.visplanes[i];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        if (intrl..=intrh).all(|x| p.top[x as usize + 1] == 0xFF) {
            p.minx = unionl;
            p.maxx = unionh;
            return i;
        }
        let (h, n, l) = (p.height, p.picnum, p.lightlevel);
        self.new_plane(h, n, l, start, stop)
    }

    fn draw_planes(&mut self, g: &Game, scr: &mut [u8]) {
        if self.lastvisplane > MAXVISPLANES {
            panic!("R_DrawPlanes: visplane overflow ({})", self.lastvisplane);
        }
        if self.lastopening > MAXOPENINGS {
            panic!("R_DrawPlanes: opening overflow ({})", self.lastopening);
        }
        let planes = std::mem::take(&mut self.visplanes);
        let mut planes = planes;
        for pl in &mut planes[..self.lastvisplane] {
            if pl.minx > pl.maxx {
                continue;
            }
            if pl.picnum == g.gfx.skyflatnum {
                let iscale = self.pspriteiscale >> self.detailshift;
                for x in pl.minx..=pl.maxx {
                    let (yl, yh) = (pl.top[x as usize + 1] as i32, pl.bottom[x as usize + 1] as i32);
                    if yl <= yh {
                        let a = (self.viewangle + self.xtoviewangle[x as usize]) >> 22;
                        self.wall_column(
                            g, scr, g.skytexture, a as i32, x, yl, yh, 100 * FRACUNIT, iscale, &g.gfx.colormaps[..256],
                        );
                    }
                }
                continue;
            }
            let flat = g.wad.data(g.gfx.firstflat + g.gfx.flattrans[pl.picnum as usize]);
            let height = iabs(pl.height - self.viewz);
            let light = ((pl.lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
            pl.top[(pl.maxx + 2) as usize] = 0xFF;
            pl.top[pl.minx as usize] = 0xFF;
            for x in pl.minx..=pl.maxx + 1 {
                let i = x as usize;
                let (mut t1, mut b1) = (pl.top[i] as i32, pl.bottom[i] as i32);
                let (mut t2, mut b2) = (pl.top[i + 1] as i32, pl.bottom[i + 1] as i32);
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(g, scr, flat, height, light, t1, x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(g, scr, flat, height, light, b1, x - 1);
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

    /// R_MapPlane and R_DrawSpan / R_DrawSpanLow
    #[inline]
    fn map_plane(&mut self, g: &Game, scr: &mut [u8], flat: &[u8], height: i32, light: usize, y: i32, x2: i32) {
        let yi = y as usize;
        let x1 = self.spanstart[yi];
        if height != self.cachedheight[yi] {
            self.cachedheight[yi] = height;
            let d = fmul(height, self.yslope[yi]);
            self.cacheddistance[yi] = d;
            self.cachedxstep[yi] = fmul(d, self.basexscale);
            self.cachedystep[yi] = fmul(d, self.baseyscale);
        }
        let distance = self.cacheddistance[yi];
        let length = fmul(distance, self.distscale[x1 as usize]);
        let a = fine(self.viewangle + self.xtoviewangle[x1 as usize]);
        let xfrac = self.viewx + fmul(cos(a), length);
        let yfrac = -self.viewy - fmul(sin(a), length);
        let m = if self.fixedcolormap != 0 {
            self.fixedcolormap
        } else {
            self.zlight[light][((distance as u32 >> 20) as usize).min(127)]
        };
        let cmap = &g.gfx.colormaps[m..m + 256];
        let pack = |x: i32, y: i32| (((x << 10) as u32) & 0xFFFF_0000) | ((y >> 6) as u32 & 0xFFFF);
        let mut pos = pack(xfrac, yfrac);
        let step = pack(self.cachedxstep[yi], self.cachedystep[yi]);
        let d = self.dest(x1, y);
        let n = (x2 - x1 + 1).max(0) as usize;
        let mut next = || {
            let spot = (pos >> 26) | ((pos >> 4) & 0x0FC0);
            pos += step;
            cmap[flat.get(spot as usize).copied().unwrap_or(0) as usize]
        };
        if self.detailshift == 0 {
            for p in &mut scr[d..d + n] {
                *p = next();
            }
        } else {
            for p in scr[d..d + 2 * n].chunks_mut(2) {
                p.fill(next());
            }
        }
    }

    // ------------------------------------------------------------ things

    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if std::mem::replace(&mut self.secvisited[sec], true) {
            return;
        }
        let s = &g.lv.sectors[sec];
        let light = ((s.lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        let mut t = s.thinglist;
        while t != NIL {
            self.project_sprite(g, &g.mo[t], light);
            t = g.mo[t].snext;
        }
    }

    fn project_sprite(&mut self, g: &Game, t: &Mobj, light: usize) {
        let (tr_x, tr_y) = (t.x - self.viewx, t.y - self.viewy);
        let tz = fmul(tr_x, self.viewcos) + fmul(tr_y, self.viewsin);
        if tz < 4 * FRACUNIT {
            return;
        }
        let xscale = fdiv(self.projection, tz);
        let mut tx = -(fmul(tr_y, self.viewcos) - fmul(tr_x, self.viewsin));
        if iabs(tx) > (tz << 2) {
            return;
        }
        let Some(f) = g.gfx.sprites[t.sprite as usize].get((t.frame & FF_FRAMEMASK) as usize) else {
            panic!("R_ProjectSprite: invalid sprite frame {} : {}", t.sprite, t.frame);
        };
        let rot = if f.rotate != 0 {
            ((self.angle_to(t.x, t.y) - t.angle + (ANG45 / 2) * 9) >> 29) as usize
        } else {
            0
        };
        let (lump, flip) = (f.lump[rot] as usize, f.flip[rot]);
        tx -= g.gfx.spriteoffset[lump];
        let x1 = (self.centerxfrac + fmul(tx, xscale)) >> 16;
        if x1 > self.viewwidth {
            return;
        }
        tx += g.gfx.spritewidth[lump];
        let x2 = ((self.centerxfrac + fmul(tx, xscale)) >> 16) - 1;
        if x2 < 0 || self.vissprites.len() == MAXVISSPRITES {
            return;
        }
        let gzt = t.z + g.gfx.spritetopoffset[lump];
        let iscale = fdiv(FRACUNIT, xscale);
        let (mut startfrac, xiscale) =
            if flip { (g.gfx.spritewidth[lump] - 1, -iscale) } else { (0, iscale) };
        if x1 < 0 {
            startfrac += xiscale * (0 - x1);
        }
        let colormap = if t.flags & MF_SHADOW != 0 {
            FUZZ
        } else if self.fixedcolormap != 0 {
            self.fixedcolormap
        } else if t.frame & FF_FULLBRIGHT != 0 || t.is_thrall() {
            0 // ch17.6: thralls glow
        } else {
            self.scalelight[light][((xscale >> (12 - self.detailshift)) as usize).min(47)]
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

    fn draw_vis_sprite(&mut self, g: &Game, scr: &mut [u8], v: &VisSprite, top: &[i16; W], bot: &[i16; W]) {
        let d = g.wad.data(v.patch + g.gfx.firstspritelump);
        let width = rd16(d, 0) as i32;
        let (cmap, func) = if v.colormap == FUZZ {
            (0, ColFunc::Fuzz)
        } else if v.flags & MF_TRANSLATION != 0 {
            (v.colormap, ColFunc::Translated((((v.flags & MF_TRANSLATION) >> MF_TRANSSHIFT) - 1) as usize * 256))
        } else {
            (v.colormap, ColFunc::Base)
        };
        let iscale = iabs(v.xiscale) >> self.detailshift;
        let sprtop = self.centeryfrac - fmul(v.texturemid, v.scale);
        let mut frac = v.startfrac;
        for x in v.x1..=v.x2 {
            let c = frac >> 16;
            if c < 0 || c >= width {
                panic!("R_DrawSpriteRange: bad texturecolumn");
            }
            let p = rd32(d, 8 + 4 * c as usize) as usize;
            let clip = (top[x as usize] as i32, bot[x as usize] as i32);
            self.draw_masked_column(g, scr, d, p, x, v.scale, sprtop, v.texturemid, iscale, clip, cmap, func);
            frac += v.xiscale;
        }
    }

    #[inline]
    fn clip_at(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::Pool(b) => self.openings[(b + x as isize) as usize],
            Clip::Height => self.viewheight as i16,
            Clip::NegOne | Clip::None => -1,
        }
    }

    fn draw_sprite(&mut self, g: &Game, scr: &mut [u8], spr: &VisSprite) {
        let mut bot = [-2i16; W];
        let mut top = [-2i16; W];
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedcol == Clip::None) {
                continue;
            }
            let (r1, r2) = (ds.x1.max(spr.x1), ds.x2.min(spr.x2));
            let (low, high) = (ds.scale1.min(ds.scale2), ds.scale1.max(ds.scale2));
            if high < spr.scale || (low < spr.scale && !on_back_side(spr.gx, spr.gy, &g.lv.segs[ds.seg])) {
                if ds.maskedcol != Clip::None {
                    self.render_masked_seg_range(g, scr, &ds, r1, r2);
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
                if sil & SIL_BOTTOM != 0 && bot[xi] == -2 {
                    bot[xi] = self.clip_at(ds.sprbottomclip, x);
                }
                if sil & SIL_TOP != 0 && top[xi] == -2 {
                    top[xi] = self.clip_at(ds.sprtopclip, x);
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xi = x as usize;
            if bot[xi] == -2 {
                bot[xi] = self.viewheight as i16;
            }
            if top[xi] == -2 {
                top[xi] = -1;
            }
        }
        self.draw_vis_sprite(g, scr, spr, &top, &bot);
    }

    fn render_masked_seg_range(&mut self, g: &Game, scr: &mut [u8], ds: &DrawSeg, x1: i32, x2: i32) {
        let Clip::Pool(base) = ds.maskedcol else { return };
        let seg = &g.lv.segs[ds.seg];
        let side = &g.lv.sides[seg.side];
        let (f, b) = (&g.lv.sectors[seg.front], &g.lv.sectors[seg.back]);
        let tex = g.gfx.textrans[side.midtexture];
        let lights = self.wall_light(seg, f.lightlevel);
        let mut scale = ds.scale1 + (x1 - ds.x1) * ds.scalestep;
        let mid = if g.lv.lines[seg.line].flags & ML_DONTPEGBOTTOM != 0 {
            f.floorheight.max(b.floorheight) + g.gfx.texture_height(tex) - self.viewz
        } else {
            f.ceilingheight.min(b.ceilingheight) - self.viewz
        } + side.rowoffset;
        for x in x1..=x2 {
            let o = (base + x as isize) as usize;
            let col = self.openings[o];
            if col != MAXSHORT {
                let cmap = if self.fixedcolormap != 0 {
                    self.fixedcolormap
                } else {
                    self.scalelight[lights][((scale as u32 >> 12) as usize).min(47)]
                };
                let sprtop = self.centeryfrac - fmul(mid, scale);
                let iscale = (u32::MAX / scale as u32) as i32;
                let clip = (self.clip_at(ds.sprtopclip, x) as i32, self.clip_at(ds.sprbottomclip, x) as i32);
                let c = self.prepare(g, tex, col as i32);
                let t = &g.gfx.textures[tex];
                let pos = t.colofs[c] as usize;
                if t.collump[c] > 0 {
                    let d = g.wad.data(t.collump[c] as usize);
                    self.draw_masked_column(
                        g, scr, d, pos - 3, x, scale, sprtop, mid, iscale, clip, cmap, ColFunc::Base,
                    );
                } else if pos >= 3 {
                    // medusa: pixels of a composite read as posts
                    let d = self.composites[tex].take().unwrap();
                    self.draw_masked_column(
                        g, scr, &d[..t.compositesize], pos - 3, x, scale, sprtop, mid, iscale, clip, cmap, ColFunc::Base,
                    );
                    self.composites[tex] = Some(d);
                }
                self.openings[o] = MAXSHORT;
            }
            scale += ds.scalestep;
        }
    }

    fn draw_masked(&mut self, g: &Game, scr: &mut [u8], player: usize) {
        let mut sprites = std::mem::take(&mut self.vissprites);
        sprites.sort_by_key(|s| s.scale); // stable
        for s in &sprites {
            self.draw_sprite(g, scr, s);
        }
        self.vissprites = sprites;
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            self.render_masked_seg_range(g, scr, &ds, ds.x1, ds.x2);
        }
        self.draw_player_sprites(g, scr, player);
    }

    fn draw_player_sprites(&mut self, g: &Game, scr: &mut [u8], player: usize) {
        let p = &g.players[player];
        let sec = g.lv.subs[g.mo[p.mo].subsector].sector;
        let light = ((g.lv.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        let bot = [self.viewheight as i16; W];
        let top = [-1i16; W];
        for psp in p.psprites.iter().filter(|q| q.state != 0) {
            let st = &g.states[psp.state];
            let Some(f) = g.gfx.sprites[st.sprite as usize].get((st.frame & FF_FRAMEMASK) as usize) else {
                panic!("R_ProjectSprite: invalid sprite frame {} : {}", st.sprite, st.frame);
            };
            let (lump, flip) = (f.lump[0] as usize, f.flip[0]);
            let mut tx = psp.sx - 160 * FRACUNIT - g.gfx.spriteoffset[lump];
            let x1 = (self.centerxfrac + fmul(tx, self.pspritescale)) >> 16;
            if x1 > self.viewwidth {
                continue;
            }
            tx += g.gfx.spritewidth[lump];
            let x2 = ((self.centerxfrac + fmul(tx, self.pspritescale)) >> 16) - 1;
            if x2 < 0 {
                continue;
            }
            let (mut startfrac, xiscale) = if flip {
                (g.gfx.spritewidth[lump] - 1, -self.pspriteiscale)
            } else {
                (0, self.pspriteiscale)
            };
            if x1 < 0 {
                startfrac += xiscale * (0 - x1);
            }
            let inv = p.powers[PW_INVISIBILITY];
            let colormap = if inv > 4 * 32 || inv & 8 != 0 {
                FUZZ
            } else if self.fixedcolormap != 0 {
                self.fixedcolormap
            } else if st.frame & FF_FULLBRIGHT != 0 {
                0
            } else {
                self.scalelight[light][47]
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
                texturemid: (100 << 16) + FRACUNIT / 2 - (psp.sy - g.gfx.spritetopoffset[lump]),
                patch: lump,
                colormap,
                flags: 0,
            };
            self.draw_vis_sprite(g, scr, &v, &top, &bot);
        }
    }
}

/// R_PointOnSegSide
fn on_back_side(x: i32, y: i32, s: &Seg) -> bool {
    let n = Node {
        x: s.v1.0,
        y: s.v1.1,
        dx: s.v2.0 - s.v1.0,
        dy: s.v2.1 - s.v1.1,
        bbox: [[0; 4]; 2],
        children: [0; 2],
    };
    point_on_side(x, y, &n) != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reference values of ch09 §4.2 and §17.
    #[test]
    fn view_tables() {
        let mut r = Render::default();
        for (blocks, detail, focal) in [(11, 0, 10477766), (11, 1, 5238883), (9, 0, 9429989), (10, 0, 10477766)] {
            r.set_view_size(blocks, detail);
            r.execute_set_view_size();
            assert_eq!(fdiv(r.centerxfrac, FT[3072]), focal);
            assert_eq!(r.clipangle, 0x2008_0000);
            assert_eq!(r.xtoviewangle[r.viewwidth as usize], 0xDFF8_0000);
            assert_eq!(r.xtoviewangle[r.centerx as usize], 0);
        }
        let z = |l: usize, j: usize| r.zlight[l][j] / 256;
        assert_eq!((z(15, 0), z(0, 127), z(8, 9)), (0, 31, 20));
        assert_eq!([0, 4, 9, 19, 39, 127].map(|j| z(10, j)), [0, 4, 12, 16, 18, 20]);
        assert_eq!((r.scalelight[10][0] / 256, r.scalelight[10][47] / 256), (20, 0));
        r.set_view_size(9, 0);
        r.execute_set_view_size();
        assert_eq!((r.viewwindowx, r.viewwindowy, r.viewheight, r.pspriteiscale), (16, 12, 144, 72817));
    }
}
