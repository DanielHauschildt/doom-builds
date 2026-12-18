// The 3D picture (spec chapter 09): walls, floors, sky, objects, weapon.
use crate::fixed::*;
use crate::game::Game;
use crate::info::*;
use crate::level::*;
use crate::maputl::point_on_node_side;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;
const MAXDRAWSEGS: usize = 256;
const MAXVISSPRITES: usize = 128;
const MAXVISPLANES: usize = 128;
const MAXOPENINGS: usize = SCREENWIDTH * 64;
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;
const MINZ: Fixed = FRACUNIT * 4;
const SIL_BOTTOM: i32 = 1;
const SIL_TOP: i32 = 2;
const MAXSHORT: i16 = 0x7fff;
const FUZZTABLE: usize = 50;
// +1 = row below, -1 = row above
const FUZZOFFSET: [i32; FUZZTABLE] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1,
    -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

/// Where a clip array of a stretch lives.
#[derive(Clone, Copy, PartialEq)]
enum Clip {
    None,
    ScreenHeight, // all H
    NegOne,       // all -1
    Open(usize),  // index into openings, for column x at Open(base) + x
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
    maskedtexturecol: Clip,
}

#[derive(Clone)]
struct VisPlane {
    height: Fixed,
    picnum: i32,
    lightlevel: i32,
    minx: i32,
    maxx: i32,
    // index x+1, size W+2
    top: Vec<u8>,
    bottom: Vec<u8>,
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
    patch: usize, // wad lump
    colormap: i32, // -1 = shadow, else offset into colormaps
    translation: i32,
}

#[derive(Clone, Copy)]
struct ClipRange {
    first: i32,
    last: i32,
}

pub struct Renderer {
    pub setblocks: i32,
    pub setdetail: i32,
    pub setsizeneeded: bool,
    pub viewwidth: i32,  // W
    pub scaledviewwidth: i32, // V
    pub viewheight: i32, // H
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub detailshift: i32,
    centerx: i32,
    centery: i32,
    centerxfrac: Fixed,
    centeryfrac: Fixed,
    projection: Fixed,
    viewangletox: Vec<i32>,
    xtoviewangle: Vec<Angle>,
    clipangle: Angle,
    pspritescale: Fixed,
    pspriteiscale: Fixed,
    yslope: Vec<Fixed>,
    distscale: Vec<Fixed>,
    scalelight: Vec<[i32; 48]>,
    zlight: Vec<[i32; 128]>,
    // frame
    viewx: Fixed,
    viewy: Fixed,
    viewz: Fixed,
    viewangle: Angle,
    viewsin: Fixed,
    viewcos: Fixed,
    extralight: i32,
    fixedcolormap: i32, // -1 none, else offset
    solidsegs: Vec<ClipRange>,
    newend: usize,
    drawsegs: Vec<DrawSeg>,
    openings: Vec<i16>,
    lastopening: usize,
    floorclip: Vec<i16>,
    ceilingclip: Vec<i16>,
    visplanes: Vec<VisPlane>,
    floorplane: Option<usize>,
    ceilingplane: Option<usize>,
    spanstart: Vec<i32>,
    basexscale: Fixed,
    baseyscale: Fixed,
    vissprites: Vec<VisSprite>,
    sector_seen: Vec<bool>,
    pub mapped_lines: Vec<usize>,
    pub fuzzpos: usize,
    // current subsector
    frontsector: usize,
    backsector: Option<usize>,
    curline: usize,
    rw_angle1: Angle,
    pub viewangleoffset: Angle,
}

impl Default for Renderer {
    fn default() -> Self {
        let mut r = Renderer {
            setblocks: 9,
            setdetail: 0,
            setsizeneeded: true,
            viewwidth: 0,
            scaledviewwidth: 0,
            viewheight: 0,
            viewwindowx: 0,
            viewwindowy: 0,
            detailshift: 0,
            centerx: 0,
            centery: 0,
            centerxfrac: 0,
            centeryfrac: 0,
            projection: 0,
            viewangletox: vec![0; 4096],
            xtoviewangle: vec![0; SCREENWIDTH + 1],
            clipangle: 0,
            pspritescale: 0,
            pspriteiscale: 0,
            yslope: vec![0; SCREENHEIGHT],
            distscale: vec![0; SCREENWIDTH],
            scalelight: vec![[0; 48]; 16],
            zlight: vec![[0; 128]; 16],
            viewx: 0,
            viewy: 0,
            viewz: 0,
            viewangle: 0,
            viewsin: 0,
            viewcos: 0,
            extralight: 0,
            fixedcolormap: -1,
            solidsegs: vec![ClipRange { first: 0, last: 0 }; 400],
            newend: 0,
            drawsegs: Vec::with_capacity(MAXDRAWSEGS),
            openings: vec![0; MAXOPENINGS + SCREENWIDTH * 8],
            lastopening: 0,
            floorclip: vec![0; SCREENWIDTH],
            ceilingclip: vec![0; SCREENWIDTH],
            visplanes: Vec::new(),
            floorplane: None,
            ceilingplane: None,
            spanstart: vec![0; SCREENHEIGHT],
            basexscale: 0,
            baseyscale: 0,
            vissprites: Vec::new(),
            sector_seen: Vec::new(),
            mapped_lines: Vec::new(),
            fuzzpos: 0,
            frontsector: 0,
            backsector: None,
            curline: 0,
            rw_angle1: 0,
            viewangleoffset: 0,
        };
        // zlight does not depend on the view size
        for i in 0..16 {
            let startmap = 60 - 4 * i as i32;
            for j in 0..128 {
                let level = (startmap - 80 / (j as i32 + 1)).clamp(0, 31);
                r.zlight[i][j] = level * 256;
            }
        }
        r
    }
}

/// Drawing context that the per-column functions need.
struct Ctx<'a> {
    screen: &'a mut [u8],
    colormaps: &'a [u8],
}

#[inline]
fn byte(d: &[u8], i: i64) -> u8 {
    if i < 0 {
        return 0;
    }
    d.get(i as usize).copied().unwrap_or(0)
}

impl Renderer {
    pub fn set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setsizeneeded = true;
        self.setblocks = blocks;
        self.setdetail = detail;
    }

    pub fn execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        if self.setblocks == 11 {
            self.scaledviewwidth = SCREENWIDTH as i32;
            self.viewheight = SCREENHEIGHT as i32;
        } else {
            self.scaledviewwidth = self.setblocks * 32;
            self.viewheight = (self.setblocks * 168 / 10) & !7;
        }
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << FRACBITS;
        self.centeryfrac = self.centery << FRACBITS;
        self.projection = self.centerxfrac;
        self.viewwindowx = (SCREENWIDTH as i32 - self.scaledviewwidth) >> 1;
        self.viewwindowy = if self.scaledviewwidth == SCREENWIDTH as i32 {
            0
        } else {
            (SCREENHEIGHT as i32 - 32 - self.viewheight) >> 1
        };
        // texture mapping
        let focallength = fixed_div(self.centerxfrac, finetangent(3072));
        for i in 0..4096 {
            let ft = finetangent(i);
            let t = if ft > FRACUNIT * 2 {
                -1
            } else if ft < -FRACUNIT * 2 {
                self.viewwidth + 1
            } else {
                let t = fixed_mul(ft, focallength);
                let t = (self.centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> FRACBITS;
                t.clamp(-1, self.viewwidth + 1)
            };
            self.viewangletox[i] = t;
        }
        for x in 0..=self.viewwidth {
            let mut i = 0usize;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        for i in 0..4096 {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == self.viewwidth + 1 {
                self.viewangletox[i] = self.viewwidth;
            }
        }
        self.clipangle = self.xtoviewangle[0];
        self.pspritescale = FRACUNIT * self.viewwidth / SCREENWIDTH as i32;
        self.pspriteiscale = FRACUNIT * SCREENWIDTH as i32 / self.viewwidth;
        for i in 0..self.viewheight {
            let dy = ((i - self.viewheight / 2) << FRACBITS) + FRACUNIT / 2;
            let dy = dy.abs();
            self.yslope[i as usize] = fixed_div((self.viewwidth << self.detailshift) / 2 * FRACUNIT, dy);
        }
        for i in 0..self.viewwidth {
            let cosadj = finecosine((self.xtoviewangle[i as usize] >> ANGLETOFINESHIFT) as usize).abs();
            self.distscale[i as usize] = fixed_div(FRACUNIT, cosadj);
        }
        for i in 0..16 {
            let startmap = 60 - 4 * i as i32;
            for j in 0..48 {
                let level = (startmap - j * 320 / (self.viewwidth << self.detailshift) / 2).clamp(0, 31);
                self.scalelight[i][j as usize] = level * 256;
            }
        }
    }

    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle2(self.viewx, self.viewy, x, y)
    }

    fn point_to_dist(&self, x: Fixed, y: Fixed) -> Fixed {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dx == 0 && dy == 0 {
            return 0;
        }
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let idx = (fixed_div(dy, dx) >> 5) as u32;
        let angle = tantoangle(idx).wrapping_add(ANG90) >> ANGLETOFINESHIFT;
        fixed_div(dx, finesine(angle as usize))
    }

    fn scale_from_global_angle(&self, visangle: Angle, rw_normalangle: Angle, rw_distance: Fixed) -> Fixed {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(rw_normalangle));
        let sinea = finesine((anglea >> ANGLETOFINESHIFT) as usize);
        let sineb = finesine((angleb >> ANGLETOFINESHIFT) as usize);
        let num = fixed_mul(self.projection, sineb).wrapping_shl(self.detailshift as u32);
        let den = fixed_mul(rw_distance, sinea);
        if den > (num >> 16) {
            let s = fixed_div(num, den);
            s.clamp(256, 64 * FRACUNIT)
        } else {
            64 * FRACUNIT
        }
    }

    fn clip_at(&self, c: Clip, x: i32) -> i16 {
        match c {
            Clip::None => -2,
            Clip::ScreenHeight => self.viewheight as i16,
            Clip::NegOne => -1,
            Clip::Open(b) => self.openings[(b as i64 + x as i64) as usize],
        }
    }
}

// ------------------------------------------------------------------------------------------------

impl Game {
    /// Draws the 3D view of the displayed player (spec 09 §13 steps 2-6).
    pub fn render_player_view(&mut self, screen: &mut [u8]) {
        let mut r = std::mem::take(&mut self.rend);
        if r.setsizeneeded {
            r.execute_set_view_size();
        }
        r.render(self, screen);
        for &l in &r.mapped_lines {
            self.level.lines[l].flags |= ML_MAPPED;
        }
        r.mapped_lines.clear();
        self.rend = r;
    }
}

impl Renderer {
    fn render(&mut self, g: &Game, screen: &mut [u8]) {
        let player = &g.players[g.displayplayer];
        let mo = &g.mobjs[player.mo.unwrap() as usize];
        self.viewx = mo.x;
        self.viewy = mo.y;
        self.viewangle = mo.angle.wrapping_add(self.viewangleoffset);
        self.extralight = player.extralight;
        self.viewz = player.viewz;
        self.viewsin = finesine((self.viewangle >> ANGLETOFINESHIFT) as usize);
        self.viewcos = finecosine((self.viewangle >> ANGLETOFINESHIFT) as usize);
        self.fixedcolormap = if player.fixedcolormap != 0 { player.fixedcolormap * 256 } else { -1 };
        // clear
        self.solidsegs[0] = ClipRange { first: -0x7fffffff, last: -1 };
        self.solidsegs[1] = ClipRange { first: self.viewwidth, last: 0x7fffffff };
        self.newend = 2;
        self.drawsegs.clear();
        for i in 0..self.viewwidth as usize {
            self.floorclip[i] = self.viewheight as i16;
            self.ceilingclip[i] = -1;
        }
        self.visplanes.clear();
        self.lastopening = 0;
        let angle = (self.viewangle.wrapping_sub(ANG90) >> ANGLETOFINESHIFT) as usize;
        self.basexscale = fixed_div(finecosine(angle), self.centerxfrac);
        self.baseyscale = fixed_div(finesine(angle), self.centerxfrac).wrapping_neg();
        self.vissprites.clear();
        self.sector_seen.clear();
        self.sector_seen.resize(g.level.sectors.len(), false);

        let mut ctx = Ctx { screen, colormaps: &g.gfx.colormaps };
        if g.level.nodes.is_empty() {
            self.subsector(g, &mut ctx, 0);
        } else {
            self.render_bsp_node(g, &mut ctx, (g.level.nodes.len() - 1) as u16);
        }
        if self.lastopening > MAXOPENINGS {
            crate::wad::fatal(&format!("R_DrawPlanes: opening overflow ({})", self.lastopening));
        }
        self.draw_planes(g, &mut ctx);
        self.draw_masked(g, &mut ctx);
    }

    fn render_bsp_node(&mut self, g: &Game, ctx: &mut Ctx, bspnum: u16) {
        if bspnum & NF_SUBSECTOR != 0 {
            self.subsector(g, ctx, (bspnum & !NF_SUBSECTOR) as usize);
            return;
        }
        let node = g.level.nodes[bspnum as usize];
        let side = point_on_node_side(self.viewx, self.viewy, &node) as usize;
        self.render_bsp_node(g, ctx, node.children[side]);
        if self.check_bbox(&node.bbox[side ^ 1]) {
            self.render_bsp_node(g, ctx, node.children[side ^ 1]);
        }
    }

    fn check_bbox(&self, bspcoord: &[Fixed; 4]) -> bool {
        const CHECKCOORD: [[usize; 4]; 11] = [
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
        // BOXTOP 0, BOXBOTTOM 1, BOXLEFT 2, BOXRIGHT 3
        let boxx = if self.viewx <= bspcoord[2] {
            0
        } else if self.viewx < bspcoord[3] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bspcoord[0] {
            0
        } else if self.viewy > bspcoord[1] {
            1
        } else {
            2
        };
        let boxpos = boxy * 4 + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = CHECKCOORD[boxpos];
        let (x1, y1, x2, y2) = (bspcoord[c[0]], bspcoord[c[1]], bspcoord[c[2]], bspcoord[c[3]]);
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let clip2 = self.clipangle.wrapping_mul(2);
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return false;
            }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return false;
            }
            angle2 = self.clipangle.wrapping_neg();
        }
        let sx1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let mut sx2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut s = 0;
        while self.solidsegs[s].last < sx2 {
            s += 1;
        }
        if sx1 >= self.solidsegs[s].first && sx2 <= self.solidsegs[s].last {
            return false;
        }
        true
    }

    fn subsector(&mut self, g: &Game, ctx: &mut Ctx, num: usize) {
        let sub = g.level.subsectors[num];
        let sec = &g.level.sectors[sub.sector];
        self.frontsector = sub.sector;
        self.floorplane = if sec.floorheight < self.viewz {
            Some(self.find_plane(sec.floorheight, sec.floorpic, sec.lightlevel, g.gfx.skyflatnum))
        } else {
            None
        };
        self.ceilingplane = if sec.ceilingheight > self.viewz || sec.ceilingpic == g.gfx.skyflatnum {
            Some(self.find_plane(sec.ceilingheight, sec.ceilingpic, sec.lightlevel, g.gfx.skyflatnum))
        } else {
            None
        };
        self.add_sprites(g, sub.sector);
        for i in 0..sub.numlines {
            self.add_line(g, ctx, sub.firstline + i);
        }
        if self.newend > 32 {
            crate::wad::fatal("R_Subsector: solidsegs overflow");
        }
    }

    fn add_line(&mut self, g: &Game, ctx: &mut Ctx, segnum: usize) {
        let seg = &g.level.segs[segnum];
        self.curline = segnum;
        let v1 = g.level.vertexes[seg.v1];
        let v2 = g.level.vertexes[seg.v2];
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        self.rw_angle1 = angle1;
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clip2 = self.clipangle.wrapping_mul(2);
        let mut tspan = angle1.wrapping_add(self.clipangle);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return;
            }
            angle1 = self.clipangle;
        }
        tspan = self.clipangle.wrapping_sub(angle2);
        if tspan > clip2 {
            tspan = tspan.wrapping_sub(clip2);
            if tspan >= span {
                return;
            }
            angle2 = self.clipangle.wrapping_neg();
        }
        let x1 = self.viewangletox[(angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        let x2 = self.viewangletox[(angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize];
        if x1 == x2 {
            return;
        }
        self.backsector = seg.backsector;
        let front = &g.level.sectors[self.frontsector];
        match seg.backsector {
            None => self.clip_solid(g, ctx, x1, x2 - 1),
            Some(b) => {
                let back = &g.level.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    self.clip_solid(g, ctx, x1, x2 - 1);
                    return;
                }
                if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    self.clip_pass(g, ctx, x1, x2 - 1);
                    return;
                }
                if back.ceilingpic == front.ceilingpic
                    && back.floorpic == front.floorpic
                    && back.lightlevel == front.lightlevel
                    && g.level.sides[seg.sidedef].midtexture == 0
                {
                    return;
                }
                self.clip_pass(g, ctx, x1, x2 - 1);
            }
        }
    }

    fn clip_solid(&mut self, g: &Game, ctx: &mut Ctx, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                // post is entirely visible, insert a new clippost
                self.store_wall_range(g, ctx, first, last);
                let mut next = self.newend;
                self.newend += 1;
                self.ensure_solidsegs();
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next] = ClipRange { first, last };
                return;
            }
            let sf = self.solidsegs[start].first;
            self.store_wall_range(g, ctx, first, sf - 1);
            self.solidsegs[start].first = first;
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        let mut next = start;
        while last >= self.solidsegs[next + 1].first - 1 {
            let a = self.solidsegs[next].last + 1;
            let b = self.solidsegs[next + 1].first - 1;
            self.store_wall_range(g, ctx, a, b);
            next += 1;
            if last <= self.solidsegs[next].last {
                self.solidsegs[start].last = self.solidsegs[next].last;
                self.crunch(start, next);
                return;
            }
        }
        let a = self.solidsegs[next].last + 1;
        self.store_wall_range(g, ctx, a, last);
        self.solidsegs[start].last = last;
        self.crunch(start, next);
    }

    fn ensure_solidsegs(&mut self) {
        if self.newend + 2 >= self.solidsegs.len() {
            crate::wad::fatal("R_Subsector: solidsegs overflow");
        }
    }

    /// Removes the posts start+1..=next; keeps the original's extra entry.
    fn crunch(&mut self, mut start: usize, mut next: usize) {
        if next == start {
            return;
        }
        loop {
            let cont = next != self.newend;
            next += 1;
            if !cont {
                break;
            }
            start += 1;
            self.solidsegs[start] = self.solidsegs[next];
        }
        self.newend = start + 1;
    }

    fn clip_pass(&mut self, g: &Game, ctx: &mut Ctx, first: i32, last: i32) {
        let mut start = 0usize;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                self.store_wall_range(g, ctx, first, last);
                return;
            }
            let sf = self.solidsegs[start].first;
            self.store_wall_range(g, ctx, first, sf - 1);
        }
        if last <= self.solidsegs[start].last {
            return;
        }
        while last >= self.solidsegs[start + 1].first - 1 {
            let a = self.solidsegs[start].last + 1;
            let b = self.solidsegs[start + 1].first - 1;
            self.store_wall_range(g, ctx, a, b);
            start += 1;
            if last <= self.solidsegs[start].last {
                return;
            }
        }
        let a = self.solidsegs[start].last + 1;
        self.store_wall_range(g, ctx, a, last);
    }

    // --------------------------------------------------------------------------------------------
    // Planes

    fn find_plane(&mut self, mut height: Fixed, picnum: i32, mut lightlevel: i32, skyflatnum: i32) -> usize {
        if picnum == skyflatnum {
            height = 0;
            lightlevel = 0;
        }
        for (i, p) in self.visplanes.iter().enumerate() {
            if p.height == height && p.picnum == picnum && p.lightlevel == lightlevel {
                return i;
            }
        }
        self.new_plane(height, picnum, lightlevel)
    }

    fn new_plane(&mut self, height: Fixed, picnum: i32, lightlevel: i32) -> usize {
        if self.visplanes.len() == MAXVISPLANES {
            crate::wad::fatal("R_FindPlane: no more visplanes");
        }
        self.visplanes.push(VisPlane {
            height,
            picnum,
            lightlevel,
            minx: SCREENWIDTH as i32,
            maxx: -1,
            top: vec![0xff; SCREENWIDTH + 2],
            bottom: vec![0; SCREENWIDTH + 2],
        });
        self.visplanes.len() - 1
    }

    fn check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        let p = &mut self.visplanes[pl];
        let (intrl, unionl) = if start < p.minx { (p.minx, start) } else { (start, p.minx) };
        let (intrh, unionh) = if stop > p.maxx { (p.maxx, stop) } else { (stop, p.maxx) };
        let mut x = intrl;
        while x <= intrh {
            if p.top[(x + 1) as usize] != 0xff {
                break;
            }
            x += 1;
        }
        if x > intrh {
            p.minx = unionl;
            p.maxx = unionh;
            return pl;
        }
        let (h, pic, l) = (p.height, p.picnum, p.lightlevel);
        let n = self.new_plane(h, pic, l);
        self.visplanes[n].minx = start;
        self.visplanes[n].maxx = stop;
        n
    }

    fn draw_planes(&mut self, g: &Game, ctx: &mut Ctx) {
        let planes = std::mem::take(&mut self.visplanes);
        for mut pl in planes.into_iter() {
            if pl.minx > pl.maxx {
                continue;
            }
            if pl.picnum == g.gfx.skyflatnum {
                // sky
                let iscale = self.pspriteiscale >> self.detailshift;
                let texturemid = 100 * FRACUNIT;
                for x in pl.minx..=pl.maxx {
                    let yl = pl.top[(x + 1) as usize] as i32;
                    let yh = pl.bottom[(x + 1) as usize] as i32;
                    if yl <= yh {
                        let angle = self.viewangle.wrapping_add(self.xtoviewangle[x as usize]) >> 22;
                        let (src, base) = tex_column(g, g.skytexture as usize, angle as i32);
                        self.draw_column(ctx, x, yl, yh, iscale, texturemid, src, base, 0);
                    }
                }
                continue;
            }
            let flatlump = g.gfx.firstflat + g.gfx.flattranslation[pl.picnum as usize] as usize;
            let flat = g.wad.lump(flatlump);
            let planeheight = pl.height.wrapping_sub(self.viewz).wrapping_abs();
            let light = ((pl.lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
            let maxx = pl.maxx;
            let minx = pl.minx;
            pl.top[(maxx + 2) as usize] = 0xff;
            pl.top[minx as usize] = 0xff;
            for x in minx..=maxx + 1 {
                let xi = (x + 1) as usize;
                let (mut t1, mut b1) = (pl.top[xi - 1] as i32, pl.bottom[xi - 1] as i32);
                let (mut t2, mut b2) = (pl.top[xi] as i32, pl.bottom[xi] as i32);
                while t1 < t2 && t1 <= b1 {
                    let s = self.spanstart[t1 as usize];
                    self.map_plane(ctx, flat, planeheight, light, t1, s, x - 1);
                    t1 += 1;
                }
                while b1 > b2 && b1 >= t1 {
                    let s = self.spanstart[b1 as usize];
                    self.map_plane(ctx, flat, planeheight, light, b1, s, x - 1);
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
    }

    #[allow(clippy::too_many_arguments)]
    fn map_plane(&self, ctx: &mut Ctx, flat: &[u8], planeheight: Fixed, light: usize, y: i32, x1: i32, x2: i32) {
        if x2 < x1 || x1 < 0 || x2 >= self.viewwidth || y < 0 || y >= self.viewheight {
            if x2 < x1 {
                return;
            }
            crate::wad::fatal(&format!("R_MapPlane: {}, {} at {}", x1, x2, y));
        }
        let distance = fixed_mul(planeheight, self.yslope[y as usize]);
        let xstep = fixed_mul(distance, self.basexscale);
        let ystep = fixed_mul(distance, self.baseyscale);
        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        let angle = (self.viewangle.wrapping_add(self.xtoviewangle[x1 as usize]) >> ANGLETOFINESHIFT) as usize;
        let xfrac = self.viewx.wrapping_add(fixed_mul(finecosine(angle), length));
        let yfrac = self.viewy.wrapping_neg().wrapping_sub(fixed_mul(finesine(angle), length));
        let cmap = if self.fixedcolormap >= 0 {
            self.fixedcolormap as usize
        } else {
            let index = ((distance as u32) >> 20).min(127) as usize;
            self.zlight[light][index] as usize
        };
        let pack = |a: Fixed, b: Fixed| -> u32 { (((a >> 6) as u32 & 0xffff) << 16) | ((b >> 6) as u32 & 0xffff) };
        let mut pos = pack(xfrac, yfrac);
        let step = pack(xstep, ystep);
        let row = (self.viewwindowy + y) as usize * SCREENWIDTH;
        let d = 1usize << self.detailshift;
        for x in x1..=x2 {
            let col = (pos >> 26) as usize;
            let r = ((pos >> 10) & 63) as usize;
            let src = flat.get(r * 64 + col).copied().unwrap_or(0) as usize;
            let c = ctx.colormaps[cmap + src];
            let sx = self.viewwindowx as usize + d * x as usize;
            for k in 0..d {
                ctx.screen[row + sx + k] = c;
            }
            pos = pos.wrapping_add(step);
        }
    }

    // --------------------------------------------------------------------------------------------
    // Columns

    /// Draws rows yl..=yh of view column x from a texture column (repeating by 128).
    #[allow(clippy::too_many_arguments)]
    fn draw_column(&self, ctx: &mut Ctx, x: i32, yl: i32, yh: i32, iscale: Fixed, texturemid: Fixed, src: &[u8], base: i64, cmap: usize) {
        let count = yh - yl;
        if count < 0 {
            return;
        }
        let sy1 = yl + self.viewwindowy;
        let sy2 = yh + self.viewwindowy;
        if yl < 0 || sy2 >= SCREENHEIGHT as i32 || sy1 < 0 {
            crate::wad::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let d = 1usize << self.detailshift;
        let sx = self.viewwindowx as usize + d * x as usize;
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        for y in sy1..=sy2 {
            let p = byte(src, base + ((frac >> FRACBITS) & 127) as i64) as usize;
            let c = ctx.colormaps[cmap + p];
            let o = y as usize * SCREENWIDTH + sx;
            for k in 0..d {
                ctx.screen[o + k] = c;
            }
            frac = frac.wrapping_add(iscale);
        }
    }

    /// Like draw_column, but without the remainder by 128 and with a color translation.
    #[allow(clippy::too_many_arguments)]
    fn draw_translated_column(&self, ctx: &mut Ctx, x: i32, yl: i32, yh: i32, iscale: Fixed, texturemid: Fixed, src: &[u8], base: i64, cmap: usize, trans: i32) {
        let count = yh - yl;
        if count < 0 {
            return;
        }
        let sy1 = yl + self.viewwindowy;
        let sy2 = yh + self.viewwindowy;
        if yl < 0 || sy2 >= SCREENHEIGHT as i32 {
            crate::wad::fatal(&format!("R_DrawColumn: {} to {} at {}", yl, yh, x));
        }
        let d = 1usize << self.detailshift;
        let sx = self.viewwindowx as usize + d * x as usize;
        let mut frac = texturemid.wrapping_add((yl - self.centery).wrapping_mul(iscale));
        let first = [0x60u8, 0x40, 0x20][(trans - 1) as usize];
        for y in sy1..=sy2 {
            let mut p = byte(src, base + (frac >> FRACBITS) as i64);
            if (0x70..=0x7f).contains(&p) {
                p = first + (p - 0x70);
            }
            let c = ctx.colormaps[cmap + p as usize];
            let o = y as usize * SCREENWIDTH + sx;
            for k in 0..d {
                ctx.screen[o + k] = c;
            }
            frac = frac.wrapping_add(iscale);
        }
    }

    fn draw_fuzz_column(&mut self, ctx: &mut Ctx, x: i32, mut yl: i32, mut yh: i32) {
        if yl == 0 {
            yl = 1;
        }
        if yh == self.viewheight - 1 {
            yh = self.viewheight - 2;
        }
        if yh - yl < 0 {
            return;
        }
        if yl < 0 || yh + self.viewwindowy >= SCREENHEIGHT as i32 {
            crate::wad::fatal(&format!("R_DrawFuzzColumn: {} to {} at {}", yl, yh, x));
        }
        let d = 1usize << self.detailshift;
        let sx = self.viewwindowx as usize + d * x as usize;
        for y in yl..=yh {
            let sy = (y + self.viewwindowy) as i64;
            let off = FUZZOFFSET[self.fuzzpos] as i64;
            for k in 0..d {
                let src = ((sy + off) * SCREENWIDTH as i64 + (sx + k) as i64).clamp(0, (SCREENWIDTH * SCREENHEIGHT - 1) as i64) as usize;
                let c = ctx.colormaps[6 * 256 + ctx.screen[src] as usize];
                ctx.screen[sy as usize * SCREENWIDTH + sx + k] = c;
            }
            self.fuzzpos += 1;
            if self.fuzzpos == FUZZTABLE {
                self.fuzzpos = 0;
            }
        }
    }

    /// Draws a column made of strips (spec 09 §8.3). `data[base]` is the head of the first strip.
    /// `stop` is an offset at which reading strip heads ends (put-together columns).
    #[allow(clippy::too_many_arguments)]
    fn draw_masked_column(
        &mut self,
        ctx: &mut Ctx,
        x: i32,
        data: &[u8],
        base: usize,
        stop: usize,
        spryscale: Fixed,
        sprtopscreen: Fixed,
        texturemid: Fixed,
        iscale: Fixed,
        cmap: i32,
        trans: i32,
        floorclip: i16,
        ceilingclip: i16,
    ) {
        let mut p = base;
        loop {
            if p >= stop {
                break;
            }
            let topdelta = match data.get(p) {
                Some(&b) => b,
                None => break,
            };
            if topdelta == 0xff {
                break;
            }
            let length = byte(data, p as i64 + 1) as i32;
            let topscreen = sprtopscreen.wrapping_add(spryscale.wrapping_mul(topdelta as i32));
            let bottomscreen = topscreen.wrapping_add(spryscale.wrapping_mul(length));
            let mut yl = (topscreen.wrapping_add(FRACUNIT - 1)) >> FRACBITS;
            let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
            if yh >= floorclip as i32 {
                yh = floorclip as i32 - 1;
            }
            if yl <= ceilingclip as i32 {
                yl = ceilingclip as i32 + 1;
            }
            if yl <= yh {
                let tm = texturemid.wrapping_sub((topdelta as i32) << FRACBITS);
                let src_base = p as i64 + 3;
                if cmap < 0 {
                    self.draw_fuzz_column(ctx, x, yl, yh);
                } else if trans != 0 {
                    self.draw_translated_column(ctx, x, yl, yh, iscale, tm, data, src_base, cmap as usize, trans);
                } else {
                    self.draw_column(ctx, x, yl, yh, iscale, tm, data, src_base, cmap as usize);
                }
            }
            p += length as usize + 4;
        }
    }

    // --------------------------------------------------------------------------------------------
    // Walls

    fn store_wall_range(&mut self, g: &Game, ctx: &mut Ctx, start: i32, stop: i32) {
        if self.drawsegs.len() == MAXDRAWSEGS {
            return;
        }
        let lv = &g.level;
        let seg = &lv.segs[self.curline];
        let sidedef = &lv.sides[seg.sidedef];
        let linedef = &lv.lines[seg.linedef];
        self.mapped_lines.push(seg.linedef);
        let v1 = lv.vertexes[seg.v1];
        let v2 = lv.vertexes[seg.v2];
        let rw_normalangle = seg.angle.wrapping_add(ANG90);
        let mut offsetangle = (rw_normalangle.wrapping_sub(self.rw_angle1) as i32).wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90 - offsetangle;
        let hyp = self.point_to_dist(v1.x, v1.y);
        let sineval = finesine((distangle >> ANGLETOFINESHIFT) as usize);
        let rw_distance = fixed_mul(hyp, sineval);
        let rw_stopx = stop + 1;
        let mut rw_scale = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[start as usize]), rw_normalangle, rw_distance);
        let scale1 = rw_scale;
        let mut scale2 = scale1;
        let mut rw_scalestep = 0;
        if stop > start {
            scale2 = self.scale_from_global_angle(self.viewangle.wrapping_add(self.xtoviewangle[stop as usize]), rw_normalangle, rw_distance);
            rw_scalestep = scale2.wrapping_sub(rw_scale) / (stop - start);
        }
        let mut ds = DrawSeg {
            curline: self.curline,
            x1: start,
            x2: stop,
            scale1,
            scale2,
            scalestep: rw_scalestep,
            silhouette: 0,
            bsilheight: 0,
            tsilheight: 0,
            sprtopclip: Clip::None,
            sprbottomclip: Clip::None,
            maskedtexturecol: Clip::None,
        };
        let front = &lv.sectors[self.frontsector];
        let mut worldtop = front.ceilingheight.wrapping_sub(self.viewz);
        let mut worldbottom = front.floorheight.wrapping_sub(self.viewz);
        let mut midtexture = 0;
        let mut toptexture = 0;
        let mut bottomtexture = 0;
        let mut maskedtexture = false;
        let mut rw_midtexturemid = 0;
        let mut rw_toptexturemid = 0;
        let mut rw_bottomtexturemid = 0;
        let markfloor;
        let markceiling;
        let mut worldhigh = 0;
        let mut worldlow = 0;
        let mut masked_base = 0usize;
        let skyflat = g.gfx.skyflatnum;
        let texheight = |t: i32| g.gfx.texture_height(t);
        match self.backsector {
            None => {
                midtexture = g.gfx.texturetranslation[sidedef.midtexture as usize];
                markfloor = true;
                markceiling = true;
                if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                    let vtop = front.floorheight.wrapping_add(texheight(sidedef.midtexture));
                    rw_midtexturemid = vtop.wrapping_sub(self.viewz);
                } else {
                    rw_midtexturemid = worldtop;
                }
                rw_midtexturemid = rw_midtexturemid.wrapping_add(sidedef.rowoffset);
                ds.silhouette = SIL_BOTH;
                ds.sprtopclip = Clip::ScreenHeight;
                ds.sprbottomclip = Clip::NegOne;
                ds.bsilheight = MAXINT;
                ds.tsilheight = MININT;
            }
            Some(b) => {
                let back = &lv.sectors[b];
                if front.floorheight > back.floorheight {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = front.floorheight;
                } else if back.floorheight > self.viewz {
                    ds.silhouette = SIL_BOTTOM;
                    ds.bsilheight = MAXINT;
                }
                if front.ceilingheight < back.ceilingheight {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = front.ceilingheight;
                } else if back.ceilingheight < self.viewz {
                    ds.silhouette |= SIL_TOP;
                    ds.tsilheight = MININT;
                }
                if back.ceilingheight <= front.floorheight {
                    ds.sprbottomclip = Clip::NegOne;
                    ds.bsilheight = MAXINT;
                    ds.silhouette |= SIL_BOTTOM;
                }
                if back.floorheight >= front.ceilingheight {
                    ds.sprtopclip = Clip::ScreenHeight;
                    ds.tsilheight = MININT;
                    ds.silhouette |= SIL_TOP;
                }
                worldhigh = back.ceilingheight.wrapping_sub(self.viewz);
                worldlow = back.floorheight.wrapping_sub(self.viewz);
                if front.ceilingpic == skyflat && back.ceilingpic == skyflat {
                    worldtop = worldhigh;
                }
                let mut mf = worldlow != worldbottom || back.floorpic != front.floorpic || back.lightlevel != front.lightlevel;
                let mut mc = worldhigh != worldtop || back.ceilingpic != front.ceilingpic || back.lightlevel != front.lightlevel;
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    mc = true;
                    mf = true;
                }
                markfloor = mf;
                markceiling = mc;
                if worldhigh < worldtop {
                    toptexture = g.gfx.texturetranslation[sidedef.toptexture as usize];
                    if linedef.flags & ML_DONTPEGTOP != 0 {
                        rw_toptexturemid = worldtop;
                    } else {
                        let vtop = back.ceilingheight.wrapping_add(texheight(sidedef.toptexture));
                        rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                    }
                }
                if worldlow > worldbottom {
                    bottomtexture = g.gfx.texturetranslation[sidedef.bottomtexture as usize];
                    if linedef.flags & ML_DONTPEGBOTTOM != 0 {
                        rw_bottomtexturemid = worldtop;
                    } else {
                        rw_bottomtexturemid = worldlow;
                    }
                }
                rw_toptexturemid = rw_toptexturemid.wrapping_add(sidedef.rowoffset);
                rw_bottomtexturemid = rw_bottomtexturemid.wrapping_add(sidedef.rowoffset);
                if sidedef.midtexture != 0 {
                    maskedtexture = true;
                    masked_base = self.lastopening;
                    ds.maskedtexturecol = Clip::Open(self.lastopening.wrapping_sub(start as usize));
                    self.lastopening += (rw_stopx - start) as usize;
                }
            }
        }
        let segtextured = midtexture != 0 || toptexture != 0 || bottomtexture != 0 || maskedtexture;
        let mut rw_offset = 0;
        let mut rw_centerangle = 0;
        let mut walllights = 0usize;
        if segtextured {
            let mut offsetangle = rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine((offsetangle >> ANGLETOFINESHIFT) as usize);
            rw_offset = fixed_mul(hyp, sineval);
            if rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 {
                rw_offset = rw_offset.wrapping_neg();
            }
            rw_offset = rw_offset.wrapping_add(sidedef.textureoffset).wrapping_add(seg.offset);
            rw_centerangle = ANG90.wrapping_add(self.viewangle).wrapping_sub(rw_normalangle);
            let mut lightnum = (front.lightlevel >> 4) + self.extralight;
            if v1.y == v2.y {
                lightnum -= 1;
            } else if v1.x == v2.x {
                lightnum += 1;
            }
            walllights = lightnum.clamp(0, 15) as usize;
        }
        let mut markfloor = markfloor;
        let mut markceiling = markceiling;
        if front.floorheight >= self.viewz {
            markfloor = false;
        }
        if front.ceilingheight <= self.viewz && front.ceilingpic != skyflat {
            markceiling = false;
        }
        worldtop >>= 4;
        worldbottom >>= 4;
        let topstep = fixed_mul(rw_scalestep, worldtop).wrapping_neg();
        let mut topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, rw_scale));
        let bottomstep = fixed_mul(rw_scalestep, worldbottom).wrapping_neg();
        let mut bottomfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, rw_scale));
        let mut pixhigh = 0;
        let mut pixhighstep = 0;
        let mut pixlow = 0;
        let mut pixlowstep = 0;
        if self.backsector.is_some() {
            worldhigh >>= 4;
            worldlow >>= 4;
            if worldhigh < worldtop {
                pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, rw_scale));
                pixhighstep = fixed_mul(rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, rw_scale));
                pixlowstep = fixed_mul(rw_scalestep, worldlow).wrapping_neg();
            }
        }
        if markceiling {
            if let Some(cp) = self.ceilingplane {
                self.ceilingplane = Some(self.check_plane(cp, start, rw_stopx - 1));
            }
        }
        if markfloor {
            if let Some(fp) = self.floorplane {
                self.floorplane = Some(self.check_plane(fp, start, rw_stopx - 1));
            }
        }
        // the seg loop
        let viewheight = self.viewheight;
        for rw_x in start..rw_stopx {
            let xu = rw_x as usize;
            let mut yl = topfrac.wrapping_add(HEIGHTUNIT - 1) >> HEIGHTBITS;
            if yl < self.ceilingclip[xu] as i32 + 1 {
                yl = self.ceilingclip[xu] as i32 + 1;
            }
            if markceiling {
                let top = self.ceilingclip[xu] as i32 + 1;
                let mut bottom = yl - 1;
                if bottom >= self.floorclip[xu] as i32 {
                    bottom = self.floorclip[xu] as i32 - 1;
                }
                if top <= bottom {
                    if let Some(cp) = self.ceilingplane {
                        self.visplanes[cp].top[xu + 1] = top as u8;
                        self.visplanes[cp].bottom[xu + 1] = bottom as u8;
                    }
                }
            }
            let mut yh = bottomfrac >> HEIGHTBITS;
            if yh >= self.floorclip[xu] as i32 {
                yh = self.floorclip[xu] as i32 - 1;
            }
            if markfloor {
                let mut top = yh + 1;
                let bottom = self.floorclip[xu] as i32 - 1;
                if top <= self.ceilingclip[xu] as i32 {
                    top = self.ceilingclip[xu] as i32 + 1;
                }
                if top <= bottom {
                    if let Some(fp) = self.floorplane {
                        self.visplanes[fp].top[xu + 1] = top as u8;
                        self.visplanes[fp].bottom[xu + 1] = bottom as u8;
                    }
                }
            }
            let mut texturecolumn = 0;
            let mut cmap = 0usize;
            let mut iscale = 0;
            if segtextured {
                let angle = (rw_centerangle.wrapping_add(self.xtoviewangle[xu]) >> ANGLETOFINESHIFT) as usize;
                texturecolumn = rw_offset.wrapping_sub(fixed_mul(finetangent(angle), rw_distance)) >> FRACBITS;
                let index = ((rw_scale as u32) >> 12).min(47) as usize;
                cmap = if self.fixedcolormap >= 0 { self.fixedcolormap as usize } else { self.scalelight[walllights][index] as usize };
                iscale = (0xffff_ffffu32 / (rw_scale as u32)) as i32;
            }
            if midtexture != 0 {
                let (src, base) = tex_column(g, midtexture as usize, texturecolumn);
                self.draw_column(ctx, rw_x, yl, yh, iscale, rw_midtexturemid, src, base, cmap);
                self.ceilingclip[xu] = viewheight as i16;
                self.floorclip[xu] = -1;
            } else {
                if toptexture != 0 {
                    let mut mid = pixhigh >> HEIGHTBITS;
                    pixhigh = pixhigh.wrapping_add(pixhighstep);
                    if mid >= self.floorclip[xu] as i32 {
                        mid = self.floorclip[xu] as i32 - 1;
                    }
                    if mid >= yl {
                        let (src, base) = tex_column(g, toptexture as usize, texturecolumn);
                        self.draw_column(ctx, rw_x, yl, mid, iscale, rw_toptexturemid, src, base, cmap);
                        self.ceilingclip[xu] = mid as i16;
                    } else {
                        self.ceilingclip[xu] = (yl - 1) as i16;
                    }
                } else if markceiling {
                    self.ceilingclip[xu] = (yl - 1) as i16;
                }
                if bottomtexture != 0 {
                    let mut mid = pixlow.wrapping_add(HEIGHTUNIT - 1) >> HEIGHTBITS;
                    pixlow = pixlow.wrapping_add(pixlowstep);
                    if mid <= self.ceilingclip[xu] as i32 {
                        mid = self.ceilingclip[xu] as i32 + 1;
                    }
                    if mid <= yh {
                        let (src, base) = tex_column(g, bottomtexture as usize, texturecolumn);
                        self.draw_column(ctx, rw_x, mid, yh, iscale, rw_bottomtexturemid, src, base, cmap);
                        self.floorclip[xu] = mid as i16;
                    } else {
                        self.floorclip[xu] = (yh + 1) as i16;
                    }
                } else if markfloor {
                    self.floorclip[xu] = (yh + 1) as i16;
                }
                if maskedtexture {
                    self.openings[masked_base + (rw_x - start) as usize] = texturecolumn as i16;
                }
            }
            rw_scale = rw_scale.wrapping_add(rw_scalestep);
            topfrac = topfrac.wrapping_add(topstep);
            bottomfrac = bottomfrac.wrapping_add(bottomstep);
        }
        let n = (rw_stopx - start) as usize;
        if (ds.silhouette & SIL_TOP != 0 || maskedtexture) && ds.sprtopclip == Clip::None {
            let lo = self.lastopening;
            for k in 0..n {
                self.openings[lo + k] = self.ceilingclip[start as usize + k];
            }
            ds.sprtopclip = Clip::Open(lo.wrapping_sub(start as usize));
            self.lastopening += n;
        }
        if (ds.silhouette & SIL_BOTTOM != 0 || maskedtexture) && ds.sprbottomclip == Clip::None {
            let lo = self.lastopening;
            for k in 0..n {
                self.openings[lo + k] = self.floorclip[start as usize + k];
            }
            ds.sprbottomclip = Clip::Open(lo.wrapping_sub(start as usize));
            self.lastopening += n;
        }
        if self.lastopening + SCREENWIDTH * 3 > self.openings.len() {
            crate::wad::fatal("R_DrawPlanes: opening overflow");
        }
        if maskedtexture && ds.silhouette & SIL_TOP == 0 {
            ds.silhouette |= SIL_TOP;
            ds.tsilheight = MININT;
        }
        if maskedtexture && ds.silhouette & SIL_BOTTOM == 0 {
            ds.silhouette |= SIL_BOTTOM;
            ds.bsilheight = MAXINT;
        }
        self.drawsegs.push(ds);
    }

    // --------------------------------------------------------------------------------------------
    // Things

    fn add_sprites(&mut self, g: &Game, sec: usize) {
        if self.sector_seen[sec] {
            return;
        }
        self.sector_seen[sec] = true;
        let lightnum = ((g.level.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        let mut t = g.level.sectors[sec].thinglist;
        while let Some(id) = t {
            self.project_sprite(g, id as usize, lightnum);
            t = g.mobjs[id as usize].snext;
        }
    }

    fn project_sprite(&mut self, g: &Game, id: usize, lightnum: usize) {
        let thing = &g.mobjs[id];
        let tr_x = thing.x.wrapping_sub(self.viewx);
        let tr_y = thing.y.wrapping_sub(self.viewy);
        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);
        if tz < MINZ {
            return;
        }
        let xscale = fixed_div(self.projection, tz);
        let gxt = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt.wrapping_add(gxt).wrapping_neg();
        if tx.wrapping_abs() > tz.wrapping_shl(2) {
            return;
        }
        let spr = thing.sprite as usize;
        if spr >= g.gfx.sprites.len() {
            crate::wad::fatal(&format!("R_ProjectSprite: invalid sprite number {}", thing.sprite));
        }
        let sd = &g.gfx.sprites[spr];
        let fr = (thing.frame & FF_FRAMEMASK) as usize;
        if fr >= sd.frames.len() {
            crate::wad::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", thing.sprite, thing.frame));
        }
        let sf = &sd.frames[fr];
        let (lump, flip) = if sf.rotate != 0 {
            let ang = self.point_to_angle(thing.x, thing.y);
            let rot = (ang.wrapping_sub(thing.angle).wrapping_add((ANG45 / 2).wrapping_mul(9)) >> 29) as usize;
            (sf.lump[rot], sf.flip[rot])
        } else {
            (sf.lump[0], sf.flip[0])
        };
        let lump = lump as usize;
        tx = tx.wrapping_sub(g.gfx.spriteoffset[lump]);
        let x1 = self.centerxfrac.wrapping_add(fixed_mul(tx, xscale)) >> FRACBITS;
        if x1 > self.viewwidth {
            return;
        }
        tx = tx.wrapping_add(g.gfx.spritewidth[lump]);
        let x2 = (self.centerxfrac.wrapping_add(fixed_mul(tx, xscale)) >> FRACBITS) - 1;
        if x2 < 0 {
            return;
        }
        if self.vissprites.len() >= MAXVISSPRITES {
            return;
        }
        let gzt = thing.z.wrapping_add(g.gfx.spritetopoffset[lump]);
        let mut vis = VisSprite {
            x1: x1.max(0),
            x2: x2.min(self.viewwidth - 1),
            gx: thing.x,
            gy: thing.y,
            gz: thing.z,
            gzt,
            startfrac: 0,
            scale: xscale.wrapping_shl(self.detailshift as u32),
            xiscale: 0,
            texturemid: gzt.wrapping_sub(self.viewz),
            patch: g.gfx.firstspritelump + lump,
            colormap: 0,
            translation: (thing.flags & MF_TRANSLATION) >> MF_TRANSSHIFT,
        };
        let iscale = fixed_div(FRACUNIT, xscale);
        if flip {
            vis.startfrac = g.gfx.spritewidth[lump] - 1;
            vis.xiscale = iscale.wrapping_neg();
        } else {
            vis.startfrac = 0;
            vis.xiscale = iscale;
        }
        if vis.x1 > x1 {
            vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
        }
        if thing.flags & MF_SHADOW != 0 {
            vis.colormap = -1;
        } else if self.fixedcolormap >= 0 {
            vis.colormap = self.fixedcolormap;
        } else if thing.frame & FF_FULLBRIGHT != 0 {
            vis.colormap = 0;
        } else {
            let index = ((vis.scale as u32 as i64 >> 12) as i32).clamp(0, 47) as usize;
            let index = if vis.scale < 0 { 0 } else { index };
            vis.colormap = self.scalelight[lightnum][index];
        }
        self.vissprites.push(vis);
    }

    fn draw_vis_sprite(&mut self, g: &Game, ctx: &mut Ctx, vis: &VisSprite, clipbot: &[i16], cliptop: &[i16]) {
        let data = g.wad.lump_tail(vis.patch);
        let width = crate::wad::rd_i16(data, 0);
        let trans = if vis.colormap >= 0 { vis.translation } else { 0 };
        let iscale = vis.xiscale.wrapping_abs() >> self.detailshift;
        let spryscale = vis.scale;
        let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(vis.texturemid, spryscale));
        let mut frac = vis.startfrac;
        for x in vis.x1..=vis.x2 {
            let texturecolumn = frac >> FRACBITS;
            if texturecolumn < 0 || texturecolumn >= width {
                crate::wad::fatal("R_DrawSpriteRange: bad texturecolumn");
            }
            let ofs = crate::wad::rd_i32(data, 8 + 4 * texturecolumn as usize) as usize;
            self.draw_masked_column(
                ctx,
                x,
                data,
                ofs,
                usize::MAX,
                spryscale,
                sprtopscreen,
                vis.texturemid,
                iscale,
                vis.colormap,
                trans,
                clipbot[x as usize],
                cliptop[x as usize],
            );
            frac = frac.wrapping_add(vis.xiscale);
        }
    }

    fn draw_sprite(&mut self, g: &Game, ctx: &mut Ctx, spr: &VisSprite) {
        let w = SCREENWIDTH;
        let mut clipbot = vec![-2i16; w];
        let mut cliptop = vec![-2i16; w];
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.x1 > spr.x2 || ds.x2 < spr.x1 || (ds.silhouette == 0 && ds.maskedtexturecol == Clip::None) {
                continue;
            }
            let r1 = ds.x1.max(spr.x1);
            let r2 = ds.x2.min(spr.x2);
            let (lowscale, scale) = if ds.scale1 > ds.scale2 { (ds.scale2, ds.scale1) } else { (ds.scale1, ds.scale2) };
            if scale < spr.scale || (lowscale < spr.scale && self.point_on_seg_side(g, spr.gx, spr.gy, ds.curline) == 0) {
                if ds.maskedtexturecol != Clip::None {
                    self.render_masked_seg_range(g, ctx, i, r1, r2);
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
                let ru = r as usize;
                if sil & SIL_BOTTOM != 0 && clipbot[ru] == -2 {
                    clipbot[ru] = self.clip_at(ds.sprbottomclip, r);
                }
                if sil & SIL_TOP != 0 && cliptop[ru] == -2 {
                    cliptop[ru] = self.clip_at(ds.sprtopclip, r);
                }
            }
        }
        for x in spr.x1..=spr.x2 {
            let xu = x as usize;
            if clipbot[xu] == -2 {
                clipbot[xu] = self.viewheight as i16;
            }
            if cliptop[xu] == -2 {
                cliptop[xu] = -1;
            }
        }
        self.draw_vis_sprite(g, ctx, spr, &clipbot, &cliptop);
    }

    fn point_on_seg_side(&self, g: &Game, x: Fixed, y: Fixed, segnum: usize) -> i32 {
        let seg = &g.level.segs[segnum];
        let v1 = g.level.vertexes[seg.v1];
        let v2 = g.level.vertexes[seg.v2];
        let node = Node { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y), ..Default::default() };
        point_on_node_side(x, y, &node)
    }

    fn render_masked_seg_range(&mut self, g: &Game, ctx: &mut Ctx, dsi: usize, x1: i32, x2: i32) {
        let ds = self.drawsegs[dsi];
        let lv = &g.level;
        let seg = &lv.segs[ds.curline];
        let front = &lv.sectors[seg.frontsector];
        let back = &lv.sectors[seg.backsector.unwrap_or(seg.frontsector)];
        let sidedef = &lv.sides[seg.sidedef];
        let linedef = &lv.lines[seg.linedef];
        let texnum = g.gfx.texturetranslation[sidedef.midtexture as usize] as usize;
        let mut lightnum = (front.lightlevel >> 4) + self.extralight;
        let v1 = lv.vertexes[seg.v1];
        let v2 = lv.vertexes[seg.v2];
        if v1.y == v2.y {
            lightnum -= 1;
        } else if v1.x == v2.x {
            lightnum += 1;
        }
        let walllights = lightnum.clamp(0, 15) as usize;
        let Clip::Open(mbase) = ds.maskedtexturecol else { return };
        let mut spryscale = ds.scale1.wrapping_add((x1 - ds.x1).wrapping_mul(ds.scalestep));
        let mut texturemid = if linedef.flags & ML_DONTPEGBOTTOM != 0 {
            let t = front.floorheight.max(back.floorheight);
            t.wrapping_add(g.gfx.texture_height(texnum as i32)).wrapping_sub(self.viewz)
        } else {
            front.ceilingheight.min(back.ceilingheight).wrapping_sub(self.viewz)
        };
        texturemid = texturemid.wrapping_add(sidedef.rowoffset);
        let tex = &g.gfx.textures[texnum];
        let comp_end = tex.composite.len().saturating_sub(512);
        for x in x1..=x2 {
            let mi = (mbase as i64 + x as i64) as usize;
            let mcol = self.openings[mi];
            if mcol != MAXSHORT {
                let cmap = if self.fixedcolormap >= 0 {
                    self.fixedcolormap
                } else {
                    let index = ((spryscale as u32) >> 12).min(47) as usize;
                    self.scalelight[walllights][index]
                };
                let sprtopscreen = self.centeryfrac.wrapping_sub(fixed_mul(texturemid, spryscale));
                let iscale = (0xffff_ffffu32 / (spryscale as u32)) as i32;
                let col = (mcol as i32 & tex.widthmask) as usize;
                let lump = tex.collump.get(col).copied().unwrap_or(-1);
                let ofs = tex.colofs.get(col).copied().unwrap_or(0) as usize;
                let fc = self.clip_at(ds.sprbottomclip, x);
                let cc = self.clip_at(ds.sprtopclip, x);
                if lump > 0 {
                    let data = g.wad.lump_tail(lump as usize);
                    if ofs >= 3 {
                        self.draw_masked_column(ctx, x, data, ofs - 3, usize::MAX, spryscale, sprtopscreen, texturemid, iscale, cmap, 0, fc, cc);
                    }
                } else if ofs >= 3 {
                    self.draw_masked_column(ctx, x, &tex.composite, ofs - 3, comp_end, spryscale, sprtopscreen, texturemid, iscale, cmap, 0, fc, cc);
                }
                self.openings[mi] = MAXSHORT;
            }
            spryscale = spryscale.wrapping_add(ds.scalestep);
        }
    }

    fn draw_masked(&mut self, g: &Game, ctx: &mut Ctx) {
        // stable sort by scale, smallest first
        let mut order: Vec<usize> = (0..self.vissprites.len()).collect();
        order.sort_by_key(|&i| self.vissprites[i].scale);
        for i in order {
            let spr = self.vissprites[i];
            self.draw_sprite(g, ctx, &spr);
        }
        for i in (0..self.drawsegs.len()).rev() {
            let ds = self.drawsegs[i];
            if ds.maskedtexturecol != Clip::None {
                self.render_masked_seg_range(g, ctx, i, ds.x1, ds.x2);
            }
        }
        if self.viewangleoffset == 0 {
            self.draw_player_sprites(g, ctx);
        }
    }

    fn draw_player_sprites(&mut self, g: &Game, ctx: &mut Ctx) {
        let player = &g.players[g.displayplayer];
        let mo = &g.mobjs[player.mo.unwrap() as usize];
        let sec = g.level.subsectors[mo.subsector].sector;
        let lightnum = ((g.level.sectors[sec].lightlevel >> 4) + self.extralight).clamp(0, 15) as usize;
        let clipbot = vec![self.viewheight as i16; SCREENWIDTH];
        let cliptop = vec![-1i16; SCREENWIDTH];
        for i in 0..2 {
            let psp = player.psprites[i];
            if psp.state == 0 {
                continue;
            }
            let st = &g.states[psp.state as usize];
            let spr = st.sprite as usize;
            if spr >= g.gfx.sprites.len() {
                crate::wad::fatal(&format!("R_ProjectSprite: invalid sprite number {}", st.sprite));
            }
            let sd = &g.gfx.sprites[spr];
            let fr = (st.frame & FF_FRAMEMASK) as usize;
            if fr >= sd.frames.len() {
                crate::wad::fatal(&format!("R_ProjectSprite: invalid sprite frame {} : {}", st.sprite, st.frame));
            }
            let lump = sd.frames[fr].lump[0] as usize;
            let flip = sd.frames[fr].flip[0];
            let mut tx = psp.sx.wrapping_sub(160 * FRACUNIT);
            tx = tx.wrapping_sub(g.gfx.spriteoffset[lump]);
            let x1 = self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale)) >> FRACBITS;
            if x1 > self.viewwidth {
                continue;
            }
            tx = tx.wrapping_add(g.gfx.spritewidth[lump]);
            let x2 = (self.centerxfrac.wrapping_add(fixed_mul(tx, self.pspritescale)) >> FRACBITS) - 1;
            if x2 < 0 {
                continue;
            }
            let mut vis = VisSprite {
                x1: x1.max(0),
                x2: x2.min(self.viewwidth - 1),
                texturemid: (100 << FRACBITS) + FRACUNIT / 2 - psp.sy.wrapping_sub(g.gfx.spritetopoffset[lump]),
                scale: self.pspritescale << self.detailshift,
                patch: g.gfx.firstspritelump + lump,
                ..Default::default()
            };
            if flip {
                vis.xiscale = self.pspriteiscale.wrapping_neg();
                vis.startfrac = g.gfx.spritewidth[lump] - 1;
            } else {
                vis.xiscale = self.pspriteiscale;
                vis.startfrac = 0;
            }
            if vis.x1 > x1 {
                vis.startfrac = vis.startfrac.wrapping_add(vis.xiscale.wrapping_mul(vis.x1 - x1));
            }
            let inv = player.powers[crate::defs::PW_INVISIBILITY];
            vis.colormap = if inv > 4 * 32 || inv & 8 != 0 {
                -1
            } else if self.fixedcolormap >= 0 {
                self.fixedcolormap
            } else if st.frame & FF_FULLBRIGHT != 0 {
                0
            } else {
                self.scalelight[lightnum][47]
            };
            self.draw_vis_sprite(g, ctx, &vis, &clipbot, &cliptop);
        }
    }
}

const SIL_BOTH: i32 = 3;

/// Texture column data for walls and sky: (bytes, index of the column's first pixel).
fn tex_column(g: &Game, tex: usize, col: i32) -> (&[u8], i64) {
    let t = &g.gfx.textures[tex];
    let c = (col & t.widthmask) as usize;
    let lump = t.collump.get(c).copied().unwrap_or(-1);
    let ofs = t.colofs.get(c).copied().unwrap_or(0) as i64;
    if lump > 0 {
        (g.wad.lump_tail(lump as usize), ofs)
    } else {
        (&t.composite, ofs)
    }
}
