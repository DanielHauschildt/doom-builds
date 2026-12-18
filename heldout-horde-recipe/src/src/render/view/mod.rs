//! The 3D view (chapter 09). OWNER: renderer agent.
//!
//! A close port of the original renderer: walk of the split tree (§5.1), wall stretches (§5.2–5.5), surfaces (§6),
//! objects and their hiding (§8, §9), walls with holes (§10), the weapon (§11) and special colors (§12).
mod draw;
mod res;

use crate::game::fixed::*;
use crate::game::info::mf;
use crate::game::level::*;
use crate::game::{Game, GameState, PW_INVISIBILITY};
use crate::render::video::Screen;
use draw::*;
use res::*;

const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = 320 * 64;
const MAXSEGS: i32 = 32;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MINZ: i32 = 4 * FRACUNIT;

#[derive(Clone, Copy)]
enum Clip {
    None,
    NegOne,
    ScreenH,
    /// index in openings of column x1
    Open(usize),
}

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
    top: Clip,
    bot: Clip,
    masked: Option<usize>,
}

struct Plane {
    height: i32,
    picnum: i32,
    light: i32,
    minx: i32,
    maxx: i32,
    /// index x + 1
    top: [u8; 322],
    bottom: [u8; 322],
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
    lump: usize,
    /// light table, None for a shadow
    cmap: Option<usize>,
    flags: i32,
}

pub struct ViewRenderer {
    res: Res,
    fuzzpos: usize,
    /// Lines that were drawn in the last picture (ch09 §5.1: they get the flag *seen*). See `mark_seen`.
    pub seen_lines: Vec<usize>,
    blocks: i32,
    detail: i32,
    // size dependent
    w: i32,
    h: i32,
    dshift: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: i32,
    centeryfrac: i32,
    projection: i32,
    wx: i32,
    wy: i32,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<u32>,
    clipangle: u32,
    yslope: Vec<i32>,
    distscale: Vec<i32>,
    scalelight: [[u8; 48]; 16],
    zlight: [[u8; 128]; 16],
    pspritescale: i32,
    pspriteiscale: i32,
    // per picture
    viewx: i32,
    viewy: i32,
    viewz: i32,
    viewangle: u32,
    viewsin: i32,
    viewcos: i32,
    extralight: i32,
    fixedcmap: Option<usize>,
    viewangleoffset: u32,
    solidsegs: Vec<(i32, i32)>,
    newend: i32,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    ceilingclip: [i16; 320],
    floorclip: [i16; 320],
    planes: Vec<Plane>,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    vissprites: Vec<VisSprite>,
    sector_stamp: Vec<u32>,
    stamp: u32,
    spanstart: [i32; 200],
    spritelights: usize,
}

#[inline]
fn clamp_light(l: i32) -> usize {
    l.clamp(0, 15) as usize
}

impl ViewRenderer {
    pub fn new(g: &Game) -> Self {
        let mut v = ViewRenderer {
            res: Res::new(g),
            fuzzpos: 0,
            seen_lines: Vec::new(),
            blocks: 9,
            detail: 0,
            w: 0,
            h: 0,
            dshift: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            wx: 0,
            wy: 0,
            viewangletox: vec![0; 4096],
            xtoviewangle: vec![0; 321],
            clipangle: 0,
            yslope: vec![0; 200],
            distscale: vec![0; 320],
            scalelight: [[0; 48]; 16],
            zlight: [[0; 128]; 16],
            pspritescale: 0,
            pspriteiscale: 0,
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcmap: None,
            viewangleoffset: 0,
            solidsegs: Vec::with_capacity(64),
            newend: 0,
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            openings: Vec::with_capacity(MAXOPENINGS),
            ceilingclip: [0; 320],
            floorclip: [0; 320],
            planes: Vec::with_capacity(MAXVISPLANES),
            floorplane: None,
            ceilingplane: None,
            vissprites: Vec::with_capacity(MAXVISSPRITES),
            sector_stamp: Vec::new(),
            stamp: 0,
            spanstart: [0; 200],
            spritelights: 0,
        };
        // zlight doesn't depend on the size (ch09 §4)
        for i in 0..16 {
            let start = 60 - 4 * i as i32;
            for j in 0..128 {
                v.zlight[i][j] = (start - 80 / (j as i32 + 1)).clamp(0, 31) as u8;
            }
        }
        v.set_view_size(9, 0);
        v
    }

    /// screenblocks 3..=11, detail 0 high / 1 low (chapter 09 §2).
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        let blocks = blocks.clamp(3, 11);
        let detail = detail.clamp(0, 1);
        self.blocks = blocks;
        self.detail = detail;
        let (wx, wy, sw, h) = crate::render::border::view_window(blocks, detail);
        self.dshift = detail;
        self.w = sw >> detail;
        self.h = h;
        self.wx = wx;
        self.wy = wy;
        self.centery = h / 2;
        self.centerx = self.w / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        self.projection = self.centerxfrac;
        // §3.1
        let w = self.w;
        let focallength = fdiv(self.centerxfrac, finetangent(3072));
        for i in 0..4096usize {
            let tv = tables().tangent[i];
            let t = if tv > FRACUNIT * 2 {
                -1
            } else if tv < -FRACUNIT * 2 {
                w + 1
            } else {
                let t = fmul(tv, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(-1, w + 1)
            };
            self.viewangletox[i] = t;
        }
        for x in 0..=w {
            let mut i = 0usize;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..4096 {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == w + 1 {
                self.viewangletox[i] = w;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * w / 320;
        self.pspriteiscale = FRACUNIT * 320 / w;
        for i in 0..h {
            let dy = ((i - h / 2) << FRACBITS) + FRACUNIT / 2;
            let dy = dy.abs();
            self.yslope[i as usize] = fdiv((sw / 2) * FRACUNIT, dy);
        }
        for i in 0..w as usize {
            let cosadj = finecosine(fine(self.xtoviewangle[i])).abs();
            self.distscale[i] = fdiv(FRACUNIT, cosadj);
        }
        for i in 0..16 {
            let start = 60 - 4 * i as i32;
            for j in 0..48 {
                self.scalelight[i][j] = (start - (160 * j as i32) / sw).clamp(0, 31) as u8;
            }
        }
    }

    /// Applies the flag *seen* (ch09 §5.1) to the lines drawn in the last picture. To be called after `render`.
    pub fn mark_seen(&self, g: &mut Game) {
        for &l in &self.seen_lines {
            if let Some(line) = g.lvl.lines.get_mut(l) {
                line.flags |= ML_MAPPED;
            }
        }
    }

    fn geo(&self) -> Geo {
        Geo { wx: self.wx, wy: self.wy, low: self.dshift == 1, centery: self.centery, h: self.h }
    }

    /// Draws the view of `g.displayplayer` (walls, flats, sky, objects, weapon) into its window.
    pub fn render(&mut self, g: &Game, scr: &mut Screen) {
        self.seen_lines.clear();
        if g.gamestate != GameState::Level || g.lvl.subsectors.is_empty() {
            return;
        }
        let player = &g.players[g.displayplayer];
        let Some(mo) = player.mo else { return };
        let Some(m) = g.lvl.mobjs.get(mo) else { return };
        // R_SetupFrame
        self.viewangleoffset = if g.opts.has("-left") {
            ANG90
        } else if g.opts.has("-right") {
            ANG270
        } else {
            0
        };
        self.viewx = m.x;
        self.viewy = m.y;
        self.viewangle = m.angle.wrapping_add(self.viewangleoffset);
        self.extralight = player.extralight;
        self.viewz = player.viewz;
        self.viewsin = finesine(fine(self.viewangle));
        self.viewcos = finecosine(fine(self.viewangle));
        self.fixedcmap = if player.fixedcolormap != 0 { Some(player.fixedcolormap as usize) } else { None };
        self.stamp = self.stamp.wrapping_add(1);
        if self.sector_stamp.len() != g.lvl.sectors.len() {
            self.sector_stamp = vec![0; g.lvl.sectors.len()];
            self.stamp = 1;
        }
        // clear
        self.solidsegs.clear();
        self.solidsegs.push((-0x7fffffff, -1));
        self.solidsegs.push((self.w, 0x7fffffff));
        self.newend = 2;
        self.drawsegs.clear();
        self.openings.clear();
        for x in 0..self.w as usize {
            self.floorclip[x] = self.h as i16;
            self.ceilingclip[x] = -1;
        }
        self.planes.clear();
        self.vissprites.clear();

        if g.lvl.nodes.is_empty() {
            self.subsector(g, scr, 0);
        } else {
            self.bsp_node(g, scr, (g.lvl.nodes.len() - 1) as u16);
        }
        if self.openings.len() > MAXOPENINGS {
            panic!("FATAL: R_DrawPlanes: opening overflow ({})", self.openings.len());
        }
        self.draw_planes(g, scr);
        self.draw_masked(g, scr);
    }

    // ---------------------------------------------------------------- BSP (§5.1)

    fn bsp_node(&mut self, g: &Game, scr: &mut Screen, num: u16) {
        if num & NF_SUBSECTOR != 0 {
            self.subsector(g, scr, (num & !NF_SUBSECTOR) as usize);
            return;
        }
        let node = &g.lvl.nodes[num as usize];
        let side = point_on_node_side(self.viewx, self.viewy, node);
        let (c0, c1) = (node.children[side], node.children[side ^ 1]);
        let bbox = node.bbox[side ^ 1];
        self.bsp_node(g, scr, c0);
        if self.check_bbox(&bbox) {
            self.bsp_node(g, scr, c1);
        }
    }

    fn check_bbox(&self, b: &[Fixed; 4]) -> bool {
        const CHECK: [[usize; 4]; 11] = [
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
        let boxx = if self.viewx <= b[BOXLEFT] {
            0
        } else if self.viewx < b[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= b[BOXTOP] {
            0
        } else if self.viewy > b[BOXBOTTOM] {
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
        let mut angle1 = point_to_angle2(self.viewx, self.viewy, x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = point_to_angle2(self.viewx, self.viewy, x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let ca = self.clipangle;
        let mut tspan = angle1.wrapping_add(ca);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle1 = ca;
        }
        tspan = ca.wrapping_sub(angle2);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle2 = ca.wrapping_neg();
        }
        let sx1 = self.viewangletox[fine(angle1.wrapping_add(ANG90))];
        let mut sx2 = self.viewangletox[fine(angle2.wrapping_add(ANG90))];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut i = 0;
        while self.solidsegs[i].1 < sx2 {
            i += 1;
        }
        if sx1 >= self.solidsegs[i].0 && sx2 <= self.solidsegs[i].1 {
            return false;
        }
        true
    }

    fn subsector(&mut self, g: &Game, scr: &mut Screen, num: usize) {
        let Some(sub) = g.lvl.subsectors.get(num) else {
            panic!("FATAL: R_Subsector: ss {} with numss = {}", num, g.lvl.subsectors.len())
        };
        let secn = sub.sector;
        let sec = &g.lvl.sectors[secn];
        self.floorplane = if sec.floorheight < self.viewz {
            Some(self.find_plane(g, sec.floorheight, sec.floorpic, sec.lightlevel))
        } else {
            None
        };
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == g.skyflatnum {
            Some(self.find_plane(g, sec.ceilingheight, sec.ceilingpic, sec.lightlevel))
        } else {
            None
        };
        self.add_sprites(g, secn);
        for i in 0..sub.numlines {
            self.add_line(g, scr, sub.firstline + i, secn);
        }
        if self.newend > MAXSEGS {
            panic!("FATAL: R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, g: &Game, scr: &mut Screen, segn: usize, front: usize) {
        let seg = &g.lvl.segs[segn];
        let v1 = g.lvl.vertexes[seg.v1];
        let v2 = g.lvl.vertexes[seg.v2];
        let mut angle1 = point_to_angle2(self.viewx, self.viewy, v1.x, v1.y);
        let mut angle2 = point_to_angle2(self.viewx, self.viewy, v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        let rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let ca = self.clipangle;
        let mut tspan = angle1.wrapping_add(ca);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle1 = ca;
        }
        tspan = ca.wrapping_sub(angle2);
        if tspan > ca.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(ca.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle2 = ca.wrapping_neg();
        }
        let x1 = self.viewangletox[fine(angle1.wrapping_add(ANG90))];
        let x2 = self.viewangletox[fine(angle2.wrapping_add(ANG90))];
        if x1 == x2 {
            return;
        }
        let fs = &g.lvl.sectors[front];
        let solid = match g.lvl.seg_backsector(seg) {
            None => true,
            Some(bs) => {
                if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
                    true
                } else if bs.ceilingheight != fs.ceilingheight || bs.floorheight != fs.floorheight {
                    false
                } else if bs.ceilingpic == fs.ceilingpic
                    && bs.floorpic == fs.floorpic
                    && bs.lightlevel == fs.lightlevel
                    && g.lvl.sides[seg.sidedef].midtexture == 0
                {
                    return;
                } else {
                    false
                }
            }
        };
        if solid {
            self.clip_solid(g, scr, segn, front, rw_angle1, x1, x2 - 1);
        } else {
            self.clip_pass(g, scr, segn, front, rw_angle1, x1, x2 - 1);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn clip_solid(&mut self, g: &Game, scr: &mut Screen, segn: usize, front: usize, a1: u32, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, segn, front, a1, first, last);
                self.solidsegs.insert(start, (first, last));
                self.newend += 1;
                return;
            }
            let e = self.solidsegs[start].0 - 1;
            self.store_wall_range(g, scr, segn, front, a1, first, e);
            self.solidsegs[start].0 = first;
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        let mut next = start;
        while last >= self.solidsegs[next + 1].0 - 1 {
            let (a, b) = (self.solidsegs[next].1 + 1, self.solidsegs[next + 1].0 - 1);
            self.store_wall_range(g, scr, segn, front, a1, a, b);
            next += 1;
            if last <= self.solidsegs[next].1 {
                self.solidsegs[start].1 = self.solidsegs[next].1;
                self.crunch(start, next);
                return;
            }
        }
        let a = self.solidsegs[next].1 + 1;
        self.store_wall_range(g, scr, segn, front, a1, a, last);
        self.solidsegs[start].1 = last;
        self.crunch(start, next);
    }

    /// Removes the merged entries; the original keeps one entry too many in its count (§15).
    fn crunch(&mut self, start: usize, next: usize) {
        if next == start {
            return;
        }
        self.solidsegs.drain(start + 1..=next);
        self.newend -= (next - start) as i32 - 1;
    }

    #[allow(clippy::too_many_arguments)]
    fn clip_pass(&mut self, g: &Game, scr: &mut Screen, segn: usize, front: usize, a1: u32, first: i32, last: i32) {
        let mut start = 0;
        while self.solidsegs[start].1 < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].0 {
            if last < self.solidsegs[start].0 - 1 {
                self.store_wall_range(g, scr, segn, front, a1, first, last);
                return;
            }
            let e = self.solidsegs[start].0 - 1;
            self.store_wall_range(g, scr, segn, front, a1, first, e);
        }
        if last <= self.solidsegs[start].1 {
            return;
        }
        while last >= self.solidsegs[start + 1].0 - 1 {
            let (a, b) = (self.solidsegs[start].1 + 1, self.solidsegs[start + 1].0 - 1);
            self.store_wall_range(g, scr, segn, front, a1, a, b);
            start += 1;
            if last <= self.solidsegs[start].1 {
                return;
            }
        }
        let a = self.solidsegs[start].1 + 1;
        self.store_wall_range(g, scr, segn, front, a1, a, last);
    }

    // ---------------------------------------------------------------- walls (§5.2–5.5)

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dx == 0 && dy == 0 {
            return 0;
        }
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let idx = (fdiv(dy, dx) >> 5).clamp(0, 2048) as usize;
        let angle = tables().atan[idx].wrapping_add(ANG90);
        fdiv(dx, finesine(fine(angle)))
    }

    fn scale_from_global_angle(&self, visangle: u32, normalangle: u32, distance: i32) -> i32 {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(normalangle));
        let sinea = finesine(fine(anglea));
        let sineb = finesine(fine(angleb));
        let num = fmul(self.projection, sineb).wrapping_shl(self.dshift as u32);
        let den = fmul(distance, sinea);
        if den > num >> 16 {
            let s = fdiv(num, den);
            if s > 64 * FRACUNIT {
                64 * FRACUNIT
            } else if s < 256 {
                256
            } else {
                s
            }
        } else {
            64 * FRACUNIT
        }
    }

    fn tex_height(&self, t: i32) -> i32 {
        self.res.textures.get(t as usize).map(|t| t.height << FRACBITS).unwrap_or(0)
    }

    fn translate(g: &Game, t: i32) -> i32 {
        if t <= 0 {
            return t.max(0);
        }
        g.texturetranslation.get(t as usize).copied().unwrap_or(t)
    }

    fn get_column<'a>(&'a self, g: &'a Game, tex: i32, col: i32) -> (&'a [u8], usize, bool) {
        get_column(&self.res, g, tex, col)
    }
}

fn get_column<'a>(res: &'a Res, g: &'a Game, tex: i32, col: i32) -> (&'a [u8], usize, bool) {
    {
        let Some(t) = res.textures.get(tex as usize) else { return (&[], 0, false) };
        let c = (col & t.mask) as usize;
        let l = t.col_lump.get(c).copied().unwrap_or(-1);
        let ofs = t.col_ofs.get(c).copied().unwrap_or(0) as usize;
        if l > 0 {
            (g.wad.lump(l as usize), ofs, false)
        } else {
            (&t.composite, ofs, true)
        }
    }
}

impl ViewRenderer {

    fn light_index(&self, lightlevel: i32, v1: &Vertex, v2: &Vertex) -> usize {
        let mut lightnum = (lightlevel >> 4) + self.extralight;
        if v1.y == v2.y {
            lightnum -= 1;
        } else if v1.x == v2.x {
            lightnum += 1;
        }
        clamp_light(lightnum)
    }

    #[allow(clippy::too_many_arguments)]
    fn store_wall_range(&mut self, g: &Game, scr: &mut Screen, segn: usize, front: usize, rw_angle1: u32, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let seg = &g.lvl.segs[segn];
        let side = &g.lvl.sides[seg.sidedef];
        let line = &g.lvl.lines[seg.linedef];
        self.seen_lines.push(seg.linedef);
        let fs = &g.lvl.sectors[front];
        let bs = g.lvl.seg_backsector(seg);
        let v1 = g.lvl.vertexes[seg.v1];
        let v2 = g.lvl.vertexes[seg.v2];

        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sineval = finesine(fine(distangle));
        let rw_distance = fmul(hyp, sineval);

        let mut rw_scale = self.scale_from_global_angle(
            self.viewangle.wrapping_add(self.xtoviewangle[start as usize]),
            rw_normalangle,
            rw_distance,
        );
        let scale1 = rw_scale;
        let (scale2, rw_scalestep) = if stop > start {
            let s2 = self.scale_from_global_angle(
                self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]),
                rw_normalangle,
                rw_distance,
            );
            (s2, s2.wrapping_sub(rw_scale) / (stop - start))
        } else {
            (scale1, 0)
        };

        let mut worldtop = fs.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = fs.floorheight.wrapping_sub(self.viewz);
        let mut midtexture = 0;
        let mut toptexture = 0;
        let mut bottomtexture = 0;
        let mut maskedtexture = false;
        let mut rw_midtexturemid = 0;
        let mut rw_toptexturemid = 0;
        let mut rw_bottomtexturemid = 0;
        let mut silhouette;
        let mut bsilheight = 0;
        let mut tsilheight = 0;
        let mut top_clip;
        let mut bot_clip;
        let mut masked_base: Option<usize> = None;
        let mut markfloor;
        let mut markceiling;
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let stopx = stop + 1;

        match bs {
            None => {
                midtexture = Self::translate(g, side.midtexture);
                markfloor = true;
                markceiling = true;
                if line.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = fs.floorheight.wrapping_add(self.tex_height(side.midtexture));
                    rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid = rw_midtexturemid.wrapping_add(side.rowoffset);
                silhouette = SIL_BOTH;
                top_clip = Clip::ScreenH;
                bot_clip = Clip::NegOne;
                bsilheight = i32::MAX;
                tsilheight = i32::MIN;
            }
            Some(bs) => {
                top_clip = Clip::None;
                bot_clip = Clip::None;
                silhouette = 0;
                if fs.floorheight > bs.floorheight {
                    silhouette = SIL_BOTTOM;
                    bsilheight = fs.floorheight;
                } else if bs.floorheight > self.viewz {
                    silhouette = SIL_BOTTOM;
                    bsilheight = i32::MAX;
                }
                if fs.ceilingheight < bs.ceilingheight {
                    silhouette |= SIL_TOP;
                    tsilheight = fs.ceilingheight;
                } else if bs.ceilingheight < self.viewz {
                    silhouette |= SIL_TOP;
                    tsilheight = i32::MIN;
                }
                if bs.ceilingheight <= fs.floorheight {
                    bot_clip = Clip::NegOne;
                    bsilheight = i32::MAX;
                    silhouette |= SIL_BOTTOM;
                }
                if bs.floorheight >= fs.ceilingheight {
                    top_clip = Clip::ScreenH;
                    tsilheight = i32::MIN;
                    silhouette |= SIL_TOP;
                }
                worldhigh = bs.ceilingheight.wrapping_sub(self.viewz);
                worldlow = bs.floorheight.wrapping_sub(self.viewz);
                if fs.ceilingpic == g.skyflatnum && bs.ceilingpic == g.skyflatnum {
                    worldtop = worldhigh;
                }
                markfloor = worldlow != worldbottom || bs.floorpic != fs.floorpic || bs.lightlevel != fs.lightlevel;
                markceiling = worldhigh != worldtop || bs.ceilingpic != fs.ceilingpic || bs.lightlevel != fs.lightlevel;
                if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
                    markceiling = true;
                    markfloor = true;
                }
                if worldhigh < worldtop {
                    toptexture = Self::translate(g, side.toptexture);
                    if line.flags & ML_DONTPEGTOP != 0 {
                        rw_toptexturemid = worldtop;
                    } else {
                        let vtop = bs.ceilingheight.wrapping_add(self.tex_height(side.toptexture));
                        rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if worldlow > worldbottom {
                    bottomtexture = Self::translate(g, side.bottomtexture);
                    if line.flags & ML_DONTPEGBOTTOM != 0 {
                        rw_bottomtexturemid = worldtop;
                    } else {
                        rw_bottomtexturemid = worldlow;
                    }
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(side.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(side.rowoffset);
                if side.midtexture != 0 {
                    maskedtexture = true;
                    masked_base = Some(self.openings.len());
                    self.openings.resize(self.openings.len() + (stopx - start) as usize, 0);
                }
            }
        }

        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0u32;
        let mut walllights = 0usize;
        if segtextured {
            let mut oa = rw_normalangle.wrapping_sub(rw_angle1);
            if oa > ANG180 {
                oa = oa.wrapping_neg();
            }
            if oa > ANG90 {
                oa = ANG90;
            }
            let sineval = finesine(fine(oa));
            rw_offset = fmul(hyp, sineval);
            if rw_normalangle.wrapping_sub(rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(side.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            walllights = self.light_index(fs.lightlevel, &v1, &v2);
        }

        if fs.floorheight >= self.viewz {
            markfloor = false;
        }
        if fs.ceilingheight <= self.viewz && fs.ceilingpic != g.skyflatnum {
            markceiling = false;
        }

        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fmul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = (self.centeryfrac >> 4).wrapping_sub(fmul(worldtop, rw_scale));
        let bottomstep = fmul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fmul(worldbottom, rw_scale));
        let mut pixhigh = 0;
        let mut pixhighstep = 0;
        let mut pixlow = 0;
        let mut pixlowstep = 0;
        if bs.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = (self.centeryfrac >> 4).wrapping_sub(fmul(worldhigh, rw_scale));
                pixhighstep = fmul(rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = (self.centeryfrac >> 4).wrapping_sub(fmul(worldlow, rw_scale));
                pixlowstep = fmul(rw_scalestep, worldlow).wrapping_neg();
            }
        }

        if markceiling {
            if let Some(p) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(p, start, stop));
            }
        }
        if markfloor {
            if let Some(p) = self.floorplane {
                self.floorplane = Some(self.check_plane(p, start, stop));
            }
        }

        // R_RenderSegLoop
        let geo = self.geo();
        let lightrow = if self.fixedcmap.is_some() { None } else { Some(self.scalelight[walllights]) };
        let fixed = self.fixedcmap;
        for x in start..stopx {
            let xu = x as usize;
            let cc = self.ceilingclip[xu] as i32;
            let fc = self.floorclip[xu] as i32;
            let mut yl = (topfrac.wrapping_add(4095)) >> 12;
            if yl < cc + 1 {
                yl = cc + 1;
            }
            if markceiling {
                let top = cc + 1;
                let mut bottom = yl - 1;
                if bottom >= fc {
                    bottom = fc - 1;
                }
                if top <= bottom {
                    if let Some(p) = self.ceilingplane {
                        let pl = &mut self.planes[p];
                        pl.top[xu + 1] = top as u8;
                        pl.bottom[xu + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = bottomfrac >> 12;
            if yh >= fc {
                yh = fc - 1;
            }
            if markfloor {
                let mut top = yh + 1;
                let bottom = fc - 1;
                if top <= cc {
                    top = cc + 1;
                }
                if top <= bottom {
                    if let Some(p) = self.floorplane {
                        let pl = &mut self.planes[p];
                        pl.top[xu + 1] = top as u8;
                        pl.bottom[xu + 1] = bottom as u8;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0usize;
            let mut iscale = 0i32;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(self.xtoviewangle[xu]) >> ANGLETOFINESHIFT) as i64;
                texturecolumn = rw_offset.wrapping_sub(fmul(finetangent(angle), rw_distance)) >> FRACBITS;
                let index = ((rw_scale as u32) >> 12).min(47) as usize;
                cmap = match (fixed, &lightrow) {
                    (Some(f), _) => f,
                    (None, Some(row)) => row[index] as usize,
                    _ => 0,
                };
                iscale = (0xffff_ffffu32 / (rw_scale as u32).max(1)) as i32;
            }
            if midtexture != 0 {
                if yl <= yh {
                    let (buf, ofs, _) = self.get_column(g, midtexture, texturecolumn);
                    let cm = &self.res.colormaps[cmap * 256..cmap * 256 + 256];
                    draw_column(scr, geo, x, yl, yh, cm, buf, ofs as isize, rw_midtexturemid, iscale, true, None);
                }
                self.ceilingclip[xu] = self.h as i16;
                self.floorclip[xu] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> 12;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= fc {
                        mid = fc - 1;
                    }
                    if mid >= yl {
                        let (buf, ofs, _) = self.get_column(g, toptexture, texturecolumn);
                        let cm = &self.res.colormaps[cmap * 256..cmap * 256 + 256];
                        draw_column(scr, geo, x, yl, mid, cm, buf, ofs as isize, rw_toptexturemid, iscale, true, None);
                        self.ceilingclip[xu] = mid as i16;
                    } else {
                        self.ceilingclip[xu] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xu] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let cc2 = self.ceilingclip[xu] as i32;
                    let mut mid = (pixlow.wrapping_add(4095)) >> 12;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    if mid <= cc2 {
                        mid = cc2 + 1;
                    }
                    if mid <= yh {
                        let (buf, ofs, _) = self.get_column(g, bottomtexture, texturecolumn);
                        let cm = &self.res.colormaps[cmap * 256..cmap * 256 + 256];
                        draw_column(scr, geo, x, mid, yh, cm, buf, ofs as isize, rw_bottomtexturemid, iscale, true, None);
                        self.floorclip[xu] = mid as i16;
                    } else {
                        self.floorclip[xu] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xu] = (yh + 1) as i16;
                }
                if let Some(mb) = masked_base {
                    self.openings[mb + (x - start) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }

        // save sprite clipping info
        if (silhouette & SIL_TOP != 0 || maskedtexture) && matches!(top_clip, Clip::None) {
            let b = self.openings.len();
            for x in start..stopx {
                self.openings.push(self.ceilingclip[x as usize]);
            }
            top_clip = Clip::Open(b);
        }
        if (silhouette & SIL_BOTTOM != 0 || maskedtexture) && matches!(bot_clip, Clip::None) {
            let b = self.openings.len();
            for x in start..stopx {
                self.openings.push(self.floorclip[x as usize]);
            }
            bot_clip = Clip::Open(b);
        }
        if maskedtexture && silhouette & SIL_TOP == 0 {
            silhouette |= SIL_TOP;
            tsilheight = i32::MIN;
        }
        if maskedtexture && silhouette & SIL_BOTTOM == 0 {
            silhouette |= SIL_BOTTOM;
            bsilheight = i32::MAX;
        }
        self.drawsegs.push(DrawSeg {
            seg: segn,
            x1: start,
            x2: stop,
            scale1,
            scale2,
            scalestep: rw_scalestep,
            silhouette,
            bsilheight,
            tsilheight,
            top: top_clip,
            bot: bot_clip,
            masked: masked_base,
        });
    }

    // ---------------------------------------------------------------- surfaces (§6)

    fn new_plane(&mut self, height: i32, picnum: i32, light: i32, minx: i32, maxx: i32) -> usize {
        if self.planes.len() >= MAXVISPLANES {
            panic!("FATAL: R_FindPlane: no more visplanes");
        }
        self.planes.push(Plane { height, picnum, light, minx, maxx, top: [0xff; 322], bottom: [0; 322] });
        self.planes.len() - 1
    }

    fn find_plane(&mut self, g: &Game, mut height: i32, picnum: i32, mut light: i32) -> usize {
        if picnum == g.skyflatnum {
            height = 0;
            light = 0;
        }
        if let Some(i) = self.planes.iter().position(|p| p.height == height && p.picnum == picnum && p.light == light) {
            return i;
        }
        self.new_plane(height, picnum, light, 320, -1)
    }

    fn check_plane(&mut self, p: usize, start: i32, stop: i32) -> usize {
        let pl = &self.planes[p];
        let (intrl, unionl) = if start < pl.minx { (pl.minx, start) } else { (start, pl.minx) };
        let (intrh, unionh) = if stop > pl.maxx { (pl.maxx, stop) } else { (stop, pl.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if pl.top[(x + 1) as usize] != 0xff {
                break;
            }
            x += 1;
        }
        if x > intrh {
            let pl = &mut self.planes[p];
            pl.minx = unionl;
            pl.maxx = unionh;
            return p;
        }
        let (h, pic, l) = (pl.height, pl.picnum, pl.light);
        self.new_plane(h, pic, l, start, stop)
    }

    fn draw_planes(&mut self, g: &Game, scr: &mut Screen) {
        let geo = self.geo();
        let mut planes = std::mem::take(&mut self.planes);
        for pl in planes.iter_mut() {
            if pl.minx > pl.maxx {
                continue;
            }
            if pl.picnum == g.skyflatnum {
                let iscale = self.pspriteiscale >> self.dshift;
                let cm = &self.res.colormaps[0..256];
                for x in pl.minx..=pl.maxx {
                    let yl = pl.top[(x + 1) as usize] as i32;
                    let yh = pl.bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let (buf, ofs, _) = self.get_column(g, g.skytexture, angle as i32);
                        draw_column(scr, geo, x, yl, yh, cm, buf, ofs as isize, 100 * FRACUNIT, iscale, true, None);
                    }
                }
                continue;
            }
            let fl = g.flattranslation.get(pl.picnum as usize).copied().unwrap_or(pl.picnum);
            let lump = g.firstflat as i64 + fl as i64;
            let flat: &[u8] = if lump >= 0 && (lump as usize) < g.wad.lumps.len() { g.wad.lump(lump as usize) } else { &[] };
            let planeheight = pl.height.wrapping_sub(self.viewz).wrapping_abs();
            let light = clamp_light((pl.light >> 4) + self.extralight);
            pl.top[(pl.maxx + 2) as usize] = 0xff;
            pl.top[pl.minx as usize] = 0xff;
            let stop = pl.maxx + 1;
            let mut x = pl.minx;
            while x <= stop {
                let xi = x as usize;
                let (mut t1, mut b1, mut t2, mut b2) =
                    (pl.top[xi] as i32, pl.bottom[xi] as i32, pl.top[xi + 1] as i32, pl.bottom[xi + 1] as i32);
                while t1 < t2 && t1 <= b1 {
                    self.map_plane(scr, geo, flat, planeheight, light, t1, self.spanstart[t1 as usize], x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    self.map_plane(scr, geo, flat, planeheight, light, b1, self.spanstart[b1 as usize], x - 1);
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
                x += 1;
            }
        }
        self.planes = planes;
    }

    #[allow(clippy::too_many_arguments)]
    fn map_plane(&self, scr: &mut Screen, geo: Geo, flat: &[u8], planeheight: i32, light: usize, y: i32, x1: i32, x2: i32) {
        let yu = y as usize;
        if yu >= self.yslope.len() {
            return;
        }
        let distance = fmul(planeheight, self.yslope[yu]);
        let ang = self.viewangle.wrapping_sub(ANG90);
        let basexscale = fdiv(finecosine(fine(ang)), self.centerxfrac);
        let baseyscale = fdiv(finesine(fine(ang)), self.centerxfrac).wrapping_neg();
        let xstep = fmul(distance, basexscale);
        let ystep = fmul(distance, baseyscale);
        let length = fmul(distance, self.distscale[x1 as usize]);
        let angle = fine(self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]));
        let xfrac = self.viewx.wrapping_add(fmul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fmul(finesine(angle), length));
        let cmap = match self.fixedcmap {
            Some(f) => f,
            None => {
                let index = ((distance as u32) >> 20).min(127) as usize;
                self.zlight[light][index] as usize
            }
        };
        let cm = &self.res.colormaps[cmap * 256..cmap * 256 + 256];
        draw_span(scr, geo, y, x1, x2, flat, cm, xfrac, yfrac, xstep, ystep);
    }

    // ---------------------------------------------------------------- objects (§8, §9)

    fn add_sprites(&mut self, g: &Game, secn: usize) {
        if self.sector_stamp[secn] == self.stamp {
            return;
        }
        self.sector_stamp[secn] = self.stamp;
        let sec = &g.lvl.sectors[secn];
        let lights = clamp_light((sec.lightlevel >> 4) + self.extralight);
        let mut t = sec.thinglist;
        let mut guard = 0;
        while let Some(i) = t {
            let m = &g.lvl.mobjs[i];
            if !m.removed {
                self.project_sprite(g, i, lights);
            }
            t = m.snext;
            guard += 1;
            if guard > 1_000_000 {
                break;
            }
        }
    }

    fn sprite_frame(&self, sprite: i32, frame: i32) -> Frame {
        let Some(sd) = self.res.sprites.get(sprite as usize) else {
            panic!("FATAL: R_ProjectSprite: invalid sprite number {}", sprite)
        };
        match sd.get((frame & 0x7fff) as usize) {
            Some(f) => *f,
            None => panic!("FATAL: R_ProjectSprite: invalid sprite frame {} : {}", sprite, frame),
        }
    }

    fn project_sprite(&mut self, g: &Game, mi: usize, lights: usize) {
        let m = &g.lvl.mobjs[mi];
        let tr_x = m.x.wrapping_sub(self.viewx);
        let tr_y = m.y.wrapping_sub(self.viewy);
        let gxt = fmul(tr_x, self.viewcos);
        let gyt = fmul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < MINZ {
            return;
        }
        let xscale = fdiv(self.projection, tz);
        let gxt = fmul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fmul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let fr = self.sprite_frame(m.sprite, m.frame);
        let (lump, flip) = if fr.rotate {
            let ang = point_to_angle2(self.viewx, self.viewy, m.x, m.y);
            let rot = (ang.wrapping_sub(m.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (fr.lump[rot], fr.flip[rot])
        } else {
            (fr.lump[0], fr.flip[0])
        };
        let d = g.wad.lump(lump);
        let width = patch_hdr(d, 0) << FRACBITS;
        let leftoff = patch_hdr(d, 4) << FRACBITS;
        let topoff = patch_hdr(d, 6) << FRACBITS;
        tx = tx.wrapping_sub(leftoff);
        let x1 = (self.centerxfrac.wrapping_add(fmul(tx, xscale))) >> FRACBITS;
        if x1 > self.w {
            return;
        }
        tx = tx.wrapping_add(width);
        let x2 = ((self.centerxfrac.wrapping_add(fmul(tx, xscale))) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() >= MAXVISSPRITES {
            return;
        }
        let gzt = m.z.wrapping_add(topoff);
        let iscale = fdiv(FRACUNIT, xscale);
        let vx1 = x1.max(0);
        let vx2 = x2.min(self.w - 1);
        let (mut startfrac, xiscale) = if flip { (width - 1, iscale.wrapping_neg()) } else { (0, iscale) };
        if vx1 > x1 {
            startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
        }
        let cmap = if m.flags & mf::SHADOW != 0 {
            None
        } else if let Some(f) = self.fixedcmap {
            Some(f)
        } else if m.frame & 0x8000 != 0 {
            Some(0)
        } else {
            let index = (xscale >> (12 - self.dshift)).clamp(0, 47) as usize;
            Some(self.scalelight[lights][index] as usize)
        };
        self.vissprites.push(VisSprite {
            x1: vx1,
            x2: vx2,
            gx: m.x,
            gy: m.y,
            gz: m.z,
            gzt,
            startfrac,
            scale: xscale.wrapping_shl(self.dshift as u32),
            xiscale,
            texturemid: gzt.wrapping_sub(self.viewz),
            lump,
            cmap,
            flags: m.flags,
        });
    }

    fn clip_value(&self, c: Clip, ds_x1: i32, x: i32) -> i32 {
        match c {
            Clip::None => -2,
            Clip::NegOne => -1,
            Clip::ScreenH => self.h,
            Clip::Open(b) => self.openings[b + (x - ds_x1) as usize] as i32,
        }
    }

    fn draw_masked(&mut self, g: &Game, scr: &mut Screen) {
        let mut sprites = std::mem::take(&mut self.vissprites);
        sprites.sort_by_key(|s| s.scale);
        for s in &sprites {
            self.draw_sprite(g, scr, s);
        }
        self.vissprites = sprites;
        for i in (0..self.drawsegs.len()).rev() {
            if self.drawsegs[i].masked.is_some() {
                let (x1, x2) = (self.drawsegs[i].x1, self.drawsegs[i].x2);
                self.render_masked_seg_range(g, scr, i, x1, x2);
            }
        }
        if self.viewangleoffset == 0 {
            self.draw_player_sprites(g, scr);
        }
    }

    fn draw_sprite(&mut self, g: &Game, scr: &mut Screen, spr: &VisSprite) {
        let mut clipbot = [-2i32; 320];
        let mut cliptop = [-2i32; 320];
        for i in (0..self.drawsegs.len()).rev() {
            let ds = &self.drawsegs[i];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.masked.is_none()) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && !self.point_on_seg_side(g, spr.gx, spr.gy, ds.seg)) {
                if ds.masked.is_some() {
                    self.render_masked_seg_range(g, scr, i, r1, r2);
                }
                continue;
            }
            let ds = &self.drawsegs[i];
            let mut sil = ds.silhouette;
            if spr.gz >= ds.bsilheight {
                sil &= !SIL_BOTTOM;
            }
            if spr.gzt <= ds.tsilheight {
                sil &= !SIL_TOP;
            }
            for r in r1..=r2 {
                let ru = r as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[ru] == -2 {
                    clipbot[ru] = self.clip_value(ds.bot, ds.x1, r);
                }
                if sil & SIL_TOP != 0 && cliptop[ru] == -2 {
                    cliptop[ru] = self.clip_value(ds.top, ds.x1, r);
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xu = x as usize;
            if clipbot[xu] == -2 {
                clipbot[xu] = self.h;
            }
            if cliptop[xu] == -2 {
                cliptop[xu] = -1;
            }
        }
        self.draw_vis_sprite(g, scr, spr, &cliptop, &clipbot);
    }

    fn point_on_seg_side(&self, g: &Game, x: Fixed, y: Fixed, segn: usize) -> bool {
        let seg = &g.lvl.segs[segn];
        let v1 = g.lvl.vertexes[seg.v1];
        let v2 = g.lvl.vertexes[seg.v2];
        let node = Node {
            x: v1.x,
            y: v1.y,
            dx: v2.x.wrapping_sub(v1.x),
            dy: v2.y.wrapping_sub(v1.y),
            bbox: [[0; 4]; 2],
            children: [0; 2],
        };
        point_on_node_side(x, y, &node) != 0
    }

    fn draw_vis_sprite(&mut self, g: &Game, scr: &mut Screen, spr: &VisSprite, cliptop: &[i32; 320], clipbot: &[i32; 320]) {
        let d = g.wad.lump(spr.lump);
        let width = patch_hdr(d, 0);
        let kind = match spr.cmap {
            None => Kind::Fuzz,
            Some(c) => {
                let t = ((spr.flags & mf::TRANSLATION) >> mf::TRANSSHIFT) as usize;
                if t != 0 {
                    Kind::Trans(c, t - 1)
                } else {
                    Kind::Normal(c)
                }
            }
        };
        let iscale = spr.xiscale.wrapping_abs() >> self.dshift;
        let spryscale = spr.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fmul(spr.texturemid, spryscale));
        let mut frac = spr.startfrac;
        let geo = self.geo();
        for x in spr.x1..=spr.x2 {
            let tc = frac >> FRACBITS;
            if tc < 0 || tc >= width {
                panic!("FATAL: R_DrawSpriteRange: bad texturecolumn");
            }
            let p = patch_colofs(d, tc) as usize;
            let xu = x as usize;
            draw_masked_column(
                scr,
                geo,
                &self.res,
                &mut self.fuzzpos,
                kind,
                x,
                d,
                p,
                None,
                sprtopscreen,
                spryscale,
                spr.texturemid,
                iscale,
                cliptop[xu],
                clipbot[xu],
            );
            frac = frac.wrapping_add(spr.xiscale);
        }
    }

    fn render_masked_seg_range(&mut self, g: &Game, scr: &mut Screen, dsi: usize, x1: i32, x2: i32) {
        let ds = &self.drawsegs[dsi];
        let Some(mbase) = ds.masked else { return };
        let seg = &g.lvl.segs[ds.seg];
        let fs = &g.lvl.sectors[seg.frontsector];
        let Some(bs) = g.lvl.seg_backsector(seg) else { return };
        let side = &g.lvl.sides[seg.sidedef];
        let line = &g.lvl.lines[seg.linedef];
        let texnum = Self::translate(g, side.midtexture);
        let v1 = g.lvl.vertexes[seg.v1];
        let v2 = g.lvl.vertexes[seg.v2];
        let lights = self.light_index(fs.lightlevel, &v1, &v2);
        let step = ds.scalestep;
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(step));
        let mut texturemid = if line.flags & ML_DONTPEGBOTTOM != 0 {
            fs.floorheight.max(bs.floorheight).wrapping_add(self.tex_height(texnum)).wrapping_sub(self.viewz)
        } else {
            fs.ceilingheight.min(bs.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(side.rowoffset);
        let (dsx1, top, bot) = (ds.x1, ds.top, ds.bot);
        let geo = self.geo();
        for x in x1..=x2 {
            let idx = mbase + (x - dsx1) as usize;
            let col = self.openings[idx];
            if col != i16::MAX {
                let cmap = match self.fixedcmap {
                    Some(f) => f,
                    None => self.scalelight[lights][(spryscale >> 12).clamp(0, 47) as usize] as usize,
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fmul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32).max(1)) as i32;
                let ct = self.clip_value(top, dsx1, x);
                let cb = self.clip_value(bot, dsx1, x);
                let (buf, ofs, comp) = get_column(&self.res, g, texnum, col as i32);
                let comp_size = self.res.textures.get(texnum as usize).map(|t| t.comp_size).unwrap_or(0);
                if !(comp && ofs == 0) && ofs >= 3 {
                    let limit = if comp { Some(comp_size) } else { None };
                    draw_masked_column(
                        scr,
                        geo,
                        &self.res,
                        &mut self.fuzzpos,
                        Kind::Normal(cmap),
                        x,
                        buf,
                        ofs - 3,
                        limit,
                        sprtopscreen,
                        spryscale,
                        texturemid,
                        iscale,
                        ct,
                        cb,
                    );
                }
                self.openings[idx] = i16::MAX;
            }
            spryscale = spryscale.wrapping_add(step);
        }
    }

    // ---------------------------------------------------------------- weapon (§11)

    fn draw_player_sprites(&mut self, g: &Game, scr: &mut Screen) {
        let player = &g.players[g.displayplayer];
        let Some(mo) = player.mo else { return };
        let m = &g.lvl.mobjs[mo];
        let secn = g.lvl.subsectors[m.subsector].sector;
        let lights = clamp_light((g.lvl.sectors[secn].lightlevel >> 4) + self.extralight);
        self.spritelights = lights;
        let cliptop = [-1i32; 320];
        let clipbot = [self.h; 320];
        for i in 0..2 {
            let psp = player.psprites[i];
            let Some(st) = psp.state else { continue };
            let state = &g.info.states[st as usize];
            let fr = self.sprite_frame(state.sprite, state.frame);
            let (lump, flip) = (fr.lump[0], fr.flip[0]);
            let d = g.wad.lump(lump);
            let width = patch_hdr(d, 0) << FRACBITS;
            let leftoff = patch_hdr(d, 4) << FRACBITS;
            let topoff = patch_hdr(d, 6) << FRACBITS;
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(leftoff);
            let x1 = (self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale))) >> FRACBITS;
            if x1 > self.w {
                continue;
            }
            tx = tx.wrapping_add(width);
            let x2 = ((self.centerxfrac.wrapping_add(fmul(tx, self.pspritescale))) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let vx1 = x1.max(0);
            let vx2 = x2.min(self.w - 1);
            let (mut startfrac, xiscale) =
                if flip { (width - 1, self.pspriteiscale.wrapping_neg()) } else { (0, self.pspriteiscale) };
            if vx1 > x1 {
                startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
            }
            let inv = player.powers[PW_INVISIBILITY];
            let cmap = if inv > 4 * 32 || inv & 8 != 0 {
                None
            } else if let Some(f) = self.fixedcmap {
                Some(f)
            } else if state.frame & 0x8000 != 0 {
                Some(0)
            } else {
                Some(self.scalelight[lights][47] as usize)
            };
            let vis = VisSprite {
                x1: vx1,
                x2: vx2,
                gx: 0,
                gy: 0,
                gz: 0,
                gzt: 0,
                startfrac,
                scale: self.pspritescale.wrapping_shl(self.dshift as u32),
                xiscale,
                texturemid: (100 << FRACBITS) + FRACUNIT / 2 - psp.sy.wrapping_sub(topoff),
                lump,
                cmap,
                flags: 0,
            };
            self.draw_vis_sprite(g, scr, &vis, &cliptop, &clipbot);
        }
    }
}

const SIL_BOTH: i32 = 3;
